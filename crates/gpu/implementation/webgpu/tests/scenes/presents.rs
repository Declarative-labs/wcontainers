//! Frames presented into a canvas, whose pixels the page gives back: each shows what was drawn into the surface's
//! texture, as sRGB values clipped to zero to one, in every format declared presentable.

use super::draw;
use wcontainers_gpu::{
    Gpu, Object, caps::FormatUse, draw::ColorAttachment, draw::DrawCall, draw::DrawRange,
    draw::LoadOp, draw::PassDesc, draw::StoreOp, error::DeviceStatus, error::GpuError,
    format::Format, resource::BindingEntry, resource::BindingResource, shader::StageSet,
    state::Topology,
};
use wcontainers_gpu_webgpu::WebGpu;

/// The number the page registers its canvas under.
pub const WINDOW: u32 = 7;

/// The canvas' sizes, one after the other: none is square, so that a width taken for a height shows.
const SIZES: [(u32, u32); 2] = [(5, 3), (2, 4)];

const FRAMES: u32 = 2;

/// Pixels of a colour of their own; in the frame after the first green lies below zero and blue past one.
const PIXELS_WGSL: &str = "
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4f {
    return vec4f(f32(i & 1) * 4.0 - 1.0, f32(i >> 1) * 4.0 - 1.0, 0.0, 1.0);
}
@fragment fn ps(@builtin(position) p: vec4f) -> @location(0) vec4f {
    let at = floor(p.xy);
    return vec4f((20.0 * at.x + 3.0 * FRAME + 1.0) / 255.0, (30.0 * at.y + 2.0) / 255.0 - FRAME, 0.6 + FRAME, 1.0);
}";

/// The bytes a canvas of `size` shows of `frame`, RGBA, rows top first.
fn meant((width, height): (u32, u32), frame: u32) -> Vec<u8> {
    let pixel = |x: u32, y: u32| match frame {
        0 => [20 * x + 1, 30 * y + 2, 153, 255],
        _ => [20 * x + 3 * frame + 1, 0, 255, 255],
    };
    let all = (0..height).flat_map(|y| (0..width).flat_map(move |x| pixel(x, y)));
    all.map(|c| c as u8).collect()
}

/// Presents [`FRAMES`] frames in each format and size into window [`WINDOW`], whose pixels `shown` gives; and asks what
/// the interface refuses of a surface. One line, or the first frame shown otherwise.
pub fn frames(
    b: &mut WebGpu,
    shown: impl Fn() -> Result<Vec<u8>, String>,
) -> Result<String, String> {
    let refused = |what: &str, answer: Result<(), GpuError>| match answer {
        Err(GpuError::Invalid(_)) => Ok(()),
        answer => Err(format!("{what}: {answer:?}")),
    };
    let other = b.create_surface(WINDOW + 1).map(|_| ());
    refused("a surface of no window", other)?;
    let surface = b.create_surface(WINDOW).map_err(|e| format!("{e}"))?;
    let twice = b.create_surface(WINDOW).map(|_| ());
    refused("a second surface of one window", twice)?;
    let early = b.current_texture(&surface).map(|_| ());
    refused("a texture before a configuration", early)?;
    let depth = b.configure_surface(&surface, Format::Depth32Float, 4, 4, true);
    refused("a surface of depth", depth)?;

    let programs: Vec<_> = (0..FRAMES)
        .map(|n| draw::program(b, &PIXELS_WGSL.replace("FRAME", &format!("{n}.0"))).unwrap())
        .collect();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b.create_vertex_layout(&draw::layout(&[], &[])).unwrap();
    let (mut formats, mut last) = (Vec::new(), None);
    for format in [Format::Rgba8Unorm, Format::Bgra8Unorm, Format::Rgba16Float] {
        if !b.caps().formats.uses[format as usize].contains(FormatUse::PRESENT) {
            continue;
        }
        formats.push(format);
        for (n, size) in SIZES.into_iter().enumerate() {
            b.configure_surface(&surface, format, size.0, size.1, n == 0)
                .map_err(|e| format!("{e}"))?;
            // A frame asked for and never shown is taken back as the next is asked for.
            let unshown = b.current_texture(&surface).map_err(|e| format!("{e}"))?;
            b.current_texture(&surface).map_err(|e| format!("{e}"))?;
            let seen = BindingEntry {
                binding: 32,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::Texture(&unshown),
            };
            let set = b.create_binding_set(&[seen]).map(|_| ());
            refused("a frame never shown, after the next", set)?;
            for (frame, program) in (0..FRAMES).zip(&programs) {
                let view = b.current_texture(&surface).map_err(|e| format!("{e}"))?;
                let mut pass = PassDesc {
                    colors: Default::default(),
                    depth: None,
                    empty: None,
                    occlusion: None,
                };
                pass.colors[0] = Some(ColorAttachment {
                    view: &view,
                    depth_slice: 0,
                    resolve: None,
                    load: LoadOp::Clear([0; 4]),
                    store: StoreOp::Store,
                });
                b.begin_pass(&pass);
                b.draw(&DrawCall {
                    program,
                    blend: &blend,
                    depth_stencil: &depth_stencil,
                    raster: &raster,
                    vertex_layout: &layout,
                    bindings: [None; 4],
                    vertex_buffers: &[],
                    index: None,
                    topology: Topology::TriangleList,
                    restart: false,
                    viewports: &[],
                    scissors: &[],
                    blend_constant: [0; 4],
                    stencil_reference: [0; 2],
                    immediates: &[],
                    range: DrawRange::Vertices {
                        first: 0,
                        count: 3,
                        first_instance: 0,
                        instances: 1,
                    },
                });
                b.end_pass();
                b.present(&surface).map_err(|e| format!("{e}"))?;
                let (got, want) = (shown()?, meant(size, frame));
                if got != want {
                    return Err(format!(
                        "{format:?} {size:?} frame {frame}: shows {got:?}, not {want:?}"
                    ));
                }
                last = Some(view);
            }
        }
        refused("a frame presented twice", b.present(&surface))?;
    }
    let unshown = b.current_texture(&surface).map_err(|e| format!("{e}"))?;
    b.destroy(Object::Surface(surface.clone()));
    let seen = BindingEntry {
        binding: 32,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::Texture(&unshown),
    };
    let set = b.create_binding_set(&[seen]).map(|_| ());
    refused("a frame of a destroyed surface", set)?;
    let gone = b.current_texture(&surface).map(|_| ());
    refused("a texture of a destroyed surface", gone)?;
    if b.status() != DeviceStatus::Ok {
        return Err(format!("device lost: {:?}", b.status()));
    }
    // The surface took each frame's view back as it was shown: drawing into one is a use of what is gone.
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = last.as_ref().map(|view| ColorAttachment {
        view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Load,
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.end_pass();
    if b.status() == DeviceStatus::Ok {
        return Err("a frame shown is drawn into again".into());
    }
    Ok(format!(
        "presented: {FRAMES} frames in {formats:?} at {SIZES:?}, each pixel shown as drawn"
    ))
}
