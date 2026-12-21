//! Block-compressed (BC) textures on a device without `texture-compression-bc` (plan 4.12,
//! `BlockDecoded`): the GPU texture holds the decoded texels, sampled and filtered as the blocks
//! would be, and the back end keeps the blocks on the host, updated by every write and copy, to
//! answer read backs and copies in blocks.

use crate::memory::{
    WriteSource, finish_read_impl, host_readback, read_back_impl, write_buffer_impl, write_texels,
    write_texture_impl,
};
use wcontainers_gpu::Gpu;
use wcontainers_gpu::{
    format::FORMAT_FACTS, format::Format, resource::CopyBufferTexture, resource::Extent,
    resource::ReadSource, resource::TextureDesc, resource::TextureDimension,
    resource::TextureRegion, resource::WriteMode, slow::SlowPath,
};

use crate::{Readback, Texture, WebGpu, texture_of};
use wcontainers_gpu::error::GpuError;

/// Texels along each side of a BC block, as `Format::block` gives every BC format.
const SIDE: usize = 4;
/// Texels of a BC block.
const BLOCK_TEXELS: usize = SIDE * SIDE;
/// Channels of BC6H's texels as the decoder gives them (red, green, blue).
const RGB: usize = 3;
/// The widest decoded texel (`Rgba16Float`).
const WIDEST_DECODED: usize = size_of::<[half::f16; 4]>();

/// The format a BC format is stored in when decoded: 8-bit RGBA (sRGB kept) for BC1 to BC3 and
/// BC7, 16-bit floats for BC4 and BC5 (their interpolated values) and BC6H (what it decodes to).
pub(crate) fn decoded(format: Format) -> Option<Format> {
    use Format::*;
    Some(match format {
        Bc1RgbaUnorm | Bc2RgbaUnorm | Bc3RgbaUnorm | Bc7RgbaUnorm => Rgba8Unorm,
        Bc1RgbaUnormSrgb | Bc2RgbaUnormSrgb | Bc3RgbaUnormSrgb | Bc7RgbaUnormSrgb => Rgba8UnormSrgb,
        Bc4RUnorm | Bc4RSnorm => R16Float,
        Bc5RgUnorm | Bc5RgSnorm => Rg16Float,
        Bc6hRgbUfloat | Bc6hRgbFloat => Rgba16Float,
        _ => return None,
    })
}

/// The blocks of a new texture, all zero: one array of block rows per level and layer, or per level
/// of a 3D texture with its slices in order.
pub(crate) fn zeroed(desc: &TextureDesc) -> Vec<Vec<u8>> {
    let bytes = FORMAT_FACTS[desc.format as usize].block.2 as usize;
    let layers = if desc.dimension == TextureDimension::D3 {
        1
    } else {
        desc.depth_or_layers
    };
    (0..desc.mip_levels)
        .flat_map(|mip| {
            let (w, h, slices) = level(desc, mip);
            (0..layers).map(move |_| vec![0; (w * h * slices) as usize * bytes])
        })
        .collect()
}

/// Shows a new decoded texture as its zero blocks decode.
///
/// Gives a new texture held decoded the texels its zero blocks decode to, where those are not
/// zero: BC1's opaque black and BC6H's alpha of one. Every texel of a zero block is the same.
pub(crate) fn show_zero_blocks(gpu: &mut WebGpu, texture: &Texture, desc: &TextureDesc) {
    let Some(held) = decoded(desc.format) else {
        return;
    };
    let bytes = FORMAT_FACTS[desc.format as usize].block.2 as usize;
    let mut texels = [0u8; BLOCK_TEXELS * WIDEST_DECODED];
    decode_block(desc.format, &vec![0; bytes], &mut texels);
    if texels == [0; BLOCK_TEXELS * WIDEST_DECODED] {
        return;
    }
    let texel = FORMAT_FACTS[held as usize].block.2;
    for mip in 0..desc.mip_levels {
        let (_, _, slices) = level(desc, mip);
        let layers = if desc.dimension == TextureDimension::D3 {
            slices
        } else {
            desc.depth_or_layers
        };
        let size = |n: u32| (n >> mip).max(1);
        let extent = Extent {
            width: size(desc.width),
            height: size(desc.height),
            depth_or_layers: layers,
        };
        let region = TextureRegion {
            texture,
            mip,
            layer: 0,
            origin: Default::default(),
            stencil: false,
        };
        let all = texels[..texel as usize].repeat((extent.width * extent.height * layers) as usize);
        gpu.record_slow_path(SlowPath::BlockDecoded);
        let mut src = WriteSource::Owned(&all);
        let pitch = extent.width * texel;
        write_texels(
            gpu,
            &region,
            extent,
            &mut src,
            pitch,
            extent.height,
            WriteMode::Ordered,
        );
    }
}

/// Blocks across and down one level, and its slices (1 but for 3D).
fn level(desc: &TextureDesc, mip: u32) -> (u32, u32, u32) {
    let (bw, bh, _) = FORMAT_FACTS[desc.format as usize].block;
    let size = |n: u32| (n >> mip).max(1);
    let slices = if desc.dimension == TextureDimension::D3 {
        size(desc.depth_or_layers)
    } else {
        1
    };
    (
        size(desc.width).div_ceil(bw),
        size(desc.height).div_ceil(bh),
        slices,
    )
}

/// A region in blocks: its level, the subresource and slice of each of its layers, its first block,
/// and its blocks across and down.
struct Area {
    mip: u32,
    first: (u32, u32),
    cols: u32,
    rows: u32,
    layers: Vec<(usize, u32)>,
}

impl Area {
    fn of<B: wcontainers_gpu::Gpu>(
        desc: &TextureDesc,
        region: &TextureRegion<'_, B>,
        extent: Extent,
    ) -> Result<Area, &'static str> {
        let (bw, bh, _) = FORMAT_FACTS[desc.format as usize].block;
        let (o, mip, n) = (region.origin, region.mip, extent.depth_or_layers);
        if !o.x.is_multiple_of(bw) || !o.y.is_multiple_of(bh) {
            return Err("a region of a block-compressed texture not on block edges");
        }
        const PAST: &str = "a region past a block-compressed texture's level";
        if mip >= desc.mip_levels {
            return Err(PAST);
        }
        let (w, h, slices) = level(desc, mip);
        let first = (o.x / bw, o.y / bh);
        let (cols, rows) = (extent.width.div_ceil(bw), extent.height.div_ceil(bh));
        // The layers (or a 3D level's slices) from the first, which must all be in the texture.
        let (start, end) = match desc.dimension {
            TextureDimension::D3 => (o.z, slices),
            TextureDimension::D2 => (region.layer, desc.depth_or_layers),
        };
        if first.0 + cols > w || first.1 + rows > h || start.saturating_add(n) > end {
            return Err(PAST);
        }
        let layers = (start..start + n)
            .map(|l| match desc.dimension {
                TextureDimension::D3 => (mip as usize, l),
                TextureDimension::D2 => ((mip * desc.depth_or_layers + l) as usize, 0),
            })
            .collect();
        Ok(Area {
            mip,
            first,
            cols,
            rows,
            layers,
        })
    }

    /// Where row `r` of layer `l` starts in its subresource, in bytes.
    fn at(&self, desc: &TextureDesc, l: usize, r: u32) -> usize {
        let (w, h, _) = level(desc, self.mip);
        let slice = self.layers[l].1;
        ((slice * h + self.first.1 + r) * w + self.first.0) as usize
            * FORMAT_FACTS[desc.format as usize].block.2 as usize
    }
}

/// Stores blocks from `data` (rows `row_pitch` bytes apart, layers `rows_per_layer` rows apart).
fn put(
    desc: &TextureDesc,
    blocks: &mut [Vec<u8>],
    area: &Area,
    data: &[u8],
    row_pitch: u32,
    rows_per_layer: u32,
) -> Result<(), &'static str> {
    let row = (area.cols * FORMAT_FACTS[desc.format as usize].block.2) as usize;
    for (l, &(sub, _)) in area.layers.iter().enumerate() {
        for r in 0..area.rows {
            let from = (l * rows_per_layer as usize + r as usize) * row_pitch as usize;
            let src = data
                .get(from..from + row)
                .ok_or("a block-compressed copy or write with fewer bytes than its extent")?;
            let to = area.at(desc, l, r);
            blocks[sub][to..to + row].copy_from_slice(src);
        }
    }
    Ok(())
}

/// The blocks of an area, rows packed.
fn take(desc: &TextureDesc, blocks: &[Vec<u8>], area: &Area) -> Vec<u8> {
    let row = (area.cols * FORMAT_FACTS[desc.format as usize].block.2) as usize;
    let mut out = Vec::with_capacity(row * (area.rows as usize) * area.layers.len());
    for (l, &(sub, _)) in area.layers.iter().enumerate() {
        for r in 0..area.rows {
            let from = area.at(desc, l, r);
            out.extend_from_slice(&blocks[sub][from..from + row]);
        }
    }
    out
}

/// Decodes one block into `SIDE` by `SIDE` texels of `decoded(format)`, rows packed.
pub(crate) fn decode_block(format: Format, block: &[u8], out: &mut [u8]) {
    use Format::*;
    // The decoder's pitches are a row's elements: bytes, floats or halves.
    let row_bytes = SIDE * decoded(format).map_or(0, |d| FORMAT_FACTS[d as usize].block.2 as usize);
    let signed = matches!(format, Bc4RSnorm | Bc5RgSnorm | Bc6hRgbFloat);
    let halves = |values: &[f32], out: &mut [u8]| {
        for (v, o) in values.iter().zip(out.as_chunks_mut::<2>().0) {
            *o = half::f16::from_f32(*v).to_le_bytes();
        }
    };
    match format {
        Bc1RgbaUnorm | Bc1RgbaUnormSrgb => bcdec_rs::bc1(block, out, row_bytes),
        Bc2RgbaUnorm | Bc2RgbaUnormSrgb => bcdec_rs::bc2(block, out, row_bytes),
        Bc3RgbaUnorm | Bc3RgbaUnormSrgb => bcdec_rs::bc3(block, out, row_bytes),
        Bc7RgbaUnorm | Bc7RgbaUnormSrgb => bcdec_rs::bc7(block, out, row_bytes),
        Bc4RUnorm | Bc4RSnorm => {
            let mut v = [0f32; BLOCK_TEXELS];
            bcdec_rs::bc4_float(block, &mut v, SIDE, signed);
            halves(&v, out);
        }
        Bc5RgUnorm | Bc5RgSnorm => {
            let mut v = [[0f32; 2]; BLOCK_TEXELS];
            bcdec_rs::bc5_float(block, v.as_flattened_mut(), SIDE * 2, signed);
            halves(v.as_flattened(), out);
        }
        Bc6hRgbUfloat | Bc6hRgbFloat => {
            let mut rgb = [[0u16; RGB]; BLOCK_TEXELS];
            bcdec_rs::bc6h_half(block, rgb.as_flattened_mut(), SIDE * RGB, signed);
            let one = half::f16::ONE.to_bits();
            let halves = out.as_chunks_mut::<{ size_of::<half::f16>() }>().0;
            let texels = halves.as_chunks_mut::<{ RGB + 1 }>().0;
            for (t, o) in rgb.iter().zip(texels) {
                *o = [t[0], t[1], t[2], one].map(u16::to_le_bytes);
            }
        }
        _ => unreachable!("only BC formats are decoded"),
    }
}

/// Decodes packed blocks (`cols` by `rows` per layer) into `width` by `height` texels per layer.
pub(crate) fn decode(
    format: Format,
    packed: &[u8],
    cols: u32,
    rows: u32,
    width: u32,
    height: u32,
) -> Vec<u8> {
    let bytes = FORMAT_FACTS[format as usize].block.2 as usize;
    let texel = decoded(format).map_or(0, |d| FORMAT_FACTS[d as usize].block.2) as usize;
    let (cols, rows, width, height) = (
        cols as usize,
        rows as usize,
        width as usize,
        height as usize,
    );
    let layers = packed.len() / (cols * rows * bytes).max(1);
    let mut out = vec![0u8; width * height * layers * texel];
    let mut tmp = [0u8; BLOCK_TEXELS * WIDEST_DECODED];
    for l in 0..layers {
        for by in 0..rows {
            for bx in 0..cols {
                let at = ((l * rows + by) * cols + bx) * bytes;
                decode_block(format, &packed[at..at + bytes], &mut tmp);
                for y in 0..SIDE.min(height.saturating_sub(by * SIDE)) {
                    let n = SIDE.min(width.saturating_sub(bx * SIDE)) * texel;
                    let to = ((l * height + by * SIDE + y) * width + bx * SIDE) * texel;
                    let from = y * SIDE * texel;
                    out[to..to + n].copy_from_slice(&tmp[from..from + n]);
                }
            }
        }
    }
    out
}

/// A write into a decoded texture: its blocks kept, the area decoded and written as texels.
pub(crate) fn write_blocks(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    data: &[u8],
    row_pitch: u32,
    rows_per_layer: u32,
    mode: WriteMode,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    let Some(blocks) = &t.blocks else {
        return gpu.fail("a block write into a texture holding no blocks");
    };
    let area = match Area::of(&t.desc, region, extent) {
        Ok(a) => a,
        Err(why) => return gpu.fail(why),
    };
    let packed = {
        let mut blocks = blocks.borrow_mut();
        if let Err(why) = put(&t.desc, &mut blocks, &area, data, row_pitch, rows_per_layer) {
            return gpu.fail(why);
        }
        take(&t.desc, &blocks, &area)
    };
    gpu.record_slow_path(SlowPath::BlockDecoded);
    // The texels the area covers inside the level, which may end inside a block.
    let size = |n: u32| (n >> region.mip).max(1);
    let (block_width, block_height, _) = FORMAT_FACTS[t.desc.format as usize].block;
    let width = (area.cols * block_width).min(size(t.desc.width) - region.origin.x);
    let height = (area.rows * block_height).min(size(t.desc.height) - region.origin.y);
    let texels = decode(t.desc.format, &packed, area.cols, area.rows, width, height);
    let texel = FORMAT_FACTS[t.held as usize].block.2;
    let extent = Extent {
        width,
        height,
        depth_or_layers: extent.depth_or_layers,
    };
    let mut src = WriteSource::Owned(&texels);
    write_texels(gpu, region, extent, &mut src, width * texel, height, mode);
}

/// The blocks of a region of a decoded texture, rows packed.
fn blocks_of(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) -> Option<Vec<u8>> {
    let Some(t) = texture_of(gpu, region.texture) else {
        gpu.fail(GpuError::GONE);
        return None;
    };
    let blocks = t.blocks.as_ref()?;
    match Area::of(&t.desc, region, extent) {
        Ok(area) => Some(take(&t.desc, &blocks.borrow(), &area)),
        Err(why) => {
            gpu.fail(why);
            None
        }
    }
}

/// A read back of a decoded texture, answered from its blocks as they are now.
pub(crate) fn read_blocks(
    gpu: &mut WebGpu,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) -> Option<Readback> {
    let bytes = blocks_of(gpu, region, extent)?;
    Some(host_readback(gpu, bytes))
}

/// Reads a region back and waits for it: the bytes of a texture the host keeps no copy of.
pub(crate) fn read_now(
    gpu: &mut WebGpu,
    src: &ReadSource<'_, WebGpu>,
    len: usize,
) -> Option<Vec<u8>> {
    gpu.record_slow_path(SlowPath::HostCopyReadBack);
    let rb = match read_back_impl(gpu, src) {
        Ok(rb) => rb,
        Err(_) => {
            gpu.fail("a copy source could not be read back");
            return None;
        }
    };
    wcontainers_gpu::Gpu::wait_read(gpu, &rb);
    let mut out = vec![0; len];
    finish_read_impl(gpu, rb, &mut out);
    Some(out)
}

/// A copy from or into a decoded texture, in blocks: from its kept blocks, or from an
/// uncompressed source of the same block size read back first; into its blocks, decoded, or
/// into an uncompressed texture as texels. `extent` is in the source's texels.
pub(crate) fn copy_blocks(
    gpu: &mut WebGpu,
    src: &TextureRegion<'_, WebGpu>,
    dst: &TextureRegion<'_, WebGpu>,
    extent: Extent,
) {
    let (Some(s), Some(d)) = (texture_of(gpu, src.texture), texture_of(gpu, dst.texture)) else {
        return gpu.fail(GpuError::GONE);
    };
    let (sbw, sbh, bytes) = FORMAT_FACTS[s.desc.format as usize].block;
    let (cols, rows) = (extent.width.div_ceil(sbw), extent.height.div_ceil(sbh));
    let packed = if s.blocks.is_some() {
        blocks_of(gpu, src, extent)
    } else {
        let len = (cols * rows * bytes * extent.depth_or_layers) as usize;
        let region = TextureRegion {
            texture: src.texture,
            mip: src.mip,
            layer: src.layer,
            origin: src.origin,
            stencil: false,
        };
        read_now(gpu, &ReadSource::Texture { region, extent }, len)
    };
    let Some(packed) = packed else { return };
    let (dbw, dbh, _) = FORMAT_FACTS[d.desc.format as usize].block;
    let into = Extent {
        width: cols * dbw,
        height: rows * dbh,
        depth_or_layers: extent.depth_or_layers,
    };
    let (pitch, mode) = (cols * bytes, WriteMode::Ordered);
    if d.blocks.is_some() {
        write_blocks(gpu, dst, into, &packed, pitch, rows, mode);
    } else {
        write_texture_impl(gpu, dst, into, &packed, pitch, rows, mode);
    }
}

/// A copy between a buffer and a decoded texture: into it from the buffer's bytes read back
/// first; out of it from its kept blocks, written into the buffer in command order.
pub(crate) fn copy_buffer_blocks(
    gpu: &mut WebGpu,
    buffer: &CopyBufferTexture<'_, WebGpu>,
    region: &TextureRegion<'_, WebGpu>,
    extent: Extent,
    to_texture: bool,
) {
    let Some(t) = texture_of(gpu, region.texture) else {
        return gpu.fail(GpuError::GONE);
    };
    let (bw, bh, bytes) = FORMAT_FACTS[t.desc.format as usize].block;
    let (row, rows) = (
        u64::from(extent.width.div_ceil(bw) * bytes),
        u64::from(extent.height.div_ceil(bh)),
    );
    let (pitch, per_layer) = (
        u64::from(buffer.row_pitch),
        u64::from(buffer.rows_per_layer),
    );
    let layers = u64::from(extent.depth_or_layers);
    if rows == 0 || layers == 0 {
        return;
    }
    if to_texture {
        let len = pitch * (per_layer * (layers - 1) + rows - 1) + row;
        let source = ReadSource::Buffer {
            buffer: buffer.buffer,
            offset: buffer.offset,
            size: len,
        };
        let Some(data) = read_now(gpu, &source, len as usize) else {
            return;
        };
        let (pitch, per_layer) = (buffer.row_pitch, buffer.rows_per_layer);
        write_blocks(
            gpu,
            region,
            extent,
            &data,
            pitch,
            per_layer,
            WriteMode::Ordered,
        );
        return;
    }
    let Some(packed) = blocks_of(gpu, region, extent) else {
        return;
    };
    for (i, chunk) in packed.chunks_exact(row as usize).enumerate() {
        let (l, r) = (i as u64 / rows, i as u64 % rows);
        let at = buffer.offset + (l * per_layer + r) * pitch;
        write_buffer_impl(gpu, buffer.buffer, at, chunk, WriteMode::Ordered);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The decoder's block and texel sizes agree with the interface's for every BC format.
    #[test]
    fn block_sizes_match_the_formats() {
        for format in (0..wcontainers_gpu::format::FORMAT_COUNT).map(crate::format_at) {
            if let Some(d) = decoded(format) {
                let (w, h, _) = FORMAT_FACTS[format as usize].block;
                assert_eq!((w as usize, h as usize), (SIDE, SIDE), "{format:?}");
                assert!(
                    FORMAT_FACTS[d as usize].block.2 as usize <= WIDEST_DECODED,
                    "{format:?}"
                );
            }
        }
    }
}
