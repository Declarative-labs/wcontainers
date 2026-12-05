//! Vertex formats WebGPU lacks, read through shadow streams (plan 5.7, `VertexFormatConverted`):
//! every one of them, with two floats after it in the same stream (copied into the shadow as they
//! are), and again with the floats first and the attribute after them, read by points at a stream offset and compared with the values the format means and the
//! floats' bits; the shadow is kept while its source is unwritten and made again after a write.
//! Shared by tests/vertices.rs and the browser page.

use super::draw;
use half::f16;
use wcontainers_gpu::{
    Gpu, draw::ColorAttachment, draw::DrawCall, draw::DrawRange, draw::LoadOp, draw::PassDesc,
    draw::StoreOp, draw::VertexBinding, error::DeviceStatus, format::Format, resource::BufferUsage,
    resource::Extent, resource::Origin, resource::ReadSource, resource::TextureRegion,
    resource::TextureUsage, resource::WriteMode, slow::SlowPath, state::StepMode, state::Topology,
    state::VertexFormat,
};
use wcontainers_gpu_webgpu::WebGpu;

type Tex = <WebGpu as Gpu>::Texture;

/// Points, one per pixel, carrying the stream's two attributes into two targets.
const POINTS_WGSL: &str = r#"
struct O {
    @builtin(position) p: vec4f,
    @location(0) @interpolate(flat) v: vec4<T>,
    @location(1) @interpolate(flat) f: vec2f,
}
struct Out { @location(0) v: vec4<T>, @location(1) f: vec2f }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4<T>, @location(1) f: vec2f) -> O {
    var o: O;
    o.p = vec4f((f32(i) + 0.5) / f32(N) * 2.0 - 1.0, 0.0, 0.0, 1.0);
    o.v = v;
    o.f = f;
    return o;
}
@fragment fn ps(i: O) -> Out { return Out(i.v, i.f); }
"#;

/// Bytes from one element to the next: the converted attribute (up to 6 bytes) and the two floats,
/// one at 0 and the other at [`SECOND`].
const STRIDE: usize = 16;
/// Where an element's second attribute starts.
const SECOND: usize = 8;
/// Elements before the bound offset.
const SKIPPED: usize = 2;

/// The shader's component type and the first target's format.
#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Float,
    Uint,
    Sint,
}

fn kind(f: VertexFormat) -> Kind {
    use VertexFormat::*;
    match f {
        Uint8x3 | Uint16x3 | Uint10_10_10_2 => Kind::Uint,
        Sint8x3 | Sint16x3 => Kind::Sint,
        _ => Kind::Float,
    }
}

/// Seeded source bytes of one attribute: 3, 6 or 4 bytes, floats kept finite.
fn attribute(rng: &mut fastrand::Rng, f: VertexFormat) -> Vec<u8> {
    use VertexFormat::*;
    match f {
        Uint8x3 | Sint8x3 | Unorm8x3 | Snorm8x3 => (0..3).map(|_| rng.u8(..)).collect(),
        Float16x3 => (0..3)
            .flat_map(|_| {
                let h = rng.u16(..) & !(1 << 14) | (u16::from(rng.bool()) << 14);
                // An exponent of 31 is infinity or NaN; clear one of its bits.
                let h = if (h >> 10) & 0x1f == 0x1f {
                    h & !(1 << 10)
                } else {
                    h
                };
                h.to_le_bytes()
            })
            .collect(),
        Float11_11_10 => {
            let field =
                |rng: &mut fastrand::Rng, m: u32| (rng.u32(0..31) << m) | rng.u32(0..1 << m);
            let v = field(rng, 6) | (field(rng, 6) << 11) | (field(rng, 5) << 22);
            v.to_le_bytes().to_vec()
        }
        Uint10_10_10_2 => rng.u32(..).to_le_bytes().to_vec(),
        _ => (0..6).map(|_| rng.u8(..)).collect(),
    }
}

/// An unsigned float of `m` mantissa bits over a 5-bit exponent.
fn small_float(v: u32, m: u32) -> f32 {
    let (e, f) = ((v >> m) & 0x1f, v & ((1 << m) - 1));
    let f = f as f32 / (1u32 << m) as f32;
    if e == 0 {
        f * 2f32.powi(-14)
    } else {
        (1.0 + f) * 2f32.powi(e as i32 - 15)
    }
}

/// The four components the attribute's bytes mean, as the first target holds them.
fn meaning(f: VertexFormat, a: &[u8]) -> [u32; 4] {
    use VertexFormat::*;
    let h = |i: usize| u16::from_le_bytes([a[2 * i], a[2 * i + 1]]);
    let w = u32::from_le_bytes([a[0], a[1], a[2], *a.get(3).unwrap_or(&0)]);
    // Three components and the fourth one a three-component format reads as.
    let ints = |c: [i64; 3]| [c[0] as u32, c[1] as u32, c[2] as u32, 1];
    let floats = |c: [f32; 3]| [c[0], c[1], c[2], 1.0].map(f32::to_bits);
    match f {
        Uint8x3 => ints([0, 1, 2].map(|i| i64::from(a[i]))),
        Sint8x3 => ints([0, 1, 2].map(|i| i64::from(a[i] as i8))),
        Unorm8x3 => floats([0, 1, 2].map(|i| f32::from(a[i]) / 255.0)),
        Snorm8x3 => floats([0, 1, 2].map(|i| (f32::from(a[i] as i8) / 127.0).max(-1.0))),
        Uint16x3 => ints([0, 1, 2].map(|i| i64::from(h(i)))),
        Sint16x3 => ints([0, 1, 2].map(|i| i64::from(h(i) as i16))),
        Unorm16x3 => floats([0, 1, 2].map(|i| f32::from(h(i)) / 65535.0)),
        Snorm16x3 => floats([0, 1, 2].map(|i| (f32::from(h(i) as i16) / 32767.0).max(-1.0))),
        Float16x3 => floats([0, 1, 2].map(|i| f16::from_bits(h(i)).to_f32())),
        Uint10_10_10_2 => [w & 0x3ff, (w >> 10) & 0x3ff, (w >> 20) & 0x3ff, w >> 30],
        Float11_11_10 => floats([
            small_float(w, 6),
            small_float(w >> 11, 6),
            small_float(w >> 22, 5),
        ]),
        _ => unreachable!(),
    }
}

/// The stream's bytes: `SKIPPED` elements of noise, then one element per vertex (the attribute at
/// `at` and the floats at the other of 0 and [`SECOND`], seeded noise between), then a partial
/// element's noise.
fn stream(
    rng: &mut fastrand::Rng,
    f: VertexFormat,
    n: usize,
    at: usize,
) -> (Vec<u8>, Vec<([u32; 4], [f32; 2])>) {
    let floats_at = SECOND - at;
    let mut bytes: Vec<u8> = (0..SKIPPED * STRIDE).map(|_| rng.u8(..)).collect();
    let mut want = Vec::new();
    for _ in 0..n {
        // Floats in [1, 2) whose three low bytes are all seeded.
        let floats = [0; 2].map(|_| f32::from_bits(rng.u32(0x3f80_0000..0x4000_0000)));
        let a = attribute(rng, f);
        let mut element: Vec<u8> = (0..STRIDE).map(|_| rng.u8(..)).collect();
        element[at..at + a.len()].copy_from_slice(&a);
        element[floats_at..floats_at + 4].copy_from_slice(&floats[0].to_le_bytes());
        element[floats_at + 4..floats_at + 8].copy_from_slice(&floats[1].to_le_bytes());
        bytes.extend(&element);
        want.push((meaning(f, &a), floats));
    }
    bytes.extend((0..5).map(|_| rng.u8(..)));
    (bytes, want)
}

fn read(b: &mut WebGpu, texture: &Tex, width: u32, texel: usize) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Texture {
            region: TextureRegion {
                texture,
                mip: 0,
                layer: 0,
                origin: Origin::default(),
                stencil: false,
            },
            extent: Extent {
                width,
                height: 1,
                depth_or_layers: 1,
            },
        })
        .unwrap();
    b.submit();
    b.wait_read(&rb);
    let mut out = vec![0; width as usize * texel];
    b.finish_read(rb, &mut out);
    out
}

/// Whether the first target's texel is what the format means: exact for integers and floats made
/// from 16 or fewer bits, within a rounding of the division for normalised ones.
fn close(f: VertexFormat, got: [u32; 4], want: [u32; 4]) -> bool {
    use VertexFormat::*;
    match f {
        Unorm8x3 | Snorm8x3 | Unorm16x3 | Snorm16x3 => got
            .iter()
            .zip(want)
            .all(|(g, w)| (f32::from_bits(*g) - f32::from_bits(w)).abs() <= 1e-6),
        _ => got == want,
    }
}

/// Every vertex format WebGPU lacks, `n` seeded vertices each (`seed`), drawn for three frames
/// with the attribute first and again with it second: panics at the first value read wrong or
/// shadow made other than once and again after a write.
pub fn lacking_vertex_formats(b: &mut WebGpu, seed: u64, n: u32) {
    use VertexFormat::*;
    let mut rng = fastrand::Rng::with_seed(seed);
    for (f, at) in [
        Uint8x3,
        Sint8x3,
        Unorm8x3,
        Snorm8x3,
        Uint16x3,
        Sint16x3,
        Unorm16x3,
        Snorm16x3,
        Float16x3,
        Uint10_10_10_2,
        Float11_11_10,
    ]
    .into_iter()
    .flat_map(|f| [(f, 0), (f, SECOND)])
    {
        let (ty, target) = match kind(f) {
            Kind::Float => ("f32", Format::Rgba32Float),
            Kind::Uint => ("u32", Format::Rgba32Uint),
            Kind::Sint => ("i32", Format::Rgba32Sint),
        };
        let source = POINTS_WGSL
            .replace("vec4<T>", &format!("vec4<{ty}>"))
            .replace("f32(N)", &format!("{n}.0"));
        let program = draw::program(b, &source).unwrap();
        let blend = b.create_blend(&draw::opaque()).unwrap();
        let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
        let raster = b.create_raster(&draw::solid()).unwrap();
        let layout = b
            .create_vertex_layout(&draw::layout(
                &[(STRIDE as u32, StepMode::Vertex)],
                &[(0, at as u32, f), (0, (SECOND - at) as u32, Float32x2)],
            ))
            .unwrap();
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let (values, values_view) = draw::texture_2d(b, target, n, 1, usage).unwrap();
        let (floats, floats_view) = draw::texture_2d(b, Format::Rg32Float, n, 1, usage).unwrap();
        let before = b.slow_paths().counts[SlowPath::VertexFormatConverted as usize];
        let (bytes, mut want) = stream(&mut rng, f, n as usize, at);
        let vb = draw::buffer(b, &bytes, BufferUsage::VERTEX).unwrap();
        // Three frames: the first makes the shadow, the second keeps it, the third follows a write.
        for frame in 0..3 {
            if frame == 2 {
                let (bytes, again) = stream(&mut rng, f, n as usize, at);
                b.write_buffer(&vb, 0, &bytes, WriteMode::Ordered);
                want = again;
            }
            let mut pass = PassDesc {
                colors: Default::default(),
                depth: None,
                empty: None,
                occlusion: None,
            };
            for (i, view) in [&values_view, &floats_view].into_iter().enumerate() {
                pass.colors[i] = Some(ColorAttachment {
                    view,
                    depth_slice: 0,
                    resolve: None,
                    load: LoadOp::Clear([0; 4]),
                    store: StoreOp::Store,
                });
            }
            b.begin_pass(&pass);
            let viewport = [wcontainers_gpu::draw::Viewport {
                x: 0,
                y: 0,
                width: (n as f32).to_bits(),
                height: 1.0f32.to_bits(),
                min_depth: 0,
                max_depth: 1.0f32.to_bits(),
            }];
            let streams = [Some(VertexBinding {
                buffer: &vb,
                offset: (SKIPPED * STRIDE) as u64,
            })];
            b.draw(&DrawCall {
                program: &program,
                blend: &blend,
                depth_stencil: &depth_stencil,
                raster: &raster,
                vertex_layout: &layout,
                bindings: [None; 4],
                vertex_buffers: &streams,
                index: None,
                topology: Topology::PointList,
                restart: false,
                viewports: &viewport,
                scissors: &[],
                blend_constant: [0; 4],
                stencil_reference: [0; 2],
                immediates: &[],
                range: DrawRange::Vertices {
                    first: 0,
                    count: n,
                    first_instance: 0,
                    instances: 1,
                },
            });
            b.end_pass();
            let got = read(b, &values, n, 16);
            let got_floats = read(b, &floats, n, 8);
            assert_eq!(b.status(), DeviceStatus::Ok, "{f:?}");
            for (i, (w, wf)) in want.iter().enumerate() {
                let g: [u32; 4] = std::array::from_fn(|c| {
                    u32::from_le_bytes(got[i * 16 + c * 4..][..4].try_into().unwrap())
                });
                let gf: [f32; 2] = std::array::from_fn(|c| {
                    f32::from_le_bytes(got_floats[i * 8 + c * 4..][..4].try_into().unwrap())
                });
                assert!(
                    close(f, g, *w),
                    "{f:?} at {at} frame {frame} vertex {i}: read {g:x?}, means {w:x?}"
                );
                assert_eq!(
                    gf, *wf,
                    "{f:?} at {at} frame {frame} vertex {i}: the floats beside it"
                );
            }
            let made = b.slow_paths().counts[SlowPath::VertexFormatConverted as usize] - before;
            // One shadow made (splitting the pass) at the first draw and one after the write.
            assert_eq!(made, [1, 1, 2][frame], "{f:?} frame {frame}");
        }
    }
}

/// A draw without indices of a converted stream whose buffer ends inside its last element (10 of the
/// element's 11 bytes, the `Snorm8x3` attribute at 8 after two floats): its whole elements draw, and a
/// draw reaching the partial one breaks the interface's rule that such a draw's vertices lie inside
/// their streams, so it is refused (the device lost with `Error`). One line, or what went otherwise.
pub fn a_draw_past_a_converted_streams_last_whole_element_is_refused(
    b: &mut WebGpu,
    seed: u64,
) -> Result<String, String> {
    use wcontainers_gpu::error::LossReason;
    let n = 4u32;
    let mut rng = fastrand::Rng::with_seed(seed);
    let (mut bytes, _) = stream(&mut rng, VertexFormat::Snorm8x3, n as usize, SECOND);
    // The noise `stream` leaves after the last element, made 10 bytes.
    bytes.truncate(bytes.len() - 5);
    bytes.extend((0..10).map(|_| rng.u8(..)));
    let source = POINTS_WGSL
        .replace("vec4<T>", "vec4<f32>")
        .replace("f32(N)", &format!("{}.0", n + 1));
    let program = draw::program(b, &source).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b
        .create_vertex_layout(&draw::layout(
            &[(STRIDE as u32, StepMode::Vertex)],
            &[
                (0, SECOND as u32, VertexFormat::Snorm8x3),
                (0, 0, VertexFormat::Float32x2),
            ],
        ))
        .unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (values, values_view) = draw::texture_2d(b, Format::Rgba32Float, n + 1, 1, usage).unwrap();
    let (floats, floats_view) = draw::texture_2d(b, Format::Rg32Float, n + 1, 1, usage).unwrap();
    let vb = draw::buffer(b, &bytes, BufferUsage::VERTEX).unwrap();
    for count in [n, n + 1] {
        let mut pass = PassDesc {
            colors: Default::default(),
            depth: None,
            empty: None,
            occlusion: None,
        };
        for (i, view) in [&values_view, &floats_view].into_iter().enumerate() {
            pass.colors[i] = Some(ColorAttachment {
                view,
                depth_slice: 0,
                resolve: None,
                load: LoadOp::Clear([0; 4]),
                store: StoreOp::Store,
            });
        }
        b.begin_pass(&pass);
        b.draw(&DrawCall {
            program: &program,
            blend: &blend,
            depth_stencil: &depth_stencil,
            raster: &raster,
            vertex_layout: &layout,
            bindings: [None; 4],
            vertex_buffers: &[Some(VertexBinding {
                buffer: &vb,
                offset: (SKIPPED * STRIDE) as u64,
            })],
            index: None,
            topology: Topology::PointList,
            restart: false,
            viewports: &[wcontainers_gpu::draw::Viewport {
                x: 0,
                y: 0,
                width: ((n + 1) as f32).to_bits(),
                height: 1.0f32.to_bits(),
                min_depth: 0,
                max_depth: 1.0f32.to_bits(),
            }],
            scissors: &[],
            blend_constant: [0; 4],
            stencil_reference: [0; 2],
            immediates: &[],
            range: DrawRange::Vertices {
                first: 0,
                count,
                first_instance: 0,
                instances: 1,
            },
        });
        b.end_pass();
        let _ = (read(b, &values, n + 1, 16), read(b, &floats, n + 1, 8));
        let want = if count == n {
            DeviceStatus::Ok
        } else {
            DeviceStatus::Lost(LossReason::Error)
        };
        if b.status() != want {
            return Err(format!(
                "a draw of {count} vertices: device {:?}",
                b.status()
            ));
        }
    }
    Ok(format!(
        "{n} whole elements draw; a draw of {} is refused (seed {seed})",
        n + 1
    ))
}

/// Points carrying one four-component float attribute into an `rgba32float` target.
const ATTRIBUTE_WGSL: &str = r#"
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec4f }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4f) -> O {
    var o: O;
    o.p = vec4f((f32(i) + 0.5) / f32(N) * 2.0 - 1.0, 0.0, 0.0, 1.0);
    o.v = v;
    return o;
}
@fragment fn ps(i: O) -> @location(0) vec4f { return i.v; }
"#;

/// The attribute each 4-byte element of `bytes` gives a program as `VertexFormat::Bgra8Unorm`
/// (Direct3D's `B8G8R8A8_UNORM`, and `B8G8R8X8_UNORM` with X read as written).
pub fn bgra_attributes(b: &mut WebGpu, bytes: &[u8]) -> Vec<[f32; 4]> {
    let n = (bytes.len() / 4) as u32;
    let source = ATTRIBUTE_WGSL.replace("f32(N)", &format!("{n}.0"));
    let program = draw::program(b, &source).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b
        .create_vertex_layout(&draw::layout(
            &[(4, StepMode::Vertex)],
            &[(0, 0, VertexFormat::Bgra8Unorm)],
        ))
        .unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (values, view) = draw::texture_2d(b, Format::Rgba32Float, n, 1, usage).unwrap();
    let vb = draw::buffer(b, bytes, BufferUsage::VERTEX).unwrap();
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
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [None; 4],
        vertex_buffers: &[Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })],
        index: None,
        topology: Topology::PointList,
        restart: false,
        viewports: &[wcontainers_gpu::draw::Viewport {
            x: 0,
            y: 0,
            width: (n as f32).to_bits(),
            height: 1.0f32.to_bits(),
            min_depth: 0,
            max_depth: 1.0f32.to_bits(),
        }],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first: 0,
            count: n,
            first_instance: 0,
            instances: 1,
        },
    });
    b.end_pass();
    let got = read(b, &values, n, 16);
    assert_eq!(b.status(), DeviceStatus::Ok, "bgra vertices");
    got.as_chunks::<16>()
        .0
        .iter()
        .map(|t| std::array::from_fn(|c| f32::from_le_bytes(t[c * 4..][..4].try_into().unwrap())))
        .collect()
}

/// `n` seeded elements (`seed`) read as `Bgra8Unorm`: each component the byte it names over 255,
/// the fourth the X byte as written. One line, or the first value read wrong.
pub fn bgra_vertices(b: &mut WebGpu, seed: u64, n: u32) -> Result<String, String> {
    let mut rng = fastrand::Rng::with_seed(seed);
    let bytes: Vec<u8> = (0..n * 4).map(|_| rng.u8(..)).collect();
    let got = bgra_attributes(b, &bytes);
    for (i, (g, e)) in got.iter().zip(bytes.as_chunks::<4>().0).enumerate() {
        let want = [e[2], e[1], e[0], e[3]].map(|v| f32::from(v) / 255.0);
        if g.iter().zip(want).any(|(g, w)| (g - w).abs() > 1e-6) {
            return Err(format!("bgra vertex {i}: read {g:?}, means {want:?}"));
        }
    }
    Ok(format!(
        "bgra vertices: seed {seed}, {n} vertices, all as they mean"
    ))
}

/// Points carrying one four-component unsigned attribute into an `rgba32uint` target, vertex
/// `FIRST` at its first texel.
const LAST_WGSL: &str = r#"
struct O { @builtin(position) p: vec4f, @location(0) @interpolate(flat) v: vec4u }
@vertex fn vs(@builtin(vertex_index) i: u32, @location(0) v: vec4u) -> O {
    var o: O;
    o.p = vec4f((f32(i - FIRST) + 0.5) / f32(N) * 2.0 - 1.0, 0.0, 0.0, 1.0);
    o.v = v;
    return o;
}
@fragment fn ps(i: O) -> @location(0) vec4u { return i.v; }
"#;

/// A `Uint8x3` stream of more elements than one dispatch of the device's workgroups converts (65,535
/// workgroups of 64: 4,194,240 elements; here 4,194,373, so the conversion runs a full dispatch, one
/// of two workgroups and five workgroups of one): the last `n` elements drawn, which reach into each,
/// read as their seeded bytes mean. One line, or the first value read wrong.
pub fn a_stream_past_one_row_of_workgroups(b: &mut WebGpu, seed: u64) -> Result<String, String> {
    const STRIDE: u32 = 4;
    let (count, n) = (4_194_373u32, 192u32);
    let first = count - n;
    let mut rng = fastrand::Rng::with_seed(seed);
    let bytes: Vec<u8> = (0..count * STRIDE).map(|_| rng.u8(..)).collect();
    let source = LAST_WGSL
        .replace("FIRST", &format!("{first}u"))
        .replace("f32(N)", &format!("{n}.0"));
    let program = draw::program(b, &source).unwrap();
    let blend = b.create_blend(&draw::opaque()).unwrap();
    let depth_stencil = b.create_depth_stencil(&draw::no_depth()).unwrap();
    let raster = b.create_raster(&draw::solid()).unwrap();
    let layout = b
        .create_vertex_layout(&draw::layout(
            &[(STRIDE, StepMode::Vertex)],
            &[(0, 0, VertexFormat::Uint8x3)],
        ))
        .unwrap();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (values, view) = draw::texture_2d(b, Format::Rgba32Uint, n, 1, usage).unwrap();
    let vb = draw::buffer(b, &bytes, BufferUsage::VERTEX).unwrap();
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
        program: &program,
        blend: &blend,
        depth_stencil: &depth_stencil,
        raster: &raster,
        vertex_layout: &layout,
        bindings: [None; 4],
        vertex_buffers: &[Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })],
        index: None,
        topology: Topology::PointList,
        restart: false,
        viewports: &[wcontainers_gpu::draw::Viewport {
            x: 0,
            y: 0,
            width: (n as f32).to_bits(),
            height: 1.0f32.to_bits(),
            min_depth: 0,
            max_depth: 1.0f32.to_bits(),
        }],
        scissors: &[],
        blend_constant: [0; 4],
        stencil_reference: [0; 2],
        immediates: &[],
        range: DrawRange::Vertices {
            first,
            count: n,
            first_instance: 0,
            instances: 1,
        },
    });
    b.end_pass();
    let got = read(b, &values, n, 16);
    if b.status() != DeviceStatus::Ok {
        return Err(format!("device {:?}", b.status()));
    }
    for (i, t) in got.as_chunks::<16>().0.iter().enumerate() {
        let g: [u32; 4] =
            std::array::from_fn(|c| u32::from_le_bytes(t[c * 4..][..4].try_into().unwrap()));
        let at = ((first + i as u32) * STRIDE) as usize;
        let want = [bytes[at], bytes[at + 1], bytes[at + 2], 1].map(u32::from);
        if g != want {
            return Err(format!(
                "element {}: read {g:?}, means {want:?}",
                first + i as u32
            ));
        }
    }
    Ok(format!(
        "a stream of {count} uint8x3 elements: the last {n} read as they mean (seed {seed})"
    ))
}
