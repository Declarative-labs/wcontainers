//! Texels of the colour formats, stated from what each format's name says as Direct3D and WebGPU
//! define it (channels R, RG, RGBA or BGRA in memory order; 8, 16 or 32 bits a channel; unsigned or
//! signed normalised, sRGB, unsigned or signed integer, or float), and the depth formats' texels.

use crate::recorder::every_format;
use crate::texel::{decode, decode_depth, encode, encode_depth, held, normalised};
use wcontainers_gpu::format::Format;

/// What a colour format's name says: channels, whether red and blue are swapped in memory, bytes a
/// channel, and the number type's suffix.
struct Named {
    channels: usize,
    swapped: bool,
    bytes: usize,
    kind: &'static str,
}

fn named(format: Format) -> Option<Named> {
    let name = format!("{format:?}");
    let (swapped, rest) = match name.strip_prefix("Bgra") {
        Some(r) => (true, r),
        None => (false, name.as_str()),
    };
    let (channels, rest) = if swapped {
        (4, rest)
    } else if let Some(r) = rest.strip_prefix("Rgba") {
        (4, r)
    } else if let Some(r) = rest.strip_prefix("Rg") {
        (2, r)
    } else {
        (1, rest.strip_prefix('R')?)
    };
    let (bytes, rest) = [("8", 1), ("16", 2), ("32", 4)]
        .into_iter()
        .find_map(|(digits, bytes)| rest.strip_prefix(digits).map(|r| (bytes, r)))?;
    let kind = ["UnormSrgb", "Unorm", "Snorm", "Uint", "Sint", "Float"]
        .into_iter()
        .find(|k| rest == *k)?;
    Some(Named {
        channels,
        swapped,
        bytes,
        kind,
    })
}

/// Every colour format whose name has that form.
fn colour_formats() -> Vec<(Format, Named)> {
    every_format()
        .into_iter()
        .filter_map(|f| named(f).map(|n| (f, n)))
        .collect()
}

/// A channel's word sign-extended from its width.
fn signed(word: u64, bytes: usize) -> i64 {
    let shift = 64 - 8 * bytes;
    ((word << shift) as i64) >> shift
}

/// Channel words of each width: the lowest step above the most negative signed value, a quarter
/// of the range, the largest signed value and 5; for floats, -1.5, 0.25, 2 and 1.
fn words(n: &Named) -> [u64; 4] {
    let floats = [-1.5f32, 0.25, 2.0, 1.0];
    match (n.kind, n.bytes) {
        ("Float", 2) => floats.map(|f| u64::from(half::f16::from_f32(f).to_bits())),
        ("Float", _) => floats.map(|f| u64::from(f.to_bits())),
        (_, 1) => [0x81, 0x40, 0x7f, 5],
        (_, 2) => [0x8001, 0x4000, 0x7fff, 5],
        _ => [0x8000_0001, 0x4000_0000, 0x7fff_ffff, 5],
    }
}

/// A channel word's value by its number type.
fn value(n: &Named, word: u64) -> f64 {
    let bits = 8 * n.bytes as u32;
    match n.kind {
        "Unorm" => word as f64 / ((1u64 << bits) - 1) as f64,
        "Snorm" => (signed(word, n.bytes) as f64 / ((1u64 << (bits - 1)) - 1) as f64).max(-1.0),
        "Uint" => word as f64,
        "Sint" => signed(word, n.bytes) as f64,
        _ if n.bytes == 2 => f64::from(half::f16::from_bits(word as u16).to_f32()),
        _ => f64::from(f32::from_bits(word as u32)),
    }
}

/// Each colour format reads its channels in memory order (blue first where swapped), missing
/// channels as 0, 0, 0, 1, and writes the same values back as the same bytes.
#[test]
fn colour_texels_read_and_write_as_their_names_say() {
    let formats = colour_formats();
    assert!(formats.len() >= 39, "{}", formats.len());
    for (f, n) in formats.iter().filter(|(_, n)| n.kind != "UnormSrgb") {
        assert!(held(*f), "{f:?}");
        let words = words(n);
        let bytes: Vec<u8> = words[..n.channels]
            .iter()
            .flat_map(|w| w.to_le_bytes()[..n.bytes].to_vec())
            .collect();
        let mut want = [0.0, 0.0, 0.0, 1.0];
        for c in 0..n.channels {
            want[c] = value(n, words[c]);
        }
        if n.swapped {
            want.swap(0, 2);
        }
        assert_eq!(decode(*f, &bytes), want, "{f:?}");
        let mut written = vec![0; bytes.len()];
        encode(*f, want, &mut written);
        assert_eq!(written, bytes, "{f:?}");
    }
}

/// Integers out of a format's range are written as its nearest end: 1e12 as the largest value
/// and -1e12 as the smallest (0 unsigned).
#[test]
fn integers_out_of_range_are_written_as_the_nearest_end() {
    for (f, n) in colour_formats() {
        let bits = 8 * n.bytes as u32;
        let (lowest, highest): (i64, i64) = match n.kind {
            "Uint" => (0, ((1u64 << bits) - 1) as i64),
            "Sint" => (-(1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1),
            _ => continue,
        };
        for (v, end) in [(1e12, highest), (-1e12, lowest)] {
            let mut written = vec![0; n.channels * n.bytes];
            encode(f, [v; 4], &mut written);
            let want = (end as u64).to_le_bytes()[..n.bytes].repeat(n.channels);
            assert_eq!(written, want, "{f:?} {v}");
        }
    }
}

/// Values out of a normalised format's range, and depths outside zero to one, are written as its nearest end. A signed
/// format's lowest word, one below that end, reads as the end.
#[test]
fn values_out_of_range_are_written_as_the_nearest_end() {
    for (f, n) in colour_formats() {
        let bits = 8 * n.bytes as u32;
        let (lowest, highest): (i64, i64) = match n.kind {
            "Unorm" | "UnormSrgb" => (0, (1i64 << bits) - 1),
            "Snorm" => (1 - (1i64 << (bits - 1)), (1i64 << (bits - 1)) - 1),
            _ => continue,
        };
        for (v, end) in [
            (1.5, highest),
            (1e12, highest),
            (-1.5, lowest),
            (-1e12, lowest),
        ] {
            let mut written = vec![0; n.channels * n.bytes];
            encode(f, [v; 4], &mut written);
            let want = end.to_le_bytes()[..n.bytes].repeat(n.channels);
            assert_eq!(written, want, "{f:?} {v}");
        }
        if n.kind == "Snorm" {
            let below = (lowest - 1).to_le_bytes()[..n.bytes].repeat(n.channels);
            let read = decode(f, &below);
            assert_eq!(read[..n.channels], [-1.0; 4][..n.channels], "{f:?}");
        }
    }
    for f in [
        Format::Depth16Unorm,
        Format::Depth24Plus,
        Format::Depth24PlusStencil8,
        Format::Depth32Float,
        Format::Depth32FloatStencil8,
    ] {
        for (v, end) in [(1.5, 1.0), (-0.5, 0.0)] {
            let [mut past, mut at] = [[0x5a; 8]; 2];
            encode_depth(f, v, &mut past);
            encode_depth(f, end, &mut at);
            assert_eq!((past, decode_depth(f, &past)), (at, end), "{f:?} {v}");
        }
    }
}

/// sRGB formats convert red, green and blue by the sRGB transfer function (IEC 61966-2-1: c /
/// 12.92 up to 0.04045, else ((c + 0.055) / 1.055)^2.4, and back), alpha unchanged.
#[test]
fn srgb_texels_convert_colour_and_keep_alpha() {
    let to_linear = |c: f64| {
        if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let to_srgb = |c: f64| {
        if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        }
    };
    let bytes = [10u8, 128, 255, 128];
    let read = [
        to_linear(10.0 / 255.0),
        to_linear(128.0 / 255.0),
        1.0,
        128.0 / 255.0,
    ];
    let linear = [0.001, 0.5, 1.0, 0.25];
    let written: Vec<u8> = linear
        .iter()
        .enumerate()
        .map(|(c, &v)| {
            let s = if c == 3 { v } else { to_srgb(v) };
            (s * 255.0).round_ties_even() as u8
        })
        .collect();
    for (f, swapped) in [
        (Format::Rgba8UnormSrgb, false),
        (Format::Bgra8UnormSrgb, true),
    ] {
        let mut want = read;
        if swapped {
            want.swap(0, 2);
        }
        assert_eq!(decode(f, &bytes), want, "{f:?}");
        let mut out = [0u8; 4];
        let mut value = linear;
        if swapped {
            value.swap(0, 2);
        }
        encode(f, value, &mut out);
        assert_eq!(out.to_vec(), written, "{f:?}");
    }
}

/// Normalised formats (unsigned, signed and sRGB) clamp what is written, so blending clamps its
/// inputs; integer and float formats do not.
#[test]
fn normalised_formats_are_the_unorm_snorm_and_srgb_ones() {
    for (f, n) in colour_formats() {
        let want = matches!(n.kind, "Unorm" | "Snorm" | "UnormSrgb");
        assert_eq!(normalised(f), want, "{f:?}");
    }
}

/// Depth texels: 16-bit unsigned normalised; 24-bit unsigned normalised in the low three bytes of a
/// word (the fourth, stencil or padding, not read); 32-bit float.
#[test]
fn depth_texels_read_as_their_formats_say() {
    let cases: [(Format, [u8; 4], f64); 5] = [
        (
            Format::Depth16Unorm,
            [0x34, 0x12, 0, 0],
            f64::from(0x1234) / 65535.0,
        ),
        (
            Format::Depth24Plus,
            [0x56, 0x34, 0x12, 0xab],
            f64::from(0x12_3456) / 16_777_215.0,
        ),
        (
            Format::Depth24PlusStencil8,
            [0x56, 0x34, 0x12, 0xab],
            f64::from(0x12_3456) / 16_777_215.0,
        ),
        (Format::Depth32Float, 0.375f32.to_le_bytes(), 0.375),
        (Format::Depth32FloatStencil8, 0.375f32.to_le_bytes(), 0.375),
    ];
    for (f, bytes, want) in cases {
        assert_eq!(decode_depth(f, &bytes), want, "{f:?}");
    }
}
