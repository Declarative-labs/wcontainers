//! Which blits are copies or resolves of the back end's own and which are drawn, and what each leaves: the texel under each
//! pixel's centre of its box, over every layer and slice, held to its target's edges.

use super::settings::{filled, near, over, square};
use super::stages::{PLAIN, plain_sampler, view_of};
use super::*;
use wcontainers_gpu::slow::SlowPath;

on_each_device! {
    each_blit_reads_the_level_it_names
    a_blit_that_copies_bits_draws_nothing
    a_blit_writes_the_channels_it_names
    a_copy_between_two_formats_keeps_the_bits
    a_blit_between_volumes_takes_the_slices_under_it
    a_blit_leaves_the_framebuffer_as_it_was
    a_blit_into_another_format_keeps_the_values
    samples_that_do_not_average_give_their_first;
    a_whole_resolve_draws_nothing
    a_resolve_of_a_part_or_to_another_size_is_drawn
    a_blit_of_layers_of_samples_goes_layer_by_layer
}

/// Blits from the levels of one texture one after another each read the level they name, not that of a blit before: of normalised
/// texels, which are drawn, and of whole numbers, which are copied where the boxes are of one size and drawn where they are not.
fn each_blit_reads_the_level_it_names<B: HostWindows>(gl: &Gl<B>) {
    for format in [PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_UINT] {
        let from = gl.texture(PIPE_TEXTURE_2D, format, [4, 4, 1], 3, 0);
        // Every texel of level n is of red 10 (n + 1).
        let texel = |level: u32| [10 * (level as u8 + 1), 1, 2, 255];
        for level in 0..3 {
            let side = 4 >> level;
            let texels = texel(level).repeat((side * side) as usize);
            gl.write(&from, level, [0, 0, 0, side, side, 1], &texels, 4 * side);
        }
        for (level, grown) in [
            (0, false),
            (2, true),
            (1, false),
            (2, false),
            (0, true),
            (1, true),
        ] {
            let to = gl.texture(PIPE_TEXTURE_2D, format, [2, 2, 1], 1, 0);
            gl.write(&to, 0, [0, 0, 0, 2, 2, 1], &[7; 16], 8);
            let side = if grown { 2 } else { 1 };
            gl.context.blit(&blit(
                (&from, level, area(0, 0, 0, 1, 1, 1)),
                (&to, 0, area(0, 0, 0, side, side, 1)),
                PIPE_MASK_RGBA,
            ));
            let mut want = [[7; 4]; 4];
            for at in [0, 1, 2, 3].into_iter().filter(|at| grown || *at == 0) {
                want[at] = texel(level);
            }
            let what = format!("level {level} of {format}, grown {grown}");
            assert_eq!(gl.texels(&to, 0, 0, 4), want.concat(), "{what}");
        }
    }
    gl.ok();
}

/// How many times a blit has drawn its colours.
fn draws<B: HostWindows>(gl: &Gl<B>) -> u64 {
    let mut backend = gl.driver.shared.backend();
    backend.slow_paths().counts[SlowPath::CopyThroughBuffer as usize]
}

/// Bytes no two texels share, `first` told apart from another picture's.
fn bytes(first: u32, count: u32) -> Vec<u8> {
    (0..count).map(|n| (first + 3 * n) as u8).collect()
}

/// The texel of `size` bytes at (x, y) of a picture four texels wide.
fn texel(picture: &[u8], size: usize, x: usize, y: usize) -> &[u8] {
    &picture[size * (4 * y + x)..][..size]
}

/// A blit whose texels are integers, or whose textures are both seen as one format of the texels' size that does not change
/// them, scales nothing and changes nothing else is a copy, whatever its boxes, and draws nothing; one that scales, turns
/// over, picks channels, is cut by a scissor or changes its format is drawn. Either leaves what OpenGL says, and only in its box.
fn a_blit_that_copies_bits_draws_nothing<B: HostWindows>(gl: &Gl<B>) {
    let (uint, sint, float) = (
        PIPE_FORMAT_R32_UINT,
        PIPE_FORMAT_R32_SINT,
        PIPE_FORMAT_R32_FLOAT,
    );
    let (unorm, srgb) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_SRGB);
    let rgba = PIPE_FORMAT_R8G8B8A8_UINT;
    // The formats of the two textures and what they are seen as, and whether a plain blit of them is a copy.
    for (held, seen, copied) in [
        ([uint; 2], [uint; 2], true),
        ([sint; 2], [sint; 2], true),
        ([rgba; 2], [rgba; 2], true),
        ([float; 2], [uint; 2], true),
        ([float, uint], [uint; 2], true),
        ([uint, float], [uint; 2], true),
        ([unorm, float], [unorm; 2], true),
        ([float, uint], [float; 2], true),
        ([uint, float], [float; 2], true),
        ([unorm; 2], [unorm; 2], false),
        ([srgb; 2], [srgb; 2], false),
        ([srgb; 2], [unorm; 2], true),
        ([unorm; 2], [srgb; 2], false),
        ([unorm; 2], [srgb, unorm], false),
        ([uint, rgba], [uint, rgba], false),
    ] {
        // The recorder draws into no texture seen as its twin with or without sRGB.
        let twins = (0..2).any(|n| held[n] != seen[n] && [held[n], seen[n]].contains(&srgb));
        if twins && !std::any::type_name::<B>().contains("WebGpu") {
            continue;
        }
        let level = |of: usize| [2u32, 0][of];
        let made = |of: usize| {
            let side = SIDE << level(of);
            let size = [side, side, 3];
            let t = gl.texture(PIPE_TEXTURE_2D_ARRAY, held[of], size, 3, 0);
            for layer in 0..3 {
                let given = bytes(40 * layer + 100 * of as u32, 64);
                gl.write(
                    &t,
                    level(of),
                    [0, 0, layer, SIDE, SIDE, 1],
                    &given,
                    4 * SIDE,
                );
            }
            t
        };
        // Two texels by three of layers 1 and 2, from (1, 0) to (2, 1) of layers 0 and 1.
        let (from_box, to_box) = (area(1, 0, 1, 2, 3, 2), area(2, 1, 0, 2, 3, 2));
        let turned = |b: PipeBox| PipeBox {
            x: b.x + b.width,
            width: -b.width,
            ..b
        };
        let scissor = ScissorState {
            minx: 3,
            miny: 0,
            maxx: 4,
            maxy: 4,
        };
        for (what, plain) in [
            ("plain", true),
            ("wider", false),
            ("higher", false),
            ("one texel", true),
            ("both turned", false),
            ("both turned down", false),
            ("layers turned", false),
            ("red alone", false),
            ("channels named", false),
            ("cut", false),
        ] {
            let (from, to) = (made(0), made(1));
            let mut info = blit(
                (&from, level(0), from_box),
                (&to, level(1), to_box),
                PIPE_MASK_RGBA,
            );
            (info.src.format, info.dst.format) = (values::Format(seen[0]), values::Format(seen[1]));
            match what {
                "wider" => info.src.box_.width = 1,
                "higher" => info.src.box_.height = 1,
                "one texel" => {
                    for b in [&mut info.src.box_, &mut info.dst.box_] {
                        (b.width, b.height, b.depth) = (1, 1, 1);
                    }
                }
                "both turned" => {
                    (info.src.box_, info.dst.box_) = (turned(from_box), turned(to_box));
                }
                "both turned down" => {
                    for b in [&mut info.src.box_, &mut info.dst.box_] {
                        (b.y, b.height) = (b.y + b.height, -b.height);
                    }
                }
                "layers turned" => {
                    for b in [&mut info.src.box_, &mut info.dst.box_] {
                        (b.z, b.depth) = (b.z + b.depth, -b.depth);
                    }
                }
                "red alone" => info.mask = PIPE_MASK_R,
                "channels named" => (info.swizzle_enable, info.swizzle) = (true, [0, 1, 2, 3]),
                "cut" => (info.scissor_enable, info.scissor) = (true, scissor),
                _ => {}
            }
            let seen_through = || {
                let counts = gl.driver.shared.backend().slow_paths().counts;
                counts[SlowPath::ReinterpretCopy as usize]
            };
            let before = [draws(gl), seen_through()];
            gl.context.blit(&info);
            let drawn = draws(gl) - before[0];
            let case = format!("{what}: {held:?} as {seen:?}");
            if plain && copied {
                assert_eq!(
                    seen_through(),
                    before[1],
                    "{case}: a texture seen through a copy"
                );
            }
            // WebGPU's own copies between two formats go through a buffer, which counts as one.
            if held[0] == held[1] {
                assert_eq!(drawn == 0, plain && copied, "{case}: {drawn} draws");
            }
            // A change of format, and one channel of a texel, are other tests' to state.
            if seen[0] != seen[1] || what == "red alone" {
                continue;
            }
            for layer in 0..3 {
                let given = bytes(40 * layer + 100, 64);
                let mut want = given.clone();
                if layer < 2 {
                    let source = bytes(40 * (layer + 1), 64);
                    for (y, x) in (0..3).flat_map(|y| (0..2).map(move |x| (y, x))) {
                        let (of_x, of_y) = match what {
                            "wider" => (1, y),
                            "higher" => (1 + x, 0),
                            _ => (1 + x, y),
                        };
                        let inside = match what {
                            "cut" => x == 1,
                            "one texel" => (x, y, layer) == (0, 0, 0),
                            _ => true,
                        };
                        if inside {
                            let at = 4 * (4 * (y + 1) + x + 2);
                            want[at..at + 4].copy_from_slice(texel(&source, 4, of_x, of_y));
                        }
                    }
                }
                let got = gl.texels(&to, level(1), layer, 4);
                match seen[0] == srgb {
                    true => near(&got, &want, &case),
                    false => assert_eq!(got, want, "{case}, layer {layer}"),
                }
            }
        }
        // Of no texel there is nothing to do.
        let (from, to) = (made(0), made(1));
        let none = area(0, 0, 0, 0, 2, 1);
        gl.context
            .blit(&blit((&from, 1, none), (&to, 0, none), PIPE_MASK_RGBA));
        assert_eq!(gl.texels(&to, 0, 0, 4), bytes(100, 64));
    }
    gl.ok();
}

/// A blit that names channels writes each from the one named, or nought or one.
pub(super) fn a_blit_writes_the_channels_it_names<B: HostWindows>(gl: &Gl<B>) {
    let from = gl.target();
    gl.write(
        &from,
        0,
        [0, 0, 0, 4, 4, 1],
        &[10, 20, 30, 40].repeat(16),
        16,
    );
    let whole = area(0, 0, 0, 4, 4, 1);
    for (swizzle, want) in [
        ([2u8, 4, 5, 0], [30u8, 0, 255, 10]),
        ([4, 3, 1, 5], [0, 40, 20, 255]),
        ([5, 5, 4, 4], [255, 255, 0, 0]),
    ] {
        let to = gl.target();
        let mut info = blit((&from, 0, whole), (&to, 0, whole), PIPE_MASK_RGBA);
        (info.swizzle_enable, info.swizzle) = (true, swizzle);
        gl.context.blit(&info);
        assert_eq!(gl.texels(&to, 0, 0, 4), want.repeat(16), "{swizzle:?}");
    }
    gl.ok();
}

/// A copy between two textures of texels as large, of one format or of two, keeps every bit, from the box of one level, layers
/// or slices on, into the place named of another, and nothing beside it changes.
fn a_copy_between_two_formats_keeps_the_bits<B: HostWindows>(gl: &Gl<B>) {
    let (unorm, srgb) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_R8G8B8A8_SRGB);
    let (float, uint) = (PIPE_FORMAT_R32_FLOAT, PIPE_FORMAT_R8G8B8A8_UINT);
    let (halves, words) = (PIPE_FORMAT_R16G16B16A16_FLOAT, PIPE_FORMAT_R32G32_UINT);
    let (array, volume) = (PIPE_TEXTURE_2D_ARRAY, PIPE_TEXTURE_3D);
    for (formats, targets, texel) in [
        ([unorm; 2], [array; 2], 4u32),
        ([unorm, srgb], [array; 2], 4),
        ([unorm, float], [array; 2], 4),
        ([float, uint], [volume, array], 4),
        ([float, unorm], [array, volume], 4),
        ([halves, words], [volume; 2], 8),
    ] {
        // Level 1 of the first, level 0 of the second, each of four texels by four by four.
        let made = |of: usize| {
            let level = 1 - of as u32;
            let deep = if targets[of] == volume { 4 << level } else { 4 };
            let size = [4 << level, 4 << level, deep];
            let t = gl.texture(targets[of], formats[of], size, 2, 0);
            for z in 0..4 {
                let given = bytes(70 * z + 90 * of as u32, 16 * texel);
                gl.write(&t, level, [0, 0, z, 4, 4, 1], &given, 4 * texel);
            }
            t
        };
        let (from, to) = (made(0), made(1));
        gl.context
            .resource_copy_region(&to, 0, 1, 2, 1, &from, 1, &area(2, 0, 0, 2, 2, 3));
        for z in 0..4u32 {
            let mut want = bytes(70 * z + 90, 16 * texel);
            let size = texel as usize;
            if let Some(of) = z.checked_sub(1) {
                let source = bytes(70 * of, 16 * texel);
                for (y, x) in (0..2).flat_map(|y| (0..2).map(move |x| (y, x))) {
                    let at = size * (4 * (y + 2) + x + 1);
                    want[at..at + size].copy_from_slice(self::texel(&source, size, x + 2, y));
                }
            }
            let got = gl.texels(&to, 0, z, texel);
            assert_eq!(got, want, "{formats:?} of {targets:?}, {z}");
        }
    }
    gl.ok();
}

/// A blit between volumes takes the slice under the middle of each of its own, or where it filters and scales, the two around
/// it by how near each is, held to the first and the last; one of a slice alone takes that slice.
pub(super) fn a_blit_between_volumes_takes_the_slices_under_it<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    // Slice z of level 1 is red 60 z, of level 0 another colour.
    let from = gl.texture(PIPE_TEXTURE_3D, format, [8, 8, 8], 2, 0);
    for z in 0..4u8 {
        let texels = [60 * z, z, 9, 255].repeat(16);
        gl.write(&from, 1, [0, 0, z.into(), 4, 4, 1], &texels, 16);
    }
    for z in 0..8 {
        gl.write(&from, 0, [0, 0, z, 8, 8, 1], &[222; 256], 32);
    }
    let (nearest, linear) = (
        values::TexFilter::PIPE_TEX_FILTER_NEAREST,
        values::TexFilter::PIPE_TEX_FILTER_LINEAR,
    );
    // The source's first slice and depth, the target's, the filter, and the reds of the target's four slices.
    let (whole, kept) = (area(0, 0, 0, 4, 4, 4), 7);
    for (first, depth, into, slices, filter, reds) in [
        (0, 4, 0, 4, nearest, [0, 60, 120, 180]),
        (0, 4, 1, 2, nearest, [kept, 60, 180, kept]),
        (0, 4, 1, 2, linear, [kept, 30, 150, kept]),
        (1, 2, 0, 4, nearest, [60, 60, 120, 120]),
        (0, 4, 0, 4, linear, [0, 60, 120, 180]),
        // Each of the target's slices is half a slice of the source: a quarter and three quarters between two middles.
        (0, 2, 0, 4, linear, [0, 15, 45, 75]),
        (2, 2, 0, 4, linear, [105, 135, 165, 180]),
        (3, 1, 2, 1, linear, [kept, kept, 180, kept]),
        (0, 2, 0, 1, linear, [30, kept, kept, kept]),
        (1, 3, 3, 1, linear, [kept, kept, kept, 120]),
        (0, 4, 4, -4, nearest, [180, 120, 60, 0]),
        (4, -4, 0, 4, nearest, [180, 120, 60, 0]),
    ] {
        let to = gl.texture(PIPE_TEXTURE_3D, format, [4, 4, 4], 1, 0);
        for z in 0..4 {
            gl.write(&to, 0, [0, 0, z, 4, 4, 1], &[kept; 64], 16);
        }
        let boxed = |z, depth| PipeBox { z, depth, ..whole };
        let info = BlitInfo {
            filter,
            ..blit(
                (&from, 1, boxed(first, depth)),
                (&to, 0, boxed(into, slices)),
                PIPE_MASK_RGBA,
            )
        };
        gl.context.blit(&info);
        for (z, red) in (0..).zip(reds) {
            let got: Vec<u8> = gl.texels(&to, 0, z, 4).chunks(4).map(|t| t[0]).collect();
            let what = format!("{depth} from {first} into {slices} at {into}, slice {z}");
            near(&got, &[red; 16], &what);
        }
    }
    // A level of one slice, of a volume that has no more, has nothing beside it; nor has a layer of an array.
    for (target, first, depth, reds) in [
        (PIPE_TEXTURE_3D, 0, 1, [100, 100]),
        (PIPE_TEXTURE_2D_ARRAY, 1, 3, [140, 140]),
    ] {
        let from = gl.texture(target, format, [8, 8, depth], 2, 0);
        for z in 0..depth {
            let red = 100 + 40 * z as u8;
            gl.write(&from, 1, [0, 0, z, 4, 4, 1], &[red; 64], 16);
        }
        let to = gl.texture(target, format, [4, 4, 2], 1, 0);
        let info = BlitInfo {
            filter: linear,
            ..blit(
                (&from, 1, area(0, 0, first, 4, 4, 1)),
                (&to, 0, area(0, 0, 0, 4, 4, 2)),
                PIPE_MASK_RGBA,
            )
        };
        gl.context.blit(&info);
        for (z, red) in (0..).zip(reds) {
            near(
                &gl.texels(&to, 0, z, 4),
                &[red; 64],
                &format!("one of {depth}, {z}"),
            );
        }
    }
    gl.ok();
}

/// A blit is held to the edges of its target, takes its texels from where the whole box lies, and leaves the framebuffer the
/// next draw goes to.
fn a_blit_leaves_the_framebuffer_as_it_was<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let [first, from] = [gl.target(), gl.target()];
    gl.write(&from, 0, [0, 0, 0, 4, 4, 1], &bytes(0, 64), 16);
    gl.framebuffer(&[&first], None);
    let places = gl.buffer(&floats(&[-1.0, -1.0, 3.0, -1.0, -1.0, 3.0]));
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    // Boxes of four texels by four that begin before the target's corner and end past its opposite one, of six by three.
    for (x, y) in [
        (2, 1),
        (4, -1),
        (-1, -2),
        (0, 0),
        (-1, 1),
        (6, 0),
        (8, 1),
        (1, 5),
        (0, -4),
    ] {
        let to = gl.texture(PIPE_TEXTURE_2D, format, [6, 3, 1], 1, 0);
        gl.write(&to, 0, [0, 0, 0, 6, 3, 1], &[1; 72], 24);
        let whole = area(0, 0, 0, 4, 4, 1);
        gl.context.blit(&blit(
            (&from, 0, whole),
            (&to, 0, area(x, y, 0, 4, 4, 1)),
            PIPE_MASK_RGBA,
        ));
        let source = bytes(0, 64);
        let want: Vec<u8> = (0..18)
            .flat_map(|n| {
                let (of_x, of_y) = (n % 6 - x, n / 6 - y);
                match (0..4).contains(&of_x) && (0..4).contains(&of_y) {
                    true => texel(&source, 4, of_x as usize, of_y as usize).to_vec(),
                    false => vec![1; 4],
                }
            })
            .collect();
        assert_eq!(gl.texels(&to, 0, 0, 4), want, "at {x}, {y}");
    }
    gl.draw(&drawn(values::MesaPrim::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
    assert_eq!(gl.texels(&first, 0, 0, 4), [255; 64], "the draw after them");
    assert_eq!(gl.texels(&from, 0, 0, 4), bytes(0, 64));
    gl.ok();
}

/// Draws the lower left half of `target`, of four samples, white over nought.
fn half<B: HostWindows>(gl: &Gl<B>, target: &Held<B>, layer: u32) {
    let surface = |texture: bool| Surface {
        reference: Reference { count: 0 },
        format: if texture {
            target.template.format
        } else {
            values::Format(0)
        },
        nr_samples: 0,
        first_layer: layer,
        last_layer: layer,
        level: 0,
        texture: texture.then_some(target),
    };
    gl.context.set_framebuffer_state(&FramebufferState {
        width: SIDE,
        height: SIDE,
        layers: 0,
        samples: 0,
        nr_cbufs: 1,
        pls_enabled: false,
        downscale_cbufs: false,
        _pad: 0,
        viewmask: 0,
        cbufs: std::array::from_fn(|i| surface(i == 0)),
        zsbuf: surface(false),
        resolve: None,
    });
    gl.context
        .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &[0; 4], 0.0, 0);
    // The triangle's long side passes between the samples of the pixels on the diagonal alone.
    let places = gl.buffer(&floats(&[-1.0, -1.0, 1.0, -1.0, -1.0, 1.0]));
    gl.program(&Sources {
        vertex: Some(PLACED),
        fragment: Some(WHITE),
        ..Sources::default()
    });
    gl.vertices(&[(&places, 0, 8)], &[(0, 0, PIPE_FORMAT_R32G32_FLOAT, 0)]);
    gl.raster_of(|state| state.multisample = 1);
    gl.draw(&drawn(values::MesaPrim::MESA_PRIM_TRIANGLES), &[(0, 3, 0)]);
}

/// The reds of a picture, each `Some` where it is all or none of a pixel, `None` where it is a part of it.
fn covered(picture: &[u8]) -> Vec<Option<u8>> {
    let reds = picture.chunks(4).map(|t| t[0]);
    reds.map(|r| [0, 255].contains(&r).then_some(r)).collect()
}

/// What [`half`] leaves: all of a pixel below the diagonal, none above it and a part on it, or with `all_or_none` a sample's.
fn diagonal() -> Vec<Option<u8>> {
    let at = |n: usize| match n % 4 + n / 4 {
        0..3 => Some(255),
        3 => None,
        _ => Some(0),
    };
    (0..16).map(at).collect()
}

/// A resolve of a whole level into a whole one of its size, both in their own format, is the back end's own and draws nothing,
/// into whichever level and layer; one of a part, turned over, into another format or of one sample of each pixel is drawn. The
/// first sample of a pixel alone is all of it or none.
fn a_whole_resolve_draws_nothing<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let samples = gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, 4);
    half(gl, &samples, 0);
    let whole = area(0, 0, 0, 4, 4, 1);
    let (srgb, bgra) = (PIPE_FORMAT_R8G8B8A8_SRGB, PIPE_FORMAT_B8G8R8A8_UNORM);
    for (what, from_box, to_box, into, seen, own) in [
        ("whole", whole, whole, format, [format; 2], true),
        (
            "columns",
            area(0, 0, 0, 3, 4, 1),
            area(0, 0, 0, 3, 4, 1),
            format,
            [format; 2],
            false,
        ),
        (
            "rows",
            area(0, 0, 0, 4, 3, 1),
            area(0, 0, 0, 4, 3, 1),
            format,
            [format; 2],
            false,
        ),
        (
            "from a corner",
            area(0, 0, 0, 3, 3, 1),
            area(1, 1, 0, 3, 3, 1),
            format,
            [format; 2],
            false,
        ),
        (
            "turned",
            area(0, 4, 0, 4, -4, 1),
            whole,
            format,
            [format; 2],
            false,
        ),
        ("another format", whole, whole, bgra, [format, bgra], false),
        ("another's format", whole, whole, bgra, [format; 2], false),
        ("seen as another", whole, whole, format, [srgb; 2], false),
    ] {
        for (level, layer) in [(0, 0), (1, 2), (2, 1)] {
            let side = SIDE << level;
            let to = gl.texture(PIPE_TEXTURE_2D_ARRAY, into, [side, side, 3], 3, 0);
            for (level, layer) in (0..3).flat_map(|l| (0..3).map(move |z| (l, z))) {
                let side = side >> level;
                let beside = vec![9; (4 * side * side) as usize];
                gl.write(&to, level, [0, 0, layer, side, side, 1], &beside, 4 * side);
            }
            let to_box = PipeBox { z: layer, ..to_box };
            let mut info = blit(
                (&samples, 0, from_box),
                (&to, level, to_box),
                PIPE_MASK_RGBA,
            );
            (info.src.format, info.dst.format) = (values::Format(seen[0]), values::Format(seen[1]));
            let before = draws(gl);
            gl.context.blit(&info);
            let drawn = draws(gl) - before;
            assert_eq!(drawn == 0, own, "{what} into level {level}: {drawn} draws");
            let got = covered(&gl.texels(&to, level, layer as u32, 4));
            for (n, got) in got.into_iter().enumerate() {
                let (x, y) = (n as i32 % 4, n as i32 / 4);
                let inside = (to_box.x..to_box.x + to_box.width).contains(&x)
                    && (to_box.y..to_box.y + to_box.height).contains(&y);
                let (of_x, of_y) = (x - to_box.x, y - to_box.y);
                let of_y = if what == "turned" { 3 - of_y } else { of_y };
                let want = match inside {
                    true => diagonal()[(4 * of_y + of_x) as usize],
                    false => None,
                };
                assert_eq!(got, want, "{what} into level {level}, pixel {n}");
            }
            // The other layers of that level are as they were.
            for beside in (0..3).filter(|z| *z != layer as u32) {
                assert_eq!(
                    gl.texels(&to, level, beside, 4),
                    [9; 64],
                    "{what}, {beside}"
                );
            }
        }
    }
    let single = gl.target();
    let info = BlitInfo {
        sample0_only: true,
        ..blit((&samples, 0, whole), (&single, 0, whole), PIPE_MASK_RGBA)
    };
    gl.context.blit(&info);
    let got = covered(&gl.texels(&single, 0, 0, 4));
    for (n, (got, all)) in got.iter().zip(diagonal()).enumerate() {
        assert!(
            got.is_some() && (all.is_none() || *got == all),
            "pixel {n}: {got:?}"
        );
    }
    gl.ok();
}

/// A resolve of a whole level of any shape into a whole one of the same is the back end's own; one of a level into a part of a
/// larger, of a part into a whole level, to another size, into two layers, or of boxes that reach past their levels is drawn,
/// each pixel from its own, and what lies outside stays.
fn a_resolve_of_a_part_or_to_another_size_is_drawn<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let whole = area(0, 0, 0, 4, 4, 1);
    // The lowest level of a texture as wide as a pixel and no more high.
    let samples = gl.texture(PIPE_TEXTURE_2D, format, [2, 1, 1], 1, 4);
    half(gl, &samples, 0);
    let to = gl.texture(PIPE_TEXTURE_2D, format, [4, 1, 1], 2, 0);
    let (all, before) = (area(0, 0, 0, 2, 1, 1), draws(gl));
    gl.context
        .blit(&blit((&samples, 0, all), (&to, 1, all), PIPE_MASK_RGBA));
    assert_eq!((draws(gl), gl.texels(&to, 1, 0, 4)), (before, vec![255; 8]));
    for (what, [wide, high], from_box, [width, height], to_box, own) in [
        (
            "a level twice as wide as high",
            [4, 2],
            area(0, 0, 0, 4, 2, 1),
            [4, 2],
            area(0, 0, 0, 4, 2, 1),
            true,
        ),
        (
            "a level twice as high as wide",
            [2, 4],
            area(0, 0, 0, 2, 4, 1),
            [2, 4],
            area(0, 0, 1, 2, 4, 1),
            true,
        ),
        (
            "into a part",
            [4, 4],
            whole,
            [8, 8],
            area(1, 2, 0, 4, 4, 1),
            false,
        ),
        (
            "of a part",
            [8, 8],
            area(1, 1, 0, 4, 4, 1),
            [4, 4],
            whole,
            false,
        ),
        (
            "to twice the size",
            [4, 4],
            whole,
            [8, 8],
            area(0, 0, 0, 8, 8, 1),
            false,
        ),
        (
            "into two layers",
            [4, 4],
            whole,
            [4, 4],
            area(0, 0, 1, 4, 4, 2),
            false,
        ),
        (
            "past the right edges",
            [4, 4],
            area(2, 0, 0, 4, 4, 1),
            [4, 4],
            area(2, 0, 0, 4, 4, 1),
            false,
        ),
        (
            "past the upper edges",
            [4, 4],
            area(0, 1, 0, 4, 4, 1),
            [4, 4],
            area(0, 1, 0, 4, 4, 1),
            false,
        ),
    ] {
        let samples = gl.texture(PIPE_TEXTURE_2D, format, [wide, high, 1], 1, 4);
        half(gl, &samples, 0);
        let to = gl.texture(PIPE_TEXTURE_2D_ARRAY, format, [width, height, 3], 1, 0);
        let beside = vec![9; (4 * width * height) as usize];
        for layer in 0..3 {
            gl.write(&to, 0, [0, 0, layer, width, height, 1], &beside, 4 * width);
        }
        let before = draws(gl);
        gl.context.blit(&blit(
            (&samples, 0, from_box),
            (&to, 0, to_box),
            PIPE_MASK_RGBA,
        ));
        assert_eq!(draws(gl) == before, own, "{what}");
        for layer in 0..3u32 {
            let drawn_to = (to_box.z..to_box.z + to_box.depth).contains(&(layer as i16));
            let got = covered(&gl.texels(&to, 0, layer, 4));
            for (n, got) in got.into_iter().enumerate() {
                let (x, y) = (n as i32 % width as i32, n as i32 / width as i32);
                let inside = drawn_to
                    && (to_box.x..to_box.x + to_box.width).contains(&x)
                    && (to_box.y..to_box.y + to_box.height).contains(&y);
                let of_x = from_box.x + (x - to_box.x) * from_box.width / to_box.width;
                let of_y = from_box.y + (y - to_box.y) * from_box.height / to_box.height;
                let want = match of_x + of_y {
                    _ if !inside => None,
                    0..3 => Some(255),
                    3 => None,
                    _ => Some(0),
                };
                assert_eq!(got, want, "{what}, layer {layer}, pixel {n}");
            }
        }
    }
    gl.ok();
}

/// Samples of integers, of depths and of stencils give a target of one sample their first, as they do not average, and a target
/// of as many each its own; a filter blends none of them either.
pub(super) fn samples_that_do_not_average_give_their_first<B: HostWindows>(gl: &Gl<B>) {
    let whole = area(0, 0, 0, 4, 4, 1);
    let (word, four) = (PIPE_FORMAT_R32_UINT, PIPE_FORMAT_R32G32B32A32_UINT);
    let of = |format, samples| gl.texture(PIPE_TEXTURE_2D, format, [SIDE, SIDE, 1], 1, samples);
    gl.raster_of(|state| state.multisample = 1);
    let [numbers, copied] = [(); 2].map(|()| of(word, 4));
    // The first sample of each pixel is 7, the others 900.
    gl.framebuffer(&[&numbers], None);
    for (mask, value) in [(0b0001, 7), (0b1110, 900)] {
        gl.context.set_sample_mask(mask);
        let fragment = format!(
            "#version 330
layout(location = 0) out uvec4 colour;
void main() {{ colour = uvec4({value}u); }}"
        );
        over(gl, "0.0", &fragment);
        square(gl);
    }
    gl.context.set_sample_mask(u32::MAX);
    gl.context.blit(&blit(
        (&numbers, 0, whole),
        (&copied, 0, whole),
        PIPE_MASK_RGBA,
    ));
    let told = of(four, 0);
    let seen = view_of(gl, &copied, (PIPE_TEXTURE_2D, word), [0, 0], [0, 0], PLAIN);
    over(
        gl,
        "0.0",
        "#version 330
uniform usampler2DMS one;
layout(location = 0) out uvec4 colour;
void main() {
    ivec2 at = ivec2(gl_FragCoord.xy);
    for (int s = 0; s < 4; s++) colour[s] = texelFetch(one, at, s).x;
}",
    );
    let fragment = values::MesaShaderStage::MESA_SHADER_FRAGMENT;
    let sampler = gl.context.create_sampler_state(&plain_sampler());
    let sampler = sampler.expect("a sampler");
    gl.context
        .bind_sampler_states(fragment, 0, &[Some(&sampler)]);
    gl.context
        .set_sampler_views(fragment, 0, 1, 0, Some(&[Some(&seen)]));
    gl.framebuffer(&[&told], None);
    square(gl);
    let each = [7u32, 900, 900, 900].map(u32::to_le_bytes).concat();
    assert_eq!(gl.texels(&told, 0, 0, 16), each.repeat(16), "each its own");
    for from in [&numbers, &copied] {
        for part in [whole, area(1, 0, 0, 2, 3, 1)] {
            let to = of(word, 0);
            filled(gl, &to, [1, 0, 0, 0]);
            let into = area(0, 1, 0, part.width, part.height, 1);
            gl.context
                .blit(&blit((from, 0, part), (&to, 0, into), PIPE_MASK_RGBA));
            let want: Vec<u8> = (0..16)
                .flat_map(
                    |n: i32| match n % 4 < part.width && n / 4 >= 1 && n / 4 <= part.height {
                        true => [7, 0, 0, 0],
                        false => [1, 0, 0, 0],
                    },
                )
                .collect();
            assert_eq!(gl.texels(&to, 0, 0, 4), want, "the first of {}", part.width);
        }
    }
    // Integers a filter is asked for are the nearest, scaled.
    let (small, to) = (
        gl.texture(PIPE_TEXTURE_2D, word, [2, 2, 1], 1, 0),
        of(word, 0),
    );
    let texels = [10u32, 20, 30, 40].map(u32::to_le_bytes).concat();
    gl.write(&small, 0, [0, 0, 0, 2, 2, 1], &texels, 8);
    let info = BlitInfo {
        filter: values::TexFilter::PIPE_TEX_FILTER_LINEAR,
        ..blit(
            (&small, 0, area(0, 0, 0, 2, 2, 1)),
            (&to, 0, whole),
            PIPE_MASK_RGBA,
        )
    };
    gl.context.blit(&info);
    let rows = [[10u32, 10, 20, 20], [30, 30, 40, 40]];
    let want = [rows[0], rows[0], rows[1], rows[1]].concat();
    let want: Vec<u8> = want.into_iter().flat_map(u32::to_le_bytes).collect();
    assert_eq!(gl.texels(&to, 0, 0, 4), want, "nearest");
    // Depth a quarter and stencil 5 in the first sample, three quarters and 9 in the others.
    let both = PIPE_FORMAT_Z32_FLOAT_S8X24_UINT;
    let (colour, deep) = (of(PIPE_FORMAT_R8G8B8A8_UNORM, 4), of(both, 4));
    gl.framebuffer(&[&colour], Some(&deep));
    gl.depth_stencil(Some(PIPE_FUNC_ALWAYS), Some(PIPE_FUNC_ALWAYS));
    for (mask, depth, reference) in [(0b0001, "-0.5", 5), (0b1110, "0.5", 9)] {
        gl.context.set_sample_mask(mask);
        gl.context.set_stencil_ref(StencilRef {
            ref_value: [reference; 2],
        });
        over(gl, depth, WHITE);
        square(gl);
    }
    gl.context.set_sample_mask(u32::MAX);
    let to = of(both, 0);
    let info = BlitInfo {
        filter: values::TexFilter::PIPE_TEX_FILTER_LINEAR,
        ..blit((&deep, 0, whole), (&to, 0, whole), PIPE_MASK_ZS)
    };
    gl.context.blit(&info);
    assert_eq!(gl.texels(&to, 0, 0, 4), floats(&[0.25; 16]), "depths");
    assert_eq!(gl.aspect(&to, 0, 0, 1, true), [5; 16], "stencils");
    gl.ok();
}

/// A blit into another format gives it the same values, what it lacks of a colour nought and of an alpha one.
pub(super) fn a_blit_into_another_format_keeps_the_values<B: HostWindows>(gl: &Gl<B>) {
    let (word, bytes) = (PIPE_FORMAT_R32_UINT, PIPE_FORMAT_R8G8B8A8_UINT);
    let (rgba, bgra) = (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_FORMAT_B8G8R8A8_UNORM);
    let texels = [[3u8, 0, 0, 0], [200, 0, 0, 0], [17, 0, 0, 0], [99, 0, 0, 0]];
    let four = [
        [1u8, 2, 3, 4],
        [50, 60, 70, 80],
        [255, 0, 9, 7],
        [8, 7, 6, 5],
    ];
    for (from, to, held, want) in [
        (word, bytes, texels, texels.map(|[r, ..]| [r, 0, 0, 1])),
        (bytes, word, four, four.map(|[r, ..]| [r, 0, 0, 0])),
        (rgba, bgra, four, four.map(|[r, g, b, a]| [b, g, r, a])),
        (
            rgba,
            PIPE_FORMAT_R32_FLOAT,
            [[255, 1, 2, 3], [0; 4], [0, 255, 0, 255], [255; 4]],
            [1.0f32, 0.0, 0.0, 1.0].map(f32::to_le_bytes),
        ),
    ] {
        let source = gl.texture(PIPE_TEXTURE_2D, from, [2, 2, 1], 1, 0);
        gl.write(&source, 0, [0, 0, 0, 2, 2, 1], &held.concat(), 8);
        let into = gl.texture(PIPE_TEXTURE_2D, to, [2, 2, 1], 1, 0);
        let whole = area(0, 0, 0, 2, 2, 1);
        gl.context.blit(&blit(
            (&source, 0, whole),
            (&into, 0, whole),
            PIPE_MASK_RGBA,
        ));
        assert_eq!(gl.texels(&into, 0, 0, 4), want.concat(), "{from} into {to}");
    }
    gl.ok();
}

/// A blit of several layers of samples resolves each into the layer it names, and copies each to another's; one that names a
/// layer past the array's, or scales them, does nothing and is refused.
fn a_blit_of_layers_of_samples_goes_layer_by_layer<B: HostWindows>(gl: &Gl<B>) {
    let format = PIPE_FORMAT_R8G8B8A8_UNORM;
    let array = PIPE_TEXTURE_2D_ARRAY;
    let samples = gl.texture(array, format, [SIDE, SIDE, 3], 1, 4);
    let clear = |layer: u32, red: f32| {
        half(gl, &samples, layer);
        let colour = [red.to_bits(), 0, 0, 1.0f32.to_bits()];
        gl.context
            .clear(PIPE_CLEAR_COLOR0, 0, 0, None, &colour, 0.0, 0);
    };
    clear(0, 0.2);
    half(gl, &samples, 1);
    clear(2, 0.6);
    let boxed = |z, depth| area(0, 0, z, 4, 4, depth);
    let into = || {
        let to = gl.texture(array, format, [SIDE, SIDE, 4], 1, 0);
        for layer in 0..4 {
            gl.write(&to, 0, [0, 0, layer, 4, 4, 1], &[9; 64], 16);
        }
        to
    };
    let to = into();
    gl.context.blit(&blit(
        (&samples, 0, boxed(1, 2)),
        (&to, 0, boxed(0, 2)),
        PIPE_MASK_RGBA,
    ));
    assert_eq!(covered(&gl.texels(&to, 0, 0, 4)), diagonal());
    assert_eq!(gl.texels(&to, 0, 1, 4), [153, 0, 0, 255].repeat(16));
    assert_eq!(gl.texels(&to, 0, 2, 4), [9; 64]);
    // Of one sample each, a layer of its own goes to every sample of the layer it names.
    let (plain, all) = (into(), gl.texture(array, format, [SIDE, SIDE, 4], 1, 4));
    for layer in 0..4u8 {
        let own = [10 * layer + 1, 0, 0, 255].repeat(16);
        gl.write(&plain, 0, [0, 0, layer.into(), 4, 4, 1], &own, 16);
    }
    gl.context.blit(&blit(
        (&plain, 0, boxed(1, 3)),
        (&all, 0, boxed(0, 3)),
        PIPE_MASK_RGBA,
    ));
    let resolved = into();
    gl.context.blit(&blit(
        (&all, 0, boxed(0, 3)),
        (&resolved, 0, boxed(0, 3)),
        PIPE_MASK_RGBA,
    ));
    for layer in 0..3u8 {
        let want = [10 * layer + 11, 0, 0, 255].repeat(16);
        let got = gl.texels(&resolved, 0, layer.into(), 4);
        assert_eq!(got, want, "layer {layer} of one sample");
    }
    // Among the samples themselves, layer 1 over layer 2.
    gl.context.blit(&blit(
        (&samples, 0, boxed(1, 1)),
        (&samples, 0, boxed(2, 1)),
        PIPE_MASK_RGBA,
    ));
    let to = into();
    gl.context.blit(&blit(
        (&samples, 0, boxed(0, 3)),
        (&to, 0, boxed(1, 3)),
        PIPE_MASK_RGBA,
    ));
    assert_eq!(gl.texels(&to, 0, 0, 4), [9; 64]);
    assert_eq!(gl.texels(&to, 0, 1, 4), [51, 0, 0, 255].repeat(16));
    for layer in [2, 3] {
        assert_eq!(covered(&gl.texels(&to, 0, layer, 4)), diagonal(), "{layer}");
    }
    gl.ok();
    let to = into();
    for (from, depth) in [(3, 1), (-1, 1), (2, 2)] {
        gl.context.blit(&blit(
            (&samples, 0, boxed(from, depth)),
            (&to, 0, boxed(0, 1)),
            PIPE_MASK_RGBA,
        ));
        assert_eq!(gl.texels(&to, 0, 0, 4), [9; 64], "{depth} from {from}");
    }
    let status = gl.driver.shared.backend().status();
    assert_eq!(status, DeviceStatus::Ok);
}
