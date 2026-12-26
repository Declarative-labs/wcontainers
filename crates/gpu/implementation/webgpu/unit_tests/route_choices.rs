//! Which route each byte-moving call takes, stated from the rule each route's own documentation
//! gives, and the bytes it leaves.
//!
//! A zero clear WebGPU cannot clear (not on four-byte words) is copied from a block; a buffer the
//! lead encoder writes lives until that encoder is submitted; a wait on a read back already
//! submitted submits nothing; a write into a texture recorded work uses splits an open pass only
//! when it is ordered after that work; a copy converts only a format the back end holds converted;
//! a copy between two slices of one 3D level, part of a stencil level read back, and whole stencil
//! levels written from a buffer each keep their texels. The rules with no device (the resolve drawn
//! from samples, the shadow streams, a packed target's clear, the formats with stencil) are stated
//! last.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::draw;
use super::writes::{buffer, device, finish, read_buffer_back};

use wcontainers_gpu::{
    Gpu, Object,
    draw::{ColorAttachment, LoadOp, PassDesc, StoreOp},
    error::{DeviceStatus, LossReason},
    format::Format,
    resource::{
        BufferUsage, CopyBufferTexture, Extent, MapIntent, Origin, QueryKind, ReadSource,
        TextureDesc, TextureDimension, TextureRegion, TextureUsage, WriteMode,
    },
    slow::SlowPath,
    state::{StepMode, VertexFormat},
};
use wcontainers_gpu_webgpu::WebGpu;

type B = WebGpu;

fn texture(
    b: &mut B,
    dimension: TextureDimension,
    format: Format,
    [width, height, depth_or_layers]: [u32; 3],
    usage: TextureUsage,
) -> <B as Gpu>::Texture {
    b.create_texture(&TextureDesc {
        dimension,
        format,
        width,
        height,
        depth_or_layers,
        mip_levels: 1,
        samples: 1,
        usage,
        cube: false,
        reinterpret: false,
    })
    .unwrap()
}

fn at(texture: &<B as Gpu>::Texture, layer: u32, z: u32, stencil: bool) -> TextureRegion<'_, B> {
    TextureRegion {
        texture,
        mip: 0,
        layer,
        origin: Origin { x: 0, y: 0, z },
        stencil,
    }
}

fn extent(width: u32, height: u32, depth_or_layers: u32) -> Extent {
    Extent {
        width,
        height,
        depth_or_layers,
    }
}

/// The bytes of a texture region, read back.
fn read_region(b: &mut B, region: TextureRegion<'_, B>, extent: Extent, len: usize) -> Vec<u8> {
    let rb = b
        .read_back(&ReadSource::Texture { region, extent })
        .unwrap();
    b.submit();
    finish(b, rb, len)
}

fn slow(b: &mut B, path: SlowPath) -> u64 {
    b.slow_paths().counts[path as usize]
}

/// A zero clear of bytes not on four-byte words clears exactly its range.
///
/// WebGPU clears only whole words (`clear_buffer` needs offsets and sizes that are multiples of
/// 4); the interface's zero clear has any range of whole patterns. A 16-byte buffer of 0xff
/// cleared at bytes 1 to 4 (its offset off a word) and at bytes 8 and 9 (its size off a word)
/// holds zero there and 0xff everywhere else.
#[test]
fn zero_clears_off_words_clear_exactly_their_range() {
    let mut b = device();
    let buf = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&buf, 0, &[0xff; 16], WriteMode::Ordered);
    b.clear_buffer(&buf, 1, 4, &[0]);
    b.clear_buffer(&buf, 8, 2, &[0]);
    let rb = read_buffer_back(&mut b, &buf, 16);
    b.submit();
    let got = finish(&mut b, rb, 16);
    let mut want = [0xff; 16];
    want[1..5].fill(0);
    want[8..10].fill(0);
    assert_eq!(got, want);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A buffer the lead encoder writes is destroyed only after that encoder is submitted.
///
/// Three bytes at offset 1 are not whole words, so they are copied into the buffer by the lead
/// encoder (memory.rs `write_now`). The buffer destroyed before the submit is kept until the
/// submit: the submit and its work end with the device working.
#[test]
fn a_buffer_the_lead_encoder_writes_lives_until_the_submit() {
    let mut b = device();
    let buf = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&buf, 1, &[1, 2, 3], WriteMode::Ordered);
    b.destroy(Object::Buffer(buf));
    let fence = b.submit();
    b.wait_fence(&fence);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Waiting on a read back an earlier submit carried submits nothing more.
///
/// `wait_read` submits only when the read back is in the commands still being recorded. A read
/// back submitted, then a clear recorded after it, then a wait on the read back: the commands
/// being recorded stay unsubmitted (the serial is the same), and the read back holds the bytes.
#[test]
fn waiting_on_a_submitted_read_back_submits_nothing_more() {
    let mut b = device();
    let buf = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    let other = buffer(&mut b, 16, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&buf, 0, &[7; 16], WriteMode::Ordered);
    let rb = read_buffer_back(&mut b, &buf, 16);
    b.submit();
    b.clear_buffer(&other, 0, 16, &[0]);
    let serial = b.serial;
    b.wait_read(&rb);
    assert_eq!(b.serial, serial, "a submit");
    let mut got = vec![0; 16];
    b.finish_read(rb, &mut got);
    assert_eq!(got, [7; 16]);
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A query begun while one runs breaks the one-at-a-time rule at that call.
///
/// `begin_query`: inside a pass, one query at a time. The back end checks the rule itself: the
/// device is lost with `Error` when the second query begins (WebGPU would report its own check only
/// when the pass ends).
#[test]
fn a_query_begun_while_one_runs_loses_the_device_at_that_call() {
    let mut b = device();
    let usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (_, view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 2, 2, usage).unwrap();
    let set = b.create_query_set(QueryKind::OcclusionAny, 2).unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: Some(&set),
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    b.begin_query(0);
    assert_eq!(b.status(), DeviceStatus::Ok, "one query");
    b.begin_query(1);
    assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error), "two");
}

/// A texture write of an empty extent needs no bytes and writes nothing.
///
/// A write whose extent is 0 texels wide, high or deep covers no bytes, however many rows and what
/// pitch it names: given no bytes, each is taken, the texture keeps its texels, and the device works.
#[test]
fn texture_writes_of_empty_extents_need_no_bytes() {
    let mut b = device();
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC;
    let t = texture(
        &mut b,
        TextureDimension::D2,
        Format::Rgba8Unorm,
        [4, 4, 1],
        usage,
    );
    let texels: Vec<u8> = (0..64).collect();
    b.write_texture(
        &at(&t, 0, 0, false),
        extent(4, 4, 1),
        &texels,
        16,
        4,
        WriteMode::Ordered,
    );
    for empty in [extent(0, 4, 1), extent(4, 0, 1), extent(4, 4, 0)] {
        b.write_texture(&at(&t, 0, 0, false), empty, &[], 256, 4, WriteMode::Ordered);
        assert_eq!(b.status(), DeviceStatus::Ok, "{empty:?}");
    }
    let got = read_region(&mut b, at(&t, 0, 0, false), extent(4, 4, 1), 64);
    assert_eq!(got, texels);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Writes into a texture recorded work uses split an open pass only when ordered after it.
///
/// A colour texture and a `depth32float` one are each read back (so recorded work uses them), then
/// a pass into a third texture is opened and each is written in every mode. The pass is split
/// (`WriteSplitPass`) only for a write that must land after the recorded work: `Ordered`.
/// `NoOverwrite` promises the bytes are not in use, so it goes ahead of the recorded work; a
/// colour `Discard` gives the texture fresh storage (one texture rename) and so goes ahead too.
#[test]
fn writes_into_used_textures_split_an_open_pass_only_when_ordered() {
    let mut b = device();
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
    let colour = texture(
        &mut b,
        TextureDimension::D2,
        Format::Rgba8Unorm,
        [2, 2, 1],
        usage,
    );
    let depth = texture(
        &mut b,
        TextureDimension::D2,
        Format::Depth32Float,
        [2, 2, 1],
        usage,
    );
    let target_usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
    let (_, view) = draw::texture_2d(&mut b, Format::Rgba8Unorm, 2, 2, target_usage).unwrap();
    let whole = extent(2, 2, 1);
    let _colour_read = b
        .read_back(&ReadSource::Texture {
            region: at(&colour, 0, 0, false),
            extent: whole,
        })
        .unwrap();
    let _depth_read = b
        .read_back(&ReadSource::Texture {
            region: at(&depth, 0, 0, false),
            extent: whole,
        })
        .unwrap();
    let mut pass = PassDesc {
        colors: Default::default(),
        depth: None,
        empty: None,
        occlusion: None,
    };
    pass.colors[0] = Some(ColorAttachment {
        view: &view,
        depth_slice: 0,
        resolve: None,
        load: LoadOp::Clear([0; 4]),
        store: StoreOp::Store,
    });
    b.begin_pass(&pass);
    let half = 0.5f32.to_le_bytes().repeat(4);
    for (mode, splits, renames) in [
        (WriteMode::NoOverwrite, 0, 0),
        (WriteMode::Ordered, 1, 0),
        (WriteMode::Discard, 0, 1),
    ] {
        let (split, renamed) = (
            slow(&mut b, SlowPath::WriteSplitPass),
            b.counters().texture_renames,
        );
        b.write_texture(&at(&colour, 0, 0, false), whole, &[9; 16], 8, 2, mode);
        assert_eq!(
            (
                slow(&mut b, SlowPath::WriteSplitPass) - split,
                b.counters().texture_renames - renamed
            ),
            (splits, renames),
            "colour, {mode:?}: splits and renames"
        );
    }
    for (mode, splits) in [(WriteMode::NoOverwrite, 0), (WriteMode::Ordered, 1)] {
        let split = slow(&mut b, SlowPath::WriteSplitPass);
        b.write_texture(&at(&depth, 0, 0, false), whole, &half, 8, 2, mode);
        assert_eq!(
            slow(&mut b, SlowPath::WriteSplitPass) - split,
            splits,
            "depth, {mode:?}: splits"
        );
    }
    b.end_pass();
    b.submit();
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Copies between equal formats and between sRGB twins convert nothing.
///
/// Only a copy between two formats one of which the back end holds converted goes through the
/// conversion (`FormatConverted`). A `b5g6r5unorm` texture (held converted) copied into another,
/// and an `rgba8unorm` one copied into an `rgba8unorm-srgb` one (twins), are plain copies: no
/// conversion, and the destination holds the source's bytes.
#[test]
fn copies_between_equal_formats_and_twins_convert_nothing() {
    let mut b = device();
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
    for (from, to, bytes) in [
        (Format::B5g6r5Unorm, Format::B5g6r5Unorm, 2),
        (Format::Rgba8Unorm, Format::Rgba8UnormSrgb, 4),
    ] {
        let s = texture(&mut b, TextureDimension::D2, from, [2, 2, 1], usage);
        let d = texture(&mut b, TextureDimension::D2, to, [2, 2, 1], usage);
        let data: Vec<u8> = (0..4 * bytes as u8)
            .map(|i| i.wrapping_mul(37) | 1)
            .collect();
        b.write_texture(
            &at(&s, 0, 0, false),
            extent(2, 2, 1),
            &data,
            2 * bytes,
            2,
            WriteMode::Ordered,
        );
        let converted = slow(&mut b, SlowPath::FormatConverted);
        b.copy_texture(&at(&s, 0, 0, false), &at(&d, 0, 0, false), extent(2, 2, 1));
        assert_eq!(
            slow(&mut b, SlowPath::FormatConverted) - converted,
            0,
            "{from:?} to {to:?}: converted"
        );
        let got = read_region(&mut b, at(&d, 0, 0, false), extent(2, 2, 1), data.len());
        assert_eq!(got, data, "{from:?} to {to:?}");
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Copies between slices of one 3D level keep both.
///
/// A 3D level is one subresource, which WebGPU does not copy within, whatever slices the two
/// regions name; the interface allows two regions of it that do not overlap, and ignores a 3D
/// region's layer. A 2 by 2 by 4 `rgba8unorm` texture, each slice holding its own bytes: slice 0
/// copied onto slice 2 leaves slices 0, 1 and 3 as written and slice 2 a copy of slice 0; then
/// slices 0 and 1 copied onto slices 2 and 3, the regions naming layers 5 and 0, leave slices 2
/// and 3 copies of slices 0 and 1.
#[test]
fn copies_between_slices_of_one_3d_level_keep_both() {
    let mut b = device();
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
    let t = texture(
        &mut b,
        TextureDimension::D3,
        Format::Rgba8Unorm,
        [2, 2, 4],
        usage,
    );
    let slices: Vec<Vec<u8>> = (0..4u8)
        .map(|z| (0..16).map(|i| z * 16 + i).collect())
        .collect();
    b.write_texture(
        &at(&t, 0, 0, false),
        extent(2, 2, 4),
        &slices.concat(),
        8,
        2,
        WriteMode::Ordered,
    );
    b.copy_texture(&at(&t, 0, 0, false), &at(&t, 0, 2, false), extent(2, 2, 1));
    let got = read_region(&mut b, at(&t, 0, 0, false), extent(2, 2, 4), 64);
    let want = [&slices[0], &slices[1], &slices[0], &slices[3]]
        .map(|s| s.as_slice())
        .concat();
    assert_eq!(got, want);
    b.copy_texture(&at(&t, 5, 0, false), &at(&t, 0, 2, false), extent(2, 2, 2));
    let got = read_region(&mut b, at(&t, 0, 0, false), extent(2, 2, 4), 64);
    let want = [&slices[0], &slices[1], &slices[0], &slices[1]]
        .map(|s| s.as_slice())
        .concat();
    assert_eq!(got, want, "two slices");
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Part of a `stencil8` level reads back its stencil.
///
/// A `stencil8` texture has only stencil, and its regions name no aspect (only formats with both
/// name one); WebGPU copies stencil out only whole, so part of a level is drawn first
/// (`DepthReadByDraw`). A 4 by 4 level written texel by texel, and its 2 by 2 corner at (1, 1)
/// read back: the corner's values.
#[test]
fn part_of_a_stencil8_level_reads_back_its_stencil() {
    let mut b = device();
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
    let t = texture(
        &mut b,
        TextureDimension::D2,
        Format::Stencil8,
        [4, 4, 1],
        usage,
    );
    let data: Vec<u8> = (0..16).map(|i| 10 + i).collect();
    b.write_texture(
        &at(&t, 0, 0, false),
        extent(4, 4, 1),
        &data,
        4,
        4,
        WriteMode::Ordered,
    );
    let corner = TextureRegion {
        origin: Origin { x: 1, y: 1, z: 0 },
        ..at(&t, 0, 0, false)
    };
    let got = read_region(&mut b, corner, extent(2, 2, 1), 4);
    assert_eq!(got, [data[5], data[6], data[9], data[10]]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Whole stencil levels written from a buffer are copied, not drawn.
///
/// WebGPU copies a buffer into a whole stencil aspect itself; only part of a level is drawn
/// (`StencilWrittenByDraw`). A whole `stencil8` level and the whole stencil aspect of a
/// `depth24plus-stencil8` level, each written from a buffer: no draw, and each reads back the
/// buffer's bytes; the combined level's depth keeps what was written before.
#[test]
fn whole_stencil_levels_written_from_a_buffer_are_copied() {
    let mut b = device();
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
    let data: Vec<u8> = (0..16).map(|i| 3 * i + 1).collect();
    // Four rows of four bytes, 256 bytes apart.
    let mut src = vec![0; 1024];
    for (r, row) in data.chunks(4).enumerate() {
        src[r * 256..][..4].copy_from_slice(row);
    }
    let buf = buffer(&mut b, 1024, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&buf, 0, &src, WriteMode::Ordered);
    let from = CopyBufferTexture {
        buffer: &buf,
        offset: 0,
        row_pitch: 256,
        rows_per_layer: 4,
    };
    for format in [Format::Stencil8, Format::Depth24PlusStencil8] {
        let t = texture(&mut b, TextureDimension::D2, format, [4, 4, 1], usage);
        // Depth one quarter, as 24-bit unorm in the low bits of each word.
        let quarter = (0x40_0000u32).to_le_bytes().repeat(16);
        if format == Format::Depth24PlusStencil8 {
            b.write_texture(
                &at(&t, 0, 0, false),
                extent(4, 4, 1),
                &quarter,
                16,
                4,
                WriteMode::Ordered,
            );
        }
        // Only a format with both aspects names one.
        let aspect = format == Format::Depth24PlusStencil8;
        let drawn = slow(&mut b, SlowPath::StencilWrittenByDraw);
        b.copy_buffer_to_texture(&from, &at(&t, 0, 0, aspect), extent(4, 4, 1));
        assert_eq!(
            slow(&mut b, SlowPath::StencilWrittenByDraw) - drawn,
            0,
            "{format:?}: drawn"
        );
        let got = read_region(&mut b, at(&t, 0, 0, aspect), extent(4, 4, 1), 16);
        assert_eq!(got, data, "{format:?}: stencil");
        if format == Format::Depth24PlusStencil8 {
            let got = read_region(&mut b, at(&t, 0, 0, false), extent(4, 4, 1), 64);
            assert_eq!(got, quarter, "{format:?}: depth");
        }
    }
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// Where reads must keep their gaps (Direct3D 12), copies into a texture still go direct.
///
/// wgpu's Direct3D 12 reads the rows of a copy out to a buffer wrongly when the buffer's layers
/// or rows have gaps and its offset is not a multiple of 512, so such reads go through a buffer
/// (`RowsRepacked`); copies the other way are right on every API. On a device marked as reading
/// so: a copy from a buffer at offset 256 with a row pitch of 512 into 4 rows is direct, and the
/// texture holds the rows.
#[test]
fn copies_into_textures_with_gaps_go_direct_where_reads_keep_them() {
    let mut b = device();
    b.padded_reads = true;
    let usage = TextureUsage::COPY_DST | TextureUsage::COPY_SRC | TextureUsage::SAMPLE;
    let t = texture(
        &mut b,
        TextureDimension::D2,
        Format::Rgba8Unorm,
        [4, 4, 1],
        usage,
    );
    let rows: Vec<Vec<u8>> = (0..4u8)
        .map(|r| (0..16).map(|i| r * 16 + i).collect())
        .collect();
    let mut src = vec![0u8; 256 + 4 * 512];
    for (r, row) in rows.iter().enumerate() {
        src[256 + r * 512..][..16].copy_from_slice(row);
    }
    let buf = buffer(
        &mut b,
        src.len() as u64,
        BufferUsage::empty(),
        MapIntent::Rarely,
    );
    b.write_buffer(&buf, 0, &src, WriteMode::Ordered);
    let repacked = slow(&mut b, SlowPath::RowsRepacked);
    b.copy_buffer_to_texture(
        &CopyBufferTexture {
            buffer: &buf,
            offset: 256,
            row_pitch: 512,
            rows_per_layer: 4,
        },
        &at(&t, 0, 0, false),
        extent(4, 4, 1),
    );
    assert_eq!(
        slow(&mut b, SlowPath::RowsRepacked) - repacked,
        0,
        "repacked"
    );
    b.padded_reads = false;
    let got = read_region(&mut b, at(&t, 0, 0, false), extent(4, 4, 1), 64);
    assert_eq!(got, rows.concat());
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A resolve is drawn from the samples in the browser for a format with an sRGB twin, and
/// anywhere for a format WebGPU does not resolve; otherwise WebGPU resolves it.
#[test]
fn resolves_drawn_from_samples_follow_their_rule() {
    use crate::resolve_draws_from_samples as drawn;
    for browser in [false, true] {
        for twin in [false, true] {
            for unresolved in [false, true] {
                assert_eq!(
                    drawn(browser, twin, unresolved),
                    unresolved || (browser && twin),
                    "browser {browser}, twin {twin}, unresolved {unresolved}"
                );
            }
        }
    }
}

/// Only a stream holding an attribute WebGPU cannot read (three 8- or 16-bit components) gets a
/// shadow: stream 0 holds `unorm8x3` and gets one; stream 1 holds `float32x2` and is read as it is.
#[test]
fn only_streams_with_formats_webgpu_lacks_get_shadows() {
    let desc = draw::layout(
        &[(4, StepMode::Vertex), (8, StepMode::Vertex)],
        &[
            (0, 0, VertexFormat::Unorm8x3),
            (1, 0, VertexFormat::Float32x2),
        ],
    );
    let plan = crate::vertex::plan(&desc).expect("a shadow for stream 0");
    let shadowed: Vec<bool> = plan.iter().take(2).map(Option::is_some).collect();
    assert_eq!(shadowed, [true, false]);
    let only_read = draw::layout(&[(8, StepMode::Vertex)], &[(0, 0, VertexFormat::Float32x2)]);
    assert!(crate::vertex::plan(&only_read).is_none());
}

/// A shadow element places each attribute at a whole word (WebGPU's `VERTEX_ALIGNMENT`), what
/// it reads being 4-byte words: `unorm8x2` (2 bytes, copied as it is) at 0, then `unorm8x3` widened
/// to `unorm8x4` at 4, and the element 8 bytes.
#[test]
fn shadow_attributes_start_at_whole_words() {
    let desc = draw::layout(
        &[(5, StepMode::Vertex)],
        &[
            (0, 0, VertexFormat::Unorm8x2),
            (0, 2, VertexFormat::Unorm8x3),
        ],
    );
    let plan = crate::vertex::plan(&desc).expect("a shadow for stream 0");
    let stream = plan[0].as_ref().expect("stream 0's shadow");
    let placed: Vec<(wgpu::VertexFormat, u64)> = stream
        .attributes
        .iter()
        .map(|a| (a.format, a.offset))
        .collect();
    assert_eq!(
        placed,
        [
            (wgpu::VertexFormat::Unorm8x2, 0),
            (wgpu::VertexFormat::Unorm8x4, 4)
        ]
    );
    assert_eq!(stream.stride(), 8);
}

/// A `b5g6r5unorm` target has no alpha, so it reads alpha one: its held texels are cleared with
/// alpha one whatever the clear colour's alpha, as BGRX targets are.
#[test]
fn packed_targets_without_alpha_clear_alpha_to_one() {
    let c = wgpu::Color {
        r: 0.25,
        g: 0.5,
        b: 0.75,
        a: 0.0,
    };
    for format in [
        Format::B5g6r5Unorm,
        Format::Bgrx8Unorm,
        Format::Bgrx8UnormSrgb,
    ] {
        assert_eq!(
            crate::packed::clear(format, c),
            wgpu::Color { a: 1.0, ..c },
            "{format:?}"
        );
    }
    assert_eq!(crate::packed::clear(Format::Bgr5a1Unorm, c), c);
}

/// The formats with stencil: the stencil-only format and the combined ones; depth-only formats
/// have none.
#[test]
fn formats_with_stencil_are_the_stencil_and_combined_formats() {
    for (format, has) in [
        (Format::Stencil8, true),
        (Format::Depth24PlusStencil8, true),
        (Format::Depth32FloatStencil8, true),
        (Format::Depth16Unorm, false),
        (Format::Depth24Plus, false),
        (Format::Depth32Float, false),
    ] {
        assert_eq!(crate::has_stencil(format), has, "{format:?}");
    }
}

/// A window is configured in the format presented where it shows that one, else in the 8-bit format it shows, the order
/// `rgba8unorm` holds first; in none where it shows neither.
#[test]
fn a_window_shows_a_format_or_the_8_bit_one_it_takes() {
    use wgpu::TextureFormat::{Bgra8Unorm, Rgba8Unorm, Rgba16Float};
    type F = wgpu::TextureFormat;
    let cases: [(F, &[F], Option<F>); 8] = [
        (
            Rgba16Float,
            &[Bgra8Unorm, Rgba16Float, Rgba8Unorm],
            Some(Rgba16Float),
        ),
        (Rgba16Float, &[Bgra8Unorm, Rgba8Unorm], Some(Rgba8Unorm)),
        (Rgba16Float, &[Bgra8Unorm], Some(Bgra8Unorm)),
        (Rgba8Unorm, &[Bgra8Unorm, Rgba8Unorm], Some(Rgba8Unorm)),
        (Rgba8Unorm, &[Bgra8Unorm], Some(Bgra8Unorm)),
        (Bgra8Unorm, &[Rgba8Unorm, Bgra8Unorm], Some(Bgra8Unorm)),
        (Bgra8Unorm, &[Rgba8Unorm], Some(Rgba8Unorm)),
        (Bgra8Unorm, &[Rgba16Float], None),
    ];
    for (format, taken, shown) in cases {
        let got = crate::shown_as(format, |f| taken.contains(f));
        assert_eq!(got, shown, "{format:?} in a window of {taken:?}");
    }
}

/// A window is configured in the format it shows and the frames' size, to be drawn into and written, two frames ahead at
/// most, waiting for the display where asked, and showing sRGB values. Frames not drawn into the window's own texture are
/// drawn into one of the format presented and the window's size, for the same uses and to be read by a program.
#[test]
fn frames_beside_the_window_have_its_size_and_uses() {
    use wgpu::TextureFormat::{Bgra8Unorm, Rgba16Float};
    use wgpu::TextureUsages as U;
    let frames = U::RENDER_ATTACHMENT.union(U::COPY_DST);
    for (vsync, mode) in [
        (true, wgpu::PresentMode::AutoVsync),
        (false, wgpu::PresentMode::AutoNoVsync),
    ] {
        let window = crate::window_of(Bgra8Unorm, (5, 3), vsync);
        assert_eq!((window.format, window.usage), (Bgra8Unorm, frames));
        assert_eq!((window.width, window.height), (5, 3));
        assert_eq!(window.present_mode, mode);
        assert_eq!(window.desired_maximum_frame_latency, 2);
        assert_eq!(window.alpha_mode, wgpu::CompositeAlphaMode::Auto);
        assert_eq!(window.color_space, wgpu::SurfaceColorSpace::Srgb);
        assert!(window.view_formats.is_empty());
        assert!(crate::frame_texture(Bgra8Unorm, &window, true).is_none());
        for (format, shows) in [(Bgra8Unorm, false), (Rgba16Float, true)] {
            let own = crate::frame_texture(format, &window, shows).map(|own| own.format);
            assert_eq!(own, Some(format), "shows {shows}");
        }
        let own = crate::frame_texture(Rgba16Float, &window, false).unwrap();
        assert_eq!((own.size.width, own.size.height), (5, 3));
        assert_eq!(own.size.depth_or_array_layers, 1);
        assert_eq!((own.mip_level_count, own.sample_count), (1, 1));
        assert_eq!(own.format, Rgba16Float);
        assert_eq!(own.usage, frames.union(U::TEXTURE_BINDING));
    }
}

/// A window with nothing to show now gives no texture, and one lost or refusing gives why. One that changed is configured
/// and asked once more, whatever it answers then; any other is asked once and left as it is.
#[test]
fn a_changed_window_is_configured_and_asked_once_more() {
    use std::cell::{Cell, RefCell};
    use wgpu::CurrentSurfaceTexture as C;
    type Answers = [fn() -> C; 2];
    let outdated: fn() -> C = || C::Outdated;
    let occluded: fn() -> C = || C::Occluded;
    let lost = "the window's surface was lost; the back end holds no window to make it from";
    let refused = "getting the window's texture failed validation";
    let cases: [(Answers, &[&str], Result<(), &str>); 8] = [
        ([occluded, || C::Lost], &["asked"], Ok(())),
        ([|| C::Timeout, || C::Lost], &["asked"], Ok(())),
        ([|| C::Lost, occluded], &["asked"], Err(lost)),
        ([|| C::Validation, occluded], &["asked"], Err(refused)),
        (
            [outdated, occluded],
            &["asked", "configured", "asked"],
            Ok(()),
        ),
        (
            [outdated, outdated],
            &["asked", "configured", "asked"],
            Ok(()),
        ),
        (
            [outdated, || C::Lost],
            &["asked", "configured", "asked"],
            Err(lost),
        ),
        (
            [outdated, || C::Validation],
            &["asked", "configured", "asked"],
            Err(refused),
        ),
    ];
    for (n, (answers, steps, want)) in cases.into_iter().enumerate() {
        let (at, done) = (Cell::new(0), RefCell::new(Vec::new()));
        let next = || {
            done.borrow_mut().push("asked");
            answers[at.replace(at.get() + 1)]()
        };
        let got = crate::frame_of(next, || done.borrow_mut().push("configured"));
        assert_eq!(
            got.map(|window| assert!(window.is_none())),
            want,
            "case {n}"
        );
        assert_eq!(done.into_inner(), steps, "case {n}");
    }
}
