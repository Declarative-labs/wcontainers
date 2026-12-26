//! The stage helper's own programs run on the CPU ([`crate::evaluator`]) beside Direct3D's rules, worked out here.

extern crate std;

use super::*;
use crate::evaluator::{Machine, Texture, Value, f, parts, u, workgroup, workgroup_of};

mod lines;
mod lists;
mod passed;
mod routes;
mod streams;
mod tessellation;

/// Whole numbers that follow no pattern of the programs'.
struct Numbers(u64);

impl Numbers {
    fn below(&mut self, n: u32) -> u32 {
        self.0 = self
            .0
            .wrapping_mul(6_364_136_223_846_793_005)
            .wrapping_add(1_442_695_040_888_963_407);
        ((self.0 >> 33) % u64::from(n)) as u32
    }
}

/// A program's constants: whole numbers, then floats.
fn constants(words: &[u32], floats: &[f32]) -> Value {
    Value::Parts(
        words
            .iter()
            .map(|&w| u(w))
            .chain(floats.iter().map(|&v| f(v)))
            .collect(),
    )
}

/// Words nothing the programs write holds.
fn untouched(count: usize) -> Vec<u32> {
    (0..count as u32).map(|k| 0xdead_0000 + k).collect()
}

/// `program` run once for each of `invocations` places of its dispatch, its variables first holding `given`, and
/// what it leaves in `kept`.
fn dispatched(
    program: &Module,
    invocations: core::ops::Range<u32>,
    given: &[(&str, Value)],
    kept: &str,
) -> Vec<u32> {
    let mut machine = Machine::new(program);
    for (name, value) in given {
        machine.set(name, value.clone());
    }
    for place in invocations {
        machine.enter(alloc::vec![parts(u, &[place, 0, 0])]);
    }
    machine.global(kept).words()
}

/// A place of a texture `width` wide whose rows hold `slots`, and nothing past them.
fn texel(t: &Texture, width: u32, slots: &[[u32; 4]]) -> Value {
    match t {
        Texture::Size { .. } => parts(u, &[width, (slots.len() as u32).div_ceil(width)]),
        Texture::Load {
            coordinate, level, ..
        } => {
            let [x, y] = coordinate.words()[..] else {
                panic!("{coordinate:?}")
            };
            assert!(x < width, "{x} past the texture's width");
            assert_eq!(level.as_ref().map(Value::bits), Some(0));
            parts(u, &slots[(y * width + x) as usize])
        }
        other => panic!("{other:?}"),
    }
}

/// The vertices of primitive `n` of a strip of points, lines or triangles, an odd triangle's last two exchanged.
fn of_strip(n: u32, vertices: u32) -> Vec<u32> {
    match vertices {
        3 if n % 2 == 1 => alloc::vec![n, n + 2, n + 1],
        _ => (n..n + vertices).collect(),
    }
}

/// A vertex program a geometry stage reads the records of is refused by the name of what it takes or gives that no record
/// holds: an input the numbers of a draw do not make, an output of no number, of another meaning or without a place.
#[test]
fn a_vertex_program_no_record_holds_is_refused_by_name() {
    use super::*;
    let refused = |wgsl: &str| {
        let module = naga::front::wgsl::parse_str(wgsl).unwrap_or_else(|e| panic!("{e:?}"));
        match vertex_as_compute(&module, &[0], None) {
            Ok(_) => None,
            Err(ConvertError::Unsupported(name)) => Some(name),
            Err(other) => panic!("{other:?}"),
        }
    };
    let gives = |members: &str| {
        alloc::format!(
            "struct Out {{ {members} }}
             @vertex fn main(@builtin(vertex_index) v: u32) -> Out {{ return Out(); }}"
        )
    };
    let place = "@builtin(position) p: vec4<f32>";
    for (wgsl, name) in [
        (gives(&alloc::format!("{place}, @location(0) a: f32")), None),
        (
            alloc::string::String::from(
                "struct In { @builtin(vertex_index) v: u32 }
                 @vertex fn main(i: In) -> @builtin(position) vec4<f32> { return vec4<f32>(); }",
            ),
            Some(VERTEX_INPUT_FOR_GEOMETRY),
        ),
        (
            gives(&alloc::format!("{place}, @location(0) a: array<f32, 2>")),
            Some(VERTEX_OUTPUT_SHAPE),
        ),
        (
            gives(&alloc::format!("{place}, @location(0) a: mat2x2<f32>")),
            Some(VERTEX_OUTPUT_SHAPE),
        ),
        (
            gives(&alloc::format!("{place}, @builtin(frag_depth) d: f32")),
            Some(VERTEX_OUTPUT_FOR_GEOMETRY),
        ),
        (gives("@location(0) a: f32"), Some(VERTEX_WITHOUT_POSITION)),
    ] {
        assert_eq!(refused(&wgsl), name, "{wgsl}");
    }
}
