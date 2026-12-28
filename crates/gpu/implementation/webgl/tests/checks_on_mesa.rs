//! The back end's own checks (checks.rs) on the system's OpenGL ES 3 context (Mesa's, through the EGL
//! library `WCONTAINERS_EGL_FOLDER` names, as tests/conformance.rs runs): every one the Windows suite
//! runs but eight (listed below), and the routes no shared suite test takes on this host: signed
//! normalised texels drawn into (EXT_render_snorm) and copied by a draw; a view from a raised base
//! level loaded and sampled in one draw, which loads through the sampled unit (Chrome's SwiftShader
//! loads another level there); the float targets of a device keeping special values; that no format
//! which is no target reports a target's uses; and the GLSL ES 3.00 stand-ins for gathers and bit
//! functions.
//! A check whose route ran nothing fails here, since these run for that route alone.
#![cfg(target_os = "linux")]

/// The host the checks name: the back end on the system's EGL library, and no window.
mod host {
    use wcontainers_gpu::{Gpu, StandaloneGpu, error::DeviceStatus};

    /// The device the checks run on: the back end on the OpenGL ES crate's direct implementation.
    pub type Backend = wcontainers_gpu_webgl::Gl<wcontainers_opengl_es_direct::OpenGlEsContext>;

    /// A new device on the system's EGL library.
    pub fn make() -> Backend {
        make_without(&[])
    }

    /// A new device on the system's EGL library that treats the WebGL extensions `off` as missing.
    pub fn make_without(off: &[&str]) -> Backend {
        let mut b = Backend::new(wcontainers_gpu_webgl::GlConfig {
            egl: None,
            off: off.iter().map(|name| name.to_string()).collect(),
        })
        .expect("an OpenGL ES 3.0 context from the system's EGL library");
        assert_eq!(
            b.status(),
            DeviceStatus::Ok,
            "the back end was lost as it was made: {}",
            b.last_log()
        );
        b
    }

    /// No check run here presents, so there is no window.
    pub fn window(_: &mut Backend) -> u32 {
        unreachable!("no check run on this host presents")
    }

    /// No check run here presents, so nothing is shown.
    pub fn shown(_: &mut Backend, _: u32) -> Vec<u8> {
        unreachable!("no check run on this host presents")
    }

    /// A clock's reading.
    pub fn milliseconds() -> f64 {
        START.elapsed().as_secs_f64() * 1000.0
    }

    /// When the clock was first read.
    static START: std::sync::LazyLock<std::time::Instant> =
        std::sync::LazyLock::new(std::time::Instant::now);
}

#[allow(
    dead_code,
    unused_imports,
    reason = "eight of checks.rs's checks do not run here"
)]
#[path = "../examples/common/checks.rs"]
mod checks;
#[allow(
    dead_code,
    unused_imports,
    reason = "the checks run here use a part of the kit"
)]
#[path = "../examples/common/kit.rs"]
mod kit;

/// Runs `check` once (seed 0); its route must have run.
fn reached(check: fn()) {
    checks::seeded(check, 0, 1);
    let why = checks::take_not_run();
    assert!(why.is_empty(), "the check's route ran nothing here: {why}");
}

#[test]
fn signed_normalised_texels_drawn_then_copied() {
    reached(checks::signed_normalised_texels_drawn_then_copied);
}

#[test]
fn a_wait_for_a_fence_ends_with_the_work_before_it() {
    reached(checks::a_wait_for_a_fence_ends_with_the_work_before_it);
}

#[test]
fn signed_normalised_minimum_judged_by_whole_components() {
    reached(checks::signed_normalised_minimum_judged_by_whole_components);
}

#[test]
fn signed_normalised_levels_drawn_read_back_at_their_level() {
    reached(checks::signed_normalised_levels_drawn_read_back_at_their_level);
}

#[test]
fn signed_normalised_marks_follow_each_level() {
    reached(checks::signed_normalised_marks_follow_each_level);
}

#[test]
fn regions_outside_their_level_lose_the_device() {
    reached(checks::regions_outside_their_level_lose_the_device);
}

#[test]
fn a_view_in_another_format_reads_every_level_and_slice() {
    reached(checks::a_view_in_another_format_reads_every_level_and_slice);
}

#[test]
fn a_draw_after_an_own_fetch_reads_its_views_levels() {
    reached(checks::a_draw_after_an_own_fetch_reads_its_views_levels);
}

#[test]
fn mips_of_a_format_not_filtered_are_drawn_and_filtered_in_the_program() {
    reached(checks::mips_of_a_format_not_filtered_are_drawn_and_filtered_in_the_program);
}

#[test]
fn loads_count_levels_from_the_view() {
    reached(checks::loads_count_levels_from_the_view);
}

#[test]
fn a_view_from_a_raised_level_is_loaded_and_sampled_in_one_draw() {
    reached(checks::a_view_from_a_raised_level_is_loaded_and_sampled_in_one_draw);
}

#[test]
fn gathers_equal_their_footprints() {
    reached(checks::gathers_equal_their_footprints);
}

#[test]
fn cube_gathers_at_ties_take_the_sampled_faces_footprint() {
    reached(checks::cube_gathers_at_ties_take_the_sampled_faces_footprint);
}

#[test]
fn formats_that_are_no_target_report_no_target_use() {
    reached(checks::formats_that_are_no_target_report_no_target_use);
}

#[test]
fn bit_operations_equal_their_definition() {
    reached(checks::bit_operations_equal_their_definition);
}

#[test]
fn sizes_of_arrays_and_3d_textures_count_from_the_view() {
    reached(checks::sizes_of_arrays_and_3d_textures_count_from_the_view);
}

/// Mesa's draws keep infinities and NaNs in every float target (MEASURED by the probe's own draws), so the
/// back end reports drawing, blending, resolving and Mesa's sample counts for each, which a device losing
/// them (ANGLE on SwiftShader) has withdrawn.
#[test]
fn float_targets_of_a_device_keeping_special_values_report_drawing() {
    use wcontainers_gpu::{Gpu, caps::FormatUse, format::Format};
    let b = host::make();
    let formats = b.caps().formats.clone();
    for format in [
        Format::R16Float,
        Format::Rg16Float,
        Format::Rgba16Float,
        Format::Rg11b10Float,
    ] {
        let at = format as usize;
        let uses = FormatUse::RENDER | FormatUse::BLEND | FormatUse::RESOLVE;
        assert!(
            formats.uses[at].contains(uses),
            "{format:?} reports {:?}",
            formats.uses[at]
        );
        assert!(
            formats.samples[at] > 1,
            "{format:?} reports sample counts {:#x}",
            formats.samples[at]
        );
    }
}

/// Programs run per sample only with both OES_sample_variables and
/// OES_shader_multisample_interpolation, which Mesa names: a device treating either as missing
/// lacks SAMPLE_SHADING.
#[test]
fn sample_shading_needs_both_sample_extensions() {
    use wcontainers_gpu::{Gpu, caps::Features};
    assert!(
        host::make()
            .caps()
            .features
            .contains(Features::SAMPLE_SHADING)
    );
    for off in [
        "OES_sample_variables",
        "OES_shader_multisample_interpolation",
    ] {
        let b = host::make_without(&[off]);
        assert!(
            !b.caps().features.contains(Features::SAMPLE_SHADING),
            "without {off}"
        );
    }
}

/// A format is resolved exactly where it is drawn with several samples and holds no integers
/// (WebGPU's rule): every format of Mesa's caps.
#[test]
fn formats_resolve_where_multisampled_and_not_integer() {
    use wcontainers_gpu::{
        Gpu,
        caps::FormatUse,
        format::{FORMAT_FACTS, FormatKind},
    };
    let b = host::make();
    let formats = b.caps().formats.clone();
    let mut resolved = 0;
    for (at, facts) in FORMAT_FACTS.iter().enumerate() {
        let want = formats.samples[at] > 1 && facts.kind == FormatKind::Float;
        assert_eq!(
            formats.uses[at].contains(FormatUse::RESOLVE),
            want,
            "format {at}: {:?}, samples {:#x}",
            formats.uses[at],
            formats.samples[at]
        );
        resolved += usize::from(want);
    }
    assert!(resolved > 0);
}

// Every other check of checks.rs the Windows suite runs, here on Mesa too, except eight: two present
// (no window here: `present_shows_the_frame`, `bgra_surfaces_present`); two whose features Mesa's context lacks (`clip_and_cull_distances`,
// `polygons_filled_with_lines`); and four whose 16-bit float texels Mesa's copies quiet (a
// signalling NaN's 0x7c01 read back as 0x7e01, MEASURED): `copies_within_a_typeless_group`,
// `copies_within_one_subresource`, `cube_faces_copied_between_typeless_formats` and
// `half_floats_read_back_as_stored`.

#[test]
fn host_copies_follow_every_route_that_changes_a_level() {
    reached(checks::host_copies_follow_every_route_that_changes_a_level);
}

#[test]
fn each_target_of_a_pass_is_replaced_by_its_own_load_op() {
    reached(checks::each_target_of_a_pass_is_replaced_by_its_own_load_op);
}

#[test]
fn a_cleared_slice_replaces_only_a_level_of_one_slice() {
    reached(checks::a_cleared_slice_replaces_only_a_level_of_one_slice);
}

#[test]
fn each_level_keeps_its_own_smallest_value_mark() {
    reached(checks::each_level_keeps_its_own_smallest_value_mark);
}

#[test]
fn a_minimum_past_the_first_row_or_layer_is_found() {
    reached(checks::a_minimum_past_the_first_row_or_layer_is_found);
}

#[test]
fn mips_of_a_format_not_rendered_lose_the_device() {
    reached(checks::mips_of_a_format_not_rendered_lose_the_device);
}

#[test]
fn mips_of_one_value_keep_it_where_generate_mipmap_cannot_serve() {
    reached(checks::mips_of_one_value_keep_it_where_generate_mipmap_cannot_serve);
}

#[test]
fn vertex_and_instance_numbers_include_the_bases() {
    reached(checks::vertex_and_instance_numbers_include_the_bases);
}

#[test]
fn streams_read_at_their_offsets() {
    reached(checks::streams_read_at_their_offsets);
}

#[test]
fn fans_and_rewritten_indices_keep_their_numbers() {
    reached(checks::fans_and_rewritten_indices_keep_their_numbers);
}

#[test]
fn a_loop_of_guest_indices_without_restart_keeps_its_largest_index() {
    reached(checks::a_loop_of_guest_indices_without_restart_keeps_its_largest_index);
}

#[test]
fn immediates_of_every_type_reach_the_program() {
    reached(checks::immediates_of_every_type_reach_the_program);
}

#[test]
fn uniform_blocks_read_their_own_buffers_and_ranges() {
    reached(checks::uniform_blocks_read_their_own_buffers_and_ranges);
}

#[test]
fn sampled_views_read_only_their_levels() {
    reached(checks::sampled_views_read_only_their_levels);
}

#[test]
fn a_draw_without_streams_after_a_streams_buffer_is_destroyed() {
    reached(checks::a_draw_without_streams_after_a_streams_buffer_is_destroyed);
}

#[test]
fn blend_constants_weigh_each_channel() {
    reached(checks::blend_constants_weigh_each_channel);
}

#[test]
fn discard_then_no_overwrite_writes() {
    reached(checks::discard_then_no_overwrite_writes);
}

#[test]
fn depth_and_stencil_read_back() {
    reached(checks::depth_and_stencil_read_back);
}

#[test]
fn stencil_sampled_and_read_back() {
    reached(checks::stencil_sampled_and_read_back);
}

#[test]
fn depth_and_stencil_written_read_back_as_written() {
    reached(checks::depth_and_stencil_written_read_back_as_written);
}

#[test]
fn copies_between_depth_and_colour_formats() {
    reached(checks::copies_between_depth_and_colour_formats);
}

#[test]
fn copies_between_index_and_data_buffers() {
    reached(checks::copies_between_index_and_data_buffers);
}

#[test]
fn fractional_viewports_are_refused() {
    reached(checks::fractional_viewports_are_refused);
}

#[test]
fn viewports_past_their_bounds_are_refused() {
    reached(checks::viewports_past_their_bounds_are_refused);
}

#[test]
fn immediates_reach_both_stages() {
    reached(checks::immediates_reach_both_stages);
}

#[test]
fn packed_vertex_formats_are_converted() {
    reached(checks::packed_vertex_formats_are_converted);
}

#[test]
fn timestamps_and_their_disjoint_flag() {
    reached(checks::timestamps_and_their_disjoint_flag);
}

#[test]
fn multisampled_copies_resolve_as_their_source() {
    reached(checks::multisampled_copies_resolve_as_their_source);
}

#[test]
fn fractional_depth_bias() {
    reached(checks::fractional_depth_bias);
}

#[test]
fn two_devices_on_one_thread_keep_their_own_objects() {
    reached(checks::two_devices_on_one_thread_keep_their_own_objects);
}

#[test]
fn programs_of_equal_shaders_draw_until_each_is_destroyed() {
    reached(checks::programs_of_equal_shaders_draw_until_each_is_destroyed);
}

#[test]
fn depth_textures_compared_and_read_plainly() {
    reached(checks::depth_textures_compared_and_read_plainly);
}

#[test]
fn linear_values_interpolate_in_window_space() {
    reached(checks::linear_values_interpolate_in_window_space);
}

#[test]
fn programs_run_per_sample_and_write_the_sample_mask() {
    reached(checks::programs_run_per_sample_and_write_the_sample_mask);
}

#[test]
fn special_float_values_keep_their_bits() {
    reached(checks::special_float_values_keep_their_bits);
}

#[test]
fn lists_draw_the_largest_index_as_a_vertex() {
    reached(checks::lists_draw_the_largest_index_as_a_vertex);
}

#[test]
fn constant_alpha_blends() {
    reached(checks::constant_alpha_blends);
}

#[test]
fn vertices_captured_with_and_without_rasterising() {
    reached(checks::vertices_captured_with_and_without_rasterising);
}

#[test]
fn block_compressed_and_shared_exponent_textures_read_back_as_written() {
    reached(checks::block_compressed_and_shared_exponent_textures_read_back_as_written);
}

#[test]
fn block_compressed_textures_decoded_load_as_the_gpu_decodes_them() {
    reached(checks::block_compressed_textures_decoded_load_as_the_gpu_decodes_them);
}

#[test]
fn two_pixel_formats_load_each_pixels_green() {
    reached(checks::two_pixel_formats_load_each_pixels_green);
}

#[test]
fn timestamps_and_float_blits_follow_their_switches() {
    reached(checks::timestamps_and_float_blits_follow_their_switches);
}

#[test]
fn blend_blocks_webgl_cannot_draw_are_refused() {
    reached(checks::blend_blocks_webgl_cannot_draw_are_refused);
}

#[test]
fn a_resolve_into_a_level_kept_on_the_host_replaces_it() {
    reached(checks::a_resolve_into_a_level_kept_on_the_host_replaces_it);
}

#[test]
fn every_format_kept_on_the_host_reads_back_what_a_pass_drew() {
    reached(checks::every_format_kept_on_the_host_reads_back_what_a_pass_drew);
}

#[test]
fn interpolated_bc4_and_bc5_values() {
    reached(checks::interpolated_bc4_and_bc5_values);
}

#[test]
fn fragment_depth_follows_the_clip_convention() {
    reached(checks::fragment_depth_follows_the_clip_convention);
}

#[test]
fn captured_indices_drawn_both_ways() {
    reached(checks::captured_indices_drawn_both_ways);
}

#[test]
fn strips_fans_loops_and_indexed_draws_captured_in_list_order() {
    reached(checks::strips_fans_loops_and_indexed_draws_captured_in_list_order);
}

#[test]
fn absent_features_are_refused() {
    reached(checks::absent_features_are_refused);
}

#[test]
fn copies_into_and_out_of_host_kept_textures() {
    reached(checks::copies_into_and_out_of_host_kept_textures);
}

#[test]
fn srgb_views_of_block_compressed_textures() {
    reached(checks::srgb_views_of_block_compressed_textures);
}

#[test]
fn bgra_textures_keep_their_byte_order() {
    reached(checks::bgra_textures_keep_their_byte_order);
}

#[test]
fn bgrx_textures_hold_alpha_one() {
    reached(checks::bgrx_textures_hold_alpha_one);
}

#[test]
fn srgb_copies_keep_every_byte() {
    reached(checks::srgb_copies_keep_every_byte);
}

#[test]
fn sampled_views_are_whole_textures_of_one_mip_range() {
    reached(checks::sampled_views_are_whole_textures_of_one_mip_range);
}

#[test]
fn generate_mipmap_equals_the_draws() {
    reached(checks::generate_mipmap_equals_the_draws);
}

#[test]
fn sixteen_bit_normalised_formats_follow_their_extension() {
    reached(checks::sixteen_bit_normalised_formats_follow_their_extension);
}

#[test]
fn signed_normalised_formats_follow_their_extension() {
    reached(checks::signed_normalised_formats_follow_their_extension);
}

#[test]
fn levels_stay_as_written_while_others_are_read_and_drawn() {
    reached(checks::levels_stay_as_written_while_others_are_read_and_drawn);
}

#[test]
fn passes_without_attachments_rasterise() {
    reached(checks::passes_without_attachments_rasterise);
}

#[test]
fn independent_blends_per_target() {
    reached(checks::independent_blends_per_target);
}

#[test]
fn second_source_blends() {
    reached(checks::second_source_blends);
}

#[test]
fn depth_clamped_to_the_viewport_range() {
    reached(checks::depth_clamped_to_the_viewport_range);
}

#[test]
fn depth_bias_clamped() {
    reached(checks::depth_bias_clamped);
}

#[test]
fn mirror_once_addressing() {
    reached(checks::mirror_once_addressing);
}

#[test]
fn points_sized_by_the_program() {
    reached(checks::points_sized_by_the_program);
}

#[test]
fn broken_rules_lose_the_device() {
    reached(checks::broken_rules_lose_the_device);
}

#[test]
fn multisampled_textures_that_break_a_rule_are_refused() {
    reached(checks::multisampled_textures_that_break_a_rule_are_refused);
}

#[test]
fn stages_past_the_uniform_buffer_limit_are_refused() {
    reached(checks::stages_past_the_uniform_buffer_limit_are_refused);
}

#[test]
fn copies_within_one_float_format_take_the_probed_route() {
    reached(checks::copies_within_one_float_format_take_the_probed_route);
}

/// The shared rule for state blocks needing a feature, on a device made with every WebGL extension
/// that gives one of those features left unused, so that each block is judged where its feature is
/// absent as well as (in the shared suite) where Mesa has it.
#[test]
fn states_needing_a_feature_are_judged_with_their_extensions_unused() {
    use wcontainers_gpu::{Gpu, caps::Features};
    let off = [
        "WEBGL_polygon_mode",
        "WEBGL_provoking_vertex",
        "EXT_depth_clamp",
        "EXT_polygon_offset_clamp",
        "OES_draw_buffers_indexed",
        "WEBGL_blend_func_extended",
        "EXT_clip_control",
    ];
    let b = host::make_without(&off);
    let gone = Features::POLYGON_MODE
        | Features::PROVOKING_VERTEX_FIRST
        | Features::DEPTH_CLAMP
        | Features::DEPTH_BIAS_CLAMP
        | Features::INDEPENDENT_BLEND
        | Features::DUAL_SOURCE_BLEND
        | Features::CLIP_DEPTH_ZERO_ONE;
    assert_eq!(
        b.caps().features & gone,
        Features::empty(),
        "features left with their extensions unused"
    );
    wcontainers_gpu_conformance::states_needing_a_feature_are_made_exactly_when_it_is_reported(b);
}

/// The occlusion counter's draws writing depth, counted on a device without EXT_float_blend: into a
/// 16-bit float counting target, keeping the depth copy of each target to count halves from, as
/// browsers without the extension count.
#[test]
fn occlusion_counts_of_depth_writing_draws_without_float_blending() {
    wcontainers_gpu_conformance::the_occlusion_counter_counts_depth_writing_draws_on_a_copy_of_each_depth_target(
        host::make_without(&["EXT_float_blend"]),
    );
}

/// A draw reading one texture through two views whose mip ranges differ at either end loses the
/// device, naming the two ranges (GL binds one mip range a texture, and the device has no
/// `TEXTURE_VIEWS`); two views of the same range draw.
#[test]
fn a_draw_reading_one_texture_through_two_mip_ranges_loses_the_device() {
    use kit::Kit;
    use wcontainers_gpu::{
        Gpu,
        caps::Features,
        error::{DeviceStatus, LossReason},
        format::Format,
        resource::*,
        shader::*,
        state::Topology,
    };
    const TWO: &str = "
@group(0) @binding(32) var a: texture_2d<f32>;
@group(0) @binding(33) var c: texture_2d<f32>;
@vertex fn vs(@builtin(vertex_index) v: u32) -> @builtin(position) vec4<f32> {
    return vec4<f32>(f32((v & 1u) << 2u) - 1.0, f32((v & 2u) << 1u) - 1.0, 0.0, 1.0);
}
@fragment fn fs() -> @location(0) vec4<f32> {
    return textureLoad(a, vec2<i32>(0, 0), 0) + textureLoad(c, vec2<i32>(0, 0), 0);
}
";
    // (the second view's first level and level count; whether the draw loses the device)
    for (first, levels, lost) in [(0, 2, false), (1, 1, true), (0, 1, true)] {
        let mut b = host::make();
        assert!(!b.caps().features.contains(Features::TEXTURE_VIEWS));
        let k = Kit::new(&mut b);
        let program = kit::program(&mut b, TWO, "vs", "fs");
        let f = Format::Rgba8Unorm;
        let usage = TextureUsage::SAMPLE | TextureUsage::COPY_DST;
        let t = kit::texture(&mut b, TextureDimension::D2, f, [2, 2, 1], 2, usage, false);
        let one = kit::view(&mut b, &t, f, ViewDimension::D2, 0, 2, 0, 1);
        let other = kit::view(&mut b, &t, f, ViewDimension::D2, first, levels, 0, 1);
        let set = b
            .create_binding_set(&[
                BindingEntry {
                    binding: 32,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&one),
                },
                BindingEntry {
                    binding: 33,
                    stages: StageSet::FRAGMENT,
                    resource: BindingResource::Texture(&other),
                },
            ])
            .expect("create_binding_set");
        let out_usage = TextureUsage::RENDER | TextureUsage::COPY_SRC;
        let out = kit::texture(
            &mut b,
            TextureDimension::D2,
            f,
            [1, 1, 1],
            1,
            out_usage,
            false,
        );
        let out_view = kit::target(&mut b, &out, f, 0, 0);
        let vp = [kit::viewport(0.0, 0.0, 1.0, 1.0)];
        b.begin_pass(&kit::pass(&out_view, [0; 4], None));
        b.draw(&kit::call(
            &k,
            &program,
            Some(&set),
            &vp,
            Topology::TriangleList,
            3,
        ));
        b.end_pass();
        let what = format!(
            "views of levels 0 to 1 and {first} to {}",
            first + levels - 1
        );
        if lost {
            assert_eq!(b.status(), DeviceStatus::Lost(LossReason::Error), "{what}");
            assert!(
                b.last_log().contains("through two mip ranges"),
                "{what}: {}",
                b.last_log()
            );
        } else {
            assert_eq!(b.status(), DeviceStatus::Ok, "{what}: {}", b.last_log());
        }
    }
}
