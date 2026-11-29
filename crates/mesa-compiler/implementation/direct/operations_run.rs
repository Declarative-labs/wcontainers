//! The number the flat form gives each operation is its place in flat.h's lists, stated by name: bridge/operations.c
//! builds each operation flat.c names into a program of its own, in NIR directly (no front end's optimizer can fold
//! it away), flattens it and gives back the number of the instruction of the operation's name. And the three rules'
//! defaults: a variable of a mode, a texture of a dimension and an image of a format the flat form has no value for.
#![cfg(all(mesa, feature = "standalone"))]

use wcontainers_mesa_compiler::constants;
// (The bridge, with operations.c, is linked through the direct crate.)
use wcontainers_mesa_compiler_direct as _;

#[expect(unsafe_code, reason = "bridge/operations.c defines wc_operations_flattened as declared here")]
unsafe extern "C" {
    fn wc_operations_flattened(out: *mut u32, room: u32) -> u32;
}

/// flat.h's WC_ALU_OPS, in its order: `enum wc_alu_op` numbers each by its place, WC_ALU_UNSUPPORTED after the last.
const ALU_OPS: &[&str] = &[
    "mov", "vec2", "vec3", "vec4", "fadd", "fsub", "fmul", "ffma", "ffma_weak", "flrp", "fdiv", "fneg", "fabs", "fsign", "fmin", "fmax", "ffloor", "fceil", "ffract", "ftrunc", "fround_even",
    "fsqrt", "frsq", "frcp", "fexp2", "flog2", "fpow", "fsin", "fcos", "fdot2", "fdot3", "fdot4", "flt", "fge", "feq", "fneu", "iadd", "isub", "imul", "ineg", "iabs", "imin", "imax", "umin",
    "umax", "idiv", "udiv", "irem", "imod", "umod", "ishl", "ishr", "ushr", "iand", "ior", "ixor", "inot", "ilt", "ige", "ieq", "ine", "ult", "uge", "bcsel", "i2f32", "u2f32", "f2i32",
    "f2u32", "b2f32", "b2i32", "bit_count", "ufind_msb", "ifind_msb", "find_lsb", "bitfield_reverse", "pack_half_2x16", "unpack_half_2x16", "pack_unorm_4x8", "unpack_unorm_4x8",
    "pack_snorm_4x8", "unpack_snorm_4x8", "pack_unorm_2x16", "unpack_unorm_2x16", "ball_fequal2", "ball_fequal3", "ball_fequal4", "bany_fnequal2", "bany_fnequal3", "bany_fnequal4",
    "ball_iequal2", "ball_iequal3", "ball_iequal4", "bany_inequal2", "bany_inequal3", "bany_inequal4", "fmod", "frem", "u2u16", "u2u32", "b2b1", "isign", "ubitfield_extract",
    "ibitfield_extract", "bitfield_insert", "frexp_exp", "frexp_sig", "b2b32",
];

/// flat.h's WC_INTRINSICS, in its order: `enum wc_intrinsic` numbers each by its place, WC_INTRINSIC_UNSUPPORTED after
/// the last.
const INTRINSICS: &[&str] = &[
    "LOAD_DEREF", "STORE_DEREF", "DECL_REG", "LOAD_REG", "STORE_REG", "VULKAN_RESOURCE_INDEX", "LOAD_VULKAN_DESCRIPTOR", "LOAD_VERTEX_ID", "LOAD_INSTANCE_ID", "LOAD_FRONT_FACE",
    "LOAD_FRAG_COORD", "LOAD_SAMPLE_ID", "LOAD_LOCAL_INVOCATION_ID", "LOAD_GLOBAL_INVOCATION_ID", "LOAD_WORKGROUP_ID", "LOAD_NUM_WORKGROUPS", "LOAD_LOCAL_INVOCATION_INDEX", "DEMOTE",
    "TERMINATE", "DEMOTE_IF", "TERMINATE_IF", "BARRIER", "DEREF_BUFFER_ARRAY_LENGTH", "DDX", "DDY", "DDX_FINE", "DDY_FINE", "DDX_COARSE", "DDY_COARSE", "LOAD_POINT_COORD",
    "IMAGE_DEREF_LOAD", "IMAGE_DEREF_STORE", "IMAGE_DEREF_SIZE", "DEREF_ATOMIC", "DEREF_ATOMIC_SWAP", "LOAD_STAGE", "STORE_STAGE", "DEMOTE_SAMPLES", "LOAD_SAMPLE_MASK_IN",
    "LOAD_PRIMITIVE_ID", "LOAD_INVOCATION_ID", "EMIT_VERTEX", "END_PRIMITIVE", "LOAD_TESS_COORD", "LOAD_PATCH_VERTICES_IN", "IMAGE_DEREF_ATOMIC", "IMAGE_DEREF_ATOMIC_SWAP",
    "LOAD_HELPER_INVOCATION",
];

/// The intrinsics operations.c builds, in its order, each with the entry of WC_INTRINSICS it is (Mesa's name in
/// capitals; a geometry program's counted emit and end the same as the plain ones), or none: taken by nothing.
const BUILT_INTRINSICS: &[(&str, Option<&str>)] = &[
    ("load_deref", Some("LOAD_DEREF")),
    ("store_deref", Some("STORE_DEREF")),
    ("decl_reg", Some("DECL_REG")),
    ("load_reg", Some("LOAD_REG")),
    ("store_reg", Some("STORE_REG")),
    ("vulkan_resource_index", Some("VULKAN_RESOURCE_INDEX")),
    ("load_vulkan_descriptor", Some("LOAD_VULKAN_DESCRIPTOR")),
    ("load_vertex_id", Some("LOAD_VERTEX_ID")),
    ("load_instance_id", Some("LOAD_INSTANCE_ID")),
    ("load_front_face", Some("LOAD_FRONT_FACE")),
    ("load_frag_coord", Some("LOAD_FRAG_COORD")),
    ("load_sample_id", Some("LOAD_SAMPLE_ID")),
    ("load_local_invocation_id", Some("LOAD_LOCAL_INVOCATION_ID")),
    ("load_global_invocation_id", Some("LOAD_GLOBAL_INVOCATION_ID")),
    ("load_workgroup_id", Some("LOAD_WORKGROUP_ID")),
    ("load_num_workgroups", Some("LOAD_NUM_WORKGROUPS")),
    ("load_local_invocation_index", Some("LOAD_LOCAL_INVOCATION_INDEX")),
    ("demote", Some("DEMOTE")),
    ("terminate", Some("TERMINATE")),
    ("demote_if", Some("DEMOTE_IF")),
    ("terminate_if", Some("TERMINATE_IF")),
    ("barrier", Some("BARRIER")),
    ("deref_buffer_array_length", Some("DEREF_BUFFER_ARRAY_LENGTH")),
    ("ddx", Some("DDX")),
    ("ddy", Some("DDY")),
    ("ddx_fine", Some("DDX_FINE")),
    ("ddy_fine", Some("DDY_FINE")),
    ("ddx_coarse", Some("DDX_COARSE")),
    ("ddy_coarse", Some("DDY_COARSE")),
    ("load_point_coord", Some("LOAD_POINT_COORD")),
    ("image_deref_load", Some("IMAGE_DEREF_LOAD")),
    ("image_deref_store", Some("IMAGE_DEREF_STORE")),
    ("image_deref_size", Some("IMAGE_DEREF_SIZE")),
    ("deref_atomic", Some("DEREF_ATOMIC")),
    ("deref_atomic_swap", Some("DEREF_ATOMIC_SWAP")),
    ("demote_samples", Some("DEMOTE_SAMPLES")),
    ("load_sample_mask_in", Some("LOAD_SAMPLE_MASK_IN")),
    ("load_primitive_id", Some("LOAD_PRIMITIVE_ID")),
    ("load_invocation_id", Some("LOAD_INVOCATION_ID")),
    ("emit_vertex", Some("EMIT_VERTEX")),
    ("emit_vertex_with_counter", Some("EMIT_VERTEX")),
    ("end_primitive", Some("END_PRIMITIVE")),
    ("end_primitive_with_counter", Some("END_PRIMITIVE")),
    ("load_tess_coord", Some("LOAD_TESS_COORD")),
    ("load_patch_vertices_in", Some("LOAD_PATCH_VERTICES_IN")),
    ("image_deref_atomic", Some("IMAGE_DEREF_ATOMIC")),
    ("image_deref_atomic_swap", Some("IMAGE_DEREF_ATOMIC_SWAP")),
    ("load_helper_invocation", Some("LOAD_HELPER_INVOCATION")),
    ("load_ubo", None),
];

/// Room for every number operations.c writes, and more.
const ROOM: usize = 512;

/// The place of `name` in `list` as a number, or the list's length (its UNSUPPORTED) for none.
fn place(list: &[&str], name: Option<&str>) -> u32 {
    let at = name.and_then(|name| list.iter().position(|entry| *entry == name)).unwrap_or(list.len());
    u32::try_from(at).unwrap_or(u32::MAX)
}

/// Each ALU operation's number is its place in WC_ALU_OPS (fcanonicalize mov's: the value itself; fsat, taken by
/// nothing, WC_ALU_UNSUPPORTED); each intrinsic's its entry's place in WC_INTRINSICS (load_ubo, taken by nothing,
/// WC_INTRINSIC_UNSUPPORTED); a variable of global memory is of no mode the flat form has (VAR_OTHER), an external
/// texture of no dimension (DIM_OTHER), an R64_UINT image of no format (FORMAT_OTHER).
#[test]
fn each_operation_is_numbered_by_its_name() {
    let mut numbers = vec![u32::MAX; ROOM];
    #[expect(unsafe_code, reason = "operations.c: wc_operations_flattened writes at most `room` numbers into `out`, which holds that many")]
    // SAFETY: `numbers` holds ROOM numbers and is not read until the call returns.
    let written = unsafe { wc_operations_flattened(numbers.as_mut_ptr(), u32::try_from(ROOM).unwrap_or(0)) };
    let mut expected: Vec<(String, u32)> = ALU_OPS.iter().map(|name| ((*name).to_string(), place(ALU_OPS, Some(name)))).collect();
    expected.push(("fcanonicalize".to_string(), place(ALU_OPS, Some("mov"))));
    expected.push(("fsat".to_string(), place(ALU_OPS, None)));
    expected.extend(BUILT_INTRINSICS.iter().map(|(name, entry)| ((*name).to_string(), place(INTRINSICS, *entry))));
    expected.push(("a variable of global memory's mode".to_string(), constants::VAR_OTHER));
    expected.push(("an external texture's dimension".to_string(), constants::DIM_OTHER));
    expected.push(("an R64_UINT image's format".to_string(), constants::FORMAT_OTHER));
    assert_eq!(usize::try_from(written).ok(), Some(expected.len()), "operations.c wrote {written} numbers");
    let wrong: Vec<String> = expected.iter().zip(&numbers).filter(|((_, right), given)| right != *given).map(|((name, right), given)| format!("{name}: {given}, expected {right}")).collect();
    println!("OPERATIONS {} numbered, {} otherwise", expected.len(), wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
