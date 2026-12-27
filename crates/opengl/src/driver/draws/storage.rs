//! Storage a program reads and writes beside its targets: blocks of a buffer's range, images of a buffer, and texels that many
//! invocations change.

use super::seen::{image, run};
use super::*;
use values::MesaShaderStage as S;
use wcontainers_gpu::resource::BindingResource;

on_each_device! {
    ;
    a_block_of_storage_is_the_range_its_slot_holds
    an_image_of_a_buffer_is_the_range_it_names
    the_least_and_the_largest_of_signed_numbers_are_kept
}

/// The words of `buffer`.
fn words<B: HostWindows>(gl: &Gl<B>, buffer: &Held<B>) -> Vec<u32> {
    let numbers = super::streamed::numbers(gl, buffer);
    numbers.into_iter().map(f32::to_bits).collect()
}

/// A block of storage is bound as the range of its buffer a slot holds, from its offset and as long, the last word whole where
/// the range or the buffer ends in it: no further than its buffer goes nor longer than a device binds, and writable where the
/// slot is. (The tests' compiler numbers the blocks a program reads otherwise than st/mesa, so none here reads one.)
fn a_block_of_storage_is_the_range_its_slot_holds<B: HostWindows>(gl: &Gl<B>) {
    let buffers = [70u32, 200].map(|size| gl.buffer(&vec![0; size as usize]));
    let bound = |at: usize, offset, size| ShaderBuffer {
        buffer: Some(&buffers[at]),
        buffer_offset: offset,
        buffer_size: size,
    };
    for (index, of, offset, size, largest, writable, want) in [
        (0u32, 0, 0u32, 64u32, 1000u64, false, 64u64),
        (3, 1, 8, 13, 1000, true, 16),
        (3, 0, 8, 62, 1000, true, 64),
        (3, 1, 64, 4096, 1000, false, 136),
        (2, 1, 4, 100, 96, true, 96),
        (1, 1, 400, 16, 1000, false, 0),
    ] {
        let given = [bound(of, offset, size)];
        gl.context.set_shader_buffers(
            S::MESA_SHADER_FRAGMENT,
            index,
            1,
            Some(&given),
            writable.into(),
        );
        let set = gl.context.set.borrow();
        let slots = &set.bound.buffers[Stage::Fragment as usize];
        let what = format!("{size} bytes from {offset} at {index}");
        let got = crate::draw::storage_buffer(slots, index, largest).expect(&what);
        let BindingResource::StorageBuffer {
            range,
            writable: may,
        } = got
        else {
            panic!("{what}: no storage buffer");
        };
        assert!(
            std::ptr::eq(range.buffer, buffers[of].buffer().expect("a buffer")),
            "{what}"
        );
        assert_eq!(
            (range.offset, range.size, may),
            (offset.into(), want, writable),
            "{what}"
        );
        assert!(crate::draw::storage_buffer(slots, 5, largest).is_err());
    }
    gl.ok();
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
