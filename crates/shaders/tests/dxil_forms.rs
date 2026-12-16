//! What the DXIL route takes in places where WGSL has no form of its own, for programs built on
//! Linux (tests/linux/dxil.hlsl): a constant buffer's component picked at run time
//! (`cs_constant_component`) is read through the buffer's rows of 16 bytes, an infinite constant
//! (`ps_infinity`) is made at run time, and clip distances are written by a vertex program with no
//! link asked (`vs_clip_two`).

use naga::{AddressSpace, Expression, Literal, TypeInner};
use std::path::Path;
use wcontainers_gpu::reflect::VariantKey;
use wcontainers_shaders::{ConvertError, Converted, Source, convert};

fn converted(name: &str) -> Result<Converted, ConvertError> {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(format!("{name}.dxil")),
    )
    .expect(name);
    convert(Source::Dxil(&bytes), &VariantKey::default(), None)
}

/// Every uniform array of the module steps by a multiple of 16 bytes, as WGSL's uniform arrays
/// do: the view of scalars 4 bytes apart dxil-spirv reads the component through is gone.
#[test]
fn a_constant_buffers_component_picked_at_run_time_is_read_through_its_rows() {
    let c = converted("cs_constant_component").unwrap_or_else(|e| panic!("{e}"));
    let m = &c.modules[0].module;
    let mut uniforms = 0;
    for (_, v) in m.global_variables.iter() {
        if v.space != AddressSpace::Uniform {
            continue;
        }
        uniforms += 1;
        let mut ty = v.ty;
        if let TypeInner::Struct { ref members, .. } = m.types[ty].inner {
            ty = members[0].ty;
        }
        if let TypeInner::Array { stride, .. } = m.types[ty].inner {
            assert_eq!(stride % 16, 0, "{v:?}");
        }
    }
    assert_eq!(uniforms, 1, "one view of the constant buffer");
}

/// No literal of the module is infinite or NaN, which WGSL cannot write.
#[test]
fn an_infinite_constant_is_made_at_run_time() {
    let c = converted("ps_infinity").unwrap_or_else(|e| panic!("{e}"));
    let m = &c.modules[0].module;
    let non_finite =
        |e: &Expression| matches!(*e, Expression::Literal(Literal::F32(x)) if !x.is_finite());
    let functions = m
        .entry_points
        .iter()
        .map(|ep| &ep.function)
        .chain(m.functions.iter().map(|(_, f)| f));
    assert!(!m.global_expressions.iter().any(|(_, e)| non_finite(e)));
    for f in functions {
        assert!(
            !f.expressions.iter().any(|(_, e)| non_finite(e)),
            "{:?}",
            f.name
        );
    }
}

/// A vertex program writing two clip distances converts with no link asked.
#[test]
fn a_vertex_program_writes_clip_distances_with_no_link() {
    let c = converted("vs_clip_two").unwrap_or_else(|e| panic!("vs_clip_two: {e}"));
    assert_eq!(c.modules.len(), 1);
}
