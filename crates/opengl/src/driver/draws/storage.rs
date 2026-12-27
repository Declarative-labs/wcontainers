//! Storage a program reads and writes beside its targets: blocks of a buffer's range, images of a buffer, and texels that many
//! invocations change.

use super::seen::{image, run};
use super::*;
use values::MesaShaderStage as S;

on_each_device! {
    ;
    a_block_of_storage_is_the_range_its_slot_holds
    an_image_of_a_buffer_is_the_range_it_names
    the_least_and_the_largest_of_signed_numbers_are_kept
    the_least_and_the_largest_of_a_blocks_signed_words_are_kept
    a_block_longer_than_its_range_of_storage_keeps_to_it;
    a_block_longer_than_its_range_of_storage_keeps_to_it
}

/// The words of `buffer`.
fn words<B: HostWindows>(gl: &Gl<B>, buffer: &Held<B>) -> Vec<u32> {
    let numbers = super::streamed::numbers(gl, buffer);
    numbers.into_iter().map(f32::to_bits).collect()
}

/// A block of storage is bound as the range of its buffer a slot holds, from its offset and as long, the last word whole where
/// the range or the buffer ends in it: no further than its buffer goes nor longer than a device binds.
fn a_block_of_storage_is_the_range_its_slot_holds<B: HostWindows>(gl: &Gl<B>) {
    let buffers = [70u32, 200].map(|size| gl.buffer(&vec![0; size as usize]));
    let bound = |at: usize, offset, size| ShaderBuffer {
        buffer: Some(&buffers[at]),
        buffer_offset: offset,
        buffer_size: size,
    };
    for (index, of, offset, size, largest, want) in [
        (0u32, 0, 0u32, 64u32, 1000u64, 64u64),
        (3, 1, 8, 13, 1000, 16),
        (3, 0, 8, 62, 1000, 64),
        (3, 1, 64, 4096, 1000, 136),
        (2, 1, 4, 100, 96, 96),
        (1, 1, 400, 16, 1000, 0),
    ] {
        let given = [bound(of, offset, size)];
        gl.context
            .set_shader_buffers(S::MESA_SHADER_FRAGMENT, index, 1, Some(&given), 0);
        let set = gl.context.set.borrow();
        let slots = &set.bound.buffers[Stage::Fragment as usize];
        let what = format!("{size} bytes from {offset} at {index}");
        let got = crate::draw::storage_buffer(slots, index, largest).expect(&what);
        assert!(
            std::ptr::eq(got.buffer, buffers[of].buffer().expect("a buffer")),
            "{what}"
        );
        assert_eq!((got.offset, got.size), (offset.into(), want), "{what}");
        assert!(crate::draw::storage_buffer(slots, 5, largest).is_err());
    }
    gl.ok();
}

/// The same of a block of signed words beside one of none.
fn the_least_and_the_largest_of_a_blocks_signed_words_are_kept<B: HostWindows>(gl: &Gl<B>) {
    let own = super::contexts::beside(gl);
    own.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 4) in;
layout(std430, binding = 0) buffer Held { int held[2]; uint count; };
void main() {
    int n = int(gl_GlobalInvocationID.x) * 3 - 7;
    atomicMin(held[0], n);
    atomicMax(held[1], n);
    atomicAdd(count, 1u);
}",
        ),
        ..Sources::default()
    });
    let group = GridInfo {
        variable_shared_mem: 0,
        work_dim: 1,
        block: [4, 1, 1],
        last_block: [0; 3],
        grid: [2, 1, 1],
        grid_base: [0; 3],
        indirect: None,
        indirect_offset: 0,
        indirect_stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        indirect_draw_count: None,
    };
    // The first run, as the tests' compiler numbers the program's blocks, is refused.
    own.context.launch_grid(&group);
    own.context.set.borrow_mut().programs.blocks_after_images(0);
    let held = own.buffer(&[5i32, -50, 100].map(i32::to_le_bytes).concat());
    let range = [ShaderBuffer {
        buffer: Some(&held),
        buffer_offset: 0,
        buffer_size: 12,
    }];
    let stage = S::MESA_SHADER_COMPUTE;
    own.context
        .set_shader_buffers(stage, 0, 1, Some(&range), 0b1);
    own.context.launch_grid(&group);
    assert_eq!(words(&own, &held), [-7i32 as u32, 14, 108]);
    own.context.set_shader_buffers(stage, 0, 1, None, 0);
    own.context.destroy();
    gl.ok();
}

/// A block of storage longer than the range bound to it, or than what its buffer holds of that, gives the range's words and zeros
/// past them; what is written stays within the range, and all beside it is as it was. A range past its buffer's end, or an image
/// of a buffer that has none of its texels, harms nothing. Draws of such blocks go one after another in the same pass.
fn a_block_longer_than_its_range_of_storage_keeps_to_it<B: HostWindows>(gl: &Gl<B>) {
    let numbers = |first: u32| (first..first + 128).flat_map(u32::to_le_bytes);
    let (from, into) = (
        gl.buffer(&numbers(1).collect::<Vec<_>>()),
        gl.buffer(&[0; 512]),
    );
    let stage = S::MESA_SHADER_COMPUTE;
    let bound = |buffer, offset, size| ShaderBuffer {
        buffer: Some(buffer),
        buffer_offset: offset,
        buffer_size: size,
    };
    let group = GridInfo {
        variable_shared_mem: 0,
        work_dim: 1,
        block: [8, 1, 1],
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
    // The programs are made by a context whose first run of them, as the tests' compiler numbers their blocks, is refused.
    let own = super::contexts::beside(gl);
    for (length, first) in [("8", 30), ("", 0)] {
        own.program(&Sources {
            compute: Some(&format!(
                "#version 430
layout(local_size_x = 8) in;
layout(std430, binding = 0) readonly buffer From {{ uint from[8]; }};
layout(std430, binding = 1) buffer Into {{ uint into[{length}]; }};
// Longer than its buffer, which holds a hundred alone.
layout(std140) uniform Given {{ uvec4 given[4]; }};
void main() {{
    uint i = gl_LocalInvocationIndex;
    uint more = from[i] + given[0].x + given[3].x;
    if ({}) into[i] += more;
}}",
                if length.is_empty() {
                    "i < uint(into.length())"
                } else {
                    "true"
                },
            )),
            ..Sources::default()
        });
        let hundred = own.buffer(&[100u32, 0, 0, 0].map(u32::to_le_bytes).concat());
        // Which slot the block has is Mesa's to say.
        for slot in [0, 1] {
            let given = ConstantBuffer {
                buffer: Some(&hundred),
                buffer_offset: 0,
                buffer_size: 16,
                user_buffer: None,
            };
            own.context.set_constant_buffer(stage, slot, Some(&given));
        }
        own.context.launch_grid(&group);
        let mut set = own.context.set.borrow_mut();
        set.programs.blocks_after_images(first);
        drop(set);
        for (from_range, given, into_range, taken) in [
            ((0u32, 32u32), 8usize, (256u32, 32u32), 8usize),
            ((256, 16), 4, (0, 32), 8),
            ((0, 32), 8, (256, 12), 3),
            ((256, 4), 1, (256, 4), 1),
            ((496, 64), 4, (0, 32), 8),
            ((1024, 32), 0, (256, 32), 8),
            ((0, 32), 8, (1024, 32), 0),
        ] {
            // What starts at no place a device binds at is not told of by the screen.
            if from_range.0 % 256 != 0 {
                continue;
            }
            let usage = values::MapFlags(PIPE_MAP_WRITE);
            let held: Vec<u32> = (0..128).map(|n| 1000 + n).collect();
            let bytes: Vec<u8> = held.iter().flat_map(|w| w.to_le_bytes()).collect();
            own.context.buffer_subdata(&into, usage, 0, 512, &bytes);
            // The block written is the first by Mesa's count.
            let ranges = [
                bound(&into, into_range.0, into_range.1),
                bound(&from, from_range.0, from_range.1),
            ];
            own.context
                .set_shader_buffers(stage, first, 2, Some(&ranges), 0b01);
            own.context.launch_grid(&group);
            let mut want = held;
            for n in 0..taken {
                let read = if n < given {
                    from_range.0 / 4 + n as u32 + 1
                } else {
                    0
                };
                want[into_range.0 as usize / 4 + n] += read + 100;
            }
            let what = format!("[{length}] from {from_range:?} into {into_range:?}");
            assert_eq!(words(&own, &into), want, "{what}");
            let all: Vec<u32> = (1..129).collect();
            assert_eq!(words(&own, &from), all, "{what}");
            let status = own.driver.shared.backend().status();
            assert_eq!(status, DeviceStatus::Ok, "{what}");
        }
    }
    own.context.set_shader_buffers(stage, 0, 32, None, 0);
    // Two draws whose program reads eight words of a range of three, and of one past its buffer's end.
    let target = own.texture(PIPE_TEXTURE_2D, PIPE_FORMAT_R32_UINT, [SIDE, SIDE, 1], 1, 0);
    own.framebuffer(&[&target], None);
    let fragment = S::MESA_SHADER_FRAGMENT;
    super::settings::over(
        &own,
        "0.0",
        "#version 430
in vec2 pixel;
layout(std430, binding = 0) readonly buffer From { uint from[8]; };
layout(location = 0) out uvec4 colour;
void main() { colour = uvec4(from[int(pixel.x) + 4 * (int(pixel.y) % 2)]); }",
    );
    super::settings::square(&own);
    own.context.set.borrow_mut().programs.blocks_after_images(0);
    for (offset, rows) in [(256, [[65u32, 66, 67, 0], [0; 4]]), (1024, [[0; 4]; 2])] {
        let range = [bound(&from, offset, 12)];
        own.context
            .set_shader_buffers(fragment, 0, 1, Some(&range), 0);
        super::settings::square(&own);
        super::settings::square(&own);
        let rows: Vec<u8> = rows
            .concat()
            .into_iter()
            .flat_map(u32::to_le_bytes)
            .collect();
        let got = own.texels(&target, 0, 0, 4);
        assert_eq!(got, rows.repeat(2), "two draws from {offset}");
    }
    own.context.set_shader_buffers(fragment, 0, 1, None, 0);
    // An image of a buffer's end, and of nothing. A block of storage is no texels, and is told of as none.
    let texels = || {
        let counts = own.driver.shared.backend().slow_paths().counts;
        counts[wcontainers_gpu::slow::SlowPath::TexelBufferAsStorage as usize]
    };
    assert_eq!(texels(), 0);
    for (offset, size) in [(512, 0), (16, 0), (1024, 16)] {
        run(
            &own,
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) uniform uimageBuffer p;
void main() { imageStore(p, 0, imageLoad(p, 0) + 1u); }",
            image(&from, PIPE_FORMAT_R32_UINT, (0, 0), [offset, size]),
        );
        let all: Vec<u32> = (1..129).collect();
        assert_eq!(words(&own, &from), all, "an image of {size} from {offset}");
    }
    assert_eq!(texels(), 3);
    let status = own.driver.shared.backend().status();
    assert_eq!(status, DeviceStatus::Ok);
    own.context.destroy();
}

/// An image of a buffer holds the elements of the range it names, of a byte as of a word, from any place, and as many as it says:
/// one past them reads nought and writes nothing.
fn an_image_of_a_buffer_is_the_range_it_names<B: HostWindows>(gl: &Gl<B>) {
    for (format, layout, size, element) in [
        (PIPE_FORMAT_R8_UINT, "r8ui", 1u32, 3u32),
        (PIPE_FORMAT_R16_UINT, "r16ui", 2, 1),
        (PIPE_FORMAT_R32_UINT, "r32ui", 4, 2),
    ] {
        // Bytes 0 on, in a buffer whose last word is not whole where its elements are smaller.
        let bytes: Vec<u8> = (0..300u32).map(|n| (n % 251) as u8).collect();
        let held = gl.buffer(&bytes[..if size == 4 { 296 } else { 298 }]);
        for (offset, count) in [
            (0u32, 5u32),
            (256 + 4 * element * size, 4),
            (296 - 2 * size, 2),
        ] {
            let usage = values::MapFlags(PIPE_MAP_WRITE);
            let size_of_it = held.template.width0;
            gl.context
                .buffer_subdata(&held, usage, 0, size_of_it, &bytes);
            let source = format!(
                "#version 430
layout(local_size_x = 1) in;
layout({layout}, binding = 0) uniform uimageBuffer p;
void main() {{
    int n = int(gl_GlobalInvocationID.x);
    uint past = imageLoad(p, {count}).x;
    uint own = imageLoad(p, n).x;
    imageStore(p, n, uvec4(own + 1u + past + 16u * uint(imageSize(p))));
}}"
            );
            run(
                gl,
                &source,
                image(&held, format, (0, 0), [offset, count * size]),
            );
            let mut want = bytes[..held.template.width0 as usize].to_vec();
            for n in 0..2u32 {
                let at = (offset + n * size) as usize;
                let part = &mut want[at..at + size as usize];
                let mut word = [0u8; 4];
                word[..size as usize].copy_from_slice(part);
                let more = u32::from_le_bytes(word) + 1 + 16 * count;
                part.copy_from_slice(&more.to_le_bytes()[..size as usize]);
            }
            let got: Vec<u8> = words(gl, &held)
                .into_iter()
                .flat_map(u32::to_le_bytes)
                .collect();
            let what = format!("{layout}, {count} from {offset}");
            let whole = want.len() / 4 * 4;
            assert_eq!(got[..whole], want[..whole], "{what}");
            gl.ok();
        }
    }
}

/// The least and the largest of signed numbers that invocations leave in one texel at once are those of their signs, beside texels
/// they add to and unsigned ones.
fn the_least_and_the_largest_of_signed_numbers_are_kept<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R32_SINT;
    let mut template = template_of(PIPE_TEXTURE_2D, [8, 2, 1], 1, format);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let told = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    let words = |w: [i32; 16]| w.map(i32::to_le_bytes).concat();
    let mut held = [9; 16];
    (held[1], held[10], held[11]) = (5, -50, 100);
    gl.write(&told, 0, [0, 0, 0, 8, 2, 1], &words(held), 32);
    // Each of eight invocations, two groups of four, has a number of its own: -7, -4, -1, 2 and so on to 14.
    let source = "#version 430
layout(local_size_x = 4) in;
layout(r32i, binding = 0) uniform iimage2D told;
void main() {
    int n = int(gl_GlobalInvocationID.x) * 3 - 7;
    imageAtomicMin(told, ivec2(1, 0), n);
    imageAtomicMax(told, ivec2(2, 1), n);
    imageAtomicAdd(told, ivec2(3, 1), n);
}";
    run(gl, source, image(&told, format, (0, 0), [0, 0]));
    (held[1], held[10], held[11]) = (-7, 14, 100 + 28);
    assert_eq!(gl.texels(&told, 0, 0, 4), words(held));
    gl.ok();
}
