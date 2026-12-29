//! Each part of what the shared helpers find a built-in program, a temporary or a counting target by has a test that has two made on one
//! device for keys unlike in that part alone, and says what each use gives.

use super::{fast_paths, helpers};
use crate::{Recorder, RecorderConfig};
use wcontainers_gpu::StandaloneGpu;
use wcontainers_gpu::helpers::Builtin;
use wcontainers_gpu::passes::PooledKey;
use wcontainers_gpu_conformance as shared;
use wcontainers_gpu_conformance::keys::{Told, each_part_has_its_test};

fn device() -> Recorder {
    let Ok(recorder) = <Recorder as StandaloneGpu>::new(RecorderConfig { caps: None });
    recorder
}

#[test]
fn a_texture_of_a_pool_is_found_by_its_size_format_and_samples() {
    const PARTS: &[&str] = &["width", "height", "format", "samples"];
    let temporaries = Told {
        name: "the_pass_tracker_fits_each_target_differing_in_one_dimension",
        run: &|| shared::the_pass_tracker_fits_each_target_differing_in_one_dimension(device()),
        parts: PARTS,
    };
    let counted = Told {
        name: "the_occlusion_counter_uses_a_target_of_each_size_and_coverage",
        run: &|| shared::the_occlusion_counter_uses_a_target_of_each_size_and_coverage(device()),
        parts: PARTS,
    };
    for pool in [temporaries, counted] {
        each_part_has_its_test::<PooledKey, ()>(&[pool], &[]);
    }
}

#[test]
fn a_built_in_program_is_found_by_its_use_and_what_it_is_made_for() {
    each_part_has_its_test::<Builtin, ()>(
        &[
            Told {
                name: "levels_of_an_array_and_a_volume_take_turns",
                run: &|| shared::levels_of_an_array_and_a_volume_take_turns(device()),
                parts: &["dimension"],
            },
            Told {
                name: "levels_read_each_their_own_way_take_turns",
                run: &fast_paths::levels_read_each_their_own_way_take_turns,
                parts: &["read"],
            },
            Told {
                name: "each_built_in_program_is_made_once_among_several",
                run: &helpers::each_built_in_program_is_made_once_among_several,
                parts: &["kind"],
            },
            Told {
                name: "clear_rects_clear_each_kind_of_format_by_its_value",
                run: &|| shared::clear_rects_clear_each_kind_of_format_by_its_value(device()),
                parts: &["use"],
            },
        ],
        &[(
            "per_sample",
            "whether the device shades each sample decides it, so that no device makes both",
        )],
    );
}
