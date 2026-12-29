//! The number the flat form gives each operation is its place in flat.h's lists, stated by name: bridge/operations.c
//! builds each operation flat.c names into a program of its own, in NIR directly (no front end's optimizer can fold
//! it away), flattens it and gives back the number of the instruction of the operation's name. And the three rules'
//! defaults: a variable of a mode, a texture of a dimension and an image of a format the flat form has no value for.
#![cfg(all(mesa, feature = "standalone"))]

use std::ffi::{CStr, CString};

use wcontainers_mesa_compiler::{Flat, MesaCompiler, PositionTransform, SlotRange, StreamOutput, VariantSettings, constants};
use wcontainers_mesa_compiler_conformance::in_own_process;
// (The bridge, with operations.c, is linked through the direct crate.)
use wcontainers_mesa_compiler_direct::{Bridge, ReceivedVertex};

#[expect(unsafe_code, reason = "bridge/operations.c defines wc_operations_flattened, wc_flat_facts, wc_refusal_facts, wc_streaming, wc_leaks_now and wc_spirv_assembled, bridge/bridge.c wc_refuse_allocation, as declared here")]
unsafe extern "C" {
    fn wc_operations_flattened(out: *mut u32, room: u32) -> u32;
    fn wc_flat_facts(out: *mut u32, room: u32) -> u32;
    fn wc_refusal_facts(out: *mut u32, room: u32) -> u32;
    safe fn wc_streaming(what: u32) -> *mut core::ffi::c_void;
    fn wc_refuse_allocation(count: i64) -> bool;
    fn wc_leaks_now() -> u32;
    fn wc_spirv_assembled(text: *const core::ffi::c_char, out: *mut u32, room: u32) -> u32;
}

/// flat.h's WC_ALU_OPS, in its order: `enum wc_alu_op` numbers each by its place, WC_ALU_UNSUPPORTED after the last.
const ALU_OPS: &[&str] = &[
    "mov", "vec2", "vec3", "vec4", "fadd", "fsub", "fmul", "ffma", "ffma_weak", "flrp", "fdiv", "fneg", "fabs", "fsign", "fmin", "fmax", "ffloor", "fceil", "ffract", "ftrunc", "fround_even",
    "fsqrt", "frsq", "frcp", "fexp2", "flog2", "fpow", "fsin", "fcos", "fdot2", "fdot3", "fdot4", "flt", "fge", "feq", "fneu", "iadd", "isub", "imul", "ineg", "iabs", "imin", "imax", "umin",
    "umax", "idiv", "udiv", "irem", "imod", "umod", "ishl", "ishr", "ushr", "iand", "ior", "ixor", "inot", "ilt", "ige", "ieq", "ine", "ult", "uge", "bcsel", "i2f32", "u2f32", "f2i32",
    "f2u32", "b2f32", "b2i32", "bit_count", "ufind_msb", "ifind_msb", "find_lsb", "bitfield_reverse", "pack_half_2x16", "unpack_half_2x16", "pack_unorm_4x8", "unpack_unorm_4x8",
    "pack_snorm_4x8", "unpack_snorm_4x8", "pack_unorm_2x16", "unpack_unorm_2x16", "ball_fequal2", "ball_fequal3", "ball_fequal4", "bany_fnequal2", "bany_fnequal3", "bany_fnequal4",
    "ball_iequal2", "ball_iequal3", "ball_iequal4", "bany_inequal2", "bany_inequal3", "bany_inequal4", "fmod", "frem", "u2u16", "u2u32", "b2b1", "isign", "ubitfield_extract",
    "ibitfield_extract", "bitfield_insert", "frexp_exp", "frexp_sig", "b2b32", "pack_snorm_2x16", "unpack_snorm_2x16",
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

/// Held by each test of this file while it runs: its leak checks read the whole process, and another test's Mesa state (its type tables taken and given back) is not to change meanwhile.
static ALONE: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// This file's tests one at a time (`ALONE`).
fn alone() -> std::sync::MutexGuard<'static, ()> {
    ALONE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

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
    in_own_process("each_operation_is_numbered_by_its_name", each_operation_is_numbered_by_its_name_here);
}

/// The body of `each_operation_is_numbered_by_its_name`, in its own process.
fn each_operation_is_numbered_by_its_name_here() {
    let _alone = alone();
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
    assert!(!leaks(), "memory left by the operations' programs");
}

/// flat.h's WC_NONE: no value, variable or type.
const NONE: u32 = u32::MAX;

/// Each field of the flat form a front end's program does not reach, from a program operations.c builds for it, by
/// flat.h's meaning: an atomic counter is of no kind the flat form has; a type that is no texture has no dimension and
/// no sampled scalar (nor has a bare sampler); a variable's initialiser is its first value in `initialisers`, none for
/// a variable without; a matrix's column is a vector, and a matrix is row-major only when laid out so; a texture's
/// dimension and arrays as declared (a multisampled one two-dimensional and still arrayed); a struct's field at its
/// byte offset; each texture operation its number, a gather its component, the result's scalar the texture's; an
/// operation or operand of no kind taken is not taken; an operand not given is none; a resource index's set and
/// binding, a register's components and bits, a register array not taken, an atomic's operation, a barrier's workgroup
/// execution, workgroup memory and buffer memory; an instruction of no value has none and no source; the values one
/// past the last; a 16-bit addition, a 64-bit constant and a loop with a continue construct not taken; a struct
/// deref's field, a cast's mode, a pointer as an array not taken; an output's interpolation by its kind (perspective
/// for float, flat otherwise), a store and a load of a stage value numbered so, a store not per vertex, an output
/// indexed at run time not taken; an emit's stream; a geometry program's and an evaluation program's declarations the
/// flat form has no value for; which outputs of a program st/mesa hands over are invariant (flat.h's `invariant`: a value
/// of theirs is made exactly, whichever component, choice, branch or store it is), and of a program whose outputs keep
/// their variables (those declared so, however they are made); and the GLSL front's stream limits, OpenGL 4.6's minimums (table 23.71:
/// MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS 64, MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS 4,
/// MAX_DUAL_SOURCE_DRAW_BUFFERS 1).
#[test]
fn each_flat_field_is_right() {
    in_own_process("each_flat_field_is_right", each_flat_field_is_right_here);
}

/// The body of `each_flat_field_is_right`, in its own process.
fn each_flat_field_is_right_here() {
    let _alone = alone();
    let unsupported = constants::FLAT_UNSUPPORTED;
    let expected: &[(&str, u32)] = &[
        ("an atomic counter's kind", constants::TYPE_OTHER),
        ("a float's dimension", constants::DIM_OTHER),
        ("a float's sampled scalar", constants::SCALAR_OTHER),
        ("a variable without initialiser: its initialiser", NONE),
        ("a variable with one: its initialiser's place", 0),
        ("that initialiser's value (7.5)", 7.5_f32.to_bits()),
        ("a mat4's kind", constants::TYPE_MATRIX),
        ("a mat4's column's kind", constants::TYPE_VECTOR),
        ("a mat4 not laid out: row-major", 0),
        ("a row-major mat2 laid out: row-major", 1),
        ("its stride", 8),
        ("a column-major mat2 laid out: row-major", 0),
        ("a multisampled arrayed texture's dimension", constants::DIM_2D),
        ("its arrayed", 1),
        ("its multisampled", 1),
        ("a 3D texture's dimension", constants::DIM_3D),
        ("a cube texture's dimension", constants::DIM_CUBE),
        ("a bare sampler's kind", constants::TYPE_SAMPLER),
        ("a bare sampler's sampled scalar", constants::SCALAR_OTHER),
        ("a struct's second field's offset", 16),
        ("tex's number", constants::TEX_SAMPLE),
        ("txb's number", constants::TEX_BIAS),
        ("txl's number", constants::TEX_LEVEL),
        ("txd's number", constants::TEX_GRADIENT),
        ("tg4's number", constants::TEX_GATHER),
        ("a gather's component", 2),
        ("a float texture's result scalar", constants::SCALAR_FLOAT),
        ("an integer texture's result scalar", constants::SCALAR_SINT),
        ("a 3D sample's dimension", constants::DIM_3D),
        ("a cube sample's dimension", constants::DIM_CUBE),
        ("a level query's kind", unsupported),
        ("a sample with a least level's kind", unsupported),
        ("a sample's bias operand", NONE),
        ("a resource index's set", 3),
        ("a resource index's binding", 5),
        ("a register's components", 3),
        ("a register's bits", 32),
        ("a register array's kind", unsupported),
        ("an atomic maximum's operation", constants::ATOMIC_IMAX),
        ("a workgroup barrier of workgroup memory: workgroup execution", 1),
        ("its workgroup memory", 1),
        ("its buffer memory", 0),
        ("a barrier of buffer memory only: workgroup execution", 0),
        ("its workgroup memory", 0),
        ("its buffer memory", 1),
        ("a barrier's value", NONE),
        ("a barrier's first source", NONE),
        ("the values past the last made", 0),
        ("a 16-bit addition's kind", unsupported),
        ("a 64-bit constant's kind", unsupported),
        ("a loop with a continue construct's kind", unsupported),
        ("a struct deref's field", 1),
        ("a cast's mode", constants::VAR_STORAGE_BUFFER),
        ("a pointer as an array's kind", unsupported),
        ("a float output's interpolation", constants::INTERP_PERSPECTIVE),
        ("an integer output's interpolation", constants::INTERP_FLAT),
        ("a store's number", place(INTRINSICS, Some("STORE_STAGE"))),
        ("a store's sources, its value and its offset", 2),
        ("a store's arrayed", 0),
        ("a load's number", place(INTRINSICS, Some("LOAD_STAGE"))),
        ("an output indexed at run time's kind", unsupported),
        ("an emit's stream", 1),
        ("a geometry program of quads' input", constants::GEOMETRY_IN_OTHER),
        ("a geometry program of lines' output", constants::GEOMETRY_OUT_OTHER),
        ("an evaluation program of no domain's domain", constants::TESS_DOMAIN_OTHER),
        ("an evaluation program of no spacing's spacing", constants::TESS_SPACING_OTHER),
        ("an output made exactly: invariant", 1),
        ("an output not made exactly: invariant", 0),
        ("an output of one component made exactly: invariant", 1),
        ("an output chosen by a condition from a value made exactly: invariant", 1),
        ("an output chosen by a branch from a value made exactly: invariant", 1),
        ("an output of values a loop exchanges, none made exactly: invariant", 0),
        ("an output of two stores, the first made exactly: invariant", 1),
        ("an output of two stores, the second made exactly: invariant", 1),
        ("an output of an attribute as it is: invariant", 0),
        ("an output not made exactly of a value that is: invariant", 0),
        ("an output made exactly whose variable is not declared so: invariant", 0),
        ("an output not made exactly whose variable is declared so: invariant", 1),
        ("MAX_TRANSFORM_FEEDBACK_INTERLEAVED_COMPONENTS", 64),
        ("MAX_TRANSFORM_FEEDBACK_SEPARATE_COMPONENTS", 4),
        ("MAX_DUAL_SOURCE_DRAW_BUFFERS", 1),
    ];
    let mut facts = vec![u32::MAX; ROOM];
    #[expect(unsafe_code, reason = "operations.c: wc_flat_facts writes at most `room` numbers into `out`, which holds that many")]
    // SAFETY: `facts` holds ROOM numbers and is not read until the call returns.
    let written = unsafe { wc_flat_facts(facts.as_mut_ptr(), u32::try_from(ROOM).unwrap_or(0)) };
    assert_eq!(usize::try_from(written).ok(), Some(expected.len()), "operations.c wrote {written} facts");
    let wrong: Vec<String> = expected.iter().zip(&facts).enumerate().filter(|(_, ((_, right), given))| right != *given).map(|(at, ((name, right), given))| format!("{at} {name}: {given}, expected {right}")).collect();
    println!("FLAT FACTS {} stated, {} otherwise", expected.len(), wrong.len());
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    assert!(!leaks(), "memory left by the programs of the facts");
}

/// The conformance suite's spirv/kinds.comp, compiled: a texture, an image and a storage block.
const KINDS_SPIRV: &[u8] = include_bytes!("../../conformance/spirv/kinds.spv");

/// A vertex program reaching each of the bridge's allocations on its way to a flat form and squares: a uniform block of
/// a struct, a storage block (so its preparation makes pass-through programs), two outputs streamed, a point size.
const ALLOCATING_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
struct Pair { vec4 first; vec4 second; };
layout(std140, binding = 0) uniform Block { Pair pair; };
layout(std430, binding = 0) buffer Store { uint counted[]; };
layout(location = 0, xfb_buffer = 0, xfb_offset = 0) out vec4 passed;
void main() {
    passed = at + pair.first + vec4(float(counted[1]));
    gl_PointSize = 2.0;
    gl_Position = at + pair.second;
}
";

/// A vertex program of points whose squares the bridge refuses: it writes a clip distance.
const REFUSED_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
void main() {
    gl_PointSize = 2.0;
    gl_ClipDistance[0] = at.w;
    gl_Position = at;
}
";

/// A geometry program of points whose squares the bridge refuses: it writes a clip distance.
const CLIPPED_GEOMETRY_SOURCE: &str = "#version 450
layout(points) in;
layout(points, max_vertices = 1) out;
void main() {
    gl_Position = gl_in[0].gl_Position;
    gl_PointSize = 2.0;
    gl_ClipDistance[0] = 1.0;
    EmitVertex();
}
";

/// A vertex program before it.
const POINTS_VERTEX_SOURCE: &str = "#version 450
layout(location = 0) in vec4 at;
void main() {
    gl_Position = at;
}
";

/// A plain draw's settings: no transform, set 0, every kind from slot 0 with room for 64.
fn settings() -> VariantSettings {
    let none = || PositionTransform { flip_y: false, half_z: false, reverse_z: false, fixed_point_size: false };
    VariantSettings { transform: none(), key_transform: none(), fetch_unit: 0, fetch_multisampled: false, single_sampled: false, samples: 4, set: 0, ranges: [0, 1, 2, 3].map(|_| SlotRange { first: 0, slots: 64 }) }
}

/// A GLSL program of the bridge.
type Program = wcontainers_mesa_compiler::GlslProgram<
    <Bridge as MesaCompiler>::ReceivedVertex,
    <Bridge as MesaCompiler>::ReceivedFragment,
    <Bridge as MesaCompiler>::ReceivedCompute,
    <Bridge as MesaCompiler>::ReceivedGeometry,
    <Bridge as MesaCompiler>::ReceivedTessControl,
    <Bridge as MesaCompiler>::ReceivedTessEvaluation,
>;

/// The GLSL program of these sources (vertex, then geometry when given), compiled before any refusal is asked.
fn compiled(bridge: &Bridge, vertex: &str, geometry: Option<&str>) -> Program {
    let vertex = CString::new(vertex).expect("no zero byte");
    let geometry = geometry.map(|text| CString::new(text).expect("no zero byte"));
    let sources: [Option<&CStr>; 6] = [Some(&vertex), None, None, geometry.as_deref(), None, None];
    bridge.glsl_to_nir(sources).unwrap_or_else(|log| panic!("the program compiles: {}", String::from_utf8_lossy(&log)))
}

/// Whether memory nothing reaches is left now (only where the test is built with LeakSanitizer).
fn leaks() -> bool {
    #[expect(unsafe_code, reason = "operations.c: wc_leaks_now takes nothing and runs LeakSanitizer's check where it is linked")]
    // SAFETY: no argument; the check reads only the process's own memory.
    let leaked = unsafe { wc_leaks_now() };
    leaked != 0
}

/// Asks for the bridge's allocation `count` from now to be refused (negative: none); whether the last asked was.
fn refuse(count: i64) -> bool {
    #[expect(unsafe_code, reason = "bridge.c: wc_refuse_allocation takes a count and sets this thread's refusal")]
    // SAFETY: a number only; the refusal is this thread's own.
    unsafe { wc_refuse_allocation(count) }
}

/// Runs `chain` (which asks for the refusal it is given before its first step) with no allocation refused, then with
/// the bridge's first allocation in it refused, then its second, and so on until one runs with none refused: each run
/// with a refusal gives back fewer of the chain's pieces than the run with none (a refused allocation is never made
/// up for by a piece given back anyway), and every run leaves no memory nothing reaches. Returns the allocations the
/// chain makes.
fn each_allocation_refused(what: &str, mut chain: impl FnMut(i64) -> usize) -> i64 {
    let whole = chain(-1);
    refuse(-1);
    assert!(!leaks(), "{what}: memory left with no allocation refused");
    for count in 0..10_000 {
        let made = chain(count);
        let refused = refuse(-1);
        assert!(!leaks(), "{what}: memory left after allocation {count} was refused");
        if !refused {
            assert_eq!(made, whole, "{what}: the pieces given back with no allocation refused");
            return count;
        }
        assert!(made < whole, "{what}: {made} of {whole} pieces given back with allocation {count} refused");
    }
    panic!("{what}: more than 10,000 allocations");
}

/// Every allocation of the bridge refused in turn, on each way through it a program takes: SPIR-V to its common form
/// and flat form; a GLSL vertex program's compile, its preparation (its streamed outputs, its key, its pass-through
/// programs; and, for a program reaching no block, the words step of the blocks), its variant and flat form, its
/// squares. Each refusal gives back fewer pieces and leaves no memory nothing reaches (under
/// LeakSanitizer); and the steps the bridge refuses (squares of programs writing a clip distance) leave none either.
#[test]
fn every_refused_allocation_leaves_nothing() {
    in_own_process("every_refused_allocation_leaves_nothing", every_refused_allocation_leaves_nothing_here);
}

/// The body of `every_refused_allocation_leaves_nothing`, in its own process.
fn every_refused_allocation_leaves_nothing_here() {
    let _alone = alone();
    let bridge = Bridge::new();
    let words: Vec<u32> = KINDS_SPIRV.as_chunks::<4>().0.iter().map(|word| u32::from_le_bytes(*word)).collect();
    let spirv = each_allocation_refused("spirv/kinds.spv to a flat form", |count| {
        refuse(count);
        let Some(read) = bridge.spirv_read(&words, constants::STAGE_COMPUTE, c"main", false) else { return 0 };
        let common = bridge.spirv_to_common_form(read, 0, &settings().ranges);
        let made = usize::from(common.shader.is_some());
        made + usize::from(common.shader.and_then(|shader| bridge.spirv_common_flatten(shader)).is_some())
    });
    let glsl = each_allocation_refused("a GLSL vertex program to a flat form and squares", |count| {
        let program = compiled(&bridge, ALLOCATING_VERTEX_SOURCE, None);
        refuse(count);
        let form = bridge.received_vertex_prepare(program.vertex.expect("a vertex stage"));
        let through = form.pass_through.iter().filter(|made| made.is_some()).count();
        let Some(prepared) = form.shader else { return through };
        let variant = bridge.prepared_vertex_variant(&prepared, settings(), &[], &[]);
        let flat = variant.shader.and_then(|shader| bridge.variant_flatten(shader, 0));
        let squares = bridge.prepared_vertex_points_as_squares(&prepared, 1, 64.0);
        1 + through + usize::from(!form.streamed.is_empty()) + usize::from(flat.is_some()) + usize::from(squares.before.is_some()) + usize::from(squares.geometry.is_some())
    });
    // The GLSL front's own (each refusal fails the compile), and a preparation that reaches the words step of the
    // blocks (a program reaching no block: each refusal there gives back no prepared program).
    let sources = [Some(ALLOCATING_VERTEX_SOURCE), None, None, None, None, None].map(|source| source.map(|text| CString::new(text).expect("no zero byte")));
    let front = each_allocation_refused("a GLSL vertex program compiled", |count| {
        refuse(count);
        usize::from(bridge.glsl_to_nir(sources.each_ref().map(Option::as_deref)).is_ok())
    });
    let blockless = each_allocation_refused("a GLSL vertex program of no block prepared", |count| {
        let program = compiled(&bridge, POINTS_VERTEX_SOURCE, None);
        refuse(count);
        usize::from(bridge.received_vertex_prepare(program.vertex.expect("a vertex stage")).shader.is_some())
    });
    println!("ALLOCATIONS refused one at a time: SPIR-V {spirv}, GLSL {glsl}, GLSL front {front}, no block {blockless}");
    let program = compiled(&bridge, REFUSED_VERTEX_SOURCE, None);
    let form = bridge.received_vertex_prepare(program.vertex.expect("a vertex stage"));
    let prepared = form.shader.expect("the refused program prepared");
    let squares = bridge.prepared_vertex_points_as_squares(&prepared, 1, 64.0);
    assert!(squares.before.is_none() && squares.geometry.is_none(), "squares of a vertex program writing a clip distance");
    drop((prepared, squares));
    assert!(!leaks(), "memory left by the refused steps of a vertex program");
    let program = compiled(&bridge, POINTS_VERTEX_SOURCE, Some(CLIPPED_GEOMETRY_SOURCE));
    let form = bridge.received_geometry_prepare(program.geometry.expect("a geometry stage"));
    let prepared = form.shader.expect("the geometry program prepared");
    let squares = bridge.prepared_geometry_points_as_squares(&prepared, 1, 64.0, 0);
    assert!(squares.geometry.is_none() && squares.before.is_none(), "squares of a geometry program writing a clip distance");
    drop((prepared, squares));
    assert!(!leaks(), "memory left by the refused squares of a geometry program");
}


/// A compute program (SPIR-V assembly, Vulkan 1.3) with a storage block laid out explicitly: a 2x2 matrix row-major
/// with 16 bytes between rows at byte 0, a vec4 at byte 32, a 2x2 matrix column-major with 16 bytes between columns at
/// byte 48 (SPIR-V 1.6 §2.16.2: Offset, MatrixStride, RowMajor, ColMajor).
const LAID_OUT_SPIRV: &str = "
OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main \"main\" %block
OpExecutionMode %main LocalSize 1 1 1
OpDecorate %Block Block
OpMemberDecorate %Block 0 Offset 0
OpMemberDecorate %Block 0 RowMajor
OpMemberDecorate %Block 0 MatrixStride 16
OpMemberDecorate %Block 1 Offset 32
OpMemberDecorate %Block 2 Offset 48
OpMemberDecorate %Block 2 ColMajor
OpMemberDecorate %Block 2 MatrixStride 16
OpDecorate %block DescriptorSet 0
OpDecorate %block Binding 0
%void = OpTypeVoid
%function = OpTypeFunction %void
%float = OpTypeFloat 32
%vec2 = OpTypeVector %float 2
%mat2 = OpTypeMatrix %vec2 2
%vec4 = OpTypeVector %float 4
%Block = OpTypeStruct %mat2 %vec4 %mat2
%block_pointer = OpTypePointer StorageBuffer %Block
%block = OpVariable %block_pointer StorageBuffer
%int = OpTypeInt 32 1
%zero = OpConstant %int 0
%one = OpConstant %int 1
%two = OpConstant %int 2
%matrix_pointer = OpTypePointer StorageBuffer %mat2
%vec4_pointer = OpTypePointer StorageBuffer %vec4
%main = OpFunction %void None %function
%entry = OpLabel
%rows = OpAccessChain %matrix_pointer %block %zero
%row_matrix = OpLoad %mat2 %rows
%columns = OpAccessChain %matrix_pointer %block %two
%column_matrix = OpLoad %mat2 %columns
%first = OpCompositeExtract %float %row_matrix 0 1
%second = OpCompositeExtract %float %column_matrix 1 0
%sum = OpFAdd %float %first %second
%value = OpCompositeConstruct %vec4 %sum %sum %sum %sum
%place = OpAccessChain %vec4_pointer %block %one
OpStore %place %value
OpReturn
OpFunctionEnd
";

/// What the flat form tells of a storage block laid out explicitly, by the SPIR-V that lays it out: its fields at
/// bytes 0, 32 and 48; the first a matrix row-major, the third column-major, each with 16 bytes between its vectors.
#[test]
fn explicit_layouts_reach_the_flat_form() {
    in_own_process("explicit_layouts_reach_the_flat_form", explicit_layouts_reach_the_flat_form_here);
}

/// The body of `explicit_layouts_reach_the_flat_form`, in its own process.
fn explicit_layouts_reach_the_flat_form_here() {
    let _alone = alone();
    let flat = spirv_flattened(&Bridge::new(), LAID_OUT_SPIRV, constants::STAGE_COMPUTE);
    let block = flat.vars.iter().find(|var| var.mode == constants::VAR_STORAGE_BUFFER).expect("the storage block");
    let block_type = &flat.types[usize::try_from(block.type_).unwrap_or(usize::MAX)];
    assert_eq!((block_type.kind, block_type.length), (constants::TYPE_STRUCT, 3), "the block's type: {block_type:?}");
    let first = usize::try_from(block_type.element).unwrap_or(usize::MAX);
    let fields = &flat.fields[first..first + 3];
    let offsets: Vec<i32> = fields.iter().map(|field| field.offset).collect();
    assert_eq!(offsets, [0, 32, 48], "the fields' offsets");
    let matrix = |at: usize| {
        let ty = &flat.types[usize::try_from(fields[at].type_).unwrap_or(usize::MAX)];
        (ty.kind, ty.row_major, ty.stride)
    };
    assert_eq!(matrix(0), (constants::TYPE_MATRIX, 1, 16), "the row-major matrix");
    assert_eq!(matrix(2), (constants::TYPE_MATRIX, 0, 16), "the column-major matrix");
}

/// SPIR-V assembly as words (SPIRV-Tools' assembler, Vulkan 1.3).
fn assembled(text: &str) -> Vec<u32> {
    let text = CString::new(text).expect("no zero byte");
    let mut words = vec![0_u32; ROOM * 4];
    #[expect(unsafe_code, reason = "operations.c: wc_spirv_assembled reads the zero-ended text and writes at most `room` words into `out`, which holds that many")]
    // SAFETY: the text is zero-ended and lives for the call; `words` holds the room given and is not read until it returns.
    let count = unsafe { wc_spirv_assembled(text.as_ptr(), words.as_mut_ptr(), u32::try_from(words.len()).unwrap_or(0)) };
    words.truncate(usize::try_from(count).unwrap_or(0));
    assert!(!words.is_empty(), "the SPIR-V assembles");
    words
}

/// The flat form of a SPIR-V module's `main` of `stage`, through the bridge's SPIR-V route.
fn spirv_flattened(bridge: &Bridge, text: &str, stage: u32) -> Flat {
    let read = bridge.spirv_read(&assembled(text), stage, c"main", false).expect("the module read");
    let common = bridge.spirv_to_common_form(read, 0, &settings().ranges);
    common.shader.and_then(|shader| bridge.spirv_common_flatten(shader)).expect("a flat form")
}

/// A compute program (SPIR-V assembly, Vulkan 1.3 with zero-initialised workgroup memory) of a workgroup variable of
/// two words initialised by OpConstantNull, read into a storage block.
const INITIALISED_SPIRV: &str = "
OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main \"main\" %shared %block
OpExecutionMode %main LocalSize 1 1 1
OpDecorate %Block Block
OpMemberDecorate %Block 0 Offset 0
OpDecorate %block DescriptorSet 0
OpDecorate %block Binding 0
%void = OpTypeVoid
%function = OpTypeFunction %void
%uint = OpTypeInt 32 0
%uvec2 = OpTypeVector %uint 2
%Block = OpTypeStruct %uvec2
%block_pointer = OpTypePointer StorageBuffer %Block
%block = OpVariable %block_pointer StorageBuffer
%shared_pointer = OpTypePointer Workgroup %uvec2
%null = OpConstantNull %uvec2
%shared = OpVariable %shared_pointer Workgroup %null
%int = OpTypeInt 32 1
%zero = OpConstant %int 0
%uvec2_pointer = OpTypePointer StorageBuffer %uvec2
%main = OpFunction %void None %function
%entry = OpLabel
%value = OpLoad %uvec2 %shared
%place = OpAccessChain %uvec2_pointer %block %zero
OpStore %place %value
OpReturn
OpFunctionEnd
";

/// A workgroup variable's initialiser reaches the flat form (flat.h's `initialised` and `initialisers`): the variable,
/// of workgroup memory, has its initialiser at place 0 of `initialisers`, which holds its two words, each zero
/// (OpConstantNull: SPIR-V 1.6 §3.52.7); every other variable none.
#[test]
fn initialisers_reach_the_flat_form() {
    in_own_process("initialisers_reach_the_flat_form", initialisers_reach_the_flat_form_here);
}

/// The body of `initialisers_reach_the_flat_form`, in its own process.
fn initialisers_reach_the_flat_form_here() {
    let _alone = alone();
    let flat = spirv_flattened(&Bridge::new(), INITIALISED_SPIRV, constants::STAGE_COMPUTE);
    let initialised: Vec<(u32, u32)> = flat.vars.iter().filter(|var| var.initialised != NONE).map(|var| (var.mode, var.initialised)).collect();
    assert_eq!(initialised, [(constants::VAR_WORKGROUP, 0)], "the variables initialised (mode, initialiser): {:?}", flat.vars);
    assert_eq!(flat.initialisers, [0, 0], "the initialisers' words");
}

/// A vertex program (SPIR-V assembly) whose position is decorated Invariant (SPIR-V 1.6 §3.20) and whose output at
/// location 0, a plain copy of an attribute as the position is, is not.
const INVARIANT_SPIRV: &str = "
OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint Vertex %main \"main\" %at %position %copied
OpDecorate %at Location 0
OpDecorate %position BuiltIn Position
OpDecorate %position Invariant
OpDecorate %copied Location 0
%void = OpTypeVoid
%function = OpTypeFunction %void
%float = OpTypeFloat 32
%vec4 = OpTypeVector %float 4
%in_pointer = OpTypePointer Input %vec4
%out_pointer = OpTypePointer Output %vec4
%at = OpVariable %in_pointer Input
%position = OpVariable %out_pointer Output
%copied = OpVariable %out_pointer Output
%main = OpFunction %void None %function
%entry = OpLabel
%value = OpLoad %vec4 %at
OpStore %position %value
OpStore %copied %value
OpReturn
OpFunctionEnd
";

/// A fragment program (SPIR-V assembly) of dual-source blending's two outputs at location 0 (SPIR-V's Index 0 and 1),
/// the second decorated Invariant.
const INVARIANT_SOURCE_SPIRV: &str = "
OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint Fragment %main \"main\" %first %second
OpExecutionMode %main OriginUpperLeft
OpDecorate %first Location 0
OpDecorate %first Index 0
OpDecorate %second Location 0
OpDecorate %second Index 1
OpDecorate %second Invariant
%void = OpTypeVoid
%function = OpTypeFunction %void
%float = OpTypeFloat 32
%vec4 = OpTypeVector %float 4
%out_pointer = OpTypePointer Output %vec4
%first = OpVariable %out_pointer Output
%second = OpVariable %out_pointer Output
%half = OpConstant %float 0.5
%value = OpConstantComposite %vec4 %half %half %half %half
%main = OpFunction %void None %function
%entry = OpLabel
OpStore %first %value
OpStore %second %value
OpReturn
OpFunctionEnd
";

/// An output is invariant exactly when the module decorates it Invariant (flat.h's `invariant`): the position 1, the
/// output at location 0, made the same way, 0; of two outputs at one location, the blend source decorated (1) and not
/// the other (0).
#[test]
fn invariance_reaches_the_flat_form() {
    in_own_process("invariance_reaches_the_flat_form", invariance_reaches_the_flat_form_here);
}

/// The body of `invariance_reaches_the_flat_form`, in its own process.
fn invariance_reaches_the_flat_form_here() {
    let _alone = alone();
    let flat = spirv_flattened(&Bridge::new(), INVARIANT_SPIRV, constants::STAGE_VERTEX);
    let mut outputs: Vec<(u32, u32, u32)> = flat.vars.iter().filter(|var| var.mode == constants::VAR_OUTPUT).map(|var| (var.builtin, var.location, var.invariant)).collect();
    outputs.sort_unstable();
    let mut expected = vec![(constants::BUILTIN_NONE, 0, 0), (constants::BUILTIN_POSITION, 0, 1)];
    expected.sort_unstable();
    assert_eq!(outputs, expected, "the outputs' (built-in, location, invariant)");
    let flat = spirv_flattened(&Bridge::new(), INVARIANT_SOURCE_SPIRV, constants::STAGE_FRAGMENT);
    let mut sources: Vec<(u32, u32, u32)> = flat.vars.iter().filter(|var| var.mode == constants::VAR_OUTPUT).map(|var| (var.location, var.blend_source, var.invariant)).collect();
    sources.sort_unstable();
    assert_eq!(sources, [(0, 0, 0), (0, 1, 1)], "the outputs' (location, blend source, invariant)");
}

/// A compute program (SPIR-V assembly) of two workgroup variables, a uvec2 then a uint, each initialised by
/// OpConstantNull, both read into a storage block.
const TWO_INITIALISED_SPIRV: &str = "
OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main \"main\" %pair %single %block
OpExecutionMode %main LocalSize 1 1 1
OpDecorate %Block Block
OpMemberDecorate %Block 0 Offset 0
OpMemberDecorate %Block 1 Offset 8
OpDecorate %block DescriptorSet 0
OpDecorate %block Binding 0
%void = OpTypeVoid
%function = OpTypeFunction %void
%uint = OpTypeInt 32 0
%uvec2 = OpTypeVector %uint 2
%Block = OpTypeStruct %uvec2 %uint
%block_pointer = OpTypePointer StorageBuffer %Block
%block = OpVariable %block_pointer StorageBuffer
%pair_pointer = OpTypePointer Workgroup %uvec2
%single_pointer = OpTypePointer Workgroup %uint
%pair_null = OpConstantNull %uvec2
%single_null = OpConstantNull %uint
%pair = OpVariable %pair_pointer Workgroup %pair_null
%single = OpVariable %single_pointer Workgroup %single_null
%int = OpTypeInt 32 1
%zero = OpConstant %int 0
%one = OpConstant %int 1
%uvec2_place = OpTypePointer StorageBuffer %uvec2
%uint_place = OpTypePointer StorageBuffer %uint
%main = OpFunction %void None %function
%entry = OpLabel
%pair_value = OpLoad %uvec2 %pair
%single_value = OpLoad %uint %single
%pair_at = OpAccessChain %uvec2_place %block %zero
OpStore %pair_at %pair_value
%single_at = OpAccessChain %uint_place %block %one
OpStore %single_at %single_value
OpReturn
OpFunctionEnd
";

/// A compute program (SPIR-V assembly) of two workgroup variables, a uint[3] then a uint, each initialised by
/// OpConstantNull, both read whole into a storage block.
const ARRAY_INITIALISED_SPIRV: &str = "
OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint GLCompute %main \"main\" %triple %single %block
OpExecutionMode %main LocalSize 1 1 1
OpDecorate %Block Block
OpMemberDecorate %Block 0 Offset 0
OpMemberDecorate %Block 1 Offset 4
OpMemberDecorate %Block 2 Offset 8
OpMemberDecorate %Block 3 Offset 12
OpDecorate %block DescriptorSet 0
OpDecorate %block Binding 0
%void = OpTypeVoid
%function = OpTypeFunction %void
%uint = OpTypeInt 32 0
%three = OpConstant %uint 3
%array = OpTypeArray %uint %three
%Block = OpTypeStruct %uint %uint %uint %uint
%block_pointer = OpTypePointer StorageBuffer %Block
%block = OpVariable %block_pointer StorageBuffer
%triple_pointer = OpTypePointer Workgroup %array
%single_pointer = OpTypePointer Workgroup %uint
%triple_null = OpConstantNull %array
%single_null = OpConstantNull %uint
%triple = OpVariable %triple_pointer Workgroup %triple_null
%single = OpVariable %single_pointer Workgroup %single_null
%int = OpTypeInt 32 1
%zero = OpConstant %int 0
%one = OpConstant %int 1
%two = OpConstant %int 2
%three_at = OpConstant %int 3
%uint_place = OpTypePointer StorageBuffer %uint
%main = OpFunction %void None %function
%entry = OpLabel
%triple_value = OpLoad %array %triple
%single_value = OpLoad %uint %single
%first = OpCompositeExtract %uint %triple_value 0
%second = OpCompositeExtract %uint %triple_value 1
%third = OpCompositeExtract %uint %triple_value 2
%first_at = OpAccessChain %uint_place %block %zero
OpStore %first_at %first
%second_at = OpAccessChain %uint_place %block %one
OpStore %second_at %second
%third_at = OpAccessChain %uint_place %block %two
OpStore %third_at %third
%single_at = OpAccessChain %uint_place %block %three_at
OpStore %single_at %single_value
OpReturn
OpFunctionEnd
";

/// Each variable's initialiser starts where the one before it ends (flat.h's `initialised`, a place in
/// `initialisers`), and a composite's initialiser holds every element: of a uvec2 then a uint, each OpConstantNull,
/// the uvec2's two words start at 0 and the uint's one at 2; of a uint[3] then a uint, the array's three words start at
/// 0 and the uint's at 3; every word zero (OpConstantNull: SPIR-V 1.6 §3.52.7).
#[test]
fn initialisers_follow_each_other() {
    in_own_process("initialisers_follow_each_other", initialisers_follow_each_other_here);
}

/// The body of `initialisers_follow_each_other`, in its own process.
fn initialisers_follow_each_other_here() {
    let _alone = alone();
    for (text, expected, words) in [
        (TWO_INITIALISED_SPIRV, [(constants::TYPE_VECTOR, 0), (constants::TYPE_SCALAR, 2)], vec![0; 3]),
        (ARRAY_INITIALISED_SPIRV, [(constants::TYPE_ARRAY, 0), (constants::TYPE_SCALAR, 3)], vec![0; 4]),
    ] {
        let flat = spirv_flattened(&Bridge::new(), text, constants::STAGE_COMPUTE);
        let initialised: Vec<(u32, u32)> = flat
            .vars
            .iter()
            .filter(|var| var.initialised != NONE)
            .map(|var| (flat.types[usize::try_from(var.type_).unwrap_or(usize::MAX)].kind, var.initialised))
            .collect();
        assert_eq!(initialised, expected, "the variables initialised (type kind, initialiser), in order: {:?}", flat.vars);
        assert!(flat.vars.iter().all(|var| var.initialised == NONE || var.mode == constants::VAR_WORKGROUP), "only the workgroup variables are initialised");
        assert_eq!(flat.initialisers, words, "the initialisers' words");
    }
}

/// A tessellation control program (SPIR-V assembly) of a per-vertex vec4[3] output at location 0 decorated Invariant,
/// and a plain per-vertex output at location 1.
const ARRAYED_INVARIANT_SPIRV: &str = "
OpCapability Tessellation
OpMemoryModel Logical GLSL450
OpEntryPoint TessellationControl %main \"main\" %held %after %invocation
OpExecutionMode %main OutputVertices 3
OpDecorate %held Location 0
OpDecorate %held Invariant
OpDecorate %after Location 1
OpDecorate %invocation BuiltIn InvocationId
%void = OpTypeVoid
%function = OpTypeFunction %void
%float = OpTypeFloat 32
%vec4 = OpTypeVector %float 4
%uint = OpTypeInt 32 0
%int = OpTypeInt 32 1
%three = OpConstant %uint 3
%per_vertex = OpTypeArray %vec4 %three
%per_vertex_pointer = OpTypePointer Output %per_vertex
%held = OpVariable %per_vertex_pointer Output
%after = OpVariable %per_vertex_pointer Output
%int_pointer = OpTypePointer Input %int
%invocation = OpVariable %int_pointer Input
%vec4_pointer = OpTypePointer Output %vec4
%half = OpConstant %float 0.5
%value = OpConstantComposite %vec4 %half %half %half %half
%main = OpFunction %void None %function
%entry = OpLabel
%at = OpLoad %int %invocation
%held_at = OpAccessChain %vec4_pointer %held %at
OpStore %held_at %value
%after_at = OpAccessChain %vec4_pointer %after %at
OpStore %after_at %value
OpReturn
OpFunctionEnd
";

/// A geometry program (SPIR-V assembly) of an input at location 0, an output at location 0 decorated Invariant, and a
/// plain output at location 1: in Mesa's slots the input and the first output have the same number.
const INVARIANT_BESIDE_INPUT_SPIRV: &str = "
OpCapability Geometry
OpMemoryModel Logical GLSL450
OpEntryPoint Geometry %main \"main\" %taken %given %plain
OpExecutionMode %main InputPoints
OpExecutionMode %main Invocations 1
OpExecutionMode %main OutputPoints
OpExecutionMode %main OutputVertices 1
OpDecorate %taken Location 0
OpDecorate %given Location 0
OpDecorate %given Invariant
OpDecorate %plain Location 1
%void = OpTypeVoid
%function = OpTypeFunction %void
%float = OpTypeFloat 32
%vec4 = OpTypeVector %float 4
%uint = OpTypeInt 32 0
%one = OpConstant %uint 1
%per_vertex = OpTypeArray %vec4 %one
%in_pointer = OpTypePointer Input %per_vertex
%taken = OpVariable %in_pointer Input
%out_pointer = OpTypePointer Output %vec4
%given = OpVariable %out_pointer Output
%plain = OpVariable %out_pointer Output
%int = OpTypeInt 32 1
%zero = OpConstant %int 0
%vec4_in = OpTypePointer Input %vec4
%main = OpFunction %void None %function
%entry = OpLabel
%taken_at = OpAccessChain %vec4_in %taken %zero
%value = OpLoad %vec4 %taken_at
OpStore %given %value
OpStore %plain %value
OpEmitVertex
OpEndPrimitive
OpReturn
OpFunctionEnd
";

/// A vertex program (SPIR-V assembly) of a vec4[2] output at location 0 decorated Invariant beside a plain one.
///
/// The plain vec4 output is at location 2. A vertex program's outputs are not arrayed by stage, so the array is the
/// output's own and covers locations 0 and 1.
const ARRAY_INVARIANT_SPIRV: &str = "
OpCapability Shader
OpMemoryModel Logical GLSL450
OpEntryPoint Vertex %main \"main\" %pair %plain %position
OpDecorate %pair Location 0
OpDecorate %pair Invariant
OpDecorate %plain Location 2
OpDecorate %position BuiltIn Position
%void = OpTypeVoid
%function = OpTypeFunction %void
%float = OpTypeFloat 32
%vec4 = OpTypeVector %float 4
%uint = OpTypeInt 32 0
%int = OpTypeInt 32 1
%two = OpConstant %uint 2
%pairs = OpTypeArray %vec4 %two
%pair_pointer = OpTypePointer Output %pairs
%pair = OpVariable %pair_pointer Output
%vec4_pointer = OpTypePointer Output %vec4
%plain = OpVariable %vec4_pointer Output
%position = OpVariable %vec4_pointer Output
%zero = OpConstant %int 0
%one = OpConstant %int 1
%half = OpConstant %float 0.5
%value = OpConstantComposite %vec4 %half %half %half %half
%main = OpFunction %void None %function
%entry = OpLabel
%first = OpAccessChain %vec4_pointer %pair %zero
OpStore %first %value
%second = OpAccessChain %vec4_pointer %pair %one
OpStore %second %value
OpStore %plain %value
OpStore %position %value
OpReturn
OpFunctionEnd
";

/// Invariance is an output's alone and covers only its own slots (flat.h's `invariant`).
///
/// Of a vertex program, both
/// slots of the vec4[2] output at location 0 decorated Invariant are invariant (locations 0 and 1: 1 each) and the output
/// at location 2 is not (0): an array that is not arrayed by stage is the output's own type, and an Invariant decoration
/// covers the whole variable (SPIR-V 1.6 §3.20 Invariant; GLSL 4.50 §4.8.1); of a tessellation control
/// program, the per-vertex vec4[3] output at location 0 decorated Invariant is invariant (1) and the output at location 1
/// is not (0): the outer array of a tessellation control output indexes the vertices (Vulkan 1.3 "Shader Input and
/// Output Interfaces"), so the output covers one location, not three; of a geometry program, the input at location 0 is not invariant beside the invariant output
/// of that location, and the output at location 1 is not.
#[test]
fn invariance_covers_its_own_slots() {
    in_own_process("invariance_covers_its_own_slots", invariance_covers_its_own_slots_here);
}

/// The body of `invariance_covers_its_own_slots`, in its own process.
fn invariance_covers_its_own_slots_here() {
    let _alone = alone();
    let generic = |flat: &Flat| -> Vec<(u32, u32, u32)> {
        let mut found: Vec<(u32, u32, u32)> = flat
            .vars
            .iter()
            .filter(|var| (var.mode == constants::VAR_INPUT || var.mode == constants::VAR_OUTPUT) && var.builtin == constants::BUILTIN_NONE)
            .map(|var| (var.mode, var.location, var.invariant))
            .collect();
        found.sort_unstable();
        found
    };
    let flat = spirv_flattened(&Bridge::new(), ARRAY_INVARIANT_SPIRV, constants::STAGE_VERTEX);
    let expected = vec![(constants::VAR_OUTPUT, 0, 1), (constants::VAR_OUTPUT, 1, 1), (constants::VAR_OUTPUT, 2, 0)];
    assert_eq!(generic(&flat), expected, "the vertex program's (mode, location, invariant)");
    let flat = spirv_flattened(&Bridge::new(), ARRAYED_INVARIANT_SPIRV, constants::STAGE_TESS_CONTROL);
    let mut expected = vec![(constants::VAR_OUTPUT, 0, 1), (constants::VAR_OUTPUT, 1, 0)];
    expected.sort_unstable();
    assert_eq!(generic(&flat), expected, "the tessellation control program's (mode, location, invariant)");
    let flat = spirv_flattened(&Bridge::new(), INVARIANT_BESIDE_INPUT_SPIRV, constants::STAGE_GEOMETRY);
    let mut expected = vec![(constants::VAR_INPUT, 0, 0), (constants::VAR_OUTPUT, 0, 1), (constants::VAR_OUTPUT, 1, 0)];
    expected.sort_unstable();
    assert_eq!(generic(&flat), expected, "the geometry program's (mode, location, invariant)");
}

/// What a vertex program st/mesa hands over streams (operations.c's wc_streaming), by what it captures beside a generic
/// output: the position is streamed as the position; the point size at the first location no output takes, where the
/// program then writes it; the layer, and the point size where every location is taken, are streamed elsewhere, and no
/// output is listed. Whatever it streams, the position, made exactly, is invariant and no generic output is.
#[test]
fn what_a_program_handed_over_streams() {
    in_own_process("what_a_program_handed_over_streams", what_a_program_handed_over_streams_here);
}

/// The body of `what_a_program_handed_over_streams`, in its own process.
fn what_a_program_handed_over_streams_here() {
    let _alone = alone();
    let bridge = Bridge::new();
    let generic = StreamOutput { buffer: 1, offset: 8, location: 1, position: false, first_component: 1, components: 2 };
    let position = StreamOutput { buffer: 0, offset: 4, location: 0, position: true, first_component: 0, components: 4 };
    let point_size = StreamOutput { buffer: 0, offset: 4, location: 2, position: false, first_component: 0, components: 1 };
    let written = |generics: u32| (0..generics).map(|location| (constants::BUILTIN_NONE, location, 0)).collect::<Vec<_>>();
    let stated: [(u32, &str, Option<Vec<StreamOutput>>, Vec<(u32, u32, u32)>); 5] = [
        (0, "the position", Some(vec![generic.clone(), position]), written(2)),
        (1, "the layer", None, written(2)),
        (2, "the point size", Some(vec![generic.clone(), point_size.clone()]), written(3)),
        (3, "the point size with no location left", None, written(32)),
        (4, "the point size before the other output", Some(vec![point_size, generic]), written(3)),
    ];
    for (what, name, streamed, generics) in stated {
        #[expect(unsafe_code, reason = "operations.c: wc_streaming gives a vertex nir_shader of its own making up to its caller, or null")]
        // SAFETY: the program is a vertex one, made for this call and owned by nothing else.
        let received = unsafe { ReceivedVertex::taking(wc_streaming(what)) };
        let form = bridge.received_vertex_prepare(received.expect("a program"));
        assert_eq!((form.streams_elsewhere, form.streamed), (streamed.is_none(), streamed.unwrap_or_default()), "{name}: whether it is streamed elsewhere, and the outputs streamed");
        assert_eq!(form.strides, [20, 16, 0, 0], "{name}: each buffer's bytes a vertex");
        let variant = bridge.prepared_vertex_variant(&form.shader.expect("the program prepared"), settings(), &[], &[]);
        let flat = bridge.variant_flatten(variant.shader.expect("its variant"), 0).expect("its flat form");
        let mut outputs: Vec<(u32, u32, u32)> = flat.vars.iter().filter(|var| var.mode == constants::VAR_OUTPUT).map(|var| (var.builtin, var.location, var.invariant)).collect();
        outputs.sort_unstable();
        let mut expected = generics;
        expected.extend([(constants::BUILTIN_POSITION, 0, 1), (constants::BUILTIN_POINT_SIZE, 0, 0), (constants::BUILTIN_LAYER, 0, 0)]);
        expected.sort_unstable();
        assert_eq!(outputs, expected, "{name}: the outputs' (built-in, location, invariant)");
    }
    assert!(!leaks(), "memory left by the programs handed over");
}

/// The refusal of allocations a test asks for (bridge.c's wc_refuse_allocation): a count k refuses the k-th allocation
/// from then (0 the next) and no other, a negative count none (of 4 in turn: 0, 1, 2, 3, then 4: none); and the steps
/// the bridge refuses for programs only the OpenGL driver's own NIR is (squares of a geometry program whose emits are
/// counted; the pass-through programs of a vertex program writing an output at an offset known only when run) give no
/// program back (1 each) and leave no memory nothing reaches; squares of a geometry program of points writing an output at
/// an offset known only when run are refused (1), and of the same program writing at a constant offset made (1).
#[test]
fn refusals_are_right() {
    in_own_process("refusals_are_right", refusals_are_right_here);
}

/// The body of `refusals_are_right`, in its own process.
fn refusals_are_right_here() {
    let _alone = alone();
    let mut facts = vec![u32::MAX; ROOM];
    #[expect(unsafe_code, reason = "operations.c: wc_refusal_facts writes at most `room` numbers into `out`, which holds that many")]
    // SAFETY: `facts` holds ROOM numbers and is not read until the call returns.
    let written = unsafe { wc_refusal_facts(facts.as_mut_ptr(), u32::try_from(ROOM).unwrap_or(0)) };
    facts.truncate(usize::try_from(written).unwrap_or(0));
    assert_eq!(facts, [0, 1, 2, 3, 4, 1, 1, 1, 1], "the allocation refused for counts 0 to 3 and none, then the driver's refused steps, then squares refused at a run-time offset and made at a constant one");
    assert!(!leaks(), "memory left by the refused steps");
}
