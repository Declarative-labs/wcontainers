//! Decoded BC blocks, stated from the BC formats' definitions.
//!
//! BC blocks decoded as the block compression formats define them (Direct3D's and Vulkan's
//! format pages), stated for blocks whose interpolated values are whole numbers, so every exact
//! decoder gives them; and the format each BC format is held in when decoded.
//!
//! Needs no device.

use crate::blocks::{decode_block, decoded};
use wcontainers_gpu::format::Format;

/// A 5:6:5 colour's channels as 8-bit UNORM values.
///
/// A 5:6:5 colour's eight-bit channels: each UNORM value converted to 8 bits, rounded to nearest
/// (the UNORM conversion rule of Direct3D's and Vulkan's format pages).
fn expand(c: u16) -> [u8; 3] {
    let (r, g, b) = ((c >> 11) & 31, (c >> 5) & 63, c & 31);
    let to8 = |v: u16, max: u16| ((u32::from(v) * 255 + u32::from(max) / 2) / u32::from(max)) as u8;
    [to8(r, 31), to8(g, 63), to8(b, 31)]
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

/// BC4 and BC5 signed: endpoints are signed bytes, a value is the byte over 127 (Direct3D's and
/// Vulkan's format pages). With the first endpoint greater, eight values (70 and -56: sevenths of
/// 126 are whole); otherwise six and the two ends, -1 and 1 (-50 and 50: fifths of 100).
#[test]
fn signed_bc4_and_bc5_blocks_hold_their_values_over_127() {
    let eight: [i8; 8] = [70, -56, 52, 34, 16, -2, -20, -38];
    let six: [i8; 8] = [-50, 50, -30, -10, 10, 30, -127, 127];
    let half = |v: i8| half::f16::from_f32(f32::from(v) / 127.0).to_le_bytes();
    let byte = |v: i8| v.to_le_bytes()[0];
    let red = channel_block(byte(70), byte(-56), EIGHT);
    let want: Vec<u8> = EIGHT
        .iter()
        .flat_map(|&k| half(eight[k as usize]))
        .collect();
    assert_eq!(decode(Format::Bc4RSnorm, &red), want);
    let mut two = red.to_vec();
    two.extend(channel_block(byte(-50), byte(50), EIGHT));
    let want: Vec<u8> = EIGHT
        .iter()
        .flat_map(|&k| [half(eight[k as usize]), half(six[k as usize])])
        .flatten()
        .collect();
    assert_eq!(decode(Format::Bc5RgSnorm, &two), want);
}

/// Fields packed lowest bit first into a 128-bit block, as BC6H and BC7 lay theirs out.
#[derive(Default)]
struct Bits {
    word: u128,
    at: u32,
}

impl Bits {
    fn put(&mut self, value: u32, width: u32) -> &mut Self {
        self.word |= u128::from(value) << self.at;
        self.at += width;
        self
    }

    /// The texels' indices: 4 bits each, the anchor (texel 0) one bit fewer.
    fn indices(&mut self, indices: [u32; 16]) -> [u8; 16] {
        for (i, k) in indices.into_iter().enumerate() {
            self.put(k, if i == 0 { 3 } else { 4 });
        }
        assert_eq!(self.at, 128, "a whole block");
        self.word.to_le_bytes()
    }
}

/// The 4-bit index weights of BC6H and BC7, in 64ths.
const WEIGHTS4: [u32; 16] = [0, 4, 9, 13, 17, 21, 26, 30, 34, 38, 43, 47, 51, 55, 60, 64];

/// Two endpoints weighted by `w` 64ths, rounded, as BC6H and BC7 interpolate.
fn interpolate(a: u32, b: u32, w: u32) -> u32 {
    (a * (64 - w) + b * w + 32) >> 6
}

/// Texel `i` takes index `i` (the anchor, 0, fits its 3 bits).
const EACH_ITS_OWN: [u32; 16] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

/// A BC6H block of mode 11 decodes each texel from its own weight between two endpoints.
///
/// Mode 11 (mode bits 00011): one region, 10-bit endpoints with no transform, 4-bit indices.
/// Unsigned: an endpoint of 0 stays 0, of 1023 becomes 0xffff, any other x becomes
/// `(x << 16 | 0x8000) >> 10`; the interpolated value scaled by 31/64 is a half's bits, alpha 1.
/// Texel `i` takes index `i`, so every texel of every row differs.
#[test]
fn bc6h_mode_11_blocks_decode_each_texel_by_its_weight() {
    let (e0, e1) = ([0u32, 512, 1023], [1023u32, 512, 100]);
    let mut bits = Bits::default();
    bits.put(0b00011, 5);
    for &v in e0.iter().chain(&e1) {
        bits.put(v, 10);
    }
    let block = bits.indices(EACH_ITS_OWN);
    let unquantize = |x: u32| match x {
        0 => 0,
        1023 => 0xffff,
        x => ((x << 16) + 0x8000) >> 10,
    };
    let one = half::f16::ONE.to_bits();
    let want: Vec<u8> = WEIGHTS4
        .iter()
        .flat_map(|&w| {
            let c = |k: usize| {
                ((interpolate(unquantize(e0[k]), unquantize(e1[k]), w) * 31) >> 6) as u16
            };
            [c(0), c(1), c(2), one]
        })
        .flat_map(u16::to_le_bytes)
        .collect();
    // Two texels worked through: green stays 512's 32800 scaled, 15887; red ends at 0xffff's.
    assert_eq!(&want[2..4], &15887u16.to_le_bytes());
    assert_eq!(
        &want[15 * 8..15 * 8 + 2],
        &(((0xffffu32 * 31) >> 6) as u16).to_le_bytes()
    );
    assert_eq!(decode(Format::Bc6hRgbUfloat, &block), want);
}

/// A signed BC6H block of mode 11 decodes each texel from its own weight between two endpoints.
///
/// Mode 11 as above, its 10-bit endpoints two's complement. Signed (the BC6H format page): 0
/// stays 0, a magnitude of 511 or more becomes 0x7fff, any other x becomes `((x << 15) + 0x4000)
/// >> 9`, each keeping its sign; the interpolated value's magnitude scaled by 31/32 is a half's
/// bits, the sign in its top bit, alpha 1.
#[test]
fn signed_bc6h_mode_11_blocks_decode_each_texel_by_its_weight() {
    let (e0, e1) = ([0i32, 200, 511], [-300i32, 200, -512]);
    let mut bits = Bits::default();
    bits.put(0b00011, 5);
    for &v in e0.iter().chain(&e1) {
        bits.put((v & 0x3ff) as u32, 10);
    }
    let block = bits.indices(EACH_ITS_OWN);
    let unquantize = |x: i32| {
        let m = match x.abs() {
            0 => 0,
            m if m >= 511 => 0x7fff,
            m => ((m << 15) + 0x4000) >> 9,
        };
        if x < 0 { -m } else { m }
    };
    let finish = |c: i32| {
        let m = (c.abs() * 31) >> 5;
        (if c < 0 { 0x8000 } else { 0 } | m) as u16
    };
    let one = half::f16::ONE.to_bits();
    let want: Vec<u8> = WEIGHTS4
        .iter()
        .flat_map(|&w| {
            let w = w as i32;
            let c =
                |k: usize| finish((unquantize(e0[k]) * (64 - w) + unquantize(e1[k]) * w + 32) >> 6);
            [c(0), c(1), c(2), one]
        })
        .flat_map(u16::to_le_bytes)
        .collect();
    // Texel 0 worked through: red 0, green 200's 12832 scaled to 12431, blue 0x7fff's 31743.
    assert_eq!(&want[..6], &[0, 0, 0x8f, 0x30, 0xff, 0x7b]);
    assert_eq!(decode(Format::Bc6hRgbFloat, &block), want);
}

/// A BC7 block of mode 6 decodes each texel from its own weight between two RGBA endpoints.
///
/// Mode 6 (mode bits 0000001): one subset, 7-bit RGBA endpoints each with its own p-bit below
/// them, 4-bit indices. Texel `i` takes index `i`; sRGB is held as the same bytes.
#[test]
fn bc7_mode_6_blocks_decode_each_texel_by_its_weight() {
    let (c0, c1) = ([0u32, 64, 127, 127], [127u32, 64, 0, 127]);
    let (p0, p1) = (0u32, 1u32);
    let mut bits = Bits::default();
    bits.put(1 << 6, 7);
    for c in 0..4 {
        bits.put(c0[c], 7).put(c1[c], 7);
    }
    bits.put(p0, 1).put(p1, 1);
    let block = bits.indices(EACH_ITS_OWN);
    let want: Vec<u8> = WEIGHTS4
        .iter()
        .flat_map(|&w| {
            (0..4).map(move |k| interpolate((c0[k] << 1) | p0, (c1[k] << 1) | p1, w) as u8)
        })
        .collect();
    // Texel 15 is the second endpoint: 255, 129, 1, 255.
    assert_eq!(&want[60..], &[255, 129, 1, 255]);
    for format in [Format::Bc7RgbaUnorm, Format::Bc7RgbaUnormSrgb] {
        assert_eq!(decode(format, &block), want, "{format:?}");
    }
}

/// Several blocks across, down and in layers decode into one image, cut at its edges.
///
/// 3 by 2 blocks in each of 2 layers decode into 10 by 6 texels a layer: the last column and row
/// of blocks are cut to the image. Block `k` (layers, then rows, then columns) is its own colour
/// with black on its diagonal, so a texel taken from the wrong block, row or column shows. BC1
/// holds 4 bytes a texel, BC4 2.
#[test]
fn blocks_decode_into_an_image_cut_at_its_edges() {
    let (cols, rows, layers, width, height) = (3usize, 2usize, 2usize, 10usize, 6usize);
    let diagonal: [u8; 16] = std::array::from_fn(|i| u8::from(i % 4 == i / 4));
    let blocks = layers * rows * cols;
    // BC1: block k's first endpoint red k + 1, green 4(k + 1), blue 30 - k; the second black.
    let colour = |k: usize| ((k as u16 + 1) << 11) | ((4 * (k as u16 + 1)) << 5) | (30 - k as u16);
    let bc1: Vec<u8> = (0..blocks)
        .flat_map(|k| colour_block(colour(k), 0, diagonal))
        .collect();
    // BC4: block k's first endpoint 20(k + 1), the second 1 (index 1, the diagonal).
    let bc4: Vec<u8> = (0..blocks)
        .flat_map(|k| channel_block(20 * (k as u8 + 1), 1, diagonal))
        .collect();
    let half = |v: u8| {
        half::f16::from_f32(f32::from(v) / 255.0)
            .to_le_bytes()
            .to_vec()
    };
    let texel_of = |format: Format, k: usize, on_diagonal: bool| -> Vec<u8> {
        match (format, on_diagonal) {
            (Format::Bc1RgbaUnorm, true) => vec![0, 0, 0, 255],
            (Format::Bc1RgbaUnorm, false) => {
                let [r, g, b] = expand(colour(k));
                vec![r, g, b, 255]
            }
            (_, true) => half(1),
            (_, false) => half(20 * (k as u8 + 1)),
        }
    };
    for (format, packed) in [(Format::Bc1RgbaUnorm, &bc1), (Format::Bc4RUnorm, &bc4)] {
        let mut want = Vec::new();
        for l in 0..layers {
            for y in 0..height {
                for x in 0..width {
                    let k = (l * rows + y / 4) * cols + x / 4;
                    want.extend(texel_of(format, k, x % 4 == y % 4));
                }
            }
        }
        let got = crate::blocks::decode(
            format,
            packed,
            cols as u32,
            rows as u32,
            width as u32,
            height as u32,
        );
        assert_eq!(got, want, "{format:?}");
    }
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
