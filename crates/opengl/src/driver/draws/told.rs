//! Each part of each key the driver finds what it made by has a test that has two things made for keys unlike in that part alone, and
//! says what each use gives; the parts of what a program is converted for are `kept`'s own.

use super::*;
use crate::blit::{Aspects, Channels, Shape};
use crate::draw::tests::Own;
use crate::draw::{ProgramKey, SquaresKey, StagedKey, TessellatedKey};
use crate::states::{BlendKey, LayoutKey, RasterKey};
use wcontainers_gpu_conformance::keys::{Told, each_part_has_its_test};

/// Holds the parts of a key to the tests named, each run on WebGPU, or, of one after a `!`, to why no two keys are unlike in it alone.
macro_rules! told_apart {
    ($key:ty: $($test:path: $($part:literal)*;)* $(!$never:literal: $why:literal;)*) => {
        each_part_has_its_test::<$key, Own>(
            &[$(Told {
                name: stringify!($test),
                run: &|| given_back(webgpu(), $test),
                parts: &[$($part),*],
            }),*],
            &[$(($never, $why)),*],
        )
    };
}

#[test]
fn a_program_is_found_by_both_its_programs() {
    told_apart! { ProgramKey:
        counts::a_fan_or_a_loop_is_counted_as_it_is_drawn: "first.shader";
        turns::a_count_goes_by_the_programs_bound_then: "first.variant" "fragment.shader" "fragment.variant";
    }
}

#[test]
fn a_stage_helper_is_found_by_its_programs_and_its_streams() {
    told_apart! { StagedKey:
        turns::programs_that_take_turns_run_each_as_it_says: "vertex.shader" "geometry.shader";
        kept::channels_are_those_of_the_view_bound_then: "vertex.variant" "geometry.variant";
        ways::every_way_draws_the_same_cells: "streams";
        !"geometry": "a vertex program run alone is converted for its records' own position, and one before a geometry program not";
    }
}

#[test]
fn a_tessellated_draws_helper_is_found_by_its_programs_and_its_streams() {
    told_apart! { TessellatedKey:
        turns::programs_that_take_turns_run_each_as_it_says:
            "vertex.shader" "control.shader" "evaluation.shader" "geometry.shader";
        kept::channels_are_those_of_the_view_bound_then:
            "vertex.variant" "control.variant" "evaluation.variant" "geometry.variant";
        ways::every_way_draws_the_same_cells: "streams";
        each::a_geometry_program_comes_and_goes_behind_a_patch: "geometry";
    }
}

#[test]
fn squares_are_found_by_their_program_and_their_place() {
    told_apart! { SquaresKey:
        squares::a_coordinate_goes_after_every_value_either_program_names: "at";
        ways::every_way_draws_the_same_cells: "program";
    }
}

#[test]
fn a_states_blocks_are_found_by_what_a_draw_asks_of_them() {
    told_apart! { BlendKey:
        turns::a_blend_state_blends_the_targets_set_then_that_blend: "blending";
        kept::a_blend_weighs_by_the_constant_set_then: "second_source";
    }
    told_apart! { RasterKey:
        blits::samples_that_do_not_average_give_their_first: "sample_mask" "culled";
    }
    told_apart! { LayoutKey:
        called::a_stream_past_its_buffers_end_harms_nothing: "pulled";
    }
}

#[test]
fn a_blits_program_and_blocks_are_found_by_what_it_writes() {
    told_apart! { Shape:
        blits::samples_that_do_not_average_give_their_first: "writes" "samples" "takes";
        blits::a_blit_into_another_format_keeps_the_values: "kind";
        blits::a_blit_between_volumes_takes_the_slices_under_it: "volume" "linear";
        blits::a_blit_writes_the_channels_it_names: "swizzle";
    }
    told_apart! { Channels:
        turns::a_blit_writes_the_channels_asked_for_then: "writes";
    }
    told_apart! { Aspects:
        blits::samples_that_do_not_average_give_their_first: "depth" "stencil";
    }
}
