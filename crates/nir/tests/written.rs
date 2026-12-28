//! Route B on programs written out in the flat form, or handed over by Mesa and then changed in one place: what each operation gives,
//! what a program declares of each thing it names, and what is refused by its name, whether or not Mesa's compiler is seen to hand it
//! over.
#![cfg(all(mesa, feature = "standalone"))]

#[path = "support/device.rs"]
mod device;

use device::{Bound, computed};
use naga::{AddressSpace, Binding, BuiltIn, Expression, ImageClass, StorageAccess, StorageFormat};
use wcontainers_gpu::{
    format::Format, reflect::ReflectedBinding, reflect::SLOT_KINDS, reflect::SlotKind,
    reflect::SourceStage, reflect::StageExtras, reflect::VariantKey, shader::ShaderStage,
};
use wcontainers_mesa_compiler::{
    Flat, FlatField, FlatGeometry, FlatInstr, FlatSrc, FlatTessellation, FlatType, FlatVar,
    constants as c,
};
use wcontainers_nir::ConvertError;
use wcontainers_nir::direct::{module, route};
use wcontainers_nir::mesa::{DrawSettings, Flattened, Stage};
use wcontainers_nir::valid::validate;

/// Mesa's compiler through our bridge.
type Bridge = wcontainers_mesa_compiler_direct::Bridge;
/// One stage of a GLSL program as the driver receives it.
type GlslStage = wcontainers_nir::mesa::GlslStage<Bridge>;

/// The bridge's header, whose lists number the operations.
const FLAT_FORM: &str = include_str!("../../mesa-compiler/implementation/direct/bridge/flat.h");

/// The number of `name` in the bridge's list `list`.
fn numbered(list: &str, name: &str) -> u32 {
    let from = FLAT_FORM.split(list).nth(1).expect("the list");
    let named = from.split("X(").skip(1).map(|n| n.split(')').next());
    let at = named
        .take_while(|n| n.is_some())
        .position(|n| n == Some(name));
    u32::try_from(at.unwrap_or_else(|| panic!("no {name}"))).expect("few")
}

fn alu(name: &str) -> u32 {
    numbered("#define WC_ALU_OPS(X)", name)
}

fn intrinsic(name: &str) -> u32 {
    numbered("#define WC_INTRINSICS(X)", name)
}

/// The swizzle that takes a value's components in their order.
const WHOLE: [u8; 4] = [0, 1, 2, 3];
/// An unset number of the bridge's.
const NONE: u32 = u32::MAX;

/// A program being written.
struct Written(Flat);

impl Written {
    fn of(stage: u32) -> Written {
        Written(Flat {
            stage,
            workgroup_size: [1, 1, 1],
            early_fragment_tests: 0,
            values: 0,
            types: Vec::new(),
            fields: Vec::new(),
            vars: Vec::new(),
            initialisers: Vec::new(),
            instrs: Vec::new(),
            geometry: FlatGeometry {
                input: 0,
                output: 0,
                vertices_in: 0,
                max_vertices: 0,
                invocations: 0,
                streams: 0,
            },
            tessellation: FlatTessellation {
                points_in: 0,
                points_out: 0,
                domain: 0,
                spacing: 0,
                counter_clockwise: 0,
                point_mode: 0,
            },
        })
    }

    /// A type of `components` 32-bit numbers of `scalar`, changed by `change`.
    fn ty(&mut self, scalar: u32, components: u32, change: impl FnOnce(&mut FlatType)) -> u32 {
        let kind = if components == 1 {
            c::TYPE_SCALAR
        } else {
            c::TYPE_VECTOR
        };
        let mut ty = FlatType {
            kind,
            scalar,
            bits: 32,
            components,
            columns: 1,
            length: 0,
            element: 0,
            stride: 0,
            row_major: 0,
            dim: c::DIM_OTHER,
            arrayed: 0,
            shadow: 0,
            multisampled: 0,
            sampled: c::SCALAR_FLOAT,
        };
        change(&mut ty);
        self.0.types.push(ty);
        self.0.types.len() as u32 - 1
    }

    /// A list of `length` of type `element`, of any length where it is nought.
    fn list(&mut self, element: u32, length: u32) -> u32 {
        self.ty(c::SCALAR_OTHER, 1, |t| {
            (t.kind, t.element, t.length, t.stride) = (c::TYPE_ARRAY, element, length, 4);
        })
    }

    /// A structure of `fields`, each at its offset or after the one before.
    fn structure(&mut self, fields: &[(u32, i32)]) -> u32 {
        let first = self.0.fields.len() as u32;
        let fields = fields
            .iter()
            .map(|&(type_, offset)| FlatField { type_, offset });
        self.0.fields.extend(fields);
        let length = self.0.fields.len() as u32 - first;
        self.ty(c::SCALAR_OTHER, 1, |t| {
            (t.kind, t.element, t.length) = (c::TYPE_STRUCT, first, length);
        })
    }

    /// A variable of `mode` and type `type_`, changed by `change`.
    fn var(&mut self, mode: u32, type_: u32, change: impl FnOnce(&mut FlatVar)) -> u32 {
        let mut var = FlatVar {
            mode,
            type_,
            builtin: c::BUILTIN_NONE,
            location: 0,
            set: 0,
            binding: 0,
            interpolation: c::INTERP_PERSPECTIVE,
            centroid: 0,
            sample: 0,
            readable: 1,
            writable: 1,
            format: c::FORMAT_NONE,
            initialised: NONE,
            stream: 0,
            blend_source: 0,
            patch: 0,
            invariant: 0,
        };
        change(&mut var);
        self.0.vars.push(var);
        self.0.vars.len() as u32 - 1
    }

    /// An instruction giving `components` numbers of `bits`, of `sources` (each a value and its swizzle), changed by `change`; its value.
    fn instr(
        &mut self,
        (kind, op): (u32, u32),
        (components, bits): (u32, u32),
        sources: &[(u32, [u8; 4])],
        change: impl FnOnce(&mut FlatInstr),
    ) -> u32 {
        let def = self.0.values;
        self.0.values += 1;
        let src = std::array::from_fn(|n| {
            let (def, swizzle) = sources.get(n).copied().unwrap_or((NONE, WHOLE));
            FlatSrc { def, swizzle }
        });
        let mut instr = FlatInstr {
            kind,
            op,
            def,
            components,
            bits,
            sources: sources.len() as u32,
            src,
            value: [0; 4],
            type_: 0,
            tex: [NONE; 10],
            dim: c::DIM_OTHER,
            arrayed: 0,
            shadow: 0,
            component: 0,
            name: None,
        };
        change(&mut instr);
        self.0.instrs.push(instr);
        def
    }

    /// The constant `values`, of `bits` each.
    fn constant(&mut self, values: &[u32], bits: u32) -> u32 {
        let mut value = [0; 4];
        value[..values.len()].copy_from_slice(values);
        let shape = (values.len() as u32, bits);
        self.instr((c::FLAT_CONST, 0), shape, &[], |i| i.value = value)
    }

    /// The place `at` of `base`, of type `type_`.
    fn deref(&mut self, kind: u32, of: &[u32], value: u32, type_: u32) -> u32 {
        let sources: Vec<_> = of.iter().map(|&def| (def, WHOLE)).collect();
        self.instr((c::FLAT_DEREF, kind), (1, 32), &sources, |i| {
            (i.value[0], i.type_) = (value, type_);
        })
    }

    fn load(&mut self, from: u32, components: u32) -> u32 {
        let op = (c::FLAT_INTRINSIC, intrinsic("LOAD_DEREF"));
        self.instr(op, (components, 32), &[(from, WHOLE)], |_| {})
    }

    fn store(&mut self, into: u32, value: u32, mask: u32) {
        let op = (c::FLAT_INTRINSIC, intrinsic("STORE_DEREF"));
        self.instr(op, (0, 32), &[(into, WHOLE), (value, WHOLE)], |i| {
            i.value[2] = mask
        });
    }
}

/// A compute program over one block of words of storage.
struct Words {
    of: Written,
    word: u32,
    held: u32,
}

impl Words {
    fn new() -> Words {
        let mut of = Written::of(c::FLAT_COMPUTE);
        let word = of.ty(c::SCALAR_UINT, 1, |_| {});
        let list = of.list(word, 0);
        let block = of.structure(&[(list, 0)]);
        let var = of.var(c::VAR_STORAGE_BUFFER, block, |v| {
            (v.set, v.binding) = (0, SLOT_KINDS[SlotKind::Storage as usize].first_binding);
        });
        let place = of.deref(c::DEREF_VAR, &[], var, block);
        let held = of.deref(c::DEREF_STRUCT, &[place], 0, list);
        Words { of, word, held }
    }

    /// The place of word `n`.
    fn place(&mut self, n: u32) -> u32 {
        let at = self.of.constant(&[n], 32);
        self.of
            .deref(c::DEREF_ARRAY, &[self.held, at], 0, self.word)
    }

    /// Words `first` and on, `count` of them, one value.
    fn read(&mut self, first: u32, count: u32) -> u32 {
        let parts: Vec<_> = (0..count)
            .map(|n| {
                let place = self.place(first + n);
                self.of.load(place, 1)
            })
            .collect();
        self.gathered(&parts, 32)
    }

    /// One value of `parts`.
    fn gathered(&mut self, parts: &[u32], bits: u32) -> u32 {
        if let [one] = parts {
            return *one;
        }
        let op = (c::FLAT_ALU, alu(&format!("vec{}", parts.len())));
        let sources: Vec<_> = parts.iter().map(|&def| (def, [0; 4])).collect();
        self.of
            .instr(op, (parts.len() as u32, bits), &sources, |_| {})
    }

    /// Writes the `count` numbers of `value` into words `first` and on.
    fn write(&mut self, first: u32, value: u32, count: u32) {
        for n in 0..count {
            let op = (c::FLAT_ALU, alu("mov"));
            let one = self
                .of
                .instr(op, (1, 32), &[(value, [n as u8, 0, 0, 0])], |_| {});
            let place = self.place(first + n);
            self.of.store(place, one, 1);
        }
    }

    /// What the program leaves of `given`, which its block holds.
    fn left(self, given: &[u32]) -> Vec<u32> {
        let bytes = given.iter().flat_map(|w| w.to_le_bytes()).collect();
        let bound = Bound {
            set: 0,
            binding: SLOT_KINDS[SlotKind::Storage as usize].first_binding,
            storage: true,
            bytes,
        };
        let module = module(self.of.0).expect("route B takes it");
        let held = computed(module, &[bound], 1).pop().expect("the block");
        let words = held.as_chunks::<4>().0.iter();
        words.map(|w| u32::from_le_bytes(*w)).collect()
    }
}

/// Why route B refuses `flat`.
fn refusal(flat: Flat) -> String {
    match route(flat) {
        Err(ConvertError::Unsupported(why)) => why,
        Err(other) => panic!("{other}"),
        Ok(_) => panic!("it is taken"),
    }
}

/// A sum, a difference, a mean and the rest of a division, of numbers whole and not, and a truth as a word each way: what each operation
/// is by NIR's own definition of it, on numbers of one and of two parts.
#[test]
fn each_operation_gives_what_nir_defines() {
    let f = |v: f32| v.to_bits();
    let i = |v: i32| v.cast_unsigned();
    // The operation, each source's two numbers, and the two it gives.
    let cases: [(&str, &[[u32; 2]], [u32; 2]); 13] = [
        (
            "fsub",
            &[[f(5.5), f(1.0)], [f(2.0), f(-3.0)]],
            [f(3.5), f(4.0)],
        ),
        ("isub", &[[5, 1], [7, i(-3)]], [i(-2), 4]),
        (
            "flrp",
            &[[f(2.0), f(8.0)], [f(6.0), f(0.0)], [f(0.25), f(0.5)]],
            [f(3.0), f(4.0)],
        ),
        ("irem", &[[i(-7), 7], [3, i(-3)]], [i(-1), 1]),
        ("imod", &[[i(-7), 7], [3, i(-3)]], [2, i(-2)]),
        (
            "frem",
            &[[f(-7.5), f(7.5)], [f(2.0), f(-2.0)]],
            [f(-1.5), f(1.5)],
        ),
        (
            "fmod",
            &[[f(-7.5), f(7.5)], [f(2.0), f(-2.0)]],
            [f(0.5), f(-0.5)],
        ),
        ("iadd", &[[5, 1], [7, i(-3)]], [12, i(-2)]),
        (
            "ffma",
            &[[f(2.0), f(3.0)], [f(4.0), f(5.0)], [f(0.5), f(1.0)]],
            [f(8.5), f(16.0)],
        ),
        ("frcp", &[[f(4.0), f(-0.5)]], [f(0.25), f(-2.0)]),
        ("umod", &[[7, i(-1)], [4, 10]], [3, 5]),
        ("ishr", &[[i(-8), 8], [1, 2]], [i(-4), 2]),
        ("ushr", &[[i(-8), 8], [1, 2]], [0x7fff_fffc, 2]),
    ];
    let mut words = Words::new();
    let (mut given, mut want): (Vec<u32>, Vec<u32>) = Default::default();
    let results = 6 * cases.len() as u32;
    for (n, (name, sources, told)) in (0..).zip(&cases) {
        let read: Vec<_> = sources
            .iter()
            .map(|source| {
                let first = given.len() as u32;
                given.extend(source);
                (words.read(first, 2), WHOLE)
            })
            .collect();
        let value = words
            .of
            .instr((c::FLAT_ALU, alu(name)), (2, 32), &read, |_| {});
        words.write(results + 2 * n, value, 2);
        want.extend(told);
    }
    given.resize(results as usize + want.len(), 0);
    let left = words.left(&given);
    let names = cases.iter().map(|case| case.0);
    for (n, name) in names.enumerate() {
        let at = results as usize + 2 * n;
        assert_eq!(left[at..at + 2], want[2 * n..2 * n + 2], "{name}");
    }
}

/// A truth is nought or not of a word, and every bit of one or none; two truths are one value to choose by, known or not until then.
#[test]
fn truths_are_made_of_words_and_words_of_truths() {
    let mut words = Words::new();
    let given = words.read(0, 2);
    let op = |name| (c::FLAT_ALU, alu(name));
    let truths = words
        .of
        .instr(op("b2b1"), (2, 1), &[(given, WHOLE)], |_| {});
    let bits = words
        .of
        .instr(op("b2b32"), (2, 32), &[(truths, WHOLE)], |_| {});
    words.write(2, bits, 2);
    let [ten, twenty] = [[10, 11], [20, 21]].map(|v| words.of.constant(&v, 32));
    let chosen = |words: &mut Words, by, at| {
        let sources = [(by, WHOLE), (ten, WHOLE), (twenty, WHOLE)];
        let value = words.of.instr(op("bcsel"), (2, 32), &sources, |_| {});
        words.write(at, value, 2);
    };
    // Of the two the other way round, each taken alone.
    let parts = [1, 0].map(|n| {
        let one = [(truths, [n, 0, 0, 0])];
        words.of.instr(op("mov"), (1, 1), &one, |_| {})
    });
    let turned = words.gathered(&parts, 1);
    chosen(&mut words, turned, 4);
    let known = [1, 0].map(|v| words.of.constant(&[v], 1));
    let known = words.gathered(&known, 1);
    chosen(&mut words, known, 6);
    let left = words.left(&[5, 0, 9, 9, 9, 9, 9, 9]);
    assert_eq!(left, [5, 0, u32::MAX, 0, 20, 11, 10, 21]);
}

/// A structure of several parts and a list of lists are read and written each at its own place, whether the program keeps them for itself
/// or shares them among its functions.
#[test]
fn each_part_of_what_a_program_keeps_has_its_own_place() {
    for mode in [c::VAR_FUNCTION, c::VAR_PRIVATE] {
        let mut words = Words::new();
        let pair = words.of.ty(c::SCALAR_UINT, 2, |_| {});
        let row = words.of.list(words.word, 3);
        let rows = words.of.list(row, 2);
        let kept = words
            .of
            .structure(&[(words.word, -1), (pair, -1), (rows, -1)]);
        let var = words.of.var(mode, kept, |_| {});
        let whole = words.of.deref(c::DEREF_VAR, &[], var, kept);
        let first = words.of.deref(c::DEREF_STRUCT, &[whole], 0, words.word);
        let second = words.of.deref(c::DEREF_STRUCT, &[whole], 1, pair);
        let third = words.of.deref(c::DEREF_STRUCT, &[whole], 2, rows);
        // A row told by a word, and a number of it known.
        let told = words.read(0, 1);
        let known = words.of.constant(&[2], 32);
        let at = words.of.deref(c::DEREF_ARRAY, &[third, told], 0, row);
        let at = words.of.deref(c::DEREF_ARRAY, &[at, known], 0, words.word);
        let given = words.read(1, 4);
        let part = |words: &mut Words, from: u8, count| {
            let source = [(given, [from, from + 1, 0, 0])];
            let op = (c::FLAT_ALU, alu("mov"));
            words.of.instr(op, (count, 32), &source, |_| {})
        };
        let (one, two, last) = (
            part(&mut words, 0, 1),
            part(&mut words, 1, 2),
            part(&mut words, 3, 1),
        );
        words.of.store(first, one, 1);
        words.of.store(second, two, 0b11);
        // Of two numbers the second alone.
        let other = words.of.constant(&[70, 80], 32);
        words.of.store(second, other, 0b10);
        words.of.store(at, last, 1);
        for (n, (place, count)) in [(first, 1), (second, 2), (at, 1)].into_iter().enumerate() {
            let value = words.of.load(place, count);
            words.write(5 + 2 * n as u32, value, count);
        }
        let left = words.left(&[1, 11, 22, 33, 44, 0, 0, 0, 0, 0, 0]);
        assert_eq!(left[5..], [11, 0, 22, 80, 44, 0], "mode {mode}");
    }
}

/// What route B takes no program with is refused by its name.
#[test]
fn what_is_not_taken_is_refused_by_name() {
    let compute = || Written::of(c::FLAT_COMPUTE);
    let of_type = |change: fn(&mut FlatType)| {
        let mut of = compute();
        let ty = of.ty(c::SCALAR_FLOAT, 1, change);
        of.var(c::VAR_FUNCTION, ty, |_| {});
        of.0
    };
    assert_eq!(refusal(of_type(|t| t.bits = 16)), "16-bit values");
    assert_eq!(refusal(of_type(|t| t.bits = 64)), "64-bit values");
    let by_rows = |t: &mut FlatType| {
        (t.kind, t.columns, t.components, t.row_major) = (c::TYPE_MATRIX, 3, 3, 1);
    };
    assert_eq!(refusal(of_type(by_rows)), "a matrix kept by rows");
    let of_operation = |bits, name: Option<&str>| {
        let mut of = compute();
        let one = of.constant(&[1], 32);
        of.instr(
            (c::FLAT_ALU, alu("iadd")),
            (1, bits),
            &[(one, WHOLE); 2],
            |i| {
                i.name = name.map(|n| n.as_bytes().to_vec());
            },
        );
        of.0
    };
    assert_eq!(refusal(of_operation(16, Some("iadd"))), "a 16-bit iadd");
    assert_eq!(refusal(of_operation(64, None)), "a 64-bit Alu");
    let of_mode = |mode| {
        let mut of = compute();
        let ty = of.ty(c::SCALAR_FLOAT, 1, |_| {});
        of.var(mode, ty, |_| {});
        of.0
    };
    for mode in [c::VAR_OTHER, c::VAR_IMMEDIATE] {
        assert_eq!(refusal(of_mode(mode)), "a variable of another mode");
    }
    let picture = |t: &mut FlatType| (t.kind, t.dim) = (c::TYPE_TEXTURE, c::DIM_2D);
    let mut of = compute();
    let one = of.ty(c::SCALAR_OTHER, 1, picture);
    let inner = of.list(one, 2);
    let outer = of.list(inner, 2);
    of.var(c::VAR_HANDLE, outer, |_| {});
    let lists = "an array of arrays of textures, samplers or images";
    assert_eq!(refusal(of.0), lists);
    let mut of = compute();
    let one = of.ty(c::SCALAR_OTHER, 1, picture);
    let held = of.structure(&[(one, 0)]);
    of.var(c::VAR_FUNCTION, held, |_| {});
    let structure = "a structure holding textures, samplers or images";
    assert_eq!(refusal(of.0), structure);
    // A row of a texture, which the compiler makes a texture of two dimensions of.
    let mut of = compute();
    let row = of.ty(c::SCALAR_OTHER, 1, |t| {
        (t.kind, t.dim) = (c::TYPE_TEXTURE, c::DIM_1D)
    });
    of.var(c::VAR_HANDLE, row, |_| {});
    assert_eq!(refusal(of.0), "a texture of one row");
    // Lists of numbers are none of those.
    let mut of = compute();
    let number = of.ty(c::SCALAR_FLOAT, 1, |_| {});
    let inner = of.list(number, 2);
    let outer = of.list(inner, 2);
    of.var(c::VAR_FUNCTION, outer, |_| {});
    assert!(route(of.0).is_ok());
}

/// The values a stage gives and takes that a host has none of are refused, each where it is none, and the rest bound as they are.
#[test]
fn a_stage_value_is_bound_where_its_stage_has_it() {
    let (input, output) = (c::VAR_INPUT, c::VAR_OUTPUT);
    let (vertex, fragment) = (c::FLAT_VERTEX, c::FLAT_FRAGMENT);
    let of = |stage, mode, builtin, change: fn(&mut FlatType)| {
        let mut of = Written::of(stage);
        let ty = of.ty(c::SCALAR_FLOAT, 4, change);
        of.var(mode, ty, |v| (v.builtin, v.location) = (builtin, 3));
        of.0
    };
    let plain = |_: &mut FlatType| {};
    for (stage, mode, builtin, why) in [
        (
            fragment,
            input,
            c::BUILTIN_CLIP_DISTANCE,
            "clip distances read by a fragment program",
        ),
        (
            fragment,
            output,
            c::BUILTIN_LAYER,
            "a stage value of the built-in Layer outside a geometry program",
        ),
        (
            vertex,
            output,
            c::BUILTIN_LAYER,
            "a stage value of the built-in Layer outside a geometry program",
        ),
        (
            vertex,
            input,
            c::BUILTIN_LAYER,
            "a stage value of the built-in Layer outside a geometry program",
        ),
        (
            vertex,
            output,
            c::BUILTIN_VIEWPORT_INDEX,
            "a stage value of the built-in ViewportIndex outside a geometry program",
        ),
        (
            fragment,
            input,
            c::BUILTIN_POINT_COORD,
            "gl_PointCoord as a stage value",
        ),
        (
            fragment,
            input,
            c::BUILTIN_TESS_LEVEL_OUTER,
            "a stage value of the built-in TessLevelOuter outside a tessellation program",
        ),
        (
            fragment,
            output,
            c::BUILTIN_OTHER,
            "a stage value of another built-in (Mesa's slot 3)",
        ),
    ] {
        assert_eq!(refusal(of(stage, mode, builtin, plain)), why);
    }
    let listed = |t: &mut FlatType| (t.kind, t.length) = (c::TYPE_ARRAY, 2);
    let array = "a stage value that is an array or a block";
    assert_eq!(refusal(of(fragment, input, c::BUILTIN_NONE, listed)), array);
    // The attributes and the colours of a target are interpolated by nothing; what goes from stage to stage is.
    for (stage, mode, interpolated) in [
        (vertex, input, false),
        (fragment, output, false),
        (vertex, output, true),
        (fragment, input, true),
    ] {
        let made = module(of(stage, mode, c::BUILTIN_NONE, plain)).expect("it is taken");
        let entry = &made.entry_points[0].function;
        let taken = entry.arguments.iter().filter_map(|a| a.binding.as_ref());
        let given = entry
            .result
            .iter()
            .flat_map(|r| match &made.types[r.ty].inner {
                naga::TypeInner::Struct { members, .. } => {
                    members.iter().filter_map(|m| m.binding.as_ref()).collect()
                }
                _ => Vec::new(),
            });
        let bound: Vec<_> = taken.chain(given).collect();
        let [
            Binding::Location {
                location: 3,
                interpolation,
                blend_src: None,
                ..
            },
        ] = bound[..]
        else {
            panic!("{bound:?}");
        };
        assert_eq!(interpolation.is_some(), interpolated, "{stage}, {mode}");
    }
}

/// The program of the only source as the driver draws it, for patches of three points.
fn drawn(stage: Stage, source: &str) -> Flattened {
    drawn_of(&[(stage, source)], stage)
}

/// The one of `stage` of the linked program of `sources`, drawn so.
fn drawn_of(sources: &[(Stage, &str)], stage: Stage) -> Flattened {
    let stages = GlslStage::compile(sources).expect("Mesa compiles it");
    let own = stages.into_iter().find(|s| s.stage == stage);
    let prepared = own.expect("the stage").received.prepare();
    // As a host that draws points of one size takes it.
    let settings = DrawSettings {
        fixed_point_size: true,
        ..DrawSettings::default()
    };
    let prepared = prepared.expect("the driver prepares it");
    let variant = prepared.variant(&settings, &[], &[]);
    let flattened = variant.expect("it binds").flatten(3);
    flattened.expect("it flattens")
}

/// The first instruction of `flat` that `is` tells.
fn found(flat: &mut Flat, is: impl Fn(&FlatInstr) -> bool) -> &mut FlatInstr {
    flat.instrs
        .iter_mut()
        .find(|i| is(i))
        .expect("the instruction")
}

fn is(name: &'static str) -> impl Fn(&FlatInstr) -> bool {
    let op = intrinsic(name);
    move |i| (i.kind, i.op) == (c::FLAT_INTRINSIC, op)
}

/// A program that needs what the driver gives is refused where only a module is asked for, whichever it needs.
#[test]
fn a_program_that_needs_more_than_its_module_is_refused_as_one() {
    let texel = "#version 450
uniform samplerBuffer texels;
layout(location = 0) out vec4 o;
void main() { o = texelFetch(texels, 3); }";
    let image = "#version 450
layout(rgba32f) writeonly uniform imageBuffer texels;
layout(location = 0) out vec4 o;
void main() { imageStore(texels, 3, vec4(1.0)); o = vec4(0.0); }";
    let formless = "#version 450
writeonly uniform image2D marks;
layout(location = 0) out vec4 o;
void main() { imageStore(marks, ivec2(3), vec4(1.0)); o = vec4(0.0); }";
    let length = "a texel buffer, whose length the driver gives";
    for (source, why) in [
        (texel, length),
        (image, length),
        (formless, "a storage image without a format"),
    ] {
        let refused = module(drawn(Stage::Fragment, source).flat).map(|_| ());
        assert_eq!(refused, Err(ConvertError::Unsupported(why.into())));
    }
}

/// The variables of `module` in a set, by their binding, each with its space and type.
fn bound(module: &naga::Module) -> Vec<(u32, AddressSpace, naga::TypeInner)> {
    let of = |g: &naga::GlobalVariable| {
        let binding = g.binding.as_ref()?.binding;
        Some((binding, g.space, module.types[g.ty].inner.clone()))
    };
    module
        .global_variables
        .iter()
        .filter_map(|(_, g)| of(g))
        .collect()
}

/// A block is read and written as the program does, but in a dispatch, whose every block is both: WebGPU takes no buffer that is read
/// alone in one of them and written in another.
#[test]
fn a_block_of_a_dispatch_is_read_and_written() {
    let text = |head: &str, way: &str, body: &str| {
        format!(
            "#version 450
{head}
layout(std430, binding = 0) {way} buffer Held {{ uint held[]; }};
void main() {{ {body} }}"
        )
    };
    // What a dispatch reads it tells in a block of its own.
    let group = "layout(local_size_x = 1) in;
layout(std430, binding = 1) buffer Told { uint kept; };";
    let colour = "layout(location = 0) out vec4 o;";
    let read = StorageAccess::LOAD;
    let both = read | StorageAccess::STORE;
    for (stage, head, way, body, want) in [
        (Stage::Compute, group, "readonly", "kept = held[1];", both),
        (Stage::Compute, group, "", "held[0] = kept = held[1];", both),
        (
            Stage::Fragment,
            colour,
            "readonly",
            "o = vec4(held[1]);",
            read,
        ),
        (
            Stage::Fragment,
            colour,
            "",
            "held[0] = held[1]; o = vec4(1.0);",
            both,
        ),
    ] {
        let flat = drawn(stage, &text(head, way, body)).flat;
        let made = module(flat).expect("it is taken");
        let spaces = bound(&made).into_iter().map(|b| b.1);
        let held: Vec<_> = spaces
            .filter(|s| matches!(s, AddressSpace::Storage { .. }))
            .collect();
        let blocks = if stage == Stage::Compute { 2 } else { 1 };
        let want = vec![AddressSpace::Storage { access: want }; blocks];
        assert_eq!(held, want, "{stage:?}, {way}");
    }
    // As an image of a buffer is, which becomes such a block.
    for (stage, head, way, body, want) in [
        (
            Stage::Compute,
            group,
            "readonly",
            "kept = imageLoad(texels, 1).x;",
            both,
        ),
        (
            Stage::Fragment,
            colour,
            "readonly",
            "o = vec4(imageLoad(texels, 1));",
            read,
        ),
        (
            Stage::Fragment,
            colour,
            "writeonly",
            "imageStore(texels, 1, uvec4(1u)); o = vec4(1.0);",
            both,
        ),
    ] {
        let source = format!(
            "#version 450
{head}
layout(r32ui, binding = 0) {way} uniform uimageBuffer texels;
void main() {{ {body} }}"
        );
        let made = route(drawn(stage, &source).flat)
            .expect("it is taken")
            .module;
        let spaces = bound(&made).into_iter().map(|b| b.1);
        let held: Vec<_> = spaces
            .filter(|s| matches!(s, AddressSpace::Storage { .. }))
            .collect();
        let blocks = if stage == Stage::Compute { 2 } else { 1 };
        let want = vec![AddressSpace::Storage { access: want }; blocks];
        assert_eq!(held, want, "{stage:?}, {way}");
    }
}

/// An image is declared read where it is, written where it is, and written where it is only measured; one that names no format, or a list
/// of them, is told of slot by slot, held as numbers of its own kind until its format is.
#[test]
fn an_image_is_declared_as_the_program_uses_it() {
    let text = |declared: &str, body: &str| {
        format!(
            "#version 450
{declared}
layout(location = 0) out vec4 o;
void main() {{ o = vec4(0.0); {body} }}"
        )
    };
    let (read, written) = (StorageAccess::LOAD, StorageAccess::STORE);
    let (float, sint, uint) = (
        StorageFormat::R32Float,
        StorageFormat::R32Sint,
        StorageFormat::R32Uint,
    );
    for (declared, body, format, access, formless) in [
        (
            "layout(rgba8) readonly uniform image2D one;",
            "o = imageLoad(one, ivec2(0));",
            StorageFormat::Rgba8Unorm,
            read,
            0,
        ),
        (
            "layout(rgba8) writeonly uniform image2D one;",
            "imageStore(one, ivec2(0), o);",
            StorageFormat::Rgba8Unorm,
            written,
            0,
        ),
        (
            "layout(rgba8) writeonly uniform image2D one;",
            "o.x = float(imageSize(one).x);",
            StorageFormat::Rgba8Unorm,
            written,
            0,
        ),
        (
            "layout(rgba8) uniform image2D one;",
            "imageStore(one, ivec2(0), imageLoad(one, ivec2(1)));",
            StorageFormat::Rgba8Unorm,
            read | written,
            0,
        ),
        (
            "writeonly uniform image2D one;",
            "imageStore(one, ivec2(0), o);",
            float,
            written,
            1,
        ),
        (
            "writeonly uniform iimage2D one;",
            "imageStore(one, ivec2(0), ivec4(1));",
            sint,
            written,
            1,
        ),
        (
            "writeonly uniform uimage2D one;",
            "imageStore(one, ivec2(0), uvec4(1u));",
            uint,
            written,
            1,
        ),
    ] {
        let routed = route(drawn(Stage::Fragment, &text(declared, body)).flat);
        let routed = routed.expect("it is taken");
        let images: Vec<_> = bound(&routed.module)
            .into_iter()
            .filter_map(|(_, _, ty)| match ty {
                naga::TypeInner::Image {
                    class: ImageClass::Storage { format, access },
                    ..
                } => Some((format, access)),
                _ => None,
            })
            .collect();
        assert_eq!(images, [(format, access)], "{declared} {body}");
        assert_eq!(routed.rewrites.formatless.len(), formless, "{declared}");
    }
    // A list Mesa leaves whole, after another image.
    let mut of = Written::of(c::FLAT_COMPUTE);
    let first = SLOT_KINDS[SlotKind::Storage as usize].first_binding;
    let one = of.ty(c::SCALAR_OTHER, 1, |t| {
        (t.kind, t.dim, t.sampled) = (c::TYPE_IMAGE, c::DIM_2D, c::SCALAR_FLOAT);
    });
    let three = of.list(one, 3);
    of.var(c::VAR_HANDLE, three, |v| {
        (v.binding, v.readable) = (first + 2, 0)
    });
    let routed = route(of.0).expect("it is taken");
    assert_eq!(routed.rewrites.formatless, [2, 3, 4]);
}

/// The statements of `block` and of every block in it, in their order.
fn statements(block: &naga::Block) -> Vec<&naga::Statement> {
    let inner = |s| match s {
        &naga::Statement::If {
            ref accept,
            ref reject,
            ..
        } => [statements(accept), statements(reject)].concat(),
        naga::Statement::Loop { body, .. } => statements(body),
        _ => Vec::new(),
    };
    block
        .iter()
        .flat_map(|s| std::iter::once(s).chain(inner(s)))
        .collect()
}

/// A barrier waits for the memory it names and for the group where it does, and one of neither is nothing.
#[test]
fn a_barrier_waits_for_what_it_names() {
    use naga::{Barrier as B, Statement as S};
    let seen = |body: &str| -> Vec<(bool, B)> {
        let source = format!(
            "#version 450
layout(local_size_x = 2) in;
shared uint kept[2];
layout(std430, binding = 0) buffer Held {{ uint held[]; }};
void main() {{
    kept[gl_LocalInvocationIndex] = held[2];
    {body};
    held[gl_LocalInvocationIndex] = kept[1u - gl_LocalInvocationIndex];
}}"
        );
        let made = module(drawn(Stage::Compute, &source).flat).expect("it is taken");
        let waits = |s: &S| match s {
            S::ControlBarrier(flags) => Some((true, *flags)),
            S::MemoryBarrier(flags) => Some((false, *flags)),
            _ => None,
        };
        let body = &made.entry_points[0].function.body;
        statements(body).into_iter().filter_map(waits).collect()
    };
    let (group, storage) = (B::WORK_GROUP, B::STORAGE);
    assert_eq!(seen("barrier()"), [(true, group)]);
    assert_eq!(seen("memoryBarrierShared()"), [(false, group)]);
    assert_eq!(seen("memoryBarrierBuffer()"), [(false, storage)]);
    assert_eq!(seen("memoryBarrier()"), [(false, group | storage)]);
    // One Mesa hands over of no memory a program has.
    let mut of = Written::of(c::FLAT_COMPUTE);
    let barrier = (c::FLAT_INTRINSIC, intrinsic("BARRIER"));
    of.instr(barrier, (0, 32), &[], |_| {});
    of.instr(barrier, (0, 32), &[], |i| i.value = [1, 0, 0, 0]);
    let made = module(of.0).expect("it is taken");
    let body = &made.entry_points[0].function.body;
    let left: Vec<_> = statements(body)
        .into_iter()
        .filter(|s| !matches!(s, S::Emit(_) | S::Return { .. }))
        .collect();
    assert!(
        matches!(left[..], [S::ControlBarrier(flags)] if flags.is_empty()),
        "{left:?}"
    );
}

/// Each slope is taken along its own axis, as finely as it is asked for.
#[test]
fn a_slope_is_of_its_axis() {
    use naga::{DerivativeAxis as X, DerivativeControl as C};
    for (name, want) in [
        ("dFdx", (X::X, C::None)),
        ("dFdy", (X::Y, C::None)),
        ("dFdxFine", (X::X, C::Fine)),
        ("dFdyFine", (X::Y, C::Fine)),
        ("dFdxCoarse", (X::X, C::Coarse)),
        ("dFdyCoarse", (X::Y, C::Coarse)),
    ] {
        let source = format!(
            "#version 450
layout(location = 0) in vec2 at;
layout(location = 0) out vec4 o;
void main() {{ o = vec4({name}(at.x * at.y)); }}"
        );
        let made = module(drawn(Stage::Fragment, &source).flat).expect("it is taken");
        let slopes = made.entry_points[0].function.expressions.iter();
        let slopes: Vec<_> = slopes
            .filter_map(|(_, e)| match e {
                Expression::Derivative { axis, ctrl, .. } => Some((*axis, *ctrl)),
                _ => None,
            })
            .collect();
        assert_eq!(slopes, [want], "{name}");
    }
}

/// A value compared with itself asks whether it is a number, of its bits; with another of its parts, how the two compare.
#[test]
fn a_value_unlike_itself_is_told_by_its_bits() {
    let told = |op: &str, second: [u8; 4]| {
        let mut words = Words::new();
        let pair = words.read(0, 2);
        let sources = [(pair, [0; 4]), (pair, second)];
        let truth = words
            .of
            .instr((c::FLAT_ALU, alu(op)), (1, 1), &sources, |_| {});
        let word = words.of.instr(
            (c::FLAT_ALU, alu("b2i32")),
            (1, 32),
            &[(truth, [0; 4])],
            |_| {},
        );
        words.write(2, word, 1);
        words
    };
    let asked = |op, second| {
        let made = module(told(op, second).of.0).expect("it is taken");
        let mut expressions = made.entry_points[0].function.expressions.iter();
        let asks = |e: &Expression| {
            matches!(
                e,
                Expression::Relational {
                    fun: naga::RelationalFunction::IsNan,
                    ..
                }
            )
        };
        expressions.any(|(_, e)| asks(e))
    };
    let (itself, other) = ([0; 4], [1, 0, 0, 0]);
    for op in ["feq", "fneu"] {
        assert!(asked(op, itself), "{op}");
        assert!(!asked(op, other), "{op}");
    }
    let (none, one, two) = (f32::NAN.to_bits(), 1.0f32.to_bits(), 2.0f32.to_bits());
    for (op, second, given, want) in [
        ("feq", itself, [none, one], 0),
        ("feq", itself, [one, two], 1),
        ("fneu", itself, [none, one], 1),
        ("fneu", itself, [one, two], 0),
        ("feq", other, [one, two], 0),
        ("feq", other, [one, one], 1),
        ("fneu", other, [one, two], 1),
        ("fneu", other, [none, none], 1),
    ] {
        let left = told(op, second).left(&[given[0], given[1], 9]);
        assert_eq!(left[2], want, "{op}, {second:?}, {given:?}");
    }
}

/// An offset known only at run time, a comparison past the first level, and a load of fewer numbers than a texel has: each taken as the
/// texture is asked, or refused by its name.
#[test]
fn a_texture_is_asked_as_the_common_form_can() {
    let text = |declared: &str, colour: &str| {
        format!(
            "#version 450
uniform {declared} one;
layout(location = 0) in vec3 at;
layout(location = 0) out vec4 o;
void main() {{ o = {colour}; }}"
        )
    };
    let tex = |i: &FlatInstr| i.kind == c::FLAT_TEX;
    let shadow = text("sampler2DShadow", "vec4(textureLod(one, at, 1.0))");
    let why = "a comparison at a level other than 0";
    assert_eq!(refusal(drawn(Stage::Fragment, &shadow).flat), why);
    let base = text("sampler2DShadow", "vec4(textureLod(one, at, 0.0))");
    assert!(route(drawn(Stage::Fragment, &base).flat).is_ok());
    let moved = text("sampler2D", "textureOffset(one, at.xy, ivec2(1, 2))");
    let mut flat = drawn(Stage::Fragment, &moved).flat;
    assert!(route(flat.clone()).is_ok());
    let sampling = found(&mut flat, tex);
    sampling.tex[c::TEX_SRC_OFFSET as usize] = sampling.tex[c::TEX_SRC_COORD as usize];
    assert_eq!(refusal(flat), "an offset known only at run time");
    let gathered = text("sampler2D", "textureGatherOffset(one, at.xy, ivec2(at.xy))");
    let routed = route(drawn(Stage::Fragment, &gathered).flat).expect("it is taken");
    assert!(routed.rewrites.runtime_gather_offsets);
    // A comparison asked for as four numbers, as old programs ask, gives the one in each.
    let mut flat = drawn(Stage::Fragment, &base).flat;
    found(&mut flat, tex).components = 4;
    let made = module(flat).expect("it is taken");
    validate(&made).expect("four numbers");
}

/// A load of an image gives as many of a texel's numbers as are asked for.
#[test]
fn an_images_texel_gives_the_numbers_asked_for() {
    let source = "#version 450
layout(rgba8) uniform image2D one;
layout(location = 0) out vec4 o;
void main() { o = imageLoad(one, ivec2(0)).xxxx; }";
    for components in 1..=4 {
        let mut flat = drawn(Stage::Fragment, source).flat;
        found(&mut flat, is("IMAGE_DEREF_LOAD")).components = components;
        let made = module(flat).expect("it is taken");
        validate(&made).unwrap_or_else(|e| panic!("{components}: {e}"));
    }
}

/// The texture a known element of a list names is that one alone; one told at run time is any.
#[test]
fn a_known_element_of_a_list_is_that_one() {
    for (index, known) in [("1", true), ("int(at.x)", false)] {
        let mut flat = drawn(
            Stage::Fragment,
            "#version 450
uniform sampler2D all[3];
layout(location = 0) in vec2 at;
layout(location = 0) out vec4 o;
void main() { o = texture(all[int(at.x)], at); }",
        )
        .flat;
        let deref = |i: &FlatInstr| (i.kind, i.op) == (c::FLAT_DEREF, c::DEREF_ARRAY);
        if known {
            // Mesa makes a texture of its own of one it knows: here it is told only as the list's.
            let value = flat.values;
            flat.values += 1;
            let at = flat.instrs.iter().position(deref).expect("the element");
            let mut one = flat.instrs[at].clone();
            (one.kind, one.def, one.components, one.value) =
                (c::FLAT_CONST, value, 1, [1, 0, 0, 0]);
            for i in flat.instrs.iter_mut().filter(|i| deref(i)) {
                i.src[1].def = value;
            }
            flat.instrs.insert(0, one);
        }
        let made = route(flat).expect("it is taken").module;
        let expressions = &made.entry_points[0].function.expressions;
        let lists = |base: &naga::Handle<Expression>| {
            matches!(expressions[*base], Expression::GlobalVariable(_))
        };
        let of_known = expressions
            .iter()
            .any(|(_, e)| matches!(e, Expression::AccessIndex { base, index: 1 } if lists(base)));
        let of_told = expressions
            .iter()
            .any(|(_, e)| matches!(e, Expression::Access { base, .. } if lists(base)));
        assert_eq!((of_known, of_told), (known, !known), "{index}");
    }
}

/// A program is told of as its stage's, with what only a fragment program tells: whether it may leave pixels out, in a branch or a loop,
/// writes storage, or runs for each sample.
#[test]
fn a_program_tells_what_its_stage_does() {
    let rewritten = |stage, source: &str| {
        let Flattened {
            flat,
            key,
            bindings,
        } = drawn(stage, source);
        let routed = route(flat).expect("it is taken");
        let made = wcontainers_nir::direct::rewrite(routed, bindings, &VariantKey::default(), &key);
        made.expect("it is rewritten").1
    };
    let vertex = "#version 450
layout(location = 0) in vec4 at;
void main() { gl_Position = at; }";
    assert_eq!(rewritten(Stage::Vertex, vertex).stage, SourceStage::Vertex);
    let compute = "#version 450
layout(local_size_x = 1) in;
layout(std430) buffer Held { uint held; };
void main() { held = 1u; }";
    assert_eq!(
        rewritten(Stage::Compute, compute).stage,
        SourceStage::Compute
    );
    let fragment = |body: &str| {
        format!(
            "#version 450
layout(location = 0) in vec4 at;
layout(std430) buffer Held {{ uint held[]; }};
layout(location = 0) out vec4 o;
void main() {{ o = at; {body} }}"
        )
    };
    for (body, effects, leaves, each) in [
        ("", false, false, false),
        ("if (at.x > 1.0) discard;", false, true, false),
        (
            "for (int n = 0; n < int(at.x); n++) { if (at[n] > 1.0) discard; o *= 0.5; }",
            false,
            true,
            false,
        ),
        ("held[int(at.x)] = 1u;", true, false, false),
        ("o.x = float(gl_SampleID);", false, false, true),
    ] {
        let told = rewritten(Stage::Fragment, &fragment(body));
        assert_eq!(told.stage, SourceStage::Pixel);
        let StageExtras::Pixel {
            side_effects,
            discards,
            per_sample,
            ..
        } = told.extras
        else {
            panic!("{:?}", told.extras);
        };
        assert_eq!(
            (side_effects, discards, per_sample),
            (effects, leaves, each),
            "{body}"
        );
    }
}

/// The words a program reads of a buffer of texels are told of in its own stage's helper block.
#[test]
fn a_programs_helper_words_are_of_its_stage() {
    use wcontainers_gpu::reflect::HELPER_SET;
    let texel = "uniform samplerBuffer texels;";
    for (stage, own, source) in [
        (
            Stage::Vertex,
            ShaderStage::Vertex,
            format!(
                "#version 450\n{texel}\nvoid main() {{ gl_Position = texelFetch(texels, gl_VertexID); }}"
            ),
        ),
        (
            Stage::Fragment,
            ShaderStage::Fragment,
            format!(
                "#version 450\n{texel}\nlayout(location = 0) out vec4 o;\nvoid main() {{ o = texelFetch(texels, 1); }}"
            ),
        ),
        (
            Stage::Compute,
            ShaderStage::Compute,
            format!(
                "#version 450\nlayout(local_size_x = 1) in;\n{texel}\nlayout(std430) buffer Held {{ vec4 held; }};\nvoid main() {{ held = texelFetch(texels, 1); }}"
            ),
        ),
    ] {
        let made = route(drawn(stage, &source).flat)
            .expect("it is taken")
            .module;
        let mut bindings = made.global_variables.iter().filter_map(|(_, g)| g.binding);
        let block = bindings.find(|b| b.group == HELPER_SET).map(|b| b.binding);
        assert_eq!(block, Some(ShaderStage::helper_binding(own)), "{stage:?}");
    }
}

const PLACED: &str = "#version 450
void main() { gl_Position = vec4(gl_VertexID); }";
const CONTROLLED: &str = "#version 450
layout(vertices = 3) out;
void main() {
    gl_TessLevelOuter[0] = gl_TessLevelOuter[1] = gl_TessLevelOuter[2] = gl_TessLevelInner[0] = 1.0;
}";
const EVALUATED: &str = "#version 450
layout(triangles) in;
void main() { gl_Position = vec4(gl_TessCoord, 1.0); }";
const WHITE: &str = "#version 450
layout(location = 0) out vec4 o;
void main() { o = vec4(1.0); }";

/// The control program `source` among the others of a tessellated draw.
fn controlled(source: &str) -> Flattened {
    let sources = [
        (Stage::Vertex, PLACED),
        (Stage::TessControl, source),
        (Stage::TessEvaluation, EVALUATED),
        (Stage::Fragment, WHITE),
    ];
    drawn_of(&sources, Stage::TessControl)
}

/// A control program's points run one after another, each after every earlier one: it may wait for the others, but not read what they
/// gave, which later ones have not.
#[test]
fn a_control_program_waits_for_its_points_and_reads_none_after() {
    let text = |body: &str| {
        CONTROLLED
            .replace("void main() {", &format!("layout(location = 0) out float told[];\nlayout(std430) buffer Held {{ uint held[]; }};\nvoid main() {{\n    told[gl_InvocationID] = float(gl_InvocationID);\n    {body}"))
    };
    let waits = |s: &naga::Statement| {
        matches!(
            s,
            naga::Statement::ControlBarrier(_) | naga::Statement::MemoryBarrier(_)
        )
    };
    let taken = |body: &str| {
        let made = route(controlled(&text(body)).flat).expect(body).module;
        let functions = made.functions.iter().map(|(_, f)| &f.body);
        functions.flat_map(statements).filter(|s| waits(s)).count()
    };
    assert_eq!(taken("barrier();"), 0);
    // Its own point's, before any wait.
    assert_eq!(
        taken("held[gl_InvocationID] = uint(told[gl_InvocationID]);"),
        0
    );
    // A wait for memory other stages share is one all the same.
    assert_eq!(
        taken("held[0] = 1u; memoryBarrierBuffer(); held[1] = 2u;"),
        1
    );
    let why = "a control program reading outputs after barrier(), whose control points the stage helper runs one after another";
    let read = "barrier(); held[0] = uint(told[(gl_InvocationID + 1) % 3]);";
    assert_eq!(refusal(controlled(&text(read)).flat), why);
}

/// What a geometry, a control or an evaluation program gives and takes beside its own values is each what the stage has, or refused.
#[test]
fn a_staged_value_is_one_its_stage_has() {
    use wcontainers_shaders::staged::{BuiltIn as S, Place};
    let geometry = "#version 450
layout(triangles) in;
layout(triangle_strip, max_vertices = 3) out;
layout(location = 0) in vec4 taken[];
layout(location = 0) out vec4 given;
void main() { gl_Position = taken[0]; given = taken[1]; EmitVertex(); }";
    let vertex = "#version 450
layout(location = 0) out vec4 taken;
void main() { gl_Position = taken = vec4(gl_VertexID); }";
    let fragment = "#version 450
layout(location = 0) in vec4 given;
layout(location = 0) out vec4 o;
void main() { o = given; }";
    let staged = [
        (Stage::Vertex, vertex),
        (Stage::Geometry, geometry),
        (Stage::Fragment, fragment),
    ];
    let of = |stage| match stage {
        Stage::Geometry => drawn_of(&staged, Stage::Geometry).flat,
        _ => {
            let own = "layout(location = 0) out vec4 given[];
layout(location = 0) in vec4 taken[];
void main() {
    given[gl_InvocationID] = taken[0];";
            let control = CONTROLLED.replace("void main() {", own);
            let sources = [
                (Stage::Vertex, vertex),
                (Stage::TessControl, control.as_str()),
                (
                    Stage::TessEvaluation,
                    "#version 450
layout(triangles) in;
layout(location = 0) in vec4 given[];
void main() { gl_Position = given[0]; }",
                ),
                (Stage::Fragment, WHITE),
            ];
            let mut flat = drawn_of(&sources, Stage::TessControl).flat;
            if stage == Stage::TessEvaluation {
                (flat.stage, flat.tessellation.domain) =
                    (c::FLAT_TESS_EVALUATION, c::TESS_TRIANGLES);
            }
            flat
        }
    };
    let changed = |stage, mode, builtin| {
        let mut flat = of(stage);
        let mut vars = flat.vars.iter_mut();
        let var = vars.find(|v| v.mode == mode && v.builtin == c::BUILTIN_NONE);
        var.expect("the value").builtin = builtin;
        flat
    };
    let (input, output) = (c::VAR_INPUT, c::VAR_OUTPUT);
    let (g, t) = (Stage::Geometry, Stage::TessControl);
    for (stage, mode, builtin, want) in [
        (g, output, c::BUILTIN_CLIP_DISTANCE, Some(S::ClipDistance)),
        (t, input, c::BUILTIN_CLIP_DISTANCE, Some(S::ClipDistance)),
        (t, output, c::BUILTIN_CLIP_DISTANCE, Some(S::ClipDistance)),
        // The compiler passes a geometry program those of the vertices before it as values of their own.
        (g, input, c::BUILTIN_CLIP_DISTANCE, None),
        (g, output, c::BUILTIN_LAYER, Some(S::Layer)),
        (g, input, c::BUILTIN_LAYER, None),
        (g, output, c::BUILTIN_VIEWPORT_INDEX, Some(S::ViewportIndex)),
        (g, input, c::BUILTIN_VIEWPORT_INDEX, None),
        (
            t,
            output,
            c::BUILTIN_TESS_LEVEL_OUTER,
            Some(S::OuterFactors),
        ),
        (g, output, c::BUILTIN_TESS_LEVEL_OUTER, None),
        (
            t,
            output,
            c::BUILTIN_TESS_LEVEL_INNER,
            Some(S::InnerFactors),
        ),
        (g, output, c::BUILTIN_TESS_LEVEL_INNER, None),
        (g, input, c::BUILTIN_TESS_LEVEL_INNER, None),
        (g, output, c::BUILTIN_POINT_SIZE, None),
        (t, input, c::BUILTIN_POINT_SIZE, None),
    ] {
        let flat = changed(stage, mode, builtin);
        let what = format!("{stage:?}, {mode}, {builtin}");
        let Some(want) = want else {
            let way = if mode == input { "input" } else { "output" };
            let why = refusal(flat);
            assert!(
                why.contains(&format!("program's {way} of the built-in")),
                "{what}: {why}"
            );
            continue;
        };
        let routed = route(flat).unwrap_or_else(|e| panic!("{what}: {e}"));
        let values = match routed.staged.expect("a staged program") {
            wcontainers_nir::direct::StagedProgram::Geometry(p) => p.values,
            wcontainers_nir::direct::StagedProgram::Control(p) => p.values,
            wcontainers_nir::direct::StagedProgram::Evaluation(p) => p.values,
        };
        let at = |v: &wcontainers_shaders::staged::StageVariable| {
            v.output == (mode == output) && matches!(v.place, Place::BuiltIn(b) if b == want)
        };
        // The control program has levels of its own beside the value changed.
        assert!(values.iter().any(at), "{what}");
    }
}

/// An image without a format in a geometry or a tessellation program is written in the one the variant names for its own slot.
#[test]
fn a_staged_programs_image_takes_the_format_named_for_it() {
    let stored = "writeonly uniform image2D marks;\nvoid main() {\n    imageStore(marks, ivec2(1), vec4(1.0));";
    let geometry = "#version 450
layout(points) in;
layout(points, max_vertices = 1) out;
void main() { gl_Position = gl_in[0].gl_Position; EmitVertex(); }";
    let sources = [
        (Stage::Vertex, PLACED.to_owned()),
        (Stage::Geometry, geometry.replace("void main() {", stored)),
        (Stage::Fragment, WHITE.to_owned()),
    ];
    let sources = sources
        .each_ref()
        .map(|(stage, text)| (*stage, text.as_str()));
    let named = |slot| VariantKey {
        storage_formats: vec![(slot, Format::Rgba8Unorm)],
        ..VariantKey::default()
    };
    let slot = |bindings: &[ReflectedBinding]| {
        let mut all = bindings.iter();
        let image = all
            .find(|b| b.kind == SlotKind::Storage)
            .expect("the image");
        image.binding - SLOT_KINDS[SlotKind::Storage as usize].first_binding
    };
    let why = "a storage image without a format the variant does not name";
    let refused = Err(ConvertError::Unsupported(why.into()));
    for (past, taken) in [(0, true), (1, false)] {
        let Flattened {
            flat,
            key,
            bindings,
        } = drawn_of(&sources, Stage::Geometry);
        let key_of = named(slot(&bindings) + past);
        let routed = route(flat).expect("it is taken");
        let made = wcontainers_nir::direct::geometry(routed, bindings, &key_of, &key).map(|_| ());
        assert_eq!(
            made,
            if taken { Ok(()) } else { refused.clone() },
            "a geometry program, {past}"
        );
        let Flattened {
            flat,
            key,
            bindings,
        } = controlled(&CONTROLLED.replace("void main() {", stored));
        let key_of = named(slot(&bindings) + past);
        let routed = route(flat).expect("it is taken");
        let cut = wcontainers_nir::direct::Tessellator {
            domain: wcontainers_shaders::staged::TessellationDomain::Triangle,
            partitioning: wcontainers_shaders::staged::Partitioning::Integer,
            output: wcontainers_shaders::staged::TessellatorOutput::TrianglesClockwise,
        };
        let made = wcontainers_nir::direct::hull(routed, bindings, cut, &key_of, &key).map(|_| ());
        assert_eq!(
            made,
            if taken { Ok(()) } else { refused.clone() },
            "a control program, {past}"
        );
    }
}

/// A value is stored at once where all of it is, and a part at a time where a part is.
#[test]
fn a_whole_value_is_stored_at_once_and_its_parts_apart() {
    for (mask, stores) in [(0b1111, 1), (0b0101, 2), (0b0010, 1)] {
        let mut of = Written::of(c::FLAT_COMPUTE);
        let four = of.ty(c::SCALAR_UINT, 4, |_| {});
        let var = of.var(c::VAR_FUNCTION, four, |_| {});
        let place = of.deref(c::DEREF_VAR, &[], var, four);
        let value = of.constant(&[1, 2, 3, 4], 32);
        of.store(place, value, mask);
        let made = module(of.0).expect("it is taken");
        let body = &made.entry_points[0].function.body;
        let seen = statements(body)
            .into_iter()
            .filter(|s| matches!(s, naga::Statement::Store { .. }))
            .count();
        assert_eq!(seen, stores, "{mask:#b}");
    }
}
