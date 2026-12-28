//! What the Direct3D 12 front reads from the declarations of every real shader container the
//! crates hold (the shaders crate's own corpus and the graphics test's shaders): typed views and
//! multisampled arrays, one line per container and element, against the answers recorded in
//! declared.expected: before views were kept as ranges, and for each container a corpus gained
//! since, when it was added. `WC_RECORD_DECLARED=1` writes the file.
//!
//! Containers are named relative to the repository's crates folder, so the recorded names do not
//! depend on where this crate sits under it.

use std::fmt::Write;
use std::ops::Range;
use std::path::{Path, PathBuf};
use wcontainers_direct3d_12_translated::dxbc::{self, TypedView};
use wcontainers_gpu::reflect::SlotKind;

/// The folders of containers, relative to the repository's crates folder.
const CORPORA: [&str; 3] = [
    "shaders/tests/own",
    "graphics-test/shaders/dxbc",
    "graphics-test/shaders/dxil",
];

/// The name of the folder that holds every crate of the repository.
const CRATES_FOLDER: &str = "crates";

/// The repository's crates folder: the nearest folder named `crates` that holds this crate.
fn crates_folder() -> PathBuf {
    crates_folder_of(Path::new(env!("CARGO_MANIFEST_DIR")))
}

/// The nearest folder named `crates` that holds `manifest_folder`.
fn crates_folder_of(manifest_folder: &Path) -> PathBuf {
    manifest_folder
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == CRATES_FOLDER))
        .expect("this crate sits under the repository's crates folder")
        .to_path_buf()
}

/// `path` relative to `crates`, named with `/` on every host, as declared.expected holds them.
fn name_under(crates: &Path, path: &Path) -> String {
    path.strip_prefix(crates)
        .unwrap()
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

/// Root signature ranges for the arrays declared without a length, in spaces 0 to 3.
fn ranges() -> Vec<(SlotKind, u32, Range<u32>)> {
    let kinds = [SlotKind::Texture, SlotKind::Storage];
    (0..4)
        .flat_map(|space| kinds.map(|k| (k, space, 0..64)))
        .collect()
}

/// Each element of `views` as (storage, buffer, slot, kind).
fn elements(views: &[TypedView]) -> Vec<String> {
    views
        .iter()
        .flat_map(|v| v.slots.clone().map(move |s| (v, s)))
        .map(|(v, s)| format!("{} {} {s} {:?}", v.storage as u8, v.buffer as u8, v.kind))
        .collect()
}

/// Each slot of `arrays`.
fn slots(arrays: &[Range<u32>]) -> Vec<u32> {
    arrays.iter().flat_map(|r| r.clone()).collect()
}

fn containers(crates: &Path) -> Vec<PathBuf> {
    let mut all: Vec<PathBuf> = CORPORA
        .iter()
        .flat_map(|dir| std::fs::read_dir(crates.join(dir)).unwrap())
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "dxbc" || e == "dxil"))
        .collect();
    all.sort();
    all
}

fn answers(crates: &Path) -> String {
    let ranges = ranges();
    let mut out = String::new();
    for path in containers(crates) {
        let code = std::fs::read(&path).unwrap();
        let name = name_under(crates, &path);
        for (label, r) in [("", &[][..]), ("ranged ", &ranges[..])] {
            let views = dxbc::typed_views(&code, r).map(|v| elements(&v));
            let arrays = dxbc::multisampled_arrays(&code, r).map(|a| slots(&a));
            writeln!(out, "{name} {label}dxbc {views:?} {arrays:?}").unwrap();
        }
        let unbounded = dxbc::declares_unbounded_array(&code);
        let (views, arrays) = wcontainers_direct3d_12_translated::dxil::declared(&code);
        let views = views.map(|v| elements(&v));
        let arrays = arrays.map(|a| slots(&a));
        writeln!(out, "{name} dxil {unbounded} {views:?} {arrays:?}").unwrap();
    }
    out
}

#[test]
fn the_crates_folder_is_the_one_that_holds_this_crate() {
    let crates = crates_folder();
    assert_eq!(crates.file_name().unwrap(), CRATES_FOLDER);
    assert_eq!(
        name_under(&crates, Path::new(env!("CARGO_MANIFEST_DIR"))),
        "direct3d-12/implementation/translated"
    );
}

#[test]
fn the_crates_folder_is_the_nearest_one_holding_the_crate() {
    let manifest = Path::new("/a/crates/b/crates/direct3d-12/implementation/translated");
    assert_eq!(crates_folder_of(manifest), Path::new("/a/crates/b/crates"));
    let manifest = Path::new("/a/crates-old/crates/direct3d-12");
    assert_eq!(crates_folder_of(manifest), Path::new("/a/crates-old/crates"));
}

#[test]
fn a_container_is_named_from_the_crates_folder_whatever_lies_above_it() {
    for crates in ["/a/crates", "/a/crates/b/crates"] {
        let crates = Path::new(crates);
        let path = crates.join("graphics-test/shaders/dxbc/x.dxbc");
        assert_eq!(
            name_under(crates, &path),
            "graphics-test/shaders/dxbc/x.dxbc"
        );
    }
}

#[test]
fn real_containers_declare_what_they_did_before_ranges() {
    let expected = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/declared.expected");
    let crates = crates_folder();
    let got = answers(&crates);
    if std::env::var_os("WC_RECORD_DECLARED").is_some() {
        std::fs::write(expected, &got).unwrap();
    }
    let want = std::fs::read_to_string(expected).unwrap();
    let found = containers(&crates);
    for dir in CORPORA {
        assert!(
            found.iter().any(|p| p.starts_with(crates.join(dir))),
            "no containers in {dir}"
        );
    }
    // Every container answers as recorded, and a container a corpus gains fails until its answers
    // are recorded (`WC_RECORD_DECLARED`) and reviewed.
    for (line, (g, w)) in got.lines().zip(want.lines()).enumerate() {
        assert_eq!(g, w, "line {}", line + 1);
    }
    assert_eq!(got.lines().count(), want.lines().count(), "containers");
}
