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
use crate::passing::Passing;
use crate::resources::Resource;
use crate::states::Retired;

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
    /// What it makes for good is `passing`'s until all of it is made.
    fn new(
        backend: &mut B,
        retired: &Retired<B>,
    ) -> Result<Copy<B>, wcontainers_gpu::error::GpuError> {
        let (mut passing, mut made) = (Passing::new(retired), Passing::new(retired));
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
        let mut shader = |entry, stage| {
            let shader = backend.create_shader(&ShaderModule::from_wgsl(&source, entry, stage)?)?;
            Ok::<_, wcontainers_gpu::error::GpuError>(passing.keep(shader, Object::Shader))
        };
        let vertex = shader(VERTEX_ENTRY, ShaderStage::Vertex)?;
        let fragment = shader(FRAGMENT_ENTRY, ShaderStage::Fragment)?;
        let program = backend.create_program(&Program::Render {
            vertex: &vertex,
            fragment: Some(&fragment),
        })?;
        passing.give_back(backend);
        let program = made.keep(program, Object::Program);
        let blend = backend.create_blend(&BlendDesc {
            targets: [RenderTargetBlend {
                blend: None,
                writes: ColorWrites::all(),
            }; MAX_COLOR_TARGETS],
            same_for_all: true,
            alpha_to_coverage: false,
            logic_op: None,
        })?;
        let blend = made.keep(blend, Object::Blend);
        let depth_stencil = backend.create_depth_stencil(&DepthStencilDesc {
            depth_compare: None,
            depth_write: false,
            stencil: None,
            stencil_read_mask: [u8::MAX; 2],
            stencil_write_mask: [u8::MAX; 2],
            depth_bounds: None,
        })?;
        let depth_stencil = made.keep(depth_stencil, Object::DepthStencil);
        let raster = backend.create_raster(&RasterDesc {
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
        })?;
        let raster = made.keep(raster, Object::Raster);
        let vertex_layout = backend.create_vertex_layout(&VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        })?;
        made.leave();
        Ok(Copy {
            program,
            blend,
            depth_stencil,
            raster,
            vertex_layout,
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

/// One level and layer of `resource` to be shown in the window the frontend names `handle`.
pub struct Frame<'a, B: Gpu> {
    pub resource: &'a Resource<B>,
    pub level: u32,
    pub layer: u32,
    pub handle: u64,
}

/// Shows `frame` in its window, after the open pass; `copy` is the context's own copy, made at its
/// first frame.
pub fn show<B: HostWindows>(
    backend: &mut B,
    tracker: &mut PassTracker<B>,
    windows: &mut Windows<B>,
    copy: &mut Option<Copy<B>>,
    frame: &Frame<'_, B>,
    retired: &Retired<B>,
) -> Result<(), String> {
    let &Frame {
        resource,
        level,
        layer,
        handle: key,
    } = frame;
    let mut passing = Passing::new(retired);
    tracker.close(backend).map_err(|e| format!("{e:?}"))?;
    let (texture, desc) = resource.texture().ok_or("a buffer shown as a frame")?;
    let format = resource
        .format()
        .ok_or("a frame of a format the device lacks")?;
    let shown = window_format(backend, format).ok_or("no format the window shows")?;
    let (width, height) = ((desc.width >> level).max(1), (desc.height >> level).max(1));
    if !windows.shown.contains_key(&key) {
        let id = windows.shown.len() as u32;
        // The handle is the host's name of the window, never dereferenced here.
        if !backend.add_window_of(id, std::ptr::without_provenance_mut(key as usize)) {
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
        *copy = Some(Copy::new(backend, retired).map_err(|e| format!("{e:?}"))?);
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
    let picture = passing.keep(picture, Object::TextureView);
    let set = backend
        .create_binding_set(&[BindingEntry {
            binding: SLOT_KINDS[SlotKind::Texture as usize].first_binding,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Texture(&picture),
        }])
        .map_err(|e| format!("{e:?}"))?;
    let set = passing.keep(set, Object::BindingSet);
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
        viewports: &[Viewport::full(width, height)],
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
    let shown = backend.present(&window.surface);
    passing.give_back(backend);
    shown.map_err(|e| format!("{e:?}"))
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use wcontainers_gallium::{Gallium, GalliumContext, values};
    use wcontainers_gpu::StandaloneGpu;
    use wcontainers_gpu::error::DeviceStatus;
    use wcontainers_gpu_recording::{Recorder, RecorderConfig};

    use super::*;
    use crate::driver::tests::context;
    use crate::driver::{Driver, DriverContext};
    use crate::pipe::*;
    use crate::resources::tests::{Device, pipe_box, template_of};

    type Held = Arc<Resource<Recorder>>;
    type Shown = (u32, Format, [u32; 2], Vec<u8>);

    /// A device whose windows show the formats `presents` alone.
    fn presenting(presents: &[Format]) -> Device {
        let mut device = Device::new();
        let mut caps = device.backend.caps().clone();
        for (at, uses) in caps.formats.uses.iter_mut().enumerate() {
            let shown = presents.iter().any(|f| *f as usize == at);
            uses.set(FormatUse::PRESENT, shown);
        }
        let Ok(backend) = StandaloneGpu::new(RecorderConfig { caps: Some(caps) });
        device.backend = backend;
        device
    }

    /// The bytes of texel `n` of `level` and `layer`, told apart from every other.
    fn texel(level: u32, layer: u32, n: u32) -> [u8; 4] {
        [20 * level + 1, 30 * layer + 2, 10 * n + 3, 255].map(|v| v as u8)
    }

    fn part(level: u32, layer: u32, texels: u32) -> Vec<u8> {
        (0..texels).flat_map(|n| texel(level, layer, n)).collect()
    }

    /// A picture of 4 by 2 texels, two levels and three layers.
    fn picture(driver: &Driver<Recorder>, context: &DriverContext<Recorder>) -> Held {
        let mut template = template_of(
            PIPE_TEXTURE_2D_ARRAY,
            [4, 2, 3],
            2,
            PIPE_FORMAT_R8G8B8A8_UNORM,
        );
        template.bind = PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW;
        let made = Arc::new(driver.resource_create(&template).expect("a texture"));
        let usage = values::MapFlags(PIPE_MAP_WRITE);
        for level in 0..2 {
            let [w, h] = [4 >> level, 2 >> level];
            for layer in 0..3 {
                let texels = part(level, layer, w * h);
                let area = pipe_box([0, 0, layer, w, h, 1]);
                context.texture_subdata(&made, level, usage, &area, &texels, 4 * w, 0);
            }
        }
        made
    }

    fn shown(driver: &Driver<Recorder>) -> Vec<Shown> {
        let backend = driver.backend();
        let frames = backend.shown();
        frames
            .map(|(window, format, size, texels)| (window, format, size, texels.to_vec()))
            .collect()
    }

    /// Each frame is the level and layer named, in the window its handle names, one window a handle whichever is shown first
    /// and last, at the size of that level.
    #[test]
    fn a_frame_is_shown_in_its_own_window() {
        let own = Format::Rgba8Unorm;
        let (driver, context) = context(presenting(&[own]));
        let held = picture(&driver, &context);
        let mut want = Vec::new();
        for (level, layer, handle, window) in [
            (0, 2, 7, 0),
            (1, 1, 9, 1),
            (0, 0, 7, 0),
            (1, 2, 7, 0),
            (1, 2, 7, 0),
            (0, 1, 9, 1),
        ] {
            driver.flush_frontbuffer(Some(&context), &held, level, layer, handle, None);
            let size = [4 >> level, 2 >> level];
            let texels = part(level, layer, size[0] * size[1]);
            want.push((window, own, size, texels));
        }
        assert_eq!(shown(&driver), want);
        assert_eq!(driver.backend().status(), DeviceStatus::Ok);
        assert_eq!(driver.backend().violations(), [""; 0]);
    }

    /// A picture of a format its window does not show is shown in the first of two that it does, each channel where it was; in
    /// none where the window shows neither. What was drawn before the frame is in it.
    #[test]
    fn a_frame_is_shown_in_a_format_of_its_window() {
        let [own, turned] = [Format::Rgba8Unorm, Format::Bgra8Unorm];
        for (presents, format) in [
            (vec![own, turned], Some(own)),
            (vec![turned], Some(turned)),
            (vec![Format::Rgba16Float], None),
        ] {
            let (driver, context) = context(presenting(&presents));
            let held = picture(&driver, &context);
            crate::driver::tests::cleared(&context, &held, [0.2, 0.4, 0.6, 1.0]);
            driver.flush_frontbuffer(Some(&context), &held, 0, 0, 3, None);
            let texel = if format == Some(turned) {
                [153, 102, 51, 255]
            } else {
                [51, 102, 153, 255]
            };
            let want: Vec<Shown> = format
                .map(|format| (0, format, [4, 2], texel.repeat(8)))
                .into_iter()
                .collect();
            assert_eq!(shown(&driver), want, "{presents:?}");
            assert_eq!(driver.backend().status(), DeviceStatus::Ok);
        }
    }

    /// A frame of no context, of a buffer or for a window there is none of is not shown, and takes no window's number.
    #[test]
    fn a_frame_that_cannot_be_shown_leaves_the_next() {
        let mut device = presenting(&[Format::Rgba8Unorm]);
        let buffer = Arc::new(device.buffer(&[1; 64]));
        let (driver, context) = context(device);
        let held = picture(&driver, &context);
        driver.flush_frontbuffer(None, &held, 0, 0, 7, None);
        driver.flush_frontbuffer(Some(&context), &buffer, 0, 0, 7, None);
        driver.flush_frontbuffer(Some(&context), &held, 0, 0, 0, None);
        assert_eq!(shown(&driver), []);
        driver.flush_frontbuffer(Some(&context), &held, 1, 1, 7, None);
        let texels = part(1, 1, 2);
        assert_eq!(shown(&driver), [(0, Format::Rgba8Unorm, [2, 1], texels)]);
        assert_eq!(driver.backend().status(), DeviceStatus::Ok);
    }
}
