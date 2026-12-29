//! Rules over a series hold for its third and later members as for its first two: the targets of a capture, the streams of a draw and the
//! attributes of each, the levels and layers a view reads, the slices a pass draws into, the factors of a blend and the queries of a pass.
//! And each of two calls of one kind is recorded as itself.

use super::several::*;
use crate::recorder::{contents, full, texture_bytes, with_caps};
use crate::stream::{Call, Dispatch, Draw, Pass, Range};
use crate::{Id, Recorder};
use std::array::from_fn;
use wcontainers_gpu::{caps::*, draw::*, error::*, format::*, resource::*, shader::*, state::*, *};

/// A buffer of `values`, for every use.
fn holding(r: &mut Recorder, values: &[u32]) -> Id {
    let made = buffer(r, 4 * values.len() as u64, BufferUsage::all());
    let bytes: Vec<u8> = values.iter().flat_map(|v| v.to_le_bytes()).collect();
    r.write_buffer(&made, 0, &bytes, WriteMode::Discard);
    made
}

/// The words of a buffer from `offset` on.
fn words(r: &mut Recorder, buffer: &Id, offset: u64, count: usize) -> Vec<u32> {
    let mut got = vec![0; 4 * count];
    let size = got.len() as u64;
    let source = ReadSource::Buffer {
        buffer,
        offset,
        size,
    };
    r.read_back_now(&source, &mut got).unwrap();
    let words = got.as_chunks::<4>().0.iter();
    words.map(|w| u32::from_le_bytes(*w)).collect()
}

/// A capture of three outputs by three instances of three vertices goes into three targets, each of which holds every vertex of its own;
/// one that ends past its buffer or is too short is refused, whichever it is, and each texture the program reads is in use after it.
#[test]
fn each_of_three_capture_targets_is_its_outputs() {
    let source = "
struct Out {
    @builtin(position) p: vec4<f32>,
    @location(0) @interpolate(flat) a: u32,
    @location(1) @interpolate(flat) b: u32,
    @location(2) @interpolate(flat) c: u32,
}
@group(0) @binding(32) var t: texture_2d<u32>;
@group(0) @binding(33) var u: texture_2d<u32>;
@group(0) @binding(34) var v: texture_2d<u32>;
@vertex fn vs(@builtin(vertex_index) i: u32, @builtin(instance_index) k: u32) -> Out {
    let zero = textureLoad(t, vec2<i32>(0), 0).r + textureLoad(u, vec2<i32>(0), 0).r + textureLoad(v, vec2<i32>(0), 0).r;
    let n = 10u * k + i + zero;
    return Out(vec4<f32>(0.0, 0.0, 0.0, 1.0), 100u + n, 200u + n, 300u + n);
}";
    // Which target is another than it should be, and how: its offset and its size.
    let cases = (0..3).flat_map(|at| [(at, 0, 32), (at, 36, 36), (at, 0, 76)]);
    for (at, offset, size) in cases.chain([(3, 0, 0)]) {
        let mut r = full();
        let vs = shader(&mut r, source, "vs", ShaderStage::Vertex);
        let p = r.create_program(&Program::Render {
            vertex: &vs,
            fragment: None,
        });
        let p = p.unwrap();
        let textures: [Id; 3] = from_fn(|_| texture(&mut r, Format::R32Uint, SIZE, 1, 1));
        let views = textures.map(|t| level(&mut r, &t, Format::R32Uint, 0));
        let entries: [_; 3] = from_fn(|n| (32 + n as u32, BindingResource::Texture(&views[n])));
        let read = set(&mut r, StageSet::VERTEX, entries).unwrap();
        let b = blocks(&mut r);
        let targets: [Id; 3] = from_fn(|_| buffer(&mut r, 72, BufferUsage::all()));
        let given: [_; 3] = from_fn(|n| match n == at {
            true => range(&targets[n], offset, size),
            false => range(&targets[n], 4 * n as u64, 36),
        });
        let call = DrawCall {
            bindings: [Some(&read), None, None, None],
            range: DrawRange::Vertices {
                first: 0,
                count: 3,
                first_instance: 0,
                instances: 3,
            },
            ..cover(&b, &p)
        };
        let done = r.capture_vertices(&call, &given, false);
        // The second case of each is a target of the last half of its buffer, which holds all of it.
        if at < 3 && (offset, size) != (36, 36) {
            let refused = Err(GpuError::Invalid("capture_vertices refused"));
            assert_eq!(done, refused, "target {at} of {size} from {offset}");
            continue;
        }
        assert_eq!(done, Ok(()));
        healthy(&r);
        let told: Vec<_> = given
            .iter()
            .map(|t| (*t.buffer, t.offset, t.size))
            .collect();
        match r.calls.last() {
            Some(Call::CaptureVertices(_, targets, false, Ok(()))) => assert_eq!(*targets, told),
            other => panic!("{other:?}"),
        }
        for (n, texture) in textures.iter().enumerate() {
            assert!(texels_in_use(&mut r, texture, (0, 0), 1), "texture {n}");
        }
        for (n, target) in given.iter().enumerate() {
            let got = words(&mut r, target.buffer, target.offset, 9);
            let own = 100 * (n as u32 + 1);
            let want = [0, 10, 20].map(|k| [0, 1, 2].map(|i| own + k + i)).concat();
            assert_eq!(got, want, "target {n}");
        }
    }
}

/// The bindings of a dispatch's one stage are counted, each kind against the limit of its own.
#[test]
fn each_kind_of_binding_of_a_dispatch_has_its_limit() {
    for kind in 0..4 {
        for count in [2, 3] {
            let mut r = with_caps(|c| {
                let own = |n| if n == kind { 2 } else { 1 };
                c.limits.uniform_buffers_per_stage = own(0);
                c.limits.textures_per_stage = own(1);
                c.limits.samplers_per_stage = own(2);
                c.limits.storage_buffers_per_stage = own(3);
            });
            let p = compute(&mut r, "@compute @workgroup_size(1) fn f() {}").unwrap();
            let bytes = buffer(&mut r, 256, BUFFER);
            let read = texture(&mut r, Format::Rgba8Unorm, SIZE, 1, 1);
            let read = level(&mut r, &read, Format::Rgba8Unorm, 0);
            let sampler = r.create_sampler(&SamplerDesc {
                min: Filter::Nearest,
                mag: Filter::Nearest,
                mip: Filter::Nearest,
                address: [AddressMode::Clamp; 3],
                lod_range: [0, 0],
                anisotropy: 1,
                compare: None,
                border: BorderColor::TransparentBlack,
            });
            let sampler = sampler.unwrap();
            let bound = |n| match kind {
                0 => (n, BindingResource::UniformBuffer(range(&bytes, 0, 256))),
                1 => (32 + n, BindingResource::Texture(&read)),
                2 => (16 + n, BindingResource::Sampler(&sampler)),
                _ => (160 + n, storage(&bytes, 0, false)),
            };
            let s = set(&mut r, StageSet::COMPUTE, (0..count).map(bound)).unwrap();
            let done = dispatch(&mut r, &p, Some(&s), [1; 3]);
            assert_eq!(done.is_ok(), count == 2, "kind {kind}, {count}");
            let why = "bindings of one stage past a limit per stage";
            assert_eq!(r.violations, vec![why; usize::from(count > 2)]);
        }
    }
}

/// A texture of three levels of three layers, or of eight slices and four levels.
fn deep(r: &mut Recorder, dimension: TextureDimension) -> Id {
    let volume = dimension == TextureDimension::D3;
    let made = r.create_texture(&TextureDesc {
        dimension,
        format: Format::Rgba8Unorm,
        width: 8,
        height: 8,
        depth_or_layers: if volume { 8 } else { 3 },
        mip_levels: if volume { 4 } else { 3 },
        samples: 1,
        usage: TEXTURE,
        cube: false,
        reinterpret: false,
    });
    made.unwrap()
}

fn view_of(
    r: &mut Recorder,
    texture: &Id,
    dimension: ViewDimension,
    (base_mip, mip_count): (u32, u32),
    (base_layer, layer_count): (u32, u32),
) -> Id {
    let made = r.create_view(
        texture,
        &TextureViewDesc {
            format: Format::Rgba8Unorm,
            dimension,
            base_mip,
            mip_count,
            base_layer,
            layer_count,
            stencil: false,
        },
    );
    made.unwrap()
}

/// A draw binds no level and no layer that its pass draws into, whichever of three of each it is, and any that it leaves out.
#[test]
fn a_draw_reads_no_level_and_layer_of_three_that_it_writes() {
    for (mip, layer) in (0..3).flat_map(|m| (0..3).map(move |l| (m, l))) {
        for (mips, layers) in [(3, 3), (2, 3), (3, 2)] {
            let mut r = full();
            let t = deep(&mut r, TextureDimension::D2);
            let into = view_of(&mut r, &t, ViewDimension::D2, (mip, 1), (layer, 1));
            let read = view_of(&mut r, &t, ViewDimension::D2Array, (0, mips), (0, layers));
            let entries = [(35, BindingResource::Texture(&read))];
            let s = set(&mut r, StageSet::FRAGMENT, entries).unwrap();
            let b = blocks(&mut r);
            let p = program(&mut r, COVER, "white");
            r.begin_pass(&pass(&[into], None));
            r.draw(&DrawCall {
                bindings: [Some(&s), None, None, None],
                ..cover(&b, &p)
            });
            let why = "a subresource bound for reading while it is a written attachment";
            let meets = mip < mips && layer < layers;
            let what = format!("level {mip}, layer {layer} of {mips}, {layers}");
            assert_eq!(r.violations, vec![why; usize::from(meets)], "{what}");
        }
    }
}

/// A pass into a slice of a level of a volume uses that slice alone, whichever of eight slices and four levels it is.
#[test]
fn a_pass_uses_the_one_slice_of_the_one_level_it_draws_into() {
    for mip in 0..4u32 {
        let slices = 8 >> mip;
        for slice in 0..slices {
            let mut r = full();
            let t = deep(&mut r, TextureDimension::D3);
            let into = view_of(&mut r, &t, ViewDimension::D3, (mip, 1), (0, 1));
            let views = [into];
            let mut desc = pass(&views, None);
            if let Some(color) = &mut desc.colors[0] {
                color.depth_slice = slice;
            }
            r.begin_pass(&desc);
            r.end_pass();
            healthy(&r);
            for (level, z) in (0..4).flat_map(|m| (0..8 >> m).map(move |z| (m, z))) {
                let at = TextureRegion {
                    mip: level,
                    origin: Origin { x: 0, y: 0, z },
                    ..region(&t, 0, 0)
                };
                let mode = WriteMode::NoOverwrite;
                r.write_texture(&at, extent(1, 1), &[0; 4], 4, 1, mode);
                let refused = !std::mem::take(&mut r.violations).is_empty();
                r.lost = None;
                let used = (level, z) == (mip, slice);
                assert_eq!(refused, used, "{level} {z} after {mip} {slice}");
            }
        }
    }
}

/// An indexed draw uses of its indices those it reads, and of each of three streams, two of three attributes and one of one between them, the
/// elements from the least index to the greatest, each to the end of its last attribute, wherever among the indices and the attributes
/// those are.
#[test]
fn a_draw_uses_all_of_three_streams_between_its_indices() {
    let step = Some((48, StepMode::Vertex));
    for order in [[5u32, 4, 1], [1, 5, 4], [4, 1, 5]] {
        for places in [[0, 16, 32], [32, 0, 16], [16, 32, 0]] {
            let mut r = full();
            let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
            let mut b = blocks(&mut r);
            let attributes: Vec<_> = (0..9)
                .map(|n| (n as u32, (n / 3) as u8, places[n % 3]))
                .filter(|&(_, stream, offset)| stream != 1 || offset == 0)
                .collect();
            let made = r.create_vertex_layout(&layout(&[step; 3], &attributes));
            b.layout = made.unwrap();
            let p = program(&mut r, COVER, "white");
            let streams: [Id; 3] = from_fn(|_| buffer(&mut r, 48 * 8, BUFFER));
            let indices = holding(&mut r, &[&[7, 0], &order[..], &[7, 0]].concat());
            r.begin_pass(&pass(&[view], None));
            let vertex_buffers = streams
                .each_ref()
                .map(|buffer| Some(VertexBinding { buffer, offset: 0 }));
            r.draw(&DrawCall {
                vertex_buffers: &vertex_buffers,
                index: Some(IndexBinding {
                    buffer: &indices,
                    offset: 4,
                    format: IndexFormat::U32,
                }),
                range: DrawRange::Indexed {
                    first: 1,
                    count: 3,
                    base_vertex: 0,
                    first_instance: 0,
                    instances: 1,
                },
                ..cover(&b, &p)
            });
            r.end_pass();
            healthy(&r);
            let what = format!("{order:?} {places:?}");
            let used: Vec<bool> = (0..7)
                .map(|n| buffer_in_use(&mut r, &indices, 4 * n, 4))
                .collect();
            let read = [false, false, true, true, true, false, false];
            assert_eq!(used, read, "indices, {what}");
            for (n, stream) in streams.iter().enumerate() {
                let used: Vec<bool> = (0..24)
                    .map(|part| buffer_in_use(&mut r, stream, 16 * part, 16))
                    .collect();
                let end = if n == 1 { 16 } else { 18 };
                let want: Vec<bool> = (0..24).map(|part| (3..end).contains(&part)).collect();
                assert_eq!(used, want, "stream {n}, {what}");
            }
        }
    }
}

/// Of three targets the one blended is of a format that blends, whichever two of the three those are.
#[test]
fn each_of_three_targets_blended_is_of_a_format_that_blends() {
    let add = BlendComponent {
        src: BlendFactor::One,
        dst: BlendFactor::One,
        op: BlendOp::Add,
    };
    for (lacking, blended) in (0..3).flat_map(|a| (0..3).map(move |b| (a, b))) {
        let bgra = Format::Bgra8Unorm as usize;
        let mut r = with_caps(|c| c.formats.uses[bgra].remove(FormatUse::BLEND));
        let views: [Id; 3] = from_fn(|n| {
            let format = [Format::Rgba8Unorm, Format::Bgra8Unorm][usize::from(n == lacking)];
            target(&mut r, format, 1).1
        });
        let mut b = blocks(&mut r);
        let mut desc = BlendDesc {
            same_for_all: false,
            ..BLEND
        };
        desc.targets[blended].blend = Some((add, add));
        b.blend = r.create_blend(&desc).unwrap();
        let source = format!(
            "{COVER}
struct Out {{ @location(0) a: vec4<f32>, @location(1) b: vec4<f32>, @location(2) c: vec4<f32> }}
@fragment fn three() -> Out {{ return Out(vec4<f32>(1.0), vec4<f32>(1.0), vec4<f32>(1.0)); }}"
        );
        let p = program(&mut r, &source, "three");
        r.begin_pass(&pass(&views, None));
        r.draw(&cover(&b, &p));
        let refused = usize::from(lacking == blended);
        assert_eq!(r.violations.len(), refused, "{lacking} {blended}");
    }
}

/// The constant's alpha is a factor `BLEND_CONSTANT_ALPHA` is needed for at each of a target's four places, of the first target and of a third.
#[test]
fn the_constants_alpha_is_a_factor_of_its_feature_at_each_place() {
    for (target, place) in (0..3).flat_map(|t| (0..5).map(move |p| (t, p))) {
        let mut factors = [BlendFactor::One; 4];
        if let Some(factor) = factors.get_mut(place) {
            *factor = BlendFactor::ConstantAlpha;
        }
        let part = |src, dst| BlendComponent {
            src,
            dst,
            op: BlendOp::Add,
        };
        let mut desc = BlendDesc {
            same_for_all: false,
            ..BLEND
        };
        let [a, b, c, d] = factors;
        desc.targets[target].blend = Some((part(a, b), part(c, d)));
        let mut r = with_caps(|c| c.features.remove(Features::BLEND_CONSTANT_ALPHA));
        let absent = Err(GpuError::Absent(Features::BLEND_CONSTANT_ALPHA));
        let got = r.create_blend(&desc).map(|_| ());
        assert_eq!(
            got,
            if place < 4 { absent } else { Ok(()) },
            "{target} {place}"
        );
        assert!(full().create_blend(&desc).is_ok());
    }
}

/// A program of a third entry point is judged by what that one gives, whatever the other two do.
#[test]
fn each_of_three_entry_points_is_judged_as_itself() {
    let source = "enable dual_source_blending;
struct Two { @location(0) @blend_src(0) a: vec4<f32>, @location(0) @blend_src(1) b: vec4<f32> }
struct One { @location(0) a: vec4<f32>, @builtin(frag_depth) z: f32 }
@fragment fn f0() -> One { return One(); }
@fragment fn f1() -> One { return One(); }
@fragment fn f2() -> Two { return Two(); }
@fragment fn f3() -> One { return One(); }";
    for n in 0..4 {
        let got = made(
            &mut full(),
            parse(source),
            &format!("f{n}"),
            ShaderStage::Fragment,
        );
        let absent = Err(GpuError::Absent(Features::DUAL_SOURCE_BLEND));
        assert_eq!(
            got.map(|_| ()),
            if n == 2 { absent } else { Ok(()) },
            "f{n}"
        );
    }
}

/// A write that throws a texture's contents away leaves none of any of its levels.
#[test]
fn a_texture_written_anew_keeps_no_level() {
    let mut r = full();
    let t = deep(&mut r, TextureDimension::D2);
    for (mip, layer) in (0..3).flat_map(|m| (0..3).map(move |l| (m, l))) {
        let side = 8 >> mip;
        let at = TextureRegion {
            mip,
            layer,
            ..region(&t, 0, 0)
        };
        let bytes = vec![7; 4 * (side * side) as usize];
        let mode = WriteMode::Ordered;
        r.write_texture(&at, extent(side, side), &bytes, 4 * side, side, mode);
    }
    r.write_texture(
        &region(&t, 0, 0),
        extent(1, 1),
        &[1; 4],
        4,
        1,
        WriteMode::Discard,
    );
    healthy(&r);
    let (objects, _) = contents(&r);
    let held = objects[t.0 as usize].as_deref().unwrap();
    // The recorder's own garbage, past the texel written.
    let texels = 3 * (64 + 16 + 4);
    assert_eq!(held.len(), 4 * texels);
    assert_eq!(held[..4], [1; 4]);
    assert_eq!(held[4..], vec![0xcd; 4 * (texels - 1)]);
}

/// Each query of a pass is recorded by the index it was begun with, and one begun before is refused whichever of them it is.
#[test]
fn each_of_four_queries_is_begun_by_its_own_index() {
    for again in 0..4 {
        let mut r = full();
        let (_, view) = target(&mut r, Format::Rgba8Unorm, 1);
        let queries = r.create_query_set(QueryKind::OcclusionAny, 4).unwrap();
        let views = [view];
        let mut desc = pass(&views, None);
        desc.occlusion = Some(&queries);
        r.begin_pass(&desc);
        let order = [2, 0, 3, 1];
        for index in order {
            r.begin_query(index);
            r.end_query();
        }
        healthy(&r);
        r.begin_query(again);
        assert_eq!(
            r.violations,
            [format!("query {again} begun twice in one pass")]
        );
        let begun = |c: &Call| match c {
            Call::BeginQuery(index) => Some(*index),
            _ => None,
        };
        let told: Vec<u32> = r.calls.iter().filter_map(begun).collect();
        assert_eq!(told[..4], order);
    }
}

/// Two regions of one texture overlap where they share a column or a row, however far from the corners of either.
#[test]
fn wide_regions_of_one_texture_overlap_by_their_last_texel() {
    for (dx, dy) in (0..5).flat_map(|x| (0..5).map(move |y| (x, y))) {
        let mut r = full();
        let t = texture(&mut r, Format::Rgba8Unorm, 8, 1, 1);
        let (from, into) = (region(&t, 0, 0), region(&t, dx, dy));
        r.copy_texture(&from, &into, extent(4, 3));
        let meets = dx < 4 && dy < 3;
        assert_eq!(r.violations.len(), usize::from(meets), "({dx}, {dy})");
        let mut r = full();
        let t = texture(&mut r, Format::Rgba8Unorm, 8, 1, 1);
        let (from, into) = (region(&t, dx, dy), region(&t, 0, 0));
        r.copy_texture(&from, &into, extent(4, 3));
        assert_eq!(r.violations.len(), usize::from(meets), "from ({dx}, {dy})");
    }
}

/// A square texture of `samples` for copies and passes, and its view.
fn sampled(r: &mut Recorder, samples: u32) -> (Id, Id) {
    let made = r.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: Format::Rgba8Unorm,
        width: SIZE,
        height: SIZE,
        depth_or_layers: 1,
        mip_levels: 1,
        samples,
        usage: TextureUsage::RENDER | TextureUsage::COPY_SRC | TextureUsage::COPY_DST,
        cube: false,
        reinterpret: false,
    });
    let made = made.unwrap();
    (made, level(r, &made, Format::Rgba8Unorm, 0))
}

/// A texture of samples is copied into no texture of one, and into another as many each holds its own.
#[test]
fn each_copy_of_samples_is_of_its_own_texture() {
    let rule = "a multisampled copy that is not of whole subresources of one sample count";
    for samples in [[4, 1], [1, 4]] {
        let mut r = full();
        let [from, into] = samples.map(|n| sampled(&mut r, n).0);
        let whole = extent(SIZE, SIZE);
        r.copy_texture(&region(&from, 0, 0), &region(&into, 0, 0), whole);
        assert_eq!(r.violations, [rule], "{samples:?}");
    }
    let mut r = full();
    let made: [[(Id, Id); 2]; 2] = from_fn(|_| from_fn(|_| sampled(&mut r, 4)));
    for (n, [(from, view), (into, _)]) in made.iter().enumerate() {
        let views = [*view];
        let mut desc = pass(&views, None);
        if let Some(color) = &mut desc.colors[0] {
            color.load = LoadOp::Clear([n as f32, 1.0, 0.0, 1.0].map(f32::to_bits));
        }
        r.begin_pass(&desc);
        r.end_pass();
        let whole = extent(SIZE, SIZE);
        r.copy_texture(&region(from, 0, 0), &region(into, 0, 0), whole);
    }
    healthy(&r);
    for (n, [_, (into, _)]) in made.iter().enumerate() {
        let want = [255 * n as u8, 255, 0, 255].repeat(4 * 16);
        assert_eq!(texture_bytes(&r, *into).unwrap(), want, "copy {n}");
    }
}

/// A program stores into no word past the range bound, however far the store is.
#[test]
fn a_store_past_the_range_is_refused_at_each_distance() {
    for at in [63u32, 64, 65, 100, 1000] {
        let mut r = full();
        let source = format!(
            "@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@group(0) @binding(1) var<storage, read_write> zero: array<u32>;
@compute @workgroup_size(1) fn f() {{ out[zero[0] + {at}u] = 1u; }}"
        );
        let p = compute(&mut r, &source).unwrap();
        let buffers: [Id; 2] = from_fn(|_| buffer(&mut r, 1024, BUFFER));
        let entries: [_; 2] = from_fn(|n| (n as u32, storage(&buffers[n], 0, true)));
        let s = set(&mut r, StageSet::COMPUTE, entries).unwrap();
        // The range is of 64 words of its buffer.
        let done = dispatch(&mut r, &p, Some(&s), [1; 3]);
        assert_eq!(done.is_ok(), at < 64, "{at}: {:?}", r.violations);
        if at < 64 {
            let mut want = vec![0; 64];
            want[at as usize] = 1;
            assert_eq!(words(&mut r, &buffers[0], 0, 64), want);
        }
    }
}

/// A pass takes as many targets as the device does, and one more is refused, whichever number that is.
#[test]
fn a_pass_takes_each_number_of_targets_the_device_does() {
    for most in 1..5u32 {
        for count in [most, most + 1] {
            let mut r = with_caps(|c| c.limits.color_targets = most);
            let views: Vec<Id> = (0..count)
                .map(|_| target(&mut r, Format::Rgba8Unorm, 1).1)
                .collect();
            r.begin_pass(&pass(&views, None));
            let why = "a colour attachment past the limit";
            let refused = usize::from(count > most);
            assert_eq!(r.violations, vec![why; refused], "{count} of {most}");
        }
    }
}

/// The layers of a copy out of a buffer lie at least as many rows apart as each has.
#[test]
fn a_copy_from_a_buffer_has_each_layers_rows_apart() {
    for rows_per_layer in [3, 4, 5] {
        let mut r = full();
        let t = texture(&mut r, Format::Rgba8Unorm, 8, 1, 1);
        let held = buffer(&mut r, 512, BUFFER);
        let side = CopyBufferTexture {
            buffer: &held,
            offset: 0,
            row_pitch: 32,
            rows_per_layer,
        };
        r.copy_buffer_to_texture(&side, &region(&t, 0, 0), extent(8, 4));
        assert_eq!(
            r.violations.is_empty(),
            rows_per_layer >= 4,
            "{rows_per_layer}"
        );
    }
}

/// Each group of a dispatch has its own place along each axis.
#[test]
fn each_group_of_a_dispatch_has_its_own_place() {
    let source = "@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@compute @workgroup_size(1) fn f(@builtin(workgroup_id) g: vec3<u32>) { out[g.x + 4u * (g.y + 4u * g.z)] = 100u * g.x + 10u * g.y + g.z + 1u; }";
    let mut r = full();
    let p = compute(&mut r, source).unwrap();
    let out = buffer(&mut r, 256, BUFFER);
    let s = set(&mut r, StageSet::COMPUTE, [(0, storage(&out, 0, true))]).unwrap();
    dispatch(&mut r, &p, Some(&s), [4; 3]).unwrap();
    healthy(&r);
    let places = (0..4).flat_map(|z| (0..4).flat_map(move |y| (0..4).map(move |x| (x, y, z))));
    let want: Vec<u32> = places.map(|(x, y, z)| 100 * x + 10 * y + z + 1).collect();
    assert_eq!(words(&mut r, &out, 0, 64), want);
}

/// What a program writes to a buffer of any of its four sets is in that buffer.
#[test]
fn a_store_goes_to_the_buffer_of_its_own_set() {
    let source = "@group(0) @binding(0) var<storage, read_write> zeroth: array<u32>;
@group(1) @binding(0) var<storage, read_write> first: array<u32>;
@group(2) @binding(0) var<storage, read_write> second: array<u32>;
@group(3) @binding(0) var<storage, read_write> third: array<u32>;
@compute @workgroup_size(1) fn f() { zeroth[0] = 10u; first[1] = 11u; second[2] = 12u; third[3] = 13u; }";
    let mut r = full();
    let program = compute(&mut r, source).unwrap();
    let given: Vec<u32> = (1..=64).collect();
    let buffers: [Id; 4] = from_fn(|_| holding(&mut r, &given));
    let sets: [Id; 4] = from_fn(|n| {
        let entry = (0, storage(&buffers[n], 0, true));
        set(&mut r, StageSet::COMPUTE, [entry]).unwrap()
    });
    r.dispatch(&DispatchCall {
        program: &program,
        bindings: from_fn(|n| Some(&sets[n])),
        immediates: &[],
        groups: DispatchGroups::Direct([1; 3]),
    })
    .unwrap();
    healthy(&r);
    for (n, buffer) in buffers.iter().enumerate() {
        let mut want = [1, 2, 3, 4];
        want[n] = 10 + n as u32;
        assert_eq!(words(&mut r, buffer, 0, 4), want, "set {n}");
    }
}

/// A load past the sides of a level gives nothing, whichever of three levels that is, and one of its last texel gives it.
#[test]
fn a_load_past_a_levels_sides_gives_nothing() {
    let mut r = full();
    let t = deep(&mut r, TextureDimension::D2);
    let view = view_of(&mut r, &t, ViewDimension::D2, (0, 3), (0, 1));
    for mip in 0..3 {
        let side = 8 >> mip;
        let at = TextureRegion {
            mip,
            ..region(&t, 0, 0)
        };
        let bytes = vec![255; 4 * (side * side) as usize];
        let mode = WriteMode::Ordered;
        r.write_texture(&at, extent(side, side), &bytes, 4 * side, side, mode);
    }
    let source = "@group(0) @binding(0) var<storage, read_write> out: array<u32>;
@group(0) @binding(32) var t: texture_2d<f32>;
@compute @workgroup_size(1) fn f(@builtin(workgroup_id) g: vec3<u32>) {
    let end = 8i >> g.x;
    out[g.x * 3u] = u32(textureLoad(t, vec2<i32>(end - 1, end - 1), i32(g.x)).r);
    out[g.x * 3u + 1u] = u32(textureLoad(t, vec2<i32>(end, 0), i32(g.x)).r);
    out[g.x * 3u + 2u] = u32(textureLoad(t, vec2<i32>(0, end), i32(g.x)).r);
}";
    let p = compute(&mut r, source).unwrap();
    let out = buffer(&mut r, 256, BUFFER);
    let entries = [
        (0, storage(&out, 0, true)),
        (32, BindingResource::Texture(&view)),
    ];
    let s = set(&mut r, StageSet::COMPUTE, entries).unwrap();
    dispatch(&mut r, &p, Some(&s), [3, 1, 1]).unwrap();
    healthy(&r);
    assert_eq!(words(&mut r, &out, 0, 9), [1, 0, 0].repeat(3));
}

/// Two dispatches, two draws, two passes of no attachment and two timestamps of a set, unlike in all they name, are each recorded as given.
#[test]
fn each_of_two_calls_of_a_kind_is_recorded_as_given() {
    let mut r = with_caps(|c| c.limits.immediate_bytes = 16);
    let source = "@compute @workgroup_size(1) fn f() {}";
    let programs: [Id; 2] = from_fn(|_| compute(&mut r, source).unwrap());
    let sets: [Id; 2] = from_fn(|n| {
        let held = buffer(&mut r, 256, BUFFER);
        let entries = [(n as u32, storage(&held, 0, false))];
        set(&mut r, StageSet::COMPUTE, entries).unwrap()
    });
    let stamps = r.create_query_set(QueryKind::Timestamp, 4).unwrap();
    let (b, drawn) = (blocks(&mut r), program(&mut r, COVER, "white"));
    let from = r.calls.len();
    let mut want = Vec::new();
    for n in 0..2usize {
        let immediates = vec![n as u8 + 1; 4 * (n + 1)];
        let mut bindings = [None; MAX_BINDING_SETS];
        bindings[n] = Some(&sets[n]);
        let groups = [n as u32 + 1, 2, 1];
        let done = r.dispatch(&DispatchCall {
            program: &programs[n],
            bindings,
            immediates: &immediates,
            groups: DispatchGroups::Direct(groups),
        });
        assert_eq!(done, Ok(()));
        let told = Dispatch {
            program: programs[n],
            bindings: bindings.map(|b| b.copied()),
            immediates,
            groups: Ok(groups),
        };
        want.push(Call::Dispatch(Box::new(told), Ok(())));
        let empty = EmptyPass {
            width: 2 + n as u32,
            height: 5 - n as u32,
            samples: 1,
        };
        r.begin_pass(&PassDesc {
            colors: Default::default(),
            depth: None,
            empty: Some(empty),
            occlusion: None,
        });
        let constant = [n as u32 + 5; 4];
        r.draw(&DrawCall {
            blend_constant: constant,
            ..cover(&b, &drawn)
        });
        r.end_pass();
        want.push(Call::BeginPass(Pass {
            colors: vec![None; MAX_COLOR_TARGETS],
            depth: None,
            empty: Some(empty),
            occlusion: None,
        }));
        want.push(Call::Draw(Box::new(Draw {
            blocks: [drawn, b.blend, b.depth, b.raster, b.layout],
            bindings: [None; MAX_BINDING_SETS],
            vertex_buffers: Vec::new(),
            index: None,
            topology: Topology::TriangleList,
            restart: false,
            viewports: VIEWPORT.to_vec(),
            scissors: Vec::new(),
            blend_constant: constant,
            stencil_reference: [0; 2],
            immediates: Vec::new(),
            range: Range::Vertices(0, 3, 0, 1),
        })));
        want.push(Call::EndPass);
        let index = 3 - n as u32;
        assert_eq!(r.write_timestamp(&stamps, index), Ok(()));
        want.push(Call::WriteTimestamp(stamps, index, Ok(())));
    }
    healthy(&r);
    assert_eq!(r.calls[from..], want);
}
