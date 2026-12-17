//! What the generator writes for the Direct3D set (`direct3d-glue`) is, byte for byte, what the repository keeps in
//! crates/, the crates every suite runs on, the mapping rule it states is the repository's MAPPING.md, and the report it
//! prints (each method's mapping, every count and every line refused or left out) is the one kept beside this test. It needs
//! `GAC_WINMD` (the pinned metadata) and `GAC_TREE` (the repository's root), so it is ignored unless asked for
//! (`--include-ignored`), and fails when asked for without them: it never passes having checked nothing. It is the
//! mutation run's oracle for the generator: any change of what it writes is seen.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The report the generator prints for the Direct3D set, kept in the tree (relative to its root) for review.
const DIRECT3D_REPORT: &str = "tools/api-crate-generator/tests/report-direct3d-glue.txt";
/// The report the generator prints for OpenGL ES and EGL, kept in the tree for review.
const KHRONOS_REPORT: &str = "tools/api-crate-generator/tests/report-khronos.txt";
/// The stand-in OpenGL ES and EGL library the generator writes for the Khronos fuzz (fuzz-khronos.sh), kept in the tree
/// for review.
const KHRONOS_FAKE: &str = "tools/api-crate-generator/tests/fake-egl-opengl-es.c";
/// The report the generator prints for the Mesa compiler, kept in the tree for review.
const MESA_COMPILER_REPORT: &str = "tools/api-crate-generator/tests/report-mesa-compiler.txt";
/// The files the generator writes for the Mesa compiler, under crates/mesa-compiler; the rest of that crate is hand-written.
const MESA_COMPILER_FILES: [&str; 5] = ["Cargo.toml", "constants.rs", "implementation/direct/Cargo.toml", "implementation/direct/implementation.rs", "interface.rs"];

/// The reports the generator prints for Gallium: its written crate's, its plan's and its census's, kept in the tree for review.
const GALLIUM_REPORTS: [(&str, &str); 3] = [
    ("gallium", "tools/api-crate-generator/tests/report-gallium.txt"),
    ("gallium-plan", "tools/api-crate-generator/tests/report-gallium-plan.txt"),
    ("gallium-census", "tools/api-crate-generator/tests/report-gallium-census.txt"),
];
/// Mesa's headers the Gallium set reads, relative to the folder fetch-mesa.sh fills, in the order the generator takes them.
const GALLIUM_HEADERS: [&str; 10] = [
    "source/src/compiler/shader_enums.h",
    "build/src/util/format/u_format_gen.h",
    "source/src/util/format/u_formats.h",
    "source/src/util/blend.h",
    "source/src/util/box.h",
    "source/src/gallium/include/pipe/p_defines.h",
    "source/src/gallium/include/pipe/p_state.h",
    "source/src/gallium/include/pipe/p_screen.h",
    "source/src/gallium/include/pipe/p_context.h",
    "source/src/gallium/auxiliary/util/u_transfer_helper.h",
];

/// The C file of compile-time assertions `layout-check` writes for the Direct3D set, kept in the tree: check-layout.sh
/// compiles it against MinGW's headers for 64-bit Windows, which share no code with the generator, and every assertion
/// holds there.
const LAYOUT_CHECK: &str = "tools/api-crate-generator/tests/layout-direct3d-glue.c";
/// The records MinGW's headers do not declare, one per line, which that file leaves out.
const LAYOUT_LEFT_OUT: &str = "tools/api-crate-generator/tests/layout-left-out.txt";

/// The first line of the report's section that `once-check` prints too, and the start of its last line.
const ONCE_CHECK_SECTION: (&str, &str) = ("OTHER PARTY (", "ASKED ONCE (text, cross-check)");

/// The API folders the set writes.
const FOLDERS: [&str; 5] = ["component-object-model", "direct3d-common", "directx-graphics-infrastructure", "direct3d-11", "direct3d-12"];

/// Every file under `root`, relative to it, leaving out the hand-written fronts (`implementation/translated`).
fn files(root: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    let mut pending = vec![root.to_path_buf()];
    while let Some(folder) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                if !path.ends_with("implementation/translated") {
                    pending.push(path);
                }
            } else if let Ok(relative) = path.strip_prefix(root) {
                found.push(relative.to_path_buf());
            }
        }
    }
    found.sort();
    found
}

#[test]
#[ignore = "needs GAC_WINMD and GAC_TREE"]
fn written_equals_the_tree() {
    let (Some(winmd), Some(tree)) = (std::env::var_os("GAC_WINMD"), std::env::var_os("GAC_TREE")) else {
        panic!("GAC_WINMD (the pinned metadata) and GAC_TREE (the repository's root) must be set");
    };
    let out = std::env::temp_dir().join(format!("gac-written-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator"))
        .arg("generate")
        .arg(&winmd)
        .arg("direct3d-glue")
        .arg(&out)
        .stderr(Stdio::null())
        .output()
        .expect("the generator runs");
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let mut differing = Vec::new();
    if std::fs::read(Path::new(&tree).join(DIRECT3D_REPORT)).ok().as_ref() != Some(&run.stdout) {
        differing.push(format!("the report ({DIRECT3D_REPORT})"));
    }
    for folder in FOLDERS {
        let written_root = out.join("crates").join(folder);
        let kept_root = Path::new(&tree).join("crates").join(folder);
        let written = files(&written_root);
        let kept = files(&kept_root);
        if written != kept {
            differing.push(format!("{folder}: the files differ ({} written, {} kept)", written.len(), kept.len()));
            continue;
        }
        for file in written {
            if std::fs::read(written_root.join(&file)).ok() != std::fs::read(kept_root.join(&file)).ok() {
                differing.push(format!("{folder}/{}", file.display()));
            }
        }
    }
    // The mapping rule as the generator states it (src/mapping.rs), which the owner reviews as the tree's MAPPING.md.
    let kept_mapping = Path::new(&tree).join("tools").join("api-crate-generator").join("MAPPING.md");
    if std::fs::read(out.join("MAPPING.md")).ok() != std::fs::read(&kept_mapping).ok() {
        differing.push("MAPPING.md".to_string());
    }
    // `once-check` on the written crates prints the report's section it shares with `generate`.
    let once = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("once-check").arg(&winmd).arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let report = String::from_utf8_lossy(&run.stdout);
    let section: String = report
        .lines()
        .skip_while(|line| !line.starts_with(ONCE_CHECK_SECTION.0))
        .take_while(|line| !line.starts_with(ONCE_CHECK_SECTION.1))
        .chain(report.lines().filter(|line| line.starts_with(ONCE_CHECK_SECTION.1)))
        .map(|line| format!("{line}\n"))
        .collect();
    if !once.status.success() || String::from_utf8_lossy(&once.stdout) != section + "\n" {
        differing.push(format!("once-check ({})", once.status));
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(differing.is_empty(), "written differently from the tree: {differing:?}");
}

/// Checks that `layout-check` writes, for the Direct3D set less the records MinGW's headers lack, the kept file.
///
/// It needs `GAC_WINMD` and `GAC_TREE`, and fails when asked for without them.
#[test]
#[ignore = "needs GAC_WINMD and GAC_TREE"]
fn layout_check_equals_the_kept_file() {
    let (Some(winmd), Some(tree)) = (std::env::var_os("GAC_WINMD"), std::env::var_os("GAC_TREE")) else {
        panic!("GAC_WINMD (the pinned metadata) and GAC_TREE (the repository's root) must be set");
    };
    let left_out = std::fs::read_to_string(Path::new(&tree).join(LAYOUT_LEFT_OUT)).expect("the kept list of records left out");
    let kept = std::fs::read_to_string(Path::new(&tree).join(LAYOUT_CHECK)).expect("the kept layout check");
    let out = std::env::temp_dir().join(format!("gac-layout-{}.c", std::process::id()));
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator"))
        .arg("layout-check")
        .arg(&winmd)
        .arg("direct3d-glue")
        .arg(&out)
        .args(left_out.lines())
        .stderr(Stdio::null())
        .output()
        .expect("the generator runs");
    let written = std::fs::read_to_string(&out);
    let _ = std::fs::remove_file(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let assertions = kept.lines().filter(|line| line.starts_with("_Static_assert(")).count();
    assert_eq!(String::from_utf8_lossy(&run.stdout), format!("LAYOUT CHECK: {assertions} assertions written to {}\n", out.display()));
    assert!(written.is_ok_and(|written| written == kept), "the layout check differs from {LAYOUT_CHECK}");
}

/// Checks a sample of the `names` modules' texts against Microsoft's documentation, typed here.
///
/// Each module holds the texts the documentation gives its methods (`Interface::Method`) and exports, and each kind as
/// `alias::Kind`, each by its constant. The recorders, the suites and the tests that name these constants cannot see a
/// wrong text, since they share it. It needs `GAC_WINMD`, and fails when asked for without it.
#[test]
#[ignore = "needs GAC_WINMD"]
fn the_names_are_the_documented_texts() {
    let Some(winmd) = std::env::var_os("GAC_WINMD") else {
        panic!("GAC_WINMD (the pinned metadata) must be set");
    };
    let out = std::env::temp_dir().join(format!("gac-names-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let status = Command::new(env!("CARGO_BIN_EXE_api-crate-generator"))
        .arg("generate")
        .arg(&winmd)
        .arg("direct3d-glue")
        .arg(&out)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .expect("the generator runs");
    assert!(status.success(), "the generator fails: {status}");
    let read = |folder: &str| {
        let text = std::fs::read_to_string(out.join("crates").join(folder).join("names.rs")).unwrap_or_default();
        text.split_whitespace().collect::<Vec<_>>().join(" ")
    };
    let wanted = [
        ("direct3d-11", "ID3D11_DEVICE_CREATE_BUFFER", "ID3D11Device::CreateBuffer"),
        ("direct3d-11", "ID3D11_DEVICE_CREATE_TEXTURE_2D", "ID3D11Device::CreateTexture2D"),
        ("direct3d-11", "ID3D11_DEVICE_CONTEXT_IA_SET_VERTEX_BUFFERS", "ID3D11DeviceContext::IASetVertexBuffers"),
        ("direct3d-11", "ID3D11_DEVICE_CHILD_GET_DEVICE", "ID3D11DeviceChild::GetDevice"),
        ("direct3d-11", "D3D11_CREATE_DEVICE", "D3D11CreateDevice"),
        ("direct3d-11", "TEXTURE_2D_KIND", "direct3d_11::Texture2D"),
        ("directx-graphics-infrastructure", "IDXGI_FACTORY6_ENUM_ADAPTER_BY_GPU_PREFERENCE", "IDXGIFactory6::EnumAdapterByGpuPreference"),
        ("directx-graphics-infrastructure", "CREATE_DXGI_FACTORY2", "CreateDXGIFactory2"),
        ("directx-graphics-infrastructure", "RESOURCE_KIND", "directx_graphics_infrastructure::Resource"),
        ("direct3d-common", "ID3D_BLOB_GET_BUFFER_SIZE", "ID3DBlob::GetBufferSize"),
        ("direct3d-12", "ID3D12_DEVICE_CREATE_COMMAND_QUEUE", "ID3D12Device::CreateCommandQueue"),
        ("direct3d-12", "D3D12_CREATE_DEVICE", "D3D12CreateDevice"),
    ];
    let missing: Vec<String> = wanted
        .iter()
        .filter(|(folder, name, text)| !read(folder).contains(&format!("pub const {name}: &str = \"{text}\";")))
        .map(|(folder, name, text)| format!("{folder}: {name} = {text}"))
        .collect();
    let _ = std::fs::remove_dir_all(&out);
    assert!(missing.is_empty(), "not in the names modules: {missing:?}");
}

/// Checks that every file the generator writes for OpenGL ES and EGL (`khronos`), its manifests too, is the tree's, and
/// its report the one kept beside this test.
///
/// The tree's are crates/egl and crates/opengl-es, but the hand-written browser implementation (`implementation/webgl`).
/// It needs `GAC_KHRONOS` (the three pinned registries fetch-registries.sh prints, one per line) and `GAC_TREE`, and fails when
/// asked for without them.
#[test]
#[ignore = "needs GAC_KHRONOS and GAC_TREE"]
fn khronos_written_equals_the_tree() {
    let (Some(registries), Some(tree)) = (std::env::var_os("GAC_KHRONOS"), std::env::var_os("GAC_TREE")) else {
        panic!("GAC_KHRONOS (the pinned registries, one per line) and GAC_TREE (the repository's root) must be set");
    };
    let registries: Vec<String> = registries.to_string_lossy().lines().map(str::to_string).collect();
    let out = std::env::temp_dir().join(format!("gac-khronos-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator"))
        .arg("khronos")
        .args(&registries)
        .arg(&out)
        .stderr(Stdio::null())
        .output()
        .expect("the generator runs");
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let written_files = |root: &Path| -> Vec<PathBuf> { files(root).into_iter().filter(|file| !file.starts_with("implementation/webgl")).collect() };
    let mut differing = Vec::new();
    if std::fs::read(Path::new(&tree).join(KHRONOS_REPORT)).ok().as_ref() != Some(&run.stdout) {
        differing.push(format!("the report ({KHRONOS_REPORT})"));
    }
    if std::fs::read(out.join("fakes").join("opengl-es").join("fake_egl.c")).ok() != std::fs::read(Path::new(&tree).join(KHRONOS_FAKE)).ok() {
        differing.push(format!("the stand-in library ({KHRONOS_FAKE})"));
    }
    let mut compared = 0;
    for folder in ["egl", "opengl-es"] {
        let written_root = out.join("crates").join(folder);
        let kept_root = Path::new(&tree).join("crates").join(folder);
        let written = written_files(&written_root);
        if written != written_files(&kept_root) {
            differing.push(format!("{folder}: the files differ"));
            continue;
        }
        for file in written {
            compared += 1;
            if std::fs::read(written_root.join(&file)).ok() != std::fs::read(kept_root.join(&file)).ok() {
                differing.push(format!("{folder}/{}", file.display()));
            }
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(compared > 0, "no file written");
    assert!(differing.is_empty(), "written differently from the tree: {differing:?}");
}

/// Checks the Mesa compiler's written files and report against the tree.
///
/// What the generator writes from the tree's bridge headers (bridge.h and flat.h) is, byte for byte, the tree's
/// crates/mesa-compiler files it writes, and the report it prints is the one kept beside this test. It needs `GAC_TREE`, and fails when asked for without it.
#[test]
#[ignore = "needs GAC_TREE"]
fn mesa_compiler_written_equals_the_tree() {
    let Some(tree) = std::env::var_os("GAC_TREE") else {
        panic!("GAC_TREE (the repository's root) must be set");
    };
    let kept_root = Path::new(&tree).join("crates").join("mesa-compiler");
    let bridge = kept_root.join("implementation").join("direct").join("bridge");
    let out = std::env::temp_dir().join(format!("gac-mesa-compiler-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator"))
        .arg("mesa-compiler")
        .arg(bridge.join("flat.h"))
        .arg(bridge.join("bridge.h"))
        .arg(&out)
        .stderr(Stdio::null())
        .output()
        .expect("the generator runs");
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let written_root = out.join("crates").join("mesa-compiler");
    let mut differing = Vec::new();
    if std::fs::read(Path::new(&tree).join(MESA_COMPILER_REPORT)).ok().as_ref() != Some(&run.stdout) {
        differing.push(format!("the report ({MESA_COMPILER_REPORT})"));
    }
    let written = files(&written_root);
    if written != MESA_COMPILER_FILES.map(PathBuf::from) {
        differing.push(format!("the files written: {written:?}"));
    }
    for file in written {
        if std::fs::read(written_root.join(&file)).ok() != std::fs::read(kept_root.join(&file)).ok() {
            differing.push(format!("mesa-compiler/{}", file.display()));
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(differing.is_empty(), "written differently from the tree: {differing:?}");
}

/// Checks Gallium's written crate and its three reports against the tree.
///
/// What the generator writes from Mesa's pinned headers is, byte for byte, every file of the tree's crates/gallium, and
/// the reports it prints for the crate, the plan and the census are the ones kept beside this test. It needs `GAC_MESA`
/// (the folder fetch-mesa.sh prints) and `GAC_TREE`, and fails when asked for without them.
#[test]
#[ignore = "needs GAC_MESA and GAC_TREE"]
fn gallium_written_equals_the_tree() {
    let (Some(mesa), Some(tree)) = (std::env::var_os("GAC_MESA"), std::env::var_os("GAC_TREE")) else {
        panic!("GAC_MESA (the pinned Mesa inputs) and GAC_TREE (the repository's root) must be set");
    };
    let in_scope = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join("gallium").join("in-scope.txt");
    let headers: Vec<PathBuf> = GALLIUM_HEADERS.iter().map(|header| Path::new(&mesa).join(header)).collect();
    let out = std::env::temp_dir().join(format!("gac-gallium-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let mut differing = Vec::new();
    for (command, kept) in GALLIUM_REPORTS {
        let mut run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator"));
        run.arg(command);
        if command != "gallium-census" {
            run.arg(&in_scope);
        }
        run.args(&headers);
        if command == "gallium" {
            run.arg(&out);
        }
        let run = run.stderr(Stdio::null()).output().expect("the generator runs");
        assert!(run.status.success(), "the generator's {command} fails: {}", run.status);
        if std::fs::read(Path::new(&tree).join(kept)).ok().as_ref() != Some(&run.stdout) {
            differing.push(format!("the {command} report ({kept})"));
        }
    }
    let written_root = out.join("crates").join("gallium");
    let kept_root = Path::new(&tree).join("crates").join("gallium");
    let written = files(&written_root);
    if written != files(&kept_root) {
        differing.push(format!("the files differ ({} written)", written.len()));
    }
    for file in &written {
        if std::fs::read(written_root.join(file)).ok() != std::fs::read(kept_root.join(file)).ok() {
            differing.push(format!("gallium/{}", file.display()));
        }
    }
    let _ = std::fs::remove_dir_all(&out);
    assert!(!written.is_empty(), "no file written");
    assert!(differing.is_empty(), "written differently from the tree: {differing:?}");
}

/// Checks the sets a run may name: an unknown one fails with the list of the known, and a trait-layer set writes each
/// API's traits but no direct crate.
///
/// It needs `GAC_WINMD`, and fails when asked for without it.
#[test]
#[ignore = "needs GAC_WINMD"]
fn a_set_is_known_and_a_trait_layer_writes_no_glue() {
    let Some(winmd) = std::env::var_os("GAC_WINMD") else {
        panic!("GAC_WINMD (the pinned metadata) must be set");
    };
    let generate = |set: &str, out: &Path| Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("generate").arg(&winmd).arg(set).arg(out).output().expect("the generator runs");
    let out = std::env::temp_dir().join(format!("gac-sets-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let unknown = generate("no-such-set", &out);
    assert!(!unknown.status.success(), "an unknown set is refused");
    assert_eq!(String::from_utf8_lossy(&unknown.stderr), "api-crate-generator: no API named no-such-set; known: direct3d-11, direct3d-11-glue, direct3d-12, direct3d-glue\n");
    let traits = generate("direct3d-11", &out);
    let api = out.join("crates").join("direct3d-11");
    let written = (api.join("interface.rs").is_file(), api.join("implementation").join("direct").exists());
    let _ = std::fs::remove_dir_all(&out);
    assert!(traits.status.success(), "the trait layer is written: {}", String::from_utf8_lossy(&traits.stderr));
    assert_eq!(written, (true, false), "the trait layer writes interface.rs and no direct crate");
}
