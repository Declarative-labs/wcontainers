//! The linked converters' own test of what the shared suite states only in part: a converter's failed
//! assertion, caught as a C++ exception, is refused with the converter's name, the assertion and its place.

use super::*;
use wcontainers_shader_converters::NO_FLAGS;

/// The reason names the converter that failed, then the assertion with the file and line it is at
/// (`cpp/assertion.cpp` throws it; `cpp/boundary.h` names the converter).
#[test]
fn a_failed_assertion_is_refused_with_its_converter_and_place() {
    let changed = wcontainers_shader_converters_conformance::texels_without_bitcode_magic();
    let refused = LinkedShaderConverters.call(Function::DxilToSpirv, &changed, NO_FLAGS);
    let Err(Failure::Refused(reason)) = refused else {
        panic!("{refused:?}");
    };
    let stated = format!(
        "dxil-spirv failed: {} at ",
        wcontainers_shader_converters_conformance::MAGIC_ASSERTION
    );
    assert!(reason.starts_with(&stated), "{reason}");
    assert!(
        reason.ends_with("third_party/bc-decoder/llvm_decoder.cpp:90"),
        "{reason}"
    );
}

/// Each failure of the converters says when it happens, with the reason it carries.
#[test]
fn each_failure_says_why() {
    assert_eq!(
        wcontainers_shader_converters::Failure::Refused("a reason".into()).to_string(),
        "the converter refused the shader: a reason"
    );
    assert_eq!(
        wcontainers_shader_converters::Failure::Ended("a trap".into()).to_string(),
        "the converter's run ended before it returned: a trap"
    );
}
