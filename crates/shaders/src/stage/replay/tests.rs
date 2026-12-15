//! The geometry replay's own reading of strips: the primitives a strip of indices makes, as the
//! stage helper's strip program lists them, and the indices read back from a buffer for it.

use super::*;
use wcontainers_gpu::StandaloneGpu;
use wcontainers_gpu::resource::{BufferDesc, MapIntent, WriteMode};
use wcontainers_gpu_recording::{Recorder, RecorderConfig};

const RESTART: u32 = u32::MAX;

/// A strip's triangles in order, each odd one with its last two vertices swapped
/// ([`listed_indices`]' documentation): five indices make three triangles.
#[test]
fn a_strip_lists_its_triangles_with_odd_ones_swapped() {
    assert_eq!(
        listed_strip(&[0, 1, 2, 3, 4], RESTART, 3),
        [0, 1, 2, 1, 3, 2, 2, 3, 4]
    );
}

/// A restart index ends a strip: the next strip starts after it, its first triangle even again,
/// and a restart at the very start lists the strip after it alone.
#[test]
fn a_restart_starts_a_new_strip() {
    assert_eq!(
        listed_strip(&[0, 1, 2, 3, RESTART, 4, 5, 6, 7], RESTART, 3),
        [0, 1, 2, 1, 3, 2, 4, 5, 6, 5, 7, 6]
    );
    assert_eq!(listed_strip(&[RESTART, 0, 1, 2], RESTART, 3), [0, 1, 2]);
}

/// A line strip's segments are listed in order, never swapped.
#[test]
fn a_line_strip_lists_its_segments_in_order() {
    assert_eq!(listed_strip(&[5, 6, 7, 8], RESTART, 2), [5, 6, 6, 7, 7, 8]);
}

fn recorder() -> Recorder {
    <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None }).expect("a recording back end")
}

/// Indices read back from a place off a word: 16-bit indices 10 to 17 in a buffer, the strip from
/// place 3 (byte 6) of three indices, listed as one triangle of indices 13, 14 and 15, and from
/// place 1 (byte 2) as 11, 12 and 13; and 8-bit
/// indices from place 5 of four, two triangles, the second swapped.
#[test]
fn indices_read_from_a_place_off_a_word_are_the_strips() {
    let mut b = recorder();
    let make = |b: &mut Recorder, bytes: &[u8]| {
        let buffer = b
            .create_buffer(&BufferDesc {
                size: bytes.len() as u64,
                usage: BufferUsage::INDEX | BufferUsage::COPY_SRC | BufferUsage::COPY_DST,
                intent: MapIntent::Rarely,
            })
            .expect("create_buffer");
        b.write_buffer(&buffer, 0, bytes, WriteMode::Ordered);
        buffer
    };
    let wide: Vec<u8> = (10u16..18).flat_map(|i| i.to_le_bytes()).collect();
    let buffer = make(&mut b, &wide);
    let index = IndexBinding {
        buffer: &buffer,
        offset: 0,
        format: IndexFormat::U16,
    };
    let listed = listed_indices(&mut b, &index, (3, 3), 3).expect("listed_indices");
    assert_eq!(listed, [13, 14, 15]);
    // From place 1 (byte 2), inside the first word.
    let listed = listed_indices(&mut b, &index, (1, 3), 3).expect("listed_indices");
    assert_eq!(listed, [11, 12, 13]);
    let narrow: Vec<u8> = (20u8..32).collect();
    let buffer = make(&mut b, &narrow);
    let index = IndexBinding {
        buffer: &buffer,
        offset: 0,
        format: IndexFormat::U8,
    };
    let listed = listed_indices(&mut b, &index, (5, 4), 3).expect("listed_indices");
    assert_eq!(listed, [25, 26, 27, 26, 28, 27]);
}

/// A global array of arrays is what [`nested_array`] finds; a flat array, an array of vectors or a
/// structure holding an array is not one.
#[test]
fn only_a_global_array_of_arrays_is_nested() {
    let nested = |globals: &str| {
        let module = naga::front::wgsl::parse_str(&alloc::format!(
            "{globals}\n@vertex fn vs() -> @builtin(position) vec4<f32> {{ return vec4<f32>(); }}"
        ))
        .expect("parses");
        nested_array(&module)
    };
    assert!(nested("var<private> a: array<array<f32, 2>, 3>;"));
    assert!(!nested("var<private> a: array<f32, 3>;"));
    assert!(!nested("var<private> a: array<vec4<f32>, 3>;"));
    assert!(!nested(
        "struct S { a: array<f32, 2> }\nvar<private> s: array<S, 3>;"
    ));
}
