//! What the generator writes for the Direct3D set (`direct3d-glue`) is, byte for byte, what the repository keeps in
//! crates/, the crates every suite runs on, the mapping rule it states is the repository's MAPPING.md, and the report it
//! prints (each method's mapping, every count and every line refused or left out) is the one kept beside this test. It needs
//! `GAC_WINMD` (the pinned metadata) and `GAC_TREE` (the repository's root), so it is ignored unless asked for
//! (`--include-ignored`), and fails when asked for without them: it never passes having checked nothing. It is the
//! mutation run's oracle for the generator: any change of what it writes is seen.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// The report the generator prints for the Direct3D set, kept in the tree (relative to its root) for review.
const DIRECT3D_REPORT: &str = "tools/api-crate-generator/tests/report-direct3d-glue.txt";
/// The report the generator prints for OpenGL ES and EGL, kept in the tree for review.
/// The stand-in library the OpenGL ES glue is fuzzed over, as the generator writes it.
const FAKE_EGL: &str = "crates/opengl-es/implementation/direct/fake/fake_egl.c";
const KHRONOS_REPORT: &str = "tools/api-crate-generator/tests/report-khronos.txt";
/// The report the generator prints for the Mesa compiler, kept in the tree for review.
const MESA_COMPILER_REPORT: &str = "tools/api-crate-generator/tests/report-mesa-compiler.txt";
/// The files the generator writes for the Mesa compiler, under crates/mesa-compiler; the rest of that crate is hand-written.
const MESA_COMPILER_FILES: [&str; 6] = ["Cargo.toml", "conformance/own_process.rs", "constants.rs", "implementation/direct/Cargo.toml", "implementation/direct/implementation.rs", "interface.rs"];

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

/// The C assertions `layout-check` writes for the Direct3D set, which hold against MinGW's headers (check-layout.sh).
///
/// MinGW's headers for 64-bit Windows share no code with the generator.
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
    let _ = std::fs::remove_dir_all(&out);
    assert!(differing.is_empty(), "written differently from the tree: {differing:?}");
}

#[test]
#[ignore = "needs GAC_WINMD"]
fn once_check_prints_the_reports_own_section() {
    let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
    let out = std::env::temp_dir().join(format!("gac-once-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("generate").arg(&winmd).arg("direct3d-glue").arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let once = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("once-check").arg(&winmd).arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success() && once.status.success(), "the generator fails: {} {}", run.status, once.status);
    let report = String::from_utf8(run.stdout).expect("text");
    let section = report.lines().skip_while(|line| !line.starts_with(ONCE_CHECK_SECTION.0)).take_while(|line| !line.starts_with(ONCE_CHECK_SECTION.1));
    let section: String = section.chain(report.lines().filter(|line| line.starts_with(ONCE_CHECK_SECTION.1))).map(|line| format!("{line}\n")).collect();
    assert!(section.lines().count() > 1);
    assert_eq!(String::from_utf8(once.stdout).expect("text"), section + "\n");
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

/// Returns the number after `start` in the first line of `report` that starts with it.
fn number_after(report: &str, start: &str) -> usize {
    let line = report.lines().find_map(|line| line.strip_prefix(start)).unwrap_or_else(|| panic!("no line {start}"));
    line.split(|c: char| !c.is_ascii_digit()).next().and_then(|digits| digits.parse().ok()).unwrap_or_else(|| panic!("no number after {start}"))
}

/// Returns the lines of `report` after the first that starts with `first`, up to the next that starts with `end`.
fn section<'r>(report: &'r str, first: &str, end: &str) -> Vec<&'r str> {
    report.lines().skip_while(|line| !line.starts_with(first)).skip(1).take_while(|line| !line.starts_with(end)).collect()
}

/// Returns the Direct3D set's report and every file written, each by its path from `crates/` (`GAC_WINMD`), in a folder named for `test`.
fn direct3d_set(test: &str) -> (String, BTreeMap<String, String>) {
    let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
    let out = std::env::temp_dir().join(format!("gac-{test}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("generate").arg(&winmd).arg("direct3d-glue").arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let root = out.join("crates");
    let texts = files(&root).into_iter().map(|file| (file.to_string_lossy().into_owned(), std::fs::read_to_string(root.join(&file)).expect("a text"))).collect();
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    (String::from_utf8(run.stdout).expect("text"), texts)
}

/// Checks that the hostile C caller writes the objects of a D3D12_RESOURCE_BARRIER where d3d12.h has them.
///
/// The union follows the type and the flags at byte 8: Transition's pResource (type 0), Aliasing's pResourceBefore and
/// pResourceAfter (type 1), UAV's pResource (type 2).
#[test]
#[ignore = "needs GAC_WINMD"]
fn the_c_caller_writes_each_barriers_objects_where_the_header_has_them() {
    let (_, texts) = direct3d_set("barrier");
    let caller = &texts["direct3d-11/implementation/direct/tests/c_caller/caller.c"];
    let picks: Vec<&str> = caller.split("switch (pick) {").skip(1).filter_map(|rest| rest.split('\n').next()).collect();
    let [barrier] = picks.as_slice() else { panic!("one structure picks its union's member, not {}", picks.len()) };
    let offsets = |case: &str| -> Vec<u32> { case.split("memcpy(e + ").skip(1).filter_map(|rest| rest.split(',').next()?.parse().ok()).collect() };
    assert_eq!(barrier.split("case ").skip(1).map(offsets).collect::<Vec<_>>(), [vec![8], vec![8, 16], vec![8]]);
}

/// Checks the Direct3D report's counts against each other and against the files written.
///
/// Each entry of every table and each export is glued or not, once; each one not glued is listed, counted by its entry and by
/// its form; and the files read for calls asked twice are the direct crates' own, not their tests.
#[test]
#[ignore = "needs GAC_WINMD"]
fn the_direct3d_report_counts_each_entry_and_each_file_once() {
    let (report, texts) = direct3d_set("report");
    let direct = texts.keys().filter(|file| file.ends_with(".rs") && file.contains("/implementation/direct/") && !file.contains("/tests/") && !file.contains("/harness/")).count();
    let glued: BTreeSet<&str> = report.lines().find(|line| line.starts_with("GLUED ")).and_then(|line| line.split_once("): ")).expect("the glued list").1.split(", ").collect();
    let refused: BTreeSet<&str> =
        section(&report, "NOT GLUED ", "NULL ENTRIES ").into_iter().filter(|line| !line.starts_with("      ")).map(|line| line.trim_start().split(": ").next().unwrap_or_default()).collect();
    assert_eq!((glued.len(), refused.len()), (number_after(&report, "GLUED "), number_after(&report, "NOT GLUED ")), "each list holds as many as its count");
    assert_eq!(glued.intersection(&refused).count(), 0, "none is glued and not");
    assert!(!report.contains("no reason recorded"), "each method a glue does not carry says why");
    assert!(!report.contains("UNDECLARED DEPENDENCY"), "each crate names only the crates src/api.rs says it is built on");
    // Each crate's traits but its library's, their methods, and the kinds of object its library declares.
    for (folder, library) in [("direct3d-common", "Direct3DCommon"), ("directx-graphics-infrastructure", "DirectXGraphicsInfrastructure"), ("direct3d-11", "Direct3D11"), ("direct3d-12", "Direct3D12")] {
        let interface = &texts[&format!("{folder}/interface.rs")];
        let (libraries, interfaces): (Vec<&str>, Vec<&str>) = interface.split("\npub trait ").skip(1).partition(|text| text.starts_with(&format!("{library}:")));
        let library = libraries.first().and_then(|text| text.split("\n}\n").next()).unwrap_or_else(|| panic!("{folder}: its library"));
        let methods: usize = interfaces.iter().map(|text| text.matches("\n    fn ").count()).sum();
        // (A kind answers one of the crate's traits, memory lent none.)
        let first_word = |text: &str| text.split(|c: char| !c.is_ascii_alphanumeric()).next().unwrap_or_default().to_string();
        let answered: BTreeSet<String> = interfaces.iter().map(|text| first_word(text)).collect();
        // DXGI's `Buffer` is the kind of buffer an API built on it binds: its table is that API's.
        let bound = (folder == "directx-graphics-infrastructure").then_some("    type Buffer: ");
        let kinds = library.lines().filter(|line| line.starts_with("    type ") && bound.is_none_or(|bound| !line.starts_with(bound))).filter_map(|line| line.split_once(": ")).filter(|(_, bound)| answered.contains(&first_word(bound))).count();
        assert!(report.lines().any(|line| line == format!("CRATE {folder}: interfaces {} methods {methods} object kinds {kinds}", interfaces.len())), "{folder}: {} {methods} {kinds}", interfaces.len());
    }
    // Each method's treatment and the kind of each of its parts, counted from the lines that say them.
    let mut treatments: BTreeMap<&str, usize> = BTreeMap::new();
    let mut parts: BTreeMap<&str, usize> = BTreeMap::new();
    let methods = report.lines().filter_map(|line| line.strip_prefix("  METHOD "));
    let word = |text: &'_ str| text.find(|c: char| !(c.is_ascii_lowercase() || c == '-')).unwrap_or(text.len());
    for line in methods.clone() {
        let (_, rest) = line.split_once("): ").expect("a treatment");
        *treatments.entry(&rest[..word(rest)]).or_default() += 1;
        let (_, rest) = line.split_once("; params: ").expect("the parameters");
        let (taken, returned) = rest.rsplit_once("; returns ").expect("the return");
        for of in taken.split('=').skip(1).chain((returned != "nothing").then_some(returned)) {
            // (A kind the system writes into is one it is lent.)
            *parts.entry(of[..word(of)].trim_end_matches("-out")).or_default() += 1;
        }
    }
    // A method with a part the system trusts, or memory lent until later that no line holds, never reaches the system with it.
    for line in methods.clone() {
        let (treated, parts) = line.split_once("; params: ").expect("the parameters");
        let trusted = parts.contains("=trusted(") || parts.contains("(trusted(");
        let until = parts.split("lent-until(").skip(1).any(|lent| !lent.split(')').take(2).any(|text| text.ends_with("; held by its exception line")));
        let kept = ["refused [", "never-called", "answered"].iter().any(|treatment| treated.contains(&format!("): {treatment}"))) || treated.contains(": null only");
        assert!(kept || !(trusted || until), "{line}");
    }
    // What the calling glue checks of the values Microsoft documents as undoing a fact it relies on, and what it answers itself.
    let checked = [
        ("D3D11CreateDevice", "checked [Flags: D3D11_CREATE_DEVICE_FLAG declared values only, clears [1], refuses [2]; Software: null only]"),
        ("CreateDXGIFactory2", "checked [Flags: DXGI_CREATE_FACTORY_FLAGS declared values only, refuses [1]]"),
        ("ID3D11DeviceContext::Map", "checked [MapType: D3D11_MAP declared values only]"),
        ("ID3D11Multithread::SetMultithreadProtected", "answered"),
        ("ID3D11DeviceContext::Unmap", "passed"),
    ];
    for (place, treated) in checked {
        assert!(methods.clone().any(|line| line.starts_with(&format!("{place} (")) && line.contains(&format!("): {treated}; params: "))), "{place}: {treated}");
    }
    let judged = |name: &str| report.lines().find(|line| line.starts_with(&format!("  {name} ("))).unwrap_or_else(|| panic!("{name} is judged"));
    let named = |line: &str| ["D3D11_CREATE_DEVICE_SINGLETHREADED", "D3D11_CREATE_DEVICE_DEBUG", "DXGI_CREATE_FACTORY_DEBUG"].map(|value| line.contains(value));
    assert_eq!(["D3D11_CREATE_DEVICE_FLAG", "DXGI_CREATE_FACTORY_FLAGS", "D3D11_MAP"].map(|name| named(judged(name))), [[true, true, false], [false, false, true], [false; 3]]);
    // The system checks every other enumeration's values itself: these alone decide how the glue lends memory or calls a device.
    let of_declared_values: Vec<&str> = section(&report, "ENUMERATIONS met", "EFFECTS").into_iter().filter(|line| line.contains("): Declared")).filter_map(|line| line.trim_start().split(" (").next()).collect();
    assert_eq!(of_declared_values, ["D3D11_CREATE_DEVICE_FLAG", "D3D11_MAP", "DXGI_CREATE_FACTORY_FLAGS"]);
    let owed = section(&report, "TESTS OWED ", "\u{0}");
    let owed_by = |place: &str| -> Vec<&str> { owed.iter().filter_map(|line| line.trim_start().split_once(": hostile test ")).filter(|(what, _)| what.ends_with(&format!(" on {place}")) || *what == format!("the row of {place}")).map(|(_, test)| test).collect() };
    assert_eq!(owed_by("D3D11CreateDevice"), ["a_single_threaded_device_is_asked_free_threaded", "the_debug_layer_is_refused", "a_module_is_never_handed_to_the_system"]);
    assert_eq!(owed_by("CreateDXGIFactory2"), ["the_debug_layer_is_refused"]);
    let listed = |counts: &BTreeMap<&str, usize>| counts.iter().map(|(name, count)| format!("{name} {count}")).collect::<Vec<_>>().join(", ");
    assert_eq!(report.lines().find(|line| line.starts_with("  TREATMENTS of ")), Some(format!("  TREATMENTS of {} methods: {}", methods.count(), listed(&treatments)).as_str()));
    assert_eq!(report.lines().find_map(|line| line.strip_prefix("  PARTS by kind: ")), Some(listed(&parts).as_str()));
    let ruled: Vec<&str> = report.lines().filter_map(|line| line.strip_prefix("  RULE ")?.split(": ").next()).collect();
    assert!(parts.keys().all(|kind| ruled.contains(kind)), "each kind has its rule: {ruled:?}");
    let entries = report.lines().find(|line| line.starts_with("C CALLER: ")).and_then(|line| line.split_once("written (")).map(|(_, rest)| number_after(rest, ""));
    assert_eq!(entries, Some(glued.len() + refused.len()), "the C caller calls each entry and export, glued or not");
    let counted = |lines: Vec<&str>| -> usize { lines.iter().filter_map(|line| line.split_whitespace().next()?.parse::<usize>().ok()).sum() };
    assert_eq!(counted(section(&report, "NOT GLUED BY ENTRY:", "NOT GLUED BY FORM:")), refused.len());
    assert_eq!(counted(section(&report, "NOT GLUED BY FORM:", "ROWS (")), refused.len());
    assert_eq!(number_after(&report, "ASKED ONCE (text, cross-check): "), direct, "each Rust file of the direct crates but their tests");
    // Map's memory is the system's own: the calling glue asks the system for it, and the serving glue lends C none.
    let map: Vec<&str> = section(&report, "  ID3D12Resource::Map: ", "  ID3D12Resource::ReadFromSubresource: ").iter().map(|line| line.trim()).collect();
    assert_eq!(map, ["serving: refused by the Mapped line: reads nothing, writes null through the address it would lend, answers E_NOTIMPL; the implementation is never asked", "calling: glued: calls the system"]);
    // GetInstanceName's length is read and written (d3d11.h: `_Inout_`): the serving glue, which refuses it, writes nothing there.
    let name: Vec<&str> = section(&report, "  ID3D11ClassInstance::GetInstanceName: ", "  ID3D11ClassInstance::GetTypeName: ").iter().map(|line| line.trim()).collect();
    assert_eq!(name, ["serving: refused: reads nothing, writes nothing, answers no result (nothing done)", "calling: refused by its form: the system is not called; answers no result (nothing done)"]);
    // Direct3D's common interfaces make no object, so that no suite is written of them; every other is run four ways.
    let suites: Vec<&str> = report.lines().filter(|line| line.starts_with("SUITE ")).collect();
    let run = |api: &str| format!("SUITE {api}: written; run by hostile through both glues, hostile, recorder through both glues, recorder");
    assert_eq!(suites, ["SUITE direct3d-common: makes no object, not written", &run("directx-graphics-infrastructure"), &run("direct3d-11"), &run("direct3d-12")]);
    // d3d11.h: the decoder's buffer is the driver's until ReleaseDecoderBuffer, so its address is lent, no object.
    let decoder = report.lines().find(|line| line.starts_with("  METHOD ID3D11VideoContext::GetDecoderBuffer ")).expect("the method's kinds");
    assert!(decoder.contains("ppBuffer=lent-until(an address the system writes (a 2-deep pointer)"), "{decoder}");
}

/// The tests of each recorder's and hostile implementation's own that hold it to the interfaces' own text, by file.
///
/// Direct3D's common interfaces have no library: no suite runs on their recorder, and no driver of their own calls them.
const HELD_TO_THE_INTERFACES: [(&str, &[&str], bool); 7] = [
    ("recorder/logged.rs", &["every_argument_is_logged"], true),
    ("recorder/conformance_run.rs", &["every_call_is_whole_or_says_why_not", "every_limit_is_one_its_method_has", "every_method_answers_otherwise_where_asked_to", "every_answer_not_compared_holds_the_recorders_values", "every_answer_holds_known_values"], false),
    ("hostile/tests/listed.rs", &["every_method_and_argument_is_listed_or_left_out_by_name", "every_argument_a_lie_needs_is_used"], true),
    ("hostile/tests/driven.rs", &["every_method_that_reaches_the_implementation_is_driven", "every_interface_is_judged_by_its_effects", "the_method_the_glue_answers_is_watched"], false),
    ("hostile/tests/noted.rs", &["every_kind_and_member_is_noted_by_its_own_name"], false),
    ("recorder/interface_answers.rs", &["every_kind_answers_the_interfaces_it_lists_and_no_other"], true),
    ("recorder/refusals_through_glues.rs", &["no_call_reaches_a_refusal_of_the_serving_glue"], false),
];

/// Returns the letters and digits of `name`, in lower case, as a constant's name and an interface's share them.
fn letters(name: &str) -> String {
    name.chars().filter(char::is_ascii_alphanumeric).collect::<String>().to_lowercase()
}

/// Checks that each crate's tests of what it lists, logs, passes and compares are written, and each kind asked for its interfaces.
///
/// A kind answers the interfaces of the traits its library's declaration names and of all they extend.
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_crate_is_held_to_the_interfaces_by_its_own_tests() {
    let (_, texts) = direct3d_set("held");
    let apis = [("direct3d_common", "direct3d-common", "ID3D"), ("directx_graphics_infrastructure", "directx-graphics-infrastructure", "IDXGI"), ("direct3d_11", "direct3d-11", "ID3D11"), ("direct3d_12", "direct3d-12", "ID3D12")];
    let traits: BTreeMap<String, Trait> = apis.iter().flat_map(|(alias, folder, _)| traits_of(alias, &texts[&format!("{folder}/interface.rs")])).collect();
    for (alias, folder, _) in apis {
        for (file, tests, every) in HELD_TO_THE_INTERFACES {
            let text = texts.get(&format!("{folder}/implementation/{file}"));
            assert_eq!(text.is_some(), every || folder != "direct3d-common", "{folder}: {file}");
            for test in tests.iter().filter(|_| text.is_some()) {
                assert!(text.is_some_and(|text| text.contains(&format!("#[test]\nfn {test}() {{"))), "{folder}: {file} holds {test}");
            }
        }
        // Each library is tested on Windows itself, where there is one.
        assert_eq!(texts.get(&format!("{folder}/implementation/direct/tests/system.rs")).is_some_and(|text| text.contains("#[test]")), folder != "direct3d-common", "{folder}: tests/system.rs");
        // The bytes a recorder lends are tested beside it: every read and write, inside and past the end.
        let lends = texts.get(&format!("{folder}/implementation/recorder/recorder.rs")).is_some_and(|text| text.contains("struct RecordedBytes("));
        let tests = texts.get(&format!("{folder}/implementation/recorder/bytes_tests.rs")).map(|text| text.matches("#[test]").count());
        assert_eq!(tests, lends.then_some(6), "{folder}: the recorder's bytes");
        let answers = &texts[&format!("{folder}/implementation/recorder/interface_answers.rs")];
        let listed: String = answers.split("fn every_kind_answers_the_interfaces_it_lists_and_no_other() {").nth(1).expect("the test").split_whitespace().collect();
        let interface = |path: &str| -> String {
            let (of, name) = path.split_once("::").unwrap_or_default();
            let prefix = match name {
                "GraphicsAnalysis" => "IDX",
                "UserDefinedAnnotation" | "DeviceContextState" => "ID3D",
                _ => apis.iter().find(|(alias, ..)| *alias == of).map_or("", |(.., prefix)| prefix),
            };
            letters(&format!("IID_{prefix}{name}"))
        };
        let mut asked = 0;
        for (kind, bounds) in traits.iter().filter(|(path, _)| path.starts_with(&format!("{alias}::"))).flat_map(|(_, of)| &of.kinds).filter(|(kind, _)| kind != "Api" && (alias, kind.as_str()) != ("directx_graphics_infrastructure", "Buffer")) {
            let mut answered = BTreeSet::new();
            bounds.iter().for_each(|bound| extended(&traits, bound, &mut answered));
            if answered.is_empty() {
                continue;
            }
            let row = listed.split(&format!("answers_as_listed(\"{kind}\",")).nth(1).and_then(|row| row.split("answers_as_listed(").next()).unwrap_or_else(|| panic!("{folder}: {kind} is asked for nothing"));
            let ids: BTreeSet<String> = row.split("::constants::").skip(1).map(|id| letters(id.split([',', ']']).next().unwrap_or_default())).collect();
            assert_eq!(ids, answered.iter().map(|path| interface(path)).collect::<BTreeSet<_>>(), "{folder}: {kind}");
            asked += 1;
        }
        assert!(asked > 0, "{folder}: no kind is asked for its interfaces");
    }
}

/// The arguments the calling glue passes the system as zero whatever its caller passed, by entry and place among the commas of its call.
///
/// Microsoft documents what each other value does: a break into a debugger, an exception raised through our frames, and the
/// code of a module run.
const PASSED_AS_ZERO: [(&str, &str, usize); 9] = [
    ("direct3d-11", "info_queue_set_break_on_category", 2),
    ("direct3d-11", "info_queue_set_break_on_severity", 2),
    ("direct3d-11", "info_queue_set_break_on_id", 2),
    ("direct3d-11", "device_set_exception_mode", 1),
    ("direct3d-11", "d_3d11_create_device", 3),
    ("direct3d-11", "d_3d11_create_device_and_swap_chain", 3),
    ("directx-graphics-infrastructure", "info_queue_set_break_on_category", 3),
    ("directx-graphics-infrastructure", "info_queue_set_break_on_severity", 3),
    ("directx-graphics-infrastructure", "info_queue_set_break_on_id", 3),
];

#[test]
#[ignore = "needs GAC_WINMD"]
fn what_the_calling_glue_refuses_is_passed_as_zero() {
    let (_, texts) = direct3d_set("zero");
    for (folder, entry, at) in PASSED_AS_ZERO {
        let text = &texts[&format!("{folder}/implementation/direct/call.rs")];
        let calls: Vec<&str> = text.split(&format!(".{entry})(")).skip(1).collect();
        assert!(!calls.is_empty(), "{folder}: {entry} is called");
        for call in calls {
            assert_eq!(call.split(',').nth(at).and_then(|argument| argument.trim().split(')').next()), Some("0"), "{folder}: {entry}");
        }
    }
}

/// Returns how many methods of an interface's `text` take more arguments than Clippy's most, seven with the receiver, and how many not.
///
/// Each of more says why, and no other does.
fn of_many_arguments(file: &str, text: &str) -> (usize, usize) {
    // The lines between the method before and each method are its own: its doc and its attributes.
    let before = text.split("\n    fn ").map(|before| before.rsplit(";\n").next().unwrap_or_default().contains("clippy::too_many_arguments"));
    let methods = declared(text);
    let many = methods.iter().zip(before).filter(|(method, says)| {
        let of_many = method.parameters.len() + 1 > 7;
        assert_eq!(*says, of_many, "{file}: {} of {} parameters", method.name, method.parameters.len());
        of_many
    });
    let many = many.count();
    (many, methods.len() - many)
}

/// Checks that each interface method of more arguments than Clippy's most says why, and no other.
#[test]
#[ignore = "needs GAC_WINMD"]
fn a_method_of_many_arguments_says_why() {
    let (_, texts) = direct3d_set("many");
    let counted: Vec<(usize, usize)> = texts.iter().filter(|(file, _)| file.ends_with("/interface.rs")).map(|(file, text)| of_many_arguments(file, text)).collect();
    assert!(counted.iter().any(|(many, few)| *many > 0 && *few > 0), "{counted:?}");
}

/// Checks that a pointer an entry of the serving glue refuses where it is null is not asked again whether it is.
///
/// Every other pointer an object is handed out through is asked, so that a null one loses no reference.
#[test]
#[ignore = "needs GAC_WINMD"]
fn a_pointer_refused_as_null_is_asked_once() {
    let (_, texts) = direct3d_set("null");
    let (mut refused, mut asked) = (0, 0);
    for (file, text) in texts.iter().filter(|(file, _)| file.ends_with("/direct/serve.rs")) {
        for entry in text.split("extern \"system\" fn ").skip(1) {
            let entry: String = entry.split("\n    }\n").next().unwrap_or_default().split_whitespace().collect();
            let names = |before: &str, after: &str| -> BTreeSet<String> { entry.split(before).skip(1).filter_map(|rest| rest.split_once(after)).map(|(name, _)| name.to_string()).filter(|name| name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).collect() };
            let (gone, kept) = (names("if", ".is_null(){return"), names("(if", ".is_null(){usize::MIN}"));
            assert_eq!(gone.intersection(&kept).collect::<Vec<_>>(), Vec::<&String>::new(), "{file}: {}", entry.split('(').next().unwrap_or_default());
            refused += gone.len();
            asked += kept.len();
        }
    }
    assert!(refused > 0 && asked > 0, "{refused} refused, {asked} asked");
}

/// Checks that each crate written depends on no crate its library's code does not name.
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_dependency_is_named_by_the_library() {
    let (_, texts) = direct3d_set("named");
    let mut held = 0;
    for (manifest, text) in texts.iter().filter(|(file, _)| file.ends_with("/Cargo.toml")) {
        let folder = manifest.trim_end_matches("Cargo.toml");
        let nested = |file: &str| texts.keys().any(|other| other != manifest && other.starts_with(folder) && other.ends_with("/Cargo.toml") && file.starts_with(other.trim_end_matches("Cargo.toml")));
        let tests: Vec<&str> = text.split("[[test]]").skip(1).filter_map(|test| test.split("path = \"").nth(1)?.split('"').next()).collect();
        let own = |file: &str| file.starts_with(folder) && file.ends_with(".rs") && !file.contains("/tests/") && !nested(file) && !tests.contains(&&file[folder.len()..]) && !file.ends_with("/build.rs");
        let mut code: String = texts.iter().filter(|(file, _)| own(file)).map(|(_, text)| text.as_str()).collect();
        // (An implementation takes in its API's data module from beside it.)
        if code.contains("#[path = \"../direct/data.rs\"]") {
            let (above, _) = folder.trim_end_matches('/').rsplit_once('/').expect("a folder above");
            code.push_str(&texts[&format!("{above}/direct/data.rs")]);
        }
        let dependencies = text.split("\n[dependencies]\n").nth(1).and_then(|rest| rest.split("\n[").next()).unwrap_or_default();
        for dependency in dependencies.lines().filter_map(|line| line.split_once(" = ")).filter(|(_, how)| !how.contains("optional = true")).map(|(name, _)| name.replace('-', "_")) {
            assert!(code.contains(&dependency), "{manifest}: {dependency}");
            held += 1;
        }
    }
    assert!(held > 50, "{held} dependencies");
}

/// Checks that every Rust file written is compiled: its crate's manifest names it, or a file beside it or above it declares it.
///
/// A file of tests no module declares would hold nothing, and no compiler says so.
#[test]
#[ignore = "needs GAC_WINMD"]
fn every_file_written_is_part_of_a_crate() {
    let (_, texts) = direct3d_set("part");
    let mut held = 0;
    for file in texts.keys().filter(|file| file.ends_with(".rs") && !file.contains("/harness/")) {
        let (folder, name) = file.rsplit_once('/').expect("a file in a folder");
        let module = name.trim_end_matches(".rs");
        // Cargo itself finds a crate's `tests` files and its build script.
        let found = folder.ends_with("/tests") || name == "build.rs" || {
            let folders = std::iter::successors(Some(folder), |folder| folder.rsplit_once('/').map(|(above, _)| above));
            let manifest = folders.clone().find_map(|folder| texts.get(&format!("{folder}/Cargo.toml"))).expect("a manifest");
            let declared = |text: &String| text.lines().any(|line| line.trim_start_matches("pub ").trim_start_matches("pub(crate) ") == format!("mod {module};") || line == format!("#[path = \"{name}\"]"));
            let by_another_crate = format!("/{file}\"]");
            manifest.contains(&format!("{name}\"")) || texts.iter().any(|(other, text)| other.starts_with(folder) && other.ends_with(".rs") && declared(text) || text.lines().any(|line| line.starts_with("#[path = ") && line.ends_with(&by_another_crate)))
        };
        assert!(found, "no crate compiles {file}");
        held += 1;
    }
    assert!(held > 100, "{held} files");
}

/// Checks what the compiler does not of the Direct3D crates written: that nothing is left empty, dropped from a log or needless.
#[test]
#[ignore = "needs GAC_WINMD"]
fn the_written_direct3d_crates_leave_nothing_out() {
    let (_, texts) = direct3d_set("said");
    for (file, text) in texts.iter().filter(|(file, _)| file.ends_with(".rs")) {
        assert!(text.starts_with("//! "), "{file} says what it is first");
        // (caller.rs declares the C caller's cases, and laid_out.rs where the glues have each field, which main.rs beside each runs and reads.)
        assert!(!file.contains("/tests/") || file.ends_with("/caller.rs") || file.ends_with("/laid_out.rs") || text.contains("#[test]"), "{file} holds a test");
    }
    let of = |api: &str, file: &str| texts[&format!("{api}/implementation/{file}")].as_str();
    // The implementation a crate exports stays public, though no other crate of the set names it.
    assert!(of("direct3d-common", "direct/call.rs").lines().any(|line| line == "pub struct SystemDirect3DCommon;"));
    let apis = ["direct3d-common", "directx-graphics-infrastructure", "direct3d-11", "direct3d-12"];
    let one_name = |text: &str| !text.is_empty() && text.chars().all(|c| c.is_alphanumeric() || c == '_');
    for api in apis {
        // One value stands alone, in no parentheses.
        for line in [of(api, "direct/call.rs"), of(api, "direct/serve.rs")].iter().flat_map(|text| text.lines()).map(str::trim) {
            let alone = line.strip_prefix("Ok((").and_then(|rest| rest.strip_suffix("))")).or_else(|| line.strip_prefix("let (").and_then(|rest| rest.split_once(") = ")).map(|(name, _)| name));
            assert!(!alone.is_some_and(one_name), "{api}: {line}");
        }
        // Each function reading or writing a structure's bytes is called by the crate it is written in.
        let crate_text: String = texts.iter().filter(|(file, _)| file.strip_prefix(api).and_then(|rest| rest.strip_prefix("/implementation/direct/")).is_some_and(|name| !name.contains('/'))).map(|(_, text)| text.as_str()).collect();
        let mut words: BTreeMap<&str, usize> = BTreeMap::new();
        for word in crate_text.split(|c: char| !(c.is_alphanumeric() || c == '_')) {
            *words.entry(word).or_default() += 1;
        }
        let unused: Vec<&str> = crate_text.split("fn ").skip(1).filter_map(|rest| rest.split(['(', '<']).next()).filter(|name| (name.starts_with("encode_") || name.starts_with("decode_")) && words[name] == 1).collect();
        assert_eq!(unused, Vec::<&str>::new(), "{api}");
        // An entry that keeps its object's record relates it to an object it makes.
        let kept: Vec<&str> = of(api, "direct/serve.rs").split("extern \"system\" fn ").skip(1).filter(|entry| entry.matches("this_weak").count() == 1).filter_map(|entry| entry.split(['(', '<']).next()).collect();
        assert_eq!(kept, Vec::<&str>::new(), "{api}");
        // A method that returns nothing ends with what it does.
        assert_eq!([of(api, "recorder/recorder.rs"), of(api, "hostile/hostile.rs")].map(|text| text.lines().filter(|line| line.trim() == "()").count()), [0, 0], "{api}");
        // Every kind each API serves is asked for every interface.
        assert_eq!(of(api, "recorder/interface_answers.rs").matches("#[test]").count(), 1, "{api}");
    }
    // The suite holds the buffers whose GPU addresses it passes in one field, and every interface's crate lists its modules apart from its items.
    let suite = &texts["direct3d-12/conformance/suite.rs"];
    assert_eq!(["    b0: Held<<A as direct3d_12::Direct3D12>::Resource>,", "    b1: "].map(|field| suite.matches(field).count()), [1, 0]);
    // A barrier's resource is one the suite holds.
    assert_eq!(["ResourceTransitionBarrier { resource: o.k", "ResourceTransitionBarrier { resource: None"].map(|barrier| suite.contains(barrier)), [true, false]);
    // The suite's runs, each a test of the implementation's own crate, and what the recorder's checks of answers never compared.
    for api in &apis[1..] {
        for (implementation, runs) in [("hostile", &["conformance_run", "conformance_through_glues"][..]), ("recorder", &["conformance_run", "conformance_through_glues", "interface_answers", "logged", "refusals_through_glues"][..])] {
            let manifest = &texts[&format!("{api}/implementation/{implementation}/Cargo.toml")];
            let written: Vec<&str> = texts.keys().filter_map(|file| file.strip_prefix(&format!("{api}/implementation/{implementation}/"))?.strip_suffix(".rs")).filter(|file| manifest.contains(&format!("\n[[test]]\nname = \"{file}\"\npath = \"{file}.rs\"\n"))).collect();
            assert_eq!(written, runs, "{api}: {implementation}");
        }
    }
    // Direct3D 12's Unmap returns nothing and its answer is compared nowhere (the Mapped line): its calls are held to the log.
    let run: String = of("direct3d-12", "recorder/conformance_run.rs").split_whitespace().collect();
    assert!(run.contains("logged:&[wcontainers_direct3d_12::names::ID3D12_RESOURCE_UNMAP,]"));
    let after_modules = |api: &str| texts[&format!("{api}/interface.rs")].lines().skip_while(|line| !line.starts_with("pub mod ")).find(|line| !line.starts_with("pub mod ")).map(str::to_string);
    assert_eq!(apis.map(after_modules), [const { Some(String::new()) }; 4]);
    // The fuzz of the methods taking a GPU address passes offsets past the end of the 256 bytes of the suite's buffers.
    let offsets: BTreeSet<&str> = of("direct3d-12", "hostile/hostile.rs").split("offset: u64::try_from(r.below(").skip(1).filter_map(|rest| rest.split(')').next()).collect();
    assert_eq!(offsets, BTreeSet::from(["320"]));
    // Only the recorders whose tests name the next object answered let a test name it.
    assert_eq!(apis.map(|api| of(api, "recorder/recorder.rs").contains("pub fn answer_next(")), [false, false, true, true]);
    // A suite imports each API's crate it names and no other's.
    let aliases = ["component_object_model", "direct3d_11", "direct3d_12", "direct3d_common", "directx_graphics_infrastructure"];
    for api in &apis[1..] {
        let suite = &texts[&format!("{api}/conformance/suite.rs")];
        let imported: Vec<&str> = suite.lines().filter_map(|line| line.strip_prefix("use wcontainers_")?.strip_suffix(';')?.split(" as ").nth(1)).filter(|alias| aliases.contains(alias)).collect();
        let code: String = suite.lines().filter(|line| !line.trim_start().starts_with("//")).collect();
        let named: Vec<&str> = aliases.into_iter().filter(|alias| code.contains(&format!("{alias}::"))).collect();
        assert_eq!(imported, named, "{api}");
    }
    // Of the three objects D3D11CreateDeviceAndSwapChain makes, only the swap chain answers its description (GetDesc), so only
    // its record holds it.
    let kept: Vec<&str> = of("direct3d-11", "direct/serve.rs").lines().map(str::trim).filter(|line| line.ends_with(".push(Box::new(Recorded(value)));")).filter(|line| ["swap_chain_record", "device_record", "immediate_context_record"].iter().any(|record| line.starts_with(record))).collect();
    assert_eq!(kept, ["swap_chain_record.push(Box::new(Recorded(value)));"]);
    // Only Direct3D 11's hostile objects lie in their equality, the lies its own tests tell.
    assert_eq!(apis.map(|api| of(api, "hostile/hostile.rs").contains("`PartialEq` answers equal always")), [false, false, true, false]);
    // The hostile implementation hands out no bound object, so that its GetBuffer is refused through both glues.
    assert!(!of("directx-graphics-infrastructure", "hostile/hostile.rs").contains("A::made_buffer()"));
    // Each library's test of its exports passes D3D12CreateDevice memory of ours for its interface id, which may not be null (d3d12.h).
    assert!(["directx-graphics-infrastructure", "direct3d-11", "direct3d-12"].iter().all(|api| of(api, "direct/tests/modules.rs").contains("fn a_module_of_a_type_already_served_is_not_replaced()")));
    assert!(of("direct3d-12", "direct/tests/modules.rs").contains("place_2.as_ptr(),"));
}

/// A trait of the written interfaces, by its path from outside its crate (`direct3d_11::Device`).
struct Trait {
    /// The traits it extends, by path.
    extends: Vec<String>,
    /// Its methods, each with its declaration, no white space in it.
    methods: Vec<(String, String)>,
    /// Its associated types, each with the traits bounding it, by path: a top-level trait's are its kinds of object.
    kinds: Vec<(String, Vec<String>)>,
}

/// Returns the traits of the interface.rs of the API `alias` names, read from its formatted text line by line.
fn traits_of(alias: &str, interface: &str) -> BTreeMap<String, Trait> {
    let path = |bound: &str| -> String {
        let bound = bound.trim().split('<').next().unwrap_or_default();
        if bound.contains("::") { bound.to_string() } else { format!("{alias}::{bound}") }
    };
    // (A bound's own parameters, `<Api = Self>`, hold no `+`.)
    let paths = |bounds: &str| -> Vec<String> { bounds.split('+').map(path).collect() };
    let mut traits = BTreeMap::new();
    for text in interface.split("\npub trait ").skip(1) {
        let (head, body) = text.split_once('{').expect("a trait's body");
        let (name, extends) = head.split_once(':').unwrap_or((head, ""));
        // Its items, each a line of four spaces and its continuations, to the closing brace.
        let body = body.split("\n}").next().unwrap_or_default();
        let items: Vec<String> = body.split("\n    ").fold(Vec::new(), |mut items: Vec<String>, line| {
            match items.last_mut() {
                Some(last) if line.starts_with([' ', ')', '+', '-']) => last.push_str(line),
                _ => items.push(line.to_string()),
            }
            items
        });
        let methods = items.iter().filter_map(|item| item.strip_prefix("fn ")).map(|item| (item.split(['(', '<']).next().unwrap_or_default().to_string(), item.split_whitespace().collect())).collect();
        let kinds = items.iter().filter_map(|item| item.strip_prefix("type ")).filter_map(|item| item.trim_end_matches(';').split_once(':')).map(|(kind, bounds)| (kind.trim().to_string(), paths(bounds))).collect();
        traits.insert(format!("{alias}::{}", name.trim()), Trait { extends: paths(extends), methods, kinds });
    }
    traits
}

/// Adds the traits `path` extends, itself first, to `found`.
fn extended<'t>(traits: &'t BTreeMap<String, Trait>, path: &'t str, found: &mut BTreeSet<&'t str>) {
    if let Some(of) = traits.get(path)
        && found.insert(path)
    {
        of.extends.iter().for_each(|extended_path| extended(traits, extended_path, found));
    }
}

/// Returns the methods and exports a call of which reaches the implementation through both glues, by the Direct3D report.
///
/// They are those the calling glue passes on, as they are or checked, less those the serving glue does not carry.
fn reaches_the_implementation(report: &str) -> BTreeSet<String> {
    let refused: BTreeSet<&str> = section(report, "NOT GLUED ", "NULL ENTRIES ").into_iter().filter(|line| !line.starts_with("      ")).map(|line| line.trim_start().split(": ").next().unwrap_or_default()).collect();
    let carried = |line: &str| line.contains("): passed; ") || line.contains("): checked");
    report.lines().filter_map(|line| line.strip_prefix("  METHOD ")).filter(|line| carried(line)).filter_map(|line| line.split(' ').next()).filter(|place| !refused.contains(place)).map(str::to_string).collect()
}

/// Checks that each suite calls every method of every interface each kind of object answers, once, and says what it answered.
///
/// The methods and the kinds are read from the written interface.rs files alone: a kind answers the traits bounding it and
/// those they extend. A method that returns nothing is said to answer nothing, and no other is. DXGI's `Buffer` is no kind: the
/// object GetBuffer hands out, which the hostile and the recording implementations make only when a test asks. An answer is
/// compared, and an object made a second time, only of a method whose call reaches the implementation (the report's kinds).
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_suite_calls_every_method_of_every_kind() {
    let (report, texts) = direct3d_set("suites");
    let reaches = reaches_the_implementation(&report);
    let apis = [("direct3d_common", "direct3d-common", "Direct3DCommon"), ("directx_graphics_infrastructure", "directx-graphics-infrastructure", "DirectXGraphicsInfrastructure"), ("direct3d_11", "direct3d-11", "Direct3D11"), ("direct3d_12", "direct3d-12", "Direct3D12")];
    let traits: BTreeMap<String, Trait> = apis.iter().flat_map(|(alias, folder, _)| traits_of(alias, &texts[&format!("{folder}/interface.rs")])).collect();
    let counts = apis[1..].iter().map(|(alias, folder, top)| {
        let mut within = BTreeSet::new();
        let top = format!("{alias}::{top}");
        extended(&traits, &top, &mut within);
        let mut wanted: Vec<(String, String, bool)> = Vec::new();
        for (api, kinds) in within.iter().map(|path| (path.split("::").next().unwrap_or_default(), &traits[*path].kinds)) {
            for (kind, bounds) in kinds.iter().filter(|(kind, _)| (api, kind.as_str()) != ("directx_graphics_infrastructure", "Buffer")) {
                let mut answered = BTreeSet::new();
                bounds.iter().for_each(|bound| extended(&traits, bound, &mut answered));
                wanted.extend(answered.iter().flat_map(|path| traits[*path].methods.iter().map(move |(method, declared)| (format!("{api}::{kind}"), format!("{path}::{method}("), declared.contains("->")))));
            }
        }
        // Each call's block starts with `// Interface::Method on alias::Kind` and calls the trait's method once.
        let suite = &texts[&format!("{folder}/conformance/suite.rs")];
        let mut found: Vec<(String, String, bool)> = Vec::new();
        for block in suite.split("\n    // ").skip(1).filter(|block| block.lines().next().is_some_and(|head| head.contains(" on ") && head.contains("::") && head.split(' ').count() == 3)) {
            let kind = block.lines().next().and_then(|head| head.split(" on ").nth(1)).unwrap_or_default().to_string();
            let squeezed: String = block.split("\n    );\n").next().unwrap_or_default().split_whitespace().collect();
            let nothing = squeezed.contains("->nothing");
            let place = block.split(" on ").next().unwrap_or_default();
            assert!(reaches.contains(place) || !squeezed.contains("answers.push("), "{folder}: the answer of {place}, which a glue gives itself, is compared with the implementation's");
            // The method the head names in C, whichever others its arguments are made with (a view's texture).
            let named = block.split(" on ").next().and_then(|head| head.split("::").last()).unwrap_or_default().to_lowercase();
            let plain = |method: &str| method.trim_end_matches('(').rsplit("::").next().unwrap_or_default().replace('_', "");
            let called = wanted.iter().find(|(of, method, _)| *of == kind && plain(method) == named && squeezed.contains(method.as_str()));
            // An object handed out alone by an interface's id is asked for by the id of one the implementation has, and an object
            // of any kind passed in is one the suite holds.
            let declared = called.and_then(|(_, path, _)| path.trim_end_matches('(').rsplit_once("::")).and_then(|(path, method)| traits[path].methods.iter().find(|(name, _)| name == method)).map_or("", |(_, declared)| declared.as_str());
            assert!(!declared.contains("->Result<UnknownObject<") || !reaches.contains(place) || squeezed.contains("::constants::IID_"), "{folder}: {place} is asked for no interface: {squeezed}");
            assert!(!declared.contains("Option<UnknownRef<") || squeezed.contains("UnknownRef::"), "{folder}: {place} is passed no object: {squeezed}");
            found.push((kind, called.map_or("no method".to_string(), |(_, method, _)| method.clone()), !nothing));
        }
        // (`Interface::Method for Kind`: one a creation hands out by the id of an interface of the kind.)
        assert!(suite.contains(", again\n"), "{folder}: no object is made again");
        for again in suite.lines().filter_map(|line| line.trim().strip_prefix("// ")?.strip_suffix(", again")) {
            assert!(reaches.contains(again.split(" for ").next().unwrap_or_default()), "{folder}: {again} makes no object through both glues");
        }
        // The same call with C's null for each list and element that may be none passes none where the first passes something.
        let called_with = |block: &str| -> String {
            let squeezed: String = block.split_whitespace().collect();
            squeezed.split("(this,").nth(1).and_then(|rest| rest.split("answers.every").next()).unwrap_or_default().to_string()
        };
        let calls: BTreeMap<&str, String> = suite.split("\n    // ").skip(1).map(|block| (block.lines().next().unwrap_or_default(), called_with(block))).collect();
        for (nulled, call) in calls.iter().filter_map(|(head, call)| Some((head.strip_suffix(" with every object element and optional list none")?, call))) {
            assert!((call.contains("[None,") || call.contains(",None")) && *call != calls[nulled], "{folder}: {nulled} is passed no null: {call}");
        }
        wanted.sort();
        found.sort();
        let missing: Vec<_> = wanted.iter().filter(|call| !found.contains(call)).collect();
        let more: Vec<_> = found.iter().filter(|call| !wanted.contains(call)).collect();
        assert!(missing.is_empty() && more.is_empty(), "{folder}: not called, or its answer misstated: {missing:?}; called of no kind: {more:?}");
        assert_eq!(found.len(), wanted.len(), "{folder}: a call is made twice");
        found.len()
    });
    // The methods each API's kinds answer, counted from the traits by a reader of another language.
    assert_eq!(counts.collect::<Vec<_>>(), [226, 1009, 51]);
}

/// The checks of the suites' crate, by its files, that each API's crates run, and the file of each whose test asserts that it finds nothing.
///
/// Those of a suite are run where the API has one, and those of the C caller by Direct3D 11's crate alone.
const CHECKS_RUN: [(&str, &str, &str); 18] = [
    ("drives.rs", "every_method_answers", "conformance/suite.rs"),
    ("drives.rs", "differences_through_both_glues", "implementation/recorder/conformance_through_glues.rs"),
    ("drives.rs", "calls_not_whole", "implementation/recorder/conformance_run.rs"),
    ("drives.rs", "answers_not_otherwise", "implementation/recorder/conformance_run.rs"),
    ("drives.rs", "answers_not_known", "implementation/recorder/conformance_run.rs"),
    ("drives.rs", "answers_not_compared", "implementation/recorder/conformance_run.rs"),
    ("limits.rs", "differences", "implementation/recorder/conformance_run.rs"),
    ("shown.rs", "misshown", "implementation/recorder/logged.rs"),
    ("logged.rs", "unlogged", "implementation/recorder/logged.rs"),
    ("logged.rs", "unused", "implementation/hostile/tests/listed.rs"),
    ("arguments.rs", "differences", "implementation/hostile/tests/listed.rs"),
    ("arguments.rs", "arms_misnamed", "implementation/hostile/tests/noted.rs"),
    ("swept.rs", "limits_differing", C_CALLER),
    ("swept.rs", "ids_differing", C_CALLER),
    ("drives.rs", "misread_by_the_header", "implementation/direct/tests/documented/main.rs"),
    ("documented.rs", "facts_differing", "implementation/direct/tests/documented/main.rs"),
    ("drives.rs", "interfaces_answered_otherwise", "implementation/direct/tests/documented/main.rs"),
    ("documented.rs", "words_differing", "implementation/direct/tests/documented/main.rs"),
];
/// The C caller's test, where two calls stand in one list whose every member is asserted to be nothing.
const C_CALLER: &str = "implementation/direct/tests/c_caller/main.rs";
/// The checks `CHECKS_RUN` cannot hold in as many rows: the third of the C caller's, the two readers of a drive's lines, and those of C's notes.
const CHECKS_ELSE: [(&str, &str); 5] = [("documented.rs", "lines_of"), ("documented.rs", "by_order"), ("swept.rs", "compared_differing"), ("drives.rs", "answers_of"), ("drives.rs", "every_answer_of")];

/// Checks that each function of the suites' checks that tells what it finds is asserted to find nothing by the tests of each API it is of.
///
/// A check no test runs, or whose finding none asserts to be nothing, checks nothing.
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_check_of_the_suites_is_asserted_by_each_apis_tests() {
    let (_, texts) = direct3d_set("checks");
    let folder = "component-object-model/conformance/";
    let mut declared: Vec<(String, String)> = Vec::new();
    for (file, text) in texts.iter().filter_map(|(path, text)| Some((path.strip_prefix(folder)?, text))).filter(|(file, _)| file.ends_with(".rs")) {
        for function in text.split("\npub fn ").skip(1) {
            let head = function.split(" {\n").next().unwrap_or_default();
            if head.ends_with("-> Vec<String>") {
                declared.push((file.to_string(), head.split(['(', '<']).next().unwrap_or_default().to_string()));
            }
        }
    }
    let mut named: Vec<(String, String)> = CHECKS_RUN.iter().map(|(file, check, _)| (*file, *check)).chain(CHECKS_ELSE).map(|(file, check)| (file.to_string(), check.to_string())).collect();
    declared.sort();
    named.sort();
    assert_eq!(declared, named);
    // Each is called by its own name by a test of the suites' crate, which hands it something wrong: what it calls may still tell, and it not.
    let own: String = texts.iter().filter(|(path, _)| path.starts_with(folder) && path.ends_with("_tests.rs")).map(|(_, text)| text.as_str()).collect();
    let uncalled: Vec<_> = named.iter().filter(|(_, check)| !own.contains(&format!("{check}("))).collect();
    assert!(uncalled.is_empty(), "no test of its own calls {uncalled:?}");
    let suites = ["directx-graphics-infrastructure", "direct3d-11", "direct3d-12"];
    for api in ["direct3d-common"].into_iter().chain(suites) {
        for (file, check, test) in CHECKS_RUN {
            let is_of_a_suite = !matches!(check, "unlogged" | "unused") && (file, check) != ("arguments.rs", "differences");
            if test == C_CALLER && api != "direct3d-11" || is_of_a_suite && !suites.contains(&api) {
                continue;
            }
            let text: String = texts.get(&format!("{api}/{test}")).unwrap_or_else(|| panic!("{api}: {test} is not written")).split_whitespace().collect();
            let asserted = text.split("#[test]fn").skip(1).any(|test| {
                let call = test.split("assert_eq!(").skip(1).any(|asserted| {
                    let asserted = asserted.split("assert").next().unwrap_or_default();
                    asserted.split('(').next().is_some_and(|path| path.split("::").last() == Some(check)) && (asserted.contains(",Vec::<String>::new()") || asserted.contains(",Vec::new()"))
                });
                call || test.contains(&format!("{check}(")) && test.contains("assert!(differing.iter().all(|(_,differing)|differing.is_empty()));")
            });
            assert!(asserted, "{api}: {test} asserts nothing of {check}");
        }
    }
    let of_eleven: String = texts[&format!("direct3d-11/{C_CALLER}")].split_whitespace().collect();
    assert!(of_eleven.contains("compared_differing(&optional,"), "the C caller's outs are held to nothing");
}

/// Checks what each run through both glues compares: the implementation served and called through them, with the same implementation called directly.
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_run_through_both_glues_is_of_the_implementation_served() {
    let (_, texts) = direct3d_set("drives");
    for api in ["directx-graphics-infrastructure", "direct3d-11", "direct3d-12"] {
        let crate_name = format!("wcontainers_{}", api.replace('-', "_"));
        let squeezed = |file: &str| texts[&format!("{api}/{file}")].split_whitespace().collect::<String>();
        let value = if api == "direct3d-11" { "recorder()".to_string() } else { format!("{crate_name}_recorder::Recorder") };
        let suite = format!("&{crate_name}_conformance::suite()");
        let run = format!("{suite},||{crate_name}_direct::served({value}),{suite},||{value},LOGS,&design");
        assert!(squeezed("implementation/recorder/conformance_through_glues.rs").replace(",)", ")").contains(&run), "{api}");
        let hostile = squeezed("implementation/hostile/conformance_through_glues.rs");
        assert!(hostile.contains(&format!("{crate_name}_conformance::tests!({crate_name}_direct::served({crate_name}_hostile::HostileLibrary")), "{api}: {hostile}");
        // Every way the recorder answers otherwise is set and compared, and the logs read are the recorder's own.
        let through = squeezed("implementation/recorder/conformance_through_glues.rs");
        for (what, through_glues, directly) in [("eachmethodfailing", "answer_failures", "answer_failures"), ("eachmethodansweringnothing", "answer_none", "answer_none"), ("eachlistofobjectsoneshort", "answer_one_short", "answer_last_none")] {
            assert!(through.contains(&format!("\"{what}\",{crate_name}_recorder::{through_glues},{crate_name}_recorder::{directly},&[")), "{api}: {what}");
        }
        for file in ["conformance_run.rs", "conformance_through_glues.rs"] {
            let logs = format!("{{logged:{crate_name}_recorder::arguments_logged,since:{crate_name}_recorder::received_since,calls:{crate_name}_recorder::calls,lists:{crate_name}_recorder::answer_lists_of,}}");
            assert!(squeezed(&format!("implementation/recorder/{file}")).contains(&logs), "{api}: {file}");
        }
    }
}

/// Checks the C between the glues of each API with a library, and the test that drives its suite through it.
///
/// Each export of the library is C's own, which calls the serving glue's of that name, and what C read is asserted to be what was received.
#[test]
#[ignore = "needs GAC_WINMD"]
fn the_c_between_the_glues_stands_for_every_export() {
    let (report, texts) = direct3d_set("between");
    let of_the_graphics = ["direct3d-common", "directx-graphics-infrastructure"];
    let interfaces = |folder: &str| texts[&format!("{folder}/implementation/direct/tests/documented/calls.h")].matches("static void fill_").count();
    for (api, exports, within) in [
        ("directx-graphics-infrastructure", &["CreateDXGIFactory", "CreateDXGIFactory1", "CreateDXGIFactory2", "DXGIDeclareAdapterRemovalSupport", "DXGIDisableVBlankVirtualization", "DXGIGetDebugInterface1"][..], &["directx-graphics-infrastructure"][..]),
        ("direct3d-11", &["D3D11CreateDevice", "D3D11CreateDeviceAndSwapChain"], &[of_the_graphics[0], of_the_graphics[1], "direct3d-11"]),
        ("direct3d-12", &["D3D12CreateDevice"], &[of_the_graphics[0], of_the_graphics[1], "direct3d-12"]),
    ] {
        let of = |file: &str| texts[&format!("{api}/implementation/direct/{file}")].as_str();
        let main = of("tests/documented/main.rs").split_whitespace().collect::<String>().replace(",)", ")");
        let abi: String = of("abi.rs").split_whitespace().collect();
        let fields: Vec<&str> = abi.split("pubstructLibrary{").nth(1).and_then(|library| library.split('}').next()).unwrap_or_default().split("pub").skip(1).filter_map(|field| field.split(':').next()).collect();
        assert_eq!(fields.len(), exports.len(), "{api}");
        for (at, (export, field)) in exports.iter().zip(&fields).enumerate() {
            assert!(main.contains(&format!("#[link_name=\"between_{export}\"]fnbetween_{field}(")), "{api}: {export}");
            assert!(main.contains(&format!("between_export({at},library.{field}as*constcore::ffi::c_void);")), "{api}: {export}");
            assert!(main.contains(&format!("{field}:between_{field}")), "{api}: {export}");
        }
        let suite = format!("wcontainers_{}_conformance", api.replace('-', "_"));
        let system = if api == "directx-graphics-infrastructure" { "SystemDirectXGraphicsInfrastructure".to_string() } else { format!("SystemDirect3D{}", &api["direct3d-".len()..]) };
        assert!(main.contains(&format!("fnthrough_c()->{system}{{letlibrary=exports(")) && main.contains(&format!("assert_eq!({suite}::drives::misread_by_the_header(&{suite}::suite(),through_c,LOGS,&[answer_failures,answer_none,answer_one_short]),Vec::<String>::new());")), "{api}: {main}");
        assert!(main.contains("since:since_with_notes") && main.contains("::received_since(from).into_iter().chain(notes).collect()") && !main.contains('@'), "{api}");
        let c = of("tests/documented/documented.c");
        assert_eq!(c.lines().filter_map(|line| line.strip_prefix("#include \"../../../../../")?.strip_suffix("/implementation/direct/tests/documented/calls.h\"")).collect::<Vec<_>>(), within, "{api}");
        // The names of each list are COM's and those of each API; they are listed before what takes them in.
        let named: Vec<&str> = ["component-object-model"].into_iter().chain(within.iter().copied()).collect();
        let lists = [("INTERFACES", "row"), ("METHODS", "row"), ("EXPORTS", "row"), ("STRUCTURES", "size, field"), ("FIELDS", "row"), ("LENGTHS", "row"), ("IDS", "row"), ("CONSTANTS", "row")];
        let one_list = |(list, of): (&str, &str)| format!("#define {list}({of}) {}\n", named.iter().map(|folder| format!("{list}_{}({of})", folder.replace('-', "_").to_uppercase())).collect::<Vec<_>>().join(" "));
        assert!(named.iter().all(|folder| texts[&format!("{folder}/implementation/direct/tests/documented/names.h")].contains(&format!("#define CONSTANTS_{}(row) ", folder.replace('-', "_").to_uppercase()))), "{api}");
        let names: String = named.iter().map(|folder| format!("#include \"../../../../../{folder}/implementation/direct/tests/documented/names.h\"\n")).collect();
        assert!(c.contains(&format!("{names}{}\n#include \"between.h\"\n", lists.map(one_list).concat())) && c.contains("\n#include \"facts.h\"\n#include \"made_up.h\"\n") && c.contains(&format!("{{ exports_{}[at] = entry; }}", api.replace('-', "_"))), "{api}: {c}");
        assert!(of("tests/documented/signatures.c").ends_with(&format!("{names}{}{}{}\n#include \"signatures.h\"\n", one_list(lists[1]), one_list(lists[2]), one_list(lists[4]))), "{api}");
        assert_eq!(of("build.rs"), include_str!("../harness/documented/build.rs"), "{api}");
        assert!(of("Cargo.toml").contains("\nname = \"documented\"\npath = \"tests/documented/main.rs\"\nrequired-features = [\"c-caller\"]\n"), "{api}");
        assert!(report.lines().any(|line| line.starts_with(&format!("C BETWEEN {api}: {} exports, ", exports.len())) && line.ends_with(&format!(" {} interfaces of {}", within.iter().map(|folder| interfaces(folder)).sum::<usize>(), within.join(" ")))), "{api}");
        // Each API's tables, structures and constants are held to the headers, by the crate of each.
        let held = |of: &str| within.iter().map(|folder| format!("{}::{of}", folder.replace('-', "_"))).collect::<Vec<_>>().join(",");
        assert!(within.iter().all(|folder| main.contains(&format!("#[path=\"../../../../../{folder}/implementation/direct/tests/documented/laid_out.rs\"]mod{};", folder.replace('-', "_")))), "{api}");
        let aliases: Vec<String> = named.iter().map(|folder| format!("\"{}\"", folder.replace('-', "_"))).collect();
        assert!(main.contains(&format!("between_facts();assert_eq!(facts_differing(&[{}],&[{}],&[{}],HEADERS,&noted()),Vec::<String>::new());", aliases.join(","), held("ENTRIES"), held("LAYOUTS"))), "{api}: {main}");
    }
    // Each structure a crate passes is laid out for the test alone, once, and is named to C.
    for (api, structures) in [("direct3d-common", 0), ("directx-graphics-infrastructure", 1), ("direct3d-11", 1), ("direct3d-12", 1)] {
        let of = |file: &str| texts[&format!("{api}/implementation/direct/{file}")].as_str();
        assert!(!["abi.rs", "data.rs", "implementation.rs"].iter().any(|file| of(file).contains("ENTRIES:") || of(file).contains("LAYOUTS")), "{api}");
        let laid_out = of("tests/documented/laid_out.rs").split_once("= layouts! {\n").and_then(|(_, rows)| rows.split_once("\n};")).map_or("", |(rows, _)| rows);
        let mut laid_out: Vec<&str> = laid_out.lines().filter_map(|row| row.split_once(" of ")?.1.split_once(" {")).map(|(name, _)| name).collect();
        let mut named: Vec<&str> = of("tests/documented/names.h").split("size(").skip(1).filter_map(|row| row.split_once(')')).map(|(name, _)| name).collect();
        laid_out.sort_unstable();
        named.sort_unstable();
        assert!(laid_out.len() >= structures && laid_out.windows(2).all(|two| two[0] != two[1]), "{api}: {laid_out:?}");
        assert_eq!(laid_out, named, "{api}");
    }
    // Only an API of objects has calls, and only one of exports a test between its glues.
    assert!(!texts.contains_key("component-object-model/implementation/direct/tests/documented/calls.h") && !texts.contains_key("direct3d-common/implementation/direct/tests/documented/documented.c"));
    let by_hand = std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("harness/documented")).expect("the C written by hand");
    let by_hand: Vec<PathBuf> = by_hand.map(|file| file.expect("a file").path()).filter(|file| file.extension().is_some_and(|extension| extension == "h" || extension == "c")).collect();
    assert_eq!(by_hand.len(), 10);
    for file in by_hand {
        let name = file.file_name().and_then(|name| name.to_str()).expect("a name");
        assert_eq!(texts[&format!("component-object-model/implementation/direct/tests/documented/{name}")], std::fs::read_to_string(&file).expect("its text"));
    }
    // Every interface of each API is known by its id.
    assert_eq!(["direct3d-common", "directx-graphics-infrastructure", "direct3d-11", "direct3d-12"].map(interfaces), [2, 47, 77, 14]);
}

/// Returns the folder of the Windows C library's files that zig carries, as `zig env` tells its library's.
fn windows_library() -> PathBuf {
    let told = Command::new("zig").arg("env").output().expect("zig: run inside `nix develop`");
    let text = String::from_utf8(told.stdout).expect("text");
    let line = text.lines().find(|line| line.contains("lib_dir")).expect("its library's folder");
    Path::new(line.split('"').rev().nth(1).expect("a path")).join("libc/mingw/lib-common")
}

/// Checks that each export the calling glue links or looks up is one of the library it takes it from, as MinGW-w64's definition of that library has it.
///
/// One export is newer than the definitions: its page says which library has it
/// (<https://learn.microsoft.com/windows/win32/api/dxgi1_6/nf-dxgi1_6-dxgidisablevblankvirtualization>, "DLL: Dxgi.dll").
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_export_is_one_of_its_library() {
    let (_, texts) = direct3d_set("exports");
    let every = [
        ("directx-graphics-infrastructure", "dxgi", &["CreateDXGIFactory", "CreateDXGIFactory1", "CreateDXGIFactory2", "DXGIDeclareAdapterRemovalSupport", "DXGIDisableVBlankVirtualization", "DXGIGetDebugInterface1"][..]),
        ("direct3d-11", "d3d11", &["D3D11CreateDevice", "D3D11CreateDeviceAndSwapChain"]),
        ("direct3d-12", "d3d12", &["D3D12CreateDevice"]),
    ];
    for (api, library, exports) in every {
        let defined = std::fs::read_to_string(windows_library().join(format!("{library}.def"))).expect("the library's definition");
        assert!(defined.lines().any(|line| line == format!("LIBRARY \"{library}.dll\"")), "{library}");
        let serve: String = texts[&format!("{api}/implementation/direct/serve.rs")].split_whitespace().collect();
        let after = |mark: &str, end: &str| serve.split(mark).skip(1).filter_map(|rest| rest.split(end).next()).map(str::to_string).collect::<Vec<_>>();
        let linked = after("#[link_name=\"", "\"");
        let looked_up = after("GetProcAddress(module,c\"", "\"");
        assert!(linked.iter().all(|export| defined.lines().any(|line| line == export)), "{api}: {linked:?}");
        assert_eq!(looked_up, if api == "directx-graphics-infrastructure" { vec!["DXGIDisableVBlankVirtualization"] } else { Vec::new() });
        let mut every = [linked, looked_up].concat();
        every.sort();
        assert_eq!(every, exports, "{api}");
        // They are taken from that library, by its name for the linker, or for the system.
        let from = if exports.len() > 2 { vec![library, "kernel32"] } else { vec![library] };
        assert_eq!(after("#[link(name=\"", "\""), from);
        let units: Vec<String> = format!("{library}.dll\0").encode_utf16().map(|unit| unit.to_string()).collect();
        assert_eq!(after("constSYSTEM_MODULE:[u16;", "];"), if from.len() > 1 { vec![format!("{}]=[{}", units.len(), units.join(","))] } else { Vec::new() });
        // Each function stands under its own name: `system_` and that in snake case, whose letters are the export's.
        for (export, declared) in after("#[link_name=\"", "(").iter().filter_map(|declared| declared.split_once("\"]fnsystem_")) {
            assert_eq!(letters(declared), letters(export), "{api}");
        }
    }
}

/// Checks that every function C calls or is called by is of the system's calling convention, which the headers give each (signatures.h compares it).
#[test]
#[ignore = "needs GAC_WINMD"]
fn each_function_c_calls_or_is_called_by_is_of_the_systems_convention() {
    let (_, texts) = direct3d_set("conventions");
    let mut held = 0;
    for (file, text) in texts.iter().filter(|(file, _)| file.contains("/implementation/direct/") && !file.contains("/tests/") && file.ends_with(".rs")) {
        let conventions: Vec<&str> = text.split("extern \"").skip(1).filter_map(|rest| rest.split('"').next()).collect();
        // (The C library's own `memcpy` is of C's, where the glue copies what another party may change.)
        let others: Vec<&str> = conventions.iter().filter(|convention| **convention != "system").copied().collect();
        assert_eq!(others, if file == "component-object-model/implementation/direct/pointers.rs" { vec!["C"] } else { Vec::new() }, "{file}");
        held += conventions.len();
        // An entry of a table is a function, and none is of Rust's own convention.
        for table in text.split("\n#[repr(C)]\npub").skip(1).filter(|table| table.lines().next().is_some_and(|line| line.contains("Table {"))) {
            let entries = table.split("\n}\n").next().unwrap_or_default().split_whitespace().collect::<Vec<_>>().join(" ").replace(" pub(crate) ", " pub ");
            let entries: Vec<(&str, &str)> = entries.split(" pub ").skip(1).filter_map(|entry| entry.split_once(": ")).collect();
            assert!(entries.len() > 1 && entries.iter().filter(|(name, _)| *name != "unknown").all(|(_, ty)| ty.starts_with("unsafe extern \"system\" fn(")), "{file}: {entries:?}");
        }
    }
    assert!(held > 1000, "{held} functions");
}

/// Checks the first lines of the reports of Gallium's crate, counted here from the files written with them. It needs `GAC_MESA`.
#[test]
#[ignore = "needs GAC_MESA"]
fn galliums_report_counts_what_is_written() {
    let mesa = std::env::var_os("GAC_MESA").expect("GAC_MESA (the pinned Mesa inputs) must be set");
    let in_scope = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join("gallium").join("in-scope.txt");
    let out = std::env::temp_dir().join(format!("gac-gallium-report-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("gallium").arg(in_scope).args(GALLIUM_HEADERS.map(|header| Path::new(&mesa).join(header))).arg(&out).output().expect("the generator runs");
    let read = |file: &str| std::fs::read_to_string(out.join("crates").join("gallium").join(file)).unwrap_or_default();
    let (interface, values) = (read("interface.rs"), read("values.rs"));
    let (flat, flat_header) = (read("implementation/direct/flat.rs"), read("implementation/direct/flat.h"));
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let (many, few) = of_many_arguments("gallium", &interface);
    assert!(many > 0 && few > 0, "{many} methods of many arguments, {few} of few");
    let lines = |text: &str, start: &str| text.lines().filter(|line| line.starts_with(start)).count();
    // Every kind but the screen is a type of its trait, beside Mesa's compiler; a mapped resource (`Mapped`) is the crate's own.
    let kinds = interface.split("pub trait GalliumContext").next().map_or(0, |screen| lines(screen, "    type "));
    let expected = format!(
        "GALLIUM INTERFACE: {} methods, {} structures, {kinds} kinds; left out {} fields; values: {} enumerations, {} values",
        interface.split_once("\npub trait Gallium").map_or(0, |(_, traits)| lines(traits, "    fn ")),
        lines(&interface, "pub struct ") - 1,
        lines(&interface, "    // `"),
        lines(&values, "pub struct "),
        lines(&values, "    pub const ") + lines(&values, "pub const "),
    );
    let report = String::from_utf8(run.stdout).expect("text");
    assert_eq!(report.lines().next(), Some(expected.as_str()));
    let glue = format!("GALLIUM GLUE: {} flat structures ({} with a function copying them from Mesa's), {} fields; ", lines(&flat, "pub struct Flat"), flat_header.lines().filter(|line| line.starts_with("void wc_flat_") && line.contains("_from(")).count(), lines(&flat, "    FieldLayout { "));
    assert!(report.lines().any(|line| line.starts_with(&glue)), "{glue}");
}

/// A method a text declares or writes: its name, its parameters by name and type, and its body.
struct Declared {
    name: String,
    parameters: Vec<(String, String)>,
    body: String,
}

/// Returns each method `text` declares or writes (`    fn name(&self, a: T, ..)`).
fn declared(text: &str) -> Vec<Declared> {
    let method = |rest: &str| -> Option<Declared> {
        let (name, rest) = rest.split_once('(')?;
        // The parameters end at the bracket that closes them, and one ends at a comma outside every bracket.
        let (mut depth, mut parameters, mut last) = (0, Vec::new(), String::new());
        let mut end = rest.len();
        for (at, character) in rest.char_indices() {
            depth += i32::from("(<[".contains(character)) - i32::from(")]".contains(character) || character == '>' && !last.ends_with('-'));
            if depth < 0 {
                end = at;
                break;
            }
            if depth == 0 && character == ',' {
                parameters.push(std::mem::take(&mut last));
            } else {
                last.push(character);
            }
        }
        parameters.push(last);
        let parameters = parameters.iter().filter_map(|parameter| parameter.split_once(": ")).map(|(name, ty)| (name.trim().to_string(), ty.to_string())).collect();
        Some(Declared { name: name.split('<').next().unwrap_or(name).to_string(), parameters, body: rest[end..].split("\n    }\n").next().unwrap_or_default().to_string() })
    };
    text.split("\n    fn ").skip(1).filter_map(method).collect()
}

/// Checks that Gallium's recording logs each argument of each method of both traits as it was received.
///
/// The methods are the written interface.rs's own. A context is logged by its number, or as none. It needs `GAC_MESA`.
#[test]
#[ignore = "needs GAC_MESA"]
fn galliums_recording_logs_every_argument() {
    let mesa = std::env::var_os("GAC_MESA").expect("GAC_MESA (the pinned Mesa inputs) must be set");
    let in_scope = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join("gallium").join("in-scope.txt");
    let out = std::env::temp_dir().join(format!("gac-gallium-recording-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("gallium").arg(in_scope).args(GALLIUM_HEADERS.map(|header| Path::new(&mesa).join(header))).arg(&out).output().expect("the generator runs");
    let read = |file: &str| std::fs::read_to_string(out.join("crates").join("gallium").join(file)).unwrap_or_default();
    let (interface, recording) = (read("interface.rs"), read("implementation/recording/implementation.rs"));
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let logged = declared(&recording);
    let methods = declared(interface.split_once("\npub trait Gallium").map_or("", |(_, traits)| traits));
    assert!(methods.iter().map(|method| method.parameters.len()).sum::<usize>() > methods.len(), "the parameters are read");
    for Declared { name, parameters, .. } in methods {
        let shown: String = parameters.iter().map(|(parameter, ty)| format!(" {parameter} {{{parameter}{}:?}}", if ty.contains("::Context>") { "_shown" } else { "" })).collect();
        let line = if parameters.is_empty() { format!("self.log.record(\"{name}\".to_string());") } else { format!("self.log.record(format!(\"{name}{shown}\"));") };
        assert!(logged.iter().any(|of| of.name == name && of.body.contains(&line)), "{name} does not log {line}");
    }
    // Each method that answers a flag or a number is listed as one, by which it answers apart, and no other.
    let listed = |list: &str| recording.split(&format!("pub const {list}: &[&str] = &[")).nth(1).and_then(|rest| rest.split(']').next()).map(|names| names.split('"').skip(1).step_by(2).map(str::to_string).collect::<Vec<_>>()).unwrap_or_default();
    let answering = |types: &[&str]| interface.lines().filter(|line| types.iter().any(|ty| line.ends_with(&format!(") -> {ty};")))).filter_map(|line| line.strip_prefix("    fn ")?.split('(').next()).map(str::to_string).collect::<Vec<_>>();
    assert_eq!((listed("FLAG_METHODS"), listed("NUMBER_METHODS")), (answering(&["bool"]), answering(&["u64", "values::ResetStatus"])));
}

/// Checks a few lines of Gallium's plan, each stated from Mesa's own headers (p_state.h, p_defines.h).
///
/// `pipe_color_union` is a union of three arrays and `pipe_query_result` one of eight members; `pipe_blend_color` is a
/// structure of one array. It needs `GAC_MESA`.
#[test]
#[ignore = "needs GAC_MESA"]
fn galliums_plan_names_each_union() {
    let mesa = std::env::var_os("GAC_MESA").expect("GAC_MESA (the pinned Mesa inputs) must be set");
    let in_scope = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs").join("gallium").join("in-scope.txt");
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("gallium-plan").arg(in_scope).args(GALLIUM_HEADERS.map(|header| Path::new(&mesa).join(header))).output().expect("the generator runs");
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let plan = String::from_utf8(run.stdout).expect("text");
    let unions: Vec<&str> = plan.lines().filter(|line| line.contains("union")).filter(|line| line.contains(" fields (")).collect();
    assert_eq!(unions, ["  pipe_color_union (a union): 3 fields (0 bit-fields), names objects at []", "  pipe_query_result (a union): 8 fields (0 bit-fields), names objects at []"]);
    assert_eq!(plan.lines().filter(|line| *line == "  pipe_blend_color: 1 fields (0 bit-fields), names objects at []").count(), 1);
}

/// Checks what the Khronos generation writes, and EGL's lines of its report, each counted by hand from the set (src/khronos/sets.rs).
///
/// EGL offers 15 commands and calls three more itself; eglGetDisplay, eglCreateContext and eglCreatePbufferSurface return a
/// handle, eglQueryString a text and eglGetError a number, and the other ten an EGLBoolean. It needs `GAC_KHRONOS`.
#[test]
#[ignore = "needs GAC_KHRONOS"]
fn the_khronos_generation_writes_both_apis_and_counts_egls_commands() {
    let registries: Vec<String> = std::env::var("GAC_KHRONOS").expect("GAC_KHRONOS (the pinned registries, one per line) must be set").lines().map(str::to_string).collect();
    let out = std::env::temp_dir().join(format!("gac-khronos-report-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("khronos").args(&registries).arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let written: Vec<String> = files(&out).iter().map(|file| file.to_string_lossy().into_owned()).collect();
    let values = ["egl", "opengl-es"].map(|api| (api, std::fs::read_to_string(out.join("crates").join(api).join("constants.rs")).unwrap_or_default()));
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let mut expected: Vec<String> = ["egl", "opengl-es"].iter().flat_map(|api| ["Cargo.toml", "constants.rs", "implementation/direct/Cargo.toml", "implementation/direct/calls.rs", "implementation/direct/implementation.rs", "interface.rs"].map(|file| format!("crates/{api}/{file}"))).collect();
    expected.extend(["crates/opengl-es/conformance/Cargo.toml", "crates/opengl-es/conformance/suite.rs", "crates/opengl-es/implementation/direct/tests/conformance.rs", "crates/opengl-es/implementation/direct/tests/kept.rs", "crates/opengl-es/implementation/direct/tests/arguments.rs", "crates/opengl-es/implementation/direct/tests/own_process/mod.rs", FAKE_EGL].map(str::to_string));
    expected.sort();
    let mut sorted = written;
    sorted.sort();
    assert_eq!(sorted, expected);
    // Each value's page is the registry that declares it.
    let registries: BTreeMap<&str, String> = registries.iter().filter_map(|path| Some((path.rsplit('/').next()?, std::fs::read_to_string(path).ok()?))).collect();
    let mut declared = BTreeMap::new();
    for line in values.iter().flat_map(|(_, text)| text.lines()).filter_map(|line| line.strip_prefix("/// Declared as [`")) {
        let (name, link) = line.trim_end_matches(").").split_once("`](").expect("a value and its page");
        let file = link.rsplit('/').next().unwrap_or_default();
        assert!(registries[file].contains(&format!("name=\"{name}\"")), "{file} does not declare {name}");
        *declared.entry(file).or_insert(0) += 1;
    }
    assert!(["egl.xml", "gl.xml", "gl_angle_ext.xml"].iter().all(|file| declared.get(file).is_some_and(|count| *count > 0)), "{declared:?}");
    // Each value fits the type it is written as, one the registry marks as of 64 bits too (egl.xml: EGL_FOREVER, `type="ull"`).
    for line in values.iter().flat_map(|(_, text)| text.lines()).filter_map(|line| line.strip_prefix("pub const ")) {
        let (ty, value) = line.trim_end_matches(';').split_once(": ").and_then(|(_, rest)| rest.split_once(" = ")).expect("a type and a value");
        let number = value.replace('_', "");
        let fits = match number.strip_prefix("0x") {
            Some(digits) => u64::from_str_radix(digits, 16).is_ok_and(|number| match ty {
                "u64" => true,
                "u32" => u32::try_from(number).is_ok(),
                _ => i32::try_from(number).is_ok(),
            }),
            None => match ty {
                "u64" => number.parse::<u64>().is_ok(),
                "u32" => number.parse::<u32>().is_ok(),
                _ => number.parse::<i32>().is_ok(),
            },
        };
        assert!(fits, "{line}");
    }
    assert!(values[0].1.to_lowercase().contains("\npub const forever: u64 = 0xffffffffffffffff;\n"));
    let report = String::from_utf8(run.stdout).expect("text");
    for (api, text) in &values {
        let line = format!("VALUES {api}: {}", text.matches("\npub const ").count());
        assert!(report.lines().any(|told| told == line), "{line}");
    }
    let egl = section(&report, "CRATE egl: methods 15 (+0 composed), inside 3, marks ", "VALUES opengl-es: ");
    for line in ["  return Handle: 3", "  return Success: 10", "  return Text: 1", "  return Value: 1", "  part HandlesOut: 1", "  part NullOnly: 1"] {
        assert_eq!(egl.iter().filter(|counted| **counted == line).count(), 1, "{line}");
    }
    assert_eq!(egl.iter().filter(|line| line.starts_with("  NOT OFFERED ")).count(), 5);
    assert!(egl.iter().any(|line| line.starts_with("  FORCED eglCreateContext EGL_CONTEXT_OPENGL_ROBUST_ACCESS=EGL_TRUE: ")));
    assert!(report.lines().any(|line| line.starts_with("CRATE opengl-es: methods 156 (+1 composed), inside 2, marks ")));
}

/// The pointers of the stand-in's commands it neither reads nor writes, by command and parameter, each with why.
const NOT_REACHED: [(&str, &str, &str); 5] = [
    ("VertexAttribPointer", "pointer", KEPT),
    ("VertexAttribIPointer", "pointer", KEPT),
    ("ClientWaitSync", "p0", HANDLE),
    ("DeleteSync", "p0", HANDLE),
    ("GetSynciv", "p0", HANDLE),
];
const KEPT: &str = "it is kept, and read from where a draw reads it";
const HANDLE: &str = "it is a fence's handle, which points at nothing a caller holds";

/// Checks that the OpenGL ES suite calls every method of the trait, with an argument for each parameter, and EGL's every one.
///
/// The methods are the written interface.rs files' own. Each stand-in command reads or writes through each pointer its C signature
/// takes, so that a length too short is seen. It needs `GAC_KHRONOS`.
#[test]
#[ignore = "needs GAC_KHRONOS"]
fn the_khronos_suite_and_stand_in_leave_nothing_out() {
    let registries: Vec<String> = std::env::var("GAC_KHRONOS").expect("GAC_KHRONOS (the pinned registries, one per line) must be set").lines().map(str::to_string).collect();
    let out = std::env::temp_dir().join(format!("gac-khronos-suite-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("khronos").args(&registries).arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let read = |file: &str| std::fs::read_to_string(out.join(file)).unwrap_or_default();
    let [egl, opengl_es, suite, fake] = ["crates/egl/interface.rs", "crates/opengl-es/interface.rs", "crates/opengl-es/conformance/suite.rs", FAKE_EGL].map(read);
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    let calls = suite.split("fn call_one<").nth(1).expect("the calls");
    let commas = |arguments: &str| -> usize {
        let mut depth = 0;
        arguments.chars().filter(|character| { depth += i32::from("([{".contains(*character)) - i32::from(")]}".contains(*character)); depth == 1 && *character == ',' }).count()
    };
    let library = opengl_es.split("\npub trait OpenGlEs").nth(1).and_then(|rest| rest.split("\n}").next()).expect("the trait");
    let methods: Vec<(String, usize)> = declared(library).into_iter().map(|method| (method.name, method.parameters.len())).collect();
    assert!(methods.len() > 100, "the trait's methods are read");
    for (name, parameters) in &methods {
        let made: Vec<&str> = calls.split(&format!("gl.{name}(")).skip(1).filter_map(|rest| rest.split(";\n").next()).collect();
        let [call] = made.as_slice() else { panic!("{name} is called {} times", made.len()) };
        let passed = if call.starts_with(')') { 0 } else { commas(&format!("({call}")) + 1 };
        assert_eq!(passed, *parameters, "{name} is passed {call}");
        assert!(name != "client_wait_sync" || call.ends_with(", 0)"), "a wait of a picked length could be for ever: {call}");
    }
    let (many, few) = of_many_arguments("opengl-es", &opengl_es);
    assert!(many > 0 && few > 0 && of_many_arguments("egl", &egl).0 == 0, "{many} methods of many arguments, {few} of few");
    // The suite asks each command of an extension whether it answers, by the extensions its own summary names.
    let mut of_extensions: Vec<String> = Vec::new();
    for (summary, method) in library.lines().zip(library.lines().skip(1)) {
        let Some((_, extensions)) = summary.split_once("; None where the context names none of ") else { continue };
        let name = method.trim_start().trim_start_matches("fn ").split('(').next().unwrap_or_default();
        let names: Vec<String> = extensions.trim_end_matches('.').split(", ").map(|extension| format!("\"{extension}\"")).collect();
        let row = format!("        calls.push((\"{name}\", &[{}], answered));\n", names.join(", "));
        let call = suite.split(&row).next().filter(|before| before.len() < suite.len()).and_then(|before| before.trim_end().lines().last());
        assert!(call.is_some_and(|call| call.starts_with(&format!("        let answered = gl.{name}(")) && call.ends_with(").is_some();")), "{name} is not called for {row}: {call:?}");
        of_extensions.push(extensions.trim_end_matches('.').replace(", ", " "));
    }
    assert!(!of_extensions.is_empty(), "no command of an extension is read");
    // The report lists those commands and no other, each with its extensions.
    let report = String::from_utf8(run.stdout).expect("text");
    let mut reported: Vec<String> = report.lines().filter_map(|line| line.strip_prefix("  EXTENSION ")?.split_once(": ")).map(|(_, extensions)| extensions.to_string()).collect();
    reported.sort();
    of_extensions.sort();
    assert_eq!(reported, of_extensions, "the report's commands of an extension");
    // Every method of EGL's trait has a place of the suite's counting wrapper.
    let counted = suite.split("const EGL_TRAIT_METHODS: usize = ").nth(1).and_then(|rest| rest.split(';').next()).and_then(|count| count.parse::<usize>().ok());
    assert_eq!(counted, Some(declared(&egl).len() - 1), "EGL's methods but `load`, which opens the library");
    // Each command is written from the start of a line: its type, `fake_gl`, its name, its parameters and its body.
    let commands = fake.split('\n').scan(0, |at, line| {
        let start = *at;
        *at += line.len() + 1;
        Some((start, line))
    });
    let commands = commands.filter(|(_, line)| !line.starts_with(' ') && !line.starts_with("void *fake_gl_") && line.contains(") {")).filter_map(|(start, line)| {
        let signature = line.split_once("fake_gl")?.1.split_once('(')?;
        let rest = &fake[start..];
        Some((signature, if line.ends_with('{') { rest.split("\n}\n").next()? } else { line }))
    });
    let (mut pointers, mut not_reached) = (0, Vec::new());
    for ((name, rest), body) in commands {
        for parameter in rest.split(')').next().unwrap_or_default().split(", ").filter(|parameter| parameter.contains('*')) {
            let parameter = parameter.rsplit([' ', '*']).next().unwrap_or_default();
            let used = |start: &str| body.split(start).skip(1).any(|call| call.split(';').next().unwrap_or_default().split(|character: char| !character.is_alphanumeric()).any(|word| word == parameter));
            let reached = used("fake_read(") || used("fake_write(") || used("fake_read_text(");
            not_reached.extend((!reached).then_some((name, parameter)));
            pointers += 1;
        }
    }
    assert!(pointers > 50, "the stand-in's pointers are read: {pointers}");
    assert_eq!(not_reached, NOT_REACHED.map(|(name, parameter, _)| (name, parameter)), "the pointers the stand-in reads and writes nothing through");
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

/// Checks the last line of the Mesa compiler's report, counted here from the bridge's headers and the files written, and that
/// the suite calls every method.
///
/// It needs `GAC_TREE` for the bridge's headers and the suite, both hand-written.
#[test]
#[ignore = "needs GAC_TREE"]
fn the_mesa_compilers_report_counts_what_is_written() {
    let tree = std::env::var_os("GAC_TREE").expect("GAC_TREE (the repository's root) must be set");
    let bridge = Path::new(&tree).join("crates").join("mesa-compiler").join("implementation").join("direct").join("bridge");
    let headers = ["flat.h", "bridge.h"].map(|header| bridge.join(header));
    let out = std::env::temp_dir().join(format!("gac-mesa-report-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("mesa-compiler").args(&headers).arg(&out).stderr(Stdio::null()).output().expect("the generator runs");
    let read = |file: &str| std::fs::read_to_string(out.join("crates").join("mesa-compiler").join(file)).unwrap_or_default();
    let (interface, glue) = (read("interface.rs"), read("implementation/direct/implementation.rs"));
    let _ = std::fs::remove_dir_all(&out);
    assert!(run.status.success(), "the generator fails: {}", run.status);
    // A function of the bridge is declared from the start of a line.
    let called = |rest: &str| rest.trim_start_matches(|c: char| c.is_ascii_alphanumeric() || c == '_').starts_with('(');
    let declares = |line: &&str| !line.starts_with([' ', '/', '*', '#']) && line.split("wc_").skip(1).any(called);
    let functions: usize = headers.iter().map(|header| std::fs::read_to_string(header).expect("the header").lines().filter(declares).count()).sum();
    let report = String::from_utf8(run.stdout).expect("text");
    let left_out = report.lines().filter(|line| line.starts_with("  NOT OFFERED ")).count();
    let methods: Vec<Declared> = declared(&interface).into_iter().filter(|method| method.name != "new").collect();
    let calls: BTreeSet<&str> = interface.split("/// Calls the bridge's `").skip(1).filter_map(|rest| rest.split('`').next()).collect();
    assert_eq!(calls.len() + left_out, functions, "each function of the bridge is offered or left out by name");
    // The hand-written suite calls each method of the interface, on a compiler or on what one made.
    let suite = Path::new(&tree).join("crates").join("mesa-compiler").join("conformance").join("suite.rs");
    let suite = std::fs::read_to_string(suite).expect("the suite");
    let uncalled: Vec<&str> = methods.iter().map(|method| method.name.as_str()).filter(|name| !suite.contains(&format!(".{name}("))).collect();
    assert_eq!(uncalled, Vec::<&str>::new(), "a method of the Mesa compiler the suite never calls");
    let marks = glue.matches("unsafe_code").count();
    assert!(marks > 0);
    assert_eq!(report.lines().last(), Some(format!("MESA COMPILER: functions {functions}, offered {}, marks {marks}", methods.len()).as_str()));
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

/// Checks that an unknown set fails with the known ones, and that a trait-layer set writes no direct crate.
///
/// The trait layer still writes each API's interface.rs.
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
