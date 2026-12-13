//! The recording back end's reading of packed vertex formats, stated from their layouts (WebGPU's
//! `unorm10-10-10-2`, `uint32` 10-10-10-2 and `ufloat11-11-10` as Direct3D's `R10G10B10A2` and
//! `R11G11B10_FLOAT` lay them out: red in the low bits).

use crate::draw::decode_vertex;
use wcontainers_gpu::state::VertexFormat;

/// Red, green and blue in bits 0 to 9, 10 to 19 and 20 to 29, alpha in 30 and 31: each colour field
/// 0b1000000001 (513, its highest and lowest bits), and alpha 2 (bit 31 alone), then 1 (bit 30
/// alone), so a field read a bit wide, narrow or off its place reads another value.
#[test]
fn ten_ten_ten_two_words_give_their_four_fields() {
    for (word, alpha) in [(0xa018_0601u32, 2.0), (0x6018_0601, 1.0)] {
        let bytes = word.to_le_bytes();
        assert_eq!(
            decode_vertex(VertexFormat::Uint10_10_10_2, &bytes),
            Ok(vec![513.0, 513.0, 513.0, alpha]),
            "{word:#x}"
        );
        assert_eq!(
            decode_vertex(VertexFormat::Unorm10_10_10_2, &bytes),
            Ok(vec![
                513.0 / 1023.0,
                513.0 / 1023.0,
                513.0 / 1023.0,
                alpha / 3.0
            ]),
            "{word:#x}"
        );
    }
}

/// Red and green in bits 0 to 10 and 11 to 21, each five exponent bits above six mantissa bits;
/// blue in bits 22 to 31, five above five; alpha one. Red and green 16 << 6 | 33 (2 times 1 and
/// 33/64), blue 16 << 5 | 17 (2 times 1 and 17/32): each field's highest and lowest bits set.
#[test]
fn eleven_eleven_ten_words_give_their_three_floats() {
    let bytes = 0x8461_0c21u32.to_le_bytes();
    assert_eq!(
        decode_vertex(VertexFormat::Float11_11_10, &bytes),
        Ok(vec![3.031_25, 3.031_25, 3.062_5, 1.0])
    );
}
