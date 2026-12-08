// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.
//! The serving glue's first slice under its hostile C caller (caller.c): each case on a screen of the recording
//! implementation, alone in a process of its own; what C sees (the case's status) and what reached the implementation
//! (the recording's log, in order) are both checked. Built against the pinned Mesa with the `hostile` feature.
#![cfg(all(mesa, feature = "hostile"))]

use std::ffi::{CString, c_char};
use std::io::Read as _;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use wcontainers_gallium_direct::registry;
use wcontainers_gallium_recording::{Answers, Drops, Recording};

#[expect(unsafe_code, reason = "caller.c defines wc_caller_cases and wc_caller_case as declared here")]
unsafe extern "C" {
    fn wc_caller_cases() -> i32;
    fn wc_caller_case(address: usize, which: i32) -> i32;
    fn wc_caller_caps(address: usize) -> i32;
    fn wc_caller_two_screens(first: usize, second: usize) -> i32;
    fn wc_caller_caps_filled(address: usize, seed: i32) -> i32;
    fn wc_caller_refused_context(address: usize) -> i32;
    fn wc_caller_left_behind(address: usize) -> i32;
    fn wc_caller_answers(address: usize, name: *const c_char, vendor: *const c_char, device_vendor: *const c_char, supported: i32, timestamp: u64, status: i32) -> i32;
    fn wc_caller_leaks_now() -> i32;
    fn wc_caller_resources(address: usize) -> i32;
    fn wc_caller_resource_elsewhere(first: usize, second: usize) -> i32;
    fn wc_caller_refused_resource(address: usize) -> i32;
    fn wc_caller_refused_allocations(address: usize) -> i32;
    fn wc_gallium_refuse_allocation(count: i64);
    fn wc_gallium_refused_count() -> usize;
    fn wc_gallium_refused_size() -> usize;
    fn wc_caller_resource_churn(address: usize, rounds: i32) -> i32;
    fn wc_caller_screen_destroy(address: usize);
    fn wc_gallium_held(address: usize) -> usize;
    fn wc_caller_views(address: usize) -> i32;
    fn wc_caller_view_elsewhere(first: usize, second: usize) -> i32;
    fn wc_caller_refused_view(address: usize) -> i32;
    fn wc_caller_refused_view_allocation(address: usize) -> i32;
    fn wc_caller_resource(address: usize) -> usize;
    fn wc_caller_resource_count(resource: usize) -> i32;
    fn wc_caller_resource_let_go(address: usize, resource: usize);
    fn wc_caller_view_churn(address: usize, resource: usize, rounds: i32) -> i32;
    fn wc_caller_views_kept(address: usize) -> i32;
    fn wc_caller_resource_release(first: usize, second: usize) -> i32;
    fn wc_caller_framebuffer(first: usize, second: usize) -> i32;
    fn wc_caller_blit(first: usize, second: usize) -> i32;
    fn wc_caller_copy(first: usize, second: usize) -> i32;
    fn wc_caller_mipmap(first: usize, second: usize, answers: *mut u8) -> i32;
    fn wc_caller_clear(address: usize) -> i32;
    fn wc_caller_clear_surfaces(first: usize, second: usize) -> i32;
    fn wc_caller_buffers(first: usize, second: usize) -> i32;
    fn wc_caller_images(first: usize, second: usize) -> i32;
    fn wc_caller_mappings(first: usize, second: usize, seen: *mut u8, numbers: *mut u64) -> i32;
    fn wc_caller_frontbuffer(first: usize, second: usize) -> i32;
    fn wc_caller_queries(first: usize, second: usize, ready: i32) -> i32;
    fn wc_caller_query_result_size() -> usize;
    fn wc_caller_query_life(address: usize);
    fn wc_caller_fences(first: usize, second: usize) -> i32;
    fn wc_caller_fence_life(address: usize);
    fn wc_caller_subdata(first: usize, second: usize) -> i32;
    fn wc_caller_texture_subdata(first: usize, second: usize) -> i32;
    fn wc_caller_scribble();
    fn wc_caller_draw_listed(context: usize, draw: *const CallerDraw) -> i32;
    fn wc_caller_constant_buffers(first: usize, second: usize) -> i32;
    fn wc_caller_sample_positions(address: usize, positions: *mut f32) -> i32;
    fn wc_caller_subdata_client(into: *mut u8);
    fn wc_caller_mixed_view(address: usize) -> i32;
    fn wc_caller_context(address: usize) -> usize;
    fn wc_caller_context_destroy(context: usize);
    fn wc_caller_slots(context: usize, call: i32, start: u32, count: u32, unbind: u32) -> i32;
    fn wc_caller_program(stage: i32) -> usize;
    fn wc_caller_program_free(program: usize);
    fn wc_caller_program_create(context: usize, which: i32, given: i32, form: u32, program: usize, filled: i32, num_outputs: u32) -> usize;
    fn wc_caller_program_bind(context: usize, which: i32, state: usize);
    fn wc_caller_program_delete(context: usize, which: i32, state: usize);
    fn wc_caller_draw(context: usize, draw: *const CallerDraw);
    fn wc_caller_target(context: usize, resource: usize, offset: u32, size: u32) -> usize;
    fn wc_caller_target_as_made(target: usize, resource: usize, context: usize, offset: u32, size: u32) -> i32;
    fn wc_caller_target_let_go(context: usize, target: usize);
    fn wc_caller_target_destroy(context: usize, target: usize);
    fn wc_caller_targets(context: usize, count: u32, targets: *const usize, targets_given: i32, offsets: *const u32, offsets_given: i32, output_prim: u32);
    fn wc_caller_copied(which: i32, seen: *mut i64, room: usize, seen_count: *mut usize) -> i32;
    fn wc_caller_flat_filled(which: u32, seed: u32, flat: *mut u8, room: usize) -> i32;
    fn wc_caller_fuzz(address: usize, seed: u64, calls: u64, made: *mut u64, room: usize) -> i32;
    fn wc_caller_reenter(context: usize, kept: usize, buffer: usize) -> i32;
    fn wc_caller_blend(context: usize) -> usize;
    fn wc_caller_blend_delete(context: usize, state: usize);
    fn wc_caller_subdata_once(context: usize, buffer: usize);
    fn wc_caller_map_usages(address: usize, usages: *const u32, count: usize, served: *mut u8) -> i32;
}

/// The most values caller.c's stub notes in one case (its WC_SEEN_ROOM).
const SEEN_ROOM: usize = 64;

/// What each case of caller.c's `wc_caller_copied` gives, as its stub must note it (in caller.c's order): each list and
/// each range of client memory with its count first, then each field (draw_vbo's draws then its user indices, as bytes;
/// a resource as the stub table's key for it, 7; none 0). The values are those the client gave: the stub changed every
/// byte of the client's memory before it read what serve.c passed, so a list or range serve.c did not copy reads as
/// 0xa5 bytes instead.
const COPIES: &[(&str, &[i64])] = &[
    ("set_constant_buffer's client constants", &[16, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16]),
    ("draw_vbo's draws and user indices", &[2, 0, 3, 7, 1, 2, -1, 6, 0x04, 0x01, 0x05, 0x02, 0x06, 0x03]),
    ("flush_frontbuffer's boxes", &[2, 1, 2, 3, 4, 5, 6, 11, 12, 13, 14, 15, 16]),
    ("buffer_subdata's data", &[8, 21, 22, 23, 24, 25, 26, 27, 28]),
    ("texture_subdata's data", &[8, 31, 32, 33, 34, 35, 36, 37, 38]),
    ("set_vertex_buffers' buffers", &[2, 0, 41, 7, 0, 42, 0]),
    ("set_shader_buffers' buffers", &[2, 7, 51, 52, 0, 53, 54]),
    ("set_scissor_states' scissors", &[2, 61, 62, 63, 64, 65, 66, 67, 68]),
    ("set_viewport_states' viewport", &[1, 1, 2, 3, 4, 5, 6, 7, 6, 5, 4]),
    ("create_vertex_elements_state's elements", &[2, 71, 2, 0, 9, 72, 73, 74, 3, 1, 10, 75, 76]),
    ("bind_sampler_states' states", &[2, 0x81, 0x82]),
    ("set_stream_output_targets' targets and offsets", &[2, 0, 91, 0, 92]),
    ("set_sampler_views' views", &[2, 0, 0]),
    ("set_shader_images' views", &[2, 7, 4, 5, 6, 1, 2, 3, 0, 1, 0, 0, 0, 0, 0, 0, 7, 13, 14, 15, 0, 0, 0, 0, 0, 11, 12, 0, 0, 0, 0]),
    ("transfer_flush_region's written bytes", &[4, 71, 72, 73, 74]),
    ("buffer_unmap's written bytes", &[4, 81, 82, 83, 84]),
    ("a mapping whose bytes Rust did not copy, lent nothing", &[]),
    ("texture_unmap's written bytes", &[4, 91, 92, 93, 94]),
];

/// Gallium lets the client change or free its memory once a call returns, and another of its threads may change it
/// while the call runs; serve.rs makes a slice of each list and range serve.c passes on the promise that it is
/// serve.c's own copy, written by nothing else meanwhile. caller.c serves a screen through a stub table of its own,
/// whose entry changes every byte of the client's memory first and then notes what serve.c passed: each case must note
/// what the client gave (COPIES), the client's memory must read as changed, and exactly one copy entry must run.
#[test]
fn every_copy_is_serve_c_s_own() {
    // (In a process of its own: a crash in C fails this test by its name.)
    alone("every_copy_is_serve_c_s_own", || {
        let mut wrong = Vec::new();
        for (which, (name, expected)) in COPIES.iter().enumerate() {
            let Ok(which) = i32::try_from(which) else { panic!("case {which} past i32") };
            let mut seen = [0_i64; SEEN_ROOM];
            let mut count = 0_usize;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_copied writes at most `room` values to `seen` and their count to `seen_count`, both ours and live for the call, and makes and destroys its own screen")]
            // SAFETY: `seen` holds SEEN_ROOM values, the room given; `count` is a live usize of ours.
            let status = unsafe { wc_caller_copied(which, seen.as_mut_ptr(), SEEN_ROOM, &raw mut count) };
            let noted = seen.get(..count).unwrap_or(&seen[..]);
            if status != 0 || noted != *expected {
                wrong.push(format!("{name}: status {status}, noted {noted:?}, expected {expected:?}"));
            }
        }
        // caller.c has no case past COPIES (status 4: no such case), so that no case of it goes unchecked here.
        let past = i32::try_from(COPIES.len()).unwrap_or(i32::MAX);
        let mut seen = [0_i64; SEEN_ROOM];
        let mut count = 0_usize;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_copied writes at most `room` values to `seen` and their count to `seen_count`, both ours and live for the call, and makes and destroys its own screen")]
        // SAFETY: `seen` holds SEEN_ROOM values, the room given; `count` is a live usize of ours.
        let status = unsafe { wc_caller_copied(past, seen.as_mut_ptr(), SEEN_ROOM, &raw mut count) };
        if status != 4 {
            wrong.push(format!("case {past}, past COPIES: status {status}, not 4 (no such case)"));
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    });
}

/// Whether memory nothing reaches is left now (LeakSanitizer's check, in a build with it; never in one without).
fn leaks_now() -> bool {
    #[expect(unsafe_code, reason = "caller.c: wc_caller_leaks_now reads nothing of ours and returns a number")]
    // SAFETY: a plain call of our own C function.
    let leaks = unsafe { wc_caller_leaks_now() };
    leaks != 0
}

/// The environment variable naming the one case a child process runs.
const CASE_VARIABLE: &str = "WCONTAINERS_GALLIUM_CASE";

/// The methods serve.c calls while it makes the screen, before any case: each stage's capabilities (the eight of
/// MESA_SHADER_MESH_STAGES), the screen's, the compute capabilities, then the three names it keeps.
const SCREEN_MADE: &[&str] = &["shader_caps", "shader_caps", "shader_caps", "shader_caps", "shader_caps", "shader_caps", "shader_caps", "shader_caps", "caps", "compute_caps", "get_name", "get_vendor", "get_device_vendor"];

/// How many of SCREEN_MADE are the names, last.
const NAMES: usize = 3;

/// How many readers the `readers` run calls after its context, each panicking.
///
/// is_format_supported, get_timestamp and get_device_reset_status.
const READERS: usize = 3;

/// What each case must leave in the log after the screen is made: the methods that reached the implementation, in order.
const EXPECTED: &[&[&str]] = &[
    &[
        "context_create",
        "create_blend_state",
        "bind_blend_state",
        "bind_blend_state",
        "delete_blend_state",
        "create_depth_stencil_alpha_state",
        "bind_depth_stencil_alpha_state",
        "delete_depth_stencil_alpha_state",
        "create_rasterizer_state",
        "bind_rasterizer_state",
        "delete_rasterizer_state",
        "create_sampler_state",
        "create_sampler_state",
        "bind_sampler_states",
        "delete_sampler_state",
        "delete_sampler_state",
        "create_vertex_elements_state",
        "bind_vertex_elements_state",
        "delete_vertex_elements_state",
        "set_blend_color",
        "set_stencil_ref",
        "set_clip_state",
        "set_polygon_stipple",
        "set_scissor_states",
        "set_viewport_states",
        "set_sample_mask",
        "set_patch_vertices",
        "set_active_query_state",
        "set_active_query_state",
        "texture_barrier",
        "memory_barrier",
        "destroy",
        "destroy",
    ],
    &["context_create", "create_sampler_state", "delete_sampler_state", "destroy", "destroy"],
    &["context_create", "create_blend_state", "delete_blend_state", "destroy", "destroy"],
    &["context_create", "create_rasterizer_state", "create_blend_state", "delete_rasterizer_state", "delete_blend_state", "destroy", "destroy"],
    &["context_create", "destroy", "destroy"],
    &["context_create", "set_scissor_states", "set_viewport_states", "destroy", "destroy"],
];

/// The calls the first case's states must reach the implementation as, in full: every field caller.c's `filled_*`
/// sets, with the value it sets.
const FILLED: &[&str] = &[
    "create_blend_state arg1 BlendState { independent_blend_enable: 1, logicop_enable: 1, logicop_func: Logicop(4), dither: 1, alpha_to_coverage: 1, alpha_to_coverage_dither: 1, alpha_to_one: 1, max_rt: 2, advanced_blend_func: 10, blend_coherent: 1, is_yuv: 1, rt: [RtBlendState { blend_enable: 1, rgb_func: 7, rgb_src_factor: Blendfactor(15), rgb_dst_factor: Blendfactor(16), alpha_func: 3, alpha_src_factor: Blendfactor(18), alpha_dst_factor: Blendfactor(19), colormask: 5 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(23), rgb_dst_factor: Blendfactor(24), alpha_func: 4, alpha_src_factor: Blendfactor(26), alpha_dst_factor: Blendfactor(27), colormask: 13 }, RtBlendState { blend_enable: 1, rgb_func: 2, rgb_src_factor: Blendfactor(31), rgb_dst_factor: Blendfactor(1), alpha_func: 5, alpha_src_factor: Blendfactor(3), alpha_dst_factor: Blendfactor(4), colormask: 6 }, RtBlendState { blend_enable: 1, rgb_func: 3, rgb_src_factor: Blendfactor(8), rgb_dst_factor: Blendfactor(9), alpha_func: 6, alpha_src_factor: Blendfactor(11), alpha_dst_factor: Blendfactor(12), colormask: 14 }, RtBlendState { blend_enable: 1, rgb_func: 4, rgb_src_factor: Blendfactor(16), rgb_dst_factor: Blendfactor(17), alpha_func: 7, alpha_src_factor: Blendfactor(19), alpha_dst_factor: Blendfactor(20), colormask: 7 }, RtBlendState { blend_enable: 1, rgb_func: 5, rgb_src_factor: Blendfactor(24), rgb_dst_factor: Blendfactor(25), alpha_func: 1, alpha_src_factor: Blendfactor(27), alpha_dst_factor: Blendfactor(28), colormask: 15 }, RtBlendState { blend_enable: 1, rgb_func: 6, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(2), alpha_func: 2, alpha_src_factor: Blendfactor(4), alpha_dst_factor: Blendfactor(5), colormask: 8 }, RtBlendState { blend_enable: 1, rgb_func: 7, rgb_src_factor: Blendfactor(9), rgb_dst_factor: Blendfactor(10), alpha_func: 3, alpha_src_factor: Blendfactor(12), alpha_dst_factor: Blendfactor(13), colormask: 1 }] }",
    "create_depth_stencil_alpha_state arg1 DepthStencilAlphaState { stencil: [StencilState { enabled: 1, func: CompareFunc(1), fail_op: StencilOp(2), zpass_op: StencilOp(3), zfail_op: StencilOp(4), valuemask: 82, writemask: 83 }, StencilState { enabled: 1, func: CompareFunc(1), fail_op: StencilOp(2), zpass_op: StencilOp(3), zfail_op: StencilOp(4), valuemask: 89, writemask: 90 }], alpha_enabled: 1, alpha_func: CompareFunc(1), depth_enabled: 1, depth_writemask: 1, depth_func: CompareFunc(4), depth_bounds_test: 1, alpha_ref_value: 1096.25, depth_bounds_min: 1097.25, depth_bounds_max: 1098.25 }",
    "create_rasterizer_state arg1 RasterizerState { flatshade: 1, light_twoside: 1, clamp_vertex_color: 1, clamp_fragment_color: 1, front_ccw: 1, cull_face: 3, fill_front: 1, fill_back: 2, offset_point: 1, offset_line: 1, offset_tri: 1, scissor: 1, poly_smooth: 1, poly_stipple_enable: 1, point_smooth: 1, sprite_coord_mode: SpriteCoordMode(1), point_quad_rasterization: 1, point_line_tri_clip: 1, point_size_per_vertex: 1, multisample: 1, no_ms_sample_mask_out: 1, force_persample_interp: 1, line_smooth: 1, line_stipple_enable: 1, line_last_pixel: 1, line_rectangular: 1, conservative_raster_mode: ConservativeRasterMode(3), flatshade_first: 1, half_pixel_center: 1, bottom_edge_rule: 1, subpixel_precision_x: 10, subpixel_precision_y: 11, rasterizer_discard: 1, rasterization_stream: 1, tile_raster_order_fixed: 1, tile_raster_order_increasing_x: 1, tile_raster_order_increasing_y: 1, depth_clip_near: 1, depth_clip_far: 1, depth_clamp: 1, clip_halfz: 1, offset_units_unscaled: 1, unclamped_fragment_depth_values: 1, clip_plane_enable: 143, representative_fragment_test: 1, line_stipple_factor: 145, line_stipple_pattern: 401, sprite_coord_enable: 33170, line_width: 1147.25, point_size: 1148.25, offset_units: 1149.25, offset_scale: 1150.25, offset_clamp: 1151.25, conservative_raster_dilate: 1152.25 }",
    "create_sampler_state arg1 SamplerState { wrap_s: TexWrap(7), wrap_t: TexWrap(1), wrap_r: TexWrap(2), min_img_filter: TexFilter(1), min_mip_filter: TexMipfilter(2), mag_img_filter: TexFilter(1), compare_mode: TexCompare(1), compare_func: CompareFunc(7), unnormalized_coords: 1, max_anisotropy: 8, seamless_cube_map: 1, border_color_is_integer: 1, reduction_mode: TexReductionMode(1), pad: 12, lod_bias: 1167.25, min_lod: 1168.25, max_lod: 1169.25, border_color: [65706, 65707, 65708, 65709], border_color_format: Format(2147549358) }",
    "create_sampler_state arg1 SamplerState { wrap_s: TexWrap(1), wrap_t: TexWrap(2), wrap_r: TexWrap(3), min_img_filter: TexFilter(1), min_mip_filter: TexMipfilter(3), mag_img_filter: TexFilter(1), compare_mode: TexCompare(1), compare_func: CompareFunc(1), unnormalized_coords: 1, max_anisotropy: 30, seamless_cube_map: 1, border_color_is_integer: 1, reduction_mode: TexReductionMode(2), pad: 3, lod_bias: 1189.25, min_lod: 1190.25, max_lod: 1191.25, border_color: [65728, 65729, 65730, 65731], border_color_format: Format(2147549380) }",
    "create_vertex_elements_state arg2 [VertexElement { src_offset: 33221, vertex_buffer_index: 72, dual_slot: true, src_format: 1, src_stride: 2147549385, instance_divisor: 2147549386 }, VertexElement { src_offset: 33227, vertex_buffer_index: 78, dual_slot: false, src_format: 7, src_stride: 2147549391, instance_divisor: 2147549392 }]",
    "set_blend_color arg1 BlendColor { color: [1209.25, 1210.25, 1211.25, 1212.25] }",
    "set_stencil_ref ref_ StencilRef { ref_value: [14, 15] }",
    "set_clip_state arg1 ClipState { ucp: [[1215.25, 1216.25, 1217.25, 1218.25], [1219.25, 1220.25, 1221.25, 1222.25], [1223.25, 1224.25, 1225.25, 1226.25], [1227.25, 1228.25, 1229.25, 1230.25], [1231.25, 1232.25, 1233.25, 1234.25], [1235.25, 1236.25, 1237.25, 1238.25], [1239.25, 1240.25, 1241.25, 1242.25], [1243.25, 1244.25, 1245.25, 1246.25]] }",
    "set_polygon_stipple arg1 PolyStipple { stipple: [2147549431, 2147549432, 2147549433, 2147549434, 2147549435, 2147549436, 2147549437, 2147549438, 2147549439, 2147549440, 2147549441, 2147549442, 2147549443, 2147549444, 2147549445, 2147549446, 2147549447, 2147549448, 2147549449, 2147549450, 2147549451, 2147549452, 2147549453, 2147549454, 2147549455, 2147549456, 2147549457, 2147549458, 2147549459, 2147549460, 2147549461, 2147549462] }",
    "set_scissor_states start_slot 5 arg3 [ScissorState { minx: 2147549463, miny: 2147549464, maxx: 2147549465, maxy: 2147549466 }, ScissorState { minx: 2147549467, miny: 2147549468, maxx: 2147549469, maxy: 2147549470 }]",
    "set_viewport_states start_slot 6 arg3 [ViewportState { scale: [1287.25, 1288.25, 1289.25], translate: [1290.25, 1291.25, 1292.25], swizzle_x: ViewportSwizzle(39), swizzle_y: ViewportSwizzle(40), swizzle_z: ViewportSwizzle(41), swizzle_w: ViewportSwizzle(42) }, ViewportState { scale: [1297.25, 1298.25, 1299.25], translate: [1300.25, 1301.25, 1302.25], swizzle_x: ViewportSwizzle(49), swizzle_y: ViewportSwizzle(50), swizzle_z: ViewportSwizzle(51), swizzle_w: ViewportSwizzle(52) }]",
];
/// What each check of caller.c's `resource_as_templated` holds, by its number less one.
const RESOURCE_CHECKS: &[&str] = &[
    "made->width0 = 2147554185u",
    "made->height0 = 2147554186u",
    "made->depth0 = 38027u",
    "made->array_size = 38028u",
    "made->format = 5261",
    "made->target = 162",
    "made->last_level = 8",
    "made->nr_samples = 9",
    "made->nr_storage_samples = 10",
    "made->nr_sparse_levels = 11",
    "made->compression_rate = 2",
    "made->usage = 3",
    "made->bind = 2147554197u",
    "made->flags = 2147554198u",
];

/// The call a resource made from caller.c's `filled_resource` must reach the implementation as.
const RESOURCE_FILLED: &str = "resource_create templat ResourceTemplate { width0: 2147554185, height0: 2147554186, depth0: 38027, array_size: 38028, format: Format(5261), target: TextureTarget(162), last_level: 8, nr_samples: 9, nr_storage_samples: 10, nr_sparse_levels: 11, compression_rate: 2, usage: ResourceUsage(3), bind: 2147554197, flags: 2147554198 }";
/// Each case of caller.c's `wc_caller_flat_filled`: the structure, its number, the seed, and the owned structure it must
/// reach the trait as (its Debug text), every field the value caller.c set.
const FLAT_FILLED: &[(&str, u32, u32, &str)] = &[
    ("pipe_blend_color", 0, 0, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 1, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 2, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 3, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 4, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 5, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 6, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 7, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 8, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_color", 0, 9, "BlendColor { color: [10001.25, 10002.25, 10003.25, 10004.25] }"),
    ("pipe_blend_state", 1, 0, "Some(BlendState { independent_blend_enable: 1, logicop_enable: 1, logicop_func: Logicop(4), dither: 1, alpha_to_coverage: 1, alpha_to_coverage_dither: 1, alpha_to_one: 1, max_rt: 7, advanced_blend_func: 10, blend_coherent: 1, is_yuv: 1, rt: [RtBlendState { blend_enable: 1, rgb_func: 5, rgb_src_factor: Blendfactor(25), rgb_dst_factor: Blendfactor(26), alpha_func: 1, alpha_src_factor: Blendfactor(28), alpha_dst_factor: Blendfactor(29), colormask: 5 }, RtBlendState { blend_enable: 1, rgb_func: 6, rgb_src_factor: Blendfactor(2), rgb_dst_factor: Blendfactor(3), alpha_func: 2, alpha_src_factor: Blendfactor(5), alpha_dst_factor: Blendfactor(6), colormask: 13 }, RtBlendState { blend_enable: 1, rgb_func: 7, rgb_src_factor: Blendfactor(10), rgb_dst_factor: Blendfactor(11), alpha_func: 3, alpha_src_factor: Blendfactor(13), alpha_dst_factor: Blendfactor(14), colormask: 6 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(18), rgb_dst_factor: Blendfactor(19), alpha_func: 4, alpha_src_factor: Blendfactor(21), alpha_dst_factor: Blendfactor(22), colormask: 14 }, RtBlendState { blend_enable: 1, rgb_func: 2, rgb_src_factor: Blendfactor(26), rgb_dst_factor: Blendfactor(27), alpha_func: 5, alpha_src_factor: Blendfactor(29), alpha_dst_factor: Blendfactor(30), colormask: 7 }, RtBlendState { blend_enable: 1, rgb_func: 3, rgb_src_factor: Blendfactor(3), rgb_dst_factor: Blendfactor(4), alpha_func: 6, alpha_src_factor: Blendfactor(6), alpha_dst_factor: Blendfactor(7), colormask: 15 }, RtBlendState { blend_enable: 1, rgb_func: 4, rgb_src_factor: Blendfactor(11), rgb_dst_factor: Blendfactor(12), alpha_func: 7, alpha_src_factor: Blendfactor(14), alpha_dst_factor: Blendfactor(15), colormask: 8 }, RtBlendState { blend_enable: 1, rgb_func: 5, rgb_src_factor: Blendfactor(19), rgb_dst_factor: Blendfactor(20), alpha_func: 1, alpha_src_factor: Blendfactor(22), alpha_dst_factor: Blendfactor(23), colormask: 1 }] })"),
    ("pipe_blend_state", 1, 1, "Some(BlendState { independent_blend_enable: 1, logicop_enable: 0, logicop_func: Logicop(1), dither: 0, alpha_to_coverage: 1, alpha_to_coverage_dither: 0, alpha_to_one: 1, max_rt: 0, advanced_blend_func: 1, blend_coherent: 0, is_yuv: 1, rt: [RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 1, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(0), colormask: 1 }] })"),
    ("pipe_blend_state", 1, 2, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 1, logicop_func: Logicop(1), dither: 0, alpha_to_coverage: 0, alpha_to_coverage_dither: 1, alpha_to_one: 1, max_rt: 0, advanced_blend_func: 0, blend_coherent: 1, is_yuv: 1, rt: [RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(1), colormask: 1 }] })"),
    ("pipe_blend_state", 1, 3, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 0, logicop_func: Logicop(0), dither: 1, alpha_to_coverage: 1, alpha_to_coverage_dither: 1, alpha_to_one: 1, max_rt: 0, advanced_blend_func: 0, blend_coherent: 0, is_yuv: 0, rt: [RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }] })"),
    ("pipe_blend_state", 1, 4, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 0, logicop_func: Logicop(0), dither: 0, alpha_to_coverage: 0, alpha_to_coverage_dither: 0, alpha_to_one: 0, max_rt: 1, advanced_blend_func: 1, blend_coherent: 1, is_yuv: 1, rt: [RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }] })"),
    ("pipe_blend_state", 1, 5, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 0, logicop_func: Logicop(0), dither: 0, alpha_to_coverage: 0, alpha_to_coverage_dither: 0, alpha_to_one: 0, max_rt: 0, advanced_blend_func: 0, blend_coherent: 0, is_yuv: 0, rt: [RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }] })"),
    ("pipe_blend_state", 1, 6, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 0, logicop_func: Logicop(0), dither: 0, alpha_to_coverage: 0, alpha_to_coverage_dither: 0, alpha_to_one: 0, max_rt: 0, advanced_blend_func: 0, blend_coherent: 0, is_yuv: 0, rt: [RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }] })"),
    ("pipe_blend_state", 1, 7, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 0, logicop_func: Logicop(0), dither: 0, alpha_to_coverage: 0, alpha_to_coverage_dither: 0, alpha_to_one: 0, max_rt: 0, advanced_blend_func: 0, blend_coherent: 0, is_yuv: 0, rt: [RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }, RtBlendState { blend_enable: 1, rgb_func: 1, rgb_src_factor: Blendfactor(1), rgb_dst_factor: Blendfactor(1), alpha_func: 1, alpha_src_factor: Blendfactor(1), alpha_dst_factor: Blendfactor(1), colormask: 1 }] })"),
    ("pipe_blend_state", 1, 8, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 0, logicop_func: Logicop(0), dither: 0, alpha_to_coverage: 0, alpha_to_coverage_dither: 0, alpha_to_one: 0, max_rt: 0, advanced_blend_func: 0, blend_coherent: 0, is_yuv: 0, rt: [RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }] })"),
    ("pipe_blend_state", 1, 9, "Some(BlendState { independent_blend_enable: 0, logicop_enable: 0, logicop_func: Logicop(0), dither: 0, alpha_to_coverage: 0, alpha_to_coverage_dither: 0, alpha_to_one: 0, max_rt: 0, advanced_blend_func: 0, blend_coherent: 0, is_yuv: 0, rt: [RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }, RtBlendState { blend_enable: 0, rgb_func: 0, rgb_src_factor: Blendfactor(0), rgb_dst_factor: Blendfactor(0), alpha_func: 0, alpha_src_factor: Blendfactor(0), alpha_dst_factor: Blendfactor(0), colormask: 0 }] })"),
    ("pipe_box", 2, 0, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 1, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 2, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 3, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 4, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 5, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 6, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 7, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 8, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_box", 2, 9, "PipeBox { x: -74537, width: -74538, y: -74539, height: -74540, z: -9261, depth: -9262 }"),
    ("pipe_clip_state", 3, 0, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 1, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 2, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 3, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 4, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 5, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 6, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 7, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 8, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_clip_state", 3, 9, "ClipState { ucp: [[10001.25, 10002.25, 10003.25, 10004.25], [10005.25, 10006.25, 10007.25, 10008.25], [10009.25, 10010.25, 10011.25, 10012.25], [10013.25, 10014.25, 10015.25, 10016.25], [10017.25, 10018.25, 10019.25, 10020.25], [10021.25, 10022.25, 10023.25, 10024.25], [10025.25, 10026.25, 10027.25, 10028.25], [10029.25, 10030.25, 10031.25, 10032.25]] }"),
    ("pipe_compute_state", 4, 0, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 1, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 2, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 3, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 4, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 5, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 6, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 7, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 8, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_compute_state", 4, 9, "ComputeState { static_shared_mem: 2147558185 }"),
    ("pipe_depth_stencil_alpha_state", 5, 0, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 1, func: CompareFunc(1), fail_op: StencilOp(2), zpass_op: StencilOp(3), zfail_op: StencilOp(4), valuemask: 82, writemask: 83 }, StencilState { enabled: 1, func: CompareFunc(1), fail_op: StencilOp(2), zpass_op: StencilOp(3), zfail_op: StencilOp(4), valuemask: 89, writemask: 90 }], alpha_enabled: 1, alpha_func: CompareFunc(1), depth_enabled: 1, depth_writemask: 1, depth_func: CompareFunc(4), depth_bounds_test: 1, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 1, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 1, func: CompareFunc(0), fail_op: StencilOp(1), zpass_op: StencilOp(0), zfail_op: StencilOp(1), valuemask: 0, writemask: 1 }, StencilState { enabled: 0, func: CompareFunc(1), fail_op: StencilOp(0), zpass_op: StencilOp(1), zfail_op: StencilOp(0), valuemask: 1, writemask: 0 }], alpha_enabled: 1, alpha_func: CompareFunc(0), depth_enabled: 1, depth_writemask: 0, depth_func: CompareFunc(1), depth_bounds_test: 0, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 2, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(1), fail_op: StencilOp(1), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 1, writemask: 1 }, StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(1), zpass_op: StencilOp(1), zfail_op: StencilOp(0), valuemask: 0, writemask: 1 }], alpha_enabled: 1, alpha_func: CompareFunc(0), depth_enabled: 0, depth_writemask: 1, depth_func: CompareFunc(1), depth_bounds_test: 0, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 3, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(1), zfail_op: StencilOp(1), valuemask: 1, writemask: 1 }, StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(1), valuemask: 1, writemask: 1 }], alpha_enabled: 1, alpha_func: CompareFunc(0), depth_enabled: 0, depth_writemask: 0, depth_func: CompareFunc(0), depth_bounds_test: 1, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 4, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }, StencilState { enabled: 1, func: CompareFunc(1), fail_op: StencilOp(1), zpass_op: StencilOp(1), zfail_op: StencilOp(1), valuemask: 1, writemask: 1 }], alpha_enabled: 1, alpha_func: CompareFunc(0), depth_enabled: 0, depth_writemask: 0, depth_func: CompareFunc(0), depth_bounds_test: 0, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 5, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }, StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }], alpha_enabled: 0, alpha_func: CompareFunc(1), depth_enabled: 1, depth_writemask: 1, depth_func: CompareFunc(1), depth_bounds_test: 1, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 6, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }, StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }], alpha_enabled: 0, alpha_func: CompareFunc(0), depth_enabled: 0, depth_writemask: 0, depth_func: CompareFunc(0), depth_bounds_test: 0, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 7, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }, StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }], alpha_enabled: 0, alpha_func: CompareFunc(0), depth_enabled: 0, depth_writemask: 0, depth_func: CompareFunc(0), depth_bounds_test: 0, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 8, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }, StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }], alpha_enabled: 0, alpha_func: CompareFunc(0), depth_enabled: 0, depth_writemask: 0, depth_func: CompareFunc(0), depth_bounds_test: 0, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_depth_stencil_alpha_state", 5, 9, "Some(DepthStencilAlphaState { stencil: [StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }, StencilState { enabled: 0, func: CompareFunc(0), fail_op: StencilOp(0), zpass_op: StencilOp(0), zfail_op: StencilOp(0), valuemask: 0, writemask: 0 }], alpha_enabled: 0, alpha_func: CompareFunc(0), depth_enabled: 0, depth_writemask: 0, depth_func: CompareFunc(0), depth_bounds_test: 0, alpha_ref_value: 10021.25, depth_bounds_min: 10022.25, depth_bounds_max: 10023.25 })"),
    ("pipe_draw_start_count_bias", 6, 0, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 1, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 2, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 3, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 4, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 5, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 6, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 7, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 8, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_draw_start_count_bias", 6, 9, "DrawStartCountBias { start: 2147558185, count: 2147558186, index_bias: -74539 }"),
    ("pipe_poly_stipple", 7, 0, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 1, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 2, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 3, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 4, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 5, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 6, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 7, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 8, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_poly_stipple", 7, 9, "PolyStipple { stipple: [2147558185, 2147558186, 2147558187, 2147558188, 2147558189, 2147558190, 2147558191, 2147558192, 2147558193, 2147558194, 2147558195, 2147558196, 2147558197, 2147558198, 2147558199, 2147558200, 2147558201, 2147558202, 2147558203, 2147558204, 2147558205, 2147558206, 2147558207, 2147558208, 2147558209, 2147558210, 2147558211, 2147558212, 2147558213, 2147558214, 2147558215, 2147558216] }"),
    ("pipe_rasterizer_state", 8, 0, "Some(RasterizerState { flatshade: 1, light_twoside: 1, clamp_vertex_color: 1, clamp_fragment_color: 1, front_ccw: 1, cull_face: 1, fill_front: 2, fill_back: 3, offset_point: 1, offset_line: 1, offset_tri: 1, scissor: 1, poly_smooth: 1, poly_stipple_enable: 1, point_smooth: 1, sprite_coord_mode: SpriteCoordMode(1), point_quad_rasterization: 1, point_line_tri_clip: 1, point_size_per_vertex: 1, multisample: 1, no_ms_sample_mask_out: 1, force_persample_interp: 1, line_smooth: 1, line_stipple_enable: 1, line_last_pixel: 1, line_rectangular: 1, conservative_raster_mode: ConservativeRasterMode(1), flatshade_first: 1, half_pixel_center: 1, bottom_edge_rule: 1, subpixel_precision_x: 2, subpixel_precision_y: 3, rasterizer_discard: 1, rasterization_stream: 2, tile_raster_order_fixed: 1, tile_raster_order_increasing_x: 1, tile_raster_order_increasing_y: 1, depth_clip_near: 1, depth_clip_far: 1, depth_clamp: 1, clip_halfz: 1, offset_units_unscaled: 1, unclamped_fragment_depth_values: 1, clip_plane_enable: 120, representative_fragment_test: 1, line_stipple_factor: 122, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 1, "Some(RasterizerState { flatshade: 1, light_twoside: 0, clamp_vertex_color: 1, clamp_fragment_color: 0, front_ccw: 1, cull_face: 0, fill_front: 1, fill_back: 0, offset_point: 1, offset_line: 0, offset_tri: 1, scissor: 0, poly_smooth: 1, poly_stipple_enable: 0, point_smooth: 1, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 1, point_line_tri_clip: 0, point_size_per_vertex: 1, multisample: 0, no_ms_sample_mask_out: 1, force_persample_interp: 0, line_smooth: 1, line_stipple_enable: 0, line_last_pixel: 1, line_rectangular: 0, conservative_raster_mode: ConservativeRasterMode(1), flatshade_first: 0, half_pixel_center: 1, bottom_edge_rule: 0, subpixel_precision_x: 1, subpixel_precision_y: 0, rasterizer_discard: 1, rasterization_stream: 0, tile_raster_order_fixed: 1, tile_raster_order_increasing_x: 0, tile_raster_order_increasing_y: 1, depth_clip_near: 0, depth_clip_far: 1, depth_clamp: 0, clip_halfz: 1, offset_units_unscaled: 0, unclamped_fragment_depth_values: 1, clip_plane_enable: 0, representative_fragment_test: 1, line_stipple_factor: 0, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 2, "Some(RasterizerState { flatshade: 0, light_twoside: 1, clamp_vertex_color: 1, clamp_fragment_color: 0, front_ccw: 0, cull_face: 1, fill_front: 1, fill_back: 0, offset_point: 0, offset_line: 1, offset_tri: 1, scissor: 0, poly_smooth: 0, poly_stipple_enable: 1, point_smooth: 1, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 0, point_line_tri_clip: 1, point_size_per_vertex: 1, multisample: 0, no_ms_sample_mask_out: 0, force_persample_interp: 1, line_smooth: 1, line_stipple_enable: 0, line_last_pixel: 0, line_rectangular: 1, conservative_raster_mode: ConservativeRasterMode(1), flatshade_first: 0, half_pixel_center: 0, bottom_edge_rule: 1, subpixel_precision_x: 1, subpixel_precision_y: 0, rasterizer_discard: 0, rasterization_stream: 1, tile_raster_order_fixed: 1, tile_raster_order_increasing_x: 0, tile_raster_order_increasing_y: 0, depth_clip_near: 1, depth_clip_far: 1, depth_clamp: 0, clip_halfz: 0, offset_units_unscaled: 1, unclamped_fragment_depth_values: 1, clip_plane_enable: 0, representative_fragment_test: 0, line_stipple_factor: 1, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 3, "Some(RasterizerState { flatshade: 0, light_twoside: 0, clamp_vertex_color: 0, clamp_fragment_color: 1, front_ccw: 1, cull_face: 1, fill_front: 1, fill_back: 0, offset_point: 0, offset_line: 0, offset_tri: 0, scissor: 1, poly_smooth: 1, poly_stipple_enable: 1, point_smooth: 1, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 0, point_line_tri_clip: 0, point_size_per_vertex: 0, multisample: 1, no_ms_sample_mask_out: 1, force_persample_interp: 1, line_smooth: 1, line_stipple_enable: 0, line_last_pixel: 0, line_rectangular: 0, conservative_raster_mode: ConservativeRasterMode(0), flatshade_first: 1, half_pixel_center: 1, bottom_edge_rule: 1, subpixel_precision_x: 1, subpixel_precision_y: 0, rasterizer_discard: 0, rasterization_stream: 0, tile_raster_order_fixed: 0, tile_raster_order_increasing_x: 1, tile_raster_order_increasing_y: 1, depth_clip_near: 1, depth_clip_far: 1, depth_clamp: 0, clip_halfz: 0, offset_units_unscaled: 0, unclamped_fragment_depth_values: 0, clip_plane_enable: 1, representative_fragment_test: 1, line_stipple_factor: 1, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 4, "Some(RasterizerState { flatshade: 0, light_twoside: 0, clamp_vertex_color: 0, clamp_fragment_color: 0, front_ccw: 0, cull_face: 0, fill_front: 0, fill_back: 1, offset_point: 1, offset_line: 1, offset_tri: 1, scissor: 1, poly_smooth: 1, poly_stipple_enable: 1, point_smooth: 1, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 0, point_line_tri_clip: 0, point_size_per_vertex: 0, multisample: 0, no_ms_sample_mask_out: 0, force_persample_interp: 0, line_smooth: 0, line_stipple_enable: 1, line_last_pixel: 1, line_rectangular: 1, conservative_raster_mode: ConservativeRasterMode(1), flatshade_first: 1, half_pixel_center: 1, bottom_edge_rule: 1, subpixel_precision_x: 1, subpixel_precision_y: 0, rasterizer_discard: 0, rasterization_stream: 0, tile_raster_order_fixed: 0, tile_raster_order_increasing_x: 0, tile_raster_order_increasing_y: 0, depth_clip_near: 0, depth_clip_far: 0, depth_clamp: 1, clip_halfz: 1, offset_units_unscaled: 1, unclamped_fragment_depth_values: 1, clip_plane_enable: 1, representative_fragment_test: 1, line_stipple_factor: 1, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 5, "Some(RasterizerState { flatshade: 0, light_twoside: 0, clamp_vertex_color: 0, clamp_fragment_color: 0, front_ccw: 0, cull_face: 0, fill_front: 0, fill_back: 0, offset_point: 0, offset_line: 0, offset_tri: 0, scissor: 0, poly_smooth: 0, poly_stipple_enable: 0, point_smooth: 0, sprite_coord_mode: SpriteCoordMode(1), point_quad_rasterization: 1, point_line_tri_clip: 1, point_size_per_vertex: 1, multisample: 1, no_ms_sample_mask_out: 1, force_persample_interp: 1, line_smooth: 1, line_stipple_enable: 1, line_last_pixel: 1, line_rectangular: 1, conservative_raster_mode: ConservativeRasterMode(1), flatshade_first: 1, half_pixel_center: 1, bottom_edge_rule: 1, subpixel_precision_x: 1, subpixel_precision_y: 0, rasterizer_discard: 0, rasterization_stream: 0, tile_raster_order_fixed: 0, tile_raster_order_increasing_x: 0, tile_raster_order_increasing_y: 0, depth_clip_near: 0, depth_clip_far: 0, depth_clamp: 0, clip_halfz: 0, offset_units_unscaled: 0, unclamped_fragment_depth_values: 0, clip_plane_enable: 0, representative_fragment_test: 0, line_stipple_factor: 0, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 6, "Some(RasterizerState { flatshade: 0, light_twoside: 0, clamp_vertex_color: 0, clamp_fragment_color: 0, front_ccw: 0, cull_face: 0, fill_front: 0, fill_back: 0, offset_point: 0, offset_line: 0, offset_tri: 0, scissor: 0, poly_smooth: 0, poly_stipple_enable: 0, point_smooth: 0, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 0, point_line_tri_clip: 0, point_size_per_vertex: 0, multisample: 0, no_ms_sample_mask_out: 0, force_persample_interp: 0, line_smooth: 0, line_stipple_enable: 0, line_last_pixel: 0, line_rectangular: 0, conservative_raster_mode: ConservativeRasterMode(0), flatshade_first: 0, half_pixel_center: 0, bottom_edge_rule: 0, subpixel_precision_x: 0, subpixel_precision_y: 1, rasterizer_discard: 1, rasterization_stream: 1, tile_raster_order_fixed: 1, tile_raster_order_increasing_x: 1, tile_raster_order_increasing_y: 1, depth_clip_near: 1, depth_clip_far: 1, depth_clamp: 1, clip_halfz: 1, offset_units_unscaled: 1, unclamped_fragment_depth_values: 1, clip_plane_enable: 1, representative_fragment_test: 1, line_stipple_factor: 1, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 7, "Some(RasterizerState { flatshade: 0, light_twoside: 0, clamp_vertex_color: 0, clamp_fragment_color: 0, front_ccw: 0, cull_face: 0, fill_front: 0, fill_back: 0, offset_point: 0, offset_line: 0, offset_tri: 0, scissor: 0, poly_smooth: 0, poly_stipple_enable: 0, point_smooth: 0, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 0, point_line_tri_clip: 0, point_size_per_vertex: 0, multisample: 0, no_ms_sample_mask_out: 0, force_persample_interp: 0, line_smooth: 0, line_stipple_enable: 0, line_last_pixel: 0, line_rectangular: 0, conservative_raster_mode: ConservativeRasterMode(0), flatshade_first: 0, half_pixel_center: 0, bottom_edge_rule: 0, subpixel_precision_x: 0, subpixel_precision_y: 0, rasterizer_discard: 0, rasterization_stream: 0, tile_raster_order_fixed: 0, tile_raster_order_increasing_x: 0, tile_raster_order_increasing_y: 0, depth_clip_near: 0, depth_clip_far: 0, depth_clamp: 0, clip_halfz: 0, offset_units_unscaled: 0, unclamped_fragment_depth_values: 0, clip_plane_enable: 0, representative_fragment_test: 0, line_stipple_factor: 0, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 8, "Some(RasterizerState { flatshade: 0, light_twoside: 0, clamp_vertex_color: 0, clamp_fragment_color: 0, front_ccw: 0, cull_face: 0, fill_front: 0, fill_back: 0, offset_point: 0, offset_line: 0, offset_tri: 0, scissor: 0, poly_smooth: 0, poly_stipple_enable: 0, point_smooth: 0, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 0, point_line_tri_clip: 0, point_size_per_vertex: 0, multisample: 0, no_ms_sample_mask_out: 0, force_persample_interp: 0, line_smooth: 0, line_stipple_enable: 0, line_last_pixel: 0, line_rectangular: 0, conservative_raster_mode: ConservativeRasterMode(0), flatshade_first: 0, half_pixel_center: 0, bottom_edge_rule: 0, subpixel_precision_x: 0, subpixel_precision_y: 0, rasterizer_discard: 0, rasterization_stream: 0, tile_raster_order_fixed: 0, tile_raster_order_increasing_x: 0, tile_raster_order_increasing_y: 0, depth_clip_near: 0, depth_clip_far: 0, depth_clamp: 0, clip_halfz: 0, offset_units_unscaled: 0, unclamped_fragment_depth_values: 0, clip_plane_enable: 0, representative_fragment_test: 0, line_stipple_factor: 0, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_rasterizer_state", 8, 9, "Some(RasterizerState { flatshade: 0, light_twoside: 0, clamp_vertex_color: 0, clamp_fragment_color: 0, front_ccw: 0, cull_face: 0, fill_front: 0, fill_back: 0, offset_point: 0, offset_line: 0, offset_tri: 0, scissor: 0, poly_smooth: 0, poly_stipple_enable: 0, point_smooth: 0, sprite_coord_mode: SpriteCoordMode(0), point_quad_rasterization: 0, point_line_tri_clip: 0, point_size_per_vertex: 0, multisample: 0, no_ms_sample_mask_out: 0, force_persample_interp: 0, line_smooth: 0, line_stipple_enable: 0, line_last_pixel: 0, line_rectangular: 0, conservative_raster_mode: ConservativeRasterMode(0), flatshade_first: 0, half_pixel_center: 0, bottom_edge_rule: 0, subpixel_precision_x: 0, subpixel_precision_y: 0, rasterizer_discard: 0, rasterization_stream: 0, tile_raster_order_fixed: 0, tile_raster_order_increasing_x: 0, tile_raster_order_increasing_y: 0, depth_clip_near: 0, depth_clip_far: 0, depth_clamp: 0, clip_halfz: 0, offset_units_unscaled: 0, unclamped_fragment_depth_values: 0, clip_plane_enable: 0, representative_fragment_test: 0, line_stipple_factor: 0, line_stipple_pattern: 9303, sprite_coord_enable: 42072, line_width: 10049.25, point_size: 10050.25, offset_units: 10051.25, offset_scale: 10052.25, offset_clamp: 10053.25, conservative_raster_dilate: 10054.25 })"),
    ("pipe_resource", 9, 0, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(82), last_level: 8, nr_samples: 9, nr_storage_samples: 10, nr_sparse_levels: 11, compression_rate: 12, usage: ResourceUsage(13), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 1, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(1), last_level: 0, nr_samples: 1, nr_storage_samples: 0, nr_sparse_levels: 1, compression_rate: 0, usage: ResourceUsage(1), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 2, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 1, nr_samples: 1, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 1, usage: ResourceUsage(1), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 3, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 1, nr_sparse_levels: 1, compression_rate: 1, usage: ResourceUsage(1), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 4, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: ResourceUsage(0), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 5, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: ResourceUsage(0), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 6, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: ResourceUsage(0), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 7, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: ResourceUsage(0), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 8, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: ResourceUsage(0), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_resource", 9, 9, "Some(ResourceTemplate { width0: 2147558185, height0: 2147558186, depth0: 42027, array_size: 42028, format: Format(9261), target: TextureTarget(0), last_level: 0, nr_samples: 0, nr_storage_samples: 0, nr_sparse_levels: 0, compression_rate: 0, usage: ResourceUsage(0), bind: 2147558197, flags: 2147558198 })"),
    ("pipe_sampler_state", 10, 0, "Some(SamplerState { wrap_s: TexWrap(7), wrap_t: TexWrap(1), wrap_r: TexWrap(2), min_img_filter: TexFilter(1), min_mip_filter: TexMipfilter(3), mag_img_filter: TexFilter(1), compare_mode: TexCompare(1), compare_func: CompareFunc(7), unnormalized_coords: 1, max_anisotropy: 21, seamless_cube_map: 1, border_color_is_integer: 1, reduction_mode: TexReductionMode(2), pad: 25, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 1, "Some(SamplerState { wrap_s: TexWrap(1), wrap_t: TexWrap(0), wrap_r: TexWrap(1), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(1), mag_img_filter: TexFilter(0), compare_mode: TexCompare(1), compare_func: CompareFunc(0), unnormalized_coords: 1, max_anisotropy: 0, seamless_cube_map: 1, border_color_is_integer: 0, reduction_mode: TexReductionMode(1), pad: 0, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 2, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(1), wrap_r: TexWrap(1), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(0), mag_img_filter: TexFilter(1), compare_mode: TexCompare(1), compare_func: CompareFunc(0), unnormalized_coords: 0, max_anisotropy: 1, seamless_cube_map: 1, border_color_is_integer: 0, reduction_mode: TexReductionMode(0), pad: 1, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 3, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(0), wrap_r: TexWrap(0), min_img_filter: TexFilter(1), min_mip_filter: TexMipfilter(1), mag_img_filter: TexFilter(1), compare_mode: TexCompare(1), compare_func: CompareFunc(0), unnormalized_coords: 0, max_anisotropy: 0, seamless_cube_map: 0, border_color_is_integer: 1, reduction_mode: TexReductionMode(1), pad: 1, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 4, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(0), wrap_r: TexWrap(0), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(0), mag_img_filter: TexFilter(0), compare_mode: TexCompare(0), compare_func: CompareFunc(1), unnormalized_coords: 1, max_anisotropy: 1, seamless_cube_map: 1, border_color_is_integer: 1, reduction_mode: TexReductionMode(1), pad: 1, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 5, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(0), wrap_r: TexWrap(0), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(0), mag_img_filter: TexFilter(0), compare_mode: TexCompare(0), compare_func: CompareFunc(0), unnormalized_coords: 0, max_anisotropy: 0, seamless_cube_map: 0, border_color_is_integer: 0, reduction_mode: TexReductionMode(0), pad: 0, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 6, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(0), wrap_r: TexWrap(0), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(0), mag_img_filter: TexFilter(0), compare_mode: TexCompare(0), compare_func: CompareFunc(0), unnormalized_coords: 0, max_anisotropy: 0, seamless_cube_map: 0, border_color_is_integer: 0, reduction_mode: TexReductionMode(0), pad: 0, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 7, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(0), wrap_r: TexWrap(0), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(0), mag_img_filter: TexFilter(0), compare_mode: TexCompare(0), compare_func: CompareFunc(0), unnormalized_coords: 0, max_anisotropy: 0, seamless_cube_map: 0, border_color_is_integer: 0, reduction_mode: TexReductionMode(0), pad: 0, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 8, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(0), wrap_r: TexWrap(0), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(0), mag_img_filter: TexFilter(0), compare_mode: TexCompare(0), compare_func: CompareFunc(0), unnormalized_coords: 0, max_anisotropy: 0, seamless_cube_map: 0, border_color_is_integer: 0, reduction_mode: TexReductionMode(0), pad: 0, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_sampler_state", 10, 9, "Some(SamplerState { wrap_s: TexWrap(0), wrap_t: TexWrap(0), wrap_r: TexWrap(0), min_img_filter: TexFilter(0), min_mip_filter: TexMipfilter(0), mag_img_filter: TexFilter(0), compare_mode: TexCompare(0), compare_func: CompareFunc(0), unnormalized_coords: 0, max_anisotropy: 0, seamless_cube_map: 0, border_color_is_integer: 0, reduction_mode: TexReductionMode(0), pad: 0, lod_bias: 10015.25, min_lod: 10016.25, max_lod: 10017.25, border_color: [74554, 74555, 74556, 74557], border_color_format: Format(2147558206) })"),
    ("pipe_scissor_state", 11, 0, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 1, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 2, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 3, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 4, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 5, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 6, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 7, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 8, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_scissor_state", 11, 9, "ScissorState { minx: 2147558185, miny: 2147558186, maxx: 2147558187, maxy: 2147558188 }"),
    ("pipe_shader_state", 12, 0, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 61, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9266, stream: 3 }, StreamOutput { register_index: 4, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9272, stream: 3 }, StreamOutput { register_index: 10, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9278, stream: 3 }, StreamOutput { register_index: 16, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9284, stream: 3 }, StreamOutput { register_index: 22, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9290, stream: 3 }, StreamOutput { register_index: 28, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9296, stream: 3 }, StreamOutput { register_index: 34, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9302, stream: 3 }, StreamOutput { register_index: 40, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9308, stream: 3 }, StreamOutput { register_index: 46, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9314, stream: 3 }, StreamOutput { register_index: 52, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9320, stream: 3 }, StreamOutput { register_index: 58, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9326, stream: 3 }, StreamOutput { register_index: 1, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9332, stream: 3 }, StreamOutput { register_index: 7, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9338, stream: 3 }, StreamOutput { register_index: 13, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9344, stream: 3 }, StreamOutput { register_index: 19, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9350, stream: 3 }, StreamOutput { register_index: 25, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9356, stream: 3 }, StreamOutput { register_index: 31, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9362, stream: 3 }, StreamOutput { register_index: 37, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9368, stream: 3 }, StreamOutput { register_index: 43, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9374, stream: 3 }, StreamOutput { register_index: 49, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9380, stream: 3 }, StreamOutput { register_index: 55, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9386, stream: 3 }, StreamOutput { register_index: 61, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9392, stream: 3 }, StreamOutput { register_index: 4, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9398, stream: 3 }, StreamOutput { register_index: 10, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9404, stream: 3 }, StreamOutput { register_index: 16, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9410, stream: 3 }, StreamOutput { register_index: 22, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9416, stream: 3 }, StreamOutput { register_index: 28, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9422, stream: 3 }, StreamOutput { register_index: 34, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9428, stream: 3 }, StreamOutput { register_index: 40, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9434, stream: 3 }, StreamOutput { register_index: 46, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9440, stream: 3 }, StreamOutput { register_index: 52, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9446, stream: 3 }, StreamOutput { register_index: 58, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9452, stream: 3 }, StreamOutput { register_index: 1, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9458, stream: 3 }, StreamOutput { register_index: 7, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9464, stream: 3 }, StreamOutput { register_index: 13, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9470, stream: 3 }, StreamOutput { register_index: 19, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9476, stream: 3 }, StreamOutput { register_index: 25, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9482, stream: 3 }, StreamOutput { register_index: 31, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9488, stream: 3 }, StreamOutput { register_index: 37, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9494, stream: 3 }, StreamOutput { register_index: 43, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9500, stream: 3 }, StreamOutput { register_index: 49, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9506, stream: 3 }, StreamOutput { register_index: 55, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9512, stream: 3 }, StreamOutput { register_index: 61, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9518, stream: 3 }, StreamOutput { register_index: 4, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9524, stream: 3 }, StreamOutput { register_index: 10, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9530, stream: 3 }, StreamOutput { register_index: 16, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9536, stream: 3 }, StreamOutput { register_index: 22, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9542, stream: 3 }, StreamOutput { register_index: 28, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9548, stream: 3 }, StreamOutput { register_index: 34, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9554, stream: 3 }, StreamOutput { register_index: 40, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9560, stream: 3 }, StreamOutput { register_index: 46, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9566, stream: 3 }, StreamOutput { register_index: 52, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9572, stream: 3 }, StreamOutput { register_index: 58, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9578, stream: 3 }, StreamOutput { register_index: 1, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9584, stream: 3 }, StreamOutput { register_index: 7, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9590, stream: 3 }, StreamOutput { register_index: 13, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9596, stream: 3 }, StreamOutput { register_index: 19, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9602, stream: 3 }, StreamOutput { register_index: 25, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9608, stream: 3 }, StreamOutput { register_index: 31, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9614, stream: 3 }, StreamOutput { register_index: 37, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9620, stream: 3 }, StreamOutput { register_index: 43, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9626, stream: 3 }, StreamOutput { register_index: 49, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9632, stream: 3 }, StreamOutput { register_index: 55, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9638, stream: 3 }, StreamOutput { register_index: 61, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9644, stream: 3 }, StreamOutput { register_index: 4, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9650, stream: 3 }, StreamOutput { register_index: 10, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9656, stream: 3 }, StreamOutput { register_index: 16, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9662, stream: 3 }, StreamOutput { register_index: 22, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9668, stream: 3 }, StreamOutput { register_index: 28, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9674, stream: 3 }, StreamOutput { register_index: 34, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9680, stream: 3 }, StreamOutput { register_index: 40, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9686, stream: 3 }, StreamOutput { register_index: 46, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9692, stream: 3 }, StreamOutput { register_index: 52, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9698, stream: 3 }, StreamOutput { register_index: 58, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9704, stream: 3 }, StreamOutput { register_index: 1, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9710, stream: 3 }, StreamOutput { register_index: 7, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9716, stream: 3 }, StreamOutput { register_index: 13, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9722, stream: 3 }, StreamOutput { register_index: 19, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9728, stream: 3 }, StreamOutput { register_index: 25, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9734, stream: 3 }, StreamOutput { register_index: 31, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9740, stream: 3 }, StreamOutput { register_index: 37, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9746, stream: 3 }, StreamOutput { register_index: 43, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9752, stream: 3 }, StreamOutput { register_index: 49, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9758, stream: 3 }, StreamOutput { register_index: 55, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9764, stream: 3 }, StreamOutput { register_index: 61, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9770, stream: 3 }, StreamOutput { register_index: 4, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9776, stream: 3 }, StreamOutput { register_index: 10, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9782, stream: 3 }, StreamOutput { register_index: 16, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9788, stream: 3 }, StreamOutput { register_index: 22, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9794, stream: 3 }, StreamOutput { register_index: 28, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9800, stream: 3 }, StreamOutput { register_index: 34, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9806, stream: 3 }, StreamOutput { register_index: 40, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9812, stream: 3 }, StreamOutput { register_index: 46, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9818, stream: 3 }, StreamOutput { register_index: 52, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9824, stream: 3 }, StreamOutput { register_index: 58, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9830, stream: 3 }, StreamOutput { register_index: 1, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9836, stream: 3 }, StreamOutput { register_index: 7, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9842, stream: 3 }, StreamOutput { register_index: 13, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9848, stream: 3 }, StreamOutput { register_index: 19, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9854, stream: 3 }, StreamOutput { register_index: 25, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9860, stream: 3 }, StreamOutput { register_index: 31, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9866, stream: 3 }, StreamOutput { register_index: 37, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9872, stream: 3 }, StreamOutput { register_index: 43, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9878, stream: 3 }, StreamOutput { register_index: 49, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9884, stream: 3 }, StreamOutput { register_index: 55, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9890, stream: 3 }, StreamOutput { register_index: 61, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9896, stream: 3 }, StreamOutput { register_index: 4, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9902, stream: 3 }, StreamOutput { register_index: 10, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9908, stream: 3 }, StreamOutput { register_index: 16, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9914, stream: 3 }, StreamOutput { register_index: 22, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9920, stream: 3 }, StreamOutput { register_index: 28, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9926, stream: 3 }, StreamOutput { register_index: 34, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9932, stream: 3 }, StreamOutput { register_index: 40, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9938, stream: 3 }, StreamOutput { register_index: 46, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9944, stream: 3 }, StreamOutput { register_index: 52, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9950, stream: 3 }, StreamOutput { register_index: 58, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9956, stream: 3 }, StreamOutput { register_index: 1, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 9962, stream: 3 }, StreamOutput { register_index: 7, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 9968, stream: 3 }, StreamOutput { register_index: 13, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 9974, stream: 3 }, StreamOutput { register_index: 19, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 9980, stream: 3 }, StreamOutput { register_index: 25, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 9986, stream: 3 }, StreamOutput { register_index: 31, start_component: 2, num_components: 5, output_buffer: 6, dst_offset: 9992, stream: 3 }, StreamOutput { register_index: 37, start_component: 2, num_components: 4, output_buffer: 5, dst_offset: 9998, stream: 3 }, StreamOutput { register_index: 43, start_component: 2, num_components: 3, output_buffer: 4, dst_offset: 10004, stream: 3 }, StreamOutput { register_index: 49, start_component: 2, num_components: 2, output_buffer: 3, dst_offset: 10010, stream: 3 }, StreamOutput { register_index: 55, start_component: 2, num_components: 1, output_buffer: 2, dst_offset: 10016, stream: 3 }, StreamOutput { register_index: 61, start_component: 2, num_components: 7, output_buffer: 1, dst_offset: 10022, stream: 3 }, StreamOutput { register_index: 4, start_component: 2, num_components: 6, output_buffer: 7, dst_offset: 10028, stream: 3 }] }, report_compile_error: true })"),
    ("pipe_shader_state", 12, 1, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9266, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9272, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9278, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9284, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9290, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9296, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9302, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9308, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9314, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9320, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9326, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9332, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9338, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9344, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9350, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9356, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9362, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9368, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9374, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9380, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9386, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9392, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9398, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9404, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9410, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9416, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9422, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9428, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9434, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9440, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9446, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9452, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9458, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9464, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9470, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9476, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9482, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9488, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9494, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9500, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9506, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9512, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9518, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9524, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9530, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9536, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9542, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9548, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9554, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9560, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9572, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9578, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9584, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9590, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9596, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9602, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9608, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9614, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9620, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9626, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9632, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9638, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9644, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9650, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9656, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9662, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9668, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9674, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9680, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9686, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9692, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9698, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9704, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9710, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9716, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9722, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9728, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9734, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9740, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9746, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9752, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9758, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9764, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9770, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9776, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9782, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9788, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9794, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9800, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9806, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9812, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9818, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9824, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9830, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9836, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9842, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9848, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9860, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9866, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9872, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9878, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9890, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9896, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9902, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9908, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9914, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9920, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9926, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9932, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9938, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9944, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9950, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9956, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9962, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9968, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9974, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9980, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9986, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 9992, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 9998, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 10004, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 10010, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 10016, stream: 0 }, StreamOutput { register_index: 1, start_component: 0, num_components: 1, output_buffer: 0, dst_offset: 10022, stream: 1 }, StreamOutput { register_index: 0, start_component: 1, num_components: 0, output_buffer: 1, dst_offset: 10028, stream: 0 }] }, report_compile_error: true })"),
    ("pipe_shader_state", 12, 2, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9266, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9272, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9278, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9284, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9290, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9296, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9302, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9308, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9314, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9320, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9326, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9332, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9338, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9344, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9350, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9356, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9362, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9368, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9374, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9380, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9386, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9392, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9398, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9404, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9410, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9416, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9422, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9428, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9434, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9440, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9446, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9452, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9458, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9464, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9470, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9476, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9482, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9488, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9494, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9500, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9506, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9512, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9518, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9524, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9530, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9536, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9542, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9548, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9554, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9560, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9572, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9578, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9584, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9590, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9596, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9602, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9608, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9614, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9620, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9626, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9632, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9638, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9644, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9650, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9656, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9662, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9668, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9674, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9680, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9686, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9692, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9698, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9704, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9710, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9716, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9722, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9728, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9734, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9740, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9746, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9752, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9758, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9764, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9770, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9776, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9782, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9788, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9794, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9800, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9806, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9812, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9818, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9824, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9830, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9836, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9842, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9848, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9860, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9866, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9878, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9890, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9896, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9902, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9908, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9914, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9920, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9926, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9932, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9938, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9944, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9950, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9956, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9962, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9968, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9974, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9980, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9986, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9992, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9998, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 10004, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 10010, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 10016, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 10022, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 10028, stream: 0 }] }, report_compile_error: false })"),
    ("pipe_shader_state", 12, 3, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9266, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9272, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9278, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9284, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9290, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9296, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9302, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9308, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9314, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9320, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9326, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9332, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9338, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9344, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9350, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9356, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9362, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9368, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9374, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9380, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9386, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9392, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9398, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9404, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9410, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9416, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9422, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9428, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9434, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9440, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9446, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9452, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9458, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9464, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9470, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9476, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9482, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9488, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9494, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9500, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9506, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9512, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9518, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9524, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9530, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9536, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9542, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9548, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9554, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9560, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9572, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9578, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9584, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9590, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9596, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9602, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9608, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9614, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9620, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9626, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9632, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9638, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9644, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9650, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9656, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9662, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9668, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9674, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9680, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9686, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9692, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9698, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9704, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9710, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9716, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9722, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9728, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9734, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9740, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9746, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9752, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9758, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9764, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9770, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9776, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9782, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9788, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9794, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9800, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9806, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9812, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9818, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9824, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9830, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9836, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9842, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9848, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9860, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9866, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9878, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9890, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9896, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9902, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9908, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9914, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9920, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9926, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9932, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9938, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9944, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9950, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9956, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9962, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9968, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9974, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9980, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9986, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9992, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9998, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10004, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 10010, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 10016, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10022, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10028, stream: 0 }] }, report_compile_error: false })"),
    ("pipe_shader_state", 12, 4, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9266, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9272, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9278, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9284, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9290, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9296, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9302, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9308, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9314, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9320, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9326, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9332, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9338, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9344, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9350, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9356, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9362, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9368, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9374, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9380, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9386, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9392, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9398, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9404, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9410, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9416, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9422, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9428, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9434, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9440, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9446, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9452, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9458, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9464, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9470, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9476, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9482, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9488, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9494, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9500, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9506, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9512, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9518, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9524, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9530, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9536, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9542, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9548, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9554, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9560, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9572, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9578, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9584, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9590, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9596, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9602, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9608, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9614, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9620, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9626, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9632, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9638, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9644, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9650, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9656, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9662, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9668, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9674, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9680, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9686, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9692, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9698, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9704, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9710, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9716, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9722, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9728, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9734, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9740, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9746, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9752, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9758, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9764, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9770, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9776, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9782, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9788, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9794, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9800, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9806, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9812, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9818, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9824, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9830, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9836, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9842, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9848, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9860, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9866, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9878, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9884, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9890, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9896, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9902, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9908, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9914, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9920, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9926, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9932, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9938, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9944, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9950, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9956, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9962, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9968, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9974, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9980, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9986, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9992, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9998, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10004, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 10010, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10016, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10022, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10028, stream: 0 }] }, report_compile_error: false })"),
    ("pipe_shader_state", 12, 5, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9266, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9272, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9278, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9284, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9290, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9296, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9302, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9308, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9314, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9320, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9326, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9332, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9338, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9344, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9350, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9356, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9362, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9368, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9374, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9380, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9386, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9392, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9398, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9404, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9410, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9416, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9422, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9428, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9434, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9440, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9446, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9452, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9458, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9464, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9470, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9476, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9482, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9488, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9494, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9500, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9506, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9512, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9518, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9524, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9530, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9536, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9542, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9548, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9554, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9560, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9572, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9578, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9584, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9590, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9596, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9602, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9608, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9614, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9620, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9626, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9632, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9638, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9644, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9650, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9656, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9662, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9668, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9674, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9680, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9686, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9692, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9698, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9704, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9710, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9716, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9722, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9728, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9734, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9740, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9746, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9752, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9758, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9764, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9770, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9776, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9782, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9788, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9794, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9800, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9806, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9812, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9818, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9824, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9830, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9836, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9842, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9848, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9854, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9860, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9866, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9878, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9890, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9896, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9902, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9908, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9914, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9920, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9926, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9932, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9938, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9944, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9950, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9956, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9962, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9968, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9974, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9980, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9986, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9992, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9998, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10004, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 10010, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10016, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10022, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10028, stream: 0 }] }, report_compile_error: false })"),
    ("pipe_shader_state", 12, 6, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9266, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9272, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9278, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9284, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9290, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9296, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9302, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9308, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9314, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9320, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9326, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9332, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9338, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9344, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9350, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9356, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9362, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9368, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9374, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9380, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9386, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9392, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9398, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9404, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9410, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9416, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9422, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9428, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9434, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9440, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9446, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9452, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9458, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9464, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9470, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9476, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9482, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9488, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9494, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9500, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9506, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9512, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9518, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9524, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9530, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9536, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9542, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9548, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9554, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9560, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9572, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9578, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9584, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9590, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9596, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9602, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9608, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9614, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9620, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9626, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9632, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9638, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9644, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9650, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9656, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9662, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9668, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9674, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9680, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9686, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9692, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9698, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9704, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9710, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9716, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9722, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9728, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9734, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9740, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9746, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9752, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9758, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9764, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9770, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9776, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9782, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9788, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9794, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9800, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9806, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9812, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9818, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9824, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9830, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9836, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9842, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9848, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9860, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9866, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9878, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9890, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9896, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9902, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9908, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9914, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9920, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9926, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9932, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9938, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9944, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9950, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9956, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9962, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9968, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9974, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9980, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9986, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9992, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9998, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10004, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10010, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10016, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10022, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10028, stream: 0 }] }, report_compile_error: false })"),
    ("pipe_shader_state", 12, 7, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9266, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9272, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9278, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9284, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9290, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9296, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9302, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9308, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9314, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9320, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9326, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9332, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9338, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9344, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9350, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9356, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9362, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9368, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9374, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9380, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9386, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9392, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9398, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9404, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9410, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 0, output_buffer: 0, dst_offset: 9416, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9422, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9428, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9434, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9440, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9446, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9452, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9458, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9464, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9470, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9476, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9482, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9488, stream: 0 }, StreamOutput { register_index: 0, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9494, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9500, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9506, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9512, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9518, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9524, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9530, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9536, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9542, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9548, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9554, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9560, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9572, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9578, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9584, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9590, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9596, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9602, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9608, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9614, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9620, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9626, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9632, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9638, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9644, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9650, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9656, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9662, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9668, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9674, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9680, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9686, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9692, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9698, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9704, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9710, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9716, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 0, dst_offset: 9722, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9728, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9734, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9740, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9746, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9752, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9758, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9764, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9770, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9776, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9782, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9788, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9794, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9800, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9806, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9812, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9818, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9824, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9830, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9836, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9842, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9848, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9860, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9866, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9878, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9890, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9896, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9902, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9908, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9914, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9920, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9926, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9932, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9938, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9944, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9950, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9956, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9962, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9968, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9974, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9980, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9986, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9992, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9998, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10004, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10010, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10016, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10022, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 10028, stream: 0 }] }, report_compile_error: false })"),
    ("pipe_shader_state", 12, 8, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9266, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9272, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9278, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9284, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9290, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9296, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9302, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9308, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9314, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9320, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9326, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9332, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9338, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9344, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9350, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9356, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9362, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9368, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9374, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9380, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9386, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9392, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9398, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9404, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9410, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 1, output_buffer: 1, dst_offset: 9416, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9422, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9428, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9434, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9440, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9446, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9452, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9458, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9464, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9470, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9476, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9482, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9488, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9494, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9500, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9506, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9512, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9518, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9524, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9530, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9536, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9542, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9548, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9554, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9560, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9566, stream: 1 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9572, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9578, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9584, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9590, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9596, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9602, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9608, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9614, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9620, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9626, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9632, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9638, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9644, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9650, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9656, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9662, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9668, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9674, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9680, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9686, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9692, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9698, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9704, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9710, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9716, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 1, dst_offset: 9722, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9728, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9734, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9740, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9746, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9752, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9758, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9764, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9770, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9776, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9782, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9788, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9794, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9800, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9806, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9812, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9818, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9824, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9830, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9836, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9842, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9848, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9860, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9866, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9878, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9890, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9896, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9902, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9908, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9914, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9920, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9926, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9932, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9938, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9944, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9950, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9956, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9962, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9968, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9974, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9980, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9986, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9992, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9998, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10004, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10010, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10016, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10022, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10028, stream: 1 }] }, report_compile_error: true })"),
    ("pipe_shader_state", 12, 9, "Some(ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [42026, 42027, 42028, 42029], output: [StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9266, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9272, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9278, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9284, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9290, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9296, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9302, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9308, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9314, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9320, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9326, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9332, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9338, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9344, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9350, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9356, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9362, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9368, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9374, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9380, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9386, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9392, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9398, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9404, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9410, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9416, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9422, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9428, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9434, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9440, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9446, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9452, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9458, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9464, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9470, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9476, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9482, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9488, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9494, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9500, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9506, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9512, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9518, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9524, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9530, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9536, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9542, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9548, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9554, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9560, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9566, stream: 0 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9572, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9578, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9584, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9590, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9596, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9602, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9608, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9614, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9620, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9626, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9632, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9638, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9644, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9650, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9656, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9662, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9668, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9674, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9680, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9686, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9692, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9698, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9704, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9710, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9716, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9722, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9728, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9734, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9740, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9746, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9752, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9758, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9764, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9770, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9776, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9782, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9788, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9794, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9800, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9806, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9812, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9818, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9824, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9830, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9836, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9842, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9848, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9854, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9860, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9866, stream: 1 }, StreamOutput { register_index: 1, start_component: 1, num_components: 1, output_buffer: 1, dst_offset: 9872, stream: 1 }, StreamOutput { register_index: 1, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9878, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9884, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9890, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9896, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9902, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9908, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9914, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9920, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9926, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9932, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9938, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9944, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9950, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9956, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9962, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9968, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9974, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9980, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9986, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9992, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 9998, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10004, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10010, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10016, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10022, stream: 0 }, StreamOutput { register_index: 0, start_component: 0, num_components: 0, output_buffer: 0, dst_offset: 10028, stream: 0 }] }, report_compile_error: false })"),
    ("pipe_stencil_ref", 13, 0, "StencilRef { ref_value: [2, 3] }"),
    ("pipe_stencil_ref", 13, 1, "StencilRef { ref_value: [1, 0] }"),
    ("pipe_stencil_ref", 13, 2, "StencilRef { ref_value: [0, 1] }"),
    ("pipe_stencil_ref", 13, 3, "StencilRef { ref_value: [0, 0] }"),
    ("pipe_stencil_ref", 13, 4, "StencilRef { ref_value: [0, 0] }"),
    ("pipe_stencil_ref", 13, 5, "StencilRef { ref_value: [0, 0] }"),
    ("pipe_stencil_ref", 13, 6, "StencilRef { ref_value: [0, 0] }"),
    ("pipe_stencil_ref", 13, 7, "StencilRef { ref_value: [0, 0] }"),
    ("pipe_stencil_ref", 13, 8, "StencilRef { ref_value: [0, 0] }"),
    ("pipe_stencil_ref", 13, 9, "StencilRef { ref_value: [0, 0] }"),
    ("pipe_vertex_element", 14, 0, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 113, dual_slot: true, src_format: 5, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 1, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 1, dual_slot: false, src_format: 1, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 2, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: true, src_format: 1, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 3, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 4, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 5, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 6, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 7, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 8, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_vertex_element", 14, 9, "Some(VertexElement { src_offset: 42025, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 2147558189, instance_divisor: 2147558190 })"),
    ("pipe_viewport_state", 15, 0, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(83), swizzle_y: ViewportSwizzle(84), swizzle_z: ViewportSwizzle(85), swizzle_w: ViewportSwizzle(86) })"),
    ("pipe_viewport_state", 15, 1, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(1), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(1), swizzle_w: ViewportSwizzle(0) })"),
    ("pipe_viewport_state", 15, 2, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(1), swizzle_z: ViewportSwizzle(1), swizzle_w: ViewportSwizzle(0) })"),
    ("pipe_viewport_state", 15, 3, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(0), swizzle_w: ViewportSwizzle(1) })"),
    ("pipe_viewport_state", 15, 4, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(0), swizzle_w: ViewportSwizzle(0) })"),
    ("pipe_viewport_state", 15, 5, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(0), swizzle_w: ViewportSwizzle(0) })"),
    ("pipe_viewport_state", 15, 6, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(0), swizzle_w: ViewportSwizzle(0) })"),
    ("pipe_viewport_state", 15, 7, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(0), swizzle_w: ViewportSwizzle(0) })"),
    ("pipe_viewport_state", 15, 8, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(0), swizzle_w: ViewportSwizzle(0) })"),
    ("pipe_viewport_state", 15, 9, "Some(ViewportState { scale: [10001.25, 10002.25, 10003.25], translate: [10004.25, 10005.25, 10006.25], swizzle_x: ViewportSwizzle(0), swizzle_y: ViewportSwizzle(0), swizzle_z: ViewportSwizzle(0), swizzle_w: ViewportSwizzle(0) })"),
];

/// The owned structure flat.rs makes of case `which`'s flat copy in `bytes`, as its Debug text; none for no case.
fn flat_filled_owned(which: u32, bytes: &[u8]) -> Option<String> {
    use wcontainers_gallium_direct::flat;
    let held = wcontainers_gallium_direct::held::Held::<Recording>::new();
    match which {
        0 => Some(format!("{:?}", read_flat::<flat::FlatBlendColor>(bytes).owned(&held))),
        1 => Some(format!("{:?}", read_flat::<flat::FlatBlendState>(bytes).owned(&held))),
        2 => Some(format!("{:?}", read_flat::<flat::FlatPipeBox>(bytes).owned(&held))),
        3 => Some(format!("{:?}", read_flat::<flat::FlatClipState>(bytes).owned(&held))),
        4 => Some(format!("{:?}", read_flat::<flat::FlatComputeState>(bytes).owned(&held))),
        5 => Some(format!("{:?}", read_flat::<flat::FlatDepthStencilAlphaState>(bytes).owned(&held))),
        6 => Some(format!("{:?}", read_flat::<flat::FlatDrawStartCountBias>(bytes).owned(&held))),
        7 => Some(format!("{:?}", read_flat::<flat::FlatPolyStipple>(bytes).owned(&held))),
        8 => Some(format!("{:?}", read_flat::<flat::FlatRasterizerState>(bytes).owned(&held))),
        9 => Some(format!("{:?}", read_flat::<flat::FlatResourceTemplate>(bytes).owned(&held))),
        10 => Some(format!("{:?}", read_flat::<flat::FlatSamplerState>(bytes).owned(&held))),
        11 => Some(format!("{:?}", read_flat::<flat::FlatScissorState>(bytes).owned(&held))),
        12 => Some(format!("{:?}", read_flat::<flat::FlatShaderState>(bytes).owned(&held))),
        13 => Some(format!("{:?}", read_flat::<flat::FlatStencilRef>(bytes).owned(&held))),
        14 => Some(format!("{:?}", read_flat::<flat::FlatVertexElement>(bytes).owned(&held))),
        15 => Some(format!("{:?}", read_flat::<flat::FlatViewportState>(bytes).owned(&held))),
        _ => None,
    }
}

/// The bytes the plain copies' test gives caller.c's `wc_caller_flat_filled` for one flat copy (past the largest).
const FLAT_ROOM: usize = 4096;

/// The flat copy flat.c wrote at the start of `bytes`, read whole.
///
/// `T` is one of flat.rs's mirrors, which hold numbers alone (each valid for any bits).
fn read_flat<T: Copy>(bytes: &[u8]) -> T {
    assert!(bytes.len() >= size_of::<T>(), "the bytes hold the flat copy");
    #[expect(unsafe_code, reason = "flat.c's copy in the test's bytes, read as its Rust mirror (flat.rs): numbers alone, of C's layout, which tests/layouts.rs holds equal")]
    // SAFETY: `bytes` holds at least size_of::<T>() bytes, checked above; read_unaligned needs no alignment; `T` is a
    // flat.rs mirror of C's layout whose every field is a number, valid for any bits.
    unsafe {
        core::ptr::read_unaligned(bytes.as_ptr().cast::<T>())
    }
}

/// Every plain structure Mesa passes (numbers and flags alone) reaches the trait with each field its own value: caller.c
/// fills it for each seed of the generator's `filled_seeded` (seed 0 every number a value of its own; each later seed
/// every flag and narrow number one bit of its own number, so that any two fields differ in some seed), flat.c copies it
/// and flat.rs makes its owned structure, which must be FLAT_FILLED's: a copy that takes one field from another shows.
#[test]
fn every_plain_copy_keeps_each_field_s_own_value() {
    // (In a process of its own: a crash in C fails this test by its name.)
    alone("every_plain_copy_keeps_each_field_s_own_value", || {
        let mut wrong = Vec::new();
        for (name, which, seed, expected) in FLAT_FILLED {
            let mut flat = vec![0_u8; FLAT_ROOM];
            #[expect(unsafe_code, reason = "caller.c: wc_caller_flat_filled writes at most `room` bytes to `flat`, ours and live for the call")]
            // SAFETY: `flat` holds FLAT_ROOM bytes, the room given.
            let status = unsafe { wc_caller_flat_filled(*which, *seed, flat.as_mut_ptr(), FLAT_ROOM) };
            let owned = flat_filled_owned(*which, &flat);
            if status != 0 || owned.as_deref() != Some(*expected) {
                wrong.push(format!("{name} seed {seed}: status {status}, owned {owned:?}, expected {expected}"));
            }
        }
        assert!(!FLAT_FILLED.is_empty(), "the generator wrote cases");
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    });
}
/// How every case makes its context: caller.c's private pointer (0x5a5a) and PIPE_CONTEXT_ROBUST_BUFFER_ACCESS (1 << 2).
const CONTEXT_CREATED: &str = "context_create priv_ 23130 flags 4";

/// The first case's whole log, as the implementation must receive it: each state as caller.c filled it (`FILLED`),
/// each object the recording made (numbered in the order made) bound, unbound and given back, the samplers bound at the
/// geometry stage (MESA_SHADER_GEOMETRY, 3) from slot 3, then each value set as caller.c filled it and each number as
/// it set it.
fn first_case() -> Vec<String> {
    let object = |kind: &str, number: u32| format!("Object {{ kind: {kind:?}, number: {number} }}");
    // The screen made: each stage's capabilities, then the screen's and the compute ones, each as Mesa's defaults (the
    // trait's Default; `caps_are_mesas_defaults` holds them to Mesa's own function).
    let mut log: Vec<String> = (0..8).map(|stage| format!("shader_caps stage {:?} caps {:?}", wcontainers_gallium::values::MesaShaderStage(stage), wcontainers_gallium::ShaderCaps::default())).collect();
    log.push(format!("caps caps {:?}", wcontainers_gallium::Caps::default()));
    log.push(format!("compute_caps caps {:?}", wcontainers_gallium::ComputeCaps::default()));
    log.extend(["get_name", "get_vendor", "get_device_vendor"].map(str::to_string));
    log.push(CONTEXT_CREATED.to_string());
    for (at, kind, call) in [(0, "Blend", "blend"), (1, "DepthStencilAlpha", "depth_stencil_alpha"), (2, "Rasterizer", "rasterizer")] {
        log.push(FILLED[at].to_string());
        log.push(format!("bind_{call}_state arg1 Some({})", object(kind, at.try_into().unwrap_or(0))));
        if at == 0 {
            log.push("bind_blend_state arg1 None".to_string());
        }
        log.push(format!("delete_{call}_state arg1 {}", object(kind, at.try_into().unwrap_or(0))));
    }
    log.push(FILLED[3].to_string());
    log.push(FILLED[4].to_string());
    log.push(format!("bind_sampler_states shader MesaShaderStage(3) start_slot 3 samplers [Some({}), None, Some({})]", object("Sampler", 3), object("Sampler", 4)));
    log.push(format!("delete_sampler_state arg1 {}", object("Sampler", 3)));
    log.push(format!("delete_sampler_state arg1 {}", object("Sampler", 4)));
    log.push(FILLED[5].to_string());
    log.push(format!("bind_vertex_elements_state arg1 Some({})", object("VertexElements", 5)));
    log.push(format!("delete_vertex_elements_state arg1 {}", object("VertexElements", 5)));
    log.extend(FILLED[6..].iter().map(|line| (*line).to_string()));
    // Each number as caller.c set it (0x5a5a1234, 7, on then off, 0x31, 0x47).
    log.extend(["set_sample_mask sample_mask 1515852340", "set_patch_vertices patch_vertices 7", "set_active_query_state enable true", "set_active_query_state enable false", "texture_barrier flags 49", "memory_barrier flags 71"].map(str::to_string));
    log.push("destroy".to_string());
    log.push("destroy".to_string());
    log
}

/// One case on a new screen of the recording implementation: the case's status and the log.
fn run(which: i32) -> (i32, Vec<String>) {
    let recording = Recording::new();
    let log = Arc::clone(&recording.log);
    let address = wcontainers_gallium_direct::serve::serve(recording).expect("the screen is served");
    #[expect(unsafe_code, reason = "caller.c: wc_caller_case takes the address serve returned (serve.c's live struct pipe_screen) and a case number, and calls only that screen's pointers")]
    // SAFETY: the address is the screen serve made just now, not yet destroyed; the case destroys it last.
    let status = unsafe { wc_caller_case(address, which) };
    (status, log.calls())
}

/// Checks one case: its status 0, the methods that reached the implementation exactly those expected, and the first
/// case's arguments.
fn holds(which: i32) -> Result<(), String> {
    let (status, calls) = run(which);
    let names: Vec<&str> = calls.iter().map(|call| call.split(' ').next().unwrap_or_default()).collect();
    let case = EXPECTED.get(usize::try_from(which).unwrap_or(usize::MAX)).ok_or("no such case")?;
    let expected: Vec<&str> = SCREEN_MADE.iter().chain(case.iter()).copied().collect();
    if status != 0 {
        return Err(format!("case {which}: C saw status {status}; calls {names:?}"));
    }
    if names != *expected {
        return Err(format!("case {which}: calls {names:?}, expected {expected:?}"));
    }
    if calls.get(SCREEN_MADE.len()).map(String::as_str) != Some(CONTEXT_CREATED) {
        return Err(format!("case {which}: the context made as {:?}, expected {CONTEXT_CREATED}", calls.get(SCREEN_MADE.len())));
    }
    if which == 0 {
        // The whole log, line by line: every argument of every call as caller.c made it.
        let expected = first_case();
        if calls != expected {
            return Err(format!("case 0: the log differs from what caller.c made:\nreceived:\n{}\nexpected:\n{}", calls.join("\n"), expected.join("\n")));
        }
    }
    Ok(())
}

/// How long one process of this test binary may run before it is ended and its test fails.
///
/// A hang, as a lock never let go of, is told by the test's name.
const PROCESS_LIMIT: Duration = Duration::from_secs(60);

/// How often a running process is looked at.
const PROCESS_POLL: Duration = Duration::from_millis(10);

/// Runs this test binary again with `arguments` and the variable `variable` set to `value`.
///
/// Whether it ended with success, and what it printed; a process still running at PROCESS_LIMIT is ended and told
/// as a hang.
fn again(arguments: &[&str], variable: &str, value: &str) -> Result<(bool, String), String> {
    again_within(arguments, variable, value, PROCESS_LIMIT)
}

/// As `again`, with a time limit of its own.
fn again_within(arguments: &[&str], variable: &str, value: &str, limit: Duration) -> Result<(bool, String), String> {
    let binary = std::env::current_exe().map_err(|error| error.to_string())?;
    let mut child = Command::new(&binary).args(arguments).env(variable, value).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|error| error.to_string())?;
    let drain = |pipe: Option<Box<dyn std::io::Read + Send>>| {
        std::thread::spawn(move || {
            let mut text = Vec::new();
            if let Some(mut pipe) = pipe {
                let _ = pipe.read_to_end(&mut text);
            }
            String::from_utf8_lossy(&text).to_string()
        })
    };
    let out = drain(child.stdout.take().map(|pipe| Box::new(pipe) as Box<dyn std::io::Read + Send>));
    let err = drain(child.stderr.take().map(|pipe| Box::new(pipe) as Box<dyn std::io::Read + Send>));
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait().map_err(|error| error.to_string())? {
            break Some(status);
        }
        if start.elapsed() > limit {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(PROCESS_POLL);
    };
    let text = out.join().unwrap_or_default() + &err.join().unwrap_or_default();
    match status {
        Some(status) => Ok((status.success(), format!("{status:?} {text}"))),
        None => Ok((false, format!("no end within {limit:?}, ended: {text}"))),
    }
}

/// The environment variable naming the test a child process runs alone (`alone`).
const ALONE_VARIABLE: &str = "WCONTAINERS_GALLIUM_ALONE";

/// Runs `body` as the test `name` in a process of its own, so that a crash in C fails the test by its own name.
///
/// This test binary is run again for that test alone, and in that process runs `body`.
fn alone(name: &str, body: impl FnOnce()) {
    alone_within(name, PROCESS_LIMIT, body);
}

/// As `alone`, with a time limit of its own.
fn alone_within(name: &str, limit: Duration, body: impl FnOnce()) {
    if std::env::var(ALONE_VARIABLE).as_deref() == Ok(name) {
        body();
        println!("ALONE {name} HELD");
        return;
    }
    let (ended_well, text) = again_within(&["--exact", name, "--nocapture", "--test-threads=1"], ALONE_VARIABLE, name, limit).expect("the test's process runs");
    assert!(ended_well && text.contains(&format!("ALONE {name} HELD")), "{name}, alone: {text}");
}

/// The capabilities serve.c writes into the screen are Mesa's own: a screen of the recording implementation (which
/// changes no capability) holds, byte for byte, the `caps` u_init_pipe_screen_caps writes for its stages'
/// capabilities.
#[test]
fn caps_are_mesas_defaults() {
    alone("caps_are_mesas_defaults", || {
        let address = wcontainers_gallium_direct::serve::serve(Recording::new()).expect("the screen is served");
        #[expect(unsafe_code, reason = "caller.c: wc_caller_caps takes the address serve returned (serve.c's live struct pipe_screen), reads its capabilities and destroys it")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        let status = unsafe { wc_caller_caps(address) };
        println!("CAPS status {status}");
        assert_eq!(status, 0, "the screen's caps differ from Mesa's u_init_pipe_screen_caps first at byte {}", status - 2);
    });
}

/// Where the implementation panics as it fills the caps, serve.c writes Mesa's defaults, with what the glue cannot serve
/// false all the same: the screen holds, byte for byte, the `caps` wc_caller_caps makes of Mesa's own function.
#[test]
fn caps_are_mesas_defaults_where_the_implementation_panics() {
    alone("caps_are_mesas_defaults_where_the_implementation_panics", || {
        // The caps are the screen's ninth call (SCREEN_MADE): the eight stages' first.
        let caps_call = SCREEN_MADE.iter().position(|name| *name == "caps").expect("the caps are asked");
        let recording = Recording::panicking(caps_call, caps_call + 1, Drops::Quiet);
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).expect("the screen is served");
        #[expect(unsafe_code, reason = "caller.c: wc_caller_caps takes the address serve returned (serve.c's live struct pipe_screen), reads its capabilities and destroys it")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        let status = unsafe { wc_caller_caps(address) };
        assert_eq!(log.panicked_calls(), 1, "the caps' call panicked, and only it");
        assert_eq!(status, 0, "the screen's caps differ from Mesa's defaults with the glue's turned off, first at byte {}", status - 2);
    });
}

/// What each check of caller.c's `wc_caller_caps_filled` holds, by its number less one.
const CAPS_CHECKS: &[&str] = &[
    "seed 0: screen->shader_caps[0].max_instructions = 2147549185u",
    "seed 0: screen->shader_caps[0].max_alu_instructions = 2147549186u",
    "seed 0: screen->shader_caps[0].max_tex_instructions = 2147549187u",
    "seed 0: screen->shader_caps[0].max_tex_indirections = 2147549188u",
    "seed 0: screen->shader_caps[0].max_control_flow_depth = 2147549189u",
    "seed 0: screen->shader_caps[0].max_inputs = 2147549190u",
    "seed 0: screen->shader_caps[0].max_outputs = 2147549191u",
    "seed 0: screen->shader_caps[0].max_const_buffer0_size = 2147549192u",
    "seed 0: screen->shader_caps[0].max_const_buffers = 2147549193u",
    "seed 0: screen->shader_caps[0].max_temps = 2147549194u",
    "seed 0: screen->shader_caps[0].max_texture_samplers = 2147549195u",
    "seed 0: screen->shader_caps[0].max_sampler_views = 2147549196u",
    "seed 0: screen->shader_caps[0].max_shader_buffers = 2147549197u",
    "seed 0: screen->shader_caps[0].max_shader_images = 2147549198u",
    "seed 0: screen->shader_caps[0].max_hw_atomic_counters = 2147549199u",
    "seed 0: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549200u",
    "seed 0: screen->shader_caps[0].supported_irs = 2147549201u",
    "seed 0: screen->shader_caps[0].cont_supported = 1",
    "seed 0: screen->shader_caps[0].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[0].subroutines = 0",
    "seed 0: screen->shader_caps[0].integers = 1",
    "seed 0: screen->shader_caps[0].int64_atomics = 1",
    "seed 0: screen->shader_caps[0].fp16 = 0",
    "seed 0: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[0].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[0].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[0].int16 = 0",
    "seed 0: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[0].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[0].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[0].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->shader_caps[1].max_instructions = 2147549217u",
    "seed 0: screen->shader_caps[1].max_alu_instructions = 2147549218u",
    "seed 0: screen->shader_caps[1].max_tex_instructions = 2147549219u",
    "seed 0: screen->shader_caps[1].max_tex_indirections = 2147549220u",
    "seed 0: screen->shader_caps[1].max_control_flow_depth = 2147549221u",
    "seed 0: screen->shader_caps[1].max_inputs = 2147549222u",
    "seed 0: screen->shader_caps[1].max_outputs = 2147549223u",
    "seed 0: screen->shader_caps[1].max_const_buffer0_size = 2147549224u",
    "seed 0: screen->shader_caps[1].max_const_buffers = 2147549225u",
    "seed 0: screen->shader_caps[1].max_temps = 2147549226u",
    "seed 0: screen->shader_caps[1].max_texture_samplers = 2147549227u",
    "seed 0: screen->shader_caps[1].max_sampler_views = 2147549228u",
    "seed 0: screen->shader_caps[1].max_shader_buffers = 2147549229u",
    "seed 0: screen->shader_caps[1].max_shader_images = 2147549230u",
    "seed 0: screen->shader_caps[1].max_hw_atomic_counters = 2147549231u",
    "seed 0: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549232u",
    "seed 0: screen->shader_caps[1].supported_irs = 2147549233u",
    "seed 0: screen->shader_caps[1].cont_supported = 1",
    "seed 0: screen->shader_caps[1].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[1].subroutines = 0",
    "seed 0: screen->shader_caps[1].integers = 1",
    "seed 0: screen->shader_caps[1].int64_atomics = 1",
    "seed 0: screen->shader_caps[1].fp16 = 0",
    "seed 0: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[1].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[1].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[1].int16 = 0",
    "seed 0: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[1].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[1].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[1].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->shader_caps[2].max_instructions = 2147549249u",
    "seed 0: screen->shader_caps[2].max_alu_instructions = 2147549250u",
    "seed 0: screen->shader_caps[2].max_tex_instructions = 2147549251u",
    "seed 0: screen->shader_caps[2].max_tex_indirections = 2147549252u",
    "seed 0: screen->shader_caps[2].max_control_flow_depth = 2147549253u",
    "seed 0: screen->shader_caps[2].max_inputs = 2147549254u",
    "seed 0: screen->shader_caps[2].max_outputs = 2147549255u",
    "seed 0: screen->shader_caps[2].max_const_buffer0_size = 2147549256u",
    "seed 0: screen->shader_caps[2].max_const_buffers = 2147549257u",
    "seed 0: screen->shader_caps[2].max_temps = 2147549258u",
    "seed 0: screen->shader_caps[2].max_texture_samplers = 2147549259u",
    "seed 0: screen->shader_caps[2].max_sampler_views = 2147549260u",
    "seed 0: screen->shader_caps[2].max_shader_buffers = 2147549261u",
    "seed 0: screen->shader_caps[2].max_shader_images = 2147549262u",
    "seed 0: screen->shader_caps[2].max_hw_atomic_counters = 2147549263u",
    "seed 0: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549264u",
    "seed 0: screen->shader_caps[2].supported_irs = 2147549265u",
    "seed 0: screen->shader_caps[2].cont_supported = 1",
    "seed 0: screen->shader_caps[2].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[2].subroutines = 0",
    "seed 0: screen->shader_caps[2].integers = 1",
    "seed 0: screen->shader_caps[2].int64_atomics = 1",
    "seed 0: screen->shader_caps[2].fp16 = 0",
    "seed 0: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[2].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[2].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[2].int16 = 0",
    "seed 0: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[2].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[2].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[2].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->shader_caps[3].max_instructions = 2147549281u",
    "seed 0: screen->shader_caps[3].max_alu_instructions = 2147549282u",
    "seed 0: screen->shader_caps[3].max_tex_instructions = 2147549283u",
    "seed 0: screen->shader_caps[3].max_tex_indirections = 2147549284u",
    "seed 0: screen->shader_caps[3].max_control_flow_depth = 2147549285u",
    "seed 0: screen->shader_caps[3].max_inputs = 2147549286u",
    "seed 0: screen->shader_caps[3].max_outputs = 2147549287u",
    "seed 0: screen->shader_caps[3].max_const_buffer0_size = 2147549288u",
    "seed 0: screen->shader_caps[3].max_const_buffers = 2147549289u",
    "seed 0: screen->shader_caps[3].max_temps = 2147549290u",
    "seed 0: screen->shader_caps[3].max_texture_samplers = 2147549291u",
    "seed 0: screen->shader_caps[3].max_sampler_views = 2147549292u",
    "seed 0: screen->shader_caps[3].max_shader_buffers = 2147549293u",
    "seed 0: screen->shader_caps[3].max_shader_images = 2147549294u",
    "seed 0: screen->shader_caps[3].max_hw_atomic_counters = 2147549295u",
    "seed 0: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549296u",
    "seed 0: screen->shader_caps[3].supported_irs = 2147549297u",
    "seed 0: screen->shader_caps[3].cont_supported = 1",
    "seed 0: screen->shader_caps[3].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[3].subroutines = 0",
    "seed 0: screen->shader_caps[3].integers = 1",
    "seed 0: screen->shader_caps[3].int64_atomics = 1",
    "seed 0: screen->shader_caps[3].fp16 = 0",
    "seed 0: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[3].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[3].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[3].int16 = 0",
    "seed 0: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[3].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[3].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[3].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->shader_caps[4].max_instructions = 2147549313u",
    "seed 0: screen->shader_caps[4].max_alu_instructions = 2147549314u",
    "seed 0: screen->shader_caps[4].max_tex_instructions = 2147549315u",
    "seed 0: screen->shader_caps[4].max_tex_indirections = 2147549316u",
    "seed 0: screen->shader_caps[4].max_control_flow_depth = 2147549317u",
    "seed 0: screen->shader_caps[4].max_inputs = 2147549318u",
    "seed 0: screen->shader_caps[4].max_outputs = 2147549319u",
    "seed 0: screen->shader_caps[4].max_const_buffer0_size = 2147549320u",
    "seed 0: screen->shader_caps[4].max_const_buffers = 2147549321u",
    "seed 0: screen->shader_caps[4].max_temps = 2147549322u",
    "seed 0: screen->shader_caps[4].max_texture_samplers = 2147549323u",
    "seed 0: screen->shader_caps[4].max_sampler_views = 2147549324u",
    "seed 0: screen->shader_caps[4].max_shader_buffers = 2147549325u",
    "seed 0: screen->shader_caps[4].max_shader_images = 2147549326u",
    "seed 0: screen->shader_caps[4].max_hw_atomic_counters = 2147549327u",
    "seed 0: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549328u",
    "seed 0: screen->shader_caps[4].supported_irs = 2147549329u",
    "seed 0: screen->shader_caps[4].cont_supported = 1",
    "seed 0: screen->shader_caps[4].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[4].subroutines = 0",
    "seed 0: screen->shader_caps[4].integers = 1",
    "seed 0: screen->shader_caps[4].int64_atomics = 1",
    "seed 0: screen->shader_caps[4].fp16 = 0",
    "seed 0: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[4].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[4].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[4].int16 = 0",
    "seed 0: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[4].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[4].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[4].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->shader_caps[5].max_instructions = 2147549345u",
    "seed 0: screen->shader_caps[5].max_alu_instructions = 2147549346u",
    "seed 0: screen->shader_caps[5].max_tex_instructions = 2147549347u",
    "seed 0: screen->shader_caps[5].max_tex_indirections = 2147549348u",
    "seed 0: screen->shader_caps[5].max_control_flow_depth = 2147549349u",
    "seed 0: screen->shader_caps[5].max_inputs = 2147549350u",
    "seed 0: screen->shader_caps[5].max_outputs = 2147549351u",
    "seed 0: screen->shader_caps[5].max_const_buffer0_size = 2147549352u",
    "seed 0: screen->shader_caps[5].max_const_buffers = 2147549353u",
    "seed 0: screen->shader_caps[5].max_temps = 2147549354u",
    "seed 0: screen->shader_caps[5].max_texture_samplers = 2147549355u",
    "seed 0: screen->shader_caps[5].max_sampler_views = 2147549356u",
    "seed 0: screen->shader_caps[5].max_shader_buffers = 2147549357u",
    "seed 0: screen->shader_caps[5].max_shader_images = 2147549358u",
    "seed 0: screen->shader_caps[5].max_hw_atomic_counters = 2147549359u",
    "seed 0: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549360u",
    "seed 0: screen->shader_caps[5].supported_irs = 2147549361u",
    "seed 0: screen->shader_caps[5].cont_supported = 1",
    "seed 0: screen->shader_caps[5].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[5].subroutines = 0",
    "seed 0: screen->shader_caps[5].integers = 1",
    "seed 0: screen->shader_caps[5].int64_atomics = 1",
    "seed 0: screen->shader_caps[5].fp16 = 0",
    "seed 0: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[5].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[5].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[5].int16 = 0",
    "seed 0: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[5].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[5].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[5].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->shader_caps[6].max_instructions = 2147549377u",
    "seed 0: screen->shader_caps[6].max_alu_instructions = 2147549378u",
    "seed 0: screen->shader_caps[6].max_tex_instructions = 2147549379u",
    "seed 0: screen->shader_caps[6].max_tex_indirections = 2147549380u",
    "seed 0: screen->shader_caps[6].max_control_flow_depth = 2147549381u",
    "seed 0: screen->shader_caps[6].max_inputs = 2147549382u",
    "seed 0: screen->shader_caps[6].max_outputs = 2147549383u",
    "seed 0: screen->shader_caps[6].max_const_buffer0_size = 2147549384u",
    "seed 0: screen->shader_caps[6].max_const_buffers = 2147549385u",
    "seed 0: screen->shader_caps[6].max_temps = 2147549386u",
    "seed 0: screen->shader_caps[6].max_texture_samplers = 2147549387u",
    "seed 0: screen->shader_caps[6].max_sampler_views = 2147549388u",
    "seed 0: screen->shader_caps[6].max_shader_buffers = 2147549389u",
    "seed 0: screen->shader_caps[6].max_shader_images = 2147549390u",
    "seed 0: screen->shader_caps[6].max_hw_atomic_counters = 2147549391u",
    "seed 0: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549392u",
    "seed 0: screen->shader_caps[6].supported_irs = 2147549393u",
    "seed 0: screen->shader_caps[6].cont_supported = 1",
    "seed 0: screen->shader_caps[6].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[6].subroutines = 0",
    "seed 0: screen->shader_caps[6].integers = 1",
    "seed 0: screen->shader_caps[6].int64_atomics = 1",
    "seed 0: screen->shader_caps[6].fp16 = 0",
    "seed 0: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[6].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[6].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[6].int16 = 0",
    "seed 0: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[6].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[6].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[6].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->shader_caps[7].max_instructions = 2147549409u",
    "seed 0: screen->shader_caps[7].max_alu_instructions = 2147549410u",
    "seed 0: screen->shader_caps[7].max_tex_instructions = 2147549411u",
    "seed 0: screen->shader_caps[7].max_tex_indirections = 2147549412u",
    "seed 0: screen->shader_caps[7].max_control_flow_depth = 2147549413u",
    "seed 0: screen->shader_caps[7].max_inputs = 2147549414u",
    "seed 0: screen->shader_caps[7].max_outputs = 2147549415u",
    "seed 0: screen->shader_caps[7].max_const_buffer0_size = 2147549416u",
    "seed 0: screen->shader_caps[7].max_const_buffers = 2147549417u",
    "seed 0: screen->shader_caps[7].max_temps = 2147549418u",
    "seed 0: screen->shader_caps[7].max_texture_samplers = 2147549419u",
    "seed 0: screen->shader_caps[7].max_sampler_views = 2147549420u",
    "seed 0: screen->shader_caps[7].max_shader_buffers = 2147549421u",
    "seed 0: screen->shader_caps[7].max_shader_images = 2147549422u",
    "seed 0: screen->shader_caps[7].max_hw_atomic_counters = 2147549423u",
    "seed 0: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549424u",
    "seed 0: screen->shader_caps[7].supported_irs = 2147549425u",
    "seed 0: screen->shader_caps[7].cont_supported = 1",
    "seed 0: screen->shader_caps[7].indirect_temp_addr = 1",
    "seed 0: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 0: screen->shader_caps[7].subroutines = 0",
    "seed 0: screen->shader_caps[7].integers = 1",
    "seed 0: screen->shader_caps[7].int64_atomics = 1",
    "seed 0: screen->shader_caps[7].fp16 = 0",
    "seed 0: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 0: screen->shader_caps[7].fp16_const_buffers = 1",
    "seed 0: screen->shader_caps[7].fp16_no_denorms = 1",
    "seed 0: screen->shader_caps[7].int16 = 0",
    "seed 0: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 0: screen->shader_caps[7].glsl_16bit_load_dst = 1",
    "seed 0: screen->shader_caps[7].tgsi_sqrt_supported = 1",
    "seed 0: screen->shader_caps[7].tgsi_any_inout_decl_range = 0",
    "seed 0: screen->caps.graphics = 0",
    "seed 0: screen->caps.npot_textures = 1",
    "seed 0: screen->caps.anisotropic_filter = 1",
    "seed 0: screen->caps.occlusion_query = 0",
    "seed 0: screen->caps.query_time_elapsed = 0",
    "seed 0: screen->caps.texture_shadow_map = 1",
    "seed 0: screen->caps.texture_swizzle = 1",
    "seed 0: screen->caps.texture_mirror_clamp = 0",
    "seed 0: screen->caps.blend_equation_separate = 0",
    "seed 0: screen->caps.primitive_restart = 1",
    "seed 0: screen->caps.primitive_restart_fixed_index = 1",
    "seed 0: screen->caps.indep_blend_enable = 0",
    "seed 0: screen->caps.indep_blend_func = 0",
    "seed 0: screen->caps.fs_coord_origin_upper_left = 1",
    "seed 0: screen->caps.fs_coord_origin_lower_left = 1",
    "seed 0: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 0: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 0: screen->caps.depth_clip_disable = 1",
    "seed 0: screen->caps.depth_clip_disable_separate = 1",
    "seed 0: screen->caps.depth_clamp_enable = 0",
    "seed 0: screen->caps.shader_stencil_export = 0",
    "seed 0: screen->caps.vs_instanceid = 1",
    "seed 0: screen->caps.vertex_element_instance_divisor = 1",
    "seed 0: screen->caps.fragment_color_clamped = 0",
    "seed 0: screen->caps.mixed_colorbuffer_formats = 0",
    "seed 0: screen->caps.seamless_cube_map = 1",
    "seed 0: screen->caps.seamless_cube_map_per_texture = 1",
    "seed 0: screen->caps.conditional_render = 0",
    "seed 0: screen->caps.texture_barrier = 0",
    "seed 0: screen->caps.stream_output_pause_resume = 1",
    "seed 0: screen->caps.tgsi_can_compact_constants = 1",
    "seed 0: screen->caps.vertex_color_unclamped = 0",
    "seed 0: screen->caps.vertex_color_clamped = 0",
    "seed 0: screen->caps.quads_follow_provoking_vertex_convention = 1",
    "seed 0: screen->caps.compute = 1",
    "seed 0: screen->caps.start_instance = 0",
    "seed 0: screen->caps.query_timestamp = 0",
    "seed 0: screen->caps.texture_multisample = 1",
    "seed 0: screen->caps.cube_map_array = 1",
    "seed 0: screen->caps.texture_buffer_objects = 0",
    "seed 0: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 0: screen->caps.tgsi_texcoord = 1",
    "seed 0: screen->caps.query_pipeline_statistics = 1",
    "seed 0: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 0: screen->caps.vs_layer_viewport = 0",
    "seed 0: screen->caps.texture_gather_sm5 = 1",
    "seed 0: screen->caps.fake_sw_msaa = 1",
    "seed 0: screen->caps.texture_query_lod = 0",
    "seed 0: screen->caps.sample_shading = 0",
    "seed 0: screen->caps.texture_gather_offsets = 1",
    "seed 0: screen->caps.vs_window_space_position = 1",
    "seed 0: screen->caps.draw_indirect = 0",
    "seed 0: screen->caps.fs_fine_derivative = 0",
    "seed 0: screen->caps.uma = 1",
    "seed 0: screen->caps.conditional_render_inverted = 1",
    "seed 0: screen->caps.sampler_view_target = 0",
    "seed 0: screen->caps.clip_halfz = 0",
    "seed 0: screen->caps.polygon_offset_clamp = 1",
    "seed 0: screen->caps.multisample_z_resolve = 1",
    "seed 0: screen->caps.resource_from_user_memory = 0",
    "seed 0: screen->caps.resource_from_user_memory_compute_only = 0",
    "seed 0: screen->caps.device_reset_status_query = 1",
    "seed 0: screen->caps.texture_float_linear = 1",
    "seed 0: screen->caps.texture_half_float_linear = 0",
    "seed 0: screen->caps.depth_bounds_test = 0",
    "seed 0: screen->caps.native_fp32_depth = 1",
    "seed 0: screen->caps.texture_query_samples = 1",
    "seed 0: screen->caps.force_persample_interp = 0",
    "seed 0: screen->caps.shareable_shaders = 0",
    "seed 0: screen->caps.copy_between_compressed_and_plain_formats = 1",
    "seed 0: screen->caps.clear_scissored = 1",
    "seed 0: screen->caps.clear_masked = 0",
    "seed 0: screen->caps.draw_parameters = 0",
    "seed 0: screen->caps.shader_pack_half_float = 1",
    "seed 0: screen->caps.multi_draw_indirect = 1",
    "seed 0: screen->caps.multi_draw_indirect_params = 0",
    "seed 0: screen->caps.multi_draw_indirect_partial_stride = 0",
    "seed 0: screen->caps.fs_position_is_sysval = 1",
    "seed 0: screen->caps.fs_point_is_sysval = 1",
    "seed 0: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 0: screen->caps.invalidate_buffer = 0",
    "seed 0: screen->caps.generate_mipmap = 1",
    "seed 0: screen->caps.string_marker = 1",
    "seed 0: screen->caps.surface_no_compress = 0",
    "seed 0: screen->caps.surface_reinterpret_blocks = 0",
    "seed 0: screen->caps.compressed_surface_reinterpret_blocks_layered = 1",
    "seed 0: screen->caps.query_buffer_object = 1",
    "seed 0: screen->caps.query_memory_info = 0",
    "seed 0: screen->caps.framebuffer_no_attachment = 0",
    "seed 0: screen->caps.robust_buffer_access_behavior = 1",
    "seed 0: screen->caps.cull_distance = 1",
    "seed 0: screen->caps.shader_group_vote = 0",
    "seed 0: screen->caps.shader_array_components = 0",
    "seed 0: screen->caps.stream_output_interleave_buffers = 1",
    "seed 0: screen->caps.native_fence_fd = 1",
    "seed 0: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 0: screen->caps.legacy_math_rules = 0",
    "seed 0: screen->caps.fp16 = 1",
    "seed 0: screen->caps.doubles = 1",
    "seed 0: screen->caps.int64 = 0",
    "seed 0: screen->caps.shader_clock = 0",
    "seed 0: screen->caps.shader_realtime_clock = 1",
    "seed 0: screen->caps.polygon_mode_fill_rectangle = 1",
    "seed 0: screen->caps.shader_ballot = 0",
    "seed 0: screen->caps.tes_layer_viewport = 0",
    "seed 0: screen->caps.can_bind_const_buffer_as_vertex = 1",
    "seed 0: screen->caps.allow_mapped_buffers_during_execution = 1",
    "seed 0: screen->caps.post_depth_coverage = 0",
    "seed 0: screen->caps.bindless_texture = 0",
    "seed 0: screen->caps.nir_samplers_as_deref = 1",
    "seed 0: screen->caps.query_so_overflow = 1",
    "seed 0: screen->caps.memobj = 0",
    "seed 0: screen->caps.load_constbuf = 0",
    "seed 0: screen->caps.tile_raster_order = 1",
    "seed 0: screen->caps.signed_vertex_buffer_offset = 1",
    "seed 0: screen->caps.fence_signal = 0",
    "seed 0: screen->caps.packed_uniforms = 0",
    "seed 0: screen->caps.conservative_raster_post_snap_triangles = 1",
    "seed 0: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 0: screen->caps.conservative_raster_pre_snap_triangles = 0",
    "seed 0: screen->caps.conservative_raster_pre_snap_points_lines = 0",
    "seed 0: screen->caps.conservative_raster_post_depth_coverage = 1",
    "seed 0: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 0: screen->caps.programmable_sample_locations = 0",
    "seed 0: screen->caps.texture_mirror_clamp_to_edge = 0",
    "seed 0: screen->caps.surface_sample_count = 1",
    "seed 0: screen->caps.image_atomic_float_add = 1",
    "seed 0: screen->caps.query_pipeline_statistics_single = 0",
    "seed 0: screen->caps.dest_surface_srgb_control = 0",
    "seed 0: screen->caps.compute_grid_info_last_block = 1",
    "seed 0: screen->caps.compute_shader_derivatives = 1",
    "seed 0: screen->caps.image_load_formatted = 0",
    "seed 0: screen->caps.image_store_formatted = 0",
    "seed 0: screen->caps.throttle = 1",
    "seed 0: screen->caps.cl_gl_sharing = 1",
    "seed 0: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 0: screen->caps.fragment_shader_interlock = 0",
    "seed 0: screen->caps.fbfetch_coherent = 1",
    "seed 0: screen->caps.atomic_float_minmax = 1",
    "seed 0: screen->caps.fragment_shader_texture_lod = 0",
    "seed 0: screen->caps.fragment_shader_derivatives = 0",
    "seed 0: screen->caps.fragment_shader_depth = 1",
    "seed 0: screen->caps.texture_shadow_lod = 1",
    "seed 0: screen->caps.shader_samples_identical = 0",
    "seed 0: screen->caps.image_atomic_inc_wrap = 0",
    "seed 0: screen->caps.prefer_imm_arrays_as_constbuf = 1",
    "seed 0: screen->caps.gl_spirv = 1",
    "seed 0: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 0: screen->caps.demote_to_helper_invocation = 0",
    "seed 0: screen->caps.tgsi_tg4_component_in_swizzle = 1",
    "seed 0: screen->caps.flatshade = 1",
    "seed 0: screen->caps.alpha_test = 0",
    "seed 0: screen->caps.two_sided_color = 0",
    "seed 0: screen->caps.opencl_integer_functions = 1",
    "seed 0: screen->caps.integer_multiply_32x16 = 1",
    "seed 0: screen->caps.frontend_noop = 0",
    "seed 0: screen->caps.nir_images_as_deref = 0",
    "seed 0: screen->caps.packed_stream_output = 1",
    "seed 0: screen->caps.viewport_transform_lowered = 1",
    "seed 0: screen->caps.psiz_clamped = 0",
    "seed 0: screen->caps.viewport_swizzle = 0",
    "seed 0: screen->caps.system_svm = 1",
    "seed 0: screen->caps.viewport_mask = 1",
    "seed 0: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 0: screen->caps.map_unsynchronized_thread_safe = 0",
    "seed 0: screen->caps.nir_atomics_as_deref = 1",
    "seed 0: screen->caps.no_clip_on_copy_tex = 1",
    "seed 0: screen->caps.shader_atomic_int64 = 0",
    "seed 0: screen->caps.device_protected_surface = 0",
    "seed 0: screen->caps.prefer_real_buffer_in_constbuf0 = 1",
    "seed 0: screen->caps.gl_clamp = 1",
    "seed 0: screen->caps.texrect = 0",
    "seed 0: screen->caps.sampler_reduction_minmax = 0",
    "seed 0: screen->caps.sampler_reduction_minmax_arb = 1",
    "seed 0: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 0: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 0: screen->caps.prefer_back_buffer_reuse = 0",
    "seed 0: screen->caps.draw_vertex_state = 1",
    "seed 0: screen->caps.prefer_pot_aligned_varyings = 1",
    "seed 0: screen->caps.sparse_texture_full_array_cube_mipmaps = 0",
    "seed 0: screen->caps.query_sparse_texture_residency = 0",
    "seed 0: screen->caps.clamp_sparse_texture_lod = 1",
    "seed 0: screen->caps.allow_draw_out_of_order = 1",
    "seed 0: screen->caps.hardware_gl_select = 0",
    "seed 0: screen->caps.dithering = 0",
    "seed 0: screen->caps.fbfetch_zs = 1",
    "seed 0: screen->caps.timeline_semaphore_import = 1",
    "seed 0: screen->caps.device_protected_context = 0",
    "seed 0: screen->caps.allow_glthread_buffer_subdata_opt = 0",
    "seed 0: screen->caps.null_textures = 1",
    "seed 0: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 0: screen->caps.validate_all_dirty_states = 0",
    "seed 0: screen->caps.has_const_bw = 0",
    "seed 0: screen->caps.performance_monitor = 1",
    "seed 0: screen->caps.texture_sampler_independent = 1",
    "seed 0: screen->caps.astc_decode_mode = 0",
    "seed 0: screen->caps.shader_subgroup_quad_all_stages = 0",
    "seed 0: screen->caps.call_finalize_nir_in_linker = 1",
    "seed 0: screen->caps.mesh_shader = 1",
    "seed 0: screen->caps.representative_fragment_test = 0",
    "seed 0: screen->caps.prefer_persp = 0",
    "seed 0: screen->caps.blit_3d = 1",
    "seed 0: screen->caps.glsl_bindless_handles_are_32bit = 1",
    "seed 0: screen->caps.polygon_stipple = 0",
    "seed 0: screen->caps.disable_custom_border_color_caching = 0",
    "seed 0: screen->caps.needs_split_planar_samplers = 1",
    "seed 0: screen->caps.accelerated = -65999",
    "seed 0: screen->caps.min_texel_offset = -66000",
    "seed 0: screen->caps.max_texel_offset = -66001",
    "seed 0: screen->caps.min_texture_gather_offset = -66002",
    "seed 0: screen->caps.max_texture_gather_offset = -66003",
    "seed 0: screen->caps.max_dual_source_render_targets = 2147549652u",
    "seed 0: screen->caps.max_render_targets = 2147549653u",
    "seed 0: screen->caps.max_texture_2d_size = 2147549654u",
    "seed 0: screen->caps.max_texture_3d_levels = 2147549655u",
    "seed 0: screen->caps.max_texture_cube_levels = 2147549656u",
    "seed 0: screen->caps.max_stream_output_buffers = 2147549657u",
    "seed 0: screen->caps.max_texture_array_layers = 2147549658u",
    "seed 0: screen->caps.max_stream_output_separate_components = 2147549659u",
    "seed 0: screen->caps.max_stream_output_interleaved_components = 2147549660u",
    "seed 0: screen->caps.glsl_feature_level = 2147549661u",
    "seed 0: screen->caps.glsl_feature_level_compatibility = 2147549662u",
    "seed 0: screen->caps.essl_feature_level = 2147549663u",
    "seed 0: screen->caps.constant_buffer_offset_alignment = 2147549664u",
    "seed 0: screen->caps.timer_resolution = 2147549665u",
    "seed 0: screen->caps.min_map_buffer_alignment = 2147549666u",
    "seed 0: screen->caps.texture_buffer_offset_alignment = 2147549667u",
    "seed 0: screen->caps.linear_image_pitch_alignment = 2147549668u",
    "seed 0: screen->caps.linear_image_base_address_alignment = 2147549669u",
    "seed 0: screen->caps.texture_transfer_modes = 2147549670u",
    "seed 0: screen->caps.texture_border_color_quirk = 2147549671u",
    "seed 0: screen->caps.max_texel_buffer_elements = 2147549672u",
    "seed 0: screen->caps.max_viewports = 2147549673u",
    "seed 0: screen->caps.max_geometry_output_vertices = 2147549674u",
    "seed 0: screen->caps.max_geometry_total_output_components = 2147549675u",
    "seed 0: screen->caps.max_texture_gather_components = 2147549676u",
    "seed 0: screen->caps.max_vertex_streams = 2147549677u",
    "seed 0: screen->caps.vendor_id = 2147549678u",
    "seed 0: screen->caps.device_id = 2147549679u",
    "seed 0: screen->caps.video_memory = 2147549680u",
    "seed 0: screen->caps.max_vertex_attrib_stride = 2147549681u",
    "seed 0: screen->caps.max_shader_patch_varyings = 2147549682u",
    "seed 0: screen->caps.shader_buffer_offset_alignment = 2147549683u",
    "seed 0: screen->caps.pci_group = 2147549684u",
    "seed 0: screen->caps.pci_bus = 2147549685u",
    "seed 0: screen->caps.pci_device = 2147549686u",
    "seed 0: screen->caps.pci_function = 2147549687u",
    "seed 0: screen->caps.max_window_rectangles = 2147549688u",
    "seed 0: screen->caps.viewport_subpixel_bits = 2147549689u",
    "seed 0: screen->caps.rasterizer_subpixel_bits = 2147549690u",
    "seed 0: screen->caps.mixed_color_depth_bits = 2147549691u",
    "seed 0: screen->caps.fbfetch = 2147549692u",
    "seed 0: screen->caps.blend_equation_advanced = 2147549693u",
    "seed 0: screen->caps.sparse_buffer_page_size = 2147549694u",
    "seed 0: screen->caps.max_combined_shader_output_resources = 2147549695u",
    "seed 0: screen->caps.framebuffer_msaa_constraints = 2147549696u",
    "seed 0: screen->caps.context_priority_mask = 2147549697u",
    "seed 0: screen->caps.constbuf0_flags = 2147549698u",
    "seed 0: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549699u",
    "seed 0: screen->caps.max_gs_invocations = 2147549700u",
    "seed 0: screen->caps.max_shader_buffer_size = 2147549701u",
    "seed 0: screen->caps.max_combined_shader_buffers = 2147549702u",
    "seed 0: screen->caps.max_combined_image_uniforms = 2147549703u",
    "seed 0: screen->caps.max_combined_hw_atomic_counters = 2147549704u",
    "seed 0: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549705u",
    "seed 0: screen->caps.max_texture_upload_memory_budget = 2147549706u",
    "seed 0: screen->caps.max_vertex_element_src_offset = 2147549707u",
    "seed 0: screen->caps.max_varyings = 2147549708u",
    "seed 0: screen->caps.ignored_output_varyings[0] = 9223372041149743629ull",
    "seed 0: screen->caps.ignored_output_varyings[1] = 9223372041149743630ull",
    "seed 0: screen->caps.ignored_output_varyings[2] = 9223372041149743631ull",
    "seed 0: screen->caps.ignored_output_varyings[3] = 9223372041149743632ull",
    "seed 0: screen->caps.ignored_output_varyings[4] = 9223372041149743633ull",
    "seed 0: screen->caps.ignored_output_varyings[5] = 9223372041149743634ull",
    "seed 0: screen->caps.ignored_output_varyings[6] = 9223372041149743635ull",
    "seed 0: screen->caps.ignored_output_varyings[7] = 9223372041149743636ull",
    "seed 0: screen->caps.dmabuf = 2147549717u",
    "seed 0: screen->caps.clip_planes = 2147549718u",
    "seed 0: screen->caps.max_vertex_buffers = 2147549719u",
    "seed 0: screen->caps.gl_begin_end_buffer_size = 2147549720u",
    "seed 0: screen->caps.glsl_zero_init = 2147549721u",
    "seed 0: screen->caps.max_texture_mb = 2147549722u",
    "seed 0: screen->caps.supported_prim_modes = 2147549723u",
    "seed 0: screen->caps.supported_prim_modes_with_restart = 2147549724u",
    "seed 0: screen->caps.max_sparse_texture_size = 2147549725u",
    "seed 0: screen->caps.max_sparse_3d_texture_size = 2147549726u",
    "seed 0: screen->caps.max_sparse_array_texture_layers = 2147549727u",
    "seed 0: screen->caps.max_constant_buffer_size = 2147549728u",
    "seed 0: screen->caps.query_timestamp_bits = 2147549729u",
    "seed 0: screen->caps.shader_subgroup_size = 2147549730u",
    "seed 0: screen->caps.shader_subgroup_supported_stages = 2147549731u",
    "seed 0: screen->caps.shader_subgroup_supported_features = 2147549732u",
    "seed 0: screen->caps.shader_pixel_local_storage_size = 2147549733u",
    "seed 0: screen->caps.shader_pixel_local_storage_fast_size = 2147549734u",
    "seed 0: screen->caps.multiview = 2147549735u",
    "seed 0: screen->caps.max_label_length = 2147549736u",
    "seed 0: screen->caps.max_timeline_semaphore_difference = 9223372041149743657ull",
    "seed 0: screen->caps.map_client_pointer = 2147549738u",
    "seed 0: screen->caps.min_vma = 9223372041149743659ull",
    "seed 0: screen->caps.max_vma = 9223372041149743660ull",
    "seed 0: screen->caps.hw_clear_buffer_sizes = 33581u",
    "seed 0: screen->caps.device_type = 2147549742u",
    "seed 0: screen->caps.vertex_input_alignment = 2147549743u",
    "seed 0: screen->caps.endianness = 2147549744u",
    "seed 0: screen->caps.point_size_fixed = 2147549745u",
    "seed 0: screen->caps.min_line_width = 1562.25f",
    "seed 0: screen->caps.min_line_width_aa = 1563.25f",
    "seed 0: screen->caps.max_line_width = 1564.25f",
    "seed 0: screen->caps.max_line_width_aa = 1565.25f",
    "seed 0: screen->caps.line_width_granularity = 1566.25f",
    "seed 0: screen->caps.min_point_size = 1567.25f",
    "seed 0: screen->caps.min_point_size_aa = 1568.25f",
    "seed 0: screen->caps.max_point_size = 1569.25f",
    "seed 0: screen->caps.max_point_size_aa = 1570.25f",
    "seed 0: screen->caps.point_size_granularity = 1571.25f",
    "seed 0: screen->caps.max_texture_anisotropy = 1572.25f",
    "seed 0: screen->caps.max_texture_lod_bias = 1573.25f",
    "seed 0: screen->caps.min_conservative_raster_dilate = 1574.25f",
    "seed 0: screen->caps.max_conservative_raster_dilate = 1575.25f",
    "seed 0: screen->caps.conservative_raster_dilate_granularity = 1576.25f",
    "seed 0: screen->caps.mesh.max_task_work_group_total_count = 2147549761u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_total_count = 2147549762u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_invocations = 2147549763u",
    "seed 0: screen->caps.mesh.max_task_work_group_invocations = 2147549764u",
    "seed 0: screen->caps.mesh.max_task_payload_size = 2147549765u",
    "seed 0: screen->caps.mesh.max_task_shared_memory_size = 2147549766u",
    "seed 0: screen->caps.mesh.max_mesh_shared_memory_size = 2147549767u",
    "seed 0: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549768u",
    "seed 0: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549769u",
    "seed 0: screen->caps.mesh.max_mesh_output_memory_size = 2147549770u",
    "seed 0: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549771u",
    "seed 0: screen->caps.mesh.max_mesh_output_vertices = 2147549772u",
    "seed 0: screen->caps.mesh.max_mesh_output_primitives = 2147549773u",
    "seed 0: screen->caps.mesh.max_mesh_output_components = 2147549774u",
    "seed 0: screen->caps.mesh.max_mesh_output_layers = 2147549775u",
    "seed 0: screen->caps.mesh.max_mesh_multiview_view_count = 2147549776u",
    "seed 0: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549777u",
    "seed 0: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549778u",
    "seed 0: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549779u",
    "seed 0: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549780u",
    "seed 0: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 0",
    "seed 0: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 1",
    "seed 0: screen->caps.mesh.mesh_prefers_compact_vertex_output = 1",
    "seed 0: screen->caps.mesh.mesh_prefers_compact_primitive_output = 0",
    "seed 0: screen->caps.mesh.max_task_work_group_count[0] = 2147549785u",
    "seed 0: screen->caps.mesh.max_task_work_group_count[1] = 2147549786u",
    "seed 0: screen->caps.mesh.max_task_work_group_count[2] = 2147549787u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549788u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549789u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549790u",
    "seed 0: screen->caps.mesh.max_task_work_group_size[0] = 2147549791u",
    "seed 0: screen->caps.mesh.max_task_work_group_size[1] = 2147549792u",
    "seed 0: screen->caps.mesh.max_task_work_group_size[2] = 2147549793u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549794u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549795u",
    "seed 0: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549796u",
    "seed 0: screen->caps.mesh.pipeline_statistic_queries = 0",
    "seed 0: screen->compute_caps.address_bits = 2147549798u",
    "seed 0: screen->compute_caps.grid_dimension = 2147549799u",
    "seed 0: screen->compute_caps.max_grid_size[0] = 2147549800u",
    "seed 0: screen->compute_caps.max_grid_size[1] = 2147549801u",
    "seed 0: screen->compute_caps.max_grid_size[2] = 2147549802u",
    "seed 0: screen->compute_caps.max_block_size[0] = 2147549803u",
    "seed 0: screen->compute_caps.max_block_size[1] = 2147549804u",
    "seed 0: screen->compute_caps.max_block_size[2] = 2147549805u",
    "seed 0: screen->compute_caps.max_threads_per_block = 2147549806u",
    "seed 0: screen->compute_caps.max_local_size = 2147549807u",
    "seed 0: screen->compute_caps.max_clock_frequency = 2147549808u",
    "seed 0: screen->compute_caps.max_compute_units = 2147549809u",
    "seed 0: screen->compute_caps.max_subgroups = 2147549810u",
    "seed 0: screen->compute_caps.subgroup_sizes = 2147549811u",
    "seed 0: screen->compute_caps.max_variable_threads_per_block = 2147549812u",
    "seed 0: screen->compute_caps.max_mem_alloc_size = 9223372041149743733ull",
    "seed 0: screen->compute_caps.max_global_size = 9223372041149743734ull",
    "seed 1: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 1: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 1: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 1: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 1: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 1: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 1: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 1: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 1: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 1: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 1: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 1: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 1: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 1: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 1: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 1: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 1: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 1: screen->shader_caps[0].cont_supported = 0",
    "seed 1: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[0].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[0].subroutines = 1",
    "seed 1: screen->shader_caps[0].integers = 0",
    "seed 1: screen->shader_caps[0].int64_atomics = 0",
    "seed 1: screen->shader_caps[0].fp16 = 1",
    "seed 1: screen->shader_caps[0].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[0].int16 = 1",
    "seed 1: screen->shader_caps[0].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[0].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[0].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[0].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 1: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 1: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 1: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 1: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 1: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 1: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 1: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 1: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 1: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 1: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 1: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 1: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 1: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 1: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 1: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 1: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 1: screen->shader_caps[1].cont_supported = 0",
    "seed 1: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[1].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[1].subroutines = 1",
    "seed 1: screen->shader_caps[1].integers = 0",
    "seed 1: screen->shader_caps[1].int64_atomics = 0",
    "seed 1: screen->shader_caps[1].fp16 = 1",
    "seed 1: screen->shader_caps[1].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[1].int16 = 1",
    "seed 1: screen->shader_caps[1].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[1].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[1].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[1].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 1: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 1: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 1: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 1: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 1: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 1: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 1: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 1: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 1: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 1: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 1: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 1: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 1: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 1: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 1: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 1: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 1: screen->shader_caps[2].cont_supported = 0",
    "seed 1: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[2].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[2].subroutines = 1",
    "seed 1: screen->shader_caps[2].integers = 0",
    "seed 1: screen->shader_caps[2].int64_atomics = 0",
    "seed 1: screen->shader_caps[2].fp16 = 1",
    "seed 1: screen->shader_caps[2].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[2].int16 = 1",
    "seed 1: screen->shader_caps[2].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[2].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[2].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[2].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 1: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 1: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 1: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 1: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 1: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 1: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 1: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 1: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 1: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 1: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 1: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 1: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 1: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 1: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 1: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 1: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 1: screen->shader_caps[3].cont_supported = 0",
    "seed 1: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[3].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[3].subroutines = 1",
    "seed 1: screen->shader_caps[3].integers = 0",
    "seed 1: screen->shader_caps[3].int64_atomics = 0",
    "seed 1: screen->shader_caps[3].fp16 = 1",
    "seed 1: screen->shader_caps[3].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[3].int16 = 1",
    "seed 1: screen->shader_caps[3].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[3].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[3].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[3].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 1: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 1: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 1: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 1: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 1: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 1: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 1: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 1: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 1: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 1: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 1: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 1: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 1: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 1: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 1: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 1: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 1: screen->shader_caps[4].cont_supported = 0",
    "seed 1: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[4].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[4].subroutines = 1",
    "seed 1: screen->shader_caps[4].integers = 0",
    "seed 1: screen->shader_caps[4].int64_atomics = 0",
    "seed 1: screen->shader_caps[4].fp16 = 1",
    "seed 1: screen->shader_caps[4].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[4].int16 = 1",
    "seed 1: screen->shader_caps[4].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[4].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[4].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[4].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 1: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 1: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 1: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 1: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 1: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 1: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 1: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 1: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 1: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 1: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 1: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 1: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 1: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 1: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 1: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 1: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 1: screen->shader_caps[5].cont_supported = 0",
    "seed 1: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[5].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[5].subroutines = 1",
    "seed 1: screen->shader_caps[5].integers = 0",
    "seed 1: screen->shader_caps[5].int64_atomics = 0",
    "seed 1: screen->shader_caps[5].fp16 = 1",
    "seed 1: screen->shader_caps[5].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[5].int16 = 1",
    "seed 1: screen->shader_caps[5].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[5].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[5].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[5].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 1: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 1: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 1: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 1: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 1: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 1: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 1: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 1: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 1: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 1: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 1: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 1: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 1: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 1: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 1: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 1: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 1: screen->shader_caps[6].cont_supported = 0",
    "seed 1: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[6].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[6].subroutines = 1",
    "seed 1: screen->shader_caps[6].integers = 0",
    "seed 1: screen->shader_caps[6].int64_atomics = 0",
    "seed 1: screen->shader_caps[6].fp16 = 1",
    "seed 1: screen->shader_caps[6].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[6].int16 = 1",
    "seed 1: screen->shader_caps[6].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[6].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[6].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[6].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 1: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 1: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 1: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 1: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 1: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 1: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 1: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 1: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 1: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 1: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 1: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 1: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 1: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 1: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 1: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 1: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 1: screen->shader_caps[7].cont_supported = 0",
    "seed 1: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 1: screen->shader_caps[7].indirect_const_addr = 1",
    "seed 1: screen->shader_caps[7].subroutines = 1",
    "seed 1: screen->shader_caps[7].integers = 0",
    "seed 1: screen->shader_caps[7].int64_atomics = 0",
    "seed 1: screen->shader_caps[7].fp16 = 1",
    "seed 1: screen->shader_caps[7].fp16_derivatives = 1",
    "seed 1: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 1: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 1: screen->shader_caps[7].int16 = 1",
    "seed 1: screen->shader_caps[7].glsl_16bit_consts = 1",
    "seed 1: screen->shader_caps[7].glsl_16bit_load_dst = 0",
    "seed 1: screen->shader_caps[7].tgsi_sqrt_supported = 0",
    "seed 1: screen->shader_caps[7].tgsi_any_inout_decl_range = 1",
    "seed 1: screen->caps.graphics = 1",
    "seed 1: screen->caps.npot_textures = 0",
    "seed 1: screen->caps.anisotropic_filter = 0",
    "seed 1: screen->caps.occlusion_query = 1",
    "seed 1: screen->caps.query_time_elapsed = 1",
    "seed 1: screen->caps.texture_shadow_map = 0",
    "seed 1: screen->caps.texture_swizzle = 0",
    "seed 1: screen->caps.texture_mirror_clamp = 1",
    "seed 1: screen->caps.blend_equation_separate = 1",
    "seed 1: screen->caps.primitive_restart = 0",
    "seed 1: screen->caps.primitive_restart_fixed_index = 0",
    "seed 1: screen->caps.indep_blend_enable = 1",
    "seed 1: screen->caps.indep_blend_func = 1",
    "seed 1: screen->caps.fs_coord_origin_upper_left = 0",
    "seed 1: screen->caps.fs_coord_origin_lower_left = 0",
    "seed 1: screen->caps.fs_coord_pixel_center_half_integer = 1",
    "seed 1: screen->caps.fs_coord_pixel_center_integer = 1",
    "seed 1: screen->caps.depth_clip_disable = 0",
    "seed 1: screen->caps.depth_clip_disable_separate = 0",
    "seed 1: screen->caps.depth_clamp_enable = 1",
    "seed 1: screen->caps.shader_stencil_export = 1",
    "seed 1: screen->caps.vs_instanceid = 0",
    "seed 1: screen->caps.vertex_element_instance_divisor = 0",
    "seed 1: screen->caps.fragment_color_clamped = 1",
    "seed 1: screen->caps.mixed_colorbuffer_formats = 1",
    "seed 1: screen->caps.seamless_cube_map = 0",
    "seed 1: screen->caps.seamless_cube_map_per_texture = 0",
    "seed 1: screen->caps.conditional_render = 1",
    "seed 1: screen->caps.texture_barrier = 1",
    "seed 1: screen->caps.stream_output_pause_resume = 0",
    "seed 1: screen->caps.tgsi_can_compact_constants = 0",
    "seed 1: screen->caps.vertex_color_unclamped = 1",
    "seed 1: screen->caps.vertex_color_clamped = 1",
    "seed 1: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 1: screen->caps.compute = 0",
    "seed 1: screen->caps.start_instance = 1",
    "seed 1: screen->caps.query_timestamp = 1",
    "seed 1: screen->caps.texture_multisample = 0",
    "seed 1: screen->caps.cube_map_array = 0",
    "seed 1: screen->caps.texture_buffer_objects = 1",
    "seed 1: screen->caps.buffer_sampler_view_rgba_only = 1",
    "seed 1: screen->caps.tgsi_texcoord = 0",
    "seed 1: screen->caps.query_pipeline_statistics = 0",
    "seed 1: screen->caps.mixed_framebuffer_sizes = 1",
    "seed 1: screen->caps.vs_layer_viewport = 1",
    "seed 1: screen->caps.texture_gather_sm5 = 0",
    "seed 1: screen->caps.fake_sw_msaa = 0",
    "seed 1: screen->caps.texture_query_lod = 1",
    "seed 1: screen->caps.sample_shading = 1",
    "seed 1: screen->caps.texture_gather_offsets = 0",
    "seed 1: screen->caps.vs_window_space_position = 0",
    "seed 1: screen->caps.draw_indirect = 1",
    "seed 1: screen->caps.fs_fine_derivative = 1",
    "seed 1: screen->caps.uma = 0",
    "seed 1: screen->caps.conditional_render_inverted = 0",
    "seed 1: screen->caps.sampler_view_target = 1",
    "seed 1: screen->caps.clip_halfz = 1",
    "seed 1: screen->caps.polygon_offset_clamp = 0",
    "seed 1: screen->caps.multisample_z_resolve = 0",
    "seed 1: screen->caps.resource_from_user_memory = 1",
    "seed 1: screen->caps.resource_from_user_memory_compute_only = 1",
    "seed 1: screen->caps.device_reset_status_query = 0",
    "seed 1: screen->caps.texture_float_linear = 0",
    "seed 1: screen->caps.texture_half_float_linear = 1",
    "seed 1: screen->caps.depth_bounds_test = 1",
    "seed 1: screen->caps.native_fp32_depth = 0",
    "seed 1: screen->caps.texture_query_samples = 0",
    "seed 1: screen->caps.force_persample_interp = 1",
    "seed 1: screen->caps.shareable_shaders = 1",
    "seed 1: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 1: screen->caps.clear_scissored = 0",
    "seed 1: screen->caps.clear_masked = 1",
    "seed 1: screen->caps.draw_parameters = 1",
    "seed 1: screen->caps.shader_pack_half_float = 0",
    "seed 1: screen->caps.multi_draw_indirect = 0",
    "seed 1: screen->caps.multi_draw_indirect_params = 1",
    "seed 1: screen->caps.multi_draw_indirect_partial_stride = 1",
    "seed 1: screen->caps.fs_position_is_sysval = 0",
    "seed 1: screen->caps.fs_point_is_sysval = 0",
    "seed 1: screen->caps.fs_face_is_integer_sysval = 1",
    "seed 1: screen->caps.invalidate_buffer = 1",
    "seed 1: screen->caps.generate_mipmap = 0",
    "seed 1: screen->caps.string_marker = 0",
    "seed 1: screen->caps.surface_no_compress = 1",
    "seed 1: screen->caps.surface_reinterpret_blocks = 1",
    "seed 1: screen->caps.compressed_surface_reinterpret_blocks_layered = 0",
    "seed 1: screen->caps.query_buffer_object = 0",
    "seed 1: screen->caps.query_memory_info = 1",
    "seed 1: screen->caps.framebuffer_no_attachment = 1",
    "seed 1: screen->caps.robust_buffer_access_behavior = 0",
    "seed 1: screen->caps.cull_distance = 0",
    "seed 1: screen->caps.shader_group_vote = 1",
    "seed 1: screen->caps.shader_array_components = 1",
    "seed 1: screen->caps.stream_output_interleave_buffers = 0",
    "seed 1: screen->caps.native_fence_fd = 0",
    "seed 1: screen->caps.glsl_tess_levels_as_inputs = 1",
    "seed 1: screen->caps.legacy_math_rules = 1",
    "seed 1: screen->caps.fp16 = 0",
    "seed 1: screen->caps.doubles = 0",
    "seed 1: screen->caps.int64 = 1",
    "seed 1: screen->caps.shader_clock = 1",
    "seed 1: screen->caps.shader_realtime_clock = 0",
    "seed 1: screen->caps.polygon_mode_fill_rectangle = 0",
    "seed 1: screen->caps.shader_ballot = 1",
    "seed 1: screen->caps.tes_layer_viewport = 1",
    "seed 1: screen->caps.can_bind_const_buffer_as_vertex = 0",
    "seed 1: screen->caps.allow_mapped_buffers_during_execution = 0",
    "seed 1: screen->caps.post_depth_coverage = 1",
    "seed 1: screen->caps.bindless_texture = 1",
    "seed 1: screen->caps.nir_samplers_as_deref = 0",
    "seed 1: screen->caps.query_so_overflow = 0",
    "seed 1: screen->caps.memobj = 1",
    "seed 1: screen->caps.load_constbuf = 1",
    "seed 1: screen->caps.tile_raster_order = 0",
    "seed 1: screen->caps.signed_vertex_buffer_offset = 0",
    "seed 1: screen->caps.fence_signal = 1",
    "seed 1: screen->caps.packed_uniforms = 1",
    "seed 1: screen->caps.conservative_raster_post_snap_triangles = 0",
    "seed 1: screen->caps.conservative_raster_post_snap_points_lines = 0",
    "seed 1: screen->caps.conservative_raster_pre_snap_triangles = 1",
    "seed 1: screen->caps.conservative_raster_pre_snap_points_lines = 1",
    "seed 1: screen->caps.conservative_raster_post_depth_coverage = 0",
    "seed 1: screen->caps.conservative_raster_inner_coverage = 0",
    "seed 1: screen->caps.programmable_sample_locations = 1",
    "seed 1: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 1: screen->caps.surface_sample_count = 0",
    "seed 1: screen->caps.image_atomic_float_add = 0",
    "seed 1: screen->caps.query_pipeline_statistics_single = 1",
    "seed 1: screen->caps.dest_surface_srgb_control = 1",
    "seed 1: screen->caps.compute_grid_info_last_block = 0",
    "seed 1: screen->caps.compute_shader_derivatives = 0",
    "seed 1: screen->caps.image_load_formatted = 1",
    "seed 1: screen->caps.image_store_formatted = 1",
    "seed 1: screen->caps.throttle = 0",
    "seed 1: screen->caps.cl_gl_sharing = 0",
    "seed 1: screen->caps.prefer_compute_for_multimedia = 1",
    "seed 1: screen->caps.fragment_shader_interlock = 1",
    "seed 1: screen->caps.fbfetch_coherent = 0",
    "seed 1: screen->caps.atomic_float_minmax = 0",
    "seed 1: screen->caps.fragment_shader_texture_lod = 1",
    "seed 1: screen->caps.fragment_shader_derivatives = 1",
    "seed 1: screen->caps.fragment_shader_depth = 0",
    "seed 1: screen->caps.texture_shadow_lod = 0",
    "seed 1: screen->caps.shader_samples_identical = 1",
    "seed 1: screen->caps.image_atomic_inc_wrap = 1",
    "seed 1: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 1: screen->caps.gl_spirv = 0",
    "seed 1: screen->caps.gl_spirv_variable_pointers = 1",
    "seed 1: screen->caps.demote_to_helper_invocation = 1",
    "seed 1: screen->caps.tgsi_tg4_component_in_swizzle = 0",
    "seed 1: screen->caps.flatshade = 0",
    "seed 1: screen->caps.alpha_test = 1",
    "seed 1: screen->caps.two_sided_color = 1",
    "seed 1: screen->caps.opencl_integer_functions = 0",
    "seed 1: screen->caps.integer_multiply_32x16 = 0",
    "seed 1: screen->caps.frontend_noop = 1",
    "seed 1: screen->caps.nir_images_as_deref = 1",
    "seed 1: screen->caps.packed_stream_output = 0",
    "seed 1: screen->caps.viewport_transform_lowered = 0",
    "seed 1: screen->caps.psiz_clamped = 1",
    "seed 1: screen->caps.viewport_swizzle = 1",
    "seed 1: screen->caps.system_svm = 0",
    "seed 1: screen->caps.viewport_mask = 0",
    "seed 1: screen->caps.alpha_to_coverage_dither_control = 1",
    "seed 1: screen->caps.map_unsynchronized_thread_safe = 1",
    "seed 1: screen->caps.nir_atomics_as_deref = 0",
    "seed 1: screen->caps.no_clip_on_copy_tex = 0",
    "seed 1: screen->caps.shader_atomic_int64 = 1",
    "seed 1: screen->caps.device_protected_surface = 1",
    "seed 1: screen->caps.prefer_real_buffer_in_constbuf0 = 0",
    "seed 1: screen->caps.gl_clamp = 0",
    "seed 1: screen->caps.texrect = 1",
    "seed 1: screen->caps.sampler_reduction_minmax = 1",
    "seed 1: screen->caps.sampler_reduction_minmax_arb = 0",
    "seed 1: screen->caps.allow_dynamic_vao_fastpath = 0",
    "seed 1: screen->caps.emulate_nonfixed_primitive_restart = 1",
    "seed 1: screen->caps.prefer_back_buffer_reuse = 1",
    "seed 1: screen->caps.draw_vertex_state = 0",
    "seed 1: screen->caps.prefer_pot_aligned_varyings = 0",
    "seed 1: screen->caps.sparse_texture_full_array_cube_mipmaps = 1",
    "seed 1: screen->caps.query_sparse_texture_residency = 1",
    "seed 1: screen->caps.clamp_sparse_texture_lod = 0",
    "seed 1: screen->caps.allow_draw_out_of_order = 0",
    "seed 1: screen->caps.hardware_gl_select = 1",
    "seed 1: screen->caps.dithering = 1",
    "seed 1: screen->caps.fbfetch_zs = 0",
    "seed 1: screen->caps.timeline_semaphore_import = 0",
    "seed 1: screen->caps.device_protected_context = 1",
    "seed 1: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 1: screen->caps.null_textures = 0",
    "seed 1: screen->caps.astc_void_extents_need_denorm_flush = 0",
    "seed 1: screen->caps.validate_all_dirty_states = 1",
    "seed 1: screen->caps.has_const_bw = 1",
    "seed 1: screen->caps.performance_monitor = 0",
    "seed 1: screen->caps.texture_sampler_independent = 0",
    "seed 1: screen->caps.astc_decode_mode = 1",
    "seed 1: screen->caps.shader_subgroup_quad_all_stages = 1",
    "seed 1: screen->caps.call_finalize_nir_in_linker = 0",
    "seed 1: screen->caps.mesh_shader = 0",
    "seed 1: screen->caps.representative_fragment_test = 1",
    "seed 1: screen->caps.prefer_persp = 1",
    "seed 1: screen->caps.blit_3d = 0",
    "seed 1: screen->caps.glsl_bindless_handles_are_32bit = 0",
    "seed 1: screen->caps.polygon_stipple = 1",
    "seed 1: screen->caps.disable_custom_border_color_caching = 1",
    "seed 1: screen->caps.needs_split_planar_samplers = 0",
    "seed 1: screen->caps.accelerated = -66001",
    "seed 1: screen->caps.min_texel_offset = -66002",
    "seed 1: screen->caps.max_texel_offset = -66003",
    "seed 1: screen->caps.min_texture_gather_offset = -66004",
    "seed 1: screen->caps.max_texture_gather_offset = -66005",
    "seed 1: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 1: screen->caps.max_render_targets = 2147549655u",
    "seed 1: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 1: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 1: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 1: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 1: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 1: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 1: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 1: screen->caps.glsl_feature_level = 2147549663u",
    "seed 1: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 1: screen->caps.essl_feature_level = 2147549665u",
    "seed 1: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 1: screen->caps.timer_resolution = 2147549667u",
    "seed 1: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 1: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 1: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 1: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 1: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 1: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 1: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 1: screen->caps.max_viewports = 2147549675u",
    "seed 1: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 1: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 1: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 1: screen->caps.max_vertex_streams = 2147549679u",
    "seed 1: screen->caps.vendor_id = 2147549680u",
    "seed 1: screen->caps.device_id = 2147549681u",
    "seed 1: screen->caps.video_memory = 2147549682u",
    "seed 1: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 1: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 1: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 1: screen->caps.pci_group = 2147549686u",
    "seed 1: screen->caps.pci_bus = 2147549687u",
    "seed 1: screen->caps.pci_device = 2147549688u",
    "seed 1: screen->caps.pci_function = 2147549689u",
    "seed 1: screen->caps.max_window_rectangles = 2147549690u",
    "seed 1: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 1: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 1: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 1: screen->caps.fbfetch = 2147549694u",
    "seed 1: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 1: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 1: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 1: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 1: screen->caps.context_priority_mask = 2147549699u",
    "seed 1: screen->caps.constbuf0_flags = 2147549700u",
    "seed 1: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 1: screen->caps.max_gs_invocations = 2147549702u",
    "seed 1: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 1: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 1: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 1: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 1: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 1: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 1: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 1: screen->caps.max_varyings = 2147549710u",
    "seed 1: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 1: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 1: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 1: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 1: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 1: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 1: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 1: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 1: screen->caps.dmabuf = 2147549719u",
    "seed 1: screen->caps.clip_planes = 2147549720u",
    "seed 1: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 1: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 1: screen->caps.glsl_zero_init = 2147549723u",
    "seed 1: screen->caps.max_texture_mb = 2147549724u",
    "seed 1: screen->caps.supported_prim_modes = 2147549725u",
    "seed 1: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 1: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 1: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 1: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 1: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 1: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 1: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 1: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 1: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 1: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 1: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 1: screen->caps.multiview = 2147549737u",
    "seed 1: screen->caps.max_label_length = 2147549738u",
    "seed 1: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 1: screen->caps.map_client_pointer = 2147549740u",
    "seed 1: screen->caps.min_vma = 9223372041149743661ull",
    "seed 1: screen->caps.max_vma = 9223372041149743662ull",
    "seed 1: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 1: screen->caps.device_type = 2147549744u",
    "seed 1: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 1: screen->caps.endianness = 2147549746u",
    "seed 1: screen->caps.point_size_fixed = 2147549747u",
    "seed 1: screen->caps.min_line_width = 1564.25f",
    "seed 1: screen->caps.min_line_width_aa = 1565.25f",
    "seed 1: screen->caps.max_line_width = 1566.25f",
    "seed 1: screen->caps.max_line_width_aa = 1567.25f",
    "seed 1: screen->caps.line_width_granularity = 1568.25f",
    "seed 1: screen->caps.min_point_size = 1569.25f",
    "seed 1: screen->caps.min_point_size_aa = 1570.25f",
    "seed 1: screen->caps.max_point_size = 1571.25f",
    "seed 1: screen->caps.max_point_size_aa = 1572.25f",
    "seed 1: screen->caps.point_size_granularity = 1573.25f",
    "seed 1: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 1: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 1: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 1: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 1: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 1: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 1: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 1: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 1: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 1: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 1: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 1: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 1: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 1: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 1: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 1: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 1: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 1: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 1: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 1: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 1: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 1: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 1: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 1: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 1: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 1: screen->caps.mesh.mesh_prefers_compact_vertex_output = 0",
    "seed 1: screen->caps.mesh.mesh_prefers_compact_primitive_output = 1",
    "seed 1: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 1: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 1: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 1: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 1: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 1: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 1: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 1: screen->caps.mesh.pipeline_statistic_queries = 1",
    "seed 1: screen->compute_caps.address_bits = 2147549800u",
    "seed 1: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 1: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 1: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 1: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 1: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 1: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 1: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 1: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 1: screen->compute_caps.max_local_size = 2147549809u",
    "seed 1: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 1: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 1: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 1: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 1: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 1: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 1: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 2: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 2: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 2: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 2: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 2: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 2: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 2: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 2: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 2: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 2: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 2: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 2: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 2: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 2: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 2: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 2: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 2: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 2: screen->shader_caps[0].cont_supported = 1",
    "seed 2: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[0].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[0].subroutines = 0",
    "seed 2: screen->shader_caps[0].integers = 1",
    "seed 2: screen->shader_caps[0].int64_atomics = 0",
    "seed 2: screen->shader_caps[0].fp16 = 1",
    "seed 2: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[0].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[0].int16 = 1",
    "seed 2: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[0].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[0].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[0].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 2: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 2: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 2: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 2: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 2: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 2: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 2: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 2: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 2: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 2: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 2: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 2: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 2: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 2: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 2: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 2: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 2: screen->shader_caps[1].cont_supported = 1",
    "seed 2: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[1].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[1].subroutines = 0",
    "seed 2: screen->shader_caps[1].integers = 1",
    "seed 2: screen->shader_caps[1].int64_atomics = 0",
    "seed 2: screen->shader_caps[1].fp16 = 1",
    "seed 2: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[1].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[1].int16 = 1",
    "seed 2: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[1].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[1].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[1].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 2: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 2: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 2: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 2: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 2: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 2: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 2: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 2: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 2: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 2: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 2: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 2: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 2: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 2: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 2: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 2: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 2: screen->shader_caps[2].cont_supported = 1",
    "seed 2: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[2].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[2].subroutines = 0",
    "seed 2: screen->shader_caps[2].integers = 1",
    "seed 2: screen->shader_caps[2].int64_atomics = 0",
    "seed 2: screen->shader_caps[2].fp16 = 1",
    "seed 2: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[2].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[2].int16 = 1",
    "seed 2: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[2].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[2].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[2].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 2: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 2: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 2: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 2: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 2: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 2: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 2: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 2: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 2: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 2: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 2: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 2: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 2: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 2: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 2: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 2: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 2: screen->shader_caps[3].cont_supported = 1",
    "seed 2: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[3].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[3].subroutines = 0",
    "seed 2: screen->shader_caps[3].integers = 1",
    "seed 2: screen->shader_caps[3].int64_atomics = 0",
    "seed 2: screen->shader_caps[3].fp16 = 1",
    "seed 2: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[3].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[3].int16 = 1",
    "seed 2: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[3].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[3].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[3].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 2: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 2: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 2: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 2: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 2: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 2: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 2: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 2: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 2: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 2: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 2: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 2: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 2: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 2: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 2: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 2: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 2: screen->shader_caps[4].cont_supported = 1",
    "seed 2: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[4].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[4].subroutines = 0",
    "seed 2: screen->shader_caps[4].integers = 1",
    "seed 2: screen->shader_caps[4].int64_atomics = 0",
    "seed 2: screen->shader_caps[4].fp16 = 1",
    "seed 2: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[4].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[4].int16 = 1",
    "seed 2: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[4].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[4].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[4].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 2: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 2: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 2: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 2: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 2: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 2: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 2: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 2: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 2: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 2: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 2: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 2: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 2: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 2: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 2: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 2: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 2: screen->shader_caps[5].cont_supported = 1",
    "seed 2: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[5].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[5].subroutines = 0",
    "seed 2: screen->shader_caps[5].integers = 1",
    "seed 2: screen->shader_caps[5].int64_atomics = 0",
    "seed 2: screen->shader_caps[5].fp16 = 1",
    "seed 2: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[5].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[5].int16 = 1",
    "seed 2: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[5].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[5].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[5].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 2: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 2: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 2: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 2: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 2: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 2: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 2: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 2: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 2: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 2: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 2: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 2: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 2: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 2: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 2: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 2: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 2: screen->shader_caps[6].cont_supported = 1",
    "seed 2: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[6].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[6].subroutines = 0",
    "seed 2: screen->shader_caps[6].integers = 1",
    "seed 2: screen->shader_caps[6].int64_atomics = 0",
    "seed 2: screen->shader_caps[6].fp16 = 1",
    "seed 2: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[6].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[6].int16 = 1",
    "seed 2: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[6].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[6].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[6].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 2: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 2: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 2: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 2: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 2: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 2: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 2: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 2: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 2: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 2: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 2: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 2: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 2: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 2: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 2: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 2: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 2: screen->shader_caps[7].cont_supported = 1",
    "seed 2: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 2: screen->shader_caps[7].indirect_const_addr = 1",
    "seed 2: screen->shader_caps[7].subroutines = 0",
    "seed 2: screen->shader_caps[7].integers = 1",
    "seed 2: screen->shader_caps[7].int64_atomics = 0",
    "seed 2: screen->shader_caps[7].fp16 = 1",
    "seed 2: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 2: screen->shader_caps[7].fp16_const_buffers = 1",
    "seed 2: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 2: screen->shader_caps[7].int16 = 1",
    "seed 2: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 2: screen->shader_caps[7].glsl_16bit_load_dst = 1",
    "seed 2: screen->shader_caps[7].tgsi_sqrt_supported = 0",
    "seed 2: screen->shader_caps[7].tgsi_any_inout_decl_range = 1",
    "seed 2: screen->caps.graphics = 1",
    "seed 2: screen->caps.npot_textures = 0",
    "seed 2: screen->caps.anisotropic_filter = 1",
    "seed 2: screen->caps.occlusion_query = 0",
    "seed 2: screen->caps.query_time_elapsed = 1",
    "seed 2: screen->caps.texture_shadow_map = 0",
    "seed 2: screen->caps.texture_swizzle = 1",
    "seed 2: screen->caps.texture_mirror_clamp = 0",
    "seed 2: screen->caps.blend_equation_separate = 1",
    "seed 2: screen->caps.primitive_restart = 0",
    "seed 2: screen->caps.primitive_restart_fixed_index = 1",
    "seed 2: screen->caps.indep_blend_enable = 0",
    "seed 2: screen->caps.indep_blend_func = 1",
    "seed 2: screen->caps.fs_coord_origin_upper_left = 0",
    "seed 2: screen->caps.fs_coord_origin_lower_left = 1",
    "seed 2: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 2: screen->caps.fs_coord_pixel_center_integer = 1",
    "seed 2: screen->caps.depth_clip_disable = 0",
    "seed 2: screen->caps.depth_clip_disable_separate = 1",
    "seed 2: screen->caps.depth_clamp_enable = 0",
    "seed 2: screen->caps.shader_stencil_export = 1",
    "seed 2: screen->caps.vs_instanceid = 0",
    "seed 2: screen->caps.vertex_element_instance_divisor = 1",
    "seed 2: screen->caps.fragment_color_clamped = 0",
    "seed 2: screen->caps.mixed_colorbuffer_formats = 1",
    "seed 2: screen->caps.seamless_cube_map = 0",
    "seed 2: screen->caps.seamless_cube_map_per_texture = 1",
    "seed 2: screen->caps.conditional_render = 0",
    "seed 2: screen->caps.texture_barrier = 1",
    "seed 2: screen->caps.stream_output_pause_resume = 0",
    "seed 2: screen->caps.tgsi_can_compact_constants = 1",
    "seed 2: screen->caps.vertex_color_unclamped = 0",
    "seed 2: screen->caps.vertex_color_clamped = 1",
    "seed 2: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 2: screen->caps.compute = 1",
    "seed 2: screen->caps.start_instance = 0",
    "seed 2: screen->caps.query_timestamp = 1",
    "seed 2: screen->caps.texture_multisample = 0",
    "seed 2: screen->caps.cube_map_array = 1",
    "seed 2: screen->caps.texture_buffer_objects = 0",
    "seed 2: screen->caps.buffer_sampler_view_rgba_only = 1",
    "seed 2: screen->caps.tgsi_texcoord = 0",
    "seed 2: screen->caps.query_pipeline_statistics = 1",
    "seed 2: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 2: screen->caps.vs_layer_viewport = 1",
    "seed 2: screen->caps.texture_gather_sm5 = 0",
    "seed 2: screen->caps.fake_sw_msaa = 1",
    "seed 2: screen->caps.texture_query_lod = 0",
    "seed 2: screen->caps.sample_shading = 1",
    "seed 2: screen->caps.texture_gather_offsets = 0",
    "seed 2: screen->caps.vs_window_space_position = 1",
    "seed 2: screen->caps.draw_indirect = 0",
    "seed 2: screen->caps.fs_fine_derivative = 1",
    "seed 2: screen->caps.uma = 0",
    "seed 2: screen->caps.conditional_render_inverted = 1",
    "seed 2: screen->caps.sampler_view_target = 0",
    "seed 2: screen->caps.clip_halfz = 1",
    "seed 2: screen->caps.polygon_offset_clamp = 0",
    "seed 2: screen->caps.multisample_z_resolve = 1",
    "seed 2: screen->caps.resource_from_user_memory = 0",
    "seed 2: screen->caps.resource_from_user_memory_compute_only = 1",
    "seed 2: screen->caps.device_reset_status_query = 0",
    "seed 2: screen->caps.texture_float_linear = 1",
    "seed 2: screen->caps.texture_half_float_linear = 0",
    "seed 2: screen->caps.depth_bounds_test = 1",
    "seed 2: screen->caps.native_fp32_depth = 0",
    "seed 2: screen->caps.texture_query_samples = 1",
    "seed 2: screen->caps.force_persample_interp = 0",
    "seed 2: screen->caps.shareable_shaders = 1",
    "seed 2: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 2: screen->caps.clear_scissored = 1",
    "seed 2: screen->caps.clear_masked = 0",
    "seed 2: screen->caps.draw_parameters = 1",
    "seed 2: screen->caps.shader_pack_half_float = 0",
    "seed 2: screen->caps.multi_draw_indirect = 1",
    "seed 2: screen->caps.multi_draw_indirect_params = 0",
    "seed 2: screen->caps.multi_draw_indirect_partial_stride = 1",
    "seed 2: screen->caps.fs_position_is_sysval = 0",
    "seed 2: screen->caps.fs_point_is_sysval = 1",
    "seed 2: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 2: screen->caps.invalidate_buffer = 1",
    "seed 2: screen->caps.generate_mipmap = 0",
    "seed 2: screen->caps.string_marker = 1",
    "seed 2: screen->caps.surface_no_compress = 0",
    "seed 2: screen->caps.surface_reinterpret_blocks = 1",
    "seed 2: screen->caps.compressed_surface_reinterpret_blocks_layered = 0",
    "seed 2: screen->caps.query_buffer_object = 1",
    "seed 2: screen->caps.query_memory_info = 0",
    "seed 2: screen->caps.framebuffer_no_attachment = 1",
    "seed 2: screen->caps.robust_buffer_access_behavior = 0",
    "seed 2: screen->caps.cull_distance = 1",
    "seed 2: screen->caps.shader_group_vote = 0",
    "seed 2: screen->caps.shader_array_components = 1",
    "seed 2: screen->caps.stream_output_interleave_buffers = 0",
    "seed 2: screen->caps.native_fence_fd = 1",
    "seed 2: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 2: screen->caps.legacy_math_rules = 1",
    "seed 2: screen->caps.fp16 = 0",
    "seed 2: screen->caps.doubles = 1",
    "seed 2: screen->caps.int64 = 0",
    "seed 2: screen->caps.shader_clock = 1",
    "seed 2: screen->caps.shader_realtime_clock = 0",
    "seed 2: screen->caps.polygon_mode_fill_rectangle = 1",
    "seed 2: screen->caps.shader_ballot = 0",
    "seed 2: screen->caps.tes_layer_viewport = 1",
    "seed 2: screen->caps.can_bind_const_buffer_as_vertex = 0",
    "seed 2: screen->caps.allow_mapped_buffers_during_execution = 1",
    "seed 2: screen->caps.post_depth_coverage = 0",
    "seed 2: screen->caps.bindless_texture = 1",
    "seed 2: screen->caps.nir_samplers_as_deref = 0",
    "seed 2: screen->caps.query_so_overflow = 1",
    "seed 2: screen->caps.memobj = 0",
    "seed 2: screen->caps.load_constbuf = 1",
    "seed 2: screen->caps.tile_raster_order = 0",
    "seed 2: screen->caps.signed_vertex_buffer_offset = 1",
    "seed 2: screen->caps.fence_signal = 0",
    "seed 2: screen->caps.packed_uniforms = 1",
    "seed 2: screen->caps.conservative_raster_post_snap_triangles = 0",
    "seed 2: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 2: screen->caps.conservative_raster_pre_snap_triangles = 0",
    "seed 2: screen->caps.conservative_raster_pre_snap_points_lines = 1",
    "seed 2: screen->caps.conservative_raster_post_depth_coverage = 0",
    "seed 2: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 2: screen->caps.programmable_sample_locations = 0",
    "seed 2: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 2: screen->caps.surface_sample_count = 0",
    "seed 2: screen->caps.image_atomic_float_add = 1",
    "seed 2: screen->caps.query_pipeline_statistics_single = 0",
    "seed 2: screen->caps.dest_surface_srgb_control = 1",
    "seed 2: screen->caps.compute_grid_info_last_block = 0",
    "seed 2: screen->caps.compute_shader_derivatives = 1",
    "seed 2: screen->caps.image_load_formatted = 0",
    "seed 2: screen->caps.image_store_formatted = 1",
    "seed 2: screen->caps.throttle = 0",
    "seed 2: screen->caps.cl_gl_sharing = 1",
    "seed 2: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 2: screen->caps.fragment_shader_interlock = 1",
    "seed 2: screen->caps.fbfetch_coherent = 0",
    "seed 2: screen->caps.atomic_float_minmax = 1",
    "seed 2: screen->caps.fragment_shader_texture_lod = 0",
    "seed 2: screen->caps.fragment_shader_derivatives = 1",
    "seed 2: screen->caps.fragment_shader_depth = 0",
    "seed 2: screen->caps.texture_shadow_lod = 1",
    "seed 2: screen->caps.shader_samples_identical = 0",
    "seed 2: screen->caps.image_atomic_inc_wrap = 1",
    "seed 2: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 2: screen->caps.gl_spirv = 1",
    "seed 2: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 2: screen->caps.demote_to_helper_invocation = 1",
    "seed 2: screen->caps.tgsi_tg4_component_in_swizzle = 0",
    "seed 2: screen->caps.flatshade = 1",
    "seed 2: screen->caps.alpha_test = 0",
    "seed 2: screen->caps.two_sided_color = 1",
    "seed 2: screen->caps.opencl_integer_functions = 0",
    "seed 2: screen->caps.integer_multiply_32x16 = 1",
    "seed 2: screen->caps.frontend_noop = 0",
    "seed 2: screen->caps.nir_images_as_deref = 1",
    "seed 2: screen->caps.packed_stream_output = 0",
    "seed 2: screen->caps.viewport_transform_lowered = 1",
    "seed 2: screen->caps.psiz_clamped = 0",
    "seed 2: screen->caps.viewport_swizzle = 1",
    "seed 2: screen->caps.system_svm = 0",
    "seed 2: screen->caps.viewport_mask = 1",
    "seed 2: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 2: screen->caps.map_unsynchronized_thread_safe = 1",
    "seed 2: screen->caps.nir_atomics_as_deref = 0",
    "seed 2: screen->caps.no_clip_on_copy_tex = 1",
    "seed 2: screen->caps.shader_atomic_int64 = 0",
    "seed 2: screen->caps.device_protected_surface = 1",
    "seed 2: screen->caps.prefer_real_buffer_in_constbuf0 = 0",
    "seed 2: screen->caps.gl_clamp = 1",
    "seed 2: screen->caps.texrect = 0",
    "seed 2: screen->caps.sampler_reduction_minmax = 1",
    "seed 2: screen->caps.sampler_reduction_minmax_arb = 0",
    "seed 2: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 2: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 2: screen->caps.prefer_back_buffer_reuse = 1",
    "seed 2: screen->caps.draw_vertex_state = 0",
    "seed 2: screen->caps.prefer_pot_aligned_varyings = 1",
    "seed 2: screen->caps.sparse_texture_full_array_cube_mipmaps = 0",
    "seed 2: screen->caps.query_sparse_texture_residency = 1",
    "seed 2: screen->caps.clamp_sparse_texture_lod = 0",
    "seed 2: screen->caps.allow_draw_out_of_order = 1",
    "seed 2: screen->caps.hardware_gl_select = 0",
    "seed 2: screen->caps.dithering = 1",
    "seed 2: screen->caps.fbfetch_zs = 0",
    "seed 2: screen->caps.timeline_semaphore_import = 1",
    "seed 2: screen->caps.device_protected_context = 0",
    "seed 2: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 2: screen->caps.null_textures = 0",
    "seed 2: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 2: screen->caps.validate_all_dirty_states = 0",
    "seed 2: screen->caps.has_const_bw = 1",
    "seed 2: screen->caps.performance_monitor = 0",
    "seed 2: screen->caps.texture_sampler_independent = 1",
    "seed 2: screen->caps.astc_decode_mode = 0",
    "seed 2: screen->caps.shader_subgroup_quad_all_stages = 1",
    "seed 2: screen->caps.call_finalize_nir_in_linker = 0",
    "seed 2: screen->caps.mesh_shader = 1",
    "seed 2: screen->caps.representative_fragment_test = 0",
    "seed 2: screen->caps.prefer_persp = 1",
    "seed 2: screen->caps.blit_3d = 0",
    "seed 2: screen->caps.glsl_bindless_handles_are_32bit = 1",
    "seed 2: screen->caps.polygon_stipple = 0",
    "seed 2: screen->caps.disable_custom_border_color_caching = 1",
    "seed 2: screen->caps.needs_split_planar_samplers = 0",
    "seed 2: screen->caps.accelerated = -66001",
    "seed 2: screen->caps.min_texel_offset = -66002",
    "seed 2: screen->caps.max_texel_offset = -66003",
    "seed 2: screen->caps.min_texture_gather_offset = -66004",
    "seed 2: screen->caps.max_texture_gather_offset = -66005",
    "seed 2: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 2: screen->caps.max_render_targets = 2147549655u",
    "seed 2: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 2: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 2: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 2: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 2: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 2: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 2: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 2: screen->caps.glsl_feature_level = 2147549663u",
    "seed 2: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 2: screen->caps.essl_feature_level = 2147549665u",
    "seed 2: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 2: screen->caps.timer_resolution = 2147549667u",
    "seed 2: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 2: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 2: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 2: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 2: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 2: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 2: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 2: screen->caps.max_viewports = 2147549675u",
    "seed 2: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 2: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 2: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 2: screen->caps.max_vertex_streams = 2147549679u",
    "seed 2: screen->caps.vendor_id = 2147549680u",
    "seed 2: screen->caps.device_id = 2147549681u",
    "seed 2: screen->caps.video_memory = 2147549682u",
    "seed 2: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 2: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 2: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 2: screen->caps.pci_group = 2147549686u",
    "seed 2: screen->caps.pci_bus = 2147549687u",
    "seed 2: screen->caps.pci_device = 2147549688u",
    "seed 2: screen->caps.pci_function = 2147549689u",
    "seed 2: screen->caps.max_window_rectangles = 2147549690u",
    "seed 2: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 2: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 2: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 2: screen->caps.fbfetch = 2147549694u",
    "seed 2: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 2: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 2: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 2: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 2: screen->caps.context_priority_mask = 2147549699u",
    "seed 2: screen->caps.constbuf0_flags = 2147549700u",
    "seed 2: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 2: screen->caps.max_gs_invocations = 2147549702u",
    "seed 2: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 2: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 2: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 2: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 2: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 2: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 2: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 2: screen->caps.max_varyings = 2147549710u",
    "seed 2: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 2: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 2: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 2: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 2: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 2: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 2: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 2: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 2: screen->caps.dmabuf = 2147549719u",
    "seed 2: screen->caps.clip_planes = 2147549720u",
    "seed 2: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 2: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 2: screen->caps.glsl_zero_init = 2147549723u",
    "seed 2: screen->caps.max_texture_mb = 2147549724u",
    "seed 2: screen->caps.supported_prim_modes = 2147549725u",
    "seed 2: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 2: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 2: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 2: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 2: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 2: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 2: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 2: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 2: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 2: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 2: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 2: screen->caps.multiview = 2147549737u",
    "seed 2: screen->caps.max_label_length = 2147549738u",
    "seed 2: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 2: screen->caps.map_client_pointer = 2147549740u",
    "seed 2: screen->caps.min_vma = 9223372041149743661ull",
    "seed 2: screen->caps.max_vma = 9223372041149743662ull",
    "seed 2: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 2: screen->caps.device_type = 2147549744u",
    "seed 2: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 2: screen->caps.endianness = 2147549746u",
    "seed 2: screen->caps.point_size_fixed = 2147549747u",
    "seed 2: screen->caps.min_line_width = 1564.25f",
    "seed 2: screen->caps.min_line_width_aa = 1565.25f",
    "seed 2: screen->caps.max_line_width = 1566.25f",
    "seed 2: screen->caps.max_line_width_aa = 1567.25f",
    "seed 2: screen->caps.line_width_granularity = 1568.25f",
    "seed 2: screen->caps.min_point_size = 1569.25f",
    "seed 2: screen->caps.min_point_size_aa = 1570.25f",
    "seed 2: screen->caps.max_point_size = 1571.25f",
    "seed 2: screen->caps.max_point_size_aa = 1572.25f",
    "seed 2: screen->caps.point_size_granularity = 1573.25f",
    "seed 2: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 2: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 2: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 2: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 2: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 2: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 2: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 2: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 2: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 2: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 2: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 2: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 2: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 2: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 2: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 2: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 2: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 2: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 2: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 2: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 2: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 2: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 2: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 2: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 2: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 2: screen->caps.mesh.mesh_prefers_compact_vertex_output = 1",
    "seed 2: screen->caps.mesh.mesh_prefers_compact_primitive_output = 0",
    "seed 2: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 2: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 2: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 2: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 2: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 2: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 2: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 2: screen->caps.mesh.pipeline_statistic_queries = 1",
    "seed 2: screen->compute_caps.address_bits = 2147549800u",
    "seed 2: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 2: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 2: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 2: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 2: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 2: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 2: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 2: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 2: screen->compute_caps.max_local_size = 2147549809u",
    "seed 2: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 2: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 2: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 2: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 2: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 2: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 2: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 3: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 3: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 3: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 3: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 3: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 3: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 3: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 3: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 3: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 3: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 3: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 3: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 3: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 3: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 3: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 3: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 3: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 3: screen->shader_caps[0].cont_supported = 0",
    "seed 3: screen->shader_caps[0].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[0].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[0].subroutines = 0",
    "seed 3: screen->shader_caps[0].integers = 0",
    "seed 3: screen->shader_caps[0].int64_atomics = 1",
    "seed 3: screen->shader_caps[0].fp16 = 1",
    "seed 3: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[0].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[0].int16 = 1",
    "seed 3: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[0].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[0].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[0].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 3: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 3: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 3: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 3: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 3: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 3: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 3: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 3: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 3: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 3: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 3: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 3: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 3: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 3: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 3: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 3: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 3: screen->shader_caps[1].cont_supported = 0",
    "seed 3: screen->shader_caps[1].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[1].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[1].subroutines = 0",
    "seed 3: screen->shader_caps[1].integers = 0",
    "seed 3: screen->shader_caps[1].int64_atomics = 1",
    "seed 3: screen->shader_caps[1].fp16 = 1",
    "seed 3: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[1].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[1].int16 = 1",
    "seed 3: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[1].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[1].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[1].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 3: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 3: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 3: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 3: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 3: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 3: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 3: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 3: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 3: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 3: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 3: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 3: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 3: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 3: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 3: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 3: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 3: screen->shader_caps[2].cont_supported = 0",
    "seed 3: screen->shader_caps[2].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[2].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[2].subroutines = 0",
    "seed 3: screen->shader_caps[2].integers = 0",
    "seed 3: screen->shader_caps[2].int64_atomics = 1",
    "seed 3: screen->shader_caps[2].fp16 = 1",
    "seed 3: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[2].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[2].int16 = 1",
    "seed 3: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[2].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[2].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[2].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 3: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 3: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 3: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 3: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 3: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 3: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 3: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 3: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 3: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 3: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 3: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 3: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 3: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 3: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 3: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 3: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 3: screen->shader_caps[3].cont_supported = 0",
    "seed 3: screen->shader_caps[3].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[3].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[3].subroutines = 0",
    "seed 3: screen->shader_caps[3].integers = 0",
    "seed 3: screen->shader_caps[3].int64_atomics = 1",
    "seed 3: screen->shader_caps[3].fp16 = 1",
    "seed 3: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[3].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[3].int16 = 1",
    "seed 3: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[3].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[3].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[3].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 3: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 3: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 3: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 3: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 3: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 3: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 3: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 3: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 3: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 3: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 3: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 3: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 3: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 3: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 3: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 3: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 3: screen->shader_caps[4].cont_supported = 0",
    "seed 3: screen->shader_caps[4].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[4].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[4].subroutines = 0",
    "seed 3: screen->shader_caps[4].integers = 0",
    "seed 3: screen->shader_caps[4].int64_atomics = 1",
    "seed 3: screen->shader_caps[4].fp16 = 1",
    "seed 3: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[4].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[4].int16 = 1",
    "seed 3: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[4].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[4].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[4].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 3: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 3: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 3: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 3: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 3: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 3: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 3: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 3: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 3: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 3: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 3: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 3: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 3: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 3: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 3: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 3: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 3: screen->shader_caps[5].cont_supported = 0",
    "seed 3: screen->shader_caps[5].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[5].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[5].subroutines = 0",
    "seed 3: screen->shader_caps[5].integers = 0",
    "seed 3: screen->shader_caps[5].int64_atomics = 1",
    "seed 3: screen->shader_caps[5].fp16 = 1",
    "seed 3: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[5].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[5].int16 = 1",
    "seed 3: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[5].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[5].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[5].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 3: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 3: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 3: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 3: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 3: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 3: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 3: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 3: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 3: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 3: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 3: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 3: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 3: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 3: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 3: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 3: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 3: screen->shader_caps[6].cont_supported = 0",
    "seed 3: screen->shader_caps[6].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[6].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[6].subroutines = 0",
    "seed 3: screen->shader_caps[6].integers = 0",
    "seed 3: screen->shader_caps[6].int64_atomics = 1",
    "seed 3: screen->shader_caps[6].fp16 = 1",
    "seed 3: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[6].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[6].int16 = 1",
    "seed 3: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[6].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[6].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[6].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 3: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 3: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 3: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 3: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 3: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 3: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 3: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 3: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 3: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 3: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 3: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 3: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 3: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 3: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 3: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 3: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 3: screen->shader_caps[7].cont_supported = 0",
    "seed 3: screen->shader_caps[7].indirect_temp_addr = 1",
    "seed 3: screen->shader_caps[7].indirect_const_addr = 1",
    "seed 3: screen->shader_caps[7].subroutines = 0",
    "seed 3: screen->shader_caps[7].integers = 0",
    "seed 3: screen->shader_caps[7].int64_atomics = 1",
    "seed 3: screen->shader_caps[7].fp16 = 1",
    "seed 3: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 3: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 3: screen->shader_caps[7].fp16_no_denorms = 1",
    "seed 3: screen->shader_caps[7].int16 = 1",
    "seed 3: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 3: screen->shader_caps[7].glsl_16bit_load_dst = 0",
    "seed 3: screen->shader_caps[7].tgsi_sqrt_supported = 1",
    "seed 3: screen->shader_caps[7].tgsi_any_inout_decl_range = 1",
    "seed 3: screen->caps.graphics = 0",
    "seed 3: screen->caps.npot_textures = 1",
    "seed 3: screen->caps.anisotropic_filter = 1",
    "seed 3: screen->caps.occlusion_query = 0",
    "seed 3: screen->caps.query_time_elapsed = 0",
    "seed 3: screen->caps.texture_shadow_map = 1",
    "seed 3: screen->caps.texture_swizzle = 1",
    "seed 3: screen->caps.texture_mirror_clamp = 0",
    "seed 3: screen->caps.blend_equation_separate = 0",
    "seed 3: screen->caps.primitive_restart = 1",
    "seed 3: screen->caps.primitive_restart_fixed_index = 1",
    "seed 3: screen->caps.indep_blend_enable = 0",
    "seed 3: screen->caps.indep_blend_func = 0",
    "seed 3: screen->caps.fs_coord_origin_upper_left = 1",
    "seed 3: screen->caps.fs_coord_origin_lower_left = 1",
    "seed 3: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 3: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 3: screen->caps.depth_clip_disable = 1",
    "seed 3: screen->caps.depth_clip_disable_separate = 1",
    "seed 3: screen->caps.depth_clamp_enable = 0",
    "seed 3: screen->caps.shader_stencil_export = 0",
    "seed 3: screen->caps.vs_instanceid = 1",
    "seed 3: screen->caps.vertex_element_instance_divisor = 1",
    "seed 3: screen->caps.fragment_color_clamped = 0",
    "seed 3: screen->caps.mixed_colorbuffer_formats = 0",
    "seed 3: screen->caps.seamless_cube_map = 1",
    "seed 3: screen->caps.seamless_cube_map_per_texture = 1",
    "seed 3: screen->caps.conditional_render = 0",
    "seed 3: screen->caps.texture_barrier = 0",
    "seed 3: screen->caps.stream_output_pause_resume = 1",
    "seed 3: screen->caps.tgsi_can_compact_constants = 1",
    "seed 3: screen->caps.vertex_color_unclamped = 0",
    "seed 3: screen->caps.vertex_color_clamped = 0",
    "seed 3: screen->caps.quads_follow_provoking_vertex_convention = 1",
    "seed 3: screen->caps.compute = 1",
    "seed 3: screen->caps.start_instance = 0",
    "seed 3: screen->caps.query_timestamp = 0",
    "seed 3: screen->caps.texture_multisample = 1",
    "seed 3: screen->caps.cube_map_array = 1",
    "seed 3: screen->caps.texture_buffer_objects = 0",
    "seed 3: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 3: screen->caps.tgsi_texcoord = 1",
    "seed 3: screen->caps.query_pipeline_statistics = 1",
    "seed 3: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 3: screen->caps.vs_layer_viewport = 0",
    "seed 3: screen->caps.texture_gather_sm5 = 1",
    "seed 3: screen->caps.fake_sw_msaa = 1",
    "seed 3: screen->caps.texture_query_lod = 0",
    "seed 3: screen->caps.sample_shading = 0",
    "seed 3: screen->caps.texture_gather_offsets = 1",
    "seed 3: screen->caps.vs_window_space_position = 1",
    "seed 3: screen->caps.draw_indirect = 0",
    "seed 3: screen->caps.fs_fine_derivative = 0",
    "seed 3: screen->caps.uma = 1",
    "seed 3: screen->caps.conditional_render_inverted = 1",
    "seed 3: screen->caps.sampler_view_target = 0",
    "seed 3: screen->caps.clip_halfz = 0",
    "seed 3: screen->caps.polygon_offset_clamp = 1",
    "seed 3: screen->caps.multisample_z_resolve = 1",
    "seed 3: screen->caps.resource_from_user_memory = 0",
    "seed 3: screen->caps.resource_from_user_memory_compute_only = 0",
    "seed 3: screen->caps.device_reset_status_query = 1",
    "seed 3: screen->caps.texture_float_linear = 1",
    "seed 3: screen->caps.texture_half_float_linear = 0",
    "seed 3: screen->caps.depth_bounds_test = 0",
    "seed 3: screen->caps.native_fp32_depth = 1",
    "seed 3: screen->caps.texture_query_samples = 1",
    "seed 3: screen->caps.force_persample_interp = 0",
    "seed 3: screen->caps.shareable_shaders = 0",
    "seed 3: screen->caps.copy_between_compressed_and_plain_formats = 1",
    "seed 3: screen->caps.clear_scissored = 1",
    "seed 3: screen->caps.clear_masked = 0",
    "seed 3: screen->caps.draw_parameters = 0",
    "seed 3: screen->caps.shader_pack_half_float = 1",
    "seed 3: screen->caps.multi_draw_indirect = 1",
    "seed 3: screen->caps.multi_draw_indirect_params = 0",
    "seed 3: screen->caps.multi_draw_indirect_partial_stride = 0",
    "seed 3: screen->caps.fs_position_is_sysval = 1",
    "seed 3: screen->caps.fs_point_is_sysval = 1",
    "seed 3: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 3: screen->caps.invalidate_buffer = 0",
    "seed 3: screen->caps.generate_mipmap = 1",
    "seed 3: screen->caps.string_marker = 1",
    "seed 3: screen->caps.surface_no_compress = 0",
    "seed 3: screen->caps.surface_reinterpret_blocks = 0",
    "seed 3: screen->caps.compressed_surface_reinterpret_blocks_layered = 1",
    "seed 3: screen->caps.query_buffer_object = 1",
    "seed 3: screen->caps.query_memory_info = 0",
    "seed 3: screen->caps.framebuffer_no_attachment = 0",
    "seed 3: screen->caps.robust_buffer_access_behavior = 1",
    "seed 3: screen->caps.cull_distance = 1",
    "seed 3: screen->caps.shader_group_vote = 0",
    "seed 3: screen->caps.shader_array_components = 0",
    "seed 3: screen->caps.stream_output_interleave_buffers = 1",
    "seed 3: screen->caps.native_fence_fd = 1",
    "seed 3: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 3: screen->caps.legacy_math_rules = 0",
    "seed 3: screen->caps.fp16 = 1",
    "seed 3: screen->caps.doubles = 1",
    "seed 3: screen->caps.int64 = 0",
    "seed 3: screen->caps.shader_clock = 0",
    "seed 3: screen->caps.shader_realtime_clock = 1",
    "seed 3: screen->caps.polygon_mode_fill_rectangle = 1",
    "seed 3: screen->caps.shader_ballot = 0",
    "seed 3: screen->caps.tes_layer_viewport = 0",
    "seed 3: screen->caps.can_bind_const_buffer_as_vertex = 1",
    "seed 3: screen->caps.allow_mapped_buffers_during_execution = 1",
    "seed 3: screen->caps.post_depth_coverage = 0",
    "seed 3: screen->caps.bindless_texture = 0",
    "seed 3: screen->caps.nir_samplers_as_deref = 1",
    "seed 3: screen->caps.query_so_overflow = 1",
    "seed 3: screen->caps.memobj = 0",
    "seed 3: screen->caps.load_constbuf = 0",
    "seed 3: screen->caps.tile_raster_order = 1",
    "seed 3: screen->caps.signed_vertex_buffer_offset = 1",
    "seed 3: screen->caps.fence_signal = 0",
    "seed 3: screen->caps.packed_uniforms = 0",
    "seed 3: screen->caps.conservative_raster_post_snap_triangles = 1",
    "seed 3: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 3: screen->caps.conservative_raster_pre_snap_triangles = 0",
    "seed 3: screen->caps.conservative_raster_pre_snap_points_lines = 0",
    "seed 3: screen->caps.conservative_raster_post_depth_coverage = 1",
    "seed 3: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 3: screen->caps.programmable_sample_locations = 0",
    "seed 3: screen->caps.texture_mirror_clamp_to_edge = 0",
    "seed 3: screen->caps.surface_sample_count = 1",
    "seed 3: screen->caps.image_atomic_float_add = 1",
    "seed 3: screen->caps.query_pipeline_statistics_single = 0",
    "seed 3: screen->caps.dest_surface_srgb_control = 0",
    "seed 3: screen->caps.compute_grid_info_last_block = 1",
    "seed 3: screen->caps.compute_shader_derivatives = 1",
    "seed 3: screen->caps.image_load_formatted = 0",
    "seed 3: screen->caps.image_store_formatted = 0",
    "seed 3: screen->caps.throttle = 1",
    "seed 3: screen->caps.cl_gl_sharing = 1",
    "seed 3: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 3: screen->caps.fragment_shader_interlock = 0",
    "seed 3: screen->caps.fbfetch_coherent = 1",
    "seed 3: screen->caps.atomic_float_minmax = 1",
    "seed 3: screen->caps.fragment_shader_texture_lod = 0",
    "seed 3: screen->caps.fragment_shader_derivatives = 0",
    "seed 3: screen->caps.fragment_shader_depth = 1",
    "seed 3: screen->caps.texture_shadow_lod = 1",
    "seed 3: screen->caps.shader_samples_identical = 0",
    "seed 3: screen->caps.image_atomic_inc_wrap = 0",
    "seed 3: screen->caps.prefer_imm_arrays_as_constbuf = 1",
    "seed 3: screen->caps.gl_spirv = 1",
    "seed 3: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 3: screen->caps.demote_to_helper_invocation = 0",
    "seed 3: screen->caps.tgsi_tg4_component_in_swizzle = 1",
    "seed 3: screen->caps.flatshade = 1",
    "seed 3: screen->caps.alpha_test = 0",
    "seed 3: screen->caps.two_sided_color = 0",
    "seed 3: screen->caps.opencl_integer_functions = 1",
    "seed 3: screen->caps.integer_multiply_32x16 = 1",
    "seed 3: screen->caps.frontend_noop = 0",
    "seed 3: screen->caps.nir_images_as_deref = 0",
    "seed 3: screen->caps.packed_stream_output = 1",
    "seed 3: screen->caps.viewport_transform_lowered = 1",
    "seed 3: screen->caps.psiz_clamped = 0",
    "seed 3: screen->caps.viewport_swizzle = 0",
    "seed 3: screen->caps.system_svm = 1",
    "seed 3: screen->caps.viewport_mask = 1",
    "seed 3: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 3: screen->caps.map_unsynchronized_thread_safe = 0",
    "seed 3: screen->caps.nir_atomics_as_deref = 1",
    "seed 3: screen->caps.no_clip_on_copy_tex = 1",
    "seed 3: screen->caps.shader_atomic_int64 = 0",
    "seed 3: screen->caps.device_protected_surface = 0",
    "seed 3: screen->caps.prefer_real_buffer_in_constbuf0 = 1",
    "seed 3: screen->caps.gl_clamp = 1",
    "seed 3: screen->caps.texrect = 0",
    "seed 3: screen->caps.sampler_reduction_minmax = 0",
    "seed 3: screen->caps.sampler_reduction_minmax_arb = 1",
    "seed 3: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 3: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 3: screen->caps.prefer_back_buffer_reuse = 0",
    "seed 3: screen->caps.draw_vertex_state = 1",
    "seed 3: screen->caps.prefer_pot_aligned_varyings = 1",
    "seed 3: screen->caps.sparse_texture_full_array_cube_mipmaps = 0",
    "seed 3: screen->caps.query_sparse_texture_residency = 0",
    "seed 3: screen->caps.clamp_sparse_texture_lod = 1",
    "seed 3: screen->caps.allow_draw_out_of_order = 1",
    "seed 3: screen->caps.hardware_gl_select = 0",
    "seed 3: screen->caps.dithering = 0",
    "seed 3: screen->caps.fbfetch_zs = 1",
    "seed 3: screen->caps.timeline_semaphore_import = 1",
    "seed 3: screen->caps.device_protected_context = 0",
    "seed 3: screen->caps.allow_glthread_buffer_subdata_opt = 0",
    "seed 3: screen->caps.null_textures = 1",
    "seed 3: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 3: screen->caps.validate_all_dirty_states = 0",
    "seed 3: screen->caps.has_const_bw = 0",
    "seed 3: screen->caps.performance_monitor = 1",
    "seed 3: screen->caps.texture_sampler_independent = 1",
    "seed 3: screen->caps.astc_decode_mode = 0",
    "seed 3: screen->caps.shader_subgroup_quad_all_stages = 0",
    "seed 3: screen->caps.call_finalize_nir_in_linker = 1",
    "seed 3: screen->caps.mesh_shader = 1",
    "seed 3: screen->caps.representative_fragment_test = 0",
    "seed 3: screen->caps.prefer_persp = 0",
    "seed 3: screen->caps.blit_3d = 1",
    "seed 3: screen->caps.glsl_bindless_handles_are_32bit = 1",
    "seed 3: screen->caps.polygon_stipple = 0",
    "seed 3: screen->caps.disable_custom_border_color_caching = 0",
    "seed 3: screen->caps.needs_split_planar_samplers = 1",
    "seed 3: screen->caps.accelerated = -66001",
    "seed 3: screen->caps.min_texel_offset = -66002",
    "seed 3: screen->caps.max_texel_offset = -66003",
    "seed 3: screen->caps.min_texture_gather_offset = -66004",
    "seed 3: screen->caps.max_texture_gather_offset = -66005",
    "seed 3: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 3: screen->caps.max_render_targets = 2147549655u",
    "seed 3: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 3: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 3: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 3: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 3: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 3: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 3: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 3: screen->caps.glsl_feature_level = 2147549663u",
    "seed 3: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 3: screen->caps.essl_feature_level = 2147549665u",
    "seed 3: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 3: screen->caps.timer_resolution = 2147549667u",
    "seed 3: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 3: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 3: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 3: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 3: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 3: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 3: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 3: screen->caps.max_viewports = 2147549675u",
    "seed 3: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 3: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 3: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 3: screen->caps.max_vertex_streams = 2147549679u",
    "seed 3: screen->caps.vendor_id = 2147549680u",
    "seed 3: screen->caps.device_id = 2147549681u",
    "seed 3: screen->caps.video_memory = 2147549682u",
    "seed 3: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 3: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 3: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 3: screen->caps.pci_group = 2147549686u",
    "seed 3: screen->caps.pci_bus = 2147549687u",
    "seed 3: screen->caps.pci_device = 2147549688u",
    "seed 3: screen->caps.pci_function = 2147549689u",
    "seed 3: screen->caps.max_window_rectangles = 2147549690u",
    "seed 3: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 3: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 3: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 3: screen->caps.fbfetch = 2147549694u",
    "seed 3: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 3: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 3: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 3: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 3: screen->caps.context_priority_mask = 2147549699u",
    "seed 3: screen->caps.constbuf0_flags = 2147549700u",
    "seed 3: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 3: screen->caps.max_gs_invocations = 2147549702u",
    "seed 3: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 3: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 3: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 3: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 3: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 3: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 3: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 3: screen->caps.max_varyings = 2147549710u",
    "seed 3: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 3: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 3: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 3: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 3: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 3: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 3: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 3: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 3: screen->caps.dmabuf = 2147549719u",
    "seed 3: screen->caps.clip_planes = 2147549720u",
    "seed 3: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 3: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 3: screen->caps.glsl_zero_init = 2147549723u",
    "seed 3: screen->caps.max_texture_mb = 2147549724u",
    "seed 3: screen->caps.supported_prim_modes = 2147549725u",
    "seed 3: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 3: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 3: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 3: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 3: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 3: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 3: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 3: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 3: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 3: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 3: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 3: screen->caps.multiview = 2147549737u",
    "seed 3: screen->caps.max_label_length = 2147549738u",
    "seed 3: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 3: screen->caps.map_client_pointer = 2147549740u",
    "seed 3: screen->caps.min_vma = 9223372041149743661ull",
    "seed 3: screen->caps.max_vma = 9223372041149743662ull",
    "seed 3: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 3: screen->caps.device_type = 2147549744u",
    "seed 3: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 3: screen->caps.endianness = 2147549746u",
    "seed 3: screen->caps.point_size_fixed = 2147549747u",
    "seed 3: screen->caps.min_line_width = 1564.25f",
    "seed 3: screen->caps.min_line_width_aa = 1565.25f",
    "seed 3: screen->caps.max_line_width = 1566.25f",
    "seed 3: screen->caps.max_line_width_aa = 1567.25f",
    "seed 3: screen->caps.line_width_granularity = 1568.25f",
    "seed 3: screen->caps.min_point_size = 1569.25f",
    "seed 3: screen->caps.min_point_size_aa = 1570.25f",
    "seed 3: screen->caps.max_point_size = 1571.25f",
    "seed 3: screen->caps.max_point_size_aa = 1572.25f",
    "seed 3: screen->caps.point_size_granularity = 1573.25f",
    "seed 3: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 3: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 3: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 3: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 3: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 3: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 3: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 3: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 3: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 3: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 3: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 3: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 3: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 3: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 3: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 3: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 3: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 3: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 3: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 3: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 3: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 3: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 3: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 3: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 3: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 3: screen->caps.mesh.mesh_prefers_compact_vertex_output = 0",
    "seed 3: screen->caps.mesh.mesh_prefers_compact_primitive_output = 1",
    "seed 3: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 3: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 3: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 3: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 3: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 3: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 3: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 3: screen->caps.mesh.pipeline_statistic_queries = 1",
    "seed 3: screen->compute_caps.address_bits = 2147549800u",
    "seed 3: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 3: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 3: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 3: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 3: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 3: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 3: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 3: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 3: screen->compute_caps.max_local_size = 2147549809u",
    "seed 3: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 3: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 3: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 3: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 3: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 3: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 3: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 4: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 4: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 4: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 4: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 4: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 4: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 4: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 4: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 4: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 4: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 4: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 4: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 4: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 4: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 4: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 4: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 4: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 4: screen->shader_caps[0].cont_supported = 0",
    "seed 4: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[0].subroutines = 1",
    "seed 4: screen->shader_caps[0].integers = 1",
    "seed 4: screen->shader_caps[0].int64_atomics = 1",
    "seed 4: screen->shader_caps[0].fp16 = 1",
    "seed 4: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[0].int16 = 0",
    "seed 4: screen->shader_caps[0].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[0].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[0].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[0].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 4: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 4: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 4: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 4: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 4: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 4: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 4: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 4: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 4: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 4: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 4: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 4: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 4: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 4: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 4: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 4: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 4: screen->shader_caps[1].cont_supported = 0",
    "seed 4: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[1].subroutines = 1",
    "seed 4: screen->shader_caps[1].integers = 1",
    "seed 4: screen->shader_caps[1].int64_atomics = 1",
    "seed 4: screen->shader_caps[1].fp16 = 1",
    "seed 4: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[1].int16 = 0",
    "seed 4: screen->shader_caps[1].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[1].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[1].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[1].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 4: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 4: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 4: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 4: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 4: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 4: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 4: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 4: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 4: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 4: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 4: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 4: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 4: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 4: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 4: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 4: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 4: screen->shader_caps[2].cont_supported = 0",
    "seed 4: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[2].subroutines = 1",
    "seed 4: screen->shader_caps[2].integers = 1",
    "seed 4: screen->shader_caps[2].int64_atomics = 1",
    "seed 4: screen->shader_caps[2].fp16 = 1",
    "seed 4: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[2].int16 = 0",
    "seed 4: screen->shader_caps[2].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[2].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[2].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[2].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 4: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 4: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 4: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 4: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 4: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 4: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 4: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 4: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 4: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 4: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 4: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 4: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 4: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 4: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 4: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 4: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 4: screen->shader_caps[3].cont_supported = 0",
    "seed 4: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[3].subroutines = 1",
    "seed 4: screen->shader_caps[3].integers = 1",
    "seed 4: screen->shader_caps[3].int64_atomics = 1",
    "seed 4: screen->shader_caps[3].fp16 = 1",
    "seed 4: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[3].int16 = 0",
    "seed 4: screen->shader_caps[3].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[3].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[3].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[3].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 4: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 4: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 4: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 4: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 4: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 4: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 4: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 4: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 4: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 4: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 4: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 4: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 4: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 4: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 4: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 4: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 4: screen->shader_caps[4].cont_supported = 0",
    "seed 4: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[4].subroutines = 1",
    "seed 4: screen->shader_caps[4].integers = 1",
    "seed 4: screen->shader_caps[4].int64_atomics = 1",
    "seed 4: screen->shader_caps[4].fp16 = 1",
    "seed 4: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[4].int16 = 0",
    "seed 4: screen->shader_caps[4].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[4].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[4].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[4].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 4: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 4: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 4: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 4: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 4: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 4: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 4: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 4: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 4: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 4: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 4: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 4: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 4: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 4: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 4: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 4: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 4: screen->shader_caps[5].cont_supported = 0",
    "seed 4: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[5].subroutines = 1",
    "seed 4: screen->shader_caps[5].integers = 1",
    "seed 4: screen->shader_caps[5].int64_atomics = 1",
    "seed 4: screen->shader_caps[5].fp16 = 1",
    "seed 4: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[5].int16 = 0",
    "seed 4: screen->shader_caps[5].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[5].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[5].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[5].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 4: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 4: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 4: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 4: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 4: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 4: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 4: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 4: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 4: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 4: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 4: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 4: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 4: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 4: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 4: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 4: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 4: screen->shader_caps[6].cont_supported = 0",
    "seed 4: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[6].subroutines = 1",
    "seed 4: screen->shader_caps[6].integers = 1",
    "seed 4: screen->shader_caps[6].int64_atomics = 1",
    "seed 4: screen->shader_caps[6].fp16 = 1",
    "seed 4: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[6].int16 = 0",
    "seed 4: screen->shader_caps[6].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[6].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[6].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[6].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 4: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 4: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 4: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 4: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 4: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 4: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 4: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 4: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 4: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 4: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 4: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 4: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 4: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 4: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 4: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 4: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 4: screen->shader_caps[7].cont_supported = 0",
    "seed 4: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 4: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 4: screen->shader_caps[7].subroutines = 1",
    "seed 4: screen->shader_caps[7].integers = 1",
    "seed 4: screen->shader_caps[7].int64_atomics = 1",
    "seed 4: screen->shader_caps[7].fp16 = 1",
    "seed 4: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 4: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 4: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 4: screen->shader_caps[7].int16 = 0",
    "seed 4: screen->shader_caps[7].glsl_16bit_consts = 1",
    "seed 4: screen->shader_caps[7].glsl_16bit_load_dst = 1",
    "seed 4: screen->shader_caps[7].tgsi_sqrt_supported = 1",
    "seed 4: screen->shader_caps[7].tgsi_any_inout_decl_range = 1",
    "seed 4: screen->caps.graphics = 0",
    "seed 4: screen->caps.npot_textures = 0",
    "seed 4: screen->caps.anisotropic_filter = 0",
    "seed 4: screen->caps.occlusion_query = 1",
    "seed 4: screen->caps.query_time_elapsed = 1",
    "seed 4: screen->caps.texture_shadow_map = 1",
    "seed 4: screen->caps.texture_swizzle = 1",
    "seed 4: screen->caps.texture_mirror_clamp = 0",
    "seed 4: screen->caps.blend_equation_separate = 0",
    "seed 4: screen->caps.primitive_restart = 0",
    "seed 4: screen->caps.primitive_restart_fixed_index = 0",
    "seed 4: screen->caps.indep_blend_enable = 1",
    "seed 4: screen->caps.indep_blend_func = 1",
    "seed 4: screen->caps.fs_coord_origin_upper_left = 1",
    "seed 4: screen->caps.fs_coord_origin_lower_left = 1",
    "seed 4: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 4: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 4: screen->caps.depth_clip_disable = 0",
    "seed 4: screen->caps.depth_clip_disable_separate = 0",
    "seed 4: screen->caps.depth_clamp_enable = 1",
    "seed 4: screen->caps.shader_stencil_export = 1",
    "seed 4: screen->caps.vs_instanceid = 1",
    "seed 4: screen->caps.vertex_element_instance_divisor = 1",
    "seed 4: screen->caps.fragment_color_clamped = 0",
    "seed 4: screen->caps.mixed_colorbuffer_formats = 0",
    "seed 4: screen->caps.seamless_cube_map = 0",
    "seed 4: screen->caps.seamless_cube_map_per_texture = 0",
    "seed 4: screen->caps.conditional_render = 1",
    "seed 4: screen->caps.texture_barrier = 1",
    "seed 4: screen->caps.stream_output_pause_resume = 1",
    "seed 4: screen->caps.tgsi_can_compact_constants = 1",
    "seed 4: screen->caps.vertex_color_unclamped = 0",
    "seed 4: screen->caps.vertex_color_clamped = 0",
    "seed 4: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 4: screen->caps.compute = 0",
    "seed 4: screen->caps.start_instance = 1",
    "seed 4: screen->caps.query_timestamp = 1",
    "seed 4: screen->caps.texture_multisample = 1",
    "seed 4: screen->caps.cube_map_array = 1",
    "seed 4: screen->caps.texture_buffer_objects = 0",
    "seed 4: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 4: screen->caps.tgsi_texcoord = 0",
    "seed 4: screen->caps.query_pipeline_statistics = 0",
    "seed 4: screen->caps.mixed_framebuffer_sizes = 1",
    "seed 4: screen->caps.vs_layer_viewport = 1",
    "seed 4: screen->caps.texture_gather_sm5 = 1",
    "seed 4: screen->caps.fake_sw_msaa = 1",
    "seed 4: screen->caps.texture_query_lod = 0",
    "seed 4: screen->caps.sample_shading = 0",
    "seed 4: screen->caps.texture_gather_offsets = 0",
    "seed 4: screen->caps.vs_window_space_position = 0",
    "seed 4: screen->caps.draw_indirect = 1",
    "seed 4: screen->caps.fs_fine_derivative = 1",
    "seed 4: screen->caps.uma = 1",
    "seed 4: screen->caps.conditional_render_inverted = 1",
    "seed 4: screen->caps.sampler_view_target = 0",
    "seed 4: screen->caps.clip_halfz = 0",
    "seed 4: screen->caps.polygon_offset_clamp = 0",
    "seed 4: screen->caps.multisample_z_resolve = 0",
    "seed 4: screen->caps.resource_from_user_memory = 1",
    "seed 4: screen->caps.resource_from_user_memory_compute_only = 1",
    "seed 4: screen->caps.device_reset_status_query = 1",
    "seed 4: screen->caps.texture_float_linear = 1",
    "seed 4: screen->caps.texture_half_float_linear = 0",
    "seed 4: screen->caps.depth_bounds_test = 0",
    "seed 4: screen->caps.native_fp32_depth = 0",
    "seed 4: screen->caps.texture_query_samples = 0",
    "seed 4: screen->caps.force_persample_interp = 1",
    "seed 4: screen->caps.shareable_shaders = 1",
    "seed 4: screen->caps.copy_between_compressed_and_plain_formats = 1",
    "seed 4: screen->caps.clear_scissored = 1",
    "seed 4: screen->caps.clear_masked = 0",
    "seed 4: screen->caps.draw_parameters = 0",
    "seed 4: screen->caps.shader_pack_half_float = 0",
    "seed 4: screen->caps.multi_draw_indirect = 0",
    "seed 4: screen->caps.multi_draw_indirect_params = 1",
    "seed 4: screen->caps.multi_draw_indirect_partial_stride = 1",
    "seed 4: screen->caps.fs_position_is_sysval = 1",
    "seed 4: screen->caps.fs_point_is_sysval = 1",
    "seed 4: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 4: screen->caps.invalidate_buffer = 0",
    "seed 4: screen->caps.generate_mipmap = 0",
    "seed 4: screen->caps.string_marker = 0",
    "seed 4: screen->caps.surface_no_compress = 1",
    "seed 4: screen->caps.surface_reinterpret_blocks = 1",
    "seed 4: screen->caps.compressed_surface_reinterpret_blocks_layered = 1",
    "seed 4: screen->caps.query_buffer_object = 1",
    "seed 4: screen->caps.query_memory_info = 0",
    "seed 4: screen->caps.framebuffer_no_attachment = 0",
    "seed 4: screen->caps.robust_buffer_access_behavior = 0",
    "seed 4: screen->caps.cull_distance = 0",
    "seed 4: screen->caps.shader_group_vote = 1",
    "seed 4: screen->caps.shader_array_components = 1",
    "seed 4: screen->caps.stream_output_interleave_buffers = 1",
    "seed 4: screen->caps.native_fence_fd = 1",
    "seed 4: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 4: screen->caps.legacy_math_rules = 0",
    "seed 4: screen->caps.fp16 = 0",
    "seed 4: screen->caps.doubles = 0",
    "seed 4: screen->caps.int64 = 1",
    "seed 4: screen->caps.shader_clock = 1",
    "seed 4: screen->caps.shader_realtime_clock = 1",
    "seed 4: screen->caps.polygon_mode_fill_rectangle = 1",
    "seed 4: screen->caps.shader_ballot = 0",
    "seed 4: screen->caps.tes_layer_viewport = 0",
    "seed 4: screen->caps.can_bind_const_buffer_as_vertex = 0",
    "seed 4: screen->caps.allow_mapped_buffers_during_execution = 0",
    "seed 4: screen->caps.post_depth_coverage = 1",
    "seed 4: screen->caps.bindless_texture = 1",
    "seed 4: screen->caps.nir_samplers_as_deref = 1",
    "seed 4: screen->caps.query_so_overflow = 1",
    "seed 4: screen->caps.memobj = 0",
    "seed 4: screen->caps.load_constbuf = 0",
    "seed 4: screen->caps.tile_raster_order = 0",
    "seed 4: screen->caps.signed_vertex_buffer_offset = 0",
    "seed 4: screen->caps.fence_signal = 1",
    "seed 4: screen->caps.packed_uniforms = 1",
    "seed 4: screen->caps.conservative_raster_post_snap_triangles = 1",
    "seed 4: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 4: screen->caps.conservative_raster_pre_snap_triangles = 0",
    "seed 4: screen->caps.conservative_raster_pre_snap_points_lines = 0",
    "seed 4: screen->caps.conservative_raster_post_depth_coverage = 0",
    "seed 4: screen->caps.conservative_raster_inner_coverage = 0",
    "seed 4: screen->caps.programmable_sample_locations = 1",
    "seed 4: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 4: screen->caps.surface_sample_count = 1",
    "seed 4: screen->caps.image_atomic_float_add = 1",
    "seed 4: screen->caps.query_pipeline_statistics_single = 0",
    "seed 4: screen->caps.dest_surface_srgb_control = 0",
    "seed 4: screen->caps.compute_grid_info_last_block = 0",
    "seed 4: screen->caps.compute_shader_derivatives = 0",
    "seed 4: screen->caps.image_load_formatted = 1",
    "seed 4: screen->caps.image_store_formatted = 1",
    "seed 4: screen->caps.throttle = 1",
    "seed 4: screen->caps.cl_gl_sharing = 1",
    "seed 4: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 4: screen->caps.fragment_shader_interlock = 0",
    "seed 4: screen->caps.fbfetch_coherent = 0",
    "seed 4: screen->caps.atomic_float_minmax = 0",
    "seed 4: screen->caps.fragment_shader_texture_lod = 1",
    "seed 4: screen->caps.fragment_shader_derivatives = 1",
    "seed 4: screen->caps.fragment_shader_depth = 1",
    "seed 4: screen->caps.texture_shadow_lod = 1",
    "seed 4: screen->caps.shader_samples_identical = 0",
    "seed 4: screen->caps.image_atomic_inc_wrap = 0",
    "seed 4: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 4: screen->caps.gl_spirv = 0",
    "seed 4: screen->caps.gl_spirv_variable_pointers = 1",
    "seed 4: screen->caps.demote_to_helper_invocation = 1",
    "seed 4: screen->caps.tgsi_tg4_component_in_swizzle = 1",
    "seed 4: screen->caps.flatshade = 1",
    "seed 4: screen->caps.alpha_test = 0",
    "seed 4: screen->caps.two_sided_color = 0",
    "seed 4: screen->caps.opencl_integer_functions = 0",
    "seed 4: screen->caps.integer_multiply_32x16 = 0",
    "seed 4: screen->caps.frontend_noop = 1",
    "seed 4: screen->caps.nir_images_as_deref = 1",
    "seed 4: screen->caps.packed_stream_output = 1",
    "seed 4: screen->caps.viewport_transform_lowered = 1",
    "seed 4: screen->caps.psiz_clamped = 0",
    "seed 4: screen->caps.viewport_swizzle = 0",
    "seed 4: screen->caps.system_svm = 0",
    "seed 4: screen->caps.viewport_mask = 0",
    "seed 4: screen->caps.alpha_to_coverage_dither_control = 1",
    "seed 4: screen->caps.map_unsynchronized_thread_safe = 1",
    "seed 4: screen->caps.nir_atomics_as_deref = 1",
    "seed 4: screen->caps.no_clip_on_copy_tex = 1",
    "seed 4: screen->caps.shader_atomic_int64 = 0",
    "seed 4: screen->caps.device_protected_surface = 0",
    "seed 4: screen->caps.prefer_real_buffer_in_constbuf0 = 0",
    "seed 4: screen->caps.gl_clamp = 0",
    "seed 4: screen->caps.texrect = 1",
    "seed 4: screen->caps.sampler_reduction_minmax = 1",
    "seed 4: screen->caps.sampler_reduction_minmax_arb = 1",
    "seed 4: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 4: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 4: screen->caps.prefer_back_buffer_reuse = 0",
    "seed 4: screen->caps.draw_vertex_state = 0",
    "seed 4: screen->caps.prefer_pot_aligned_varyings = 0",
    "seed 4: screen->caps.sparse_texture_full_array_cube_mipmaps = 1",
    "seed 4: screen->caps.query_sparse_texture_residency = 1",
    "seed 4: screen->caps.clamp_sparse_texture_lod = 1",
    "seed 4: screen->caps.allow_draw_out_of_order = 1",
    "seed 4: screen->caps.hardware_gl_select = 0",
    "seed 4: screen->caps.dithering = 0",
    "seed 4: screen->caps.fbfetch_zs = 0",
    "seed 4: screen->caps.timeline_semaphore_import = 0",
    "seed 4: screen->caps.device_protected_context = 1",
    "seed 4: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 4: screen->caps.null_textures = 1",
    "seed 4: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 4: screen->caps.validate_all_dirty_states = 0",
    "seed 4: screen->caps.has_const_bw = 0",
    "seed 4: screen->caps.performance_monitor = 0",
    "seed 4: screen->caps.texture_sampler_independent = 0",
    "seed 4: screen->caps.astc_decode_mode = 1",
    "seed 4: screen->caps.shader_subgroup_quad_all_stages = 1",
    "seed 4: screen->caps.call_finalize_nir_in_linker = 1",
    "seed 4: screen->caps.mesh_shader = 1",
    "seed 4: screen->caps.representative_fragment_test = 0",
    "seed 4: screen->caps.prefer_persp = 0",
    "seed 4: screen->caps.blit_3d = 0",
    "seed 4: screen->caps.glsl_bindless_handles_are_32bit = 0",
    "seed 4: screen->caps.polygon_stipple = 1",
    "seed 4: screen->caps.disable_custom_border_color_caching = 1",
    "seed 4: screen->caps.needs_split_planar_samplers = 1",
    "seed 4: screen->caps.accelerated = -66001",
    "seed 4: screen->caps.min_texel_offset = -66002",
    "seed 4: screen->caps.max_texel_offset = -66003",
    "seed 4: screen->caps.min_texture_gather_offset = -66004",
    "seed 4: screen->caps.max_texture_gather_offset = -66005",
    "seed 4: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 4: screen->caps.max_render_targets = 2147549655u",
    "seed 4: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 4: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 4: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 4: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 4: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 4: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 4: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 4: screen->caps.glsl_feature_level = 2147549663u",
    "seed 4: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 4: screen->caps.essl_feature_level = 2147549665u",
    "seed 4: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 4: screen->caps.timer_resolution = 2147549667u",
    "seed 4: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 4: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 4: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 4: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 4: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 4: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 4: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 4: screen->caps.max_viewports = 2147549675u",
    "seed 4: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 4: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 4: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 4: screen->caps.max_vertex_streams = 2147549679u",
    "seed 4: screen->caps.vendor_id = 2147549680u",
    "seed 4: screen->caps.device_id = 2147549681u",
    "seed 4: screen->caps.video_memory = 2147549682u",
    "seed 4: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 4: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 4: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 4: screen->caps.pci_group = 2147549686u",
    "seed 4: screen->caps.pci_bus = 2147549687u",
    "seed 4: screen->caps.pci_device = 2147549688u",
    "seed 4: screen->caps.pci_function = 2147549689u",
    "seed 4: screen->caps.max_window_rectangles = 2147549690u",
    "seed 4: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 4: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 4: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 4: screen->caps.fbfetch = 2147549694u",
    "seed 4: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 4: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 4: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 4: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 4: screen->caps.context_priority_mask = 2147549699u",
    "seed 4: screen->caps.constbuf0_flags = 2147549700u",
    "seed 4: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 4: screen->caps.max_gs_invocations = 2147549702u",
    "seed 4: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 4: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 4: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 4: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 4: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 4: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 4: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 4: screen->caps.max_varyings = 2147549710u",
    "seed 4: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 4: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 4: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 4: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 4: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 4: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 4: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 4: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 4: screen->caps.dmabuf = 2147549719u",
    "seed 4: screen->caps.clip_planes = 2147549720u",
    "seed 4: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 4: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 4: screen->caps.glsl_zero_init = 2147549723u",
    "seed 4: screen->caps.max_texture_mb = 2147549724u",
    "seed 4: screen->caps.supported_prim_modes = 2147549725u",
    "seed 4: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 4: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 4: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 4: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 4: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 4: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 4: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 4: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 4: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 4: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 4: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 4: screen->caps.multiview = 2147549737u",
    "seed 4: screen->caps.max_label_length = 2147549738u",
    "seed 4: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 4: screen->caps.map_client_pointer = 2147549740u",
    "seed 4: screen->caps.min_vma = 9223372041149743661ull",
    "seed 4: screen->caps.max_vma = 9223372041149743662ull",
    "seed 4: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 4: screen->caps.device_type = 2147549744u",
    "seed 4: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 4: screen->caps.endianness = 2147549746u",
    "seed 4: screen->caps.point_size_fixed = 2147549747u",
    "seed 4: screen->caps.min_line_width = 1564.25f",
    "seed 4: screen->caps.min_line_width_aa = 1565.25f",
    "seed 4: screen->caps.max_line_width = 1566.25f",
    "seed 4: screen->caps.max_line_width_aa = 1567.25f",
    "seed 4: screen->caps.line_width_granularity = 1568.25f",
    "seed 4: screen->caps.min_point_size = 1569.25f",
    "seed 4: screen->caps.min_point_size_aa = 1570.25f",
    "seed 4: screen->caps.max_point_size = 1571.25f",
    "seed 4: screen->caps.max_point_size_aa = 1572.25f",
    "seed 4: screen->caps.point_size_granularity = 1573.25f",
    "seed 4: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 4: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 4: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 4: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 4: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 4: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 4: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 4: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 4: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 4: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 4: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 4: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 4: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 4: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 4: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 4: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 4: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 4: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 4: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 4: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 4: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 4: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 4: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 4: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 4: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 4: screen->caps.mesh.mesh_prefers_compact_vertex_output = 0",
    "seed 4: screen->caps.mesh.mesh_prefers_compact_primitive_output = 0",
    "seed 4: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 4: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 4: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 4: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 4: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 4: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 4: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 4: screen->caps.mesh.pipeline_statistic_queries = 0",
    "seed 4: screen->compute_caps.address_bits = 2147549800u",
    "seed 4: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 4: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 4: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 4: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 4: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 4: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 4: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 4: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 4: screen->compute_caps.max_local_size = 2147549809u",
    "seed 4: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 4: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 4: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 4: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 4: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 4: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 4: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 5: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 5: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 5: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 5: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 5: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 5: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 5: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 5: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 5: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 5: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 5: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 5: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 5: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 5: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 5: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 5: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 5: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 5: screen->shader_caps[0].cont_supported = 0",
    "seed 5: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[0].subroutines = 0",
    "seed 5: screen->shader_caps[0].integers = 0",
    "seed 5: screen->shader_caps[0].int64_atomics = 0",
    "seed 5: screen->shader_caps[0].fp16 = 0",
    "seed 5: screen->shader_caps[0].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[0].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[0].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[0].int16 = 1",
    "seed 5: screen->shader_caps[0].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[0].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[0].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[0].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 5: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 5: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 5: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 5: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 5: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 5: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 5: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 5: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 5: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 5: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 5: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 5: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 5: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 5: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 5: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 5: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 5: screen->shader_caps[1].cont_supported = 0",
    "seed 5: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[1].subroutines = 0",
    "seed 5: screen->shader_caps[1].integers = 0",
    "seed 5: screen->shader_caps[1].int64_atomics = 0",
    "seed 5: screen->shader_caps[1].fp16 = 0",
    "seed 5: screen->shader_caps[1].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[1].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[1].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[1].int16 = 1",
    "seed 5: screen->shader_caps[1].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[1].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[1].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[1].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 5: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 5: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 5: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 5: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 5: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 5: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 5: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 5: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 5: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 5: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 5: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 5: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 5: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 5: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 5: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 5: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 5: screen->shader_caps[2].cont_supported = 0",
    "seed 5: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[2].subroutines = 0",
    "seed 5: screen->shader_caps[2].integers = 0",
    "seed 5: screen->shader_caps[2].int64_atomics = 0",
    "seed 5: screen->shader_caps[2].fp16 = 0",
    "seed 5: screen->shader_caps[2].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[2].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[2].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[2].int16 = 1",
    "seed 5: screen->shader_caps[2].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[2].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[2].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[2].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 5: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 5: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 5: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 5: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 5: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 5: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 5: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 5: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 5: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 5: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 5: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 5: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 5: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 5: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 5: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 5: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 5: screen->shader_caps[3].cont_supported = 0",
    "seed 5: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[3].subroutines = 0",
    "seed 5: screen->shader_caps[3].integers = 0",
    "seed 5: screen->shader_caps[3].int64_atomics = 0",
    "seed 5: screen->shader_caps[3].fp16 = 0",
    "seed 5: screen->shader_caps[3].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[3].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[3].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[3].int16 = 1",
    "seed 5: screen->shader_caps[3].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[3].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[3].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[3].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 5: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 5: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 5: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 5: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 5: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 5: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 5: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 5: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 5: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 5: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 5: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 5: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 5: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 5: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 5: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 5: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 5: screen->shader_caps[4].cont_supported = 0",
    "seed 5: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[4].subroutines = 0",
    "seed 5: screen->shader_caps[4].integers = 0",
    "seed 5: screen->shader_caps[4].int64_atomics = 0",
    "seed 5: screen->shader_caps[4].fp16 = 0",
    "seed 5: screen->shader_caps[4].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[4].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[4].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[4].int16 = 1",
    "seed 5: screen->shader_caps[4].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[4].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[4].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[4].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 5: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 5: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 5: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 5: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 5: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 5: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 5: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 5: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 5: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 5: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 5: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 5: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 5: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 5: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 5: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 5: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 5: screen->shader_caps[5].cont_supported = 0",
    "seed 5: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[5].subroutines = 0",
    "seed 5: screen->shader_caps[5].integers = 0",
    "seed 5: screen->shader_caps[5].int64_atomics = 0",
    "seed 5: screen->shader_caps[5].fp16 = 0",
    "seed 5: screen->shader_caps[5].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[5].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[5].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[5].int16 = 1",
    "seed 5: screen->shader_caps[5].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[5].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[5].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[5].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 5: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 5: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 5: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 5: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 5: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 5: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 5: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 5: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 5: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 5: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 5: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 5: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 5: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 5: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 5: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 5: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 5: screen->shader_caps[6].cont_supported = 0",
    "seed 5: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[6].subroutines = 0",
    "seed 5: screen->shader_caps[6].integers = 0",
    "seed 5: screen->shader_caps[6].int64_atomics = 0",
    "seed 5: screen->shader_caps[6].fp16 = 0",
    "seed 5: screen->shader_caps[6].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[6].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[6].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[6].int16 = 1",
    "seed 5: screen->shader_caps[6].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[6].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[6].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[6].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 5: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 5: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 5: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 5: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 5: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 5: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 5: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 5: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 5: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 5: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 5: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 5: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 5: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 5: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 5: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 5: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 5: screen->shader_caps[7].cont_supported = 0",
    "seed 5: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 5: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 5: screen->shader_caps[7].subroutines = 0",
    "seed 5: screen->shader_caps[7].integers = 0",
    "seed 5: screen->shader_caps[7].int64_atomics = 0",
    "seed 5: screen->shader_caps[7].fp16 = 0",
    "seed 5: screen->shader_caps[7].fp16_derivatives = 1",
    "seed 5: screen->shader_caps[7].fp16_const_buffers = 1",
    "seed 5: screen->shader_caps[7].fp16_no_denorms = 1",
    "seed 5: screen->shader_caps[7].int16 = 1",
    "seed 5: screen->shader_caps[7].glsl_16bit_consts = 1",
    "seed 5: screen->shader_caps[7].glsl_16bit_load_dst = 1",
    "seed 5: screen->shader_caps[7].tgsi_sqrt_supported = 1",
    "seed 5: screen->shader_caps[7].tgsi_any_inout_decl_range = 1",
    "seed 5: screen->caps.graphics = 0",
    "seed 5: screen->caps.npot_textures = 0",
    "seed 5: screen->caps.anisotropic_filter = 0",
    "seed 5: screen->caps.occlusion_query = 0",
    "seed 5: screen->caps.query_time_elapsed = 0",
    "seed 5: screen->caps.texture_shadow_map = 0",
    "seed 5: screen->caps.texture_swizzle = 0",
    "seed 5: screen->caps.texture_mirror_clamp = 1",
    "seed 5: screen->caps.blend_equation_separate = 1",
    "seed 5: screen->caps.primitive_restart = 1",
    "seed 5: screen->caps.primitive_restart_fixed_index = 1",
    "seed 5: screen->caps.indep_blend_enable = 1",
    "seed 5: screen->caps.indep_blend_func = 1",
    "seed 5: screen->caps.fs_coord_origin_upper_left = 1",
    "seed 5: screen->caps.fs_coord_origin_lower_left = 1",
    "seed 5: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 5: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 5: screen->caps.depth_clip_disable = 0",
    "seed 5: screen->caps.depth_clip_disable_separate = 0",
    "seed 5: screen->caps.depth_clamp_enable = 0",
    "seed 5: screen->caps.shader_stencil_export = 0",
    "seed 5: screen->caps.vs_instanceid = 0",
    "seed 5: screen->caps.vertex_element_instance_divisor = 0",
    "seed 5: screen->caps.fragment_color_clamped = 1",
    "seed 5: screen->caps.mixed_colorbuffer_formats = 1",
    "seed 5: screen->caps.seamless_cube_map = 1",
    "seed 5: screen->caps.seamless_cube_map_per_texture = 1",
    "seed 5: screen->caps.conditional_render = 1",
    "seed 5: screen->caps.texture_barrier = 1",
    "seed 5: screen->caps.stream_output_pause_resume = 1",
    "seed 5: screen->caps.tgsi_can_compact_constants = 1",
    "seed 5: screen->caps.vertex_color_unclamped = 0",
    "seed 5: screen->caps.vertex_color_clamped = 0",
    "seed 5: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 5: screen->caps.compute = 0",
    "seed 5: screen->caps.start_instance = 0",
    "seed 5: screen->caps.query_timestamp = 0",
    "seed 5: screen->caps.texture_multisample = 0",
    "seed 5: screen->caps.cube_map_array = 0",
    "seed 5: screen->caps.texture_buffer_objects = 1",
    "seed 5: screen->caps.buffer_sampler_view_rgba_only = 1",
    "seed 5: screen->caps.tgsi_texcoord = 1",
    "seed 5: screen->caps.query_pipeline_statistics = 1",
    "seed 5: screen->caps.mixed_framebuffer_sizes = 1",
    "seed 5: screen->caps.vs_layer_viewport = 1",
    "seed 5: screen->caps.texture_gather_sm5 = 1",
    "seed 5: screen->caps.fake_sw_msaa = 1",
    "seed 5: screen->caps.texture_query_lod = 0",
    "seed 5: screen->caps.sample_shading = 0",
    "seed 5: screen->caps.texture_gather_offsets = 0",
    "seed 5: screen->caps.vs_window_space_position = 0",
    "seed 5: screen->caps.draw_indirect = 0",
    "seed 5: screen->caps.fs_fine_derivative = 0",
    "seed 5: screen->caps.uma = 0",
    "seed 5: screen->caps.conditional_render_inverted = 0",
    "seed 5: screen->caps.sampler_view_target = 1",
    "seed 5: screen->caps.clip_halfz = 1",
    "seed 5: screen->caps.polygon_offset_clamp = 1",
    "seed 5: screen->caps.multisample_z_resolve = 1",
    "seed 5: screen->caps.resource_from_user_memory = 1",
    "seed 5: screen->caps.resource_from_user_memory_compute_only = 1",
    "seed 5: screen->caps.device_reset_status_query = 1",
    "seed 5: screen->caps.texture_float_linear = 1",
    "seed 5: screen->caps.texture_half_float_linear = 0",
    "seed 5: screen->caps.depth_bounds_test = 0",
    "seed 5: screen->caps.native_fp32_depth = 0",
    "seed 5: screen->caps.texture_query_samples = 0",
    "seed 5: screen->caps.force_persample_interp = 0",
    "seed 5: screen->caps.shareable_shaders = 0",
    "seed 5: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 5: screen->caps.clear_scissored = 0",
    "seed 5: screen->caps.clear_masked = 1",
    "seed 5: screen->caps.draw_parameters = 1",
    "seed 5: screen->caps.shader_pack_half_float = 1",
    "seed 5: screen->caps.multi_draw_indirect = 1",
    "seed 5: screen->caps.multi_draw_indirect_params = 1",
    "seed 5: screen->caps.multi_draw_indirect_partial_stride = 1",
    "seed 5: screen->caps.fs_position_is_sysval = 1",
    "seed 5: screen->caps.fs_point_is_sysval = 1",
    "seed 5: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 5: screen->caps.invalidate_buffer = 0",
    "seed 5: screen->caps.generate_mipmap = 0",
    "seed 5: screen->caps.string_marker = 0",
    "seed 5: screen->caps.surface_no_compress = 0",
    "seed 5: screen->caps.surface_reinterpret_blocks = 0",
    "seed 5: screen->caps.compressed_surface_reinterpret_blocks_layered = 0",
    "seed 5: screen->caps.query_buffer_object = 0",
    "seed 5: screen->caps.query_memory_info = 1",
    "seed 5: screen->caps.framebuffer_no_attachment = 1",
    "seed 5: screen->caps.robust_buffer_access_behavior = 1",
    "seed 5: screen->caps.cull_distance = 1",
    "seed 5: screen->caps.shader_group_vote = 1",
    "seed 5: screen->caps.shader_array_components = 1",
    "seed 5: screen->caps.stream_output_interleave_buffers = 1",
    "seed 5: screen->caps.native_fence_fd = 1",
    "seed 5: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 5: screen->caps.legacy_math_rules = 0",
    "seed 5: screen->caps.fp16 = 0",
    "seed 5: screen->caps.doubles = 0",
    "seed 5: screen->caps.int64 = 0",
    "seed 5: screen->caps.shader_clock = 0",
    "seed 5: screen->caps.shader_realtime_clock = 0",
    "seed 5: screen->caps.polygon_mode_fill_rectangle = 0",
    "seed 5: screen->caps.shader_ballot = 1",
    "seed 5: screen->caps.tes_layer_viewport = 1",
    "seed 5: screen->caps.can_bind_const_buffer_as_vertex = 1",
    "seed 5: screen->caps.allow_mapped_buffers_during_execution = 1",
    "seed 5: screen->caps.post_depth_coverage = 1",
    "seed 5: screen->caps.bindless_texture = 1",
    "seed 5: screen->caps.nir_samplers_as_deref = 1",
    "seed 5: screen->caps.query_so_overflow = 1",
    "seed 5: screen->caps.memobj = 0",
    "seed 5: screen->caps.load_constbuf = 0",
    "seed 5: screen->caps.tile_raster_order = 0",
    "seed 5: screen->caps.signed_vertex_buffer_offset = 0",
    "seed 5: screen->caps.fence_signal = 0",
    "seed 5: screen->caps.packed_uniforms = 0",
    "seed 5: screen->caps.conservative_raster_post_snap_triangles = 0",
    "seed 5: screen->caps.conservative_raster_post_snap_points_lines = 0",
    "seed 5: screen->caps.conservative_raster_pre_snap_triangles = 1",
    "seed 5: screen->caps.conservative_raster_pre_snap_points_lines = 1",
    "seed 5: screen->caps.conservative_raster_post_depth_coverage = 1",
    "seed 5: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 5: screen->caps.programmable_sample_locations = 1",
    "seed 5: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 5: screen->caps.surface_sample_count = 1",
    "seed 5: screen->caps.image_atomic_float_add = 1",
    "seed 5: screen->caps.query_pipeline_statistics_single = 0",
    "seed 5: screen->caps.dest_surface_srgb_control = 0",
    "seed 5: screen->caps.compute_grid_info_last_block = 0",
    "seed 5: screen->caps.compute_shader_derivatives = 0",
    "seed 5: screen->caps.image_load_formatted = 0",
    "seed 5: screen->caps.image_store_formatted = 0",
    "seed 5: screen->caps.throttle = 0",
    "seed 5: screen->caps.cl_gl_sharing = 0",
    "seed 5: screen->caps.prefer_compute_for_multimedia = 1",
    "seed 5: screen->caps.fragment_shader_interlock = 1",
    "seed 5: screen->caps.fbfetch_coherent = 1",
    "seed 5: screen->caps.atomic_float_minmax = 1",
    "seed 5: screen->caps.fragment_shader_texture_lod = 1",
    "seed 5: screen->caps.fragment_shader_derivatives = 1",
    "seed 5: screen->caps.fragment_shader_depth = 1",
    "seed 5: screen->caps.texture_shadow_lod = 1",
    "seed 5: screen->caps.shader_samples_identical = 0",
    "seed 5: screen->caps.image_atomic_inc_wrap = 0",
    "seed 5: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 5: screen->caps.gl_spirv = 0",
    "seed 5: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 5: screen->caps.demote_to_helper_invocation = 0",
    "seed 5: screen->caps.tgsi_tg4_component_in_swizzle = 0",
    "seed 5: screen->caps.flatshade = 0",
    "seed 5: screen->caps.alpha_test = 1",
    "seed 5: screen->caps.two_sided_color = 1",
    "seed 5: screen->caps.opencl_integer_functions = 1",
    "seed 5: screen->caps.integer_multiply_32x16 = 1",
    "seed 5: screen->caps.frontend_noop = 1",
    "seed 5: screen->caps.nir_images_as_deref = 1",
    "seed 5: screen->caps.packed_stream_output = 1",
    "seed 5: screen->caps.viewport_transform_lowered = 1",
    "seed 5: screen->caps.psiz_clamped = 0",
    "seed 5: screen->caps.viewport_swizzle = 0",
    "seed 5: screen->caps.system_svm = 0",
    "seed 5: screen->caps.viewport_mask = 0",
    "seed 5: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 5: screen->caps.map_unsynchronized_thread_safe = 0",
    "seed 5: screen->caps.nir_atomics_as_deref = 0",
    "seed 5: screen->caps.no_clip_on_copy_tex = 0",
    "seed 5: screen->caps.shader_atomic_int64 = 1",
    "seed 5: screen->caps.device_protected_surface = 1",
    "seed 5: screen->caps.prefer_real_buffer_in_constbuf0 = 1",
    "seed 5: screen->caps.gl_clamp = 1",
    "seed 5: screen->caps.texrect = 1",
    "seed 5: screen->caps.sampler_reduction_minmax = 1",
    "seed 5: screen->caps.sampler_reduction_minmax_arb = 1",
    "seed 5: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 5: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 5: screen->caps.prefer_back_buffer_reuse = 0",
    "seed 5: screen->caps.draw_vertex_state = 0",
    "seed 5: screen->caps.prefer_pot_aligned_varyings = 0",
    "seed 5: screen->caps.sparse_texture_full_array_cube_mipmaps = 0",
    "seed 5: screen->caps.query_sparse_texture_residency = 0",
    "seed 5: screen->caps.clamp_sparse_texture_lod = 0",
    "seed 5: screen->caps.allow_draw_out_of_order = 0",
    "seed 5: screen->caps.hardware_gl_select = 1",
    "seed 5: screen->caps.dithering = 1",
    "seed 5: screen->caps.fbfetch_zs = 1",
    "seed 5: screen->caps.timeline_semaphore_import = 1",
    "seed 5: screen->caps.device_protected_context = 1",
    "seed 5: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 5: screen->caps.null_textures = 1",
    "seed 5: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 5: screen->caps.validate_all_dirty_states = 0",
    "seed 5: screen->caps.has_const_bw = 0",
    "seed 5: screen->caps.performance_monitor = 0",
    "seed 5: screen->caps.texture_sampler_independent = 0",
    "seed 5: screen->caps.astc_decode_mode = 0",
    "seed 5: screen->caps.shader_subgroup_quad_all_stages = 0",
    "seed 5: screen->caps.call_finalize_nir_in_linker = 0",
    "seed 5: screen->caps.mesh_shader = 0",
    "seed 5: screen->caps.representative_fragment_test = 1",
    "seed 5: screen->caps.prefer_persp = 1",
    "seed 5: screen->caps.blit_3d = 1",
    "seed 5: screen->caps.glsl_bindless_handles_are_32bit = 1",
    "seed 5: screen->caps.polygon_stipple = 1",
    "seed 5: screen->caps.disable_custom_border_color_caching = 1",
    "seed 5: screen->caps.needs_split_planar_samplers = 1",
    "seed 5: screen->caps.accelerated = -66001",
    "seed 5: screen->caps.min_texel_offset = -66002",
    "seed 5: screen->caps.max_texel_offset = -66003",
    "seed 5: screen->caps.min_texture_gather_offset = -66004",
    "seed 5: screen->caps.max_texture_gather_offset = -66005",
    "seed 5: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 5: screen->caps.max_render_targets = 2147549655u",
    "seed 5: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 5: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 5: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 5: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 5: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 5: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 5: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 5: screen->caps.glsl_feature_level = 2147549663u",
    "seed 5: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 5: screen->caps.essl_feature_level = 2147549665u",
    "seed 5: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 5: screen->caps.timer_resolution = 2147549667u",
    "seed 5: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 5: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 5: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 5: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 5: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 5: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 5: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 5: screen->caps.max_viewports = 2147549675u",
    "seed 5: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 5: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 5: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 5: screen->caps.max_vertex_streams = 2147549679u",
    "seed 5: screen->caps.vendor_id = 2147549680u",
    "seed 5: screen->caps.device_id = 2147549681u",
    "seed 5: screen->caps.video_memory = 2147549682u",
    "seed 5: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 5: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 5: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 5: screen->caps.pci_group = 2147549686u",
    "seed 5: screen->caps.pci_bus = 2147549687u",
    "seed 5: screen->caps.pci_device = 2147549688u",
    "seed 5: screen->caps.pci_function = 2147549689u",
    "seed 5: screen->caps.max_window_rectangles = 2147549690u",
    "seed 5: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 5: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 5: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 5: screen->caps.fbfetch = 2147549694u",
    "seed 5: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 5: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 5: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 5: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 5: screen->caps.context_priority_mask = 2147549699u",
    "seed 5: screen->caps.constbuf0_flags = 2147549700u",
    "seed 5: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 5: screen->caps.max_gs_invocations = 2147549702u",
    "seed 5: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 5: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 5: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 5: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 5: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 5: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 5: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 5: screen->caps.max_varyings = 2147549710u",
    "seed 5: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 5: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 5: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 5: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 5: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 5: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 5: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 5: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 5: screen->caps.dmabuf = 2147549719u",
    "seed 5: screen->caps.clip_planes = 2147549720u",
    "seed 5: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 5: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 5: screen->caps.glsl_zero_init = 2147549723u",
    "seed 5: screen->caps.max_texture_mb = 2147549724u",
    "seed 5: screen->caps.supported_prim_modes = 2147549725u",
    "seed 5: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 5: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 5: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 5: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 5: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 5: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 5: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 5: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 5: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 5: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 5: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 5: screen->caps.multiview = 2147549737u",
    "seed 5: screen->caps.max_label_length = 2147549738u",
    "seed 5: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 5: screen->caps.map_client_pointer = 2147549740u",
    "seed 5: screen->caps.min_vma = 9223372041149743661ull",
    "seed 5: screen->caps.max_vma = 9223372041149743662ull",
    "seed 5: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 5: screen->caps.device_type = 2147549744u",
    "seed 5: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 5: screen->caps.endianness = 2147549746u",
    "seed 5: screen->caps.point_size_fixed = 2147549747u",
    "seed 5: screen->caps.min_line_width = 1564.25f",
    "seed 5: screen->caps.min_line_width_aa = 1565.25f",
    "seed 5: screen->caps.max_line_width = 1566.25f",
    "seed 5: screen->caps.max_line_width_aa = 1567.25f",
    "seed 5: screen->caps.line_width_granularity = 1568.25f",
    "seed 5: screen->caps.min_point_size = 1569.25f",
    "seed 5: screen->caps.min_point_size_aa = 1570.25f",
    "seed 5: screen->caps.max_point_size = 1571.25f",
    "seed 5: screen->caps.max_point_size_aa = 1572.25f",
    "seed 5: screen->caps.point_size_granularity = 1573.25f",
    "seed 5: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 5: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 5: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 5: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 5: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 5: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 5: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 5: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 5: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 5: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 5: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 5: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 5: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 5: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 5: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 5: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 5: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 5: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 5: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 5: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 5: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 5: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 5: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 5: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 5: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 5: screen->caps.mesh.mesh_prefers_compact_vertex_output = 0",
    "seed 5: screen->caps.mesh.mesh_prefers_compact_primitive_output = 0",
    "seed 5: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 5: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 5: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 5: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 5: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 5: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 5: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 5: screen->caps.mesh.pipeline_statistic_queries = 0",
    "seed 5: screen->compute_caps.address_bits = 2147549800u",
    "seed 5: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 5: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 5: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 5: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 5: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 5: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 5: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 5: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 5: screen->compute_caps.max_local_size = 2147549809u",
    "seed 5: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 5: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 5: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 5: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 5: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 5: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 5: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 6: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 6: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 6: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 6: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 6: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 6: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 6: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 6: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 6: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 6: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 6: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 6: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 6: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 6: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 6: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 6: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 6: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 6: screen->shader_caps[0].cont_supported = 0",
    "seed 6: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[0].subroutines = 0",
    "seed 6: screen->shader_caps[0].integers = 0",
    "seed 6: screen->shader_caps[0].int64_atomics = 0",
    "seed 6: screen->shader_caps[0].fp16 = 0",
    "seed 6: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[0].int16 = 0",
    "seed 6: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[0].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[0].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[0].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 6: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 6: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 6: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 6: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 6: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 6: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 6: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 6: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 6: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 6: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 6: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 6: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 6: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 6: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 6: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 6: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 6: screen->shader_caps[1].cont_supported = 0",
    "seed 6: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[1].subroutines = 0",
    "seed 6: screen->shader_caps[1].integers = 0",
    "seed 6: screen->shader_caps[1].int64_atomics = 0",
    "seed 6: screen->shader_caps[1].fp16 = 0",
    "seed 6: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[1].int16 = 0",
    "seed 6: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[1].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[1].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[1].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 6: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 6: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 6: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 6: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 6: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 6: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 6: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 6: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 6: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 6: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 6: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 6: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 6: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 6: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 6: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 6: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 6: screen->shader_caps[2].cont_supported = 0",
    "seed 6: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[2].subroutines = 0",
    "seed 6: screen->shader_caps[2].integers = 0",
    "seed 6: screen->shader_caps[2].int64_atomics = 0",
    "seed 6: screen->shader_caps[2].fp16 = 0",
    "seed 6: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[2].int16 = 0",
    "seed 6: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[2].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[2].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[2].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 6: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 6: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 6: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 6: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 6: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 6: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 6: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 6: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 6: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 6: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 6: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 6: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 6: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 6: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 6: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 6: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 6: screen->shader_caps[3].cont_supported = 0",
    "seed 6: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[3].subroutines = 0",
    "seed 6: screen->shader_caps[3].integers = 0",
    "seed 6: screen->shader_caps[3].int64_atomics = 0",
    "seed 6: screen->shader_caps[3].fp16 = 0",
    "seed 6: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[3].int16 = 0",
    "seed 6: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[3].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[3].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[3].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 6: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 6: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 6: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 6: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 6: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 6: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 6: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 6: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 6: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 6: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 6: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 6: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 6: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 6: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 6: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 6: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 6: screen->shader_caps[4].cont_supported = 0",
    "seed 6: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[4].subroutines = 0",
    "seed 6: screen->shader_caps[4].integers = 0",
    "seed 6: screen->shader_caps[4].int64_atomics = 0",
    "seed 6: screen->shader_caps[4].fp16 = 0",
    "seed 6: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[4].int16 = 0",
    "seed 6: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[4].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[4].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[4].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 6: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 6: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 6: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 6: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 6: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 6: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 6: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 6: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 6: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 6: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 6: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 6: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 6: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 6: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 6: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 6: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 6: screen->shader_caps[5].cont_supported = 0",
    "seed 6: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[5].subroutines = 0",
    "seed 6: screen->shader_caps[5].integers = 0",
    "seed 6: screen->shader_caps[5].int64_atomics = 0",
    "seed 6: screen->shader_caps[5].fp16 = 0",
    "seed 6: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[5].int16 = 0",
    "seed 6: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[5].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[5].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[5].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 6: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 6: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 6: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 6: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 6: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 6: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 6: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 6: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 6: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 6: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 6: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 6: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 6: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 6: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 6: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 6: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 6: screen->shader_caps[6].cont_supported = 0",
    "seed 6: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[6].subroutines = 0",
    "seed 6: screen->shader_caps[6].integers = 0",
    "seed 6: screen->shader_caps[6].int64_atomics = 0",
    "seed 6: screen->shader_caps[6].fp16 = 0",
    "seed 6: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[6].int16 = 0",
    "seed 6: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[6].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[6].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[6].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 6: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 6: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 6: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 6: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 6: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 6: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 6: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 6: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 6: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 6: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 6: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 6: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 6: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 6: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 6: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 6: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 6: screen->shader_caps[7].cont_supported = 0",
    "seed 6: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 6: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 6: screen->shader_caps[7].subroutines = 0",
    "seed 6: screen->shader_caps[7].integers = 0",
    "seed 6: screen->shader_caps[7].int64_atomics = 0",
    "seed 6: screen->shader_caps[7].fp16 = 0",
    "seed 6: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 6: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 6: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 6: screen->shader_caps[7].int16 = 0",
    "seed 6: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 6: screen->shader_caps[7].glsl_16bit_load_dst = 0",
    "seed 6: screen->shader_caps[7].tgsi_sqrt_supported = 0",
    "seed 6: screen->shader_caps[7].tgsi_any_inout_decl_range = 0",
    "seed 6: screen->caps.graphics = 0",
    "seed 6: screen->caps.npot_textures = 0",
    "seed 6: screen->caps.anisotropic_filter = 0",
    "seed 6: screen->caps.occlusion_query = 0",
    "seed 6: screen->caps.query_time_elapsed = 0",
    "seed 6: screen->caps.texture_shadow_map = 0",
    "seed 6: screen->caps.texture_swizzle = 0",
    "seed 6: screen->caps.texture_mirror_clamp = 0",
    "seed 6: screen->caps.blend_equation_separate = 0",
    "seed 6: screen->caps.primitive_restart = 0",
    "seed 6: screen->caps.primitive_restart_fixed_index = 0",
    "seed 6: screen->caps.indep_blend_enable = 0",
    "seed 6: screen->caps.indep_blend_func = 0",
    "seed 6: screen->caps.fs_coord_origin_upper_left = 0",
    "seed 6: screen->caps.fs_coord_origin_lower_left = 0",
    "seed 6: screen->caps.fs_coord_pixel_center_half_integer = 1",
    "seed 6: screen->caps.fs_coord_pixel_center_integer = 1",
    "seed 6: screen->caps.depth_clip_disable = 1",
    "seed 6: screen->caps.depth_clip_disable_separate = 1",
    "seed 6: screen->caps.depth_clamp_enable = 1",
    "seed 6: screen->caps.shader_stencil_export = 1",
    "seed 6: screen->caps.vs_instanceid = 1",
    "seed 6: screen->caps.vertex_element_instance_divisor = 1",
    "seed 6: screen->caps.fragment_color_clamped = 1",
    "seed 6: screen->caps.mixed_colorbuffer_formats = 1",
    "seed 6: screen->caps.seamless_cube_map = 1",
    "seed 6: screen->caps.seamless_cube_map_per_texture = 1",
    "seed 6: screen->caps.conditional_render = 1",
    "seed 6: screen->caps.texture_barrier = 1",
    "seed 6: screen->caps.stream_output_pause_resume = 1",
    "seed 6: screen->caps.tgsi_can_compact_constants = 1",
    "seed 6: screen->caps.vertex_color_unclamped = 0",
    "seed 6: screen->caps.vertex_color_clamped = 0",
    "seed 6: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 6: screen->caps.compute = 0",
    "seed 6: screen->caps.start_instance = 0",
    "seed 6: screen->caps.query_timestamp = 0",
    "seed 6: screen->caps.texture_multisample = 0",
    "seed 6: screen->caps.cube_map_array = 0",
    "seed 6: screen->caps.texture_buffer_objects = 0",
    "seed 6: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 6: screen->caps.tgsi_texcoord = 0",
    "seed 6: screen->caps.query_pipeline_statistics = 0",
    "seed 6: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 6: screen->caps.vs_layer_viewport = 0",
    "seed 6: screen->caps.texture_gather_sm5 = 0",
    "seed 6: screen->caps.fake_sw_msaa = 0",
    "seed 6: screen->caps.texture_query_lod = 1",
    "seed 6: screen->caps.sample_shading = 1",
    "seed 6: screen->caps.texture_gather_offsets = 1",
    "seed 6: screen->caps.vs_window_space_position = 1",
    "seed 6: screen->caps.draw_indirect = 1",
    "seed 6: screen->caps.fs_fine_derivative = 1",
    "seed 6: screen->caps.uma = 1",
    "seed 6: screen->caps.conditional_render_inverted = 1",
    "seed 6: screen->caps.sampler_view_target = 1",
    "seed 6: screen->caps.clip_halfz = 1",
    "seed 6: screen->caps.polygon_offset_clamp = 1",
    "seed 6: screen->caps.multisample_z_resolve = 1",
    "seed 6: screen->caps.resource_from_user_memory = 1",
    "seed 6: screen->caps.resource_from_user_memory_compute_only = 1",
    "seed 6: screen->caps.device_reset_status_query = 1",
    "seed 6: screen->caps.texture_float_linear = 1",
    "seed 6: screen->caps.texture_half_float_linear = 0",
    "seed 6: screen->caps.depth_bounds_test = 0",
    "seed 6: screen->caps.native_fp32_depth = 0",
    "seed 6: screen->caps.texture_query_samples = 0",
    "seed 6: screen->caps.force_persample_interp = 0",
    "seed 6: screen->caps.shareable_shaders = 0",
    "seed 6: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 6: screen->caps.clear_scissored = 0",
    "seed 6: screen->caps.clear_masked = 0",
    "seed 6: screen->caps.draw_parameters = 0",
    "seed 6: screen->caps.shader_pack_half_float = 0",
    "seed 6: screen->caps.multi_draw_indirect = 0",
    "seed 6: screen->caps.multi_draw_indirect_params = 0",
    "seed 6: screen->caps.multi_draw_indirect_partial_stride = 0",
    "seed 6: screen->caps.fs_position_is_sysval = 0",
    "seed 6: screen->caps.fs_point_is_sysval = 0",
    "seed 6: screen->caps.fs_face_is_integer_sysval = 1",
    "seed 6: screen->caps.invalidate_buffer = 1",
    "seed 6: screen->caps.generate_mipmap = 1",
    "seed 6: screen->caps.string_marker = 1",
    "seed 6: screen->caps.surface_no_compress = 1",
    "seed 6: screen->caps.surface_reinterpret_blocks = 1",
    "seed 6: screen->caps.compressed_surface_reinterpret_blocks_layered = 1",
    "seed 6: screen->caps.query_buffer_object = 1",
    "seed 6: screen->caps.query_memory_info = 1",
    "seed 6: screen->caps.framebuffer_no_attachment = 1",
    "seed 6: screen->caps.robust_buffer_access_behavior = 1",
    "seed 6: screen->caps.cull_distance = 1",
    "seed 6: screen->caps.shader_group_vote = 1",
    "seed 6: screen->caps.shader_array_components = 1",
    "seed 6: screen->caps.stream_output_interleave_buffers = 1",
    "seed 6: screen->caps.native_fence_fd = 1",
    "seed 6: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 6: screen->caps.legacy_math_rules = 0",
    "seed 6: screen->caps.fp16 = 0",
    "seed 6: screen->caps.doubles = 0",
    "seed 6: screen->caps.int64 = 0",
    "seed 6: screen->caps.shader_clock = 0",
    "seed 6: screen->caps.shader_realtime_clock = 0",
    "seed 6: screen->caps.polygon_mode_fill_rectangle = 0",
    "seed 6: screen->caps.shader_ballot = 0",
    "seed 6: screen->caps.tes_layer_viewport = 0",
    "seed 6: screen->caps.can_bind_const_buffer_as_vertex = 0",
    "seed 6: screen->caps.allow_mapped_buffers_during_execution = 0",
    "seed 6: screen->caps.post_depth_coverage = 0",
    "seed 6: screen->caps.bindless_texture = 0",
    "seed 6: screen->caps.nir_samplers_as_deref = 0",
    "seed 6: screen->caps.query_so_overflow = 0",
    "seed 6: screen->caps.memobj = 1",
    "seed 6: screen->caps.load_constbuf = 1",
    "seed 6: screen->caps.tile_raster_order = 1",
    "seed 6: screen->caps.signed_vertex_buffer_offset = 1",
    "seed 6: screen->caps.fence_signal = 1",
    "seed 6: screen->caps.packed_uniforms = 1",
    "seed 6: screen->caps.conservative_raster_post_snap_triangles = 1",
    "seed 6: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 6: screen->caps.conservative_raster_pre_snap_triangles = 1",
    "seed 6: screen->caps.conservative_raster_pre_snap_points_lines = 1",
    "seed 6: screen->caps.conservative_raster_post_depth_coverage = 1",
    "seed 6: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 6: screen->caps.programmable_sample_locations = 1",
    "seed 6: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 6: screen->caps.surface_sample_count = 1",
    "seed 6: screen->caps.image_atomic_float_add = 1",
    "seed 6: screen->caps.query_pipeline_statistics_single = 0",
    "seed 6: screen->caps.dest_surface_srgb_control = 0",
    "seed 6: screen->caps.compute_grid_info_last_block = 0",
    "seed 6: screen->caps.compute_shader_derivatives = 0",
    "seed 6: screen->caps.image_load_formatted = 0",
    "seed 6: screen->caps.image_store_formatted = 0",
    "seed 6: screen->caps.throttle = 0",
    "seed 6: screen->caps.cl_gl_sharing = 0",
    "seed 6: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 6: screen->caps.fragment_shader_interlock = 0",
    "seed 6: screen->caps.fbfetch_coherent = 0",
    "seed 6: screen->caps.atomic_float_minmax = 0",
    "seed 6: screen->caps.fragment_shader_texture_lod = 0",
    "seed 6: screen->caps.fragment_shader_derivatives = 0",
    "seed 6: screen->caps.fragment_shader_depth = 0",
    "seed 6: screen->caps.texture_shadow_lod = 0",
    "seed 6: screen->caps.shader_samples_identical = 1",
    "seed 6: screen->caps.image_atomic_inc_wrap = 1",
    "seed 6: screen->caps.prefer_imm_arrays_as_constbuf = 1",
    "seed 6: screen->caps.gl_spirv = 1",
    "seed 6: screen->caps.gl_spirv_variable_pointers = 1",
    "seed 6: screen->caps.demote_to_helper_invocation = 1",
    "seed 6: screen->caps.tgsi_tg4_component_in_swizzle = 1",
    "seed 6: screen->caps.flatshade = 1",
    "seed 6: screen->caps.alpha_test = 1",
    "seed 6: screen->caps.two_sided_color = 1",
    "seed 6: screen->caps.opencl_integer_functions = 1",
    "seed 6: screen->caps.integer_multiply_32x16 = 1",
    "seed 6: screen->caps.frontend_noop = 1",
    "seed 6: screen->caps.nir_images_as_deref = 1",
    "seed 6: screen->caps.packed_stream_output = 1",
    "seed 6: screen->caps.viewport_transform_lowered = 1",
    "seed 6: screen->caps.psiz_clamped = 0",
    "seed 6: screen->caps.viewport_swizzle = 0",
    "seed 6: screen->caps.system_svm = 0",
    "seed 6: screen->caps.viewport_mask = 0",
    "seed 6: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 6: screen->caps.map_unsynchronized_thread_safe = 0",
    "seed 6: screen->caps.nir_atomics_as_deref = 0",
    "seed 6: screen->caps.no_clip_on_copy_tex = 0",
    "seed 6: screen->caps.shader_atomic_int64 = 0",
    "seed 6: screen->caps.device_protected_surface = 0",
    "seed 6: screen->caps.prefer_real_buffer_in_constbuf0 = 0",
    "seed 6: screen->caps.gl_clamp = 0",
    "seed 6: screen->caps.texrect = 0",
    "seed 6: screen->caps.sampler_reduction_minmax = 0",
    "seed 6: screen->caps.sampler_reduction_minmax_arb = 0",
    "seed 6: screen->caps.allow_dynamic_vao_fastpath = 0",
    "seed 6: screen->caps.emulate_nonfixed_primitive_restart = 1",
    "seed 6: screen->caps.prefer_back_buffer_reuse = 1",
    "seed 6: screen->caps.draw_vertex_state = 1",
    "seed 6: screen->caps.prefer_pot_aligned_varyings = 1",
    "seed 6: screen->caps.sparse_texture_full_array_cube_mipmaps = 1",
    "seed 6: screen->caps.query_sparse_texture_residency = 1",
    "seed 6: screen->caps.clamp_sparse_texture_lod = 1",
    "seed 6: screen->caps.allow_draw_out_of_order = 1",
    "seed 6: screen->caps.hardware_gl_select = 1",
    "seed 6: screen->caps.dithering = 1",
    "seed 6: screen->caps.fbfetch_zs = 1",
    "seed 6: screen->caps.timeline_semaphore_import = 1",
    "seed 6: screen->caps.device_protected_context = 1",
    "seed 6: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 6: screen->caps.null_textures = 1",
    "seed 6: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 6: screen->caps.validate_all_dirty_states = 0",
    "seed 6: screen->caps.has_const_bw = 0",
    "seed 6: screen->caps.performance_monitor = 0",
    "seed 6: screen->caps.texture_sampler_independent = 0",
    "seed 6: screen->caps.astc_decode_mode = 0",
    "seed 6: screen->caps.shader_subgroup_quad_all_stages = 0",
    "seed 6: screen->caps.call_finalize_nir_in_linker = 0",
    "seed 6: screen->caps.mesh_shader = 0",
    "seed 6: screen->caps.representative_fragment_test = 0",
    "seed 6: screen->caps.prefer_persp = 0",
    "seed 6: screen->caps.blit_3d = 0",
    "seed 6: screen->caps.glsl_bindless_handles_are_32bit = 0",
    "seed 6: screen->caps.polygon_stipple = 0",
    "seed 6: screen->caps.disable_custom_border_color_caching = 0",
    "seed 6: screen->caps.needs_split_planar_samplers = 0",
    "seed 6: screen->caps.accelerated = -66001",
    "seed 6: screen->caps.min_texel_offset = -66002",
    "seed 6: screen->caps.max_texel_offset = -66003",
    "seed 6: screen->caps.min_texture_gather_offset = -66004",
    "seed 6: screen->caps.max_texture_gather_offset = -66005",
    "seed 6: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 6: screen->caps.max_render_targets = 2147549655u",
    "seed 6: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 6: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 6: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 6: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 6: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 6: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 6: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 6: screen->caps.glsl_feature_level = 2147549663u",
    "seed 6: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 6: screen->caps.essl_feature_level = 2147549665u",
    "seed 6: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 6: screen->caps.timer_resolution = 2147549667u",
    "seed 6: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 6: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 6: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 6: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 6: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 6: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 6: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 6: screen->caps.max_viewports = 2147549675u",
    "seed 6: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 6: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 6: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 6: screen->caps.max_vertex_streams = 2147549679u",
    "seed 6: screen->caps.vendor_id = 2147549680u",
    "seed 6: screen->caps.device_id = 2147549681u",
    "seed 6: screen->caps.video_memory = 2147549682u",
    "seed 6: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 6: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 6: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 6: screen->caps.pci_group = 2147549686u",
    "seed 6: screen->caps.pci_bus = 2147549687u",
    "seed 6: screen->caps.pci_device = 2147549688u",
    "seed 6: screen->caps.pci_function = 2147549689u",
    "seed 6: screen->caps.max_window_rectangles = 2147549690u",
    "seed 6: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 6: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 6: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 6: screen->caps.fbfetch = 2147549694u",
    "seed 6: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 6: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 6: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 6: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 6: screen->caps.context_priority_mask = 2147549699u",
    "seed 6: screen->caps.constbuf0_flags = 2147549700u",
    "seed 6: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 6: screen->caps.max_gs_invocations = 2147549702u",
    "seed 6: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 6: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 6: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 6: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 6: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 6: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 6: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 6: screen->caps.max_varyings = 2147549710u",
    "seed 6: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 6: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 6: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 6: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 6: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 6: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 6: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 6: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 6: screen->caps.dmabuf = 2147549719u",
    "seed 6: screen->caps.clip_planes = 2147549720u",
    "seed 6: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 6: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 6: screen->caps.glsl_zero_init = 2147549723u",
    "seed 6: screen->caps.max_texture_mb = 2147549724u",
    "seed 6: screen->caps.supported_prim_modes = 2147549725u",
    "seed 6: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 6: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 6: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 6: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 6: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 6: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 6: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 6: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 6: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 6: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 6: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 6: screen->caps.multiview = 2147549737u",
    "seed 6: screen->caps.max_label_length = 2147549738u",
    "seed 6: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 6: screen->caps.map_client_pointer = 2147549740u",
    "seed 6: screen->caps.min_vma = 9223372041149743661ull",
    "seed 6: screen->caps.max_vma = 9223372041149743662ull",
    "seed 6: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 6: screen->caps.device_type = 2147549744u",
    "seed 6: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 6: screen->caps.endianness = 2147549746u",
    "seed 6: screen->caps.point_size_fixed = 2147549747u",
    "seed 6: screen->caps.min_line_width = 1564.25f",
    "seed 6: screen->caps.min_line_width_aa = 1565.25f",
    "seed 6: screen->caps.max_line_width = 1566.25f",
    "seed 6: screen->caps.max_line_width_aa = 1567.25f",
    "seed 6: screen->caps.line_width_granularity = 1568.25f",
    "seed 6: screen->caps.min_point_size = 1569.25f",
    "seed 6: screen->caps.min_point_size_aa = 1570.25f",
    "seed 6: screen->caps.max_point_size = 1571.25f",
    "seed 6: screen->caps.max_point_size_aa = 1572.25f",
    "seed 6: screen->caps.point_size_granularity = 1573.25f",
    "seed 6: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 6: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 6: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 6: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 6: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 6: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 6: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 6: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 6: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 6: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 6: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 6: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 6: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 6: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 6: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 6: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 6: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 6: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 6: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 6: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 6: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 6: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 6: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 6: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 0",
    "seed 6: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 1",
    "seed 6: screen->caps.mesh.mesh_prefers_compact_vertex_output = 1",
    "seed 6: screen->caps.mesh.mesh_prefers_compact_primitive_output = 1",
    "seed 6: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 6: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 6: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 6: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 6: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 6: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 6: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 6: screen->caps.mesh.pipeline_statistic_queries = 1",
    "seed 6: screen->compute_caps.address_bits = 2147549800u",
    "seed 6: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 6: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 6: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 6: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 6: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 6: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 6: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 6: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 6: screen->compute_caps.max_local_size = 2147549809u",
    "seed 6: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 6: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 6: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 6: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 6: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 6: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 6: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 7: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 7: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 7: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 7: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 7: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 7: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 7: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 7: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 7: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 7: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 7: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 7: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 7: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 7: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 7: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 7: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 7: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 7: screen->shader_caps[0].cont_supported = 0",
    "seed 7: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[0].subroutines = 0",
    "seed 7: screen->shader_caps[0].integers = 0",
    "seed 7: screen->shader_caps[0].int64_atomics = 0",
    "seed 7: screen->shader_caps[0].fp16 = 0",
    "seed 7: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[0].int16 = 0",
    "seed 7: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[0].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[0].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[0].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 7: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 7: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 7: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 7: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 7: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 7: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 7: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 7: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 7: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 7: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 7: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 7: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 7: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 7: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 7: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 7: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 7: screen->shader_caps[1].cont_supported = 0",
    "seed 7: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[1].subroutines = 0",
    "seed 7: screen->shader_caps[1].integers = 0",
    "seed 7: screen->shader_caps[1].int64_atomics = 0",
    "seed 7: screen->shader_caps[1].fp16 = 0",
    "seed 7: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[1].int16 = 0",
    "seed 7: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[1].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[1].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[1].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 7: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 7: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 7: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 7: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 7: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 7: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 7: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 7: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 7: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 7: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 7: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 7: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 7: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 7: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 7: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 7: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 7: screen->shader_caps[2].cont_supported = 0",
    "seed 7: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[2].subroutines = 0",
    "seed 7: screen->shader_caps[2].integers = 0",
    "seed 7: screen->shader_caps[2].int64_atomics = 0",
    "seed 7: screen->shader_caps[2].fp16 = 0",
    "seed 7: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[2].int16 = 0",
    "seed 7: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[2].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[2].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[2].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 7: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 7: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 7: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 7: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 7: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 7: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 7: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 7: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 7: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 7: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 7: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 7: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 7: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 7: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 7: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 7: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 7: screen->shader_caps[3].cont_supported = 0",
    "seed 7: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[3].subroutines = 0",
    "seed 7: screen->shader_caps[3].integers = 0",
    "seed 7: screen->shader_caps[3].int64_atomics = 0",
    "seed 7: screen->shader_caps[3].fp16 = 0",
    "seed 7: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[3].int16 = 0",
    "seed 7: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[3].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[3].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[3].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 7: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 7: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 7: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 7: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 7: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 7: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 7: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 7: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 7: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 7: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 7: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 7: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 7: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 7: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 7: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 7: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 7: screen->shader_caps[4].cont_supported = 0",
    "seed 7: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[4].subroutines = 0",
    "seed 7: screen->shader_caps[4].integers = 0",
    "seed 7: screen->shader_caps[4].int64_atomics = 0",
    "seed 7: screen->shader_caps[4].fp16 = 0",
    "seed 7: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[4].int16 = 0",
    "seed 7: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[4].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[4].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[4].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 7: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 7: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 7: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 7: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 7: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 7: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 7: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 7: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 7: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 7: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 7: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 7: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 7: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 7: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 7: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 7: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 7: screen->shader_caps[5].cont_supported = 0",
    "seed 7: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[5].subroutines = 0",
    "seed 7: screen->shader_caps[5].integers = 0",
    "seed 7: screen->shader_caps[5].int64_atomics = 0",
    "seed 7: screen->shader_caps[5].fp16 = 0",
    "seed 7: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[5].int16 = 0",
    "seed 7: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[5].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[5].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[5].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 7: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 7: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 7: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 7: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 7: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 7: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 7: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 7: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 7: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 7: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 7: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 7: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 7: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 7: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 7: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 7: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 7: screen->shader_caps[6].cont_supported = 0",
    "seed 7: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[6].subroutines = 0",
    "seed 7: screen->shader_caps[6].integers = 0",
    "seed 7: screen->shader_caps[6].int64_atomics = 0",
    "seed 7: screen->shader_caps[6].fp16 = 0",
    "seed 7: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[6].int16 = 0",
    "seed 7: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[6].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[6].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[6].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 7: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 7: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 7: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 7: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 7: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 7: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 7: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 7: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 7: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 7: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 7: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 7: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 7: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 7: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 7: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 7: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 7: screen->shader_caps[7].cont_supported = 0",
    "seed 7: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 7: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 7: screen->shader_caps[7].subroutines = 0",
    "seed 7: screen->shader_caps[7].integers = 0",
    "seed 7: screen->shader_caps[7].int64_atomics = 0",
    "seed 7: screen->shader_caps[7].fp16 = 0",
    "seed 7: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 7: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 7: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 7: screen->shader_caps[7].int16 = 0",
    "seed 7: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 7: screen->shader_caps[7].glsl_16bit_load_dst = 0",
    "seed 7: screen->shader_caps[7].tgsi_sqrt_supported = 0",
    "seed 7: screen->shader_caps[7].tgsi_any_inout_decl_range = 0",
    "seed 7: screen->caps.graphics = 0",
    "seed 7: screen->caps.npot_textures = 0",
    "seed 7: screen->caps.anisotropic_filter = 0",
    "seed 7: screen->caps.occlusion_query = 0",
    "seed 7: screen->caps.query_time_elapsed = 0",
    "seed 7: screen->caps.texture_shadow_map = 0",
    "seed 7: screen->caps.texture_swizzle = 0",
    "seed 7: screen->caps.texture_mirror_clamp = 0",
    "seed 7: screen->caps.blend_equation_separate = 0",
    "seed 7: screen->caps.primitive_restart = 0",
    "seed 7: screen->caps.primitive_restart_fixed_index = 0",
    "seed 7: screen->caps.indep_blend_enable = 0",
    "seed 7: screen->caps.indep_blend_func = 0",
    "seed 7: screen->caps.fs_coord_origin_upper_left = 0",
    "seed 7: screen->caps.fs_coord_origin_lower_left = 0",
    "seed 7: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 7: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 7: screen->caps.depth_clip_disable = 0",
    "seed 7: screen->caps.depth_clip_disable_separate = 0",
    "seed 7: screen->caps.depth_clamp_enable = 0",
    "seed 7: screen->caps.shader_stencil_export = 0",
    "seed 7: screen->caps.vs_instanceid = 0",
    "seed 7: screen->caps.vertex_element_instance_divisor = 0",
    "seed 7: screen->caps.fragment_color_clamped = 0",
    "seed 7: screen->caps.mixed_colorbuffer_formats = 0",
    "seed 7: screen->caps.seamless_cube_map = 0",
    "seed 7: screen->caps.seamless_cube_map_per_texture = 0",
    "seed 7: screen->caps.conditional_render = 0",
    "seed 7: screen->caps.texture_barrier = 0",
    "seed 7: screen->caps.stream_output_pause_resume = 0",
    "seed 7: screen->caps.tgsi_can_compact_constants = 0",
    "seed 7: screen->caps.vertex_color_unclamped = 1",
    "seed 7: screen->caps.vertex_color_clamped = 1",
    "seed 7: screen->caps.quads_follow_provoking_vertex_convention = 1",
    "seed 7: screen->caps.compute = 1",
    "seed 7: screen->caps.start_instance = 1",
    "seed 7: screen->caps.query_timestamp = 1",
    "seed 7: screen->caps.texture_multisample = 1",
    "seed 7: screen->caps.cube_map_array = 1",
    "seed 7: screen->caps.texture_buffer_objects = 1",
    "seed 7: screen->caps.buffer_sampler_view_rgba_only = 1",
    "seed 7: screen->caps.tgsi_texcoord = 1",
    "seed 7: screen->caps.query_pipeline_statistics = 1",
    "seed 7: screen->caps.mixed_framebuffer_sizes = 1",
    "seed 7: screen->caps.vs_layer_viewport = 1",
    "seed 7: screen->caps.texture_gather_sm5 = 1",
    "seed 7: screen->caps.fake_sw_msaa = 1",
    "seed 7: screen->caps.texture_query_lod = 1",
    "seed 7: screen->caps.sample_shading = 1",
    "seed 7: screen->caps.texture_gather_offsets = 1",
    "seed 7: screen->caps.vs_window_space_position = 1",
    "seed 7: screen->caps.draw_indirect = 1",
    "seed 7: screen->caps.fs_fine_derivative = 1",
    "seed 7: screen->caps.uma = 1",
    "seed 7: screen->caps.conditional_render_inverted = 1",
    "seed 7: screen->caps.sampler_view_target = 1",
    "seed 7: screen->caps.clip_halfz = 1",
    "seed 7: screen->caps.polygon_offset_clamp = 1",
    "seed 7: screen->caps.multisample_z_resolve = 1",
    "seed 7: screen->caps.resource_from_user_memory = 1",
    "seed 7: screen->caps.resource_from_user_memory_compute_only = 1",
    "seed 7: screen->caps.device_reset_status_query = 1",
    "seed 7: screen->caps.texture_float_linear = 1",
    "seed 7: screen->caps.texture_half_float_linear = 0",
    "seed 7: screen->caps.depth_bounds_test = 0",
    "seed 7: screen->caps.native_fp32_depth = 0",
    "seed 7: screen->caps.texture_query_samples = 0",
    "seed 7: screen->caps.force_persample_interp = 0",
    "seed 7: screen->caps.shareable_shaders = 0",
    "seed 7: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 7: screen->caps.clear_scissored = 0",
    "seed 7: screen->caps.clear_masked = 0",
    "seed 7: screen->caps.draw_parameters = 0",
    "seed 7: screen->caps.shader_pack_half_float = 0",
    "seed 7: screen->caps.multi_draw_indirect = 0",
    "seed 7: screen->caps.multi_draw_indirect_params = 0",
    "seed 7: screen->caps.multi_draw_indirect_partial_stride = 0",
    "seed 7: screen->caps.fs_position_is_sysval = 0",
    "seed 7: screen->caps.fs_point_is_sysval = 0",
    "seed 7: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 7: screen->caps.invalidate_buffer = 0",
    "seed 7: screen->caps.generate_mipmap = 0",
    "seed 7: screen->caps.string_marker = 0",
    "seed 7: screen->caps.surface_no_compress = 0",
    "seed 7: screen->caps.surface_reinterpret_blocks = 0",
    "seed 7: screen->caps.compressed_surface_reinterpret_blocks_layered = 0",
    "seed 7: screen->caps.query_buffer_object = 0",
    "seed 7: screen->caps.query_memory_info = 0",
    "seed 7: screen->caps.framebuffer_no_attachment = 0",
    "seed 7: screen->caps.robust_buffer_access_behavior = 0",
    "seed 7: screen->caps.cull_distance = 0",
    "seed 7: screen->caps.shader_group_vote = 0",
    "seed 7: screen->caps.shader_array_components = 0",
    "seed 7: screen->caps.stream_output_interleave_buffers = 0",
    "seed 7: screen->caps.native_fence_fd = 0",
    "seed 7: screen->caps.glsl_tess_levels_as_inputs = 1",
    "seed 7: screen->caps.legacy_math_rules = 1",
    "seed 7: screen->caps.fp16 = 1",
    "seed 7: screen->caps.doubles = 1",
    "seed 7: screen->caps.int64 = 1",
    "seed 7: screen->caps.shader_clock = 1",
    "seed 7: screen->caps.shader_realtime_clock = 1",
    "seed 7: screen->caps.polygon_mode_fill_rectangle = 1",
    "seed 7: screen->caps.shader_ballot = 1",
    "seed 7: screen->caps.tes_layer_viewport = 1",
    "seed 7: screen->caps.can_bind_const_buffer_as_vertex = 1",
    "seed 7: screen->caps.allow_mapped_buffers_during_execution = 1",
    "seed 7: screen->caps.post_depth_coverage = 1",
    "seed 7: screen->caps.bindless_texture = 1",
    "seed 7: screen->caps.nir_samplers_as_deref = 1",
    "seed 7: screen->caps.query_so_overflow = 1",
    "seed 7: screen->caps.memobj = 1",
    "seed 7: screen->caps.load_constbuf = 1",
    "seed 7: screen->caps.tile_raster_order = 1",
    "seed 7: screen->caps.signed_vertex_buffer_offset = 1",
    "seed 7: screen->caps.fence_signal = 1",
    "seed 7: screen->caps.packed_uniforms = 1",
    "seed 7: screen->caps.conservative_raster_post_snap_triangles = 1",
    "seed 7: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 7: screen->caps.conservative_raster_pre_snap_triangles = 1",
    "seed 7: screen->caps.conservative_raster_pre_snap_points_lines = 1",
    "seed 7: screen->caps.conservative_raster_post_depth_coverage = 1",
    "seed 7: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 7: screen->caps.programmable_sample_locations = 1",
    "seed 7: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 7: screen->caps.surface_sample_count = 1",
    "seed 7: screen->caps.image_atomic_float_add = 1",
    "seed 7: screen->caps.query_pipeline_statistics_single = 0",
    "seed 7: screen->caps.dest_surface_srgb_control = 0",
    "seed 7: screen->caps.compute_grid_info_last_block = 0",
    "seed 7: screen->caps.compute_shader_derivatives = 0",
    "seed 7: screen->caps.image_load_formatted = 0",
    "seed 7: screen->caps.image_store_formatted = 0",
    "seed 7: screen->caps.throttle = 0",
    "seed 7: screen->caps.cl_gl_sharing = 0",
    "seed 7: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 7: screen->caps.fragment_shader_interlock = 0",
    "seed 7: screen->caps.fbfetch_coherent = 0",
    "seed 7: screen->caps.atomic_float_minmax = 0",
    "seed 7: screen->caps.fragment_shader_texture_lod = 0",
    "seed 7: screen->caps.fragment_shader_derivatives = 0",
    "seed 7: screen->caps.fragment_shader_depth = 0",
    "seed 7: screen->caps.texture_shadow_lod = 0",
    "seed 7: screen->caps.shader_samples_identical = 0",
    "seed 7: screen->caps.image_atomic_inc_wrap = 0",
    "seed 7: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 7: screen->caps.gl_spirv = 0",
    "seed 7: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 7: screen->caps.demote_to_helper_invocation = 0",
    "seed 7: screen->caps.tgsi_tg4_component_in_swizzle = 0",
    "seed 7: screen->caps.flatshade = 0",
    "seed 7: screen->caps.alpha_test = 0",
    "seed 7: screen->caps.two_sided_color = 0",
    "seed 7: screen->caps.opencl_integer_functions = 0",
    "seed 7: screen->caps.integer_multiply_32x16 = 0",
    "seed 7: screen->caps.frontend_noop = 0",
    "seed 7: screen->caps.nir_images_as_deref = 0",
    "seed 7: screen->caps.packed_stream_output = 0",
    "seed 7: screen->caps.viewport_transform_lowered = 0",
    "seed 7: screen->caps.psiz_clamped = 1",
    "seed 7: screen->caps.viewport_swizzle = 1",
    "seed 7: screen->caps.system_svm = 1",
    "seed 7: screen->caps.viewport_mask = 1",
    "seed 7: screen->caps.alpha_to_coverage_dither_control = 1",
    "seed 7: screen->caps.map_unsynchronized_thread_safe = 1",
    "seed 7: screen->caps.nir_atomics_as_deref = 1",
    "seed 7: screen->caps.no_clip_on_copy_tex = 1",
    "seed 7: screen->caps.shader_atomic_int64 = 1",
    "seed 7: screen->caps.device_protected_surface = 1",
    "seed 7: screen->caps.prefer_real_buffer_in_constbuf0 = 1",
    "seed 7: screen->caps.gl_clamp = 1",
    "seed 7: screen->caps.texrect = 1",
    "seed 7: screen->caps.sampler_reduction_minmax = 1",
    "seed 7: screen->caps.sampler_reduction_minmax_arb = 1",
    "seed 7: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 7: screen->caps.emulate_nonfixed_primitive_restart = 1",
    "seed 7: screen->caps.prefer_back_buffer_reuse = 1",
    "seed 7: screen->caps.draw_vertex_state = 1",
    "seed 7: screen->caps.prefer_pot_aligned_varyings = 1",
    "seed 7: screen->caps.sparse_texture_full_array_cube_mipmaps = 1",
    "seed 7: screen->caps.query_sparse_texture_residency = 1",
    "seed 7: screen->caps.clamp_sparse_texture_lod = 1",
    "seed 7: screen->caps.allow_draw_out_of_order = 1",
    "seed 7: screen->caps.hardware_gl_select = 1",
    "seed 7: screen->caps.dithering = 1",
    "seed 7: screen->caps.fbfetch_zs = 1",
    "seed 7: screen->caps.timeline_semaphore_import = 1",
    "seed 7: screen->caps.device_protected_context = 1",
    "seed 7: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 7: screen->caps.null_textures = 1",
    "seed 7: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 7: screen->caps.validate_all_dirty_states = 0",
    "seed 7: screen->caps.has_const_bw = 0",
    "seed 7: screen->caps.performance_monitor = 0",
    "seed 7: screen->caps.texture_sampler_independent = 0",
    "seed 7: screen->caps.astc_decode_mode = 0",
    "seed 7: screen->caps.shader_subgroup_quad_all_stages = 0",
    "seed 7: screen->caps.call_finalize_nir_in_linker = 0",
    "seed 7: screen->caps.mesh_shader = 0",
    "seed 7: screen->caps.representative_fragment_test = 0",
    "seed 7: screen->caps.prefer_persp = 0",
    "seed 7: screen->caps.blit_3d = 0",
    "seed 7: screen->caps.glsl_bindless_handles_are_32bit = 0",
    "seed 7: screen->caps.polygon_stipple = 0",
    "seed 7: screen->caps.disable_custom_border_color_caching = 0",
    "seed 7: screen->caps.needs_split_planar_samplers = 0",
    "seed 7: screen->caps.accelerated = -66001",
    "seed 7: screen->caps.min_texel_offset = -66002",
    "seed 7: screen->caps.max_texel_offset = -66003",
    "seed 7: screen->caps.min_texture_gather_offset = -66004",
    "seed 7: screen->caps.max_texture_gather_offset = -66005",
    "seed 7: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 7: screen->caps.max_render_targets = 2147549655u",
    "seed 7: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 7: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 7: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 7: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 7: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 7: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 7: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 7: screen->caps.glsl_feature_level = 2147549663u",
    "seed 7: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 7: screen->caps.essl_feature_level = 2147549665u",
    "seed 7: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 7: screen->caps.timer_resolution = 2147549667u",
    "seed 7: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 7: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 7: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 7: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 7: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 7: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 7: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 7: screen->caps.max_viewports = 2147549675u",
    "seed 7: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 7: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 7: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 7: screen->caps.max_vertex_streams = 2147549679u",
    "seed 7: screen->caps.vendor_id = 2147549680u",
    "seed 7: screen->caps.device_id = 2147549681u",
    "seed 7: screen->caps.video_memory = 2147549682u",
    "seed 7: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 7: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 7: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 7: screen->caps.pci_group = 2147549686u",
    "seed 7: screen->caps.pci_bus = 2147549687u",
    "seed 7: screen->caps.pci_device = 2147549688u",
    "seed 7: screen->caps.pci_function = 2147549689u",
    "seed 7: screen->caps.max_window_rectangles = 2147549690u",
    "seed 7: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 7: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 7: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 7: screen->caps.fbfetch = 2147549694u",
    "seed 7: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 7: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 7: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 7: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 7: screen->caps.context_priority_mask = 2147549699u",
    "seed 7: screen->caps.constbuf0_flags = 2147549700u",
    "seed 7: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 7: screen->caps.max_gs_invocations = 2147549702u",
    "seed 7: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 7: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 7: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 7: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 7: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 7: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 7: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 7: screen->caps.max_varyings = 2147549710u",
    "seed 7: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 7: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 7: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 7: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 7: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 7: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 7: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 7: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 7: screen->caps.dmabuf = 2147549719u",
    "seed 7: screen->caps.clip_planes = 2147549720u",
    "seed 7: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 7: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 7: screen->caps.glsl_zero_init = 2147549723u",
    "seed 7: screen->caps.max_texture_mb = 2147549724u",
    "seed 7: screen->caps.supported_prim_modes = 2147549725u",
    "seed 7: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 7: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 7: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 7: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 7: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 7: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 7: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 7: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 7: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 7: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 7: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 7: screen->caps.multiview = 2147549737u",
    "seed 7: screen->caps.max_label_length = 2147549738u",
    "seed 7: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 7: screen->caps.map_client_pointer = 2147549740u",
    "seed 7: screen->caps.min_vma = 9223372041149743661ull",
    "seed 7: screen->caps.max_vma = 9223372041149743662ull",
    "seed 7: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 7: screen->caps.device_type = 2147549744u",
    "seed 7: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 7: screen->caps.endianness = 2147549746u",
    "seed 7: screen->caps.point_size_fixed = 2147549747u",
    "seed 7: screen->caps.min_line_width = 1564.25f",
    "seed 7: screen->caps.min_line_width_aa = 1565.25f",
    "seed 7: screen->caps.max_line_width = 1566.25f",
    "seed 7: screen->caps.max_line_width_aa = 1567.25f",
    "seed 7: screen->caps.line_width_granularity = 1568.25f",
    "seed 7: screen->caps.min_point_size = 1569.25f",
    "seed 7: screen->caps.min_point_size_aa = 1570.25f",
    "seed 7: screen->caps.max_point_size = 1571.25f",
    "seed 7: screen->caps.max_point_size_aa = 1572.25f",
    "seed 7: screen->caps.point_size_granularity = 1573.25f",
    "seed 7: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 7: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 7: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 7: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 7: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 7: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 7: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 7: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 7: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 7: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 7: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 7: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 7: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 7: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 7: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 7: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 7: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 7: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 7: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 7: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 7: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 7: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 7: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 7: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 0",
    "seed 7: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 7: screen->caps.mesh.mesh_prefers_compact_vertex_output = 0",
    "seed 7: screen->caps.mesh.mesh_prefers_compact_primitive_output = 0",
    "seed 7: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 7: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 7: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 7: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 7: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 7: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 7: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 7: screen->caps.mesh.pipeline_statistic_queries = 0",
    "seed 7: screen->compute_caps.address_bits = 2147549800u",
    "seed 7: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 7: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 7: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 7: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 7: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 7: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 7: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 7: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 7: screen->compute_caps.max_local_size = 2147549809u",
    "seed 7: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 7: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 7: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 7: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 7: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 7: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 7: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 8: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 8: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 8: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 8: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 8: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 8: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 8: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 8: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 8: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 8: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 8: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 8: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 8: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 8: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 8: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 8: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 8: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 8: screen->shader_caps[0].cont_supported = 0",
    "seed 8: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[0].subroutines = 0",
    "seed 8: screen->shader_caps[0].integers = 0",
    "seed 8: screen->shader_caps[0].int64_atomics = 0",
    "seed 8: screen->shader_caps[0].fp16 = 0",
    "seed 8: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[0].int16 = 0",
    "seed 8: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[0].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[0].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[0].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 8: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 8: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 8: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 8: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 8: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 8: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 8: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 8: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 8: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 8: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 8: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 8: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 8: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 8: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 8: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 8: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 8: screen->shader_caps[1].cont_supported = 0",
    "seed 8: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[1].subroutines = 0",
    "seed 8: screen->shader_caps[1].integers = 0",
    "seed 8: screen->shader_caps[1].int64_atomics = 0",
    "seed 8: screen->shader_caps[1].fp16 = 0",
    "seed 8: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[1].int16 = 0",
    "seed 8: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[1].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[1].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[1].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 8: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 8: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 8: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 8: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 8: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 8: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 8: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 8: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 8: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 8: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 8: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 8: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 8: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 8: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 8: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 8: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 8: screen->shader_caps[2].cont_supported = 0",
    "seed 8: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[2].subroutines = 0",
    "seed 8: screen->shader_caps[2].integers = 0",
    "seed 8: screen->shader_caps[2].int64_atomics = 0",
    "seed 8: screen->shader_caps[2].fp16 = 0",
    "seed 8: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[2].int16 = 0",
    "seed 8: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[2].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[2].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[2].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 8: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 8: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 8: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 8: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 8: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 8: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 8: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 8: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 8: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 8: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 8: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 8: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 8: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 8: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 8: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 8: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 8: screen->shader_caps[3].cont_supported = 0",
    "seed 8: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[3].subroutines = 0",
    "seed 8: screen->shader_caps[3].integers = 0",
    "seed 8: screen->shader_caps[3].int64_atomics = 0",
    "seed 8: screen->shader_caps[3].fp16 = 0",
    "seed 8: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[3].int16 = 0",
    "seed 8: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[3].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[3].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[3].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 8: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 8: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 8: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 8: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 8: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 8: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 8: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 8: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 8: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 8: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 8: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 8: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 8: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 8: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 8: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 8: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 8: screen->shader_caps[4].cont_supported = 0",
    "seed 8: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[4].subroutines = 0",
    "seed 8: screen->shader_caps[4].integers = 0",
    "seed 8: screen->shader_caps[4].int64_atomics = 0",
    "seed 8: screen->shader_caps[4].fp16 = 0",
    "seed 8: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[4].int16 = 0",
    "seed 8: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[4].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[4].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[4].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 8: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 8: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 8: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 8: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 8: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 8: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 8: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 8: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 8: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 8: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 8: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 8: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 8: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 8: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 8: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 8: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 8: screen->shader_caps[5].cont_supported = 0",
    "seed 8: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[5].subroutines = 0",
    "seed 8: screen->shader_caps[5].integers = 0",
    "seed 8: screen->shader_caps[5].int64_atomics = 0",
    "seed 8: screen->shader_caps[5].fp16 = 0",
    "seed 8: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[5].int16 = 0",
    "seed 8: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[5].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[5].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[5].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 8: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 8: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 8: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 8: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 8: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 8: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 8: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 8: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 8: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 8: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 8: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 8: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 8: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 8: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 8: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 8: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 8: screen->shader_caps[6].cont_supported = 0",
    "seed 8: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[6].subroutines = 0",
    "seed 8: screen->shader_caps[6].integers = 0",
    "seed 8: screen->shader_caps[6].int64_atomics = 0",
    "seed 8: screen->shader_caps[6].fp16 = 0",
    "seed 8: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[6].int16 = 0",
    "seed 8: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[6].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[6].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[6].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 8: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 8: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 8: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 8: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 8: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 8: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 8: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 8: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 8: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 8: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 8: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 8: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 8: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 8: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 8: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 8: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 8: screen->shader_caps[7].cont_supported = 0",
    "seed 8: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 8: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 8: screen->shader_caps[7].subroutines = 0",
    "seed 8: screen->shader_caps[7].integers = 0",
    "seed 8: screen->shader_caps[7].int64_atomics = 0",
    "seed 8: screen->shader_caps[7].fp16 = 0",
    "seed 8: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 8: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 8: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 8: screen->shader_caps[7].int16 = 0",
    "seed 8: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 8: screen->shader_caps[7].glsl_16bit_load_dst = 0",
    "seed 8: screen->shader_caps[7].tgsi_sqrt_supported = 0",
    "seed 8: screen->shader_caps[7].tgsi_any_inout_decl_range = 0",
    "seed 8: screen->caps.graphics = 0",
    "seed 8: screen->caps.npot_textures = 0",
    "seed 8: screen->caps.anisotropic_filter = 0",
    "seed 8: screen->caps.occlusion_query = 0",
    "seed 8: screen->caps.query_time_elapsed = 0",
    "seed 8: screen->caps.texture_shadow_map = 0",
    "seed 8: screen->caps.texture_swizzle = 0",
    "seed 8: screen->caps.texture_mirror_clamp = 0",
    "seed 8: screen->caps.blend_equation_separate = 0",
    "seed 8: screen->caps.primitive_restart = 0",
    "seed 8: screen->caps.primitive_restart_fixed_index = 0",
    "seed 8: screen->caps.indep_blend_enable = 0",
    "seed 8: screen->caps.indep_blend_func = 0",
    "seed 8: screen->caps.fs_coord_origin_upper_left = 0",
    "seed 8: screen->caps.fs_coord_origin_lower_left = 0",
    "seed 8: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 8: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 8: screen->caps.depth_clip_disable = 0",
    "seed 8: screen->caps.depth_clip_disable_separate = 0",
    "seed 8: screen->caps.depth_clamp_enable = 0",
    "seed 8: screen->caps.shader_stencil_export = 0",
    "seed 8: screen->caps.vs_instanceid = 0",
    "seed 8: screen->caps.vertex_element_instance_divisor = 0",
    "seed 8: screen->caps.fragment_color_clamped = 0",
    "seed 8: screen->caps.mixed_colorbuffer_formats = 0",
    "seed 8: screen->caps.seamless_cube_map = 0",
    "seed 8: screen->caps.seamless_cube_map_per_texture = 0",
    "seed 8: screen->caps.conditional_render = 0",
    "seed 8: screen->caps.texture_barrier = 0",
    "seed 8: screen->caps.stream_output_pause_resume = 0",
    "seed 8: screen->caps.tgsi_can_compact_constants = 0",
    "seed 8: screen->caps.vertex_color_unclamped = 0",
    "seed 8: screen->caps.vertex_color_clamped = 0",
    "seed 8: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 8: screen->caps.compute = 0",
    "seed 8: screen->caps.start_instance = 0",
    "seed 8: screen->caps.query_timestamp = 0",
    "seed 8: screen->caps.texture_multisample = 0",
    "seed 8: screen->caps.cube_map_array = 0",
    "seed 8: screen->caps.texture_buffer_objects = 0",
    "seed 8: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 8: screen->caps.tgsi_texcoord = 0",
    "seed 8: screen->caps.query_pipeline_statistics = 0",
    "seed 8: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 8: screen->caps.vs_layer_viewport = 0",
    "seed 8: screen->caps.texture_gather_sm5 = 0",
    "seed 8: screen->caps.fake_sw_msaa = 0",
    "seed 8: screen->caps.texture_query_lod = 0",
    "seed 8: screen->caps.sample_shading = 0",
    "seed 8: screen->caps.texture_gather_offsets = 0",
    "seed 8: screen->caps.vs_window_space_position = 0",
    "seed 8: screen->caps.draw_indirect = 0",
    "seed 8: screen->caps.fs_fine_derivative = 0",
    "seed 8: screen->caps.uma = 0",
    "seed 8: screen->caps.conditional_render_inverted = 0",
    "seed 8: screen->caps.sampler_view_target = 0",
    "seed 8: screen->caps.clip_halfz = 0",
    "seed 8: screen->caps.polygon_offset_clamp = 0",
    "seed 8: screen->caps.multisample_z_resolve = 0",
    "seed 8: screen->caps.resource_from_user_memory = 0",
    "seed 8: screen->caps.resource_from_user_memory_compute_only = 0",
    "seed 8: screen->caps.device_reset_status_query = 0",
    "seed 8: screen->caps.texture_float_linear = 0",
    "seed 8: screen->caps.texture_half_float_linear = 1",
    "seed 8: screen->caps.depth_bounds_test = 1",
    "seed 8: screen->caps.native_fp32_depth = 1",
    "seed 8: screen->caps.texture_query_samples = 1",
    "seed 8: screen->caps.force_persample_interp = 1",
    "seed 8: screen->caps.shareable_shaders = 1",
    "seed 8: screen->caps.copy_between_compressed_and_plain_formats = 1",
    "seed 8: screen->caps.clear_scissored = 1",
    "seed 8: screen->caps.clear_masked = 1",
    "seed 8: screen->caps.draw_parameters = 1",
    "seed 8: screen->caps.shader_pack_half_float = 1",
    "seed 8: screen->caps.multi_draw_indirect = 1",
    "seed 8: screen->caps.multi_draw_indirect_params = 1",
    "seed 8: screen->caps.multi_draw_indirect_partial_stride = 1",
    "seed 8: screen->caps.fs_position_is_sysval = 1",
    "seed 8: screen->caps.fs_point_is_sysval = 1",
    "seed 8: screen->caps.fs_face_is_integer_sysval = 1",
    "seed 8: screen->caps.invalidate_buffer = 1",
    "seed 8: screen->caps.generate_mipmap = 1",
    "seed 8: screen->caps.string_marker = 1",
    "seed 8: screen->caps.surface_no_compress = 1",
    "seed 8: screen->caps.surface_reinterpret_blocks = 1",
    "seed 8: screen->caps.compressed_surface_reinterpret_blocks_layered = 1",
    "seed 8: screen->caps.query_buffer_object = 1",
    "seed 8: screen->caps.query_memory_info = 1",
    "seed 8: screen->caps.framebuffer_no_attachment = 1",
    "seed 8: screen->caps.robust_buffer_access_behavior = 1",
    "seed 8: screen->caps.cull_distance = 1",
    "seed 8: screen->caps.shader_group_vote = 1",
    "seed 8: screen->caps.shader_array_components = 1",
    "seed 8: screen->caps.stream_output_interleave_buffers = 1",
    "seed 8: screen->caps.native_fence_fd = 1",
    "seed 8: screen->caps.glsl_tess_levels_as_inputs = 1",
    "seed 8: screen->caps.legacy_math_rules = 1",
    "seed 8: screen->caps.fp16 = 1",
    "seed 8: screen->caps.doubles = 1",
    "seed 8: screen->caps.int64 = 1",
    "seed 8: screen->caps.shader_clock = 1",
    "seed 8: screen->caps.shader_realtime_clock = 1",
    "seed 8: screen->caps.polygon_mode_fill_rectangle = 1",
    "seed 8: screen->caps.shader_ballot = 1",
    "seed 8: screen->caps.tes_layer_viewport = 1",
    "seed 8: screen->caps.can_bind_const_buffer_as_vertex = 1",
    "seed 8: screen->caps.allow_mapped_buffers_during_execution = 1",
    "seed 8: screen->caps.post_depth_coverage = 1",
    "seed 8: screen->caps.bindless_texture = 1",
    "seed 8: screen->caps.nir_samplers_as_deref = 1",
    "seed 8: screen->caps.query_so_overflow = 1",
    "seed 8: screen->caps.memobj = 1",
    "seed 8: screen->caps.load_constbuf = 1",
    "seed 8: screen->caps.tile_raster_order = 1",
    "seed 8: screen->caps.signed_vertex_buffer_offset = 1",
    "seed 8: screen->caps.fence_signal = 1",
    "seed 8: screen->caps.packed_uniforms = 1",
    "seed 8: screen->caps.conservative_raster_post_snap_triangles = 1",
    "seed 8: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 8: screen->caps.conservative_raster_pre_snap_triangles = 1",
    "seed 8: screen->caps.conservative_raster_pre_snap_points_lines = 1",
    "seed 8: screen->caps.conservative_raster_post_depth_coverage = 1",
    "seed 8: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 8: screen->caps.programmable_sample_locations = 1",
    "seed 8: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 8: screen->caps.surface_sample_count = 1",
    "seed 8: screen->caps.image_atomic_float_add = 1",
    "seed 8: screen->caps.query_pipeline_statistics_single = 0",
    "seed 8: screen->caps.dest_surface_srgb_control = 0",
    "seed 8: screen->caps.compute_grid_info_last_block = 0",
    "seed 8: screen->caps.compute_shader_derivatives = 0",
    "seed 8: screen->caps.image_load_formatted = 0",
    "seed 8: screen->caps.image_store_formatted = 0",
    "seed 8: screen->caps.throttle = 0",
    "seed 8: screen->caps.cl_gl_sharing = 0",
    "seed 8: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 8: screen->caps.fragment_shader_interlock = 0",
    "seed 8: screen->caps.fbfetch_coherent = 0",
    "seed 8: screen->caps.atomic_float_minmax = 0",
    "seed 8: screen->caps.fragment_shader_texture_lod = 0",
    "seed 8: screen->caps.fragment_shader_derivatives = 0",
    "seed 8: screen->caps.fragment_shader_depth = 0",
    "seed 8: screen->caps.texture_shadow_lod = 0",
    "seed 8: screen->caps.shader_samples_identical = 0",
    "seed 8: screen->caps.image_atomic_inc_wrap = 0",
    "seed 8: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 8: screen->caps.gl_spirv = 0",
    "seed 8: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 8: screen->caps.demote_to_helper_invocation = 0",
    "seed 8: screen->caps.tgsi_tg4_component_in_swizzle = 0",
    "seed 8: screen->caps.flatshade = 0",
    "seed 8: screen->caps.alpha_test = 0",
    "seed 8: screen->caps.two_sided_color = 0",
    "seed 8: screen->caps.opencl_integer_functions = 0",
    "seed 8: screen->caps.integer_multiply_32x16 = 0",
    "seed 8: screen->caps.frontend_noop = 0",
    "seed 8: screen->caps.nir_images_as_deref = 0",
    "seed 8: screen->caps.packed_stream_output = 0",
    "seed 8: screen->caps.viewport_transform_lowered = 0",
    "seed 8: screen->caps.psiz_clamped = 0",
    "seed 8: screen->caps.viewport_swizzle = 0",
    "seed 8: screen->caps.system_svm = 0",
    "seed 8: screen->caps.viewport_mask = 0",
    "seed 8: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 8: screen->caps.map_unsynchronized_thread_safe = 0",
    "seed 8: screen->caps.nir_atomics_as_deref = 0",
    "seed 8: screen->caps.no_clip_on_copy_tex = 0",
    "seed 8: screen->caps.shader_atomic_int64 = 0",
    "seed 8: screen->caps.device_protected_surface = 0",
    "seed 8: screen->caps.prefer_real_buffer_in_constbuf0 = 0",
    "seed 8: screen->caps.gl_clamp = 0",
    "seed 8: screen->caps.texrect = 0",
    "seed 8: screen->caps.sampler_reduction_minmax = 0",
    "seed 8: screen->caps.sampler_reduction_minmax_arb = 0",
    "seed 8: screen->caps.allow_dynamic_vao_fastpath = 0",
    "seed 8: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 8: screen->caps.prefer_back_buffer_reuse = 0",
    "seed 8: screen->caps.draw_vertex_state = 0",
    "seed 8: screen->caps.prefer_pot_aligned_varyings = 0",
    "seed 8: screen->caps.sparse_texture_full_array_cube_mipmaps = 0",
    "seed 8: screen->caps.query_sparse_texture_residency = 0",
    "seed 8: screen->caps.clamp_sparse_texture_lod = 0",
    "seed 8: screen->caps.allow_draw_out_of_order = 0",
    "seed 8: screen->caps.hardware_gl_select = 0",
    "seed 8: screen->caps.dithering = 0",
    "seed 8: screen->caps.fbfetch_zs = 0",
    "seed 8: screen->caps.timeline_semaphore_import = 0",
    "seed 8: screen->caps.device_protected_context = 0",
    "seed 8: screen->caps.allow_glthread_buffer_subdata_opt = 0",
    "seed 8: screen->caps.null_textures = 0",
    "seed 8: screen->caps.astc_void_extents_need_denorm_flush = 0",
    "seed 8: screen->caps.validate_all_dirty_states = 1",
    "seed 8: screen->caps.has_const_bw = 1",
    "seed 8: screen->caps.performance_monitor = 1",
    "seed 8: screen->caps.texture_sampler_independent = 1",
    "seed 8: screen->caps.astc_decode_mode = 1",
    "seed 8: screen->caps.shader_subgroup_quad_all_stages = 1",
    "seed 8: screen->caps.call_finalize_nir_in_linker = 1",
    "seed 8: screen->caps.mesh_shader = 1",
    "seed 8: screen->caps.representative_fragment_test = 1",
    "seed 8: screen->caps.prefer_persp = 1",
    "seed 8: screen->caps.blit_3d = 1",
    "seed 8: screen->caps.glsl_bindless_handles_are_32bit = 1",
    "seed 8: screen->caps.polygon_stipple = 1",
    "seed 8: screen->caps.disable_custom_border_color_caching = 1",
    "seed 8: screen->caps.needs_split_planar_samplers = 1",
    "seed 8: screen->caps.accelerated = -66001",
    "seed 8: screen->caps.min_texel_offset = -66002",
    "seed 8: screen->caps.max_texel_offset = -66003",
    "seed 8: screen->caps.min_texture_gather_offset = -66004",
    "seed 8: screen->caps.max_texture_gather_offset = -66005",
    "seed 8: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 8: screen->caps.max_render_targets = 2147549655u",
    "seed 8: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 8: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 8: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 8: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 8: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 8: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 8: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 8: screen->caps.glsl_feature_level = 2147549663u",
    "seed 8: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 8: screen->caps.essl_feature_level = 2147549665u",
    "seed 8: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 8: screen->caps.timer_resolution = 2147549667u",
    "seed 8: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 8: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 8: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 8: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 8: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 8: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 8: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 8: screen->caps.max_viewports = 2147549675u",
    "seed 8: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 8: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 8: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 8: screen->caps.max_vertex_streams = 2147549679u",
    "seed 8: screen->caps.vendor_id = 2147549680u",
    "seed 8: screen->caps.device_id = 2147549681u",
    "seed 8: screen->caps.video_memory = 2147549682u",
    "seed 8: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 8: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 8: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 8: screen->caps.pci_group = 2147549686u",
    "seed 8: screen->caps.pci_bus = 2147549687u",
    "seed 8: screen->caps.pci_device = 2147549688u",
    "seed 8: screen->caps.pci_function = 2147549689u",
    "seed 8: screen->caps.max_window_rectangles = 2147549690u",
    "seed 8: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 8: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 8: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 8: screen->caps.fbfetch = 2147549694u",
    "seed 8: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 8: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 8: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 8: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 8: screen->caps.context_priority_mask = 2147549699u",
    "seed 8: screen->caps.constbuf0_flags = 2147549700u",
    "seed 8: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 8: screen->caps.max_gs_invocations = 2147549702u",
    "seed 8: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 8: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 8: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 8: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 8: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 8: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 8: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 8: screen->caps.max_varyings = 2147549710u",
    "seed 8: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 8: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 8: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 8: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 8: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 8: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 8: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 8: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 8: screen->caps.dmabuf = 2147549719u",
    "seed 8: screen->caps.clip_planes = 2147549720u",
    "seed 8: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 8: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 8: screen->caps.glsl_zero_init = 2147549723u",
    "seed 8: screen->caps.max_texture_mb = 2147549724u",
    "seed 8: screen->caps.supported_prim_modes = 2147549725u",
    "seed 8: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 8: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 8: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 8: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 8: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 8: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 8: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 8: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 8: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 8: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 8: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 8: screen->caps.multiview = 2147549737u",
    "seed 8: screen->caps.max_label_length = 2147549738u",
    "seed 8: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 8: screen->caps.map_client_pointer = 2147549740u",
    "seed 8: screen->caps.min_vma = 9223372041149743661ull",
    "seed 8: screen->caps.max_vma = 9223372041149743662ull",
    "seed 8: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 8: screen->caps.device_type = 2147549744u",
    "seed 8: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 8: screen->caps.endianness = 2147549746u",
    "seed 8: screen->caps.point_size_fixed = 2147549747u",
    "seed 8: screen->caps.min_line_width = 1564.25f",
    "seed 8: screen->caps.min_line_width_aa = 1565.25f",
    "seed 8: screen->caps.max_line_width = 1566.25f",
    "seed 8: screen->caps.max_line_width_aa = 1567.25f",
    "seed 8: screen->caps.line_width_granularity = 1568.25f",
    "seed 8: screen->caps.min_point_size = 1569.25f",
    "seed 8: screen->caps.min_point_size_aa = 1570.25f",
    "seed 8: screen->caps.max_point_size = 1571.25f",
    "seed 8: screen->caps.max_point_size_aa = 1572.25f",
    "seed 8: screen->caps.point_size_granularity = 1573.25f",
    "seed 8: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 8: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 8: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 8: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 8: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 8: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 8: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 8: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 8: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 8: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 8: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 8: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 8: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 8: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 8: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 8: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 8: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 8: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 8: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 8: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 8: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 8: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 8: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 8: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 8: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 1",
    "seed 8: screen->caps.mesh.mesh_prefers_compact_vertex_output = 1",
    "seed 8: screen->caps.mesh.mesh_prefers_compact_primitive_output = 1",
    "seed 8: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 8: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 8: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 8: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 8: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 8: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 8: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 8: screen->caps.mesh.pipeline_statistic_queries = 1",
    "seed 8: screen->compute_caps.address_bits = 2147549800u",
    "seed 8: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 8: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 8: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 8: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 8: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 8: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 8: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 8: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 8: screen->compute_caps.max_local_size = 2147549809u",
    "seed 8: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 8: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 8: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 8: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 8: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 8: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 8: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 9: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 9: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 9: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 9: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 9: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 9: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 9: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 9: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 9: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 9: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 9: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 9: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 9: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 9: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 9: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 9: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 9: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 9: screen->shader_caps[0].cont_supported = 0",
    "seed 9: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[0].subroutines = 0",
    "seed 9: screen->shader_caps[0].integers = 0",
    "seed 9: screen->shader_caps[0].int64_atomics = 0",
    "seed 9: screen->shader_caps[0].fp16 = 0",
    "seed 9: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[0].int16 = 0",
    "seed 9: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[0].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[0].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[0].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 9: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 9: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 9: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 9: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 9: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 9: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 9: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 9: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 9: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 9: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 9: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 9: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 9: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 9: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 9: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 9: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 9: screen->shader_caps[1].cont_supported = 0",
    "seed 9: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[1].subroutines = 0",
    "seed 9: screen->shader_caps[1].integers = 0",
    "seed 9: screen->shader_caps[1].int64_atomics = 0",
    "seed 9: screen->shader_caps[1].fp16 = 0",
    "seed 9: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[1].int16 = 0",
    "seed 9: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[1].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[1].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[1].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 9: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 9: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 9: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 9: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 9: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 9: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 9: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 9: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 9: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 9: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 9: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 9: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 9: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 9: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 9: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 9: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 9: screen->shader_caps[2].cont_supported = 0",
    "seed 9: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[2].subroutines = 0",
    "seed 9: screen->shader_caps[2].integers = 0",
    "seed 9: screen->shader_caps[2].int64_atomics = 0",
    "seed 9: screen->shader_caps[2].fp16 = 0",
    "seed 9: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[2].int16 = 0",
    "seed 9: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[2].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[2].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[2].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 9: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 9: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 9: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 9: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 9: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 9: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 9: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 9: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 9: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 9: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 9: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 9: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 9: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 9: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 9: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 9: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 9: screen->shader_caps[3].cont_supported = 0",
    "seed 9: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[3].subroutines = 0",
    "seed 9: screen->shader_caps[3].integers = 0",
    "seed 9: screen->shader_caps[3].int64_atomics = 0",
    "seed 9: screen->shader_caps[3].fp16 = 0",
    "seed 9: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[3].int16 = 0",
    "seed 9: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[3].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[3].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[3].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 9: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 9: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 9: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 9: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 9: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 9: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 9: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 9: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 9: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 9: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 9: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 9: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 9: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 9: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 9: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 9: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 9: screen->shader_caps[4].cont_supported = 0",
    "seed 9: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[4].subroutines = 0",
    "seed 9: screen->shader_caps[4].integers = 0",
    "seed 9: screen->shader_caps[4].int64_atomics = 0",
    "seed 9: screen->shader_caps[4].fp16 = 0",
    "seed 9: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[4].int16 = 0",
    "seed 9: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[4].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[4].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[4].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 9: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 9: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 9: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 9: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 9: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 9: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 9: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 9: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 9: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 9: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 9: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 9: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 9: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 9: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 9: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 9: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 9: screen->shader_caps[5].cont_supported = 0",
    "seed 9: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[5].subroutines = 0",
    "seed 9: screen->shader_caps[5].integers = 0",
    "seed 9: screen->shader_caps[5].int64_atomics = 0",
    "seed 9: screen->shader_caps[5].fp16 = 0",
    "seed 9: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[5].int16 = 0",
    "seed 9: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[5].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[5].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[5].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 9: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 9: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 9: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 9: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 9: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 9: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 9: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 9: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 9: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 9: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 9: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 9: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 9: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 9: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 9: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 9: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 9: screen->shader_caps[6].cont_supported = 0",
    "seed 9: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[6].subroutines = 0",
    "seed 9: screen->shader_caps[6].integers = 0",
    "seed 9: screen->shader_caps[6].int64_atomics = 0",
    "seed 9: screen->shader_caps[6].fp16 = 0",
    "seed 9: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[6].int16 = 0",
    "seed 9: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[6].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[6].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[6].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 9: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 9: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 9: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 9: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 9: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 9: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 9: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 9: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 9: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 9: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 9: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 9: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 9: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 9: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 9: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 9: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 9: screen->shader_caps[7].cont_supported = 0",
    "seed 9: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 9: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 9: screen->shader_caps[7].subroutines = 0",
    "seed 9: screen->shader_caps[7].integers = 0",
    "seed 9: screen->shader_caps[7].int64_atomics = 0",
    "seed 9: screen->shader_caps[7].fp16 = 0",
    "seed 9: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 9: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 9: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 9: screen->shader_caps[7].int16 = 0",
    "seed 9: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 9: screen->shader_caps[7].glsl_16bit_load_dst = 0",
    "seed 9: screen->shader_caps[7].tgsi_sqrt_supported = 0",
    "seed 9: screen->shader_caps[7].tgsi_any_inout_decl_range = 0",
    "seed 9: screen->caps.graphics = 0",
    "seed 9: screen->caps.npot_textures = 0",
    "seed 9: screen->caps.anisotropic_filter = 0",
    "seed 9: screen->caps.occlusion_query = 0",
    "seed 9: screen->caps.query_time_elapsed = 0",
    "seed 9: screen->caps.texture_shadow_map = 0",
    "seed 9: screen->caps.texture_swizzle = 0",
    "seed 9: screen->caps.texture_mirror_clamp = 0",
    "seed 9: screen->caps.blend_equation_separate = 0",
    "seed 9: screen->caps.primitive_restart = 0",
    "seed 9: screen->caps.primitive_restart_fixed_index = 0",
    "seed 9: screen->caps.indep_blend_enable = 0",
    "seed 9: screen->caps.indep_blend_func = 0",
    "seed 9: screen->caps.fs_coord_origin_upper_left = 0",
    "seed 9: screen->caps.fs_coord_origin_lower_left = 0",
    "seed 9: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 9: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 9: screen->caps.depth_clip_disable = 0",
    "seed 9: screen->caps.depth_clip_disable_separate = 0",
    "seed 9: screen->caps.depth_clamp_enable = 0",
    "seed 9: screen->caps.shader_stencil_export = 0",
    "seed 9: screen->caps.vs_instanceid = 0",
    "seed 9: screen->caps.vertex_element_instance_divisor = 0",
    "seed 9: screen->caps.fragment_color_clamped = 0",
    "seed 9: screen->caps.mixed_colorbuffer_formats = 0",
    "seed 9: screen->caps.seamless_cube_map = 0",
    "seed 9: screen->caps.seamless_cube_map_per_texture = 0",
    "seed 9: screen->caps.conditional_render = 0",
    "seed 9: screen->caps.texture_barrier = 0",
    "seed 9: screen->caps.stream_output_pause_resume = 0",
    "seed 9: screen->caps.tgsi_can_compact_constants = 0",
    "seed 9: screen->caps.vertex_color_unclamped = 0",
    "seed 9: screen->caps.vertex_color_clamped = 0",
    "seed 9: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 9: screen->caps.compute = 0",
    "seed 9: screen->caps.start_instance = 0",
    "seed 9: screen->caps.query_timestamp = 0",
    "seed 9: screen->caps.texture_multisample = 0",
    "seed 9: screen->caps.cube_map_array = 0",
    "seed 9: screen->caps.texture_buffer_objects = 0",
    "seed 9: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 9: screen->caps.tgsi_texcoord = 0",
    "seed 9: screen->caps.query_pipeline_statistics = 0",
    "seed 9: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 9: screen->caps.vs_layer_viewport = 0",
    "seed 9: screen->caps.texture_gather_sm5 = 0",
    "seed 9: screen->caps.fake_sw_msaa = 0",
    "seed 9: screen->caps.texture_query_lod = 0",
    "seed 9: screen->caps.sample_shading = 0",
    "seed 9: screen->caps.texture_gather_offsets = 0",
    "seed 9: screen->caps.vs_window_space_position = 0",
    "seed 9: screen->caps.draw_indirect = 0",
    "seed 9: screen->caps.fs_fine_derivative = 0",
    "seed 9: screen->caps.uma = 0",
    "seed 9: screen->caps.conditional_render_inverted = 0",
    "seed 9: screen->caps.sampler_view_target = 0",
    "seed 9: screen->caps.clip_halfz = 0",
    "seed 9: screen->caps.polygon_offset_clamp = 0",
    "seed 9: screen->caps.multisample_z_resolve = 0",
    "seed 9: screen->caps.resource_from_user_memory = 0",
    "seed 9: screen->caps.resource_from_user_memory_compute_only = 0",
    "seed 9: screen->caps.device_reset_status_query = 0",
    "seed 9: screen->caps.texture_float_linear = 0",
    "seed 9: screen->caps.texture_half_float_linear = 0",
    "seed 9: screen->caps.depth_bounds_test = 0",
    "seed 9: screen->caps.native_fp32_depth = 0",
    "seed 9: screen->caps.texture_query_samples = 0",
    "seed 9: screen->caps.force_persample_interp = 0",
    "seed 9: screen->caps.shareable_shaders = 0",
    "seed 9: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 9: screen->caps.clear_scissored = 0",
    "seed 9: screen->caps.clear_masked = 0",
    "seed 9: screen->caps.draw_parameters = 0",
    "seed 9: screen->caps.shader_pack_half_float = 0",
    "seed 9: screen->caps.multi_draw_indirect = 0",
    "seed 9: screen->caps.multi_draw_indirect_params = 0",
    "seed 9: screen->caps.multi_draw_indirect_partial_stride = 0",
    "seed 9: screen->caps.fs_position_is_sysval = 0",
    "seed 9: screen->caps.fs_point_is_sysval = 0",
    "seed 9: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 9: screen->caps.invalidate_buffer = 0",
    "seed 9: screen->caps.generate_mipmap = 0",
    "seed 9: screen->caps.string_marker = 0",
    "seed 9: screen->caps.surface_no_compress = 0",
    "seed 9: screen->caps.surface_reinterpret_blocks = 0",
    "seed 9: screen->caps.compressed_surface_reinterpret_blocks_layered = 0",
    "seed 9: screen->caps.query_buffer_object = 0",
    "seed 9: screen->caps.query_memory_info = 0",
    "seed 9: screen->caps.framebuffer_no_attachment = 0",
    "seed 9: screen->caps.robust_buffer_access_behavior = 0",
    "seed 9: screen->caps.cull_distance = 0",
    "seed 9: screen->caps.shader_group_vote = 0",
    "seed 9: screen->caps.shader_array_components = 0",
    "seed 9: screen->caps.stream_output_interleave_buffers = 0",
    "seed 9: screen->caps.native_fence_fd = 0",
    "seed 9: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 9: screen->caps.legacy_math_rules = 0",
    "seed 9: screen->caps.fp16 = 0",
    "seed 9: screen->caps.doubles = 0",
    "seed 9: screen->caps.int64 = 0",
    "seed 9: screen->caps.shader_clock = 0",
    "seed 9: screen->caps.shader_realtime_clock = 0",
    "seed 9: screen->caps.polygon_mode_fill_rectangle = 0",
    "seed 9: screen->caps.shader_ballot = 0",
    "seed 9: screen->caps.tes_layer_viewport = 0",
    "seed 9: screen->caps.can_bind_const_buffer_as_vertex = 0",
    "seed 9: screen->caps.allow_mapped_buffers_during_execution = 0",
    "seed 9: screen->caps.post_depth_coverage = 0",
    "seed 9: screen->caps.bindless_texture = 0",
    "seed 9: screen->caps.nir_samplers_as_deref = 0",
    "seed 9: screen->caps.query_so_overflow = 0",
    "seed 9: screen->caps.memobj = 0",
    "seed 9: screen->caps.load_constbuf = 0",
    "seed 9: screen->caps.tile_raster_order = 0",
    "seed 9: screen->caps.signed_vertex_buffer_offset = 0",
    "seed 9: screen->caps.fence_signal = 0",
    "seed 9: screen->caps.packed_uniforms = 0",
    "seed 9: screen->caps.conservative_raster_post_snap_triangles = 0",
    "seed 9: screen->caps.conservative_raster_post_snap_points_lines = 0",
    "seed 9: screen->caps.conservative_raster_pre_snap_triangles = 0",
    "seed 9: screen->caps.conservative_raster_pre_snap_points_lines = 0",
    "seed 9: screen->caps.conservative_raster_post_depth_coverage = 0",
    "seed 9: screen->caps.conservative_raster_inner_coverage = 0",
    "seed 9: screen->caps.programmable_sample_locations = 0",
    "seed 9: screen->caps.texture_mirror_clamp_to_edge = 0",
    "seed 9: screen->caps.surface_sample_count = 0",
    "seed 9: screen->caps.image_atomic_float_add = 0",
    "seed 9: screen->caps.query_pipeline_statistics_single = 1",
    "seed 9: screen->caps.dest_surface_srgb_control = 1",
    "seed 9: screen->caps.compute_grid_info_last_block = 1",
    "seed 9: screen->caps.compute_shader_derivatives = 1",
    "seed 9: screen->caps.image_load_formatted = 1",
    "seed 9: screen->caps.image_store_formatted = 1",
    "seed 9: screen->caps.throttle = 1",
    "seed 9: screen->caps.cl_gl_sharing = 1",
    "seed 9: screen->caps.prefer_compute_for_multimedia = 1",
    "seed 9: screen->caps.fragment_shader_interlock = 1",
    "seed 9: screen->caps.fbfetch_coherent = 1",
    "seed 9: screen->caps.atomic_float_minmax = 1",
    "seed 9: screen->caps.fragment_shader_texture_lod = 1",
    "seed 9: screen->caps.fragment_shader_derivatives = 1",
    "seed 9: screen->caps.fragment_shader_depth = 1",
    "seed 9: screen->caps.texture_shadow_lod = 1",
    "seed 9: screen->caps.shader_samples_identical = 1",
    "seed 9: screen->caps.image_atomic_inc_wrap = 1",
    "seed 9: screen->caps.prefer_imm_arrays_as_constbuf = 1",
    "seed 9: screen->caps.gl_spirv = 1",
    "seed 9: screen->caps.gl_spirv_variable_pointers = 1",
    "seed 9: screen->caps.demote_to_helper_invocation = 1",
    "seed 9: screen->caps.tgsi_tg4_component_in_swizzle = 1",
    "seed 9: screen->caps.flatshade = 1",
    "seed 9: screen->caps.alpha_test = 1",
    "seed 9: screen->caps.two_sided_color = 1",
    "seed 9: screen->caps.opencl_integer_functions = 1",
    "seed 9: screen->caps.integer_multiply_32x16 = 1",
    "seed 9: screen->caps.frontend_noop = 1",
    "seed 9: screen->caps.nir_images_as_deref = 1",
    "seed 9: screen->caps.packed_stream_output = 1",
    "seed 9: screen->caps.viewport_transform_lowered = 1",
    "seed 9: screen->caps.psiz_clamped = 1",
    "seed 9: screen->caps.viewport_swizzle = 1",
    "seed 9: screen->caps.system_svm = 1",
    "seed 9: screen->caps.viewport_mask = 1",
    "seed 9: screen->caps.alpha_to_coverage_dither_control = 1",
    "seed 9: screen->caps.map_unsynchronized_thread_safe = 1",
    "seed 9: screen->caps.nir_atomics_as_deref = 1",
    "seed 9: screen->caps.no_clip_on_copy_tex = 1",
    "seed 9: screen->caps.shader_atomic_int64 = 1",
    "seed 9: screen->caps.device_protected_surface = 1",
    "seed 9: screen->caps.prefer_real_buffer_in_constbuf0 = 1",
    "seed 9: screen->caps.gl_clamp = 1",
    "seed 9: screen->caps.texrect = 1",
    "seed 9: screen->caps.sampler_reduction_minmax = 1",
    "seed 9: screen->caps.sampler_reduction_minmax_arb = 1",
    "seed 9: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 9: screen->caps.emulate_nonfixed_primitive_restart = 1",
    "seed 9: screen->caps.prefer_back_buffer_reuse = 1",
    "seed 9: screen->caps.draw_vertex_state = 1",
    "seed 9: screen->caps.prefer_pot_aligned_varyings = 1",
    "seed 9: screen->caps.sparse_texture_full_array_cube_mipmaps = 1",
    "seed 9: screen->caps.query_sparse_texture_residency = 1",
    "seed 9: screen->caps.clamp_sparse_texture_lod = 1",
    "seed 9: screen->caps.allow_draw_out_of_order = 1",
    "seed 9: screen->caps.hardware_gl_select = 1",
    "seed 9: screen->caps.dithering = 1",
    "seed 9: screen->caps.fbfetch_zs = 1",
    "seed 9: screen->caps.timeline_semaphore_import = 1",
    "seed 9: screen->caps.device_protected_context = 1",
    "seed 9: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 9: screen->caps.null_textures = 1",
    "seed 9: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 9: screen->caps.validate_all_dirty_states = 1",
    "seed 9: screen->caps.has_const_bw = 1",
    "seed 9: screen->caps.performance_monitor = 1",
    "seed 9: screen->caps.texture_sampler_independent = 1",
    "seed 9: screen->caps.astc_decode_mode = 1",
    "seed 9: screen->caps.shader_subgroup_quad_all_stages = 1",
    "seed 9: screen->caps.call_finalize_nir_in_linker = 1",
    "seed 9: screen->caps.mesh_shader = 1",
    "seed 9: screen->caps.representative_fragment_test = 1",
    "seed 9: screen->caps.prefer_persp = 1",
    "seed 9: screen->caps.blit_3d = 1",
    "seed 9: screen->caps.glsl_bindless_handles_are_32bit = 1",
    "seed 9: screen->caps.polygon_stipple = 1",
    "seed 9: screen->caps.disable_custom_border_color_caching = 1",
    "seed 9: screen->caps.needs_split_planar_samplers = 1",
    "seed 9: screen->caps.accelerated = -66001",
    "seed 9: screen->caps.min_texel_offset = -66002",
    "seed 9: screen->caps.max_texel_offset = -66003",
    "seed 9: screen->caps.min_texture_gather_offset = -66004",
    "seed 9: screen->caps.max_texture_gather_offset = -66005",
    "seed 9: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 9: screen->caps.max_render_targets = 2147549655u",
    "seed 9: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 9: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 9: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 9: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 9: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 9: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 9: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 9: screen->caps.glsl_feature_level = 2147549663u",
    "seed 9: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 9: screen->caps.essl_feature_level = 2147549665u",
    "seed 9: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 9: screen->caps.timer_resolution = 2147549667u",
    "seed 9: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 9: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 9: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 9: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 9: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 9: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 9: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 9: screen->caps.max_viewports = 2147549675u",
    "seed 9: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 9: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 9: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 9: screen->caps.max_vertex_streams = 2147549679u",
    "seed 9: screen->caps.vendor_id = 2147549680u",
    "seed 9: screen->caps.device_id = 2147549681u",
    "seed 9: screen->caps.video_memory = 2147549682u",
    "seed 9: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 9: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 9: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 9: screen->caps.pci_group = 2147549686u",
    "seed 9: screen->caps.pci_bus = 2147549687u",
    "seed 9: screen->caps.pci_device = 2147549688u",
    "seed 9: screen->caps.pci_function = 2147549689u",
    "seed 9: screen->caps.max_window_rectangles = 2147549690u",
    "seed 9: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 9: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 9: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 9: screen->caps.fbfetch = 2147549694u",
    "seed 9: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 9: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 9: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 9: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 9: screen->caps.context_priority_mask = 2147549699u",
    "seed 9: screen->caps.constbuf0_flags = 2147549700u",
    "seed 9: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 9: screen->caps.max_gs_invocations = 2147549702u",
    "seed 9: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 9: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 9: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 9: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 9: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 9: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 9: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 9: screen->caps.max_varyings = 2147549710u",
    "seed 9: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 9: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 9: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 9: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 9: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 9: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 9: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 9: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 9: screen->caps.dmabuf = 2147549719u",
    "seed 9: screen->caps.clip_planes = 2147549720u",
    "seed 9: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 9: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 9: screen->caps.glsl_zero_init = 2147549723u",
    "seed 9: screen->caps.max_texture_mb = 2147549724u",
    "seed 9: screen->caps.supported_prim_modes = 2147549725u",
    "seed 9: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 9: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 9: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 9: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 9: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 9: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 9: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 9: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 9: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 9: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 9: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 9: screen->caps.multiview = 2147549737u",
    "seed 9: screen->caps.max_label_length = 2147549738u",
    "seed 9: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 9: screen->caps.map_client_pointer = 2147549740u",
    "seed 9: screen->caps.min_vma = 9223372041149743661ull",
    "seed 9: screen->caps.max_vma = 9223372041149743662ull",
    "seed 9: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 9: screen->caps.device_type = 2147549744u",
    "seed 9: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 9: screen->caps.endianness = 2147549746u",
    "seed 9: screen->caps.point_size_fixed = 2147549747u",
    "seed 9: screen->caps.min_line_width = 1564.25f",
    "seed 9: screen->caps.min_line_width_aa = 1565.25f",
    "seed 9: screen->caps.max_line_width = 1566.25f",
    "seed 9: screen->caps.max_line_width_aa = 1567.25f",
    "seed 9: screen->caps.line_width_granularity = 1568.25f",
    "seed 9: screen->caps.min_point_size = 1569.25f",
    "seed 9: screen->caps.min_point_size_aa = 1570.25f",
    "seed 9: screen->caps.max_point_size = 1571.25f",
    "seed 9: screen->caps.max_point_size_aa = 1572.25f",
    "seed 9: screen->caps.point_size_granularity = 1573.25f",
    "seed 9: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 9: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 9: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 9: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 9: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 9: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 9: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 9: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 9: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 9: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 9: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 9: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 9: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 9: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 9: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 9: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 9: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 9: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 9: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 9: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 9: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 9: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 9: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 9: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 9: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 1",
    "seed 9: screen->caps.mesh.mesh_prefers_compact_vertex_output = 1",
    "seed 9: screen->caps.mesh.mesh_prefers_compact_primitive_output = 1",
    "seed 9: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 9: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 9: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 9: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 9: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 9: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 9: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 9: screen->caps.mesh.pipeline_statistic_queries = 1",
    "seed 9: screen->compute_caps.address_bits = 2147549800u",
    "seed 9: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 9: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 9: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 9: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 9: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 9: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 9: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 9: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 9: screen->compute_caps.max_local_size = 2147549809u",
    "seed 9: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 9: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 9: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 9: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 9: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 9: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 9: screen->compute_caps.max_global_size = 9223372041149743736ull",
    "seed 10: screen->shader_caps[0].max_instructions = 2147549187u",
    "seed 10: screen->shader_caps[0].max_alu_instructions = 2147549188u",
    "seed 10: screen->shader_caps[0].max_tex_instructions = 2147549189u",
    "seed 10: screen->shader_caps[0].max_tex_indirections = 2147549190u",
    "seed 10: screen->shader_caps[0].max_control_flow_depth = 2147549191u",
    "seed 10: screen->shader_caps[0].max_inputs = 2147549192u",
    "seed 10: screen->shader_caps[0].max_outputs = 2147549193u",
    "seed 10: screen->shader_caps[0].max_const_buffer0_size = 2147549194u",
    "seed 10: screen->shader_caps[0].max_const_buffers = 2147549195u",
    "seed 10: screen->shader_caps[0].max_temps = 2147549196u",
    "seed 10: screen->shader_caps[0].max_texture_samplers = 2147549197u",
    "seed 10: screen->shader_caps[0].max_sampler_views = 2147549198u",
    "seed 10: screen->shader_caps[0].max_shader_buffers = 2147549199u",
    "seed 10: screen->shader_caps[0].max_shader_images = 2147549200u",
    "seed 10: screen->shader_caps[0].max_hw_atomic_counters = 2147549201u",
    "seed 10: screen->shader_caps[0].max_hw_atomic_counter_buffers = 2147549202u",
    "seed 10: screen->shader_caps[0].supported_irs = 2147549203u",
    "seed 10: screen->shader_caps[0].cont_supported = 0",
    "seed 10: screen->shader_caps[0].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[0].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[0].subroutines = 0",
    "seed 10: screen->shader_caps[0].integers = 0",
    "seed 10: screen->shader_caps[0].int64_atomics = 0",
    "seed 10: screen->shader_caps[0].fp16 = 0",
    "seed 10: screen->shader_caps[0].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[0].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[0].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[0].int16 = 0",
    "seed 10: screen->shader_caps[0].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[0].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[0].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[0].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->shader_caps[1].max_instructions = 2147549219u",
    "seed 10: screen->shader_caps[1].max_alu_instructions = 2147549220u",
    "seed 10: screen->shader_caps[1].max_tex_instructions = 2147549221u",
    "seed 10: screen->shader_caps[1].max_tex_indirections = 2147549222u",
    "seed 10: screen->shader_caps[1].max_control_flow_depth = 2147549223u",
    "seed 10: screen->shader_caps[1].max_inputs = 2147549224u",
    "seed 10: screen->shader_caps[1].max_outputs = 2147549225u",
    "seed 10: screen->shader_caps[1].max_const_buffer0_size = 2147549226u",
    "seed 10: screen->shader_caps[1].max_const_buffers = 2147549227u",
    "seed 10: screen->shader_caps[1].max_temps = 2147549228u",
    "seed 10: screen->shader_caps[1].max_texture_samplers = 2147549229u",
    "seed 10: screen->shader_caps[1].max_sampler_views = 2147549230u",
    "seed 10: screen->shader_caps[1].max_shader_buffers = 2147549231u",
    "seed 10: screen->shader_caps[1].max_shader_images = 2147549232u",
    "seed 10: screen->shader_caps[1].max_hw_atomic_counters = 2147549233u",
    "seed 10: screen->shader_caps[1].max_hw_atomic_counter_buffers = 2147549234u",
    "seed 10: screen->shader_caps[1].supported_irs = 2147549235u",
    "seed 10: screen->shader_caps[1].cont_supported = 0",
    "seed 10: screen->shader_caps[1].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[1].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[1].subroutines = 0",
    "seed 10: screen->shader_caps[1].integers = 0",
    "seed 10: screen->shader_caps[1].int64_atomics = 0",
    "seed 10: screen->shader_caps[1].fp16 = 0",
    "seed 10: screen->shader_caps[1].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[1].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[1].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[1].int16 = 0",
    "seed 10: screen->shader_caps[1].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[1].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[1].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[1].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->shader_caps[2].max_instructions = 2147549251u",
    "seed 10: screen->shader_caps[2].max_alu_instructions = 2147549252u",
    "seed 10: screen->shader_caps[2].max_tex_instructions = 2147549253u",
    "seed 10: screen->shader_caps[2].max_tex_indirections = 2147549254u",
    "seed 10: screen->shader_caps[2].max_control_flow_depth = 2147549255u",
    "seed 10: screen->shader_caps[2].max_inputs = 2147549256u",
    "seed 10: screen->shader_caps[2].max_outputs = 2147549257u",
    "seed 10: screen->shader_caps[2].max_const_buffer0_size = 2147549258u",
    "seed 10: screen->shader_caps[2].max_const_buffers = 2147549259u",
    "seed 10: screen->shader_caps[2].max_temps = 2147549260u",
    "seed 10: screen->shader_caps[2].max_texture_samplers = 2147549261u",
    "seed 10: screen->shader_caps[2].max_sampler_views = 2147549262u",
    "seed 10: screen->shader_caps[2].max_shader_buffers = 2147549263u",
    "seed 10: screen->shader_caps[2].max_shader_images = 2147549264u",
    "seed 10: screen->shader_caps[2].max_hw_atomic_counters = 2147549265u",
    "seed 10: screen->shader_caps[2].max_hw_atomic_counter_buffers = 2147549266u",
    "seed 10: screen->shader_caps[2].supported_irs = 2147549267u",
    "seed 10: screen->shader_caps[2].cont_supported = 0",
    "seed 10: screen->shader_caps[2].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[2].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[2].subroutines = 0",
    "seed 10: screen->shader_caps[2].integers = 0",
    "seed 10: screen->shader_caps[2].int64_atomics = 0",
    "seed 10: screen->shader_caps[2].fp16 = 0",
    "seed 10: screen->shader_caps[2].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[2].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[2].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[2].int16 = 0",
    "seed 10: screen->shader_caps[2].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[2].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[2].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[2].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->shader_caps[3].max_instructions = 2147549283u",
    "seed 10: screen->shader_caps[3].max_alu_instructions = 2147549284u",
    "seed 10: screen->shader_caps[3].max_tex_instructions = 2147549285u",
    "seed 10: screen->shader_caps[3].max_tex_indirections = 2147549286u",
    "seed 10: screen->shader_caps[3].max_control_flow_depth = 2147549287u",
    "seed 10: screen->shader_caps[3].max_inputs = 2147549288u",
    "seed 10: screen->shader_caps[3].max_outputs = 2147549289u",
    "seed 10: screen->shader_caps[3].max_const_buffer0_size = 2147549290u",
    "seed 10: screen->shader_caps[3].max_const_buffers = 2147549291u",
    "seed 10: screen->shader_caps[3].max_temps = 2147549292u",
    "seed 10: screen->shader_caps[3].max_texture_samplers = 2147549293u",
    "seed 10: screen->shader_caps[3].max_sampler_views = 2147549294u",
    "seed 10: screen->shader_caps[3].max_shader_buffers = 2147549295u",
    "seed 10: screen->shader_caps[3].max_shader_images = 2147549296u",
    "seed 10: screen->shader_caps[3].max_hw_atomic_counters = 2147549297u",
    "seed 10: screen->shader_caps[3].max_hw_atomic_counter_buffers = 2147549298u",
    "seed 10: screen->shader_caps[3].supported_irs = 2147549299u",
    "seed 10: screen->shader_caps[3].cont_supported = 0",
    "seed 10: screen->shader_caps[3].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[3].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[3].subroutines = 0",
    "seed 10: screen->shader_caps[3].integers = 0",
    "seed 10: screen->shader_caps[3].int64_atomics = 0",
    "seed 10: screen->shader_caps[3].fp16 = 0",
    "seed 10: screen->shader_caps[3].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[3].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[3].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[3].int16 = 0",
    "seed 10: screen->shader_caps[3].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[3].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[3].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[3].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->shader_caps[4].max_instructions = 2147549315u",
    "seed 10: screen->shader_caps[4].max_alu_instructions = 2147549316u",
    "seed 10: screen->shader_caps[4].max_tex_instructions = 2147549317u",
    "seed 10: screen->shader_caps[4].max_tex_indirections = 2147549318u",
    "seed 10: screen->shader_caps[4].max_control_flow_depth = 2147549319u",
    "seed 10: screen->shader_caps[4].max_inputs = 2147549320u",
    "seed 10: screen->shader_caps[4].max_outputs = 2147549321u",
    "seed 10: screen->shader_caps[4].max_const_buffer0_size = 2147549322u",
    "seed 10: screen->shader_caps[4].max_const_buffers = 2147549323u",
    "seed 10: screen->shader_caps[4].max_temps = 2147549324u",
    "seed 10: screen->shader_caps[4].max_texture_samplers = 2147549325u",
    "seed 10: screen->shader_caps[4].max_sampler_views = 2147549326u",
    "seed 10: screen->shader_caps[4].max_shader_buffers = 2147549327u",
    "seed 10: screen->shader_caps[4].max_shader_images = 2147549328u",
    "seed 10: screen->shader_caps[4].max_hw_atomic_counters = 2147549329u",
    "seed 10: screen->shader_caps[4].max_hw_atomic_counter_buffers = 2147549330u",
    "seed 10: screen->shader_caps[4].supported_irs = 2147549331u",
    "seed 10: screen->shader_caps[4].cont_supported = 0",
    "seed 10: screen->shader_caps[4].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[4].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[4].subroutines = 0",
    "seed 10: screen->shader_caps[4].integers = 0",
    "seed 10: screen->shader_caps[4].int64_atomics = 0",
    "seed 10: screen->shader_caps[4].fp16 = 0",
    "seed 10: screen->shader_caps[4].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[4].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[4].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[4].int16 = 0",
    "seed 10: screen->shader_caps[4].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[4].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[4].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[4].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->shader_caps[5].max_instructions = 2147549347u",
    "seed 10: screen->shader_caps[5].max_alu_instructions = 2147549348u",
    "seed 10: screen->shader_caps[5].max_tex_instructions = 2147549349u",
    "seed 10: screen->shader_caps[5].max_tex_indirections = 2147549350u",
    "seed 10: screen->shader_caps[5].max_control_flow_depth = 2147549351u",
    "seed 10: screen->shader_caps[5].max_inputs = 2147549352u",
    "seed 10: screen->shader_caps[5].max_outputs = 2147549353u",
    "seed 10: screen->shader_caps[5].max_const_buffer0_size = 2147549354u",
    "seed 10: screen->shader_caps[5].max_const_buffers = 2147549355u",
    "seed 10: screen->shader_caps[5].max_temps = 2147549356u",
    "seed 10: screen->shader_caps[5].max_texture_samplers = 2147549357u",
    "seed 10: screen->shader_caps[5].max_sampler_views = 2147549358u",
    "seed 10: screen->shader_caps[5].max_shader_buffers = 2147549359u",
    "seed 10: screen->shader_caps[5].max_shader_images = 2147549360u",
    "seed 10: screen->shader_caps[5].max_hw_atomic_counters = 2147549361u",
    "seed 10: screen->shader_caps[5].max_hw_atomic_counter_buffers = 2147549362u",
    "seed 10: screen->shader_caps[5].supported_irs = 2147549363u",
    "seed 10: screen->shader_caps[5].cont_supported = 0",
    "seed 10: screen->shader_caps[5].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[5].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[5].subroutines = 0",
    "seed 10: screen->shader_caps[5].integers = 0",
    "seed 10: screen->shader_caps[5].int64_atomics = 0",
    "seed 10: screen->shader_caps[5].fp16 = 0",
    "seed 10: screen->shader_caps[5].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[5].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[5].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[5].int16 = 0",
    "seed 10: screen->shader_caps[5].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[5].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[5].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[5].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->shader_caps[6].max_instructions = 2147549379u",
    "seed 10: screen->shader_caps[6].max_alu_instructions = 2147549380u",
    "seed 10: screen->shader_caps[6].max_tex_instructions = 2147549381u",
    "seed 10: screen->shader_caps[6].max_tex_indirections = 2147549382u",
    "seed 10: screen->shader_caps[6].max_control_flow_depth = 2147549383u",
    "seed 10: screen->shader_caps[6].max_inputs = 2147549384u",
    "seed 10: screen->shader_caps[6].max_outputs = 2147549385u",
    "seed 10: screen->shader_caps[6].max_const_buffer0_size = 2147549386u",
    "seed 10: screen->shader_caps[6].max_const_buffers = 2147549387u",
    "seed 10: screen->shader_caps[6].max_temps = 2147549388u",
    "seed 10: screen->shader_caps[6].max_texture_samplers = 2147549389u",
    "seed 10: screen->shader_caps[6].max_sampler_views = 2147549390u",
    "seed 10: screen->shader_caps[6].max_shader_buffers = 2147549391u",
    "seed 10: screen->shader_caps[6].max_shader_images = 2147549392u",
    "seed 10: screen->shader_caps[6].max_hw_atomic_counters = 2147549393u",
    "seed 10: screen->shader_caps[6].max_hw_atomic_counter_buffers = 2147549394u",
    "seed 10: screen->shader_caps[6].supported_irs = 2147549395u",
    "seed 10: screen->shader_caps[6].cont_supported = 0",
    "seed 10: screen->shader_caps[6].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[6].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[6].subroutines = 0",
    "seed 10: screen->shader_caps[6].integers = 0",
    "seed 10: screen->shader_caps[6].int64_atomics = 0",
    "seed 10: screen->shader_caps[6].fp16 = 0",
    "seed 10: screen->shader_caps[6].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[6].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[6].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[6].int16 = 0",
    "seed 10: screen->shader_caps[6].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[6].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[6].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[6].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->shader_caps[7].max_instructions = 2147549411u",
    "seed 10: screen->shader_caps[7].max_alu_instructions = 2147549412u",
    "seed 10: screen->shader_caps[7].max_tex_instructions = 2147549413u",
    "seed 10: screen->shader_caps[7].max_tex_indirections = 2147549414u",
    "seed 10: screen->shader_caps[7].max_control_flow_depth = 2147549415u",
    "seed 10: screen->shader_caps[7].max_inputs = 2147549416u",
    "seed 10: screen->shader_caps[7].max_outputs = 2147549417u",
    "seed 10: screen->shader_caps[7].max_const_buffer0_size = 2147549418u",
    "seed 10: screen->shader_caps[7].max_const_buffers = 2147549419u",
    "seed 10: screen->shader_caps[7].max_temps = 2147549420u",
    "seed 10: screen->shader_caps[7].max_texture_samplers = 2147549421u",
    "seed 10: screen->shader_caps[7].max_sampler_views = 2147549422u",
    "seed 10: screen->shader_caps[7].max_shader_buffers = 2147549423u",
    "seed 10: screen->shader_caps[7].max_shader_images = 2147549424u",
    "seed 10: screen->shader_caps[7].max_hw_atomic_counters = 2147549425u",
    "seed 10: screen->shader_caps[7].max_hw_atomic_counter_buffers = 2147549426u",
    "seed 10: screen->shader_caps[7].supported_irs = 2147549427u",
    "seed 10: screen->shader_caps[7].cont_supported = 0",
    "seed 10: screen->shader_caps[7].indirect_temp_addr = 0",
    "seed 10: screen->shader_caps[7].indirect_const_addr = 0",
    "seed 10: screen->shader_caps[7].subroutines = 0",
    "seed 10: screen->shader_caps[7].integers = 0",
    "seed 10: screen->shader_caps[7].int64_atomics = 0",
    "seed 10: screen->shader_caps[7].fp16 = 0",
    "seed 10: screen->shader_caps[7].fp16_derivatives = 0",
    "seed 10: screen->shader_caps[7].fp16_const_buffers = 0",
    "seed 10: screen->shader_caps[7].fp16_no_denorms = 0",
    "seed 10: screen->shader_caps[7].int16 = 0",
    "seed 10: screen->shader_caps[7].glsl_16bit_consts = 0",
    "seed 10: screen->shader_caps[7].glsl_16bit_load_dst = 0",
    "seed 10: screen->shader_caps[7].tgsi_sqrt_supported = 0",
    "seed 10: screen->shader_caps[7].tgsi_any_inout_decl_range = 0",
    "seed 10: screen->caps.graphics = 0",
    "seed 10: screen->caps.npot_textures = 0",
    "seed 10: screen->caps.anisotropic_filter = 0",
    "seed 10: screen->caps.occlusion_query = 0",
    "seed 10: screen->caps.query_time_elapsed = 0",
    "seed 10: screen->caps.texture_shadow_map = 0",
    "seed 10: screen->caps.texture_swizzle = 0",
    "seed 10: screen->caps.texture_mirror_clamp = 0",
    "seed 10: screen->caps.blend_equation_separate = 0",
    "seed 10: screen->caps.primitive_restart = 0",
    "seed 10: screen->caps.primitive_restart_fixed_index = 0",
    "seed 10: screen->caps.indep_blend_enable = 0",
    "seed 10: screen->caps.indep_blend_func = 0",
    "seed 10: screen->caps.fs_coord_origin_upper_left = 0",
    "seed 10: screen->caps.fs_coord_origin_lower_left = 0",
    "seed 10: screen->caps.fs_coord_pixel_center_half_integer = 0",
    "seed 10: screen->caps.fs_coord_pixel_center_integer = 0",
    "seed 10: screen->caps.depth_clip_disable = 0",
    "seed 10: screen->caps.depth_clip_disable_separate = 0",
    "seed 10: screen->caps.depth_clamp_enable = 0",
    "seed 10: screen->caps.shader_stencil_export = 0",
    "seed 10: screen->caps.vs_instanceid = 0",
    "seed 10: screen->caps.vertex_element_instance_divisor = 0",
    "seed 10: screen->caps.fragment_color_clamped = 0",
    "seed 10: screen->caps.mixed_colorbuffer_formats = 0",
    "seed 10: screen->caps.seamless_cube_map = 0",
    "seed 10: screen->caps.seamless_cube_map_per_texture = 0",
    "seed 10: screen->caps.conditional_render = 0",
    "seed 10: screen->caps.texture_barrier = 0",
    "seed 10: screen->caps.stream_output_pause_resume = 0",
    "seed 10: screen->caps.tgsi_can_compact_constants = 0",
    "seed 10: screen->caps.vertex_color_unclamped = 0",
    "seed 10: screen->caps.vertex_color_clamped = 0",
    "seed 10: screen->caps.quads_follow_provoking_vertex_convention = 0",
    "seed 10: screen->caps.compute = 0",
    "seed 10: screen->caps.start_instance = 0",
    "seed 10: screen->caps.query_timestamp = 0",
    "seed 10: screen->caps.texture_multisample = 0",
    "seed 10: screen->caps.cube_map_array = 0",
    "seed 10: screen->caps.texture_buffer_objects = 0",
    "seed 10: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 10: screen->caps.tgsi_texcoord = 0",
    "seed 10: screen->caps.query_pipeline_statistics = 0",
    "seed 10: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 10: screen->caps.vs_layer_viewport = 0",
    "seed 10: screen->caps.texture_gather_sm5 = 0",
    "seed 10: screen->caps.fake_sw_msaa = 0",
    "seed 10: screen->caps.texture_query_lod = 0",
    "seed 10: screen->caps.sample_shading = 0",
    "seed 10: screen->caps.texture_gather_offsets = 0",
    "seed 10: screen->caps.vs_window_space_position = 0",
    "seed 10: screen->caps.draw_indirect = 0",
    "seed 10: screen->caps.fs_fine_derivative = 0",
    "seed 10: screen->caps.uma = 0",
    "seed 10: screen->caps.conditional_render_inverted = 0",
    "seed 10: screen->caps.sampler_view_target = 0",
    "seed 10: screen->caps.clip_halfz = 0",
    "seed 10: screen->caps.polygon_offset_clamp = 0",
    "seed 10: screen->caps.multisample_z_resolve = 0",
    "seed 10: screen->caps.resource_from_user_memory = 0",
    "seed 10: screen->caps.resource_from_user_memory_compute_only = 0",
    "seed 10: screen->caps.device_reset_status_query = 0",
    "seed 10: screen->caps.texture_float_linear = 0",
    "seed 10: screen->caps.texture_half_float_linear = 0",
    "seed 10: screen->caps.depth_bounds_test = 0",
    "seed 10: screen->caps.native_fp32_depth = 0",
    "seed 10: screen->caps.texture_query_samples = 0",
    "seed 10: screen->caps.force_persample_interp = 0",
    "seed 10: screen->caps.shareable_shaders = 0",
    "seed 10: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 10: screen->caps.clear_scissored = 0",
    "seed 10: screen->caps.clear_masked = 0",
    "seed 10: screen->caps.draw_parameters = 0",
    "seed 10: screen->caps.shader_pack_half_float = 0",
    "seed 10: screen->caps.multi_draw_indirect = 0",
    "seed 10: screen->caps.multi_draw_indirect_params = 0",
    "seed 10: screen->caps.multi_draw_indirect_partial_stride = 0",
    "seed 10: screen->caps.fs_position_is_sysval = 0",
    "seed 10: screen->caps.fs_point_is_sysval = 0",
    "seed 10: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 10: screen->caps.invalidate_buffer = 0",
    "seed 10: screen->caps.generate_mipmap = 0",
    "seed 10: screen->caps.string_marker = 0",
    "seed 10: screen->caps.surface_no_compress = 0",
    "seed 10: screen->caps.surface_reinterpret_blocks = 0",
    "seed 10: screen->caps.compressed_surface_reinterpret_blocks_layered = 0",
    "seed 10: screen->caps.query_buffer_object = 0",
    "seed 10: screen->caps.query_memory_info = 0",
    "seed 10: screen->caps.framebuffer_no_attachment = 0",
    "seed 10: screen->caps.robust_buffer_access_behavior = 0",
    "seed 10: screen->caps.cull_distance = 0",
    "seed 10: screen->caps.shader_group_vote = 0",
    "seed 10: screen->caps.shader_array_components = 0",
    "seed 10: screen->caps.stream_output_interleave_buffers = 0",
    "seed 10: screen->caps.native_fence_fd = 0",
    "seed 10: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 10: screen->caps.legacy_math_rules = 0",
    "seed 10: screen->caps.fp16 = 0",
    "seed 10: screen->caps.doubles = 0",
    "seed 10: screen->caps.int64 = 0",
    "seed 10: screen->caps.shader_clock = 0",
    "seed 10: screen->caps.shader_realtime_clock = 0",
    "seed 10: screen->caps.polygon_mode_fill_rectangle = 0",
    "seed 10: screen->caps.shader_ballot = 0",
    "seed 10: screen->caps.tes_layer_viewport = 0",
    "seed 10: screen->caps.can_bind_const_buffer_as_vertex = 0",
    "seed 10: screen->caps.allow_mapped_buffers_during_execution = 0",
    "seed 10: screen->caps.post_depth_coverage = 0",
    "seed 10: screen->caps.bindless_texture = 0",
    "seed 10: screen->caps.nir_samplers_as_deref = 0",
    "seed 10: screen->caps.query_so_overflow = 0",
    "seed 10: screen->caps.memobj = 0",
    "seed 10: screen->caps.load_constbuf = 0",
    "seed 10: screen->caps.tile_raster_order = 0",
    "seed 10: screen->caps.signed_vertex_buffer_offset = 0",
    "seed 10: screen->caps.fence_signal = 0",
    "seed 10: screen->caps.packed_uniforms = 0",
    "seed 10: screen->caps.conservative_raster_post_snap_triangles = 0",
    "seed 10: screen->caps.conservative_raster_post_snap_points_lines = 0",
    "seed 10: screen->caps.conservative_raster_pre_snap_triangles = 0",
    "seed 10: screen->caps.conservative_raster_pre_snap_points_lines = 0",
    "seed 10: screen->caps.conservative_raster_post_depth_coverage = 0",
    "seed 10: screen->caps.conservative_raster_inner_coverage = 0",
    "seed 10: screen->caps.programmable_sample_locations = 0",
    "seed 10: screen->caps.texture_mirror_clamp_to_edge = 0",
    "seed 10: screen->caps.surface_sample_count = 0",
    "seed 10: screen->caps.image_atomic_float_add = 0",
    "seed 10: screen->caps.query_pipeline_statistics_single = 0",
    "seed 10: screen->caps.dest_surface_srgb_control = 0",
    "seed 10: screen->caps.compute_grid_info_last_block = 0",
    "seed 10: screen->caps.compute_shader_derivatives = 0",
    "seed 10: screen->caps.image_load_formatted = 0",
    "seed 10: screen->caps.image_store_formatted = 0",
    "seed 10: screen->caps.throttle = 0",
    "seed 10: screen->caps.cl_gl_sharing = 0",
    "seed 10: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 10: screen->caps.fragment_shader_interlock = 0",
    "seed 10: screen->caps.fbfetch_coherent = 0",
    "seed 10: screen->caps.atomic_float_minmax = 0",
    "seed 10: screen->caps.fragment_shader_texture_lod = 0",
    "seed 10: screen->caps.fragment_shader_derivatives = 0",
    "seed 10: screen->caps.fragment_shader_depth = 0",
    "seed 10: screen->caps.texture_shadow_lod = 0",
    "seed 10: screen->caps.shader_samples_identical = 0",
    "seed 10: screen->caps.image_atomic_inc_wrap = 0",
    "seed 10: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 10: screen->caps.gl_spirv = 0",
    "seed 10: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 10: screen->caps.demote_to_helper_invocation = 0",
    "seed 10: screen->caps.tgsi_tg4_component_in_swizzle = 0",
    "seed 10: screen->caps.flatshade = 0",
    "seed 10: screen->caps.alpha_test = 0",
    "seed 10: screen->caps.two_sided_color = 0",
    "seed 10: screen->caps.opencl_integer_functions = 0",
    "seed 10: screen->caps.integer_multiply_32x16 = 0",
    "seed 10: screen->caps.frontend_noop = 0",
    "seed 10: screen->caps.nir_images_as_deref = 0",
    "seed 10: screen->caps.packed_stream_output = 0",
    "seed 10: screen->caps.viewport_transform_lowered = 0",
    "seed 10: screen->caps.psiz_clamped = 0",
    "seed 10: screen->caps.viewport_swizzle = 0",
    "seed 10: screen->caps.system_svm = 0",
    "seed 10: screen->caps.viewport_mask = 0",
    "seed 10: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 10: screen->caps.map_unsynchronized_thread_safe = 0",
    "seed 10: screen->caps.nir_atomics_as_deref = 0",
    "seed 10: screen->caps.no_clip_on_copy_tex = 0",
    "seed 10: screen->caps.shader_atomic_int64 = 0",
    "seed 10: screen->caps.device_protected_surface = 0",
    "seed 10: screen->caps.prefer_real_buffer_in_constbuf0 = 0",
    "seed 10: screen->caps.gl_clamp = 0",
    "seed 10: screen->caps.texrect = 0",
    "seed 10: screen->caps.sampler_reduction_minmax = 0",
    "seed 10: screen->caps.sampler_reduction_minmax_arb = 0",
    "seed 10: screen->caps.allow_dynamic_vao_fastpath = 0",
    "seed 10: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 10: screen->caps.prefer_back_buffer_reuse = 0",
    "seed 10: screen->caps.draw_vertex_state = 0",
    "seed 10: screen->caps.prefer_pot_aligned_varyings = 0",
    "seed 10: screen->caps.sparse_texture_full_array_cube_mipmaps = 0",
    "seed 10: screen->caps.query_sparse_texture_residency = 0",
    "seed 10: screen->caps.clamp_sparse_texture_lod = 0",
    "seed 10: screen->caps.allow_draw_out_of_order = 0",
    "seed 10: screen->caps.hardware_gl_select = 0",
    "seed 10: screen->caps.dithering = 0",
    "seed 10: screen->caps.fbfetch_zs = 0",
    "seed 10: screen->caps.timeline_semaphore_import = 0",
    "seed 10: screen->caps.device_protected_context = 0",
    "seed 10: screen->caps.allow_glthread_buffer_subdata_opt = 0",
    "seed 10: screen->caps.null_textures = 0",
    "seed 10: screen->caps.astc_void_extents_need_denorm_flush = 0",
    "seed 10: screen->caps.validate_all_dirty_states = 0",
    "seed 10: screen->caps.has_const_bw = 0",
    "seed 10: screen->caps.performance_monitor = 0",
    "seed 10: screen->caps.texture_sampler_independent = 0",
    "seed 10: screen->caps.astc_decode_mode = 0",
    "seed 10: screen->caps.shader_subgroup_quad_all_stages = 0",
    "seed 10: screen->caps.call_finalize_nir_in_linker = 0",
    "seed 10: screen->caps.mesh_shader = 0",
    "seed 10: screen->caps.representative_fragment_test = 0",
    "seed 10: screen->caps.prefer_persp = 0",
    "seed 10: screen->caps.blit_3d = 0",
    "seed 10: screen->caps.glsl_bindless_handles_are_32bit = 0",
    "seed 10: screen->caps.polygon_stipple = 0",
    "seed 10: screen->caps.disable_custom_border_color_caching = 0",
    "seed 10: screen->caps.needs_split_planar_samplers = 0",
    "seed 10: screen->caps.accelerated = -66001",
    "seed 10: screen->caps.min_texel_offset = -66002",
    "seed 10: screen->caps.max_texel_offset = -66003",
    "seed 10: screen->caps.min_texture_gather_offset = -66004",
    "seed 10: screen->caps.max_texture_gather_offset = -66005",
    "seed 10: screen->caps.max_dual_source_render_targets = 2147549654u",
    "seed 10: screen->caps.max_render_targets = 2147549655u",
    "seed 10: screen->caps.max_texture_2d_size = 2147549656u",
    "seed 10: screen->caps.max_texture_3d_levels = 2147549657u",
    "seed 10: screen->caps.max_texture_cube_levels = 2147549658u",
    "seed 10: screen->caps.max_stream_output_buffers = 2147549659u",
    "seed 10: screen->caps.max_texture_array_layers = 2147549660u",
    "seed 10: screen->caps.max_stream_output_separate_components = 2147549661u",
    "seed 10: screen->caps.max_stream_output_interleaved_components = 2147549662u",
    "seed 10: screen->caps.glsl_feature_level = 2147549663u",
    "seed 10: screen->caps.glsl_feature_level_compatibility = 2147549664u",
    "seed 10: screen->caps.essl_feature_level = 2147549665u",
    "seed 10: screen->caps.constant_buffer_offset_alignment = 2147549666u",
    "seed 10: screen->caps.timer_resolution = 2147549667u",
    "seed 10: screen->caps.min_map_buffer_alignment = 2147549668u",
    "seed 10: screen->caps.texture_buffer_offset_alignment = 2147549669u",
    "seed 10: screen->caps.linear_image_pitch_alignment = 2147549670u",
    "seed 10: screen->caps.linear_image_base_address_alignment = 2147549671u",
    "seed 10: screen->caps.texture_transfer_modes = 2147549672u",
    "seed 10: screen->caps.texture_border_color_quirk = 2147549673u",
    "seed 10: screen->caps.max_texel_buffer_elements = 2147549674u",
    "seed 10: screen->caps.max_viewports = 2147549675u",
    "seed 10: screen->caps.max_geometry_output_vertices = 2147549676u",
    "seed 10: screen->caps.max_geometry_total_output_components = 2147549677u",
    "seed 10: screen->caps.max_texture_gather_components = 2147549678u",
    "seed 10: screen->caps.max_vertex_streams = 2147549679u",
    "seed 10: screen->caps.vendor_id = 2147549680u",
    "seed 10: screen->caps.device_id = 2147549681u",
    "seed 10: screen->caps.video_memory = 2147549682u",
    "seed 10: screen->caps.max_vertex_attrib_stride = 2147549683u",
    "seed 10: screen->caps.max_shader_patch_varyings = 2147549684u",
    "seed 10: screen->caps.shader_buffer_offset_alignment = 2147549685u",
    "seed 10: screen->caps.pci_group = 2147549686u",
    "seed 10: screen->caps.pci_bus = 2147549687u",
    "seed 10: screen->caps.pci_device = 2147549688u",
    "seed 10: screen->caps.pci_function = 2147549689u",
    "seed 10: screen->caps.max_window_rectangles = 2147549690u",
    "seed 10: screen->caps.viewport_subpixel_bits = 2147549691u",
    "seed 10: screen->caps.rasterizer_subpixel_bits = 2147549692u",
    "seed 10: screen->caps.mixed_color_depth_bits = 2147549693u",
    "seed 10: screen->caps.fbfetch = 2147549694u",
    "seed 10: screen->caps.blend_equation_advanced = 2147549695u",
    "seed 10: screen->caps.sparse_buffer_page_size = 2147549696u",
    "seed 10: screen->caps.max_combined_shader_output_resources = 2147549697u",
    "seed 10: screen->caps.framebuffer_msaa_constraints = 2147549698u",
    "seed 10: screen->caps.context_priority_mask = 2147549699u",
    "seed 10: screen->caps.constbuf0_flags = 2147549700u",
    "seed 10: screen->caps.max_conservative_raster_subpixel_precision_bias = 2147549701u",
    "seed 10: screen->caps.max_gs_invocations = 2147549702u",
    "seed 10: screen->caps.max_shader_buffer_size = 2147549703u",
    "seed 10: screen->caps.max_combined_shader_buffers = 2147549704u",
    "seed 10: screen->caps.max_combined_image_uniforms = 2147549705u",
    "seed 10: screen->caps.max_combined_hw_atomic_counters = 2147549706u",
    "seed 10: screen->caps.max_combined_hw_atomic_counter_buffers = 2147549707u",
    "seed 10: screen->caps.max_texture_upload_memory_budget = 2147549708u",
    "seed 10: screen->caps.max_vertex_element_src_offset = 2147549709u",
    "seed 10: screen->caps.max_varyings = 2147549710u",
    "seed 10: screen->caps.ignored_output_varyings[0] = 9223372041149743631ull",
    "seed 10: screen->caps.ignored_output_varyings[1] = 9223372041149743632ull",
    "seed 10: screen->caps.ignored_output_varyings[2] = 9223372041149743633ull",
    "seed 10: screen->caps.ignored_output_varyings[3] = 9223372041149743634ull",
    "seed 10: screen->caps.ignored_output_varyings[4] = 9223372041149743635ull",
    "seed 10: screen->caps.ignored_output_varyings[5] = 9223372041149743636ull",
    "seed 10: screen->caps.ignored_output_varyings[6] = 9223372041149743637ull",
    "seed 10: screen->caps.ignored_output_varyings[7] = 9223372041149743638ull",
    "seed 10: screen->caps.dmabuf = 2147549719u",
    "seed 10: screen->caps.clip_planes = 2147549720u",
    "seed 10: screen->caps.max_vertex_buffers = 2147549721u",
    "seed 10: screen->caps.gl_begin_end_buffer_size = 2147549722u",
    "seed 10: screen->caps.glsl_zero_init = 2147549723u",
    "seed 10: screen->caps.max_texture_mb = 2147549724u",
    "seed 10: screen->caps.supported_prim_modes = 2147549725u",
    "seed 10: screen->caps.supported_prim_modes_with_restart = 2147549726u",
    "seed 10: screen->caps.max_sparse_texture_size = 2147549727u",
    "seed 10: screen->caps.max_sparse_3d_texture_size = 2147549728u",
    "seed 10: screen->caps.max_sparse_array_texture_layers = 2147549729u",
    "seed 10: screen->caps.max_constant_buffer_size = 2147549730u",
    "seed 10: screen->caps.query_timestamp_bits = 2147549731u",
    "seed 10: screen->caps.shader_subgroup_size = 2147549732u",
    "seed 10: screen->caps.shader_subgroup_supported_stages = 2147549733u",
    "seed 10: screen->caps.shader_subgroup_supported_features = 2147549734u",
    "seed 10: screen->caps.shader_pixel_local_storage_size = 2147549735u",
    "seed 10: screen->caps.shader_pixel_local_storage_fast_size = 2147549736u",
    "seed 10: screen->caps.multiview = 2147549737u",
    "seed 10: screen->caps.max_label_length = 2147549738u",
    "seed 10: screen->caps.max_timeline_semaphore_difference = 9223372041149743659ull",
    "seed 10: screen->caps.map_client_pointer = 2147549740u",
    "seed 10: screen->caps.min_vma = 9223372041149743661ull",
    "seed 10: screen->caps.max_vma = 9223372041149743662ull",
    "seed 10: screen->caps.hw_clear_buffer_sizes = 33583u",
    "seed 10: screen->caps.device_type = 2147549744u",
    "seed 10: screen->caps.vertex_input_alignment = 2147549745u",
    "seed 10: screen->caps.endianness = 2147549746u",
    "seed 10: screen->caps.point_size_fixed = 2147549747u",
    "seed 10: screen->caps.min_line_width = 1564.25f",
    "seed 10: screen->caps.min_line_width_aa = 1565.25f",
    "seed 10: screen->caps.max_line_width = 1566.25f",
    "seed 10: screen->caps.max_line_width_aa = 1567.25f",
    "seed 10: screen->caps.line_width_granularity = 1568.25f",
    "seed 10: screen->caps.min_point_size = 1569.25f",
    "seed 10: screen->caps.min_point_size_aa = 1570.25f",
    "seed 10: screen->caps.max_point_size = 1571.25f",
    "seed 10: screen->caps.max_point_size_aa = 1572.25f",
    "seed 10: screen->caps.point_size_granularity = 1573.25f",
    "seed 10: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 10: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 10: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 10: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 10: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 10: screen->caps.mesh.max_task_work_group_total_count = 2147549763u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_total_count = 2147549764u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_invocations = 2147549765u",
    "seed 10: screen->caps.mesh.max_task_work_group_invocations = 2147549766u",
    "seed 10: screen->caps.mesh.max_task_payload_size = 2147549767u",
    "seed 10: screen->caps.mesh.max_task_shared_memory_size = 2147549768u",
    "seed 10: screen->caps.mesh.max_mesh_shared_memory_size = 2147549769u",
    "seed 10: screen->caps.mesh.max_task_payload_and_shared_memory_size = 2147549770u",
    "seed 10: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 2147549771u",
    "seed 10: screen->caps.mesh.max_mesh_output_memory_size = 2147549772u",
    "seed 10: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 2147549773u",
    "seed 10: screen->caps.mesh.max_mesh_output_vertices = 2147549774u",
    "seed 10: screen->caps.mesh.max_mesh_output_primitives = 2147549775u",
    "seed 10: screen->caps.mesh.max_mesh_output_components = 2147549776u",
    "seed 10: screen->caps.mesh.max_mesh_output_layers = 2147549777u",
    "seed 10: screen->caps.mesh.max_mesh_multiview_view_count = 2147549778u",
    "seed 10: screen->caps.mesh.mesh_output_per_vertex_granularity = 2147549779u",
    "seed 10: screen->caps.mesh.mesh_output_per_primitive_granularity = 2147549780u",
    "seed 10: screen->caps.mesh.max_preferred_task_work_group_invocations = 2147549781u",
    "seed 10: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 2147549782u",
    "seed 10: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 0",
    "seed 10: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 10: screen->caps.mesh.mesh_prefers_compact_vertex_output = 0",
    "seed 10: screen->caps.mesh.mesh_prefers_compact_primitive_output = 0",
    "seed 10: screen->caps.mesh.max_task_work_group_count[0] = 2147549787u",
    "seed 10: screen->caps.mesh.max_task_work_group_count[1] = 2147549788u",
    "seed 10: screen->caps.mesh.max_task_work_group_count[2] = 2147549789u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_count[0] = 2147549790u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_count[1] = 2147549791u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_count[2] = 2147549792u",
    "seed 10: screen->caps.mesh.max_task_work_group_size[0] = 2147549793u",
    "seed 10: screen->caps.mesh.max_task_work_group_size[1] = 2147549794u",
    "seed 10: screen->caps.mesh.max_task_work_group_size[2] = 2147549795u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_size[0] = 2147549796u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_size[1] = 2147549797u",
    "seed 10: screen->caps.mesh.max_mesh_work_group_size[2] = 2147549798u",
    "seed 10: screen->caps.mesh.pipeline_statistic_queries = 0",
    "seed 10: screen->compute_caps.address_bits = 2147549800u",
    "seed 10: screen->compute_caps.grid_dimension = 2147549801u",
    "seed 10: screen->compute_caps.max_grid_size[0] = 2147549802u",
    "seed 10: screen->compute_caps.max_grid_size[1] = 2147549803u",
    "seed 10: screen->compute_caps.max_grid_size[2] = 2147549804u",
    "seed 10: screen->compute_caps.max_block_size[0] = 2147549805u",
    "seed 10: screen->compute_caps.max_block_size[1] = 2147549806u",
    "seed 10: screen->compute_caps.max_block_size[2] = 2147549807u",
    "seed 10: screen->compute_caps.max_threads_per_block = 2147549808u",
    "seed 10: screen->compute_caps.max_local_size = 2147549809u",
    "seed 10: screen->compute_caps.max_clock_frequency = 2147549810u",
    "seed 10: screen->compute_caps.max_compute_units = 2147549811u",
    "seed 10: screen->compute_caps.max_subgroups = 2147549812u",
    "seed 10: screen->compute_caps.subgroup_sizes = 2147549813u",
    "seed 10: screen->compute_caps.max_variable_threads_per_block = 2147549814u",
    "seed 10: screen->compute_caps.max_mem_alloc_size = 9223372041149743735ull",
    "seed 10: screen->compute_caps.max_global_size = 9223372041149743736ull",
];

/// Every field of every capability the implementation sets reaches Mesa's screen: a recording implementation that sets
/// each field to a value of its own (two seeds, so that every flag takes both values) is served, and caller.c holds the
/// screen's shader_caps of each stage, its caps and its compute_caps to those values, field by field. The two caps Mesa
/// computes from the stages' reach the implementation as Mesa computes them (u_screen.c:209 to 221): the fragment
/// stage's max_const_buffer0_size, and hardware selection only where the geometry stage has both indirect addressing
/// and storage buffers.
#[test]
fn every_cap_reaches_mesas_screen() {
    alone("every_cap_reaches_mesas_screen", || {
        use wcontainers_gallium::values::MesaShaderStage;
        use wcontainers_gallium_recording::{CAPS_SEEDS, filled_shader_caps};
        let stage = |stage: MesaShaderStage| usize::try_from(stage.0).unwrap_or(usize::MAX);
        for seed in 0..CAPS_SEEDS {
            let recording = Recording::filling_caps(seed);
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).expect("the screen is served");
            #[expect(unsafe_code, reason = "caller.c: wc_caller_caps_filled takes the address serve returned (serve.c's live struct pipe_screen) and a seed, reads its capabilities and destroys it")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
            let status = unsafe { wc_caller_caps_filled(address, i32::try_from(seed).unwrap_or(i32::MAX)) };
            let check = usize::try_from(status).ok().and_then(|number| number.checked_sub(1)).and_then(|at| CAPS_CHECKS.get(at));
            assert_eq!(status, 0, "seed {seed}: Mesa's screen differs first at check {status}: {check:?}");
            let fragment = filled_shader_caps(seed, stage(MesaShaderStage::MESA_SHADER_FRAGMENT));
            let geometry = filled_shader_caps(seed, stage(MesaShaderStage::MESA_SHADER_GEOMETRY));
            let calls = log.calls();
            let received = calls.iter().find(|call| call.starts_with("caps caps ")).expect("the caps asked");
            let fields: Vec<&str> = received.split(", ").map(|field| field.trim_end_matches(" }")).collect();
            let constant = format!("max_constant_buffer_size: {}", fragment.max_const_buffer0_size);
            let select = format!("hardware_gl_select: {}", geometry.indirect_temp_addr && geometry.max_shader_buffers != 0);
            assert!(fields.contains(&constant.as_str()), "seed {seed}: the caps received without {constant}: {received}");
            assert!(fields.contains(&select.as_str()), "seed {seed}: the caps received without {select}: {received}");
        }
    });
}

/// Two screens served at once are kept apart: the second's destroy ends the second, and the first still serves a
/// context, which reaches the first's implementation.
#[test]
fn screens_are_kept_apart() {
    alone("screens_are_kept_apart", || {
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).expect("the first screen is served");
        let two = wcontainers_gallium_direct::serve::serve(second).expect("the second screen is served");
        #[expect(unsafe_code, reason = "caller.c: wc_caller_two_screens takes the two addresses serve returned (serve.c's live struct pipe_screen), destroys the second, makes and destroys a context of the first and destroys it")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_two_screens(one, two) };
        assert_eq!(status, 0, "the first screen still serves a context after the second's destroy");
        let names = |calls: Vec<String>| calls.into_iter().skip(SCREEN_MADE.len()).map(|call| call.split(' ').next().unwrap_or_default().to_string()).collect::<Vec<_>>();
        assert_eq!(names(second_log.calls()), ["destroy"], "the second screen's implementation: its destroy alone");
        assert_eq!(names(first_log.calls()), ["context_create", "destroy", "destroy"], "the first screen's implementation: the context and both destroys");
    });
}

/// A context the implementation refuses: C is given none, the implementation received the call as C made it and then
/// the screen's destroy, and nothing serve.c allocated for the context is left (under AddressSanitizer, as the bar runs
/// it, LeakSanitizer is asked at the test's end).
#[test]
fn a_refused_context_is_none() {
    alone("a_refused_context_is_none", || {
        let recording = Recording::refusing_contexts();
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).expect("the screen is served");
        #[expect(unsafe_code, reason = "caller.c: wc_caller_refused_context takes the address serve returned (serve.c's live struct pipe_screen), asks a context of it and destroys it")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        let status = unsafe { wc_caller_refused_context(address) };
        assert_eq!(status, 0, "C was given a context the implementation refused");
        let calls = log.calls();
        assert_eq!(calls.get(SCREEN_MADE.len()..), Some(&[CONTEXT_CREATED.to_string(), "destroy".to_string()][..]), "after the screen was made: {calls:?}");
        assert!(!leaks_now(), "memory serve.c allocated for the refused context is left");
    });
}

/// Mesa's resources are made as their template says and end when let go of.
///
/// A resource made from caller.c's template of every field its own reaches the implementation as that template
/// (`RESOURCE_FILLED`), and Mesa's object holds what Mesa reads back of it (caller.c's checks: every field of the
/// template, Mesa's count at one reference, this screen, no next plane or client heap); a second is its own object; no
/// template, and none let go of, reach nothing; each resource let go of ends with the glue's handle, before the screen,
/// and is no longer held by serve.c; nothing serve.c allocated is left (under AddressSanitizer, as the bar runs it,
/// LeakSanitizer is asked). A process of its own.
#[test]
fn resources_made_as_templated_and_let_go() {
    panicking_runs(&["resources".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Threads of their own making and letting go of resources on one screen at once (as Mesa's threads may).
///
/// Every resource is made and ends at its release, the screen's list of what serve.c holds stays whole (no crash,
/// nothing freed twice, under AddressSanitizer) and ends empty, and nothing is left once the screen is destroyed. A
/// process of its own.
#[test]
fn resources_made_and_let_go_on_many_threads() {
    panicking_runs(&["many threads".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A resource let go of through a screen that never made it is refused there and lives on.
///
/// It is still held by its own screen's serve.c and C frees nothing; it ends when let go of through its own screen. The
/// second screen's implementation receives nothing but its destroy. A process of its own.
#[test]
fn a_resource_let_go_of_elsewhere_lives_on() {
    panicking_runs(&["elsewhere".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Allocations of serve.c refused give Mesa nothing.
///
/// A screen not served (serve answers None and the implementation, never asked, ends); a context and a resource not
/// given, the implementation never asked; nothing left. A process of its own.
#[test]
fn a_refused_allocation_gives_mesa_nothing() {
    panicking_runs(&["refused allocations".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// `got` as `expected`, else what differs.
fn same<T: PartialEq + std::fmt::Debug>(got: T, expected: T, what: &str) -> Result<(), String> {
    if got == expected { Ok(()) } else { Err(format!("{what}: {got:?}, expected {expected:?}")) }
}

/// Runs one of the resources' runs in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// The runs are `resources`, `many threads`, `elsewhere` and `refused allocations`.
fn resource_run(run: &str) -> Option<Result<(), String>> {
    let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
    let destroyed = || vec!["destroy".to_string()];
    let result = match run {
        "resources" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_resources takes the address serve returned (serve.c's live struct pipe_screen), makes and lets go of resources and destroys the screen")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
            let status = unsafe { wc_caller_resources(address) };
            let check = usize::try_from(status).ok().and_then(|number| number.checked_sub(101)).and_then(|at| RESOURCE_CHECKS.get(at));
            same(status, 0, &format!("C's status (check {check:?})"))?;
            same(after(&log), Some(vec![RESOURCE_FILLED.to_string(), RESOURCE_FILLED.to_string(), "destroy".to_string()]), "after the screen was made")?;
            same(log.deaths(), vec!["Resource", "Resource", "screen"], "each resource ended at its release, the screen last")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "many threads" => (|| -> Result<(), String> {
            const THREADS: usize = 8;
            const ROUNDS: i32 = 2000;
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            let statuses: Vec<i32> = std::thread::scope(|scope| {
                let threads: Vec<_> = (0..THREADS)
                    .map(|_| {
                        scope.spawn(move || {
                            #[expect(unsafe_code, reason = "caller.c: wc_caller_resource_churn takes the address serve returned (serve.c's live struct pipe_screen), destroyed only after every thread has ended, and makes and lets go of resources of it")]
                            // SAFETY: the screen lives until the threads are joined; the call makes and lets go of its own resources.
                            let status = unsafe { wc_caller_resource_churn(address, ROUNDS) };
                            status
                        })
                    })
                    .collect();
                threads.into_iter().map(|thread| thread.join().unwrap_or(-1)).collect()
            });
            same(statuses, vec![0; THREADS], "every resource made")?;
            same(log.deaths().len(), THREADS * 2 * usize::try_from(ROUNDS).unwrap_or(usize::MAX), "every resource ended at its release")?;
            same(log.alive(), 1, "the screen alone lives")?;
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_held takes the address serve returned (serve.c's live struct pipe_screen) and counts what it holds")]
            // SAFETY: the screen serve made, not yet destroyed, used by no thread now.
            let held = unsafe { wc_gallium_held(address) };
            same(held, 0, "what serve.c holds once every resource was let go of")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_screen_destroy takes the address serve returned (serve.c's live struct pipe_screen) and destroys it")]
            // SAFETY: the screen serve made, not yet destroyed, used by no thread now.
            unsafe { wc_caller_screen_destroy(address) };
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "elsewhere" => (|| -> Result<(), String> {
            let (first, second) = (Recording::new(), Recording::new());
            let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
            let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
            let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_resource_elsewhere takes the two addresses serve returned (serve.c's live struct pipe_screen), makes a resource of the first, lets it go through both and destroys both")]
            // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
            let status = unsafe { wc_caller_resource_elsewhere(one, two) };
            same(status, 0, "C's status")?;
            same(after(&first_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the first screen's implementation")?;
            same(after(&second_log), Some(destroyed()), "the second screen's implementation")?;
            same(first_log.deaths(), vec!["Resource", "screen"], "the resource ended through its own screen")?;
            same(second_log.deaths(), vec!["screen"], "the second screen ended alone")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "refused allocations" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a number of this thread, reading nothing")]
            // SAFETY: a plain call of our own C function.
            unsafe { wc_gallium_refuse_allocation(0) };
            same(wcontainers_gallium_direct::serve::serve(recording), None, "a screen served with its allocation refused")?;
            same(log.calls(), Vec::new(), "what the implementation was asked")?;
            same(log.deaths(), vec!["screen"], "the implementation ended")?;
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_refused_allocations takes the address serve returned (serve.c's live struct pipe_screen), asks a context and a resource with allocations refused and destroys it")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
            let status = unsafe { wc_caller_refused_allocations(address) };
            same(status, 0, "C's status (2: a context given, 3: a resource given)")?;
            same(after(&log), Some(destroyed()), "after the screen was made")?;
            same(leaks_now(), false, "memory is left")
        })(),
        _ => return None,
    };
    Some(result)
}

/// The member of the union each of caller.c's view templates fills (`filled_view`).
///
/// `tex`, `buf` (a view of a buffer), `tex2d_from_buf`.
const VIEW_MEMBERS: usize = 3;

/// The member of caller.c's `filled_view` whose flag says `tex2d_from_buf` while its target is a buffer.
const MIXED_VIEW: usize = 3;

/// The least values a field of 16 or 32 bits holds that no narrower type does (caller.c's WC_PAST_8_BITS and
/// WC_PAST_16_BITS): each value the tests give such a field is past them, so that a copy through a narrower type loses it.
const PAST_8_BITS: u32 = 1 << u8::BITS;
const PAST_16_BITS: u32 = 1 << u16::BITS;

/// The top bit of a number of 16 and of 32 bits (caller.c's WC_TOP_BIT_16 and WC_TOP_BIT_32).
///
/// Each value the tests give a whole number of 16 bits or more holds it, so a copy wrong only at the sign bit changes it.
const TOP_BIT_16: u16 = 1 << (u16::BITS - 1);
const TOP_BIT_32: u32 = 1 << (u32::BITS - 1);

/// The `tex` member of caller.c's `filled_view`.
const VIEW_TEX: wcontainers_gallium::SamplerViewUTex = wcontainers_gallium::SamplerViewUTex { first_layer: 1002, last_layer: 1003, first_level: 14, last_level: 15, min_lod_clamp: 1.25 };

/// The `buf` member of caller.c's `filled_view`.
const VIEW_BUF: wcontainers_gallium::SamplerViewUBuf = wcontainers_gallium::SamplerViewUBuf { offset: TOP_BIT_32 + PAST_16_BITS + 1004, size: TOP_BIT_32 + PAST_16_BITS + 1005 };

/// The `tex2d_from_buf` member of caller.c's `filled_view`.
const VIEW_TEX2D: wcontainers_gallium::Tex2dFromBuf = wcontainers_gallium::Tex2dFromBuf { offset: TOP_BIT_32 + PAST_16_BITS + 1006, row_stride: TOP_BIT_16 + 1007, width: TOP_BIT_16 + 1008, height: TOP_BIT_16 + 1009 };

/// The call a view made from caller.c's `filled_view(member)` must reach the implementation as.
///
/// The view of the first resource the recording made.
/// Every field as caller.c set it, the union's other members zero (as the trait says), and neither Mesa's count, the
/// texture nor the context of the template (the resource viewed is the call's own argument). The flag decides the
/// member whatever the target (p_state.h:510).
fn view_filled(member: usize) -> String {
    use wcontainers_gallium::values::{Format, Swizzle, TextureTarget};
    use wcontainers_gallium::{SamplerViewTemplate, SamplerViewU, SamplerViewUBuf, SamplerViewUTex, Tex2dFromBuf};
    let zero = SamplerViewU { tex: SamplerViewUTex { first_layer: 0, last_layer: 0, first_level: 0, last_level: 0, min_lod_clamp: 0.0 }, buf: SamplerViewUBuf { offset: 0, size: 0 }, tex2d_from_buf: Tex2dFromBuf { offset: 0, row_stride: 0, width: 0, height: 0 } };
    let u = match member {
        0 => SamplerViewU { tex: VIEW_TEX, ..zero },
        1 => SamplerViewU { buf: VIEW_BUF, ..zero },
        _ => SamplerViewU { tex2d_from_buf: VIEW_TEX2D, ..zero },
    };
    let templat = SamplerViewTemplate {
        format: Format::PIPE_FORMAT_ASTC_6X5X5_SRGB,
        astc_decode_format: 2,
        is_tex2d_from_buf: member == 2 || member == MIXED_VIEW,
        target: if member == 1 || member == MIXED_VIEW { TextureTarget::PIPE_BUFFER } else { TextureTarget::PIPE_TEXTURE_2D_ARRAY },
        swizzle_r: Swizzle::PIPE_SWIZZLE_0,
        swizzle_g: Swizzle::PIPE_SWIZZLE_W,
        swizzle_b: Swizzle::PIPE_SWIZZLE_1,
        swizzle_a: Swizzle::PIPE_SWIZZLE_NONE,
        u,
    };
    format!("create_sampler_view texture {:?} templat {templat:?}", wcontainers_gallium_recording::Object::new("Resource", 0))
}

/// The debug text of the recording's object `number` of kind `kind`, as a call's argument shows it.
fn object(kind: &'static str, number: usize) -> String {
    format!("{:?}", wcontainers_gallium_recording::Object::new(kind, number))
}

/// Mesa's bound of the views at slots, PIPE_MAX_SHADER_SAMPLER_VIEWS (p_state.h:71).
const SHADER_SAMPLER_VIEWS: u32 = 128;

/// A context made as caller.c's view runs make it: no private pointer, no flags.
const PLAIN_CONTEXT: &str = "context_create priv_ 0 flags 0";

/// Sampler views made as templated, bound and let go of (caller.c's `wc_caller_views`).
///
/// One view of each member of the union reaches the implementation as templated (`view_filled`); the bindings as given,
/// those past the bound reach nothing; each view ends at Mesa's last reference, the resource with its last view;
/// nothing is left. The numbered checks are wc_caller_views's. A process of its own.
#[test]
fn views_made_as_templated_bound_and_let_go() {
    panicking_runs(&["views".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Threads of their own, each with a context of its own, making and letting go of views of one resource at once.
///
/// Every view is made and ends, the resource's count (atomic in Mesa, kept by C) is back to Mesa's own reference, and the
/// resource ends with it; nothing is left. A process of its own.
#[test]
fn views_made_and_let_go_on_many_threads() {
    panicking_runs(&["views many threads".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A view asked through a screen of a resource it never made is none.
///
/// A view let go of or bound through such a screen is refused there and lives on.
/// The implementations receive nothing of either; the view and the resource end through their own screen. A process of
/// its own.
#[test]
fn views_kept_to_their_screen() {
    panicking_runs(&["views elsewhere".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A view the implementation refuses, whose call panics, or whose allocation in C is refused: none given.
///
/// The resource keeps its count, the implementation received the template (none where C's allocation was refused), and
/// nothing is left. Each run a process of its own.
#[test]
fn a_refused_view_is_none() {
    panicking_runs(&["refused view".to_string(), "panicking view".to_string(), "refused view allocation".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A view and its resource the implementation keeps handles of outlive Mesa's last references.
///
/// Mesa lets go of both and C frees its part of each; the implementation's handles keep both alive until it lets go of
/// them, the resource first (as it kept it first); nothing is left. A process of its own.
#[test]
fn views_kept_by_the_implementation_outlive_mesa() {
    panicking_runs(&["views kept".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A resource the frontend lets go of through a context (resource_release) loses one of Mesa's references.
///
/// None given changes nothing; with a second reference taken the first release leaves it held, the second lets it go
/// (C's numbers in wc_caller_resource_release): the implementation's resource ends then, before the context and the
/// screen, and nothing else reaches it. Another screen's resource released there ends through its own screen. A process
/// of its own.
#[test]
fn resources_released_through_a_context() {
    panicking_runs(&["resource release".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs the resource release run in the process `one_panicking_run` makes for it; None for a run of another name.
fn release_run(run: &str) -> Option<Result<(), String>> {
    if run != "resource release" {
        return None;
    }
    Some((|| -> Result<(), String> {
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_resource_release takes the two addresses serve returned (serve.c's live struct pipe_screen), makes and releases a resource of each through a context of the first and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_resource_release(one, two) };
        same(status, 0, "C's status (wc_caller_resource_release's numbers)")?;
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), "destroy".to_string(), "destroy".to_string()]), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        same(first_log.deaths(), vec!["Resource", "context", "screen"], "the first screen's resource ended at its second release")?;
        same(second_log.deaths(), vec!["Resource", "screen"], "the second screen's resource ended at its release, through its own screen")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// Runs one of the views' runs in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// The runs are `views`, `views many threads`, `views elsewhere`, `refused view`, `panicking view`, `refused view
/// allocation` and `views kept`.
fn view_run(run: &str) -> Option<Result<(), String>> {
    use wcontainers_gallium::values::MesaShaderStage;
    let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
    let destroys = || vec!["destroy".to_string(), "destroy".to_string()];
    let fragment = MesaShaderStage::MESA_SHADER_FRAGMENT;
    let result = match run {
        "views" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_views takes the address serve returned (serve.c's live struct pipe_screen), makes, binds and lets go of views of a resource and destroys the screen")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
            let status = unsafe { wc_caller_views(address) };
            same(status, 0, "C's status (wc_caller_views's numbers)")?;
            // The views are the recording's objects 1 to 3, the resource 0; slot 2's list holds the first and the third.
            let list = format!("Some([Some({}), None, Some({})])", object("SamplerView", 1), object("SamplerView", 3));
            let most = SHADER_SAMPLER_VIEWS;
            let mut expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string()];
            expected.extend((0..VIEW_MEMBERS).map(view_filled));
            expected.extend([
                format!("set_sampler_views shader {fragment:?} start_slot 2 num_views 3 unbind_num_trailing_slots 1 views {list}"),
                format!("set_sampler_views shader {:?} start_slot 0 num_views 2 unbind_num_trailing_slots 0 views None", MesaShaderStage::MESA_SHADER_VERTEX),
                format!("set_sampler_views shader {fragment:?} start_slot {} num_views 3 unbind_num_trailing_slots 0 views {list}", most - 3),
                format!("set_sampler_views shader {fragment:?} start_slot 0 num_views 3 unbind_num_trailing_slots {} views {list}", most - 3),
                format!("set_sampler_views shader {fragment:?} start_slot 0 num_views {most} unbind_num_trailing_slots 0 views None"),
            ]);
            expected.extend(destroys());
            same(after(&log), Some(expected), "after the screen was made")?;
            same(log.deaths(), vec!["SamplerView", "SamplerView", "SamplerView", "Resource", "context", "screen"], "each view ended at Mesa's last reference, the resource with the last view of it")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "views many threads" => (|| -> Result<(), String> {
            const THREADS: usize = 8;
            const ROUNDS: i32 = 1000;
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_resource takes the address serve returned (serve.c's live struct pipe_screen) and makes a resource of it")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed.
            let resource = unsafe { wc_caller_resource(address) };
            same(resource != 0, true, "the resource made")?;
            let statuses: Vec<i32> = std::thread::scope(|scope| {
                let threads: Vec<_> = (0..THREADS)
                    .map(|_| {
                        scope.spawn(move || {
                            #[expect(unsafe_code, reason = "caller.c: wc_caller_view_churn takes the address serve returned (serve.c's live struct pipe_screen) and a resource of it, both alive until every thread has ended, and makes a context of its own and views of the resource")]
                            // SAFETY: the screen and the resource live until the threads are joined.
                            let status = unsafe { wc_caller_view_churn(address, resource, ROUNDS) };
                            status
                        })
                    })
                    .collect();
                threads.into_iter().map(|thread| thread.join().unwrap_or(-1)).collect()
            });
            same(statuses, vec![0; THREADS], "every view made")?;
            let deaths = log.deaths();
            same(deaths.iter().filter(|death| **death == "SamplerView").count(), THREADS * usize::try_from(ROUNDS).unwrap_or(usize::MAX), "every view ended at its release")?;
            same(deaths.iter().filter(|death| **death == "context").count(), THREADS, "every thread's context ended")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_resource_count reads Mesa's count of the resource serve.c made, not yet let go of")]
            // SAFETY: the resource lives (Mesa's own reference is not let go of yet), used by no thread now.
            let count = unsafe { wc_caller_resource_count(resource) };
            same(count, 1, "Mesa's count of the resource: its own reference alone, every view's let go of")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_resource_let_go lets go of Mesa's reference of the resource serve.c made through its screen")]
            // SAFETY: the screen and the resource live, used by no thread now; the resource is not used after.
            unsafe { wc_caller_resource_let_go(address, resource) };
            same(log.deaths().last().copied(), Some("Resource"), "the resource ended with Mesa's last reference")?;
            same(log.alive(), 1, "the screen alone lives")?;
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_held takes the address serve returned (serve.c's live struct pipe_screen) and counts what it holds")]
            // SAFETY: the screen serve made, not yet destroyed, used by no thread now.
            let held = unsafe { wc_gallium_held(address) };
            same(held, 0, "what serve.c holds once every view, context and the resource were let go of")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_screen_destroy takes the address serve returned (serve.c's live struct pipe_screen) and destroys it")]
            // SAFETY: the screen serve made, not yet destroyed, used by no thread now.
            unsafe { wc_caller_screen_destroy(address) };
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "views elsewhere" => (|| -> Result<(), String> {
            let (first, second) = (Recording::new(), Recording::new());
            let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
            let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
            let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_view_elsewhere takes the two addresses serve returned (serve.c's live struct pipe_screen), makes a resource and a view of the first, asks, lets go of and binds them through the second, and destroys both")]
            // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
            let status = unsafe { wc_caller_view_elsewhere(one, two) };
            same(status, 0, "C's status")?;
            let mut first_expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), view_filled(0)];
            first_expected.extend(destroys());
            same(after(&first_log), Some(first_expected), "the first screen's implementation")?;
            let mut second_expected = vec![PLAIN_CONTEXT.to_string()];
            second_expected.extend(destroys());
            same(after(&second_log), Some(second_expected), "the second screen's implementation")?;
            same(first_log.deaths(), vec!["SamplerView", "Resource", "context", "screen"], "the view and the resource ended through their own screen")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "refused view" | "panicking view" | "refused view allocation" => (|| -> Result<(), String> {
            // (The calls after the screen is made: the context (0), the resource (1), the view (2).)
            let recording = match run {
                "refused view" => Recording::answering(Answers { refused: vec!["SamplerView"], ..Answers::default() }),
                "panicking view" => Recording::panicking(SCREEN_MADE.len() + 2, SCREEN_MADE.len() + 3, Drops::Quiet),
                _ => Recording::new(),
            };
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            let status = if run == "refused view allocation" {
                #[expect(unsafe_code, reason = "caller.c: wc_caller_refused_view_allocation takes the address serve returned (serve.c's live struct pipe_screen), asks a view with serve.c's allocation refused and destroys the screen")]
                // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
                let status = unsafe { wc_caller_refused_view_allocation(address) };
                status
            } else {
                #[expect(unsafe_code, reason = "caller.c: wc_caller_refused_view takes the address serve returned (serve.c's live struct pipe_screen), asks a view of it and destroys the screen")]
                // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
                let status = unsafe { wc_caller_refused_view(address) };
                status
            };
            same(status, 0, "C's status")?;
            let mut expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string()];
            if run != "refused view allocation" {
                expected.push(view_filled(0));
            }
            expected.extend(destroys());
            same(after(&log), Some(expected), "after the screen was made")?;
            same(log.panicked_calls(), usize::from(run == "panicking view"), "the calls that panicked")?;
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "views kept" => (|| -> Result<(), String> {
            let recording = Recording::answering(Answers { keeps: true, ..Answers::default() });
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_views_kept takes the address serve returned (serve.c's live struct pipe_screen), makes, binds and lets go of a view and a resource and destroys the context, not the screen")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed; it is destroyed below.
            let status = unsafe { wc_caller_views_kept(address) };
            same(status, 0, "C's status")?;
            let expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), view_filled(0), format!("set_sampler_views shader {fragment:?} start_slot 0 num_views 1 unbind_num_trailing_slots 0 views Some([Some({})])", object("SamplerView", 1)), "destroy".to_string()];
            same(after(&log), Some(expected), "after the screen was made")?;
            same(log.deaths(), vec!["context"], "the view and the resource live on in the implementation's hands")?;
            log.let_go_kept();
            same(log.deaths(), vec!["context", "Resource", "SamplerView"], "each ended where the implementation let go of it")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_screen_destroy takes the address serve returned (serve.c's live struct pipe_screen) and destroys it")]
            // SAFETY: the screen serve made, not yet destroyed.
            unsafe { wc_caller_screen_destroy(address) };
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        _ => return None,
    };
    Some(result)
}

/// The call a framebuffer of caller.c's `filled_framebuffer` with its two flags must reach the implementation as.
///
/// Each surface's texture and the resolve the recording's resource it names (the first two resources it made, 0 and 1),
/// every other field as caller.c set it.
fn framebuffer_set(pls_enabled: bool, downscale_cbufs: bool) -> String {
    use wcontainers_gallium::values::Format;
    use wcontainers_gallium::{FramebufferState, Reference, Surface};
    let (a, b) = (Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0)), Arc::new(wcontainers_gallium_recording::Object::new("Resource", 1)));
    let surface = |at: u32, texture| Surface { reference: Reference { count: -i32::try_from(PAST_16_BITS + 10 + at).unwrap_or(i32::MAX) }, format: Format(PAST_8_BITS + 20 + at), nr_samples: PAST_8_BITS + 30 + at, first_layer: PAST_8_BITS + 40 + at, last_layer: PAST_8_BITS + 50 + at, level: TOP_BIT_32 + PAST_16_BITS + 60 + at, texture };
    let cbufs = std::array::from_fn(|at| {
        let texture = match at {
            0 => Some(&a),
            1 => Some(&b),
            _ => None,
        };
        surface(u32::try_from(at).unwrap_or(u32::MAX), texture)
    });
    let zsbuf = Surface { reference: Reference { count: -i32::try_from(PAST_16_BITS + 70).unwrap_or(i32::MAX) }, format: Format(PAST_8_BITS + 71), nr_samples: PAST_8_BITS + 72, first_layer: PAST_8_BITS + 73, last_layer: PAST_8_BITS + 74, level: TOP_BIT_32 + PAST_16_BITS + 75, texture: Some(&b) };
    let state = FramebufferState { width: TOP_BIT_32 + PAST_16_BITS + 1001, height: TOP_BIT_32 + PAST_16_BITS + 1002, layers: TOP_BIT_16 + 1003, samples: 4, nr_cbufs: 2, pls_enabled, downscale_cbufs, _pad: 5, viewmask: 7, cbufs, zsbuf, resolve: Some(&a) };
    format!("set_framebuffer_state arg1 {state:?}")
}

/// A framebuffer naming resources reaches the implementation as set, each resource by the glue's handle of it.
///
/// None set, or one naming a resource its screen never made, reaches nothing; nothing is left. A process of its own.
#[test]
fn framebuffers_set_with_their_resources() {
    panicking_runs(&["framebuffer".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs the framebuffer's run in the process `one_panicking_run` makes for it; None for a run of another name.
fn framebuffer_run(run: &str) -> Option<Result<(), String>> {
    if run != "framebuffer" {
        return None;
    }
    Some((|| -> Result<(), String> {
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_framebuffer takes the two addresses serve returned (serve.c's live struct pipe_screen), sets framebuffers of the first's resources and of the second's, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_framebuffer(one, two) };
        same(status, 0, "C's status")?;
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        let expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), RESOURCE_FILLED.to_string(), framebuffer_set(true, false), framebuffer_set(false, true), "destroy".to_string(), "destroy".to_string()];
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// The three sets of a blit's flags caller.c's blits give (its WC_BLIT_FLAGS_*), each flag its own bit (WC_BLIT_*):
/// each flag set in one and clear in another, no two alike in all three.
const BLIT_FLAGS: [u32; 3] = [25, 42, 52];

/// The blit caller.c's `filled_blit` gives, as the implementation must receive it.
///
/// To `dst` from `src` (resources by number, or none), each flag its bit of `flags` (sample0_only 1, scissor_enable 2,
/// swizzle_enable 4, window_rectangle_include 8, render_condition_enable 16, alpha_blend 32), `rectangles` window
/// rectangles counted, all eight filled.
fn blit_done(dst: Option<usize>, src: Option<usize>, flags: u32, rectangles: u32) -> String {
    use wcontainers_gallium::values::{Format, TexFilter};
    use wcontainers_gallium::{BlitInfo, BlitInfoDst, BlitInfoSrc, PipeBox, ScissorState};
    let resources = [Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0)), Arc::new(wcontainers_gallium_recording::Object::new("Resource", 1))];
    let resource = |at: Option<usize>| at.and_then(|at| resources.get(at));
    let negative = |value: u32| -i32::try_from(value).unwrap_or(i32::MAX);
    let boxed = |at: u32| PipeBox {
        x: negative(PAST_16_BITS + at),
        width: negative(PAST_16_BITS + at + 1),
        y: negative(PAST_16_BITS + at + 2),
        height: negative(PAST_16_BITS + at + 3),
        z: -i16::try_from(PAST_8_BITS + at + 4).unwrap_or(i16::MAX),
        depth: -i16::try_from(PAST_8_BITS + at + 5).unwrap_or(i16::MAX),
    };
    let rectangle = |at: u32| ScissorState { minx: TOP_BIT_32 + PAST_16_BITS + at, miny: TOP_BIT_32 + PAST_16_BITS + at + 1, maxx: TOP_BIT_32 + PAST_16_BITS + at + 2, maxy: TOP_BIT_32 + PAST_16_BITS + at + 3 };
    let info = BlitInfo {
        dst: BlitInfoDst { resource: resource(dst), level: TOP_BIT_32 + PAST_16_BITS + 1, box_: boxed(2), format: Format(TOP_BIT_32 + PAST_16_BITS + 8) },
        src: BlitInfoSrc { resource: resource(src), level: TOP_BIT_32 + PAST_16_BITS + 11, box_: boxed(12), format: Format(TOP_BIT_32 + PAST_16_BITS + 18) },
        mask: TOP_BIT_32 + PAST_16_BITS + 21,
        filter: TexFilter(TOP_BIT_32 + PAST_16_BITS + 22),
        dst_sample: 23,
        sample0_only: flags & 1 != 0,
        scissor_enable: flags & 2 != 0,
        scissor: rectangle(24),
        swizzle_enable: flags & 4 != 0,
        swizzle: [31, 32, 33, 34],
        window_rectangle_include: flags & 8 != 0,
        num_window_rectangles: rectangles,
        window_rectangles: std::array::from_fn(|at| rectangle(40 + 4 * u32::try_from(at).unwrap_or(u32::MAX))),
        render_condition_enable: flags & 16 != 0,
        alpha_blend: flags & 32 != 0,
    };
    format!("blit info {info:?}")
}

/// Blits reach the implementation as given, each resource by the glue's handle of it, and a panic stays in Rust.
///
/// A blit of no destination reaches it as none. None given, window rectangles counted past their bound (by one, at
/// u32::MAX, plus 2^16, plus 2^31), and another screen's resource reach nothing. Each run a process of its own.
#[test]
fn blits_with_their_resources() {
    panicking_runs(&["blit".to_string(), "panicking blit".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs a blit run in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// `panicking blit`: the implementation panics at the first blit.
fn blit_run(run: &str) -> Option<Result<(), String>> {
    let panicking = match run {
        "blit" => false,
        "panicking blit" => true,
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        // (The first blit is the call after the context and the two resources.)
        let first_blit = SCREEN_MADE.len() + 3;
        let first = if panicking { Recording::panicking(first_blit, first_blit + 1, Drops::Quiet) } else { Recording::new() };
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_blit takes the two addresses serve returned (serve.c's live struct pipe_screen), blits between the first's resources and the second's, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_blit(one, two) };
        same(status, 0, "C's status")?;
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            RESOURCE_FILLED.to_string(),
            RESOURCE_FILLED.to_string(),
            blit_done(Some(1), Some(0), BLIT_FLAGS[0], 8),
            blit_done(Some(0), Some(1), BLIT_FLAGS[1], 0),
            blit_done(None, Some(0), BLIT_FLAGS[2], 1),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        same((first_log.panicked_calls(), second_log.panicked_calls()), (usize::from(panicking), 0), "the calls that panicked")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// The calls caller.c's `wc_caller_copy` makes that must reach the implementation.
///
/// The second resource's region copied to the first, each number a value of its own and the box `filled_box(50)`;
/// the second flushed.
fn copied() -> [String; 2] {
    let resources = [Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0)), Arc::new(wcontainers_gallium_recording::Object::new("Resource", 1))];
    let top = TOP_BIT_32 + PAST_16_BITS;
    let src_box = wcontainers_gallium::PipeBox {
        x: -i32::try_from(PAST_16_BITS + 50).unwrap_or(i32::MAX),
        width: -i32::try_from(PAST_16_BITS + 51).unwrap_or(i32::MAX),
        y: -i32::try_from(PAST_16_BITS + 52).unwrap_or(i32::MAX),
        height: -i32::try_from(PAST_16_BITS + 53).unwrap_or(i32::MAX),
        z: -i16::try_from(PAST_8_BITS + 54).unwrap_or(i16::MAX),
        depth: -i16::try_from(PAST_8_BITS + 55).unwrap_or(i16::MAX),
    };
    let [a, b] = &resources;
    [
        format!("resource_copy_region dst {a:?} dst_level {} dstx {} dsty {} dstz {} src {b:?} src_level {} src_box {src_box:?}", top + 1, top + 2, top + 3, top + 4, top + 5),
        format!("flush_resource resource {b:?}"),
    ]
}

/// The box caller.c's `filled_box` fills from `at`: each whole number past its narrower type and negative.
fn filled_box(at: u32) -> wcontainers_gallium::PipeBox {
    let wide = |step: u32| -i32::try_from(PAST_16_BITS + at + step).unwrap_or(i32::MAX);
    let narrow = |step: u32| -i16::try_from(PAST_8_BITS + at + step).unwrap_or(i16::MAX);
    wcontainers_gallium::PipeBox { x: wide(0), width: wide(1), y: wide(2), height: wide(3), z: narrow(4), depth: narrow(5) }
}

/// caller.c's `WC_DRAWABLE`: the frontend's drawable flush_frontbuffer carries, each half of its 64 bits a value of its
/// own, the top bit of each set.
const DRAWABLE: u64 = 0x8001_0002_8003_0004;

/// The calls caller.c's `wc_caller_frontbuffer` makes that must reach the first screen's implementation.
///
/// Its resource flushed through no context with no boxes, then through its second context (numbered 1) with the two
/// boxes, then with the one box from 70 alone, each number a value of its own and the drawable whole.
fn flushed_to_front() -> [String; 3] {
    let resource = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
    let top = TOP_BIT_32 + PAST_16_BITS;
    let boxes = [filled_box(60), filled_box(70)];
    let one_box = [filled_box(70)];
    [
        format!("flush_frontbuffer ctx None resource {resource:?} level {} layer {} winsys_drawable_handle {DRAWABLE} subbox []", top + 1, top + 2),
        format!("flush_frontbuffer ctx Some(1) resource {resource:?} level {} layer {} winsys_drawable_handle {DRAWABLE} subbox {boxes:?}", top + 3, top + 4),
        format!("flush_frontbuffer ctx Some(1) resource {resource:?} level {} layer {} winsys_drawable_handle {DRAWABLE} subbox {one_box:?}", top + 7, top + 8),
    ]
}

/// Runs a run of flush_frontbuffer in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// `panicking frontbuffer`: the implementation panics at the first flush.
fn frontbuffer_run(run: &str) -> Option<Result<(), String>> {
    let (panicking, scribbled) = match run {
        "frontbuffer" => (false, false),
        "panicking frontbuffer" => (true, false),
        "scribbled frontbuffer" => (false, true),
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        // (The first flush is the call after the two contexts and the resource.)
        let flush = SCREEN_MADE.len() + 3;
        let first = if panicking {
            Recording::panicking(flush, flush + 1, Drops::Quiet)
        } else if scribbled {
            Recording::answering(Answers { during: Some(scribble), ..Answers::default() })
        } else {
            Recording::new()
        };
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_frontbuffer takes the two addresses serve returned (serve.c's live struct pipe_screen), flushes the first's resource to the front and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_frontbuffer(one, two) };
        same(status, 0, "C's status")?;
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        let [plain, boxed, one_box] = flushed_to_front();
        let destroyed = "destroy".to_string();
        let expected = vec![PLAIN_CONTEXT.to_string(), PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), plain, boxed, one_box, destroyed.clone(), destroyed.clone(), destroyed.clone()];
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), destroyed.clone(), destroyed]), "the second screen's implementation")?;
        same((first_log.panicked_calls(), second_log.panicked_calls()), (usize::from(panicking), 0), "the calls that panicked")?;
        // (The hook runs as each of the three flushes reaching the implementation begins, before it is recorded: given the
        // calls recorded before it. C refills the boxes before each, so each record shows C's copy, made before the hook.)
        let hooked = if scribbled { vec![flush, flush + 1, flush + 2] } else { Vec::new() };
        same(scribbled_at(), hooked, "the calls the hook ran at, by the calls recorded before each")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// A resource flushed to the front reaches the screen's implementation as given, through no context or a context of
/// its own, with every box given (none, two, and one); a panic at the flush stays in Rust.
///
/// No resource, a count with no boxes, a resource or a context its screen never made, and the allocation of C's copy of
/// the boxes refused reach nothing; nothing is left. `scribbled frontbuffer`: the client's boxes change as each flush
/// reaching the implementation begins (`scribble`), which must not reach it: it is given C's copy, made before. Each
/// run a process of its own.
#[test]
fn resources_flushed_to_the_front() {
    panicking_runs(&["frontbuffer".to_string(), "panicking frontbuffer".to_string(), "scribbled frontbuffer".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A region copied and a resource flushed reach the implementation as given, and a panic at the copy stays in Rust.
///
/// Each resource is lent by the glue's handle of it.
///
/// No destination, no source, no box, no resource to flush, and a resource its screen never made in each place reach
/// nothing; nothing is left. Each run a process of its own.
#[test]
fn regions_copied_and_resources_flushed() {
    panicking_runs(&["copy".to_string(), "panicking copy".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs a copy run in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// `panicking copy`: the implementation panics at the copy.
fn copy_run(run: &str) -> Option<Result<(), String>> {
    let panicking = match run {
        "copy" => false,
        "panicking copy" => true,
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        // (The copy is the call after the context and the two resources.)
        let copy = SCREEN_MADE.len() + 3;
        let first = if panicking { Recording::panicking(copy, copy + 1, Drops::Quiet) } else { Recording::new() };
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_copy takes the two addresses serve returned (serve.c's live struct pipe_screen), copies and flushes the first's resources and the second's, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_copy(one, two) };
        same(status, 0, "C's status")?;
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        let [copy_call, flush_call] = copied();
        let expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), RESOURCE_FILLED.to_string(), copy_call, flush_call, "destroy".to_string(), "destroy".to_string()];
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        same((first_log.panicked_calls(), second_log.panicked_calls()), (usize::from(panicking), 0), "the calls that panicked")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// Buffers cleared reach the implementation as given: every number, the stencil's mask, the scissor and none, the color's
/// four words and the depth whole.
///
/// No color reaches nothing; nothing is left. A process of its own.
#[test]
fn buffers_cleared_as_given() {
    panicking_runs(&["clear".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs the clear run in the process `one_panicking_run` makes for it; None for a run of another name.
fn clear_run(run: &str) -> Option<Result<(), String>> {
    if run != "clear" {
        return None;
    }
    Some((|| -> Result<(), String> {
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_clear takes the address serve returned (serve.c's live struct pipe_screen), clears through a context and destroys the screen")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        let status = unsafe { wc_caller_clear(address) };
        same(status, 0, "C's status")?;
        let top = TOP_BIT_32 + PAST_16_BITS;
        let scissor = wcontainers_gallium::ScissorState { minx: 0x8001, miny: 0x8002, maxx: 0x8003, maxy: 0x8004 };
        let color = [top + 3, top + 4, top + 5, top + 6];
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            format!("clear buffers {} color_clear_mask {} stencil_clear_mask 165 scissor_state {:?} color {color:?} depth -0.1875 stencil {}", top + 1, top + 2, Some(&scissor), top + 7),
            format!("clear buffers {} color_clear_mask {} stencil_clear_mask 90 scissor_state None color {color:?} depth 1e300 stencil {}", top + 8, top + 9, top + 10),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&log), Some(expected), "after the screen was made")?;
        same(log.alive(), 0, "values of the implementation alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// The surface caller.c's `filled_surface` gives, naming `texture`, as the implementation must receive it (p_state.h:412:
/// a format, a sample count and two layers of 16 bits each, a level of 32).
fn surface_of(texture: Option<&Arc<wcontainers_gallium_recording::Object>>) -> wcontainers_gallium::Surface<'_, wcontainers_gallium_recording::Object> {
    use wcontainers_gallium::values::Format;
    use wcontainers_gallium::{Reference, Surface};
    Surface {
        reference: Reference { count: -i32::try_from(PAST_16_BITS + 10).unwrap_or(i32::MAX) },
        format: Format(PAST_8_BITS + 20),
        nr_samples: PAST_8_BITS + 30,
        first_layer: PAST_8_BITS + 40,
        last_layer: PAST_8_BITS + 50,
        level: TOP_BIT_32 + PAST_16_BITS + 60,
        texture,
    }
}

/// The grid caller.c's `filled_grid` gives, naming `indirect` and `count`, as the implementation must receive it: every
/// number of p_state.h:951 whole (each 32 bits, its top bit set).
fn grid_launched(indirect: Option<&Arc<wcontainers_gallium_recording::Object>>, count: Option<&Arc<wcontainers_gallium_recording::Object>>) -> String {
    let top = TOP_BIT_32 + PAST_16_BITS;
    let info = wcontainers_gallium::GridInfo {
        variable_shared_mem: top + 101,
        work_dim: top + 102,
        block: [top + 110, top + 111, top + 112],
        last_block: [top + 120, top + 121, top + 122],
        grid: [top + 130, top + 131, top + 132],
        grid_base: [top + 140, top + 141, top + 142],
        indirect,
        indirect_offset: top + 151,
        indirect_stride: top + 152,
        draw_count: top + 153,
        indirect_draw_count_offset: top + 154,
        indirect_draw_count: count,
    };
    format!("launch_grid info {info:?}")
}

/// Surfaces cleared and grids launched reach the implementation as given: the surface naming its resource by the glue's
/// handle, the color's four words, every number, the depth and the render condition's flag whole; each grid with its
/// resources.
///
/// A surface or a grid naming a resource its screen never made, no surface, no color and no grid reach nothing; nothing
/// is left. A process of its own.
#[test]
fn surfaces_cleared_and_grids_launched_as_given() {
    panicking_runs(&["clear surfaces".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs the surfaces' run in the process `one_panicking_run` makes for it; None for a run of another name.
fn clear_surfaces_run(run: &str) -> Option<Result<(), String>> {
    if run != "clear surfaces" {
        return None;
    }
    Some((|| -> Result<(), String> {
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_clear_surfaces takes the two addresses serve returned (serve.c's live struct pipe_screen), clears surfaces and launches grids through a context of the first, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_clear_surfaces(one, two) };
        same(status, 0, "C's status")?;
        let resource = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let top = TOP_BIT_32 + PAST_16_BITS;
        let color = [top + 3, top + 4, top + 5, top + 6];
        let surface = surface_of(Some(&resource));
        let cleared = |condition: bool| format!("clear_render_target dst {surface:?} color {color:?} dstx {} dsty {} width {} height {} render_condition_enabled {condition}", top + 11, top + 12, top + 13, top + 14);
        let depth_cleared = |condition: bool| format!("clear_depth_stencil dst {surface:?} clear_flags {} depth -0.1875 stencil {} dstx {} dsty {} width {} height {} render_condition_enabled {condition}", top + 21, top + 22, top + 23, top + 24, top + 25, top + 26);
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            RESOURCE_FILLED.to_string(),
            cleared(true),
            depth_cleared(false),
            cleared(false),
            depth_cleared(true),
            grid_launched(Some(&resource), None),
            grid_launched(None, Some(&resource)),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// Vertex buffers and shader buffers set reach the implementation as given: each resource by the glue's handle of it, a
/// user buffer with no resource (its memory never read), every number whole, the stage past Mesa's table too, and
/// shader buffers none given with their count, one alone, and given with a count of 0 (no allocation made).
///
/// A list whose copy's allocation is refused, a buffer naming a resource its screen never made, and a count of vertex buffers with none given, reach nothing;
/// nothing is left. A process of its own.
#[test]
fn vertex_and_shader_buffers_set_as_given() {
    panicking_runs(&["buffers".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Shader images set reach the implementation as given: each resource by the glue's handle of it, every number whole,
/// the stage past Mesa's table too, and of each view's union the member Mesa's readers read (`tex` for a texture, whatever
/// its access says; `buf` for a buffer; `tex2d_from_buf` for a buffer whose access has the bit
/// PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER, other bits too; none for no resource), the others zero; the texture's two flags
/// each value, and each different from the other (llvmpipe's lp_jit.c reads all three this way); then a count with none given, the first view alone, and views given with a count of 0 (no allocation made). A list whose copy's allocation is refused and a view of a resource its screen
/// never made reach nothing; nothing is left. A process of its own.
#[test]
fn shader_images_set_as_given() {
    panicking_runs(&["images".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Mappings lent to Mesa and given back (caller.c's `wc_caller_mappings`): a buffer's by buffer_map and buffer_unmap, a
/// texture's through Mesa's own texture_map and texture_unmap (the transfer helper's transfer_map and transfer_unmap),
/// Mesa given each mapping's bytes and strides as the implementation made them, and the implementation given each back
/// with the bytes Mesa wrote last, and a flush's bytes and box as Mesa wrote and gave them; each map with no transfer
/// asked, no box, no resource or a resource of another screen, an unmap of none, a flush of no box or whose copy C could
/// not allocate, reaching nothing; a transfer of another screen's context given back through this one's reaching nothing,
/// and through its own given back; a map whose transfer C could not allocate given back at once with its bytes
/// unchanged; a mapping left at the screen's end ended with it. Nothing is left. A process of its own.
#[test]
fn mappings_lent_written_and_given_back() {
    panicking_runs(&["mappings".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs the mappings' run in the process `one_panicking_run` makes for it; None for a run of another name.
fn mappings_run(run: &str) -> Option<Result<(), String>> {
    use wcontainers_gallium::values::MapFlags;
    use wcontainers_gallium_recording::{MAPPED_BYTES, Object, mapped_bytes, mapped_strides};
    if run != "mappings" {
        return None;
    }
    Some((|| -> Result<(), String> {
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        let mut seen = vec![0_u8; 2 * MAPPED_BYTES];
        let mut numbers = [0_u64; 4];
        #[expect(unsafe_code, reason = "caller.c: wc_caller_mappings takes the two addresses serve returned (serve.c's live struct pipe_screen), writes two mappings' bytes to `seen` and four numbers to `numbers`, and destroys both screens")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; `seen` holds two mappings' bytes and
        // `numbers` four numbers, ours and live for the call.
        let status = unsafe { wc_caller_mappings(one, two, seen.as_mut_ptr(), numbers.as_mut_ptr()) };
        same(status, 0, "C's status")?;
        // (Made in order: the texture, the buffer, then the mappings: the buffer's, the texture's, the one given back at
        // once, the one left.)
        let (texture, buffer) = (Object::new("Resource", 0), Object::new("Resource", 1));
        let mapping = |number: usize| Object::new("Mapping", number);
        let mut lent = mapped_bytes(2);
        lent.extend(mapped_bytes(3));
        same(seen, lent, "the bytes Mesa was lent")?;
        let ((stride, layer_stride), (texture_stride, texture_layer_stride)) = (mapped_strides(2), mapped_strides(3));
        same(numbers, [u64::from(stride), layer_stride, u64::from(texture_stride), texture_layer_stride], "the strides Mesa was given")?;
        let written = |first: u8| (0..MAPPED_BYTES).map(|at| first + u8::try_from(at).unwrap_or(0)).collect::<Vec<u8>>();
        let (mapped_box, region) = (filled_box(80), filled_box(90));
        let buffer_made = RESOURCE_FILLED.replace("TextureTarget(162)", "TextureTarget(0)");
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            RESOURCE_FILLED.to_string(),
            buffer_made.clone(),
            format!("buffer_map resource {buffer:?} level 5 usage {:?} arg4 {mapped_box:?}", MapFlags(3)),
            format!("helper_transfer_flush_region ptrans {:?} written {:?} box_ {region:?}", mapping(2), written(0x80)),
            format!("buffer_unmap transfer {:?} written {:?}", mapping(2), written(0x40)),
            format!("helper_transfer_map prsc {texture:?} level 4 usage {:?} box_ {mapped_box:?}", MapFlags(2)),
            format!("helper_transfer_unmap ptrans {:?} written {:?}", mapping(3), written(0x10)),
            format!("buffer_map resource {buffer:?} level 0 usage {:?} arg4 {mapped_box:?}", MapFlags(1)),
            format!("buffer_unmap transfer {:?} written {:?}", mapping(4), mapped_bytes(4)),
            format!("buffer_map resource {buffer:?} level 0 usage {:?} arg4 {mapped_box:?}", MapFlags(2)),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        // (The second screen's buffer and texture, numbered 0 and 1, and its mappings, 2 and 3, never written.)
        let elsewhere = vec![
            PLAIN_CONTEXT.to_string(),
            buffer_made,
            RESOURCE_FILLED.to_string(),
            format!("buffer_map resource {:?} level 0 usage {:?} arg4 {mapped_box:?}", Object::new("Resource", 0), MapFlags(1)),
            format!("buffer_unmap transfer {:?} written {:?}", mapping(2), mapped_bytes(2)),
            format!("helper_transfer_map prsc {:?} level 1 usage {:?} box_ {mapped_box:?}", Object::new("Resource", 1), MapFlags(1)),
            format!("helper_transfer_unmap ptrans {:?} written {:?}", mapping(3), mapped_bytes(3)),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(elsewhere), "the second screen's implementation")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// Runs the images' run in the process `one_panicking_run` makes for it; None for a run of another name.
fn images_run(run: &str) -> Option<Result<(), String>> {
    use wcontainers_gallium::values::{Format, MesaShaderStage};
    use wcontainers_gallium::{ImageView, ImageViewU, ImageViewUBuf, ImageViewUTex, Tex2dFromBuf};
    if run != "images" {
        return None;
    }
    Some((|| -> Result<(), String> {
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_images takes the two addresses serve returned (serve.c's live struct pipe_screen), sets shader images through a context of the first, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_images(one, two) };
        same(status, 0, "C's status")?;
        let (texture, buffer) = (Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0)), Arc::new(wcontainers_gallium_recording::Object::new("Resource", 1)));
        let top = TOP_BIT_32 + PAST_16_BITS;
        let (no_tex, no_buf, no_tex2d) = (ImageViewUTex { first_layer: 0, last_layer: 0, level: 0, single_layer_view: false, is_2d_view_of_3d: false }, ImageViewUBuf { offset: 0, size: 0 }, Tex2dFromBuf { offset: 0, row_stride: 0, width: 0, height: 0 });
        let tex = ImageViewUTex { first_layer: u32::from(TOP_BIT_16) + 21, last_layer: u32::from(TOP_BIT_16) + 22, level: 0x80 + 23, single_layer_view: true, is_2d_view_of_3d: false };
        let other_tex = ImageViewUTex { first_layer: u32::from(TOP_BIT_16) + 71, last_layer: u32::from(TOP_BIT_16) + 72, level: 0x80 + 73, single_layer_view: false, is_2d_view_of_3d: true };
        // (Mesa's p_defines.h: PIPE_IMAGE_ACCESS_READ_WRITE 3, PIPE_IMAGE_ACCESS_TEX2D_FROM_BUFFER 1 << 4.)
        let (read_write, tex2d_from_buffer) = (3, 1 << 4);
        let images = [
            ImageView { resource: Some(&texture), format: Format(5262), access: TOP_BIT_16 + 1, shader_access: TOP_BIT_16 + 11, u: ImageViewU { tex, buf: no_buf, tex2d_from_buf: no_tex2d } },
            ImageView { resource: Some(&buffer), format: Format(5263), access: TOP_BIT_16 + 2, shader_access: TOP_BIT_16 + 12, u: ImageViewU { tex: no_tex, buf: ImageViewUBuf { offset: top + 31, size: top + 32 }, tex2d_from_buf: no_tex2d } },
            ImageView { resource: Some(&buffer), format: Format(5264), access: TOP_BIT_16 + tex2d_from_buffer + read_write, shader_access: TOP_BIT_16 + 13, u: ImageViewU { tex: no_tex, buf: no_buf, tex2d_from_buf: Tex2dFromBuf { offset: top + 41, row_stride: TOP_BIT_16 + 42, width: TOP_BIT_16 + 43, height: TOP_BIT_16 + 44 } } },
            ImageView { resource: None, format: Format(5265), access: TOP_BIT_16 + 4, shader_access: TOP_BIT_16 + 14, u: ImageViewU { tex: no_tex, buf: no_buf, tex2d_from_buf: no_tex2d } },
            ImageView { resource: Some(&texture), format: Format(5266), access: TOP_BIT_16 + tex2d_from_buffer, shader_access: TOP_BIT_16 + 15, u: ImageViewU { tex: other_tex, buf: no_buf, tex2d_from_buf: no_tex2d } },
        ];
        let stage = MesaShaderStage(i32::try_from(PAST_16_BITS + 5).unwrap_or(i32::MAX));
        let none: Option<&[ImageView<'_, wcontainers_gallium_recording::Object>]> = None;
        // (The buffer's template is filled_resource's with the target PIPE_BUFFER, 0.)
        let buffer_made = RESOURCE_FILLED.replace("TextureTarget(162)", "TextureTarget(0)");
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            RESOURCE_FILLED.to_string(),
            buffer_made.clone(),
            format!("set_shader_images shader {stage:?} start_slot {} count 5 unbind_num_trailing_slots {} images {:?}", top + 61, top + 62, Some(&images[..])),
            format!("set_shader_images shader {stage:?} start_slot {} count 2 unbind_num_trailing_slots {} images {none:?}", top + 63, top + 64),
            format!("set_shader_images shader {stage:?} start_slot {} count 1 unbind_num_trailing_slots {} images {:?}", top + 67, top + 68, Some(&images[..1])),
            format!("set_shader_images shader {stage:?} start_slot {} count 0 unbind_num_trailing_slots {} images {:?}", top + 65, top + 66, Some(&images[..0])),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![buffer_made, "destroy".to_string()]), "the second screen's implementation")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// Runs a run of the constant buffers in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// `scribbled constant buffers`: the client's constants change as each call reaching the implementation begins.
fn constant_buffers_run(run: &str) -> Option<Result<(), String>> {
    use wcontainers_gallium::ConstantBuffer;
    use wcontainers_gallium::values::MesaShaderStage;
    let scribbled = match run {
        "constant buffers" => false,
        "scribbled constant buffers" => true,
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        let first = if scribbled { Recording::answering(Answers { during: Some(scribble), ..Answers::default() }) } else { Recording::new() };
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_constant_buffers takes the two addresses serve returned (serve.c's live struct pipe_screen), sets constant buffers through a context of the first, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_constant_buffers(one, two) };
        same(status, 0, "C's status")?;
        let resource = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let top = TOP_BIT_32 + PAST_16_BITS;
        let stage = MesaShaderStage(i32::try_from(PAST_16_BITS + 5).unwrap_or(i32::MAX));
        let set = |index: u32, buffer: Option<&ConstantBuffer<'_, wcontainers_gallium_recording::Object>>| format!("set_constant_buffer shader {stage:?} index {index} buf {buffer:?}");
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            RESOURCE_FILLED.to_string(),
            set(top + 60, Some(&ConstantBuffer { buffer: Some(&resource), buffer_offset: top + 61, buffer_size: top + 62, user_buffer: None })),
            set(top + 63, Some(&ConstantBuffer { buffer: None, buffer_offset: top + 64, buffer_size: CONSTANTS.len().try_into().unwrap_or(u32::MAX), user_buffer: Some(&constants()) })),
            set(top + 65, Some(&ConstantBuffer { buffer: None, buffer_offset: top + 64, buffer_size: 0, user_buffer: Some(&[]) })),
            set(top + 66, None),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        // (The hook runs as each of the four calls reaching the implementation begins, before it is recorded: given the
        // calls recorded before it, the context and the resource first. C filled the constants just before the second and
        // copied them before its hook ran.)
        let set_first = SCREEN_MADE.len() + 2;
        let hooked = if scribbled { vec![set_first, set_first + 1, set_first + 2, set_first + 3] } else { Vec::new() };
        same(scribbled_at(), hooked, "the calls the hook ran at, by the calls recorded before each")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// caller.c's WC_CONSTANT_BYTES: the constants it gives in client memory.
const CONSTANTS: std::ops::Range<u32> = 0..24;

/// The constants caller.c gives in client memory: the bytes 3 + 7 * i.
fn constants() -> Vec<u8> {
    CONSTANTS.map(|at| u8::try_from((3 + 7 * at) % 256).unwrap_or(u8::MAX)).collect()
}

/// Constant buffers reach the implementation as given: a resource with its range, constants in client memory (C's copy
/// of them, from their start, the offset not applied), client memory of no length, and none. The copy's allocation
/// refused, or another screen's resource, reaches nothing; nothing is left. `scribbled constant buffers`: the client's
/// constants change as each call begins (`scribble`), which must not reach it. Each run a process of its own.
#[test]
fn constant_buffers_reach_the_implementation_as_given() {
    panicking_runs(&["constant buffers".to_string(), "scribbled constant buffers".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs the buffers' run in the process `one_panicking_run` makes for it; None for a run of another name.
fn buffers_run(run: &str) -> Option<Result<(), String>> {
    use wcontainers_gallium::values::MesaShaderStage;
    use wcontainers_gallium::{ShaderBuffer, VertexBuffer, VertexBufferBuffer};
    if run != "buffers" {
        return None;
    }
    Some((|| -> Result<(), String> {
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_buffers takes the two addresses serve returned (serve.c's live struct pipe_screen), sets vertex and shader buffers through a context of the first, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_buffers(one, two) };
        same(status, 0, "C's status")?;
        let resource = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let top = TOP_BIT_32 + PAST_16_BITS;
        let vertex = [
            VertexBuffer { is_user_buffer: false, buffer_offset: top + 31, buffer: VertexBufferBuffer { resource: Some(&resource) } },
            VertexBuffer { is_user_buffer: false, buffer_offset: top + 32, buffer: VertexBufferBuffer { resource: None } },
            VertexBuffer { is_user_buffer: true, buffer_offset: top + 33, buffer: VertexBufferBuffer { resource: None } },
        ];
        let shader = [ShaderBuffer { buffer: Some(&resource), buffer_offset: top + 43, buffer_size: top + 44 }, ShaderBuffer { buffer: None, buffer_offset: top + 45, buffer_size: top + 46 }];
        let stage = MesaShaderStage(i32::try_from(PAST_16_BITS + 4).unwrap_or(i32::MAX));
        let none: Option<&[ShaderBuffer<'_, wcontainers_gallium_recording::Object>]> = None;
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            RESOURCE_FILLED.to_string(),
            format!("set_vertex_buffers arg2 {:?}", &vertex[..]),
            format!("set_vertex_buffers arg2 {:?}", &[] as &[VertexBuffer<'_, wcontainers_gallium_recording::Object>]),
            format!("set_shader_buffers shader {stage:?} start_slot {} count 2 buffers {:?} writable_bitmask {}", top + 41, Some(&shader[..]), top + 42),
            format!("set_shader_buffers shader {stage:?} start_slot {} count 3 buffers {none:?} writable_bitmask {}", top + 47, top + 48),
            format!("set_shader_buffers shader {stage:?} start_slot {} count 1 buffers {:?} writable_bitmask {}", top + 51, Some(&shader[..1]), top + 52),
            format!("set_shader_buffers shader {stage:?} start_slot {} count 0 buffers {:?} writable_bitmask {}", top + 49, Some(&shader[..0]), top + 50),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// How many calls caller.c's `wc_caller_mipmap` makes (its WC_MIPMAP_CALLS).
const MIPMAP_CALLS: usize = 3;

/// Mipmaps generated reach the implementation as given, and Mesa is given its answer: true, false, and false where it
/// panics.
///
/// The resource is lent by the glue's handle of it; every number, and the format (past Mesa's table too), is carried
/// whole. No resource and a resource its screen never made reach nothing and answer false; nothing is left. Each run a
/// process of its own.
#[test]
fn mipmaps_generated_with_the_implementations_answer() {
    panicking_runs(&["mipmap".to_string(), "mipmap answering false".to_string(), "panicking mipmap".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs a mipmap run in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// `mipmap answering false`: the implementation answers false. `panicking mipmap`: it panics at the call.
fn mipmap_run(run: &str) -> Option<Result<(), String>> {
    let (panicking, truth) = match run {
        "mipmap" => (false, true),
        "mipmap answering false" => (false, false),
        "panicking mipmap" => (true, true),
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        // (The call is the one after the context and the resource.)
        let call = SCREEN_MADE.len() + 2;
        let first = if panicking { Recording::panicking(call, call + 1, Drops::Quiet) } else { Recording::answering(Answers { truth, ..Answers::default() }) };
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        let mut answers = [0_u8; MIPMAP_CALLS];
        #[expect(unsafe_code, reason = "caller.c: wc_caller_mipmap takes the two addresses serve returned (serve.c's live struct pipe_screen) and room for WC_MIPMAP_CALLS answers, generates mipmaps of the first's resource and the second's, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both; `answers` is ours, of MIPMAP_CALLS bytes.
        let status = unsafe { wc_caller_mipmap(one, two, answers.as_mut_ptr()) };
        same(status, 0, "C's status")?;
        let resource = Arc::new(wcontainers_gallium_recording::Object::new("Resource", 0));
        let top = TOP_BIT_32 + PAST_16_BITS;
        let format = wcontainers_gallium::values::Format(PAST_16_BITS + 5);
        let generated = format!("generate_mipmap resource {resource:?} format {format:?} base_level {} last_level {} first_layer {} last_layer {}", top + 1, top + 2, top + 3, top + 4);
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        let expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), generated, "destroy".to_string(), "destroy".to_string()];
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        same(answers, [u8::from(truth && !panicking), 0, 0], "the answers Mesa was given")?;
        same((first_log.panicked_calls(), second_log.panicked_calls()), (usize::from(panicking), 0), "the calls that panicked")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// The calls caller.c's `wc_caller_queries` makes that must reach the first screen's implementation.
///
/// After its context. Mesa's union of a result is lent as `size` zero bytes; every other call of that run is refused.
fn queried(size: usize) -> Vec<String> {
    use wcontainers_gallium::values::{QueryType, RenderCondFlag};
    let object = |kind: &'static str, number| wcontainers_gallium_recording::Object::new(kind, number);
    let (counter, stamp, finished) = (object("Query", 0), object("EndOnlyQuery", 1), object("EndOnlyQuery", 2));
    let zeros = vec![0_u8; size];
    let top = TOP_BIT_32 + PAST_16_BITS;
    vec![
        format!("create_query query_type {:?} index {}", QueryType::PIPE_QUERY_OCCLUSION_COUNTER, top + 1),
        format!("create_query_end_only_query query_type {:?} index {}", QueryType::PIPE_QUERY_TIMESTAMP, top + 2),
        format!("create_query_end_only_query query_type {:?} index 3", QueryType::PIPE_QUERY_GPU_FINISHED),
        format!("begin_query q {counter:?}"),
        format!("end_query q {counter:?}"),
        format!("get_query_result q {counter:?} wait true result {zeros:?}"),
        format!("render_condition query {:?} condition false mode {:?}", Some(&counter), RenderCondFlag::PIPE_RENDER_COND_BY_REGION_NO_WAIT),
        format!("end_query_end_only_query q {stamp:?}"),
        format!("get_query_result_end_only_query q {stamp:?} wait false result {zeros:?}"),
        format!("render_condition_end_only_query query {stamp:?} condition true mode {:?}", RenderCondFlag::PIPE_RENDER_COND_NO_WAIT),
        format!("render_condition query None condition false mode {:?}", RenderCondFlag::PIPE_RENDER_COND_BY_REGION_WAIT),
        format!("begin_query q {counter:?}"),
        format!("destroy_query_active_query q {counter:?}"),
        format!("destroy_query_end_only_query q {stamp:?}"),
        format!("destroy_query_end_only_query q {finished:?}"),
    ]
}

/// Queries live as Mesa lives them, each call reaching the implementation as the kind the query is then.
///
/// A result reaches Mesa's union only where ready. A call on a query of another kind, into no union, on another
/// screen's query or a key never handed out reaches nothing. Each run a process of its own: ready, then not.
#[test]
fn queries_through_their_lives() {
    panicking_runs(&["queries".to_string(), "queries not ready".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// The implementation panicking at each call of a query's life in turn stays in Rust.
///
/// C sees false or none, the process lives, every value of the implementation dies and nothing is left. A process of its own.
#[test]
fn query_calls_panicking_stay_in_rust() {
    panicking_runs(&["panicking queries".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs a query run in the process `one_panicking_run` makes for it; None for a run of another name.
fn query_run(run: &str) -> Option<Result<(), String>> {
    let ready = match run {
        "queries" => true,
        "queries not ready" => false,
        "panicking queries" => return Some(panicking_queries()),
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        let first = Recording::answering(Answers { truth: ready, ..Answers::default() });
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_queries takes the two addresses serve returned (serve.c's live struct pipe_screen), makes, turns, reads and destroys queries of each and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_queries(one, two, i32::from(ready)) };
        same(status, 0, "C's status (2: an object not made; 3: an answer not as stated)")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_query_result_size answers sizeof(union pipe_query_result) and reads nothing")]
        // SAFETY: a C function of no arguments.
        let size = unsafe { wc_caller_query_result_size() };
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        let mut expected = vec![PLAIN_CONTEXT.to_string()];
        expected.extend(queried(size));
        expected.extend(["destroy".to_string(), "destroy".to_string()]);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        let elsewhere = wcontainers_gallium_recording::Object::new("Query", 0);
        let other = vec![PLAIN_CONTEXT.to_string(), format!("create_query query_type {:?} index 4", wcontainers_gallium::values::QueryType::PIPE_QUERY_OCCLUSION_COUNTER), format!("destroy_query q {elsewhere:?}"), "destroy".to_string(), "destroy".to_string()];
        same(after(&second_log), Some(other), "the second screen's implementation")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// `wc_caller_query_life` on an implementation panicking at each of its calls in turn.
///
/// Each call is recorded where it panics, every value dies, and nothing is left.
fn panicking_queries() -> Result<(), String> {
    // (The calls of the life after the context: two makes, then the counter's six and the timestamp's four.)
    let calls = 12;
    for at in 0..calls {
        let panicking = SCREEN_MADE.len() + 1 + at;
        let recording = Recording::panicking(panicking, panicking + 1, Drops::Quiet);
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_query_life takes the address serve returned (serve.c's live struct pipe_screen), lives queries' lives through a context of it and destroys it")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        unsafe { wc_caller_query_life(address) };
        same(log.panicked_calls(), 1, &format!("the calls that panicked (the call {at} of the life)"))?;
        same(log.alive(), 0, &format!("values of the implementation alive (panicking at {at})"))?;
    }
    same(leaks_now(), false, "memory serve.c allocated is left")
}

/// Fences live as Mesa keeps them, the glue's handle let go at the last reference.
///
/// A wait on no fence or through another screen's context, a reference of no pointer and a fence set to itself reach
/// nothing. Each run a process of its own: then the implementation panicking at each fence call in turn.
#[test]
fn fences_counted_waited_on_and_let_go() {
    panicking_runs(&["fences".to_string(), "panicking fences".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs a fence run in the process `one_panicking_run` makes for it; None for a run of another name.
fn fence_run(run: &str) -> Option<Result<(), String>> {
    match run {
        "fences" => {}
        "panicking fences" => return Some(panicking_fences()),
        _ => return None,
    }
    Some((|| -> Result<(), String> {
        use wcontainers_gallium::values::FlushFlags;
        let (first, second) = (Recording::new(), Recording::new());
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_fences takes the two addresses serve returned (serve.c's live struct pipe_screen), makes, counts, waits on and lets go of fences of the first and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_fences(one, two) };
        same(status, 0, "C's status (2: an object not made; 3: an answer or a count not as stated)")?;
        let fence = |number| wcontainers_gallium_recording::Object::new("Fence", number);
        let timeout = (u64::from(TOP_BIT_32) << u32::BITS) + u64::from(PAST_16_BITS) + 1;
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            format!("flush flags {:?}", FlushFlags::PIPE_FLUSH_END_OF_FRAME),
            format!("fence_finish ctx Some(0) fence {:?} timeout {timeout}", fence(0)),
            format!("fence_finish ctx None fence {:?} timeout 8", fence(0)),
            format!("flush flags {:?}", FlushFlags(0)),
            format!("flush flags {:?}", FlushFlags::PIPE_FLUSH_ASYNC),
            format!("fence_finish ctx Some(0) fence {:?} timeout 9", fence(1)),
            format!("flush flags {:?}", FlushFlags::PIPE_FLUSH_END_OF_FRAME),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![PLAIN_CONTEXT.to_string(), "destroy".to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        // (The four fences die before the context: the first at its last reference, those no flush kept as they are made,
        // the second at its last reference.)
        same(first_log.deaths(), vec!["Fence", "Fence", "Fence", "Fence", "context", "screen"], "what died, in order")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// `wc_caller_fence_life` on an implementation panicking at each of its fence calls in turn.
///
/// Each call is recorded where it panics, every value dies, and nothing is left.
fn panicking_fences() -> Result<(), String> {
    // (The calls of the life after the context: three flushes and two waits.)
    let calls = 5;
    for at in 0..calls {
        let panicking = SCREEN_MADE.len() + 1 + at;
        let recording = Recording::panicking(panicking, panicking + 1, Drops::Quiet);
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_fence_life takes the address serve returned (serve.c's live struct pipe_screen), lives a fence's life through a context of it and destroys it")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        unsafe { wc_caller_fence_life(address) };
        same(log.panicked_calls(), 1, &format!("the calls that panicked (the call {at} of the life)"))?;
        same(log.alive(), 0, &format!("values of the implementation alive (panicking at {at})"))?;
    }
    same(leaks_now(), false, "memory serve.c allocated is left")
}

/// How many bytes caller.c's `wc_caller_subdata` gives (its WC_SUBDATA_BYTES).
///
/// Byte i is i * 7 + 3, wrapped to a byte.
const SUBDATA: usize = 300;

/// Client bytes given as a resource's data reach the implementation as given, copied exactly: 300 of them, one and two.
///
/// A length of 0 is no bytes, whatever the address. A length with no bytes, no resource, another screen's resource and
/// C's copy refused reach nothing; a panic stays in Rust. Each run a process of its own.
#[test]
fn data_set_from_client_bytes() {
    panicking_runs(&["subdata".to_string(), "panicking subdata".to_string(), "scribbled subdata".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs a subdata run in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// `panicking subdata`: the implementation panics at the first. `scribbled subdata`: the client's bytes change as the
/// implementation is called (`scribble`), which must not reach it.
fn subdata_run(run: &str) -> Option<Result<(), String>> {
    let (panicking, scribbled) = match run {
        "subdata" => (false, false),
        "panicking subdata" => (true, false),
        "scribbled subdata" => (false, true),
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        use wcontainers_gallium::values::MapFlags;
        // (The first is the call after the context and the resource.)
        let set = SCREEN_MADE.len() + 2;
        let first = if panicking {
            Recording::panicking(set, set + 1, Drops::Quiet)
        } else if scribbled {
            Recording::answering(Answers { during: Some(scribble), ..Answers::default() })
        } else {
            Recording::new()
        };
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_subdata takes the two addresses serve returned (serve.c's live struct pipe_screen), sets data of the first's resource and the second's, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_subdata(one, two) };
        same(status, 0, "C's status")?;
        let resource = wcontainers_gallium_recording::Object::new("Resource", 0);
        let top = TOP_BIT_32 + PAST_16_BITS;
        let bytes: Vec<u8> = (0..SUBDATA).map(|at| u8::try_from((at * 7 + 3) % 256).unwrap_or(u8::MAX)).collect();
        let expected = vec![
            PLAIN_CONTEXT.to_string(),
            RESOURCE_FILLED.to_string(),
            format!("buffer_subdata arg1 {resource:?} usage {:?} offset {} data {bytes:?}", MapFlags(top + 1), top + 2),
            format!("buffer_subdata arg1 {resource:?} usage {:?} offset {} data []", MapFlags(top + 3), top + 4),
            format!("buffer_subdata arg1 {resource:?} usage {:?} offset {} data []", MapFlags(top + 5), top + 6),
            format!("buffer_subdata arg1 {resource:?} usage {:?} offset {} data {:?}", MapFlags(top + 9), top + 10, if scribbled { vec![SCRIBBLED] } else { bytes.get(1..2).map(<[u8]>::to_vec).unwrap_or_default() }),
            format!("buffer_subdata arg1 {resource:?} usage {:?} offset {} data {:?}", MapFlags(top + 11), top + 12, if scribbled { vec![SCRIBBLED; 2] } else { bytes.get(2..4).map(<[u8]>::to_vec).unwrap_or_default() }),
            "destroy".to_string(),
            "destroy".to_string(),
        ];
        let after = |log: &wcontainers_gallium_recording::Log| log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec);
        same(after(&first_log), Some(expected), "the first screen's implementation")?;
        same(after(&second_log), Some(vec![RESOURCE_FILLED.to_string(), "destroy".to_string()]), "the second screen's implementation")?;
        // (The hook runs as each of the five buffer_subdata calls reaching the implementation begins, before it is
        // recorded: given the calls recorded before it. The client's bytes are then all SCRIBBLED, so C copies the one
        // byte and the two bytes given after the first call from them.)
        let hooked = if scribbled { vec![set, set + 1, set + 2, set + 3, set + 4] } else { Vec::new() };
        same(scribbled_at(), hooked, "the calls the hook ran at, by the calls recorded before each")?;
        let client = if scribbled { vec![SCRIBBLED; SUBDATA] } else { bytes };
        same(client_bytes(), client, "the client's bytes after the calls")?;
        same((first_log.panicked_calls(), second_log.panicked_calls()), (usize::from(panicking), 0), "the calls that panicked")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// One texture_subdata call caller.c's `wc_caller_texture_subdata` makes that reaches the first screen's implementation.
struct TextureSet {
    /// The resource, by number.
    resource: usize,
    /// The level past `TOP_BIT_32 + PAST_16_BITS`; the map flags are one past it.
    level: u32,
    /// The box's width, height and depth, from x 1, y 2 and z 3.
    size: (i32, i32, i16),
    /// The client's bytes lent, by place.
    reach: core::ops::Range<usize>,
    /// The rows' stride, in bytes.
    stride: u32,
    /// The layers' stride, in bytes.
    layer_stride: u64,
}

/// The texture_subdata calls caller.c's `wc_caller_texture_subdata` makes that reach the first screen's implementation.
///
/// Each length is what Mesa's own texture_subdata reads (util_copy_box from u_transfer.c:103): the layers less one times
/// the layer stride, the rows of blocks less one times the stride, and one row of blocks; RGBA8 is 4 bytes a texel,
/// DXT1 8 bytes a block of 4 by 4, R8 a byte, R8G8_B8G8_422 4 bytes a block of 2 by 1, ASTC 5x4 16 bytes a block of 5
/// by 4 (u_format.yaml), and Y8_U8V8_420, a block of 0 bits, a byte (util_format_get_blocksize, u_format.h:917). A box
/// of no width, height or depth reads none.
const TEXTURE_SET: [TextureSet; 18] = [
    TextureSet { resource: 0, level: 1, size: (2, 2, 2), reach: 0..60, stride: 12, layer_stride: 40 },
    TextureSet { resource: 0, level: 3, size: (1, 1, 1), reach: 4..8, stride: 100, layer_stride: 1000 },
    TextureSet { resource: 0, level: 5, size: (3, 1, 1), reach: 8..20, stride: 0, layer_stride: 0 },
    TextureSet { resource: 0, level: 7, size: (1, 2, 1), reach: 16..28, stride: 8, layer_stride: 0 },
    TextureSet { resource: 0, level: 9, size: (4, 2, 1), reach: 20..40, stride: 4, layer_stride: 0 },
    TextureSet { resource: 0, level: 11, size: (1, 1, 2), reach: 40..48, stride: 0, layer_stride: 4 },
    TextureSet { resource: 1, level: 13, size: (5, 5, 1), reach: 0..48, stride: 32, layer_stride: 0 },
    TextureSet { resource: 1, level: 15, size: (4, 4, 1), reach: 48..56, stride: 0, layer_stride: 0 },
    TextureSet { resource: 2, level: 25, size: (1, 1, 1), reach: 60..61, stride: 0, layer_stride: 0 },
    TextureSet { resource: 2, level: 27, size: (2, 1, 1), reach: 61..63, stride: 0, layer_stride: 0 },
    TextureSet { resource: 0, level: 29, size: (1, 1, 1), reach: 63..67, stride: 0, layer_stride: (1 << 32) + 5 },
    TextureSet { resource: 4, level: 31, size: (3, 2, 1), reach: 70..86, stride: 8, layer_stride: 0 },
    TextureSet { resource: 5, level: 33, size: (9, 5, 1), reach: 90..162, stride: 40, layer_stride: 0 },
    TextureSet { resource: 6, level: 35, size: (3, 2, 1), reach: 170..177, stride: 4, layer_stride: 0 },
    TextureSet { resource: 0, level: 37, size: (1, 1, 1), reach: 180..184, stride: 2_147_483_647, layer_stride: 0 },
    TextureSet { resource: 0, level: 17, size: (0, 2, 1), reach: 0..0, stride: 4, layer_stride: 4 },
    TextureSet { resource: 0, level: 19, size: (2, 0, 1), reach: 0..0, stride: 4, layer_stride: 4 },
    TextureSet { resource: 0, level: 21, size: (2, 1, 0), reach: 0..0, stride: 4, layer_stride: 4 },
];

/// Texture data set from client bytes reaches the implementation as given, the bytes the box reaches copied exactly.
///
/// One texel, a row, rows and layers apart by their strides (overlapping too), blocks of a compressed format, blocks
/// that are not square, a planar format's blocks of 0 bits, a stride of INT32_MAX, and none where the box has no width,
/// height or depth. No resource, no box, a length with no bytes, a negative size, a stride
/// past INT32_MAX, lengths that wrap, a resource of a format Mesa does not describe, another screen's resource and
/// C's copy refused reach
/// nothing; a panic stays in Rust; the client's bytes changing as the implementation is called do not reach it. Each run
/// a process of its own.
#[test]
fn texture_data_set_from_client_bytes() {
    panicking_runs(&["texture subdata".to_string(), "panicking texture subdata".to_string(), "scribbled texture subdata".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs a texture subdata run in the process `one_panicking_run` makes for it; None for a run of another name.
///
/// `panicking texture subdata`: the implementation panics at the first. `scribbled texture subdata`: the client's bytes
/// change as each call is served (`scribble`); C copied the first call's bytes before, and copies the later calls' from
/// the changed bytes.
fn texture_subdata_run(run: &str) -> Option<Result<(), String>> {
    let (panicking, scribbled) = match run {
        "texture subdata" => (false, false),
        "panicking texture subdata" => (true, false),
        "scribbled texture subdata" => (false, true),
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        use wcontainers_gallium::values::MapFlags;
        // (The first is the call after the context and the seven resources.)
        let set = SCREEN_MADE.len() + 8;
        let first = if panicking {
            Recording::panicking(set, set + 1, Drops::Quiet)
        } else if scribbled {
            Recording::answering(Answers { during: Some(scribble), ..Answers::default() })
        } else {
            Recording::new()
        };
        let second = Recording::new();
        let (first_log, second_log) = (Arc::clone(&first.log), Arc::clone(&second.log));
        let one = wcontainers_gallium_direct::serve::serve(first).ok_or("the first screen is not served")?;
        let two = wcontainers_gallium_direct::serve::serve(second).ok_or("the second screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_texture_subdata takes the two addresses serve returned (serve.c's live struct pipe_screen), sets texture data of the first's resources and the second's, and destroys both")]
        // SAFETY: both addresses are screens serve made just now, not yet destroyed; the call destroys both.
        let status = unsafe { wc_caller_texture_subdata(one, two) };
        same(status, 0, "C's status")?;
        let top = TOP_BIT_32 + PAST_16_BITS;
        let bytes: Vec<u8> = (0..SUBDATA).map(|at| u8::try_from((at * 7 + 3) % 256).unwrap_or(u8::MAX)).collect();
        let expected: Vec<String> = TEXTURE_SET
            .iter()
            .enumerate()
            .map(|(at, set)| {
                let resource = wcontainers_gallium_recording::Object::new("Resource", set.resource);
                let (width, height, depth) = set.size;
                let area = wcontainers_gallium::PipeBox { x: 1, width, y: 2, height, z: 3, depth };
                let data = if scribbled && at > 0 { vec![SCRIBBLED; set.reach.len()] } else { bytes.get(set.reach.clone()).map(<[u8]>::to_vec).unwrap_or_default() };
                let (stride, layer_stride) = (set.stride, set.layer_stride);
                format!("texture_subdata arg1 {resource:?} level {} usage {:?} arg4 {area:?} data {data:?} stride {stride} layer_stride {layer_stride}", top + set.level, MapFlags(top + set.level + 1))
            })
            .collect();
        let texture_calls = |log: &wcontainers_gallium_recording::Log| log.calls().into_iter().filter(|call| call.starts_with("texture_subdata ")).collect::<Vec<_>>();
        same(texture_calls(&first_log), expected, "the first screen's texture data set")?;
        same(texture_calls(&second_log), Vec::<String>::new(), "the second screen's texture data set")?;
        // (The hook runs as each call reaching the implementation begins, given the calls recorded before it.)
        let hooked: Vec<usize> = if scribbled { (set..set + TEXTURE_SET.len()).collect() } else { Vec::new() };
        same(scribbled_at(), hooked, "the calls the hook ran at, by the calls recorded before each")?;
        same((first_log.panicked_calls(), second_log.panicked_calls()), (usize::from(panicking), 0), "the calls that panicked")?;
        same(first_log.alive() + second_log.alive(), 0, "values of the implementations alive")?;
        same(leaks_now(), false, "memory serve.c allocated is left")
    })())
}

/// The byte caller.c's `wc_caller_scribble` writes over each of the client's bytes.
const SCRIBBLED: u8 = 0xee;

/// The number of calls recorded before each call `scribble` ran at, in order.
static SCRIBBLED_AT: std::sync::Mutex<Vec<usize>> = std::sync::Mutex::new(Vec::new());

/// The numbers `scribble` was given, in order.
fn scribbled_at() -> Vec<usize> {
    SCRIBBLED_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).clone()
}

/// The client's bytes caller.c's `wc_caller_subdata` gives, as they are now.
fn client_bytes() -> Vec<u8> {
    let mut bytes = vec![u8::MIN; SUBDATA];
    #[expect(unsafe_code, reason = "caller.c: wc_caller_subdata_client writes exactly WC_SUBDATA_BYTES (SUBDATA) bytes to the address it is given")]
    // SAFETY: the address is of SUBDATA bytes of ours, borrowed for the call only.
    unsafe {
        wc_caller_subdata_client(bytes.as_mut_ptr());
    }
    bytes
}

/// The client's bytes changed as each method lent client bytes begins (caller.c's `wc_caller_scribble`).
///
/// `recorded`: the calls recorded before it, kept in order (`scribbled_at`). Only buffer_subdata's first call is given
/// the bytes caller.c fills, so it is the call whose bytes change as it is served; the calls after it are given the
/// changed bytes.
fn scribble(recorded: usize) {
    SCRIBBLED_AT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).push(recorded);
    #[expect(unsafe_code, reason = "caller.c: wc_caller_scribble writes its own static bytes and reads nothing of ours")]
    // SAFETY: a plain call of our own C function, on this thread, while caller.c's subdata run is in its calls.
    unsafe { wc_caller_scribble() };
}

/// A view whose flag says its union is `tex2d_from_buf` while its target is a buffer carries `tex2d_from_buf`.
///
/// The flag decides, whatever the target (p_state.h:510); the implementation receives `view_filled(MIXED_VIEW)` and
/// Mesa's view holds the template whole; nothing is left. A process of its own.
#[test]
fn a_view_flagged_tex2d_from_buf_carries_it_whatever_its_target() {
    panicking_runs(&["mixed view".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Each list caller.c's `wc_caller_slots` gives: its number, Mesa's bound, and whether slots are unbound after it.
///
/// Bounds of p_state.h: PIPE_MAX_SAMPLERS 32 (:68; again given no list), PIPE_MAX_VIEWPORTS 16 for scissors and
/// viewports (:77), PIPE_MAX_SHADER_SAMPLER_VIEWS 128 (:71), PIPE_MAX_ATTRIBS 32 for vertex elements (:64).
const SLOT_CALLS: [(i32, u32, bool); 6] = [(0, 32, false), (1, 16, false), (2, 16, false), (3, SHADER_SAMPLER_VIEWS, true), (VERTEX_ELEMENTS, 32, false), (NO_SAMPLER_LIST, 32, false)];

/// `wc_caller_slots`'s number of samplers bound from no list (each slot none).
const NO_SAMPLER_LIST: i32 = 5;

/// `wc_caller_slots`'s number of vertex elements made (a count, no first slot) and given back.
const VERTEX_ELEMENTS: i32 = 4;

/// The (start, count, unbind) lists tried against a bound (no start where there are no `slots`), each once.
///
/// Each term in turn at 0, 1, 2 (a list of none, one and two entries), the bound, one past it, where a 32-bit sum wraps,
/// and u32::MAX; the others at every pattern
/// of 1 and 0, so a sum leaving out any one term accepts some list.
fn slot_cases(bound: u32, unbinds: bool, slots: bool) -> Vec<[u32; 3]> {
    let terms = if unbinds { 3 } else { 2 };
    let first = if slots { 0 } else { 1 };
    let mut cases = Vec::new();
    for moved in first..terms {
        let others: Vec<usize> = (first..terms).filter(|&at| at != moved).collect();
        for pattern in 0..1_u32 << others.len() {
            let mut case = [0_u32; 3];
            for (bit, &at) in others.iter().enumerate() {
                case[at] = pattern >> bit & 1;
            }
            let rest: u32 = case.iter().sum();
            for value in [0, 1, 2, bound - rest, bound - rest + 1, 0_u32.wrapping_sub(rest), u32::MAX] {
                let mut tried = case;
                tried[moved] = value;
                if !cases.contains(&tried) {
                    cases.push(tried);
                }
            }
        }
    }
    cases
}

/// Whether a list at slots is within its bound: start + count + unbind at most the bound, summed without wrapping.
///
/// p_context.h: the slots are start_slot to start_slot + count, the unbound ones after them.
fn kept_within(case: [u32; 3], bound: u32) -> bool {
    case.iter().map(|&term| u64::from(term)).sum::<u64>() <= u64::from(bound)
}

/// The calls a list of `wc_caller_slots` within its bound must reach the implementation as.
///
/// `count` entries from `start`, each none (each scissor and viewport zero; samplers given no list none too), at the
/// fragment stage where the call has one. Vertex elements: the elements made, each zero, then the recording's object `made` given back.
fn slots_given(call: i32, [start, count, unbind]: [u32; 3], made: usize) -> Vec<String> {
    use wcontainers_gallium::values::{MesaShaderStage, ViewportSwizzle};
    let fragment = MesaShaderStage::MESA_SHADER_FRAGMENT;
    let entries = usize::try_from(count).unwrap_or(usize::MAX);
    let none = vec![None::<()>; entries];
    let one = match call {
        VERTEX_ELEMENTS => {
            let zero = wcontainers_gallium::VertexElement { src_offset: 0, vertex_buffer_index: 0, dual_slot: false, src_format: 0, src_stride: 0, instance_divisor: 0 };
            return vec![format!("create_vertex_elements_state arg2 {:?}", vec![zero; entries]), format!("delete_vertex_elements_state arg1 {}", object("VertexElements", made))];
        }
        0 | NO_SAMPLER_LIST => format!("bind_sampler_states shader {fragment:?} start_slot {start} samplers {none:?}"),
        1 => format!("set_scissor_states start_slot {start} arg3 {:?}", vec![wcontainers_gallium::ScissorState { minx: 0, miny: 0, maxx: 0, maxy: 0 }; entries]),
        2 => {
            let zero = ViewportSwizzle(0);
            format!("set_viewport_states start_slot {start} arg3 {:?}", vec![wcontainers_gallium::ViewportState { scale: [0.0; 3], translate: [0.0; 3], swizzle_x: zero, swizzle_y: zero, swizzle_z: zero, swizzle_w: zero }; entries])
        }
        _ => format!("set_sampler_views shader {fragment:?} start_slot {start} num_views {count} unbind_num_trailing_slots {unbind} views Some({none:?})"),
    };
    vec![one]
}

/// Every list at slots past its bound is refused; every one within it reaches the implementation as given.
///
/// For each term of each bound's sum in turn, `slot_cases`'s lists on both sides of the bound and where a 32-bit sum
/// wraps; serve.c's guard is all that stands between them and the implementation. Nothing is left. A process of its own.
#[test]
fn lists_at_slots_refused_past_their_bound_by_every_term() {
    panicking_runs(&["slot bounds".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Runs the mixed view's or the slot bounds' run in the process `one_panicking_run` makes for it.
///
/// None for a run of another name.
fn slot_run(run: &str) -> Option<Result<(), String>> {
    let result = match run {
        "mixed view" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_mixed_view takes the address serve returned (serve.c's live struct pipe_screen), makes and lets go of a view of a resource and destroys the screen")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
            let status = unsafe { wc_caller_mixed_view(address) };
            same(status, 0, "C's status (wc_caller_mixed_view's numbers)")?;
            let expected = vec![PLAIN_CONTEXT.to_string(), RESOURCE_FILLED.to_string(), view_filled(MIXED_VIEW), "destroy".to_string(), "destroy".to_string()];
            same(log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec), Some(expected), "after the screen was made")?;
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "slot bounds" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context takes the address serve returned (serve.c's live struct pipe_screen) and makes a context of it")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed.
            let context = unsafe { wc_caller_context(address) };
            same(context != 0, true, "the context made")?;
            let mut wrong = Vec::new();
            let mut tried = 0_usize;
            let mut made = 0_usize;
            let mut calls = SLOT_CALLS.map(|(call, _, _)| call);
            calls.sort_unstable();
            same(calls, std::array::from_fn(|at| i32::try_from(at).unwrap_or(i32::MAX)), "every call of wc_caller_slots once")?;
            for (call, bound, unbinds) in SLOT_CALLS {
                for case in slot_cases(bound, unbinds, call != VERTEX_ELEMENTS) {
                    let before = log.calls().len();
                    let [start, count, unbind] = case;
                    #[expect(unsafe_code, reason = "caller.c: wc_caller_slots takes the context wc_caller_context made (serve.c's live struct pipe_context) and gives one list at slots through it")]
                    // SAFETY: the context is live until wc_caller_context_destroy below; the list is caller.c's own.
                    let status = unsafe { wc_caller_slots(context, call, start, count, unbind) };
                    let expected = if kept_within(case, bound) { slots_given(call, case, made) } else { Vec::new() };
                    if call == VERTEX_ELEMENTS && !expected.is_empty() {
                        made += 1;
                    }
                    let reached = log.calls().get(before..).map(<[String]>::to_vec).unwrap_or_default();
                    if status != 0 || reached != expected {
                        wrong.push(format!("call {call} (bound {bound}) start {start} count {count} unbind {unbind}: status {status}, reached {} calls, expected {} ({})", reached.len(), expected.len(), if expected.is_empty() { "refused" } else { "accepted" }));
                    }
                    tried += 1;
                }
            }
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context_destroy takes the context wc_caller_context made and destroys it")]
            // SAFETY: the context is live and destroyed once, here.
            unsafe { wc_caller_context_destroy(context) };
            #[expect(unsafe_code, reason = "caller.c: wc_caller_screen_destroy takes the address serve returned and destroys that screen")]
            // SAFETY: the screen is live and destroyed once, here.
            unsafe { wc_caller_screen_destroy(address) };
            same(tried, 145, "lists tried (20 each for samplers from a list and from none, scissors and viewports, 59 for sampler views, 6 for vertex elements; counted apart from slot_cases)")?;
            same(wrong, Vec::<String>::new(), "lists whose outcome is not the bound's")?;
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        _ => return None,
    };
    Some(result)
}

/// One of a draw's list as Mesa's `struct pipe_draw_start_count_bias` (p_state.h:833): start, count and index bias.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct CallerStartCountBias {
    start: u32,
    count: u32,
    index_bias: i32,
}

/// One draw as caller.c's `struct wc_caller_draw`, the same layout.
///
/// Each value of Mesa's draw structure, the index buffer's and the list's addresses, and the indirect draw's.
#[repr(C)]
#[derive(Clone, Copy, Debug)]
struct CallerDraw {
    info_given: u32,
    mode: u32,
    index_size: u32,
    primitive_restart: u32,
    has_user_indices: u32,
    index_bounds_valid: u32,
    increment_draw_id: u32,
    index_bias_varies: u32,
    was_line_loop: u32,
    pad: u32,
    start_instance: u32,
    instance_count: u32,
    restart_index: u32,
    min_index: u32,
    max_index: u32,
    drawid_offset: u32,
    num_draws: u32,
    indirect_given: u32,
    offset: u32,
    stride: u32,
    draw_count: u32,
    indirect_draw_count_offset: u32,
    index: usize,
    draws: usize,
    buffer: usize,
    indirect_draw_count: usize,
    count_from_stream_output: usize,
}

/// An address no object of the glue's has (caller.c's WC_NEVER_HANDED_OUT).
///
/// Given where the glue must read nothing (a draw not indexed).
const NEVER_AN_OBJECT: usize = 0x7f_00ff;

/// A draw not indexed, every value past every narrower type with bit 31 set, each flag at one value.
///
/// `draw_flipped` sets the others. No list of draws yet and no indirect draw.
fn draw_base() -> CallerDraw {
    CallerDraw {
        info_given: 1,
        mode: wcontainers_gallium::values::MesaPrim::MESA_PRIM_TRIANGLE_STRIP.0,
        index_size: 0,
        primitive_restart: 1,
        has_user_indices: 0,
        index_bounds_valid: 0,
        increment_draw_id: 1,
        index_bias_varies: 0,
        was_line_loop: 1,
        pad: 2,
        start_instance: 0x8001_1001,
        instance_count: 0x8001_1002,
        restart_index: 0xfffe_ffff,
        min_index: 0x8001_1003,
        max_index: 0x8001_0000,
        drawid_offset: 0x8001_0001,
        num_draws: 0,
        indirect_given: 0,
        offset: 0,
        stride: 0,
        draw_count: 0,
        indirect_draw_count_offset: 0,
        index: NEVER_AN_OBJECT,
        draws: 0,
        buffer: 0,
        indirect_draw_count: 0,
        count_from_stream_output: 0,
    }
}

/// `draw_base` with each flag at its other value.
fn draw_flipped() -> CallerDraw {
    CallerDraw { primitive_restart: 0, index_bounds_valid: 1, increment_draw_id: 0, index_bias_varies: 1, was_line_loop: 0, pad: 1, ..draw_base() }
}

/// The indirect draw's objects as `drawn` names them: its two buffers' numbers and its stream output target's.
type IndirectNamed = (Option<usize>, Option<usize>, Option<usize>);

/// What the implementation must receive of a draw given as `draw` with the list `draws`.
///
/// Every value as given, the index buffer as the resource numbered `resource` or the indices `user` (neither for a draw
/// not indexed), and the indirect draw as given, its buffers and its target the objects numbered as `indirect` says.
fn drawn(draw: &CallerDraw, resource: Option<usize>, user: Option<&[u8]>, indirect: Option<IndirectNamed>, draws: &[CallerStartCountBias]) -> String {
    let objects: Vec<Arc<wcontainers_gallium_recording::Object>> = (0..2).map(|number| Arc::new(wcontainers_gallium_recording::Object::new("Resource", number))).collect();
    let named = |number: Option<usize>| number.and_then(|number| objects.get(number));
    let target = indirect.and_then(|(_, _, target)| target).map(|number| Arc::new(wcontainers_gallium_recording::Object::new("StreamOutputTarget", number)));
    let info = wcontainers_gallium::DrawInfo {
        mode: wcontainers_gallium::values::MesaPrim(draw.mode),
        index_size: u16::try_from(draw.index_size).unwrap_or(u16::MAX),
        primitive_restart: draw.primitive_restart != 0,
        has_user_indices: draw.has_user_indices != 0,
        index_bounds_valid: draw.index_bounds_valid != 0,
        increment_draw_id: draw.increment_draw_id != 0,
        index_bias_varies: draw.index_bias_varies != 0,
        was_line_loop: draw.was_line_loop != 0,
        _pad: u8::try_from(draw.pad).unwrap_or(u8::MAX),
        start_instance: draw.start_instance,
        instance_count: draw.instance_count,
        restart_index: draw.restart_index,
        index: wcontainers_gallium::DrawInfoIndex { resource: named(resource), user },
        min_index: draw.min_index,
        max_index: draw.max_index,
    };
    let indirect = indirect.map(|(buffer, count, _)| wcontainers_gallium::DrawIndirectInfo::<'_, wcontainers_gallium_recording::Object, wcontainers_gallium_recording::Object> {
        offset: draw.offset,
        stride: draw.stride,
        draw_count: draw.draw_count,
        indirect_draw_count_offset: draw.indirect_draw_count_offset,
        buffer: named(buffer),
        indirect_draw_count: named(count),
        count_from_stream_output: target.as_ref(),
    });
    let draws: Vec<wcontainers_gallium::DrawStartCountBias> = draws.iter().map(|draw| wcontainers_gallium::DrawStartCountBias { start: draw.start, count: draw.count, index_bias: draw.index_bias }).collect();
    format!("draw_vbo info {info:?} drawid_offset {} indirect {:?} draws {draws:?}", draw.drawid_offset, indirect.as_ref())
}

/// One draw of `draw_cases`: its name, the draw, its list, and what the implementation must receive (none: refused).
type DrawCase = (&'static str, CallerDraw, Vec<CallerStartCountBias>, Option<String>);

/// The list of draws `(start, count, index bias)`.
fn draw_list(draws: &[(u32, u32, i32)]) -> Vec<CallerStartCountBias> {
    draws.iter().map(|&(start, count, index_bias)| CallerStartCountBias { start, count, index_bias }).collect()
}

/// The user indices the cases read: 80 bytes, each its own value.
fn user_indices() -> Vec<u8> {
    (0..80_u8).map(|at| at.wrapping_mul(3).wrapping_add(1)).collect()
}

/// Every draw the draws' run gives, naming the resources made at `resources`, one `elsewhere`, and `indices`.
///
/// The screen's resources are numbered 0 and 1; `elsewhere` is another screen's. `targets`: a stream output target of
/// this screen, numbered 2, and one of the other's.
///
/// Draws not indexed (whatever the index union holds), indexed by a resource, and by user indices of each size, whose
/// furthest draw's end (start + count, the first, a middle or the last draw's) times the index size is the length read,
/// no byte more; ends at 2^32 - 1 kept and those past it refused, in any draw of the list; and each refusal: no draw
/// structure, no list or an empty one, an index size Mesa does not have, user indices with no index size, no address
/// or none read, and a resource or stream output target not held, as the index buffer or in an indirect draw. A list of
/// 300 draws reaches the implementation whole.
fn draw_cases(resources: [usize; 2], elsewhere: usize, targets: [usize; 2], indices: &[u8]) -> Vec<DrawCase> {
    let address = indices.as_ptr().expose_provenance();
    let mixed = draw_list(&[(70_010, 70_011, -70_012), (0x8001_0002, 5, 70_013), (3, 0x8001_0004, i32::MIN)]);
    let mut cases: Vec<DrawCase> = Vec::new();
    let mut accepted = |name: &'static str, draw: CallerDraw, list: Vec<CallerStartCountBias>, resource: Option<usize>, user: Option<&[u8]>, indirect: Option<IndirectNamed>| {
        let expected = drawn(&draw, resource, user, indirect, &list);
        cases.push((name, draw, list, Some(expected)));
    };
    accepted("not indexed", draw_base(), mixed.clone(), None, None, None);
    accepted("not indexed, every flag flipped", draw_flipped(), mixed.clone(), None, None, None);
    accepted("indexed by a resource", CallerDraw { index_size: 2, index: resources[0], ..draw_base() }, mixed.clone(), Some(0), None, None);
    let user = CallerDraw { has_user_indices: 1, index: address, ..draw_base() };
    // (Ends 10 and 11: 11 indices of 4 bytes.)
    accepted("user indices of 4 bytes, the last draw furthest", CallerDraw { index_size: 4, ..user }, draw_list(&[(7, 3, 0), (2, 9, -1)]), None, indices.get(..44), None);
    accepted("user indices of 2 bytes, the last draw furthest", CallerDraw { index_size: 2, ..user }, draw_list(&[(7, 3, 0), (2, 9, -1)]), None, indices.get(..22), None);
    accepted("user indices of 1 byte, the first draw furthest", CallerDraw { index_size: 1, ..user }, draw_list(&[(2, 9, 0), (7, 3, 0)]), None, indices.get(..11), None);
    // (One index of 1 byte, then two: the shortest user indices, read whole.)
    accepted("one user index of 1 byte", CallerDraw { index_size: 1, ..user }, draw_list(&[(0, 1, 0)]), None, indices.get(..1), None);
    accepted("two user indices of 1 byte", CallerDraw { index_size: 1, ..user }, draw_list(&[(1, 1, 0)]), None, indices.get(..2), None);
    // (Ends 2, 32 and 7: 32 indices of 2 bytes.)
    accepted("user indices of 2 bytes, a middle draw furthest", CallerDraw { index_size: 2, has_user_indices: 1, index: address, ..draw_flipped() }, draw_list(&[(1, 1, 0), (30, 2, 0), (3, 4, 0)]), None, indices.get(..64), None);
    accepted("an end at 2^32 - 1", draw_base(), draw_list(&[(u32::MAX - 5, 5, 0)]), None, None, None);
    accepted("an end at 2^32 - 1 with no count", draw_base(), draw_list(&[(u32::MAX, 0, 0)]), None, None, None);
    let indirect = CallerDraw { indirect_given: 1, offset: 0x8001_1020, stride: 0x8001_1021, draw_count: 0x8001_0003, indirect_draw_count_offset: 0x8001_1022, ..draw_base() };
    accepted("an indirect draw", CallerDraw { buffer: resources[0], indirect_draw_count: resources[1], ..indirect }, draw_list(&[(0, 0, 0)]), None, None, Some((Some(0), Some(1), None)));
    accepted("an indirect draw naming no resource", indirect, draw_list(&[(0, 0, 0)]), None, None, Some((None, None, None)));
    accepted("an indirect draw counted by a stream output target", CallerDraw { count_from_stream_output: targets[0], ..indirect }, draw_list(&[(0, 0, 0)]), None, None, Some((None, None, Some(2))));
    let many: Vec<(u32, u32, i32)> = (0..300_u16).map(|at| (u32::from(at) * 70_000, 1, -i32::from(at))).collect();
    accepted("300 draws", draw_base(), draw_list(&many), None, None, None);
    let mut refused = |name: &'static str, draw: CallerDraw, list: Vec<CallerStartCountBias>| cases.push((name, draw, list, None));
    refused("an end past 2^32 - 1", draw_base(), draw_list(&[(u32::MAX - 5, 6, 0)]));
    refused("an end of exactly 2^32", draw_base(), draw_list(&[(0x8000_0000, 0x8000_0000, 0)]));
    refused("an end past 2^32 - 1 in the second draw", draw_base(), draw_list(&[(1, 1, 0), (u32::MAX, 1, 0), (2, 2, 0)]));
    refused("an end past 2^32 - 1 in the last draw", draw_base(), draw_list(&[(1, 1, 0), (u32::MAX, u32::MAX, 0)]));
    refused("no draw structure", CallerDraw { info_given: 0, ..draw_base() }, mixed.clone());
    refused("no list of draws", CallerDraw { num_draws: 1, ..draw_base() }, Vec::new());
    refused("an empty list of draws", CallerDraw { num_draws: 0, draws: address, ..draw_base() }, Vec::new());
    // (0x8002: an index size of 2 with its top bit, which a check wrong at the top bit would take.)
    for size in [3, 5, 8, 0x8002, 0xffff] {
        refused("an index size Mesa does not have", CallerDraw { index_size: size, index: resources[0], ..draw_base() }, mixed.clone());
    }
    refused("user indices of no index size", CallerDraw { index_size: 0, ..user }, draw_list(&[(2, 9, 0)]));
    refused("user indices at no address", CallerDraw { index_size: 4, index: 0, ..user }, draw_list(&[(2, 9, 0)]));
    refused("user indices of which none is read", CallerDraw { index_size: 4, ..user }, draw_list(&[(0, 0, 0), (0, 0, 7)]));
    refused("indexed by a resource of another screen", CallerDraw { index_size: 2, index: elsewhere, ..draw_base() }, mixed.clone());
    refused("an indirect draw of a buffer of another screen", CallerDraw { buffer: elsewhere, ..indirect }, draw_list(&[(0, 0, 0)]));
    refused("an indirect draw counted by a buffer of another screen", CallerDraw { buffer: resources[0], indirect_draw_count: elsewhere, ..indirect }, draw_list(&[(0, 0, 0)]));
    refused("an indirect draw counted by a stream output target of another screen", CallerDraw { count_from_stream_output: targets[1], ..indirect }, draw_list(&[(0, 0, 0)]));
    cases
}

/// Gives one draw through the context: the list's address and count set in it (an empty list keeps the count given).
fn give_draw(context: usize, draw: CallerDraw, list: &[CallerStartCountBias]) {
    let given = if list.is_empty() { draw } else { CallerDraw { draws: list.as_ptr().expose_provenance(), num_draws: u32::try_from(list.len()).unwrap_or(u32::MAX), ..draw } };
    #[expect(unsafe_code, reason = "caller.c: wc_caller_draw takes a live context of wc_caller_context's and a draw whose addresses are caller.c's or this test's own, live for the call")]
    // SAFETY: the context is live; the list and the indices outlive the call; every resource named is live.
    unsafe { wc_caller_draw(context, &raw const given) };
}

/// Every draw of `draw_cases` reaches the implementation exactly as given, or is refused, as the case says.
///
/// Also a draw whose list (the first allocation of serve.c's draw) or whose indices (the second) cannot be allocated is
/// refused and leaves nothing, while a draw with no user indices, which allocates its list alone, is not refused by the
/// second allocation's refusal. Nothing is left. A process of its own.
#[test]
fn draws_reach_the_implementation_as_given_or_are_refused() {
    panicking_runs(&["draws".to_string(), "scribbled draws".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A draw whose call panics stays in Rust: C frees its copies, the process lives and nothing is left (a process of its own).
#[test]
fn a_panicking_draw_stays_in_rust() {
    panicking_runs(&["panicking draw".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Stream output targets made of a resource, bound, refused and let go of.
///
/// Mesa's target is as a driver makes it; one of no resource or another screen's is none. Lists within the bound
/// reach the implementation as given; `target_lists` says which are refused. A process of its own.
#[test]
fn targets_made_bound_and_let_go() {
    panicking_runs(&["targets".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// A target the implementation refuses, whose call panics, or whose allocation is refused is none.
///
/// The resource's count is unchanged and serve.c holds nothing of it; the allocation refused asks no implementation.
/// Nothing is left (each run a process of its own).
#[test]
fn targets_refused_are_none() {
    panicking_runs(&["refused target".to_string(), "panicking target".to_string(), "refused target allocation".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Mesa's bound of the stream output targets bound, PIPE_MAX_SO_BUFFERS (p_state.h:75).
///
/// https://gitlab.freedesktop.org/mesa/mesa/-/blob/mesa-26.3.1/src/gallium/include/pipe/p_state.h#L75
const SO_BUFFERS: usize = 4;

/// The room of caller.c's lists of targets (WC_TARGETS_ROOM): one past the bound.
const TARGETS_ROOM: usize = SO_BUFFERS + 1;

/// A target's range made by the targets' run: an offset and a size, each with its top bit and past 16 bits.
const TARGET_RANGE: (u32, u32) = (TOP_BIT_32 + PAST_16_BITS + 2001, TOP_BIT_32 + PAST_16_BITS + 2002);

/// The offsets each list of the targets' run gives, each its own value with its top bit and past 16 bits.
const TARGET_OFFSETS: [u32; TARGETS_ROOM] = [TOP_BIT_32 + PAST_16_BITS + 2011, TOP_BIT_32 + PAST_16_BITS + 2012, TOP_BIT_32 + PAST_16_BITS + 2013, TOP_BIT_32 + PAST_16_BITS + 2014, TOP_BIT_32 + PAST_16_BITS + 2015];

/// A primitive Mesa may pass with its byte's top bit (`enum mesa_prim` is one byte in Mesa): triangles with that bit.
const PRIMITIVE_TOP_BIT: u32 = (1 << (u8::BITS - 1)) | wcontainers_gallium::values::MesaPrim::MESA_PRIM_TRIANGLES.0;

/// A stream output target of `resource` and the range given, made through `context` by caller.c; 0 for none.
fn target_made(context: usize, resource: usize, (offset, size): (u32, u32)) -> usize {
    #[expect(unsafe_code, reason = "caller.c: wc_caller_target takes a live context of wc_caller_context's and a resource's address, or 0")]
    // SAFETY: the context is live; the resource is live or none.
    unsafe { wc_caller_target(context, resource, offset, size) }
}

/// One list of `target_lists`.
///
/// Its name, the count, the targets, whether the list and the offsets are given, the primitive, and the targets the
/// implementation must receive (each this screen's number, or none); None: refused.
type TargetList = (&'static str, u32, [usize; TARGETS_ROOM], bool, bool, u32, Option<Vec<Option<usize>>>);

/// Every list the targets' run binds: `first` and `second` this screen's (numbered 1 and 2), `elsewhere` another's.
///
/// Within the bound (none in a slot, no list for no count, the bound itself) and refused (past it, u32::MAX, no list
/// or no offsets with a count, another screen's target in any slot).
fn target_lists(first: usize, second: usize, elsewhere: usize) -> Vec<TargetList> {
    let triangles = wcontainers_gallium::values::MesaPrim::MESA_PRIM_TRIANGLES.0;
    let (bound, past) = (u32::try_from(SO_BUFFERS).unwrap_or(u32::MAX), u32::try_from(TARGETS_ROOM).unwrap_or(u32::MAX));
    vec![
        ("the bound, the second and the last none", bound, [first, 0, second, 0, first], true, true, triangles, Some(vec![Some(1), None, Some(2), None])),
        ("one, a primitive with its byte's top bit", 1, [second, first, 0, 0, 0], true, true, PRIMITIVE_TOP_BIT, Some(vec![Some(2)])),
        ("none, no list and no offsets", 0, [0; TARGETS_ROOM], false, false, triangles, Some(Vec::new())),
        ("none, with a list", 0, [first; TARGETS_ROOM], true, true, triangles, Some(Vec::new())),
        ("one past the bound", past, [first; TARGETS_ROOM], true, true, triangles, None),
        ("u32::MAX", u32::MAX, [first; TARGETS_ROOM], true, true, triangles, None),
        ("no list", 1, [first; TARGETS_ROOM], false, true, triangles, None),
        ("no offsets", 1, [first; TARGETS_ROOM], true, false, triangles, None),
        ("another screen's target first", 2, [elsewhere, first, 0, 0, 0], true, true, triangles, None),
        ("another screen's target last", bound, [first, 0, second, elsewhere, 0], true, true, triangles, None),
    ]
}

/// Binds one list through `context` as caller.c's `wc_caller_targets` gives it, with `TARGET_OFFSETS`.
fn targets_bound(context: usize, count: u32, targets: &[usize; TARGETS_ROOM], targets_given: bool, offsets_given: bool, output_prim: u32) {
    #[expect(unsafe_code, reason = "caller.c: wc_caller_targets takes a live context of wc_caller_context's and reads TARGETS_ROOM addresses and offsets from the two arrays given")]
    // SAFETY: the context is live; both arrays hold TARGETS_ROOM entries and outlive the call; each target named is live.
    unsafe { wc_caller_targets(context, count, targets.as_ptr(), i32::from(targets_given), TARGET_OFFSETS.as_ptr(), i32::from(offsets_given), output_prim) };
}

/// What the implementation must receive of a list bound.
///
/// The targets numbered (none for none), as many of `TARGET_OFFSETS` as there are targets, and the primitive.
fn targets_received(numbers: &[Option<usize>], output_prim: u32) -> String {
    let objects: Vec<Option<Arc<wcontainers_gallium_recording::Object>>> = numbers.iter().map(|number| number.map(|number| Arc::new(wcontainers_gallium_recording::Object::new("StreamOutputTarget", number)))).collect();
    let lent: Vec<Option<&Arc<wcontainers_gallium_recording::Object>>> = objects.iter().map(Option::as_ref).collect();
    let offsets = TARGET_OFFSETS.get(..numbers.len()).unwrap_or_default();
    format!("set_stream_output_targets targets {lent:?} offsets {offsets:?} output_prim {:?}", wcontainers_gallium::values::MesaPrim(output_prim))
}

/// Runs the targets' runs in the process `one_panicking_run` makes for each.
///
/// None for a run of another name.
fn target_run(run: &str) -> Option<Result<(), String>> {
    let made = |log: &wcontainers_gallium_recording::Log| log.calls().iter().filter(|call| call.starts_with("create_stream_output_target")).cloned().collect::<Vec<String>>();
    let result = match run {
        "targets" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            let other = wcontainers_gallium_direct::serve::serve(Recording::new()).ok_or("the other screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context and wc_caller_resource take an address serve returned (serve.c's live struct pipe_screen) and make a context or a resource of it")]
            // SAFETY: both screens were made just now, not yet destroyed.
            let (context, resource, other_context, elsewhere) = unsafe { (wc_caller_context(address), wc_caller_resource(address), wc_caller_context(other), wc_caller_resource(other)) };
            same([context, resource, other_context, elsewhere].iter().all(|made| *made != 0), true, "two contexts and two resources made")?;
            let (first, second, other_target) = (target_made(context, resource, TARGET_RANGE), target_made(context, resource, (0, 0)), target_made(other_context, elsewhere, TARGET_RANGE));
            same([first, second, other_target].iter().all(|made| *made != 0), true, "three targets made")?;
            same((target_made(context, 0, TARGET_RANGE), target_made(context, elsewhere, TARGET_RANGE)), (0, 0), "a target of no resource, and of another screen's resource")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_target_as_made, wc_caller_resource_count and wc_gallium_held read live objects made above")]
            // SAFETY: the target, the resources and the screen are live.
            let (as_made, count, other_count, held) = unsafe { (wc_caller_target_as_made(first, resource, context, TARGET_RANGE.0, TARGET_RANGE.1), wc_caller_resource_count(resource), wc_caller_resource_count(elsewhere), wc_gallium_held(address)) };
            same((as_made, count, other_count, held), (0, 3, 2, 4), "Mesa's target as made; the resources' counts (Mesa's and one per target made); serve.c holding the context, the resource and two targets")?;
            let range = |(offset, size): (u32, u32)| format!("create_stream_output_target arg1 {} buffer_offset {offset} buffer_size {size}", object("Resource", 0));
            same(made(&log), vec![range(TARGET_RANGE), range((0, 0))], "the targets reaching the implementation")?;
            let mut wrong = Vec::new();
            let lists = target_lists(first, second, other_target);
            for (name, count, targets, targets_given, offsets_given, output_prim, expected) in &lists {
                let before = log.calls().len();
                targets_bound(context, *count, targets, *targets_given, *offsets_given, *output_prim);
                let reached = log.calls().get(before..).map(<[String]>::to_vec).unwrap_or_default();
                let expected: Vec<String> = expected.iter().map(|numbers| targets_received(numbers, *output_prim)).collect();
                if reached != expected {
                    wrong.push(format!("{name}: reached {reached:?}, expected {expected:?}"));
                }
            }
            same(lists.len(), 10, "lists tried (4 within the bound, 6 refused; counted apart from target_lists)")?;
            same(wrong, Vec::<String>::new(), "lists whose outcome is not the case's")?;
            let alive = log.alive();
            #[expect(unsafe_code, reason = "caller.c: each call takes live objects made above; a target let go of through another screen's context lives on")]
            // SAFETY: both contexts and the target are live; the target is let go of by its own context afterwards.
            let (count, held) = unsafe {
                wc_caller_target_destroy(other_context, first);
                wc_caller_target_destroy(context, 0);
                (wc_caller_resource_count(resource), wc_gallium_held(address))
            };
            same((count, held, log.alive()), (3, 4, alive), "a target let go of through another screen's context, and none let go of: the resource's count, what serve.c holds, the objects alive")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_target_let_go lets go of Mesa's one reference of a live target through its own context")]
            // SAFETY: the target is live, its count one, let go of once here.
            let (count, held) = unsafe {
                wc_caller_target_let_go(context, second);
                (wc_caller_resource_count(resource), wc_gallium_held(address))
            };
            same((count, held, log.alive()), (2, 3, alive - 1), "the second target let go of: the resource's count, what serve.c holds, the objects alive")?;
            #[expect(unsafe_code, reason = "caller.c: each call takes a live object made above and lets go of it or destroys it once")]
            // SAFETY: the targets, the resources, the contexts and both screens are live and each let go of or destroyed once, here.
            unsafe {
                wc_caller_target_let_go(context, first);
                wc_caller_target_let_go(other_context, other_target);
                wc_caller_resource_let_go(address, resource);
                wc_caller_resource_let_go(other, elsewhere);
                wc_caller_context_destroy(context);
                wc_caller_context_destroy(other_context);
                wc_caller_screen_destroy(address);
                wc_caller_screen_destroy(other);
            }
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "refused target" | "panicking target" | "refused target allocation" => (|| -> Result<(), String> {
            // (The target is the third call after the screen is made: context_create, resource_create, then it.)
            let recording = match run {
                "refused target" => Recording::answering(Answers { refused: vec!["StreamOutputTarget"], ..Answers::default() }),
                "panicking target" => Recording::panicking(SCREEN_MADE.len() + 2, SCREEN_MADE.len() + 3, Drops::Quiet),
                _ => Recording::new(),
            };
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context and wc_caller_resource take an address serve returned (serve.c's live struct pipe_screen) and make a context or a resource of it")]
            // SAFETY: the screen was made just now, not yet destroyed.
            let (context, resource) = unsafe { (wc_caller_context(address), wc_caller_resource(address)) };
            same(context != 0 && resource != 0, true, "a context and a resource made")?;
            let allocation = run == "refused target allocation";
            if allocation {
                #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
                // SAFETY: a plain call of our own C function.
                unsafe { wc_gallium_refuse_allocation(0) };
            }
            let target = target_made(context, resource, TARGET_RANGE);
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours; caller.c: the counts read live objects made above")]
            // SAFETY: a plain call of our own C function; the resource and the screen are live.
            let (count, held) = unsafe {
                wc_gallium_refuse_allocation(-1);
                (wc_caller_resource_count(resource), wc_gallium_held(address))
            };
            same((target, count, held), (0, 1, 2), "the target, the resource's count, what serve.c holds")?;
            let asked = if allocation { Vec::new() } else { vec![format!("create_stream_output_target arg1 {} buffer_offset {} buffer_size {}", object("Resource", 0), TARGET_RANGE.0, TARGET_RANGE.1)] };
            same(made(&log), asked, "the targets reaching the implementation")?;
            same(log.panicked_calls(), usize::from(run == "panicking target"), "the calls that panicked")?;
            #[expect(unsafe_code, reason = "caller.c: each call takes a live object made above and lets go of it or destroys it once")]
            // SAFETY: the resource, the context and the screen are live and each let go of or destroyed once, here.
            unsafe {
                wc_caller_resource_let_go(address, resource);
                wc_caller_context_destroy(context);
                wc_caller_screen_destroy(address);
            }
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        _ => return None,
    };
    Some(result)
}

/// Each length serve.c asks for a draw is asked in full where a product of 32 bits would wrap.
///
/// Each case's allocation is refused (it names gigabytes), so nothing reaches the implementation; the refused
/// allocation asked for the case's bytes. A draw making no refused allocation asks none. A process of its own.
#[test]
fn draw_lengths_asked_in_full_where_32_bits_would_wrap() {
    panicking_runs(&["draw lengths".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Bytes of one of Mesa's `struct pipe_draw_start_count_bias`, as `CallerStartCountBias` lays it out (p_state.h:833).
fn draw_bytes() -> u128 {
    u128::try_from(size_of::<CallerStartCountBias>()).unwrap_or(u128::MAX)
}

/// The bytes the allocation serve.c refused since the last ask asked for: its count times its size, in full.
///
/// serve.c's wc_gallium_refused_count and wc_gallium_refused_size; 0 where none was refused.
fn refused_bytes() -> u128 {
    #[expect(unsafe_code, reason = "serve.c: wc_gallium_refused_count reads a number of this thread and nothing of ours")]
    // SAFETY: a plain call of our own C function.
    let count = unsafe { wc_gallium_refused_count() };
    #[expect(unsafe_code, reason = "serve.c: wc_gallium_refused_size reads a number of this thread and nothing of ours")]
    // SAFETY: a plain call of our own C function.
    let size = unsafe { wc_gallium_refused_size() };
    u128::try_from(count).unwrap_or(u128::MAX).saturating_mul(u128::try_from(size).unwrap_or(u128::MAX))
}

/// One case of `draw_length_cases`.
///
/// Its name, serve.c's allocation refused (0 the list's, 1 the indices'), the draw, its list (empty: the draw's own
/// count and address), and the bytes that allocation must ask for.
type DrawLengthCase = (String, i64, CallerDraw, Vec<CallerStartCountBias>, u128);

/// The cases of `draw_lengths_asked_in_full_where_32_bits_would_wrap`: the list at `list`, the indices at `indices`.
///
/// Neither is read: each allocation is refused first. The list is its count times a draw's bytes, the indices the
/// furthest end times the index size.
fn draw_length_cases(list: usize, indices: usize) -> Vec<DrawLengthCase> {
    // (A product in a size_t, 64 bits, cannot wrap: each term is of 32 bits, and the largest of each, u32::MAX, is given.)
    let mut cases: Vec<DrawLengthCase> = Vec::new();
    let wrapping = 1_u128 << u32::BITS;
    // (The last count whose list fits 32 bits, the first past them, rounding up, and u32::MAX.)
    let first_past = u32::try_from(wrapping.div_ceil(draw_bytes())).unwrap_or(u32::MAX);
    for num_draws in [first_past - 1, first_past, u32::MAX] {
        let draw = CallerDraw { num_draws, draws: list, ..draw_base() };
        cases.push((format!("a list of {num_draws} draws"), 0, draw, Vec::new(), u128::from(num_draws) * draw_bytes()));
    }
    // (For 4 and 2 bytes, ends one below, at and one past where the length reaches 2^32; u32::MAX for 4, 2 and 1;
    // each end a sum of a start and a count.)
    let user = CallerDraw { has_user_indices: 1, index: indices, ..draw_base() };
    for size in [4_u32, 2, 1] {
        // (The end at which the length reaches 2^32: none below u32::MAX for 1 byte.)
        let reaching = u32::try_from(wrapping / u128::from(size)).ok();
        let ends: Vec<u32> = reaching.map_or_else(Vec::new, |end| vec![end - 1, end, end + 1]).into_iter().chain([u32::MAX]).collect();
        for end in ends {
            let start = end / 2;
            let draw = CallerDraw { index_size: size, ..user };
            cases.push((format!("user indices of {size} bytes to the end {end}"), 1, draw, draw_list(&[(start, end - start, 0)]), u128::from(end) * u128::from(size)));
        }
    }
    cases
}

/// Runs the draws' runs in the process `one_panicking_run` makes for each.
///
/// None for a run of another name.
fn draw_run(run: &str) -> Option<Result<(), String>> {
    let result = match run {
        "draws" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            let other = wcontainers_gallium_direct::serve::serve(Recording::new()).ok_or("the other screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context and wc_caller_resource take an address serve returned (serve.c's live struct pipe_screen) and make a context or a resource of it")]
            // SAFETY: both screens were made just now, not yet destroyed.
            let (context, resources, elsewhere) = unsafe { (wc_caller_context(address), [wc_caller_resource(address), wc_caller_resource(address)], wc_caller_resource(other)) };
            same(context != 0 && resources.iter().all(|resource| *resource != 0) && elsewhere != 0, true, "a context and three resources made")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context makes a context of a live screen; wc_caller_target makes a target of a live context and a live resource of the same screen")]
            // SAFETY: the screens, the context and both resources were made just now, not yet destroyed.
            let (other_context, targets) = unsafe {
                let other_context = wc_caller_context(other);
                (other_context, [wc_caller_target(context, resources[0], 0, 0), wc_caller_target(other_context, elsewhere, 0, 0)])
            };
            same(other_context != 0 && targets.iter().all(|target| *target != 0), true, "the other's context and two targets made")?;
            let indices = user_indices();
            let mut wrong = Vec::new();
            let cases = draw_cases(resources, elsewhere, targets, &indices);
            for (name, draw, list, expected) in &cases {
                let before = log.calls().len();
                give_draw(context, *draw, list);
                let reached = log.calls().get(before..).map(<[String]>::to_vec).unwrap_or_default();
                let expected: Vec<String> = expected.iter().cloned().collect();
                if reached != expected {
                    wrong.push(format!("{name}: reached {reached:?}, expected {expected:?}"));
                }
            }
            // (The list's allocation refused, then the indices'.)
            let user = CallerDraw { has_user_indices: 1, index_size: 4, index: indices.as_ptr().expose_provenance(), ..draw_base() };
            for refused in [0, 1] {
                let before = log.calls().len();
                #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
                // SAFETY: a plain call of our own C function.
                unsafe { wc_gallium_refuse_allocation(refused) };
                give_draw(context, user, &draw_list(&[(2, 9, 0)]));
                #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
                // SAFETY: a plain call of our own C function.
                unsafe { wc_gallium_refuse_allocation(-1) };
                if log.calls().len() != before {
                    wrong.push(format!("allocation {refused} refused: reached {:?}", log.calls().get(before..)));
                }
            }
            // (A draw with no user indices makes one allocation, its list's: the second refused is not its. The next draw's
            // list is that second allocation, refused: it reaches nothing.)
            let before = log.calls().len();
            let list = draw_list(&[(2, 9, 0)]);
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
            // SAFETY: a plain call of our own C function.
            unsafe { wc_gallium_refuse_allocation(1) };
            give_draw(context, draw_base(), &list);
            give_draw(context, draw_base(), &list);
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
            // SAFETY: a plain call of our own C function.
            unsafe { wc_gallium_refuse_allocation(-1) };
            same(log.calls().get(before..).map(<[String]>::to_vec), Some(vec![drawn(&draw_base(), None, None, None, &list)]), "a draw with no user indices, the second allocation refused")?;
            #[expect(unsafe_code, reason = "caller.c: each call takes a live object made above and lets go of it or destroys it once")]
            // SAFETY: the targets, the resources, the contexts and both screens are live and each let go of or destroyed once, here.
            unsafe {
                wc_caller_target_let_go(context, targets[0]);
                wc_caller_target_let_go(other_context, targets[1]);
                wc_caller_resource_let_go(address, resources[0]);
                wc_caller_resource_let_go(address, resources[1]);
                wc_caller_resource_let_go(other, elsewhere);
                wc_caller_context_destroy(context);
                wc_caller_context_destroy(other_context);
                wc_caller_screen_destroy(address);
                wc_caller_screen_destroy(other);
            }
            same(cases.len(), 34, "draws tried (15 accepted, 19 refused; counted apart from draw_cases)")?;
            same(wrong, Vec::<String>::new(), "draws whose outcome is not the case's")?;
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        // (The client's list changes as the draw is served: the implementation is given C's copy, made before.)
        "scribbled draws" => (|| -> Result<(), String> {
            let recording = Recording::answering(Answers { during: Some(scribble), ..Answers::default() });
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context takes the address serve returned (serve.c's live struct pipe_screen) and makes a context of it")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed.
            let context = unsafe { wc_caller_context(address) };
            same(context != 0, true, "the context made")?;
            let list = draw_list(&[(2, 9, 0), (0x8001_0001, 0x0001_0002, -0x7001_0003)]);
            let draw = CallerDraw { draws: list.as_ptr().expose_provenance(), num_draws: u32::try_from(list.len()).unwrap_or(u32::MAX), ..draw_base() };
            let before = log.calls().len();
            #[expect(unsafe_code, reason = "caller.c: wc_caller_draw_listed takes a live context of wc_caller_context's and a draw whose list is this test's own, live for the call, which it copies into its own list first")]
            // SAFETY: the context is live; the list outlives the call and names no object.
            let status = unsafe { wc_caller_draw_listed(context, &raw const draw) };
            same(status, 0, "C's status")?;
            same(log.calls().get(before..).map(<[String]>::to_vec), Some(vec![drawn(&draw, None, None, None, &list)]), "the draw that reached the implementation")?;
            same(scribbled_at(), vec![before], "the calls the hook ran at, by the calls recorded before each")?;
            #[expect(unsafe_code, reason = "caller.c: each call takes a live object made above and destroys it once")]
            // SAFETY: the context and the screen are live and each destroyed once, here.
            unsafe {
                wc_caller_context_destroy(context);
                wc_caller_screen_destroy(address);
            }
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "draw lengths" => (|| -> Result<(), String> {
            let recording = Recording::new();
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context takes the address serve returned (serve.c's live struct pipe_screen) and makes a context of it")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed.
            let context = unsafe { wc_caller_context(address) };
            same(context != 0, true, "the context made")?;
            let list = draw_list(&[(2, 9, 0)]);
            let indices = user_indices();
            let cases = draw_length_cases(list.as_ptr().expose_provenance(), indices.as_ptr().expose_provenance());
            let mut wrong = Vec::new();
            let mut tried = |name: &str, refused: i64, draw: CallerDraw, list: &[CallerStartCountBias], bytes: u128| {
                let before = log.calls().len();
                #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
                // SAFETY: a plain call of our own C function.
                unsafe { wc_gallium_refuse_allocation(refused) };
                give_draw(context, draw, list);
                let asked = refused_bytes();
                #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
                // SAFETY: a plain call of our own C function.
                unsafe { wc_gallium_refuse_allocation(-1) };
                let reached = log.calls().get(before..).map(<[String]>::to_vec).unwrap_or_default();
                if asked != bytes || !reached.is_empty() {
                    wrong.push(format!("{name}: asked {asked} bytes and reached {reached:?}, expected {bytes} bytes and nothing reached"));
                }
            };
            for (name, refused, draw, list, bytes) in &cases {
                tried(name, *refused, *draw, list, *bytes);
            }
            // (After a case that asked: a draw not indexed makes one allocation, so its second refused is none asked. The
            // next draw's list is that second allocation, refused: it reaches nothing.)
            let before = log.calls().len();
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
            // SAFETY: a plain call of our own C function.
            unsafe { wc_gallium_refuse_allocation(1) };
            give_draw(context, draw_base(), &list);
            let asked = refused_bytes();
            give_draw(context, draw_base(), &list);
            #[expect(unsafe_code, reason = "serve.c: wc_gallium_refuse_allocation sets a count on this thread and reads nothing of ours")]
            // SAFETY: a plain call of our own C function.
            unsafe { wc_gallium_refuse_allocation(-1) };
            same((asked, log.calls().get(before..).map(<[String]>::to_vec)), (0, Some(vec![drawn(&draw_base(), None, None, None, &list)])), "a draw making no refused allocation: bytes asked, and the calls")?;
            #[expect(unsafe_code, reason = "caller.c: each call takes a live object made above and destroys it once")]
            // SAFETY: the context and the screen are live and each destroyed once, here.
            unsafe {
                wc_caller_context_destroy(context);
                wc_caller_screen_destroy(address);
            }
            same(cases.len(), 3 + 4 + 4 + 1, "lengths tried (3 lists; 4, 4 and 1 ends of 4, 2 and 1 bytes; counted apart from draw_length_cases)")?;
            same(wrong, Vec::<String>::new(), "lengths not asked in full, or draws not refused")?;
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        "panicking draw" => (|| -> Result<(), String> {
            let recording = Recording::panicking(SCREEN_MADE.len() + 1, SCREEN_MADE.len() + 2, Drops::Quiet);
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
            #[expect(unsafe_code, reason = "caller.c: wc_caller_context takes the address serve returned (serve.c's live struct pipe_screen) and makes a context of it")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed.
            let context = unsafe { wc_caller_context(address) };
            same(context != 0, true, "the context made")?;
            let indices = user_indices();
            let list = draw_list(&[(2, 9, 0)]);
            give_draw(context, CallerDraw { has_user_indices: 1, index_size: 4, index: indices.as_ptr().expose_provenance(), ..draw_base() }, &list);
            #[expect(unsafe_code, reason = "caller.c: each call takes a live object made above and destroys it once")]
            // SAFETY: the context and the screen are live and each destroyed once, here.
            unsafe {
                wc_caller_context_destroy(context);
                wc_caller_screen_destroy(address);
            }
            let names: Vec<String> = log.calls().iter().skip(SCREEN_MADE.len()).map(|call| call.split(' ').next().unwrap_or_default().to_string()).collect();
            same(names, ["context_create", "draw_vbo", "destroy", "destroy"].map(str::to_string).to_vec(), "the calls after the screen was made (the draw's panicking)")?;
            same(log.panicked_calls(), 1, "the calls that panicked (the draw)")?;
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        _ => return None,
    };
    Some(result)
}

/// The `pipe_shader_state` caller.c's `filled_shader_state` fills, as the implementation must receive it.
const SHADER_FILLED: &str = "ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [40026, 40027, 40028, 40029], output: [StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7266, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7272, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7278, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7284, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7290, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7296, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7302, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7308, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7314, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7320, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7326, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7332, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7338, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7344, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7350, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7356, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7362, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7368, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7374, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7380, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7386, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7392, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7398, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7404, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7410, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7416, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7422, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7428, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7434, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7440, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7446, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7452, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7458, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7464, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7470, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7476, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7482, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7488, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7494, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7500, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7506, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7512, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7518, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7524, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7530, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7536, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7542, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7548, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7554, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7560, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7566, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7572, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7578, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7584, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7590, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7596, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7602, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7608, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7614, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7620, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7626, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7632, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7638, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7644, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7650, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7656, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7662, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7668, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7674, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7680, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7686, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7692, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7698, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7704, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7710, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7716, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7722, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7728, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7734, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7740, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7746, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7752, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7758, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7764, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7770, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7776, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7782, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7788, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7794, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7800, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7806, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7812, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7818, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7824, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7830, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7836, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7842, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7848, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7854, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7860, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7866, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7872, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7878, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7884, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7890, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7896, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7902, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7908, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7914, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7920, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7926, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7932, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7938, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7944, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7950, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7956, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7962, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7968, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7974, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7980, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7986, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7992, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7998, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 8004, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 8010, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 8016, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 8022, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 8028, stream: 1 }] }, report_compile_error: true }";

/// The `pipe_compute_state` caller.c's `filled_compute_state` fills, as the implementation must receive it.
const COMPUTE_FILLED: &str = "ComputeState { static_shared_mem: 2147556959 }";

/// Each program's maker in caller.c's order (`which`).
///
/// Its Mesa stage, the pointers' middle name and the stage's type name in the Mesa compiler bridge.
const PROGRAM_CALLS: [(i32, &str, &str, &str); 6] = [
    (wcontainers_gallium::values::MesaShaderStage::MESA_SHADER_VERTEX.0, "VertexShader", "vs", "Vertex"),
    (wcontainers_gallium::values::MesaShaderStage::MESA_SHADER_FRAGMENT.0, "FragmentShader", "fs", "Fragment"),
    (wcontainers_gallium::values::MesaShaderStage::MESA_SHADER_GEOMETRY.0, "GeometryShader", "gs", "Geometry"),
    (wcontainers_gallium::values::MesaShaderStage::MESA_SHADER_TESS_CTRL.0, "TessControlShader", "tcs", "TessControl"),
    (wcontainers_gallium::values::MesaShaderStage::MESA_SHADER_TESS_EVAL.0, "TessEvaluationShader", "tes", "TessEvaluation"),
    (wcontainers_gallium::values::MesaShaderStage::MESA_SHADER_COMPUTE.0, "ComputeShader", "compute", "Compute"),
];

/// The number caller.c gives the maker of a compute program, whose plain data carries no streamed outputs.
const COMPUTE: i32 = 5;

/// The forms of a program (p_defines.h:802, enum pipe_shader_ir): TGSI, NIR, and one past them that Mesa declares not.
const TGSI: u32 = 0;
const NIR: u32 = 1;
const NO_FORM: u32 = 2;

/// The most streamed outputs a program's plain data counts (p_state.h:76, PIPE_MAX_SO_OUTPUTS).
const STREAMED_OUTPUTS: u32 = 128;

/// The program at `address` as the implementation receives it.
///
/// The Mesa compiler bridge's received program of `stage`, holding that very shader (as Rust's derived Debug shows it).
fn received(address: usize, stage: &str) -> String {
    format!("Received {{ nir: {address:#x}, _stage: PhantomData<fn() -> wcontainers_mesa_compiler_direct::stage::{stage}>, _thread: PhantomData<*const ()> }}")
}

/// A program of `stage` made by caller.c, as an address.
fn program_of(stage: i32) -> usize {
    #[expect(unsafe_code, reason = "caller.c: wc_caller_program makes a nir_shader of the stage given and returns its address")]
    // SAFETY: a plain call of our own C function.
    unsafe { wc_caller_program(stage) }
}

/// The plain data of a program wc_caller_program_create gives.
#[derive(Clone, Copy)]
enum Filled {
    /// All zero but the count of streamed outputs.
    Zero,
    /// What caller.c fills (`filled_shader_state`, `filled_compute_state`).
    Own,
    /// Zero, with streamed outputs counted and each output numbered by its place.
    Numbered,
}

/// Makes a program through the context's maker `which` (wc_caller_program_create's arguments); the state made or 0.
fn program_made(context: usize, which: i32, given: bool, form: u32, program: usize, filled: Filled, num_outputs: u32) -> usize {
    let filled = match filled {
        Filled::Zero => 0,
        Filled::Own => 1,
        Filled::Numbered => 2,
    };
    #[expect(unsafe_code, reason = "caller.c: wc_caller_program_create takes a live context of wc_caller_context's, and a program it owns or none, which it gives to the maker")]
    // SAFETY: the context is live; the program is caller.c's own, given up by this call when the form is NIR.
    unsafe { wc_caller_program_create(context, which, i32::from(given), form, program, filled, num_outputs) }
}

/// Every program of each stage made from Mesa's shader, bound, unbound and given back.
///
/// The implementation receives the very shader Mesa gave, of its stage, with caller.c's plain data. A program given
/// back reaches nothing again. Nothing is left. A process of its own.
#[test]
fn programs_made_bound_and_given_back() {
    panicking_runs(&["programs".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Every program a driver must refuse is refused, and given back where the driver owns it.
///
/// No structure, another form (its maker keeps the program), no program, another stage, more than 128 outputs (129,
/// 65,664, which a copy through 8 or 16 bits would read as 128, 128 with the top bit, which a check wrong at the top bit
/// would read as 128, and u32::MAX): none reaches the implementation. All 128, each numbered, are taken as given.
/// Nothing is left. A process of its own.
#[test]
fn programs_refused_and_given_back() {
    panicking_runs(&["refused programs".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Programs the implementation refuses, or whose calls panic, are none.
///
/// Mesa is given none, the implementation received each, and nothing is left (each run a process of its own).
#[test]
fn programs_the_implementation_refuses_are_none() {
    panicking_runs(&["refused program".to_string(), "panicking program".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// The plain data of a program whose outputs caller.c numbers, counting `num_outputs`, as the implementation receives it.
///
/// Output i: register_index i % 64, start_component i % 4, num_components i % 8, output_buffer i / 8 % 8, dst_offset i,
/// stream i / 4 % 4 (wc_caller_program_create's numbering, each within its width).
fn numbered_shader_state(num_outputs: u32) -> String {
    let output = std::array::from_fn(|at| {
        let i = u32::try_from(at).unwrap_or(u32::MAX);
        wcontainers_gallium::StreamOutput { register_index: i % 64, start_component: i % 4, num_components: i % 8, output_buffer: i / 8 % 8, dst_offset: i, stream: i / 4 % 4 }
    });
    format!("{:?}", wcontainers_gallium::ShaderState { stream_output: wcontainers_gallium::StreamOutputInfo { num_outputs, stride: [0; 4], output }, report_compile_error: false })
}

/// Runs a run of programs in the process `one_panicking_run` makes for it; None for a run of another name.
fn program_run(run: &str) -> Option<Result<(), String>> {
    let recording = match run {
        "programs" | "refused programs" => Recording::new(),
        "refused program" => Recording::answering(Answers { objects: false, ..Answers::default() }),
        // (The six makers' calls, after the screen's and the context's.)
        "panicking program" => Recording::panicking(SCREEN_MADE.len() + 1, SCREEN_MADE.len() + 1 + PROGRAM_CALLS.len(), Drops::Quiet),
        _ => return None,
    };
    Some((|| -> Result<(), String> {
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_context takes the address serve returned (serve.c's live struct pipe_screen) and makes a context of it")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed.
        let context = unsafe { wc_caller_context(address) };
        same(context != 0, true, "the context made")?;
        let mut expected = Vec::new();
        let mut wrong = Vec::new();
        let mut made = 0_usize;
        for (which, (stage, kind, short, name)) in (0_i32..).zip(PROGRAM_CALLS) {
            let filled = if which == COMPUTE { COMPUTE_FILLED } else { SHADER_FILLED };
            match run {
                "programs" => {
                    let program = program_of(stage);
                    let state = program_made(context, which, true, NIR, program, Filled::Own, 0);
                    same(state != 0, true, &format!("{short}: the program made"))?;
                    let made_object = object(kind, made);
                    made += 1;
                    for bound in [state, 0] {
                        #[expect(unsafe_code, reason = "caller.c: wc_caller_program_bind takes a live context and a state's address or 0, and binds it")]
                        // SAFETY: the context is live.
                        unsafe { wc_caller_program_bind(context, which, bound) };
                    }
                    for _ in 0..2 {
                        #[expect(unsafe_code, reason = "caller.c: wc_caller_program_delete takes a live context and a state's address, and gives it back")]
                        // SAFETY: the context is live; the state given back twice is refused by the glue the second time.
                        unsafe { wc_caller_program_delete(context, which, state) };
                        #[expect(unsafe_code, reason = "caller.c: wc_caller_program_bind takes a live context and a state's address or 0, and binds it")]
                        // SAFETY: the context is live; a state given back is refused by the glue.
                        unsafe { wc_caller_program_bind(context, which, state) };
                    }
                    expected.extend([
                        format!("create_{short}_state program {} arg1 {filled}", received(program, name)),
                        format!("bind_{short}_state arg1 Some({made_object})"),
                        format!("bind_{short}_state arg1 None"),
                        format!("delete_{short}_state arg1 {made_object}"),
                    ]);
                }
                "refused programs" => {
                    let mut refused = vec![("no structure", false, NIR, program_of(stage), Filled::Own, 0), ("no program", true, NIR, 0, Filled::Own, 0)];
                    for (others, (other, ..)) in (0_i32..).zip(PROGRAM_CALLS) {
                        if others != which {
                            refused.push(("a program of another stage", true, NIR, program_of(other), Filled::Own, 0));
                        }
                    }
                    if which != COMPUTE {
                        refused.extend([("one output past", true, NIR, program_of(stage), Filled::Zero, STREAMED_OUTPUTS + 1), ("one output past by a 16-bit wrap", true, NIR, program_of(stage), Filled::Zero, (1 << u16::BITS) + STREAMED_OUTPUTS), ("all outputs with the top bit", true, NIR, program_of(stage), Filled::Zero, TOP_BIT_32 + STREAMED_OUTPUTS), ("u32::MAX outputs", true, NIR, program_of(stage), Filled::Zero, u32::MAX)]);
                    }
                    for (what, given, form, program, filled, outputs) in refused {
                        let before = log.calls().len();
                        let state = program_made(context, which, given, form, program, filled, outputs);
                        if state != 0 || log.calls().len() != before {
                            wrong.push(format!("{short}, {what}: made {state:#x}, {} calls reached", log.calls().len() - before));
                        }
                        if !given {
                            // (No structure: the maker kept its program.)
                            #[expect(unsafe_code, reason = "caller.c: wc_caller_program_free gives back a program of its own no driver took")]
                            // SAFETY: no structure was given, so no driver took the program.
                            unsafe { wc_caller_program_free(program) };
                        }
                    }
                    for form in [TGSI, NO_FORM] {
                        let program = program_of(stage);
                        let state = program_made(context, which, true, form, program, Filled::Own, 0);
                        if state != 0 {
                            wrong.push(format!("{short}, form {form}: made {state:#x}"));
                        }
                        #[expect(unsafe_code, reason = "caller.c: wc_caller_program_free gives back a program of its own no driver took")]
                        // SAFETY: a structure of a form other than NIR gives the driver no program to own.
                        unsafe { wc_caller_program_free(program) };
                    }
                    if which != COMPUTE {
                        let program = program_of(stage);
                        let state = program_made(context, which, true, NIR, program, Filled::Numbered, STREAMED_OUTPUTS);
                        same(state != 0, true, &format!("{short}: a program counting all {STREAMED_OUTPUTS} outputs made"))?;
                        #[expect(unsafe_code, reason = "caller.c: wc_caller_program_delete takes a live context and a state's address, and gives it back")]
                        // SAFETY: the context is live; the state was made just now.
                        unsafe { wc_caller_program_delete(context, which, state) };
                        let made_object = object(kind, made);
                        made += 1;
                        expected.extend([format!("create_{short}_state program {} arg1 {}", received(program, name), numbered_shader_state(STREAMED_OUTPUTS)), format!("delete_{short}_state arg1 {made_object}")]);
                    }
                }
                _ => {
                    // (Refused or panicking: the implementation received the program, and Mesa none.)
                    let program = program_of(stage);
                    let state = program_made(context, which, true, NIR, program, Filled::Own, 0);
                    same(state, 0, &format!("{short}: the state Mesa is given"))?;
                    expected.push(format!("create_{short}_state program {} arg1 {filled}", received(program, name)));
                }
            }
        }
        #[expect(unsafe_code, reason = "caller.c: wc_caller_context_destroy takes the context wc_caller_context made and destroys it")]
        // SAFETY: the context is live and destroyed once, here.
        unsafe { wc_caller_context_destroy(context) };
        #[expect(unsafe_code, reason = "caller.c: wc_caller_screen_destroy takes the address serve returned and destroys that screen")]
        // SAFETY: the screen is live and destroyed once, here.
        unsafe { wc_caller_screen_destroy(address) };
        same(wrong, Vec::<String>::new(), "programs not refused, or reaching the implementation")?;
        expected.insert(0, PLAIN_CONTEXT.to_string());
        expected.extend(["destroy".to_string(), "destroy".to_string()]);
        same(log.calls().get(SCREEN_MADE.len()..).map(<[String]>::to_vec), Some(expected), "after the screen was made")?;
        let panicked = if run == "panicking program" { PROGRAM_CALLS.len() } else { 0 };
        same(log.panicked_calls(), panicked, "the calls that panicked (each maker's, where they panic)")?;
        same(log.alive(), 0, "values of the implementation alive")?;
        same(leaks_now(), false, "a program or memory serve.c allocated is left")
    })())
}

/// A resource the implementation refuses, or whose call panics.
///
/// Mesa is given none, the implementation received the template, and nothing is left (each run a process of its
/// own).
#[test]
fn a_refused_resource_is_none() {
    panicking_runs(&["refused resource".to_string(), "panicking resource".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// What wc_caller_answers must see.
///
/// The screen's three names (get_name, get_vendor, get_device_vendor), whether the format is supported, the
/// context's timestamp and its reset status.
struct Answered {
    names: [Vec<u8>; NAMES],
    supported: bool,
    timestamp: u64,
    status: wcontainers_gallium::values::ResetStatus,
}

/// Serves `recording` and runs wc_caller_answers on it expecting `expected`.
///
/// The number of the first answer that differs (0 when none does).
fn answered(recording: Recording, expected: &Answered) -> Result<i32, String> {
    let [name, vendor, device_vendor] = expected.names.clone().map(|text| CString::new(text).map_err(|error| error.to_string()));
    let (name, vendor, device_vendor) = (name?, vendor?, device_vendor?);
    let status = i32::try_from(expected.status.0).map_err(|error| error.to_string())?;
    let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
    #[expect(unsafe_code, reason = "caller.c: wc_caller_answers takes the address serve returned (serve.c's live struct pipe_screen), three texts ending in a zero byte that it only reads during the call, and numbers; it destroys the screen")]
    // SAFETY: the address is the screen serve made just now, not yet destroyed; the texts live across the call.
    let answer = unsafe { wc_caller_answers(address, name.as_ptr(), vendor.as_ptr(), device_vendor.as_ptr(), i32::from(expected.supported), expected.timestamp, status) };
    Ok(answer)
}

/// The log of a wc_caller_answers run after the screen's capabilities.
///
/// The names asked once while the screen was made (Mesa's later reads are C's), the context made with no private
/// pointer, is_format_supported as caller.c asked it (PIPE_FORMAT_R8G8B8A8_UNORM, PIPE_TEXTURE_2D_ARRAY, 4 and 2
/// samples, render target and sampler view), the timestamp, the reset status, both destroys.
fn answers_log() -> Vec<String> {
    use wcontainers_gallium::values::{Format, PIPE_BIND_RENDER_TARGET, PIPE_BIND_SAMPLER_VIEW, TextureTarget};
    let supported = format!("is_format_supported format {:?} target {:?} sample_count 4 storage_sample_count 2 bindings {}", Format::PIPE_FORMAT_R8G8B8A8_UNORM, TextureTarget::PIPE_TEXTURE_2D_ARRAY, PIPE_BIND_RENDER_TARGET | PIPE_BIND_SAMPLER_VIEW);
    ["get_name", "get_vendor", "get_device_vendor", "context_create priv_ 0 flags 0", &supported, "get_timestamp", "get_device_reset_status", "destroy", "destroy"].map(str::to_string).to_vec()
}

/// The answer runs: what the recording answers, and what C must see.
///
/// Each name as given up to its first zero byte (C's end of text) and at most 256 bytes (serve.rs BYTES); the flag;
/// the timestamp, all 64 bits; a reset status Mesa declares as itself, any other as a reset of unknown cause.
fn answer_runs() -> Vec<(Answers, Answered)> {
    use wcontainers_gallium::values::ResetStatus;
    let own = |name: &str| name.as_bytes().to_vec();
    vec![
        // Each name the method's own; the flag false; an innocent context's reset.
        (Answers { number: 2, truth: false, bytes: None , ..Answers::default() }, Answered { names: [own("get_name"), own("get_vendor"), own("get_device_vendor")], supported: false, timestamp: 2, status: ResetStatus::PIPE_INNOCENT_CONTEXT_RESET }),
        // The bytes after a zero byte are not C's; 77 is no status Mesa declares.
        (Answers { number: 77, truth: true, bytes: Some(b"name\0after".to_vec()) , ..Answers::default() }, Answered { names: [own("name"), own("name"), own("name")], supported: true, timestamp: 77, status: ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET }),
        // A name longer than C keeps, cut; a guilty context's reset.
        (Answers { number: 1, truth: true, bytes: Some(vec![b'x'; 300]) , ..Answers::default() }, Answered { names: [vec![b'x'; 256], vec![b'x'; 256], vec![b'x'; 256]], supported: true, timestamp: 1, status: ResetStatus::PIPE_GUILTY_CONTEXT_RESET }),
        // A timestamp past 32 bits; a status of 32 bits does not hold that number, so the recording answers 0, no reset.
        (Answers { number: 0x1_0000_0003, truth: true, bytes: Some(Vec::new()) , ..Answers::default() }, Answered { names: [Vec::new(), Vec::new(), Vec::new()], supported: true, timestamp: 0x1_0000_0003, status: ResetStatus::PIPE_NO_RESET }),
    ]
}

/// Every answer of the implementation reaches Mesa as it gave it, within what C can hold (`answer_runs`).
///
/// Each run is alone in a process of its own.
#[test]
fn every_answer_reaches_mesa() {
    let runs: Vec<String> = (0..answer_runs().len()).map(|k| format!("answers {k}")).collect();
    panicking_runs(&runs).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Every case, each alone in a process of its own (this test binary run again for one case).
#[test]
fn every_case_alone() {
    #[expect(unsafe_code, reason = "caller.c: wc_caller_cases returns a number, reading nothing")]
    // SAFETY: a plain call of our own C function.
    let cases = unsafe { wc_caller_cases() };
    assert_eq!(usize::try_from(cases).ok(), Some(EXPECTED.len()), "a log expected for every case of caller.c");
    for which in 0..cases {
        let (ended_well, text) = again(&["--exact", "one_case", "--nocapture", "--test-threads=1"], CASE_VARIABLE, &which.to_string()).expect("the case's process runs");
        let held = ended_well && text.contains(&format!("CASE {which} HELD"));
        println!("SERVED CASE {which}: {}", if held { "held".to_string() } else { format!("FAILED {text}") });
        assert!(held, "case {which}: {text}");
    }
}

/// The case WCONTAINERS_GALLIUM_CASE names, in the process `every_case_alone` runs for it; where it names none, nothing:
/// each case runs alone, so that one ending its process (a plant's crash) is told by `every_case_alone`'s name.
#[test]
fn one_case() {
    let Ok(which) = std::env::var(CASE_VARIABLE) else { return };
    let which: i32 = which.parse().expect("a case number");
    match holds(which).and_then(|()| if leaks_now() { Err(format!("case {which}: memory nothing reaches is left")) } else { Ok(()) }) {
        Ok(()) => println!("CASE {which} HELD"),
        Err(problem) => panic!("{problem}"),
    }
}

/// The environment variable naming the hostile run a child process makes (`one_panicking_run`).
const PANIC_VARIABLE: &str = "WCONTAINERS_GALLIUM_PANIC";

/// A panic payload whose drop panics (where no other panic unwinds), counting its drops.
struct Exploding(Arc<AtomicUsize>);

impl Drop for Exploding {
    fn drop(&mut self) {
        self.0.fetch_add(1, Ordering::SeqCst);
        if !std::thread::panicking() {
            panic!("a panic payload's drop panics");
        }
    }
}

/// Whether a panic is one a hostile run makes on purpose (the recording's or `Exploding`'s), whose message is not printed.
fn planted(info: &std::panic::PanicHookInfo<'_>) -> bool {
    let payload = info.payload();
    let text = payload.downcast_ref::<String>().map(String::as_str).or_else(|| payload.downcast_ref::<&str>().copied()).unwrap_or_default();
    payload.is::<Exploding>() || ["the recording's call", "a drop of the recording", "a panic payload's drop"].iter().any(|start| text.starts_with(start))
}

/// What case 0 must give with the implementation's call `k` (in the order received) panicking.
///
/// The status C sees and the log. A panicking call is answered as a refusal: a context or a state not made, which ends
/// the case (states() returns 10 to 14 by kind; both samplers are made in one statement before either is looked at), and
/// C destroys what it holds; any other call's answer changes nothing C sees, so the log is the whole one.
fn panicking_case(k: usize) -> (i32, Vec<String>) {
    let whole = first_case();
    let name = whole.get(k).and_then(|call| call.split(' ').next()).unwrap_or_default();
    let last_sampler = whole.iter().rposition(|call| call.starts_with("create_sampler_state")).unwrap_or(k);
    let (status, kept, destroyed) = match name {
        "context_create" => (2, k, &["destroy"][..]),
        "create_blend_state" => (10, k, &["destroy", "destroy"][..]),
        "create_depth_stencil_alpha_state" => (11, k, &["destroy", "destroy"][..]),
        "create_rasterizer_state" => (12, k, &["destroy", "destroy"][..]),
        "create_sampler_state" => (13, last_sampler, &["destroy", "destroy"][..]),
        "create_vertex_elements_state" => (14, k, &["destroy", "destroy"][..]),
        _ => return (0, whole),
    };
    let mut log: Vec<String> = whole.iter().take(kept.saturating_add(1)).cloned().collect();
    log.extend(destroyed.iter().map(|call| (*call).to_string()));
    (status, log)
}

/// One hostile run in the process `one_panicking_run` is for.
///
/// `payload` (a panic whose payload's drop panics, under the glue's guard), `every` (every call and drop of the implementation panics), `left` (states never given back, each drop
/// panicking), `call k` (case 0 with the implementation's call k panicking and each drop panicking), `names` or `readers` (those calls panicking) or `answers k` (answer run k, no
/// panic). What C sees and what reached the implementation must be as stated, every value of the implementation must have died, and no memory may be left.
fn panicking_run(run: &str) -> Result<(), String> {
    if let Some(result) = resource_run(run).or_else(|| view_run(run)).or_else(|| framebuffer_run(run)).or_else(|| blit_run(run)).or_else(|| copy_run(run)).or_else(|| mipmap_run(run)).or_else(|| release_run(run)).or_else(|| clear_run(run)).or_else(|| clear_surfaces_run(run)).or_else(|| buffers_run(run)).or_else(|| images_run(run)).or_else(|| mappings_run(run)).or_else(|| constant_buffers_run(run)).or_else(|| frontbuffer_run(run)).or_else(|| query_run(run)).or_else(|| fence_run(run)).or_else(|| subdata_run(run)).or_else(|| texture_subdata_run(run)).or_else(|| slot_run(run)).or_else(|| program_run(run)).or_else(|| draw_run(run)).or_else(|| target_run(run)) {
        return result;
    }
    let refused = match run {
        "refused resource" => Some(Recording::answering(Answers { objects: false, ..Answers::default() })),
        "panicking resource" => Some(Recording::panicking(SCREEN_MADE.len(), SCREEN_MADE.len() + 1, Drops::Quiet)),
        _ => None,
    };
    if let Some(recording) = refused {
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
        #[expect(unsafe_code, reason = "caller.c: wc_caller_refused_resource takes the address serve returned (serve.c's live struct pipe_screen), asks a resource of it and destroys it")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        let status = unsafe { wc_caller_refused_resource(address) };
        let calls = log.calls();
        if status != 0 || calls.get(SCREEN_MADE.len()..) != Some(&[RESOURCE_FILLED.to_string(), "destroy".to_string()][..]) {
            return Err(format!("{run}: status {status} (0 expected), log after the screen was made {:?}", calls.get(SCREEN_MADE.len()..)));
        }
        if log.panicked_calls() != usize::from(run == "panicking resource") {
            return Err(format!("{run}: {} calls panicked", log.panicked_calls()));
        }
        if log.alive() != 0 || leaks_now() {
            return Err(format!("{run}: {} values of the implementation live, or memory is left", log.alive()));
        }
        return Ok(());
    }
    if run == "payload" {
        let dropped = Arc::new(AtomicUsize::new(0));
        let payload = Arc::clone(&dropped);
        let answer = registry::guarded(7_u32, move || std::panic::panic_any(Exploding(payload)));
        if leaks_now() {
            return Err("payload: memory nothing reaches is left (a payload not dropped)".to_string());
        }
        return if answer == 7 && dropped.load(Ordering::SeqCst) == 1 { Ok(()) } else { Err(format!("payload: answered {answer}, the payload dropped {} times (7 and once expected)", dropped.load(Ordering::SeqCst))) };
    }
    // The names (asked while the screen is made) or the readers (the three calls after the context is made) panicking: C
    // is given Mesa's empty name, an unsupported format, timestamp 0 and a reset of unknown cause in their place.
    // An answer run (`answer_runs`) likewise.
    let own = |name: &str| name.as_bytes().to_vec();
    let answer = run.strip_prefix("answers ").map(|k| k.parse::<usize>().map_err(|error| format!("{run}: {error}"))).transpose()?;
    let made = match (run, answer) {
        ("names", _) => Some((Recording::panicking(SCREEN_MADE.len() - NAMES, SCREEN_MADE.len(), Drops::Quiet), Answered { names: [Vec::new(), Vec::new(), Vec::new()], supported: true, timestamp: 0, status: wcontainers_gallium::values::ResetStatus::PIPE_NO_RESET })),
        ("readers", _) => Some((Recording::panicking(SCREEN_MADE.len() + 1, SCREEN_MADE.len() + 4, Drops::Quiet), Answered { names: [own("get_name"), own("get_vendor"), own("get_device_vendor")], supported: false, timestamp: 0, status: wcontainers_gallium::values::ResetStatus::PIPE_UNKNOWN_CONTEXT_RESET })),
        (_, Some(k)) => {
            let (answers, expected) = answer_runs().into_iter().nth(k).ok_or_else(|| format!("{run}: no such answer run"))?;
            Some((Recording::answering(answers), expected))
        }
        _ => None,
    };
    if let Some((recording, expected)) = made {
        let log = Arc::clone(&recording.log);
        let status = answered(recording, &expected)?;
        let calls = log.calls();
        if status != 0 || calls.get(SCREEN_MADE.len() - NAMES..) != Some(&answers_log()[..]) {
            return Err(format!("{run}: answer {status} differs (0 expected), log after the capabilities {:?}", calls.get(SCREEN_MADE.len() - NAMES..)));
        }
        // (The names: each of the NAMES; the readers: the three after the context.)
        let panicked = match run {
            "names" => NAMES,
            "readers" => READERS,
            _ => 0,
        };
        if log.panicked_calls() != panicked {
            return Err(format!("{run}: {} calls panicked ({panicked} expected)", log.panicked_calls()));
        }
        if log.alive() != 0 || leaks_now() {
            return Err(format!("{run}: {} values of the implementation live, or memory is left", log.alive()));
        }
        return Ok(());
    }
    let call = run.strip_prefix("call ").map(|k| k.parse::<usize>().map_err(|error| format!("{run}: {error}"))).transpose()?;
    let recording = match (run, call) {
        ("every", _) => Recording::panicking(0, usize::MAX, Drops::PanicAlone),
        ("left", _) => Recording::panicking(usize::MAX, usize::MAX, Drops::PanicAlone),
        (_, Some(k)) => Recording::panicking(k, k.saturating_add(1), Drops::PanicAlone),
        _ => return Err(format!("no such run: {run}")),
    };
    let log = Arc::clone(&recording.log);
    let address = wcontainers_gallium_direct::serve::serve(recording).ok_or("the screen is not served")?;
    let (status, calls) = if run == "left" {
        #[expect(unsafe_code, reason = "caller.c: wc_caller_left_behind takes the address serve returned (serve.c's live struct pipe_screen), makes states it never gives back and destroys the context and the screen")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the call destroys it last.
        let status = unsafe { wc_caller_left_behind(address) };
        (status, log.calls())
    } else {
        #[expect(unsafe_code, reason = "caller.c: wc_caller_case takes the address serve returned (serve.c's live struct pipe_screen) and a case number, and calls only that screen's pointers")]
        // SAFETY: the address is the screen serve made just now, not yet destroyed; the case destroys it last.
        let status = unsafe { wc_caller_case(address, 0) };
        (status, log.calls())
    };
    match (run, call) {
        ("every", _) => {
            // Each capability asked (answered as Mesa's defaults), the context asked (none given), the screen destroyed.
            let mut expected: Vec<String> = first_case().into_iter().take(SCREEN_MADE.len()).collect();
            expected.extend([CONTEXT_CREATED.to_string(), "destroy".to_string()]);
            if (status, &calls) != (2, &expected) {
                return Err(format!("every: status {status} (2 expected), log {calls:?}, expected {expected:?}"));
            }
            if log.panicked_calls() != expected.len() {
                return Err(format!("every: {} calls panicked ({} expected: each)", log.panicked_calls(), expected.len()));
            }
            // The screen's drop alone (no context or object was made), outside any other panic.
            if log.panicked_drops() != 1 {
                return Err(format!("every: {} drops panicked (the screen's alone expected)", log.panicked_drops()));
            }
        }
        ("left", _) => {
            let names: Vec<&str> = calls.iter().map(|call| call.split(' ').next().unwrap_or_default()).collect();
            let expected: Vec<&str> = SCREEN_MADE.iter().copied().chain(["context_create", "create_blend_state", "create_rasterizer_state", "create_sampler_state", "create_sampler_state", "create_depth_stencil_alpha_state", "create_vertex_elements_state", "resource_create", "create_sampler_view", "create_vs_state", "create_fs_state", "create_gs_state", "create_tcs_state", "create_tes_state", "create_compute_state", "destroy", "context_create", "destroy"]).collect();
            if (status, &names) != (0, &expected) {
                return Err(format!("left: status {status} (0 expected), calls {names:?}, expected {expected:?}"));
            }
            // The screen's, the two contexts', the six states', the six programs', the resource's and the view's drops, each of
            // which panicked.
            if log.panicked_calls() != 0 {
                return Err(format!("left: {} calls panicked (none expected)", log.panicked_calls()));
            }
            if log.panicked_drops() != 17 {
                return Err(format!("left: {} drops panicked (17 expected: the screen, two contexts, six states, six programs, the resource, the view)", log.panicked_drops()));
            }
            // The first context at its destroy; then, with the screen's, the states and programs Mesa left behind (in the
            // order Served declares their maps; the two samplers in either order), the view, the context left behind, the
            // resource, and the screen last.
            let deaths = log.deaths();
            let expected = ["context", "Blend", "DepthStencilAlpha", "Rasterizer", "Sampler", "Sampler", "VertexElements", "VertexShader", "FragmentShader", "GeometryShader", "TessControlShader", "TessEvaluationShader", "ComputeShader", "SamplerView", "context", "Resource", "screen"];
            if deaths != expected {
                return Err(format!("left: deaths {deaths:?}, expected {expected:?}"));
            }
        }
        (_, Some(k)) => {
            let (expected_status, expected) = panicking_case(k);
            if (status, &calls) != (expected_status, &expected) {
                return Err(format!("call {k}: status {status} ({expected_status} expected), log:\n{}\nexpected:\n{}", calls.join("\n"), expected.join("\n")));
            }
            // (The call k is reached where the stated calls are more than k.)
            if log.panicked_calls() != usize::from(k < expected.len()) {
                return Err(format!("call {k}: {} calls panicked", log.panicked_calls()));
            }
        }
        _ => return Err(format!("no such run: {run}")),
    }
    if log.alive() != 0 {
        return Err(format!("{run}: {} values of the implementation still live (the screen, contexts and objects must all die)", log.alive()));
    }
    if leaks_now() {
        return Err(format!("{run}: memory nothing reaches is left"));
    }
    Ok(())
}

/// Runs hostile runs, each alone in a process of its own (this test binary run again for one run), up to the first that fails.
///
/// Each process must live and its run hold.
fn panicking_runs(runs: &[String]) -> Result<(), String> {
    let mut failed = Vec::new();
    for run in runs {
        let (ended_well, text) = again(&["--exact", "one_panicking_run", "--nocapture", "--test-threads=1"], PANIC_VARIABLE, run)?;
        if !(ended_well && text.contains(&format!("RUN {run} HELD"))) {
            // (The first run that fails is enough; the rest are not run, so a hang ends the test after one limit.)
            failed.push(format!("{run}: {text}"));
            break;
        }
    }
    if failed.is_empty() { Ok(()) } else { Err(failed.join("\n")) }
}

/// A panic whose payload's own drop panics stays in Rust.
///
/// `guarded` answers its failure, the payload is dropped once and the panic of its drop is caught too.
#[test]
fn a_panic_payload_whose_drop_panics_stays_in_rust() {
    panicking_runs(&["payload".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// The names or the readers panicking: the process lives, and C is given the failures' answers in their place.
#[test]
fn panicking_answers_stay_in_rust() {
    panicking_runs(&["names".to_string(), "readers".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// An implementation of which every call and every drop panics.
///
/// The process lives, C is given no context (status 2) and Mesa's defaults for every capability, the screen is
/// destroyed, and the screen and everything of it dies.
#[test]
fn every_call_and_drop_panicking_stays_in_rust() {
    panicking_runs(&["every".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// States and programs of every kind, a resource, a view of it and a context never given back, whose drops all panic.
///
/// They die with the screen, each alone (a drop of one while another's panic unwinds would abort the process), before the screen, and the
/// process lives.
#[test]
fn values_left_behind_die_alone_with_the_screen() {
    panicking_runs(&["left".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Case 0 with each call of the implementation panicking in turn (and each drop panicking).
///
/// The process lives, C sees what `panicking_case` states, and every value of the implementation dies.
#[test]
fn each_call_panicking_stays_in_rust() {
    let runs: Vec<String> = (0..first_case().len()).map(|k| format!("call {k}")).collect();
    panicking_runs(&runs).unwrap_or_else(|problem| panic!("{problem}"));
}

/// The run PANIC_VARIABLE names, in the process `panicking_runs` makes for it; where it names none, nothing.
///
/// The planted panics' messages are not printed.
#[test]
fn one_panicking_run() {
    let Ok(run) = std::env::var(PANIC_VARIABLE) else { return };
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if !planted(info) {
            default(info);
        }
    }));
    match panicking_run(&run) {
        Ok(()) => println!("RUN {run} HELD"),
        Err(problem) => panic!("{problem}"),
    }
}

/// The standard sample pattern of Direct3D (D3D11_STANDARD_MULTISAMPLE_PATTERN, Microsoft's documentation of
/// D3D11_STANDARD_MULTISAMPLE_QUALITY_LEVELS), which Gallium's default positions follow: for 1, 2, 4, 8 and 16 samples,
/// each sample's offset from the pixel's center in sixteenths of a pixel (x, y; y down). One sample is at the center.
const STANDARD_SAMPLE_OFFSETS: [&[(i8, i8)]; 5] = [
    &[(0, 0)],
    &[(4, 4), (-4, -4)],
    &[(-2, -6), (6, -2), (-6, 2), (2, 6)],
    &[(1, -3), (-1, 3), (5, 1), (-3, -5), (-5, 5), (-7, -1), (3, 7), (7, -7)],
    &[(1, 1), (-1, -3), (-3, 2), (4, -1), (-5, -2), (2, 5), (5, 3), (3, -5), (-2, 6), (0, -7), (-4, -6), (-6, 4), (-8, 0), (7, -4), (6, 7), (-7, -8)],
];

/// The samples caller.c's `wc_caller_sample_positions` asks positions of, over all its counts (1 + 2 + 4 + 8 + 16).
const SAMPLES_ASKED: usize = 31;

/// A context's sample positions are Mesa's own default (the plan fills get_sample_position with
/// u_default_get_sample_position): each sample of 1, 2, 4, 8 and 16 at its standard position, the pixel's center plus
/// its offset, in pixels from the pixel's corner.
#[test]
fn sample_positions_are_the_standard_pattern() {
    // (In a process of its own: a crash in C fails this test by its name.)
    alone("sample_positions_are_the_standard_pattern", || {
        let address = wcontainers_gallium_direct::serve::serve(Recording::new()).unwrap_or_else(|| panic!("the screen is not served"));
        let mut positions = [f32::NAN; SAMPLES_ASKED * 2];
        #[expect(unsafe_code, reason = "caller.c: wc_caller_sample_positions takes the address serve returned (serve.c's live struct pipe_screen), writes exactly 62 floats to the address it is given and destroys the screen")]
        // SAFETY: the screen was made just now, not yet destroyed; the address is of 62 floats of ours, borrowed for the call only.
        let status = unsafe { wc_caller_sample_positions(address, positions.as_mut_ptr()) };
        assert_eq!(status, 0, "C's status");
        let standard: Vec<f32> = STANDARD_SAMPLE_OFFSETS.iter().flat_map(|offsets| offsets.iter()).flat_map(|(x, y)| [0.5 + f32::from(*x) / 16.0, 0.5 + f32::from(*y) / 16.0]).collect();
        assert_eq!(positions.to_vec(), standard);
    });
}

/// The cases of caller.c's fuzzer: each a call, or a few, of the served pointers. caller.c refuses a run whose room for
/// the counts is not its own number of cases (status 4), and counts a case number with no case as wrong (status 3).
const FUZZ_CASES: usize = 64;

/// The variable naming the fuzzing test's seeds and calls, as `seeds:calls`; without it 3 seeds of 20,000 calls.
const FUZZ_VARIABLE: &str = "WCONTAINERS_GALLIUM_FUZZ";

/// How long the fuzzing test's process may run: every seed's calls, under AddressSanitizer too.
const FUZZ_LIMIT: Duration = Duration::from_secs(3600);

/// The seeds and the calls of each the fuzzing test runs (FUZZ_VARIABLE).
fn fuzz_runs() -> (u64, u64) {
    let asked = std::env::var(FUZZ_VARIABLE).unwrap_or_default();
    let mut parts = asked.split(':').map(str::parse::<u64>);
    match (parts.next(), parts.next()) {
        (Some(Ok(seeds)), Some(Ok(calls))) => (seeds, calls),
        _ => (3, 20_000),
    }
}

/// The methods the Gallium traits declare (`Gallium`, the screen, and `GalliumContext`): Mesa 26.3.1's p_screen.h and
/// p_context.h pointers in tools/api-crate-generator/inputs/gallium/in-scope.txt, one method each.
const TRAIT_METHODS: usize = 97;

/// Their names, each once: the screen's and the context's `destroy` are one name.
const TRAIT_METHOD_NAMES: usize = 96;

/// The names of the methods of the Gallium traits, each as often as they declare it, read from the interface file's own
/// text (each `fn` line inside a `pub trait Gallium...` block): the reference the recording's METHODS list is held to,
/// sharing no code with the generator that writes that list.
fn trait_methods() -> Vec<String> {
    let mut names = Vec::new();
    let mut inside = false;
    for line in include_str!("../../../interface.rs").lines() {
        if line.starts_with("pub trait Gallium") {
            inside = true;
        } else if line == "}" {
            inside = false;
        } else if inside && let Some(declared) = line.strip_prefix("    fn ") {
            names.push(declared.split(['(', '<']).next().unwrap_or_default().to_string());
        }
    }
    names
}

/// PROGRAM_CALLS, whose makers the program tests call, is every kind of program the screen trait holds (each
/// `type ...Shader;` of `pub trait Gallium` in the interface file's own text), each once.
#[test]
fn the_program_calls_are_the_traits_programs() {
    let mut inside = false;
    let mut kinds = std::collections::BTreeSet::new();
    for line in include_str!("../../../interface.rs").lines() {
        if line.starts_with("pub trait Gallium:") {
            inside = true;
        } else if line == "}" {
            inside = false;
        } else if inside && let Some(kind) = line.strip_prefix("    type ").and_then(|rest| rest.strip_suffix(';')).filter(|kind| kind.ends_with("Shader")) {
            kinds.insert(kind);
        }
    }
    let listed: std::collections::BTreeSet<&str> = PROGRAM_CALLS.iter().map(|(_, kind, _, _)| *kind).collect();
    assert_eq!(listed, kinds, "PROGRAM_CALLS against the trait's programs");
    assert_eq!(listed.len(), PROGRAM_CALLS.len(), "a program listed twice");
}

/// The recording's METHODS, which the fuzzing test holds reached, is every method of the Gallium traits, each once: held
/// to the names the interface file declares (`trait_methods`), not to the generator's list.
#[test]
fn the_recordings_methods_are_the_traits() {
    let declared = trait_methods();
    assert_eq!(declared.len(), TRAIT_METHODS, "the methods the traits declare: {declared:?}");
    let names: std::collections::BTreeSet<&str> = declared.iter().map(String::as_str).collect();
    assert_eq!(names.len(), TRAIT_METHOD_NAMES, "their names");
    let listed: std::collections::BTreeSet<&str> = wcontainers_gallium_recording::METHODS.iter().copied().collect();
    assert_eq!(listed.len(), wcontainers_gallium_recording::METHODS.len(), "a name listed twice in METHODS");
    assert_eq!(listed, names, "METHODS against the traits' own methods");
}

/// Every served pointer called at random through caller.c's fuzzer, as Mesa calls them and as it never would (keys of
/// another context, given back or never handed out; none where a structure is asked; counts and slots past their
/// bounds; any numbers), on a screen of the recording implementation that keeps its answers (seed 1, 4, ...), panics in
/// a window of its calls (2, 5, ...), or panics in that window and in every drop as well (3, 6, ...). Each seed, in this
/// test's own process: C's status 0 (each map lent bytes and a transfer together, of the resource, level and usage
/// asked, and none for a persistent or coherent map), every case of the fuzzer called, every method of the traits
/// reached (the recording's METHODS), the window's calls panicking, and nothing of the implementation's left alive once
/// the screen is destroyed. Under AddressSanitizer the run also shows no memory error and no leak.
#[test]
fn fuzzing_reaches_every_method_and_leaves_nothing() {
    alone_within("fuzzing_reaches_every_method_and_leaves_nothing", FUZZ_LIMIT, || {
        let (seeds, calls) = fuzz_runs();
        let window = usize::try_from(calls / 10).unwrap_or(usize::MAX);
        for seed in 1..=seeds {
            let recording = match seed % 3 {
                1 => Recording::new(),
                2 => Recording::panicking(window, 2 * window, Drops::Quiet),
                _ => Recording::panicking(window, 2 * window, Drops::PanicAlone),
            };
            let log = Arc::clone(&recording.log);
            let address = wcontainers_gallium_direct::serve::serve(recording).expect("the screen is served");
            let mut made = [0_u64; FUZZ_CASES];
            // (The window's panics, each caught by the glue, are not printed: the hook is Rust's own again before any check.)
            let shown = std::panic::take_hook();
            std::panic::set_hook(Box::new(|_| {}));
            #[expect(unsafe_code, reason = "caller.c: wc_caller_fuzz takes the address serve returned (serve.c's live struct pipe_screen), calls only that screen's pointers and destroys it, and writes at most `room` counts to `made`, ours and live for the call")]
            // SAFETY: the address is the screen serve made just now, not yet destroyed; `made` holds FUZZ_CASES counts.
            let status = unsafe { wc_caller_fuzz(address, seed, calls, made.as_mut_ptr(), FUZZ_CASES) };
            std::panic::set_hook(shown);
            assert_eq!(status, 0, "seed {seed}: caller.c's status");
            let never: Vec<usize> = made.iter().enumerate().filter(|(_, count)| **count == 0).map(|(case, _)| case).collect();
            assert!(never.is_empty(), "seed {seed}: the fuzzer's cases never called: {never:?}");
            let reached: std::collections::BTreeSet<String> = log.calls().iter().map(|call| call.split(' ').next().unwrap_or_default().to_string()).collect();
            let unreached: Vec<&str> = wcontainers_gallium_recording::METHODS.iter().copied().filter(|method| !reached.contains(*method)).collect();
            // (METHODS is the traits' own methods, `the_recordings_methods_are_the_traits`: so every one of their 96 names
            // was reached.)
            assert!(unreached.is_empty(), "seed {seed}: methods never reached in {calls} calls: {unreached:?}");
            if seed % 3 != 1 {
                assert_eq!(log.panicked_calls(), window, "seed {seed}: every call of the window panicked");
            }
            assert_eq!(log.alive(), 0, "seed {seed}: the implementation's values left alive once the screen is destroyed");
            println!("FUZZ seed {seed}: {calls} calls, {} reached the implementation, {} methods of {}", log.calls().len(), reached.len(), wcontainers_gallium_recording::METHODS.len());
        }
    });
}

/// Mesa's map flags (p_defines.h, `enum pipe_map_flags`, Mesa 26.3.1): 17 of them, bits 0 to 16, PIPE_MAP_WRITE bit 1,
/// PIPE_MAP_PERSISTENT bit 8 and PIPE_MAP_COHERENT bit 9. Stated from the header, not from the crate's values.
const MAP_FLAGS: u32 = 17;
const MAP_WRITE: u32 = 1 << 1;
const MAP_PERSISTENT: u32 = 1 << 8;
const MAP_COHERENT: u32 = 1 << 9;

/// The map flags as Mesa's own header declares them: each `PIPE_MAP_... = 1 << bit` line of `enum pipe_map_flags` in
/// p_defines.h, read from the Mesa source beside the build WCONTAINERS_MESA names, by name with its bit.
fn header_map_flags() -> Vec<(String, u32)> {
    let build = std::path::PathBuf::from(std::env::var_os("WCONTAINERS_MESA").expect("WCONTAINERS_MESA names Mesa's build"));
    let header = build.join("../src/src/gallium/include/pipe/p_defines.h");
    let text = std::fs::read_to_string(&header).unwrap_or_else(|error| panic!("{}: {error}", header.display()));
    let block = text.split("enum pipe_map_flags").nth(1).and_then(|rest| rest.split("};").next()).expect("the enumeration");
    block
        .lines()
        .filter_map(|line| {
            let (name, value) = line.trim().split_once(" = 1 << ")?;
            Some((name.to_string(), value.trim_end_matches(',').parse().ok()?))
        })
        .collect()
}

/// The flags the map test states are Mesa's: MAP_FLAGS of them at bits 0 up, with WRITE, PERSISTENT and COHERENT at
/// the bits stated.
#[test]
fn the_map_flags_are_mesas() {
    let flags = header_map_flags();
    let bits: Vec<u32> = flags.iter().map(|(_, bit)| *bit).collect();
    assert_eq!(bits, (0..MAP_FLAGS).collect::<Vec<_>>(), "the header's flags: {flags:?}");
    let bit_of = |name: &str| flags.iter().find(|(flag, _)| flag == name).map(|(_, bit)| 1_u32 << bit);
    assert_eq!([bit_of("PIPE_MAP_WRITE"), bit_of("PIPE_MAP_PERSISTENT"), bit_of("PIPE_MAP_COHERENT")], [Some(MAP_WRITE), Some(MAP_PERSISTENT), Some(MAP_COHERENT)]);
}

/// The usage each line of `name`'s in the log asked, in order (the number after "usage MapFlags(").
fn usages_reached(calls: &[String], name: &str) -> Vec<u32> {
    calls
        .iter()
        .filter(|call| call.split(' ').next() == Some(name))
        .filter_map(|call| call.split("usage MapFlags(").nth(1)?.split(')').next()?.parse().ok())
        .collect()
}

/// A map is refused only when it is persistent or coherent (Mesa is lent a copy, which reaches it only at a flush or an
/// unmap): a map of each other flag alone (PIPE_MAP_READ among them, a map that does not write) and with PIPE_MAP_WRITE
/// (a discarding one among them), and of every other flag at once, is served, by buffer_map and through the transfer helper by texture_map, and reaches the implementation with the usage
/// asked; a persistent or a coherent one reaches nothing.
#[test]
fn every_map_but_a_persistent_or_coherent_one_is_served() {
    alone("every_map_but_a_persistent_or_coherent_one_is_served", || {
        let shared = MAP_PERSISTENT | MAP_COHERENT;
        let mut usages: Vec<u32> = (0..MAP_FLAGS).map(|bit| 1 << bit).collect();
        usages.extend((0..MAP_FLAGS).map(|bit| MAP_WRITE | (1 << bit)));
        usages.push(((1 << MAP_FLAGS) - 1) & !shared);
        let recording = Recording::new();
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).expect("the screen is served");
        let mut served = vec![u8::MAX; 2 * usages.len()];
        #[expect(unsafe_code, reason = "caller.c: wc_caller_map_usages takes the address serve returned (serve.c's live struct pipe_screen), reads `count` usages and writes twice as many answers, both ours and live for the call; wc_caller_screen_destroy destroys that screen")]
        // SAFETY: the screen serve made just now, destroyed once after; `usages` holds `count` values, `served` twice as many.
        let status = unsafe {
            let status = wc_caller_map_usages(address, usages.as_ptr(), usages.len(), served.as_mut_ptr());
            wc_caller_screen_destroy(address);
            status
        };
        assert_eq!(status, 0, "caller.c's status");
        let kept: Vec<u32> = usages.iter().copied().filter(|usage| usage & shared == 0).collect();
        // (Its bytes 1 plus its transfer 2: a map served gives both, a refused one neither.)
        let answers: Vec<u8> = usages.iter().map(|usage| if usage & shared == 0 { 3 } else { 0 }).collect();
        assert_eq!(served, [answers.clone(), answers].concat(), "what each map gave, by buffer_map then texture_map, of {usages:?}");
        let calls = log.calls();
        assert_eq!(usages_reached(&calls, "buffer_map"), kept, "the usages buffer_map passed on");
        assert_eq!(usages_reached(&calls, "helper_transfer_map"), kept, "the usages texture_map passed on");
        assert_eq!(log.alive(), 0, "nothing of the implementation's left alive");
    });
}

/// The context, the blend state made before and the buffer the call back into the context uses (G4's test), and its
/// status plus one (0 while it has not run).
static REENTERED: [AtomicUsize; 4] = [AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0), AtomicUsize::new(0)];

/// Whether the call back is running: the calls it makes that lend memory begin `during` again, which then does nothing.
static REENTERING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// The recording's `during` for G4's test: calls back into the context it is serving (caller.c's wc_caller_reenter),
/// once, and keeps its status.
fn reenter(_recorded: usize) {
    if REENTERING.swap(true, Ordering::SeqCst) {
        return;
    }
    let [context, kept, buffer, status] = &REENTERED;
    #[expect(unsafe_code, reason = "caller.c: wc_caller_reenter calls the pointers of the live context at the address the test kept, with its live blend state and resource")]
    // SAFETY: the test kept the context, the state and the resource it made just before the call this runs inside.
    let answered = unsafe { wc_caller_reenter(context.load(Ordering::SeqCst), kept.load(Ordering::SeqCst), buffer.load(Ordering::SeqCst)) };
    status.store(usize::try_from(answered).unwrap_or(usize::MAX).saturating_add(1), Ordering::SeqCst);
    REENTERING.store(false, Ordering::SeqCst);
}

/// G4: an implementation that calls back into the context it is serving while one of its calls runs (as Mesa's blitter
/// does, a helper a driver calls) is served: no lock of the glue's is held while the implementation runs, so the nested
/// calls end (this test's process would hang otherwise), find the objects made before (the blend state bound is that
/// object), make, bind and give back their own, map and give back a buffer, and reach the implementation in their order
/// inside the outer call, whose own line comes last.
#[test]
fn a_call_back_into_the_context_during_a_call_finds_its_objects() {
    alone("a_call_back_into_the_context_during_a_call_finds_its_objects", || {
        let recording = Recording::answering(Answers { during: Some(reenter), ..Answers::default() });
        let log = Arc::clone(&recording.log);
        let address = wcontainers_gallium_direct::serve::serve(recording).expect("the screen is served");
        #[expect(unsafe_code, reason = "caller.c: each takes the address serve returned (serve.c's live struct pipe_screen) or the context made from it, and calls only their pointers")]
        // SAFETY: the screen serve made just now, and the context and objects made from it here, each live until let go of below.
        let (context, buffer, kept) = unsafe {
            let context = wc_caller_context(address);
            (context, wc_caller_resource(address), wc_caller_blend(context))
        };
        assert!(context != 0 && buffer != 0 && kept != 0, "the context, the buffer and the blend state are made");
        let [kept_context, kept_state, kept_buffer, status] = &REENTERED;
        kept_context.store(context, Ordering::SeqCst);
        kept_state.store(kept, Ordering::SeqCst);
        kept_buffer.store(buffer, Ordering::SeqCst);
        let before = log.calls().len();
        #[expect(unsafe_code, reason = "caller.c: wc_caller_subdata_once writes four bytes of its own into the live resource through the live context")]
        // SAFETY: the context and the buffer made above, both live.
        unsafe { wc_caller_subdata_once(context, buffer) };
        assert_eq!(status.load(Ordering::SeqCst), 1, "the call back made its state and its map (wc_caller_reenter's status 0)");
        let calls = log.calls();
        let inside: Vec<&str> = calls.get(before..).unwrap_or_default().iter().map(String::as_str).collect();
        // The resource is the recording's object 0 and the blend state made before its object 1; the call back's state is
        // 2 and its mapping 3 (objects are numbered in the order made).
        let blend = |number: u32| format!("Object {{ kind: \"Blend\", number: {number} }}");
        let names: Vec<&str> = inside.iter().map(|call| call.split(' ').next().unwrap_or_default()).collect();
        assert_eq!(names, ["bind_blend_state", "create_blend_state", "bind_blend_state", "delete_blend_state", "set_blend_color", "buffer_map", "buffer_unmap", "buffer_subdata"], "the calls inside the outer call, then its own: {inside:#?}");
        assert_eq!(inside.first().copied(), Some(format!("bind_blend_state arg1 Some({})", blend(1)).as_str()), "the state made before the call is found inside it");
        assert_eq!(inside.get(2).copied(), Some(format!("bind_blend_state arg1 Some({})", blend(2)).as_str()), "the state made inside the call is bound as that object");
        assert_eq!(inside.get(3).copied(), Some(format!("delete_blend_state arg1 {}", blend(2)).as_str()), "and given back");
        let unmapped = inside.get(6).copied().unwrap_or_default();
        assert!(unmapped.contains("written [90, "), "the byte written through the nested map reaches the implementation first: {unmapped}");
        assert!(inside.get(7).is_some_and(|call| call.ends_with("data [1, 2, 3, 4]")), "the outer call's own bytes, last: {inside:#?}");
        #[expect(unsafe_code, reason = "caller.c: each lets go of what the test made through the live context and screen, the screen last")]
        // SAFETY: each is made above and let go of once, before what made it.
        unsafe {
            wc_caller_blend_delete(context, kept);
            wc_caller_resource_let_go(address, buffer);
            wc_caller_context_destroy(context);
            wc_caller_screen_destroy(address);
        }
        assert_eq!(log.alive(), 0, "nothing of the implementation's left alive");
    });
}
