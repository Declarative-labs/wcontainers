//! Frames shown in the host's windows: each window's surface on the back end, made at its first
//! frame, and the copy of a picture into it, a full-screen triangle loading each pixel.

use std::collections::HashMap;

use wcontainers_gpu::{
    Gpu, MAX_COLOR_TARGETS, MAX_VERTEX_STREAMS, Object, caps::FormatUse, draw::ColorAttachment,
    draw::DrawCall, draw::DrawRange, draw::LoadOp, draw::PassDesc, draw::ScissorRect,
    draw::StoreOp, draw::Viewport, format::Format, passes::PassTracker, reflect::SLOT_KINDS,
    reflect::SlotKind, resource::BindingEntry, resource::BindingResource,
    resource::TextureViewDesc, shader::Program, shader::ShaderModule, shader::ShaderStage,
    shader::StageSet, state::BlendDesc, state::ColorWrites, state::CullMode,
    state::DepthStencilDesc, state::FillMode, state::FrontFace, state::ProvokingVertex,
    state::RasterDesc, state::RenderTargetBlend, state::Topology, state::VertexLayoutDesc,
};
use wcontainers_shaders::stage::TRIANGLE_VERTICES;

use crate::device::HostWindows;
use crate::resources::Resource;

/// The host windows frames were shown in, by the handle the frontend names each with.
pub struct Windows<B: Gpu> {
    shown: HashMap<u64, Window<B>>,
}

impl<B: Gpu> Default for Windows<B> {
    fn default() -> Self {
        Windows {
            shown: HashMap::new(),
        }
    }
}

/// A host window the driver presents to.
struct Window<B: Gpu> {
    surface: B::Surface,
    /// Width, height and format the surface is configured for.
    configured: Option<(u32, u32, Format)>,
}

/// The copy of a picture into a window's texture: a full-screen triangle loading each pixel.
pub struct Copy<B: Gpu> {
    program: B::Program,
    blend: B::Blend,
    depth_stencil: B::DepthStencil,
    raster: B::Raster,
    vertex_layout: B::VertexLayout,
}

/// The vertices of one triangle covering the target.
pub const COPY_VERTICES: u32 = TRIANGLE_VERTICES;
/// The copy's entry points.
pub const VERTEX_ENTRY: &str = "vs";
pub const FRAGMENT_ENTRY: &str = "fs";

impl<B: Gpu> Copy<B> {
    fn new(backend: &mut B) -> Result<Copy<B>, wcontainers_gpu::error::GpuError> {
        let picture = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
        let source = format!(
            "@group(0) @binding({picture}) var picture: texture_2d<f32>;
@vertex fn {VERTEX_ENTRY}(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{
    let corner = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return vec4<f32>(corner * 2.0 - 1.0, 0.0, 1.0);
}}
@fragment fn {FRAGMENT_ENTRY}(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {{
    return textureLoad(picture, vec2<i32>(at.xy), 0);
}}"
        );
        let vertex = backend.create_shader(&ShaderModule::from_wgsl(
            &source,
            VERTEX_ENTRY,
            ShaderStage::Vertex,
        )?)?;
        let fragment = backend.create_shader(&ShaderModule::from_wgsl(
            &source,
            FRAGMENT_ENTRY,
            ShaderStage::Fragment,
        )?)?;
        let program = backend.create_program(&Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        })?;
        backend.destroy(Object::Shader(vertex));
        backend.destroy(Object::Shader(fragment));
        Ok(Copy {
            program,
            blend: backend.create_blend(&BlendDesc {
                targets: [RenderTargetBlend {
                    blend: None,
                    writes: ColorWrites::all(),
                }; MAX_COLOR_TARGETS],
                same_for_all: true,
                alpha_to_coverage: false,
                logic_op: None,
            })?,
            depth_stencil: backend.create_depth_stencil(&DepthStencilDesc {
                depth_compare: None,
                depth_write: false,
                stencil: None,
                stencil_read_mask: [u8::MAX; 2],
                stencil_write_mask: [u8::MAX; 2],
                depth_bounds: None,
            })?,
            raster: backend.create_raster(&RasterDesc {
                fill: FillMode::Solid,
                cull: CullMode::None,
                front: FrontFace::CounterClockwise,
                depth_bias: 0,
                depth_bias_slope: 0,
                depth_bias_clamp: 0,
                depth_clip: true,
                scissor: false,
                line_width: 1.0f32.to_bits(),
                provoking: ProvokingVertex::First,
                depth_minus_one: false,
                sample_mask: u32::MAX,
            })?,
            vertex_layout: backend.create_vertex_layout(&VertexLayoutDesc {
                streams: [None; MAX_VERTEX_STREAMS],
                attributes: [None; MAX_VERTEX_STREAMS],
            })?,
        })
    }

    /// Gives its objects back.
    pub fn release(self, mut retire: impl FnMut(Object<B>)) {
        retire(Object::Program(self.program));
        retire(Object::Blend(self.blend));
        retire(Object::DepthStencil(self.depth_stencil));
        retire(Object::Raster(self.raster));
        retire(Object::VertexLayout(self.vertex_layout));
    }
}

/// The format a window shows a picture of `format` in.
fn window_format<B: Gpu>(backend: &B, format: Format) -> Option<Format> {
    [format, Format::Bgra8Unorm, Format::Rgba8Unorm]
        .into_iter()
        .find(|f| backend.caps().formats.uses[*f as usize].contains(FormatUse::PRESENT))
}

/// Shows one level and layer of `resource` in the window the frontend names `handle`, after the open
/// pass; `copy` is the context's own copy, made at its first frame.
#[allow(
    clippy::too_many_arguments,
    reason = "Gallium's flush_frontbuffer and the context's state"
)]
pub fn show<B: HostWindows>(
    backend: &mut B,
    tracker: &mut PassTracker<B>,
    windows: &mut Windows<B>,
    copy: &mut Option<Copy<B>>,
    resource: &Resource<B>,
    level: u32,
    layer: u32,
    handle: u64,
) -> Result<(), String> {
    tracker.close(backend).map_err(|e| format!("{e:?}"))?;
    let (texture, desc) = resource.texture().ok_or("a buffer shown as a frame")?;
    let format = resource
        .format()
        .ok_or("a frame of a format the device lacks")?;
    let shown = window_format(backend, format).ok_or("no format the window shows")?;
    let (width, height) = ((desc.width >> level).max(1), (desc.height >> level).max(1));
    let key = handle;
    if !windows.shown.contains_key(&key) {
        let id = windows.shown.len() as u32;
        // The handle is the host's name of the window, never dereferenced here.
        if !backend.add_window_of(id, std::ptr::without_provenance_mut(handle as usize)) {
            return Err("a window the back end cannot present to".into());
        }
        let surface = backend.create_surface(id).map_err(|e| format!("{e:?}"))?;
        windows.shown.insert(
            key,
            Window {
                surface,
                configured: None,
            },
        );
    }
    let window = windows.shown.get_mut(&key).ok_or("the window")?;
    if window.configured != Some((width, height, shown)) {
        backend
            .configure_surface(&window.surface, shown, width, height, false)
            .map_err(|e| format!("{e:?}"))?;
        window.configured = Some((width, height, shown));
    }
    if copy.is_none() {
        *copy = Some(Copy::new(backend).map_err(|e| format!("{e:?}"))?);
    }
    let copy = copy.as_ref().ok_or("the copy")?;
    let target = backend
        .current_texture(&window.surface)
        .map_err(|e| format!("{e:?}"))?;
    let picture = backend
        .create_view(
            texture,
            &TextureViewDesc {
                format,
                dimension: wcontainers_gpu::resource::ViewDimension::D2,
                base_mip: level,
                mip_count: 1,
                base_layer: layer,
                layer_count: 1,
                stencil: false,
            },
        )
        .map_err(|e| format!("{e:?}"))?;
    let set = backend
        .create_binding_set(&[BindingEntry {
            binding: SLOT_KINDS[SlotKind::Texture as usize].first_binding,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&picture),
        }])
        .map_err(|e| format!("{e:?}"))?;
    let mut colors = [const { None }; MAX_COLOR_TARGETS];
    colors[0] = Some(ColorAttachment {
        view: &target,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::DontCare,
        store: StoreOp::Store,
    });
    backend.begin_pass(&PassDesc {
        colors,
        depth: None,
        empty: None,
        occlusion: None,
    });
    backend.draw(&DrawCall {
        program: &copy.program,
        blend: &copy.blend,
        depth_stencil: &copy.depth_stencil,
        raster: &copy.raster,
        vertex_layout: &copy.vertex_layout,
        bindings: [Some(&set), None, None, None],
        vertex_buffers: &[],
        index: None,
        topology: Topology::TriangleList,
        restart: false,
        viewports: &[Viewport {
            x: 0f32.to_bits(),
            y: 0f32.to_bits(),
            width: (width as f32).to_bits(),
            height: (height as f32).to_bits(),
            min_depth: 0f32.to_bits(),
            max_depth: 1f32.to_bits(),
        }],
        scissors: &[ScissorRect {
            x: 0,
            y: 0,
            width,
            height,
        }],
        blend_constant: Default::default(),
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: COPY_VERTICES,
            first_instance: 0,
            instances: 1,
        },
    });
    backend.end_pass();
    backend.destroy(Object::BindingSet(set));
    backend.destroy(Object::TextureView(picture));
    let shown = backend
        .present(&window.surface)
        .map_err(|e| format!("{e:?}"));
    backend.destroy(Object::TextureView(target));
    shown
}
