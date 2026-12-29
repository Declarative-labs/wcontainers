//! Each part of each key the back end finds what it made by has a test that has two things made for keys unlike in that part alone, and
//! says what each use gives.

use super::writes::device;
use super::*;
use crate::draw::key_parts::Own;
use crate::draw::*;
use crate::fill::*;
use crate::memory::{SpareBufferKey, SpareTextureKey};
use crate::vertex::ShadowKey;
use wcontainers_gpu::state::{BlendDesc, DepthStencilDesc, RasterDesc, VertexLayoutDesc};
use wcontainers_gpu_conformance as shared;
use wcontainers_gpu_conformance::keys::{Told, each_part_has_its_test};

/// Holds the parts of a key to the tests named, those the back ends share and those of this one, or, of one after a `!`, to why no two
/// keys are unlike in it alone.
macro_rules! told_apart {
    ($key:ty: $(shared $shared:ident: $($a:literal)*;)* $(own $own:path: $($b:literal)*;)* $(!$never:literal: $why:literal;)*) => {
        each_part_has_its_test::<$key, Own>(
            &[
                $(Told {
                    name: stringify!($shared),
                    run: &|| shared::$shared(device()),
                    parts: &[$($a),*],
                },)*
                $(Told {
                    name: stringify!($own),
                    run: &$own,
                    parts: &[$($b),*],
                },)*
            ],
            &[$(($never, $why)),*],
        )
    };
}

#[test]
fn a_block_is_found_by_every_field_of_its_state() {
    told_apart! { BlendDesc:
        shared each_draw_takes_its_own_alpha_to_coverage: "alpha_to_coverage";
        shared a_blend_the_same_for_all_is_the_first_targets: "same_for_all";
        shared each_draw_takes_its_own_blend_block: "targets.blend" "targets.writes";
        shared each_draw_takes_each_field_of_its_own_blend:
            "targets.blend.first.src" "targets.blend.first.dst" "targets.blend.first.op"
            "targets.blend.second.src" "targets.blend.second.dst" "targets.blend.second.op";
        !"logic_op": "WebGPU has none: a block that asks for one is refused";
    }
    told_apart! { DepthStencilDesc:
        shared each_draw_takes_its_own_depth_and_stencil_block: "depth_compare" "stencil_read_mask" "stencil_write_mask";
        shared depth_writes_off_leave_the_depth: "depth_write";
        shared each_aspect_a_pass_only_reads_is_loaded_in_it: "stencil";
        shared each_draw_takes_each_field_of_each_face_of_its_own_stencil_block:
            "stencil.first.compare" "stencil.first.fail" "stencil.first.depth_fail" "stencil.first.pass"
            "stencil.second.compare" "stencil.second.fail" "stencil.second.depth_fail" "stencil.second.pass";
        !"depth_bounds": "WebGPU has no such test: a block that asks for one is refused";
    }
    told_apart! { RasterDesc:
        shared each_draw_takes_its_own_raster_block: "fill" "cull" "front" "depth_clip";
        shared each_draw_takes_each_field_of_its_own_depth_offset: "depth_bias" "depth_bias_slope" "depth_bias_clamp";
        shared each_draw_takes_its_own_scissor: "scissor";
        shared rasters_alike_but_for_their_fill_or_mask_draw_each_as_theirs: "sample_mask";
        !"line_width": "WebGPU draws lines of one width: a block that asks for another is refused";
        !"provoking": "WebGPU takes flat values from the first vertex: a block that asks for the last is refused";
        !"depth_minus_one": "WebGPU's clip space starts at nought: a block that asks for another is refused";
    }
    told_apart! { VertexLayoutDesc:
        shared layouts_alike_but_for_one_field_are_each_read_as_theirs:
            "streams" "streams.stride" "streams.step"
            "attributes" "attributes.location" "attributes.stream" "attributes.offset" "attributes.format";
    }
}

#[test]
fn a_pipeline_is_found_by_all_it_is_built_from() {
    told_apart! { PipelineKey:
        shared each_draw_runs_its_own_program: "program";
        shared each_draw_takes_its_own_blend_block: "blend";
        shared depth_is_written_only_where_both_tests_pass: "depth_stencil";
        shared each_draw_takes_its_own_raster_block: "raster";
        shared layouts_alike_but_for_one_field_are_each_read_as_theirs: "vertex_layout";
        shared each_target_takes_each_field_of_its_own_blend: "targets.colors";
        shared a_programs_depth_goes_nowhere_without_a_depth_target: "targets.depth_stencil";
        shared a_pass_without_attachments_has_the_size_it_names: "targets.samples";
        shared a_pass_without_attachments_is_none_into_a_target_alike: "own_target";
        shared draws_alike_but_for_their_topology_are_each_drawn_as_theirs: "topology";
        shared indexed_strips_restart_and_add_the_base_vertex: "strip_index";
        own packed_blend::pieces_of_a_strip_keep_their_face: "flipped";
        own bindings::layouts_follow_each_views_filterability: "layouts.unfilterable_textures";
    }
    told_apart! { ProgramLayoutKey:
        shared each_draw_runs_its_own_program: "program";
        shared a_dispatch_samples_a_colour_and_a_depth_in_turn: "sets.unfilterable_textures";
    }
    told_apart! { ComputeKey:
        shared a_dispatch_samples_a_colour_and_a_depth_in_turn: "sets.unfilterable_textures";
        own bindings::each_compute_pipeline_is_made_once: "program";
    }
}

#[test]
fn a_set_and_its_groups_are_found_by_what_they_hold() {
    told_apart! { Vec<SetEntry>:
        shared each_draw_reads_its_own_bindings: "object" "offset";
        shared each_draw_reads_its_own_set_above_the_first: "";
        own several::each_range_of_a_buffer_is_a_set_of_its_own: "size";
        own bindings::each_distinct_bind_group_layout_is_made_once: "binding";
        own shadow_counts::a_range_is_converted_again_after_it_is_written_through_a_set_of_its_own: "written";
    }
    told_apart! { SetGroupKey:
        shared each_draw_reads_its_own_set_above_the_first: "layout";
    }
    told_apart! { GroupKey:
        shared a_set_is_read_in_whichever_stage_a_program_reads_it: "layout";
        shared each_draw_reads_its_own_bindings: "entries.resource";
        own several::each_range_of_a_buffer_is_a_set_of_its_own: "entries.offset" "entries.size";
        !"entries": "a group has as many entries as its layout";
    }
    told_apart! { Vec<wgpu::BindGroupLayoutEntry>:
        shared each_draw_reads_its_own_set_above_the_first: "";
        shared programs_alike_but_for_a_sampler_read_each_through_its_own: "binding";
        shared programs_ask_a_texture_its_levels_and_samples: "ty";
        shared a_set_is_read_in_whichever_stage_a_program_reads_it: "visibility";
        !"count": "the interface has no arrays of bindings";
    }
}

#[test]
fn a_draw_of_the_back_ends_own_is_found_by_what_it_draws() {
    told_apart! { ClearKey:
        own clear_values::each_target_is_cleared_by_its_own_format_and_value: "index";
        own clear_values::clears_keep_their_bits_and_are_drawn_only_where_needed: "targets.colors";
        own clear_values::a_clear_drawn_meets_the_pass_it_is_in: "targets.depth_stencil" "targets.samples";
    }
    told_apart! { DepthKey:
        shared a_copy_within_one_depth_or_stencil_subresource_moves_the_region: "format" "source";
    }
    told_apart! { StencilKey:
        shared a_copy_within_one_depth_or_stencil_subresource_moves_the_region: "format";
    }
    told_apart! { EqualKey:
        shared a_copy_within_one_depth_or_stencil_subresource_moves_the_region: "format";
    }
    told_apart! { ReadKey:
        own fills::depth_and_stencil_by_draws_reach_each_layer: "read";
    }
    told_apart! { PresentKey:
        own fills::a_frame_presented_by_a_draw_keeps_its_colours: "format";
    }
    told_apart! { ResolveKey:
        own fills::a_resolve_by_a_draw_writes_the_samples_colour: "format";
    }
    told_apart! { ConvertKey:
        shared buffer_and_texture_copies_reach_the_3d_slices_they_name: "into" "volume";
        own copies::buffer_copies_take_each_layer_from_its_rows: "format";
    }
    told_apart! { QuantiseKey:
        shared a_draw_into_a_16_bit_packed_level_layer_or_slice_holds_its_bits: "format";
        shared a_resolve_into_a_packed_level_and_layer_holds_its_bits: "samples";
    }
}

#[test]
fn storage_is_found_by_what_it_must_share() {
    told_apart! { QuantiseCopyKey:
        shared a_resolve_into_a_packed_level_and_layer_holds_its_bits: "samples";
        own released::ever_other_sizes_and_offsets_hold_a_few: "width" "height";
    }
    told_apart! { OwnTargetKey:
        shared a_pass_without_attachments_has_the_size_it_names: "height" "samples";
        own released::ever_other_sizes_and_offsets_hold_a_few: "width";
    }
    told_apart! { ShadowKey:
        shared layouts_that_take_turns_over_one_stream_read_each_its_own: "layout";
        shared two_streams_from_one_place_are_each_read_as_theirs: "slot";
        own shadow_counts::shadows_go_with_their_buffer_or_layout: "buffer" "offset";
    }
    told_apart! { SpareBufferKey:
        own staging::the_pool_frees_and_destroys_storage_as_its_model_does: "size";
        own writes::byte_granular_buffer_operations_match_a_model: "usage";
    }
    told_apart! { SpareTextureKey:
        own staging::a_spare_texture_stands_in_for_one_like_it_alone:
            "size" "levels" "samples" "dimension" "format" "usage";
    }
}
