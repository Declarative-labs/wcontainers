//! What the DXIL route refuses by name, and what it takes in the same place, for programs built on
//! Linux (tests/linux/dxil.hlsl): a constant buffer's component picked at run time
//! (`cs_constant_component`), a constant that is not finite (`ps_infinity`), and clip distances,
//! which a vertex program writes and a pixel program reads only from linked values (`vs_clip_two`).

use std::path::Path;
use wcontainers_gpu::reflect::VariantKey;
use wcontainers_shaders::{ConvertError, Converted, Source, convert, refusal};

fn converted(name: &str) -> Result<Converted, ConvertError> {
    let bytes = std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/linux")
            .join(format!("{name}.dxil")),
    )
    .expect(name);
    convert(Source::Dxil(&bytes), &VariantKey::default(), None)
}

fn refused(name: &str) -> &'static str {
    match converted(name) {
        Err(ConvertError::Unsupported(why)) => why,
        other => panic!("{name}: {:?}", other.map(|_| ())),
    }
}

#[test]
fn a_constant_buffers_component_picked_at_run_time_is_refused_by_name() {
    assert_eq!(
        refused("cs_constant_component"),
        refusal::CONSTANT_COMPONENT_INDEXING
    );
}

#[test]
fn a_constant_that_is_not_finite_is_refused_by_name() {
    assert_eq!(refused("ps_infinity"), refusal::NON_FINITE_CONSTANT);
}

/// A vertex program writing two clip distances converts with no link asked.
#[test]
fn a_vertex_program_writes_clip_distances_with_no_link() {
    let c = converted("vs_clip_two").unwrap_or_else(|e| panic!("vs_clip_two: {e}"));
    assert_eq!(c.modules.len(), 1);
}
