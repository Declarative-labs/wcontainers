//! The programs of `tests/own` and `tests/linux` built from one HLSL source by both of Microsoft's compilers (fxc's
//! DXBC and dxc's DXIL), each converted by its own route and run on the CPU ([`crate::evaluator`]) on the same constants,
//! buffers, textures and stage values: whatever a program gives is the same from both.

extern crate std;

use crate::evaluator::{End, LANES, Level, Machine, Texture, Value};
use crate::stage::tess;
use crate::{ConvertError, Converted, Source, convert};
use alloc::collections::BTreeMap;
use alloc::string::String;
use alloc::vec::Vec;
use naga::{
    AddressSpace, ArraySize, Binding, BuiltIn, GlobalVariable, Handle, ImageClass, ImageDimension,
    Module, ResourceBinding, ScalarKind, Type, TypeInner,
};
use wcontainers_gpu::format::Format;
use wcontainers_gpu::reflect::{
    DrawBaseSource, HelperValue, LinkedValues, ReflectedBinding, Reflection, StageExtras,
    StageValue, TexelBufferRoute, VariantFlags, VariantKey,
};

/// The bytes a buffer of no fixed size holds, and one the stage helper binds.
const BUFFER: u32 = 1 << 10;
const STAGE_BUFFER: u32 = 1 << 15;
/// Where [`place`] numbers the stage helper's own bindings from, and what a geometry program's output is called there.
const OWN_SET: u32 = 90_000;
const KEPT: &str = "buffer 90003";

/// A number of 32 bits from two, the same each time.
fn mixed(a: u32, b: u32) -> u32 {
    let mut x = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_add(0x7f4a_7c15);
    for _ in 0..3 {
        x ^= x >> 15;
        x = x.wrapping_mul(0x2c1b_3c6d);
    }
    x ^ x >> 13
}

/// What run `seed` gives the word at `at` of what `of` numbers: a float or a whole number, small and of either sign.
fn word(seed: u32, of: u32, at: u32) -> u32 {
    let n = mixed(mixed(seed, of), at);
    let small = (n % 97) as i32 - 24;
    match seed % 2 {
        // Not below zero: fxc's build of a hull program keeps its factors from zero to 64.
        0 => ((small + 24) as f32 * 0.375 + 0.0625).to_bits(),
        _ => (small + 24).cast_unsigned(),
    }
}

/// What the API numbers the resource at `b` of the program `r` reflects by: its kind, space and register, the same from
/// both compilers.
fn place(r: &Reflection, b: &ResourceBinding) -> u32 {
    let mut bindings = r.bindings.iter();
    let of = |f: &&ReflectedBinding| f.set == b.group && f.binding == b.binding;
    let found = bindings.find(of);
    // The stage helper's own are not reflected.
    found.map_or(OWN_SET + b.binding, |f| {
        f.kind as u32 * 10_000 + f.space * 1000 + f.register
    })
}

/// A module whose variables are filled and read by the byte.
struct Filled<'m>(&'m Module);

impl Filled<'_> {
    /// A value of type `ty` at byte `at` of what `word` gives by byte, `room` bytes in an array of no fixed length.
    fn at(&self, ty: Handle<Type>, at: u32, room: u32, word: &dyn Fn(u32) -> u32) -> Value {
        let scalar = |kind, at| Value::Scalar(kind, [word(at); LANES]);
        match &self.0.types[ty].inner {
            TypeInner::Scalar(s) | TypeInner::Atomic(s) => scalar(s.kind, at),
            TypeInner::Vector { size, scalar: s } => Value::Parts(
                (0..*size as u32)
                    .map(|c| scalar(s.kind, at + 4 * c))
                    .collect(),
            ),
            TypeInner::Array { base, size, stride } => {
                let count = match size {
                    ArraySize::Constant(n) => n.get(),
                    _ => room / stride,
                };
                let each = (0..count).map(|i| self.at(*base, at + i * stride, room, word));
                Value::Parts(each.collect())
            }
            TypeInner::Struct { members, .. } => {
                let each = members
                    .iter()
                    .map(|m| self.at(m.ty, at + m.offset, room, word));
                Value::Parts(each.collect())
            }
            other => panic!("{other:?}"),
        }
    }

    /// The words of `v`, of type `ty`, by the byte each is at.
    fn words(&self, ty: Handle<Type>, at: u32, v: &Value, out: &mut BTreeMap<u32, u32>) {
        match &self.0.types[ty].inner {
            TypeInner::Scalar(_) | TypeInner::Atomic(_) => {
                out.insert(at, v.bits());
            }
            TypeInner::Vector { .. } => {
                let words = v.words().into_iter().zip(0..);
                out.extend(words.map(|(w, c)| (at + 4 * c, w)));
            }
            TypeInner::Array { base, stride, .. } => {
                for (e, i) in v.list().iter().zip(0..) {
                    self.words(*base, at + i * stride, e, out);
                }
            }
            TypeInner::Struct { members, .. } => {
                for (e, m) in v.list().iter().zip(members) {
                    self.words(m.ty, at + m.offset, e, out);
                }
            }
            other => panic!("{other:?}"),
        }
    }
}

/// What a program is given at `binding`, of type `ty`, in invocation `n` of run `seed`.
fn argument(m: &Module, seed: u32, n: u32, ty: Handle<Type>, binding: &Binding) -> Value {
    let inner = &m.types[ty].inner;
    let (kind, count) = match *inner {
        TypeInner::Scalar(s) => (s.kind, None),
        TypeInner::Vector { size, scalar } => (scalar.kind, Some(size as u32)),
        ref other => panic!("{other:?} at {binding:?}"),
    };
    let whole = |v: u32| Value::Scalar(kind, [v; LANES]);
    let places = |v: [u32; 3]| Value::Parts(v.map(whole).to_vec());
    let of = |values: Vec<Value>| match count {
        Some(n) => Value::Parts(values.into_iter().take(n as usize).collect()),
        None => values.into_iter().next().expect("a value"),
    };
    match binding {
        Binding::BuiltIn(BuiltIn::Position { .. }) => {
            let x = 6.5 + seed as f32;
            let w = [0.5f32, 0.5625, 0.53125].map(f32::to_bits);
            of(alloc::vec![
                Value::Scalar(kind, [x, x + 1.0, x].map(f32::to_bits)),
                Value::Scalar(kind, [9.5, 9.5, 10.5f32].map(f32::to_bits)),
                Value::Scalar(kind, [0.25, 0.3125, 0.375f32].map(f32::to_bits)),
                Value::Scalar(kind, w),
            ])
        }
        Binding::BuiltIn(BuiltIn::FrontFacing) => whole(seed % 3 % 2),
        Binding::BuiltIn(BuiltIn::SampleIndex) => whole(seed % 4),
        Binding::BuiltIn(BuiltIn::SampleMask) => whole(0b1101 >> (seed % 3)),
        Binding::BuiltIn(BuiltIn::VertexIndex) => whole(seed % 3),
        Binding::BuiltIn(BuiltIn::InstanceIndex) => whole(seed + 1),
        Binding::BuiltIn(BuiltIn::PrimitiveIndex) => whole(seed + 2),
        Binding::BuiltIn(BuiltIn::GlobalInvocationId | BuiltIn::LocalInvocationId) => {
            places([n, 0, 0])
        }
        Binding::BuiltIn(BuiltIn::LocalInvocationIndex) => whole(n),
        Binding::BuiltIn(BuiltIn::WorkGroupId) => places([0; 3]),
        Binding::Location { location, .. } => of((0..4)
            .map(|c| {
                let at = mixed(seed * 64 + location, c);
                let lanes = [0, 1, 2].map(|lane| match kind {
                    ScalarKind::Float => {
                        let v = (at % 61) as f32 * 0.125 - 2.0;
                        (v + [0.0, 0.03125, -0.0625][lane] * (1 + at % 3) as f32).to_bits()
                    }
                    _ => at % 53,
                });
                Value::Scalar(kind, lanes)
            })
            .collect()),
        other => panic!("{other:?}"),
    }
}

/// What a texture gives: a value that follows every operand, the same number for the same place.
fn answer(m: &Module, r: &Reflection, t: &Texture) -> Value {
    let global = |g: &Handle<GlobalVariable>| {
        place(r, m.global_variables[*g].binding.as_ref().expect("bound"))
    };
    let class = |g: &Handle<GlobalVariable>| match m.types[m.global_variables[*g].ty].inner {
        TypeInner::Image { class, dim, .. } => (class, dim),
        ref other => panic!("{other:?}"),
    };
    let sizes = |g: &Handle<GlobalVariable>| match class(g).1 {
        ImageDimension::D1 => 1,
        ImageDimension::D3 => 3,
        _ => 2,
    };
    let whole = |v| Value::Scalar(ScalarKind::Uint, [v; LANES]);
    // Each operand's scalars, a weight apart, floats as they are and whole numbers as floats.
    let follow = |lanes: &mut [f32; LANES], of: &Value, weight: f32| {
        fn scalars(v: &Value, out: &mut Vec<(ScalarKind, [u32; LANES])>) {
            match v {
                &Value::Scalar(k, lanes) => out.push((k, lanes)),
                other => other.list().iter().for_each(|v| scalars(v, out)),
            }
        }
        let mut all = Vec::new();
        scalars(of, &mut all);
        for (k, (kind, bits)) in all.into_iter().enumerate() {
            for (lane, bits) in lanes.iter_mut().zip(bits) {
                let v = match kind {
                    ScalarKind::Float => f32::from_bits(bits),
                    ScalarKind::Sint => bits.cast_signed() as f32,
                    _ => bits as f32,
                };
                *lane += v * weight * (1.0 + 0.3 * k as f32);
            }
        }
    };
    let texel = |image: &Handle<GlobalVariable>, lanes: [f32; LANES], shift: f32| {
        let of = |c: u32| {
            let lanes = lanes.map(|v| v * (1.0 + 0.1 * c as f32) + shift);
            match class(image).0 {
                ImageClass::Sampled {
                    kind: kind @ (ScalarKind::Sint | ScalarKind::Uint),
                    ..
                } => Value::Scalar(kind, lanes.map(|v| (v * 8.0) as i32 as u32 & 0xff)),
                ImageClass::Storage { format, .. }
                    if naga::Scalar::from(format).kind != ScalarKind::Float =>
                {
                    let kind = naga::Scalar::from(format).kind;
                    Value::Scalar(kind, lanes.map(|v| (v * 8.0) as i32 as u32 & 0xff))
                }
                _ => Value::Scalar(ScalarKind::Float, lanes.map(f32::to_bits)),
            }
        };
        match class(image).0 {
            ImageClass::Depth { .. } => of(0),
            _ => Value::Parts((0..4).map(of).collect()),
        }
    };
    match t {
        Texture::Sample {
            image,
            sampler,
            gather,
            coordinate,
            layer,
            offset,
            level,
            compared,
        } => {
            let mut v = [0.01 * global(image) as f32 + 0.003 * global(sampler) as f32; LANES];
            follow(&mut v, coordinate, 1.0);
            for (of, weight) in [(layer, 2.0), (offset, 0.07), (compared, 0.7)] {
                if let Some(of) = of {
                    follow(&mut v, of, weight);
                }
            }
            match level {
                Level::Auto => follow(&mut v, &whole(1), 0.011),
                Level::Zero => follow(&mut v, &whole(0), 0.013),
                Level::Exact(l) => follow(&mut v, l, 0.013),
                Level::Bias(b) => follow(&mut v, b, 0.017),
                Level::Gradient(x, y) => {
                    follow(&mut v, x, 0.019);
                    follow(&mut v, y, 0.023);
                }
            }
            match (gather, compared) {
                (Some(c), _) => {
                    let shift = 0.5 * *c as u32 as f32;
                    let v = v.map(|v| v + shift);
                    let four = (0..4).map(|k| v.map(|v| v + 0.2 * k as f32));
                    match class(image).0 {
                        ImageClass::Sampled {
                            kind: kind @ (ScalarKind::Sint | ScalarKind::Uint),
                            ..
                        } => Value::Parts(
                            four.map(|l| {
                                Value::Scalar(kind, l.map(|v| (v * 8.0) as i32 as u32 & 0xff))
                            })
                            .collect(),
                        ),
                        _ => Value::Parts(
                            four.map(|l| Value::Scalar(ScalarKind::Float, l.map(f32::to_bits)))
                                .collect(),
                        ),
                    }
                }
                (None, Some(_)) => Value::Scalar(ScalarKind::Float, v.map(f32::to_bits)),
                (None, None) => texel(image, v, 0.0),
            }
        }
        Texture::Load {
            image,
            coordinate,
            layer,
            sample,
            level,
        } => {
            let mut v = [0.01 * global(image) as f32; LANES];
            follow(&mut v, coordinate, 0.25);
            for (of, weight) in [(layer, 0.5), (sample, 0.125), (level, 0.0625)] {
                if let Some(of) = of {
                    follow(&mut v, of, weight);
                }
            }
            texel(image, v, 0.5)
        }
        Texture::Store { .. } => whole(0),
        Texture::Size { image, level } => {
            let level = level.as_ref().map_or(0, Value::bits).min(4);
            let size = |k: u32| whole(((global(image) % 7 + 9 + 5 * k) * 16) >> level);
            match sizes(image) {
                1 => size(0),
                n => Value::Parts((0..n).map(size).collect()),
            }
        }
        Texture::Levels(_) => whole(5),
        Texture::Layers(_) => whole(6),
        Texture::Samples(_) => whole(4),
    }
}

/// The words of a stage value, a float below the least normal one as zero, which it may be flushed to.
fn unflushed(v: &Value) -> Vec<u32> {
    match *v {
        Value::Scalar(ScalarKind::Float, [bits, ..]) if f32::from_bits(bits).is_subnormal() => {
            alloc::vec![0]
        }
        Value::Parts(ref parts) => parts.iter().flat_map(unflushed).collect(),
        _ => v.words(),
    }
}

/// Word `at` of the stage helper's values, for three primitives, or patches, of an instance.
fn stage_value(made: &Converted, at: u32) -> u32 {
    use crate::stage::word;
    match (at, &made.reflection.extras) {
        (word::COUNT, _) => 24,
        (word::PRIMITIVES, _) => 3,
        (word::INSTANCES, _) => 1,
        (word::INDEX_BASE, _) => STAGE_BUFFER / 8,
        (
            word::PATCH_POINTS,
            StageExtras::Hull {
                input_control_points,
                ..
            },
        ) => (*input_control_points).into(),
        _ => 0,
    }
}

/// Word `at` of the header of patches of 300 words, of control points of 40 words, each location's slot its own but
/// every fifth's, which the hull program does not write.
fn patch_header(at: u32) -> u32 {
    match at {
        tess::PATCH_WORDS => 300,
        tess::POINT_WORDS => 40,
        tess::CONSTANT_BASE => 160,
        tess::FACTOR_BASE => 290,
        tess::POSITION_SLOT => 9,
        _ if at.is_multiple_of(5) => tess::NO_SLOT,
        _ => (at - tess::SLOTS) % 9,
    }
}

/// What a program gave: each word written, by what it was written to and where.
type Given = BTreeMap<(String, u32), u32>;

/// Runs `made` for run `seed`, each of `count` invocations by itself.
fn run(made: &Converted, seed: u32, count: u32) -> Given {
    let module = &made.modules[0].module;
    let filled = Filled(module);
    // A geometry or hull program's vertex records: the position, the locations it reads and the distances.
    let read = &made.reflection.inputs;
    let locations = crate::stage::locations(read);
    let of_locations = locations.len() as u32 + 1;
    let slots =
        1 + crate::stage::read_slots(&locations, crate::stage::read_distances(&made.reflection))
            as u32;
    let mut machine = Machine::new(module).textured(|t| answer(module, &made.reflection, t));
    machine.kept_inside = true;
    for (h, g) in module.global_variables.iter() {
        let helpers = g.name.as_deref() == Some(crate::build::HELPERS);
        let value = match (g.space, &g.binding) {
            (AddressSpace::Uniform, _) if helpers => {
                let word_at = |at: u32| {
                    let slots = made.reflection.helpers.iter();
                    let held = slots.filter(|s| s.offset <= at).max_by_key(|s| s.offset);
                    let held = held.expect("a helper value");
                    helper(&made.reflection, held.value, (at - held.offset) / 4)
                };
                filled.at(g.ty, 0, 0, &word_at)
            }
            (AddressSpace::Uniform | AddressSpace::Storage { .. }, Some(b)) => {
                let of = place(&made.reflection, b);
                let room = if of < OWN_SET { BUFFER } else { STAGE_BUFFER };
                filled.at(g.ty, 0, room, &|at| match g.name.as_deref() {
                    Some("stage_values") => stage_value(made, at / 4),
                    Some("stage_patches") if at / 4 < tess::HEADER_WORDS => patch_header(at / 4),
                    Some("stage_points") if at % 16 == 8 => at / 16 % 3,
                    Some("stage_vertices") => {
                        let (record, slot) = (at / 16 / slots, at / 16 % slots);
                        // Distances after what is read by location, which is all the program names.
                        let held = locations.get(slot.wrapping_sub(1) as usize).copied();
                        let held = held.unwrap_or(if slot == 0 {
                            100
                        } else {
                            101 + slot - of_locations
                        });
                        word(seed, held, record * 4 + at / 4 % 4)
                    }
                    _ => word(seed, of, at),
                })
            }
            _ => continue,
        };
        machine.globals.insert(h, value);
    }
    let mut given = Given::new();
    let entry = &module.entry_points[0].function;
    for n in 0..count {
        let mut arguments = Vec::new();
        for a in &entry.arguments {
            arguments.push(match (&a.binding, &module.types[a.ty].inner) {
                (Some(b), _) => argument(module, seed, n, a.ty, b),
                (None, TypeInner::Struct { members, .. }) => {
                    let of = |m: &naga::StructMember| {
                        argument(module, seed, n, m.ty, m.binding.as_ref().expect("bound"))
                    };
                    Value::Parts(members.iter().map(of).collect())
                }
                (None, other) => panic!("{other:?}"),
            });
        }
        let start = machine.globals.clone();
        let mut name = |b: &Binding, v: &Value| {
            let of = match b {
                Binding::Location {
                    location,
                    blend_src,
                    ..
                } => format!("{n}: location {location} {blend_src:?}"),
                Binding::BuiltIn(BuiltIn::Position { .. }) => format!("{n}: position"),
                Binding::BuiltIn(b) => format!("{n}: {b:?}"),
            };
            given.extend(
                unflushed(v)
                    .into_iter()
                    .zip(0..)
                    .map(|(w, c)| ((of.clone(), c), w)),
            );
        };
        match (machine.enter(arguments), &entry.result) {
            (End::Killed, _) => drop(given.insert((format!("{n}: discarded"), 0), 1)),
            (End::Returned(Some(v)), Some(r)) => match (&r.binding, &module.types[r.ty].inner) {
                (Some(b), _) => name(b, &v),
                (None, TypeInner::Struct { members, .. }) => {
                    for (m, v) in members.iter().zip(v.list()) {
                        name(m.binding.as_ref().expect("bound"), v);
                    }
                }
                (None, other) => panic!("{other:?}"),
            },
            _ => {}
        }
        // The next invocation has the buffers as this one leaves them, and its own of the rest.
        for (h, g) in module.global_variables.iter() {
            if !matches!(g.space, AddressSpace::Storage { .. }) {
                machine.globals.insert(h, start[&h].clone());
            }
        }
    }
    for (h, g) in module.global_variables.iter() {
        if let (AddressSpace::Storage { access }, Some(b)) = (g.space, &g.binding)
            && access.contains(naga::StorageAccess::STORE)
        {
            let mut words = BTreeMap::new();
            filled.words(g.ty, 0, &machine.globals[&h], &mut words);
            let of = format!("buffer {}", place(&made.reflection, b));
            given.extend(words.into_iter().map(|(at, w)| ((of.clone(), at), w)));
        }
    }
    for t in &machine.textures {
        if let Texture::Store {
            image,
            coordinate,
            layer,
            value,
        } = t
        {
            let at = place(
                &made.reflection,
                module.global_variables[*image]
                    .binding
                    .as_ref()
                    .expect("bound"),
            );
            let to = (coordinate.words(), layer.as_ref().map(Value::words));
            let of = format!("texture {at} at {to:?}");
            given.extend(
                value
                    .words()
                    .into_iter()
                    .zip(0..)
                    .map(|(w, c)| ((of.clone(), c), w)),
            );
        }
    }
    given
}

/// Word `at` of helper value `value` of the program `r` reflects: a view starts at zero and holds nineteen elements, a
/// texture's texels lie whole rows apart, and the rest are small, the same for what the API numbers alike.
fn helper(r: &Reflection, value: HelperValue, at: u32) -> u32 {
    let of = |set, binding| {
        place(
            r,
            &ResourceBinding {
                group: set,
                binding,
            },
        )
    };
    match value {
        HelperValue::TexelBufferView { .. } => [0, 19][at as usize],
        // The first vertex and instance a draw names, past which a program's own tables end.
        HelperValue::DrawBase => 0,
        // Rows of 8 texels, 5 to a layer, of a view 7 wide, 5 high and 4 deep.
        HelperValue::TexelLayout { .. } => [8, 5, 0, 0, 7, 5, 4, 0][at as usize],
        HelperValue::StorageOffset { set, binding } => mixed(of(set, binding), at) % 7,
        value => {
            let named = format!("{value:?}");
            let named = named.bytes().fold(7, |h, b| mixed(h, b.into()));
            mixed(named, at) % 7
        }
    }
}

/// Whether two words are one value, floats to within what two compilers' orders of rounding give.
fn alike(a: u32, b: u32) -> bool {
    let (x, y) = (f32::from_bits(a), f32::from_bits(b));
    a == b
        || x.is_nan() && y.is_nan()
        || x == y
        || (x.abs() > 1e-20 && (x - y).abs() <= 1e-3 * x.abs().max(0.05))
}

/// What `a` gives that `b` does not, or the other way, or both and not the same: but what one alone gives as zero,
/// which fxc fills the components of a register no value has with.
fn apart(a: &Given, b: &Given) -> Vec<((String, u32), Option<u32>, Option<u32>)> {
    let keys = a.keys().chain(b.keys().filter(|k| !a.contains_key(*k)));
    let each = keys.map(|k| (k.clone(), a.get(k).copied(), b.get(k).copied()));
    // What the stage helper keeps may be flushed as a stage value may.
    let flushed = |k: &(String, u32), v: u32| match f32::from_bits(v).is_subnormal() {
        true if k.0 == KEPT => 0,
        _ => v,
    };
    let differ = each.filter(|(k, a, b)| match (*a, *b) {
        (Some(a), Some(b)) => !alike(a, b) && flushed(k, a) << 1 != flushed(k, b) << 1,
        (a, b) => a.or(b) != Some(0),
    });
    differ.take(6).collect()
}

/// The key both builds of program `name` are converted with: typed buffers through storage buffers, each view of 32-bit
/// floats, and where the program needs it storage textures through buffers, distances linked, layers of their own and
/// filtering in the shader.
fn key(name: &str) -> VariantKey {
    let mut key = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        texel_formats: (0..16).map(|slot| (slot, Format::Rgba32Float)).collect(),
        storage_formats: (0..8).map(|slot| (slot, Format::R32Uint)).collect(),
        samples: 4,
        ..Default::default()
    };
    if name.contains("through") {
        key.texels_through_buffer = u64::from(u8::MAX);
    }
    if name.starts_with("ps_depth_") {
        key.filter_in_shader = 0xff;
    }
    if name == "ps_msarray" {
        key.texture_layers = alloc::vec![(0, 3), (1, 3)];
    }
    for (read, flag) in [
        ("ps_clip_read", VariantFlags::CLIP_DISTANCE),
        (
            "ps_cull_read",
            VariantFlags::CULL_DISTANCE_LINKED.union(VariantFlags::CLIP_DISTANCE),
        ),
    ] {
        if name == read {
            key.flags = flag;
            key.linked = LinkedValues {
                location: 8,
                clip_distances: 6,
            };
        }
    }
    key
}

/// Programs whose two builds are not to give the same, and why.
const NOT_ALIKE: [(&str, &str); 7] = [
    ("cs_min16", "dxc packs its constants of 16 bits in 16"),
    (
        "gs_two_streams",
        "vkd3d-compiler's build writes every output for its last stream",
    ),
    (
        "hs_values_even_cw",
        "the compilers pack a patch's values in other registers",
    ),
    (
        "hs_values_integer_point",
        "the compilers pack a patch's values in other registers",
    ),
    (
        "hs_values_odd_ccw",
        "the compilers pack a patch's values in other registers",
    ),
    (
        "ps_helper",
        "a lane here does not discard the pixel beside it",
    ),
    ("ps_twospaces", "fxc's registers have no spaces"),
];

/// Programs both routes refuse by one name: arrays of no fixed length, a position moved to a centroid in a program run for
/// each sample, and what a depth texture gives only through filtering in the shader or by a component it has.
const REFUSED: [&str; 11] = [
    "cs_buffer_array",
    "cs_structured_array",
    "cs_typed_array",
    "ps_depth_bias",
    "ps_depth_gradient",
    "ps_depth_half_level",
    "ps_depth_negative_level",
    "ps_position_centroid_sampled",
    "ps_shadow_compared_alpha",
    "ps_shadow_compared_blue",
    "ps_shadow_compared_green",
];

/// Programs whose builds have their cull distances in other components.
const PACKED_APART: [&str; 3] = ["gs_numbered_layer", "ps_cull_read", "vs_cull_read"];

/// Checks that two builds reflect the same: the stage, what it declares, its slow paths and each value written, and each
/// value fxc's build reads, of which dxc's may list more, and more components.
fn reflected_alike(name: &str, old: &Converted, new: &Converted) {
    let (old, new) = (&old.reflection, &new.reflection);
    assert_eq!(old.stage, new.stage, "{name}");
    assert_eq!(old.extras, new.extras, "{name}");
    assert_eq!(old.slow_paths, new.slow_paths, "{name}");
    if PACKED_APART.contains(&name) {
        return;
    }
    let of = |v: &StageValue| {
        // A value of the stage's own has no register of its own.
        let at = if v.system.is_some() { 0 } else { v.location };
        (v.system, at, v.component, v.scalar, v.stream)
    };
    let named = |v: &StageValue| (v.semantic.to_uppercase(), v.semantic_index);
    assert_eq!(old.outputs.len(), new.outputs.len(), "{name}");
    let read = old
        .inputs
        .iter()
        .filter(|v| v.system.is_some() || !v.semantic.starts_with("SV_"));
    let written = old.outputs.iter().map(|v| (v, &new.outputs));
    for (v, others) in written.chain(read.map(|v| (v, &new.inputs))) {
        let mut others = others
            .iter()
            .filter(|o| of(o) == of(v) && o.mask & v.mask == v.mask);
        // DXIL's signatures leave out the number of a hull program's primitive, and the register of what has none.
        let other = others.find(|o| {
            let placed = o.register == v.register || o.register == u32::MAX;
            o.semantic.is_empty() || named(o) == named(v) && placed
        });
        assert!(other.is_some(), "{name}: {v:?}");
    }
}

/// The programs of a stage in `folder` built by both compilers.
fn built_by_both(folder: &std::path::Path) -> Vec<String> {
    let files = std::fs::read_dir(folder).expect("the programs");
    let names = files.map(|f| {
        f.expect("a file")
            .file_name()
            .into_string()
            .expect("a name")
    });
    let mut both: Vec<String> = names
        .filter_map(|n| n.strip_suffix(".dxil").map(String::from))
        .filter(|n| folder.join(format!("{n}.dxbc")).exists())
        .filter(|n| NOT_ALIKE.iter().all(|(other, _)| n != other))
        .collect();
    both.sort();
    both
}

/// Compares both builds of every program converted with its own key as `change` leaves it, in `runs` runs, half on floats and
/// half on whole numbers: they give the same words and reflect the same. A program one route refuses the other refuses too;
/// `ran` programs are not refused, and the names of the others come back with why.
fn alike_under(
    change: impl Fn(&mut VariantKey),
    runs: u32,
    ran: usize,
) -> Vec<(String, [ConvertError; 2])> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let (mut refused, mut alike) = (Vec::new(), 0);
    for folder in ["own", "linux"].map(|folder| root.join(folder)) {
        for name in built_by_both(&folder) {
            let read = |kind: &str| {
                let path = folder.join(format!("{name}.{kind}"));
                std::fs::read(path).expect("a program")
            };
            let mut key = key(&name);
            change(&mut key);
            let old = convert(Source::Dxbc(&read("dxbc")), &key, None);
            let new = convert(Source::Dxil(&read("dxil")), &key, None);
            let (old, new) = match (old, new) {
                (Ok(old), Ok(new)) => (old, new),
                (Err(old), Err(new)) => {
                    refused.push((name, [old, new]));
                    continue;
                }
                (old, new) => panic!("{name}: {:?} and {:?}", old.err(), new.err()),
            };
            reflected_alike(&name, &old, &new);
            let alone = ["ds_", "ps_", "vs_"].iter().any(|s| name.starts_with(s));
            let count = if alone { 1 } else { 3 };
            for seed in 0..runs {
                let apart = apart(&run(&old, seed, count), &run(&new, seed, count));
                assert_eq!(apart, [], "{name}, run {seed}");
            }
            alike += 1;
        }
    }
    assert_eq!(alike, ran, "{refused:?}");
    refused
}

/// Each program gives the same from both builds, and one a route refuses the other refuses by the same name.
#[test]
fn both_compilers_builds_of_a_program_give_the_same() {
    let mut names = Vec::new();
    for (name, [old, new]) in alike_under(|_| {}, 8, 170) {
        assert_eq!(old, new, "{name}");
        names.push(name);
    }
    names.sort();
    assert_eq!(names, REFUSED);
}

/// As they do where their typed buffers and constants reach them in the other ways there are.
#[test]
fn both_builds_give_the_same_from_buffers_in_other_forms() {
    alike_under(|k| k.texel_buffers = TexelBufferRoute::Texture, 2, 168);
    alike_under(|k| k.constants_as_storage = u16::MAX, 2, 170);
    alike_under(|k| k.constants_as_texture = u16::MAX, 2, 170);
    alike_under(|k| k.flags |= VariantFlags::STORAGE_OFFSET, 2, 170);
    alike_under(|k| k.draw_base = DrawBaseSource::Helpers, 2, 143);
}

/// As they do where the shader filters its textures, clamps or biases their levels, or is told of them by the draw.
#[test]
fn both_builds_give_the_same_from_textures_read_in_other_ways() {
    let every = u128::from(u16::MAX);
    alike_under(|k| k.filter_in_shader = every, 2, 170);
    alike_under(|k| k.min_lod_clamped = every, 2, 164);
    alike_under(|k| k.lod_bias = u16::MAX, 2, 165);
    alike_under(|k| k.border_in_shader = u16::MAX, 2, 164);
    alike_under(|k| k.mirror_once_in_shader = u16::MAX, 2, 158);
    alike_under(|k| k.flags |= VariantFlags::TEXTURE_INFO, 2, 170);
}

/// As they do where the last vertex stage moves its depth and the pixel stage follows it.
#[test]
fn both_builds_give_the_same_under_another_depth() {
    alike_under(|k| k.flags |= VariantFlags::DEPTH_CLAMP, 2, 115);
    alike_under(|k| k.flags |= VariantFlags::VIEWPORT_ADJUST, 2, 143);
    alike_under(|k| k.flags |= VariantFlags::CLIP_DEPTH_REWRITE, 2, 143);
    alike_under(|k| k.flags |= VariantFlags::VIEWPORT_DEPTH_FLIP, 2, 143);
    alike_under(|k| k.flags |= VariantFlags::DEPTH_BIAS, 2, 170);
}
