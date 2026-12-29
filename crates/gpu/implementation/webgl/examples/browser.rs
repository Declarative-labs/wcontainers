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
#[path = "common/shared.rs"]
mod shared;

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
    /// How many reads the page's WebGL has waited for.
    #[wasm_bindgen(js_namespace = window, js_name = waitedReads)]
    fn waited_reads() -> u32;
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
    use super::{Gl, OFF, make_context, on_canvas, shown_texels, size_canvas, waited_reads};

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

    pub fn synchronous_reads() -> Option<u32> {
        Some(waited_reads())
    }
}

/// Every check of examples/common/checks.rs, by name; the shared suite's programs are [`shared::PROGRAMS`].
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
    a_wait_for_a_fence_ends_with_the_work_before_it,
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

thread_local! {
    /// The seed of the checks' patterns and how many seeds from it each check runs.
    static SAMPLING: core::cell::Cell<(u32, u32)> = const { core::cell::Cell::new((0, 1)) };
    /// The test `suite_test` chose, which `suite_run` runs.
    static CHOSEN: core::cell::Cell<Option<Box<dyn Fn()>>> = const { core::cell::Cell::new(None) };
}

/// Chooses the suite test `name`, with `off` (extensions to treat as missing, separated by spaces);
/// a check of checks.rs runs `cases` times, with its patterns' seeds from `seed` up.
#[wasm_bindgen]
pub fn suite_test(name: &str, off: &str, seed: u32, cases: u32) -> Result<(), JsError> {
    SAMPLING.set((seed, cases));
    std::panic::set_hook(Box::new(|info| panicked(&info.to_string())));
    let own = SUITE.iter().find(|(n, _)| *n == name);
    let test: Box<dyn Fn()> = match (own, shared::PROGRAMS.iter().find(|n| **n == name)) {
        (Some((_, test)), _) => Box::new(test),
        (None, Some(program)) => Box::new(|| shared::run(program, host::make)),
        (None, None) => {
            let missing = format!("the browser host has no suite test {name}");
            return Err(JsError::new(&missing));
        }
    };
    OFF.set(off.to_string());
    CHOSEN.set(Some(test));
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
