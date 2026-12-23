//! The scenes of `webgl-scenes` and the back end's own checks, built for WebAssembly and run on canvases'
//! WebGL 2 contexts by browser/run.mjs (scenes, page.html) and browser/suite.mjs (the checks,
//! suite.html); and the comparisons with the WebGPU back end on Chrome's WebGPU, by
//! browser/against.mjs (against.html).
#![cfg(target_arch = "wasm32")]

#[path = "common/against.rs"]
#[allow(
    unused_imports,
    reason = "the files shared with the native tests import the whole interface; the page uses part of it"
)]
mod against;
#[path = "common/checks.rs"]
#[allow(
    unused_imports,
    reason = "the files shared with the native tests import the whole interface; the page uses part of it"
)]
mod checks;
#[path = "common/kit.rs"]
#[allow(
    unused_imports,
    reason = "the files shared with the native tests import the whole interface; the page uses part of it"
)]
mod kit;
#[path = "common/rig.rs"]
mod rig;
#[path = "common/scenes.rs"]
mod scenes;

use scenes::{Change, Scene};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;
use wcontainers_gpu::{Gpu, StandaloneGpu};
use wcontainers_gpu_webgl::GlConfig;
use wcontainers_opengl_es_webgl::WebGl;

/// The back end on the OpenGL ES crate's implementation over a canvas's WebGL 2 context.
type Gl = wcontainers_gpu_webgl::Gl<WebGl>;

/// The back end on `context`, with the WebGL extensions in `off` left unused (neither enabled nor used).
fn on_canvas(context: web_sys::WebGl2RenderingContext, off: &[&str]) -> Gl {
    let config = GlConfig {
        gl: WebGl::new(context, off),
        off: off.iter().map(|name| name.to_string()).collect(),
    };
    let Ok(gl) = <Gl as StandaloneGpu>::new(config);
    gl
}

#[wasm_bindgen]
extern "C" {
    /// A WebGL 2 context on a new canvas, made by the page.
    #[wasm_bindgen(js_namespace = window, js_name = makeContext)]
    fn make_context() -> web_sys::WebGl2RenderingContext;
    /// The texels the last canvas made shows, read by the page through a 2D canvas, rows top first.
    #[wasm_bindgen(js_namespace = window, js_name = shownTexels)]
    fn shown_texels() -> Vec<u8>;
    /// Gives the last canvas made a drawing buffer of this size, as a host sizes the window it hands over.
    #[wasm_bindgen(js_namespace = window, js_name = sizeCanvas)]
    fn size_canvas(width: u32, height: u32);
    /// Hands the page a panic's message before the module traps.
    #[wasm_bindgen(js_namespace = window)]
    fn panicked(message: &str);
}

/// One back end on one canvas, kept between calls as a front would keep it.
#[wasm_bindgen]
pub struct Device(Gl);

#[wasm_bindgen]
impl Device {
    /// Makes the back end; `off` lists extensions to treat as missing, separated by spaces.
    #[wasm_bindgen(constructor)]
    pub fn new(context: web_sys::WebGl2RenderingContext, off: &str) -> Device {
        let off: Vec<&str> = off.split_whitespace().collect();
        Device(on_canvas(context, &off))
    }

    /// Draws a scene (`change` empty, or the name of a change) and returns its texels.
    /// The rig's pictures are scene `rig`, their names as the change; one the back end lacks a
    /// feature for gives no texels.
    pub fn draw(&mut self, scene: &str, change: &str) -> Result<Vec<u8>, JsError> {
        if scene == "rig" {
            let output = rig::OUTPUTS
                .iter()
                .find(|o| o.name == change)
                .ok_or_else(|| JsError::new("unknown rig picture"))?;
            return rig::draw(&mut self.0, output)
                .map(Option::unwrap_or_default)
                .map_err(|e| JsError::new(&format!("{e}; GL log: {}", self.0.last_log())));
        }
        let scene = Scene::from_name(scene).ok_or_else(|| JsError::new("unknown scene"))?;
        let change = Change::from_name(change).ok_or_else(|| JsError::new("unknown change"))?;
        scenes::draw(&mut self.0, scene, change)
            .map_err(|e| JsError::new(&format!("{e}; GL log: {}", self.0.last_log())))
    }

    /// Every picture to draw, one `<scene> <change>` per line.
    pub fn pictures() -> String {
        let scenes = Change::PICTURES
            .iter()
            .map(|(s, c)| format!("{} {}\n", s.name(), c.name()));
        let rig = rig::OUTPUTS.iter().map(|o| format!("rig {}\n", o.name));
        scenes.chain(rig).collect()
    }

    /// The renderer, the extensions, and the capability list, as text.
    pub fn report(&self) -> String {
        let used: Vec<_> = self.0.extensions().collect();
        format!(
            "renderer: {}\nextensions used: {}\ncontext extensions: {}\nexact float blits: {}\n{}",
            self.0.renderer(),
            used.join(" "),
            self.0.context_extensions().join(" "),
            self.0.exact_float_blits(),
            scenes::caps_report(self.0.caps()),
        )
    }
}

thread_local! {
    /// The extensions the suite's devices treat as missing.
    static OFF: RefCell<String> = const { RefCell::new(String::new()) };
}

/// The checks' host in the browser: each device on a new canvas.
mod host {
    use super::{Gl, OFF, make_context, on_canvas, shown_texels, size_canvas};

    pub type Backend = Gl;

    pub fn make() -> Gl {
        make_without(&[])
    }

    /// A device that treats the WebGL extensions `more` as missing, beside the page's own list.
    pub fn make_without(more: &[&str]) -> Gl {
        OFF.with_borrow(|off| {
            let mut off: Vec<&str> = off.split_whitespace().collect();
            off.extend_from_slice(more);
            on_canvas(make_context(), &off)
        })
    }

    /// The device's canvas, made 4 by 4 as the native host's window is (a canvas starts 300 by 150).
    pub fn window(_: &mut Gl) -> u32 {
        size_canvas(4, 4);
        0
    }

    pub fn shown(_: &mut Gl, _: u32) -> Vec<u8> {
        shown_texels()
    }
}

/// Every check of examples/common/checks.rs, by name; the shared suite's programs are [`SHARED`].
macro_rules! suite {
    ($($check:ident),* $(,)?) => {
        const SUITE: &[(&str, fn())] = &[
            ("present_shows_the_frame", checks::present_shows_the_frame),
            $((stringify!($check), || {
                let (seed, cases) = SAMPLING.get();
                checks::seeded(checks::$check, seed, cases)
            }),)*
        ];
    };
}

suite!(
    vertex_and_instance_numbers_include_the_bases,
    streams_read_at_their_offsets,
    fans_and_rewritten_indices_keep_their_numbers,
    a_loop_of_guest_indices_without_restart_keeps_its_largest_index,
    immediates_of_every_type_reach_the_program,
    uniform_blocks_read_their_own_buffers_and_ranges,
    sampled_views_read_only_their_levels,
    a_draw_without_streams_after_a_streams_buffer_is_destroyed,
    blend_constants_weigh_each_channel,
    discard_then_no_overwrite_writes,
    depth_and_stencil_read_back,
    stencil_sampled_and_read_back,
    copies_within_a_typeless_group,
    cube_faces_copied_between_typeless_formats,
    copies_within_one_subresource,
    copies_within_one_float_format_take_the_probed_route,
    depth_and_stencil_written_read_back_as_written,
    copies_between_depth_and_colour_formats,
    copies_between_index_and_data_buffers,
    loads_count_levels_from_the_view,
    sizes_of_arrays_and_3d_textures_count_from_the_view,
    fractional_viewports_are_refused,
    viewports_past_their_bounds_are_refused,
    immediates_reach_both_stages,
    packed_vertex_formats_are_converted,
    timestamps_and_their_disjoint_flag,
    multisampled_copies_resolve_as_their_source,
    fractional_depth_bias,
    constant_alpha_blends,
    lists_draw_the_largest_index_as_a_vertex,
    signed_normalised_texels_drawn_then_copied,
    signed_normalised_minimum_judged_by_whole_components,
    signed_normalised_levels_drawn_read_back_at_their_level,
    signed_normalised_marks_follow_each_level,
    regions_outside_their_level_lose_the_device,
    a_view_in_another_format_reads_every_level_and_slice,
    a_draw_after_an_own_fetch_reads_its_views_levels,
    half_floats_read_back_as_stored,
    two_devices_on_one_thread_keep_their_own_objects,
    programs_of_equal_shaders_draw_until_each_is_destroyed,
    bit_operations_equal_their_definition,
    gathers_equal_their_footprints,
    cube_gathers_at_ties_take_the_sampled_faces_footprint,
    sixteen_gathered_textures_take_one_unit_each,
    depth_textures_compared_and_read_plainly,
    linear_values_interpolate_in_window_space,
    programs_run_per_sample_and_write_the_sample_mask,
    special_float_values_keep_their_bits,
    vertices_captured_with_and_without_rasterising,
    captured_indices_drawn_both_ways,
    block_compressed_and_shared_exponent_textures_read_back_as_written,
    interpolated_bc4_and_bc5_values,
    block_compressed_textures_decoded_load_as_the_gpu_decodes_them,
    two_pixel_formats_load_each_pixels_green,
    timestamps_and_float_blits_follow_their_switches,
    blend_blocks_webgl_cannot_draw_are_refused,
    a_resolve_into_a_level_kept_on_the_host_replaces_it,
    every_format_kept_on_the_host_reads_back_what_a_pass_drew,
    fragment_depth_follows_the_clip_convention,
    strips_fans_loops_and_indexed_draws_captured_in_list_order,
    absent_features_are_refused,
    formats_that_are_no_target_report_no_target_use,
    copies_into_and_out_of_host_kept_textures,
    srgb_views_of_block_compressed_textures,
    bgra_textures_keep_their_byte_order,
    bgrx_textures_hold_alpha_one,
    srgb_copies_keep_every_byte,
    sampled_views_are_whole_textures_of_one_mip_range,
    host_copies_follow_every_route_that_changes_a_level,
    each_target_of_a_pass_is_replaced_by_its_own_load_op,
    a_cleared_slice_replaces_only_a_level_of_one_slice,
    each_level_keeps_its_own_smallest_value_mark,
    a_minimum_past_the_first_row_or_layer_is_found,
    mips_of_a_format_not_rendered_lose_the_device,
    mips_of_one_value_keep_it_where_generate_mipmap_cannot_serve,
    mips_of_a_format_not_filtered_are_drawn_and_filtered_in_the_program,
    generate_mipmap_equals_the_draws,
    sixteen_bit_normalised_formats_follow_their_extension,
    bgra_surfaces_present,
    signed_normalised_formats_follow_their_extension,
    levels_stay_as_written_while_others_are_read_and_drawn,
    passes_without_attachments_rasterise,
    independent_blends_per_target,
    second_source_blends,
    depth_clamped_to_the_viewport_range,
    depth_bias_clamped,
    polygons_filled_with_lines,
    mirror_once_addressing,
    clip_and_cull_distances,
    points_sized_by_the_program,
    broken_rules_lose_the_device,
    multisampled_textures_that_break_a_rule_are_refused,
    stages_past_the_uniform_buffer_limit_are_refused,
);

/// Every program of the shared suite (wcontainers-gpu-conformance), by name, each on a new canvas's back end:
/// the list browser/suite-linux.mjs runs is the native run's (`conformance -- --list`), so a program missing
/// here fails there.
macro_rules! shared {
    ($($program:ident),* $(,)?; made: $($made:ident),* $(,)?) => {
        const SHARED: &[(&str, fn())] = &[
            $((stringify!($program), || wcontainers_gpu_conformance::$program(host::make())),)*
            $((stringify!($made), || wcontainers_gpu_conformance::$made(host::make)),)*
        ];
    };
}

shared!(
    buffer_writes_land_in_order_and_read_back,
    texture_writes_land_and_read_back,
    copies_move_bytes_exactly,
    clears_fill_exactly,
    triangle_covers_the_pixels_whose_centres_it_holds,
    textured_draw_with_depth_and_blending,
    presents_cleared_frames,
    edges_through_pixel_centres_follow_the_top_left_rule,
    strips_take_flat_values_from_the_provoking_vertex,
    depth_writes_off_leave_the_depth,
    a_fragment_covering_no_sample_writes_nothing,
    srgb_targets_convert_colour_but_not_alpha,
    generate_mips_averages_in_the_values_format,
    values_are_interpolated_with_perspective,
    the_scissor_bounds_the_draw,
    a_scissor_past_the_target_is_clipped_to_it,
    each_draw_takes_its_own_scissor,
    each_draw_takes_its_own_viewport_and_depth_range,
    each_draw_blends_with_its_own_constant,
    each_draw_tests_the_stencil_against_its_own_reference,
    each_draw_takes_each_field_of_its_own_scissor,
    each_draw_takes_each_field_of_its_own_viewport,
    each_draw_takes_each_end_of_its_own_depth_range,
    each_draw_blends_with_each_channel_of_its_own_constant,
    each_draw_takes_each_field_of_each_face_of_its_own_stencil_block,
    each_draw_takes_each_field_of_its_own_blend,
    each_target_takes_each_field_of_its_own_blend,
    a_depth_write_after_a_draw_in_a_narrowed_depth_range_lands_as_written,
    a_draw_after_stencil_texels_are_written_or_read_takes_its_own_stencil_state,
    each_draw_takes_each_field_of_its_own_depth_offset,
    copies_take_each_field_of_their_own_region,
    each_draw_reads_each_dimension_of_its_own_texture,
    a_view_loaded_then_sampled_beside_another_texture_reads_its_own_level,
    each_draw_takes_its_own_depth_and_stencil_block,
    each_draw_takes_its_own_blend_block,
    each_draw_takes_its_own_alpha_to_coverage,
    each_draw_takes_its_own_raster_block,
    each_draw_runs_its_own_program,
    each_draw_reads_its_own_bindings,
    each_draw_reads_its_own_streams_and_indices,
    a_pass_without_attachments_writes_no_earlier_target,
    each_draw_samples_its_own_aspect,
    each_draw_samples_its_own_aspect_on_a_later_unit,
    each_draw_reads_its_own_set_above_the_first,
    depth_is_written_only_where_both_tests_pass,
    programs_combine_and_convert_booleans_known_at_run_time,
    stencil_copies_take_each_field_of_their_own_region,
    generate_mips_fills_the_levels_each_call_names,
    a_write_after_each_operation_lands_after_it,
    a_copy_takes_none_of_the_state_of_the_draw_before,
    a_copy_of_samples_takes_no_alpha_to_coverage_of_the_draw_before,
    a_draw_after_a_depth_write_takes_its_own_program,
    a_draw_after_a_stencil_write_takes_its_own_program,
    a_draw_after_a_depth_read_back_takes_its_own_program,
    a_draw_after_a_stencil_read_back_takes_its_own_program,
    a_draw_after_a_24_bit_depth_read_back_takes_its_own_program,
    clear_rects_clear_each_rectangle_clipped_to_the_view,
    clear_rects_clear_each_field_of_their_own_rectangle,
    clear_rects_clear_each_kind_of_format_by_its_value,
    copies_between_depth_stencil_textures_move_both_aspects,
    stencil_operations_and_tests,
    each_face_takes_its_own_stencil_operations,
    near_clipping_and_the_viewport_depth_range,
    linear_filtering_and_address_modes,
    each_uniform_block_reads_its_own_binding,
    instances_start_at_the_first_instance,
    a_stream_of_stride_zero_reads_its_first_element,
    comparison_samplers_compare_with_the_stored_depth,
    indexed_strips_restart_and_add_the_base_vertex,
    an_indexed_draw_past_a_streams_end_covers_only_what_its_stream_allows,
    fragments_write_storage_buffers,
    multisampled_targets_cover_their_samples_and_resolve,
    resolves_average_in_the_format_named,
    a_multisampled_half_float_copy_keeps_each_channel,
    programs_run_per_sample_and_read_samples,
    occlusion_queries_answer_whether_samples_passed,
    the_occlusion_counter_counts_every_sample_that_passes,
    fill_modes_draw_edges_or_corners,
    values_pass_between_programs_by_location,
    vertices_pulled_from_storage_match_the_fetched_ones,
    constants_read_through_a_texture_lie_256_rows_to_a_texture_row,
    missing_components_read_their_defaults,
    captures_write_location_outputs_packed_in_draw_order,
    a_copy_within_one_subresource_moves_the_region,
    a_copy_within_one_3d_or_compressed_subresource_moves_the_region,
    a_copy_within_one_depth_or_stencil_subresource_moves_the_region,
    copies_of_whole_rows_or_columns_of_depth_or_stencil_move_only_them,
    copies_between_subresources_of_one_texture_take_no_detour,
    mips_generated_for_some_layers_leave_the_others,
    typed_buffers_through_storage_read_their_views_place_and_length,
    typed_buffers_through_a_texture_lie_2048_elements_to_a_row,
    every_vertex_format_reads_its_element,
    slow_paths_are_counted_and_warned_once,
    ring_writes_place_each_part_at_an_aligned_offset,
    binding_sets_of_one_layout_share_its_key,
    fences_are_done_once_waited_on,
    fans_cover_their_triangles,
    clear_texture_fills_every_texel,
    absent_abilities_answer_absent,
    buffer_writes_from_changing_bytes_land_as_held,
    texture_writes_from_changing_bytes_land_as_held,
    read_backs_finish_into_changing_bytes,
    buffer_writes_from_changing_bytes_land_in_order,
    texture_read_backs_finish_into_changing_bytes,
    indirect_draws_and_dispatches_read_their_arguments_when_they_run,
    timestamps_between_passes_read_back_in_order,
    programs_ask_a_texture_its_levels_and_samples,
    bgra4_texels_sample_and_copy_in_direct3d_bit_order,
    depth_bounds_keep_fragments_whose_stored_depth_lies_within,
    fragments_read_the_index_of_their_primitive,
    programs_compute_in_16_bit_floats,
    vertex_programs_write_storage_buffers,
    clip_distances_clip_where_they_are_negative,
    fractional_viewports_cover_the_centres_within_them,
    prepared_combinations_draw_as_those_built_at_the_draw,
    instances_step_through_their_streams_at_each_streams_rate,
    a_stream_widened_on_the_host_drawn_again_in_one_pass_reads_its_elements,
    a_stream_widened_on_the_host_drawn_again_in_a_later_pass_reads_its_elements,
    captures_while_drawing_write_indexed_instances_in_draw_order,
    a_capture_after_a_draw_of_its_stream_in_one_pass_writes_its_vertices,
    a_capture_after_an_indexed_draw_of_its_buffers_in_one_pass_writes_its_vertices,
    a_capture_after_a_draw_of_its_stream_in_an_earlier_pass_writes_its_vertices,
    a_capture_after_an_indexed_draw_of_its_buffers_in_an_earlier_pass_writes_its_vertices,
    depth_copies_through_buffers_keep_their_pitches_and_values,
    every_24_bit_depth_word_copies_out_as_written,
    a_24_bit_depth_level_and_a_texel_off_its_origin_copy_out_as_written,
    depth32float_texels_at_the_floats_of_24_bit_words_copy_out_as_written,
    the_largest_16_bit_index_without_restart_is_a_vertex,
    a_24_bit_depth_copy_after_a_narrow_depth_range_copies_out_as_written,
    every_16_bit_depth_word_copies_out_as_written,
    every_face_of_a_cube_reads_and_copies_texel_for_texel,
    every_byte_of_an_srgb_texture_copies_into_its_linear_twin_as_stored,
    float_targets_drawn_with_every_kind_of_value_read_back_its_bits,
    typeless_group_copies_keep_every_bit,
    writes_into_a_drawn_16_bit_float_level_keep_their_bits,
    loads_read_every_texel_of_every_level_beside_samples,
    each_sampler_takes_its_own_minifying_and_level_filters,
    states_needing_a_feature_are_made_exactly_when_it_is_reported,
    programs_compute_integer_unary_operations_and_conversions,
    depth_textures_copied_into_their_own_format_keep_every_value,
    float_texels_written_read_back_with_every_bit,
    depth_tests_and_writes_in_every_depth_format,
    stencil_writes_land_in_the_level_and_layer_they_name,
    the_occlusion_counter_uses_a_target_of_each_size_and_coverage,
    the_occlusion_counter_counts_depth_writing_draws_on_a_copy_of_each_depth_target,
    texture_writes_land_in_the_level_and_layer_they_name,
    buffer_and_texture_copies_reach_the_3d_slices_they_name,
    copies_land_in_the_level_layer_and_place_they_name,
    copies_land_in_the_level_and_face_of_one_layer_and_cube_textures,
    block_compressed_writes_land_in_the_level_layer_and_face_they_name,
    a_target_beside_one_lacking_a_channel_keeps_its_own_write_mask,
    programs_read_a_view_from_its_own_first_level_and_layer,
    a_pass_on_a_3d_slice_changes_that_slice_alone,
    stencil_references_and_masks_are_taken_per_face,
    the_pass_tracker_draws_into_each_targets_own_level_layer_and_slice,
    the_pass_tracker_fits_each_target_differing_in_one_dimension,
    a_resolve_into_a_packed_level_and_layer_holds_its_bits,
    a_signed_normalised_level_drawn_into_reads_back_as_drawn,
    a_resolve_into_a_packed_level_rounds_its_average_to_the_formats_bits,
    a_pass_resolves_into_the_level_and_layer_of_its_resolve_view,
    a_draw_into_a_16_bit_packed_level_layer_or_slice_holds_its_bits,
    blends_into_normalised_targets_clamp_the_fragment_first,
    constant_depth_offsets_on_float_formats_step_by_the_depths_binade,
    a_depth_test_without_a_depth_aspect_passes,
    min_and_max_blends_ignore_their_factors,
    // Each made on a device of its own per part, by `host::make`.
    ;
    made: captures_that_break_a_rule_are_refused,
);

thread_local! {
    /// The seed of the checks' patterns and how many seeds from it each check runs.
    static SAMPLING: core::cell::Cell<(u32, u32)> = const { core::cell::Cell::new((0, 1)) };
    /// The test `suite_test` chose, which `suite_run` runs.
    static CHOSEN: core::cell::Cell<Option<fn()>> = const { core::cell::Cell::new(None) };
}

/// Chooses the suite test `name`, with `off` (extensions to treat as missing, separated by spaces);
/// a check of checks.rs runs `cases` times, with its patterns' seeds from `seed` up.
#[wasm_bindgen]
pub fn suite_test(name: &str, off: &str, seed: u32, cases: u32) -> Result<(), JsError> {
    SAMPLING.set((seed, cases));
    std::panic::set_hook(Box::new(|info| panicked(&info.to_string())));
    let (_, test) = SUITE
        .iter()
        .chain(SHARED)
        .find(|(n, _)| *n == name)
        .ok_or_else(|| JsError::new(&format!("the browser host has no suite test {name}")))?;
    OFF.set(off.to_string());
    CHOSEN.set(Some(*test));
    Ok(())
}

/// Why routes of the chosen test ran nothing (a feature absent, a format without the use), empty
/// when every route ran.
#[wasm_bindgen]
pub fn suite_not_run() -> String {
    checks::take_not_run()
}

/// Runs the chosen test. It takes and returns nothing, so its export is the plain WebAssembly function,
/// which the page calls through `WebAssembly.promising` so the back end's waits can suspend it. A failing
/// test panics: the page gets the message through `window.panicked` and the module traps.
#[wasm_bindgen]
pub fn suite_run() {
    if let Some(test) = CHOSEN.take() {
        test();
    }
}

/// The comparisons with the WebGPU back end, by name, separated by spaces.
#[wasm_bindgen]
pub fn against_names() -> String {
    let names: Vec<_> = against::COMPARISONS.iter().map(|c| c.name).collect();
    names.join(" ")
}

// JSPI exports, which wasm-bindgen still marks experimental.
#[allow(deprecated)]
mod comparisons {
    use super::*;
    use wcontainers_gpu_webgpu::{WebGpu, block_on};

    /// Runs the comparison `name`: the reference on the browser's WebGPU, each route on a new
    /// canvas. One line for the adapter, then `<route>: ok` or `<route>: FAILED <why>` per route, each
    /// on one line. A
    /// JSPI export: the WebGPU back end waits for its probe by suspending.
    #[wasm_bindgen(jspi)]
    pub fn against_run(name: String) -> Result<String, JsError> {
        std::panic::set_hook(Box::new(|info| panicked(&info.to_string())));
        let c = against::COMPARISONS
            .iter()
            .find(|c| c.name == name)
            .ok_or_else(|| JsError::new(&format!("no comparison {name}")))?;
        let mut desc = wgpu::InstanceDescriptor::new_without_display_handle();
        desc.backends = wgpu::Backends::BROWSER_WEBGPU;
        let instance = wgpu::Instance::new(desc);
        let adapter = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            ..Default::default()
        }))
        .map_err(|e| JsError::new(&format!("no WebGPU adapter: {e}")))?;
        let info = adapter.get_info();
        let mut device_desc = WebGpu::device_descriptor(&adapter);
        if c.reference == against::Reference::WithoutFloatFiltering {
            device_desc
                .required_features
                .remove(wgpu::Features::FLOAT32_FILTERABLE);
        }
        let (device, queue) = block_on(adapter.request_device(&device_desc))
            .map_err(|e| JsError::new(&format!("no WebGPU device: {e}")))?;
        let mut gpu = WebGpu::new(&adapter, device, queue).map_err(|e| JsError::new(&e))?;
        let verdicts = against::compare(c, &mut gpu, |off| on_canvas(make_context(), off));
        let mut lines = vec![format!(
            "webgpu adapter: {} ({:?}, {:?})",
            info.name, info.device_type, info.backend
        )];
        lines.extend(verdicts.into_iter().map(|(route, v)| match v {
            Ok(()) => format!("{route}: ok"),
            Err(e) => format!("{route}: FAILED {}", e.replace('\n', " ")),
        }));
        Ok(lines.join("\n"))
    }
}
