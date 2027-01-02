//! Draws, dispatches and blits through the Gallium trait, over the recording device: programs from
//! Mesa's own GLSL compiler, state as st/mesa sets it, and each picture stated texel by texel from
//! OpenGL's rules.

use super::*;
use crate::resources::tests::{pipe_box, template_of};
use wcontainers_gallium::{
    BlitInfoDst, BlitInfoSrc, DrawInfoIndex, ImageViewU, ImageViewUBuf, ImageViewUTex, Reference,
    RtBlendState, StencilState, StreamOutput, StreamOutputInfo, Tex2dFromBuf, VertexBufferBuffer,
};
use wcontainers_gpu::StandaloneGpu;
use wcontainers_gpu::resource::{Extent, ReadSource, TextureRegion};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};
use wcontainers_gpu_trace::{Replay, Traced, TracedConfig};
use wcontainers_gpu_webgpu::{WebGpu, WebGpuConfig};

type Held<B> = Arc<Resource<B>>;

/// A side of the square pictures drawn here.
const SIDE: u32 = 4;

/// A context, its device and the states a draw needs that tests do not name.
struct Gl<B: HostWindows> {
    driver: Driver<B>,
    context: DriverContext<B>,
}

/// Runs each test of the first list on the recording device and on WebGPU, which needs a GPU, or
/// lavapipe where the Vulkan loader names it alone; and of the second on WebGPU: the recorder has no
/// storage textures and runs none of the stage helper's programs. Each of a third list is a test of those whose uses of what it
/// makes are checked too ([`used_as_made`]).
macro_rules! on_each_device {
    ($($name:ident)*; $($alone:ident)* $(; $($used:ident)*)?) => {
        mod recorder {
            $(#[test] fn $name() {
                super::given_back(super::recorder(), |gl| {
                    super::$name(gl);
                    super::keys_are_of_their_modules(gl);
                });
            })*
        }
        mod webgpu {
            $(#[test] fn $name() { super::given_back(super::webgpu(), super::$name); })*
            $(#[test] fn $alone() { super::given_back(super::webgpu(), super::$alone); })*
        }
        $(mod uses {
            $(#[test] fn $used() { super::used_as_made(stringify!($used), super::$used); })*
        })?
    };
}

/// Runs `test` on a context of `device`, which holds again what it held before once that context
/// and what the test made are gone.
fn given_back<B: StandaloneGpu>(device: Traced<B>, test: fn(&Gl<Traced<B>>))
where
    Traced<B>: HostWindows,
{
    let driver = Driver::new(device, CString::new("a device").expect("a name"));
    let before = driver.shared.backend().held();
    let context = driver.context_create(0, 0).expect("a context");
    let gl = Gl::new((driver, context));
    test(&gl);
    gl.context.destroy();
    let left = gl.driver.shared.backend().held();
    assert_eq!(left, before, "objects held before and after");
    gl.driver.destroy();
}

/// Each module the driver made has a key no other has: a back end keeps what it makes of one by it.
fn keys_are_of_their_modules(gl: &Gl<Traced<Recorder>>) {
    let backend = gl.driver.shared.backend();
    let mut texts = std::collections::HashMap::new();
    for shader in backend.inner().shaders() {
        let text = format!("{:?}", shader.module);
        let own = texts.entry(shader.key).or_insert_with(|| text.clone());
        assert!(*own == text, "two modules of one key: {own} and {text}");
    }
}

/// Runs `test` on WebGPU, which does not check what a buffer or a texture was made for, and its calls again on the recorder, which
/// does: each is used as it was made to be, by the stages it is bound for. What else the recorder says of them is not asked.
fn used_as_made(name: &str, test: fn(&Gl<Traced<WebGpu>>)) {
    let file = format!("wcontainers-opengl-{}-{name}", std::process::id());
    let file = std::env::temp_dir().join(file);
    let config = TracedConfig {
        inner: WEBGPU,
        file: Some(file.clone()),
    };
    let device: Traced<WebGpu> = StandaloneGpu::new(config).expect("a device");
    let mut caps = device.caps().clone();
    given_back(device, test);
    let calls = std::fs::read(&file).expect("the calls");
    std::fs::remove_file(&file).expect("the calls' file");
    // The programs' own work is another test's.
    caps.limits.max_dispatch = 0;
    let config = RecorderConfig { caps: Some(caps) };
    let mut recorder: Recorder = StandaloneGpu::new(config).expect("a recorder");
    let mut replay = Replay::new(calls);
    let mut said = Vec::new();
    while let Some(frame) = replay.frame(&mut recorder, None, &mut |_, _| {}) {
        said.extend(frame.expect("the calls are read back").failures);
    }
    said.extend_from_slice(recorder.violations());
    let of = |what: &&String| {
        let misuses = [
            " made without ",
            " of a buffer without ",
            " of a texture without ",
            " does not fit its texture",
            " leaves that stage out",
        ];
        misuses.iter().any(|misuse| what.contains(misuse))
    };
    let misused: Vec<_> = said.iter().filter(of).collect();
    assert_eq!(misused, [""; 0], "of {} said", said.len());
}

/// The recording device, counting its objects.
fn recorder() -> Traced<Recorder> {
    traced(RecorderConfig { caps: None })
}

const WEBGPU: WebGpuConfig = WebGpuConfig {
    backends: wgpu::Backends::VULKAN,
    lavapipe: true,
    software: false,
    required: wgpu::Features::empty(),
    without: wgpu::Features::empty(),
};

fn webgpu() -> Traced<WebGpu> {
    traced(WEBGPU)
}

fn traced<B: StandaloneGpu>(inner: B::Config) -> Traced<B>
where
    B::NewError: std::fmt::Debug,
{
    StandaloneGpu::new(TracedConfig { inner, file: None }).expect("a device")
}

/// A device that tells how many objects made on it are not yet given back, and may be slow to read back.
trait Counted: HostWindows {
    fn held_objects(&self) -> usize;
    /// Tells of each read back and each fence as pending from now on, or as it is.
    fn withhold(&mut self, withheld: bool);
    /// Refuses what is asked for past the next `calls`, or nothing where none; gives how many the calls before let through.
    fn refuse_after(&mut self, calls: Option<u32>) -> Option<u32>;
}

impl<B: Gpu> Counted for Traced<B> {
    fn held_objects(&self) -> usize {
        self.held()
    }

    fn withhold(&mut self, withheld: bool) {
        Traced::withhold(self, withheld);
    }

    fn refuse_after(&mut self, calls: Option<u32>) -> Option<u32> {
        Traced::refuse_after(self, calls)
    }
}

/// The windows of the test, which the recorder shows and WebGPU, given none, does not.
impl<B: Gpu> HostWindows for Traced<B> {
    crate::driver::tests::windows_of_the_test!();
}

on_each_device! {
    each_primitive_covers_its_squares_however_it_is_called
    a_draw_reads_its_streams_constants_and_textures
    a_blit_draws_its_box_from_the_texels_under_it
    a_blit_takes_depth_and_stencil;
    a_geometry_program_makes_what_is_drawn_and_counted
    a_dispatch_reads_and_writes_what_is_bound
}

mod apart;
mod blits;
mod called;
mod contexts;
mod counts;
mod devices;
mod distances;
mod each;
mod edges;
mod held;
mod kept;
mod kinds;
mod language;
mod lives;
mod met;
mod operations;
mod primitives;
mod rare;
mod refused;
mod routes;
mod seen;
mod series;
mod settings;
mod shapes;
mod short;
mod squares;
mod staged;
mod stages;
mod storage;
mod streamed;
mod told;
mod turns;
mod ways;

/// The source of a program's stages: vertex, fragment, geometry, control, evaluation and compute.
#[derive(Default)]
struct Sources<'s> {
    vertex: Option<&'s str>,
    fragment: Option<&'s str>,
    compute: Option<&'s str>,
    geometry: Option<&'s str>,
    control: Option<&'s str>,
    evaluation: Option<&'s str>,
}

const NO_OUTPUT: StreamOutput = StreamOutput {
    register_index: 0,
    start_component: 0,
    num_components: 0,
    output_buffer: 0,
    dst_offset: 0,
    stream: 0,
};

/// A state streaming nothing.
fn plain_program() -> ShaderState {
    ShaderState {
        stream_output: StreamOutputInfo {
            num_outputs: 0,
            stride: [0; 4],
            output: [NO_OUTPUT; 128],
        },
        report_compile_error: false,
    }
}

impl<B: HostWindows> Gl<B> {
    fn new((driver, context): (Driver<B>, DriverContext<B>)) -> Gl<B> {
        let gl = Gl { driver, context };
        gl.blend(0xf, false);
        gl.depth_stencil(None, None);
        gl.raster(false);
        let half = SIDE as f32 / 2.0;
        gl.context.set_viewport_states(
            0,
            &[ViewportState {
                scale: [half, half, 0.5],
                translate: [half, half, 0.5],
                swizzle_x: values::ViewportSwizzle(0),
                swizzle_y: values::ViewportSwizzle(2),
                swizzle_z: values::ViewportSwizzle(4),
                swizzle_w: values::ViewportSwizzle(6),
            }],
        );
        gl
    }

    /// Binds a blend writing the channels `mask` of every target, added to what it holds where `adds`.
    fn blend(&self, mask: u32, adds: bool) {
        self.blend_of(|state| {
            for rt in &mut state.rt {
                (rt.colormask, rt.blend_enable) = (mask, adds.into());
            }
        });
    }

    /// Binds a blend that adds what is drawn to what every target holds, once turned on, changed by `change`.
    fn blend_of(&self, change: impl FnOnce(&mut BlendState)) {
        let one = values::Blendfactor(PIPE_BLENDFACTOR_ONE);
        let rt = RtBlendState {
            blend_enable: 0,
            rgb_func: PIPE_BLEND_ADD,
            rgb_src_factor: one,
            rgb_dst_factor: one,
            alpha_func: PIPE_BLEND_ADD,
            alpha_src_factor: one,
            alpha_dst_factor: one,
            colormask: PIPE_MASK_RGBA,
        };
        let mut state = BlendState {
            independent_blend_enable: 0,
            logicop_enable: 0,
            logicop_func: values::Logicop(0),
            dither: 0,
            alpha_to_coverage: 0,
            alpha_to_coverage_dither: 0,
            alpha_to_one: 0,
            max_rt: 0,
            advanced_blend_func: 0,
            blend_coherent: 0,
            is_yuv: 0,
            rt: [rt; 8],
        };
        change(&mut state);
        let made = self.context.create_blend_state(&state).expect("a blend");
        self.context.bind_blend_state(Some(&made));
    }

    /// Binds a depth test by `depth` that writes, and a stencil test by `stencil` replacing it.
    fn depth_stencil(&self, depth: Option<u32>, stencil: Option<u32>) {
        self.depth_stencil_of(depth, stencil, |_| {});
    }

    /// The same, changed by `change`.
    fn depth_stencil_of(
        &self,
        depth: Option<u32>,
        stencil: Option<u32>,
        change: impl FnOnce(&mut DepthStencilAlphaState),
    ) {
        let func = |f: Option<u32>| values::CompareFunc(f.unwrap_or(PIPE_FUNC_ALWAYS));
        let face = StencilState {
            enabled: stencil.is_some().into(),
            func: func(stencil),
            fail_op: values::StencilOp(PIPE_STENCIL_OP_KEEP),
            zpass_op: values::StencilOp(PIPE_STENCIL_OP_REPLACE),
            zfail_op: values::StencilOp(PIPE_STENCIL_OP_KEEP),
            valuemask: 0xff,
            writemask: 0xff,
        };
        let mut state = DepthStencilAlphaState {
            stencil: [face; 2],
            alpha_enabled: 0,
            alpha_func: func(None),
            depth_enabled: depth.is_some().into(),
            depth_writemask: 1,
            depth_func: func(depth),
            depth_bounds_test: 0,
            alpha_ref_value: 0.0,
            depth_bounds_min: 0.0,
            depth_bounds_max: 1.0,
        };
        change(&mut state);
        let made = self.context.create_depth_stencil_alpha_state(&state);
        let made = made.expect("a depth and stencil state");
        self.context.bind_depth_stencil_alpha_state(Some(&made));
    }

    fn raster(&self, scissor: bool) {
        self.raster_of(|state| state.scissor = scissor.into());
    }

    /// Binds a rasterizer state that fills every triangle, changed by `change`.
    fn raster_of(&self, change: impl FnOnce(&mut RasterizerState)) {
        let made = self.raster_made(change).expect("a rasterizer state");
        self.context.bind_rasterizer_state(Some(&made));
    }

    /// Asks for such a state, which there is none of.
    fn raster_of_none(&self, change: impl FnOnce(&mut RasterizerState)) {
        assert!(self.raster_made(change).is_none());
    }

    fn raster_made(&self, change: impl FnOnce(&mut RasterizerState)) -> Option<Arc<Raster<B>>> {
        let mut state = RasterizerState {
            flatshade: 0,
            light_twoside: 0,
            clamp_vertex_color: 0,
            clamp_fragment_color: 0,
            front_ccw: 1,
            cull_face: PIPE_FACE_NONE,
            fill_front: PIPE_POLYGON_MODE_FILL,
            fill_back: PIPE_POLYGON_MODE_FILL,
            offset_point: 0,
            offset_line: 0,
            offset_tri: 0,
            scissor: 0,
            poly_smooth: 0,
            poly_stipple_enable: 0,
            point_smooth: 0,
            sprite_coord_mode: values::SpriteCoordMode(0),
            point_quad_rasterization: 0,
            point_line_tri_clip: 0,
            point_size_per_vertex: 0,
            multisample: 0,
            no_ms_sample_mask_out: 0,
            force_persample_interp: 0,
            line_smooth: 0,
            line_stipple_enable: 0,
            line_last_pixel: 0,
            line_rectangular: 0,
            conservative_raster_mode: values::ConservativeRasterMode(0),
            flatshade_first: 0,
            half_pixel_center: 1,
            bottom_edge_rule: 0,
            subpixel_precision_x: 0,
            subpixel_precision_y: 0,
            rasterizer_discard: 0,
            rasterization_stream: 0,
            tile_raster_order_fixed: 0,
            tile_raster_order_increasing_x: 0,
            tile_raster_order_increasing_y: 0,
            depth_clip_near: 1,
            depth_clip_far: 1,
            depth_clamp: 0,
            clip_halfz: 0,
            offset_units_unscaled: 0,
            unclamped_fragment_depth_values: 0,
            clip_plane_enable: 0,
            representative_fragment_test: 0,
            line_stipple_factor: 0,
            line_stipple_pattern: 0,
            sprite_coord_enable: 0,
            line_width: 1.0,
            point_size: 1.0,
            offset_units: 0.0,
            offset_scale: 0.0,
            offset_clamp: 0.0,
            conservative_raster_dilate: 0.0,
        };
        change(&mut state);
        self.context.create_rasterizer_state(&state)
    }

    /// Binds the programs of `sources`, compiled and linked as one by Mesa.
    fn program(&self, sources: &Sources<'_>) {
        let owned = [
            sources.vertex,
            sources.fragment,
            sources.compute,
            sources.geometry,
            sources.control,
            sources.evaluation,
        ]
        .map(|source| source.map(|text| CString::new(text).expect("a source")));
        let made = <Bridge as MesaCompiler>::new()
            .glsl_to_nir(owned.each_ref().map(|s| s.as_deref()))
            .unwrap_or_else(|log| panic!("{}", String::from_utf8_lossy(&log)));
        let (c, state) = (&self.context, plain_program());
        if let Some(vertex) = made.vertex {
            c.bind_vs_state(c.create_vs_state(vertex, &state).as_ref());
        }
        if let Some(fragment) = made.fragment {
            c.bind_fs_state(c.create_fs_state(fragment, &state).as_ref());
        }
        let geometry = made.geometry.and_then(|g| c.create_gs_state(g, &state));
        c.bind_gs_state(geometry.as_ref());
        let control = made
            .tess_control
            .and_then(|t| c.create_tcs_state(t, &state));
        c.bind_tcs_state(control.as_ref());
        let evaluation = made
            .tess_evaluation
            .and_then(|t| c.create_tes_state(t, &state));
        c.bind_tes_state(evaluation.as_ref());
        if let Some(compute) = made.compute {
            let state = ComputeState {
                static_shared_mem: 0,
            };
            c.bind_compute_state(c.create_compute_state(compute, &state).as_ref());
        }
    }

    fn buffer(&self, data: &[u8]) -> Held<B> {
        let mut template = template_of(
            PIPE_BUFFER,
            [data.len() as u32, 1, 1],
            1,
            PIPE_FORMAT_R8_UNORM,
        );
        template.bind = PIPE_BIND_VERTEX_BUFFER | PIPE_BIND_INDEX_BUFFER | PIPE_BIND_SHADER_BUFFER;
        let made = Arc::new(self.driver.resource_create(&template).expect("a buffer"));
        let usage = values::MapFlags(PIPE_MAP_WRITE);
        self.context.buffer_subdata(&made, usage, 0, data);
        made
    }

    /// A texture of `format`, its size, its layers or depth last, its levels and samples.
    fn texture(
        &self,
        target: u32,
        format: u32,
        size: [u32; 3],
        levels: u8,
        samples: u8,
    ) -> Held<B> {
        let mut template = template_of(target, size, levels, format);
        (template.nr_samples, template.nr_storage_samples) = (samples, samples);
        template.bind = PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW;
        Arc::new(self.driver.resource_create(&template).expect("a texture"))
    }

    /// Writes one level's box of `texture`, rows of `row` bytes.
    fn write(&self, texture: &Held<B>, level: u32, area: [u32; 6], data: &[u8], row: u32) {
        let usage = values::MapFlags(PIPE_MAP_WRITE);
        let layer = u64::from(row * area[4]);
        self.context
            .texture_subdata(texture, level, usage, &pipe_box(area), data, row, layer);
    }

    /// The texels of one level and layer (or slice) of `texture`, `bytes` each.
    fn texels(&self, texture: &Held<B>, level: u32, layer: u32, bytes: u32) -> Vec<u8> {
        self.aspect(texture, level, layer, bytes, false)
    }

    fn aspect(&self, texture: &Held<B>, level: u32, z: u32, bytes: u32, stencil: bool) -> Vec<u8> {
        self.context.texture_barrier(0);
        let mut backend = self.driver.shared.backend();
        let (raw, desc) = texture.texture().expect("a texture");
        let [width, height] = [desc.width, desc.height].map(|n| (n >> level).max(1));
        let region = TextureRegion {
            stencil,
            ..views::corner::<B>(raw, desc.dimension, level, [0, 0, z])
        };
        let extent = Extent {
            width,
            height,
            depth_or_layers: 1,
        };
        let mut got = vec![0; (width * height * bytes) as usize];
        backend
            .read_back_now(&ReadSource::Texture { region, extent }, &mut got)
            .expect("read_back_now");
        got
    }

    /// Draws into `colours` and `depth` from now on.
    fn framebuffer(&self, colours: &[&Held<B>], depth: Option<&Held<B>>) {
        let surface = |texture: Option<&Held<B>>| -> Surface<'_, Resource<B>> {
            // The lifetime is the texture's own.
            Surface {
                reference: Reference { count: 0 },
                format: texture.map_or(values::Format(0), |t| t.template.format),
                nr_samples: 0,
                first_layer: 0,
                last_layer: 0,
                level: 0,
                texture: None,
            }
        };
        let mut cbufs = std::array::from_fn(|i| surface(colours.get(i).copied()));
        for (surface, texture) in cbufs.iter_mut().zip(colours) {
            surface.texture = Some(texture);
        }
        let mut zsbuf = surface(depth);
        zsbuf.texture = depth;
        self.context.set_framebuffer_state(&FramebufferState {
            width: SIDE,
            height: SIDE,
            layers: 0,
            samples: 0,
            nr_cbufs: colours.len() as u8,
            pls_enabled: false,
            downscale_cbufs: false,
            _pad: 0,
            viewmask: 0,
            cbufs,
            zsbuf,
            resolve: None,
        });
    }

    fn target(&self) -> Held<B> {
        let made = self.texture(
            PIPE_TEXTURE_2D,
            PIPE_FORMAT_R8G8B8A8_UNORM,
            [SIDE, SIDE, 1],
            1,
            0,
        );
        self.write(&made, 0, [0, 0, 0, SIDE, SIDE, 1], &[0; 64], 4 * SIDE);
        made
    }

    /// Binds the attributes `elements` (stream, offset, format, divisor) of the streams `buffers`, each from an offset
    /// and of a stride.
    fn vertices(&self, buffers: &[(&Held<B>, u32, u32)], elements: &[(u8, u16, u32, u32)]) {
        let elements: Vec<VertexElement> = elements
            .iter()
            .map(|&(stream, src_offset, format, divisor)| VertexElement {
                src_offset,
                vertex_buffer_index: stream,
                dual_slot: false,
                src_format: format as u8,
                src_stride: buffers[usize::from(stream)].2,
                instance_divisor: divisor,
            })
            .collect();
        let made = self.context.create_vertex_elements_state(&elements);
        self.context
            .bind_vertex_elements_state(Some(&made.expect("vertex elements")));
        let bound: Vec<_> = buffers
            .iter()
            .map(|(buffer, buffer_offset, _)| VertexBuffer {
                is_user_buffer: false,
                buffer_offset: *buffer_offset,
                buffer: VertexBufferBuffer {
                    resource: Some(*buffer),
                },
            })
            .collect();
        self.context.set_vertex_buffers(&bound);
    }

    fn draw(&self, info: &DrawInfo<'_, Resource<B>>, ranges: &[(u32, u32, i32)]) {
        let ranges: Vec<_> = ranges
            .iter()
            .map(|&(start, count, index_bias)| DrawStartCountBias {
                start,
                count,
                index_bias,
            })
            .collect();
        self.context.draw_vbo(info, 0, None, &ranges);
    }

    /// A new query of `kind`, running.
    fn begun(&self, kind: values::QueryType) -> ActiveQuery<B> {
        let query = self.context.create_query(kind, 0).expect("a query");
        let begun = self.context.begin_query(query);
        begun.unwrap_or_else(|_| panic!("a query not begun"))
    }

    fn ended(&self, query: ActiveQuery<B>) -> Query<B> {
        let ended = self.context.end_query(query);
        ended.unwrap_or_else(|_| panic!("a query not ended"))
    }

    /// The result of an ended query, waited for.
    fn result(&self, query: &Query<B>) -> u64 {
        let mut bytes = [0; 8];
        assert!(self.context.get_query_result(query, true, &mut bytes));
        u64::from_le_bytes(bytes)
    }

    /// What a query of `kind` answers for `draw`.
    fn counted(&self, kind: values::QueryType, draw: impl FnOnce()) -> u64 {
        let query = self.begun(kind);
        draw();
        let query = self.ended(query);
        let result = self.result(&query);
        self.context.destroy_query(query);
        result
    }

    fn ok(&self) {
        let status = self.driver.shared.backend().status();
        assert_eq!(status, DeviceStatus::Ok);
        // Another context's refused call, of a test beside this one, is reported as unknown.
        let reset = self.context.get_device_reset_status();
        let own = [PIPE_NO_RESET, PIPE_UNKNOWN_CONTEXT_RESET].map(values::ResetStatus);
        assert!(own.contains(&reset), "a call was refused");
    }
}

/// A draw of `mode` without indices, once.
fn drawn<'a, B: Gpu>(mode: values::MesaPrim) -> DrawInfo<'a, Resource<B>> {
    DrawInfo {
        mode,
        index_size: 0,
        primitive_restart: false,
        has_user_indices: false,
        index_bounds_valid: false,
        increment_draw_id: false,
        index_bias_varies: false,
        was_line_loop: false,
        _pad: 0,
        start_instance: 0,
        instance_count: 1,
        restart_index: 0,
        index: DrawInfoIndex {
            resource: None,
            user: None,
        },
        min_index: 0,
        max_index: u32::MAX,
    }
}

fn floats(v: &[f32]) -> Vec<u8> {
    v.iter().flat_map(|f| f.to_le_bytes()).collect()
}

/// The corners of the unit squares of a 4 by 4 picture, five a side, as clip space places them: vertex `x + 5 y`.
fn corners() -> Vec<u8> {
    let at = |n: u32| n as f32 / 2.0 - 1.0;
    let corners = (0..5).flat_map(|y| (0..5).map(move |x| [at(x), at(y)]));
    corners.flat_map(|corner| floats(&corner)).collect()
}

/// A picture of 4 by 4 texels: `texel` where a letter of `rows` is `#`, and zeros elsewhere.
fn picture(rows: [&str; 4], texel: [u8; 4]) -> Vec<u8> {
    let letters = rows.iter().flat_map(|row| row.chars());
    letters
        .flat_map(|c| if c == '#' { texel } else { [0; 4] })
        .collect()
}

const PLACED: &str = "#version 330
layout(location = 0) in vec2 at;
void main() { gl_Position = vec4(at, 0.0, 1.0); }";
const WHITE: &str = "#version 330
layout(location = 0) out vec4 colour;
void main() { colour = vec4(1.0); }";

/// Every primitive OpenGL draws triangles as covers its squares from vertices, from indices of each width in a buffer or in
/// the program's memory, restarting at the index the call names, one of many or the largest of its width, and from arguments in a
/// buffer.
fn each_primitive_covers_its_squares_however_it_is_called<B: HostWindows>(gl: &Gl<B>) {
    use values::MesaPrim as P;
    let (places, target) = (gl.buffer(&corners()), gl.target());
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    gl.blend(0xf, false);
    let v = |x: u32, y: u32| x + 5 * y;
    let square = |x, y| [v(x, y), v(x + 1, y), v(x, y + 1), v(x + 1, y + 1)];
    let cut = 77;
    // Two squares apart, as each primitive names their corners; a fan goes round.
    let strips = [&square(3, 0)[..], &[cut], &square(2, 3)].concat();
    let round = |[a, b, c, d]: [u32; 4]| [a, b, d, c];
    let fans = [&round(square(3, 0))[..], &[cut], &round(square(2, 3))].concat();
    let list = |[a, b, c, d]: [u32; 4]| [a, b, c, c, b, d];
    let lists = [list(square(3, 0)), list(square(2, 3))].concat();
    let two = picture(["...#", "....", "....", "..#."], [255; 4]);
    for (mode, indices, restarts) in [
        (P::MESA_PRIM_TRIANGLES, lists, false),
        (P::MESA_PRIM_TRIANGLE_STRIP, strips, true),
        (P::MESA_PRIM_TRIANGLE_FAN, fans, true),
    ] {
        let sizes = [1u16, 2, 4].into_iter();
        for (size, at) in sizes.flat_map(|size| [(size, cut), (size, u32::MAX)]) {
            let restart_index = at & (u32::MAX >> (32 - 8 * size));
            let named = |i: u32| if i == cut { restart_index } else { i };
            let bytes: Vec<u8> = [99, 99]
                .iter()
                .chain(&indices)
                .flat_map(|i| named(*i).to_le_bytes().into_iter().take(size.into()))
                .collect();
            let held = gl.buffer(&bytes);
            for user in [false, true] {
                gl.write(&target, 0, [0, 0, 0, SIDE, SIDE, 1], &[0; 64], 4 * SIDE);
                let info = DrawInfo {
                    index_size: size,
                    primitive_restart: restarts,
                    restart_index,
                    has_user_indices: user,
                    index: DrawInfoIndex {
                        resource: (!user).then_some(&held),
                        user: user.then_some(&bytes),
                    },
                    ..drawn(mode)
                };
                gl.draw(&info, &[(2, indices.len() as u32, 0)]);
                let got = gl.texels(&target, 0, 0, 4);
                let what =
                    format!("{mode:?}, {size} bytes, cut at {restart_index}, in memory {user}");
                assert_eq!(got, two, "{what}");
            }
        }
    }
    // Arguments of two draws, 24 bytes apart from the fourth: a square of a strip each, from its base vertex.
    gl.write(&target, 0, [0, 0, 0, SIDE, SIDE, 1], &[0; 64], 4 * SIDE);
    let words = [0, 4, 1, 1, 0, 0, 0, 4, 1, 1, v(3, 2), 0];
    let args = gl.buffer(&words.map(u32::to_le_bytes).concat());
    let indices = gl.buffer(
        &[[9].as_slice(), &square(0, 0)]
            .concat()
            .iter()
            .flat_map(|i: &u32| i.to_le_bytes())
            .collect::<Vec<_>>(),
    );
    let info = DrawInfo {
        index_size: 4,
        index: DrawInfoIndex {
            resource: Some(&indices),
            user: None,
        },
        ..drawn(P::MESA_PRIM_TRIANGLE_STRIP)
    };
    let indirect = DrawIndirectInfo {
        offset: 4,
        stride: 24,
        draw_count: 2,
        indirect_draw_count_offset: 0,
        buffer: Some(&args),
        indirect_draw_count: None,
        count_from_stream_output: None,
    };
    gl.context.draw_vbo(&info, 0, Some(&indirect), &[]);
    let got = gl.texels(&target, 0, 0, 4);
    assert_eq!(
        got,
        picture(["#...", "....", "...#", "...."], [255; 4]),
        "indirect"
    );
    gl.ok();
}

/// A draw reads two streams of two attributes, one of them by instance, constants of the program's memory and of a buffer,
/// and two textures through their own levels; it writes two targets, within the scissor.
fn a_draw_reads_its_streams_constants_and_textures<B: HostWindows>(gl: &Gl<B>) {
    let targets = [gl.target(), gl.target()];
    gl.framebuffer(&[&targets[0], &targets[1]], None);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
layout(location = 0) in vec2 at;
layout(location = 1) in vec4 tint;
layout(location = 2) in vec2 moved;
layout(location = 3) in vec4 more;
layout(std140) uniform First { vec4 grown; };
out vec4 c;
void main() { gl_Position = vec4(at * grown.xy + moved, 0.0, 1.0); c = tint + more; }",
        ),
        fragment: Some(
            "#version 330
in vec4 c;
layout(std140) uniform Second { vec4 scale[2]; };
uniform sampler2D one;
uniform sampler2D two;
layout(location = 0) out vec4 a;
layout(location = 1) out vec4 b;
void main() {
    a = c * scale[1];
    b = texelFetch(one, ivec2(0), 1) + texelFetch(two, ivec2(1, 0), 0);
}",
        ),
        ..Sources::default()
    });
    // A square of two pixels a side, twice: at the left and, one down, at the right. Each corner carries a tint after its place.
    let corner = |x: f32, y: f32| [floats(&[x, y]), vec![51, 0, 102, 255]].concat();
    let square = [
        corner(0.0, 0.0),
        corner(1.0, 0.0),
        corner(0.0, 1.0),
        corner(1.0, 1.0),
    ]
    .concat();
    let square = gl.buffer(&[vec![0; 12], square].concat());
    let moved = |x: f32, y: f32, more: u8| [floats(&[x, y]), vec![0, more, 0, 0]].concat();
    let places = gl.buffer(&[moved(-1.0, -1.0, 51), moved(0.0, -0.5, 153)].concat());
    let (pair, unorm) = (PIPE_FORMAT_R32G32_FLOAT, PIPE_FORMAT_R8G8B8A8_UNORM);
    gl.vertices(
        &[(&square, 12, 12), (&places, 0, 12)],
        &[
            (0, 0, pair, 0),
            (0, 8, unorm, 0),
            (1, 0, pair, 1),
            (1, 8, unorm, 1),
        ],
    );
    let grown = floats(&[1.0, 1.0, 0.0, 0.0]);
    let scale = gl.buffer(&floats(
        &[[0.0; 68].as_slice(), &[0.5, 1.0, 1.0, 1.0]].concat(),
    ));
    let constant = |buffer, at: u32, size: usize, bytes| ConstantBuffer {
        buffer,
        buffer_offset: at,
        buffer_size: size as u32,
        user_buffer: bytes,
    };
    let [vertex, fragment] = [
        values::MesaShaderStage::MESA_SHADER_VERTEX,
        values::MesaShaderStage::MESA_SHADER_FRAGMENT,
    ];
    for slot in [0, 1] {
        let bytes = constant(None, 0, grown.len(), Some(grown.as_slice()));
        gl.context.set_constant_buffer(vertex, slot, Some(&bytes));
        let range = constant(Some(&scale), 256, 32, None);
        gl.context.set_constant_buffer(fragment, slot, Some(&range));
    }
    let textures = [30u8, 60].map(|value| {
        let t = gl.texture(PIPE_TEXTURE_2D, unorm, [2, 1, 1], 2, 0);
        gl.write(&t, 0, [0, 0, 0, 2, 1, 1], &[1, 1, 1, 1, value, 0, 0, 0], 8);
        gl.write(&t, 1, [0, 0, 0, 1, 1, 1], &[0, value, 0, 255], 4);
        t
    });
    let seen = textures.each_ref().map(|texture| {
        let template = SamplerViewTemplate {
            format: values::Format(unorm),
            astc_decode_format: 0,
            is_tex2d_from_buf: false,
            target: values::TextureTarget(PIPE_TEXTURE_2D),
            swizzle_r: values::Swizzle(0),
            swizzle_g: values::Swizzle(1),
            swizzle_b: values::Swizzle(2),
            swizzle_a: values::Swizzle(3),
            u: wcontainers_gallium::SamplerViewU {
                tex: wcontainers_gallium::SamplerViewUTex {
                    first_layer: 0,
                    last_layer: 0,
                    first_level: 0,
                    last_level: 1,
                    min_lod_clamp: 0.0,
                },
                buf: wcontainers_gallium::SamplerViewUBuf { offset: 0, size: 0 },
                tex2d_from_buf: Tex2dFromBuf {
                    offset: 0,
                    row_stride: 0,
                    width: 0,
                    height: 0,
                },
            },
        };
        Arc::new(
            gl.context
                .create_sampler_view(texture, &template)
                .expect("a view"),
        )
    });
    let sampler = SamplerState {
        wrap_s: values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_EDGE),
        wrap_t: values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_EDGE),
        wrap_r: values::TexWrap(PIPE_TEX_WRAP_CLAMP_TO_EDGE),
        min_img_filter: values::TexFilter::PIPE_TEX_FILTER_NEAREST,
        min_mip_filter: values::TexMipfilter(PIPE_TEX_MIPFILTER_NEAREST),
        mag_img_filter: values::TexFilter::PIPE_TEX_FILTER_NEAREST,
        compare_mode: values::TexCompare::PIPE_TEX_COMPARE_NONE,
        compare_func: values::CompareFunc(PIPE_FUNC_ALWAYS),
        unnormalized_coords: 0,
        max_anisotropy: 0,
        seamless_cube_map: 0,
        border_color_is_integer: 0,
        reduction_mode: values::TexReductionMode(0),
        pad: 0,
        lod_bias: 0.0,
        min_lod: 0.0,
        max_lod: 1000.0,
        border_color: [0; 4],
        border_color_format: values::Format(0),
    };
    let sampler = gl
        .context
        .create_sampler_state(&sampler)
        .expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler), Some(&sampler)]);
    let views = seen.each_ref().map(Some);
    gl.context
        .set_sampler_views(fragment, 0, 2, 0, Some(&views));
    gl.raster(true);
    gl.context.set_scissor_states(
        0,
        &[ScissorState {
            minx: 1,
            miny: 0,
            maxx: 4,
            maxy: 3,
        }],
    );
    let info = DrawInfo {
        instance_count: 2,
        ..drawn(values::MesaPrim::MESA_PRIM_TRIANGLE_STRIP)
    };
    gl.draw(&info, &[(0, 4, 0)]);
    // Half of 51 red, the instance's green, 102 blue; and level 1 of the first texture beside texel 1 of the second.
    let first = [
        picture([".#..", ".#..", "....", "...."], [26, 51, 102, 255]),
        picture(["....", "..##", "..##", "...."], [26, 153, 102, 255]),
    ];
    let both: Vec<u8> = first[0].iter().zip(&first[1]).map(|(a, b)| a | b).collect();
    let got = gl.texels(&targets[0], 0, 0, 4);
    let near = got.iter().zip(&both).all(|(g, w)| g.abs_diff(*w) < 2);
    assert!(near, "{got:?}, not {both:?}");
    let got = gl.texels(&targets[1], 0, 0, 4);
    assert_eq!(
        got,
        picture([".#..", ".###", "..##", "...."], [60, 30, 0, 255])
    );
    gl.ok();
}

/// A geometry program makes a square of each point, which the stage helper runs; counts of primitives made and of samples passed
/// take what the draws make, and a render condition on a count of none skips a draw.
fn a_geometry_program_makes_what_is_drawn_and_counted<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        geometry: Some(
            "#version 330
layout(points) in;
layout(triangle_strip, max_vertices = 4) out;
void main() {
    for (int i = 0; i < 4; i++) {
        gl_Position = gl_in[0].gl_Position + vec4(0.5 * float(i & 1), 0.5 * float(i >> 1), 0.0, 0.0);
        EmitVertex();
    }
}",
        ),
        ..Sources::default()
    });
    let places = gl.buffer(&corners());
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    use values::QueryType as Q;
    let made = gl.begun(Q::PIPE_QUERY_PRIMITIVES_GENERATED);
    let passed = gl.begun(Q::PIPE_QUERY_OCCLUSION_COUNTER);
    // The points at the corners (1, 0) and (2, 0) of the picture, and (0, 1) and (1, 1).
    let points = drawn(values::MesaPrim::MESA_PRIM_POINTS);
    gl.draw(&points, &[(1, 2, 0), (5, 2, 0)]);
    for (query, want) in [(passed, 4), (made, 8)] {
        // A sample of each square, and two triangles a point.
        let query = gl.ended(query);
        assert_eq!(gl.result(&query), want);
        gl.context.destroy_query(query);
    }
    let rows = [".##.", "##..", "....", "...."];
    assert_eq!(gl.texels(&target, 0, 0, 4), picture(rows, [255; 4]));
    let query = gl.ended(gl.begun(Q::PIPE_QUERY_OCCLUSION_COUNTER));
    assert_eq!(gl.result(&query), 0);
    for (condition, drawn) in [(false, false), (true, true)] {
        let mode = values::RenderCondFlag(PIPE_RENDER_COND_WAIT);
        gl.context.render_condition(Some(&query), condition, mode);
        gl.draw(&points, &[(15, 1, 0)]);
        let fourth = if drawn { "#..." } else { "...." };
        let rows = [".##.", "##..", "....", fourth];
        assert_eq!(
            gl.texels(&target, 0, 0, 4),
            picture(rows, [255; 4]),
            "{condition}"
        );
    }
    gl.context.destroy_query(query);
    gl.ok();
}

/// A dispatch of the counts it names, and one of counts in a buffer, reads its constants and writes an image, a texel an
/// invocation.
fn a_dispatch_reads_and_writes_what_is_bound<B: HostWindows>(gl: &Gl<B>) {
    gl.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 2) in;
layout(std140) uniform From { uvec4 from[2]; };
layout(rgba8ui, binding = 0) writeonly uniform uimage2D picture;
void main() {
    uint i = gl_GlobalInvocationID.x;
    imageStore(picture, ivec2(i, 0), uvec4(from[1][i], i, from[0][0], 9u));
}",
        ),
        ..Sources::default()
    });
    let from = [7u32, 0, 0, 0, 10, 20, 30, 40]
        .map(u32::to_le_bytes)
        .concat();
    let format = PIPE_FORMAT_R8G8B8A8_UINT;
    let mut template = template_of(PIPE_TEXTURE_2D, [4, 1, 1], 1, format);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let picture = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    gl.write(&picture, 0, [0, 0, 0, 4, 1, 1], &[0; 16], 16);
    let stage = values::MesaShaderStage::MESA_SHADER_COMPUTE;
    for slot in [0, 1] {
        let bytes = ConstantBuffer {
            buffer: None,
            buffer_offset: 0,
            buffer_size: from.len() as u32,
            user_buffer: Some(&from),
        };
        gl.context.set_constant_buffer(stage, slot, Some(&bytes));
    }
    let written = PIPE_IMAGE_ACCESS_WRITE as u16;
    let image = ImageView {
        resource: Some(&picture),
        format: values::Format(format),
        access: written,
        shader_access: written,
        u: ImageViewU {
            tex: ImageViewUTex {
                first_layer: 0,
                last_layer: 0,
                level: 0,
                single_layer_view: false,
                is_2d_view_of_3d: false,
            },
            buf: ImageViewUBuf { offset: 0, size: 0 },
            tex2d_from_buf: Tex2dFromBuf {
                offset: 0,
                row_stride: 0,
                width: 0,
                height: 0,
            },
        },
    };
    gl.context.set_shader_images(stage, 0, 1, 0, Some(&[image]));
    let counts = gl.buffer(&[0u32, 2, 1, 1].map(u32::to_le_bytes).concat());
    let grid = |indirect, grid| GridInfo {
        variable_shared_mem: 0,
        work_dim: 1,
        block: [2, 1, 1],
        last_block: [0; 3],
        grid,
        grid_base: [0; 3],
        indirect,
        indirect_offset: 4,
        indirect_stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        indirect_draw_count: None,
    };
    let written = [[10, 0, 7, 9], [20, 1, 7, 9], [30, 2, 7, 9], [40, 3, 7, 9]];
    gl.context.launch_grid(&grid(None, [1; 3]));
    let one = [&written[..2], &[[0; 4]; 2]].concat().concat();
    assert_eq!(gl.texels(&picture, 0, 0, 4), one, "one group");
    gl.context.launch_grid(&grid(Some(&counts), [0; 3]));
    assert_eq!(gl.texels(&picture, 0, 0, 4), written.concat(), "two groups");
    gl.ok();
}

/// A blit of `mask` from one box to another.
fn blit<'a, B: Gpu>(
    (from, from_level, from_box): (&'a Held<B>, u32, PipeBox),
    (to, to_level, to_box): (&'a Held<B>, u32, PipeBox),
    mask: u32,
) -> BlitInfo<'a, Resource<B>> {
    let none = ScissorState {
        minx: 0,
        miny: 0,
        maxx: 0,
        maxy: 0,
    };
    BlitInfo {
        dst: BlitInfoDst {
            resource: Some(to),
            level: to_level,
            box_: to_box,
            format: to.template.format,
        },
        src: BlitInfoSrc {
            resource: Some(from),
            level: from_level,
            box_: from_box,
            format: from.template.format,
        },
        mask,
        filter: values::TexFilter::PIPE_TEX_FILTER_NEAREST,
        dst_sample: 0,
        sample0_only: false,
        scissor_enable: false,
        scissor: none,
        swizzle_enable: false,
        swizzle: [0; 4],
        window_rectangle_include: false,
        num_window_rectangles: 0,
        window_rectangles: [none; 8],
        render_condition_enable: false,
        alpha_blend: false,
    }
}

fn area(x: i32, y: i32, z: i16, width: i32, height: i32, depth: i16) -> PipeBox {
    PipeBox {
        x,
        y,
        z,
        width,
        height,
        depth,
    }
}

/// A blit takes the texel under each pixel's centre of its boxes, from the level and layers it names into those it names: scaled,
/// turned over by a box that runs backwards, within its scissor, in the channels of its mask, and rearranged; where it filters,
/// the four texels around, held to the level's edge.
fn a_blit_draws_its_box_from_the_texels_under_it<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let array = PIPE_TEXTURE_2D_ARRAY;
    // Level 1 of layers 1 and 2 holds two texels by two, of red 40 x + 100 y and green the layer.
    let from = gl.texture(array, format, [4, 4, 3], 2, 0);
    for layer in 0..3u8 {
        let texels: Vec<u8> = [0u8, 40, 100, 140]
            .iter()
            .flat_map(|red| [*red, layer, 200, 255])
            .collect();
        gl.write(&from, 0, [0, 0, layer.into(), 4, 4, 1], &[9; 64], 16);
        gl.write(&from, 1, [0, 0, layer.into(), 2, 2, 1], &texels, 8);
    }
    let into = || {
        let to = gl.texture(array, format, [8, 8, 4], 2, 0);
        for layer in 0..4 {
            gl.write(&to, 1, [0, 0, layer, 4, 4, 1], &[7; 64], 16);
        }
        to
    };
    let whole = area(0, 0, 1, 2, 2, 2);
    let reds = |to: &Held<B>, layer| -> Vec<u8> {
        let texels = gl.texels(to, 1, layer, 4);
        texels.chunks(4).map(|t| t[0]).collect()
    };
    let to = into();
    gl.context.blit(&blit(
        (&from, 1, whole),
        (&to, 1, area(0, 0, 2, 4, 4, 2)),
        PIPE_MASK_RGBA,
    ));
    let doubled = [
        [0, 0, 40, 40],
        [0, 0, 40, 40],
        [100, 100, 140, 140],
        [100, 100, 140, 140],
    ];
    for (layer, green) in [(2, 1), (3, 2)] {
        assert_eq!(reds(&to, layer), doubled.concat(), "layer {layer}");
        assert_eq!(gl.texels(&to, 1, layer, 4)[..4], [0, green, 200, 255]);
    }
    assert_eq!(reds(&to, 1), [7; 16], "a layer beside");
    // Turned over left to right, one texel to a pixel, at a corner.
    let to = into();
    let one = |depth| area(2, 0, 1, -2, 2, depth);
    gl.context.blit(&blit(
        (&from, 1, one(1)),
        (&to, 1, area(1, 2, 0, 2, 2, 1)),
        PIPE_MASK_RGBA,
    ));
    let turned = [[7; 4], [7; 4], [7, 40, 0, 7], [7, 140, 100, 7]];
    assert_eq!(reds(&to, 0), turned.concat());
    // Within a scissor, the green channel alone, of it the source's blue.
    let to = into();
    let info = BlitInfo {
        scissor_enable: true,
        scissor: ScissorState {
            minx: 1,
            miny: 1,
            maxx: 3,
            maxy: 2,
        },
        swizzle_enable: true,
        swizzle: [0, 2, 1, 3],
        ..blit(
            (&from, 1, area(0, 0, 1, 2, 2, 1)),
            (&to, 1, area(0, 0, 0, 4, 4, 1)),
            PIPE_MASK_G,
        )
    };
    gl.context.blit(&info);
    let greens: Vec<u8> = gl.texels(&to, 1, 0, 4).chunks(4).map(|t| t[1]).collect();
    assert_eq!(greens, [[7; 4], [7, 200, 200, 7], [7; 4], [7; 4]].concat());
    // Filtered: the reds of a row are 0, 10, 30 and 40 at a quarter, and of the rows a quarter apart 0, 25, 75 and 100.
    let to = into();
    let info = BlitInfo {
        filter: values::TexFilter::PIPE_TEX_FILTER_LINEAR,
        ..blit(
            (&from, 1, area(0, 0, 1, 2, 2, 1)),
            (&to, 1, area(0, 0, 0, 4, 4, 1)),
            PIPE_MASK_RGBA,
        )
    };
    gl.context.blit(&info);
    let smooth: Vec<u8> = [0u8, 25, 75, 100]
        .iter()
        .flat_map(|y| [0, 10, 30, 40].map(|x| x + y))
        .collect();
    let got = reds(&to, 0);
    let near = got.iter().zip(&smooth).all(|(g, w)| g.abs_diff(*w) < 2);
    assert!(near, "{got:?}, not {smooth:?}");
    gl.ok();
}

/// A blit of depth and stencil takes each to its own: the depth by its values and every bit of the stencil, each only where its
/// mask names it.
fn a_blit_takes_depth_and_stencil<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let texels = |depths: [f32; 4], stencils: [u32; 4]| -> Vec<u8> {
        let pairs = depths.into_iter().zip(stencils);
        pairs
            .flat_map(|(d, s)| [d.to_bits(), s].map(u32::to_le_bytes).concat())
            .collect()
    };
    let made = |depths, stencils| {
        let t = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 1, 0);
        gl.write(&t, 0, [0, 0, 0, 2, 2, 1], &texels(depths, stencils), 16);
        t
    };
    let from = made([0.1, 0.2, 0.3, 0.4], [0x01, 0x80, 0xa5, 0x5a]);
    for (mask, depth, stencil) in [
        (PIPE_MASK_ZS, true, true),
        (PIPE_MASK_Z, true, false),
        (PIPE_MASK_S, false, true),
    ] {
        let to = made([0.9; 4], [0x66; 4]);
        // Turned over, so that it is no copy of the whole.
        let source = (&from, 0, area(0, 2, 0, 2, -2, 1));
        gl.context
            .blit(&blit(source, (&to, 0, area(0, 0, 0, 2, 2, 1)), mask));
        let depths = if depth {
            [0.3f32, 0.4, 0.1, 0.2]
        } else {
            [0.9; 4]
        };
        let stencils = if stencil {
            [0xa5, 0x5a, 0x01, 0x80]
        } else {
            [0x66; 4]
        };
        assert_eq!(
            gl.texels(&to, 0, 0, 4),
            floats(&depths),
            "depths, mask {mask:#x}"
        );
        assert_eq!(
            gl.aspect(&to, 0, 0, 1, true),
            stencils,
            "stencils, mask {mask:#x}"
        );
    }
    // Of the format whose depth takes 24 bits, its stencil in the last byte of each texel.
    let made = |stencils: [u32; 4]| {
        let packed = PIPE_FORMAT_Z24_UNORM_S8_UINT;
        let t = gl.texture(PIPE_TEXTURE_2D, packed, [2, 2, 1], 1, 0);
        let texels = stencils.map(|s| (s << 24 | 0x40_0000).to_le_bytes());
        gl.write(&t, 0, [0, 0, 0, 2, 2, 1], &texels.concat(), 8);
        t
    };
    let (from, to) = (made([0x01, 0x80, 0xa5, 0x5a]), made([0x66; 4]));
    let source = (&from, 0, area(0, 2, 0, 2, -2, 1));
    let into = (&to, 0, area(0, 0, 0, 2, 2, 1));
    gl.context.blit(&blit(source, into, PIPE_MASK_ZS));
    assert_eq!(gl.aspect(&to, 0, 0, 1, true), [0xa5, 0x5a, 0x01, 0x80]);
    gl.ok();
}
