//! How each interface format is stored in GL ES 3.0, and what GL lets it do.

use wcontainers_gpu::{caps::FormatUse, format::FORMAT_FACTS, format::Format};
use wcontainers_opengl_es::constants::*;

/// A format's GL sized internal format and the format and type its texels are written in.
#[derive(Clone, Copy, Debug)]
pub(crate) struct GlFormat {
    pub(crate) internal: u32,
    pub(crate) format: u32,
    pub(crate) ty: u32,
    /// What GLES 3.0's own table (texture-filterable, colour-renderable) and the extensions give.
    pub(crate) class: Class,
}

/// Which row of GLES 3.0's format table a format is in, which decides its uses with the extensions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    /// Normalised fixed point: filterable, and renderable and blendable where `render` is set (signed
    /// ones with EXT_render_snorm).
    Norm {
        render: bool,
    },
    /// 16-bit float: filterable; renderable and blendable with EXT_color_buffer_float.
    Half,
    /// 32-bit float: filterable with OES_texture_float_linear, renderable with EXT_color_buffer_float,
    /// blendable with EXT_float_blend as well.
    Single,
    /// R11F_G11F_B10F: filterable; renderable and blendable with EXT_color_buffer_float.
    SmallFloat,
    /// RGB9_E5: filterable, never renderable.
    SharedExponent,
    /// Integer: renderable where `render` is set, never filtered or blended.
    Int {
        render: bool,
    },
    Depth,
}

/// The GL storage of `format`, or None when GL ES 3.0 does not hold it as it is.
pub(crate) fn gl_format(format: Format) -> Option<GlFormat> {
    use Class::*;
    use Format as F;
    let f = |internal, format, ty, class| {
        Some(GlFormat {
            internal,
            format,
            ty,
            class,
        })
    };
    let norm = Norm { render: true };
    let snorm = Norm { render: false };
    let int = Int { render: true };
    let int3 = Int { render: false };
    match format {
        F::R8Unorm => f(R8, RED, UNSIGNED_BYTE, norm),
        F::R8Snorm => f(R8_SNORM, RED, BYTE, snorm),
        F::R8Uint => f(R8UI, RED_INTEGER, UNSIGNED_BYTE, int),
        F::R8Sint => f(R8I, RED_INTEGER, BYTE, int),
        F::R16Uint => f(R16UI, RED_INTEGER, UNSIGNED_SHORT, int),
        F::R16Sint => f(R16I, RED_INTEGER, SHORT, int),
        F::R16Float => f(R16F, RED, HALF_FLOAT, Half),
        // 16-bit normalised formats with EXT_texture_norm16 ([`uses`] gives none without it).
        F::R16Unorm => f(R16_EXT, RED, UNSIGNED_SHORT, norm),
        F::R16Snorm => f(R16_SNORM_EXT, RED, SHORT, snorm),
        F::Rg16Unorm => f(RG16_EXT, RG, UNSIGNED_SHORT, norm),
        F::Rg16Snorm => f(RG16_SNORM_EXT, RG, SHORT, snorm),
        F::Rgba16Unorm => f(RGBA16_EXT, RGBA, UNSIGNED_SHORT, norm),
        F::Rgba16Snorm => f(RGBA16_SNORM_EXT, RGBA, SHORT, snorm),
        F::Rg8Unorm => f(RG8, RG, UNSIGNED_BYTE, norm),
        F::Rg8Snorm => f(RG8_SNORM, RG, BYTE, snorm),
        F::Rg8Uint => f(RG8UI, RG_INTEGER, UNSIGNED_BYTE, int),
        F::Rg8Sint => f(RG8I, RG_INTEGER, BYTE, int),
        F::R32Uint => f(R32UI, RED_INTEGER, UNSIGNED_INT, int),
        F::R32Sint => f(R32I, RED_INTEGER, INT, int),
        F::R32Float => f(R32F, RED, FLOAT, Single),
        F::Rg16Uint => f(RG16UI, RG_INTEGER, UNSIGNED_SHORT, int),
        F::Rg16Sint => f(RG16I, RG_INTEGER, SHORT, int),
        F::Rg16Float => f(RG16F, RG, HALF_FLOAT, Half),
        F::Rgba8Unorm => f(RGBA8, RGBA, UNSIGNED_BYTE, norm),
        F::Rgba8UnormSrgb => f(SRGB8_ALPHA8, RGBA, UNSIGNED_BYTE, norm),
        // Stored as RGBA: red and blue are swapped on the host on the way in and out.
        F::Bgra8Unorm => f(RGBA8, RGBA, UNSIGNED_BYTE, norm),
        F::Bgra8UnormSrgb => f(SRGB8_ALPHA8, RGBA, UNSIGNED_BYTE, norm),
        // BGRX as BGRA with alpha one: written one by the host and by clears, never by draws.
        F::Bgrx8Unorm => f(RGBA8, RGBA, UNSIGNED_BYTE, norm),
        F::Bgrx8UnormSrgb => f(SRGB8_ALPHA8, RGBA, UNSIGNED_BYTE, norm),
        F::Rgba8Snorm => f(RGBA8_SNORM, RGBA, BYTE, snorm),
        F::Rgba8Uint => f(RGBA8UI, RGBA_INTEGER, UNSIGNED_BYTE, int),
        F::Rgba8Sint => f(RGBA8I, RGBA_INTEGER, BYTE, int),
        // Direct3D's packed formats put the first channel in the lowest bits, as GL's _REV types do.
        F::Rgb10a2Unorm => f(RGB10_A2, RGBA, UNSIGNED_INT_2_10_10_10_REV, norm),
        F::Rgb10a2Uint => f(RGB10_A2UI, RGBA_INTEGER, UNSIGNED_INT_2_10_10_10_REV, int),
        F::Rg11b10Float => f(
            R11F_G11F_B10F,
            RGB,
            UNSIGNED_INT_10F_11F_11F_REV,
            SmallFloat,
        ),
        F::Rgb9e5Float => f(RGB9_E5, RGB, UNSIGNED_INT_5_9_9_9_REV, SharedExponent),
        // Direct3D's B5G6R5 has red in the top bits, as GL's 5_6_5 does. Its B5G5R5A1 and
        // B4G4R4A4 have alpha in the top bits, which GL's 5_5_5_1 and 4_4_4_4 put lowest.
        F::B5g6r5Unorm => f(RGB565, RGB, UNSIGNED_SHORT_5_6_5, norm),
        F::Bgr5a1Unorm => f(RGB5_A1, RGBA, UNSIGNED_SHORT_5_5_5_1, norm),
        F::Bgra4Unorm => f(RGBA4, RGBA, UNSIGNED_SHORT_4_4_4_4, norm),
        // 8-bit alpha as RGBA with zero colour: widened by the host, cleared zero, never drawn.
        F::A8Unorm => f(RGBA8, RGBA, UNSIGNED_BYTE, norm),
        F::Rg32Uint => f(RG32UI, RG_INTEGER, UNSIGNED_INT, int),
        F::Rg32Sint => f(RG32I, RG_INTEGER, INT, int),
        F::Rg32Float => f(RG32F, RG, FLOAT, Single),
        F::Rgba16Uint => f(RGBA16UI, RGBA_INTEGER, UNSIGNED_SHORT, int),
        F::Rgba16Sint => f(RGBA16I, RGBA_INTEGER, SHORT, int),
        F::Rgba16Float => f(RGBA16F, RGBA, HALF_FLOAT, Half),
        F::Rgb32Uint => f(RGB32UI, RGB_INTEGER, UNSIGNED_INT, int3),
        F::Rgb32Sint => f(RGB32I, RGB_INTEGER, INT, int3),
        F::Rgb32Float => f(RGB32F, RGB, FLOAT, Single),
        F::Rgba32Uint => f(RGBA32UI, RGBA_INTEGER, UNSIGNED_INT, int),
        F::Rgba32Sint => f(RGBA32I, RGBA_INTEGER, INT, int),
        F::Rgba32Float => f(RGBA32F, RGBA, FLOAT, Single),
        F::Depth16Unorm => f(DEPTH_COMPONENT16, DEPTH_COMPONENT, UNSIGNED_SHORT, Depth),
        F::Depth24Plus => f(DEPTH_COMPONENT24, DEPTH_COMPONENT, UNSIGNED_INT, Depth),
        F::Depth24PlusStencil8 => f(DEPTH24_STENCIL8, DEPTH_STENCIL, UNSIGNED_INT_24_8, Depth),
        F::Depth32Float => f(DEPTH_COMPONENT32F, DEPTH_COMPONENT, FLOAT, Depth),
        F::Depth32FloatStencil8 => f(
            DEPTH32F_STENCIL8,
            DEPTH_STENCIL,
            FLOAT_32_UNSIGNED_INT_24_8_REV,
            Depth,
        ),
        _ => None,
    }
}

/// Whether `format` is signed normalised, whose smallest value a draw reads as the one above it.
pub(crate) fn signed_normalised(format: Format) -> bool {
    gl_format(format).is_some_and(|g| g.class == Class::Norm { render: false })
}

/// Whether `format` holds 16-bit or 32-bit floats, whose NaN payloads and denormals a copy keeps.
pub(crate) fn float_bits(format: Format) -> bool {
    gl_format(format).is_some_and(|g| matches!(g.class, Class::Half | Class::Single))
}

/// Whether the interface's bytes of `format` hold blue first, where GL stores red first
/// ([`wcontainers_gpu::slow::SlowPath::FormatConverted`] on the way in and out).
pub(crate) fn swapped(format: Format) -> bool {
    matches!(
        format,
        Format::Bgra8Unorm | Format::Bgra8UnormSrgb | Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb
    )
}

/// The channels of RGBA storage, red, green, blue and alpha.
pub(crate) const CHANNELS: usize = 4;

/// The channels of its RGBA storage that `format` lacks, a bit each from red: a missing alpha held
/// as one (BGRX), missing colour held as zero (8-bit alpha). Host writes and clears write them,
/// draws leave them, and passes never discard them.
pub(crate) fn unwritten(format: Format) -> u8 {
    let held_in_rgba = matches!(
        format,
        Format::Bgrx8Unorm | Format::Bgrx8UnormSrgb | Format::A8Unorm
    );
    let rgba = FORMAT_FACTS[Format::Rgba8Unorm as usize].components;
    if held_in_rgba {
        (rgba & !FORMAT_FACTS[format as usize].components) as u8
    } else {
        0
    }
}

/// A clear colour as a target of `format` keeps it.
pub(crate) fn clear_value(format: Format, mut value: [u32; 4]) -> [u32; 4] {
    let missing = unwritten(format);
    for (c, v) in value.iter_mut().enumerate() {
        if missing & (1 << c) != 0 {
            *v = if c == CHANNELS - 1 { 1f32 } else { 0f32 }.to_bits();
        }
    }
    value
}

/// The format GL stores texels of `format` as where the host widens them: 8-bit alpha as RGBA.
pub(crate) fn widened(format: Format) -> Option<Format> {
    (format == Format::A8Unorm).then_some(Format::Rgba8Unorm)
}

/// The bit widths of a 16-bit packed format's blue, green, red and alpha fields, from its lowest
/// bits up, as Direct3D packs them (zero for a missing alpha).
pub(crate) type Fields = [u32; CHANNELS];

const B5G6R5_FIELDS: Fields = [5, 6, 5, 0];
const B5G5R5A1_FIELDS: Fields = [5, 5, 5, 1];
const B4G4R4A4_FIELDS: Fields = [4, 4, 4, 4];

/// The fields of a 16-bit packed format.
pub(crate) fn packed_fields(format: Format) -> Option<Fields> {
    match format {
        Format::B5g6r5Unorm => Some(B5G6R5_FIELDS),
        Format::Bgr5a1Unorm => Some(B5G5R5A1_FIELDS),
        Format::Bgra4Unorm => Some(B4G4R4A4_FIELDS),
        _ => None,
    }
}

/// Whether host bytes of `format` are converted before GL takes them ([`stored_texels`]).
pub(crate) fn converts_writes(format: Format) -> bool {
    swapped(format)
        || unwritten(format) != 0
        || packed_fields(format).is_some_and(|[.., alpha]| alpha > 0)
}

/// Appends the texels GL stores for `texels`, whole texels of `format` that [`converts_writes`]:
/// red and blue swapped (BGRX's alpha one), 8-bit alpha as (0, 0, 0, a), and a 16-bit packed
/// format's alpha moved from its highest bits to its lowest, where GL packs it.
pub(crate) fn stored_texels(format: Format, texels: &[u8], out: &mut Vec<u8>) {
    if format == Format::A8Unorm {
        return out.extend(texels.iter().flat_map(|&a| [0, 0, 0, a]));
    }
    if let Some([.., alpha]) = packed_fields(format) {
        for t in texels.as_chunks::<2>().0 {
            out.extend(u16::from_le_bytes(*t).rotate_left(alpha).to_le_bytes());
        }
        return;
    }
    let at = out.len();
    out.extend_from_slice(texels);
    swap_red_blue(&mut out[at..]);
    if unwritten(format) != 0 {
        for [.., alpha] in out[at..].as_chunks_mut::<CHANNELS>().0 {
            *alpha = u8::MAX;
        }
    }
}

/// Swaps red and blue in each 4-byte texel of `texels`.
pub(crate) fn swap_red_blue(texels: &mut [u8]) {
    for t in texels.as_chunks_mut::<4>().0 {
        t.swap(0, 2);
    }
}

/// The extensions that change what formats can do.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct FormatExtensions {
    pub(crate) color_buffer_float: bool,
    pub(crate) float_linear: bool,
    pub(crate) float_blend: bool,
    pub(crate) norm16: bool,
    pub(crate) render_snorm: bool,
}

impl FormatExtensions {
    pub(crate) fn found(ext: &std::collections::BTreeSet<&'static str>) -> FormatExtensions {
        FormatExtensions {
            color_buffer_float: ext.contains("EXT_color_buffer_float"),
            float_linear: ext.contains("OES_texture_float_linear"),
            float_blend: ext.contains("EXT_float_blend"),
            norm16: ext.contains("EXT_texture_norm16"),
            render_snorm: ext.contains("EXT_render_snorm"),
        }
    }
}

/// The unsigned integer twin of a float format GL does not read back and the host keeps no copy of
/// (the packed R11G11B10, in one 32-bit word), whose bits a draw copies into it so they can be read
/// back. 16-bit floats have none: a single-sampled one is always kept on the host (`host::kept`),
/// and a multisampled one is never read back (`TextureDesc::samples`).
pub(crate) fn bits_twin(format: Format) -> Option<Format> {
    (format == Format::Rg11b10Float).then_some(Format::R32Uint)
}

/// What `format` can be used for on a context with `ext`.
pub(crate) fn uses(format: Format, ext: FormatExtensions) -> FormatUse {
    // Block-compressed formats are sampled natively or decoded, and read back from the host copy.
    if crate::host::decoded(format).is_some() {
        return FormatUse::SAMPLE
            .union(FormatUse::FILTER)
            .union(FormatUse::COPY_OUT);
    }
    let Some(gl) = gl_format(format) else {
        return FormatUse::empty();
    };
    let norm16 = matches!(gl.class, Class::Norm { .. }) && matches!(gl.ty, UNSIGNED_SHORT | SHORT);
    if norm16 && !ext.norm16 {
        return FormatUse::empty();
    }
    let target = FormatUse::RENDER.union(FormatUse::BLEND);
    let mut uses = FormatUse::SAMPLE;
    uses.insert(match gl.class {
        Class::Norm { render: true } => FormatUse::FILTER.union(target),
        Class::Norm { render: false } if ext.render_snorm => FormatUse::FILTER.union(target),
        Class::Norm { render: false } | Class::SharedExponent => FormatUse::FILTER,
        Class::Half | Class::SmallFloat if ext.color_buffer_float => {
            FormatUse::FILTER.union(target)
        }
        Class::Half | Class::SmallFloat => FormatUse::FILTER,
        Class::Single => {
            let mut u = FormatUse::empty();
            u.set(FormatUse::FILTER, ext.float_linear);
            // RGB32F is never colour-renderable.
            if ext.color_buffer_float && gl.format != RGB {
                u.insert(FormatUse::RENDER);
                u.set(FormatUse::BLEND, ext.float_blend);
            }
            u
        }
        Class::Int { render } if render => FormatUse::RENDER,
        Class::Int { .. } => FormatUse::empty(),
        Class::Depth => FormatUse::DEPTH_STENCIL,
    });
    // B4G4R4A4 is sampled only, as Direct3D 11 hardware and the WebGPU back end have it.
    if format == Format::Bgra4Unorm {
        uses -= target;
    }
    // Depth and stencil read back by draws into a colour texture; stencil is sampled with
    // WEBGL_stencil_texturing or from a copy filled by draws.
    // Formats GL cannot read back are read from the host copy, which draws into signed normalised
    // formats leave behind.
    let held = crate::host::kept(format) && !(signed_normalised(format) && ext.render_snorm);
    // Packed floats read back through the bits of their integer twin, drawn into it.
    let twin = bits_twin(format).is_some();
    if read_as(format, ext).is_some() || gl.class == Class::Depth || held || twin {
        uses |= FormatUse::COPY_OUT;
    }
    // The canvas's drawing buffer is RGBA8, which surfaces present into; BGRA8 is stored as RGBA8.
    if matches!(format, Format::Rgba8Unorm | Format::Bgra8Unorm) {
        uses |= FormatUse::PRESENT;
    }
    uses
}

/// How `readPixels` reads a format's texels: always four components of `ty` (`comp_read` bytes each),
/// of which the texel keeps `n` from component `first`, each the low `comp_kept` bytes, red and
/// blue swapped where `swap` is set; or, where `fields` is set, RGBA bytes packed again into a
/// 16-bit packed format's fields ([`packed_fields`]; 8 bits keep every narrower value apart, so the
/// packing is exact).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ReadAs {
    pub(crate) format: u32,
    pub(crate) ty: u32,
    pub(crate) comp_read: usize,
    pub(crate) comp_kept: usize,
    pub(crate) n: usize,
    pub(crate) first: usize,
    pub(crate) swap: bool,
    pub(crate) fields: Option<Fields>,
}

impl ReadAs {
    pub(crate) fn texel_read(self) -> usize {
        4 * self.comp_read
    }

    pub(crate) fn texel_kept(self) -> usize {
        self.n * self.comp_kept
    }

    /// Whether `readPixels`' bytes differ from the texels' own.
    pub(crate) fn repacks(self) -> bool {
        self.texel_read() != self.texel_kept() || self.swap
    }

    /// Whether the host converts the values read, not only keeps part of each texel's bytes
    /// ([`wcontainers_gpu::slow::SlowPath::FormatConverted`]).
    pub(crate) fn converts(self) -> bool {
        self.swap || self.fields.is_some()
    }

    /// Keeps each texel's stored bytes of `read`, texels as `readPixels` wrote them, in `kept`.
    pub(crate) fn repack(self, read: &[u8], kept: &mut [u8]) {
        let (r, k) = (self.texel_read(), self.texel_kept());
        if let Some(fields) = self.fields {
            // Each byte rounded to the nearest step of its field, blue's field lowest.
            let byte = u32::from(u8::MAX);
            for (from, to) in read.chunks_exact(r).zip(kept.chunks_exact_mut(k)) {
                let &[r, g, b, a] = from else { continue };
                let bgra = [b, g, r, a];
                let (packed, _) =
                    bgra.iter()
                        .zip(fields)
                        .fold((0, 0), |(packed, at), (&v, bits)| {
                            let max = (1 << bits) - 1;
                            (
                                packed | ((u32::from(v) * max + byte / 2) / byte) << at,
                                at + bits,
                            )
                        });
                to.copy_from_slice(&(packed as u16).to_le_bytes());
            }
            return;
        }
        if self.swap {
            let n = read.len().min(kept.len());
            kept[..n].copy_from_slice(&read[..n]);
            return swap_red_blue(&mut kept[..n]);
        }
        for (from, to) in read.chunks_exact(r).zip(kept.chunks_exact_mut(k)) {
            for c in 0..self.n {
                let at = (self.first + c) * self.comp_read;
                to[c * self.comp_kept..(c + 1) * self.comp_kept]
                    .copy_from_slice(&from[at..at + self.comp_kept]);
            }
        }
    }
}

/// How GLES 3.0's `readPixels` reads `format` back exactly (its always-supported pairs: normalised
/// bytes as RGBA bytes, integers as RGBA 32-bit integers, and floats as RGBA floats with
/// EXT_color_buffer_float; 16-bit normalised ones as RGBA shorts with EXT_texture_norm16), or None
/// where it cannot: formats that are not colour-renderable, packed floats, 16-bit floats, and signed
/// normalised ones, whose -128 `readPixels` returns as -127 even with EXT_render_snorm.
pub(crate) fn read_as(format: Format, ext: FormatExtensions) -> Option<ReadAs> {
    let gl = gl_format(format)?;
    // GLES 3.0 reads 10-10-10-2 surfaces in their own packing as well.
    if gl.ty == UNSIGNED_INT_2_10_10_10_REV {
        return Some(ReadAs {
            format: gl.format,
            ty: gl.ty,
            comp_read: 1,
            comp_kept: 1,
            n: 4,
            first: 0,
            swap: false,
            fields: None,
        });
    }
    // The 16-bit packed formats render, and read back as normalised bytes, packed again on the host.
    if let Some(fields) = packed_fields(format) {
        return Some(ReadAs {
            format: RGBA,
            ty: UNSIGNED_BYTE,
            comp_read: 1,
            comp_kept: 2,
            n: 1,
            first: 0,
            swap: false,
            fields: Some(fields),
        });
    }
    let comp_kept = match gl.ty {
        UNSIGNED_BYTE | BYTE => 1,
        UNSIGNED_SHORT | SHORT => 2,
        UNSIGNED_INT | INT | FLOAT => 4,
        _ => return None,
    };
    let (format_read, ty, comp_read) = match gl.class {
        Class::Norm { render: true } if gl.ty == UNSIGNED_BYTE => (RGBA, UNSIGNED_BYTE, 1),
        // The other unsigned normalised formats are 16-bit, which exist only with
        // EXT_texture_norm16 ([`uses`]); the packed ones are read above.
        Class::Norm { render: true } => (RGBA, UNSIGNED_SHORT, 2),
        Class::Int { render: true } if matches!(gl.ty, BYTE | SHORT | INT) => {
            (RGBA_INTEGER, INT, 4)
        }
        Class::Int { render: true } => (RGBA_INTEGER, UNSIGNED_INT, 4),
        // RGB32F, which GL does not read, is read from its host copy (`host::kept`) instead.
        Class::Single if ext.color_buffer_float => (RGBA, FLOAT, 4),
        _ => return None,
    };
    let (_, _, texel) = FORMAT_FACTS[format as usize].block;
    Some(ReadAs {
        format: format_read,
        ty,
        comp_read,
        comp_kept,
        n: texel as usize / comp_kept,
        // 8-bit alpha keeps the fourth component alone.
        first: FORMAT_FACTS[format as usize].components.trailing_zeros() as usize,
        swap: swapped(format),
        fields: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every 16-bit packed texel written as GL stores it, then read as `readPixels` gives GL's
    /// fields (red highest, alpha lowest, each `v * 255 / max` rounded), packs back to itself.
    #[test]
    fn packed_texels_written_and_read_back_keep_their_bits() {
        let ext = FormatExtensions::default();
        for format in [Format::B5g6r5Unorm, Format::Bgr5a1Unorm, Format::Bgra4Unorm] {
            let read = read_as(format, ext).unwrap();
            let [b, g, r, a] = packed_fields(format).unwrap();
            for v in 0..=u16::MAX {
                let mut stored = Vec::new();
                if converts_writes(format) {
                    stored_texels(format, &v.to_le_bytes(), &mut stored);
                } else {
                    stored.extend(v.to_le_bytes());
                }
                let gl = u32::from(u16::from_le_bytes([stored[0], stored[1]]));
                let (mut bytes, mut at) = ([u8::MAX; 4], 0);
                for (c, bits) in [(3, a), (2, b), (1, g), (0, r)] {
                    if bits > 0 {
                        let max = (1 << bits) - 1;
                        let x = (gl >> at) & max;
                        bytes[c] = ((x * 255 + max / 2) / max) as u8;
                        at += bits;
                    }
                }
                let mut kept = [0; 2];
                read.repack(&bytes, &mut kept);
                let used = (1u32 << (b + g + r + a)) - 1;
                assert_eq!(
                    u32::from(u16::from_le_bytes(kept)),
                    u32::from(v) & used,
                    "{format:?}"
                );
            }
        }
    }

    /// The host converts what `readPixels` reads (`FormatConverted`) for the packed 16-bit formats,
    /// read as bytes and packed again, and for BGRA, read as RGBA and swapped; it only keeps part of
    /// each texel for formats read wider than stored, and nothing for RGBA8.
    #[test]
    fn reads_of_packed_and_swapped_formats_convert() {
        let ext = FormatExtensions::default();
        for (format, converts) in [
            (Format::B5g6r5Unorm, true),
            (Format::Bgr5a1Unorm, true),
            (Format::Bgra4Unorm, true),
            (Format::Bgra8Unorm, true),
            (Format::Rgba8Unorm, false),
            (Format::R8Uint, false),
        ] {
            let read = read_as(format, ext).expect("read back");
            assert_eq!(read.converts(), converts, "{format:?}");
        }
    }

    /// Every format with an sRGB twin, and the twin, is read back as stored or kept on the host,
    /// with or without the extensions that change reads: so an sRGB twin's copies keep every byte.
    /// The list is every twin pair of the formats' facts.
    #[test]
    fn every_format_with_an_srgb_twin_is_read_as_stored() {
        use Format as F;
        let pairs = [
            (F::Rgba8Unorm, F::Rgba8UnormSrgb),
            (F::Bgra8Unorm, F::Bgra8UnormSrgb),
            (F::Bgrx8Unorm, F::Bgrx8UnormSrgb),
            (F::Bc1RgbaUnorm, F::Bc1RgbaUnormSrgb),
            (F::Bc2RgbaUnorm, F::Bc2RgbaUnormSrgb),
            (F::Bc3RgbaUnorm, F::Bc3RgbaUnormSrgb),
            (F::Bc7RgbaUnorm, F::Bc7RgbaUnormSrgb),
            (F::Etc2Rgb8Unorm, F::Etc2Rgb8UnormSrgb),
            (F::Etc2Rgba8Unorm, F::Etc2Rgba8UnormSrgb),
            (F::Astc4x4Unorm, F::Astc4x4UnormSrgb),
        ];
        let twins = FORMAT_FACTS
            .iter()
            .enumerate()
            .filter(|(i, f)| f.linear as usize != *i)
            .count();
        assert_eq!(twins, pairs.len());
        let all = FormatExtensions {
            color_buffer_float: true,
            float_linear: true,
            float_blend: true,
            norm16: true,
            render_snorm: true,
        };
        for (linear, srgb) in pairs {
            assert_eq!(FORMAT_FACTS[srgb as usize].linear, linear);
            for format in [linear, srgb] {
                for ext in [FormatExtensions::default(), all] {
                    let as_stored =
                        read_as(format, ext).is_some_and(|r| r.texel_read() == r.texel_kept());
                    assert!(crate::host::kept(format) || as_stored, "{format:?}");
                }
            }
        }
    }

    /// Host bytes are converted before GL takes them exactly where GL's layout differs from the
    /// interface's (Direct3D's): BGRA and BGRX are stored red first, 8-bit alpha as RGBA, and
    /// B5G5R5A1 and B4G4R4A4 with alpha in their lowest bits; B5G6R5 is GL's 5_6_5 as it is, and
    /// RGBA8 and R8 are GL's own.
    #[test]
    fn writes_convert_only_where_gls_layout_differs() {
        use Format as F;
        let cases = [
            (F::Bgra8Unorm, true),
            (F::Bgrx8UnormSrgb, true),
            (F::A8Unorm, true),
            (F::Bgr5a1Unorm, true),
            (F::Bgra4Unorm, true),
            (F::B5g6r5Unorm, false),
            (F::Rgba8Unorm, false),
            (F::R8Unorm, false),
        ];
        for (format, converts) in cases {
            assert_eq!(converts_writes(format), converts, "{format:?}");
        }
    }

    /// 8-bit alpha is stored as (0, 0, 0, a), and read back as its alpha alone.
    #[test]
    fn alpha_texels_widened_and_read_back() {
        let mut stored = Vec::new();
        stored_texels(Format::A8Unorm, &[7, 200], &mut stored);
        assert_eq!(stored, [0, 0, 0, 7, 0, 0, 0, 200]);
        let read = read_as(Format::A8Unorm, FormatExtensions::default()).unwrap();
        let mut kept = [0; 2];
        read.repack(&[1, 2, 3, 7, 4, 5, 6, 200], &mut kept);
        assert_eq!(kept, [7, 200]);
        // A channel a format lacks is a nought, and an alpha a one, whichever format was cleared before.
        let [none, half, one] = [0f32, 0.5, 1.0].map(f32::to_bits);
        for (format, kept) in [
            (Format::A8Unorm, [none, none, none, half]),
            (Format::Bgrx8Unorm, [half, half, half, one]),
            (Format::Rgba8Unorm, [half; 4]),
            (Format::A8Unorm, [none, none, none, half]),
        ] {
            assert_eq!(clear_value(format, [half; 4]), kept, "{format:?}");
        }
    }

    /// Each format's uses follow its row of GLES 3.0's table (section 3.8.3, table 3.13) and the
    /// extensions that change it: EXT_color_buffer_float makes 16-bit, small and 32-bit floats
    /// (all but RGB32F) targets, OES_texture_float_linear makes 32-bit floats filterable,
    /// EXT_float_blend makes 32-bit float targets blendable, EXT_texture_norm16 gives the 16-bit
    /// normalised formats at all, and EXT_render_snorm makes the signed normalised ones targets.
    /// A format is copied out where `readPixels` reads it, through its integer twin (16-bit and
    /// small floats), by a draw (depth) or from the host copy (formats GL cannot read, while no
    /// draw writes them); the canvas presents RGBA8 and BGRA8.
    #[test]
    fn uses_follow_gles_3_0s_table_and_the_extensions() {
        use Format as F;
        let (s, f, r, b, c, p, d) = (
            FormatUse::SAMPLE,
            FormatUse::FILTER,
            FormatUse::RENDER,
            FormatUse::BLEND,
            FormatUse::COPY_OUT,
            FormatUse::PRESENT,
            FormatUse::DEPTH_STENCIL,
        );
        let none = FormatExtensions::default();
        let with = |set: fn(&mut FormatExtensions)| {
            let mut e = none;
            set(&mut e);
            e
        };
        let cbf = with(|e| e.color_buffer_float = true);
        let all = FormatExtensions {
            color_buffer_float: true,
            float_linear: true,
            float_blend: true,
            norm16: true,
            render_snorm: true,
        };
        let cases = [
            (F::Rgba8Unorm, none, s | f | r | b | c | p),
            (F::Bgra8Unorm, none, s | f | r | b | c | p),
            (F::Rg8Unorm, none, s | f | r | b | c),
            (F::Bgra4Unorm, none, s | f | c),
            (F::R8Uint, none, s | r | c),
            (F::Rgb32Uint, all, s | c),
            (F::Rgb32Sint, none, s | c),
            (F::Rgb9e5Float, none, s | f | c),
            (F::Rgb9e5Float, all, s | f | c),
            (F::R16Float, none, s | f | c),
            (F::R16Float, cbf, s | f | r | b | c),
            (F::Rg11b10Float, none, s | f | c),
            (F::Rg11b10Float, cbf, s | f | r | b | c),
            (F::R32Float, none, s),
            (F::R32Float, cbf, s | r | c),
            (F::R32Float, with(|e| e.float_linear = true), s | f),
            (F::R32Float, with(|e| e.float_blend = true), s),
            (F::R32Float, all, s | f | r | b | c),
            (F::Rgb32Float, all, s | f | c),
            (F::Rgb32Float, none, s | c),
            (F::R16Unorm, none, FormatUse::empty()),
            (F::R16Snorm, none, FormatUse::empty()),
            (F::R16Uint, none, s | r | c),
            (F::R16Unorm, with(|e| e.norm16 = true), s | f | r | b | c),
            (F::Rgba16Unorm, all, s | f | r | b | c),
            (F::R16Snorm, with(|e| e.norm16 = true), s | f | c),
            (F::R16Snorm, all, s | f | r | b),
            (F::R8Snorm, none, s | f | c),
            (F::R8Snorm, with(|e| e.render_snorm = true), s | f | r | b),
            (F::Depth16Unorm, none, s | d | c),
            (F::Depth32FloatStencil8, all, s | d | c),
            (F::Rg8Uint, none, s | r | c),
            (F::R32Sint, none, s | r | c),
            (F::Rg32Sint, none, s | r | c),
            (F::Rgba16Sint, none, s | r | c),
            (F::Rgb10a2Unorm, none, s | f | r | b | c),
            (F::Rgb10a2Uint, none, s | r | c),
            (F::Rg32Float, none, s),
            (F::Rg32Float, all, s | f | r | b | c),
            // Block-compressed formats are sampled, filtered and read back from the host copy.
            (F::Bc1RgbaUnorm, none, s | f | c),
            (F::Bc7RgbaUnorm, all, s | f | c),
        ];
        for (format, ext, want) in cases {
            assert_eq!(uses(format, ext), want, "{format:?} with {ext:?}");
        }
    }

    /// Each format GL ES 3.0 holds is stored in its sized internal format of the same channels and
    /// bits (Table 3.13; the 16-bit normalised ones EXT_texture_norm16's), and written in the format
    /// and type Table 3.2 pairs with that internal format: integers in `*_INTEGER`, packed texels in
    /// the `_REV` or packed type whose bits match Direct3D's, BGRA and BGRX as RGBA (swapped on the
    /// host), 8-bit alpha as RGBA, the three-channel 32-bit integers in GL's own three-channel
    /// formats. Its class is the row of Table 3.13 it sits in. Every other format GL ES 3.0 does not
    /// hold as it is: none.
    #[test]
    fn formats_are_stored_in_gles_3_0s_sized_formats_of_the_same_channels() {
        use Class::*;
        use Format as F;
        let (norm, snorm) = (Norm { render: true }, Norm { render: false });
        let (int, int3) = (Int { render: true }, Int { render: false });
        let rows = [
            (F::R8Unorm, R8, RED, UNSIGNED_BYTE, norm),
            (F::R8Snorm, R8_SNORM, RED, BYTE, snorm),
            (F::R8Uint, R8UI, RED_INTEGER, UNSIGNED_BYTE, int),
            (F::R8Sint, R8I, RED_INTEGER, BYTE, int),
            (F::R16Uint, R16UI, RED_INTEGER, UNSIGNED_SHORT, int),
            (F::R16Sint, R16I, RED_INTEGER, SHORT, int),
            (F::R16Float, R16F, RED, HALF_FLOAT, Half),
            (F::R16Unorm, R16_EXT, RED, UNSIGNED_SHORT, norm),
            (F::R16Snorm, R16_SNORM_EXT, RED, SHORT, snorm),
            (F::Rg16Unorm, RG16_EXT, RG, UNSIGNED_SHORT, norm),
            (F::Rg16Snorm, RG16_SNORM_EXT, RG, SHORT, snorm),
            (F::Rgba16Unorm, RGBA16_EXT, RGBA, UNSIGNED_SHORT, norm),
            (F::Rgba16Snorm, RGBA16_SNORM_EXT, RGBA, SHORT, snorm),
            (F::Rg8Unorm, RG8, RG, UNSIGNED_BYTE, norm),
            (F::Rg8Snorm, RG8_SNORM, RG, BYTE, snorm),
            (F::Rg8Uint, RG8UI, RG_INTEGER, UNSIGNED_BYTE, int),
            (F::Rg8Sint, RG8I, RG_INTEGER, BYTE, int),
            (F::R32Uint, R32UI, RED_INTEGER, UNSIGNED_INT, int),
            (F::R32Sint, R32I, RED_INTEGER, INT, int),
            (F::R32Float, R32F, RED, FLOAT, Single),
            (F::Rg16Uint, RG16UI, RG_INTEGER, UNSIGNED_SHORT, int),
            (F::Rg16Sint, RG16I, RG_INTEGER, SHORT, int),
            (F::Rg16Float, RG16F, RG, HALF_FLOAT, Half),
            (F::Rgba8Unorm, RGBA8, RGBA, UNSIGNED_BYTE, norm),
            (F::Rgba8UnormSrgb, SRGB8_ALPHA8, RGBA, UNSIGNED_BYTE, norm),
            (F::Bgra8Unorm, RGBA8, RGBA, UNSIGNED_BYTE, norm),
            (F::Bgra8UnormSrgb, SRGB8_ALPHA8, RGBA, UNSIGNED_BYTE, norm),
            (F::Bgrx8Unorm, RGBA8, RGBA, UNSIGNED_BYTE, norm),
            (F::Bgrx8UnormSrgb, SRGB8_ALPHA8, RGBA, UNSIGNED_BYTE, norm),
            (F::Rgba8Snorm, RGBA8_SNORM, RGBA, BYTE, snorm),
            (F::Rgba8Uint, RGBA8UI, RGBA_INTEGER, UNSIGNED_BYTE, int),
            (F::Rgba8Sint, RGBA8I, RGBA_INTEGER, BYTE, int),
            (
                F::Rgb10a2Unorm,
                RGB10_A2,
                RGBA,
                UNSIGNED_INT_2_10_10_10_REV,
                norm,
            ),
            (
                F::Rgb10a2Uint,
                RGB10_A2UI,
                RGBA_INTEGER,
                UNSIGNED_INT_2_10_10_10_REV,
                int,
            ),
            (
                F::Rg11b10Float,
                R11F_G11F_B10F,
                RGB,
                UNSIGNED_INT_10F_11F_11F_REV,
                SmallFloat,
            ),
            (
                F::Rgb9e5Float,
                RGB9_E5,
                RGB,
                UNSIGNED_INT_5_9_9_9_REV,
                SharedExponent,
            ),
            (F::B5g6r5Unorm, RGB565, RGB, UNSIGNED_SHORT_5_6_5, norm),
            (F::Bgr5a1Unorm, RGB5_A1, RGBA, UNSIGNED_SHORT_5_5_5_1, norm),
            (F::Bgra4Unorm, RGBA4, RGBA, UNSIGNED_SHORT_4_4_4_4, norm),
            (F::A8Unorm, RGBA8, RGBA, UNSIGNED_BYTE, norm),
            (F::Rg32Uint, RG32UI, RG_INTEGER, UNSIGNED_INT, int),
            (F::Rg32Sint, RG32I, RG_INTEGER, INT, int),
            (F::Rg32Float, RG32F, RG, FLOAT, Single),
            (F::Rgba16Uint, RGBA16UI, RGBA_INTEGER, UNSIGNED_SHORT, int),
            (F::Rgba16Sint, RGBA16I, RGBA_INTEGER, SHORT, int),
            (F::Rgba16Float, RGBA16F, RGBA, HALF_FLOAT, Half),
            (F::Rgb32Uint, RGB32UI, RGB_INTEGER, UNSIGNED_INT, int3),
            (F::Rgb32Sint, RGB32I, RGB_INTEGER, INT, int3),
            (F::Rgb32Float, RGB32F, RGB, FLOAT, Single),
            (F::Rgba32Uint, RGBA32UI, RGBA_INTEGER, UNSIGNED_INT, int),
            (F::Rgba32Sint, RGBA32I, RGBA_INTEGER, INT, int),
            (F::Rgba32Float, RGBA32F, RGBA, FLOAT, Single),
            (
                F::Depth16Unorm,
                DEPTH_COMPONENT16,
                DEPTH_COMPONENT,
                UNSIGNED_SHORT,
                Depth,
            ),
            (
                F::Depth24Plus,
                DEPTH_COMPONENT24,
                DEPTH_COMPONENT,
                UNSIGNED_INT,
                Depth,
            ),
            (
                F::Depth24PlusStencil8,
                DEPTH24_STENCIL8,
                DEPTH_STENCIL,
                UNSIGNED_INT_24_8,
                Depth,
            ),
            (
                F::Depth32Float,
                DEPTH_COMPONENT32F,
                DEPTH_COMPONENT,
                FLOAT,
                Depth,
            ),
            (
                F::Depth32FloatStencil8,
                DEPTH32F_STENCIL8,
                DEPTH_STENCIL,
                FLOAT_32_UNSIGNED_INT_24_8_REV,
                Depth,
            ),
        ];
        use serde::Deserialize;
        let every: Vec<Format> = (0..)
            .map_while(|n| {
                Format::deserialize(
                    serde::de::value::U32Deserializer::<serde::de::value::Error>::new(n),
                )
                .ok()
            })
            .collect();
        assert_eq!(every.len(), wcontainers_gpu::format::FORMAT_COUNT);
        for format in every {
            let want = rows.iter().find(|r| r.0 == format);
            let got = gl_format(format);
            match (want, got) {
                (Some(&(_, internal, f, ty, class)), Some(g)) => assert_eq!(
                    (g.internal, g.format, g.ty, g.class),
                    (internal, f, ty, class),
                    "{format:?}"
                ),
                (None, None) => {}
                _ => panic!("{format:?}: wanted {want:?}, got {got:?}"),
            }
        }
    }
}
