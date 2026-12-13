//! The container readers the Direct3D fronts use, each stated from Direct3D's own layouts: a
//! container's header, the fields of a DXBC instruction's words (d3d11TokenizedProgramFormat.hpp),
//! a program's instructions, and the views a DXIL module's resource list declares.

use std::path::Path;
use wcontainers_gpu::reflect::ScalarKind as ValueKind;
use wcontainers_shaders::container::{
    self, DxilShape, DxilView, Instruction, declared_size, dxil_views, instructions, is_container,
    token,
};

fn own(name: &str) -> Vec<u8> {
    std::fs::read(
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/own")
            .join(name),
    )
    .unwrap()
}

/// A container starts with `DXBC` and its header's size is its whole length: true and the file's
/// length for a compiled program of each route; false for the same bytes one byte on, for none, and
/// for `DXBD`; no size for bytes too short to hold one.
#[test]
fn a_container_is_known_by_its_magic_and_sized_by_its_header() {
    for name in [
        "cs_view_kinds.dxbc",
        "cs_view_kinds.dxil",
        "ps_msarray.dxil",
    ] {
        let bytes = own(name);
        assert!(is_container(&bytes), "{name}");
        assert!(!is_container(&bytes[1..]), "{name}");
        assert_eq!(declared_size(&bytes), Some(bytes.len() as u32), "{name}");
    }
    assert!(!is_container(&[]));
    assert!(!is_container(b"DXBD"));
    assert_eq!(declared_size(b"DXBC"), None);
}

/// The fields of an instruction's first word: the opcode in bits 0 to 10, a declaration's
/// resource dimension in bits 11 to 15, a hull program's control point count in bits 11 to 16, the
/// length in words in bits 24 to 30, and an extended word following where bit 31 is set; an
/// operand's index count in bits 20 and 21; a return type word's x type in bits 0 to 3.
#[test]
fn an_instructions_words_give_their_fields_where_direct3d_puts_them() {
    // dcl_resource (88) of a 2D texture (3), 4 words, with an extended word.
    let declaration = 0x8000_0000 | 4 << 24 | 3 << 11 | 88;
    assert_eq!(token::opcode(declaration), 88);
    assert_eq!(token::resource_dimension(declaration), 3);
    assert_eq!(token::length(declaration), 4);
    assert!(token::extended(declaration));
    // dcl_input_control_point_count (147) of 32 points, 1 word.
    let points = 1 << 24 | 32 << 11 | 147;
    assert_eq!(token::control_points(points), 32);
    assert!(!token::extended(points));
    // An operand with two indices; bit 0 set, so nothing above bit 30 is read from below.
    let operand = 2 << 20 | 1;
    assert_eq!(token::indices(operand), 2);
    assert!(!token::extended(operand));
    assert!(token::extended(0x8000_0000));
    // Return types: x unsigned integer (4), the others float (5).
    assert_eq!(token::return_type(0x5554), 4);
    assert_eq!(token::return_type(0x5552), 2);
}

/// A program's code chunk contents: a version word, a length word, then
/// - `dcl_resource` with an extended opcode word, an operand word with an extended word and one
///   index, and that index (5 words; its first operand's index at word 4, one of them);
/// - custom data (opcode 53), whose length (4 words, its first two included) is its next word;
/// - `ret` (62), 1 word.
///
/// Read as three instructions of 5, 4 and 1 words, each its own bytes; a program whose next
/// instruction has no length ends in `Err` after the ones before it.
#[test]
fn a_programs_instructions_are_read_by_their_lengths() {
    let words: [u32; 12] = [
        0x0005_0050,
        12,
        0x8000_0000 | 5 << 24 | 3 << 11 | 88,
        0,
        0x8000_0000 | 1 << 20,
        0,
        7,
        53,
        4,
        0xaaaa,
        0xbbbb,
        1 << 24 | 62,
    ];
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let read: Vec<Instruction<'_>> = instructions(&bytes).map(Result::unwrap).collect();
    assert_eq!(
        read.iter().map(Instruction::words).collect::<Vec<_>>(),
        [5, 4, 1]
    );
    assert_eq!(read[0].bytes(), &bytes[8..28]);
    assert_eq!(read[1].bytes(), &bytes[28..44]);
    assert_eq!(read[2].bytes(), &bytes[44..48]);
    assert_eq!(read[0].operand_indices(), Some((4, 1)));
    assert_eq!(read[0].word(4), Some(7));
    assert_eq!(read[1].word(3), Some(0xbbbb));
    // An operand whose extended word runs past the instruction: no indices.
    let cut = [0x8000_0000 | 3 << 24 | 88u32, 0, 0x8000_0000 | 1 << 20];
    let cut: Vec<u8> = [0x0005_0050u32, 5]
        .iter()
        .chain(&cut)
        .flat_map(|w| w.to_le_bytes())
        .collect();
    let only = instructions(&cut).next().unwrap().unwrap();
    assert_eq!(only.operand_indices(), None);
    // An instruction of no length ends the reading.
    let mut zero = bytes.clone();
    zero[44..48].copy_from_slice(&62u32.to_le_bytes());
    let read: Vec<_> = instructions(&zero).collect();
    assert_eq!(read.len(), 3);
    assert!(read[..2].iter().all(Result::is_ok));
    assert_eq!(read[2].as_ref().err(), Some(&container::Malformed));
}

/// The views of a DXIL module's resource list, in its order: `cs_view_kinds` (views.hlsl) samples
/// float, unsigned and signed 2D textures at t0, t1 and t2 and writes an unsigned 2D texture at u0;
/// `ps_msarray` (msarray.hlsl) reads a float multisampled array texture at t0. A DXBC program has
/// no DXIL module: none.
#[test]
fn a_dxil_modules_views_are_its_resource_lists() {
    let view = |shape, register, value| DxilView {
        shape,
        space: 0,
        register,
        count: 1,
        value: Some(value),
    };
    let kinds = dxil_views(&own("cs_view_kinds.dxil")).expect("views");
    assert_eq!(
        kinds.views,
        Some(vec![
            view(DxilShape::Texture, 0, ValueKind::Float),
            view(DxilShape::Texture, 1, ValueKind::Uint),
            view(DxilShape::Texture, 2, ValueKind::Sint),
        ])
    );
    assert_eq!(
        kinds.storage,
        Some(vec![view(DxilShape::Texture, 0, ValueKind::Uint)])
    );
    let layers = dxil_views(&own("ps_msarray.dxil")).expect("views");
    assert_eq!(
        layers.views,
        Some(vec![view(
            DxilShape::MultisampledArray,
            0,
            ValueKind::Float
        )])
    );
    assert_eq!(dxil_views(&own("cs_view_kinds.dxbc")), None);
}
