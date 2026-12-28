//! Programs written out in dxbc-spirv's IR as its `ir/ir.md` defines it, lowered, taken by naga's
//! validator and run on the CPU ([`crate::evaluator`]): the values they leave are the ones the IR's
//! rules give, worked out here.

extern crate std;

use super::super::*;
use crate::evaluator::{End, Level, Machine, Texture, Value, b, f, i, parts, slope, u};
use alloc::string::ToString;
use wcontainers_gpu::format::Format;

mod geometry;
mod hull;
mod refused;
mod several;
mod views;

const VOID: Ty = Ty {
    dims: Vec::new(),
    members: Vec::new(),
};

fn ty(scalar: u8, size: u8) -> Ty {
    array(scalar, size, &[])
}

/// An array type, its counts innermost first.
fn array(scalar: u8, size: u8, dims: &[u32]) -> Ty {
    Ty {
        dims: dims.to_vec(),
        members: vec![Basic { scalar, size }],
    }
}

/// One instruction: its name, opcode, type, the instructions it refers to by name and its literals.
/// The name "" refers to null, and a number to a constant: `3` unsigned, `-3i` signed, `0.5f` a float,
/// several with commas a vector.
#[derive(Clone)]
struct Row {
    name: String,
    code: u16,
    ty: Ty,
    refs: Vec<String>,
    lits: Vec<u64>,
}

fn op(name: &str, code: u16, ty: Ty, refs: &[&str], lits: &[u64]) -> Row {
    Row {
        name: name.into(),
        code,
        ty,
        refs: refs.iter().map(|r| r.to_string()).collect(),
        lits: lits.to_vec(),
    }
}

/// The type and literals of the constant a reference writes out.
fn constant(name: &str) -> (Ty, Vec<u64>) {
    let mut kind = scalar::U32;
    let lits: Vec<u64> = name
        .split(',')
        .map(|part| {
            if let Some(v) = part.strip_suffix('f') {
                kind = scalar::F32;
                return v.parse::<f32>().expect("a float").to_bits().into();
            }
            if let Some(v) = part.strip_suffix('i') {
                kind = scalar::I32;
                return v.parse::<i32>().expect("an integer").cast_unsigned().into();
            }
            part.parse::<u32>()
                .unwrap_or_else(|_| panic!("nothing is named {part}"))
                .into()
        })
        .collect();
    (ty(kind, lits.len() as u8), lits)
}

struct Program {
    ir: Ir,
    names: Vec<String>,
}

/// The program of `stage` with `declared` and, where `code` starts with no function, a function of
/// `code`'s blocks (the first unnamed where `code` starts with no label).
fn program(stage: u64, declared: &[Row], code: &[Row]) -> Program {
    let mut rows = vec![op("", code::ENTRY_POINT, VOID, &["main"], &[stage])];
    rows.extend_from_slice(declared);
    let whole = code[0].code == code::FUNCTION;
    let mut body = Vec::new();
    if !whole {
        body.push(op("main", code::FUNCTION, VOID, &[], &[]));
        if code[0].code != code::LABEL {
            body.push(op("start", code::LABEL, VOID, &[], &[construct::NONE]));
        }
    }
    body.extend_from_slice(code);
    if !whole {
        body.push(op("", code::FUNCTION_END, VOID, &[], &[]));
    }
    let known: Vec<String> = rows.iter().chain(&body).map(|r| r.name.clone()).collect();
    let mut constants: Vec<Row> = Vec::new();
    for r in rows.iter().chain(&body).flat_map(|r| &r.refs) {
        if !known.contains(r) && !r.is_empty() && !constants.iter().any(|c| c.name == *r) {
            let (ty, lits) = constant(r);
            constants.push(op(r, code::CONSTANT, ty, &[], &lits));
        }
    }
    // The constants go before the declarations that refer to them, after the entry point.
    rows.splice(1..1, constants);
    rows.extend(body);
    let names: Vec<String> = rows.iter().map(|r| r.name.clone()).collect();
    let id = |name: &String| match name.is_empty() {
        true => 0,
        false => names.iter().position(|n| n == name).expect("a name") as u32 + 1,
    };
    let ops = rows
        .iter()
        .map(|r| Op {
            code: r.code,
            flags: 0,
            ty: r.ty.clone(),
            refs: r.refs.iter().map(id).collect(),
            lits: r.lits.clone(),
        })
        .collect();
    Program {
        ir: Ir { ops, spaces: false },
        names,
    }
}

impl Program {
    /// The id of the instruction named `name`.
    fn id(&self, name: &str) -> u32 {
        let at = self.names.iter().position(|n| n == name);
        at.unwrap_or_else(|| panic!("nothing is named {name}")) as u32 + 1
    }

    /// The name the module gives the variable of declaration `name`.
    fn variable(&self, name: &str) -> String {
        let id = self.id(name);
        let what = match self.ir.op(id).expect("a declaration").code {
            code::DCL_LDS => "lds",
            code::DCL_SCRATCH => "scratch",
            code::DCL_INPUT | code::DCL_INPUT_BUILT_IN => "in",
            _ => "out",
        };
        format!("{what}{id}")
    }

    fn refused(&self, variant: &VariantKey) -> Option<ConvertError> {
        lower(&self.ir, variant).err()
    }

    /// The program lowered for `variant`.
    fn made(&self, variant: &VariantKey) -> (Module, Reflection) {
        let (m, reflection, stage) = lower(&self.ir, variant).unwrap_or_else(|e| panic!("{e}"));
        let runs = match stage {
            ShaderStage::Vertex => naga::ShaderStage::Vertex,
            ShaderStage::Fragment => naga::ShaderStage::Fragment,
            ShaderStage::Compute => naga::ShaderStage::Compute,
        };
        assert_eq!(m.entry_points[0].stage, runs);
        (m, reflection)
    }

    /// The program lowered for `variant`, which naga's validator takes.
    fn lowered(&self, variant: &VariantKey) -> (Module, Reflection) {
        let (m, reflection) = self.made(variant);
        naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&m)
        .unwrap_or_else(|e| panic!("{e:?}"));
        (m, reflection)
    }

    /// Reads the program back from the WGSL naga writes of it, in which a value used outside the block it was made in has no
    /// name: naga's validator does not look for one.
    fn read_back(&self) {
        let (m, _) = self.made(&VariantKey::default());
        let info = naga::valid::Validator::new(
            naga::valid::ValidationFlags::all(),
            naga::valid::Capabilities::all(),
        )
        .validate(&m)
        .unwrap_or_else(|e| panic!("{e:?}"));
        let flags = naga::back::wgsl::WriterFlags::empty();
        let text = naga::back::wgsl::write_string(&m, &info, flags).expect("WGSL is written");
        naga::front::wgsl::parse_str(&text)
            .unwrap_or_else(|e| panic!("{}", e.emit_to_string(&text)));
    }

    /// What the program leaves in `name`, a declaration's variable, where the variables of `given`
    /// hold those values first; the program takes no inputs.
    fn leaves(&self, given: &[(&str, Value)], name: &str) -> Value {
        self.read_back();
        let (m, _) = self.lowered(&VariantKey::default());
        let mut machine = Machine::new(&m);
        for (n, v) in given {
            machine.set(&self.variable(n), v.clone());
        }
        assert_eq!(machine.enter(Vec::new()), End::Returned(None));
        machine.global(&self.variable(name)).clone()
    }
}

fn lds(name: &str, ty: Ty) -> Row {
    op(name, code::DCL_LDS, ty, &["main"], &[])
}

fn load(name: &str, ty: Ty, from: &str, address: &str) -> Row {
    op(name, code::LDS_LOAD, ty, &[from, address], &[])
}

fn store(to: &str, address: &str, value: &str) -> Row {
    op("", code::LDS_STORE, VOID, &[to, address, value], &[])
}

fn returns() -> Row {
    op("", code::RETURN, VOID, &[], &[])
}

/// A block with no construct of its own.
fn label(name: &str) -> Row {
    op(name, code::LABEL, VOID, &[], &[construct::NONE])
}

fn selection(name: &str, merge: &str) -> Row {
    op(
        name,
        code::LABEL,
        VOID,
        &[merge],
        &[construct::STRUCTURED_SELECTION],
    )
}

fn loops(name: &str, merge: &str, again: &str) -> Row {
    op(
        name,
        code::LABEL,
        VOID,
        &[merge, again],
        &[construct::STRUCTURED_LOOP],
    )
}

fn branch(to: &str) -> Row {
    op("", code::BRANCH, VOID, &[to], &[])
}

fn either(condition: &str, yes: &str, no: &str) -> Row {
    op(
        "",
        code::BRANCH_CONDITIONAL,
        VOID,
        &[condition, yes, no],
        &[],
    )
}

fn compute(declared: &[Row], code: &[Row]) -> Program {
    program(ir::stage::COMPUTE, declared, code)
}

/// A float, or a vector of several.
fn floats(values: &[f32]) -> Value {
    match values {
        &[v] => f(v),
        _ => parts(f, values),
    }
}

const F32: u8 = scalar::F32;
const U32: u8 = scalar::U32;
const I32: u8 = scalar::I32;
const BOOL: u8 = scalar::BOOL;

fn refusal(name: &'static str) -> Option<ConvertError> {
    Some(ConvertError::Unsupported(name))
}

fn broken(what: &str) -> Option<ConvertError> {
    Some(ConvertError::Malformed(what.into()))
}

/// A load from a vector gives the components it asks for: all of it, its first ones, or those from the
/// component its address names on; asking past the vector's end is refused by name.
#[test]
fn a_load_gives_the_components_asked_from_the_one_named() {
    let held = [1.5, 2.5, 3.5, 4.5];
    for n in 1..=4u8 {
        for size in 1..=4u8 {
            for from in [None, Some(0), Some(1), Some(2), Some(3)] {
                let address = from.map_or(String::new(), |c: u8| c.to_string());
                let p = compute(
                    &[lds("v", ty(F32, n)), lds("o", ty(F32, size))],
                    &[
                        load("x", ty(F32, size), "v", &address),
                        store("o", "", "x"),
                        returns(),
                    ],
                );
                let first = from.unwrap_or(0);
                if first + size > n {
                    assert_eq!(
                        p.refused(&VariantKey::default()),
                        refusal(crate::refusal::VECTOR_LOAD_ACROSS_ELEMENTS),
                        "{size} of {n} from {from:?}"
                    );
                    continue;
                }
                let got = p.leaves(&[("v", floats(&held[..n as usize]))], "o");
                let asked = &held[first as usize..(first + size) as usize];
                assert_eq!(got, floats(asked), "{size} of {n} from {from:?}");
            }
        }
    }
}

/// A store into a vector writes its components from the one its address names on and keeps the others;
/// a value of another size than a vector named whole, or one past the vector's end, is refused by
/// name.
#[test]
fn a_store_writes_the_components_from_the_one_named() {
    let held = [1.5, 2.5, 3.5, 4.5];
    let new = [-1.0, -2.0, -3.0, -4.0];
    for n in 1..=4u8 {
        for size in 1..=4u8 {
            for from in [None, Some(0), Some(1), Some(2), Some(3)] {
                let address = from.map_or(String::new(), |c: u8| c.to_string());
                let p = compute(
                    &[lds("v", ty(F32, n)), lds("w", ty(F32, size))],
                    &[
                        load("x", ty(F32, size), "w", ""),
                        store("v", &address, "x"),
                        returns(),
                    ],
                );
                let first = from.unwrap_or(0);
                let fits = match from {
                    None => size == n,
                    Some(c) => c + size <= n,
                };
                if !fits {
                    assert_eq!(
                        p.refused(&VariantKey::default()),
                        refusal(crate::refusal::VECTOR_STORE_ACROSS_ELEMENTS),
                        "{size} into {n} from {from:?}"
                    );
                    continue;
                }
                let given = [
                    ("v", floats(&held[..n as usize])),
                    ("w", floats(&new[..size as usize])),
                ];
                let mut want = held;
                want[first as usize..(first + size) as usize]
                    .copy_from_slice(&new[..size as usize]);
                assert_eq!(
                    p.leaves(&given, "v"),
                    floats(&want[..n as usize]),
                    "{size} into {n} from {from:?}"
                );
            }
        }
    }
}

/// A component chosen at run time is loaded and stored alone; two components from one chosen at run
/// time are refused by name.
#[test]
fn a_component_chosen_at_run_time_is_taken_alone() {
    // Of a struct's member, named after the array's index and the member's.
    let pair = Ty {
        dims: vec![2],
        members: vec![ty(F32, 1).members[0], ty(F32, 4).members[0]],
    };
    let p = compute(
        &[lds("a", pair), lds("o", ty(F32, 1))],
        &[
            load("x", ty(F32, 1), "a", "1,1,2"),
            store("o", "", "x"),
            returns(),
        ],
    );
    let element = |k: f32| Value::Parts(vec![f(k), floats(&[k + 1.0, k + 2.0, k + 3.0, k + 4.0])]);
    let given = Value::Parts(vec![element(10.0), element(20.0)]);
    assert_eq!(p.leaves(&[("a", given)], "o"), f(23.0));
    let held = [1.5, 2.5, 3.5, 4.5];
    let moves = |size: u8| {
        let declared = [
            lds("v", ty(F32, 4)),
            lds("at", ty(U32, 1)),
            lds("o", ty(F32, size)),
        ];
        let loads = compute(
            &declared,
            &[
                load("k", ty(U32, 1), "at", ""),
                load("x", ty(F32, size), "v", "k"),
                store("o", "", "x"),
                returns(),
            ],
        );
        let stores = compute(
            &declared,
            &[
                load("k", ty(U32, 1), "at", ""),
                load("x", ty(F32, size), "o", ""),
                store("v", "k", "x"),
                returns(),
            ],
        );
        (loads, stores)
    };
    let (loads, stores) = moves(1);
    for k in 0..4 {
        let given = [("v", floats(&held)), ("at", u(k)), ("o", f(-9.0))];
        assert_eq!(loads.leaves(&given, "o"), f(held[k as usize]), "{k}");
        let mut want = held;
        want[k as usize] = -9.0;
        assert_eq!(stores.leaves(&given, "v"), floats(&want), "{k}");
    }
    let (loads, stores) = moves(2);
    assert_eq!(
        loads.refused(&VariantKey::default()),
        refusal(crate::refusal::VECTOR_LOAD_ACROSS_ELEMENTS)
    );
    assert_eq!(
        stores.refused(&VariantKey::default()),
        refusal(crate::refusal::VECTOR_STORE_ACROSS_ELEMENTS)
    );
}

/// A vector moved between it and an array of scalars takes consecutive ones, from the one its address
/// names (a constant, or one known at run time) or, where it names none, the first (`ir/ir.md`:
/// "multiple consecutive scalars will be loaded at once"). The array is the second of two, its place
/// given with the scalar's by a composed address or by one vector loaded from memory.
#[test]
fn a_vector_moves_consecutive_scalars_of_an_array() {
    let numbers = |from: u32| Value::Parts((from..from + 6).map(u).collect());
    let held = Value::Parts(vec![numbers(10), numbers(20)]);
    let pair = Value::Parts(vec![u(1), u(2)]);
    for (address, first) in [("1,3", 3), ("composed", 2), ("loaded", 2), ("1", 0)] {
        let given = [
            ("a", held.clone()),
            ("at", pair.clone()),
            ("w", parts(u, &[7, 8, 9])),
        ];
        let declared = [
            lds("a", array(U32, 1, &[6, 2])),
            lds("at", ty(U32, 2)),
            lds("w", ty(U32, 3)),
            lds("o", ty(U32, 3)),
        ];
        let addressed = [
            load("loaded", ty(U32, 2), "at", ""),
            load("k", ty(U32, 1), "at", "1"),
            op(
                "composed",
                code::COMPOSITE_CONSTRUCT,
                ty(U32, 2),
                &["1", "k"],
                &[],
            ),
        ];
        let mut code = addressed.to_vec();
        code.extend([
            load("x", ty(U32, 3), "a", address),
            store("o", "", "x"),
            returns(),
        ]);
        let got = compute(&declared, &code).leaves(&given, "o");
        assert_eq!(
            got.words(),
            [20 + first, 21 + first, 22 + first],
            "{address}"
        );
        let mut code = addressed.to_vec();
        code.extend([
            load("x", ty(U32, 3), "w", ""),
            store("a", address, "x"),
            returns(),
        ]);
        let got = compute(&declared, &code).leaves(&given, "a");
        let mut want: Vec<u32> = (10..16).chain(20..26).collect();
        want[6 + first as usize..9 + first as usize].copy_from_slice(&[7, 8, 9]);
        assert_eq!(got.words(), want, "{address}");
    }
}

/// A loop whose only block goes back to itself leaves by its condition whichever way round the branch
/// names its header and its merge block: five turns.
#[test]
fn a_loop_of_one_block_runs_until_its_condition_leaves() {
    for (compare, yes, no) in [(code::U_LT, "loop", "done"), (code::U_GE, "done", "loop")] {
        let p = compute(
            &[lds("o", ty(U32, 1))],
            &[
                label("start"),
                branch("loop"),
                loops("loop", "done", "loop"),
                op(
                    "n",
                    code::PHI,
                    ty(U32, 1),
                    &["start", "0", "loop", "next"],
                    &[],
                ),
                op("next", code::I_ADD, ty(U32, 1), &["n", "1"], &[]),
                store("o", "", "next"),
                op("c", compare, ty(BOOL, 1), &["next", "5"], &[]),
                either("c", yes, no),
                label("done"),
                returns(),
            ],
        );
        assert_eq!(p.leaves(&[], "o"), u(5), "{yes} else {no}");
    }
}

/// A loop with a body and a continue construct of three blocks, a selection of its own among them,
/// goes back or leaves from the last one, whichever way round the branch names the two: for n from 0
/// to 5 the body adds n to `sum`, and the continue construct counts the odd ones.
#[test]
fn a_continue_construct_runs_its_blocks_and_goes_back_from_the_last() {
    for (compare, yes, no) in [(code::U_LT, "loop", "done"), (code::U_GE, "done", "loop")] {
        let p = compute(
            &[lds("sum", ty(U32, 1)), lds("odd", ty(U32, 1))],
            &[
                label("start"),
                branch("loop"),
                loops("loop", "done", "again"),
                op(
                    "n",
                    code::PHI,
                    ty(U32, 1),
                    &["start", "0", "last", "next"],
                    &[],
                ),
                branch("body"),
                label("body"),
                load("s", ty(U32, 1), "sum", ""),
                op("t", code::I_ADD, ty(U32, 1), &["s", "n"], &[]),
                store("sum", "", "t"),
                branch("again"),
                selection("again", "last"),
                op("low", code::I_AND, ty(U32, 1), &["n", "1"], &[]),
                op("isodd", code::I_NE, ty(BOOL, 1), &["low", "0"], &[]),
                either("isodd", "bump", "last"),
                label("bump"),
                load("a", ty(U32, 1), "odd", ""),
                op("a1", code::I_ADD, ty(U32, 1), &["a", "1"], &[]),
                store("odd", "", "a1"),
                branch("last"),
                label("last"),
                op("next", code::I_ADD, ty(U32, 1), &["n", "1"], &[]),
                op("c", compare, ty(BOOL, 1), &["next", "6"], &[]),
                either("c", yes, no),
                label("done"),
                returns(),
            ],
        );
        assert_eq!(p.leaves(&[], "sum"), u(15), "{yes} else {no}");
        assert_eq!(p.leaves(&[], "odd"), u(3), "{yes} else {no}");
    }
}

/// The last block of a loop goes back to its header or on to its merge block (`ir/ir.md`: "largely
/// matches SPIR-V"): one that names another block beside either, in the loop's one block or its
/// continue construct, is refused by name; so is a continue construct that goes back from a block
/// before its last.
#[test]
fn a_loop_that_leaves_from_its_end_to_another_block_is_refused() {
    // A switch in a continue construct that goes back to the header: only the construct's last block may.
    let switched = compute(
        &[lds("s", ty(U32, 1)), lds("o", ty(BOOL, 1))],
        &[
            label("start"),
            branch("loop"),
            loops("loop", "done", "again"),
            load("v", ty(U32, 1), "s", ""),
            load("c", ty(BOOL, 1), "o", ""),
            branch("again"),
            selection("again", "last"),
            op(
                "",
                code::SWITCH,
                VOID,
                &["v", "last", "1", "one", "2", "loop"],
                &[],
            ),
            label("one"),
            branch("last"),
            label("last"),
            either("c", "loop", "done"),
            label("done"),
            returns(),
        ],
    );
    let construct = refusal(crate::refusal::CONTINUE_CONSTRUCT);
    assert_eq!(switched.refused(&VariantKey::default()), construct);
    let one = |yes: &str, no: &str| {
        compute(
            &[lds("o", ty(BOOL, 1))],
            &[
                label("start"),
                branch("loop"),
                loops("loop", "done", "loop"),
                load("c", ty(BOOL, 1), "o", ""),
                either("c", yes, no),
                label("other"),
                branch("done"),
                label("done"),
                returns(),
            ],
        )
    };
    let apart = |yes: &str, no: &str| {
        compute(
            &[lds("o", ty(BOOL, 1))],
            &[
                label("start"),
                branch("loop"),
                loops("loop", "done", "again"),
                load("c", ty(BOOL, 1), "o", ""),
                branch("again"),
                label("again"),
                either("c", yes, no),
                label("other"),
                branch("done"),
                label("done"),
                returns(),
            ],
        )
    };
    let latch = refusal(crate::refusal::LOOP_LATCH);
    let plain = VariantKey::default();
    for (yes, no) in [
        ("loop", "other"),
        ("other", "loop"),
        ("done", "other"),
        ("other", "done"),
    ] {
        assert_eq!(one(yes, no).refused(&plain), latch, "{yes} else {no}");
    }
    for (yes, no) in [("loop", "other"), ("other", "loop")] {
        assert_eq!(apart(yes, no).refused(&plain), latch, "{yes} else {no}");
    }
    let early = compute(
        &[lds("o", ty(BOOL, 1))],
        &[
            label("start"),
            branch("loop"),
            loops("loop", "done", "again"),
            load("c", ty(BOOL, 1), "o", ""),
            branch("again"),
            selection("again", "last"),
            either("c", "back", "last"),
            label("back"),
            branch("loop"),
            label("last"),
            branch("loop"),
            label("done"),
            returns(),
        ],
    );
    assert_eq!(
        early.refused(&plain),
        refusal(crate::refusal::CONTINUE_CONSTRUCT)
    );
}

/// A branch naming a loop's merge block leaves the loop there, without a block of its own, and a value
/// the loop's header made is still read after the loop, by a phi whose edge comes from another block:
/// n * 10 at the turn that left.
#[test]
fn a_loop_left_by_a_branch_leaves_its_values() {
    let p = compute(
        &[lds("o", ty(U32, 1)), lds("turns", ty(U32, 1))],
        &[
            label("start"),
            branch("loop"),
            loops("loop", "done", "again"),
            op(
                "n",
                code::PHI,
                ty(U32, 1),
                &["start", "0", "again", "next"],
                &[],
            ),
            op("tens", code::I_MUL, ty(U32, 1), &["n", "10"], &[]),
            op("c", code::U_GE, ty(BOOL, 1), &["n", "3"], &[]),
            either("c", "done", "body"),
            label("body"),
            store("turns", "", "n"),
            branch("again"),
            label("again"),
            op("next", code::I_ADD, ty(U32, 1), &["n", "1"], &[]),
            branch("loop"),
            label("done"),
            branch("after"),
            label("after"),
            op("v", code::PHI, ty(U32, 1), &["done", "tens"], &[]),
            store("o", "", "v"),
            returns(),
        ],
    );
    assert_eq!(p.leaves(&[], "o"), u(30));
    assert_eq!(p.leaves(&[], "turns"), u(2));
}

/// A switch takes the case of its selector's value, several values sharing a block, else its default,
/// and joins at its merge block; a case may run on through a block of its own, or return; the default
/// may be the merge block itself. A case that goes on into another case is refused by name, as
/// Direct3D's programs have none.
#[test]
fn a_switch_takes_the_case_of_its_value() {
    let declared = [lds("s", ty(I32, 1)), lds("o", ty(U32, 1))];
    let switches = |default: &str| {
        let mut code = vec![
            selection("start", "done"),
            load("v", ty(I32, 1), "s", ""),
            op(
                "",
                code::SWITCH,
                VOID,
                &[
                    "v", default, "-1i", "one", "2i", "two", "3i", "one", "4i", "gone",
                ],
                &[],
            ),
            label("one"),
            branch("done"),
            label("two"),
            branch("onward"),
            label("onward"),
            branch("done"),
            label("gone"),
            returns(),
        ];
        let from = match default {
            "done" => "start",
            _ => {
                code.extend([label("other"), branch("done")]);
                "other"
            }
        };
        code.extend([
            label("done"),
            op(
                "w",
                code::PHI,
                ty(U32, 1),
                &["one", "10", "onward", "20", from, "99"],
                &[],
            ),
            store("o", "", "w"),
            returns(),
        ]);
        compute(&declared, &code)
    };
    for default in ["other", "done"] {
        let p = switches(default);
        for (s, want) in [(-1, 10), (3, 10), (2, 20), (0, 99), (7, 99), (4, 5)] {
            let got = p.leaves(&[("s", i(s)), ("o", u(5))], "o");
            assert_eq!(got, u(want), "{s}, by default {default}");
        }
    }
    // Falling into another case, and into the default.
    for cases in [
        ["v", "done", "1i", "one", "2i", "two"],
        ["v", "two", "1i", "one", "2i", "done"],
    ] {
        let falls = compute(
            &declared,
            &[
                selection("start", "done"),
                load("v", ty(I32, 1), "s", ""),
                op("", code::SWITCH, VOID, &cases, &[]),
                label("one"),
                branch("two"),
                label("two"),
                branch("done"),
                label("done"),
                returns(),
            ],
        );
        assert_eq!(
            falls.refused(&VariantKey::default()),
            refusal(crate::refusal::SWITCH_FALLTHROUGH),
            "{cases:?}"
        );
    }
}

/// Only nesting is bounded, not the count of constructs: a program of more selections one after
/// another than may be nested runs each.
#[test]
fn selections_one_after_another_are_not_nested() {
    let count = naga::front::spv::NESTING_LIMIT + 4;
    let mut code = Vec::new();
    for k in 0..count {
        let [head, inside, next, sum] = ["s", "in", "s", "n"].map(|what| format!("{what}{k}"));
        let next = match k + 1 == count {
            true => String::from("done"),
            false => format!("{}{}", &next[..1], k + 1),
        };
        code.extend([
            selection(&head, &next),
            load(&format!("c{k}"), ty(BOOL, 1), "yes", ""),
            either(&format!("c{k}"), &inside, &next),
            label(&inside),
            load(&sum, ty(U32, 1), "o", ""),
            op(&format!("m{k}"), code::I_ADD, ty(U32, 1), &[&sum, "1"], &[]),
            store("o", "", &format!("m{k}")),
            branch(&next),
        ]);
    }
    code.extend([label("done"), returns()]);
    let p = compute(&[lds("yes", ty(BOOL, 1)), lds("o", ty(U32, 1))], &code);
    assert_eq!(p.leaves(&[("yes", b(true))], "o"), u(count as u32));
}

/// As many constructs may stand inside one another as naga's SPIR-V reader takes, the program's own block counted;
/// one more is refused by name.
#[test]
fn constructs_nest_as_deep_as_nagas_reader_takes() {
    let nested = |count: usize| {
        let mut code = vec![label("start"), branch("s0")];
        for k in 0..count {
            let inside = match k + 1 == count {
                true => String::from("in"),
                false => format!("s{}", k + 1),
            };
            code.extend([
                selection(&format!("s{k}"), &format!("m{k}")),
                load(&format!("c{k}"), ty(BOOL, 1), "yes", ""),
                either(&format!("c{k}"), &inside, &format!("m{k}")),
            ]);
        }
        code.extend([
            label("in"),
            store("o", "", "7"),
            branch(&format!("m{}", count - 1)),
        ]);
        for k in (1..count).rev() {
            code.extend([label(&format!("m{k}")), branch(&format!("m{}", k - 1))]);
        }
        code.extend([label("m0"), returns()]);
        compute(&[lds("yes", ty(BOOL, 1)), lds("o", ty(U32, 1))], &code)
    };
    let limit = naga::front::spv::NESTING_LIMIT;
    let deepest = nested(limit - 1);
    assert_eq!(deepest.refused(&VariantKey::default()), None);
    assert_eq!(
        nested(limit).refused(&VariantKey::default()),
        refusal(crate::refusal::NESTING_BEYOND_LIMIT)
    );
}

/// An undefined value is zero, a return may name a null value in a function giving nothing, and a scalar
/// or vector holding infinities or NaNs, some or all of its components, keeps their bits.
#[test]
fn undefined_values_are_zero_and_constants_keep_infinities_and_nans() {
    let bits = [1.0f32.to_bits(), 0xff80_0000, 0x7fc0_1234];
    let (infinite, nan) = (0x7f80_0000, 0x7fc0_4321);
    let p = compute(
        &[
            op("none", code::UNDEF, ty(U32, 1), &[], &[]),
            op(
                "special",
                code::CONSTANT,
                ty(F32, 3),
                &[],
                &bits.map(u64::from),
            ),
            op("both", code::CONSTANT, ty(F32, 2), &[], &[infinite, nan]),
            op("one", code::CONSTANT, ty(F32, 1), &[], &[infinite]),
            lds("o", ty(U32, 1)),
            lds("w", ty(F32, 3)),
            lds("w2", ty(F32, 2)),
            lds("w1", ty(F32, 1)),
        ],
        &[
            store("o", "", "none"),
            store("w", "", "special"),
            store("w2", "", "both"),
            store("w1", "", "one"),
            op("", code::RETURN, VOID, &[""], &[]),
        ],
    );
    assert_eq!(p.leaves(&[("o", u(9))], "o"), u(0));
    assert_eq!(p.leaves(&[], "w").words(), bits);
    let held = |name| p.leaves(&[], name).words();
    assert_eq!(
        held("w2").iter().map(|&w| w.into()).collect::<Vec<u64>>(),
        [infinite, nan]
    );
    assert_eq!(held("w1"), [f32::INFINITY.to_bits()]);
}

/// A scalar constant is written where it is used; a vector is one constant of the module, however often it
/// is used.
#[test]
fn only_vectors_are_the_modules_constants() {
    let p = compute(
        &[lds("o", ty(U32, 1)), lds("v", ty(F32, 2))],
        &[
            store("o", "", "7"),
            store("v", "", "1.5f,2.5f"),
            store("v", "", "1.5f,2.5f"),
            store("v", "0", "3.5f"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    assert_eq!(m.constants.len(), 1);
    assert_eq!(p.leaves(&[], "v"), floats(&[3.5, 2.5]));
}

/// Each function of the module has a name: the entry point `main`, the program's own function
/// `shader`, one it calls `f` and its number, a callee before its caller.
#[test]
fn functions_are_named_and_callees_come_first() {
    let end = || op("", code::FUNCTION_END, VOID, &[], &[]);
    let call = |to: &str| op("", code::FUNCTION_CALL, VOID, &[to], &[]);
    let function = |name: &str| op(name, code::FUNCTION, VOID, &[], &[]);
    let p = compute(
        &[lds("o", ty(U32, 1))],
        &[
            function("inner"),
            label("a"),
            load("n", ty(U32, 1), "o", ""),
            op("m", code::I_ADD, ty(U32, 1), &["n", "1"], &[]),
            store("o", "", "m"),
            returns(),
            end(),
            function("outer"),
            label("b"),
            call("inner"),
            call("inner"),
            returns(),
            end(),
            function("main"),
            label("c"),
            call("outer"),
            call("inner"),
            returns(),
            end(),
        ],
    );
    assert_eq!(p.leaves(&[], "o"), u(3));
    let (m, _) = p.lowered(&VariantKey::default());
    let names: Vec<_> = m.functions.iter().map(|(_, f)| f.name.clone()).collect();
    let named = |name: &str| Some(format!("f{}", p.id(name)));
    assert_eq!(
        names,
        [named("inner"), named("outer"), Some("shader".into())]
    );
    let entry = &m.entry_points[0];
    assert_eq!(
        (&entry.name[..], entry.function.name.as_deref()),
        ("main", Some("main"))
    );
}

/// Every statement that emits expressions emits at least one.
#[test]
fn no_statement_emits_nothing() {
    let p = compute(
        &[lds("o", ty(U32, 1))],
        &[
            load("n", ty(U32, 1), "o", ""),
            store("o", "", "1"),
            store("o", "", "2"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    let functions = m.functions.iter().map(|(_, f)| f);
    for f in functions.chain([&m.entry_points[0].function]) {
        for s in super::every_statement(f) {
            if let Statement::Emit(range) = s {
                assert!(range.clone().next().is_some(), "{:?}", f.body);
            }
        }
    }
}

/// Integer and conversion instructions by the IR's rules, each operand a constant: a signed right
/// shift copies the sign and an unsigned one zeros whatever the types, a negation wraps, a carry or
/// borrow is the second component beside the low word, and a cast keeps the bits.
#[test]
fn integer_instructions_give_the_irs_values() {
    let bits = |v: i32| v.cast_unsigned();
    let cases: [(u16, Ty, &[&str], &[u32]); 14] = [
        (code::S_SHR, ty(U32, 1), &["4294967288", "2"], &[bits(-2)]),
        (code::S_SHR, ty(I32, 1), &["-8i", "2"], &[bits(-2)]),
        (code::U_SHR, ty(I32, 1), &["-8i", "28"], &[15]),
        (code::U_SHR, ty(U32, 1), &["4294967288", "28"], &[15]),
        (code::I_NEG, ty(U32, 1), &["5"], &[bits(-5)]),
        (code::I_NEG, ty(I32, 1), &["-5i"], &[5]),
        (code::F_NEG, ty(F32, 1), &["2.5f"], &[(-2.5f32).to_bits()]),
        (code::I_ADD_CARRY, ty(U32, 2), &["4294967295", "2"], &[1, 1]),
        (code::I_ADD_CARRY, ty(U32, 2), &["7", "2"], &[9, 0]),
        (code::I_SUB_BORROW, ty(U32, 2), &["1", "2"], &[u32::MAX, 1]),
        (code::I_SUB_BORROW, ty(U32, 2), &["7", "2"], &[5, 0]),
        (code::CAST, ty(U32, 1), &["1.5f"], &[1.5f32.to_bits()]),
        (code::CAST, ty(I32, 1), &["4294967295"], &[u32::MAX]),
        (code::CONVERT_ITO_I, ty(U32, 1), &["-3i"], &[bits(-3)]),
    ];
    for (c, t, operands, want) in cases {
        let p = compute(
            &[lds("o", t.clone())],
            &[op("x", c, t, operands, &[]), store("o", "", "x"), returns()],
        );
        assert_eq!(p.leaves(&[], "o").words(), want, "{c} of {operands:?}");
    }
}

/// A constant table is read at an index known at run time, one holding an infinity by its bits; a
/// table of arrays is refused by name.
#[test]
fn a_constant_table_is_read_by_its_index() {
    let table = |dims: &[u32], lits: &[f32]| {
        let lits: Vec<u64> = lits.iter().map(|v| v.to_bits().into()).collect();
        compute(
            &[
                op("t", code::CONSTANT, array(F32, 1, dims), &[], &lits),
                lds("at", ty(U32, 1)),
                lds("o", ty(F32, 1)),
            ],
            &[
                load("k", ty(U32, 1), "at", ""),
                op("x", code::CONSTANT_LOAD, ty(F32, 1), &["t", "k"], &[]),
                store("o", "", "x"),
                returns(),
            ],
        )
    };
    for lits in [[1.0, 2.0, 4.0, 8.0], [1.0, f32::INFINITY, 4.0, 8.0]] {
        let p = table(&[4], &lits);
        for (k, want) in (0..).zip(lits) {
            assert_eq!(p.leaves(&[("at", u(k))], "o"), f(want), "{k}");
        }
    }
    assert_eq!(
        table(&[2, 2], &[1.0, 2.0, 4.0, 8.0]).refused(&VariantKey::default()),
        refusal(crate::refusal::NESTED_ARRAY_CONSTANT)
    );
}

fn atomic(name: &str, ty: Ty, on: &str, operand: &str, what: u64) -> Row {
    op(name, code::LDS_ATOMIC, ty, &[on, "", operand], &[what])
}

/// An increment and a decrement change group-shared memory by one, of signed and of unsigned words,
/// and give the value before.
#[test]
fn increments_change_signed_and_unsigned_words_by_one() {
    for (kind, of) in [(U32, u as fn(u32) -> Value), (I32, |v| i(v.cast_signed()))] {
        for (what, want) in [(atomic_op::INC, 8), (atomic_op::DEC, 6)] {
            let p = compute(
                &[lds("n", ty(kind, 1)), lds("o", ty(kind, 1))],
                &[
                    atomic("x", ty(kind, 1), "n", "", what),
                    store("o", "", "x"),
                    returns(),
                ],
            );
            assert_eq!(p.leaves(&[("n", of(7))], "n"), of(want), "{kind} {what}");
            assert_eq!(p.leaves(&[("n", of(7))], "o"), of(7), "{kind} {what}");
        }
    }
}

/// Memory of 32-bit integers takes atomic operations, declared signed where only signed minimums or
/// maximums are done on it, unsigned where an unsigned one is, and as it is where neither is; a float
/// or a boolean, or two integers, are refused by name.
#[test]
fn atomic_memory_is_one_integer_of_the_signedness_its_operations_take() {
    let declared = |ty: Ty, operations: &[(&str, u64)]| {
        let mut code: Vec<Row> = operations
            .iter()
            .map(|&(operand, what)| atomic("", VOID, "n", operand, what))
            .collect();
        code.push(returns());
        compute(&[lds("n", ty)], &code)
    };
    let (signed, unsigned) = (("1i", atomic_op::S_MIN), ("1", atomic_op::U_MAX));
    let plain = ("1", atomic_op::ADD);
    for (kind, own) in [(U32, Scalar::U32), (I32, Scalar::I32)] {
        for (operations, want) in [
            (&[plain][..], own),
            (&[signed], Scalar::I32),
            (&[plain, signed], Scalar::I32),
            (&[unsigned], Scalar::U32),
            (&[signed, unsigned], Scalar::U32),
        ] {
            let p = declared(ty(kind, 1), operations);
            let (m, _) = p.lowered(&VariantKey::default());
            let name = p.variable("n");
            let (_, var) = m
                .global_variables
                .iter()
                .find(|(_, g)| g.name.as_ref() == Some(&name))
                .expect("the memory");
            assert_eq!(
                m.types[var.ty].inner,
                TypeInner::Atomic(want),
                "{kind} {operations:?}"
            );
        }
    }
    for refused in [ty(F32, 1), ty(BOOL, 1), ty(U32, 2), ty(I32, 3)] {
        assert_eq!(
            declared(refused.clone(), &[plain]).refused(&VariantKey::default()),
            refusal(crate::refusal::ATOMIC_TYPE),
            "{refused:?}"
        );
    }
}

/// A local array left without a type is no memory where nothing reads it, and malformed where
/// something does; an opcode that declares nothing dxbc-spirv has is malformed among the
/// declarations.
#[test]
fn a_local_array_without_a_type_may_only_go_unread() {
    let scratch = |ty: Ty| op("s", code::DCL_SCRATCH, ty, &["main"], &[]);
    let reads = [
        op("x", code::SCRATCH_LOAD, ty(U32, 1), &["s", "0"], &[]),
        returns(),
    ];
    let plain = VariantKey::default();
    let (m, _) = compute(&[scratch(VOID)], &[returns()]).lowered(&plain);
    assert!(m.global_variables.is_empty());
    let (m, _) = compute(&[scratch(array(U32, 1, &[4]))], &[returns()]).lowered(&plain);
    assert_eq!(m.global_variables.len(), 1);
    assert_eq!(
        compute(&[scratch(VOID)], &reads).refused(&plain),
        broken("a declaration without a type")
    );
    assert_eq!(
        compute(&[scratch(array(U32, 1, &[4]))], &reads).refused(&plain),
        None
    );
    let last = op("", code::LAST_DECLARATIVE, VOID, &[], &[]);
    assert_eq!(
        compute(&[last], &[returns()]).refused(&plain),
        broken(&format!("declaration {}", code::LAST_DECLARATIVE))
    );
}

fn resource(name: &str, code: u16, ty: Ty, lits: &[u64]) -> Row {
    op(name, code, ty, &["main"], lits)
}

/// Descriptor `name` of declaration `dcl`, the first of its array.
fn descriptor(name: &str, dcl: &str) -> Row {
    op(name, code::DESCRIPTOR_LOAD, VOID, &[dcl, "0"], &[])
}

/// A resource is named as HLSL writes its register, with its space where that is not the first, and
/// is bound in its kind's slots alone: the last register of each kind is taken, the next refused by
/// name, a storage texture's too.
#[test]
fn a_resource_is_bound_within_its_kinds_registers_and_named_by_its_own() {
    let buffer = array(U32, 1, &[0]);
    let block = array(F32, 4, &[4]);
    let sampler = |space, register| resource("r", code::DCL_SAMPLER, VOID, &[space, register, 1]);
    let constants =
        |space, register| resource("r", code::DCL_CBV, block.clone(), &[space, register, 1]);
    let texture = |space, register| {
        resource(
            "r",
            code::DCL_SRV,
            ty(F32, 1),
            &[space, register, 1, kind::IMAGE_2D],
        )
    };
    let words = |space, register| {
        resource(
            "r",
            code::DCL_UAV,
            buffer.clone(),
            &[space, register, 1, kind::BUFFER_RAW, 0],
        )
    };
    let stored = |space, register| {
        resource(
            "r",
            code::DCL_UAV,
            ty(F32, 1),
            &[space, register, 1, kind::IMAGE_2D, ir::uav::WRITE_ONLY],
        )
    };
    let formats = VariantKey {
        storage_formats: (0..=64).map(|r| (r, Format::Rgba8Unorm)).collect(),
        ..Default::default()
    };
    let kinds: [(&dyn Fn(u64, u64) -> Row, SlotKind, &str); 5] = [
        (&sampler, SlotKind::Sampler, "s"),
        (&constants, SlotKind::Uniform, "cb"),
        (&texture, SlotKind::Texture, "t"),
        (&words, SlotKind::Storage, "u"),
        (&stored, SlotKind::Storage, "u"),
    ];
    for (declared, kind, prefix) in kinds {
        let slots = SLOT_KINDS[kind as usize];
        for register in [0, 3, slots.slots - 1] {
            let p = compute(&[declared(0, register.into())], &[returns()]);
            let (m, reflection) = p.lowered(&formats);
            let (_, var) = m.global_variables.iter().next().expect("the resource");
            assert_eq!(var.name, Some(format!("{prefix}{register}")));
            let bound = var.binding.expect("its binding").binding;
            assert_eq!(bound, slots.first_binding + register, "{prefix}{register}");
            assert_eq!(reflection.bindings.len(), 1);
        }
        let past = compute(&[declared(0, slots.slots.into())], &[returns()]);
        assert_eq!(
            past.refused(&formats),
            refusal(crate::refusal::BINDINGS_BEYOND_LIMIT),
            "{prefix}{}",
            slots.slots
        );
    }
    let mut p = compute(&[texture(2, 3)], &[returns()]);
    p.ir.spaces = true;
    let (m, _) = p.lowered(&VariantKey::default());
    let (_, var) = m.global_variables.iter().next().expect("the texture");
    assert_eq!(var.name.as_deref(), Some("t3_space2"));
}

fn pixel(declared: &[Row], code: &[Row]) -> Program {
    program(ir::stage::PIXEL, declared, code)
}

/// The arguments of `m`'s entry point, each what `of` gives its binding.
fn arguments(m: &Module, of: impl Fn(&naga::Binding) -> Value) -> Vec<Value> {
    m.entry_points[0]
        .function
        .arguments
        .iter()
        .map(|a| of(a.binding.as_ref().expect("a binding")))
        .collect()
}

fn output(name: &str, ty: Ty, location: u64) -> Row {
    op(name, code::DCL_OUTPUT, ty, &["main"], &[location, 0])
}

fn input(name: &str, ty: Ty, location: u64, modes: u64) -> Row {
    op(name, code::DCL_INPUT, ty, &["main"], &[location, 0, modes])
}

fn built_in(name: &str, ty: Ty, which: u64, modes: u64) -> Row {
    op(
        name,
        code::DCL_INPUT_BUILT_IN,
        ty,
        &["main"],
        &[which, modes],
    )
}

fn read(name: &str, ty: Ty, from: &str) -> Row {
    op(name, code::INPUT_LOAD, ty, &[from, ""], &[])
}

fn write(to: &str, value: &str) -> Row {
    op("", code::OUTPUT_STORE, VOID, &[to, "", value], &[])
}

/// The IR's name `name` with `index` of the stage value `of`: the index, then the text eight bytes a literal, low byte
/// first.
fn named(of: &str, name: &str, index: u64) -> Row {
    let mut bytes = name.as_bytes().to_vec();
    bytes.resize(name.len().next_multiple_of(8), 0);
    let text = bytes
        .as_chunks::<8>()
        .0
        .iter()
        .map(|b| u64::from_le_bytes(*b));
    let lits: Vec<u64> = core::iter::once(index).chain(text).collect();
    op("", code::SEMANTIC, VOID, &[of], &lits)
}

/// A system value is reflected with the name, the index and the interpolation the program gives it.
#[test]
fn a_system_value_is_reflected_as_the_program_names_it() {
    let p = pixel(
        &[
            input("v", ty(F32, 4), 2, 0),
            built_in("p", ty(F32, 4), builtin::POSITION, interp::NO_PERSPECTIVE),
            output("o", ty(F32, 4), 0),
            op(
                "d",
                code::DCL_OUTPUT_BUILT_IN,
                ty(F32, 1),
                &["main"],
                &[builtin::DEPTH],
            ),
            named("v", "TEXCOORD", 1),
            named("p", "SV_Position", 2),
            named("o", "SV_Target", 0),
            named("d", "SV_Depth", 3),
        ],
        &[
            read("x", ty(F32, 4), "v"),
            read("y", ty(F32, 4), "p"),
            write("o", "x"),
            write("d", "0.5f"),
            returns(),
        ],
    );
    let (_, reflection) = p.lowered(&VariantKey::default());
    let of = |values: &[StageValue]| -> Vec<(String, u32, Interpolation)> {
        let each = values.iter();
        each.map(|v| (v.semantic.clone(), v.semantic_index, v.interpolation))
            .collect()
    };
    let (straight, plain) = (Interpolation::Linear, Interpolation::Perspective);
    assert_eq!(
        of(&reflection.inputs),
        [
            ("TEXCOORD".into(), 1, plain),
            ("SV_Position".into(), 2, straight)
        ]
    );
    assert_eq!(
        of(&reflection.outputs),
        [
            ("SV_Depth".into(), 3, plain),
            ("SV_Target".into(), 0, plain)
        ]
    );
    // A vertex program's distances.
    let built = |name: &str, size: u8, which: u64| {
        let ty = ty(F32, size);
        op(name, code::DCL_OUTPUT_BUILT_IN, ty, &["main"], &[which])
    };
    let p = program(
        ir::stage::VERTEX,
        &[
            built("p", 4, builtin::POSITION),
            built("c", 1, builtin::CLIP_DISTANCE),
            named("c", "SV_ClipDistance", 4),
        ],
        &[
            write("p", "0.0f,0.0f,0.0f,1.0f"),
            write("c", "0.5f"),
            returns(),
        ],
    );
    let (_, reflection) = p.lowered(&VariantKey::default());
    let distance = ("SV_ClipDistance".into(), 4, plain);
    assert!(
        of(&reflection.outputs).contains(&distance),
        "{:?}",
        reflection.outputs
    );
}

/// Whether the triangle faces front is true or false to a program declaring a boolean, and all ones
/// or zero (Direct3D's `SV_IsFrontFace`) to one declaring an integer.
#[test]
fn facing_front_is_all_ones_to_an_integer() {
    for (kind, front, back) in [
        (BOOL, b(true), b(false)),
        (U32, u(u32::MAX), u(0)),
        (I32, i(-1), i(0)),
    ] {
        let p = pixel(
            &[
                built_in("front", ty(kind, 1), builtin::IS_FRONT_FACE, 0),
                output("o", ty(F32, 4), 0),
            ],
            &[write("o", "0.0f,0.0f,0.0f,0.0f"), returns()],
        );
        let (m, _) = p.lowered(&VariantKey::default());
        for (facing, want) in [(true, front), (false, back)] {
            let mut machine = Machine::new(&m);
            machine.enter(arguments(&m, |_| b(facing)));
            assert_eq!(*machine.global(&p.variable("front")), want, "{kind}");
        }
    }
}

/// An integer stage value is never interpolated, whatever its declaration says, and a float is where
/// its declaration does not say flat (WGSL takes integers only flat).
#[test]
fn integers_and_flat_floats_are_not_interpolated() {
    let perspective = (
        Some(naga::Interpolation::Perspective),
        Some(naga::Sampling::Center),
    );
    let flat = (Some(naga::Interpolation::Flat), None);
    for (kind, modes, want) in [
        (F32, 0, perspective),
        (F32, interp::FLAT, flat),
        (U32, 0, flat),
        (U32, interp::FLAT, flat),
        (I32, 0, flat),
    ] {
        let p = pixel(
            &[
                input("v", ty(kind, 4), 2, modes),
                output("o", ty(kind, 4), 0),
            ],
            &[read("x", ty(kind, 4), "v"), write("o", "x"), returns()],
        );
        let (m, _) = p.lowered(&VariantKey::default());
        assert_eq!(super::taken_at(&m, 2), want, "{kind} {modes}");
    }
}

/// Clip and cull distances, one array or several, are up to eight floats together
/// (`D3D11_CLIP_OR_CULL_DISTANCE_COUNT`): eight are taken in and given out in the declarations'
/// order, nine refused by name, and so is a declaration of another type or of rows.
#[test]
fn up_to_eight_float_distances_are_taken() {
    let reads = VariantKey {
        flags: VariantFlags::CLIP_DISTANCE | VariantFlags::CULL_DISTANCE_LINKED,
        linked: wcontainers_gpu::reflect::LinkedValues {
            clip_distances: 8,
            ..Default::default()
        },
        ..Default::default()
    };
    let types =
        |counts: &[&[u32]]| -> Vec<Ty> { counts.iter().map(|dims| array(F32, 1, dims)).collect() };
    let refused = refusal(CLIP_DISTANCE_TYPE);
    for which in [builtin::CLIP_DISTANCE, builtin::CULL_DISTANCE] {
        for (declared, count) in [
            (types(&[&[8]]), Some(8)),
            (types(&[&[4], &[], &[3]]), Some(8)),
            (types(&[&[7]]), Some(7)),
            (types(&[&[1]]), Some(1)),
            (types(&[&[9]]), None),
            (types(&[&[8], &[]]), None),
            (types(&[&[2, 2]]), None),
            (vec![array(F32, 2, &[2])], None),
            (vec![array(U32, 1, &[2])], None),
            (vec![ty(U32, 1)], None),
        ] {
            let of = |code: u16| -> Vec<Row> {
                let rows = declared.iter().enumerate();
                rows.map(|(k, ty)| op(&format!("d{k}"), code, ty.clone(), &["main"], &[which]))
                    .collect()
            };
            let mut inputs = of(code::DCL_INPUT_BUILT_IN);
            inputs.push(output("o", ty(F32, 4), 0));
            let taken = pixel(&inputs, &[write("o", "0.0f,0.0f,0.0f,0.0f"), returns()]);
            let mut outputs = of(code::DCL_OUTPUT_BUILT_IN);
            outputs.push(op(
                "p",
                code::DCL_OUTPUT_BUILT_IN,
                ty(F32, 4),
                &["main"],
                &[builtin::POSITION],
            ));
            let given = program(ir::stage::VERTEX, &outputs, &[returns()]);
            let Some(count) = count else {
                assert_eq!(taken.refused(&reads), refused, "{which} {declared:?} in");
                assert_eq!(given.refused(&reads), refused, "{which} {declared:?} out");
                continue;
            };
            let distances: Vec<f32> = (0..count).map(|k| k as f32 + 0.5).collect();
            // The common form has no distances in a pixel program: the variant's rewrites, after the
            // lowering, read them from the linked values.
            let (m, _) = taken.made(&reads);
            // Every declaration's distances are one argument.
            assert_eq!(m.entry_points[0].function.arguments.len(), 1);
            let mut machine = Machine::new(&m);
            machine.enter(arguments(&m, |_| parts(f, &distances)));
            let mut held = Vec::new();
            for k in 0..declared.len() {
                held.extend(machine.global(&taken.variable(&format!("d{k}"))).floats());
            }
            assert_eq!(held, distances, "{which} {declared:?} in");
            let (m, _) = given.lowered(&reads);
            let mut machine = Machine::new(&m);
            let mut rest = &distances[..];
            for (k, ty) in declared.iter().enumerate() {
                let (own, others) = rest.split_at(ty.dims.first().map_or(1, |&n| n as usize));
                rest = others;
                let value = match ty.dims.is_empty() {
                    true => f(own[0]),
                    false => parts(f, own),
                };
                machine.set(&given.variable(&format!("d{k}")), value);
            }
            let End::Returned(Some(out)) = machine.enter(Vec::new()) else {
                panic!("a vertex program gives its outputs")
            };
            // The distances' array, then the position.
            assert_eq!(
                out.list()[0].floats(),
                distances,
                "{which} {declared:?} out"
            );
        }
    }
}

/// The pixel's coordinate where the program below runs at sample 1 of Direct3D's four, which is at
/// (6, -2) sixteenths from the centre, and the coordinates of the pixels right of it and below.
const PIXEL: [f32; 2] = [10.5, 20.5];
const TAKEN: [f32; 2] = [PIXEL[0] + 6.0 / 16.0, PIXEL[1] - 2.0 / 16.0];

/// A value that changes evenly over the screen, at (x, y): exact in f32 for the places here.
fn plane([x, y]: [f32; 2], k: f32) -> f32 {
    k + x * 0.125 + y * 0.25 * k
}

/// [`plane`] where the program runs, right of it and below it.
fn sloped(at: [f32; 2], k: f32) -> Value {
    let [x, y] = at;
    slope([[x, y], [x + 1.0, y], [x, y + 1.0]].map(|at| plane(at, k)))
}

/// The position at `at`, its z and w planes.
fn position(at: [f32; 2]) -> Value {
    let [x, y] = at;
    Value::Parts(vec![
        slope([x, x + 1.0, x]),
        slope([y, y, y + 1.0]),
        sloped(at, 1.0),
        sloped(at, 2.0),
    ])
}

/// A program run per sample sees its position, declared without `sample`, at the pixel's centre
/// (Direct3D's rule for `SV_Position`), as many components of it as it declares; one that declares it
/// at the sample sees it there.
#[test]
fn the_position_of_a_program_run_per_sample_is_the_centres() {
    let four = VariantKey {
        samples: 4,
        ..Default::default()
    };
    // It is run so where it names its sample, or takes another input there.
    let named = || built_in("s", ty(U32, 1), builtin::SAMPLE_ID, 0);
    let taken = || input("s", ty(F32, 1), 5, interp::SAMPLE);
    for (modes, at, per_sample) in [
        (0, PIXEL, named()),
        (interp::SAMPLE, TAKEN, named()),
        (0, PIXEL, taken()),
    ] {
        let want = [at[0], at[1], plane(at, 1.0), plane(at, 2.0)];
        for size in 1..=4u8 {
            let p = pixel(
                &[
                    built_in("p", ty(F32, size), builtin::POSITION, modes),
                    per_sample.clone(),
                    output("o", ty(F32, size), 0),
                ],
                &[read("x", ty(F32, size), "p"), write("o", "x"), returns()],
            );
            let (m, _) = p.lowered(&four);
            let mut machine = Machine::new(&m);
            machine.enter(arguments(&m, |binding| match binding {
                naga::Binding::BuiltIn(naga::BuiltIn::Position { .. }) => position(TAKEN),
                naga::Binding::BuiltIn(naga::BuiltIn::SampleIndex) => u(1),
                naga::Binding::BuiltIn(naga::BuiltIn::SampleMask) => u(0b1111),
                naga::Binding::Location { .. } => Value::Parts(vec![f(9.0); 4]),
                other => panic!("{other:?}"),
            }));
            let got = machine.global(&p.variable("o")).words();
            let want = want[..size as usize].iter().map(|v| v.to_bits());
            assert!(
                got.iter().copied().eq(want),
                "{size} components, modes {modes}"
            );
        }
    }
}

/// An input a program run per sample evaluates at the sample being run is interpolated there, so the
/// evaluation is its own value; read in any other way too (plainly, at the centroid or an offset from
/// the centre) it keeps the centre, where those reads take it, and an integer stays flat.
#[test]
fn an_input_read_in_another_way_too_stays_at_the_centre() {
    use naga::{Interpolation as I, Sampling as S};
    let four = VariantKey {
        samples: 4,
        ..Default::default()
    };
    let moved = (Some(I::Perspective), Some(S::Sample));
    let centred = (Some(I::Perspective), Some(S::Center));
    let one = || ty(F32, 1);
    let cases = [
        ("alone", None, 0, moved),
        (
            "again at a sample",
            Some(op(
                "y",
                code::INTERPOLATE_AT_SAMPLE,
                one(),
                &["v", "1", "2"],
                &[],
            )),
            0,
            moved,
        ),
        (
            "plainly",
            Some(op("y", code::INPUT_LOAD, one(), &["v", "1"], &[])),
            0,
            centred,
        ),
        (
            "at the centroid",
            Some(op(
                "y",
                code::INTERPOLATE_AT_CENTROID,
                one(),
                &["v", "1"],
                &[],
            )),
            0,
            centred,
        ),
        (
            "at an offset",
            Some(op(
                "y",
                code::INTERPOLATE_AT_OFFSET,
                one(),
                &["v", "1", "0.25f,0.25f"],
                &[],
            )),
            0,
            centred,
        ),
        ("flat", None, interp::FLAT, (Some(I::Flat), None)),
    ];
    for (name, other, modes, want) in cases {
        let mut code = vec![
            read("n", ty(U32, 1), "s"),
            op(
                "x",
                code::INTERPOLATE_AT_SAMPLE,
                one(),
                &["v", "1", "n"],
                &[],
            ),
        ];
        let sum = match other {
            Some(other) => {
                code.push(other);
                code.push(op("z", code::F_ADD, one(), &["x", "y"], &[]));
                "z"
            }
            None => "x",
        };
        code.extend([write("o", sum), returns()]);
        let p = pixel(
            &[
                input("v", ty(F32, 2), 3, modes),
                built_in("s", ty(U32, 1), builtin::SAMPLE_ID, 0),
                output("o", one(), 0),
            ],
            &code,
        );
        let (m, _) = p.lowered(&four);
        assert_eq!(super::taken_at(&m, 3), want, "{name}");
    }
}

/// With one sample every place is the pixel's centre: an input evaluated at that sample, or at the centroid, is its value
/// there, linear or in perspective. A flat input is its own value wherever it is evaluated, at each of four samples too.
#[test]
fn an_input_of_one_sample_is_evaluated_at_the_centre() {
    let one = || ty(F32, 1);
    let at_sample = op(
        "x",
        code::INTERPOLATE_AT_SAMPLE,
        one(),
        &["v", "", "0"],
        &[],
    );
    let at_centroid = op("x", code::INTERPOLATE_AT_CENTROID, one(), &["v", ""], &[]);
    let of_four = op(
        "x",
        code::INTERPOLATE_AT_SAMPLE,
        one(),
        &["v", "", "3"],
        &[],
    );
    let cases = [
        (1, at_sample.clone(), 0),
        (1, at_centroid.clone(), 0),
        (1, at_sample, interp::NO_PERSPECTIVE),
        (1, at_centroid, interp::NO_PERSPECTIVE),
        (4, of_four, interp::FLAT),
    ];
    // An integer, which is flat, too.
    let word = || ty(U32, 1);
    let p = pixel(
        &[input("v", word(), 3, interp::FLAT), output("o", word(), 0)],
        &[
            op("x", code::INTERPOLATE_AT_CENTROID, word(), &["v", ""], &[]),
            write("o", "x"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey {
        samples: 4,
        ..Default::default()
    });
    let mut machine = Machine::new(&m);
    machine.enter(arguments(&m, |binding| match binding {
        naga::Binding::BuiltIn(naga::BuiltIn::Position { .. }) => position(PIXEL),
        naga::Binding::BuiltIn(naga::BuiltIn::SampleMask) => u(0b1111),
        naga::Binding::Location { .. } => parts(u, &[7; 4]),
        other => panic!("{other:?}"),
    }));
    assert_eq!(*machine.global(&p.variable("o")), u(7));
    for (n, (samples, evaluation, modes)) in cases.into_iter().enumerate() {
        let p = pixel(
            &[input("v", one(), 3, modes), output("o", one(), 0)],
            &[evaluation, write("o", "x"), returns()],
        );
        let key = VariantKey {
            samples,
            ..Default::default()
        };
        let (m, _) = p.lowered(&key);
        let flat = modes == interp::FLAT;
        let value = if flat { f(7.0) } else { sloped(PIXEL, 3.0) };
        let mut machine = Machine::new(&m);
        machine.enter(arguments(&m, |binding| match binding {
            naga::Binding::BuiltIn(naga::BuiltIn::Position { .. }) => position(PIXEL),
            naga::Binding::BuiltIn(naga::BuiltIn::SampleMask) => u(1),
            naga::Binding::Location { .. } => Value::Parts(vec![value.clone(); 4]),
            other => panic!("{other:?}"),
        }));
        assert_eq!(*machine.global(&p.variable("o")), value, "case {n}");
    }
}

/// A derivative along x is the difference to the pixel on the right and along y to the one below, taken
/// as coarse, fine or as the device likes where the program asks.
#[test]
fn derivatives_follow_their_axis_and_precision() {
    use naga::DerivativeControl as C;
    for (mode, control) in [
        (derivative::DEFAULT, C::None),
        (derivative::COARSE, C::Coarse),
        (derivative::FINE, C::Fine),
    ] {
        for (c, want) in [(code::DERIV_X, 3.0), (code::DERIV_Y, -2.0)] {
            let p = pixel(
                &[input("v", ty(F32, 1), 0, 0), output("o", ty(F32, 1), 0)],
                &[
                    read("x", ty(F32, 1), "v"),
                    op("d", c, ty(F32, 1), &["x"], &[mode]),
                    write("o", "d"),
                    returns(),
                ],
            );
            let (m, _) = p.lowered(&VariantKey::default());
            let mut machine = Machine::new(&m);
            let v = slope([1.0, 4.0, -1.0]);
            machine.enter(arguments(&m, |_| Value::Parts(vec![v.clone(); 4])));
            assert_eq!(*machine.global(&p.variable("o")), f(want), "{c} {mode}");
            let controls: Vec<C> = m
                .functions
                .iter()
                .flat_map(|(_, f)| f.expressions.iter())
                .filter_map(|(_, e)| match *e {
                    Expression::Derivative { ctrl, .. } => Some(ctrl),
                    _ => None,
                })
                .collect();
            assert_eq!(controls, [control], "{c} {mode}");
        }
    }
}

/// Rasteriser ordered views and a level of detail asked outside a pixel program are refused by name.
#[test]
fn instructions_without_a_common_form_are_refused_by_name() {
    let plain = VariantKey::default();
    for c in [code::ROV_SCOPED_LOCK_BEGIN, code::ROV_SCOPED_LOCK_END] {
        let p = pixel(&[], &[op("", c, VOID, &[], &[2, 0]), returns()]);
        assert_eq!(
            p.refused(&plain),
            refusal(crate::refusal::RASTERIZER_ORDERED_VIEW)
        );
    }
    let p = compute(
        &sampled(kind::IMAGE_2D),
        &[
            descriptor("t", "texture"),
            descriptor("s", "sampler"),
            op(
                "x",
                code::IMAGE_COMPUTE_LOD,
                ty(F32, 2),
                &["t", "s", "0.5f,0.5f"],
                &[],
            ),
            returns(),
        ],
    );
    assert_eq!(
        p.refused(&plain),
        refusal(crate::refusal::CALCULATE_LEVEL_OF_DETAIL)
    );
}

/// A float texture of kind `k` at t0 and a sampler at s0.
fn sampled(k: u64) -> [Row; 2] {
    [
        resource("texture", code::DCL_SRV, ty(F32, 1), &[0, 0, 1, k]),
        resource("sampler", code::DCL_SAMPLER, VOID, &[0, 0, 1]),
    ]
}

/// The texture operations a pixel program of `declared` and `code` does, its descriptors `t` and `s`
/// loaded first, each answered by `answer`, and what it leaves in the output `o` of `size` floats; its
/// input `v` at location 0 has `coordinate`'s lanes.
fn drawn(
    declared: &[Row],
    code: &[Row],
    size: u8,
    coordinate: &Value,
    answer: impl Fn(&Texture) -> Value,
) -> (Vec<Texture>, Value) {
    let mut rows = declared.to_vec();
    rows.extend([input("v", ty(F32, 2), 0, 0), output("o", ty(F32, size), 0)]);
    let mut body = vec![descriptor("t", "texture"), read("uv", ty(F32, 2), "v")];
    if declared.iter().any(|r| r.name == "sampler") {
        body.push(descriptor("s", "sampler"));
    }
    body.extend_from_slice(code);
    body.push(returns());
    let p = pixel(&rows, &body);
    let (m, _) = p.lowered(&VariantKey::default());
    let mut machine = Machine::new(&m).textured(answer);
    let zero = f(0.0);
    let v = coordinate.list();
    let v = Value::Parts(vec![v[0].clone(), v[1].clone(), zero.clone(), zero]);
    machine.enter(arguments(&m, |_| v.clone()));
    let o = machine.global(&p.variable("o")).clone();
    (machine.textures, o)
}

/// A sample's operands after its descriptors, layer and coordinate, by the IR's order: offset, level,
/// bias, clamp, the two gradients and the compared depth.
fn sample(
    offset: &str,
    lod: &str,
    bias: &str,
    clamp: &str,
    dx: &str,
    dy: &str,
    depth: &str,
) -> Row {
    let size = if depth.is_empty() { 4 } else { 1 };
    op(
        "x",
        code::IMAGE_SAMPLE,
        ty(F32, size),
        &["t", "s", "", "uv", offset, lod, bias, clamp, dx, dy, depth],
        &[],
    )
}

fn gathered(offset: &str, component: u64) -> Row {
    op(
        "x",
        code::IMAGE_GATHER,
        ty(F32, 4),
        &["t", "s", "", "uv", offset, ""],
        &[component],
    )
}

/// A constant texel offset goes to the device's own sample or gather as it is; a gather's offset known
/// only at run time moves the coordinate by as many texels of level 0; a sample has none such, and is
/// refused by name. A gather takes the component it names, and there are four.
#[test]
fn texel_offsets_and_gathered_components_reach_the_device() {
    let texel = [0.1, 0.2, 0.3, 0.4];
    let uv = parts(f, &[0.5, 0.25]);
    let answer = |t: &Texture| match t {
        Texture::Size { .. } => parts(u, &[8, 4]),
        _ => floats(&texel),
    };
    let textures = sampled(kind::IMAGE_2D);
    let offsets = |code: &[Row]| {
        let mut code = code.to_vec();
        code.push(write("o", "x"));
        let (done, o) = drawn(&textures, &code, 4, &uv, answer);
        assert_eq!(o, floats(&texel));
        done
    };
    for row in [
        sample("1i,-2i", "", "", "", "", "", ""),
        gathered("1i,-2i", 0),
    ] {
        let done = offsets(&[row]);
        let [
            Texture::Sample {
                coordinate, offset, ..
            },
        ] = &done[..]
        else {
            panic!("{done:?}")
        };
        assert_eq!((coordinate, offset), (&uv, &Some(parts(i, &[1, -2]))));
    }
    // An offset made of the coordinate's bits, which are zero: moved by it plus (2, -1).
    let run_time = [
        op("n", code::CONVERT_FTO_I, ty(I32, 2), &["uv"], &[]),
        op("at", code::I_ADD, ty(I32, 2), &["n", "2i,-1i"], &[]),
    ];
    let mut code = run_time.to_vec();
    code.push(gathered("at", 0));
    let done = offsets(&code);
    let [
        Texture::Size { level, .. },
        Texture::Sample {
            coordinate, offset, ..
        },
    ] = &done[..]
    else {
        panic!("{done:?}")
    };
    assert_eq!(level, &Some(u(0)));
    assert_eq!((coordinate, offset), (&parts(f, &[0.75, 0.0]), &None));
    for (component, want) in (0..4).zip(SwizzleComponent::XYZW) {
        let done = offsets(&[gathered("", component)]);
        let [Texture::Sample { gather, .. }] = &done[..] else {
            panic!("{done:?}")
        };
        assert_eq!(*gather, Some(want));
    }
    let refused = |row: Row| {
        let mut declared = textures.to_vec();
        declared.push(input("v", ty(F32, 2), 0, 0));
        let mut code = vec![
            descriptor("t", "texture"),
            descriptor("s", "sampler"),
            read("uv", ty(F32, 2), "v"),
        ];
        code.extend(run_time.to_vec());
        code.extend([row, returns()]);
        pixel(&declared, &code).refused(&VariantKey::default())
    };
    assert_eq!(
        refused(sample("at", "", "", "", "", "", "")),
        refusal(crate::refusal::DYNAMIC_OFFSET)
    );
    assert_eq!(refused(gathered("", 4)), broken("a gather's component"));
}

/// A depth texture (one some sample compares against) read as a colour gives its depth, 0, 0 and 1,
/// sampled at a whole level or loaded; its comparison gives one float.
#[test]
fn a_depth_texture_reads_as_its_depth_and_one() {
    let mut declared = sampled(kind::IMAGE_2D).to_vec();
    declared.push(resource("comparing", code::DCL_SAMPLER, VOID, &[0, 1, 1]));
    let mut compared = sample("", "", "", "", "", "", "0.5f");
    compared.name = "c".into();
    compared.refs[1] = "against".into();
    let (done, o) = drawn(
        &declared,
        &[
            descriptor("against", "comparing"),
            compared,
            Row {
                name: "y".into(),
                ..sample("", "2.0f", "", "", "", "", "")
            },
            op(
                "z",
                code::IMAGE_LOAD,
                ty(F32, 4),
                &["t", "1", "", "3,4", "", ""],
                &[],
            ),
            op("w", code::F_ADD, ty(F32, 4), &["y", "z"], &[]),
            write("o", "w"),
        ],
        4,
        &parts(f, &[0.5, 0.25]),
        |t| match t {
            Texture::Load { .. } => f(0.25),
            Texture::Sample { .. } => f(0.5),
            other => panic!("{other:?}"),
        },
    );
    assert_eq!(o, floats(&[0.75, 0.0, 0.0, 2.0]));
    let levels: Vec<_> = done
        .iter()
        .map(|t| match t {
            Texture::Sample {
                level, compared, ..
            } => (Some(level.clone()), compared.clone()),
            _ => (None, None),
        })
        .collect();
    assert_eq!(
        levels,
        [
            (Some(Level::Auto), Some(f(0.5))),
            (Some(Level::Exact(i(2))), None),
            (None, None)
        ]
    );
}

/// A load reads the level it names, or the first where it names none, and a multisampled texture's its
/// sample; a size is asked of the level named, of a texture that has levels.
#[test]
fn loads_and_sizes_take_the_level_named() {
    let load = |mip: &str, sample: &str| {
        op(
            "x",
            code::IMAGE_LOAD,
            ty(F32, 4),
            &["t", mip, "", "3,4", sample, ""],
            &[],
        )
    };
    for (k, mip, number, sample, level) in [
        (kind::IMAGE_2D, "2", "", None, Some(u(2))),
        (kind::IMAGE_2D, "", "", None, Some(u(0))),
        (kind::IMAGE_2DMS, "", "3", Some(u(3)), None),
    ] {
        let (done, _) = drawn(
            &sampled(k)[..1],
            &[load(mip, number), write("o", "x")],
            4,
            &parts(f, &[0.0, 0.0]),
            |_| floats(&[0.0; 4]),
        );
        let [
            Texture::Load {
                coordinate,
                sample: s,
                level: l,
                ..
            },
        ] = &done[..]
        else {
            panic!("{done:?}")
        };
        assert_eq!(coordinate, &parts(u, &[3, 4]));
        assert_eq!((s, l), (&sample, &level), "{k} {mip} {number}");
    }
    let sized = Ty {
        dims: Vec::new(),
        members: vec![
            Basic {
                scalar: U32,
                size: 2,
            },
            Basic {
                scalar: U32,
                size: 1,
            },
        ],
    };
    let stored = resource(
        "texture",
        code::DCL_UAV,
        ty(F32, 1),
        &[0, 0, 1, kind::IMAGE_2D, ir::uav::WRITE_ONLY],
    );
    for (texture, mip, level) in [
        (sampled(kind::IMAGE_2D)[0].clone(), "3", Some(u(3))),
        (sampled(kind::IMAGE_2D)[0].clone(), "", None),
        (sampled(kind::IMAGE_2DMS)[0].clone(), "", None),
        (stored, "", None),
    ] {
        let p = compute(
            &[texture, lds("o", ty(U32, 2)), lds("n", ty(U32, 1))],
            &[
                descriptor("t", "texture"),
                op("x", code::IMAGE_QUERY_SIZE, sized.clone(), &["t", mip], &[]),
                op("wh", code::COMPOSITE_EXTRACT, ty(U32, 2), &["x", "0"], &[]),
                op(
                    "layers",
                    code::COMPOSITE_EXTRACT,
                    ty(U32, 1),
                    &["x", "1"],
                    &[],
                ),
                store("o", "", "wh"),
                store("n", "", "layers"),
                returns(),
            ],
        );
        let (m, _) = p.lowered(&VariantKey {
            storage_formats: vec![(0, Format::Rgba8Unorm)],
            ..Default::default()
        });
        let mut machine = Machine::new(&m).textured(|_| parts(u, &[8, 4]));
        machine.enter(Vec::new());
        let [Texture::Size { level: asked, .. }] = &machine.textures[..] else {
            panic!("{:?}", machine.textures)
        };
        assert_eq!(asked, &level, "{mip}");
        assert_eq!(machine.global(&p.variable("o")), &parts(u, &[8, 4]));
        assert_eq!(machine.global(&p.variable("n")), &u(1));
    }
}

/// A size is one value of two parts, so it may be the one of two that the branch taken made: each branch asks the size of a
/// level of its own.
#[test]
fn a_size_comes_from_the_branch_taken() {
    let sized = Ty {
        dims: Vec::new(),
        members: [2, 1].map(|size| Basic { scalar: U32, size }).to_vec(),
    };
    let size = |name, mip| {
        op(
            name,
            code::IMAGE_QUERY_SIZE,
            sized.clone(),
            &["t", mip],
            &[],
        )
    };
    for (compare, want) in [(code::I_EQ, [8, 4]), (code::I_NE, [4, 2])] {
        let p = compute(
            &[
                sampled(kind::IMAGE_2D)[0].clone(),
                lds("which", ty(U32, 1)),
                lds("o", ty(U32, 2)),
                lds("n", ty(U32, 1)),
            ],
            &[
                selection("start", "join"),
                descriptor("t", "texture"),
                load("k", ty(U32, 1), "which", ""),
                op("c", compare, ty(BOOL, 1), &["k", "0"], &[]),
                either("c", "first", "second"),
                label("first"),
                size("x", "0"),
                branch("join"),
                label("second"),
                size("y", "1"),
                branch("join"),
                label("join"),
                op(
                    "z",
                    code::PHI,
                    sized.clone(),
                    &["first", "x", "second", "y"],
                    &[],
                ),
                op("wh", code::COMPOSITE_EXTRACT, ty(U32, 2), &["z", "0"], &[]),
                op(
                    "layers",
                    code::COMPOSITE_EXTRACT,
                    ty(U32, 1),
                    &["z", "1"],
                    &[],
                ),
                store("o", "", "wh"),
                store("n", "", "layers"),
                returns(),
            ],
        );
        let (m, _) = p.lowered(&VariantKey::default());
        let mut machine = Machine::new(&m).textured(|asked| match asked {
            Texture::Size { level, .. } if *level == Some(u(1)) => parts(u, &[4, 2]),
            _ => parts(u, &[8, 4]),
        });
        machine.enter(Vec::new());
        assert_eq!(machine.global(&p.variable("o")), &parts(u, &want));
        assert_eq!(machine.global(&p.variable("n")), &u(1));
    }
}

/// A texture's level count read only to ask whether it has a first level is not asked of the device
/// (GLSL ES has no such query), and the answer is yes; one read otherwise is.
#[test]
fn a_level_count_is_asked_only_where_its_value_is_read() {
    let texture = sampled(kind::IMAGE_2D)[0].clone();
    let count = |rest: &[Row]| {
        let mut code = vec![
            descriptor("t", "texture"),
            op("n", code::IMAGE_QUERY_MIPS, ty(U32, 1), &["t"], &[]),
        ];
        code.extend_from_slice(rest);
        code.push(returns());
        let p = compute(
            &[
                texture.clone(),
                lds("yes", ty(BOOL, 1)),
                lds("o", ty(U32, 1)),
            ],
            &code,
        );
        let (m, _) = p.lowered(&VariantKey::default());
        let mut machine = Machine::new(&m).textured(|_| u(6));
        machine.enter(Vec::new());
        let left = ["yes", "o"].map(|n| machine.global(&p.variable(n)).clone());
        (machine.textures.len(), left)
    };
    let asks = [
        op("c", code::U_LT, ty(BOOL, 1), &["0", "n"], &[]),
        store("yes", "", "c"),
    ];
    assert_eq!(count(&asks), (0, [b(true), u(0)]));
    let mut both = asks.to_vec();
    both.push(store("o", "", "n"));
    assert_eq!(count(&both), (1, [b(true), u(6)]));
    // Read before it is only asked about.
    both.rotate_right(1);
    assert_eq!(count(&both), (1, [b(true), u(6)]));
}

/// A store of fewer than four components into a storage texture or a typed buffer writes zero in the
/// others, and a load of fewer from a typed buffer gives the first ones.
#[test]
fn typed_views_move_the_components_the_program_has() {
    let held = [1.5, 2.5, 3.5, 4.5];
    let texel = |n: u8| {
        let mut want = [0.0; 4];
        want[..n as usize].copy_from_slice(&held[..n as usize]);
        want
    };
    let variant = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        texel_formats: vec![(0, Format::Rgba32Float)],
        storage_formats: vec![(0, Format::Rgba32Float)],
        ..Default::default()
    };
    // The view's place in the helper block: from byte 16, three elements.
    let view = Value::Parts(vec![parts(u, &[16, 3])]);
    for n in 1..=4u8 {
        let given = lds("w", ty(F32, n));
        let image = compute(
            &[
                resource(
                    "texture",
                    code::DCL_UAV,
                    ty(F32, 1),
                    &[0, 0, 1, kind::IMAGE_2D, ir::uav::WRITE_ONLY],
                ),
                given.clone(),
            ],
            &[
                descriptor("t", "texture"),
                load("x", ty(F32, n), "w", ""),
                op("", code::IMAGE_STORE, VOID, &["t", "", "5,6", "x"], &[]),
                returns(),
            ],
        );
        let (m, _) = image.lowered(&variant);
        let mut machine = Machine::new(&m);
        machine.set(&image.variable("w"), floats(&held[..n as usize]));
        machine.enter(Vec::new());
        let [
            Texture::Store {
                coordinate, value, ..
            },
        ] = &machine.textures[..]
        else {
            panic!("{:?}", machine.textures)
        };
        assert_eq!(coordinate, &parts(u, &[5, 6]));
        assert_eq!(value, &floats(&texel(n)), "{n}");

        let typed =
            |code: u16| resource("view", code, ty(F32, 1), &[0, 0, 1, kind::BUFFER_TYPED, 0]);
        let stores = compute(
            &[typed(code::DCL_UAV), given.clone()],
            &[
                descriptor("t", "view"),
                load("x", ty(F32, n), "w", ""),
                op("", code::BUFFER_STORE, VOID, &["t", "1", "x"], &[0]),
                returns(),
            ],
        );
        let (m, _) = stores.lowered(&variant);
        let mut machine = Machine::new(&m);
        machine.set(&stores.variable("w"), floats(&held[..n as usize]));
        machine.set("u0", parts(u, &[7; 16]));
        machine.set(crate::build::HELPERS, view.clone());
        machine.enter(Vec::new());
        let mut want = [7; 16];
        want[8..12].copy_from_slice(&texel(n).map(f32::to_bits));
        assert_eq!(machine.global("u0").words(), want, "{n}");

        let loads = compute(
            &[typed(code::DCL_SRV), given],
            &[
                descriptor("t", "view"),
                op("x", code::BUFFER_LOAD, ty(F32, n), &["t", "1"], &[0]),
                store("w", "", "x"),
                returns(),
            ],
        );
        let (m, _) = loads.lowered(&variant);
        let mut machine = Machine::new(&m);
        let mut words = [7; 16];
        words[8..12].copy_from_slice(&held.map(f32::to_bits));
        machine.set("t0", parts(u, &words));
        machine.set(crate::build::HELPERS, view.clone());
        machine.enter(Vec::new());
        let got = machine.global(&loads.variable("w"));
        assert_eq!(got, &floats(&held[..n as usize]), "{n}");
    }
}

/// A store of fewer integers than a typed buffer's elements hold writes zeros after them.
#[test]
fn a_store_of_fewer_integers_writes_zeros_after_them() {
    for (kind, format) in [(I32, Format::Rgba32Sint), (U32, Format::Rgba32Uint)] {
        let stores = compute(
            &[
                resource(
                    "view",
                    code::DCL_UAV,
                    ty(kind, 1),
                    &[0, 0, 1, kind::BUFFER_TYPED, 0],
                ),
                lds("w", ty(kind, 2)),
            ],
            &[
                descriptor("t", "view"),
                load("x", ty(kind, 2), "w", ""),
                op("", code::BUFFER_STORE, VOID, &["t", "1", "x"], &[0]),
                returns(),
            ],
        );
        let (m, _) = stores.lowered(&VariantKey {
            texel_buffers: TexelBufferRoute::Storage,
            storage_formats: vec![(0, format)],
            ..Default::default()
        });
        let mut machine = Machine::new(&m);
        let given = match kind {
            I32 => parts(i, &[5, 6]),
            _ => parts(u, &[5, 6]),
        };
        machine.set(&stores.variable("w"), given);
        machine.set("u0", parts(u, &[7; 16]));
        let view = Value::Parts(vec![parts(u, &[16, 3])]);
        machine.set(crate::build::HELPERS, view);
        machine.enter(Vec::new());
        let mut want = [7; 16];
        want[8..12].copy_from_slice(&[5, 6, 0, 0]);
        assert_eq!(machine.global("u0").words(), want, "{format:?}");
    }
}

/// A texture operation on a buffer is malformed.
#[test]
fn a_texture_operation_takes_no_buffer() {
    let words = array(U32, 1, &[0]);
    let p = compute(
        &[resource(
            "view",
            code::DCL_SRV,
            words,
            &[0, 0, 1, kind::BUFFER_RAW],
        )],
        &[
            descriptor("t", "view"),
            op(
                "x",
                code::IMAGE_LOAD,
                ty(F32, 4),
                &["t", "0", "", "1,2", "", ""],
                &[],
            ),
            returns(),
        ],
    );
    assert_eq!(p.refused(&VariantKey::default()), broken("not an image"));
}

/// The level of detail Direct3D gives gradients `x` and `y` in a texture of `size` texels: the binary
/// logarithm of the longer one, in texels.
fn level(size: [f32; 2], x: &Value, y: &Value) -> f32 {
    let length = |g: &Value| {
        let g = g.floats();
        (g[0] * size[0]).hypot(g[1] * size[1])
    };
    length(x).max(length(y)).log2()
}

/// A sample with Direct3D's clamp is taken through gradients whose level of detail is the sample's own,
/// its bias added, or the clamp where that is higher: the coordinate's derivatives, or the gradients the
/// sample names, whichever bias it also names (`sample_cl`, `sample_b_cl`, `sample_d_cl`). Two texels of
/// a 64 by 32 texture a pixel are level 1.
#[test]
fn a_clamped_sample_takes_the_higher_of_its_level_and_the_clamp() {
    let size = [64.0, 32.0];
    let [x, y] = [0.5, 0.25];
    let uv = Value::Parts(vec![
        slope([x, x + 2.0 / size[0], x]),
        slope([y, y, y + 1.0 / size[1]]),
    ]);
    // Eight texels along x: level 3.
    let named = ["0.125f,0.0f", "0.0f,0.03125f"];
    for (bias, gradients, own) in [
        ("", ["", ""], 1.0),
        ("1.5f", ["", ""], 2.5),
        ("-0.5f", ["", ""], 0.5),
        ("", named, 3.0),
    ] {
        for (clamp, least) in [("0.0f", 0.0), ("2.0f", 2.0), ("4.0f", 4.0)] {
            let [dx, dy] = gradients;
            let mut declared = sampled(kind::IMAGE_2D).to_vec();
            declared.extend([input("v", ty(F32, 2), 0, 0), output("o", ty(F32, 4), 0)]);
            let p = pixel(
                &declared,
                &[
                    descriptor("t", "texture"),
                    descriptor("s", "sampler"),
                    read("uv", ty(F32, 2), "v"),
                    sample("", "", bias, clamp, dx, dy, ""),
                    write("o", "x"),
                    returns(),
                ],
            );
            let (m, _) = p.lowered(&VariantKey::default());
            let mut machine = Machine::new(&m).textured(|t| match t {
                Texture::Size { .. } => parts(u, &size.map(|n| n as u32)),
                _ => floats(&[0.0; 4]),
            });
            // The sampler: no anisotropy, no bias of its own.
            let row = |words: [u32; 4]| parts(u, &words);
            machine.set(
                crate::build::HELPERS,
                Value::Parts(vec![
                    Value::Parts(vec![row([1; 4]), row([1; 4]), row([0; 4])]),
                    f(0.0),
                ]),
            );
            let [zero, v] = [f(0.0), uv.clone()];
            let v = Value::Parts(vec![
                v.list()[0].clone(),
                v.list()[1].clone(),
                zero.clone(),
                zero,
            ]);
            machine.enter(arguments(&m, |_| v.clone()));
            let Some(Texture::Sample { level: taken, .. }) = machine.textures.last() else {
                panic!("{:?}", machine.textures)
            };
            let Level::Gradient(gx, gy) = taken else {
                panic!("{taken:?}")
            };
            let got = level(size, gx, gy);
            assert!(
                (got - f32::max(own, least)).abs() < 1e-5,
                "bias {bias:?} gradients {gradients:?} clamp {clamp}: {got}"
            );
        }
    }
}

/// A hull program's tessellation factor clamped to the largest declared keeps a subnormal value, which
/// a device may give as zero from a clamp (as [`crate::evaluator`] does) and which Direct3D hands on to
/// the tessellator, and is clamped otherwise; another output's clamp is the device's own.
#[test]
fn a_clamped_tessellation_factor_keeps_a_subnormal_value() {
    let clamp =
        |name: &str, of: &str| op(name, code::F_CLAMP, ty(F32, 1), &[of, "0.0f", "64.0f"], &[]);
    let loaded =
        |name: &str, of: &str, at: &str| op(name, code::OUTPUT_LOAD, ty(F32, 1), &[of, at], &[]);
    let set = |of: &str, at: &str, v: &str| op("", code::OUTPUT_STORE, VOID, &[of, at, v], &[]);
    let factor = |name: &str, count: u32, which: u64| {
        let ty = array(F32, 1, &[count]);
        op(
            name,
            code::DCL_OUTPUT_BUILT_IN,
            ty,
            &["constants"],
            &[which],
        )
    };
    let block = |name: &str| label(name);
    let end = || op("", code::FUNCTION_END, VOID, &[], &[]);
    let mut p = program(
        ir::stage::HULL,
        &[
            op(
                "",
                code::SET_TESS_DOMAIN,
                VOID,
                &["main"],
                &[ir::primitive::TRIANGLES],
            ),
            op("", code::SET_TESS_CONTROL_POINTS, VOID, &["main"], &[3, 0]),
            factor("outer", 3, builtin::TESS_FACTOR_OUTER),
            factor("inner", 1, builtin::TESS_FACTOR_INNER),
            op(
                "plain",
                code::DCL_OUTPUT,
                ty(F32, 1),
                &["constants"],
                &[0, 0],
            ),
        ],
        &[
            op("constants", code::FUNCTION, VOID, &[], &[]),
            block("a"),
            loaded("x", "outer", "1"),
            clamp("x1", "x"),
            set("outer", "1", "x1"),
            loaded("y", "inner", "0"),
            clamp("y1", "y"),
            set("inner", "0", "y1"),
            loaded("z", "plain", ""),
            clamp("z1", "z"),
            set("plain", "", "z1"),
            returns(),
            end(),
            op("main", code::FUNCTION, VOID, &[], &[]),
            block("b"),
            returns(),
            end(),
        ],
    );
    let constants = p.id("constants");
    p.ir.ops[0].refs.push(constants);
    let (m, _) = p.lowered(&VariantKey::default());
    let least = f32::from_bits(1);
    for (held, factor, plain) in [
        (least, least, 0.0),
        (-least, -least, 0.0),
        (2.5, 2.5, 2.5),
        (99.0, 64.0, 64.0),
        (-1.0, 0.0, 0.0),
    ] {
        let mut machine = Machine::new(&m);
        machine.set(&p.variable("outer"), floats(&[held; 3]));
        machine.set(&p.variable("inner"), Value::Parts(vec![f(held)]));
        machine.set(&p.variable("plain"), f(held));
        machine.run(&format!("f{constants}"), Vec::new());
        let left = |name: &str| machine.global(&p.variable(name)).floats();
        assert_eq!(left("outer"), [held, factor, held], "{held}");
        assert_eq!(left("inner"), [factor], "{held}");
        assert_eq!(left("plain"), [plain], "{held}");
    }
}

/// A multisampled array texture becomes a texture a layer, each its own binding: a load reads the
/// texture of the layer it names at its coordinate and sample, or gives zero past the last layer
/// without reading, and the array's size gives the layers there are; more layers than the kind has
/// bindings left are refused by name.
#[test]
fn a_multisampled_array_is_read_as_a_texture_a_layer() {
    let texture = sampled(kind::IMAGE_2DMS_ARRAY)[0].clone();
    let sized = Ty {
        dims: Vec::new(),
        members: vec![ty(U32, 2).members[0], ty(U32, 1).members[0]],
    };
    for signed in [false, true] {
        let index = if signed { I32 } else { U32 };
        let p = compute(
            &[
                texture.clone(),
                lds("at", ty(index, 1)),
                lds("o", ty(F32, 4)),
                lds("n", ty(U32, 1)),
            ],
            &[
                descriptor("t", "texture"),
                load("k", ty(index, 1), "at", ""),
                op(
                    "x",
                    code::IMAGE_LOAD,
                    ty(F32, 4),
                    &["t", "", "k", "5,6", "3", ""],
                    &[],
                ),
                store("o", "", "x"),
                op(
                    "size",
                    code::IMAGE_QUERY_SIZE,
                    sized.clone(),
                    &["t", ""],
                    &[],
                ),
                op(
                    "layers",
                    code::COMPOSITE_EXTRACT,
                    ty(U32, 1),
                    &["size", "1"],
                    &[],
                ),
                store("n", "", "layers"),
                returns(),
            ],
        );
        let split = |layers: u32| {
            let variant = VariantKey {
                texture_layers: vec![(0, layers)],
                ..Default::default()
            };
            let (mut m, mut reflection) = p.made(&variant);
            crate::variant::apply(&mut m, ShaderStage::Compute, &variant, &mut reflection)
                .map(|()| (m, reflection))
        };
        let (m, reflection) = split(3).unwrap_or_else(|e| panic!("{e}"));
        crate::validate(&m).unwrap_or_else(|e| panic!("{e}"));
        let functions: Vec<_> = m.functions.iter().map(|(_, f)| f.name.clone()).collect();
        for name in ["layer_load", "texture_layers"] {
            assert!(functions.contains(&Some(name.into())), "{functions:?}");
        }
        let bound: Vec<u32> = reflection.bindings.iter().map(|b| b.binding).collect();
        assert_eq!(bound, [32, 33, 34]);
        for layer in 0..5u32 {
            let mut machine = Machine::new(&m).textured(|t| match t {
                Texture::Load { .. } => floats(&[1.0, 2.0, 3.0, 4.0]),
                Texture::Size { .. } => parts(u, &[8, 4]),
                other => panic!("{other:?}"),
            });
            let at = if signed { i(layer as i32) } else { u(layer) };
            machine.set(&p.variable("at"), at);
            machine.set(&p.variable("o"), floats(&[9.0; 4]));
            machine.enter(Vec::new());
            let loads: Vec<_> = machine
                .textures
                .iter()
                .filter(|t| matches!(t, Texture::Load { .. }))
                .cloned()
                .collect();
            let want: Vec<Texture> = ["t0", "t0_layer1", "t0_layer2"]
                .get(layer as usize)
                .map(|name| Texture::Load {
                    image: machine.named(name),
                    coordinate: parts(u, &[5, 6]),
                    layer: None,
                    sample: Some(u(3)),
                    level: None,
                })
                .into_iter()
                .collect();
            let read = if want.is_empty() {
                [0.0; 4]
            } else {
                [1.0, 2.0, 3.0, 4.0]
            };
            assert_eq!(loads, want, "layer {layer}");
            assert_eq!(machine.global(&p.variable("o")), &floats(&read));
            assert_eq!(machine.global(&p.variable("n")), &u(3));
        }
        let slots = SLOT_KINDS[SlotKind::Texture as usize].slots;
        assert!(split(slots).is_ok());
        assert_eq!(
            split(slots + 1).err(),
            refusal(crate::refusal::BINDINGS_BEYOND_LIMIT)
        );
    }
}

/// A load with sparse feedback (`Load` with its status) is refused by name, of a structured buffer, a
/// typed one or a texture.
#[test]
fn a_load_with_its_status_is_refused_by_name() {
    let status = Ty {
        dims: Vec::new(),
        members: vec![ty(U32, 1).members[0], ty(F32, 4).members[0]],
    };
    let variant = VariantKey {
        texel_buffers: TexelBufferRoute::Storage,
        texel_formats: vec![(0, Format::Rgba32Float)],
        ..Default::default()
    };
    for (k, held, load, refs) in [
        (
            kind::BUFFER_RAW,
            array(U32, 1, &[0]),
            code::BUFFER_LOAD,
            &["t", "1"][..],
        ),
        (
            kind::BUFFER_TYPED,
            ty(F32, 1),
            code::BUFFER_LOAD,
            &["t", "1"],
        ),
        (
            kind::IMAGE_2D,
            ty(F32, 1),
            code::IMAGE_LOAD,
            &["t", "0", "", "1,2", "", ""],
        ),
    ] {
        let mut p = compute(
            &[resource("view", code::DCL_SRV, held, &[0, 0, 1, k])],
            &[
                descriptor("t", "view"),
                op("x", load, status.clone(), refs, &[]),
                returns(),
            ],
        );
        let x = p.id("x") as usize - 1;
        p.ir.ops[x].flags = ir::flag::SPARSE_FEEDBACK;
        assert_eq!(
            p.refused(&variant),
            refusal(crate::refusal::SPARSE_FEEDBACK),
            "{k}"
        );
    }
}

/// A value read after a loop only by a phi, whose edge comes from a block after the loop, is the one the
/// loop's last turn made.
#[test]
fn a_phi_after_a_loop_takes_a_value_the_loop_made() {
    let p = compute(
        &[lds("late", ty(BOOL, 1)), lds("o", ty(U32, 1))],
        &[
            label("start"),
            branch("loop"),
            loops("loop", "after", "loop"),
            op(
                "n",
                code::PHI,
                ty(U32, 1),
                &["start", "0", "loop", "next"],
                &[],
            ),
            op("next", code::I_ADD, ty(U32, 1), &["n", "1"], &[]),
            op("tens", code::I_MUL, ty(U32, 1), &["next", "10"], &[]),
            op("c", code::U_LT, ty(BOOL, 1), &["next", "4"], &[]),
            either("c", "loop", "after"),
            selection("after", "end"),
            load("l", ty(BOOL, 1), "late", ""),
            either("l", "other", "end"),
            label("other"),
            branch("end"),
            label("end"),
            op(
                "x",
                code::PHI,
                ty(U32, 1),
                &["after", "tens", "other", "7"],
                &[],
            ),
            store("o", "", "x"),
            returns(),
        ],
    );
    assert_eq!(p.leaves(&[("late", b(false))], "o"), u(40));
    assert_eq!(p.leaves(&[("late", b(true))], "o"), u(7));
}

/// A barrier waits for the group where its scope is the group or wider, else only orders memory; it
/// covers the group's shared memory, storage (buffers and textures both), or the two.
#[test]
fn a_barrier_covers_the_memory_it_names() {
    use naga::Barrier as B;
    let storage = B::STORAGE.union(B::TEXTURE);
    let of = |scope: u64, memory: u64| {
        let lits = [scope, scope, memory];
        let p = compute(&[], &[op("", code::BARRIER, VOID, &[], &lits), returns()]);
        let (m, _) = p.lowered(&VariantKey::default());
        let blocks = m.functions.iter().map(|(_, f)| &f.body);
        let mut barriers = blocks.flat_map(|b| b.iter()).filter_map(|s| match s {
            Statement::ControlBarrier(on) => Some((true, *on)),
            Statement::MemoryBarrier(on) => Some((false, *on)),
            _ => None,
        });
        (barriers.next(), barriers.next())
    };
    let (group, thread) = (ir::scope::WORKGROUP, ir::scope::THREAD);
    let (lds, uav) = (ir::memory::LDS, ir::memory::UAV);
    for (scope, waits) in [(thread, false), (group, true), (ir::scope::GLOBAL, true)] {
        for (memory, on) in [
            (0, B::empty()),
            (lds, B::WORK_GROUP),
            (uav, storage),
            (lds + uav, storage.union(B::WORK_GROUP)),
        ] {
            assert_eq!(
                of(scope, memory),
                (Some((waits, on)), None),
                "{scope} {memory}"
            );
        }
    }
}

/// A comparison is taken at level zero, or at the level its derivatives give; one naming another level,
/// or one known only at run time, is refused by name.
#[test]
fn a_comparison_names_no_level_but_zero() {
    let uv = parts(f, &[0.5, 0.25]);
    let mut declared = sampled(kind::IMAGE_2D);
    declared[1].lits[2] = 1;
    let compared = |level: &str| sample("", level, "", "", "", "", "0.5f");
    let code = |row: Row| [row, write("o", "x")];
    for (level, want) in [("0.0f", Level::Zero), ("", Level::Auto)] {
        let (done, o) = drawn(&declared, &code(compared(level)), 1, &uv, |_| f(0.75));
        let [
            Texture::Sample {
                level, compared, ..
            },
        ] = &done[..]
        else {
            panic!("{done:?}")
        };
        assert_eq!((level, compared), (&want, &Some(f(0.5))));
        assert_eq!(o, f(0.75));
    }
    for level in ["1.0f", "-0.5f", "u"] {
        let mut rows = declared.to_vec();
        rows.extend([input("v", ty(F32, 2), 0, 0), output("o", ty(F32, 1), 0)]);
        let p = pixel(
            &rows,
            &[
                descriptor("t", "texture"),
                descriptor("s", "sampler"),
                read("uv", ty(F32, 2), "v"),
                op("u", code::COMPOSITE_EXTRACT, ty(F32, 1), &["uv", "0"], &[]),
                compared(level),
                write("o", "x"),
                returns(),
            ],
        );
        let name = crate::refusal::SAMPLE_COMPARE_LEVEL;
        assert_eq!(p.refused(&VariantKey::default()), refusal(name), "{level}");
    }
}

/// The size of a storage texture kept in a buffer of its texels is its view's: as many numbers as its
/// kind has axes, its layers apart (one where the kind has none).
#[test]
fn the_size_of_a_texture_in_a_buffer_has_its_kinds_axes() {
    let [width, height, last] = [8, 4, 3];
    for (k, axes, layers) in [
        (kind::IMAGE_1D, 1, 1),
        (kind::IMAGE_1D_ARRAY, 1, last),
        (kind::IMAGE_2D, 2, 1),
        (kind::IMAGE_2D_ARRAY, 2, last),
        (kind::IMAGE_3D, 3, 1),
    ] {
        let of = |size| Basic { scalar: U32, size };
        let sized = Ty {
            dims: Vec::new(),
            members: vec![of(axes), of(1)],
        };
        let extract = |name: &str, n: u8, at: &str| {
            op(name, code::COMPOSITE_EXTRACT, ty(U32, n), &["x", at], &[])
        };
        let p = compute(
            &[
                resource("texture", code::DCL_UAV, ty(F32, 1), &[0, 0, 1, k, 0]),
                lds("o", ty(U32, axes)),
                lds("n", ty(U32, 1)),
            ],
            &[
                descriptor("t", "texture"),
                op("x", code::IMAGE_QUERY_SIZE, sized, &["t", ""], &[]),
                extract("size", axes, "0"),
                extract("layers", 1, "1"),
                store("o", "", "size"),
                store("n", "", "layers"),
                returns(),
            ],
        );
        let (m, _) = p.lowered(&VariantKey {
            storage_formats: vec![(0, Format::Rgba8Unorm)],
            texels_through_buffer: 1,
            ..Default::default()
        });
        let mut machine = Machine::new(&m);
        // The bytes from a row and a layer to the next, then the view's size.
        let layout = [
            parts(u, &[256, 4096, width, height]),
            parts(u, &[last, 0, 0, 0]),
        ];
        machine.set(
            crate::build::HELPERS,
            Value::Parts(vec![Value::Parts(layout.to_vec())]),
        );
        machine.enter(Vec::new());
        let o = machine.global(&p.variable("o")).words();
        assert_eq!(o, [width, height, last][..axes as usize], "kind {k}");
        assert_eq!(machine.global(&p.variable("n")), &u(layers), "kind {k}");
    }
}

/// A pixel program runs once a sample where it reads the sample's number or an input at the sample, and
/// once a pixel otherwise.
#[test]
fn a_program_reading_a_sample_runs_per_sample() {
    let number = |on: bool| on.then(|| built_in("s", ty(U32, 1), builtin::SAMPLE_ID, 0));
    for (numbered, modes, want) in [
        (false, 0, false),
        (false, interp::CENTROID, false),
        (true, 0, true),
        (false, interp::SAMPLE, true),
        (true, interp::SAMPLE, true),
    ] {
        let mut declared = vec![input("v", ty(F32, 1), 0, modes), output("o", ty(F32, 1), 0)];
        declared.extend(number(numbered));
        let p = pixel(
            &declared,
            &[read("x", ty(F32, 1), "v"), write("o", "x"), returns()],
        );
        let (_, reflection) = p.lowered(&VariantKey {
            samples: 1,
            ..Default::default()
        });
        let StageExtras::Pixel { per_sample, .. } = reflection.extras else {
            panic!("{:?}", reflection.extras)
        };
        assert_eq!(per_sample, want, "{numbered} {modes}");
    }
}

/// Outputs sharing a location leave it as one value, each in the components from its own first one on, zero
/// in those none of them has; the locations come in order, however they are declared.
#[test]
fn outputs_of_one_location_leave_it_together() {
    let at = |name: &str, size: u8, location: u64, component: u64| {
        op(
            name,
            code::DCL_OUTPUT,
            ty(F32, size),
            &["main"],
            &[location, component],
        )
    };
    let p = program(
        ir::stage::VERTEX,
        &[
            at("c", 2, 5, 0),
            at("d", 1, 5, 3),
            at("a", 1, 2, 1),
            at("b", 2, 2, 2),
        ],
        &[
            write("a", "1.5f"),
            write("b", "2.5f,3.5f"),
            write("c", "4.5f,5.5f"),
            write("d", "6.5f"),
            returns(),
        ],
    );
    // A vertex program of no position, which is given one after the lowering.
    let (m, _) = p.made(&VariantKey::default());
    let End::Returned(Some(out)) = Machine::new(&m).enter(Vec::new()) else {
        panic!("no outputs")
    };
    let result = m.entry_points[0].function.result.as_ref();
    let TypeInner::Struct { members, .. } = &m.types[result.expect("a result").ty].inner else {
        panic!("no struct")
    };
    let left: Vec<(u32, Vec<f32>)> = members
        .iter()
        .zip(out.list())
        .map(|(m, v)| match m.binding {
            Some(naga::Binding::Location { location, .. }) => (location, v.floats()),
            ref other => panic!("{other:?}"),
        })
        .collect();
    let want = [(2, vec![0.0, 1.5, 2.5, 3.5]), (5, vec![4.5, 5.5, 0.0, 6.5])];
    assert_eq!(left, want);
}

/// A 1D texture is a 2D one of one row: a sample takes the row's middle, and neither its gradients nor its constant
/// offset leave the row.
#[test]
fn a_sample_of_a_1d_texture_stays_in_its_row() {
    let along = |name: &str, v: &str| op(name, code::COMPOSITE_EXTRACT, ty(F32, 1), &[v, "0"], &[]);
    let taken = op(
        "x",
        code::IMAGE_SAMPLE,
        ty(F32, 4),
        &["t", "s", "", "at", "3i", "", "", "", "0.25f", "0.5f", ""],
        &[],
    );
    let (done, _) = drawn(
        &sampled(kind::IMAGE_1D),
        &[along("at", "uv"), taken, write("o", "x")],
        4,
        &parts(f, &[0.75, 0.125]),
        |_| floats(&[0.0; 4]),
    );
    let [
        Texture::Sample {
            coordinate,
            offset: Some(offset),
            level: Level::Gradient(x, y),
            ..
        },
    ] = &done[..]
    else {
        panic!("{done:?}")
    };
    assert_eq!(coordinate, &parts(f, &[0.75, 0.5]));
    assert_eq!(offset, &parts(i, &[3, 0]));
    assert_eq!([x, y], [&parts(f, &[0.25, 0.0]), &parts(f, &[0.5, 0.0])]);
}

/// The pairs a program samples are each listed once, its texture's slot before its sampler's.
#[test]
fn a_pair_sampled_twice_is_listed_once() {
    let declared = [
        resource(
            "texture",
            code::DCL_SRV,
            ty(F32, 1),
            &[0, 1, 1, kind::IMAGE_2D],
        ),
        resource("sampler", code::DCL_SAMPLER, VOID, &[0, 0, 1]),
        input("v", ty(F32, 2), 0, 0),
        output("o", ty(F32, 4), 0),
    ];
    let again = Row {
        name: "y".into(),
        ..sample("", "", "", "", "", "", "")
    };
    let p = pixel(
        &declared,
        &[
            descriptor("t", "texture"),
            descriptor("s", "sampler"),
            read("uv", ty(F32, 2), "v"),
            sample("", "", "", "", "", "", ""),
            again,
            op("sum", code::F_ADD, ty(F32, 4), &["x", "y"], &[]),
            write("o", "sum"),
            returns(),
        ],
    );
    let (m, reflection) = p.lowered(&VariantKey::default());
    assert_eq!(reflection.sampled_pairs, [(1, 0)]);
    assert_eq!(crate::common::sampled_pairs(&m), Ok(vec![(1, 0)]));
    // Neither resource has elements of its own size.
    let strides: Vec<u32> = reflection.bindings.iter().map(|b| b.stride).collect();
    assert_eq!(strides, [0, 0]);
}

/// The variables a function's values and phis are kept in stand in the order of the IR's ids, on every run.
#[test]
fn a_functions_variables_stand_in_the_order_of_their_ids() {
    let names: Vec<String> = (0..9).map(|k| format!("v{k}")).collect();
    let phis: Vec<String> = (0..9).map(|k| format!("p{k}")).collect();
    let mut code = vec![label("start"), selection("fork", "end")];
    code[0] = selection("start", "end");
    code.pop();
    for (k, name) in names.iter().enumerate() {
        code.push(op(
            name,
            code::I_ADD,
            ty(U32, 1),
            &["n", &k.to_string()],
            &[],
        ));
    }
    code.insert(1, load("n", ty(U32, 1), "in", ""));
    code.push(op("c", code::U_LT, ty(BOOL, 1), &["n", "4"], &[]));
    code.push(either("c", "other", "end"));
    code.push(label("other"));
    code.push(branch("end"));
    code.push(label("end"));
    for (k, (phi, name)) in phis.iter().zip(&names).enumerate() {
        let refs = ["start", name, "other", &k.to_string()];
        code.push(op(phi, code::PHI, ty(U32, 1), &refs, &[]));
    }
    let mut sum = String::from("0");
    for (k, (phi, name)) in phis.iter().zip(&names).enumerate() {
        let [one, two] = [format!("a{k}"), format!("b{k}")];
        code.push(op(&one, code::I_ADD, ty(U32, 1), &[&sum, phi], &[]));
        code.push(op(&two, code::I_ADD, ty(U32, 1), &[&one, name], &[]));
        sum = two;
    }
    code.push(store("o", "", &sum));
    code.push(returns());
    let p = compute(&[lds("in", ty(U32, 1)), lds("o", ty(U32, 1))], &code);
    let (m, _) = p.lowered(&VariantKey::default());
    let f = m.functions.iter().map(|(_, f)| f);
    let f = f.max_by_key(|f| f.local_variables.len()).expect("main");
    let made: Vec<&str> = f
        .local_variables
        .iter()
        .filter_map(|(_, v)| v.name.as_deref())
        .collect();
    let of = |prefix: &str, names: &[String]| -> Vec<String> {
        names
            .iter()
            .map(|n| format!("{prefix}{}", p.id(n)))
            .collect()
    };
    assert_eq!(made, [of("x", &names), of("phi", &phis)].concat());
    // v0 to v8 of 10 twice, and of 1 with 0 to 8 for the phis.
    assert_eq!(p.leaves(&[("in", u(10))], "o"), u(2 * (90 + 36)));
    assert_eq!(p.leaves(&[("in", u(1))], "o"), u(36 + 9 + 36));
}

/// Under shader model 5.1 each kind's resources take slots of their own, in the order of their spaces, then
/// registers, whatever other kinds hold between them; a counter goes with its view.
#[test]
fn each_kind_is_numbered_by_its_own_resources() {
    let mut p = compute(
        &[
            resource("b", code::DCL_CBV, array(F32, 4, &[4]), &[0, 3, 1]),
            resource(
                "late",
                code::DCL_SRV,
                ty(F32, 1),
                &[1, 0, 1, kind::IMAGE_2D],
            ),
            resource(
                "first",
                code::DCL_SRV,
                ty(F32, 1),
                &[0, 2, 1, kind::IMAGE_2D],
            ),
            resource(
                "second",
                code::DCL_SRV,
                ty(F32, 1),
                &[0, 9, 1, kind::IMAGE_2D],
            ),
            resource("s", code::DCL_SAMPLER, VOID, &[0, 5, 1]),
        ],
        &[returns()],
    );
    p.ir.spaces = true;
    let (_, reflection) = p.lowered(&VariantKey::default());
    let mut slots: Vec<_> = reflection
        .bindings
        .iter()
        .map(|b| {
            let slot = b.binding - SLOT_KINDS[b.kind as usize].first_binding;
            (b.kind as u32, b.space, b.register, slot)
        })
        .collect();
    slots.sort_unstable();
    let mut want = vec![
        (SlotKind::Uniform as u32, 0, 3, 0),
        (SlotKind::Sampler as u32, 0, 5, 0),
        (SlotKind::Texture as u32, 0, 2, 0),
        (SlotKind::Texture as u32, 0, 9, 1),
        (SlotKind::Texture as u32, 1, 0, 2),
    ];
    want.sort_unstable();
    assert_eq!(slots, want);
}

/// A descriptor's index picks its element of a resource array: the first where it names none; an index past
/// the array is malformed.
#[test]
fn a_descriptor_names_its_element() {
    let read = |index: &str| {
        let refs: &[&str] = match index {
            "" => &["texture"],
            _ => &["texture", index],
        };
        pixel(
            &[
                resource(
                    "texture",
                    code::DCL_SRV,
                    ty(F32, 1),
                    &[0, 4, 3, kind::IMAGE_2D],
                ),
                output("o", ty(F32, 4), 0),
            ],
            &[
                Row {
                    refs: refs.iter().map(|r| r.to_string()).collect(),
                    ..descriptor("t", "texture")
                },
                op(
                    "x",
                    code::IMAGE_LOAD,
                    ty(F32, 4),
                    &["t", "0", "", "3,4", "", ""],
                    &[],
                ),
                write("o", "x"),
                returns(),
            ],
        )
    };
    for (index, register) in [("", 4), ("0", 4), ("1", 5), ("2", 6)] {
        let (m, _) = read(index).lowered(&VariantKey::default());
        let mut machine = Machine::new(&m).textured(|_| floats(&[0.0; 4]));
        machine.enter(Vec::new());
        let [Texture::Load { image, .. }] = machine.textures[..] else {
            panic!("{:?}", machine.textures)
        };
        let binding = m.global_variables[image].binding.expect("bound").binding;
        let first = SLOT_KINDS[SlotKind::Texture as usize].first_binding;
        assert_eq!(binding, first + register, "{index}");
    }
    let refused = read("3").refused(&VariantKey::default());
    assert!(
        matches!(refused, Some(ConvertError::Malformed(_))),
        "{refused:?}"
    );
}

/// The variable of the binding of slot `slot` of kind `kind`.
fn bound(m: &Module, kind: SlotKind, slot: u32) -> Handle<GlobalVariable> {
    let binding = SLOT_KINDS[kind as usize].first_binding + slot;
    let mut globals = m.global_variables.iter();
    let found = globals.find(|(_, g)| g.binding.as_ref().is_some_and(|b| b.binding == binding));
    found.expect("a bound variable").0
}

/// The size of a texture picked from an array at run time is the picked element's own, its layers beside it, however
/// often the program asks through the one descriptor.
#[test]
fn a_picked_textures_size_keeps_its_two_parts_apart() {
    let of = |size| Basic { scalar: U32, size };
    let of_size = Ty {
        dims: Vec::new(),
        members: vec![of(2), of(1)],
    };
    let extract = |name: &str, n: u8, at: &str| {
        op(name, code::COMPOSITE_EXTRACT, ty(U32, n), &["x", at], &[])
    };
    let p = compute(
        &[
            resource(
                "texture",
                code::DCL_SRV,
                ty(F32, 1),
                &[0, 4, 3, kind::IMAGE_2D_ARRAY],
            ),
            lds("i", ty(U32, 1)),
            lds("o", ty(U32, 2)),
            lds("n", ty(U32, 1)),
            lds("again", ty(U32, 1)),
        ],
        &[
            load("at", ty(U32, 1), "i", ""),
            op("t", code::DESCRIPTOR_LOAD, VOID, &["texture", "at"], &[]),
            op(
                "x",
                code::IMAGE_QUERY_SIZE,
                of_size.clone(),
                &["t", "0"],
                &[],
            ),
            extract("size", 2, "0"),
            extract("layers", 1, "1"),
            store("o", "", "size"),
            store("n", "", "layers"),
            op(
                "y",
                code::IMAGE_QUERY_SIZE,
                of_size.clone(),
                &["t", "0"],
                &[],
            ),
            op(
                "more",
                code::COMPOSITE_EXTRACT,
                ty(U32, 1),
                &["y", "1"],
                &[],
            ),
            store("again", "", "more"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    // An index past the array takes the last element.
    for (index, element) in [(0, 0), (1, 1), (2, 2), (9, 2)] {
        let slot = 4 + element;
        let picked = bound(&m, SlotKind::Texture, slot);
        let mut machine = Machine::new(&m).textured(|t| match t {
            Texture::Size { image, level } if *image == picked => {
                assert_eq!(level, &Some(u(0)));
                parts(u, &[10 * slot, 20 * slot])
            }
            Texture::Layers(image) if *image == picked => u(slot),
            other => panic!("{other:?}"),
        });
        machine.set(&p.variable("i"), u(index));
        machine.enter(Vec::new());
        let size = machine.global(&p.variable("o"));
        assert_eq!(size, &parts(u, &[10 * slot, 20 * slot]), "{index}");
        for layers in ["n", "again"] {
            let layers = machine.global(&p.variable(layers));
            assert_eq!(layers, &u(slot), "{index}");
        }
    }
}

/// The storage texture `texels_through_buffer` names is written through a buffer of its texels, at any of the
/// kind's slots, and the one beside it is a texture still.
#[test]
fn a_storage_texture_named_at_any_slot_goes_through_a_buffer() {
    let slots = [0u32, 1, 31, 32, 62, 63];
    for (k, &named) in slots.iter().enumerate() {
        let other = slots[(k + 1) % slots.len()];
        let texture = |name: &str, slot: u32| {
            let lits = [0, slot.into(), 1, kind::IMAGE_2D, ir::uav::WRITE_ONLY];
            resource(name, code::DCL_UAV, ty(U32, 1), &lits)
        };
        let p = compute(
            &[texture("a", named), texture("b", other)],
            &[
                descriptor("s", "a"),
                descriptor("t", "b"),
                op(
                    "",
                    code::IMAGE_STORE,
                    VOID,
                    &["s", "", "2,1", "7,7,7,7"],
                    &[],
                ),
                op(
                    "",
                    code::IMAGE_STORE,
                    VOID,
                    &["t", "", "3,2", "8,8,8,8"],
                    &[],
                ),
                returns(),
            ],
        );
        let (m, reflection) = p.lowered(&VariantKey {
            texels_through_buffer: 1 << named,
            storage_formats: vec![(named, Format::R32Uint), (other, Format::R32Uint)],
            ..Default::default()
        });
        let layout = HelperValue::TexelLayout { slot: named };
        let helpers: Vec<_> = reflection.helpers.iter().map(|h| h.value).collect();
        assert_eq!(helpers, [layout], "{named} beside {other}");
        let mut machine = Machine::new(&m);
        // Rows of four texels, a view of four by four.
        machine.set(
            crate::build::HELPERS,
            Value::Parts(vec![Value::Parts(vec![
                parts(u, &[4, 4, 4, 4]),
                parts(u, &[1, 0, 0, 0]),
            ])]),
        );
        let [buffer, image] = [named, other].map(|slot| bound(&m, SlotKind::Storage, slot));
        machine.globals.insert(buffer, parts(u, &[0; 16]));
        machine.enter(Vec::new());
        let mut want = [0; 16];
        want[6] = 7;
        assert_eq!(machine.globals[&buffer].words(), want, "{named}");
        let stored = Texture::Store {
            image,
            coordinate: parts(u, &[3, 2]),
            layer: None,
            value: parts(u, &[8; 4]),
        };
        assert_eq!(machine.textures, [stored], "{named} beside {other}");
    }
}

/// A sampler's state as the helper block holds it, of what a level of detail depends on: whether its mip filter
/// is linear, its anisotropy, its range of levels and its bias.
#[derive(Clone, Copy, Debug)]
struct Sampling {
    mip_linear: bool,
    anisotropy: u32,
    range: [f32; 2],
    bias: f32,
    /// The texture's own clamp, where the variant says it has one.
    least: Option<f32>,
    levels: u32,
    /// The texture's size at level 0.
    size: [u32; 3],
}

const SAMPLING: Sampling = Sampling {
    mip_linear: true,
    anisotropy: 1,
    range: [0.0, 100.0],
    bias: 0.0,
    least: None,
    levels: 7,
    size: QUERIED_SIZE,
};

/// The slots of the texture and the sampler the queries below name.
const QUERIED: u32 = 70;
const THROUGH: u32 = 3;
/// The queried texture's size at level 0.
const QUERIED_SIZE: [u32; 3] = [64, 32, 16];

/// What the instruction `asking` named `x`, of the texture `t`, the sampler `s` and the coordinate `at`, gives a
/// pixel whose coordinate moves by the texels `dx` to the right and `dy` down (`axes` of them), and the texture
/// operations it does.
fn queried(
    asking: Row,
    axes: usize,
    [dx, dy]: [[f32; 3]; 2],
    of: &Sampling,
) -> (Vec<Texture>, Value) {
    let k = [kind::IMAGE_1D, kind::IMAGE_2D, kind::IMAGE_3D][axes - 1];
    let size = asking.ty.members[0].size;
    let p = pixel(
        &[
            resource(
                "texture",
                code::DCL_SRV,
                ty(F32, 1),
                &[0, QUERIED.into(), 1, k],
            ),
            resource("sampler", code::DCL_SAMPLER, VOID, &[0, THROUGH.into(), 1]),
            input("v", ty(F32, axes as u8), 0, 0),
            output("o", ty(F32, size), 0),
        ],
        &[
            descriptor("t", "texture"),
            descriptor("s", "sampler"),
            read("at", ty(F32, axes as u8), "v"),
            asking,
            write("o", "x"),
            returns(),
        ],
    );
    let (m, reflection) = p.lowered(&VariantKey {
        min_lod_clamped: u128::from(of.least.is_some()) << QUERIED,
        ..Default::default()
    });
    let image = bound(&m, SlotKind::Texture, QUERIED);
    let mut machine = Machine::new(&m).textured(|t| match t {
        // A 1D texture is a row.
        Texture::Size { image: i, .. } if *i == image && axes == 1 => parts(u, &[of.size[0], 1]),
        Texture::Size { image: i, .. } if *i == image => parts(u, &of.size[..axes]),
        Texture::Levels(i) if *i == image => u(of.levels),
        Texture::Sample { image: i, .. } if *i == image => floats(&[0.0; 4]),
        other => panic!("{other:?}"),
    });
    let [least, most] = of.range.map(f32::to_bits);
    let helpers = reflection.helpers.iter().map(|h| match h.value {
        HelperValue::SamplerState { sampler: THROUGH } => Value::Parts(vec![
            // The words no level depends on hold what would change one.
            parts(u, &[7, 7, of.mip_linear.into(), 7]),
            parts(u, &[0, 7, of.anisotropy, least]),
            parts(u, &[most, 7, 7, 7]),
        ]),
        HelperValue::LodBias { sampler: THROUGH } => f(of.bias),
        HelperValue::MinLod { texture: QUERIED } => {
            parts(u, &[of.least.expect("a clamp").to_bits(), of.levels])
        }
        other => panic!("{other:?}"),
    });
    machine.set(crate::build::HELPERS, Value::Parts(helpers.collect()));
    let v = |axis: usize| {
        let n = of.size.map(|n| n as f32)[axis];
        slope([0.5, 0.5 + dx[axis] / n, 0.5 + dy[axis] / n])
    };
    let v = Value::Parts(
        (0..4)
            .map(|k| if k < axes { v(k) } else { f(0.0) })
            .collect(),
    );
    machine.enter(arguments(&m, |_| v.clone()));
    let o = machine.global(&p.variable("o")).clone();
    (machine.textures, o)
}

/// Gradients in texels and an anisotropy, with the level of detail Direct3D gives them (functional
/// specification, 7.18.11): the binary logarithm of the longer one, or, through an anisotropic sampler, of the
/// longer one over how many times it is as long as the other, at most the anisotropy.
fn footprints() -> Vec<([[f32; 3]; 2], u32, f32)> {
    let flat = |x: f32, y: f32| [x, y, 0.0];
    vec![
        ([flat(2.0, 0.0), flat(0.0, 1.0)], 1, 1.0),
        ([flat(0.0, 1.0), flat(4.0, 0.0)], 1, 2.0),
        ([flat(3.0, 4.0), flat(1.0, 0.0)], 1, 5.0f32.log2()),
        ([flat(0.0, 0.5), flat(0.25, 0.0)], 1, -1.0),
        ([flat(8.0, 0.0), flat(0.0, 2.0)], 16, 1.0),
        ([flat(0.0, 2.0), flat(8.0, 0.0)], 16, 1.0),
        ([flat(8.0, 0.0), flat(0.0, 2.0)], 2, 2.0),
        ([flat(5.0, 0.0), flat(0.0, 2.0)], 16, 1.0),
        ([flat(4.0, 0.0), flat(0.0, 4.0)], 16, 2.0),
        ([flat(8.0, 0.0), flat(0.0, 0.0)], 16, 3.0),
        ([flat(2.0, 0.0), flat(0.0, 0.5)], 16, -1.0),
    ]
}

/// `lod` gives the level of detail of the coordinate's own slopes with the sampler's bias, and the one clamped
/// to the sampler's levels, not below the texture's clamp, and to the levels there are; a point mip filter's is
/// the nearest level, a half going up.
#[test]
fn a_level_of_detail_is_the_samplers_and_the_textures() {
    let ask = || {
        op(
            "x",
            code::IMAGE_COMPUTE_LOD,
            ty(F32, 2),
            &["t", "s", "at"],
            &[],
        )
    };
    let of = |gradients, axes, sampling: &Sampling, own: f32| {
        let (_, o) = queried(ask(), axes, gradients, sampling);
        let [clamped, unclamped] = o.floats()[..] else {
            panic!("{o:?}")
        };
        let level = own + sampling.bias;
        assert!((unclamped - level).abs() < 1e-5, "{unclamped} of {level}");
        let mut want = level.max(sampling.range[0]).min(sampling.range[1]);
        want = want.max(sampling.least.unwrap_or(0.0));
        want = want.max(0.0).min(sampling.levels as f32 - 1.0);
        if !sampling.mip_linear {
            want = (want + 0.5).floor();
        }
        assert!(
            (clamped - want).abs() < 1e-5,
            "{clamped} of {want}: {gradients:?} {sampling:?}"
        );
    };
    for (gradients, anisotropy, own) in footprints() {
        for bias in [0.0, 1.25, -2.25] {
            for (range, least, levels) in [
                ([0.0, 100.0], None, 7),
                ([1.75, 100.0], None, 7),
                ([-5.0, 0.25], None, 7),
                ([0.0, 100.0], Some(2.75), 7),
                // The texture's clamp holds past the sampler's largest level.
                ([0.0, 1.0], Some(2.75), 7),
                ([0.0, 100.0], None, 2),
            ] {
                for mip_linear in [true, false] {
                    let sampling = Sampling {
                        mip_linear,
                        anisotropy,
                        range,
                        bias,
                        least,
                        levels,
                        ..SAMPLING
                    };
                    of(gradients, 2, &sampling, own);
                }
            }
        }
    }
    // A volume's third axis counts; a row has one.
    let deep = [[1.0, 0.0, 0.0], [2.0, 3.0, 6.0]];
    of(deep, 3, &SAMPLING, 7.0f32.log2());
    of([[4.0, 0.0, 0.0], [2.0, 0.0, 0.0]], 1, &SAMPLING, 2.0);
    // A level is taken to eight bits of fraction before the nearest is chosen.
    for (bias, nearest) in [(0.499, 2.0), (0.497, 1.0)] {
        let sampling = Sampling {
            mip_linear: false,
            bias,
            ..SAMPLING
        };
        let gradients = [[2.0, 0.0, 0.0], [0.0; 3]];
        let (_, o) = queried(ask(), 2, gradients, &sampling);
        assert_eq!(o.floats()[0], nearest, "{bias}");
    }
}

/// A sample under Direct3D's clamp is taken through gradients that give its level of detail or the clamp's,
/// whichever is higher, once the device adds the sampler's bias: the sample's own, scaled to its own bias; those
/// of one texel of the clamp's level along each axis; or, through an anisotropic sampler, its own made longer
/// together, so that the footprint keeps its shape.
#[test]
fn a_clamped_samples_gradients_give_the_clamp_or_its_own_level() {
    // Of the level: the longer over its ratio to the other, as `footprints` has them.
    let level = |gradients: [Vec<f32>; 2], axes: usize, anisotropy: u32| {
        let length = |g: &[f32]| {
            let texels = (0..axes).map(|k| (g[k] * QUERIED_SIZE[k] as f32).powi(2));
            texels.sum::<f32>().sqrt()
        };
        let [x, y] = gradients.map(|g| length(&g));
        let (longer, shorter) = (x.max(y), x.min(y));
        match anisotropy > 1 && shorter > 0.0 {
            true => (longer / (longer / shorter).min(anisotropy as f32)).log2(),
            false => longer.log2(),
        }
    };
    let taken = |clamp: f32, shift: f32, axes: usize, gradients, sampling: &Sampling| {
        let [bias, clamp] = [shift, clamp].map(|v| format!("{v:?}f"));
        let row = op(
            "x",
            code::IMAGE_SAMPLE,
            ty(F32, 4),
            &["t", "s", "", "at", "", "", &bias, &clamp, "", "", ""],
            &[],
        );
        let (done, _) = queried(row, axes, gradients, sampling);
        match done.last() {
            Some(Texture::Sample {
                level: Level::Gradient(x, y),
                ..
            }) => [x.floats(), y.floats()],
            other => panic!("{other:?}"),
        }
    };
    let deep = [[1.0, 0.0, 0.0], [2.0, 3.0, 6.0]];
    // Gradients a sample of a row names, of 4 and 2 of its 64 texels.
    let named = op(
        "x",
        code::IMAGE_SAMPLE,
        ty(F32, 4),
        &[
            "t", "s", "", "at", "", "", "", "0.0f", "0.0625f", "0.03125f", "",
        ],
        &[],
    );
    let (done, _) = queried(named, 1, [[0.0; 3]; 2], &SAMPLING);
    let Some(Texture::Sample {
        level: Level::Gradient(x, y),
        ..
    }) = done.last()
    else {
        panic!("{done:?}")
    };
    assert_eq!(
        [x.floats(), y.floats()],
        [vec![0.0625, 0.0], vec![0.03125, 0.0]]
    );
    let flat = footprints().into_iter().map(|(g, a, own)| (2, g, a, own));
    for (axes, gradients, anisotropy, own) in flat.chain([(3, deep, 1, 7.0f32.log2())]) {
        let slopes = gradients.map(|g| {
            let axis = |k: usize| g[k] / QUERIED_SIZE[k] as f32;
            (0..axes).map(axis).collect::<Vec<f32>>()
        });
        for bias in [0.0, 1.0, -1.5] {
            for shift in [0.0, 0.5, -2.0] {
                for clamp in [0.0, 2.5, 5.0] {
                    let sampling = Sampling {
                        anisotropy,
                        bias,
                        ..SAMPLING
                    };
                    let got = taken(clamp, shift, axes, gradients, &sampling);
                    let own = own + bias + shift;
                    let what = format!("{gradients:?} {sampling:?} shift {shift} clamp {clamp}");
                    let given = level(got.clone(), axes, anisotropy) + bias;
                    assert!((given - own.max(clamp)).abs() < 1e-4, "{given}: {what}");
                    if own < clamp && anisotropy == 1 {
                        // One texel along x and one along y.
                        let texel = |k: usize| (clamp - bias).exp2() / QUERIED_SIZE[k] as f32;
                        let mut want = [vec![0.0; axes], vec![0.0; axes]];
                        want[0][0] = texel(0);
                        want[1][1] = texel(1);
                        assert_eq!(got, want, "{what}");
                        continue;
                    }
                    let scale = (own.max(clamp) - own + shift).exp2();
                    for (got, own) in got.iter().flatten().zip(slopes.iter().flatten()) {
                        assert!((got - own * scale).abs() < 1e-4 * scale, "{got}: {what}");
                    }
                }
            }
        }
    }
    // A coordinate that does not move has no footprint to make longer.
    let sampling = Sampling {
        anisotropy: 16,
        ..SAMPLING
    };
    let got = taken(2.0, 0.0, 2, [[0.0; 3]; 2], &sampling);
    assert_eq!(got, [vec![4.0 / 64.0, 0.0], vec![0.0, 4.0 / 32.0]]);
    // A footprint is made longer by up to two to the 64th, and past that is one texel along each axis.
    let turned = [[0.0, 16.0, 0.0], [16.0, 0.0, 0.0]];
    let texel = [16.0 / 64.0, 16.0 / 32.0];
    for (shift, want) in [
        (-64.0, [vec![0.0, texel[1]], vec![texel[0], 0.0]]),
        (-64.5, [vec![texel[0], 0.0], vec![0.0, texel[1]]]),
    ] {
        assert_eq!(taken(4.0, shift, 2, turned, &sampling), want, "{shift}");
    }
    // A row's gradients have no part down, and one texel of a level down it is the texture's whole height.
    let row = [[4.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
    let line = Sampling {
        size: [64, 1, 1],
        ..SAMPLING
    };
    for (clamp, want) in [
        (0.0, [vec![4.0 / 64.0, 0.0], vec![2.0 / 64.0, 0.0]]),
        (3.0, [vec![8.0 / 64.0, 0.0], vec![0.0, 8.0]]),
    ] {
        assert_eq!(taken(clamp, 0.0, 1, row, &line), want, "{clamp}");
    }
    // An axis one texel long has a texel too.
    let narrow = Sampling {
        size: [1, 32, 1],
        ..SAMPLING
    };
    let got = taken(2.0, 0.0, 2, [[0.0; 3]; 2], &narrow);
    assert_eq!(got, [vec![4.0, 0.0], vec![0.0, 4.0 / 32.0]]);
}

/// A pixel program's reflection says it has side effects where it writes storage of any kind, that it discards
/// where it does, that its tests run early where it asks, and each of them alone; group-shared memory is none.
#[test]
fn a_pixel_programs_effects_are_reflected() {
    let uav = |k: u64, held: Ty| resource("view", code::DCL_UAV, held, &[0, 0, 1, k, 0]);
    let raw = || uav(kind::BUFFER_RAW, array(U32, 1, &[0]));
    let typed = || uav(kind::BUFFER_TYPED, ty(U32, 1));
    let image = || uav(kind::IMAGE_2D, ty(U32, 1));
    let counter = || {
        op(
            "counter",
            code::DCL_UAV_COUNTER,
            ty(U32, 1),
            &["main", "view"],
            &[],
        )
    };
    let add = |code: u16, refs: &[&str]| op("x", code, ty(U32, 1), refs, &[atomic_op::ADD]);
    let of = |declared: &[Row], code: &[Row], through: u64| {
        let mut body: Vec<Row> = declared
            .first()
            .map(|_| descriptor("t", "view"))
            .into_iter()
            .collect();
        body.extend_from_slice(code);
        body.push(returns());
        let (_, reflection) = pixel(declared, &body).lowered(&VariantKey {
            texel_buffers: TexelBufferRoute::Storage,
            texel_formats: vec![(0, Format::R32Uint)],
            storage_formats: vec![(0, Format::R32Uint)],
            texels_through_buffer: through,
            ..Default::default()
        });
        match reflection.extras {
            StageExtras::Pixel {
                early_tests,
                side_effects,
                discards,
                per_sample,
            } => [early_tests, side_effects, discards, per_sample],
            other => panic!("{other:?}"),
        }
    };
    let store = || op("", code::BUFFER_STORE, VOID, &["t", "1", "7"], &[0]);
    let image_store = || {
        op(
            "",
            code::IMAGE_STORE,
            VOID,
            &["t", "", "1,2", "7,7,7,7"],
            &[],
        )
    };
    let effect = [false, true, false, false];
    assert_eq!(of(&[], &[], 0), [false; 4]);
    assert_eq!(of(&[raw()], &[store()], 0), effect, "a raw store");
    assert_eq!(of(&[typed()], &[store()], 0), effect, "a typed store");
    assert_eq!(
        of(&[image()], &[image_store()], 0),
        effect,
        "a texture store"
    );
    assert_eq!(
        of(&[image()], &[image_store()], 1),
        effect,
        "one through a buffer"
    );
    let atomic = add(code::BUFFER_ATOMIC, &["t", "1", "7"]);
    assert_eq!(
        of(&[raw()], core::slice::from_ref(&atomic), 0),
        effect,
        "a raw atomic"
    );
    assert_eq!(of(&[typed()], &[atomic], 0), effect, "a typed atomic");
    let counted = [
        descriptor("c", "counter"),
        op(
            "x",
            code::COUNTER_ATOMIC,
            ty(U32, 1),
            &["c"],
            &[atomic_op::INC],
        ),
    ];
    assert_eq!(of(&[raw(), counter()], &counted, 0), effect, "a counter");
    let gone = [op("", code::DEMOTE, VOID, &[], &[])];
    assert_eq!(of(&[], &gone, 0), [false, false, true, false], "a discard");
    let early = op("", code::SET_PS_EARLY_FRAGMENT_TEST, VOID, &["main"], &[]);
    let p = pixel(&[early], &[returns()]);
    let (_, reflection) = p.lowered(&VariantKey::default());
    let early = StageExtras::Pixel {
        early_tests: true,
        side_effects: false,
        discards: false,
        per_sample: false,
    };
    assert_eq!(reflection.extras, early);
}

/// A discarded pixel ends there, and one kept goes on.
#[test]
fn a_discard_ends_the_pixel() {
    let p = pixel(
        &[input("v", ty(F32, 1), 0, 0), output("o", ty(F32, 1), 0)],
        &[
            selection("start", "end"),
            read("x", ty(F32, 1), "v"),
            op("c", code::F_LT, ty(BOOL, 1), &["x", "0.0f"], &[]),
            either("c", "gone", "end"),
            label("gone"),
            op("", code::DEMOTE, VOID, &[], &[]),
            branch("end"),
            label("end"),
            write("o", "x"),
            returns(),
        ],
    );
    let (m, _) = p.lowered(&VariantKey::default());
    for (x, end) in [(-1.0, true), (1.0, false)] {
        let mut machine = Machine::new(&m);
        let got = machine.enter(arguments(&m, |_| Value::Parts(vec![f(x); 4])));
        assert_eq!(got == End::Killed, end, "{x}");
    }
}

/// A switch in a loop whose cases leave the loop, go to its next turn or run on: each value leaves by its own way,
/// in every turn, and what comes after the switch runs only where the case comes to it.
#[test]
fn a_switchs_case_may_leave_the_loop_around_it() {
    let p = compute(
        &[lds("s", array(I32, 1, &[4])), lds("o", ty(U32, 1))],
        &[
            label("start"),
            branch("loop"),
            loops("loop", "after", "again"),
            op(
                "n",
                code::PHI,
                ty(U32, 1),
                &["start", "0", "again", "next"],
                &[],
            ),
            op(
                "sum",
                code::PHI,
                ty(U32, 1),
                &["start", "0", "again", "total"],
                &[],
            ),
            op("inside", code::U_LT, ty(BOOL, 1), &["n", "4"], &[]),
            either("inside", "body", "after"),
            selection("body", "joined"),
            load("v", ty(I32, 1), "s", "n"),
            op(
                "",
                code::SWITCH,
                VOID,
                &["v", "other", "1i", "leave", "2i", "skip"],
                &[],
            ),
            label("leave"),
            branch("after"),
            label("skip"),
            branch("again"),
            label("other"),
            branch("joined"),
            label("joined"),
            op("more", code::I_ADD, ty(U32, 1), &["sum", "10"], &[]),
            branch("again"),
            label("again"),
            op(
                "total",
                code::PHI,
                ty(U32, 1),
                &["skip", "sum", "joined", "more"],
                &[],
            ),
            op("next", code::I_ADD, ty(U32, 1), &["n", "1"], &[]),
            branch("loop"),
            label("after"),
            op(
                "last",
                code::PHI,
                ty(U32, 1),
                &["loop", "sum", "leave", "sum"],
                &[],
            ),
            op("x", code::I_ADD, ty(U32, 1), &["last", "n"], &[]),
            store("o", "", "x"),
            returns(),
        ],
    );
    // Ten for each turn that runs on, and the turn the loop ended in.
    for (cases, want) in [
        ([0, 0, 0, 0], 44),
        ([0, 1, 0, 0], 11),
        ([2, 0, 1, 0], 12),
        ([1, 0, 0, 0], 0),
        ([2, 2, 2, 2], 4),
        ([0, 2, 0, 1], 23),
    ] {
        let got = p.leaves(&[("s", parts(i, &cases))], "o");
        assert_eq!(got, u(want), "{cases:?}");
    }
}

/// A loop left from a switch, and entered again by the loop around it, runs its turns anew: the second time each of the
/// four, ten a turn after the ten of the first time.
#[test]
fn a_loop_left_from_a_switch_runs_again_whole() {
    let phi = |name: &str, refs: [&str; 4]| op(name, code::PHI, ty(U32, 1), &refs, &[]);
    let two = |name: &str, code: u16, a: &str, b: &str| op(name, code, ty(U32, 1), &[a, b], &[]);
    let less = |name: &str, a: &str, b: &str| op(name, code::U_LT, ty(BOOL, 1), &[a, b], &[]);
    let p = compute(
        &[lds("s", array(I32, 1, &[8])), lds("o", ty(U32, 1))],
        &[
            label("start"),
            branch("outer"),
            loops("outer", "end", "outer_again"),
            phi("m", ["start", "0", "outer_again", "m1"]),
            phi("kept", ["start", "0", "outer_again", "last"]),
            less("more_outer", "m", "2"),
            either("more_outer", "enter", "end"),
            label("enter"),
            branch("loop"),
            loops("loop", "after", "again"),
            phi("n", ["enter", "0", "again", "next"]),
            phi("sum", ["enter", "kept", "again", "total"]),
            less("inside", "n", "4"),
            either("inside", "body", "after"),
            selection("body", "joined"),
            two("row", code::I_MUL, "m", "4"),
            two("at", code::I_ADD, "row", "n"),
            load("v", ty(I32, 1), "s", "at"),
            op("", code::SWITCH, VOID, &["v", "other", "1i", "leave"], &[]),
            label("leave"),
            branch("after"),
            label("other"),
            branch("joined"),
            label("joined"),
            two("total", code::I_ADD, "sum", "10"),
            branch("again"),
            label("again"),
            two("next", code::I_ADD, "n", "1"),
            branch("loop"),
            label("after"),
            phi("last", ["loop", "sum", "leave", "sum"]),
            branch("outer_again"),
            label("outer_again"),
            two("m1", code::I_ADD, "m", "1"),
            branch("outer"),
            label("end"),
            store("o", "", "kept"),
            returns(),
        ],
    );
    let cases = parts(i, &[0, 1, 0, 0, 0, 0, 0, 0]);
    assert_eq!(p.leaves(&[("s", cases)], "o"), u(50));
}

/// Each way a declaration says its view may be used is the access the program declares: read alone, written alone or
/// both, of storage textures, typed views and textures read through buffers; both of a texture whose format the
/// device cannot read and write is refused by name.
#[test]
fn a_view_is_declared_with_the_access_it_has() {
    use naga::StorageAccess as A;
    let both = A::LOAD | A::STORE;
    let declared = |k: u64, access: u64, format: Format, through: u64| {
        let held = if k == kind::BUFFER_RAW {
            array(U32, 1, &[0])
        } else {
            ty(U32, 1)
        };
        let p = compute(
            &[resource("view", code::DCL_UAV, held, &[0, 0, 1, k, access])],
            &[returns()],
        );
        let key = VariantKey {
            texel_buffers: TexelBufferRoute::Storage,
            texel_formats: vec![(0, format)],
            storage_formats: vec![(0, format)],
            texels_through_buffer: through,
            ..Default::default()
        };
        lower(&p.ir, &key).map(|(m, ..)| {
            let var = &m.global_variables[bound(&m, SlotKind::Storage, 0)];
            match (var.space, &m.types[var.ty].inner) {
                (AddressSpace::Storage { access }, _) => access,
                (
                    _,
                    TypeInner::Image {
                        class: naga::ImageClass::Storage { access, .. },
                        ..
                    },
                ) => *access,
                other => panic!("{other:?}"),
            }
        })
    };
    let read = ir::uav::READ_ONLY;
    for k in [kind::BUFFER_RAW, kind::BUFFER_TYPED, kind::IMAGE_2D] {
        assert_eq!(declared(k, read, Format::R32Uint, 0), Ok(A::LOAD), "{k}");
        assert_eq!(declared(k, 0, Format::R32Uint, 0), Ok(both), "{k}");
    }
    let image = kind::IMAGE_2D;
    assert_eq!(
        declared(image, ir::uav::WRITE_ONLY, Format::Rgba8Uint, 0),
        Ok(A::STORE)
    );
    assert_eq!(declared(image, read, Format::Rgba8Uint, 1), Ok(A::LOAD));
    assert_eq!(declared(image, 0, Format::Rgba8Uint, 1), Ok(both));
    let refused = declared(image, 0, Format::Rgba8Uint, 0).err();
    assert_eq!(refused, refusal(crate::refusal::READ_WRITE_STORAGE_FORMAT));
}

/// A comparison names no bias and no gradients, and a load no texel offset known only as the program runs: each is
/// refused by its own name.
#[test]
fn operands_without_a_form_are_refused_by_name() {
    let mut declared = sampled(kind::IMAGE_2D).to_vec();
    declared.push(input("v", ty(F32, 2), 0, 0));
    let refused = |row: Row| {
        let code = [
            descriptor("t", "texture"),
            descriptor("s", "sampler"),
            read("uv", ty(F32, 2), "v"),
            op("moved", code::CONVERT_FTO_I, ty(I32, 2), &["uv"], &[]),
            row,
            returns(),
        ];
        pixel(&declared, &code).refused(&VariantKey::default())
    };
    let compared = "0.5f";
    let [dx, dy] = ["0.1f,0.2f", "0.3f,0.4f"];
    assert_eq!(
        refused(sample("", "", "1.0f", "", "", "", compared)),
        refusal(crate::refusal::SAMPLE_COMPARE_BIAS)
    );
    assert_eq!(
        refused(sample("", "", "", "", dx, dy, compared)),
        refusal(crate::refusal::SAMPLE_COMPARE_GRADIENT)
    );
    let load = op(
        "x",
        code::IMAGE_LOAD,
        ty(F32, 4),
        &["t", "0", "", "3,4", "", "moved"],
        &[],
    );
    assert_eq!(refused(load), refusal(crate::refusal::DYNAMIC_OFFSET));
}

/// A sample's two gradients reach the device in their order, x then y, and a load's constant texel offset is added
/// to its coordinate, in one axis and in two.
#[test]
fn gradients_and_load_offsets_reach_the_device_in_order() {
    let answer = |_: &Texture| floats(&[0.0; 4]);
    let gradients = [
        sample("", "", "", "", "0.1f,0.2f", "0.3f,0.4f", ""),
        write("o", "x"),
    ];
    let at = parts(f, &[0.5, 0.25]);
    let (done, _) = drawn(&sampled(kind::IMAGE_2D), &gradients, 4, &at, answer);
    let [Texture::Sample { level, .. }] = &done[..] else {
        panic!("{done:?}")
    };
    let want = Level::Gradient(parts(f, &[0.1, 0.2]), parts(f, &[0.3, 0.4]));
    assert_eq!(level, &want);
    for (k, coordinate, offset, want) in [
        (kind::IMAGE_2D, "3,4", "2i,-1i", vec![5, 3]),
        (kind::IMAGE_1D, "3", "2i", vec![5, 0]),
    ] {
        let load = [
            op(
                "x",
                code::IMAGE_LOAD,
                ty(F32, 4),
                &["t", "0", "", coordinate, "", offset],
                &[],
            ),
            write("o", "x"),
        ];
        let (done, _) = drawn(&sampled(k)[..1], &load, 4, &at, answer);
        let [Texture::Load { coordinate, .. }] = &done[..] else {
            panic!("{done:?}")
        };
        assert_eq!(coordinate.words(), want, "{k}");
    }
}
