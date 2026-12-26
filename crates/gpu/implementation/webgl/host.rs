//! Textures kept on the host as well (`HostCopyKept`): formats GLES 3.0 cannot read back (RGB9E5,
//! the three-channel 32-bit ones, the block-compressed and the signed normalised ones) or reads back
//! only by a draw that loses some of their bits (16-bit floats), whose read backs and copies come
//! from the bytes written. Block-compressed textures without their WebGL
//! extension, and the two-pixel formats, are stored decoded (`BlockDecoded`).

use std::cell::RefCell;
use wcontainers_gpu::{
    format::FORMAT_FACTS, format::Format, resource::TextureDesc, resource::TextureDimension,
};

/// Whether textures of `format` keep a host copy: GL cannot read them back exactly, and GPU writes
/// never reach them (they are not renderable) or, for signed normalised formats with
/// EXT_render_snorm and for 16-bit floats, mark the levels they change (a pass, a resolve,
/// `generateMipmap`), which are read back into the host copy by draws before it is read. A draw
/// reads a 16-bit float through the sampler, which may make a signalling NaN quiet (MEASURED on
/// llvmpipe: 0x7c39 read as 0x7e39), so the bytes written are kept.
pub(crate) fn kept(format: Format) -> bool {
    use Format as F;
    matches!(
        format,
        F::Rgb9e5Float
            | F::Rgb32Float
            | F::Rgb32Uint
            | F::Rgb32Sint
            | F::R16Float
            | F::Rg16Float
            | F::Rgba16Float
    ) || FORMAT_FACTS[format as usize].block.0 > 1
        || crate::format::signed_normalised(format)
}

/// Whether `texels`, whole texels of the signed normalised `format`, hold a component's smallest
/// value (-128, or -32768 for 16-bit components), which a draw reads as the value above it.
fn holds_minimum(format: Format, texels: &[u8]) -> bool {
    match crate::format::gl_format(format).map(|g| g.ty) {
        Some(wcontainers_opengl_es::constants::SHORT) => {
            texels.as_chunks::<2>().0.contains(&[0, 0x80])
        }
        _ => texels.contains(&0x80),
    }
}

/// Whether the texels a host write takes from `data` (the region of [`HostCopy::write`], padding
/// between rows and slices left out) hold a signed normalised minimum.
pub(crate) fn write_holds_minimum(
    desc: &TextureDesc,
    extent: [u32; 3],
    data: &[u8],
    row_pitch: usize,
    rows_per_layer: usize,
) -> bool {
    let b = HostCopy::blocks(desc, Default::default(), extent);
    (0..b.slices).any(|s| {
        (0..b.rows).any(|r| {
            let from = s * row_pitch * rows_per_layer + r * row_pitch;
            holds_minimum(desc.format, &data[from..from + b.row])
        })
    })
}

/// Whether a host write of `extent` in level `mip` covers every texel of the level. The
/// region lies inside the level (every caller writes only such), so one as wide, high and deep as
/// the level starts at its first texel.
pub(crate) fn covers_level(desc: &TextureDesc, mip: u32, extent: [u32; 3]) -> bool {
    let (row, rows, slices) = shape(desc, mip);
    let b = HostCopy::blocks(desc, Default::default(), extent);
    (b.row, b.rows, b.slices) == (row, rows, slices)
}

/// Every level of a texture, each its slices (layers, or depth slices in 3D) of tightly packed rows
/// of blocks.
#[derive(Debug)]
pub(crate) struct HostCopy {
    bytes: RefCell<Vec<u8>>,
    /// Where each level starts.
    levels: Vec<usize>,
}

/// One level's shape: bytes per row of blocks, rows of blocks, slices.
fn shape(desc: &TextureDesc, mip: u32) -> (usize, usize, usize) {
    let (bw, bh, bytes) = FORMAT_FACTS[desc.format as usize].block;
    let level = desc.level(mip);
    let (row, rows) = (level.width.div_ceil(bw) * bytes, level.height.div_ceil(bh));
    (row as usize, rows as usize, level.depth_or_layers as usize)
}

/// A region of one level: first block column and row, first slice, and the bytes of a row of its
/// blocks, its rows of blocks and its slices. Every region lies inside its level: the back end
/// refuses any other at the call that names it.
struct Blocks {
    x: usize,
    y: usize,
    z: usize,
    row: usize,
    rows: usize,
    slices: usize,
}

impl HostCopy {
    pub(crate) fn new(desc: &TextureDesc) -> HostCopy {
        let mut levels = Vec::with_capacity(desc.mip_levels as usize);
        let mut size = 0;
        for mip in 0..desc.mip_levels {
            levels.push(size);
            let (row, rows, slices) = shape(desc, mip);
            size += row * rows * slices;
        }
        HostCopy {
            bytes: RefCell::new(vec![0; size]),
            levels,
        }
    }

    fn blocks(desc: &TextureDesc, origin: [u32; 3], extent: [u32; 3]) -> Blocks {
        let (bw, bh, bytes) = FORMAT_FACTS[desc.format as usize].block;
        Blocks {
            x: (origin[0] / bw) as usize,
            y: (origin[1] / bh) as usize,
            z: origin[2] as usize,
            row: (extent[0].div_ceil(bw) * bytes) as usize,
            rows: extent[1].div_ceil(bh) as usize,
            slices: extent[2] as usize,
        }
    }

    /// Writes a region from `data`, `row_pitch` bytes between rows of blocks and `rows_per_layer`
    /// rows between slices. `origin` and `extent` are in texels, with slices in the third place.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn write(
        &self,
        desc: &TextureDesc,
        mip: u32,
        origin: [u32; 3],
        extent: [u32; 3],
        data: &[u8],
        row_pitch: usize,
        rows_per_layer: usize,
    ) {
        let b = Self::blocks(desc, origin, extent);
        let (row, rows, _) = shape(desc, mip);
        let bytes_per_block = FORMAT_FACTS[desc.format as usize].block.2 as usize;
        let mut host = self.bytes.borrow_mut();
        for s in 0..b.slices {
            for r in 0..b.rows {
                let from = s * row_pitch * rows_per_layer + r * row_pitch;
                let to = self.levels[mip as usize]
                    + (b.z + s) * row * rows
                    + (b.y + r) * row
                    + b.x * bytes_per_block;
                host[to..to + b.row].copy_from_slice(&data[from..from + b.row]);
            }
        }
    }

    /// Whether level `mip` holds a signed normalised minimum.
    pub(crate) fn holds_minimum(&self, format: Format, mip: u32) -> bool {
        let bytes = self.bytes.borrow();
        let end = self
            .levels
            .get(mip as usize + 1)
            .copied()
            .unwrap_or(bytes.len());
        holds_minimum(format, &bytes[self.levels[mip as usize]..end])
    }

    /// Takes every byte of `other`, a host copy of the same shape.
    pub(crate) fn copy_from(&self, other: &HostCopy) {
        self.bytes
            .borrow_mut()
            .copy_from_slice(&other.bytes.borrow());
    }

    /// Reads a region into `dst` as tightly packed rows of blocks; returns the bytes written.
    pub(crate) fn read(
        &self,
        desc: &TextureDesc,
        mip: u32,
        origin: [u32; 3],
        extent: [u32; 3],
        dst: &mut [u8],
    ) -> usize {
        let b = Self::blocks(desc, origin, extent);
        let (row, rows, _) = shape(desc, mip);
        let bytes_per_block = FORMAT_FACTS[desc.format as usize].block.2 as usize;
        let host = self.bytes.borrow();
        let mut at = 0;
        for s in 0..b.slices {
            for r in 0..b.rows {
                let from = self.levels[mip as usize]
                    + (b.z + s) * row * rows
                    + (b.y + r) * row
                    + b.x * bytes_per_block;
                dst[at..at + b.row].copy_from_slice(&host[from..from + b.row]);
                at += b.row;
            }
        }
        at
    }
}

/// A block-compressed format's GL format with the WebGL extension that holds it, and the format it is
/// stored in decoded without that extension.
pub(crate) fn compressed(format: Format) -> Option<(u32, &'static str, Format)> {
    use Format as F;
    const S3TC: &str = "WEBGL_compressed_texture_s3tc";
    const S3TC_SRGB: &str = "WEBGL_compressed_texture_s3tc_srgb";
    const RGTC: &str = "EXT_texture_compression_rgtc";
    const BPTC: &str = "EXT_texture_compression_bptc";
    Some(match format {
        F::Bc1RgbaUnorm => (0x83F1, S3TC, F::Rgba8Unorm),
        F::Bc2RgbaUnorm => (0x83F2, S3TC, F::Rgba8Unorm),
        F::Bc3RgbaUnorm => (0x83F3, S3TC, F::Rgba8Unorm),
        F::Bc1RgbaUnormSrgb => (0x8C4D, S3TC_SRGB, F::Rgba8UnormSrgb),
        F::Bc2RgbaUnormSrgb => (0x8C4E, S3TC_SRGB, F::Rgba8UnormSrgb),
        F::Bc3RgbaUnormSrgb => (0x8C4F, S3TC_SRGB, F::Rgba8UnormSrgb),
        // BC4 and BC5 interpolate their endpoints in steps finer than 8 bits.
        F::Bc4RUnorm => (0x8DBB, RGTC, F::R16Float),
        F::Bc4RSnorm => (0x8DBC, RGTC, F::R16Float),
        F::Bc5RgUnorm => (0x8DBD, RGTC, F::Rg16Float),
        F::Bc5RgSnorm => (0x8DBE, RGTC, F::Rg16Float),
        F::Bc7RgbaUnorm => (0x8E8C, BPTC, F::Rgba8Unorm),
        F::Bc7RgbaUnormSrgb => (0x8E8D, BPTC, F::Rgba8UnormSrgb),
        F::Bc6hRgbFloat => (0x8E8E, BPTC, F::Rgba16Float),
        F::Bc6hRgbUfloat => (0x8E8F, BPTC, F::Rgba16Float),
        _ => return None,
    })
}

/// The format textures of `format` are stored in decoded, where they are: block-compressed ones
/// without their WebGL extension ([`compressed`]), and the two-pixel ones as one RGBA texel a pixel.
pub(crate) fn decoded(format: Format) -> Option<Format> {
    match format {
        Format::Rgbg8Unorm | Format::Grgb8Unorm => Some(Format::Rgba8Unorm),
        _ => compressed(format).map(|(_, _, decoded)| decoded),
    }
}

/// Decodes tightly packed blocks of `format`, `blocks_wide` to a row, into texels of the format
/// [`decoded`] names, tightly packed rows as many texels high per row of blocks as a block is.
pub(crate) fn decode(format: Format, blocks: &[u8], blocks_wide: usize) -> Vec<u8> {
    use Format as F;
    let (bw, bh, block_bytes) = FORMAT_FACTS[format as usize].block;
    let (bw, bh, block_bytes) = (bw as usize, bh as usize, block_bytes as usize);
    let Some(decoded) = decoded(format) else {
        return Vec::new();
    };
    let texel = FORMAT_FACTS[decoded as usize].block.2 as usize;
    let pitch = blocks_wide * bw * texel;
    let rows = blocks.len() / block_bytes / blocks_wide;
    let mut out = vec![0u8; rows * bh * pitch];
    let mut halves = [0u16; 4 * 4 * 3];
    let mut floats = [0f32; 4 * 4 * 2];
    for (i, block) in blocks.chunks_exact(block_bytes).enumerate() {
        let (bx, by) = (i % blocks_wide, i / blocks_wide);
        let at = by * bh * pitch + bx * bw * texel;
        let dst = &mut out[at..];
        match format {
            F::Rgbg8Unorm | F::Grgb8Unorm => {
                // Both pixels take the block's red and blue, each its own green.
                let &[x0, x1, x2, x3] = block else { continue };
                let [r, g0, b, g1] = match format {
                    F::Rgbg8Unorm => [x0, x1, x2, x3],
                    _ => [x1, x0, x3, x2],
                };
                dst[..bw * texel].copy_from_slice(&[r, g0, b, u8::MAX, r, g1, b, u8::MAX]);
            }
            F::Bc1RgbaUnorm | F::Bc1RgbaUnormSrgb => bcdec_rs::bc1(block, dst, pitch),
            F::Bc2RgbaUnorm | F::Bc2RgbaUnormSrgb => bcdec_rs::bc2(block, dst, pitch),
            F::Bc3RgbaUnorm | F::Bc3RgbaUnormSrgb => bcdec_rs::bc3(block, dst, pitch),
            F::Bc4RUnorm | F::Bc4RSnorm | F::Bc5RgUnorm | F::Bc5RgSnorm => {
                // Decoded as floats, stored as the nearest half floats.
                let n = texel / 2;
                match format {
                    F::Bc4RUnorm | F::Bc4RSnorm => {
                        bcdec_rs::bc4_float(block, &mut floats, 4, format == F::Bc4RSnorm)
                    }
                    _ => bcdec_rs::bc5_float(block, &mut floats, 8, format == F::Bc5RgSnorm),
                }
                for y in 0..4 {
                    for (x, f) in floats[y * 4 * n..(y + 1) * 4 * n].iter().enumerate() {
                        let h = half::f16::from_f32(*f).to_bits().to_le_bytes();
                        dst[y * pitch + x * 2..y * pitch + x * 2 + 2].copy_from_slice(&h);
                    }
                }
            }
            F::Bc7RgbaUnorm | F::Bc7RgbaUnormSrgb => bcdec_rs::bc7(block, dst, pitch),
            _ => {
                // BC6H decodes to RGB halves; GL takes them as RGBA16F with alpha one.
                bcdec_rs::bc6h_half(block, &mut halves, 12, format == F::Bc6hRgbFloat);
                for y in 0..4 {
                    for x in 0..4 {
                        let rgb = &halves[y * 12 + x * 3..y * 12 + x * 3 + 3];
                        let px = &mut dst[y * pitch + x * 8..y * pitch + x * 8 + 8];
                        for (c, h) in rgb.iter().chain(&[0x3c00]).enumerate() {
                            px[c * 2..c * 2 + 2].copy_from_slice(&h.to_le_bytes());
                        }
                    }
                }
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use wcontainers_gpu::resource::TextureUsage;

    /// Each block-compressed format is uploaded under the number and with the extension the WebGL registry gives it
    /// (WEBGL_compressed_texture_s3tc, its sRGB twin, EXT_texture_compression_rgtc and _bptc), and no other format is one.
    #[test]
    fn each_compressed_format_has_the_registrys_number_and_extension() {
        use Format as F;
        let registry: [(&str, &[(Format, u32)]); 4] = [
            (
                "WEBGL_compressed_texture_s3tc",
                &[
                    (F::Bc1RgbaUnorm, 0x83F1),
                    (F::Bc2RgbaUnorm, 0x83F2),
                    (F::Bc3RgbaUnorm, 0x83F3),
                ],
            ),
            (
                "WEBGL_compressed_texture_s3tc_srgb",
                &[
                    (F::Bc1RgbaUnormSrgb, 0x8C4D),
                    (F::Bc2RgbaUnormSrgb, 0x8C4E),
                    (F::Bc3RgbaUnormSrgb, 0x8C4F),
                ],
            ),
            (
                "EXT_texture_compression_rgtc",
                &[
                    (F::Bc4RUnorm, 0x8DBB),
                    (F::Bc4RSnorm, 0x8DBC),
                    (F::Bc5RgUnorm, 0x8DBD),
                    (F::Bc5RgSnorm, 0x8DBE),
                ],
            ),
            (
                "EXT_texture_compression_bptc",
                &[
                    (F::Bc7RgbaUnorm, 0x8E8C),
                    (F::Bc7RgbaUnormSrgb, 0x8E8D),
                    (F::Bc6hRgbFloat, 0x8E8E),
                    (F::Bc6hRgbUfloat, 0x8E8F),
                ],
            ),
        ];
        let mut listed = 0;
        for (extension, formats) in registry {
            for &(format, number) in formats {
                let given = compressed(format).map(|(number, extension, _)| (number, extension));
                assert_eq!(given, Some((number, extension)), "{format:?}");
                listed += 1;
            }
        }
        assert_eq!(listed, 14);
        assert!(compressed(F::Rgba8Unorm).is_none() && compressed(F::Rgbg8Unorm).is_none());
    }

    /// Blocks two wide and two high decode into texels at their own places, each row of blocks as
    /// many texel rows high as a block is, and nothing past them: two-pixel blocks (R, G0, B, G1 make
    /// pixels (R, G0, B) and (R, G1, B), alpha one), and BC1 blocks of one colour each (both
    /// endpoints the same RGB565 colour and every index 0 give that colour, its 5 and 6 bits widened
    /// to 8 by repeating their high bits, alpha one: Direct3D 11.3's BC1 format).
    #[test]
    fn blocks_two_rows_high_decode_into_their_own_places() {
        let pairs = [
            [1u8, 2, 3, 4],
            [5, 6, 7, 8],
            [9, 10, 11, 12],
            [13, 14, 15, 16],
        ]
        .concat();
        let texels: Vec<u8> = [
            [1u8, 2, 3, 255, 1, 4, 3, 255, 5, 6, 7, 255, 5, 8, 7, 255],
            [
                9, 10, 11, 255, 9, 12, 11, 255, 13, 14, 15, 255, 13, 16, 15, 255,
            ],
        ]
        .concat();
        assert_eq!(decode(Format::Rgbg8Unorm, &pairs, 2), texels);
        let solid = |colour: u16| {
            let [lo, hi] = colour.to_le_bytes();
            [lo, hi, lo, hi, 0, 0, 0, 0]
        };
        let blocks = [solid(0xf800), solid(0x07e0), solid(0x001f), solid(0xffff)].concat();
        let colours = [
            [[255u8, 0, 0, 255], [0, 255, 0, 255]],
            [[0, 0, 255, 255], [255, 255, 255, 255]],
        ];
        let want: Vec<u8> = (0..8)
            .flat_map(|y| (0..8).flat_map(move |x| colours[y / 4][x / 4]))
            .collect();
        assert_eq!(decode(Format::Bc1RgbaUnorm, &blocks, 2), want);
    }

    /// A texture of `format`, 4 by 4 with levels of 4, 2 and 1 texels and three layers.
    fn layered(format: Format) -> TextureDesc {
        TextureDesc {
            dimension: TextureDimension::D2,
            format,
            width: 4,
            height: 4,
            depth_or_layers: 3,
            mip_levels: 3,
            samples: 1,
            usage: TextureUsage::SAMPLE,
            cube: false,
            reinterpret: false,
        }
    }

    /// A component's smallest value is -128 in a signed normalised byte and -32768 in a 16-bit one, whose bytes are
    /// 0 and 0x80 in the component's own place: the same bytes across two components are other values.
    #[test]
    fn a_signed_minimum_is_found_in_its_own_component() {
        for (texels, held) in [
            (&[0x7f, 0x81, 0, 1][..], false),
            (&[0x7f, 0x81, 0x80, 1], true),
        ] {
            assert_eq!(
                holds_minimum(Format::Rgba8Snorm, texels),
                held,
                "{texels:x?}"
            );
        }
        for (texels, held) in [
            (&[0x01, 0x80, 0xff, 0x7f][..], false),
            (&[0x01, 0x00, 0x80, 0x00], false),
            (&[0x01, 0x80, 0x00, 0x80], true),
        ] {
            assert_eq!(
                holds_minimum(Format::Rg16Snorm, texels),
                held,
                "{texels:x?}"
            );
        }
    }

    /// A write's minimum is looked for in the texels it takes alone: not in what lies between its rows and layers.
    #[test]
    fn a_written_minimum_is_one_of_the_texels_taken() {
        let desc = layered(Format::R8Snorm);
        // Two layers of two rows of two texels, rows four bytes apart and layers three rows.
        let taken = |at: usize| {
            let mut data = [1u8; 24];
            data[at] = 0x80;
            write_holds_minimum(&desc, [2, 2, 2], &data, 4, 3)
        };
        let held: Vec<usize> = (0..24).filter(|&at| taken(at)).collect();
        assert_eq!(held, [0, 1, 4, 5, 12, 13, 16, 17]);
    }

    /// A copy keeps each level's own texels: a minimum written to one is held by that level alone, a copy of the copy
    /// holds what it held, and only a write of a level's every texel covers it.
    #[test]
    fn a_host_copy_holds_each_levels_texels() {
        let desc = layered(Format::R8Snorm);
        for level in 0..3 {
            let copy = HostCopy::new(&desc);
            copy.write(&desc, level, [0, 0, 2], [1, 1, 1], &[0x80], 1, 1);
            let other = HostCopy::new(&desc);
            other.copy_from(&copy);
            for (which, copy) in [copy, other].iter().enumerate() {
                let held = [0, 1, 2].map(|mip| copy.holds_minimum(Format::R8Snorm, mip));
                assert_eq!(held, [0, 1, 2].map(|mip| mip == level), "{which}");
                let mut texel = [0];
                let read = copy.read(&desc, level, [0, 0, 2], [1, 1, 1], &mut texel);
                assert_eq!((read, texel), (1, [0x80]), "{which}");
            }
        }
        for (mip, extent, whole) in [
            (0, [4, 4, 3], true),
            (0, [4, 4, 2], false),
            (0, [4, 3, 3], false),
            (0, [3, 4, 3], false),
            (1, [2, 2, 3], true),
            (2, [1, 1, 3], true),
        ] {
            assert_eq!(covers_level(&desc, mip, extent), whole, "{mip} {extent:?}");
        }
    }

    /// BC4 and BC5 blocks decode into half floats (Direct3D 11.3's formats): of endpoints 255 and 0, index 0 is one,
    /// index 1 zero and index 2 six sevenths; signed ones reach from -1 to 1, -128 being -1 too.
    #[test]
    fn one_and_two_channel_blocks_decode_into_half_floats() {
        // Texels 0, 1 and 2 have indices 0, 1 and 2 of three bits each, the others index 0.
        let block = |first: u8, second: u8| [first, second, 0b1000_1000, 0, 0, 0, 0, 0];
        let half = |v: f32| half::f16::from_f32(v).to_bits().to_le_bytes();
        let sevenths = |a: f32, b: f32| (6.0 * a + b) / 7.0;
        for (format, first, second, [a, b]) in [
            (Format::Bc4RUnorm, 255, 0, [1.0, 0.0]),
            (Format::Bc4RSnorm, 0x7f, 0x81, [1.0, -1.0]),
            (Format::Bc4RSnorm, 0x7f, 0x80, [1.0, -1.0]),
        ] {
            let mut want = [half(a); 16];
            want[1] = half(b);
            want[2] = half(sevenths(a, b));
            assert_eq!(
                decode(format, &block(first, second), 1),
                want.concat(),
                "{format:?}"
            );
        }
        for (format, red, green, [r, g]) in [
            (Format::Bc5RgUnorm, 255, 51, [1.0, 0.2]),
            (Format::Bc5RgSnorm, 0x81, 0x7f, [-1.0, 1.0]),
        ] {
            let solid = |v: u8| [v, v, 0, 0, 0, 0, 0, 0];
            let texel = [half(r), half(g)].concat();
            let got = decode(format, &[solid(red), solid(green)].concat(), 1);
            assert_eq!(got, texel.repeat(16), "{format:?}");
        }
    }
}
