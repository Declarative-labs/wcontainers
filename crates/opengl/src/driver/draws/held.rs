//! What textures and buffers hold after uploads, maps and copies of every size and pitch, what a framebuffer of no attachment
//! draws over, and what programs read through copies the driver makes of what is bound.

use super::seen::image;
use super::settings::{filled, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use values::MesaShaderStage as S;
use values::QueryType as Q;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    a_part_of_any_width_is_written_at_any_pitch
    a_map_that_discards_keeps_each_part_flushed
    a_part_of_a_map_is_flushed_alone
    samples_are_copied_layer_by_layer
    cubes_and_empty_buffers_are_made
    blocks_of_texels_are_written_read_and_copied
    a_map_of_odd_bytes_gives_them
    draws_in_a_row_each_read_a_copy_of_their_own
    a_buffer_texture_longer_than_a_row_gives_every_element
    the_pass_goes_on_across_what_needs_no_other
    a_context_starts_with_nothing_set
    a_programs_outputs_fill_the_targets_channels;
    a_framebuffer_of_no_attachment_counts_its_samples
    images_of_the_same_texels_are_one
    an_image_read_beside_one_written_gives_what_was_there
    a_fragment_program_writes_images_of_other_formats
    an_image_copied_for_a_draw_ends_the_pass_before_it
    two_images_written_through_copies_each_hold_their_own
    an_image_one_stage_reads_and_another_writes_is_both
    a_buffer_of_no_byte_reads_nought
}

fn write_flag(more: u32) -> values::MapFlags {
    values::MapFlags(PIPE_MAP_WRITE | more)
}

/// A part of a level is written from rows and layers farther apart than they are long, in formats of colour, of depth and
/// stencil together and of depth alone, three texels wide as well as four; what lies beside it stays, also where the write
/// says the whole may go.
fn a_part_of_any_width_is_written_at_any_pitch<B: HostWindows>(gl: &Gl<B>) {
    let deep = |n: u32| (n as f32 / 64.0).to_bits();
    type Texel = fn(u32) -> Vec<u8>;
    let both: Texel = |n| {
        let depth = (n as f32 / 64.0).to_bits();
        [depth, n + 100].map(u32::to_le_bytes).concat()
    };
    let colour: Texel = |n| (n | 0x0a0b_0c00).to_le_bytes().to_vec();
    let depth: Texel = |n| (n as f32 / 64.0).to_le_bytes().to_vec();
    let stencil: Texel = |n| vec![n as u8 + 100];
    for (format, bytes, texel) in [
        (PIPE_FORMAT_R8G8B8A8_UNORM, 4, colour),
        (PIPE_FORMAT_Z32_FLOAT_S8X24_UINT, 8, both),
        (PIPE_FORMAT_Z32_FLOAT, 4, depth),
        (PIPE_FORMAT_S8_UINT, 1, stencil),
    ] {
        let texture = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [8, 8, 4], 2, 0);
        // Texel (x, y) of layer z of level 1.
        let of = |x: u32, y: u32, z: u32| x + 4 * y + 16 * z;
        let mut held: Vec<u32> = (0..64).map(|n| n % 60).collect();
        for z in 0..4 {
            let texels: Vec<u8> = (0..16).flat_map(|n| texel(held[n + 16 * z])).collect();
            gl.write(&texture, 1, [0, 0, z as u32, 4, 4, 1], &texels, 4 * bytes);
        }
        for ([x, y, z, w, h, d], more) in [
            ([1, 1, 1, 3, 1, 1], 0),
            ([0, 2, 1, 3, 2, 2], 0),
            ([0, 1, 0, 4, 2, 1], 0),
            ([1, 0, 2, 2, 4, 1], 0),
            ([0, 0, 3, 4, 4, 1], PIPE_MAP_DISCARD_WHOLE_RESOURCE),
        ] {
            if more != 0 && format == PIPE_FORMAT_R8G8B8A8_UNORM {
                continue;
            }
            // Rows two texels longer than their part, and layers a row higher.
            let (row, rows) = (w + 2, h + 1);
            let mut data = vec![0xee; (row * rows * d * bytes) as usize];
            for n in 0..w * h * d {
                let [i, j, k] = [n % w, n / w % h, n / w / h];
                let value = 61 + n % 3;
                let at = ((k * rows + j) * row + i) * bytes;
                data[at as usize..][..bytes as usize].copy_from_slice(&texel(value));
                held[of(x + i, y + j, z + k) as usize] = value;
            }
            let area = pipe_box([x, y, z, w, h, d]);
            let (stride, layer) = (row * bytes, u64::from(row * rows * bytes));
            // Of a texture that may go whole, every layer is written again.
            if more != 0 {
                for z in 0..3usize {
                    let texels: Vec<u8> = (0..16).flat_map(|n| texel(held[n + 16 * z])).collect();
                    let area = pipe_box([0, 0, z as u32, 4, 4, 1]);
                    let flag = write_flag(if z == 0 { more } else { 0 });
                    gl.context
                        .texture_subdata(&texture, 1, flag, &area, &texels, 4 * bytes, 0);
                }
            }
            gl.context
                .texture_subdata(&texture, 1, write_flag(0), &area, &data, stride, layer);
            for z in 0..4usize {
                let want = &held[16 * z..][..16];
                if format != PIPE_FORMAT_S8_UINT {
                    let got = gl.texels(&texture, 1, z as u32, 4);
                    let words: Vec<u32> = match format {
                        PIPE_FORMAT_R8G8B8A8_UNORM => {
                            want.iter().map(|n| n | 0x0a0b_0c00).collect()
                        }
                        _ => want.iter().map(|n| deep(*n)).collect(),
                    };
                    let words: Vec<u8> = words.into_iter().flat_map(u32::to_le_bytes).collect();
                    assert_eq!(got, words, "{format} at {:?}, layer {z}", [x, y, w, h]);
                }
                if [PIPE_FORMAT_Z32_FLOAT_S8X24_UINT, PIPE_FORMAT_S8_UINT].contains(&format) {
                    // Only a format with both names the one read.
                    let both = format != PIPE_FORMAT_S8_UINT;
                    let stencils = gl.aspect(&texture, 1, z as u32, 1, both);
                    let want: Vec<u8> = want.iter().map(|n| *n as u8 + 100).collect();
                    assert_eq!(stencils, want, "stencil, layer {z}");
                }
                // Read by the caller as it was written.
                let read = values::MapFlags(PIPE_MAP_READ);
                let layer = pipe_box([0, 0, z as u32, 4, 4, 1]);
                let mapped = gl.context.helper_transfer_map(&texture, 1, read, &layer);
                let mapped = mapped.expect("a map");
                let own: Vec<u8> = want.iter().flat_map(|n| texel(*n)).collect();
                if format != PIPE_FORMAT_Z32_FLOAT_S8X24_UINT {
                    assert_eq!(mapped.bytes[..own.len()], own, "{format} read, layer {z}");
                }
                gl.context.helper_transfer_unmap(mapped.mapping, &[]);
            }
        }
    }
    gl.ok();
}

/// Of a map of a part of a texture, of texels and of blocks, the part flushed is written alone, where it lies in the map, and what
/// else the caller wrote there is not.
fn a_part_of_a_map_is_flushed_alone<B: HostWindows>(gl: &Gl<B>) {
    let flags = write_flag(PIPE_MAP_FLUSH_EXPLICIT);
    // A format, the bytes and the side of its blocks, and the map's box and the part's in it, in blocks.
    for (format, bytes, side, map, part) in [
        (
            PIPE_FORMAT_R8G8B8A8_UNORM,
            4usize,
            1u32,
            [2u32, 1, 1, 5, 6, 3],
            [1u32, 2, 1, 3, 2, 2],
        ),
        (
            PIPE_FORMAT_DXT1_RGBA,
            8,
            4,
            [0, 1, 0, 3, 2, 3],
            [1, 1, 1, 2, 1, 1],
        ),
    ] {
        let of = values::TextureTarget(PIPE_TEXTURE_2D_ARRAY);
        let bind = PIPE_BIND_SAMPLER_VIEW;
        if !gl
            .driver
            .is_format_supported(values::Format(format), of, 0, 0, bind)
        {
            continue;
        }
        let (across, layers) = (8u32, 4u32);
        let size = [across * side, across * side, layers];
        let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, size, 1, format);
        template.bind = bind;
        let texture = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        let blocks =
            |[x, y, z, w, h, d]: [u32; 6]| pipe_box([x * side, y * side, z, w * side, h * side, d]);
        let whole = blocks([0, 0, 0, across, across, layers]);
        let size = bytes * (across * across * layers) as usize;
        let held: Vec<u8> = (0..size).map(|n| (n % 251) as u8).collect();
        let (row, layer) = (
            bytes as u32 * across,
            bytes as u64 * u64::from(across * across),
        );
        gl.context
            .texture_subdata(&texture, 0, write_flag(0), &whole, &held, row, layer);
        let mapped = gl
            .context
            .helper_transfer_map(&texture, 0, flags, &blocks(map));
        let mut mapped = mapped.expect("a map");
        assert_eq!(mapped.stride, bytes as u32 * map[3]);
        assert_eq!(mapped.layer_stride, u64::from(mapped.stride * map[4]));
        for (n, byte) in mapped.bytes.iter_mut().enumerate() {
            *byte = (n % 239) as u8 ^ 0xff;
        }
        gl.context
            .helper_transfer_flush_region(&mapped.mapping, &mapped.bytes, &blocks(part));
        let mut want = held;
        for (z, y) in (0..part[5]).flat_map(|z| (0..part[4]).map(move |y| (z, y))) {
            let from = ((part[2] + z) * map[4] + part[1] + y) * map[3] + part[0];
            let into = ((map[2] + part[2] + z) * across + map[1] + part[1] + y) * across
                + map[0]
                + part[0];
            let length = bytes * part[3] as usize;
            let (from, into) = (bytes * from as usize, bytes * into as usize);
            want[into..][..length].copy_from_slice(&mapped.bytes[from..][..length]);
        }
        gl.context.helper_transfer_unmap(mapped.mapping, &[]);
        let read = values::MapFlags(PIPE_MAP_READ);
        let seen = gl.context.helper_transfer_map(&texture, 0, read, &whole);
        let seen = seen.expect("a map");
        assert!(seen.bytes[..size] == want[..], "{format}");
        gl.context.helper_transfer_unmap(seen.mapping, &[]);
    }
    // An array said to be of one sample is one of none.
    let array = gl.texture(
        PIPE_TEXTURE_2D_ARRAY,
        PIPE_FORMAT_R8G8B8A8_UNORM,
        [SIDE, SIDE, 2],
        1,
        1,
    );
    gl.write(&array, 0, [0, 0, 1, SIDE, SIDE, 1], &[7; 64], 16);
    assert_eq!(gl.texels(&array, 0, 1, 4), [7; 64]);
    gl.ok();
}

/// A map that lets the whole of a buffer or a texture go keeps each part the caller flushes, whatever it flushes after.
fn a_map_that_discards_keeps_each_part_flushed<B: HostWindows>(gl: &Gl<B>) {
    let flags = write_flag(PIPE_MAP_DISCARD_WHOLE_RESOURCE | PIPE_MAP_FLUSH_EXPLICIT);
    let buffer = gl.buffer(&[1; 64]);
    let whole = pipe_box([0, 0, 0, 64, 1, 1]);
    let mut mapped = gl
        .context
        .buffer_map(&buffer, 0, flags, &whole)
        .expect("a map");
    mapped.bytes = (0..64).collect();
    for first in [0, 32] {
        let part = pipe_box([first, 0, 0, 32, 1, 1]);
        gl.context
            .helper_transfer_flush_region(&mapped.mapping, &mapped.bytes, &part);
    }
    gl.context.buffer_unmap(mapped.mapping, &[]);
    let read = values::MapFlags(PIPE_MAP_READ);
    let held = gl.context.buffer_map(&buffer, 0, read, &whole);
    let held = held.expect("a map");
    assert_eq!(held.bytes[..64], (0..64).collect::<Vec<u8>>());
    gl.context.buffer_unmap(held.mapping, &held.bytes);

    let texture = gl.target();
    let whole = pipe_box([0, 0, 0, 4, 4, 1]);
    let mut mapped = gl
        .context
        .helper_transfer_map(&texture, 0, flags, &whole)
        .expect("a map");
    let texels: Vec<u8> = (100..164).collect();
    for (row, texels) in texels.chunks(16).enumerate() {
        mapped.bytes[row * mapped.stride as usize..][..16].copy_from_slice(texels);
    }
    for first in [0, 2] {
        let part = pipe_box([0, first, 0, 4, 2, 1]);
        gl.context
            .helper_transfer_flush_region(&mapped.mapping, &mapped.bytes, &part);
    }
    gl.context.helper_transfer_unmap(mapped.mapping, &[]);
    assert_eq!(gl.texels(&texture, 0, 0, 4), texels);
    gl.ok();
}

/// Layers of samples are copied between arrays and single textures of samples, each to its own; none of them is mapped.
fn samples_are_copied_layer_by_layer<B: HostWindows>(gl: &Gl<B>) {
    let format = values::Format(PIPE_FORMAT_R8G8B8A8_UNORM);
    let array = values::TextureTarget(PIPE_TEXTURE_2D_ARRAY);
    let mut held = 0;
    for samples in [2, 4] {
        let bind = PIPE_BIND_RENDER_TARGET;
        if gl
            .driver
            .is_format_supported(format, array, samples, samples, bind)
        {
            held += 1;
            of_samples_are_copied(gl, samples as u8);
        }
    }
    assert!(held > 0);
    gl.ok();
}

fn of_samples_are_copied<B: HostWindows>(gl: &Gl<B>, samples: u8) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let array = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 3], 1, samples);
    let single = [(); 2].map(|()| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples));
    let shade = |n: u8| [51 * n, 0, 0, 255];
    let clear = |texture: &Held<B>, layer: u32, n: u8| {
        let surface = Surface {
            reference: Reference { count: 0 },
            format: values::Format(format),
            nr_samples: 0,
            first_layer: layer,
            last_layer: layer,
            level: 0,
            texture: Some(texture),
        };
        let colour = shade(n).map(|v| (f32::from(v) / 255.0).to_bits());
        gl.context
            .clear_render_target(&surface, &colour, 0, 0, SIDE, SIDE, false);
    };
    for layer in 0..3 {
        clear(&array, layer, 1 + layer as u8);
    }
    clear(&single[0], 0, 4);
    clear(&single[1], 0, 0);
    let whole = |z| pipe_box([0, 0, z, SIDE, SIDE, 1]);
    let copy = |to: &Held<B>, at, from: &Held<B>, z| {
        gl.context
            .resource_copy_region(to, 0, 0, 0, at, from, 0, &whole(z));
    };
    copy(&single[1], 0, &array, 2);
    copy(&array, 1, &single[0], 0);
    copy(&array, 0, &array, 2);
    // Three layers at once, to another array's from its second on.
    let four = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [SIDE, SIDE, 4], 1, samples);
    clear(&four, 0, 0);
    let three = pipe_box([0, 0, 0, SIDE, SIDE, 3]);
    gl.context
        .resource_copy_region(&four, 0, 0, 0, 1, &array, 0, &three);
    let resolved = |texture: &Held<B>, z| {
        let to = gl.target();
        let whole = |z| area(0, 0, z, SIDE as i32, SIDE as i32, 1);
        gl.context.blit(&blit(
            (texture, 0, whole(z)),
            (&to, 0, whole(0)),
            PIPE_MASK_RGBA,
        ));
        gl.texels(&to, 0, 0, 4)
    };
    for (texture, z, n) in [
        (&single[1], 0, 3),
        (&array, 0, 3),
        (&array, 1, 4),
        (&array, 2, 3),
        (&four, 0, 0),
        (&four, 1, 3),
        (&four, 2, 4),
        (&four, 3, 3),
    ] {
        assert_eq!(resolved(texture, z), shade(n).repeat(16), "layer {z}, {n}");
    }
    let read = values::MapFlags(PIPE_MAP_READ);
    let mapped = gl.context.helper_transfer_map(&array, 0, read, &whole(0));
    assert!(mapped.is_none(), "samples mapped");
    let mapped = gl
        .context
        .helper_transfer_map(&array, 0, write_flag(0), &whole(0));
    assert!(mapped.is_none(), "samples mapped for writing");
}

/// Blocks of four by four texels are written, read back and copied whole, a part of a level at a time, to blocks and to texels
/// as large as they are and back.
fn blocks_of_texels_are_written_read_and_copied<B: HostWindows>(gl: &Gl<B>) {
    let (blocks, words) = (PIPE_FORMAT_DXT1_RGBA, PIPE_FORMAT_R32G32_UINT);
    let of = values::TextureTarget(PIPE_TEXTURE_2D);
    let blocked = values::Format(blocks);
    if !gl
        .driver
        .is_format_supported(blocked, of, 0, 0, PIPE_BIND_SAMPLER_VIEW)
    {
        return;
    }
    let made = |format, side| {
        let mut template = template_of(PIPE_TEXTURE_2D, [side, side, 1], 1, format);
        template.bind = PIPE_BIND_SAMPLER_VIEW;
        Arc::new(gl.driver.resource_create(&template).expect("a texture"))
    };
    let block = |n: u8| {
        [
            8 * n,
            8 * n + 1,
            8 * n + 2,
            8 * n + 3,
            8 * n + 4,
            8 * n + 5,
            8 * n + 6,
            n,
        ]
    };
    let held = |texture: &Held<B>, side: u32, rows: usize| -> Vec<u8> {
        let read = values::MapFlags(PIPE_MAP_READ);
        let whole = pipe_box([0, 0, 0, side, side, 1]);
        let mapped = gl.context.helper_transfer_map(texture, 0, read, &whole);
        let mapped = mapped.expect("a map");
        assert_eq!(mapped.stride, 8 * rows as u32);
        let held = mapped.bytes[..8 * rows * rows].to_vec();
        gl.context.helper_transfer_unmap(mapped.mapping, &held);
        held
    };
    let first = made(blocks, 12);
    let all: Vec<u8> = (0..9).flat_map(block).collect();
    gl.write(&first, 0, [0, 0, 0, 12, 12, 1], &all[..72], 24);
    // The two lower blocks of the last column, then.
    let two = [block(20), block(21)].concat();
    let part = pipe_box([8, 4, 0, 4, 8, 1]);
    gl.context
        .texture_subdata(&first, 0, write_flag(0), &part, &two, 8, 0);
    let mut want: Vec<[u8; 8]> = (0..9).map(block).collect();
    (want[5], want[8]) = (block(20), block(21));
    assert_eq!(held(&first, 12, 3), want.concat());
    // Copied to texels of a block's bytes, one a block, and back into the corner of others.
    let (texels, second) = (made(words, 3), made(blocks, 12));
    gl.write(&second, 0, [0, 0, 0, 12, 12, 1], &[0; 72], 24);
    let whole = pipe_box([0, 0, 0, 12, 12, 1]);
    gl.context
        .resource_copy_region(&texels, 0, 0, 0, 0, &first, 0, &whole);
    assert_eq!(gl.texels(&texels, 0, 0, 8), want.concat());
    let part = pipe_box([4, 4, 0, 8, 8, 1]);
    gl.context
        .resource_copy_region(&second, 0, 0, 0, 0, &first, 0, &part);
    let mut corner = [[0; 8]; 9];
    (corner[0], corner[1]) = (want[4], want[5]);
    (corner[3], corner[4]) = (want[7], want[8]);
    assert_eq!(held(&second, 12, 3), corner.concat());
    let whole = pipe_box([0, 0, 0, 3, 3, 1]);
    gl.context
        .resource_copy_region(&second, 0, 0, 0, 0, &texels, 0, &whole);
    assert_eq!(held(&second, 12, 3), want.concat());
    gl.ok();
}

/// A map of bytes that are no whole words, from between two, gives those bytes and writes those alone; a buffer's has no rows.
fn a_map_of_odd_bytes_gives_them<B: HostWindows>(gl: &Gl<B>) {
    let mut held: Vec<u8> = (0..64).collect();
    let buffer = gl.buffer(&held);
    for (first, count) in [(5, 3), (0, 1), (6, 9), (61, 3), (8, 6)] {
        let range = pipe_box([first, 0, 0, count, 1, 1]);
        let both = values::MapFlags(PIPE_MAP_READ | PIPE_MAP_WRITE);
        let mapped = gl.context.buffer_map(&buffer, 0, both, &range);
        let mut mapped = mapped.expect("a map");
        let at = first as usize..(first + count) as usize;
        assert_eq!(mapped.bytes, held[at.clone()], "{count} from {first}");
        assert_eq!((mapped.stride, mapped.layer_stride), (0, 0));
        for byte in &mut mapped.bytes {
            *byte = byte.wrapping_add(100);
        }
        held[at].copy_from_slice(&mapped.bytes);
        gl.context.buffer_unmap(mapped.mapping, &mapped.bytes);
    }
    let whole = pipe_box([0, 0, 0, 64, 1, 1]);
    let mapped = gl
        .context
        .buffer_map(&buffer, 0, values::MapFlags(PIPE_MAP_READ), &whole)
        .expect("a map");
    assert_eq!(mapped.bytes, held);
    gl.context.buffer_unmap(mapped.mapping, &[]);
    gl.ok();
}

/// A texture made as a cube, or as several, is seen as one; and a buffer of no byte is one a program may be given.
fn cubes_and_empty_buffers_are_made<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    for (target, layers) in [(PIPE_TEXTURE_CUBE, 6), (PIPE_TEXTURE_CUBE_ARRAY, 12)] {
        let mut template = template_of(target, [4, 4, layers], 1, format);
        template.bind = PIPE_BIND_SAMPLER_VIEW;
        let made = Arc::new(gl.driver.resource_create(&template).expect("a cube"));
        let view = view_of(gl, &made, (target, format), [0, 0], [0, layers - 1], PLAIN);
        assert!(view.view().is_ok(), "{layers} faces");
    }
    let empty = template_of(PIPE_BUFFER, [0, 1, 1], 1, PIPE_FORMAT_R8_UNORM);
    assert!(gl.driver.resource_create(&empty).is_some());
    gl.ok();
}

/// A buffer of no byte gives nought to a draw whose places and constants it is given for.
fn a_buffer_of_no_byte_reads_nought<B: HostWindows>(gl: &Gl<B>) {
    let empty = template_of(PIPE_BUFFER, [0, 1, 1], 1, PIPE_FORMAT_R8_UNORM);
    let empty = gl.driver.resource_create(&empty).expect("no byte");
    let empty = Arc::new(empty);
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.program(&Sources {
        vertex: Some(
            "#version 330
layout(location = 0) in vec2 at;
void main() {
    vec2 corner = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2.0 - 1.0;
    gl_Position = vec4(corner + at, 0.0, 1.0);
}",
        ),
        fragment: Some(
            "#version 330
uniform vec4 added;
layout(location = 0) out vec4 colour;
void main() { colour = vec4(1.0) - added; }",
        ),
        ..Sources::default()
    });
    gl.vertices(&[(&empty, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    let constants = ConstantBuffer {
        buffer: Some(&empty),
        buffer_offset: 0,
        buffer_size: 16,
        user_buffer: None,
    };
    gl.context
        .set_constant_buffer(S::MESA_SHADER_FRAGMENT, 0, Some(&constants));
    super::settings::square(gl);
    assert_eq!(gl.texels(&target, 0, 0, 4), [255; 64]);
    gl.ok();
}

/// Draws that read what the driver copies for them each time, a texture seen in another format and a buffer's texels, read
/// what is there at each draw, one draw after another into the same target.
fn draws_in_a_row_each_read_a_copy_of_their_own<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.texture(
        PIPE_TEXTURE_2D,
        PIPE_FORMAT_R32G32B32A32_UINT,
        [SIDE, SIDE, 1],
        1,
        0,
    );
    let fragment = S::MESA_SHADER_FRAGMENT;
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    let words = [1u32, 2, 3, 4];
    let bytes = words.map(u32::to_le_bytes).concat();
    let texture = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R8G8B8A8_UNORM, [4, 1, 1], 1, 0);
    let buffer = gl.buffer(&bytes);
    let seen = (PIPE_TEXTURE_2D, PIPE_FORMAT_R32_UINT);
    let of_texture = view_of(gl, &texture, seen, [0, 0], [0, 0], PLAIN);
    let of_buffer = buffer_view(gl, &buffer, PIPE_FORMAT_R32_UINT, 0, 16);
    for (view, kind) in [(&of_texture, "usampler2D"), (&of_buffer, "usamplerBuffer")] {
        let (at, level) = match kind {
            "usampler2D" => ("ivec2(int(pixel.y), 0)", ", 0"),
            _ => ("int(pixel.y)", ""),
        };
        over(
            gl,
            "0.0",
            &format!(
                "#version 330
in vec2 pixel;
uniform {kind} one;
layout(location = 0) out uvec4 colour;
void main() {{ colour = uvec4(texelFetch(one, {at}{level}).x, 0u, 0u, 1u); }}"
            ),
        );
        gl.framebuffer(&[&target], None);
        gl.context
            .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
        gl.context
            .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(view)]));
        gl.write(&texture, 0, [0, 0, 0, 4, 1, 1], &bytes, 16);
        gl.raster(true);
        // The left column, then after a write the right one.
        for x in [0, 3] {
            let column = ScissorState {
                minx: x,
                miny: 0,
                maxx: x + 1,
                maxy: 4,
            };
            gl.context.set_scissor_states(0, &[column]);
            square(gl);
            square(gl);
            let more = words.map(|w| (w + 10).to_le_bytes()).concat();
            gl.write(&texture, 0, [0, 0, 0, 4, 1, 1], &more, 16);
            gl.context.buffer_subdata(&buffer, write_flag(0), 0, &more);
        }
        let got = gl.texels(&target, 0, 0, 16);
        for (y, word) in words.into_iter().enumerate() {
            for (x, more) in [(0, 0), (3, 10)] {
                let texel = &got[16 * (4 * y + x)..][..4];
                assert_eq!(texel, (word + more).to_le_bytes(), "{kind} ({x}, {y})");
            }
        }
        gl.context.buffer_subdata(&buffer, write_flag(0), 0, &bytes);
        gl.raster(false);
    }
    gl.ok();
}

/// A view of `size` bytes of `buffer` from `offset` as texels of `format`.
fn buffer_view<B: HostWindows>(
    gl: &Gl<B>,
    buffer: &Held<B>,
    format: u32,
    offset: u32,
    size: u32,
) -> Arc<<Driver<B> as Gallium>::SamplerView> {
    let template = SamplerViewTemplate {
        format: values::Format(format),
        astc_decode_format: 0,
        is_tex2d_from_buf: false,
        target: values::TextureTarget(PIPE_BUFFER),
        swizzle_r: values::Swizzle(0),
        swizzle_g: values::Swizzle(1),
        swizzle_b: values::Swizzle(2),
        swizzle_a: values::Swizzle(3),
        u: wcontainers_gallium::SamplerViewU {
            tex: wcontainers_gallium::SamplerViewUTex {
                first_layer: 0,
                last_layer: 0,
                first_level: 0,
                last_level: 0,
                min_lod_clamp: 0.0,
            },
            buf: wcontainers_gallium::SamplerViewUBuf { offset, size },
            tex2d_from_buf: Tex2dFromBuf {
                offset: 0,
                row_stride: 0,
                width: 0,
                height: 0,
            },
        },
    };
    let made = gl.context.create_sampler_view(buffer, &template);
    Arc::new(made.expect("a view"))
}

/// A buffer read as texels is read whole, past the width of the texture the driver keeps it in and to its last element, from
/// where the view starts; past the last there is nothing, though the buffer goes on.
fn a_buffer_texture_longer_than_a_row_gives_every_element<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R32_UINT, [SIDE, SIDE, 1], 1, 0);
    gl.framebuffer(&[&target], None);
    let words: Vec<u32> = (0..9000).map(|n| 7 * n + 1).collect();
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    let buffer = gl.buffer(&bytes);
    over(
        gl,
        "0.0",
        "#version 330
in vec2 pixel;
uniform usamplerBuffer one;
layout(std140) uniform Places { ivec4 at[4]; };
layout(location = 0) out uint colour;
void main() { colour = texelFetch(one, at[int(pixel.y)][int(pixel.x)]).x; }",
    );
    let fragment = S::MESA_SHADER_FRAGMENT;
    // Rows of 2048 elements: from element 100 on, of two whole rows and a part, of one row less an element, and of whole rows.
    let (one, four) = (PIPE_FORMAT_R32_UINT, PIPE_FORMAT_R32G32B32A32_UINT);
    for (format, words_each, first, count) in [
        (one, 1, 100, 5000),
        (one, 1, 3, 2047),
        // Rows of elements of another size.
        (four, 4, 5, 2200),
        (one, 1, 8, 4096),
        (one, 1, 0, 1),
    ] {
        let size = 4 * words_each;
        let view = buffer_view(gl, &buffer, format, size * first, size * count);
        gl.context
            .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&view)]));
        let places: Vec<u32> = [
            0, 1, 2046, 2047, 2048, 2049, 4094, 4095, 4096, 4097, 4998, 4999,
        ]
        .into_iter()
        .map(|n: u32| n.min(count - 1))
        .chain([count - 1, count, count + 1, u32::MAX])
        .collect();
        let bytes: Vec<u8> = places.iter().flat_map(|p| p.to_le_bytes()).collect();
        for slot in [0, 1] {
            let held = ConstantBuffer {
                buffer: None,
                buffer_offset: 0,
                buffer_size: 64,
                user_buffer: Some(&bytes),
            };
            gl.context.set_constant_buffer(fragment, slot, Some(&held));
        }
        square(gl);
        let want = places.iter().map(|&p| match p < count {
            true => words[(words_each * (first + p)) as usize],
            false => 0,
        });
        let want: Vec<u8> = want.flat_map(u32::to_le_bytes).collect();
        assert_eq!(gl.texels(&target, 0, 0, 4), want, "{count} from {first}");
    }
    gl.ok();
}

/// Maps for writing, and writes of buffers, leave the pass open; a map for reading, a barrier and a flush end it. The passes
/// are counted by a depth target larger than the colour's, which the device fits to it at each.
fn the_pass_goes_on_across_what_needs_no_other<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    let depth = gl.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_Z32_FLOAT, [8, 8, 1], 1, 0);
    gl.framebuffer(&[&target], Some(&depth));
    over(gl, "0.0", WHITE);
    let (buffer, texture) = (gl.buffer(&[1; 64]), gl.target());
    let bytes = pipe_box([0, 0, 0, 64, 1, 1]);
    let texels = pipe_box([0, 0, 0, 4, 4, 1]);
    let passes = || {
        let mut backend = gl.driver.shared.backend();
        backend.slow_paths().counts[SlowPath::AttachmentsFitted as usize]
    };
    type Between<'a> = &'a dyn Fn();
    let read = values::MapFlags(PIPE_MAP_READ);
    let of_buffer = |flags| {
        let mapped = gl.context.buffer_map(&buffer, 0, flags, &bytes);
        let mapped = mapped.expect("a map");
        gl.context.buffer_unmap(mapped.mapping, &mapped.bytes);
    };
    let of_texture = |flags| {
        let mapped = gl
            .context
            .helper_transfer_map(&texture, 0, flags, &texels)
            .expect("a map");
        mapped.mapping
    };
    let cases: [(&str, u64, Between<'_>); 9] = [
        ("nothing", 0, &|| {}),
        ("a buffer written through a map", 0, &|| {
            of_buffer(write_flag(0))
        }),
        ("a buffer's bytes written", 0, &|| {
            gl.context
                .buffer_subdata(&buffer, write_flag(0), 0, &[5; 4]);
        }),
        ("a texture mapped for writing", 0, &|| {
            drop(of_texture(write_flag(PIPE_MAP_FLUSH_EXPLICIT)));
        }),
        ("a buffer read", 1, &|| of_buffer(read)),
        ("a texture read", 1, &|| drop(of_texture(read))),
        ("a texture written through a map", 1, &|| {
            let mapped = of_texture(write_flag(0));
            gl.context.helper_transfer_unmap(mapped, &[3; 64]);
        }),
        ("a barrier", 1, &|| gl.context.memory_barrier(0)),
        ("a flush", 1, &|| {
            drop(gl.context.flush(values::FlushFlags(0)));
        }),
    ];
    for (what, more, between) in cases {
        gl.context.texture_barrier(0);
        let before = passes();
        square(gl);
        between();
        square(gl);
        assert_eq!(passes() - before, 1 + more, "{what}");
    }
    gl.ok();
}

/// A new context blends by a constant of nothing, compares a stencil with nothing and draws no patch; a second viewport or
/// scissor, set by itself or after the first, changes nothing of the first.
fn a_context_starts_with_nothing_set<B: HostWindows>(gl: &Gl<B>) {
    let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let depth = gl.texture(PIPE_TEXTURE_2D, both, [SIDE, SIDE, 1], 1, 0);
    let stencils: Vec<u8> = (0..16u32)
        .flat_map(|n| [0u32, n % 2].map(u32::to_le_bytes).concat())
        .collect();
    gl.write(&depth, 0, [0, 0, 0, SIDE, SIDE, 1], &stencils, 32);
    let target = gl.target();
    filled(gl, &target, [100; 4]);
    gl.framebuffer(&[&target], Some(&depth));
    over(gl, "0.0", WHITE);
    let constant = values::Blendfactor(PIPE_BLENDFACTOR_CONST_COLOR);
    gl.blend_of(|state| {
        for rt in &mut state.rt {
            rt.blend_enable = 1;
            (rt.rgb_src_factor, rt.alpha_src_factor) = (constant, constant);
            rt.rgb_dst_factor = values::Blendfactor(PIPE_BLENDFACTOR_ONE);
        }
    });
    // Where the stencil is the reference, the target's white is weighed by the constant and added.
    gl.depth_stencil(None, Some(PIPE_FUNC_EQUAL));
    square(gl);
    assert_eq!(
        gl.texels(&target, 0, 0, 4),
        [100; 64],
        "a constant of nothing"
    );
    gl.blend(0xf, false);
    let first = ScissorState {
        minx: 0,
        miny: 0,
        maxx: 4,
        maxy: 2,
    };
    let second = ScissorState {
        minx: 0,
        miny: 0,
        maxx: 1,
        maxy: 1,
    };
    gl.raster(true);
    gl.context.set_scissor_states(0, &[first, second]);
    gl.context.set_scissor_states(1, &[second, second]);
    let viewport = ViewportState {
        scale: [0.5, 0.5, 0.5],
        translate: [0.5, 0.5, 0.5],
        swizzle_x: values::ViewportSwizzle(0),
        swizzle_y: values::ViewportSwizzle(2),
        swizzle_z: values::ViewportSwizzle(4),
        swizzle_w: values::ViewportSwizzle(6),
    };
    let whole = ViewportState {
        scale: [2.0, 2.0, 0.5],
        translate: [2.0, 2.0, 0.5],
        ..viewport
    };
    gl.context.set_viewport_states(0, &[whole, viewport]);
    gl.context.set_viewport_states(1, &[viewport]);
    square(gl);
    let (even, odd) = ([255; 4], [100; 4]);
    let want = [even, odd].concat().repeat(4).into_iter();
    let want: Vec<u8> = want.chain([100; 32]).collect();
    assert_eq!(gl.texels(&target, 0, 0, 4), want, "a stencil of nothing");
    gl.ok();
}

/// An output of fewer channels than its target, or of another kind of number, fills the rest with zeros and the last with one
/// and hands its bits on; one of two outputs is fitted apart from the other.
fn a_programs_outputs_fill_the_targets_channels<B: HostWindows>(gl: &Gl<B>) {
    let [float, sint, uint] = [
        PIPE_FORMAT_R32G32B32A32_FLOAT,
        PIPE_FORMAT_R32G32B32A32_SINT,
        PIPE_FORMAT_R32G32B32A32_UINT,
    ];
    let one = 1.0f32.to_bits();
    let half = 0.5f32.to_bits();
    let minus = (-3i32).cast_unsigned();
    // The type written, its value, the target, and its texel's words.
    for (kind, value, format, want) in [
        ("float", "0.5", float, [half, 0, 0, one]),
        ("vec2", "vec2(0.5, 1.0)", float, [half, one, 0, one]),
        ("vec3", "vec3(0.5, 1.0, 0.5)", float, [half, one, half, one]),
        ("vec4", "vec4(0.5)", float, [half; 4]),
        ("int", "-3", sint, [minus, 0, 0, 1]),
        ("ivec3", "ivec3(-3, 4, 5)", sint, [minus, 4, 5, 1]),
        ("ivec4", "ivec4(-3, 4, 5, 6)", sint, [minus, 4, 5, 6]),
        ("uint", "7u", uint, [7, 0, 0, 1]),
        ("uvec2", "uvec2(7u, 8u)", uint, [7, 8, 0, 1]),
        ("uvec4", "uvec4(7u, 8u, 9u, 10u)", uint, [7, 8, 9, 10]),
        (
            "vec4",
            "vec4(0.5, 1.0, 0.5, 1.0)",
            uint,
            [half, one, half, one],
        ),
        ("vec2", "vec2(0.5, 1.0)", sint, [half, one, 0, 1]),
        ("uvec4", "uvec4(7u, 8u, 9u, 10u)", sint, [7, 8, 9, 10]),
        ("ivec4", "ivec4(-3, 4, 5, 6)", uint, [minus, 4, 5, 6]),
    ] {
        let made = |format| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 0);
        let (first, second) = (made(format), made(uint));
        let texel: Vec<u8> = want.iter().flat_map(|w: &u32| w.to_le_bytes()).collect();
        let what = format!("{kind} into {format}");
        gl.framebuffer(&[&first], None);
        over(
            gl,
            "0.0",
            &format!(
                "#version 330
layout(location = 0) out {kind} colour;
void main() {{ colour = {value}; }}"
            ),
        );
        square(gl);
        assert_eq!(gl.texels(&first, 0, 0, 16), texel.repeat(16), "{what}");
        // Beside another, given first, and after an early return.
        gl.framebuffer(&[&second, &first], None);
        over(
            gl,
            "0.0",
            &format!(
                "#version 330
in vec2 pixel;
layout(location = 1) out {kind} colour;
layout(location = 0) out uvec4 other;
void main() {{
    colour = {value};
    other = uvec4(1u, 2u, 3u, 4u);
    if (pixel.x < 2.0) return;
    other = uvec4(5u, 6u, 7u, 8u);
}}"
            ),
        );
        square(gl);
        assert_eq!(
            gl.texels(&first, 0, 0, 16),
            texel.repeat(16),
            "{what}, second"
        );
        let row = [[1u32, 2, 3, 4], [1, 2, 3, 4], [5, 6, 7, 8], [5, 6, 7, 8]].concat();
        let row: Vec<u8> = row.into_iter().flat_map(u32::to_le_bytes).collect();
        assert_eq!(
            gl.texels(&second, 0, 0, 16),
            row.repeat(4),
            "{what}, beside"
        );
    }
    gl.ok();
}

/// A framebuffer of no attachment is as wide, as high and of as many samples as it says, and one of a colour or a depth target
/// alone of as many as that has: the samples a draw covers, but for those its mask leaves out.
fn a_framebuffer_of_no_attachment_counts_its_samples<B: HostWindows>(gl: &Gl<B>) {
    let none = |width, height, samples| {
        let surface = || Surface {
            reference: Reference { count: 0 },
            format: values::Format(0),
            nr_samples: 0,
            first_layer: 0,
            last_layer: 0,
            level: 0,
            texture: None,
        };
        gl.context.set_framebuffer_state(&FramebufferState {
            width,
            height,
            layers: 0,
            samples,
            nr_cbufs: 0,
            pls_enabled: false,
            downscale_cbufs: false,
            _pad: 0,
            viewmask: 0,
            cbufs: std::array::from_fn(|_| surface()),
            zsbuf: surface(),
            resolve: None,
        });
    };
    let samples = |mask| {
        gl.context.set_sample_mask(mask);
        gl.counted(Q::PIPE_QUERY_OCCLUSION_COUNTER, || square(gl))
    };
    over(gl, "0.0", WHITE);
    // The viewport is of four by four.
    for (width, height, count, each) in [(3, 2, 0, 1), (4, 1, 1, 1), (2, 3, 4, 4), (9, 9, 4, 4)] {
        none(width, height, count);
        let pixels = u64::from(width.min(4) * height.min(4));
        assert_eq!(
            samples(u32::MAX),
            pixels * each,
            "{width} by {height}, {count}"
        );
        let kept = if each == 4 { 2 } else { 1 };
        assert_eq!(
            samples(0b0101),
            pixels * kept,
            "{width} by {height}, masked"
        );
    }
    let of = |format, samples| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
    let colour = of(PIPE_FORMAT_R8G8B8A8_UNORM, 4);
    let depth = of(PIPE_FORMAT_Z32_FLOAT, 4);
    let plain = of(PIPE_FORMAT_Z32_FLOAT, 0);
    for (colours, depth, want) in [
        (vec![&colour], None, 32),
        (vec![], Some(&depth), 32),
        (vec![], Some(&plain), 16),
    ] {
        gl.framebuffer(&colours, depth);
        // A mask says nothing of pixels of one sample.
        assert_eq!([0b0110, 0b0101].map(samples), [want; 2]);
    }
    gl.context.set_sample_mask(u32::MAX);
    gl.ok();
}

/// Two images of the same texels changed at once are one: each sees the other's changes, and both stay; an image of another
/// layer beside them is its own.
fn images_of_the_same_texels_are_one<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R32_UINT;
    let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, [4, 4, 3], 2, format);
    template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
    let held = gl.driver.resource_create(&template).expect("a texture");
    let held = Arc::new(held);
    for layer in 0..3 {
        let texels = [100u32 * layer; 4].map(u32::to_le_bytes).concat();
        gl.write(&held, 1, [0, 0, layer, 2, 2, 1], &texels, 8);
    }
    gl.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 4) in;
layout(r32ui, binding = 0) uniform uimage2D one;
layout(r32ui, binding = 1) uniform uimage2D same;
layout(r32ui, binding = 2) uniform uimage2D other;
layout(r32ui, binding = 3) uniform uimage2D again;
void main() {
    imageAtomicAdd(other, ivec2(0, 1), 1000u);
    imageAtomicAdd(one, ivec2(0, 1), 1u);
    imageAtomicAdd(same, ivec2(0, 1), 10u);
    imageAtomicAdd(again, ivec2(0, 1), 5000u);
}",
        ),
        ..Sources::default()
    });
    let of = |layer, access: u32| ImageView {
        shader_access: access as u16,
        ..image(&held, format, (layer, 1), [0, 0])
    };
    let both = PIPE_IMAGE_ACCESS_READ | PIPE_IMAGE_ACCESS_WRITE;
    let stage = S::MESA_SHADER_COMPUTE;
    // The texels of the first between two others', then the second's, which are those of the first or of the last before.
    let images = [of(1, both), of(1, both), of(2, both), of(2, both)];
    gl.context.set_shader_images(stage, 0, 4, 0, Some(&images));
    gl.context.launch_grid(&GridInfo {
        variable_shared_mem: 0,
        work_dim: 1,
        block: [4, 1, 1],
        last_block: [0; 3],
        grid: [1; 3],
        grid_base: [0; 3],
        indirect: None,
        indirect_offset: 0,
        indirect_stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        indirect_draw_count: None,
    });
    for (layer, changed) in [(0, 0), (1, 44), (2, 24000)] {
        let mut want = [100 * layer; 4];
        want[2] += changed;
        let want = want.map(u32::to_le_bytes).concat();
        assert_eq!(gl.texels(&held, 1, layer, 4), want, "layer {layer}");
    }
    gl.ok();
}

/// An image a program only reads, of texels it writes through another, gives them as they were, in its texture's format and
/// another, whether their layers are the same or some of them; what is written stays, and the texels are read as written after.
fn an_image_read_beside_one_written_gives_what_was_there<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    for own in [word, PIPE_FORMAT_R8G8B8A8_UNORM] {
        let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, [2, 2, 4], 1, own);
        template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
        let held = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        for layer in 0..4 {
            let texels = [10 * layer + 1; 4].map(u32::to_le_bytes).concat();
            gl.write(&held, 0, [0, 0, layer, 2, 2, 1], &texels, 8);
        }
        gl.program(&Sources {
            compute: Some(
                "#version 430
layout(local_size_x = 2, local_size_y = 2) in;
layout(r32ui, binding = 0) writeonly uniform uimage2D spare;
layout(r32ui, binding = 1) writeonly uniform uimage2D written;
layout(r32ui, binding = 2) readonly uniform uimage2DArray seen;
void main() {
    ivec2 at = ivec2(gl_GlobalInvocationID.xy);
    uint all = imageLoad(seen, ivec3(at, 0)).x + imageLoad(seen, ivec3(at, 1)).x;
    imageStore(spare, at, uvec4(5u));
    imageStore(written, at, uvec4(all + 100u));
}",
            ),
            ..Sources::default()
        });
        let stage = S::MESA_SHADER_COMPUTE;
        let written = ImageView {
            shader_access: PIPE_IMAGE_ACCESS_WRITE as u16,
            ..image(&held, word, (2, 0), [0, 0])
        };
        let spare = gl.target();
        let spare_of = ImageView {
            shader_access: PIPE_IMAGE_ACCESS_WRITE as u16,
            ..image(&spare, word, (0, 0), [0, 0])
        };
        let seen = ImageView {
            shader_access: PIPE_IMAGE_ACCESS_READ as u16,
            u: ImageViewU {
                tex: ImageViewUTex {
                    first_layer: 1,
                    last_layer: 2,
                    level: 0,
                    single_layer_view: false,
                    is_2d_view_of_3d: false,
                },
                ..written.u
            },
            ..image(&held, word, (1, 0), [0, 0])
        };
        gl.context
            .set_shader_images(stage, 0, 3, 0, Some(&[spare_of, written, seen]));
        let group = GridInfo {
            variable_shared_mem: 0,
            work_dim: 1,
            block: [2, 2, 1],
            last_block: [0; 3],
            grid: [1; 3],
            grid_base: [0; 3],
            indirect: None,
            indirect_offset: 0,
            indirect_stride: 0,
            draw_count: 0,
            indirect_draw_count_offset: 0,
            indirect_draw_count: None,
        };
        // Layers 1 and 2 hold 11 and 21; after the first run the second holds 132.
        for want in [132u32, 243] {
            gl.context.launch_grid(&group);
            for (layer, held_there) in [(0, 1), (1, 11), (2, want), (3, 31)] {
                let texels = [held_there; 4].map(u32::to_le_bytes).concat();
                assert_eq!(
                    gl.texels(&held, 0, layer, 4),
                    texels,
                    "{own}, layer {layer}"
                );
            }
        }
    }
    gl.ok();
}

/// Two images of a program, each seen in another format than its texture's, each hold what was stored in it.
fn two_images_written_through_copies_each_hold_their_own<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let made = [(); 2].map(|()| {
        let bytes = PIPE_FORMAT_R8G8B8A8_UNORM;
        let mut template = template_of(PIPE_TEXTURE_2D, [2, 1, 1], 1, bytes);
        template.bind = PIPE_BIND_SHADER_IMAGE;
        let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        gl.write(&made, 0, [0, 0, 0, 2, 1, 1], &[9; 8], 8);
        made
    });
    gl.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) writeonly uniform uimage2D first;
layout(r32ui, binding = 1) writeonly uniform uimage2D second;
void main() {
    imageStore(first, ivec2(0), uvec4(0x04030201u));
    imageStore(second, ivec2(1, 0), uvec4(0x14131211u));
}",
        ),
        ..Sources::default()
    });
    let stage = S::MESA_SHADER_COMPUTE;
    let images = [0, 1].map(|n: usize| ImageView {
        shader_access: PIPE_IMAGE_ACCESS_WRITE as u16,
        ..image(&made[n], word, (0, 0), [0, 0])
    });
    gl.context.set_shader_images(stage, 0, 2, 0, Some(&images));
    gl.context.launch_grid(&GridInfo {
        variable_shared_mem: 0,
        work_dim: 1,
        block: [1; 3],
        last_block: [0; 3],
        grid: [1; 3],
        grid_base: [0; 3],
        indirect: None,
        indirect_offset: 0,
        indirect_stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        indirect_draw_count: None,
    });
    assert_eq!(gl.texels(&made[0], 0, 0, 4), [1, 2, 3, 4, 9, 9, 9, 9]);
    assert_eq!(gl.texels(&made[1], 0, 0, 4), [9, 9, 9, 9, 17, 18, 19, 20]);
    gl.context.set_shader_images(stage, 0, 0, 2, None);
    gl.ok();
}

/// A stage reads an image that another stage of the same draw writes elsewhere in, whichever of the two comes first.
fn an_image_one_stage_reads_and_another_writes_is_both<B: HostWindows>(gl: &Gl<B>) {
    let features = gl.driver.shared.caps.features;
    if !features.contains(Features::FRAGMENT_STORAGE_WRITE) {
        return;
    }
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    // Of a format a device changes in place, and of one it only reads or only writes.
    for (format, name, stored) in [
        (PIPE_FORMAT_R32_UINT, "r32ui", [7, 0, 0, 0]),
        (PIPE_FORMAT_R8G8B8A8_UINT, "rgba8ui", [7; 4]),
    ] {
        read_beside_written(gl, &target, (format, name), stored);
    }
    gl.ok();
}

/// Draws into `target` with one stage reading texel 1 of an image of `format` and the other writing its texel 0, which then holds
/// `written`.
fn read_beside_written<B: HostWindows>(
    gl: &Gl<B>,
    target: &Held<B>,
    (format, name): (u32, &str),
    written: [u8; 4],
) {
    let mut template = template_of(PIPE_TEXTURE_2D, [2, 1, 1], 1, format);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let held = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    let [reads, writes] = ["readonly", "writeonly"]
        .map(|access| format!("layout({name}, binding = 0) {access} uniform uimage2D held;"));
    let [reads, writes] = [&reads, &writes];
    let (load, store) = (
        "float(imageLoad(held, ivec2(1, 0)).x) / 255.0",
        "imageStore(held, ivec2(0), uvec4(7u));",
    );
    let stages = [S::MESA_SHADER_VERTEX, S::MESA_SHADER_FRAGMENT];
    for early in [true, false] {
        let (own, into) = if early {
            (reads, writes)
        } else {
            (writes, reads)
        };
        let (red, stored) = if early { (load, "") } else { ("0.0", store) };
        let vertex = format!(
            "#version 430
{own}
flat out float red;
void main() {{
    red = {red};
    {stored}
    gl_Position = vec4(gl_VertexID == 1 ? 3.0 : -1.0, gl_VertexID == 2 ? 3.0 : -1.0, 0.0, 1.0);
}}"
        );
        let (more, stored) = if early { ("red", store) } else { (load, "") };
        let fragment = format!(
            "#version 430
{into}
flat in float red;
layout(location = 0) out vec4 colour;
void main() {{ {stored} colour = vec4({more} + red * 0.0, 0.0, 0.0, 1.0); }}"
        );
        gl.write(&held, 0, [0, 0, 0, 2, 1, 1], &[1, 0, 0, 0, 60, 0, 0, 0], 8);
        gl.vertices(&[], &[]);
        gl.program(&Sources {
            vertex: Some(&vertex),
            fragment: Some(&fragment),
            ..Sources::default()
        });
        for (stage, reads) in stages.into_iter().zip([early, !early]) {
            let access = if reads {
                PIPE_IMAGE_ACCESS_READ
            } else {
                PIPE_IMAGE_ACCESS_WRITE
            };
            let view = ImageView {
                shader_access: access as u16,
                ..image(&held, format, (0, 0), [0, 0])
            };
            gl.context.set_shader_images(stage, 0, 1, 0, Some(&[view]));
        }
        gl.draw(&drawn(values::MesaPrim::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
        let want = [60, 0, 0, 255].repeat(16);
        let what = format!("{name}, the vertices read: {early}");
        assert_eq!(gl.texels(target, 0, 0, 4), want, "{what}");
        let want = [written, [60, 0, 0, 0]].concat();
        assert_eq!(gl.texels(&held, 0, 0, 4), want, "{what}");
    }
    for stage in stages {
        gl.context.set_shader_images(stage, 0, 0, 1, None);
    }
    gl.ok();
}

/// An image a draw reads or writes through a copy is copied after the draws before it, whose pass is open until then: one changed
/// at once, one seen in another format, and one of texels the program writes through another. Images of their own at the units
/// before are none of them.
fn an_image_copied_for_a_draw_ends_the_pass_before_it<B: HostWindows>(gl: &Gl<B>) {
    let word = PIPE_FORMAT_R32_UINT;
    let made = |format, first: u8| {
        let mut template = template_of(PIPE_TEXTURE_2D, [4, 4, 1], 1, format);
        template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
        let made = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
        filled(gl, &made, [first, 0, 0, 0]);
        made
    };
    let (read, write) = (PIPE_IMAGE_ACCESS_READ, PIPE_IMAGE_ACCESS_WRITE);
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let fragment = S::MESA_SHADER_FRAGMENT;
    for (what, body, qualifier, format, access, own) in [
        (
            "changed at once",
            "imageAtomicAdd(other, at, 5u)",
            "",
            word,
            read | write,
            false,
        ),
        (
            "another format",
            "imageLoad(other, at).x",
            "readonly",
            PIPE_FORMAT_R8G8B8A8_UNORM,
            read,
            false,
        ),
        (
            "written beside",
            "imageLoad(other, at).x",
            "readonly",
            word,
            read,
            true,
        ),
    ] {
        let (plain, spare, other) = (made(word, 1), made(word, 2), made(format, 40));
        // The program's own numbers of pixels, from the first row the driver tells it of.
        let source = format!(
            "#version 430
in vec2 pixel;
layout(r32ui, binding = 0) writeonly uniform uimage2D plain;
layout(r32ui, binding = 1) writeonly uniform uimage2D spare;
layout(r32ui, binding = 2) {qualifier} uniform uimage2D other;
layout(location = 0) out vec4 colour;
void main() {{
    ivec2 at = ivec2(pixel);
    uint before = {body};
    imageStore(plain, at, uvec4(9u));
    imageStore(spare, at, uvec4(8u));
    colour = vec4(float(before) / 255.0, 0.0, 0.0, 1.0);
}}"
        );
        let of = |texture, access: u32| ImageView {
            shader_access: access as u16,
            ..image(texture, word, (0, 0), [0, 0])
        };
        let seen = if own { &plain } else { &other };
        let images = [of(&plain, write), of(&spare, write), of(seen, access)];
        gl.context
            .set_shader_images(fragment, 0, 3, 0, Some(&images));
        // A draw of the left half alone, and the one that is given the images after it, over the right.
        for (half, program) in [(0, WHITE), (2, source.as_str())] {
            gl.raster(true);
            let scissor = ScissorState {
                minx: half,
                miny: 0,
                maxx: half + 2,
                maxy: 4,
            };
            gl.context.set_scissor_states(0, &[scissor]);
            over(gl, "0.0", program);
            square(gl);
        }
        gl.raster(false);
        let before = if own { 1 } else { 40 };
        let row = [[255; 4], [255; 4], [before, 0, 0, 255], [before, 0, 0, 255]].concat();
        assert_eq!(gl.texels(&target, 0, 0, 4), row.repeat(4), "{what}");
        let row = [[1u32; 2], [9; 2]].concat();
        let row: Vec<u8> = row.into_iter().flat_map(u32::to_le_bytes).collect();
        assert_eq!(gl.texels(&plain, 0, 0, 4), row.repeat(4), "{what}");
        if access & write != 0 {
            let row = [[40u32; 2], [45; 2]].concat();
            let row: Vec<u8> = row.into_iter().flat_map(u32::to_le_bytes).collect();
            assert_eq!(gl.texels(&other, 0, 0, 4), row.repeat(4), "{what}");
        }
    }
    gl.context.set_shader_images(fragment, 0, 0, 3, None);
    gl.ok();
}

/// A fragment program writes an image seen in another format, beside one it only reads of the same texels, and changes another at
/// once, of levels wider than high down to one texel: what it wrote stays, in the texture and not in the target alone.
fn a_fragment_program_writes_images_of_other_formats<B: HostWindows>(gl: &Gl<B>) {
    let features = gl.driver.shared.caps.features;
    if !features.contains(Features::FRAGMENT_STORAGE_WRITE) {
        return;
    }
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    let word = PIPE_FORMAT_R32_UINT;
    let made = |format| {
        let mut template = template_of(PIPE_TEXTURE_2D_ARRAY, [8, 2, 3], 4, format);
        template.bind = PIPE_BIND_SHADER_IMAGE | PIPE_BIND_SAMPLER_VIEW;
        Arc::new(gl.driver.resource_create(&template).expect("a texture"))
    };
    let (bytes, words) = (made(PIPE_FORMAT_R8G8B8A8_UNORM), made(word));
    // A draw before it, whose pass is open.
    over(gl, "0.0", WHITE);
    square(gl);
    over(
        gl,
        "0.0",
        "#version 430
in vec2 pixel;
layout(r32ui, binding = 0) uniform uimage2D written;
layout(r32ui, binding = 1) readonly uniform uimage2D seen;
layout(r32ui, binding = 2) uniform uimage2D counted;
layout(location = 0) out vec4 colour;
void main() {
    ivec2 at = ivec2(pixel) % imageSize(written);
    uint before = imageLoad(seen, at).x;
    imageStore(written, at, uvec4(7u + uint(at.x)));
    imageAtomicAdd(counted, ivec2(0), 1u);
    colour = vec4(float(before) / 255.0, 0.0, 0.0, 1.0);
}",
    );
    let fragment = S::MESA_SHADER_FRAGMENT;
    for (level, w, h) in [(0, 8, 2), (1, 4, 1), (3, 1, 1)] {
        for texture in [&bytes, &words] {
            for layer in 0..3 {
                let texels = [50u32, 0, 0, 0].map(|v| v as u8).repeat((w * h) as usize);
                gl.write(texture, level, [0, 0, layer, w, h, 1], &texels, 4 * w);
            }
        }
        let of = |texture, access: u32| ImageView {
            shader_access: access as u16,
            ..image(texture, word, (1, level), [0, 0])
        };
        let read = PIPE_IMAGE_ACCESS_READ;
        let both = read | PIPE_IMAGE_ACCESS_WRITE;
        let images = [of(&bytes, both), of(&bytes, read), of(&words, both)];
        gl.context
            .set_shader_images(fragment, 0, 3, 0, Some(&images));
        square(gl);
        let row = [50, 0, 0, 255].repeat(16);
        assert_eq!(gl.texels(&target, 0, 0, 4), row, "level {level}");
        for layer in 0..3 {
            let texel = |x: u32, y: u32| match (layer, x < w.min(4), y) {
                (1, true, _) => 7 + x,
                _ => 50,
            };
            let want: Vec<u8> = (0..w * h)
                .flat_map(|n| texel(n % w, n / w).to_le_bytes())
                .collect();
            let got = gl.texels(&bytes, level, layer, 4);
            assert_eq!(got, want, "level {level}, layer {layer}");
            let mut want = [50u32, 0, 0, 0].map(|v| v as u8).repeat((w * h) as usize);
            want[0] = if layer == 1 { 66 } else { 50 };
            assert_eq!(
                gl.texels(&words, level, layer, 4),
                want,
                "changed, level {level}"
            );
        }
    }
    gl.context.set_shader_images(fragment, 0, 0, 3, None);
    gl.ok();
}
