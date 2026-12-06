//! Random call sequences, seeded and replayable: each is recorded by the recording back end without
//! breaking a rule, and its call stream replayed on a new one gives the same stream, the same answers
//! and the same contents. `WCONTAINERS_GPU_SEQUENCES` sets how many (default 1000) and
//! `WCONTAINERS_GPU_SEED` the seed (default 0x5eed); the test prints both.

use crate::recorder::{contents, full};
use crate::{Call, replay, sequence};
use proptest::test_runner::{Config, RngAlgorithm, RngSeed, TestRunner};
use std::cell::Cell;
use std::collections::HashMap;
use wcontainers_gpu::draw::{ColorAttachment, LoadOp, PassDesc, StoreOp};
use wcontainers_gpu::format::Format;
use wcontainers_gpu::resource::{
    TextureDesc, TextureDimension, TextureUsage, TextureViewDesc, ViewDimension, WriteMode,
};
use wcontainers_gpu::{Gpu, MAX_COLOR_TARGETS};

fn knob(name: &str, default: u64) -> u64 {
    std::env::var(name).ok().map_or(default, |v| {
        let v = v.trim();
        match v.strip_prefix("0x") {
            Some(hex) => u64::from_str_radix(hex, 16),
            None => v.parse(),
        }
        .unwrap_or_else(|_| panic!("{name} is not a number: {v}"))
    })
}

#[test]
fn random_sequences_record_and_replay_identically() {
    let cases = knob("WCONTAINERS_GPU_SEQUENCES", 1000);
    let seed = knob("WCONTAINERS_GPU_SEED", 0x5eed);
    let mut runner = TestRunner::new(Config {
        cases: cases as u32,
        rng_algorithm: RngAlgorithm::ChaCha,
        rng_seed: RngSeed::Fixed(seed),
        failure_persistence: None,
        ..Config::default()
    });
    let ran = Cell::new(0u64);
    let calls = Cell::new(0usize);
    let dropped = Cell::new(0u64);
    // Multisampled passes, depth-stencil passes, indexed draws (and those dropped whole for fetching
    // past their stream, counted by the recorder), queries, scissored draws, tinted
    // draws, no-overwrite buffer writes made without waiting first, and texture writes that
    // discard, and that do not overwrite without waiting first; dispatches, vertex captures and
    // timestamps; copies within one subresource, and those of depth or stencil formats.
    let seen = Cell::new([0usize; 14]);
    let result = runner.run(&sequence::steps(40), |steps| {
        ran.set(ran.get() + 1);
        let mut r = full();
        let read = sequence::run(&mut r, &steps).expect("a step was refused");
        assert!(r.violations.is_empty(), "violations: {:?}", r.violations);
        calls.set(calls.get() + r.calls.len());
        dropped.set(dropped.get() + r.dropped_draws);
        let mut n = seen.get();
        // The sample count of each view's texture, for the passes (surface textures, not made by
        // create_texture, have one).
        let mut samples = HashMap::new();
        let mut formats = HashMap::new();
        let mut view_samples = HashMap::new();
        for (i, c) in r.calls.iter().enumerate() {
            let k = match c {
                Call::CreateTexture(d, Ok(t)) => {
                    samples.insert(*t, d.samples);
                    formats.insert(*t, d.format);
                    continue;
                }
                Call::CreateView(t, _, Ok(v)) => {
                    view_samples.insert(*v, samples.get(t).copied().unwrap_or(1));
                    continue;
                }
                Call::BeginPass(p) => {
                    if p.colors
                        .iter()
                        .flatten()
                        .any(|c| view_samples.get(&c.0).is_some_and(|&s| s > 1))
                    {
                        n[0] += 1;
                    }
                    if p.depth.is_some() {
                        n[1] += 1;
                    }
                    continue;
                }
                Call::Draw(d) if d.index.is_some() => 2,
                Call::BeginQuery(_) => 3,
                Call::Draw(d) if !d.scissors.is_empty() => 4,
                Call::Draw(d) if d.bindings[0].is_some() => 5,
                Call::WriteBuffer(.., WriteMode::NoOverwrite)
                    if !matches!(r.calls.get(i.wrapping_sub(1)), Some(Call::WaitFence(_))) =>
                {
                    6
                }
                Call::WriteTexture(.., WriteMode::Discard) => 7,
                Call::Dispatch(..) => 9,
                Call::CaptureVertices(..) => 10,
                Call::WriteTimestamp(..) => 11,
                Call::CopyTexture(s, d, _) if (s.0, s.1, s.2) == (d.0, d.1, d.2) => {
                    if formats.get(&s.0).is_some_and(|f| {
                        wcontainers_gpu::format::FORMAT_FACTS[*f as usize].depth_stencil
                    }) {
                        n[13] += 1;
                    }
                    12
                }
                Call::WriteTexture(.., WriteMode::NoOverwrite)
                    if !matches!(r.calls.get(i.wrapping_sub(1)), Some(Call::WaitFence(_))) =>
                {
                    8
                }
                _ => continue,
            };
            n[k] += 1;
        }
        seen.set(n);
        let again = replay(&r.calls);
        assert!(
            again.violations.is_empty(),
            "violations: {:?}",
            again.violations
        );
        assert_eq!(again.calls, r.calls);
        assert_eq!(again.dropped_draws, r.dropped_draws);
        assert_eq!(contents(&again), contents(&r));
        // The bytes the steps read back are in the stream's finish_read calls.
        let finished: Vec<_> = r
            .calls
            .iter()
            .filter_map(|c| match c {
                crate::Call::FinishRead(_, bytes) => Some(bytes.clone()),
                _ => None,
            })
            .collect();
        assert_eq!(finished, read);
        Ok(())
    });
    let n = seen.get();
    eprintln!(
        "random sequences: seed {seed:#x}, {} asked, {} run, {} calls, {} multisampled passes, \
         {} depth-stencil passes, {} indexed draws, {} queries, {} scissored draws, {} tinted \
         draws, {} no-overwrite writes without a wait, {} discarding texture writes, {} \
         no-overwrite texture writes without a wait, {} dispatches, {} vertex captures, {} \
         timestamps, {} copies within one subresource ({} of depth or stencil), {} draws dropped \
         for fetching past a stream",
        cases,
        ran.get(),
        calls.get(),
        n[0],
        n[1],
        n[2],
        n[3],
        n[4],
        n[5],
        n[6],
        n[7],
        n[8],
        n[9],
        n[10],
        n[11],
        n[12],
        n[13],
        dropped.get()
    );
    result.unwrap();
}

/// A replayed pass draws into the 3D slice its attachment names.
///
/// A pass clearing slice 1 of a 2 by 2 by 2 rgba8unorm texture to white, replayed on a new back end,
/// leaves slice 0 zero and slice 1 white, as the recorded one did.
#[test]
fn a_replayed_pass_clears_the_slice_it_was_given() {
    let mut r = full();
    let texture = r
        .create_texture(&TextureDesc {
            dimension: TextureDimension::D3,
            format: Format::Rgba8Unorm,
            width: 2,
            height: 2,
            depth_or_layers: 2,
            mip_levels: 1,
            samples: 1,
            usage: TextureUsage::RENDER | TextureUsage::COPY_SRC,
            cube: false,
            reinterpret: false,
        })
        .unwrap();
    let view = r
        .create_view(
            &texture,
            &TextureViewDesc {
                format: Format::Rgba8Unorm,
                dimension: ViewDimension::D3,
                base_mip: 0,
                mip_count: 1,
                base_layer: 0,
                layer_count: 1,
                stencil: false,
            },
        )
        .unwrap();
    let mut colors: [Option<ColorAttachment<'_, crate::Recorder>>; MAX_COLOR_TARGETS] =
        Default::default();
    colors[0] = Some(ColorAttachment {
        view: &view,
        depth_slice: 1,
        resolve: None,
        load: LoadOp::Clear([1.0f32.to_bits(); 4]),
        store: StoreOp::Store,
    });
    r.begin_pass(&PassDesc {
        colors,
        depth: None,
        empty: None,
        occlusion: None,
    });
    r.end_pass();
    assert!(r.violations.is_empty(), "violations: {:?}", r.violations);
    let again = replay(&r.calls);
    assert!(
        again.violations.is_empty(),
        "violations: {:?}",
        again.violations
    );
    let mut want = [0u8; 16].to_vec();
    want.extend([255u8; 16]);
    let held = |rec: &crate::Recorder| {
        contents(rec)
            .0
            .into_iter()
            .flatten()
            .find(|b| b.len() == 32)
    };
    assert_eq!(held(&r), Some(want.clone()));
    assert_eq!(held(&again), Some(want));
}
