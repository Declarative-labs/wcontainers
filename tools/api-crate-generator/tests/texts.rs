//! What the written crates tell their reader, in the words stated here: what wrote each file, and what no compiler reads.
//!
//! The generator names each such text once, and its own tests name the constant: a wrong word there would pass them all.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

/// Runs the generator's `command` on `inputs`, and returns the text of each file it writes, by its path under crates/.
fn written(test: &str, command: &str, inputs: &[String]) -> BTreeMap<String, String> {
    let out = std::env::temp_dir().join(format!("gac-texts-{test}-{command}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg(command).args(inputs).arg(&out).stdout(Stdio::null()).stderr(Stdio::null()).status().expect("the generator runs");
    let crates = out.join("crates");
    let (mut texts, mut pending) = (BTreeMap::new(), vec![crates.clone()]);
    while let Some(path) = pending.pop() {
        if let Ok(entries) = std::fs::read_dir(&path) {
            pending.extend(entries.flatten().map(|entry| entry.path()));
        } else if let (Ok(text), Ok(name)) = (std::fs::read_to_string(&path), path.strip_prefix(&crates)) {
            texts.insert(name.to_string_lossy().into_owned(), text);
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.success(), "the generator fails: {run}");
    texts
}

fn variable(name: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| panic!("{name} must be set"))
}

/// Mesa's headers the generator reads Gallium from, in the order its command takes them, after the pointers in scope.
fn gallium_inputs() -> Vec<String> {
    let headers = ["source/src/compiler/shader_enums.h", "build/src/util/format/u_format_gen.h", "source/src/util/format/u_formats.h", "source/src/util/blend.h", "source/src/util/box.h", "source/src/gallium/include/pipe/p_defines.h", "source/src/gallium/include/pipe/p_state.h", "source/src/gallium/include/pipe/p_screen.h", "source/src/gallium/include/pipe/p_context.h", "source/src/gallium/auxiliary/util/u_transfer_helper.h"];
    let mesa = variable("GAC_MESA");
    let in_scope = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join("gallium").join("in-scope.txt");
    [in_scope].into_iter().chain(headers.iter().map(|header| Path::new(&mesa).join(header))).map(|path| path.to_string_lossy().into_owned()).collect()
}

fn bridge_inputs() -> Vec<String> {
    let bridge = Path::new(&variable("GAC_TREE")).join("crates/mesa-compiler/implementation/direct/bridge");
    ["flat.h", "bridge.h"].map(|header| bridge.join(header).to_string_lossy().into_owned()).to_vec()
}

/// The first line of the written files of each command: the text alone, whatever marks its language comments by.
const WRITTEN_BY: [(&str, &[&str]); 4] = [
    ("generate", &["Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand."]),
    (
        "khronos",
        &[
            "Written by tools/api-crate-generator from Khronos's gl.xml (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.",
            "Written by tools/api-crate-generator from Khronos's egl.xml (and ANGLE's gl_angle_ext.xml for ANGLE's extensions), pinned in src/khronos/write.rs. Do not edit.",
            "Written by tools/api-crate-generator from Khronos's gl.xml and egl.xml, pinned in src/khronos/write.rs, and the template templates/khronos/fake-egl.c. Do not edit.",
        ],
    ),
    ("mesa-compiler", &["Written by tools/api-crate-generator from the Mesa compiler bridge's bridge.h and flat.h (crates/mesa-compiler/implementation/direct/bridge). Do not edit."]),
    (
        "gallium",
        &[
            "Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers (p_defines.h, p_state.h, p_screen.h, p_context.h, u_transfer_helper.h; blend.h, shader_enums.h, u_formats.h and the build's u_format_gen.h for the values) and the plan in src/gallium.rs. Do not edit.",
            "Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.",
        ],
    ),
];

#[test]
#[ignore = "needs GAC_WINMD, GAC_KHRONOS, GAC_MESA and GAC_TREE"]
fn each_written_file_says_what_wrote_it() {
    let khronos: Vec<String> = variable("GAC_KHRONOS").lines().map(str::to_string).collect();
    let inputs = [vec![variable("GAC_WINMD"), "direct3d-glue".to_string()], khronos, bridge_inputs(), gallium_inputs()];
    for ((command, stated), inputs) in WRITTEN_BY.into_iter().zip(inputs) {
        let texts = written("head", command, &inputs);
        // (The tests' own files and the build scripts of the Direct3D set say what they do in its place.)
        let says_otherwise = |path: &str| command == "generate" && (path.ends_with("/build.rs") || path.contains("/tests/"));
        let heads: BTreeMap<&str, &str> = texts.iter().filter(|(path, _)| [".rs", ".c", ".h"].iter().any(|end| path.ends_with(end)) && !says_otherwise(path)).map(|(path, text)| (path.as_str(), text.lines().next().unwrap_or_default())).collect();
        let bare = |head: &'_ str| head.trim_start_matches(['/', '!', '*', ' ']).trim_end_matches([' ', '*', '/']).to_string();
        let otherwise: Vec<(&&str, &&str)> = heads.iter().filter(|(_, head)| !stated.contains(&bare(head).as_str())).collect();
        assert!(otherwise.is_empty(), "{command}: {otherwise:?}");
        assert_eq!(heads.values().map(|head| bare(head)).collect::<BTreeSet<_>>(), stated.iter().map(|text| (*text).to_string()).collect(), "{command}");
    }
}

#[test]
#[ignore = "needs GAC_MESA"]
fn galliums_interface_names_each_kind_of_object() {
    let texts = written("kinds", "gallium", &gallium_inputs());
    let interface = &texts["gallium/interface.rs"];
    let kinds: Vec<&str> = interface.lines().filter_map(|line| line.strip_prefix("    type ")?.split([':', ';']).next()).collect();
    assert_eq!(
        kinds,
        [
            "Compiler", "Context", "Resource", "Fence", "Blend", "DepthStencilAlpha", "Rasterizer", "Sampler", "VertexElements", "VertexShader", "FragmentShader", "GeometryShader", "TessControlShader", "TessEvaluationShader", "ComputeShader", "SamplerView", "StreamOutputTarget", "Query",
            "ActiveQuery", "EndOnlyQuery", "Mapping", "Screen"
        ]
    );
    // Each program is of the screen's own compiler, by its stage.
    let programs: Vec<&str> = interface.split("<<Self::Screen as Gallium>::Compiler as wcontainers_mesa_compiler::MesaCompiler>::Received").skip(1).filter_map(|rest| rest.split(',').next()).collect();
    assert_eq!(programs, ["Compute", "Fragment", "Geometry", "TessControl", "TessEvaluation", "Vertex"]);
    let unions = interface.lines().filter(|line| line.starts_with("/// Mesa's `union ") && line.ends_with(" A union in C: the glue fills the one member the structure around it selects, the others zero.")).count();
    assert_eq!((unions, interface.matches("/// Mesa's `union ").count()), (4, 4), "each union says who fills it");
}

#[test]
#[ignore = "needs GAC_MESA"]
fn galliums_c_takes_in_the_header_written_beside_it() {
    let texts = written("header", "gallium", &gallium_inputs());
    let direct = |file: &str| &texts[&["gallium/implementation/direct/", file].concat()];
    assert!(!direct("flat.h").is_empty());
    for file in ["flat.c", "serve.c"] {
        assert_eq!(direct(file).matches("#include \"flat.h\"\n").count(), 1, "{file}");
    }
}

/// Checks that each copy from Mesa's structures is declared, defined once and used, and that C calls no other.
#[test]
#[ignore = "needs GAC_MESA"]
fn galliums_c_calls_the_copies_it_declares() {
    let texts = written("copies", "gallium", &gallium_inputs());
    let direct = |file: &str| texts[&["gallium/implementation/direct/", file].concat()].as_str();
    let copy = |word: &str| word.starts_with("wc_flat_") && word.ends_with("_from");
    let named = |text: &str| -> Vec<String> { text.split(|letter: char| !letter.is_ascii_alphanumeric() && letter != '_' && letter != '.').filter(|word| copy(word)).map(str::to_string).collect() };
    let lines = |file: &str, end: &str| named(&direct(file).lines().filter(|line| line.starts_with("void ") && line.ends_with(end)).collect::<Vec<_>>().join("\n"));
    let defined = lines("flat.c", ")");
    assert!(defined.contains(&"wc_flat_pipe_blit_info_from".to_string()), "{defined:?}");
    assert_eq!([lines("flat.h", ");"), lines("flat.c", ");")], [defined.clone(), defined.clone()]);
    let used: BTreeSet<String> = named(direct("serve.c")).into_iter().chain(named(direct("caller.c"))).collect();
    assert_eq!(used, defined.into_iter().collect());
}

/// Checks that each function is set where Mesa's header declares it, and that each key flat.c asks is given once.
#[test]
#[ignore = "needs GAC_MESA"]
fn galliums_c_sets_each_pointer_of_its_own_structure() {
    let texts = written("pointers", "gallium", &gallium_inputs());
    let direct = |file: &str| texts[&["gallium/implementation/direct/", file].concat()].as_str();
    let header = |name: &str| std::fs::read_to_string(Path::new(&variable("GAC_MESA")).join("source/src/gallium").join(name)).expect("Mesa's header");
    for (set, declared, one) in [("    screen->", "include/pipe/p_screen.h", "get_name"), ("    pipe->", "include/pipe/p_context.h", "draw_vbo"), ("    .", "auxiliary/util/u_transfer_helper.h", "transfer_map")] {
        let text = header(declared);
        let named: Vec<&str> = direct("serve.c").lines().filter_map(|line| line.strip_prefix(set)?.split_once(" = wc_")).map(|(name, _)| name).collect();
        assert!(named.contains(&one), "{declared}: {named:?}");
        // (`draw_vbo` alone is declared by the name of its type.)
        let elsewhere = |name: &&&str| !text.contains(&format!("(*{name})(")) && !text.contains(&format!("_func {name};"));
        assert_eq!(named.iter().filter(elsewhere).collect::<Vec<_>>(), Vec::<&&str>::new(), "{declared}");
    }
    // Mesa's own functions are the context's, and each header they are declared in is included.
    let lent = "    pipe->get_sample_position = u_default_get_sample_position;\n    pipe->texture_map = u_transfer_helper_transfer_map;\n    pipe->texture_unmap = u_transfer_helper_transfer_unmap;\n    pipe->transfer_flush_region = u_transfer_helper_transfer_flush_region;\n";
    assert!(direct("serve.c").contains(lent) && direct("serve.c").contains("#include \"util/u_sample_positions.h\"\n#include \"util/u_transfer_helper.h\"\n"), "Mesa's own functions");
    assert!(direct("serve.rs").contains("ObjectKind::Context => {}\n"), "a kind no counted map holds");
    let includes: Vec<&str> = direct("serve.c").lines().filter(|line| line.starts_with("#include")).collect();
    assert_eq!(includes.len(), includes.iter().collect::<BTreeSet<_>>().len(), "{includes:?}");
    let keys = |file: &str, end: &str| -> Vec<String> { direct(file).lines().filter(|line| line.ends_with(end)).filter_map(|line| line.strip_prefix("uintptr_t wc_key_of_")?.split_once('(')).map(|(kind, _)| kind.to_string()).collect() };
    assert_eq!([keys("flat.h", ");"), keys("serve.c", ")")], [["resource", "stream_output_target"], ["resource", "stream_output_target"]]);
    // What a context makes is let go of before the contexts, and what the screen makes after them.
    let held: Vec<&str> = direct("serve.rs").split_once("pub struct Served<").and_then(|(_, rest)| rest.split_once("\n}\n")).map(|(fields, _)| fields.lines().filter_map(|line| line.trim().strip_prefix("pub ")?.split(':').next()).collect()).unwrap_or_default();
    let last: Vec<&str> = held.iter().copied().skip_while(|name| *name != "sampler_views").collect();
    assert_eq!(last, ["sampler_views", "stream_output_targets", "contexts", "resources", "fences", "screen", "table"]);
    assert!(direct("serve.rs").contains("if [values::ResetStatus::PIPE_NO_RESET, values::ResetStatus::PIPE_GUILTY_CONTEXT_RESET, values::ResetStatus::PIPE_INNOCENT_CONTEXT_RESET].contains(&answer)"), "a status of the header's is read by its names");
}

/// EGL 1.5, 3.7.1: "If `config` is not a valid EGLConfig [...] an EGL_BAD_CONFIG error is generated"; 3.2: EGL_BAD_DISPLAY for a display.
#[test]
#[ignore = "needs GAC_KHRONOS"]
fn each_handle_not_held_is_refused_by_its_own_error() {
    let inputs: Vec<String> = variable("GAC_KHRONOS").lines().map(str::to_string).collect();
    let texts = written("refusals", "khronos", &inputs);
    let calls = &texts["egl/implementation/direct/calls.rs"];
    let created = calls.split_once("    fn create_context(").and_then(|(_, rest)| rest.split_once("\n    }\n")).map(|(body, _)| body).unwrap_or_default();
    for (kind, error) in [("display_address(dpy_handle)", "BAD_DISPLAY"), ("config_address(config_handle, dpy)", "BAD_CONFIG")] {
        assert!(created.contains(&format!("self.{kind} else {{ runtime::refuse(constants::{error});")), "{created}");
    }
    // A wait of the suite ends at once: a fence whose commands are never flushed is never signaled.
    let waits: Vec<&str> = texts["opengl-es/conformance/suite.rs"].lines().filter(|line| line.contains(".client_wait_sync(fence, pick(")).map(str::trim).collect();
    assert_eq!(waits, ["let _ = gl.client_wait_sync(fence, pick(&WORDS, seed.wrapping_add(1)), 0);"]);
}

/// `D3D12_COMMAND_SIGNATURE_DESC`: "`NumArgumentDescs`: Specifies the number of arguments in the command signature" (d3d12.h's page).
#[test]
#[ignore = "needs GAC_WINMD"]
fn a_list_counted_by_a_field_of_its_structure_is_its_own_length() {
    let texts = written("counted", "generate", &[variable("GAC_WINMD"), "direct3d-glue".to_string()]);
    let structures = &texts["direct3d-12/structures.rs"];
    let fields: Vec<&str> = structures.split_once("pub struct CommandSignatureDesc {").and_then(|(_, rest)| rest.split_once('}')).map(|(fields, _)| fields.lines().filter_map(|line| line.trim().strip_prefix("pub ")).collect()).unwrap_or_default();
    assert_eq!(fields, ["byte_stride: u32,", "argument_descs: Vec<crate::structures::IndirectArgumentDesc>,", "node_mask: u32,"]);
}
