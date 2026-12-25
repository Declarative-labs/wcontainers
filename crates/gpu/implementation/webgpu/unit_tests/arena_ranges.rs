//! Every call that turns a guest's numbers into a range of a buffer keeps to that buffer's bytes.
//!
//! One generator makes the ranges for every such call and every format and aspect it takes.
//!
//! Uniform-only buffers written often share one API buffer, each in a slice of its own (memory.rs
//! `Arena`), so a range past one's end would reach the next one's bytes, which WebGPU's own checks
//! cannot see. For each call (writes, read backs, copies between buffers either way, copies between
//! a buffer and a texture either way for each format and aspect at three layouts, clears, query
//! resolves, binding ranges) four ranges are made on the middle of three arena buffers lying in a
//! row:
//! - its last byte exactly at the buffer's end: carried out, and only its own bytes change;
//! - the same range on buffers one byte shorter: refused;
//! - the range moved one unit on (a byte, a pattern, a query result, a block): refused;
//! - the range moved so its end passes 2^64: refused.
//!
//! Texture writes take no offset: the guest's bytes up to the last its rows cover are taken, a byte
//! fewer is refused, and the texture keeps its texels.
//!
//! A refused call loses the device with `Error`, records nothing (the buffer's `used_in` stays 0),
//! or answers `GpuError::Invalid`; the three buffers keep every byte either way. Bytes a block
//! takes come from [`FOOTPRINTS`], read from the WebGPU specification apart from the back end's
//! tables.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::{draw, scene};

use vstd::prelude::Ghost;
use wcontainers_gpu::HeldBytes;
use wcontainers_gpu::{
    Gpu, caps::FormatUse, draw::ColorAttachment, draw::LoadOp, draw::PassDesc, draw::StoreOp,
    error::DeviceStatus, error::GpuError, error::LossReason, format::FORMAT_COUNT, format::Format,
    resource::BindingEntry, resource::BindingResource, resource::BufferDesc, resource::BufferRange,
    resource::BufferUsage, resource::CopyBufferTexture, resource::Extent, resource::MapIntent,
    resource::Origin, resource::QueryKind, resource::ReadSource, resource::TextureDesc,
    resource::TextureDimension, resource::TextureRegion, resource::TextureUsage,
    resource::WriteMode, shader::StageSet,
};
use wcontainers_gpu_webgpu::WebGpu;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

type Buf = <WebGpu as Gpu>::Buffer;
type Tex = <WebGpu as Gpu>::Texture;

/// One format's blocks as a copy between a buffer and a texture moves them, for one aspect.
#[derive(Clone, Copy, Debug)]
struct Footprint {
    format: Format,
    /// The stencil aspect of a format holding depth and stencil.
    stencil: bool,
    /// Texels a block covers, wide and high.
    block: (u32, u32),
    /// What a block takes in the buffer, in bytes.
    bytes: u32,
}

const fn texel(format: Format, bytes: u32) -> Footprint {
    Footprint {
        format,
        stencil: false,
        block: (1, 1),
        bytes,
    }
}

const fn blocks(format: Format, width: u32, height: u32, bytes: u32) -> Footprint {
    Footprint {
        format,
        stencil: false,
        block: (width, height),
        bytes,
    }
}

const fn stencil_of(format: Format) -> Footprint {
    Footprint {
        format,
        stencil: true,
        block: (1, 1),
        bytes: 1,
    }
}

/// Every format and aspect with what a block of it takes in a buffer.
///
/// The bytes are the "texel block copy footprint" column of the WebGPU specification's texture
/// format tables (section 26.1), the stencil aspect of the two formats holding depth and stencil
/// included. Formats WebGPU lacks take their DXGI format's size (B8G8R8X8, B5G6R5, B5G5R5A1,
/// B4G4R4A4, A8: one texel; R8G8_B8G8 and G8R8_G8B8: four bytes for two texels; R32G32B32: twelve).
/// Depth WebGPU does not copy (24-bit) takes the four bytes `TextureRegion::stencil` gives it, as
/// does the depth aspect of `depth24plus-stencil8`.
const FOOTPRINTS: [Footprint; FORMAT_COUNT + 2] = [
    texel(Format::R8Unorm, 1),
    texel(Format::R8Snorm, 1),
    texel(Format::R8Uint, 1),
    texel(Format::R8Sint, 1),
    texel(Format::R16Unorm, 2),
    texel(Format::R16Snorm, 2),
    texel(Format::R16Uint, 2),
    texel(Format::R16Sint, 2),
    texel(Format::R16Float, 2),
    texel(Format::Rg8Unorm, 2),
    texel(Format::Rg8Snorm, 2),
    texel(Format::Rg8Uint, 2),
    texel(Format::Rg8Sint, 2),
    texel(Format::R32Uint, 4),
    texel(Format::R32Sint, 4),
    texel(Format::R32Float, 4),
    texel(Format::Rg16Unorm, 4),
    texel(Format::Rg16Snorm, 4),
    texel(Format::Rg16Uint, 4),
    texel(Format::Rg16Sint, 4),
    texel(Format::Rg16Float, 4),
    texel(Format::Rgba8Unorm, 4),
    texel(Format::Rgba8UnormSrgb, 4),
    texel(Format::Rgba8Snorm, 4),
    texel(Format::Rgba8Uint, 4),
    texel(Format::Rgba8Sint, 4),
    texel(Format::Bgra8Unorm, 4),
    texel(Format::Bgra8UnormSrgb, 4),
    texel(Format::Bgrx8Unorm, 4),
    texel(Format::Bgrx8UnormSrgb, 4),
    texel(Format::Rgb10a2Unorm, 4),
    texel(Format::Rgb10a2Uint, 4),
    texel(Format::Rg11b10Float, 4),
    texel(Format::Rgb9e5Float, 4),
    texel(Format::B5g6r5Unorm, 2),
    texel(Format::Bgr5a1Unorm, 2),
    texel(Format::Bgra4Unorm, 2),
    blocks(Format::Rgbg8Unorm, 2, 1, 4),
    blocks(Format::Grgb8Unorm, 2, 1, 4),
    texel(Format::Rg32Uint, 8),
    texel(Format::Rg32Sint, 8),
    texel(Format::Rg32Float, 8),
    texel(Format::Rgba16Unorm, 8),
    texel(Format::Rgba16Snorm, 8),
    texel(Format::Rgba16Uint, 8),
    texel(Format::Rgba16Sint, 8),
    texel(Format::Rgba16Float, 8),
    texel(Format::Rgb32Uint, 12),
    texel(Format::Rgb32Sint, 12),
    texel(Format::Rgb32Float, 12),
    texel(Format::Rgba32Uint, 16),
    texel(Format::Rgba32Sint, 16),
    texel(Format::Rgba32Float, 16),
    texel(Format::A8Unorm, 1),
    texel(Format::Stencil8, 1),
    texel(Format::Depth16Unorm, 2),
    texel(Format::Depth24Plus, 4),
    texel(Format::Depth24PlusStencil8, 4),
    stencil_of(Format::Depth24PlusStencil8),
    texel(Format::Depth32Float, 4),
    texel(Format::Depth32FloatStencil8, 4),
    stencil_of(Format::Depth32FloatStencil8),
    blocks(Format::Bc1RgbaUnorm, 4, 4, 8),
    blocks(Format::Bc1RgbaUnormSrgb, 4, 4, 8),
    blocks(Format::Bc2RgbaUnorm, 4, 4, 16),
    blocks(Format::Bc2RgbaUnormSrgb, 4, 4, 16),
    blocks(Format::Bc3RgbaUnorm, 4, 4, 16),
    blocks(Format::Bc3RgbaUnormSrgb, 4, 4, 16),
    blocks(Format::Bc4RUnorm, 4, 4, 8),
    blocks(Format::Bc4RSnorm, 4, 4, 8),
    blocks(Format::Bc5RgUnorm, 4, 4, 16),
    blocks(Format::Bc5RgSnorm, 4, 4, 16),
    blocks(Format::Bc6hRgbUfloat, 4, 4, 16),
    blocks(Format::Bc6hRgbFloat, 4, 4, 16),
    blocks(Format::Bc7RgbaUnorm, 4, 4, 16),
    blocks(Format::Bc7RgbaUnormSrgb, 4, 4, 16),
    blocks(Format::Etc2Rgb8Unorm, 4, 4, 8),
    blocks(Format::Etc2Rgb8UnormSrgb, 4, 4, 8),
    blocks(Format::Etc2Rgba8Unorm, 4, 4, 16),
    blocks(Format::Etc2Rgba8UnormSrgb, 4, 4, 16),
    blocks(Format::Astc4x4Unorm, 4, 4, 16),
    blocks(Format::Astc4x4UnormSrgb, 4, 4, 16),
];

/// Where the rows of a copy between a buffer and a texture lie, in blocks of its format.
#[derive(Clone, Copy, Debug)]
enum Layout {
    /// Two rows of two blocks, one layer, rows packed.
    Tight,
    /// Two rows of two blocks in each of two layers, with padding after each row and each layer.
    ///
    /// The padding is a block after each row and a row after each layer.
    Padded,
    /// Two rows of two blocks, one layer, rows apart by a multiple of 256 bytes (WebGPU's pitch).
    Wide,
}

const LAYOUTS: [Layout; 3] = [Layout::Tight, Layout::Padded, Layout::Wide];

/// The texture region (in texels), the row pitch and the rows a layer of `layout` takes.
fn layout(f: Footprint, layout: Layout) -> (Extent, u32, u32) {
    let (bw, bh) = f.block;
    let (layers, pitch, rows_per_layer) = match layout {
        Layout::Tight => (1, 2 * f.bytes, 2),
        Layout::Padded => (2, 3 * f.bytes, 3),
        Layout::Wide => (1, lcm(256, f.bytes), 2),
    };
    let extent = Extent {
        width: 2 * bw,
        height: 2 * bh,
        depth_or_layers: layers,
    };
    (extent, pitch, rows_per_layer)
}

fn lcm(a: u32, b: u32) -> u32 {
    let gcd = |mut a: u32, mut b: u32| {
        while b != 0 {
            (a, b) = (b, a % b);
        }
        a
    };
    a / gcd(a, b) * b
}

/// One call that turns a guest's offset into a range of a buffer.
#[derive(Clone, Copy, Debug)]
enum Path {
    Write(u64),
    WriteFrom(u64),
    ReadBack(u64),
    /// From a buffer of its own into the arena buffer.
    CopyInto(u64),
    /// From the arena buffer into a buffer of its own.
    CopyOutOf(u64),
    /// A pattern of this many bytes, twice.
    Clear(u64),
    /// This many query results.
    Resolve(u32),
    UniformBinding,
    StorageBinding,
    /// From the arena buffer into a texture.
    ToTexture(Footprint, Layout),
    /// From a texture into the arena buffer.
    FromTexture(Footprint, Layout),
    /// Guest bytes into a texture, from the caller's own bytes or (true) another party's.
    ///
    /// No arena buffer is reached, but the same rows are counted from the guest's bytes.
    WriteTexture(Footprint, Layout, bool),
}

/// The byte the writes and clears put; no arena buffer holds it before.
const NEW: u8 = 0xf5;

/// The bytes query results take.
const RESULT: u64 = 8;

impl Path {
    /// Bytes its range covers from its offset.
    fn span(self) -> u64 {
        match self {
            Path::Write(n)
            | Path::WriteFrom(n)
            | Path::ReadBack(n)
            | Path::CopyInto(n)
            | Path::CopyOutOf(n) => n,
            Path::Clear(p) => 2 * p,
            Path::Resolve(n) => u64::from(n) * RESULT,
            Path::UniformBinding | Path::StorageBinding => 256,
            Path::ToTexture(f, l) | Path::FromTexture(f, l) | Path::WriteTexture(f, l, _) => {
                let (e, pitch, rows_per_layer) = layout(f, l);
                let rows = e.height / f.block.1;
                let row = u64::from(e.width / f.block.0) * u64::from(f.bytes);
                u64::from(pitch) * u64::from(rows_per_layer * (e.depth_or_layers - 1) + rows - 1)
                    + row
            }
        }
    }

    /// What an offset is a multiple of, and how far "one unit on" moves it.
    fn unit(self) -> u64 {
        match self {
            Path::Write(_)
            | Path::WriteFrom(_)
            | Path::ReadBack(_)
            | Path::CopyInto(_)
            | Path::CopyOutOf(_) => 1,
            Path::Clear(p) => p,
            Path::Resolve(_) => RESULT,
            Path::UniformBinding | Path::StorageBinding => 256,
            Path::ToTexture(f, _) | Path::FromTexture(f, _) | Path::WriteTexture(f, _, _) => {
                u64::from(f.bytes)
            }
        }
    }

    /// The size of each arena buffer for the range ending at its end.
    ///
    /// It is the largest that keeps it in a slice of the size the span rounds up to (so one unit on
    /// reaches the next buffer), with the offset a multiple of the unit.
    fn size(self) -> u64 {
        let (span, unit) = (self.span(), self.unit());
        let room = span.next_multiple_of(256);
        span + (room - span) / unit * unit
    }
}

/// The ranges made of each path.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Case {
    /// Its last byte at the buffer's end.
    AtEnd,
    /// The same, on buffers a byte shorter.
    ByteShort,
    /// One unit on from the end.
    UnitPast,
    /// Its end past 2^64.
    Wraps,
    /// Rows and layers whose pitches multiply past 2^64 (copies with textures only).
    PitchesWrap,
}

fn device() -> WebGpu {
    let backends = match std::env::var("WEBGPU_API").as_deref() {
        Ok("dx12") => wgpu::Backends::DX12,
        Ok("vulkan") => wgpu::Backends::VULKAN,
        Ok("metal") => wgpu::Backends::METAL,
        _ => wgpu::Backends::PRIMARY,
    };
    pollster::block_on(draw::device(backends))
        .expect("a GPU adapter")
        .0
}

/// What buffer `k` of `size` bytes holds before the call under test.
///
/// Each byte has `k` in the high four bits and its place in the low four, so no two buffers below
/// 15 share a byte and none holds [`NEW`].
fn held(k: u8, size: u64) -> Vec<u8> {
    (0..size).map(|i| (k << 4) | (i as u8 & 15)).collect()
}

/// Three uniform buffers written often of `size` bytes, holding `held(k)`, in a row.
///
/// They lie in one API buffer, each starting where the slice of the one before ends.
fn arena(b: &mut WebGpu, size: u64) -> [Buf; 3] {
    let slice = size.next_multiple_of(u64::from(b.caps().limits.min_uniform_offset_alignment));
    // A row that straddles a full arena and the larger one replacing it is made again.
    for _ in 0..2 {
        let bufs = [0, 1, 2].map(|k| {
            let buffer = b
                .create_buffer(&BufferDesc {
                    size,
                    usage: BufferUsage::UNIFORM,
                    intent: MapIntent::Often,
                })
                .unwrap();
            b.write_buffer(&buffer, 0, &held(k, size), WriteMode::Ordered);
            buffer
        });
        let objs = bufs
            .each_ref()
            .map(|buffer| crate::buffer_of(b, buffer).unwrap());
        assert!(objs.iter().all(|o| o.in_arena));
        let storage = objs[0].storage.get();
        if objs.iter().all(|o| o.storage.get() == storage)
            && objs[1].base.get() == objs[0].base.get() + slice
            && objs[2].base.get() == objs[1].base.get() + slice
        {
            return bufs;
        }
    }
    panic!("no three arena buffers of {size} bytes in a row");
}

/// A buffer of its own of `size` bytes holding `held(7)`.
fn other(b: &mut WebGpu, size: u64) -> Buf {
    let buffer = b
        .create_buffer(&BufferDesc {
            size,
            usage: BufferUsage::COPY_SRC | BufferUsage::COPY_DST | BufferUsage::READ_BACK,
            intent: MapIntent::Often,
        })
        .unwrap();
    b.write_buffer(&buffer, 0, &held(7, size), WriteMode::Ordered);
    buffer
}

/// Submits and waits for the GPU to finish everything.
fn settle(b: &mut WebGpu) {
    b.submit();
    b.device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("the GPU finishes");
}

fn used_in(b: &WebGpu, buffer: &Buf) -> u64 {
    crate::buffer_of(b, buffer).unwrap().used_in.get()
}

fn read(b: &mut WebGpu, buffer: &Buf, offset: u64, size: u64) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Buffer {
            buffer,
            offset,
            size,
        })
        .unwrap();
    settle(b);
    let mut got = vec![0; size as usize];
    b.finish_read(rb, &mut got);
    got
}

fn contents(b: &mut WebGpu, bufs: &[Buf; 3], size: u64) -> [Vec<u8>; 3] {
    bufs.each_ref().map(|buffer| read(b, buffer, 0, size))
}

fn region(texture: &Tex, stencil: bool) -> TextureRegion<'_, WebGpu> {
    TextureRegion {
        texture,
        mip: 0,
        layer: 0,
        origin: Origin::default(),
        stencil,
    }
}

/// A texture of `f`'s format covering `extent` whole, which copies may read and write.
fn texture(b: &mut WebGpu, f: Footprint, extent: Extent) -> Tex {
    let uses = b.caps().formats.uses[f.format as usize];
    let mut usage = TextureUsage::COPY_SRC | TextureUsage::COPY_DST;
    if uses.contains(FormatUse::SAMPLE) {
        usage |= TextureUsage::SAMPLE;
    }
    if uses.intersects(FormatUse::RENDER | FormatUse::DEPTH_STENCIL) {
        usage |= TextureUsage::RENDER;
    }
    b.create_texture(&TextureDesc {
        dimension: TextureDimension::D2,
        format: f.format,
        width: extent.width,
        height: extent.height,
        depth_or_layers: extent.depth_or_layers,
        mip_levels: 1,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    })
    .unwrap_or_else(|e| panic!("{f:?}: {e:?}"))
}

/// The texture's region read back, rows of blocks packed.
fn read_texture(b: &mut WebGpu, t: &Tex, f: Footprint, extent: Extent) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Texture {
            region: region(t, f.stencil),
            extent,
        })
        .unwrap();
    settle(b);
    let blocks = (extent.width / f.block.0) * (extent.height / f.block.1);
    let mut got = vec![0; (blocks * f.bytes * extent.depth_or_layers) as usize];
    b.finish_read(rb, &mut got);
    got
}

/// What a path carried out must leave, beside the middle buffer's own bytes.
enum Landed {
    /// Only the middle buffer changes, as given.
    Middle(Vec<u8>),
    /// The middle buffer keeps its bytes, and these come back from a read back.
    Read(Vec<u8>, Vec<u8>),
    /// The middle buffer keeps its bytes, and the buffer of its own holds these.
    Other(Buf, Vec<u8>),
    /// The middle buffer keeps its bytes; the texture held these before.
    ///
    /// A refused copy leaves them in the texture.
    Texture(Tex, Footprint, Extent, Vec<u8>),
}

/// Makes `path`'s call on `bufs[1]` at `offset` for `case`.
///
/// Answers Err when the call answered a refusal itself, else what it must have left if carried out.
fn call(
    b: &mut WebGpu,
    bufs: &[Buf; 3],
    path: Path,
    offset: u64,
    size: u64,
    case: Case,
) -> Result<Landed, GpuError> {
    let pitches_wrap = case == Case::PitchesWrap;
    let middle = &bufs[1];
    let before = held(1, size);
    let span = path.span();
    // What the middle buffer holds after a call carried out, and what its range covers: only a
    // range inside the buffer has them.
    let inside = offset.checked_add(span).is_some_and(|end| end <= size);
    let with = |at: u64, bytes: &[u8]| {
        let mut want = before.clone();
        if inside {
            want[at as usize..at as usize + bytes.len()].copy_from_slice(bytes);
        }
        want
    };
    let covered = || match inside {
        true => before[offset as usize..(offset + span) as usize].to_vec(),
        false => Vec::new(),
    };
    match path {
        Path::Write(n) => {
            b.write_buffer(middle, offset, &vec![NEW; n as usize], WriteMode::Ordered);
            Ok(Landed::Middle(with(offset, &vec![NEW; n as usize])))
        }
        Path::WriteFrom(n) => {
            let mut bytes = vec![NEW; n as usize];
            let mut memory_writer = MemoryWriter::new();
            let guest = ExclusiveSlice::new(
                bytes.as_mut_slice(),
                Ghost::assume_new(),
                &mut memory_writer,
            );
            b.write_buffer_from(
                middle,
                offset,
                HeldBytes {
                    bytes: &guest,
                    memory_writer: &mut memory_writer,
                },
                WriteMode::Ordered,
            );
            Ok(Landed::Middle(with(offset, &vec![NEW; n as usize])))
        }
        Path::ReadBack(n) => {
            let rb = b.read_back(&ReadSource::Buffer {
                buffer: middle,
                offset,
                size: n,
            })?;
            settle(b);
            let mut got = vec![0; n as usize];
            b.finish_read(rb, &mut got);
            Ok(Landed::Read(got, covered()))
        }
        Path::CopyInto(n) => {
            let src = other(b, 16);
            b.copy_buffer(&src, 0, middle, offset, n);
            Ok(Landed::Middle(with(offset, &held(7, n))))
        }
        Path::CopyOutOf(n) => {
            let dst = other(b, 16);
            b.copy_buffer(middle, offset, &dst, 0, n);
            let mut want = held(7, 16);
            if inside {
                want[..n as usize].copy_from_slice(&covered());
            }
            Ok(Landed::Other(dst, want))
        }
        Path::Clear(p) => {
            let pattern: Vec<u8> = (0..p as u8).map(|i| NEW - i).collect();
            b.clear_buffer(middle, offset, 2 * p, &pattern);
            Ok(Landed::Middle(with(offset, &pattern.repeat(2))))
        }
        Path::Resolve(n) => {
            let set = zero_queries(b);
            b.resolve_queries(&set, 0, n, middle, offset)?;
            Ok(Landed::Middle(with(
                offset,
                &vec![0; (u64::from(n) * RESULT) as usize],
            )))
        }
        Path::UniformBinding | Path::StorageBinding => {
            let range = BufferRange {
                buffer: middle,
                offset,
                size: span,
            };
            let resource = match path {
                Path::StorageBinding => BindingResource::StorageBuffer {
                    range,
                    writable: true,
                },
                _ => BindingResource::UniformBuffer(range),
            };
            b.create_binding_set(&[BindingEntry {
                binding: 0,
                stages: StageSet::FRAGMENT,
                resource,
            }])?;
            Ok(Landed::Middle(before))
        }
        Path::ToTexture(f, l) | Path::FromTexture(f, l) | Path::WriteTexture(f, l, _) => {
            let (mut extent, mut pitch, mut rows_per_layer) = layout(f, l);
            if pitches_wrap {
                // One row of blocks, 2^31 bytes a row (to the block), 2^31 rows a layer, five layers:
                // for blocks of a power of two bytes the last row starts exactly 2^64 bytes on.
                (pitch, rows_per_layer) = ((1 << 31) / f.bytes * f.bytes, 1 << 31);
                extent.height = f.block.1;
                extent.depth_or_layers = 5;
            }
            let t = texture(b, f, extent);
            let side = CopyBufferTexture {
                buffer: middle,
                offset,
                row_pitch: pitch,
                rows_per_layer,
            };
            let texels = read_texture(b, &t, f, extent);
            if let Path::WriteTexture(_, _, from) = path {
                // Exactly the bytes the rows cover, or a byte fewer.
                let len = span - u64::from(case == Case::ByteShort);
                let mut bytes = held(3, len);
                let at = region(&t, f.stencil);
                if from {
                    let mut memory_writer = MemoryWriter::new();
                    let guest = ExclusiveSlice::new(
                        bytes.as_mut_slice(),
                        Ghost::assume_new(),
                        &mut memory_writer,
                    );
                    b.write_texture_from(
                        &at,
                        extent,
                        HeldBytes {
                            bytes: &guest,
                            memory_writer: &mut memory_writer,
                        },
                        pitch,
                        rows_per_layer,
                        WriteMode::Ordered,
                    );
                } else {
                    b.write_texture(
                        &at,
                        extent,
                        &bytes,
                        pitch,
                        rows_per_layer,
                        WriteMode::Ordered,
                    );
                }
                return Ok(Landed::Texture(t, f, extent, texels));
            }
            if let Path::ToTexture(..) = path {
                b.copy_buffer_to_texture(&side, &region(&t, f.stencil), extent);
                return Ok(Landed::Texture(t, f, extent, texels));
            }
            b.copy_texture_to_buffer(&region(&t, f.stencil), &side, extent);
            // Each row of blocks lands at its pitch and layer; the bytes between keep theirs.
            let mut want = before;
            let row = (extent.width / f.block.0 * f.bytes) as usize;
            let rows = (extent.height / f.block.1) as usize;
            if inside && !pitches_wrap {
                for (k, bytes) in texels.chunks(row).enumerate() {
                    let (layer, r) = (k / rows, k % rows);
                    let at =
                        offset as usize + (layer * rows_per_layer as usize + r) * pitch as usize;
                    want[at..at + row].copy_from_slice(bytes);
                }
            }
            Ok(Landed::Middle(want))
        }
    }
}

/// An occlusion set of two queries, each counting zero samples.
///
/// Each is begun and ended in a pass that draws nothing.
fn zero_queries(b: &mut WebGpu) -> <WebGpu as Gpu>::QuerySet {
    let set = b.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    let t = draw::targets(b, None).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &t.color_view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear(scene::CLEAR.map(f32::to_bits)),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    for i in 0..2 {
        b.begin_query(i);
        b.end_query();
    }
    b.end_pass();
    set
}

/// The cases made of `path`.
///
/// Every one, but pitches past 2^64 only for copies with textures, and for texture writes, which
/// take no offset, only the bytes to the last one and a byte fewer.
fn cases(path: Path) -> Vec<Case> {
    match path {
        Path::WriteTexture(..) => vec![Case::AtEnd, Case::ByteShort, Case::PitchesWrap],
        Path::ToTexture(..) | Path::FromTexture(..) => vec![
            Case::AtEnd,
            Case::ByteShort,
            Case::UnitPast,
            Case::Wraps,
            Case::PitchesWrap,
        ],
        _ => vec![Case::AtEnd, Case::ByteShort, Case::UnitPast, Case::Wraps],
    }
}

/// Makes every case of `path` on `b` and states its outcome.
fn check(b: &mut WebGpu, path: Path) {
    let (span, unit, size) = (path.span(), path.unit(), path.size());
    for case in cases(path) {
        let what = format!("{path:?}, {case:?}");
        let (size, offset) = match (case, path) {
            (_, Path::WriteTexture(..)) => (size, 0),
            (Case::AtEnd, _) => (size, size - span),
            (Case::ByteShort, _) => (size - 1, size - span),
            (Case::UnitPast, _) => (size, size - span + unit),
            (Case::Wraps, _) => (size, ((u64::MAX - span) / unit + 1) * unit),
            (Case::PitchesWrap, _) => (size, 0),
        };
        let bufs = arena(b, size);
        let got = call(b, &bufs, path, offset, size, case);
        let keeps = [held(0, size), held(1, size), held(2, size)];
        if case == Case::AtEnd {
            let landed = got.unwrap_or_else(|e| panic!("{what}: refused: {e:?}"));
            settle(b);
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}: lost the device");
            let want = match landed {
                Landed::Middle(want) => want,
                Landed::Read(got, want) => {
                    assert_eq!(got, want, "{what}: the bytes read back");
                    keeps[1].clone()
                }
                Landed::Other(dst, want) => {
                    assert_eq!(read(b, &dst, 0, 16), want, "{what}: the destination");
                    keeps[1].clone()
                }
                Landed::Texture(..) => keeps[1].clone(),
            };
            let [first, _, last] = keeps;
            assert_eq!(
                contents(b, &bufs, size),
                [first, want, last],
                "{what}: the buffers"
            );
            continue;
        }
        match got {
            Err(GpuError::Invalid(_)) => {}
            Err(e) => panic!("{what}: refused as {e:?}"),
            Ok(landed) => {
                assert_eq!(
                    b.status(),
                    DeviceStatus::Lost(LossReason::Error),
                    "{what}: carried out"
                );
                assert_eq!(used_in(b, &bufs[1]), 0, "{what}: recorded work");
                if let Landed::Texture(t, f, extent, texels) = landed {
                    assert_eq!(
                        read_texture(b, &t, f, extent),
                        texels,
                        "{what}: the texture"
                    );
                }
            }
        }
        assert_eq!(contents(b, &bufs, size), keeps, "{what}: changed a buffer");
        // The next case starts on a device that is not lost: the refusal recorded nothing.
        *b.lost.lock().unwrap() = None;
    }
}

#[test]
fn the_footprints_name_every_format_once() {
    let mut seen = [0u8; FORMAT_COUNT];
    for f in FOOTPRINTS {
        seen[f.format as usize] += 1;
    }
    for f in FOOTPRINTS {
        let combined = matches!(
            f.format,
            Format::Depth24PlusStencil8 | Format::Depth32FloatStencil8
        );
        assert_eq!(seen[f.format as usize], 1 + u8::from(combined), "{f:?}");
    }
}

#[test]
fn writes_keep_to_their_buffer() {
    let mut b = device();
    for n in [1, 3, 4, 16] {
        check(&mut b, Path::Write(n));
        check(&mut b, Path::WriteFrom(n));
    }
}

#[test]
fn read_backs_keep_to_their_buffer() {
    let mut b = device();
    for n in [1, 3, 4, 16] {
        check(&mut b, Path::ReadBack(n));
    }
}

#[test]
fn copies_between_buffers_keep_to_them() {
    let mut b = device();
    for n in [1, 3, 4, 16] {
        check(&mut b, Path::CopyInto(n));
        check(&mut b, Path::CopyOutOf(n));
    }
}

#[test]
fn clears_keep_to_their_buffer() {
    let mut b = device();
    for p in [1, 2, 4, 8, 16] {
        check(&mut b, Path::Clear(p));
    }
}

#[test]
fn query_resolves_keep_to_their_buffer() {
    let mut b = device();
    for n in [1, 2] {
        check(&mut b, Path::Resolve(n));
    }
}

#[test]
fn bindings_keep_to_their_buffer() {
    let mut b = device();
    check(&mut b, Path::UniformBinding);
    check(&mut b, Path::StorageBinding);
}

/// Rows count the blocks [`FOOTPRINTS`] gives every format and aspect.
///
/// `row_bytes` is what every bound above reads: two blocks and a texel more across and down take
/// three blocks of its bytes each way. The two formats holding depth and stencil count, whole,
/// their DXGI formats' sizes: four bytes for `D24_UNORM_S8_UINT` and eight for
/// `D32_FLOAT_S8X24_UINT`. Needs no device, so the formats a device lacks are stated too.
#[test]
fn rows_count_the_footprints_blocks() {
    for f in FOOTPRINTS {
        let format = match (f.stencil, f.format) {
            (true, _) => Format::Stencil8,
            (false, Format::Depth24PlusStencil8) => Format::Depth24Plus,
            (false, Format::Depth32FloatStencil8) => Format::Depth32Float,
            (false, format) => format,
        };
        let (bw, bh) = f.block;
        assert_eq!(
            crate::row_bytes(format, 2 * bw + 1, 2 * bh + 1),
            (3 * u64::from(f.bytes), 3),
            "{f:?}"
        );
    }
    assert_eq!(crate::row_bytes(Format::Depth24PlusStencil8, 3, 3), (12, 3));
    assert_eq!(
        crate::row_bytes(Format::Depth32FloatStencil8, 3, 3),
        (24, 3)
    );
}

/// The WebGPU feature a format needs to be held at all.
///
/// ETC2 and ASTC are optional; every other format here is held on every device, the
/// block-compressed ones decoded where they are not native.
fn feature_for(format: Format) -> wgpu::Features {
    match format {
        Format::Etc2Rgb8Unorm
        | Format::Etc2Rgb8UnormSrgb
        | Format::Etc2Rgba8Unorm
        | Format::Etc2Rgba8UnormSrgb => wgpu::Features::TEXTURE_COMPRESSION_ETC2,
        Format::Astc4x4Unorm | Format::Astc4x4UnormSrgb => wgpu::Features::TEXTURE_COMPRESSION_ASTC,
        _ => wgpu::Features::empty(),
    }
}

/// Checks `path` for every format and aspect the device can read back, at every layout.
///
/// Those are the ones whose feature the device has, so a format lost from the device's list
/// fails here.
fn every_format(what: &str, path: impl Fn(Footprint, Layout) -> Path) {
    let mut b = device();
    let features = b.device.features();
    let mut made = 0;
    for f in FOOTPRINTS {
        let uses = b.caps().formats.uses[f.format as usize];
        let held = features.contains(feature_for(f.format));
        assert_eq!(uses.contains(FormatUse::COPY_OUT), held, "{what}: {f:?}");
        if !held {
            eprintln!("{what}: {f:?}: not held");
            continue;
        }
        for l in LAYOUTS {
            check(&mut b, path(f, l));
        }
        made += 1;
    }
    eprintln!("{what}: {made} of {} formats and aspects", FOOTPRINTS.len());
}

#[test]
fn copies_from_a_buffer_into_textures_keep_to_it() {
    every_format("copies into textures", Path::ToTexture);
}

#[test]
fn copies_from_textures_into_a_buffer_keep_to_it() {
    every_format("copies out of textures", Path::FromTexture);
}

#[test]
fn texture_writes_take_only_the_bytes_their_rows_cover() {
    every_format("texture writes", |f, l| Path::WriteTexture(f, l, false));
    every_format("texture writes from guest bytes", |f, l| {
        Path::WriteTexture(f, l, true)
    });
}
