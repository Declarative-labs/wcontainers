//! Decoded BC blocks, stated from the BC formats' definitions.
//!
//! BC blocks decoded as the block compression formats define them (Direct3D's and Vulkan's
//! format pages), stated for blocks whose interpolated values are whole numbers, so every exact
//! decoder gives them; and the format each BC format is held in when decoded.
//!
//! Needs no device.

use crate::blocks::{decode_block, decoded};
use wcontainers_gpu::format::Format;

/// A 5:6:5 colour's eight-bit channels as BC1 expands them: the top bits again below.
fn expand(c: u16) -> [u8; 3] {
    let (r, g, b) = ((c >> 11) & 31, (c >> 5) & 63, c & 31);
    [
        ((r << 3) | (r >> 2)) as u8,
        ((g << 2) | (g >> 4)) as u8,
        ((b << 3) | (b >> 2)) as u8,
    ]
}

/// A BC1 colour block: the two endpoints, then a 2-bit index a texel, texel 0 lowest.
fn colour_block(c0: u16, c1: u16, indices: [u8; 16]) -> [u8; 8] {
    let word = indices
        .iter()
        .enumerate()
        .fold(0u32, |w, (i, &k)| w | (u32::from(k) << (2 * i)));
    let mut b = [0; 8];
    b[..2].copy_from_slice(&c0.to_le_bytes());
    b[2..4].copy_from_slice(&c1.to_le_bytes());
    b[4..].copy_from_slice(&word.to_le_bytes());
    b
}

/// A BC3 or BC4 channel block: the two endpoints, then a 3-bit index a texel, texel 0 lowest.
fn channel_block(a0: u8, a1: u8, indices: [u8; 16]) -> [u8; 8] {
    let bits = indices
        .iter()
        .enumerate()
        .fold(0u64, |w, (i, &k)| w | (u64::from(k) << (3 * i)));
    let mut b = [0; 8];
    b[0] = a0;
    b[1] = a1;
    b[2..].copy_from_slice(&bits.to_le_bytes()[..6]);
    b
}

/// Indices 0 to 3 again and again.
const FOUR: [u8; 16] = [0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3, 0, 1, 2, 3];
/// Indices 0 to 7 twice.
const EIGHT: [u8; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 0, 1, 2, 3, 4, 5, 6, 7];

fn decode(format: Format, block: &[u8]) -> Vec<u8> {
    let held = decoded(format).expect("a BC format");
    let texel = wcontainers_gpu::format::FORMAT_FACTS[held as usize].block.2 as usize;
    let mut out = vec![0; 16 * texel];
    decode_block(format, block, &mut out);
    out
}

/// Endpoints of the first kind give four colours, of the second three.
///
/// BC1 with the first endpoint greater: four colours, the two between at thirds. Pure red and
/// pure blue make thirds of 255, whole numbers. With the first not greater: three colours, the
/// middle at the half (132, a 5-bit 16, halves to 66), and transparent black.
#[test]
fn bc1_blocks_decode_to_their_four_or_three_colours() {
    let (red, blue) = (0xf800u16, 0x001fu16);
    assert_eq!(expand(red), [255, 0, 0]);
    let want4: [[u8; 4]; 4] = [
        [255, 0, 0, 255],
        [0, 0, 255, 255],
        [170, 0, 85, 255],
        [85, 0, 170, 255],
    ];
    let got = decode(Format::Bc1RgbaUnorm, &colour_block(red, blue, FOUR));
    assert_eq!(
        got,
        FOUR.iter()
            .flat_map(|&k| want4[k as usize])
            .collect::<Vec<_>>()
    );
    let half_red = 16u16 << 11;
    assert_eq!(expand(half_red), [132, 0, 0]);
    let want3: [[u8; 4]; 4] = [
        [0, 0, 0, 255],
        [132, 0, 0, 255],
        [66, 0, 0, 255],
        [0, 0, 0, 0],
    ];
    for format in [Format::Bc1RgbaUnorm, Format::Bc1RgbaUnormSrgb] {
        let got = decode(format, &colour_block(0, half_red, FOUR));
        assert_eq!(
            got,
            FOUR.iter()
                .flat_map(|&k| want3[k as usize])
                .collect::<Vec<_>>(),
            "{format:?}"
        );
    }
}

/// A 4-bit alpha a texel, then four colours whatever the endpoints' order.
///
/// BC2: a 4-bit alpha a texel (times 17), then a BC1 colour block always in its four-colour
/// form, even when the first endpoint is not the greater.
#[test]
fn bc2_blocks_take_each_texels_alpha_and_four_colours() {
    let alphas: [u8; 16] = std::array::from_fn(|i| i as u8);
    let alpha_bits = alphas
        .iter()
        .enumerate()
        .fold(0u64, |w, (i, &a)| w | (u64::from(a) << (4 * i)));
    let (red, blue) = (0xf800u16, 0x001fu16);
    let colours: [[u8; 3]; 4] = [[0, 0, 255], [255, 0, 0], [85, 0, 170], [170, 0, 85]];
    let mut block = alpha_bits.to_le_bytes().to_vec();
    block.extend(colour_block(blue, red, FOUR));
    let want: Vec<u8> = (0..16)
        .flat_map(|i| {
            let [r, g, b] = colours[FOUR[i] as usize];
            [r, g, b, alphas[i] * 17]
        })
        .collect();
    assert_eq!(decode(Format::Bc2RgbaUnorm, &block), want);
}

/// BC3 alpha is interpolated in sevenths or fifths.
///
/// BC3: an alpha block like BC4's, eight values when the first endpoint is greater (252 and 0:
/// sevenths of 252 are whole), six and the two ends otherwise; then a four-colour BC1 block.
#[test]
fn bc3_blocks_interpolate_alpha_in_sevenths_or_fifths() {
    let (red, blue) = (0xf800u16, 0x001fu16);
    let colours: [[u8; 3]; 4] = [[255, 0, 0], [0, 0, 255], [170, 0, 85], [85, 0, 170]];
    let eight: [u8; 8] = [252, 0, 216, 180, 144, 108, 72, 36];
    // 0 and 250: fifths of 250 are whole; then 0 and 255.
    let six: [u8; 8] = [0, 250, 50, 100, 150, 200, 0, 255];
    for (a0, a1, values) in [(252, 0, eight), (0, 250, six)] {
        let mut block = channel_block(a0, a1, EIGHT).to_vec();
        block.extend(colour_block(red, blue, FOUR));
        let want: Vec<u8> = (0..16)
            .flat_map(|i| {
                let [r, g, b] = colours[FOUR[i] as usize];
                [r, g, b, values[EIGHT[i] as usize]]
            })
            .collect();
        assert_eq!(decode(Format::Bc3RgbaUnorm, &block), want, "{a0} {a1}");
    }
}

/// BC4 and BC5 unsigned: the same channel blocks, held as 16-bit floats of the value over 255.
#[test]
fn bc4_and_bc5_blocks_hold_their_values_over_255() {
    let eight: [u8; 8] = [252, 0, 216, 180, 144, 108, 72, 36];
    let half = |v: u8| half::f16::from_f32(f32::from(v) / 255.0).to_le_bytes();
    let block = channel_block(252, 0, EIGHT);
    let want: Vec<u8> = EIGHT
        .iter()
        .flat_map(|&k| half(eight[k as usize]))
        .collect();
    assert_eq!(decode(Format::Bc4RUnorm, &block), want);
    let six: [u8; 8] = [0, 250, 50, 100, 150, 200, 0, 255];
    let mut two = block.to_vec();
    two.extend(channel_block(0, 250, EIGHT));
    let want: Vec<u8> = EIGHT
        .iter()
        .flat_map(|&k| [half(eight[k as usize]), half(six[k as usize])])
        .flatten()
        .collect();
    assert_eq!(decode(Format::Bc5RgUnorm, &two), want);
}

/// Each BC format is held in its own decoded format.
///
/// The format each BC format is held in decoded, as blocks.rs `decoded` states it, and none for
/// any other format.
#[test]
fn bc_formats_are_held_in_their_decoded_formats() {
    use Format::*;
    let rows = [
        (Bc1RgbaUnorm, Rgba8Unorm),
        (Bc2RgbaUnorm, Rgba8Unorm),
        (Bc3RgbaUnorm, Rgba8Unorm),
        (Bc7RgbaUnorm, Rgba8Unorm),
        (Bc1RgbaUnormSrgb, Rgba8UnormSrgb),
        (Bc2RgbaUnormSrgb, Rgba8UnormSrgb),
        (Bc3RgbaUnormSrgb, Rgba8UnormSrgb),
        (Bc7RgbaUnormSrgb, Rgba8UnormSrgb),
        (Bc4RUnorm, R16Float),
        (Bc4RSnorm, R16Float),
        (Bc5RgUnorm, Rg16Float),
        (Bc5RgSnorm, Rg16Float),
        (Bc6hRgbUfloat, Rgba16Float),
        (Bc6hRgbFloat, Rgba16Float),
    ];
    for (bc, held) in rows {
        assert_eq!(decoded(bc), Some(held), "{bc:?}");
    }
    for other in [Rgba8Unorm, R16Float, Depth32Float, R32Uint] {
        assert_eq!(decoded(other), None, "{other:?}");
    }
}
