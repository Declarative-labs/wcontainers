//! Each part of each key the back end finds what it made by has a test that has two things made for keys unlike in that part alone, and
//! says what each use gives.

use crate::*;
use wcontainers_gpu_conformance as shared;
use wcontainers_gpu_conformance::keys::{Told, each_part_has_its_test};

/// Holds the parts of a key to the tests named, those the back ends share and those of this one, or, of one after a `!`, to why no two
/// keys are unlike in it alone.
macro_rules! told_apart {
    ($key:ty: $(shared $shared:ident: $($a:literal)*;)* $(own $own:path: $($b:literal)*;)* $(!$never:literal: $why:literal;)*) => {
        each_part_has_its_test::<$key, ()>(
            &[
                $(Told {
                    name: stringify!($shared),
                    run: &|| shared::$shared(state_set_once::device(&[])),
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
fn a_shader_and_a_program_are_found_by_what_they_are_made_of() {
    told_apart! { shader::ShaderText:
        shared each_draw_runs_its_own_program: "source";
        shared programs_alike_but_for_a_sampler_read_each_through_its_own: "textures";
        shared programs_alike_but_for_their_immediates_places_read_each_its_own: "immediates";
        !"stage": "the text of a vertex shader is none of a fragment shader's";
        !"blocks": "the text declares them";
        !"outputs": "the text declares them";
        !"targets": "the text declares the outputs they follow from";
        !"attributes": "the text declares them";
    }
    told_apart! { ProgramKey:
        shared a_stream_no_program_reads_may_go_unbound: "vertex";
        shared programs_alike_but_for_a_sampler_read_each_through_its_own: "fragment";
    }
    told_apart! { shader::ConvertedKey:
        own several::each_layouts_variant_is_made_once_and_goes_with_its_program: "converted";
    }
    told_apart! { shader::Capture:
        shared captures_write_location_outputs_packed_in_draw_order: "separate";
        own outcomes::a_capture_compiles_the_fragment_shader_only_where_it_draws: "rasterize";
    }
}

#[test]
fn a_framebuffer_is_found_by_every_attachment() {
    told_apart! { FramebufferKey:
        shared each_draw_takes_its_own_blend_block: "colors";
        shared texture_writes_land_and_read_back: "colors.texture" "colors.mip" "colors.layer";
        shared stencil_operations_and_tests: "depth_stencil";
        shared each_aspect_a_pass_only_reads_is_loaded_in_it:
            "depth_stencil.texture" "depth_stencil.mip" "depth_stencil.layer";
    }
    told_apart! { wcontainers_gpu::draw::EmptyPass:
        shared a_pass_without_attachments_has_the_size_it_names: "height" "samples";
        own outcomes::passes_without_attachments_hold_the_storage_of_a_few_sizes: "width";
    }
}

#[test]
fn a_program_of_the_back_ends_own_is_found_by_what_it_moves() {
    told_apart! { CopyKey:
        shared typeless_group_copies_keep_every_bit: "from" "into";
        shared a_24_bit_depth_level_and_a_texel_off_its_origin_copy_out_as_written: "target";
    }
    told_apart! { FetchParts:
        shared a_copy_of_nothing_changes_nothing: "shape";
        own outcomes::each_draw_reads_the_aspect_its_view_names: "stencil";
    }
    told_apart! { StencilWriteParts:
        shared stencil_writes_land_in_the_level_and_layer_they_name: "array";
    }
}
