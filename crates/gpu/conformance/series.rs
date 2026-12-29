//! What holds of the first of a series holds of each: the streams, the attributes, the targets, the sets and the bindings of a draw, and
//! the levels and the layers of a texture. A back end that takes the second, or the last, for a later one draws another picture here.

use super::*;

/// Every pair of two different places of `count`.
fn pairs(count: usize) -> impl Iterator<Item = (usize, usize)> {
    (0..count)
        .flat_map(move |a| (0..count).map(move |b| (a, b)))
        .filter(|(a, b)| a != b)
}

/// A triangle that covers the whole viewport, made of the vertex index alone.
const WHOLE: &str = "
fn whole(i: u32) -> vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}";

/// The viewport of row `row` of a target `width` texels wide.
fn row(row: u32, width: u32) -> Viewport {
    Viewport {
        y: (row as f32).to_bits(),
        ..viewport(width, 1)[0]
    }
}

/// How many streams, targets and bindings the draws here name.
const MANY: usize = 6;

/// Each of six streams of one buffer is read from where its own begins, in a format WebGPU has and in one it lacks, one stream alone in the
/// other format than the rest, wherever it is; and each is moved, alone, to where each other is and back, between two draws of one pass. A
/// seventh, which the layout does not name, is bound at its buffer's end by every draw.
pub fn each_of_many_streams_is_read_from_where_it_is_bound<B: Gpu>(mut b: B) {
    let fields: String = (0..MANY)
        .map(|n| format!("@location({n}) @interpolate(flat) a{n}: vec4<f32>, "))
        .collect();
    let inputs: String = (0..MANY)
        .map(|n| format!("@location({n}) i{n}: vec4<f32>, "))
        .collect();
    let passed: String = (0..MANY).map(|n| format!(", i{n}")).collect();
    let all: String = (0..MANY).map(|n| format!("v.a{n}, ")).collect();
    let source = format!(
        "{WHOLE}
struct V {{ @builtin(position) at: vec4<f32>, {fields} }}
@vertex fn vs(@builtin(vertex_index) i: u32, {inputs}) -> V {{ return V(whole(i){passed}); }}
@fragment fn fs(v: V) -> @location(0) vec4<f32> {{
    var all = array<vec4<f32>, {MANY}>({all});
    return all[u32(v.at.x)];
}}"
    );
    let p = program(&mut b, &source, "vs", "fs");
    // Block n of the buffer holds one element for each of three vertices, all alike, and four bytes of none after each.
    let texel = |block: usize| [10, 11, 12, 13].map(|v| v + 40 * block as u8);
    let bytes: Vec<u8> = (0..MANY)
        .flat_map(|block| [texel(block), [0xee; 4]].concat().repeat(3))
        .collect();
    let usage = BufferUsage::VERTEX | BufferUsage::COPY_DST;
    let vb = buffer(&mut b, bytes.len() as u64, usage);
    b.write_buffer(&vb, 0, &bytes, WriteMode::Discard);
    // Where each stream is, draw by draw.
    let mut places = vec![[0, 1, 2, 3, 4, 5]];
    for (moved, to) in pairs(MANY) {
        let mut place = places[0];
        place[moved] = to;
        places.extend([place, places[0]]);
    }
    let (width, height) = (MANY as u32, places.len() as u32);
    let format = Format::Rgba8Unorm;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, format, (width, height), 1, 1, usage);
    let v = view(&mut b, &t, format);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    for other in 0..=MANY {
        for step in [StepMode::Vertex, StepMode::Instance(1)] {
            for lacking in [true, false] {
                let formats: [VertexFormat; MANY] =
                    std::array::from_fn(|n| match (n == other) == lacking {
                        true => VertexFormat::Unorm8x3,
                        false => VertexFormat::Unorm8x4,
                    });
                let mut desc = VertexLayoutDesc {
                    streams: [None; MAX_VERTEX_STREAMS],
                    attributes: [None; MAX_VERTEX_STREAMS],
                };
                for (n, &format) in formats.iter().enumerate() {
                    desc.streams[n] = Some(VertexStream { stride: 8, step });
                    desc.attributes[n] = Some(VertexAttribute {
                        location: n as u32,
                        stream: n as u8,
                        offset: 0,
                        format,
                    });
                }
                let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
                b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
                for (n, place) in places.iter().enumerate() {
                    let at = |offset| {
                        Some(VertexBinding {
                            buffer: &vb,
                            offset,
                        })
                    };
                    let own = place.iter().map(|&block| at(24 * block as u64));
                    let streams: Vec<_> = own.chain([at(bytes.len() as u64)]).collect();
                    b.draw(&call(
                        &p,
                        &bl,
                        &ds,
                        &rs,
                        &vl,
                        &streams,
                        &[row(n as u32, width)],
                        Topology::TriangleList,
                        vertices(0, 3),
                    ));
                }
                b.end_pass();
                let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(width, height, 1), 4);
                let read = |(n, block): (usize, &usize)| match formats[n] {
                    VertexFormat::Unorm8x3 => {
                        [texel(*block)[0], texel(*block)[1], texel(*block)[2], 255]
                    }
                    _ => texel(*block),
                };
                let rows = got.chunks(4 * MANY);
                for (n, (got, place)) in rows.zip(&places).enumerate() {
                    let want: Vec<u8> = place.iter().enumerate().flat_map(read).collect();
                    assert_eq!(got, want, "draw {n} of {place:?}, {step:?}, {formats:?}");
                }
                b.destroy(Object::VertexLayout(vl));
            }
        }
    }
    ok(&mut b);
}

/// Each of six attributes of one stream is read at its own place in its own format, beside one in a format WebGPU lacks, whichever of them
/// that is: what each gives is what the element's bytes there mean, and what it gives to a program that reads it alone.
pub fn each_attribute_of_a_stream_is_read_in_its_own_format<B: Gpu>(mut b: B) {
    use VertexFormat as F;
    let fields: String = (0..MANY)
        .map(|n| format!("@location({n}) @interpolate(flat) a{n}: vec4<f32>, "))
        .collect();
    let inputs: String = (0..MANY)
        .map(|n| format!("@location({n}) i{n}: vec4<f32>, "))
        .collect();
    let passed: String = (0..MANY).map(|n| format!(", i{n}")).collect();
    let all: String = (0..MANY).map(|n| format!("v.a{n}, ")).collect();
    let source = format!(
        "{WHOLE}
struct V {{ @builtin(position) at: vec4<f32>, {fields} }}
@vertex fn vs(@builtin(vertex_index) i: u32, {inputs}) -> V {{ return V(whole(i){passed}); }}
@fragment fn fs(v: V) -> @location(0) vec4<f32> {{
    var all = array<vec4<f32>, {MANY}>({all});
    return all[u32(v.at.x)];
}}"
    );
    let p = program(&mut b, &source, "vs", "fs");
    let alone: Vec<_> = (0..MANY)
        .map(|n| {
            let source = format!(
                "{WHOLE}
struct V {{ @builtin(position) at: vec4<f32>, @location(0) @interpolate(flat) a: vec4<f32> }}
@vertex fn vs(@builtin(vertex_index) i: u32, @location({n}) a: vec4<f32>) -> V {{ return V(whole(i), a); }}
@fragment fn fs(v: V) -> @location(0) vec4<f32> {{ return v.a; }}"
            );
            program(&mut b, &source, "vs", "fs")
        })
        .collect();
    // Each format, its bytes for the values named, and those values in steps of 255, where a component the format lacks is 0 and a fourth 1.
    let half = |v: f32| half::f16::from_f32(v).to_le_bytes();
    let kinds: [(F, Vec<u8>, [u8; 4]); MANY] = [
        (F::Unorm8x4, vec![17, 34, 51, 68], [17, 34, 51, 68]),
        (F::Float32x2, floats(&[0.2, 0.4]), [51, 102, 0, 255]),
        (F::Unorm8x3, vec![85, 119, 136, 0], [85, 119, 136, 255]),
        (
            F::Unorm16x2,
            [0x3333u16, 0x9999].map(u16::to_le_bytes).concat(),
            [51, 153, 0, 255],
        ),
        (F::Float32x3, floats(&[0.6, 0.8, 1.0]), [153, 204, 255, 255]),
        (
            F::Float16x3,
            [half(1.0), half(0.0), half(1.0), half(0.5)].concat(),
            [255, 0, 255, 255],
        ),
    ];
    let (t, v) = {
        let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let t = texture(&mut b, Format::Rgba8Unorm, (MANY as u32, 1), 1, 1, usage);
        let v = view(&mut b, &t, Format::Rgba8Unorm);
        (t, v)
    };
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    for turn in 0..MANY {
        let order: [usize; MANY] = std::array::from_fn(|n| (n + turn) % MANY);
        // The places go on past a word that nothing reads.
        let mut element = vec![0xee; 4];
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        for (n, &kind) in order.iter().enumerate() {
            let (format, bytes, _) = &kinds[kind];
            desc.attributes[n] = Some(VertexAttribute {
                location: n as u32,
                stream: 0,
                offset: element.len() as u32,
                format: *format,
            });
            element.extend(bytes);
        }
        desc.streams[0] = Some(VertexStream {
            stride: element.len() as u32,
            step: StepMode::Vertex,
        });
        let vl = b.create_vertex_layout(&desc).expect("create_vertex_layout");
        let bytes = element.repeat(3);
        let usage = BufferUsage::VERTEX | BufferUsage::COPY_DST;
        let vb = buffer(&mut b, bytes.len() as u64, usage);
        b.write_buffer(&vb, 0, &bytes, WriteMode::Discard);
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        let vp = viewport(MANY as u32, 1);
        let draw = call(
            &p,
            &bl,
            &ds,
            &rs,
            &vl,
            &streams,
            &vp,
            Topology::TriangleList,
            vertices(0, 3),
        );
        pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &[draw]);
        let whole = extent(MANY as u32, 1, 1);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), whole, 4);
        let want: Vec<u8> = order.iter().flat_map(|&kind| kinds[kind].2).collect();
        assert_close(&got, &want, 1, 4, MANY);
        for (n, &kind) in order.iter().enumerate() {
            let draw = call(
                &alone[n],
                &bl,
                &ds,
                &rs,
                &vl,
                &streams,
                &vp,
                Topology::TriangleList,
                vertices(0, 3),
            );
            pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &[draw]);
            let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), whole, 4);
            assert_close(&got, &kinds[kind].2.repeat(MANY), 1, 4, MANY);
        }
    }
    ok(&mut b);
}

/// Each of six targets is blended by the rule of its own and written where its own mask says, and the one the program has no output for keeps
/// what it holds, whichever that is and whichever rule it has.
pub fn each_of_many_targets_blends_by_its_own_rule<B: Gpu>(mut b: B) {
    if !b.caps().features.contains(Features::INDEPENDENT_BLEND) {
        return;
    }
    use BlendFactor as F;
    let part = |src, dst, op| BlendComponent { src, dst, op };
    let every = ColorWrites::all();
    let rules: [(Option<BlendComponent>, ColorWrites); MANY] = [
        (None, every),
        (Some(part(F::One, F::One, BlendOp::Add)), every),
        (Some(part(F::One, F::One, BlendOp::ReverseSubtract)), every),
        (None, ColorWrites::G | ColorWrites::A),
        (Some(part(F::SrcAlpha, F::One, BlendOp::Add)), every),
        (Some(part(F::Zero, F::SrcAlpha, BlendOp::Add)), every),
    ];
    let (held, given) = ([0.6f32, 0.4, 0.8, 0.6], [0.2f32, 0.2, 0.4, 0.4]);
    let made: Vec<_> = (0..MANY).map(|_| rgba8_target(&mut b, 1)).collect();
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vb = quad(&mut b);
    for missing in 0..=MANY {
        let outputs: String = (0..MANY)
            .filter(|n| *n != missing)
            .map(|n| format!("@location({n}) o{n}: vec4<f32>, "))
            .collect();
        let drawn = (0..MANY).filter(|n| *n != missing).count();
        let source = format!(
            "struct Out {{ {outputs} }}
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {{ return vec4<f32>(p, 0.5, 1.0); }}
@fragment fn fs() -> Out {{
    let c = vec4<f32>(0.2, 0.2, 0.4, 0.4);
    return Out({});
}}",
            "c, ".repeat(drawn)
        );
        let p = program(&mut b, &source, "vs", "fs");
        for turn in 0..MANY {
            let of = |n: usize| rules[(n + turn) % MANY];
            let mut targets = [opaque(); MAX_COLOR_TARGETS];
            for (n, target) in targets.iter_mut().enumerate().take(MANY) {
                let (rule, writes) = of(n);
                *target = RenderTargetBlend {
                    blend: rule.map(|part| (part, part)),
                    writes,
                };
            }
            let bl = b.create_blend(&BlendDesc {
                targets,
                same_for_all: false,
                alpha_to_coverage: false,
                logic_op: None,
            });
            let bl = bl.expect("create_blend");
            let mut pass = color_pass::<B>(&made[0].1, LoadOp::Load);
            for (slot, (_, view)) in pass.colors.iter_mut().zip(&made) {
                let load = LoadOp::Clear(f32_bits(held));
                *slot = color_pass::<B>(view, load).colors[0].take();
            }
            let streams = [Some(VertexBinding {
                buffer: &vb,
                offset: 0,
            })];
            let vp = viewport(1, 1);
            let strip = Topology::TriangleStrip;
            let draw = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4));
            pass_of(&mut b, &pass, &[draw]);
            for (n, (t, _)) in made.iter().enumerate() {
                let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(1, 1, 1), 4);
                let (rule, writes) = of(n);
                let want: Vec<u8> = (0..4)
                    .map(|c| {
                        let written = n != missing && writes.bits() >> c & 1 == 1;
                        let value = match rule {
                            _ if !written => held[c],
                            None => given[c],
                            Some(rule) => blended(&rule, given[c], held[c], given[3]),
                        };
                        unorm8(value)
                    })
                    .collect();
                let close = got.iter().zip(&want).all(|(g, w)| g.abs_diff(*w) <= 1);
                let place = format!("target {n} of rules from {turn}, {missing} not drawn");
                assert!(close, "{place}: {got:?}, not {want:?}");
            }
            b.destroy(Object::Blend(bl));
        }
        b.destroy(Object::Program(p));
    }
    ok(&mut b);
}

/// Each of the four sets of a draw is the one it names there: each is replaced, alone, by each of the others and put back, between two draws
/// of one pass, so that one set is bound at two places at once.
pub fn each_set_of_a_draw_is_the_one_bound_there<B: Gpu>(mut b: B) {
    let source = format!(
        "{WHOLE}
@group(0) @binding(0) var<uniform> c0: vec4<f32>;
@group(1) @binding(0) var<uniform> c1: vec4<f32>;
@group(2) @binding(0) var<uniform> c2: vec4<f32>;
@group(3) @binding(0) var<uniform> c3: vec4<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{ return whole(i); }}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {{
    var all = array<vec4<f32>, 4>(c0, c1, c2, c3);
    return all[u32(at.x)];
}}"
    );
    let p = program(&mut b, &source, "vs", "fs");
    let usage = BufferUsage::UNIFORM | BufferUsage::COPY_DST;
    let colour = |n: usize| [0.2 * n as f32, 1.0, 0.2 + 0.2 * n as f32, 1.0];
    let sets: Vec<_> = (0..MAX_BINDING_SETS)
        .map(|n| {
            let held = buffer(&mut b, 16, usage);
            b.write_buffer(&held, 0, &floats(&colour(n)), WriteMode::Discard);
            let set = b.create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource: BindingResource::UniformBuffer(BufferRange {
                    buffer: &held,
                    offset: 0,
                    size: 16,
                }),
            }]);
            (set.expect("create_binding_set"), held)
        })
        .collect();
    let mut places: Vec<[usize; MAX_BINDING_SETS]> = vec![[0, 1, 2, 3], [3; 4], [0, 1, 2, 3]];
    for (moved, to) in pairs(MAX_BINDING_SETS) {
        let mut place = places[0];
        place[moved] = to;
        places.extend([place, places[0]]);
    }
    let (width, height) = (MAX_BINDING_SETS as u32, places.len() as u32);
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (width, height), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = b.create_vertex_layout(&VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    });
    let vl = vl.expect("create_vertex_layout");
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    for (n, place) in places.iter().enumerate() {
        b.draw(&DrawCall {
            bindings: place.map(|set| Some(&sets[set].0)),
            ..call(
                &p,
                &bl,
                &ds,
                &rs,
                &vl,
                &[],
                &[row(n as u32, width)],
                Topology::TriangleList,
                vertices(0, 3),
            )
        });
    }
    b.end_pass();
    let whole = extent(width, height, 1);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), whole, 4);
    for (n, (got, place)) in got.chunks(4 * MAX_BINDING_SETS).zip(&places).enumerate() {
        let want: Vec<u8> = place
            .iter()
            .flat_map(|&set| colour(set).map(unorm8))
            .collect();
        assert_eq!(got, want, "draw {n} of {place:?}");
    }
    ok(&mut b);
}

/// Each of six uniform buffers of one set, and each of six textures, two of which hold numbers no filter takes, is what the program reads at its
/// binding, beside a texture that is filtered; and a write of any one of them after the draw leaves what was drawn as it is, in each of two
/// submissions.
pub fn each_binding_of_a_set_is_read_before_a_later_write<B: Gpu>(mut b: B) {
    const COLUMNS: u32 = MANY as u32 + 1;
    let source = |textures: bool| {
        let declared: String = (0..MANY)
            .map(|n| match textures {
                true => format!(
                    "@group(0) @binding({}) var h{n}: texture_2d<f32>;\n",
                    32 + n
                ),
                false => format!("@group(0) @binding({n}) var<uniform> h{n}: vec4<f32>;\n"),
            })
            .collect();
        let all: String = (0..MANY)
            .map(|n| match textures {
                true => format!("textureSampleLevel(h{n}, nearest, vec2<f32>(0.5), 0.0), "),
                false => format!("h{n}, "),
            })
            .collect();
        format!(
            "{WHOLE}
{declared}
@group(0) @binding(16) var nearest: sampler;
@group(0) @binding(17) var linear: sampler;
@group(0) @binding(40) var filtered: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {{ return whole(i); }}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {{
    var all = array<vec4<f32>, {COLUMNS}>({all} textureSampleLevel(filtered, linear, vec2<f32>(0.5), 0.0));
    return all[u32(at.x)];
}}"
        )
    };
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = b.create_vertex_layout(&VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    });
    let vl = vl.expect("create_vertex_layout");
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (COLUMNS, 1), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    // Half of its texels are of one green and half of another: a filter gives the green between.
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let filtered = texture(&mut b, Format::Rgba8Unorm, (2, 2), 1, 1, usage);
    let greens = [[0, 100, 0, 255], [0, 200, 0, 255]].concat().repeat(2);
    let at = region(&filtered, 0, 0, 0, 0);
    b.write_texture(&at, extent(2, 2, 1), &greens, 8, 2, WriteMode::Ordered);
    let filtered = view(&mut b, &filtered, Format::Rgba8Unorm);
    let [linear, nearest] = [Filter::Linear, Filter::Nearest].map(|filter| {
        let made = b.create_sampler(&SamplerDesc {
            min: filter,
            mag: filter,
            mip: filter,
            address: [AddressMode::Clamp; 3],
            lod_range: [0; 2],
            anisotropy: 1,
            compare: None,
            border: BorderColor::TransparentBlack,
        });
        made.expect("create_sampler")
    });
    for textures in [false, true] {
        let p = program(&mut b, &source(textures), "vs", "fs");
        for single in 0..MANY {
            // The two textures of numbers no filter takes.
            let unfiltered = |n: usize| n == single || n == (single + 2) % MANY;
            enum Held<B: Gpu> {
                Buffer(B::Buffer),
                Texture(B::Texture, B::TextureView),
            }
            // A red of its own at each binding, in its buffer at a place of its own; a texture of single numbers holds no other colour.
            let red =
                |n: usize, later: bool| 0.1 * (n + 1) as f32 + f32::from(u8::from(later)) * 0.3;
            let place = |n: usize| 256 * ((n + single) % MANY) as u64;
            let write = |b: &mut B, held: &Held<B>, n: usize, later: bool| match held {
                Held::Buffer(held) => {
                    let bytes = floats(&[red(n, later), 0.0, 0.0, 1.0]);
                    b.write_buffer(held, place(n), &bytes, WriteMode::Ordered);
                }
                Held::Texture(held, _) => {
                    let bytes = match unfiltered(n) {
                        true => floats(&[red(n, later)]),
                        false => vec![unorm8(red(n, later)), 0, 0, 255],
                    };
                    let at = region(held, 0, 0, 0, 0);
                    b.write_texture(&at, extent(1, 1, 1), &bytes, 4, 1, WriteMode::Ordered);
                }
            };
            let held: Vec<Held<B>> = (0..MANY)
                .map(|n| match textures {
                    false => {
                        let usage = BufferUsage::UNIFORM | BufferUsage::COPY_DST;
                        Held::Buffer(buffer(&mut b, 256 * MANY as u64, usage))
                    }
                    true => {
                        let format = match unfiltered(n) {
                            true => Format::R32Float,
                            false => Format::Rgba8Unorm,
                        };
                        let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
                        let made = texture(&mut b, format, (1, 1), 1, 1, usage);
                        let seen = view(&mut b, &made, format);
                        Held::Texture(made, seen)
                    }
                })
                .collect();
            for (n, one) in held.iter().enumerate() {
                write(&mut b, one, n, false);
            }
            let mut entries: Vec<_> = held
                .iter()
                .enumerate()
                .map(|(n, one)| match one {
                    Held::Buffer(buffer) => BindingEntry {
                        binding: n as u32,
                        stages: StageSet::FRAGMENT,
                        resource: BindingResource::UniformBuffer(BufferRange {
                            buffer,
                            offset: place(n),
                            size: 16,
                        }),
                    },
                    Held::Texture(_, view) => loaded::<B>(32 + n as u32, view),
                })
                .collect();
            entries.push(loaded::<B>(40, &filtered));
            for (binding, sampler) in [(16, &nearest), (17, &linear)] {
                entries.push(BindingEntry {
                    binding,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Sampler(sampler),
                });
            }
            let set = b.create_binding_set(&entries).expect("create_binding_set");
            for turn in 0..2 {
                b.submit();
                let vp = viewport(COLUMNS, 1);
                let list = Topology::TriangleList;
                let draw = DrawCall {
                    bindings: [Some(&set), None, None, None],
                    ..call(&p, &bl, &ds, &rs, &vl, &[], &vp, list, vertices(0, 3))
                };
                pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &[draw]);
                // The one written is another at each turn of the outer loop, so that each is the last of its kind to be.
                let later = (single + turn) % MANY;
                write(&mut b, &held[later], later, true);
                let whole = extent(COLUMNS, 1, 1);
                let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), whole, 4);
                let mut want: Vec<u8> = (0..MANY)
                    .flat_map(|n| [unorm8(red(n, false)), 0, 0, 255])
                    .collect();
                want.extend([0, 150, 0, 255]);
                assert_close(&got, &want, 1, 4, MANY + 1);
                write(&mut b, &held[later], later, false);
            }
        }
    }
    ok(&mut b);
}

/// Indices and the arguments of an indirect draw, written after a pass that draws by them, change nothing it drew, in each of three submissions.
pub fn indices_and_arguments_written_after_a_draw_are_a_later_ones<B: Gpu>(mut b: B) {
    let (t, v) = rgba8_target(&mut b, 1);
    let p = program(&mut b, WHITE, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    // Four corners of the target, and one place that a triangle of alone covers nothing.
    let vb = vertex_buffer(&mut b, &[&QUAD[..], &[0.0, 0.0]].concat());
    let made = |b: &mut B, usage, values: &[u32]| {
        let held = buffer(b, values.len() as u64 * 4, usage | BufferUsage::COPY_DST);
        b.write_buffer(&held, 0, &words(values), WriteMode::Discard);
        held
    };
    let indices = made(&mut b, BufferUsage::INDEX, &[0, 1, 2, 3]);
    let indirect = b.caps().features.contains(Features::INDIRECT);
    let args = indirect.then(|| {
        [&[4u32, 1, 0, 0][..], &[4, 1, 0, 0, 0]]
            .map(|values| made(&mut b, BufferUsage::INDIRECT, values))
    });
    for turn in 0..3 {
        for kind in 0..3 {
            let range = match (kind, &args) {
                (0, _) => DrawRange::Indexed {
                    first: 0,
                    count: 4,
                    base_vertex: 0,
                    first_instance: 0,
                    instances: 1,
                },
                (1, Some([args, _])) => DrawRange::Indirect { args, offset: 0 },
                (2, Some([_, args])) => DrawRange::IndexedIndirect { args, offset: 0 },
                _ => continue,
            };
            let streams = [Some(VertexBinding {
                buffer: &vb,
                offset: 0,
            })];
            let index = (kind != 1).then_some(IndexBinding {
                buffer: &indices,
                offset: 0,
                format: IndexFormat::U32,
            });
            let vp = viewport(1, 1);
            let strip = Topology::TriangleStrip;
            let draw = DrawCall {
                index,
                ..call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, range)
            };
            pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &[draw]);
            // Each is of nothing afterwards: every corner in one place, or no vertex.
            let mode = WriteMode::Ordered;
            match (kind, &args) {
                (1, Some([args, _])) => b.write_buffer(args, 0, &words(&[0]), mode),
                (2, Some([_, args])) => b.write_buffer(args, 0, &words(&[0]), mode),
                _ => b.write_buffer(&indices, 0, &words(&[4; 4]), mode),
            }
            let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4);
            assert_eq!(got, [255; 4], "kind {kind}, turn {turn}");
            match (kind, &args) {
                (1, Some([args, _])) => b.write_buffer(args, 0, &words(&[4]), mode),
                (2, Some([_, args])) => b.write_buffer(args, 0, &words(&[4]), mode),
                _ => b.write_buffer(&indices, 0, &words(&[0, 1, 2, 3]), mode),
            }
        }
    }
    ok(&mut b);
}

/// Each of three levels of each of three layers of a texture, of colours, of depth, of both depth and stencil, and of blocks, and of each slice
/// of a volume, holds what was written there, copied out of it at once with the other layers and copied into another texture as many.
pub fn each_level_and_layer_is_written_and_copied_as_its_own<B: Gpu>(mut b: B) {
    const LEVELS: u32 = 3;
    const LAYERS: u32 = 3;
    let kinds = [
        (Format::Rgba8Unorm, false, 1, 4),
        (Format::R32Uint, false, 1, 4),
        (Format::Rgba16Float, false, 1, 8),
        (Format::Depth32Float, false, 1, 4),
        (Format::Depth24PlusStencil8, true, 1, 1),
        (Format::Bc1RgbaUnorm, false, 4, 8),
        (Format::Bgr5a1Unorm, false, 1, 2),
    ];
    let mut tried = 0;
    for (kind, (format, stencil, block, bytes)) in kinds.into_iter().enumerate() {
        // The second is of volumes, whose slices halve with their sides.
        let volume = kind == 1;
        let layers = |level: u32| if volume { 16 >> level } else { LAYERS };
        if !b.caps().formats.uses[format as usize].contains(FormatUse::COPY_OUT) {
            continue;
        }
        tried += 1;
        let usage = TextureUsage::SAMPLE | TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
        let [from, into] = [(); 2].map(|()| {
            let made = b.create_texture(&TextureDesc {
                dimension: match volume {
                    true => TextureDimension::D3,
                    false => TextureDimension::D2,
                },
                format,
                width: 16,
                height: 16,
                depth_or_layers: layers(0),
                mip_levels: LEVELS,
                samples: 1,
                usage,
                cube: false,
                reinterpret: false,
            });
            made.expect("create_texture")
        });
        fn all<B: Gpu>(texture: &B::Texture, level: u32, stencil: bool) -> TextureRegion<'_, B> {
            TextureRegion {
                stencil,
                ..region(texture, level, 0, 0, 0)
            }
        }
        // The bytes of a level's layers, each texel or block one the format holds exactly.
        let held = |level: u32| -> (u32, Vec<u8>) {
            let across = (16 >> level) / block;
            let count = across * across * layers(level);
            let of = |i: u32| -> Vec<u8> {
                let n = 37 * i + 101 * level + 5 * (i / (across * across));
                match format {
                    Format::Depth32Float => ((n % 64) as f32 / 64.0).to_le_bytes().to_vec(),
                    Format::Rgba16Float => (0..4)
                        .flat_map(|c| half::f16::from_f32((n % 97 + c) as f32).to_le_bytes())
                        .collect(),
                    Format::Bc1RgbaUnorm => {
                        bc1_solid([n % 31, n % 63, n % 29].map(|v| v as u16)).to_vec()
                    }
                    _ => (0..bytes).map(|c| (n + 3 * c) as u8).collect(),
                }
            };
            (across, (0..count).flat_map(of).collect())
        };
        let size = |level: u32| extent(16 >> level, 16 >> level, layers(level));
        for level in 0..LEVELS {
            let (across, data) = held(level);
            let at = all(&from, level, stencil);
            let mode = WriteMode::Ordered;
            b.write_texture(&at, size(level), &data, across * bytes, across, mode);
        }
        for level in 0..LEVELS {
            let [from, into] = [&from, &into].map(|t| all(t, level, false));
            b.copy_texture(&from, &into, size(level));
        }
        for (what, texture) in [("written", &from), ("copied", &into)] {
            for level in 0..LEVELS {
                let (across, want) = held(level);
                let len = (across * across * layers(level) * bytes) as usize;
                let source = ReadSource::Texture {
                    region: all(texture, level, stencil),
                    extent: size(level),
                };
                let got = read(&mut b, &source, len);
                assert_eq!(
                    got, want,
                    "{format:?}, stencil {stencil}, level {level}, {what}"
                );
                // The same through a buffer whose rows lie further apart than their texels.
                let pitch = 256;
                let long = u64::from(pitch * across * layers(level));
                let copied = buffer(&mut b, long, BufferUsage::COPY_SRC | BufferUsage::COPY_DST);
                let rows = CopyBufferTexture {
                    buffer: &copied,
                    offset: 0,
                    row_pitch: pitch,
                    rows_per_layer: across,
                };
                b.copy_texture_to_buffer(&all(texture, level, stencil), &rows, size(level));
                let held = read_buffer(&mut b, &copied, 0, long);
                let row = (across * bytes) as usize;
                let tight: Vec<u8> = held
                    .chunks(pitch as usize)
                    .flat_map(|r| r[..row].to_vec())
                    .collect();
                assert_eq!(
                    tight, want,
                    "{format:?}, level {level}, {what}, by a buffer"
                );
            }
        }
    }
    assert!(tried > 1, "formats tried");
    ok(&mut b);
}

/// A triangle one corner of which lies before the nearest depth and another past the farthest covers what lies between the two, and gives each
/// pixel there the value its corners' give: across a target of eight by eight, depth and value rise as a plane does.
pub fn a_triangle_cut_at_both_depths_keeps_its_values_between_them<B: Gpu>(mut b: B) {
    const N: u32 = 8;
    let (t, v) = rgba8_target(&mut b, N);
    const PASSED: &str = "
struct V { @builtin(position) at: vec4<f32>, @location(0) v: f32, @location(1) @interpolate(linear) w: f32 }
@vertex fn vs(@location(0) p: vec2<f32>, @location(1) z: f32) -> V { return V(vec4<f32>(p, z, 1.0), z, 1.0 - z); }
@fragment fn fs(v: V) -> @location(0) vec4<f32> { return vec4<f32>(v.v, v.w, 0.0, 1.0); }
";
    let p = program(&mut b, PASSED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions_and_values(&mut b);
    // The depth of each corner: at the lower left, far to its right and far above it.
    for corners in [
        [-0.51f32, 2.57, 0.53],
        [1.49, -1.61, 0.47],
        [0.21, 1.93, -1.37],
        [0.5, 1.7, 2.3],
    ] {
        let [low, right, above] = corners;
        let vertices_of = [-1.0, -1.0, low, 3.0, -1.0, right, -1.0, 3.0, above];
        let vb = vertex_buffer(&mut b, &vertices_of);
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        let vp = viewport(N, N);
        let list = Topology::TriangleList;
        let draw = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, list, vertices(0, 3));
        pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &[draw]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(N, N, 1), 4);
        let want = picture(N, |x, y| {
            // How far each pixel's centre is from the first corner towards the others.
            let (across, up) = ((x as f32 + 0.5) / 16.0, (N as f32 - y as f32 - 0.5) / 16.0);
            let z = low + across * (right - low) + up * (above - low);
            match (0.0..=1.0).contains(&z) {
                true => [unorm8(z), unorm8(1.0 - z), 0, 255],
                false => [0; 4],
            }
        });
        assert_close(&got, &want, 1, 4, N as usize);
    }
    ok(&mut b);
}

/// Each number of a vector and each column and row of a matrix has its part in what an operation gives: products, choices, truths, swizzles, the
/// members of nested structures and the last of several variables, sixteen answers of four numbers each.
pub fn each_number_of_an_operation_counts<B: Gpu>(mut b: B) {
    const OPERATIONS: &str = "
struct Inner { rows: array<vec4<f32>, 3>, m: mat3x3<f32> }
struct Outer { first: vec4<f32>, nested: array<Inner, 3> }
@group(0) @binding(0) var<uniform> u: Outer;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let a = u.first;
    let b = u.nested[2].rows[2];
    let m = u.nested[1].m;
    let n = u.nested[2].m;
    var one = a;
    var two = b;
    var three = a;
    three = b.wzyx;
    var fourth = vec4<f32>(0.0);
    fourth[2] = b.y;
    fourth[3] = a.w;
    let product = m * n;
    let sum = 0.5 + 0.25 * a;
    let more = a > vec4<f32>(0.25);
    var all = array<vec4<f32>, 16>(
        vec4<f32>(dot(a, b), dot(a.xyz, b.xyz), dot(a.zw, b.zw), 1.0),
        a.wxzy,
        select(a, b, more),
        vec4<f32>(f32(all(more)), f32(any(more)), f32(all(more.zww)), f32(any(more.xxy))),
        vec4<f32>(m * b.xyz, 1.0),
        vec4<f32>(b.xyz * m, 1.0),
        vec4<f32>(product[0], 1.0),
        vec4<f32>(product[2], 1.0),
        sum,
        three,
        fourth,
        vec4<f32>(m[0][2], m[1][2], m[2][2], 1.0),
        vec4<f32>(u.nested[1].m[2][2], n[2][1], u.nested[1].m[1][2], 1.0),
        vec4<f32>((m * 0.5)[2], 1.0),
        one * two,
        u.nested[0].rows[2],
    );
    return all[u32(at.x)];
}";
    type M = [[f32; 3]; 3];
    let a = [0.1f32, 0.2, 0.3, 0.4];
    let rows = |n: usize| -> [[f32; 4]; 3] {
        [0, 1, 2].map(|r| [0, 1, 2, 3].map(|c| 0.05 * (1 + (n + 2 * r + 3 * c) % 11) as f32))
    };
    let columns = |n: usize| -> M {
        [0, 1, 2].map(|c| [0, 1, 2].map(|r| 0.06 * (1 + (2 * n + 3 * c + 5 * r) % 7) as f32))
    };
    let mut given = a.to_vec();
    for n in 0..3 {
        given.extend(rows(n).concat());
        // A column of three numbers takes the place of four.
        given.extend(columns(n).map(|c| [c[0], c[1], c[2], 9.0]).concat());
    }
    let (b_, m, n) = (rows(2)[2], columns(1), columns(2));
    let dot = |x: &[f32], y: &[f32]| x.iter().zip(y).map(|(x, y)| x * y).sum::<f32>();
    let times = |m: &M, v: [f32; 3]| [0, 1, 2].map(|r| dot(&[m[0][r], m[1][r], m[2][r]], &v));
    let of = |v: [f32; 3]| [v[0], v[1], v[2], 1.0];
    let xyz = [b_[0], b_[1], b_[2]];
    let want: [[f32; 4]; 16] = [
        [
            dot(&a, &b_),
            dot(&a[..3], &xyz),
            dot(&a[2..], &b_[2..]),
            1.0,
        ],
        [a[3], a[0], a[2], a[1]],
        [a[0], a[1], b_[2], b_[3]],
        [0.0, 1.0, 1.0, 0.0],
        of(times(&m, xyz)),
        of(m.map(|column| dot(&column, &xyz))),
        of(times(&m, n[0])),
        of(times(&m, n[2])),
        a.map(|v| 0.5 + 0.25 * v),
        [b_[3], b_[2], b_[1], b_[0]],
        [0.0, 0.0, b_[1], a[3]],
        of([m[0][2], m[1][2], m[2][2]]),
        of([m[2][2], n[2][1], m[1][2]]),
        of(m[2].map(|v| 0.5 * v)),
        [0, 1, 2, 3].map(|c| a[c] * b_[c]),
        rows(0)[2],
    ];
    let bytes = floats(&given);
    let usage = BufferUsage::UNIFORM | BufferUsage::COPY_DST;
    let held = buffer(&mut b, bytes.len() as u64, usage);
    b.write_buffer(&held, 0, &bytes, WriteMode::Discard);
    let set = b.create_binding_set(&[BindingEntry {
        binding: 0,
        stages: StageSet::FRAGMENT,
        resource: BindingResource::UniformBuffer(BufferRange {
            buffer: &held,
            offset: 0,
            size: bytes.len() as u64,
        }),
    }]);
    let set = set.expect("create_binding_set");
    let p = program(&mut b, OPERATIONS, "vs", "fs");
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (16, 1), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = b.create_vertex_layout(&VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    });
    let vl = vl.expect("create_vertex_layout");
    let vp = viewport(16, 1);
    let list = Topology::TriangleList;
    let draw = DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(&p, &bl, &ds, &rs, &vl, &[], &vp, list, vertices(0, 3))
    };
    pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &[draw]);
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(16, 1, 1), 4);
    let want: Vec<u8> = want.iter().flatten().map(|v| unorm8(*v)).collect();
    assert_close(&got, &want, 1, 4, 16);
    ok(&mut b);
}

/// A sample between two of four levels is of those two, as much of each as it lies near it, wherever among the four they are.
pub fn a_sample_between_two_levels_is_of_those_two<B: Gpu>(mut b: B) {
    const MIXED: &str = "
@group(0) @binding(32) var t: texture_2d<f32>;
@group(0) @binding(16) var s: sampler;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    return textureSampleLevel(t, s, vec2<f32>(0.5), floor(at.x) * 0.25);
}";
    const N: u32 = 16;
    let levels = [20u8, 220, 60, 140];
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let t = texture(&mut b, Format::Rgba8Unorm, (8, 8), 1, 4, usage);
    for (level, value) in (0..).zip(levels) {
        let side = 8 >> level;
        let bytes = vec![value; 4 * (side * side) as usize];
        let at = region(&t, level, 0, 0, 0);
        let mode = WriteMode::Ordered;
        b.write_texture(&at, extent(side, side, 1), &bytes, 4 * side, side, mode);
    }
    let seen = b.create_view(
        &t,
        &TextureViewDesc {
            format: Format::Rgba8Unorm,
            dimension: ViewDimension::D2,
            base_mip: 0,
            mip_count: 4,
            base_layer: 0,
            layer_count: 1,
            stencil: false,
        },
    );
    let seen = seen.expect("create_view");
    let sampler = b.create_sampler(&SamplerDesc {
        min: Filter::Nearest,
        mag: Filter::Nearest,
        mip: Filter::Linear,
        address: [AddressMode::Clamp; 3],
        lod_range: [0.0f32.to_bits(), 32.0f32.to_bits()],
        anisotropy: 1,
        compare: None,
        border: BorderColor::TransparentBlack,
    });
    let sampler = sampler.expect("create_sampler");
    let set = b.create_binding_set(&[
        loaded::<B>(32, &seen),
        BindingEntry {
            binding: 16,
            stages: StageSet::FRAGMENT,
            resource: BindingResource::Sampler(&sampler),
        },
    ]);
    let set = set.expect("create_binding_set");
    let (target, tv) = rgba8_target(&mut b, N);
    let p = program(&mut b, MIXED, "vs", "fs");
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = b.create_vertex_layout(&VertexLayoutDesc {
        streams: [None; MAX_VERTEX_STREAMS],
        attributes: [None; MAX_VERTEX_STREAMS],
    });
    let vl = vl.expect("create_vertex_layout");
    let vp = viewport(N, N);
    let list = Topology::TriangleList;
    let draw = DrawCall {
        bindings: [Some(&set), None, None, None],
        ..call(&p, &bl, &ds, &rs, &vl, &[], &vp, list, vertices(0, 3))
    };
    pass_of(
        &mut b,
        &color_pass::<B>(&tv, LoadOp::Clear([0; 4])),
        &[draw],
    );
    let got = read_texture(&mut b, region(&target, 0, 0, 0, 0), extent(N, 1, 1), 4);
    for (x, texel) in got.as_chunks::<4>().0.iter().enumerate() {
        let (low, part) = (x / 4, (x % 4) as f32 / 4.0);
        let of = |level: usize| f32::from(levels[level.min(3)]);
        let want = of(low) * (1.0 - part) + of(low + 1) * part;
        // Direct3D weighs two levels in steps of 1/256 at least.
        let close = texel.iter().all(|v| (f32::from(*v) - want).abs() < 1.5);
        assert!(close, "level {low} and {part}: {texel:?}, not {want}");
    }
    ok(&mut b);
}

/// The last texel of each of four levels of each of three layers is loaded from that level and layer, whose own size and place it has.
pub fn each_level_is_loaded_by_its_own_size<B: Gpu>(mut b: B) {
    const LOADED: &str = "
@group(0) @binding(35) var t: texture_2d_array<f32>;
@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32(i & 1u) * 4.0 - 1.0, f32(i >> 1u) * 4.0 - 1.0, 0.5, 1.0);
}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {
    let level = i32(at.x) / 3;
    let end = vec2<i32>(textureDimensions(t, level)) - 1;
    return textureLoad(t, end, i32(at.x) % 3, level);
}";
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let t = texture(&mut b, Format::Rgba8Unorm, (8, 8), 3, 4, usage);
    let mut want = Vec::new();
    for level in 0..4u32 {
        let side = 8 >> level;
        for layer in 0..3 {
            let texel = |i: u32| [i as u8, 40 * level as u8, 60 * layer as u8, 255];
            let bytes: Vec<u8> = (0..side * side).flat_map(texel).collect();
            let at = region(&t, level, layer, 0, 0);
            let mode = WriteMode::Ordered;
            b.write_texture(&at, extent(side, side, 1), &bytes, 4 * side, side, mode);
            want.extend(texel(side * side - 1));
        }
    }
    let seen = b.create_view(
        &t,
        &TextureViewDesc {
            format: Format::Rgba8Unorm,
            dimension: ViewDimension::D2Array,
            base_mip: 0,
            mip_count: 4,
            base_layer: 0,
            layer_count: 3,
            stencil: false,
        },
    );
    let got = drawn_row(&mut b, LOADED, 35, &seen.expect("create_view"), false);
    assert_eq!(got[..48], want);
    ok(&mut b);
}

/// What a device lacks for a stream or for a factor of a blend is refused by its name whichever of several streams, targets and factors asks
/// for it, and taken where the device has it.
pub fn each_stream_and_factor_that_a_device_lacks_is_refused<B: Gpu>(mut b: B) {
    let has = b.caps().features;
    let answer = |feature: Features| match has.contains(feature) {
        true => None,
        false => Some(GpuError::Absent(feature)),
    };
    for stepped in 0..4 {
        let mut desc = VertexLayoutDesc {
            streams: [None; MAX_VERTEX_STREAMS],
            attributes: [None; MAX_VERTEX_STREAMS],
        };
        for n in 0..4 {
            let step = match n == stepped {
                true => StepMode::Instance(3),
                false => StepMode::Vertex,
            };
            desc.streams[n] = Some(VertexStream { stride: 8, step });
            desc.attributes[n] = Some(VertexAttribute {
                location: n as u32,
                stream: n as u8,
                offset: 0,
                format: VertexFormat::Float32x2,
            });
        }
        let got = b.create_vertex_layout(&desc).err();
        assert_eq!(got, answer(Features::INSTANCE_STEP_RATE), "{stepped}");
    }
    if !has.contains(Features::INDEPENDENT_BLEND) {
        return ok(&mut b);
    }
    for (target, place) in (0..3).flat_map(|t| (0..4).map(move |p| (t, p))) {
        for (factor, feature) in [
            (BlendFactor::ConstantAlpha, Features::BLEND_CONSTANT_ALPHA),
            (BlendFactor::Src1Alpha, Features::DUAL_SOURCE_BLEND),
        ] {
            let mut factors = [BlendFactor::One; 4];
            factors[place] = factor;
            let [a, c, d, e] = factors;
            let part = |src, dst| BlendComponent {
                src,
                dst,
                op: BlendOp::Add,
            };
            let mut targets = [opaque(); MAX_COLOR_TARGETS];
            targets[target].blend = Some((part(a, c), part(d, e)));
            let got = b.create_blend(&BlendDesc {
                targets,
                same_for_all: false,
                alpha_to_coverage: false,
                logic_op: None,
            });
            let what = format!("{factor:?} at {place} of target {target}");
            assert_eq!(got.err(), answer(feature), "{what}");
        }
    }
    ok(&mut b);
}

/// Each of as many targets of whole numbers as there may be is cleared to numbers that no float holds, signed and not.
pub fn each_target_is_cleared_to_numbers_no_float_holds<B: Gpu>(mut b: B) {
    let count = b.caps().limits.color_targets as usize;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    for first in [Format::R32Uint, Format::R32Sint] {
        let formats: Vec<_> = (0..count)
            .map(|n| match (n % 2 == 0) == (first == Format::R32Uint) {
                true => Format::R32Uint,
                false => Format::R32Sint,
            })
            .collect();
        let made: Vec<_> = formats
            .iter()
            .map(|&format| {
                let made = texture(&mut b, format, (2, 2), 1, 1, usage);
                let seen = view(&mut b, &made, format);
                (made, seen)
            })
            .collect();
        // An odd number of more than 24 bits, whose top bit is set in every other.
        let value = |n: usize| 0x0100_0001 + ((n as u32) << 28) + 2 * n as u32;
        let mut colors: [_; MAX_COLOR_TARGETS] = Default::default();
        for (n, (slot, (_, seen))) in colors.iter_mut().zip(&made).enumerate() {
            let load = LoadOp::Clear([value(n); 4]);
            *slot = color_pass::<B>(seen, load).colors[0].take();
        }
        let cleared = PassDesc {
            colors,
            depth: None,
            empty: None,
            occlusion: None,
        };
        pass_of(&mut b, &cleared, &[]);
        for (n, (made, _)) in made.iter().enumerate() {
            let got = read_texture(&mut b, region(made, 0, 0, 0, 0), extent(2, 2, 1), 4);
            assert_eq!(
                got,
                value(n).to_le_bytes().repeat(4),
                "target {n} of {formats:?}"
            );
        }
    }
    ok(&mut b);
}

/// What a pass draws into and resolves from may be destroyed once the pass is recorded: what it resolved into holds what was drawn.
pub fn a_target_destroyed_after_its_pass_is_resolved_whole<B: Gpu>(mut b: B) {
    for turn in 0..2u8 {
        let Some((samples, seen)) = four_sample_target(&mut b, 4) else {
            return;
        };
        let (t, v) = rgba8_target(&mut b, 4);
        let colour = [f32::from(turn), 1.0, 0.0, 1.0];
        let mut pass = color_pass::<B>(&seen, LoadOp::Clear(f32_bits(colour)));
        if let Some(color) = &mut pass.colors[0] {
            color.resolve = Some(&v);
        }
        pass_of(&mut b, &pass, &[]);
        b.destroy(Object::TextureView(seen));
        b.destroy(Object::Texture(samples));
        b.submit();
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(4, 4, 1), 4);
        assert_eq!(got, colour.map(unorm8).repeat(16), "turn {turn}");
    }
    ok(&mut b);
}

/// Of draws of one pass whose blend constants take turns, each blends by its own.
pub fn blend_constants_that_take_turns_are_each_draws_own<B: Gpu>(mut b: B) {
    const N: u32 = 6;
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let t = texture(&mut b, Format::Rgba8Unorm, (1, N), 1, 1, usage);
    let v = view(&mut b, &t, Format::Rgba8Unorm);
    let p = program(&mut b, WHITE, "vs", "fs");
    let part = BlendComponent {
        src: BlendFactor::Constant,
        dst: BlendFactor::Zero,
        op: BlendOp::Add,
    };
    let target = RenderTargetBlend {
        blend: Some((part, part)),
        writes: ColorWrites::all(),
    };
    let bl = blend(&mut b, target);
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vb = quad(&mut b);
    let constants = [
        [0.2, 0.4, 0.6, 0.8],
        [0.4, 0.4, 0.6, 0.8],
        [0.2, 0.4, 0.6, 1.0],
    ];
    let order = [0, 1, 0, 2, 0, 1];
    b.begin_pass(&color_pass::<B>(&v, LoadOp::Clear([0; 4])));
    for (n, which) in order.into_iter().enumerate() {
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        let vp = [row(n as u32, 1)];
        let strip = Topology::TriangleStrip;
        b.draw(&DrawCall {
            blend_constant: f32_bits(constants[which]),
            ..call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4))
        });
    }
    b.end_pass();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(1, N, 1), 4);
    let want: Vec<u8> = order
        .iter()
        .flat_map(|&c| constants[c].map(unorm8))
        .collect();
    assert_eq!(got, want);
    ok(&mut b);
}

/// The depth a pass only reads, while it writes the stencil beside it, is loaded by a draw from whichever set and whichever of three bindings of the
/// set it is bound at.
pub fn a_depth_a_pass_only_reads_is_loaded_from_each_set<B: Gpu>(mut b: B) {
    let format = Format::Depth24PlusStencil8;
    let uses = FormatUse::DEPTH_STENCIL | FormatUse::SAMPLE;
    if !b.caps().formats.uses[format as usize].contains(uses) {
        return;
    }
    let usage = TextureUsage::RENDER | TextureUsage::SAMPLE;
    let both = texture(&mut b, format, (2, 2), 1, 1, usage);
    let whole = view(&mut b, &both, format);
    let (t, v) = rgba8_target(&mut b, 2);
    let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
    let beside = texture(&mut b, Format::Rgba8Unorm, (1, 1), 1, 1, usage);
    let at = region(&beside, 0, 0, 0, 0);
    b.write_texture(&at, extent(1, 1, 1), &[51; 4], 4, 1, WriteMode::Ordered);
    let beside = view(&mut b, &beside, Format::Rgba8Unorm);
    let bl = blend(&mut b, opaque());
    let counted = StencilFace {
        compare: CompareFn::Always,
        fail: StencilOp::Keep,
        depth_fail: StencilOp::Keep,
        pass: StencilOp::IncrementClamp,
    };
    let ds = b.create_depth_stencil(&DepthStencilDesc {
        depth_compare: None,
        depth_write: false,
        stencil: Some((counted, counted)),
        stencil_read_mask: [0xff; 2],
        stencil_write_mask: [0xff; 2],
        depth_bounds: None,
    });
    let ds = ds.expect("create_depth_stencil");
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vb = quad(&mut b);
    for (group, place) in (0..MAX_BINDING_SETS).flat_map(|g| (0..3).map(move |p| (g, p))) {
        // Every set binds three textures, the one place of one of them the depth.
        let names = |g: usize, n: usize| format!("t{g}{n}");
        let places = || (0..MAX_BINDING_SETS).flat_map(|g| (0..3).map(move |n| (g, n)));
        let declared: String = places()
            .map(|(g, n)| {
                let kind = match (g, n) == (group, place) {
                    true => "texture_depth_2d",
                    false => "texture_2d<f32>",
                };
                format!(
                    "@group({g}) @binding({}) var {}: {kind};\n",
                    32 + n,
                    names(g, n)
                )
            })
            .collect();
        let reds: String = places()
            .filter(|at| *at != (group, place))
            .map(|(g, n)| format!(" + textureLoad({}, vec2<i32>(0), 0).r", names(g, n)))
            .collect();
        let source = format!(
            "{declared}
@vertex fn vs(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> {{ return vec4<f32>(p, 0.5, 1.0); }}
@fragment fn fs(@builtin(position) at: vec4<f32>) -> @location(0) vec4<f32> {{
    return vec4<f32>(textureLoad({}, vec2<i32>(at.xy), 0), (0.0 {reds}) / 11.0, 0.0, 1.0);
}}",
            names(group, place)
        );
        let p = program(&mut b, &source, "vs", "fs");
        let sets: Vec<_> = (0..MAX_BINDING_SETS)
            .map(|g| {
                let entries: Vec<_> = (0..3)
                    .map(|n| {
                        let seen = if (g, n) == (group, place) {
                            &whole
                        } else {
                            &beside
                        };
                        loaded::<B>(32 + n as u32, seen)
                    })
                    .collect();
                b.create_binding_set(&entries).expect("create_binding_set")
            })
            .collect();
        let depth = 0.25 + 0.05 * (3 * group + place) as f32;
        let mut pass = color_pass::<B>(&v, LoadOp::Clear([0; 4]));
        let mut attached = |b: &mut B, depth_ops, draws: &[DrawCall<'_, B>]| {
            pass.depth = Some(DepthAttachment {
                view: &whole,
                depth: Some(depth_ops),
                stencil: Some(AspectOps {
                    load: LoadOp::Clear(3),
                    store: StoreOp::Store,
                    read_only: false,
                }),
            });
            pass_of(b, &pass, draws);
        };
        let written = AspectOps {
            load: LoadOp::Clear(depth.to_bits()),
            store: StoreOp::Store,
            read_only: false,
        };
        attached(&mut b, written, &[]);
        let read = AspectOps {
            load: LoadOp::Load,
            store: StoreOp::Store,
            read_only: true,
        };
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        let vp = viewport(2, 2);
        let strip = Topology::TriangleStrip;
        let draw = DrawCall {
            bindings: [0, 1, 2, 3].map(|g| Some(&sets[g])),
            ..call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4))
        };
        attached(&mut b, read, &[draw]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(2, 2, 1), 4);
        assert_close(&got, &[unorm8(depth), 51, 0, 255].repeat(4), 1, 4, 2);
    }
    ok(&mut b);
}

/// Rows longer than the least pitch an API takes, bound at no place it takes, are copied into each of three layers and out again.
pub fn long_rows_are_copied_at_any_pitch_and_place<B: Gpu>(mut b: B) {
    let usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST | TextureUsage::SAMPLE;
    let t = texture(&mut b, Format::Rgba8Unorm, (100, 3), 3, 1, usage);
    let (pitch, offset, rows) = (404usize, 12usize, 4usize);
    let long = offset + pitch * rows * 3;
    let given = pattern(long, 9);
    let copies = BufferUsage::COPY_SRC | BufferUsage::COPY_DST;
    let from = buffer(&mut b, long as u64, copies);
    b.write_buffer(&from, 0, &given, WriteMode::Discard);
    fn side<B: Gpu>(buffer: &B::Buffer) -> CopyBufferTexture<'_, B> {
        CopyBufferTexture {
            buffer,
            offset: 12,
            row_pitch: 404,
            rows_per_layer: 4,
        }
    }
    let at = region(&t, 0, 0, 0, 0);
    b.copy_buffer_to_texture(&side::<B>(&from), &at, extent(100, 3, 3));
    let row = |layer: usize, y: usize| {
        let first = offset + pitch * (rows * layer + y);
        first..first + 400
    };
    let tight: Vec<u8> = (0..3)
        .flat_map(|layer| (0..3).map(move |y| (layer, y)))
        .flat_map(|(layer, y)| given[row(layer, y)].to_vec())
        .collect();
    let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(100, 3, 3), 4);
    assert_eq!(got, tight, "copied in");
    let into = buffer(&mut b, long as u64, copies);
    let kept = vec![0x5a; long];
    b.write_buffer(&into, 0, &kept, WriteMode::Discard);
    let at = region(&t, 0, 0, 0, 0);
    b.copy_texture_to_buffer(&at, &side::<B>(&into), extent(100, 3, 3));
    let mut want = kept;
    for (layer, y) in (0..3).flat_map(|layer| (0..3).map(move |y| (layer, y))) {
        want[row(layer, y)].copy_from_slice(&given[row(layer, y)]);
    }
    let got = read_buffer(&mut b, &into, 0, long as u64);
    assert_eq!(got, want, "copied out");
    ok(&mut b);
}

/// A program of three outputs and a depth drawn where there is no depth target gives each output and each of its three inputs as with one.
pub fn a_programs_depth_among_many_outputs_goes_nowhere<B: Gpu>(mut b: B) {
    const MANY_OUTPUTS: &str = "
struct V {
    @builtin(position) at: vec4<f32>,
    @location(0) @interpolate(flat) x: f32,
    @location(1) @interpolate(flat) y: f32,
    @location(2) @interpolate(flat) z: f32,
}
struct O { @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32>, @builtin(frag_depth) d: f32 }
@vertex fn vs(@location(0) p: vec2<f32>) -> V { return V(vec4<f32>(p, 0.5, 1.0), 0.2, 0.4, 0.6); }
@fragment fn fs(
    @location(0) @interpolate(flat) x: f32,
    @location(1) @interpolate(flat) y: f32,
    @location(2) @interpolate(flat) z: f32,
) -> O {
    return O(vec4<f32>(x, y, z, 1.0), vec4<f32>(z, x, y, 1.0), vec4<f32>(y, z, x, 1.0), 0.75);
}";
    let p = program(&mut b, MANY_OUTPUTS, "vs", "fs");
    let made: Vec<_> = (0..3).map(|_| rgba8_target(&mut b, 1)).collect();
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vb = quad(&mut b);
    let mut pass = color_pass::<B>(&made[0].1, LoadOp::Load);
    for (slot, (_, view)) in pass.colors.iter_mut().zip(&made) {
        *slot = color_pass::<B>(view, LoadOp::Clear([0; 4])).colors[0].take();
    }
    let streams = [Some(VertexBinding {
        buffer: &vb,
        offset: 0,
    })];
    let vp = viewport(1, 1);
    let strip = Topology::TriangleStrip;
    let draw = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4));
    pass_of(&mut b, &pass, &[draw]);
    let (x, y, z) = (51, 102, 153);
    for ((t, _), want) in made
        .iter()
        .zip([[x, y, z, 255], [z, x, y, 255], [y, z, x, 255]])
    {
        let got = read_texture(&mut b, region(t, 0, 0, 0, 0), extent(1, 1, 1), 4);
        assert_eq!(got, want);
    }
    ok(&mut b);
}

/// A shader is of the stage of the entry point it names, whichever of the module's four that is.
pub fn each_of_four_entry_points_is_of_its_own_stage<B: Gpu>(mut b: B) {
    const FOUR: &str = "
@vertex fn one(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p * 0.0, 0.5, 1.0); }
@fragment fn two() -> @location(0) vec4<f32> { return vec4<f32>(0.2, 0.4, 0.6, 1.0); }
@vertex fn three(@location(0) p: vec2<f32>) -> @builtin(position) vec4<f32> { return vec4<f32>(p, 0.5, 1.0); }
@fragment fn four() -> @location(0) vec4<f32> { return vec4<f32>(0.8, 0.2, 0.4, 1.0); }";
    let (t, v) = rgba8_target(&mut b, 1);
    let bl = blend(&mut b, opaque());
    let ds = depth_test(&mut b, None, false);
    let rs = raster(&mut b, CullMode::None);
    let vl = positions(&mut b);
    let vb = quad(&mut b);
    for (vs, fs, want) in [
        ("one", "two", [0; 4]),
        ("three", "two", [51, 102, 153, 255]),
        ("three", "four", [204, 51, 102, 255]),
        ("one", "four", [0; 4]),
    ] {
        let p = program(&mut b, FOUR, vs, fs);
        let streams = [Some(VertexBinding {
            buffer: &vb,
            offset: 0,
        })];
        let vp = viewport(1, 1);
        let strip = Topology::TriangleStrip;
        let draw = call(&p, &bl, &ds, &rs, &vl, &streams, &vp, strip, vertices(0, 4));
        pass_of(&mut b, &color_pass::<B>(&v, LoadOp::Clear([0; 4])), &[draw]);
        let got = read_texture(&mut b, region(&t, 0, 0, 0, 0), extent(1, 1, 1), 4);
        assert_eq!(got, want, "{vs} {fs}");
    }
    ok(&mut b);
}
