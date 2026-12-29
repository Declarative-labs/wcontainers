//! Programs that name many things of a kind: each is told and used as its own, the first, the last and those between.

use super::*;
use naga::{ScalarKind, Statement, TypeInner};
use wcontainers_gpu::reflect::{HELPER_SET, HelperValue, ReflectedBinding};
use wcontainers_nir::direct::StagedProgram;
use wcontainers_shaders::staged::{BuiltIn as StagedBuiltIn, Place};

/// The binding of the first storage slot.
const FIRST_SLOT: u32 = SLOT_KINDS[SlotKind::Storage as usize].first_binding;

/// The types of `module`'s variables, in their order.
fn types(module: &naga::Module) -> Vec<&TypeInner> {
    let of = |(_, g): (_, &naga::GlobalVariable)| &module.types[g.ty].inner;
    module.global_variables.iter().map(of).collect()
}

/// `flat` as the back end is given it, `formats` being those its variant names.
fn made(
    flat: Flattened,
    formats: &[(u32, Format)],
) -> Result<(naga::Module, wcontainers_gpu::reflect::Reflection), ConvertError> {
    let asked = VariantKey {
        storage_formats: formats.to_vec(),
        ..VariantKey::default()
    };
    let made =
        wcontainers_nir::direct::rewrite(route(flat.flat)?, flat.bindings, &asked, &flat.key);
    made.map(|(module, reflection)| (module.module, reflection))
}

/// A list of lists of samplers, of textures or of images is refused, and so is a structure holding one of any of them.
#[test]
fn a_list_of_lists_or_a_structure_of_any_resource_is_refused() {
    for kind in [c::TYPE_SAMPLER, c::TYPE_TEXTURE, c::TYPE_IMAGE] {
        let of_one = || {
            let mut of = Written::of(c::FLAT_COMPUTE);
            let one = of.ty(c::SCALAR_OTHER, 1, |t| (t.kind, t.dim) = (kind, c::DIM_2D));
            (of, one)
        };
        let (mut of, one) = of_one();
        let inner = of.list(one, 2);
        let outer = of.list(inner, 2);
        of.var(c::VAR_HANDLE, outer, |_| {});
        let lists = "an array of arrays of textures, samplers or images";
        assert_eq!(refusal(of.0), lists, "{kind}");
        let (mut of, one) = of_one();
        let listed = of.list(one, 2);
        let held = of.structure(&[(listed, 0)]);
        of.var(c::VAR_FUNCTION, held, |_| {});
        let structure = "a structure holding textures, samplers or images";
        assert_eq!(refusal(of.0), structure, "{kind}");
    }
}

/// Each word of a block or of a structure in one that an atomic acts on is an atomic, one with a sign where the least or the greatest of
/// it is asked with signs through that block, and every other word is a plain one.
#[test]
fn each_word_an_atomic_acts_on_is_told_by_itself() {
    let mut of = Written::of(c::FLAT_COMPUTE);
    let number = of.ty(c::SCALAR_FLOAT, 1, |_| {});
    let word = of.ty(c::SCALAR_UINT, 1, |_| {});
    let inner = of.structure(&[(word, 0), (word, 4), (word, 8), (word, 12)]);
    let words = [(word, 16), (word, 20), (word, 24), (word, 28)];
    let fields = [&[(inner, 0)][..], &words, &[(number, 32)]].concat();
    let block = of.structure(&fields);
    let blocks: Vec<_> = (0..4)
        .map(|n| of.var(c::VAR_STORAGE_BUFFER, block, |v| v.binding = FIRST_SLOT + n))
        .collect();
    let one = of.constant(&[1], 32);
    let (greater, less) = (c::ATOMIC_UMAX, c::ATOMIC_UMIN);
    let (signed_greater, signed_less) = (c::ATOMIC_IMAX, c::ATOMIC_IMIN);
    // The block, its word or the inner structure's and that one's, and the operation.
    for (at, field, within, op) in [
        (0, 1, None, greater),
        (0, 4, None, signed_less),
        (1, 2, None, signed_greater),
        (2, 3, None, less),
        (3, 4, None, greater),
        (3, 3, None, signed_less),
        (0, 0, Some(0), signed_less),
        (0, 0, Some(1), greater),
        (3, 0, Some(3), signed_greater),
    ] {
        let whole = of.deref(c::DEREF_VAR, &[], blocks[at], block);
        let ty = if within.is_some() { inner } else { word };
        let mut place = of.deref(c::DEREF_STRUCT, &[whole], field, ty);
        if let Some(within) = within {
            place = of.deref(c::DEREF_STRUCT, &[place], within, word);
        }
        let kind = (c::FLAT_INTRINSIC, intrinsic("DEREF_ATOMIC"));
        of.instr(kind, (1, 32), &[(place, WHOLE), (one, WHOLE)], |i| {
            i.value[3] = op
        });
    }
    let made = module(of.0).expect("it is taken");
    validate(&made).expect("a module");
    let told = |of: &TypeInner| match of {
        TypeInner::Atomic(s) if s.kind == ScalarKind::Sint => "signed",
        TypeInner::Atomic(_) => "unsigned",
        TypeInner::Scalar(_) => "plain",
        _ => "more",
    };
    let parts = |of: &TypeInner| match of {
        TypeInner::Struct { members, .. } => {
            let types: Vec<_> = members
                .iter()
                .map(|m| made.types[m.ty].inner.clone())
                .collect();
            types
        }
        other => panic!("{other:?}"),
    };
    let blocks: Vec<_> = types(&made).into_iter().map(parts).collect();
    let named = |of: &Vec<TypeInner>| of.iter().map(told).collect::<Vec<_>>();
    let (u, s) = ("unsigned", "signed");
    let want = [
        ["more", u, u, u, s, "plain"],
        ["more", u, s, u, u, "plain"],
        ["more", u, u, u, u, "plain"],
        ["more", u, u, s, u, "plain"],
    ];
    assert_eq!(blocks.iter().map(named).collect::<Vec<_>>(), want);
    for block in &blocks {
        assert_eq!(named(&parts(&block[0])), [s, u, "plain", s]);
    }
}

/// A structure ends at a multiple of what the widest of its parts is laid out by, wherever among them that one is.
#[test]
fn a_structure_ends_as_its_widest_part_is_laid_out() {
    for (parts, offsets, bytes) in [
        (&[1, 1, 1][..], &[0, 4, 8][..], 12),
        (&[4, 1], &[0, 16], 32),
        (&[1, 1, 4, 1], &[0, 4, 16, 32], 48),
        (&[2, 1], &[0, 8], 16),
        (&[1, 4], &[0, 16], 32),
    ] {
        let mut of = Written::of(c::FLAT_COMPUTE);
        let of_part = |of: &mut Written, n| (of.ty(c::SCALAR_FLOAT, n, |_| {}), -1);
        let fields: Vec<_> = parts.iter().map(|&n| of_part(&mut of, n)).collect();
        let whole = of.structure(&fields);
        of.var(c::VAR_PRIVATE, whole, |_| {});
        let made = module(of.0).expect("it is taken");
        validate(&made).expect("a module");
        let [TypeInner::Struct { members, span }] = types(&made)[..] else {
            panic!("{parts:?}");
        };
        let at: Vec<_> = members.iter().map(|m| m.offset).collect();
        assert_eq!((&at[..], *span), (offsets, bytes), "{parts:?}");
    }
}

/// Atomics on a list of images are refused whichever of the images it is, and whether or not the others have any.
#[test]
fn an_atomic_on_any_list_of_images_is_refused() {
    for listed in 0..4 {
        for every in [false, true] {
            let mut of = Written::of(c::FLAT_COMPUTE);
            of.ty(c::SCALAR_FLOAT, 1, |_| {});
            of.ty(c::SCALAR_UINT, 1, |_| {});
            let one = of.ty(c::SCALAR_OTHER, 1, |t| {
                (t.kind, t.dim, t.sampled) = (c::TYPE_IMAGE, c::DIM_2D, c::SCALAR_UINT);
            });
            let list = of.list(one, 3);
            let [at, value] = [[0, 0], [1, 1]].map(|v| of.constant(&v, 32));
            for n in 0..4 {
                let ty = if n == listed { list } else { one };
                let var = of.var(c::VAR_HANDLE, ty, |v| {
                    (v.binding, v.format) = (FIRST_SLOT + 4 * n, c::FORMAT_R32_UINT);
                });
                if n != listed && !every {
                    continue;
                }
                let mut place = of.deref(c::DEREF_VAR, &[], var, ty);
                if n == listed {
                    let element = of.constant(&[2], 32);
                    place = of.deref(c::DEREF_ARRAY, &[place, element], 0, one);
                }
                let kind = (c::FLAT_INTRINSIC, intrinsic("IMAGE_DEREF_ATOMIC"));
                let sources = [(place, WHOLE), (at, WHOLE), (at, WHOLE), (value, WHOLE)];
                of.instr(kind, (1, 32), &sources, |i| {
                    (i.dim, i.value[3]) = (c::DIM_2D, c::ATOMIC_ADD);
                });
            }
            assert_eq!(
                refusal(of.0),
                "an atomic on an array of images",
                "{listed}, {every}"
            );
        }
    }
}

/// Images of buffers, of textures and lists of them are each declared by its own type, wherever that is among the program's.
#[test]
fn each_image_is_declared_by_its_own_type() {
    let mut of = Written::of(c::FLAT_COMPUTE);
    of.ty(c::SCALAR_FLOAT, 1, |_| {});
    of.ty(c::SCALAR_UINT, 1, |_| {});
    let image = |of: &mut Written, dim| {
        of.ty(c::SCALAR_OTHER, 1, |t| {
            (t.kind, t.dim, t.sampled) = (c::TYPE_IMAGE, dim, c::SCALAR_FLOAT);
        })
    };
    let [texels, flat, deep] = [c::DIM_BUFFER, c::DIM_2D, c::DIM_3D].map(|dim| image(&mut of, dim));
    let listed = of.list(deep, 2);
    for (n, ty) in (0..).zip([texels, flat, deep, listed, texels]) {
        of.var(c::VAR_HANDLE, ty, |v| {
            (v.binding, v.format) = (FIRST_SLOT + 2 * n, c::FORMAT_RGBA8_UNORM);
        });
    }
    let made = route(of.0).expect("it is taken").module;
    let shape = |of: &TypeInner| match *of {
        TypeInner::Image { dim, .. } => dim as u32 + 1,
        _ => 0,
    };
    let told: Vec<_> = types(&made)
        .into_iter()
        .map(|of| match *of {
            TypeInner::BindingArray { base, size } => {
                let two = std::num::NonZeroU32::new(2).map(naga::ArraySize::Constant);
                assert_eq!(Some(size), two);
                ("a list", shape(&made.types[base].inner))
            }
            TypeInner::Array { .. } => ("words", 0),
            ref one => ("one", shape(one)),
        })
        .collect();
    let want = [
        ("words", 0),
        ("one", 2),
        ("one", 3),
        ("a list", 3),
        ("words", 0),
    ];
    assert_eq!(told, want);
}

/// However many operations act on an image of a buffer, each is one function, asked as often as the program asks it.
#[test]
fn each_of_many_operations_on_an_image_of_a_buffer_is_one_function() {
    let source = "#version 450
layout(local_size_x = 1) in;
layout(r32ui) uniform uimageBuffer texels;
layout(std430) buffer Held { uint held[]; };
void main() {
    for (int n = 0; n < 2; n++) {
        held[0] += imageAtomicAdd(texels, 1, 7u);
        held[1] += imageAtomicOr(texels, 2, 11u);
        held[2] += imageAtomicXor(texels, 3, 8u);
        held[3] += imageAtomicExchange(texels, 4, 12u);
        held[4] += imageAtomicXor(texels, 5, 8u);
        held[5] += imageAtomicExchange(texels, 6, 12u);
        held[6] += imageAtomicAdd(texels, 7, 7u);
        held[7] += imageAtomicOr(texels, 8, 11u);
    }
}";
    let made = route(drawn(Stage::Compute, source).flat)
        .expect("it is taken")
        .module;
    let called: Vec<_> = calls(&made.entry_points[0].function)
        .iter()
        .map(|c| c.0)
        .collect();
    let (first, rest) = called.split_at(4);
    let [add, or, xor, exchange] = first[..] else {
        panic!("{called:?}");
    };
    // Each time around, as the compiler may write the loop out.
    let turn = [add, or, xor, exchange, xor, exchange, add, or];
    assert!(
        called.len().is_multiple_of(turn.len()),
        "{called:?} after {rest:?}"
    );
    assert!(called.chunks(turn.len()).all(|c| c == turn), "{called:?}");
    let apart: std::collections::HashSet<_> = first.iter().collect();
    assert_eq!((apart.len(), made.functions.len()), (4, 4));
}

/// What a program is told of its place is told once each, however often and in whatever order it asks.
#[test]
fn each_thing_a_program_is_told_is_told_once() {
    let mut words = Words::new();
    let told = [
        "LOAD_LOCAL_INVOCATION_ID",
        "LOAD_WORKGROUP_ID",
        "LOAD_NUM_WORKGROUPS",
        "LOAD_GLOBAL_INVOCATION_ID",
    ];
    for (n, name) in (0..).zip(told.iter().chain(told.iter().rev())) {
        let op = (c::FLAT_INTRINSIC, intrinsic(name));
        let value = words.of.instr(op, (3, 32), &[], |_| {});
        words.write(3 * n, value, 3);
    }
    let made = module(words.of.0).expect("it is taken");
    validate(&made).expect("a module");
    let arguments = &made.entry_points[0].function.arguments;
    let bound: Vec<_> = arguments.iter().filter_map(|a| a.binding.clone()).collect();
    let want = [
        BuiltIn::LocalInvocationId,
        BuiltIn::WorkGroupId,
        BuiltIn::NumWorkGroups,
        BuiltIn::GlobalInvocationId,
    ];
    assert_eq!(bound, want.map(Binding::BuiltIn));
}

/// Where a program gives a second source of a blend, every colour of its target tells which source it is, in whatever order they are
/// declared and whatever else is; and the first is noughts where the program gives the second alone.
#[test]
fn each_source_of_a_blend_tells_which_it_is() {
    let depth = (c::BUILTIN_FRAG_DEPTH, 1, 0);
    let samples = (c::BUILTIN_SAMPLE_MASK, 1, 0);
    let [first, second] = [0, 1].map(|source| (c::BUILTIN_NONE, 4, source));
    for (outputs, sources) in [
        (vec![second, first], vec![1, 0]),
        (vec![first, second], vec![0, 1]),
        (vec![depth, samples, second, first], vec![1, 0]),
        (vec![second, depth, samples], vec![1, 0]),
        (vec![depth, samples, second], vec![1, 0]),
        (vec![depth, samples, first], vec![]),
    ] {
        let mut of = Written::of(c::FLAT_FRAGMENT);
        for &(builtin, components, source) in &outputs {
            let scalar = match builtin {
                c::BUILTIN_SAMPLE_MASK => c::SCALAR_UINT,
                _ => c::SCALAR_FLOAT,
            };
            let ty = of.ty(scalar, components, |_| {});
            of.var(c::VAR_OUTPUT, ty, |v| {
                (v.builtin, v.blend_source) = (builtin, source);
            });
        }
        let made = module(of.0).expect("it is taken");
        validate(&made).expect("a module");
        let mut told: Vec<_> = given(&made)
            .into_iter()
            .filter_map(|(_, binding)| match binding {
                Some(Binding::Location {
                    location: 0,
                    blend_src,
                    ..
                }) => blend_src,
                _ => None,
            })
            .collect();
        let mut want = sources.clone();
        want.sort_unstable();
        told.sort_unstable();
        assert_eq!(told, want, "{outputs:?}");
    }
}

/// A value's parts are taken in the order asked for, though the first of them are in their own; and a value is no number only where the
/// very parts of it compared are none.
#[test]
fn parts_are_told_by_every_one_of_them() {
    let mut words = Words::new();
    let op = |name| (c::FLAT_ALU, alu(name));
    let [three, four] = [3, 4].map(|count| words.read(0, count));
    let mut at = 4;
    for (of, parts) in [
        (three, &[0, 1, 0][..]),
        (three, &[0, 1, 2]),
        (four, &[0, 1, 2, 0]),
        (four, &[0, 1, 0, 3]),
        (four, &[0, 1, 2, 3]),
    ] {
        let mut swizzle = [0; 4];
        swizzle[..parts.len()].copy_from_slice(parts);
        let count = parts.len() as u32;
        // As a number taken from nought, so that what is written is of the whole value.
        let nought = words.of.constant(&[0], 32);
        let sources = [(of, swizzle), (nought, [0; 4])];
        let taken = words.of.instr(op("iadd"), (count, 32), &sources, |_| {});
        words.write(at, taken, count);
        at += count;
    }
    let first_truth = at;
    for (name, of, parts) in [
        ("feq", three, [0, 1, 1, 0]),
        ("fneu", three, [0, 1, 1, 0]),
        ("feq", four, [0, 1, 2, 2]),
        ("fneu", four, [0, 1, 2, 2]),
        ("feq", four, WHOLE),
    ] {
        let count = if of == three { 3 } else { 4 };
        let sources = [(of, WHOLE), (of, parts)];
        let same = words.of.instr(op(name), (count, 1), &sources, |_| {});
        let same = words
            .of
            .instr(op("b2b32"), (count, 32), &[(same, WHOLE)], |_| {});
        words.write(at, same, count);
        at += count;
    }
    let [a, b, c, d] = [1.0f32, 2.0, 3.0, 4.0].map(f32::to_bits);
    let mut given = vec![a, b, c, d];
    given.resize(at as usize, 9);
    let left = words.left(&given);
    let taken = [
        &[a, b, a][..],
        &[a, b, c],
        &[a, b, c, a],
        &[a, b, a, d],
        &[a, b, c, d],
    ];
    assert_eq!(left[4..first_truth as usize], taken.concat());
    let (y, n) = (u32::MAX, 0);
    let truths = [
        &[y, y, n][..],
        &[n, n, y],
        &[y, y, y, n],
        &[n, n, n, y],
        &[y; 4],
    ];
    assert_eq!(left[first_truth as usize..], truths.concat());
}

/// A value compared with itself is asked whether it is a number at all, of as many parts as it has.
#[test]
fn a_value_of_any_width_compared_with_itself_is_asked_for_a_number() {
    for name in ["feq", "fneu"] {
        for count in 1..=4 {
            let mut words = Words::new();
            let value = words.read(0, count);
            let itself = [(value, WHOLE); 2];
            let op = (c::FLAT_ALU, alu(name));
            words.of.instr(op, (count, 1), &itself, |_| {});
            let made = module(words.of.0).expect("it is taken");
            let is_nan = |e: &Expression| {
                let fun = naga::RelationalFunction::IsNan;
                matches!(e, Expression::Relational { fun: of, .. } if *of == fun)
            };
            let mut expressions = made.entry_points[0].function.expressions.iter();
            assert!(expressions.any(|(_, e)| is_nan(e)), "{name} of {count}");
        }
    }
}

/// An operation on truths is one of truths, made with no number between, as another of its kind is.
#[test]
fn an_operation_on_truths_makes_no_numbers_of_them() {
    let casts = |name: &str, of_truths: bool| {
        let mut words = Words::new();
        let op = |name| (c::FLAT_ALU, alu(name));
        let mut given = words.read(0, 2);
        if of_truths {
            given = words
                .of
                .instr(op("b2b1"), (2, 1), &[(given, WHOLE)], |_| {});
        }
        let sources = [[0; 4], [1; 4]].map(|part| (given, part));
        let sources = if name == "inot" {
            &sources[..1]
        } else {
            &sources
        };
        let value = words.of.instr(op(name), (1, 1), sources, |_| {});
        let words_of = words
            .of
            .instr(op("b2b32"), (1, 32), &[(value, WHOLE)], |_| {});
        words.write(2, words_of, 1);
        let made = module(words.of.0).expect("it is taken");
        let expressions = made.entry_points[0].function.expressions.iter();
        expressions
            .filter(|(_, e)| matches!(e, Expression::As { .. }))
            .count()
    };
    let own = casts("iand", true);
    for name in ["ior", "ixor", "inot"] {
        assert_eq!(casts(name, true), own, "{name}");
    }
    let own = casts("ieq", false);
    for name in ["ine", "ilt", "ige"] {
        assert_eq!(casts(name, false), own, "{name}");
    }
}

/// Of a value of four numbers those a store names are written, and no other.
#[test]
fn each_number_a_store_names_is_written() {
    let mut words = Words::new();
    let four = words.of.ty(c::SCALAR_UINT, 4, |_| {});
    let var = words.of.var(c::VAR_FUNCTION, four, |_| {});
    let place = words.of.deref(c::DEREF_VAR, &[], var, four);
    let [old, new] = [[1, 2, 3, 4], [5, 6, 7, 8]].map(|v| words.of.constant(&v, 32));
    let mut want = Vec::new();
    for mask in 0..1 << 4 {
        words.of.store(place, old, 0b1111);
        words.of.store(place, new, mask);
        let value = words.of.load(place, 4);
        words.write(4 * mask, value, 4);
        want.extend((0..4).map(|n| if mask & 1 << n != 0 { 5 + n } else { 1 + n }));
    }
    assert_eq!(words.left(&vec![9; want.len()]), want);
}

/// A program may read what it has given, where it is no point of a patch that has waited.
#[test]
fn a_program_reads_what_it_gave() {
    let mut of = Written::of(c::FLAT_FRAGMENT);
    let colour = of.ty(c::SCALAR_FLOAT, 4, |_| {});
    let [first, second] = [0, 1].map(|n| of.var(c::VAR_OUTPUT, colour, |v| v.location = n));
    let half = of.constant(&[0.5f32.to_bits(); 4], 32);
    let store = |of: &mut Written, value, var| {
        let op = (c::FLAT_INTRINSIC, intrinsic("STORE_STAGE"));
        of.instr(op, (0, 32), &[(value, WHOLE)], |i| {
            (i.value[0], i.value[2]) = (var, 0b1111);
        });
    };
    store(&mut of, half, first);
    let op = (c::FLAT_INTRINSIC, intrinsic("LOAD_STAGE"));
    let read = of.instr(op, (4, 32), &[], |i| i.value[0] = first);
    store(&mut of, read, second);
    let made = module(of.0).expect("it is taken");
    validate(&made).expect("a module");
    assert_eq!(given(&made).len(), 2);
}

/// A comparison with a slope or a bias is refused, of which the host has none.
#[test]
fn a_comparison_with_a_bias_or_slopes_is_refused() {
    let source = "#version 450
uniform sampler2DShadow one;
layout(location = 0) in vec3 at;
layout(location = 0) out vec4 o;
void main() { o = vec4(texture(one, at)); }";
    for op in [c::TEX_BIAS, c::TEX_GRADIENT] {
        let mut flat = drawn(Stage::Fragment, source).flat;
        let asked = found(&mut flat, |i| i.kind == c::FLAT_TEX);
        let slope = asked.tex[c::TEX_SRC_COORD as usize];
        asked.op = op;
        for from in [c::TEX_SRC_BIAS, c::TEX_SRC_DDX, c::TEX_SRC_DDY] {
            asked.tex[from as usize] = slope;
        }
        assert_eq!(refusal(flat), "a comparison with a bias or gradients");
    }
}

/// A texture's size is as many numbers as are asked for.
#[test]
fn a_textures_size_gives_the_numbers_asked_for() {
    let source = "#version 450
uniform sampler2DArray one;
layout(location = 0) out vec4 o;
void main() { o = vec4(textureSize(one, 0).x); }";
    for components in 1..=3 {
        let mut flat = drawn(Stage::Fragment, source).flat;
        found(&mut flat, |i| (i.kind, i.op) == (c::FLAT_TEX, c::TEX_SIZE)).components = components;
        let made = module(flat).expect("it is taken");
        validate(&made).unwrap_or_else(|e| panic!("{components}: {e}"));
    }
}

/// A texel read at a known offset is moved by each of its numbers.
#[test]
fn a_known_offset_is_each_of_its_numbers() {
    for (sampler, at, offset, want) in [
        ("sampler2D", "at.xy", "ivec2(1, -2)", &[1, -2][..]),
        ("sampler3D", "at", "ivec3(1, -2, 3)", &[1, -2, 3]),
    ] {
        let source = format!(
            "#version 450
uniform {sampler} one;
layout(location = 0) in vec3 at;
layout(location = 0) out vec4 o;
void main() {{ o = textureOffset(one, {at}, {offset}); }}"
        );
        let made = module(drawn(Stage::Fragment, &source).flat).expect("it is taken");
        validate(&made).expect("a module");
        let function = &made.entry_points[0].function;
        let moved = function.expressions.iter().find_map(|(_, e)| match *e {
            Expression::ImageSample { offset, .. } => offset,
            _ => None,
        });
        let init = match function.expressions[moved.expect("an offset")] {
            Expression::Constant(constant) => made.constants[constant].init,
            ref other => panic!("{other:?}"),
        };
        let Expression::Compose { components, .. } = &made.global_expressions[init] else {
            panic!("{sampler}");
        };
        let known = |e: &naga::Handle<Expression>| match made.global_expressions[*e] {
            Expression::Literal(naga::Literal::I32(v)) => v,
            ref other => panic!("{other:?}"),
        };
        assert_eq!(components.iter().map(known).collect::<Vec<_>>(), want);
    }
}

/// A texel outside an image's width, its height or its layers reads as nought and is left as it is, though the words it is held among go
/// on past each (OpenGL 4.6, 8.26).
#[test]
fn a_texel_past_any_side_of_an_image_is_none() {
    let source = "#version 450
layout(local_size_x = 1) in;
layout(r32ui) uniform uimage2DArray texels;
layout(std430) buffer Held { ivec4 at[6]; uint read[6]; };
void main() {
    for (int n = 0; n < 6; n++) {
        read[n] = imageLoad(texels, at[n].xyz).x;
        imageAtomicAdd(texels, at[n].xyz, 1000u);
    }
}";
    let (module, reflection) = made(drawn(Stage::Compute, source), &[]).expect("it is rewritten");
    // A row of four texels, three rows a layer, of which the image is three by two, in two layers of the three there are.
    let layout = [4, 3, 3, 2, 2, 0, 0, 0];
    let texels: Vec<u32> = (0..4 * 3 * 3).map(|n| 100 + n).collect();
    let mut slot = None;
    let mut helpers = vec![0; reflection.helper_size as usize / 4];
    for helper in &reflection.helpers {
        let words = match helper.value {
            HelperValue::TexelLayout { slot: own } => {
                slot = Some(own);
                &layout[..]
            }
            HelperValue::TexelBufferView { .. } => &[0, 36][..],
            other => panic!("{other:?}"),
        };
        let at = helper.offset as usize / 4;
        helpers[at..at + words.len()].copy_from_slice(words);
    }
    let image = FIRST_SLOT + slot.expect("the image's layout");
    let is_block = |g: &&naga::GlobalVariable| {
        matches!(g.space, AddressSpace::Storage { .. })
            && g.binding.is_some_and(|b| b.binding != image)
    };
    let mut blocks = module
        .global_variables
        .iter()
        .map(|(_, g)| g)
        .filter(is_block);
    let block = blocks.next().and_then(|g| g.binding);
    drop(blocks);
    let block = block.expect("the block");
    let at = [
        [2, 1, 1],
        [3, 1, 1],
        [2, 2, 1],
        [2, 1, 2],
        [-1, 0, 0],
        [0, 0, 0],
    ];
    let mut held: Vec<u32> = at
        .iter()
        .flat_map(|&[x, y, z]| [x, y, z, 0].map(word))
        .collect();
    held.extend([9; 8]);
    let bytes = |words: &[u32]| words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let buffers = [
        Bound {
            set: block.group,
            binding: block.binding,
            storage: true,
            bytes: bytes(&held),
        },
        Bound {
            set: block.group,
            binding: image,
            storage: true,
            bytes: bytes(&texels),
        },
        Bound {
            set: HELPER_SET,
            binding: ShaderStage::helper_binding(ShaderStage::Compute),
            storage: false,
            bytes: bytes(&helpers),
        },
    ];
    let left = computed(module, &buffers, 1);
    let words = |of: &[u8]| -> Vec<u32> {
        of.as_chunks::<4>()
            .0
            .iter()
            .map(|w| u32::from_le_bytes(*w))
            .collect()
    };
    // The third texel of the second row of the second layer, and the first of all.
    let inside = 2 + 4 * (1 + 3);
    assert_eq!(words(&left[0])[24..30], [100 + inside, 0, 0, 0, 0, 100]);
    let mut want = texels;
    want[inside as usize] += 1000;
    want[0] += 1000;
    assert_eq!(words(&left[1]), want);
}

/// Each stream of a geometry program is given its vertices by a function of its own.
#[test]
fn each_stream_has_a_function_of_its_own() {
    let geometry = "#version 450
layout(points) in;
layout(points, max_vertices = 4) out;
void main() { gl_Position = vec4(1.0); EmitVertex(); EndPrimitive(); }";
    let sources = [
        (Stage::Vertex, PLACED),
        (Stage::Geometry, geometry),
        (Stage::Fragment, WHITE),
    ];
    let whole = drawn_of(&sources, Stage::Geometry).flat;
    for streams in 1..=4 {
        let mut flat = whole.clone();
        flat.geometry.streams = streams;
        let at = flat
            .instrs
            .iter()
            .position(is("EMIT_VERTEX"))
            .expect("a vertex");
        let emit = flat.instrs[at].clone();
        for stream in (0..streams).rev() {
            let mut own = emit.clone();
            own.value[0] = stream;
            flat.instrs.insert(at + 1, own);
        }
        flat.instrs.remove(at);
        let routed = route(flat).expect("it is taken");
        let Some(StagedProgram::Geometry(program)) = routed.staged else {
            panic!("a geometry program");
        };
        let called: Vec<_> = calls(&routed.module.functions[program.main])
            .iter()
            .map(|c| c.0)
            .collect();
        let (ended, emitted) = called.split_last().expect("calls");
        assert_eq!(
            (emitted, *ended),
            (&program.emit[..], program.cut),
            "{streams}"
        );
        let apart: std::collections::HashSet<_> = called.iter().collect();
        assert_eq!(apart.len(), streams as usize + 1, "{streams}");
    }
}

/// Every vertex of a primitive a geometry program is given is turned over, as many as its primitive has.
#[test]
fn each_vertex_given_is_turned_over() {
    let vertex = "#version 450
layout(location = 0) out vec4 at;
void main() {
    float n = float(gl_VertexID);
    at = vec4(n, gl_InstanceID, sin(n), cos(n));
    gl_Position = at;
}";
    for (primitive, vertices) in [
        ("points", 1),
        ("lines", 2),
        ("lines_adjacency", 4),
        ("triangles", 3),
        ("triangles_adjacency", 6),
    ] {
        let geometry = format!(
            "#version 450
layout({primitive}) in;
layout(points, max_vertices = 1) out;
layout(location = 0) in vec4 at[];
layout(std430) buffer Held {{ uint one; vec3 more[4]; }};
void main() {{ gl_Position = at[one]; EmitVertex(); }}"
        );
        let sources = [
            (Stage::Vertex, vertex),
            (Stage::Geometry, geometry.as_str()),
            (Stage::Fragment, WHITE),
        ];
        let mut flat = drawn_of(&sources, Stage::Geometry).flat;
        // The compiler gives a position no other stage has as a value like any: it is made one again.
        let own = |v: &&mut FlatVar| v.mode == c::VAR_INPUT;
        let given = flat.vars.iter_mut().find(own).expect("the value given");
        (given.builtin, given.location) = (c::BUILTIN_POSITION, 0);
        let length = flat.types[given.type_ as usize].length;
        assert_eq!(length, vertices, "{primitive}");
        let routed = route(flat).expect("it is taken");
        let Some(StagedProgram::Geometry(program)) = &routed.staged else {
            panic!("a geometry program");
        };
        let main = &routed.module.functions[program.main];
        let of = |e| &main.expressions[e];
        // A store of the second number of the nth of a list, which is what that place held, below nought.
        let mut turned: Vec<_> = statements(&main.body)
            .into_iter()
            .filter_map(|s| {
                let Statement::Store { pointer, value } = *s else {
                    return None;
                };
                let Expression::Unary {
                    op: naga::UnaryOperator::Negate,
                    expr,
                } = *of(value)
                else {
                    return None;
                };
                let held =
                    matches!(*of(expr), Expression::Load { pointer: from } if from == pointer);
                let Expression::AccessIndex { base, index: 1 } = *of(pointer) else {
                    return None;
                };
                match *of(base) {
                    Expression::AccessIndex { index, .. } if held => Some(index),
                    _ => None,
                }
            })
            .collect();
        turned.sort_unstable();
        assert_eq!(turned, (0..vertices).collect::<Vec<_>>(), "{primitive}");
    }
}

/// What a control program is told of its point is one value each, however often it asks.
#[test]
fn each_thing_a_control_program_is_told_is_one_value() {
    let source = CONTROLLED.replace(
        "= 1.0;",
        "= float(gl_PatchVerticesIn * 100 + gl_PrimitiveID * 10 + gl_InvocationID);",
    );
    let mut flat = controlled(&source).flat;
    let asked: Vec<_> = [
        "LOAD_PATCH_VERTICES_IN",
        "LOAD_PRIMITIVE_ID",
        "LOAD_INVOCATION_ID",
    ]
    .iter()
    .map(|name| found(&mut flat, is(name)).clone())
    .collect();
    // Asked twice more before, in one order and the other.
    for again in asked.iter().rev().chain(&asked) {
        let mut again = again.clone();
        again.def = flat.values;
        flat.values += 1;
        flat.instrs.insert(0, again);
    }
    let routed = route(flat).expect("it is taken");
    let Some(StagedProgram::Control(program)) = routed.staged else {
        panic!("a control program");
    };
    for told in [
        StagedBuiltIn::ControlPointCount,
        StagedBuiltIn::PrimitiveId,
        StagedBuiltIn::ControlPointId,
    ] {
        let own = |v: &&_| matches!(v, wcontainers_shaders::staged::StageVariable { place: Place::BuiltIn(b), .. } if *b == told);
        assert_eq!(program.values.iter().filter(own).count(), 1, "{told:?}");
    }
}

/// An image without a format is refused where its variant names none for its slot, whichever slot that is, and taken where nothing is
/// bound there.
#[test]
fn each_image_without_a_format_is_named_or_not_bound() {
    let source = "#version 450
layout(local_size_x = 1) in;
layout(binding = 0) writeonly uniform image2D zeroth;
layout(binding = 1) writeonly uniform image2D first;
layout(binding = 2) writeonly uniform image2D second;
layout(binding = 3) writeonly uniform image2D third;
void main() {
    imageStore(zeroth, ivec2(0), vec4(1.0));
    imageStore(first, ivec2(0), vec4(1.0));
    imageStore(second, ivec2(0), vec4(1.0));
    imageStore(third, ivec2(0), vec4(1.0));
}";
    let refused = "a storage image without a format the variant does not name";
    let slot = |b: &ReflectedBinding| b.binding - FIRST_SLOT;
    let whole = || drawn(Stage::Compute, source);
    let own = |b: &&ReflectedBinding| b.kind == SlotKind::Storage;
    let mut slots: Vec<_> = whole().bindings.iter().filter(own).map(slot).collect();
    slots.sort_unstable();
    assert_eq!(slots, [0, 1, 2, 3]);
    let named = |of: &dyn Fn(u32) -> bool| -> Vec<_> {
        (0..4)
            .filter(|&n| of(n))
            .map(|n| (n, Format::Rgba8Unorm))
            .collect()
    };
    let taken = |bound: &dyn Fn(u32) -> bool, formats: &[(u32, Format)]| {
        let mut flat = whole();
        flat.bindings.retain(|b| !own(&b) || bound(slot(b)));
        match made(flat, formats) {
            Ok((module, _)) => validate(&module).map(|_| true).expect("a module"),
            Err(ConvertError::Unsupported(why)) if why == refused => false,
            Err(other) => panic!("{other}"),
        }
    };
    assert!(taken(&|_| true, &named(&|_| true)));
    for one in 0..4 {
        assert!(!taken(&|_| true, &named(&|n| n != one)), "{one} not named");
        assert!(
            taken(&|n| n != one, &named(&|n| n != one)),
            "{one} not bound"
        );
        assert!(!taken(&|n| n == one, &[]), "{one} alone");
        assert!(
            !taken(&|n| n == one, &named(&|n| n != one)),
            "{one} alone, the others named"
        );
    }
}

/// One value taken for each sample has the program run for each, whichever of its values it is; and storage written by it is told, whichever
/// of its blocks that is.
#[test]
fn one_of_many_values_or_blocks_is_enough() {
    let extras = |source: &str| {
        let made = made(drawn(Stage::Fragment, source), &[])
            .expect("it is rewritten")
            .1;
        match made.extras {
            StageExtras::Pixel {
                side_effects,
                per_sample,
                ..
            } => (side_effects, per_sample),
            other => panic!("{other:?}"),
        }
    };
    let text = |sampled: Option<usize>, written: Option<usize>| {
        let way = |n| if sampled == Some(n) { "sample" } else { "" };
        let inputs: String = (0..4)
            .map(|n| format!("layout(location = {n}) {} in vec4 in{n};\n", way(n)))
            .collect();
        let blocks: String = (0..4)
            .map(|n| {
                let way = if written == Some(n) { "" } else { "readonly" };
                format!(
                    "layout(std430, binding = {n}) {way} buffer Held{n} {{ float held{n}; }};\n"
                )
            })
            .collect();
        let write = written.map_or(String::new(), |n| format!("held{n} = in1.x;"));
        format!(
            "#version 450
{inputs}{blocks}layout(location = 0) out vec4 o;
void main() {{ o = in0 + in1 + in2 + in3 + vec4(held0, held1, held2, held3); {write} }}"
        )
    };
    assert_eq!(extras(&text(None, None)), (false, false));
    for n in 0..4 {
        assert_eq!(extras(&text(Some(n), None)), (false, true), "value {n}");
        assert_eq!(extras(&text(None, Some(n))), (true, false), "block {n}");
    }
}
