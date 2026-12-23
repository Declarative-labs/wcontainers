//! Early depth and stencil tests run by the program, beside each comparison worked out here.

use super::*;
use wcontainers_gpu::resource::CompareFn;

fn tested(samples: u8, extra: VariantFlags) -> (Program, VariantKey) {
    let program = program(
        ShaderStage::Fragment,
        &[],
        "@fragment fn main(@location(0) c: vec4<f32>) -> @location(0) vec4<f32> { return c; }",
    );
    let key = VariantKey {
        samples,
        ..flags(VariantFlags::EARLY_TESTS | extra)
    };
    (program, key)
}

/// Whether `a` passes against `b`, by Direct3D's comparison functions; a test that is off passes.
fn passes<T: PartialOrd>(compare: Option<CompareFn>, a: T, b: T) -> bool {
    use CompareFn as C;
    match compare {
        None | Some(C::Always) => true,
        Some(C::Never) => false,
        Some(C::Less) => a < b,
        Some(C::Equal) => a == b,
        Some(C::LessEqual) => a <= b,
        Some(C::Greater) => a > b,
        Some(C::NotEqual) => a != b,
        Some(C::GreaterEqual) => a >= b,
    }
}

const COMPARISONS: [Option<CompareFn>; 9] = {
    use CompareFn as C;
    [
        None,
        Some(C::Never),
        Some(C::Less),
        Some(C::Equal),
        Some(C::LessEqual),
        Some(C::Greater),
        Some(C::NotEqual),
        Some(C::GreaterEqual),
        Some(C::Always),
    ]
};

/// What one pixel's tests see: its depth, slopes and side, the stored depths and stencils of its
/// samples, and the covered ones.
struct Pixel {
    z: f32,
    slopes: [f32; 2],
    front: bool,
    depths: [f32; 4],
    stencils: [u32; 4],
    covered: u32,
}

/// Whether `program` keeps the pixel at (10, 20), under depth, front and back stencil comparisons, a
/// stencil reference and a read mask.
fn kept(
    program: &Program,
    codes: [Option<CompareFn>; 3],
    [reference, mask]: [u32; 2],
    pixel: &Pixel,
) -> bool {
    let code = |c: Option<CompareFn>| c.map_or(0, |c| c as u32);
    let [depth, front, back] = codes.map(code);
    let tests = Value::Parts(alloc::vec![
        parts(u, &[depth, front, back, reference]),
        parts(u, &[mask, 77, 77, 77]),
    ]);
    let machine = program.machine(|value| match value {
        HelperValue::EarlyTests => tests.clone(),
        // One unit of a step of 1/8, which no clamp holds.
        HelperValue::DepthBias => vec4([1.0, 0.0, 0.0, 0.125]),
        other => panic!("{other:?}"),
    });
    let [stored, stencil] = ["early_depth", "early_stencil"].map(|name| machine.named(name));
    let multi = built_sample(program);
    let mut machine = machine.textured(move |t| {
        let Texture::Load {
            image,
            coordinate,
            sample,
            level,
            ..
        } = t
        else {
            panic!("{t:?}")
        };
        assert_eq!(coordinate.words(), [10, 20]);
        assert_eq!(level, &(!multi).then(|| u(0)));
        assert_eq!(sample.is_some(), multi);
        let sample = sample.as_ref().map_or(0, Value::bits) as usize;
        match *image {
            image if image == stored => f(pixel.depths[sample]),
            image if image == stencil => parts(u, &[pixel.stencils[sample], 88, 88, 88]),
            _ => panic!("{t:?}"),
        }
    });
    let [dx, dy] = pixel.slopes;
    let end = machine.enter(program.arguments(|binding| match binding {
        Binding::Location { .. } => vec4([0.5; 4]),
        Binding::BuiltIn(BuiltIn::FrontFacing) => b(pixel.front),
        Binding::BuiltIn(BuiltIn::SampleMask) => u(pixel.covered),
        Binding::BuiltIn(BuiltIn::Position { .. }) => Value::Parts(alloc::vec![
            slope([10.5, 11.5, 10.5]),
            slope([20.5, 20.5, 21.5]),
            slope([pixel.z, pixel.z + dx, pixel.z + dy]),
            f(1.0),
        ]),
        other => panic!("{other:?}"),
    }));
    match end {
        End::Killed => false,
        end => {
            assert_eq!(located(&program.outputs(end), 0), &vec4([0.5; 4]));
            true
        }
    }
}

/// Whether the program reads a multisampled attachment.
fn built_sample(program: &Program) -> bool {
    let m = &program.module;
    let depth = Machine::new(m).named("early_depth");
    matches!(
        m.types[m.global_variables[depth].ty].inner,
        TypeInner::Image {
            class: ImageClass::Depth { multi: true },
            ..
        }
    )
}

/// Every comparison of the depth, and of the stencil of the side facing the viewer after the read
/// mask, keeps the pixel exactly where Direct3D's does: the pixel's own depth or the reference
/// against the stored value.
#[test]
fn each_comparison_keeps_what_direct3ds_does() {
    let (program, key) = tested(1, VariantFlags::empty());
    let program = program.rewritten(&key);
    for compare in COMPARISONS {
        for stored in [0.25, 0.5, 0.75] {
            let pixel = |front, stencil| Pixel {
                z: 0.5,
                slopes: [0.0; 2],
                front,
                depths: [stored; 4],
                stencils: [stencil; 4],
                covered: 1,
            };
            let got = kept(&program, [compare, None, None], [0, 0xff], &pixel(true, 0));
            assert_eq!(got, passes(compare, 0.5, stored), "{compare:?} {stored}");
        }
        for stencil in [0x13, 0x15, 0x17, 0xf5] {
            for front in [true, false] {
                let other = Some(CompareFn::Never);
                let codes = match front {
                    true => [None, compare, other],
                    false => [None, other, compare],
                };
                let pixel = Pixel {
                    z: 0.5,
                    slopes: [0.0; 2],
                    front,
                    depths: [0.5; 4],
                    stencils: [stencil; 4],
                    covered: 1,
                };
                let got = kept(&program, codes, [0x25, 0x0f], &pixel);
                let want = passes(compare, 0x25 & 0x0f, stencil & 0x0f);
                assert_eq!(got, want, "{compare:?} {stencil:#x}, front {front}");
            }
        }
    }
}

/// With four samples the pixel stays where any covered sample passes, each tested at its own place on
/// the triangle's plane against its own stored values: each sample in turn alone, just before and just
/// behind what is stored there, covered and not.
#[test]
fn a_covered_sample_that_passes_keeps_the_pixel() {
    let (program, key) = tested(4, VariantFlags::empty());
    let program = program.rewritten(&key);
    let slopes = [0.25, -0.0625];
    let z = |s: usize| 0.5 + slopes[0] * SAMPLES[s][0] + slopes[1] * SAMPLES[s][1];
    let codes = [Some(CompareFn::Less), Some(CompareFn::Equal), None];
    let step = 1.0 / 1024.0;
    for s in 0..4 {
        for (offset, stencil, covered, want) in [
            (step, 5, 1 << s, true),
            (step, 5, 0b1111, true),
            (-step, 5, 0b1111, false),
            (step, 6, 0b1111, false),
            (step, 5, 0b1111 ^ 1 << s, false),
        ] {
            // Every other sample is behind what is stored.
            let mut depths = [0.0; 4];
            depths[s] = z(s) + offset;
            let mut stencils = [5; 4];
            stencils[s] = stencil;
            let pixel = Pixel {
                z: 0.5,
                slopes,
                front: true,
                depths,
                stencils,
                covered,
            };
            let got = kept(&program, codes, [5, 0xff], &pixel);
            assert_eq!(got, want, "sample {s}, {offset}, {stencil}, {covered:b}");
        }
    }
}

/// The tests know one sample and four: another count is refused by name, and so is a program run per
/// sample into four, which sees its own sample alone.
#[test]
fn early_tests_take_one_sample_or_four() {
    let refused = |samples: u8, per_sample: bool| {
        let (mut program, key) = tested(samples, VariantFlags::empty());
        if let StageExtras::Pixel {
            per_sample: own, ..
        } = &mut program.reflection.extras
        {
            *own = per_sample;
        }
        program.refused(&key)
    };
    let name = |name| Some(ConvertError::Unsupported(name));
    for per_sample in [false, true] {
        assert_eq!(refused(0, per_sample), name(crate::refusal::SAMPLE_COUNT));
        assert_eq!(refused(1, per_sample), None);
        assert_eq!(
            refused(2, per_sample),
            name(crate::refusal::EARLY_TESTS_SAMPLES)
        );
    }
    assert_eq!(refused(4, false), None);
    assert_eq!(
        refused(4, true),
        name(crate::refusal::EARLY_TESTS_PER_SAMPLE)
    );
}

/// The depth tested early is the one the pixel's depth bias has been added to.
#[test]
fn early_tests_see_the_biased_depth() {
    use CompareFn as C;
    let (program, key) = tested(1, VariantFlags::DEPTH_BIAS);
    let biased = program.rewritten(&key);
    let (program, key) = tested(1, VariantFlags::empty());
    let plain = program.rewritten(&key);
    let pixel = |stored: f32| Pixel {
        z: 0.5,
        slopes: [0.0, 0.0],
        front: true,
        depths: [stored; 4],
        stencils: [0; 4],
        covered: 1,
    };
    let equal = |program: &Program, stored: f32| {
        kept(
            program,
            [Some(C::Equal), None, None],
            [0, 0xff],
            &pixel(stored),
        )
    };
    for (stored, with, without) in [(0.5, false, true), (0.625, true, false)] {
        assert_eq!(equal(&biased, stored), with, "{stored}");
        assert_eq!(equal(&plain, stored), without, "{stored}");
    }
}
