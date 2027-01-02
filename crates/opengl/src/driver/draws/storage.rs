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
    an_image_unit_with_nothing_bound_has_no_texels
    one_of_a_list_of_images_with_nothing_bound_has_no_texels
    a_texture_at_the_number_of_an_empty_image_unit_is_read
    a_block_with_no_buffer_is_read_as_zeros
    a_list_of_texels_with_no_buffer_has_none
    each_program_is_told_of_by_its_own_way
    each_geometry_program_is_told_of_by_its_own_way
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
        let got = got.expect(&what);
        assert!(
            std::ptr::eq(got.buffer, buffers[of].buffer().expect("a buffer")),
            "{what}"
        );
        assert_eq!((got.offset, got.size), (offset.into(), want), "{what}");
        assert!(matches!(
            crate::draw::storage_buffer(slots, 5, largest),
            Ok(None)
        ));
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
            own.context.buffer_subdata(&into, usage, 0, &bytes);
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
            let held_bytes = &bytes[..held.template.width0 as usize];
            gl.context.buffer_subdata(&held, usage, 0, held_bytes);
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

/// A row of words an image program tells what it found in, each 99 until then.
fn telling<B: HostWindows>(gl: &Gl<B>, words: u32) -> Held<B> {
    let mut template = template_of(PIPE_TEXTURE_2D, [words, 1, 1], 1, PIPE_FORMAT_R32_UINT);
    template.bind = PIPE_BIND_SHADER_IMAGE;
    let told = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
    let bytes = [99u8, 0, 0, 0].repeat(words as usize);
    gl.write(&told, 0, [0, 0, 0, words, 1, 1], &bytes, 4 * words);
    told
}

/// An image unit with no image bound is of no texels, whatever the program does with it: a load gives zeros, a store and an atomic
/// operation change nothing, the operation gives zero, and it measures nothing (OpenGL 4.6, 8.26: an access where no texture is
/// bound to the unit is invalid).
fn an_image_unit_with_nothing_bound_has_no_texels<B: HostWindows>(gl: &Gl<B>) {
    let told = telling(gl, 13);
    gl.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) uniform uimage2D told;
layout(r32f, binding = 1) uniform image2D plain;
layout(r32ui, binding = 2) uniform uimage3D counted;
layout(r32i, binding = 3) uniform iimageBuffer buffered;
layout(r32i, binding = 4) uniform iimageBuffer summed;
layout(binding = 5) writeonly uniform image2DArray blind;
void tell(int at, uint found) { imageStore(told, ivec2(at, 0), uvec4(found + 1u)); }
void main() {
    imageStore(plain, ivec2(0), vec4(5.0));
    imageStore(counted, ivec3(0), uvec4(5u));
    imageStore(buffered, 0, ivec4(5));
    imageStore(blind, ivec3(0), vec4(5.0));
    memoryBarrierImage();
    tell(0, uint(imageLoad(plain, ivec2(0)).x));
    tell(1, uint(imageSize(plain).x + imageSize(plain).y));
    tell(2, imageLoad(counted, ivec3(0)).x);
    tell(3, imageAtomicAdd(counted, ivec3(0), 7u));
    tell(4, imageAtomicAdd(counted, ivec3(0), 7u));
    ivec3 size = imageSize(counted);
    tell(5, uint(size.x + size.y + size.z));
    tell(6, uint(imageLoad(buffered, 0).x));
    tell(7, uint(imageSize(buffered)));
    tell(8, uint(imageAtomicMax(summed, 0, 9)));
    tell(9, uint(imageAtomicCompSwap(summed, 0, 0, 3)));
    tell(10, uint(imageLoad(summed, 0).x + imageSize(summed)));
    size = imageSize(blind);
    tell(11, uint(size.x + size.y + size.z));
}",
        ),
        ..Sources::default()
    });
    let own = || image(&told, PIPE_FORMAT_R32_UINT, (0, 0), [0, 0]);
    let none = || ImageView {
        resource: None,
        ..own()
    };
    let units = [own(), none(), none(), none(), none(), none()];
    let stage = S::MESA_SHADER_COMPUTE;
    gl.context.set_shader_images(stage, 0, 6, 0, Some(&units));
    super::kept::dispatched(gl);
    let mut want = [1u32; 13];
    want[12] = 99;
    let want: Vec<u8> = want.iter().flat_map(|w| w.to_le_bytes()).collect();
    assert_eq!(gl.texels(&told, 0, 0, 4), want);
    gl.context.set_shader_images(stage, 0, 0, 6, None);
    gl.ok();
}

/// A texture a program reads at the number of an image unit that has nothing bound is read as itself, beside that unit's zeros:
/// the empty unit takes no binding of another kind with it.
fn a_texture_at_the_number_of_an_empty_image_unit_is_read<B: HostWindows>(gl: &Gl<B>) {
    let told = telling(gl, 2);
    gl.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 1) in;
layout(r32f, binding = 0) uniform image2D none;
layout(r32ui, binding = 1) uniform uimage2D told;
uniform usampler2D picture;
void main() {
    imageStore(told, ivec2(0, 0), uvec4(texelFetch(picture, ivec2(0), 0).x));
    imageStore(told, ivec2(1, 0), uvec4(uint(imageLoad(none, ivec2(0)).x) + 1u));
}",
        ),
        ..Sources::default()
    });
    let stage = S::MESA_SHADER_COMPUTE;
    let own = image(&told, PIPE_FORMAT_R32_UINT, (0, 0), [0, 0]);
    let none = ImageView {
        resource: None,
        ..image(&told, PIPE_FORMAT_R32_UINT, (0, 0), [0, 0])
    };
    gl.context
        .set_shader_images(stage, 0, 2, 0, Some(&[none, own]));
    let word = PIPE_FORMAT_R32_UINT;
    let picture = gl.texture(PIPE_TEXTURE_2D, word, [1, 1, 1], 1, 0);
    gl.write(&picture, 0, [0, 0, 0, 1, 1, 1], &77u32.to_le_bytes(), 4);
    let kind = (PIPE_TEXTURE_2D, word);
    let view = super::stages::view_of(gl, &picture, kind, [0, 0], [0, 0], super::stages::PLAIN);
    let plain = super::stages::plain_sampler();
    let sampler = gl.context.create_sampler_state(&plain).expect("a sampler");
    gl.context.bind_sampler_states(stage, 0, &[Some(&sampler)]);
    gl.context
        .set_sampler_views(stage, 0, 1, 0, Some(&[Some(&view)]));
    super::kept::dispatched(gl);
    let want: Vec<u8> = [77u32, 1].iter().flat_map(|w| w.to_le_bytes()).collect();
    assert_eq!(gl.texels(&told, 0, 0, 4), want);
    gl.context.set_sampler_views(stage, 0, 0, 1, None);
    gl.context.set_shader_images(stage, 0, 0, 2, None);
    gl.ok();
}

/// Of a list of images a program picks from as it runs, a unit with nothing bound has no texels, whichever of them it is, and each
/// of the others is loaded, stored to and measured as itself.
fn one_of_a_list_of_images_with_nothing_bound_has_no_texels<B: HostWindows>(gl: &Gl<B>) {
    gl.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 1) in;
layout(r32ui, binding = 0) uniform uimage2D told;
layout(r32f, binding = 1) uniform image2D list[4];
void main() {
    // Which are picked the compiler cannot know.
    int first = int(imageLoad(told, ivec2(0)).x) - 99;
    for (int n = 0; n < 4; n++) {
        int k = first + n;
        float held = imageLoad(list[k], ivec2(0)).x;
        imageStore(list[k], ivec2(1, 0), vec4(held + 1.0));
        memoryBarrierImage();
        ivec2 size = imageSize(list[k]);
        imageStore(told, ivec2(3 * n, 0), uvec4(uint(held)));
        imageStore(told, ivec2(3 * n + 1, 0), uvec4(uint(imageLoad(list[k], ivec2(1, 0)).x)));
        imageStore(told, ivec2(3 * n + 2, 0), uvec4(uint(size.x * 10 + size.y)));
    }
}",
        ),
        ..Sources::default()
    });
    let stage = S::MESA_SHADER_COMPUTE;
    let number = PIPE_FORMAT_R32_FLOAT;
    for bound in [0b1111u32, 0b1110, 0b1101, 0b1011, 0b0111, 0b0001, 0b1000, 0] {
        let told = telling(gl, 12);
        let held = |n: u32| 10.0 * n as f32 + 7.0;
        let list: Vec<_> = (0..4)
            .map(|n| {
                let mut template = template_of(PIPE_TEXTURE_2D, [2, 1, 1], 1, number);
                template.bind = PIPE_BIND_SHADER_IMAGE;
                let one = Arc::new(gl.driver.resource_create(&template).expect("a texture"));
                gl.write(&one, 0, [0, 0, 0, 2, 1, 1], &floats(&[held(n), 3.0]), 8);
                one
            })
            .collect();
        let mut units = vec![image(&told, PIPE_FORMAT_R32_UINT, (0, 0), [0, 0])];
        units.extend((0..4).map(|n| {
            let view = image(&list[n as usize], number, (0, 0), [0, 0]);
            let resource = view.resource.filter(|_| bound & 1 << n != 0);
            ImageView { resource, ..view }
        }));
        gl.context.set_shader_images(stage, 0, 5, 0, Some(&units));
        super::kept::dispatched(gl);
        let mut want = Vec::new();
        for n in 0..4 {
            let is = bound & 1 << n != 0;
            let words = [held(n) as u32, held(n) as u32 + 1, 21];
            want.extend(
                words
                    .into_iter()
                    .flat_map(|w| (if is { w } else { 0 }).to_le_bytes()),
            );
            let beside = if is { held(n) + 1.0 } else { 3.0 };
            let texels = gl.texels(&list[n as usize], 0, 0, 4);
            assert_eq!(texels, floats(&[held(n), beside]), "{n} of {bound:04b}");
        }
        assert_eq!(gl.texels(&told, 0, 0, 4), want, "{bound:04b}");
    }
    gl.context.set_shader_images(stage, 0, 0, 5, None);
    gl.ok();
}

/// A block of storage with no buffer bound is read as zeros, beside one that has its own.
fn a_block_with_no_buffer_is_read_as_zeros<B: HostWindows>(gl: &Gl<B>) {
    let own = super::contexts::beside(gl);
    own.program(&Sources {
        compute: Some(
            "#version 430
layout(local_size_x = 1) in;
layout(std430, binding = 0) buffer Told { uint told[4]; };
layout(std430, binding = 1) readonly buffer None { uint none[4]; };
void main() { for (int n = 0; n < 4; n++) told[n] += none[n] + 1u; }",
        ),
        ..Sources::default()
    });
    // The first run, as the tests' compiler numbers the program's blocks, is refused.
    super::kept::dispatched(&own);
    own.context.set.borrow_mut().programs.blocks_after_images(0);
    let held = own.buffer(&[5u32, 6, 7, 8].map(u32::to_le_bytes).concat());
    let stage = S::MESA_SHADER_COMPUTE;
    let tens = own.buffer(&[10u32, 20, 30, 40].map(u32::to_le_bytes).concat());
    for (none, want) in [
        (None, [6, 7, 8, 9]),
        (Some(&tens), [17, 28, 39, 50]),
        (None, [18, 29, 40, 51]),
    ] {
        // The block written is the second by Mesa's count.
        let ranges = [none, Some(&held)].map(|buffer| ShaderBuffer {
            buffer,
            buffer_offset: 0,
            buffer_size: 16,
        });
        own.context
            .set_shader_buffers(stage, 0, 2, Some(&ranges), 0b10);
        super::kept::dispatched(&own);
        assert_eq!(words(&own, &held), want);
    }
    own.context.set_shader_buffers(stage, 0, 2, None, 0);
    own.context.destroy();
    gl.ok();
}

/// A texture of a buffer's texels with no buffer has none: each load gives zeros and it measures nothing, beside one that has its
/// own, in either order.
fn a_list_of_texels_with_no_buffer_has_none<B: HostWindows>(gl: &Gl<B>) {
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    super::settings::over(
        gl,
        "0.0",
        "#version 330
uniform samplerBuffer one, two, three;
layout(location = 0) out vec4 colour;
void main() {
    colour = vec4(texelFetch(one, 0).x, texelFetch(two, 0).x, texelFetch(three, 0).x, 0.0);
    colour.a = float(textureSize(one) + textureSize(two) * 2 + textureSize(three) * 4) / 255.0;
}",
    );
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let held = gl.buffer(&[51u8; 16]);
    let of = (PIPE_BUFFER, format);
    let view = super::stages::view_of(gl, &held, of, [0, 0], [0, 0], super::stages::PLAIN);
    let stage = S::MESA_SHADER_FRAGMENT;
    gl.context
        .bind_sampler_states(stage, 0, &[None, None, None]);
    for (views, want) in [
        ([Some(&view), None, None], [51, 0, 0, 4]),
        ([None, Some(&view), None], [0, 51, 0, 8]),
        ([None, None, Some(&view)], [0, 0, 51, 16]),
        ([Some(&view), Some(&view), None], [51, 51, 0, 12]),
        ([None; 3], [0; 4]),
        ([Some(&view); 3], [51, 51, 51, 28]),
    ] {
        gl.context.set_sampler_views(stage, 0, 3, 0, Some(&views));
        super::settings::square(gl);
        let got = gl.texels(&target, 0, 0, 4);
        assert_eq!(got, want.repeat((SIDE * SIDE) as usize));
    }
    gl.context.set_sampler_views(stage, 0, 0, 3, None);
    gl.ok();
}

/// A program that keeps the least of signed words beside the largest of unsigned ones, which it does by trying again and again, is told of
/// as that where it runs, and one beside it that adds to both is not.
fn each_program_is_told_of_by_its_own_way<B: HostWindows>(gl: &Gl<B>) {
    use wcontainers_gpu::slow::SlowPath;
    let loops = || super::devices::gone(gl, SlowPath::AtomicExchangeLoop);
    for turn in 0..2 {
        for (change, tries, want) in [
            (
                "atomicMin(held[0], -7); atomicMax(count, 3u);",
                true,
                [-7, 50, 3],
            ),
            (
                "atomicAdd(held[0], 3); atomicAdd(count, 1u);",
                false,
                [11, 50, 3],
            ),
        ] {
            let held = gl.buffer(&[5i32, 50, 1].map(i32::to_le_bytes).concat());
            let source = format!(
                "#version 430
layout(local_size_x = 1) in;
layout(std430, binding = 0) buffer Held {{ int held[2]; uint count; }};
void main() {{ {change} }}"
            );
            let before = loops();
            super::operations::computed(gl, &source, &held, 1, 2);
            assert_eq!(loops() > before, tries, "turn {turn}: {change}");
            assert_eq!(words(gl, &held), want.map(|n| n as u32), "{change}");
        }
    }
    gl.ok();
}

/// The same of the geometry programs of two draws in turn.
fn each_geometry_program_is_told_of_by_its_own_way<B: HostWindows>(gl: &Gl<B>) {
    use wcontainers_gpu::slow::SlowPath;
    let gl = &super::contexts::beside(gl);
    let target = gl.target();
    gl.framebuffer(&[&target], None);
    gl.vertices(&[], &[]);
    let loops = || super::devices::gone(gl, SlowPath::AtomicExchangeLoop);
    let stage = S::MESA_SHADER_GEOMETRY;
    for turn in 0..2 {
        for (change, tries, want) in [
            (
                "atomicMin(held[0], -7); atomicMax(count, 3u);",
                true,
                [-7i32, 50, 3],
            ),
            (
                "atomicAdd(held[0], 3); atomicAdd(count, 1u);",
                false,
                [8, 50, 2],
            ),
        ] {
            let held = gl.buffer(&[5i32, 50, 1].map(i32::to_le_bytes).concat());
            let geometry = format!(
                "#version 430
layout(points) in;
layout(points, max_vertices = 1) out;
layout(std430, binding = 0) buffer Held {{ int held[2]; uint count; }};
void main() {{ {change} gl_Position = vec4(0.0, 0.0, 0.0, 1.0); EmitVertex(); }}"
            );
            gl.program(&Sources {
                vertex: Some("#version 430\nvoid main() { gl_Position = vec4(0.0); }"),
                geometry: Some(&geometry),
                fragment: Some(
                    "#version 430
layout(location = 0) out vec4 colour;
void main() { colour = vec4(1.0); }",
                ),
                ..Sources::default()
            });
            let range = [ShaderBuffer {
                buffer: Some(&held),
                buffer_offset: 0,
                buffer_size: 12,
            }];
            gl.context.set_shader_buffers(stage, 0, 1, Some(&range), 1);
            // A program's first draw, as the tests' compiler numbers its blocks, is refused.
            if turn == 0 {
                gl.draw(&drawn(values::MesaPrim::MESA_PRIM_POINTS), &[(0, 1, 0)]);
                let mut set = gl.context.set.borrow_mut();
                set.programs.blocks_after_images(0);
            }
            let before = loops();
            gl.draw(&drawn(values::MesaPrim::MESA_PRIM_POINTS), &[(0, 1, 0)]);
            assert_eq!(loops() > before, tries, "turn {turn}: {change}");
            gl.context.set_shader_buffers(stage, 0, 1, None, 0);
            assert_eq!(words(gl, &held), want.map(|n| n as u32), "{change}");
        }
    }
    let status = gl.driver.shared.backend().status();
    assert_eq!(status, DeviceStatus::Ok);
    gl.context.destroy();
}
