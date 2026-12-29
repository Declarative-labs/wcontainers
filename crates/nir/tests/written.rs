//! Route B on programs written out in the flat form, or handed over by Mesa and then changed in one place: what each operation gives,
//! what a program declares of each thing it names, and what is refused by its name, whether or not Mesa's compiler is seen to hand it
//! over.
#![cfg(all(mesa, feature = "standalone"))]

#[path = "support/device.rs"]
mod device;
#[path = "written/series.rs"]
mod series;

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
        let scalar = self.0.types[element as usize].scalar;
        self.ty(scalar, 1, |t| {
            (t.kind, t.element, t.length) = (c::TYPE_ARRAY, element, length);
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

/// What one operation gives of what it is given, by NIR's own definition of it (`nir_opcodes.py`).
struct Told {
    name: &'static str,
    /// Each source's numbers, as words.
    of: Vec<Vec<u32>>,
    gives: Vec<u32>,
    /// Whether it takes truths, each a word that is not nought; and whether it gives them, each every bit of a word or none.
    takes_truths: bool,
    gives_truths: bool,
    /// Whether what it gives is a float known to within a part in some thousands.
    near: bool,
    /// Whether each part of what it gives is made of that part of each source alone, so that one part may be asked by itself.
    by_part: bool,
}

/// What an operation gives of each part by itself.
fn told(name: &'static str, of: &[&[u32]], gives: &[u32]) -> Told {
    Told {
        name,
        of: of.iter().map(|source| source.to_vec()).collect(),
        gives: gives.to_vec(),
        takes_truths: false,
        gives_truths: false,
        near: false,
        by_part: true,
    }
}

/// What an operation gives of all parts together.
fn told_of_all(name: &'static str, of: &[&[u32]], gives: &[u32]) -> Told {
    let by_part = false;
    Told {
        by_part,
        ..told(name, of, gives)
    }
}

/// `told`, whose float is known nearly.
fn near(told: Told) -> Told {
    Told { near: true, ..told }
}

/// `told`, which gives truths.
fn truths(told: Told) -> Told {
    let gives_truths = true;
    Told {
        gives_truths,
        ..told
    }
}

/// `told`, which takes truths.
fn of_truths(told: Told) -> Told {
    let takes_truths = true;
    Told {
        takes_truths,
        ..told
    }
}

/// Every bit of a word.
const ALL: u32 = u32::MAX;

/// The operations on floats.
fn told_of_floats() -> Vec<Told> {
    use std::f32::consts::{FRAC_PI_2, FRAC_PI_3, FRAC_PI_6, PI};
    let f = f32::to_bits;
    let [a, b] = [f(5.5), f(-1.25)];
    let nan = f(f32::NAN);
    vec![
        told("fadd", &[&[a, b], &[f(2.0), f(-3.0)]], &[f(7.5), f(-4.25)]),
        told("fsub", &[&[a, b], &[f(2.0), f(-3.0)]], &[f(3.5), f(1.75)]),
        told("fmul", &[&[a, b], &[f(2.0), f(-3.0)]], &[f(11.0), f(3.75)]),
        told("fdiv", &[&[a, b], &[f(2.0), f(-5.0)]], &[f(2.75), f(0.25)]),
        told(
            "ffma",
            &[&[a, b], &[f(2.0), f(4.0)], &[f(0.5), f(1.0)]],
            &[f(11.5), f(-4.0)],
        ),
        told(
            "ffma_weak",
            &[&[a, b], &[f(2.0), f(4.0)], &[f(0.5), f(1.0)]],
            &[f(11.5), f(-4.0)],
        ),
        told(
            "flrp",
            &[&[f(2.0), f(8.0)], &[f(6.0), f(0.0)], &[f(0.25), f(0.5)]],
            &[f(3.0), f(4.0)],
        ),
        told("fneg", &[&[a, b]], &[f(-5.5), f(1.25)]),
        told("fabs", &[&[a, b]], &[f(5.5), f(1.25)]),
        told("fsign", &[&[a, b]], &[f(1.0), f(-1.0)]),
        told("fmin", &[&[a, b], &[f(2.0), f(-1.0)]], &[f(2.0), f(-1.25)]),
        told("fmax", &[&[a, b], &[f(2.0), f(-1.0)]], &[f(5.5), f(-1.0)]),
        told("ffloor", &[&[a, b]], &[f(5.0), f(-2.0)]),
        told("fceil", &[&[a, b]], &[f(6.0), f(-1.0)]),
        told("ffract", &[&[a, b]], &[f(0.5), f(0.75)]),
        told("ftrunc", &[&[f(5.75), b]], &[f(5.0), f(-1.0)]),
        told("fround_even", &[&[f(4.5), f(-1.75)]], &[f(4.0), f(-2.0)]),
        near(told("fsqrt", &[&[f(9.0), f(0.25)]], &[f(3.0), f(0.5)])),
        near(told("frsq", &[&[f(4.0), f(0.25)]], &[f(0.5), f(2.0)])),
        told("frcp", &[&[f(4.0), f(-0.5)]], &[f(0.25), f(-2.0)]),
        near(told("fexp2", &[&[f(3.0), f(-1.0)]], &[f(8.0), f(0.5)])),
        near(told("flog2", &[&[f(8.0), f(0.5)]], &[f(3.0), f(-1.0)])),
        near(told(
            "fpow",
            &[&[f(3.0), f(2.0)], &[f(2.0), f(-2.0)]],
            &[f(9.0), f(0.25)],
        )),
        near(told(
            "fsin",
            &[&[f(FRAC_PI_6), f(-FRAC_PI_2)]],
            &[f(0.5), f(-1.0)],
        )),
        near(told("fcos", &[&[f(FRAC_PI_3), f(PI)]], &[f(0.5), f(-1.0)])),
        told(
            "fmod",
            &[&[f(-7.5), f(7.5)], &[f(2.0), f(-2.0)]],
            &[f(0.5), f(-0.5)],
        ),
        told(
            "frem",
            &[&[f(-7.5), f(7.5)], &[f(2.0), f(-2.0)]],
            &[f(-1.5), f(1.5)],
        ),
        told("frexp_sig", &[&[f(5.0), f(-0.25)]], &[f(0.625), f(-0.5)]),
        told("frexp_exp", &[&[f(5.0), f(-0.25)]], &[3, word(-1)]),
        // A number, its like, and what is no number: the last is as great as none, and equal to none.
        truths(told("flt", &[&[a, a, nan], &[f(6.0), a, a]], &[ALL, 0, 0])),
        truths(told("fge", &[&[a, b, nan], &[a, a, a]], &[ALL, 0, 0])),
        truths(told("feq", &[&[a, b, nan], &[a, a, nan]], &[ALL, 0, 0])),
        truths(told("fneu", &[&[a, b, nan], &[a, a, nan]], &[0, ALL, ALL])),
        told_of_all("fdot2", &[&[a, b], &[f(2.0), f(4.0)]], &[f(6.0)]),
        told_of_all(
            "fdot3",
            &[&[a, b, f(3.0)], &[f(2.0), f(4.0), f(-1.0)]],
            &[f(3.0)],
        ),
        told_of_all(
            "fdot4",
            &[&[a, b, f(3.0), f(0.5)], &[f(2.0), f(4.0), f(-1.0), f(8.0)]],
            &[f(7.0)],
        ),
        told_of_all("pack_half_2x16", &[&[f(1.5), f(-2.0)]], &[0xc000_3e00]),
        told_of_all(
            "pack_unorm_2x16",
            &[&[f(0.2), f(1.5)]],
            &[0xffff_0000 | 13107],
        ),
        told_of_all(
            "pack_unorm_4x8",
            &[&[f(0.2), f(1.5), f(-1.0), f(0.6)]],
            &[u32::from_le_bytes([51, 255, 0, 153])],
        ),
        told_of_all(
            "pack_snorm_4x8",
            &[&[f(-0.2), f(1.5), f(-1.5), f(0.6)]],
            &[u32::from_le_bytes([0xe7, 127, 0x81, 76])],
        ),
        told_of_all(
            "pack_snorm_2x16",
            &[&[f(-0.2), f(1.5)]],
            &[0x7fff_0000 | 0xe667],
        ),
    ]
}

/// The word of a whole number.
fn word(v: i32) -> u32 {
    v.cast_unsigned()
}

/// The operations on whole numbers, bits and truths.
fn told_of_words() -> Vec<Told> {
    let f = f32::to_bits;
    let [m1, m2, m3, m7, m8] = [-1, -2, -3, -7, -8].map(word);
    vec![
        told("iadd", &[&[5, 1], &[7, m3]], &[12, m2]),
        told("isub", &[&[5, 1], &[7, m3]], &[m2, 4]),
        told("imul", &[&[5, 1], &[7, m3]], &[35, m3]),
        told("ineg", &[&[3, m7]], &[m3, 7]),
        told("iabs", &[&[3, m7]], &[3, 7]),
        told("isign", &[&[3, m7, 0]], &[1, m1, 0]),
        told("imin", &[&[5, 1], &[7, m3]], &[5, m3]),
        told("imax", &[&[5, 1], &[7, m3]], &[7, 1]),
        told("umin", &[&[5, 1], &[7, m3]], &[5, 1]),
        told("umax", &[&[5, 1], &[7, m3]], &[7, m3]),
        told("idiv", &[&[m7, 7], &[3, 2]], &[m2, 3]),
        told("udiv", &[&[m7, 7], &[2, 2]], &[0x7fff_fffc, 3]),
        told("irem", &[&[m7, 7, 6], &[3, m3, m3]], &[m1, 1, 0]),
        told("imod", &[&[m7, 7, 6], &[3, m3, m3]], &[2, m2, 0]),
        told("umod", &[&[7, m1], &[4, 10]], &[3, 5]),
        told("ishl", &[&[3, m1], &[4, 1]], &[48, m2]),
        told("ishr", &[&[m8, 8], &[1, 2]], &[word(-4), 2]),
        told("ushr", &[&[m8, 8], &[1, 2]], &[0x7fff_fffc, 2]),
        told("iand", &[&[0b1100, m1], &[0b1010, 9]], &[0b1000, 9]),
        told("ior", &[&[0b1100, 1], &[0b1010, 8]], &[0b1110, 9]),
        told("ixor", &[&[0b1100, m1], &[0b1010, 1]], &[0b0110, m2]),
        told("inot", &[&[0, 1]], &[m1, m2]),
        truths(of_truths(told("iand", &[&[1, 2], &[4, 0]], &[ALL, 0]))),
        truths(of_truths(told("ior", &[&[1, 0], &[0, 0]], &[ALL, 0]))),
        truths(of_truths(told(
            "ixor",
            &[&[1, 0, 4], &[0, 0, 2]],
            &[ALL, 0, 0],
        ))),
        truths(of_truths(told("inot", &[&[0, 1]], &[ALL, 0]))),
        truths(of_truths(told("ieq", &[&[1, 0], &[2, 1]], &[ALL, 0]))),
        truths(of_truths(told("ine", &[&[1, 0], &[2, 1]], &[0, ALL]))),
        truths(told("ilt", &[&[m1, 5, 5], &[1, 5, m1]], &[ALL, 0, 0])),
        truths(told("ige", &[&[m1, 5, 5], &[1, 5, m1]], &[0, ALL, ALL])),
        truths(told("ult", &[&[m1, 5, 5], &[1, 5, m1]], &[0, 0, ALL])),
        truths(told("uge", &[&[m1, 5, 5], &[1, 5, m1]], &[ALL, ALL, 0])),
        truths(told("ieq", &[&[m1, 5], &[1, 5]], &[0, ALL])),
        truths(told("ine", &[&[m1, 5], &[1, 5]], &[ALL, 0])),
        told("i2f32", &[&[3, m7]], &[f(3.0), f(-7.0)]),
        told("u2f32", &[&[3, 1 << 31]], &[f(3.0), f(2_147_483_648.0)]),
        told("f2i32", &[&[f(3.75), f(-7.75)]], &[3, m7]),
        told("f2u32", &[&[f(3.75), f(3e9)]], &[3, 3_000_000_000]),
        of_truths(told("b2f32", &[&[2, 0]], &[f(1.0), f(0.0)])),
        of_truths(told("b2i32", &[&[2, 0]], &[1, 0])),
        of_truths(told("b2b32", &[&[2, 0]], &[ALL, 0])),
        truths(told("b2b1", &[&[2, 0]], &[ALL, 0])),
        told("bit_count", &[&[0b1011, m1]], &[3, 32]),
        // The highest bit set, of a number below nought the highest that is not; and no bit, which is told by -1.
        told("ufind_msb", &[&[0b1011, 0, m2]], &[3, m1, 31]),
        told("ifind_msb", &[&[0b1011, m1, m8]], &[3, m1, 2]),
        told("find_lsb", &[&[0b1000, 0]], &[3, m1]),
        told("bitfield_reverse", &[&[0b1011, 1]], &[0xd000_0000, 1 << 31]),
        told(
            "ubitfield_extract",
            &[&[0xabcd, 0xf0], &[4, 5], &[8, 3]],
            &[0xbc, 7],
        ),
        told(
            "ibitfield_extract",
            &[&[0xabcd, 0x70], &[4, 4], &[8, 4]],
            &[word(0xbc - 0x100), 7],
        ),
        told(
            "bitfield_insert",
            &[&[0xffff, 0], &[0x12, 0xff], &[4, 1], &[8, 2]],
            &[0xf12f, 6],
        ),
        near(told_of_all(
            "unpack_half_2x16",
            &[&[0xc000_3e00]],
            &[f(1.5), f(-2.0)],
        )),
        near(told_of_all(
            "unpack_unorm_2x16",
            &[&[0xffff_0000 | 13107]],
            &[f(0.2), f(1.0)],
        )),
        near(told_of_all(
            "unpack_unorm_4x8",
            &[&[u32::from_le_bytes([51, 255, 0, 153])]],
            &[f(0.2), f(1.0), f(0.0), f(0.6)],
        )),
        near(told_of_all(
            "unpack_snorm_4x8",
            &[&[u32::from_le_bytes([0x81, 127, 0, 0xc1])]],
            &[f(-1.0), f(1.0), f(0.0), f(-63.0 / 127.0)],
        )),
        // The word past the least is no less than -1.
        near(told_of_all(
            "unpack_snorm_2x16",
            &[&[0x8000_0000 | 0xe667]],
            &[f(-6553.0 / 32767.0), f(-1.0)],
        )),
        told("mov", &[&[7, m3]], &[7, m3]),
        told_of_all("vec2", &[&[7], &[8]], &[7, 8]),
        told_of_all("vec3", &[&[7], &[8], &[9]], &[7, 8, 9]),
        told_of_all("vec4", &[&[7], &[8], &[9], &[10]], &[7, 8, 9, 10]),
    ]
}

/// Whether all parts of two values are the same, or any is not: `same`, of values that differ in `apart` or nowhere.
fn told_of_likeness() -> Vec<Told> {
    let f = f32::to_bits;
    let mut told = Vec::new();
    for (names, all, floats) in [
        (["ball_fequal2", "ball_fequal3", "ball_fequal4"], true, true),
        (
            ["bany_fnequal2", "bany_fnequal3", "bany_fnequal4"],
            false,
            true,
        ),
        (
            ["ball_iequal2", "ball_iequal3", "ball_iequal4"],
            true,
            false,
        ),
        (
            ["bany_inequal2", "bany_inequal3", "bany_inequal4"],
            false,
            false,
        ),
    ] {
        for (parts, name) in (2..).zip(names) {
            // Minus nought and nought are one float and two words; what is no number is not like itself.
            let [one, like, apart] = match floats {
                true => [f(0.0), f(-0.0), f(f32::NAN)],
                false => [1 << 31, 1 << 31, 0],
            };
            for at in 0..=parts {
                let first = vec![one; parts];
                let mut second = vec![like; parts];
                if let Some(part) = second.get_mut(at) {
                    *part = apart;
                }
                let same = at == parts;
                let gives = if same == all { ALL } else { 0 };
                told.push(truths(told_of_all(name, &[&first, &second], &[gives])));
            }
        }
    }
    told
}

/// Every operation the bridge names gives what NIR defines: of numbers with signs and without, whole and not, of what is no number, and
/// of truths; on values of several parts, on their parts the other way round, and on each part by itself.
#[test]
fn each_operation_gives_what_nir_defines() {
    let mut cases = told_of_floats();
    cases.extend(told_of_words());
    cases.extend(told_of_likeness());
    // What is told of an operation is told of all the bridge names, but for the choice, which another test makes, and two of 16 bits.
    let mut named: Vec<_> = FLAT_FORM
        .split("#define WC_ALU_OPS(X)")
        .nth(1)
        .and_then(|list| list.split("\n\n").next())
        .expect("the list")
        .split("X(")
        .skip(1)
        .filter_map(|n| n.split(')').next())
        .filter(|n| !["bcsel", "u2u16", "u2u32"].contains(n))
        .collect();
    let mut tried: Vec<_> = cases.iter().map(|case| case.name).collect();
    named.sort_unstable();
    tried.sort_unstable();
    tried.dedup();
    assert_eq!(tried, named);

    let op = |name| (c::FLAT_ALU, alu(name));
    let mut words = Words::new();
    let mut given: Vec<u32> = Vec::new();
    // Each asked of all its parts, and where it may be of them turned round and of each by itself: the case and the parts.
    let asked: Vec<(&Told, Vec<usize>)> = cases
        .iter()
        .flat_map(|case| {
            let parts = 0..case.gives.len();
            let mut asked = vec![parts.clone().collect()];
            if case.by_part {
                asked.push(parts.clone().rev().collect());
                asked.extend(parts.map(|n| vec![n]));
            }
            asked.into_iter().map(move |parts| (case, parts))
        })
        .collect();
    let sources = asked.iter().flat_map(|(case, _)| case.of.iter().flatten());
    let mut result = sources.count() as u32;
    let first_result = result as usize;
    let [yes, nought] = [(1, 1), (0, 32)].map(|(v, bits)| words.of.constant(&[v], bits));
    for (case, parts) in &asked {
        let mut read = Vec::new();
        for source in &case.of {
            let first = given.len() as u32;
            given.extend(source);
            let count = source.len() as u32;
            let mut value = words.read(first, count);
            if case.takes_truths {
                let truths = [(value, WHOLE)];
                value = words.of.instr(op("b2b1"), (count, 1), &truths, |_| {});
            }
            let mut swizzle = WHOLE;
            if case.by_part {
                for (to, from) in swizzle.iter_mut().zip(parts) {
                    *to = *from as u8;
                }
            }
            read.push((value, swizzle));
        }
        let count = parts.len() as u32;
        let bits = if case.gives_truths { 1 } else { 32 };
        let mut value = words.of.instr(op(case.name), (count, bits), &read, |_| {});
        if case.gives_truths {
            let truths = [(value, WHOLE)];
            value = words.of.instr(op("b2b32"), (count, 32), &truths, |_| {});
        }
        // Chosen beside a known number, which is then of the kind the operation gives.
        let chosen = [(yes, [0; 4]), (value, WHOLE), (nought, [0; 4])];
        value = words.of.instr(op("bcsel"), (count, 32), &chosen, |_| {});
        words.write(result, value, count);
        result += count;
    }
    given.resize(result as usize, 0);
    let left = words.left(&given);
    let mut at = first_result;
    for (case, parts) in &asked {
        let want: Vec<_> = parts.iter().map(|&part| case.gives[part]).collect();
        let got = &left[at..at + parts.len()];
        at += parts.len();
        let close = |(got, want): (&u32, &u32)| {
            let [got, want] = [got, want].map(|v| f32::from_bits(*v));
            (got - want).abs() <= want.abs() / 4096.0
        };
        let told = got == want || case.near && got.iter().zip(&want).all(close);
        let (name, of) = (case.name, &case.of);
        assert!(
            told,
            "{name} of {of:x?}, {parts:?}: {got:x?}, not {want:x?}"
        );
    }
}

/// A known number that is infinite or none is kept by its bits, which the common form writes no such number of; any other is written as
/// it is.
#[test]
fn a_known_number_past_all_is_kept_by_its_bits() {
    let [infinite, none, half] = [f32::NEG_INFINITY, f32::NAN, 1.5].map(f32::to_bits);
    let mut words = Words::new();
    let op = |name| (c::FLAT_ALU, alu(name));
    for (n, known) in (0..).zip([infinite, none, half]) {
        let known = words.of.constant(&[known], 32);
        // Of a known number and a given one, 1: the greater, which of none and a number is the number.
        let given = words.read(3, 1);
        let two = [(known, WHOLE), (given, WHOLE)];
        let greater = words.of.instr(op("fmin"), (1, 32), &two, |_| {});
        words.write(n, greater, 1);
    }
    let made = module(words.of.0.clone()).expect("it is taken");
    let expressions = &made.entry_points[0].function.expressions;
    let kept: Vec<_> = expressions
        .iter()
        .filter_map(|(_, e)| match *e {
            Expression::As {
                expr,
                convert: None,
                ..
            } => match expressions[expr] {
                Expression::Literal(naga::Literal::U32(bits)) => Some(bits),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(kept, [infinite, none]);
    let one = 1.0f32.to_bits();
    assert_eq!(words.left(&[0, 0, 0, one]), [infinite, one, one, one]);
}

/// An invocation that covers no sample changes no word (OpenGL 4.6, 14.2), so that what its exchange tells is nothing to go by: the
/// loop of an exchange is left at its first turn where the mask of its samples is nought, whatever it was told.
#[test]
fn an_invocation_of_no_sample_leaves_an_exchange_at_once() {
    let source = "#version 450
layout(std430) buffer Held { int one; uint other; };
layout(location = 0) out vec4 o;
void main() { atomicMin(one, -3); atomicMax(other, 3u); o = vec4(1.0); }";
    let made = rewritten(drawn(Stage::Fragment, source)).expect("it is taken");
    let function = &made.entry_points[0].function;
    // What is known of a truth where the mask is nought: none of the rest is.
    fn known(
        function: &naga::Function,
        made: &naga::Module,
        of: naga::Handle<Expression>,
    ) -> Option<u32> {
        use naga::{BinaryOperator as B, Literal};
        match function.expressions[of] {
            Expression::FunctionArgument(n) => {
                let own = function.arguments[n as usize].binding.as_ref();
                (own == Some(&Binding::BuiltIn(BuiltIn::SampleMask))).then_some(0)
            }
            Expression::Literal(Literal::U32(n)) => Some(n),
            Expression::Constant(c) => match made.global_expressions[made.constants[c].init] {
                Expression::Literal(Literal::U32(n)) => Some(n),
                _ => None,
            },
            Expression::Binary { op, left, right } => {
                let [a, b] = [left, right].map(|side| known(function, made, side));
                match op {
                    B::Equal => Some(u32::from(a? == b?)),
                    B::LogicalOr if a == Some(1) || b == Some(1) => Some(1),
                    _ => None,
                }
            }
            _ => None,
        }
    }
    let mut loops = 0;
    for statement in statements(&function.body) {
        let naga::Statement::Loop { body, .. } = statement else {
            continue;
        };
        loops += 1;
        let left = body.iter().any(|s| match s {
            naga::Statement::If {
                condition, accept, ..
            } => {
                let leaves = matches!(accept.iter().next(), Some(naga::Statement::Break));
                leaves && known(function, &made, *condition) == Some(1)
            }
            _ => false,
        });
        assert!(left, "loop {loops}");
    }
    assert_eq!(loops, 1, "one of the two is of the block's own kind");
}

/// Each atomic operation leaves in its word, and gives, what its name says, of words with signs and without.
#[test]
fn each_atomic_operation_leaves_what_it_names() {
    let minus = word(-3);
    // The word before, what the operation is given, and the word after. A swap is given the value it compares and then the new one.
    let cases: [(u32, u32, &[u32], u32); 11] = [
        (c::ATOMIC_ADD, 5, &[minus], 2),
        (c::ATOMIC_IMIN, 5, &[minus], minus),
        (c::ATOMIC_UMIN, 5, &[minus], 5),
        (c::ATOMIC_IMAX, 5, &[minus], 5),
        (c::ATOMIC_UMAX, 5, &[minus], minus),
        (c::ATOMIC_AND, 0b1100, &[0b1010], 0b1000),
        (c::ATOMIC_OR, 0b1100, &[0b1010], 0b1110),
        (c::ATOMIC_XOR, 0b1100, &[0b1010], 0b0110),
        (c::ATOMIC_EXCHANGE, 5, &[9], 9),
        (c::ATOMIC_COMPARE_EXCHANGE, 5, &[5, 9], 9),
        (c::ATOMIC_COMPARE_EXCHANGE, 5, &[9, 5], 5),
    ];
    for (op, before, given, after) in cases {
        let mut words = Words::new();
        let place = words.place(0);
        let mut sources = vec![(place, WHOLE)];
        sources.extend(given.iter().map(|&v| (words.of.constant(&[v], 32), WHOLE)));
        let name = match given.len() {
            1 => "DEREF_ATOMIC",
            _ => "DEREF_ATOMIC_SWAP",
        };
        let kind = (c::FLAT_INTRINSIC, intrinsic(name));
        let gives = words.of.instr(kind, (1, 32), &sources, |i| i.value[3] = op);
        words.write(1, gives, 1);
        assert_eq!(
            words.left(&[before, 0]),
            [after, before],
            "{op} of {given:?}"
        );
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

/// A matrix a program keeps is so many columns, each read and written whole or a number at a time, whether it is told which or not.
#[test]
fn a_matrix_is_its_columns() {
    let mut words = Words::new();
    let number = words.of.ty(c::SCALAR_FLOAT, 1, |_| {});
    let column = words.of.ty(c::SCALAR_FLOAT, 2, |_| {});
    let matrix = words.of.ty(c::SCALAR_FLOAT, 2, |t| {
        (t.kind, t.columns) = (c::TYPE_MATRIX, 3);
    });
    let var = words.of.var(c::VAR_FUNCTION, matrix, |_| {});
    let whole = words.of.deref(c::DEREF_VAR, &[], var, matrix);
    let place = |words: &mut Words, at| words.of.deref(c::DEREF_ARRAY, &[whole, at], 0, column);
    let columns: Vec<_> = (0..3)
        .map(|n| {
            let at = words.of.constant(&[n], 32);
            place(&mut words, at)
        })
        .collect();
    for (n, &column) in (0..).zip(&columns) {
        let given = words.read(1 + 2 * n, 2);
        words.of.store(column, given, 0b11);
    }
    let told = words.read(0, 1);
    let one = place(&mut words, told);
    let last = words.of.constant(&[1], 32);
    let one = words.of.deref(c::DEREF_ARRAY, &[one, last], 0, number);
    for (at, place, count) in [(7, one, 1), (8, columns[0], 2)] {
        let value = words.of.load(place, count);
        words.write(at, value, count);
    }
    let left = words.left(&[2, 10, 11, 20, 21, 30, 31, 0, 0, 0]);
    assert_eq!(left[7..], [31, 10, 11]);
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
    // Buffers as Vulkan's programs reach them.
    let mut of = compute();
    let first = of.constant(&[0], 32);
    let cast = of.instr(
        (c::FLAT_DEREF, c::DEREF_CAST),
        (1, 32),
        &[(first, WHOLE)],
        |_| {},
    );
    of.load(cast, 1);
    assert_eq!(refusal(of.0), "a pointer cast");
    for name in ["VULKAN_RESOURCE_INDEX", "LOAD_VULKAN_DESCRIPTOR"] {
        let mut of = compute();
        let first = of.constant(&[0], 32);
        let op = (c::FLAT_INTRINSIC, intrinsic(name));
        of.instr(op, (1, 32), &[(first, WHOLE)], |i| {
            i.name = Some(name.as_bytes().to_vec());
        });
        assert_eq!(refusal(of.0), name);
    }
    // Mesa leaves the names of variables nothing uses: one of another mode is refused where it is used.
    for mode in [c::VAR_OTHER, c::VAR_IMMEDIATE] {
        let mut of = compute();
        let ty = of.ty(c::SCALAR_FLOAT, 1, |_| {});
        let var = of.var(mode, ty, |_| {});
        assert!(route(of.0.clone()).is_ok(), "{mode}");
        of.deref(c::DEREF_VAR, &[], var, ty);
        assert_eq!(refusal(of.0), "a variable of another mode");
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

/// The numbers and the places of what the entry point of `made` gives.
fn given(made: &naga::Module) -> Vec<(naga::TypeInner, Option<Binding>)> {
    let entry = &made.entry_points[0].function;
    let Some(result) = &entry.result else {
        return Vec::new();
    };
    let naga::TypeInner::Struct { members, .. } = &made.types[result.ty].inner else {
        panic!("a stage gives a structure");
    };
    let of = |m: &naga::StructMember| (made.types[m.ty].inner.clone(), m.binding.clone());
    members.iter().map(of).collect()
}

/// What a vertex program gives beside its position is given with it; a fragment program that gives nothing gives nothing.
#[test]
fn a_stage_gives_what_it_writes_and_no_more() {
    let vertex = "#version 450
void main() {
    gl_Position = vec4(gl_VertexID);
    gl_ClipDistance[0] = 1.0;
    gl_ClipDistance[1] = float(gl_VertexID);
}";
    let made = module(drawn(Stage::Vertex, vertex).flat).expect("it is taken");
    validate(&made).expect("a module");
    let bound: Vec<_> = given(&made).into_iter().map(|given| given.1).collect();
    let built_in = |builtin| Some(Binding::BuiltIn(builtin));
    let position = built_in(BuiltIn::Position { invariant: false });
    assert_eq!(bound, [position, built_in(BuiltIn::ClipDistances)]);
    let fragment = "#version 450
layout(std430) buffer Held { uint held; };
void main() { held = 1u; }";
    let made = module(drawn(Stage::Fragment, fragment).flat).expect("it is taken");
    validate(&made).expect("a module");
    assert_eq!(given(&made), []);
}

/// The layer a fragment program is in and where in its point it is are two values, each in a place of its own.
#[test]
fn a_fragments_layer_and_place_in_its_point_are_two_values() {
    let fragment = "#version 450
layout(location = 0) out vec4 o;
void main() { o = vec4(gl_PointCoord, gl_Layer, 1.0); }";
    let made = module(drawn(Stage::Fragment, fragment).flat).expect("it is taken");
    validate(&made).expect("a module");
    let arguments = &made.entry_points[0].function.arguments;
    let mut places: Vec<_> = arguments
        .iter()
        .filter_map(|a| match a.binding {
            Some(Binding::Location { location, .. }) => Some(location),
            _ => None,
        })
        .collect();
    places.sort_unstable();
    assert_eq!(places, [u32::MAX - 1, u32::MAX]);
}

/// A source of a blend narrower than a texel is an attribute's: noughts and a last number of one, of its own kind.
#[test]
fn a_narrow_source_of_a_blend_ends_in_one() {
    use naga::Literal as L;
    let [zero, one] = [L::F32(0.0), L::F32(1.0)];
    let [none, single] = [L::I32(0), L::I32(1)];
    for (second, want) in [
        ("float", vec![zero, zero, one]),
        ("vec2", vec![zero, one]),
        ("vec3", vec![one]),
        ("int", vec![none, none, single]),
        ("ivec3", vec![single]),
    ] {
        let source = format!(
            "#version 450
layout(location = 0, index = 0) out {} first;
layout(location = 0, index = 1) out {second} second;
layout(location = 0) in vec4 at;
void main() {{ first = {}(at); second = {second}(at); }}",
            if second.starts_with('i') {
                "ivec4"
            } else {
                "vec4"
            },
            if second.starts_with('i') {
                "ivec4"
            } else {
                "vec4"
            },
        );
        let made = module(drawn(Stage::Fragment, &source).flat).expect("it is taken");
        validate(&made).expect("a module");
        let expressions = &made.entry_points[0].function.expressions;
        let known = |e: &naga::Handle<Expression>| match expressions[*e] {
            Expression::Literal(literal) => Some(literal),
            _ => None,
        };
        let widened: Vec<Vec<_>> = expressions
            .iter()
            .filter_map(|(_, e)| match e {
                Expression::Compose { components, .. } => {
                    let (value, rest) = components.split_first()?;
                    matches!(expressions[*value], Expression::Load { .. })
                        .then(|| rest.iter().filter_map(known).collect())
                }
                _ => None,
            })
            .filter(|rest: &Vec<_>| !rest.is_empty())
            .collect();
        assert_eq!(widened, [want], "{second}");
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

/// `flat` as the back end is given it, with nothing asked of it but the program.
fn rewritten(flat: Flattened) -> Result<naga::Module, ConvertError> {
    let (asked, key) = (VariantKey::default(), flat.key);
    let routed = route(flat.flat)?;
    wcontainers_nir::direct::rewrite(routed, flat.bindings, &asked, &key).map(|made| made.0.module)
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

/// An image of one row is one of two dimensions, and a cube one of its faces, as the host's are; a list is one.
#[test]
fn an_image_has_the_shape_the_host_gives_it() {
    use naga::ImageDimension as D;
    for (dim, arrayed, want) in [
        (c::DIM_1D, 0, (D::D2, false)),
        (c::DIM_1D, 1, (D::D2, true)),
        (c::DIM_2D, 0, (D::D2, false)),
        (c::DIM_2D, 1, (D::D2, true)),
        (c::DIM_3D, 0, (D::D3, false)),
        (c::DIM_CUBE, 0, (D::D2, true)),
        (c::DIM_CUBE, 1, (D::D2, true)),
    ] {
        let mut of = Written::of(c::FLAT_COMPUTE);
        let image = of.ty(c::SCALAR_OTHER, 1, |t| {
            (t.kind, t.dim, t.arrayed) = (c::TYPE_IMAGE, dim, arrayed);
        });
        of.var(c::VAR_HANDLE, image, |v| {
            (v.binding, v.format) = (
                SLOT_KINDS[SlotKind::Storage as usize].first_binding,
                c::FORMAT_RGBA8_UNORM,
            );
        });
        let made = module(of.0).expect("it is taken");
        let shapes: Vec<_> = bound(&made)
            .into_iter()
            .filter_map(|(_, _, ty)| match ty {
                naga::TypeInner::Image { dim, arrayed, .. } => Some((dim, arrayed)),
                _ => None,
            })
            .collect();
        assert_eq!(shapes, [want], "{dim}, {arrayed}");
    }
}

/// An image's size tells its layers after its width and height, and of a cube's, six layers each, how many cubes.
#[test]
fn a_cubes_layers_are_told_six_by_six() {
    for (image, cubes) in [("image2DArray", false), ("imageCubeArray", true)] {
        let source = format!(
            "#version 450
layout(rgba8) writeonly uniform {image} one;
layout(location = 0) out vec4 o;
void main() {{ o = vec4(imageSize(one), 1.0); }}"
        );
        let made = module(drawn(Stage::Fragment, &source).flat).expect("it is taken");
        validate(&made).expect(image);
        let expressions = &made.entry_points[0].function.expressions;
        let layers = |e| {
            let layers = Expression::ImageQuery {
                image: expressions
                    .iter()
                    .find(|(_, e)| matches!(e, Expression::GlobalVariable(_)))
                    .expect("the image")
                    .0,
                query: naga::ImageQuery::NumLayers,
            };
            format!("{:?}", expressions[e]) == format!("{layers:?}")
        };
        let six = |e| matches!(expressions[e], Expression::Literal(naga::Literal::U32(6)));
        let divided = expressions.iter().any(|(_, e)| match *e {
            Expression::Binary {
                op: naga::BinaryOperator::Divide,
                left,
                right,
            } => layers(left) && six(right),
            _ => false,
        });
        assert_eq!(divided, cubes, "{image}");
    }
}

/// What each call of `block` is given, where it is known, and which function it is of.
fn calls(function: &naga::Function) -> Vec<(naga::Handle<naga::Function>, Vec<Option<u32>>)> {
    let known = |e: &naga::Handle<Expression>| match function.expressions[*e] {
        Expression::Literal(naga::Literal::U32(v)) => Some(v),
        _ => None,
    };
    statements(&function.body)
        .into_iter()
        .filter_map(|s| match s {
            naga::Statement::Call {
                function,
                arguments,
                ..
            } => Some((*function, arguments.iter().map(known).collect())),
            _ => None,
        })
        .collect()
}

/// An operation on an image of a buffer is a call of one function an operation, however often it is asked: a swap is given the new value
/// and then the one it compares.
#[test]
fn an_operation_on_an_image_of_a_buffer_is_one_function() {
    let source = "#version 450
layout(local_size_x = 1) in;
layout(r32ui) uniform uimageBuffer texels;
layout(std430) buffer Held { uint held[]; };
void main() {
    held[0] = imageAtomicCompSwap(texels, 1, 7u, 9u);
    held[1] = imageAtomicExchange(texels, 2, 11u);
    held[2] = imageAtomicCompSwap(texels, 3, 8u, 10u);
    held[3] = imageAtomicExchange(texels, 4, 12u);
}";
    let made = route(drawn(Stage::Compute, source).flat)
        .expect("it is taken")
        .module;
    let calls = calls(&made.entry_points[0].function);
    // After the texel's place.
    let given: Vec<_> = calls.iter().map(|call| call.1[1..].to_vec()).collect();
    let known = |v: &[u32]| v.iter().map(|&v| Some(v)).collect::<Vec<_>>();
    let want = [&[9, 7][..], &[11], &[10, 8], &[12]].map(known);
    assert_eq!(given, want);
    let [swap, exchange, second_swap, second_exchange] = [0, 1, 2, 3].map(|n| calls[n].0);
    assert_eq!((swap, exchange), (second_swap, second_exchange));
    assert_ne!(swap, exchange);
    let takes = |f: naga::Handle<_>| made.functions[f].arguments.len();
    assert_eq!((takes(swap), takes(exchange)), (3, 2));
}

/// The statements of `block` and of every block in it, in their order.
fn statements(block: &naga::Block) -> Vec<&naga::Statement> {
    let mut all = Vec::new();
    for statement in block.iter() {
        all.push(statement);
        match statement {
            naga::Statement::If { accept, reject, .. } => {
                all.extend(statements(accept));
                all.extend(statements(reject));
            }
            naga::Statement::Loop { body, .. } => all.extend(statements(body)),
            _ => {}
        }
    }
    all
}

/// Each try of an exchange that goes on until it holds compares with the word as last seen: read before the first try, and then what the
/// try before found there; and the word seen last is what the operation tells.
#[test]
fn an_exchange_is_tried_with_the_word_last_seen() {
    use naga::Statement as S;
    let source = "#version 450
layout(local_size_x = 1) in;
layout(std430) buffer Held { int one; uint other; int told; };
void main() { told = int(atomicMin(other, 3u)); atomicMax(other, 5u); told = atomicMin(one, -3); }";
    // The word of the other kind goes through the loop: here the block is of whole numbers with a sign where `told` is stored.
    let made = rewritten(drawn(Stage::Compute, source)).expect("it is taken");
    let function = &made.entry_points[0].function;
    let expressions = &function.expressions;
    let loads = |of| match expressions[of] {
        Expression::Load { pointer } => Some(pointer),
        _ => None,
    };
    let is_local = |of| matches!(expressions[of], Expression::LocalVariable(_));
    let mut before: Vec<&S> = Vec::new();
    let mut loops = 0;
    for statement in statements(&function.body) {
        let S::Loop { body, .. } = statement else {
            before.push(statement);
            continue;
        };
        loops += 1;
        let tried = body.iter().find_map(|s| match s {
            S::Atomic {
                pointer,
                fun:
                    naga::AtomicFunction::Exchange {
                        compare: Some(compared),
                    },
                result: Some(result),
                ..
            } => Some((*pointer, *compared, *result)),
            _ => None,
        });
        let (word, compared, result) = tried.expect("an exchange in the loop");
        let held = loads(compared).expect("what is compared is loaded");
        assert!(is_local(held), "from a variable of the function");
        let within = |block: &naga::Block, of| {
            block
                .iter()
                .any(|s| matches!(s, S::Emit(range) if range.clone().any(|e| e == of)))
        };
        assert!(within(body, compared), "loaded again at each turn");
        let stored = |s: &&S| match **s {
            S::Store { pointer, value } if pointer == held => Some(value),
            _ => None,
        };
        let first: Vec<_> = before.iter().filter_map(stored).collect();
        assert_eq!(first.len(), 1, "one value before the first try");
        assert_eq!(loads(first[0]), Some(word), "the word itself");
        let later: Vec<_> = body.iter().filter_map(|s| stored(&s)).collect();
        assert_eq!(later.len(), 1, "one value after each try");
        let Expression::AccessIndex { base, index } = expressions[later[0]] else {
            panic!("the try's answer is not taken apart");
        };
        // The old value is the first member of an exchange's answer (WGSL, `__atomic_compare_exchange_result`).
        assert_eq!((base, index), (result, 0));
    }
    assert!(loops > 0, "no loop");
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
    let taken = |flat: Flat| {
        let made = module(flat).expect("it is taken");
        validate(&made).expect("a module");
        made
    };
    taken(drawn(Stage::Fragment, &base).flat);
    let moved = text("sampler2D", "textureOffset(one, at.xy, ivec2(1, 2))");
    let mut flat = drawn(Stage::Fragment, &moved).flat;
    taken(flat.clone());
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

/// The numbers a program reads of an image of a buffer are of the image's kind, as many as are asked for; its length is a whole number,
/// whatever its texels are.
#[test]
fn an_image_of_a_buffer_gives_numbers_of_its_kind() {
    let taken = |flat: Flattened| {
        let made = rewritten(flat).expect("it is rewritten");
        validate(&made).map(|_| ())
    };
    let text = |declared: &str, body: &str| {
        format!(
            "#version 450
layout({declared}) uniform;
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 o;
void main() {{ {body} }}"
        )
    };
    let load = text("rgba8", "o = imageLoad(texels, 3).xxxx;")
        .replace("uniform;", "readonly uniform imageBuffer texels;");
    for components in 1..=4 {
        let mut flat = drawn(Stage::Fragment, &load);
        found(&mut flat.flat, is("IMAGE_DEREF_LOAD")).components = components;
        assert_eq!(taken(flat), Ok(()), "{components}");
    }
    let length = text(
        "rgba8",
        "o = vec4(at.x > 1.0 ? imageSize(texels) : int(at.y));",
    )
    .replace("uniform;", "readonly uniform imageBuffer texels;");
    assert_eq!(taken(drawn(Stage::Fragment, &length)), Ok(()));
}

/// How a texture is sampled is as the program asks: at a level the host finds, moved by a number, at one told, or by two slopes; and of
/// a gather the number asked for.
#[test]
fn a_texture_is_sampled_at_the_level_asked_for() {
    use naga::{SampleLevel as L, SwizzleComponent as S};
    // Of one of a list as of one alone: its layer is a whole number, whatever the rest of its place is.
    let shapes = [("sampler2D", "at.xy"), ("sampler2DArray", "at")];
    for (sampler, at) in shapes {
        for (colour, level, number) in [
            (format!("texture(one, {at})"), "Auto", None),
            (format!("texture(one, {at}, at.z)"), "Bias", None),
            (format!("textureLod(one, {at}, 1.0)"), "Exact", None),
            (format!("textureLod(one, {at}, 0.0)"), "Exact", None),
            (
                format!("textureGrad(one, {at}, at.xy, at.yx)"),
                "Gradient",
                None,
            ),
            (format!("textureGather(one, {at}, 2)"), "Zero", Some(S::Z)),
            (format!("vec4(texture(one, {at}).y)"), "Auto", None),
        ] {
            let source = format!(
                "#version 450
uniform {sampler} one;
layout(location = 0) in vec3 at;
layout(location = 0) out vec4 o;
void main() {{ o = {colour}; }}"
            );
            let made = module(drawn(Stage::Fragment, &source).flat).expect("it is taken");
            validate(&made).unwrap_or_else(|e| panic!("{colour}: {e}"));
            let expressions = &made.entry_points[0].function.expressions;
            let asked: Vec<_> = expressions
                .iter()
                .filter_map(|(_, e)| match e {
                    Expression::ImageSample { gather, level, .. } => Some((level, *gather)),
                    _ => None,
                })
                .collect();
            let [(sampled, gathered)] = asked[..] else {
                panic!("{colour}: {asked:?}");
            };
            let named = match sampled {
                L::Auto => "Auto",
                L::Zero => "Zero",
                L::Exact(_) => "Exact",
                L::Bias(_) => "Bias",
                L::Gradient { .. } => "Gradient",
            };
            assert_eq!((named, gathered), (level, number), "{colour}");
            // The slopes are at.xy across and at.yx down, each taken of its own numbers.
            if let L::Gradient { x, y } = *sampled {
                let taken = |of: naga::Handle<Expression>| match &expressions[of] {
                    Expression::Compose { components, .. } => components
                        .iter()
                        .map(|c| match expressions[*c] {
                            Expression::AccessIndex { index, .. } => index,
                            ref other => panic!("{colour}: {other:?}"),
                        })
                        .collect(),
                    Expression::Swizzle { pattern, .. } => {
                        pattern[..2].iter().map(|c| *c as u32).collect::<Vec<_>>()
                    }
                    other => panic!("{colour}: {other:?}"),
                };
                assert_eq!([taken(x), taken(y)], [[0, 1], [1, 0]], "{colour}");
            }
        }
    }
}

/// Has the elements of lists `flat` names at run time be the one numbered `index`: of one it knows Mesa makes a texture of its own, so
/// that only a program written out names it so.
fn known_elements(flat: &mut Flat, index: u32) {
    let deref = |i: &FlatInstr| (i.kind, i.op) == (c::FLAT_DEREF, c::DEREF_ARRAY);
    let value = flat.values;
    flat.values += 1;
    let at = flat.instrs.iter().position(deref).expect("the element");
    let mut one = flat.instrs[at].clone();
    (one.kind, one.def, one.components, one.value) = (c::FLAT_CONST, value, 1, [index, 0, 0, 0]);
    for i in flat.instrs.iter_mut().filter(|i| deref(i)) {
        i.src[1].def = value;
    }
    flat.instrs.insert(0, one);
}

/// A texture compared is one of depth, whether it is one alone or any of a list, a known one or one told at run time.
#[test]
fn a_texture_compared_is_one_of_depth() {
    for (declared, one, known) in [
        ("one", "one", false),
        ("all[3]", "all[int(at.x)]", false),
        ("all[3]", "all[int(at.x)]", true),
    ] {
        let source = format!(
            "#version 450
uniform sampler2DShadow {declared};
layout(location = 0) in vec3 at;
layout(location = 0) out vec4 o;
void main() {{ o = vec4(texture({one}, at)); }}"
        );
        let mut flat = drawn(Stage::Fragment, &source);
        if known {
            known_elements(&mut flat.flat, 1);
        }
        let made = rewritten(flat).expect(declared);
        validate(&made).unwrap_or_else(|e| panic!("{declared}, {known}: {e}"));
    }
}

/// The numbers a program reads of a buffer of texels are of the buffer's kind, as many as are asked for; and its length is asked alone.
#[test]
fn a_buffer_of_texels_gives_numbers_of_its_kind() {
    let text = |sampler: &str, body: &str| {
        format!(
            "#version 450
uniform {sampler} texels;
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 o;
void main() {{ {body} }}"
        )
    };
    let whole = "int one = int(texelFetch(texels, int(at.x)).x);
    o = vec4(one / 3, uint(one) / 3u, 0, 1);";
    for (sampler, body) in [
        ("samplerBuffer", "o = texelFetch(texels, int(at.x)) * 0.5;"),
        ("isamplerBuffer", whole),
        ("usamplerBuffer", whole),
        ("samplerBuffer", "o = vec4(textureSize(texels));"),
    ] {
        for components in [1, 4] {
            let mut flat = drawn(Stage::Fragment, &text(sampler, body)).flat;
            let load = |i: &&mut FlatInstr| (i.kind, i.op) == (c::FLAT_TEX, c::TEX_LOAD);
            if let Some(load) = flat.instrs.iter_mut().find(load) {
                load.components = components;
            }
            let made = route(flat).expect(body).module;
            validate(&made).unwrap_or_else(|e| panic!("{sampler}, {components}: {body}: {e}"));
        }
    }
}

/// How a patch is cut is told of its evaluation program: into points where it asks for them, into lines of a patch of lines, and else into
/// triangles the other way round than it says, whose coordinates are seen from below.
#[test]
fn a_patch_is_cut_as_its_program_says() {
    use wcontainers_shaders::staged::{
        Partitioning as P, TessellationDomain as D, TessellatorOutput as T,
    };
    let sources = [
        (Stage::Vertex, PLACED),
        (Stage::TessControl, CONTROLLED),
        (Stage::TessEvaluation, EVALUATED),
        (Stage::Fragment, WHITE),
    ];
    let evaluation = drawn_of(&sources, Stage::TessEvaluation).flat;
    let domains = [
        (c::TESS_TRIANGLES, D::Triangle),
        (c::TESS_QUADS, D::Quad),
        (c::TESS_ISOLINES, D::Isoline),
    ];
    let spacings = [
        (c::TESS_EQUAL, P::Integer),
        (c::TESS_FRACTIONAL_ODD, P::FractionalOdd),
        (c::TESS_FRACTIONAL_EVEN, P::FractionalEven),
    ];
    for (domain, cut_domain) in domains {
        for (spacing, partitioning) in spacings {
            for (points, counter_clockwise) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
                let mut flat = evaluation.clone();
                let told = &mut flat.tessellation;
                (told.domain, told.spacing) = (domain, spacing);
                (told.point_mode, told.counter_clockwise) = (points, counter_clockwise);
                let cut = route(flat).expect("it is taken").tessellator;
                let output = match (points, domain, counter_clockwise) {
                    (1, ..) => T::Points,
                    (_, c::TESS_ISOLINES, _) => T::Lines,
                    (.., 1) => T::TrianglesClockwise,
                    _ => T::TrianglesCounterClockwise,
                };
                let want = wcontainers_nir::direct::Tessellator {
                    domain: cut_domain,
                    partitioning,
                    output,
                };
                assert!(
                    cut == Some(want),
                    "{domain}, {spacing}, {points}, {counter_clockwise}"
                );
            }
        }
    }
}

/// What a draw may ask of a program beside the program is taken where the common form can make it, each by itself, and refused where it
/// reads what only the driver knows.
#[test]
fn what_a_draw_asks_of_a_program_is_taken_or_refused() {
    use wcontainers_gpu::reflect::VariantFlags;
    let source = "#version 450
uniform sampler2D one;
layout(location = 0) in vec2 at;
layout(location = 0) out vec4 o;
void main() { o = texture(one, at); }";
    let vertex = "#version 450
layout(location = 0) in vec4 at;
void main() { gl_Position = at; }";
    let plain = VariantKey::default;
    let refused = "a variant rewrite reading the program's stage values";
    for (stage, source, asked, taken) in [
        (Stage::Fragment, source, plain(), true),
        (
            Stage::Fragment,
            source,
            VariantKey {
                flags: VariantFlags::COUNTING,
                ..plain()
            },
            true,
        ),
        (
            Stage::Vertex,
            vertex,
            VariantKey {
                pulled: vec![(0, wcontainers_gpu::state::VertexFormat::Float32x4)],
                ..plain()
            },
            true,
        ),
        (
            Stage::Fragment,
            source,
            VariantKey {
                border_in_shader: 1,
                ..plain()
            },
            true,
        ),
        (
            Stage::Fragment,
            source,
            VariantKey {
                lod_bias: 1,
                ..plain()
            },
            true,
        ),
        (
            Stage::Fragment,
            source,
            VariantKey {
                texture_layers: vec![(0, 2)],
                ..plain()
            },
            true,
        ),
        (
            Stage::Fragment,
            source,
            VariantKey {
                samples: 4,
                ..plain()
            },
            false,
        ),
        (
            Stage::Fragment,
            source,
            VariantKey {
                flags: VariantFlags::DEPTH_CLAMP,
                ..plain()
            },
            false,
        ),
    ] {
        let Flattened {
            flat,
            key,
            bindings,
        } = drawn(stage, source);
        let routed = route(flat).expect("it is taken");
        let made = wcontainers_nir::direct::rewrite(routed, bindings, &asked, &key).map(|_| ());
        match taken {
            true => assert_eq!(made, Ok(()), "{asked:?}"),
            false => assert_eq!(
                made,
                Err(ConvertError::Unsupported(refused.into())),
                "{asked:?}"
            ),
        }
    }
}

/// A module that is none is refused with every reason, from the outermost to the last.
#[test]
fn a_module_that_is_none_is_refused_with_every_reason() {
    let mut made = module(drawn(Stage::Fragment, WHITE).flat).expect("it is taken");
    validate(&made).expect("a module");
    // A fragment program has no groups.
    made.entry_points[0].workgroup_size = [1; 3];
    let Err(ConvertError::Invalid(why)) = validate(&made) else {
        panic!("it is taken");
    };
    let reasons = "Entry point main at Fragment is invalid: Workgroup size is not applicable";
    assert_eq!(why.trim_end(), reasons);
}

/// The numbers a program reads of a texture are of the texture's kind: each is divided as that kind is.
#[test]
fn a_textures_numbers_are_of_its_kind() {
    for sampler in ["isampler2D", "usampler2D"] {
        let source = format!(
            "#version 450
uniform {sampler} one;
layout(location = 0) out vec4 o;
void main() {{
    int signed_one = int(texelFetch(one, ivec2(1), 0).x);
    o = vec4(signed_one / 3, uint(signed_one) / 3u, 0, 1);
}}"
        );
        let made = module(drawn(Stage::Fragment, &source).flat).expect("it is taken");
        validate(&made).unwrap_or_else(|e| panic!("{sampler}: {e}"));
    }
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
        if known {
            known_elements(&mut flat, 1);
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
/// writes storage, or runs for each sample, as one does that is told which it is or takes a value at each (OpenGL 4.6, 14.3.1.1).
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
layout(location = 1) sample in vec4 finer;
layout(location = 2) centroid in vec4 inner;
layout(std430) buffer Held {{ uint held[]; }};
layout(rgba8) uniform image2D marks;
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
        // Each branch does enough of its own to stay one.
        (
            "if (at.x > 1.0) { for (int n = 0; n < int(at.y); n++) o += sin(o); }
            else { for (int n = 0; n < int(at.z); n++) o += cos(o); if (o.x < 9.0) discard; }",
            false,
            true,
            false,
        ),
        ("held[int(at.x)] = 1u;", true, false, false),
        ("imageStore(marks, ivec2(1), at);", true, false, false),
        ("o.x = float(gl_SampleID);", false, false, true),
        ("o *= finer;", false, false, true),
        ("o *= inner;", false, false, false),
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
    // Another's, with no wait at all.
    assert_eq!(taken("held[0] = uint(told[(gl_InvocationID + 1) % 3]);"), 0);
    // A wait for memory other stages share is one all the same.
    assert_eq!(
        taken("held[0] = 1u; memoryBarrierBuffer(); held[1] = 2u;"),
        1
    );
    let why = "a control program reading outputs after barrier(), whose control points the stage helper runs one after another";
    let read = "barrier(); held[0] = uint(told[(gl_InvocationID + 1) % 3]);";
    assert_eq!(refusal(controlled(&text(read)).flat), why);
}

/// The points of a patch are told a control program by its draw, and an evaluation program are those its control program makes; a geometry
/// program has no patch.
#[test]
fn a_patchs_points_are_told_by_its_stage() {
    use wcontainers_shaders::staged::{BuiltIn as S, Place};
    let evaluation = "#version 450
layout(triangles) in;
void main() { gl_Position = vec4(gl_PatchVerticesIn); }";
    let geometry = "#version 450
layout(points) in;
layout(points, max_vertices = 1) out;
void main() { gl_Position = vec4(gl_PrimitiveIDIn); EmitVertex(); }";
    let control = CONTROLLED.replace("= 1.0;", "= float(gl_PatchVerticesIn);");
    // No control program is linked with it, so that the compiler does not know the points.
    let apart = [(Stage::Vertex, PLACED), (Stage::TessEvaluation, evaluation)];
    let evaluated = drawn_of(&apart, Stage::TessEvaluation).flat;
    let points = |flat: Flat| {
        let routed = route(flat).expect("it is taken");
        let values = match routed.staged.expect("a staged program") {
            wcontainers_nir::direct::StagedProgram::Geometry(p) => p.values,
            wcontainers_nir::direct::StagedProgram::Control(p) => p.values,
            wcontainers_nir::direct::StagedProgram::Evaluation(p) => p.values,
        };
        let told = |v: &&wcontainers_shaders::staged::StageVariable| {
            matches!(v.place, Place::BuiltIn(S::ControlPointCount))
        };
        let expressions = routed.module.entry_points.iter().flat_map(|e| {
            let literal = |(_, e): (_, &Expression)| match e {
                Expression::Literal(naga::Literal::I32(v)) => Some(*v),
                _ => None,
            };
            e.function.expressions.iter().filter_map(literal)
        });
        (values.iter().filter(told).count(), expressions.collect())
    };
    assert_eq!(points(controlled(&control).flat), (1, Vec::new()));
    assert_eq!(points(evaluated), (0, vec![3]));
    // One linked with a control program is told its points by the compiler.
    let sources = [
        (Stage::Vertex, PLACED),
        (Stage::TessControl, control.as_str()),
        (Stage::TessEvaluation, evaluation),
        (Stage::Fragment, WHITE),
    ];
    let linked = drawn_of(&sources, Stage::TessEvaluation).flat;
    assert!(!linked.instrs.iter().any(is("LOAD_PATCH_VERTICES_IN")));
    assert_eq!(points(linked).0, 0);
    let sources = [
        (Stage::Vertex, PLACED),
        (Stage::Geometry, geometry),
        (Stage::Fragment, WHITE),
    ];
    let mut flat = drawn_of(&sources, Stage::Geometry).flat;
    let asked = found(&mut flat, is("LOAD_PRIMITIVE_ID"));
    asked.op = intrinsic("LOAD_PATCH_VERTICES_IN");
    asked.name = Some(b"the points of a patch".to_vec());
    assert_eq!(refusal(flat), "the points of a patch");
}

/// The numbers of an output a program writes are stored where its value lies in it, those its mask leaves out not.
#[test]
fn the_numbers_an_output_is_given_are_stored_in_their_places() {
    let source = "#version 450
layout(location = 0) in vec4 at;
layout(location = 0) out vec4 o;
void main() { o = at.wzyx; }";
    for (first, components, mask, want) in [
        (0, 4, 0b1111, vec![0, 1, 2, 3]),
        (0, 4, 0b1010, vec![1, 3]),
        (1, 3, 0b101, vec![1, 3]),
        (2, 2, 0b10, vec![3]),
    ] {
        let mut flat = drawn(Stage::Fragment, source).flat;
        let store = found(&mut flat, is("STORE_STAGE"));
        (store.component, store.value[2]) = (first, mask);
        let value = store.src[0].def;
        found(&mut flat, |i| i.def == value).components = components;
        let made = module(flat).expect("it is taken");
        validate(&made).unwrap_or_else(|e| panic!("{first}, {components}: {e}"));
        let function = &made.entry_points[0].function;
        let stored: Vec<_> = statements(&function.body)
            .into_iter()
            .filter_map(|s| match s {
                naga::Statement::Store { pointer, .. } => match function.expressions[*pointer] {
                    Expression::AccessIndex { index, .. } => Some(index),
                    _ => None,
                },
                _ => None,
            })
            .collect();
        assert_eq!(stored, want, "{first}, {components}, {mask:#b}");
    }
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

/// A geometry program's value goes to the stream its program names, the others staying in theirs.
#[test]
fn a_value_goes_to_the_stream_its_program_names() {
    let geometry = "#version 450
layout(points) in;
layout(points, max_vertices = 1) out;
layout(location = 0) in vec4 first[];
layout(location = 1) in vec4 second[];
layout(location = 0) out vec4 one;
layout(location = 1) out vec4 other;
void main() { gl_Position = vec4(0.0); one = first[0]; other = second[0]; EmitVertex(); }";
    let vertex = "#version 450
layout(location = 0) in vec4 given;
layout(location = 1) in vec4 besides;
layout(location = 0) out vec4 first;
layout(location = 1) out vec4 second;
void main() { gl_Position = vec4(0.0); first = given; second = besides; }";
    let sources = [
        (Stage::Vertex, vertex),
        (Stage::Geometry, geometry),
        (
            Stage::Fragment,
            "#version 450
layout(location = 0) in vec4 one;
layout(location = 1) in vec4 other;
layout(location = 0) out vec4 o;
void main() { o = one + other; }",
        ),
    ];
    for stream in 0..4 {
        let mut flat = drawn_of(&sources, Stage::Geometry).flat;
        let of_program = |v: &&mut FlatVar| v.mode == c::VAR_OUTPUT && v.builtin == c::BUILTIN_NONE;
        let last = flat
            .vars
            .iter_mut()
            .filter(of_program)
            .max_by_key(|v| v.location);
        last.expect("the program's values").stream = stream;
        let routed = route(flat).expect("it is taken");
        let Some(wcontainers_nir::direct::StagedProgram::Geometry(program)) = routed.staged else {
            panic!("no geometry program");
        };
        let at = |v: &wcontainers_shaders::staged::StageVariable| match v.place {
            wcontainers_shaders::staged::Place::Location { location, .. } => {
                v.output.then_some((location, v.stream))
            }
            _ => None,
        };
        let mut streams: Vec<_> = program.values.iter().filter_map(at).collect();
        streams.sort_unstable();
        assert_eq!(streams, [(0, 0), (1, stream)]);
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
