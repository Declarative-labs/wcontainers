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
    fn wc_caller_framebuffer(first: usize, second: usize) -> i32;
    fn wc_caller_mixed_view(address: usize) -> i32;
    fn wc_caller_context(address: usize) -> usize;
    fn wc_caller_context_destroy(context: usize);
    fn wc_caller_slots(context: usize, call: i32, start: u32, count: u32, unbind: u32) -> i32;
    fn wc_caller_program(stage: i32) -> usize;
    fn wc_caller_program_free(program: usize);
    fn wc_caller_program_create(context: usize, which: i32, given: i32, form: u32, program: usize, filled: i32, num_outputs: u32) -> usize;
    fn wc_caller_program_bind(context: usize, which: i32, state: usize);
    fn wc_caller_program_delete(context: usize, which: i32, state: usize);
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
    "create_rasterizer_state arg1 RasterizerState { flatshade: 1, light_twoside: 1, clamp_vertex_color: 1, clamp_fragment_color: 1, front_ccw: 1, cull_face: 3, fill_front: 1, fill_back: 2, offset_point: 1, offset_line: 1, offset_tri: 1, scissor: 1, poly_smooth: 1, poly_stipple_enable: 1, point_smooth: 1, sprite_coord_mode: SpriteCoordMode(1), point_quad_rasterization: 1, point_line_tri_clip: 1, point_size_per_vertex: 1, multisample: 1, no_ms_sample_mask_out: 1, force_persample_interp: 1, line_smooth: 1, line_stipple_enable: 1, line_last_pixel: 1, line_rectangular: 1, conservative_raster_mode: ConservativeRasterMode(3), flatshade_first: 1, half_pixel_center: 1, bottom_edge_rule: 1, subpixel_precision_x: 10, subpixel_precision_y: 11, rasterizer_discard: 1, rasterization_stream: 1, tile_raster_order_fixed: 1, tile_raster_order_increasing_x: 1, tile_raster_order_increasing_y: 1, depth_clip_near: 1, depth_clip_far: 1, depth_clamp: 1, clip_halfz: 1, offset_units_unscaled: 1, unclamped_fragment_depth_values: 1, clip_plane_enable: 143, representative_fragment_test: 1, line_stipple_factor: 145, line_stipple_pattern: 146, sprite_coord_enable: 1146, line_width: 1147.25, point_size: 1148.25, offset_units: 1149.25, offset_scale: 1150.25, offset_clamp: 1151.25, conservative_raster_dilate: 1152.25 }",
    "create_sampler_state arg1 SamplerState { wrap_s: TexWrap(7), wrap_t: TexWrap(1), wrap_r: TexWrap(2), min_img_filter: TexFilter(1), min_mip_filter: TexMipfilter(2), mag_img_filter: TexFilter(1), compare_mode: TexCompare(1), compare_func: CompareFunc(7), unnormalized_coords: 1, max_anisotropy: 8, seamless_cube_map: 1, border_color_is_integer: 1, reduction_mode: TexReductionMode(1), pad: 12, lod_bias: 1167.25, min_lod: 1168.25, max_lod: 1169.25, border_color: [1170, 1171, 1172, 1173], border_color_format: Format(1174) }",
    "create_sampler_state arg1 SamplerState { wrap_s: TexWrap(1), wrap_t: TexWrap(2), wrap_r: TexWrap(3), min_img_filter: TexFilter(1), min_mip_filter: TexMipfilter(3), mag_img_filter: TexFilter(1), compare_mode: TexCompare(1), compare_func: CompareFunc(1), unnormalized_coords: 1, max_anisotropy: 30, seamless_cube_map: 1, border_color_is_integer: 1, reduction_mode: TexReductionMode(2), pad: 3, lod_bias: 1189.25, min_lod: 1190.25, max_lod: 1191.25, border_color: [1192, 1193, 1194, 1195], border_color_format: Format(1196) }",
    "create_vertex_elements_state arg2 [VertexElement { src_offset: 1197, vertex_buffer_index: 72, dual_slot: true, src_format: 1, src_stride: 1201, instance_divisor: 1202 }, VertexElement { src_offset: 1203, vertex_buffer_index: 78, dual_slot: false, src_format: 7, src_stride: 1207, instance_divisor: 1208 }]",
    "set_blend_color arg1 BlendColor { color: [1209.25, 1210.25, 1211.25, 1212.25] }",
    "set_stencil_ref ref_ StencilRef { ref_value: [14, 15] }",
    "set_clip_state arg1 ClipState { ucp: [[1215.25, 1216.25, 1217.25, 1218.25], [1219.25, 1220.25, 1221.25, 1222.25], [1223.25, 1224.25, 1225.25, 1226.25], [1227.25, 1228.25, 1229.25, 1230.25], [1231.25, 1232.25, 1233.25, 1234.25], [1235.25, 1236.25, 1237.25, 1238.25], [1239.25, 1240.25, 1241.25, 1242.25], [1243.25, 1244.25, 1245.25, 1246.25]] }",
    "set_polygon_stipple arg1 PolyStipple { stipple: [1247, 1248, 1249, 1250, 1251, 1252, 1253, 1254, 1255, 1256, 1257, 1258, 1259, 1260, 1261, 1262, 1263, 1264, 1265, 1266, 1267, 1268, 1269, 1270, 1271, 1272, 1273, 1274, 1275, 1276, 1277, 1278] }",
    "set_scissor_states start_slot 5 arg3 [ScissorState { minx: 1279, miny: 1280, maxx: 1281, maxy: 1282 }, ScissorState { minx: 1283, miny: 1284, maxx: 1285, maxy: 1286 }]",
    "set_viewport_states start_slot 6 arg3 [ViewportState { scale: [1287.25, 1288.25, 1289.25], translate: [1290.25, 1291.25, 1292.25], swizzle_x: ViewportSwizzle(39), swizzle_y: ViewportSwizzle(40), swizzle_z: ViewportSwizzle(41), swizzle_w: ViewportSwizzle(42) }, ViewportState { scale: [1297.25, 1298.25, 1299.25], translate: [1300.25, 1301.25, 1302.25], swizzle_x: ViewportSwizzle(49), swizzle_y: ViewportSwizzle(50), swizzle_z: ViewportSwizzle(51), swizzle_w: ViewportSwizzle(52) }]",
];
/// What each check of caller.c's `resource_as_templated` holds, by its number less one.
const RESOURCE_CHECKS: &[&str] = &[
    "made->width0 = 6001",
    "made->height0 = 6002",
    "made->depth0 = 6003",
    "made->array_size = 6004",
    "made->format = 5006",
    "made->target = 162",
    "made->last_level = 8",
    "made->nr_samples = 9",
    "made->nr_storage_samples = 10",
    "made->nr_sparse_levels = 11",
    "made->compression_rate = 2",
    "made->usage = 3",
    "made->bind = 6013",
    "made->flags = 6014",
];

/// The call a resource made from caller.c's `filled_resource` must reach the implementation as.
const RESOURCE_FILLED: &str = "resource_create templat ResourceTemplate { width0: 6001, height0: 6002, depth0: 6003, array_size: 6004, format: Format(5006), target: TextureTarget(162), last_level: 8, nr_samples: 9, nr_storage_samples: 10, nr_sparse_levels: 11, compression_rate: 2, usage: ResourceUsage(3), bind: 6013, flags: 6014 }";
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
    log.push(format!("bind_sampler_states shader MesaShaderStage(3) start_slot 3 samplers [Some({}), Some({})]", object("Sampler", 3), object("Sampler", 4)));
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
        if start.elapsed() > PROCESS_LIMIT {
            let _ = child.kill();
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(PROCESS_POLL);
    };
    let text = out.join().unwrap_or_default() + &err.join().unwrap_or_default();
    match status {
        Some(status) => Ok((status.success(), format!("{status:?} {text}"))),
        None => Ok((false, format!("no end within {PROCESS_LIMIT:?}, ended: {text}"))),
    }
}

/// The environment variable naming the test a child process runs alone (`alone`).
const ALONE_VARIABLE: &str = "WCONTAINERS_GALLIUM_ALONE";

/// Runs `body` as the test `name` in a process of its own, so that a crash in C fails the test by its own name.
///
/// This test binary is run again for that test alone, and in that process runs `body`.
fn alone(name: &str, body: impl FnOnce()) {
    if std::env::var(ALONE_VARIABLE).as_deref() == Ok(name) {
        body();
        println!("ALONE {name} HELD");
        return;
    }
    let (ended_well, text) = again(&["--exact", name, "--nocapture", "--test-threads=1"], ALONE_VARIABLE, name).expect("the test's process runs");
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

/// What each check of caller.c's `wc_caller_caps_filled` holds, by its number less one.
const CAPS_CHECKS: &[&str] = &[
    "seed 0: screen->shader_caps[0].max_instructions = 1001",
    "seed 0: screen->shader_caps[0].max_alu_instructions = 1002",
    "seed 0: screen->shader_caps[0].max_tex_instructions = 1003",
    "seed 0: screen->shader_caps[0].max_tex_indirections = 1004",
    "seed 0: screen->shader_caps[0].max_control_flow_depth = 1005",
    "seed 0: screen->shader_caps[0].max_inputs = 1006",
    "seed 0: screen->shader_caps[0].max_outputs = 1007",
    "seed 0: screen->shader_caps[0].max_const_buffer0_size = 1008",
    "seed 0: screen->shader_caps[0].max_const_buffers = 1009",
    "seed 0: screen->shader_caps[0].max_temps = 1010",
    "seed 0: screen->shader_caps[0].max_texture_samplers = 1011",
    "seed 0: screen->shader_caps[0].max_sampler_views = 1012",
    "seed 0: screen->shader_caps[0].max_shader_buffers = 1013",
    "seed 0: screen->shader_caps[0].max_shader_images = 1014",
    "seed 0: screen->shader_caps[0].max_hw_atomic_counters = 1015",
    "seed 0: screen->shader_caps[0].max_hw_atomic_counter_buffers = 1016",
    "seed 0: screen->shader_caps[0].supported_irs = 1017",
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
    "seed 0: screen->shader_caps[1].max_instructions = 1033",
    "seed 0: screen->shader_caps[1].max_alu_instructions = 1034",
    "seed 0: screen->shader_caps[1].max_tex_instructions = 1035",
    "seed 0: screen->shader_caps[1].max_tex_indirections = 1036",
    "seed 0: screen->shader_caps[1].max_control_flow_depth = 1037",
    "seed 0: screen->shader_caps[1].max_inputs = 1038",
    "seed 0: screen->shader_caps[1].max_outputs = 1039",
    "seed 0: screen->shader_caps[1].max_const_buffer0_size = 1040",
    "seed 0: screen->shader_caps[1].max_const_buffers = 1041",
    "seed 0: screen->shader_caps[1].max_temps = 1042",
    "seed 0: screen->shader_caps[1].max_texture_samplers = 1043",
    "seed 0: screen->shader_caps[1].max_sampler_views = 1044",
    "seed 0: screen->shader_caps[1].max_shader_buffers = 1045",
    "seed 0: screen->shader_caps[1].max_shader_images = 1046",
    "seed 0: screen->shader_caps[1].max_hw_atomic_counters = 1047",
    "seed 0: screen->shader_caps[1].max_hw_atomic_counter_buffers = 1048",
    "seed 0: screen->shader_caps[1].supported_irs = 1049",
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
    "seed 0: screen->shader_caps[2].max_instructions = 1065",
    "seed 0: screen->shader_caps[2].max_alu_instructions = 1066",
    "seed 0: screen->shader_caps[2].max_tex_instructions = 1067",
    "seed 0: screen->shader_caps[2].max_tex_indirections = 1068",
    "seed 0: screen->shader_caps[2].max_control_flow_depth = 1069",
    "seed 0: screen->shader_caps[2].max_inputs = 1070",
    "seed 0: screen->shader_caps[2].max_outputs = 1071",
    "seed 0: screen->shader_caps[2].max_const_buffer0_size = 1072",
    "seed 0: screen->shader_caps[2].max_const_buffers = 1073",
    "seed 0: screen->shader_caps[2].max_temps = 1074",
    "seed 0: screen->shader_caps[2].max_texture_samplers = 1075",
    "seed 0: screen->shader_caps[2].max_sampler_views = 1076",
    "seed 0: screen->shader_caps[2].max_shader_buffers = 1077",
    "seed 0: screen->shader_caps[2].max_shader_images = 1078",
    "seed 0: screen->shader_caps[2].max_hw_atomic_counters = 1079",
    "seed 0: screen->shader_caps[2].max_hw_atomic_counter_buffers = 1080",
    "seed 0: screen->shader_caps[2].supported_irs = 1081",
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
    "seed 0: screen->shader_caps[3].max_instructions = 1097",
    "seed 0: screen->shader_caps[3].max_alu_instructions = 1098",
    "seed 0: screen->shader_caps[3].max_tex_instructions = 1099",
    "seed 0: screen->shader_caps[3].max_tex_indirections = 1100",
    "seed 0: screen->shader_caps[3].max_control_flow_depth = 1101",
    "seed 0: screen->shader_caps[3].max_inputs = 1102",
    "seed 0: screen->shader_caps[3].max_outputs = 1103",
    "seed 0: screen->shader_caps[3].max_const_buffer0_size = 1104",
    "seed 0: screen->shader_caps[3].max_const_buffers = 1105",
    "seed 0: screen->shader_caps[3].max_temps = 1106",
    "seed 0: screen->shader_caps[3].max_texture_samplers = 1107",
    "seed 0: screen->shader_caps[3].max_sampler_views = 1108",
    "seed 0: screen->shader_caps[3].max_shader_buffers = 1109",
    "seed 0: screen->shader_caps[3].max_shader_images = 1110",
    "seed 0: screen->shader_caps[3].max_hw_atomic_counters = 1111",
    "seed 0: screen->shader_caps[3].max_hw_atomic_counter_buffers = 1112",
    "seed 0: screen->shader_caps[3].supported_irs = 1113",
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
    "seed 0: screen->shader_caps[4].max_instructions = 1129",
    "seed 0: screen->shader_caps[4].max_alu_instructions = 1130",
    "seed 0: screen->shader_caps[4].max_tex_instructions = 1131",
    "seed 0: screen->shader_caps[4].max_tex_indirections = 1132",
    "seed 0: screen->shader_caps[4].max_control_flow_depth = 1133",
    "seed 0: screen->shader_caps[4].max_inputs = 1134",
    "seed 0: screen->shader_caps[4].max_outputs = 1135",
    "seed 0: screen->shader_caps[4].max_const_buffer0_size = 1136",
    "seed 0: screen->shader_caps[4].max_const_buffers = 1137",
    "seed 0: screen->shader_caps[4].max_temps = 1138",
    "seed 0: screen->shader_caps[4].max_texture_samplers = 1139",
    "seed 0: screen->shader_caps[4].max_sampler_views = 1140",
    "seed 0: screen->shader_caps[4].max_shader_buffers = 1141",
    "seed 0: screen->shader_caps[4].max_shader_images = 1142",
    "seed 0: screen->shader_caps[4].max_hw_atomic_counters = 1143",
    "seed 0: screen->shader_caps[4].max_hw_atomic_counter_buffers = 1144",
    "seed 0: screen->shader_caps[4].supported_irs = 1145",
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
    "seed 0: screen->shader_caps[5].max_instructions = 1161",
    "seed 0: screen->shader_caps[5].max_alu_instructions = 1162",
    "seed 0: screen->shader_caps[5].max_tex_instructions = 1163",
    "seed 0: screen->shader_caps[5].max_tex_indirections = 1164",
    "seed 0: screen->shader_caps[5].max_control_flow_depth = 1165",
    "seed 0: screen->shader_caps[5].max_inputs = 1166",
    "seed 0: screen->shader_caps[5].max_outputs = 1167",
    "seed 0: screen->shader_caps[5].max_const_buffer0_size = 1168",
    "seed 0: screen->shader_caps[5].max_const_buffers = 1169",
    "seed 0: screen->shader_caps[5].max_temps = 1170",
    "seed 0: screen->shader_caps[5].max_texture_samplers = 1171",
    "seed 0: screen->shader_caps[5].max_sampler_views = 1172",
    "seed 0: screen->shader_caps[5].max_shader_buffers = 1173",
    "seed 0: screen->shader_caps[5].max_shader_images = 1174",
    "seed 0: screen->shader_caps[5].max_hw_atomic_counters = 1175",
    "seed 0: screen->shader_caps[5].max_hw_atomic_counter_buffers = 1176",
    "seed 0: screen->shader_caps[5].supported_irs = 1177",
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
    "seed 0: screen->shader_caps[6].max_instructions = 1193",
    "seed 0: screen->shader_caps[6].max_alu_instructions = 1194",
    "seed 0: screen->shader_caps[6].max_tex_instructions = 1195",
    "seed 0: screen->shader_caps[6].max_tex_indirections = 1196",
    "seed 0: screen->shader_caps[6].max_control_flow_depth = 1197",
    "seed 0: screen->shader_caps[6].max_inputs = 1198",
    "seed 0: screen->shader_caps[6].max_outputs = 1199",
    "seed 0: screen->shader_caps[6].max_const_buffer0_size = 1200",
    "seed 0: screen->shader_caps[6].max_const_buffers = 1201",
    "seed 0: screen->shader_caps[6].max_temps = 1202",
    "seed 0: screen->shader_caps[6].max_texture_samplers = 1203",
    "seed 0: screen->shader_caps[6].max_sampler_views = 1204",
    "seed 0: screen->shader_caps[6].max_shader_buffers = 1205",
    "seed 0: screen->shader_caps[6].max_shader_images = 1206",
    "seed 0: screen->shader_caps[6].max_hw_atomic_counters = 1207",
    "seed 0: screen->shader_caps[6].max_hw_atomic_counter_buffers = 1208",
    "seed 0: screen->shader_caps[6].supported_irs = 1209",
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
    "seed 0: screen->shader_caps[7].max_instructions = 1225",
    "seed 0: screen->shader_caps[7].max_alu_instructions = 1226",
    "seed 0: screen->shader_caps[7].max_tex_instructions = 1227",
    "seed 0: screen->shader_caps[7].max_tex_indirections = 1228",
    "seed 0: screen->shader_caps[7].max_control_flow_depth = 1229",
    "seed 0: screen->shader_caps[7].max_inputs = 1230",
    "seed 0: screen->shader_caps[7].max_outputs = 1231",
    "seed 0: screen->shader_caps[7].max_const_buffer0_size = 1232",
    "seed 0: screen->shader_caps[7].max_const_buffers = 1233",
    "seed 0: screen->shader_caps[7].max_temps = 1234",
    "seed 0: screen->shader_caps[7].max_texture_samplers = 1235",
    "seed 0: screen->shader_caps[7].max_sampler_views = 1236",
    "seed 0: screen->shader_caps[7].max_shader_buffers = 1237",
    "seed 0: screen->shader_caps[7].max_shader_images = 1238",
    "seed 0: screen->shader_caps[7].max_hw_atomic_counters = 1239",
    "seed 0: screen->shader_caps[7].max_hw_atomic_counter_buffers = 1240",
    "seed 0: screen->shader_caps[7].supported_irs = 1241",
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
    "seed 0: screen->caps.user_vertex_buffers = 1",
    "seed 0: screen->caps.compute = 0",
    "seed 0: screen->caps.start_instance = 0",
    "seed 0: screen->caps.query_timestamp = 1",
    "seed 0: screen->caps.texture_multisample = 1",
    "seed 0: screen->caps.cube_map_array = 0",
    "seed 0: screen->caps.texture_buffer_objects = 0",
    "seed 0: screen->caps.buffer_sampler_view_rgba_only = 1",
    "seed 0: screen->caps.tgsi_texcoord = 1",
    "seed 0: screen->caps.query_pipeline_statistics = 0",
    "seed 0: screen->caps.mixed_framebuffer_sizes = 0",
    "seed 0: screen->caps.vs_layer_viewport = 1",
    "seed 0: screen->caps.texture_gather_sm5 = 1",
    "seed 0: screen->caps.buffer_map_persistent_coherent = 0",
    "seed 0: screen->caps.fake_sw_msaa = 0",
    "seed 0: screen->caps.texture_query_lod = 1",
    "seed 0: screen->caps.sample_shading = 1",
    "seed 0: screen->caps.texture_gather_offsets = 0",
    "seed 0: screen->caps.vs_window_space_position = 0",
    "seed 0: screen->caps.draw_indirect = 1",
    "seed 0: screen->caps.fs_fine_derivative = 1",
    "seed 0: screen->caps.uma = 0",
    "seed 0: screen->caps.conditional_render_inverted = 0",
    "seed 0: screen->caps.sampler_view_target = 1",
    "seed 0: screen->caps.clip_halfz = 1",
    "seed 0: screen->caps.polygon_offset_clamp = 0",
    "seed 0: screen->caps.multisample_z_resolve = 0",
    "seed 0: screen->caps.resource_from_user_memory = 1",
    "seed 0: screen->caps.resource_from_user_memory_compute_only = 1",
    "seed 0: screen->caps.device_reset_status_query = 0",
    "seed 0: screen->caps.texture_float_linear = 0",
    "seed 0: screen->caps.texture_half_float_linear = 1",
    "seed 0: screen->caps.depth_bounds_test = 1",
    "seed 0: screen->caps.native_fp32_depth = 0",
    "seed 0: screen->caps.texture_query_samples = 0",
    "seed 0: screen->caps.force_persample_interp = 1",
    "seed 0: screen->caps.shareable_shaders = 1",
    "seed 0: screen->caps.copy_between_compressed_and_plain_formats = 0",
    "seed 0: screen->caps.clear_scissored = 0",
    "seed 0: screen->caps.clear_masked = 1",
    "seed 0: screen->caps.draw_parameters = 1",
    "seed 0: screen->caps.shader_pack_half_float = 0",
    "seed 0: screen->caps.multi_draw_indirect = 0",
    "seed 0: screen->caps.multi_draw_indirect_params = 1",
    "seed 0: screen->caps.multi_draw_indirect_partial_stride = 1",
    "seed 0: screen->caps.fs_position_is_sysval = 0",
    "seed 0: screen->caps.fs_point_is_sysval = 0",
    "seed 0: screen->caps.fs_face_is_integer_sysval = 1",
    "seed 0: screen->caps.invalidate_buffer = 1",
    "seed 0: screen->caps.generate_mipmap = 0",
    "seed 0: screen->caps.string_marker = 0",
    "seed 0: screen->caps.surface_no_compress = 1",
    "seed 0: screen->caps.surface_reinterpret_blocks = 1",
    "seed 0: screen->caps.compressed_surface_reinterpret_blocks_layered = 0",
    "seed 0: screen->caps.query_buffer_object = 0",
    "seed 0: screen->caps.query_memory_info = 1",
    "seed 0: screen->caps.framebuffer_no_attachment = 1",
    "seed 0: screen->caps.robust_buffer_access_behavior = 0",
    "seed 0: screen->caps.cull_distance = 0",
    "seed 0: screen->caps.shader_group_vote = 1",
    "seed 0: screen->caps.shader_array_components = 1",
    "seed 0: screen->caps.stream_output_interleave_buffers = 0",
    "seed 0: screen->caps.native_fence_fd = 0",
    "seed 0: screen->caps.glsl_tess_levels_as_inputs = 1",
    "seed 0: screen->caps.legacy_math_rules = 1",
    "seed 0: screen->caps.fp16 = 0",
    "seed 0: screen->caps.doubles = 0",
    "seed 0: screen->caps.int64 = 1",
    "seed 0: screen->caps.shader_clock = 1",
    "seed 0: screen->caps.shader_realtime_clock = 0",
    "seed 0: screen->caps.polygon_mode_fill_rectangle = 0",
    "seed 0: screen->caps.shader_ballot = 1",
    "seed 0: screen->caps.tes_layer_viewport = 1",
    "seed 0: screen->caps.can_bind_const_buffer_as_vertex = 0",
    "seed 0: screen->caps.allow_mapped_buffers_during_execution = 0",
    "seed 0: screen->caps.post_depth_coverage = 1",
    "seed 0: screen->caps.bindless_texture = 1",
    "seed 0: screen->caps.nir_samplers_as_deref = 0",
    "seed 0: screen->caps.query_so_overflow = 0",
    "seed 0: screen->caps.memobj = 1",
    "seed 0: screen->caps.load_constbuf = 1",
    "seed 0: screen->caps.tile_raster_order = 0",
    "seed 0: screen->caps.signed_vertex_buffer_offset = 0",
    "seed 0: screen->caps.fence_signal = 1",
    "seed 0: screen->caps.packed_uniforms = 1",
    "seed 0: screen->caps.conservative_raster_post_snap_triangles = 0",
    "seed 0: screen->caps.conservative_raster_post_snap_points_lines = 0",
    "seed 0: screen->caps.conservative_raster_pre_snap_triangles = 1",
    "seed 0: screen->caps.conservative_raster_pre_snap_points_lines = 1",
    "seed 0: screen->caps.conservative_raster_post_depth_coverage = 0",
    "seed 0: screen->caps.conservative_raster_inner_coverage = 0",
    "seed 0: screen->caps.programmable_sample_locations = 1",
    "seed 0: screen->caps.texture_mirror_clamp_to_edge = 1",
    "seed 0: screen->caps.surface_sample_count = 0",
    "seed 0: screen->caps.image_atomic_float_add = 0",
    "seed 0: screen->caps.query_pipeline_statistics_single = 1",
    "seed 0: screen->caps.dest_surface_srgb_control = 1",
    "seed 0: screen->caps.compute_grid_info_last_block = 0",
    "seed 0: screen->caps.compute_shader_derivatives = 0",
    "seed 0: screen->caps.image_load_formatted = 1",
    "seed 0: screen->caps.image_store_formatted = 1",
    "seed 0: screen->caps.throttle = 0",
    "seed 0: screen->caps.cl_gl_sharing = 0",
    "seed 0: screen->caps.prefer_compute_for_multimedia = 1",
    "seed 0: screen->caps.fragment_shader_interlock = 1",
    "seed 0: screen->caps.fbfetch_coherent = 0",
    "seed 0: screen->caps.atomic_float_minmax = 0",
    "seed 0: screen->caps.fragment_shader_texture_lod = 1",
    "seed 0: screen->caps.fragment_shader_derivatives = 1",
    "seed 0: screen->caps.fragment_shader_depth = 0",
    "seed 0: screen->caps.texture_shadow_lod = 0",
    "seed 0: screen->caps.shader_samples_identical = 1",
    "seed 0: screen->caps.image_atomic_inc_wrap = 1",
    "seed 0: screen->caps.prefer_imm_arrays_as_constbuf = 0",
    "seed 0: screen->caps.gl_spirv = 0",
    "seed 0: screen->caps.gl_spirv_variable_pointers = 1",
    "seed 0: screen->caps.demote_to_helper_invocation = 1",
    "seed 0: screen->caps.tgsi_tg4_component_in_swizzle = 0",
    "seed 0: screen->caps.flatshade = 0",
    "seed 0: screen->caps.alpha_test = 1",
    "seed 0: screen->caps.two_sided_color = 1",
    "seed 0: screen->caps.opencl_integer_functions = 0",
    "seed 0: screen->caps.integer_multiply_32x16 = 0",
    "seed 0: screen->caps.frontend_noop = 1",
    "seed 0: screen->caps.nir_images_as_deref = 1",
    "seed 0: screen->caps.packed_stream_output = 0",
    "seed 0: screen->caps.viewport_transform_lowered = 0",
    "seed 0: screen->caps.psiz_clamped = 1",
    "seed 0: screen->caps.viewport_swizzle = 1",
    "seed 0: screen->caps.system_svm = 0",
    "seed 0: screen->caps.viewport_mask = 0",
    "seed 0: screen->caps.alpha_to_coverage_dither_control = 1",
    "seed 0: screen->caps.map_unsynchronized_thread_safe = 1",
    "seed 0: screen->caps.nir_atomics_as_deref = 0",
    "seed 0: screen->caps.no_clip_on_copy_tex = 0",
    "seed 0: screen->caps.shader_atomic_int64 = 1",
    "seed 0: screen->caps.device_protected_surface = 1",
    "seed 0: screen->caps.prefer_real_buffer_in_constbuf0 = 0",
    "seed 0: screen->caps.gl_clamp = 0",
    "seed 0: screen->caps.texrect = 1",
    "seed 0: screen->caps.sampler_reduction_minmax = 1",
    "seed 0: screen->caps.sampler_reduction_minmax_arb = 0",
    "seed 0: screen->caps.allow_dynamic_vao_fastpath = 0",
    "seed 0: screen->caps.emulate_nonfixed_primitive_restart = 1",
    "seed 0: screen->caps.prefer_back_buffer_reuse = 1",
    "seed 0: screen->caps.draw_vertex_state = 0",
    "seed 0: screen->caps.prefer_pot_aligned_varyings = 0",
    "seed 0: screen->caps.sparse_texture_full_array_cube_mipmaps = 1",
    "seed 0: screen->caps.query_sparse_texture_residency = 1",
    "seed 0: screen->caps.clamp_sparse_texture_lod = 0",
    "seed 0: screen->caps.allow_draw_out_of_order = 0",
    "seed 0: screen->caps.hardware_gl_select = 1",
    "seed 0: screen->caps.dithering = 1",
    "seed 0: screen->caps.fbfetch_zs = 0",
    "seed 0: screen->caps.timeline_semaphore_import = 0",
    "seed 0: screen->caps.device_protected_context = 1",
    "seed 0: screen->caps.allow_glthread_buffer_subdata_opt = 1",
    "seed 0: screen->caps.null_textures = 0",
    "seed 0: screen->caps.astc_void_extents_need_denorm_flush = 0",
    "seed 0: screen->caps.validate_all_dirty_states = 1",
    "seed 0: screen->caps.has_const_bw = 1",
    "seed 0: screen->caps.performance_monitor = 0",
    "seed 0: screen->caps.texture_sampler_independent = 0",
    "seed 0: screen->caps.astc_decode_mode = 1",
    "seed 0: screen->caps.shader_subgroup_quad_all_stages = 1",
    "seed 0: screen->caps.call_finalize_nir_in_linker = 0",
    "seed 0: screen->caps.mesh_shader = 0",
    "seed 0: screen->caps.representative_fragment_test = 1",
    "seed 0: screen->caps.prefer_persp = 1",
    "seed 0: screen->caps.blit_3d = 0",
    "seed 0: screen->caps.glsl_bindless_handles_are_32bit = 0",
    "seed 0: screen->caps.polygon_stipple = 1",
    "seed 0: screen->caps.disable_custom_border_color_caching = 1",
    "seed 0: screen->caps.needs_split_planar_samplers = 0",
    "seed 0: screen->caps.accelerated = 1465",
    "seed 0: screen->caps.min_texel_offset = 1466",
    "seed 0: screen->caps.max_texel_offset = 1467",
    "seed 0: screen->caps.min_texture_gather_offset = 1468",
    "seed 0: screen->caps.max_texture_gather_offset = 1469",
    "seed 0: screen->caps.max_dual_source_render_targets = 1470",
    "seed 0: screen->caps.max_render_targets = 1471",
    "seed 0: screen->caps.max_texture_2d_size = 1472",
    "seed 0: screen->caps.max_texture_3d_levels = 1473",
    "seed 0: screen->caps.max_texture_cube_levels = 1474",
    "seed 0: screen->caps.max_stream_output_buffers = 1475",
    "seed 0: screen->caps.max_texture_array_layers = 1476",
    "seed 0: screen->caps.max_stream_output_separate_components = 1477",
    "seed 0: screen->caps.max_stream_output_interleaved_components = 1478",
    "seed 0: screen->caps.glsl_feature_level = 1479",
    "seed 0: screen->caps.glsl_feature_level_compatibility = 1480",
    "seed 0: screen->caps.essl_feature_level = 1481",
    "seed 0: screen->caps.constant_buffer_offset_alignment = 1482",
    "seed 0: screen->caps.timer_resolution = 1483",
    "seed 0: screen->caps.min_map_buffer_alignment = 1484",
    "seed 0: screen->caps.texture_buffer_offset_alignment = 1485",
    "seed 0: screen->caps.linear_image_pitch_alignment = 1486",
    "seed 0: screen->caps.linear_image_base_address_alignment = 1487",
    "seed 0: screen->caps.texture_transfer_modes = 1488",
    "seed 0: screen->caps.texture_border_color_quirk = 1489",
    "seed 0: screen->caps.max_texel_buffer_elements = 1490",
    "seed 0: screen->caps.max_viewports = 1491",
    "seed 0: screen->caps.max_geometry_output_vertices = 1492",
    "seed 0: screen->caps.max_geometry_total_output_components = 1493",
    "seed 0: screen->caps.max_texture_gather_components = 1494",
    "seed 0: screen->caps.max_vertex_streams = 1495",
    "seed 0: screen->caps.vendor_id = 1496",
    "seed 0: screen->caps.device_id = 1497",
    "seed 0: screen->caps.video_memory = 1498",
    "seed 0: screen->caps.max_vertex_attrib_stride = 1499",
    "seed 0: screen->caps.max_shader_patch_varyings = 1500",
    "seed 0: screen->caps.shader_buffer_offset_alignment = 1501",
    "seed 0: screen->caps.pci_group = 1502",
    "seed 0: screen->caps.pci_bus = 1503",
    "seed 0: screen->caps.pci_device = 1504",
    "seed 0: screen->caps.pci_function = 1505",
    "seed 0: screen->caps.max_window_rectangles = 1506",
    "seed 0: screen->caps.viewport_subpixel_bits = 1507",
    "seed 0: screen->caps.rasterizer_subpixel_bits = 1508",
    "seed 0: screen->caps.mixed_color_depth_bits = 1509",
    "seed 0: screen->caps.fbfetch = 1510",
    "seed 0: screen->caps.blend_equation_advanced = 1511",
    "seed 0: screen->caps.sparse_buffer_page_size = 1512",
    "seed 0: screen->caps.max_combined_shader_output_resources = 1513",
    "seed 0: screen->caps.framebuffer_msaa_constraints = 1514",
    "seed 0: screen->caps.context_priority_mask = 1515",
    "seed 0: screen->caps.constbuf0_flags = 1516",
    "seed 0: screen->caps.max_conservative_raster_subpixel_precision_bias = 1517",
    "seed 0: screen->caps.max_gs_invocations = 1518",
    "seed 0: screen->caps.max_shader_buffer_size = 1519",
    "seed 0: screen->caps.max_combined_shader_buffers = 1520",
    "seed 0: screen->caps.max_combined_image_uniforms = 1521",
    "seed 0: screen->caps.max_combined_hw_atomic_counters = 1522",
    "seed 0: screen->caps.max_combined_hw_atomic_counter_buffers = 1523",
    "seed 0: screen->caps.max_texture_upload_memory_budget = 1524",
    "seed 0: screen->caps.max_vertex_element_src_offset = 1525",
    "seed 0: screen->caps.max_varyings = 1526",
    "seed 0: screen->caps.ignored_output_varyings[0] = 1527",
    "seed 0: screen->caps.ignored_output_varyings[1] = 1528",
    "seed 0: screen->caps.ignored_output_varyings[2] = 1529",
    "seed 0: screen->caps.ignored_output_varyings[3] = 1530",
    "seed 0: screen->caps.ignored_output_varyings[4] = 1531",
    "seed 0: screen->caps.ignored_output_varyings[5] = 1532",
    "seed 0: screen->caps.ignored_output_varyings[6] = 1533",
    "seed 0: screen->caps.ignored_output_varyings[7] = 1534",
    "seed 0: screen->caps.dmabuf = 1535",
    "seed 0: screen->caps.clip_planes = 1536",
    "seed 0: screen->caps.max_vertex_buffers = 1537",
    "seed 0: screen->caps.gl_begin_end_buffer_size = 1538",
    "seed 0: screen->caps.glsl_zero_init = 1539",
    "seed 0: screen->caps.max_texture_mb = 1540",
    "seed 0: screen->caps.supported_prim_modes = 1541",
    "seed 0: screen->caps.supported_prim_modes_with_restart = 1542",
    "seed 0: screen->caps.max_sparse_texture_size = 1543",
    "seed 0: screen->caps.max_sparse_3d_texture_size = 1544",
    "seed 0: screen->caps.max_sparse_array_texture_layers = 1545",
    "seed 0: screen->caps.max_constant_buffer_size = 1546",
    "seed 0: screen->caps.query_timestamp_bits = 1547",
    "seed 0: screen->caps.shader_subgroup_size = 1548",
    "seed 0: screen->caps.shader_subgroup_supported_stages = 1549",
    "seed 0: screen->caps.shader_subgroup_supported_features = 1550",
    "seed 0: screen->caps.shader_pixel_local_storage_size = 1551",
    "seed 0: screen->caps.shader_pixel_local_storage_fast_size = 1552",
    "seed 0: screen->caps.multiview = 1553",
    "seed 0: screen->caps.max_label_length = 1554",
    "seed 0: screen->caps.max_timeline_semaphore_difference = 1555",
    "seed 0: screen->caps.map_client_pointer = 1556",
    "seed 0: screen->caps.min_vma = 1557",
    "seed 0: screen->caps.max_vma = 1558",
    "seed 0: screen->caps.hw_clear_buffer_sizes = 1559",
    "seed 0: screen->caps.device_type = 1560",
    "seed 0: screen->caps.vertex_input_alignment = 1561",
    "seed 0: screen->caps.endianness = 1562",
    "seed 0: screen->caps.point_size_fixed = 1563",
    "seed 0: screen->caps.min_line_width = 1564.25f",
    "seed 0: screen->caps.min_line_width_aa = 1565.25f",
    "seed 0: screen->caps.max_line_width = 1566.25f",
    "seed 0: screen->caps.max_line_width_aa = 1567.25f",
    "seed 0: screen->caps.line_width_granularity = 1568.25f",
    "seed 0: screen->caps.min_point_size = 1569.25f",
    "seed 0: screen->caps.min_point_size_aa = 1570.25f",
    "seed 0: screen->caps.max_point_size = 1571.25f",
    "seed 0: screen->caps.max_point_size_aa = 1572.25f",
    "seed 0: screen->caps.point_size_granularity = 1573.25f",
    "seed 0: screen->caps.max_texture_anisotropy = 1574.25f",
    "seed 0: screen->caps.max_texture_lod_bias = 1575.25f",
    "seed 0: screen->caps.min_conservative_raster_dilate = 1576.25f",
    "seed 0: screen->caps.max_conservative_raster_dilate = 1577.25f",
    "seed 0: screen->caps.conservative_raster_dilate_granularity = 1578.25f",
    "seed 0: screen->caps.mesh.max_task_work_group_total_count = 1579",
    "seed 0: screen->caps.mesh.max_mesh_work_group_total_count = 1580",
    "seed 0: screen->caps.mesh.max_mesh_work_group_invocations = 1581",
    "seed 0: screen->caps.mesh.max_task_work_group_invocations = 1582",
    "seed 0: screen->caps.mesh.max_task_payload_size = 1583",
    "seed 0: screen->caps.mesh.max_task_shared_memory_size = 1584",
    "seed 0: screen->caps.mesh.max_mesh_shared_memory_size = 1585",
    "seed 0: screen->caps.mesh.max_task_payload_and_shared_memory_size = 1586",
    "seed 0: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 1587",
    "seed 0: screen->caps.mesh.max_mesh_output_memory_size = 1588",
    "seed 0: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 1589",
    "seed 0: screen->caps.mesh.max_mesh_output_vertices = 1590",
    "seed 0: screen->caps.mesh.max_mesh_output_primitives = 1591",
    "seed 0: screen->caps.mesh.max_mesh_output_components = 1592",
    "seed 0: screen->caps.mesh.max_mesh_output_layers = 1593",
    "seed 0: screen->caps.mesh.max_mesh_multiview_view_count = 1594",
    "seed 0: screen->caps.mesh.mesh_output_per_vertex_granularity = 1595",
    "seed 0: screen->caps.mesh.mesh_output_per_primitive_granularity = 1596",
    "seed 0: screen->caps.mesh.max_preferred_task_work_group_invocations = 1597",
    "seed 0: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 1598",
    "seed 0: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 1",
    "seed 0: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 0",
    "seed 0: screen->caps.mesh.mesh_prefers_compact_vertex_output = 0",
    "seed 0: screen->caps.mesh.mesh_prefers_compact_primitive_output = 1",
    "seed 0: screen->caps.mesh.max_task_work_group_count[0] = 1603",
    "seed 0: screen->caps.mesh.max_task_work_group_count[1] = 1604",
    "seed 0: screen->caps.mesh.max_task_work_group_count[2] = 1605",
    "seed 0: screen->caps.mesh.max_mesh_work_group_count[0] = 1606",
    "seed 0: screen->caps.mesh.max_mesh_work_group_count[1] = 1607",
    "seed 0: screen->caps.mesh.max_mesh_work_group_count[2] = 1608",
    "seed 0: screen->caps.mesh.max_task_work_group_size[0] = 1609",
    "seed 0: screen->caps.mesh.max_task_work_group_size[1] = 1610",
    "seed 0: screen->caps.mesh.max_task_work_group_size[2] = 1611",
    "seed 0: screen->caps.mesh.max_mesh_work_group_size[0] = 1612",
    "seed 0: screen->caps.mesh.max_mesh_work_group_size[1] = 1613",
    "seed 0: screen->caps.mesh.max_mesh_work_group_size[2] = 1614",
    "seed 0: screen->caps.mesh.pipeline_statistic_queries = 1",
    "seed 0: screen->compute_caps.address_bits = 1616",
    "seed 0: screen->compute_caps.grid_dimension = 1617",
    "seed 0: screen->compute_caps.max_grid_size[0] = 1618",
    "seed 0: screen->compute_caps.max_grid_size[1] = 1619",
    "seed 0: screen->compute_caps.max_grid_size[2] = 1620",
    "seed 0: screen->compute_caps.max_block_size[0] = 1621",
    "seed 0: screen->compute_caps.max_block_size[1] = 1622",
    "seed 0: screen->compute_caps.max_block_size[2] = 1623",
    "seed 0: screen->compute_caps.max_threads_per_block = 1624",
    "seed 0: screen->compute_caps.max_local_size = 1625",
    "seed 0: screen->compute_caps.max_clock_frequency = 1626",
    "seed 0: screen->compute_caps.max_compute_units = 1627",
    "seed 0: screen->compute_caps.max_subgroups = 1628",
    "seed 0: screen->compute_caps.subgroup_sizes = 1629",
    "seed 0: screen->compute_caps.max_variable_threads_per_block = 1630",
    "seed 0: screen->compute_caps.max_mem_alloc_size = 1631",
    "seed 0: screen->compute_caps.max_global_size = 1632",
    "seed 1: screen->shader_caps[0].max_instructions = 1003",
    "seed 1: screen->shader_caps[0].max_alu_instructions = 1004",
    "seed 1: screen->shader_caps[0].max_tex_instructions = 1005",
    "seed 1: screen->shader_caps[0].max_tex_indirections = 1006",
    "seed 1: screen->shader_caps[0].max_control_flow_depth = 1007",
    "seed 1: screen->shader_caps[0].max_inputs = 1008",
    "seed 1: screen->shader_caps[0].max_outputs = 1009",
    "seed 1: screen->shader_caps[0].max_const_buffer0_size = 1010",
    "seed 1: screen->shader_caps[0].max_const_buffers = 1011",
    "seed 1: screen->shader_caps[0].max_temps = 1012",
    "seed 1: screen->shader_caps[0].max_texture_samplers = 1013",
    "seed 1: screen->shader_caps[0].max_sampler_views = 1014",
    "seed 1: screen->shader_caps[0].max_shader_buffers = 1015",
    "seed 1: screen->shader_caps[0].max_shader_images = 1016",
    "seed 1: screen->shader_caps[0].max_hw_atomic_counters = 1017",
    "seed 1: screen->shader_caps[0].max_hw_atomic_counter_buffers = 1018",
    "seed 1: screen->shader_caps[0].supported_irs = 1019",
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
    "seed 1: screen->shader_caps[1].max_instructions = 1035",
    "seed 1: screen->shader_caps[1].max_alu_instructions = 1036",
    "seed 1: screen->shader_caps[1].max_tex_instructions = 1037",
    "seed 1: screen->shader_caps[1].max_tex_indirections = 1038",
    "seed 1: screen->shader_caps[1].max_control_flow_depth = 1039",
    "seed 1: screen->shader_caps[1].max_inputs = 1040",
    "seed 1: screen->shader_caps[1].max_outputs = 1041",
    "seed 1: screen->shader_caps[1].max_const_buffer0_size = 1042",
    "seed 1: screen->shader_caps[1].max_const_buffers = 1043",
    "seed 1: screen->shader_caps[1].max_temps = 1044",
    "seed 1: screen->shader_caps[1].max_texture_samplers = 1045",
    "seed 1: screen->shader_caps[1].max_sampler_views = 1046",
    "seed 1: screen->shader_caps[1].max_shader_buffers = 1047",
    "seed 1: screen->shader_caps[1].max_shader_images = 1048",
    "seed 1: screen->shader_caps[1].max_hw_atomic_counters = 1049",
    "seed 1: screen->shader_caps[1].max_hw_atomic_counter_buffers = 1050",
    "seed 1: screen->shader_caps[1].supported_irs = 1051",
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
    "seed 1: screen->shader_caps[2].max_instructions = 1067",
    "seed 1: screen->shader_caps[2].max_alu_instructions = 1068",
    "seed 1: screen->shader_caps[2].max_tex_instructions = 1069",
    "seed 1: screen->shader_caps[2].max_tex_indirections = 1070",
    "seed 1: screen->shader_caps[2].max_control_flow_depth = 1071",
    "seed 1: screen->shader_caps[2].max_inputs = 1072",
    "seed 1: screen->shader_caps[2].max_outputs = 1073",
    "seed 1: screen->shader_caps[2].max_const_buffer0_size = 1074",
    "seed 1: screen->shader_caps[2].max_const_buffers = 1075",
    "seed 1: screen->shader_caps[2].max_temps = 1076",
    "seed 1: screen->shader_caps[2].max_texture_samplers = 1077",
    "seed 1: screen->shader_caps[2].max_sampler_views = 1078",
    "seed 1: screen->shader_caps[2].max_shader_buffers = 1079",
    "seed 1: screen->shader_caps[2].max_shader_images = 1080",
    "seed 1: screen->shader_caps[2].max_hw_atomic_counters = 1081",
    "seed 1: screen->shader_caps[2].max_hw_atomic_counter_buffers = 1082",
    "seed 1: screen->shader_caps[2].supported_irs = 1083",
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
    "seed 1: screen->shader_caps[3].max_instructions = 1099",
    "seed 1: screen->shader_caps[3].max_alu_instructions = 1100",
    "seed 1: screen->shader_caps[3].max_tex_instructions = 1101",
    "seed 1: screen->shader_caps[3].max_tex_indirections = 1102",
    "seed 1: screen->shader_caps[3].max_control_flow_depth = 1103",
    "seed 1: screen->shader_caps[3].max_inputs = 1104",
    "seed 1: screen->shader_caps[3].max_outputs = 1105",
    "seed 1: screen->shader_caps[3].max_const_buffer0_size = 1106",
    "seed 1: screen->shader_caps[3].max_const_buffers = 1107",
    "seed 1: screen->shader_caps[3].max_temps = 1108",
    "seed 1: screen->shader_caps[3].max_texture_samplers = 1109",
    "seed 1: screen->shader_caps[3].max_sampler_views = 1110",
    "seed 1: screen->shader_caps[3].max_shader_buffers = 1111",
    "seed 1: screen->shader_caps[3].max_shader_images = 1112",
    "seed 1: screen->shader_caps[3].max_hw_atomic_counters = 1113",
    "seed 1: screen->shader_caps[3].max_hw_atomic_counter_buffers = 1114",
    "seed 1: screen->shader_caps[3].supported_irs = 1115",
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
    "seed 1: screen->shader_caps[4].max_instructions = 1131",
    "seed 1: screen->shader_caps[4].max_alu_instructions = 1132",
    "seed 1: screen->shader_caps[4].max_tex_instructions = 1133",
    "seed 1: screen->shader_caps[4].max_tex_indirections = 1134",
    "seed 1: screen->shader_caps[4].max_control_flow_depth = 1135",
    "seed 1: screen->shader_caps[4].max_inputs = 1136",
    "seed 1: screen->shader_caps[4].max_outputs = 1137",
    "seed 1: screen->shader_caps[4].max_const_buffer0_size = 1138",
    "seed 1: screen->shader_caps[4].max_const_buffers = 1139",
    "seed 1: screen->shader_caps[4].max_temps = 1140",
    "seed 1: screen->shader_caps[4].max_texture_samplers = 1141",
    "seed 1: screen->shader_caps[4].max_sampler_views = 1142",
    "seed 1: screen->shader_caps[4].max_shader_buffers = 1143",
    "seed 1: screen->shader_caps[4].max_shader_images = 1144",
    "seed 1: screen->shader_caps[4].max_hw_atomic_counters = 1145",
    "seed 1: screen->shader_caps[4].max_hw_atomic_counter_buffers = 1146",
    "seed 1: screen->shader_caps[4].supported_irs = 1147",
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
    "seed 1: screen->shader_caps[5].max_instructions = 1163",
    "seed 1: screen->shader_caps[5].max_alu_instructions = 1164",
    "seed 1: screen->shader_caps[5].max_tex_instructions = 1165",
    "seed 1: screen->shader_caps[5].max_tex_indirections = 1166",
    "seed 1: screen->shader_caps[5].max_control_flow_depth = 1167",
    "seed 1: screen->shader_caps[5].max_inputs = 1168",
    "seed 1: screen->shader_caps[5].max_outputs = 1169",
    "seed 1: screen->shader_caps[5].max_const_buffer0_size = 1170",
    "seed 1: screen->shader_caps[5].max_const_buffers = 1171",
    "seed 1: screen->shader_caps[5].max_temps = 1172",
    "seed 1: screen->shader_caps[5].max_texture_samplers = 1173",
    "seed 1: screen->shader_caps[5].max_sampler_views = 1174",
    "seed 1: screen->shader_caps[5].max_shader_buffers = 1175",
    "seed 1: screen->shader_caps[5].max_shader_images = 1176",
    "seed 1: screen->shader_caps[5].max_hw_atomic_counters = 1177",
    "seed 1: screen->shader_caps[5].max_hw_atomic_counter_buffers = 1178",
    "seed 1: screen->shader_caps[5].supported_irs = 1179",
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
    "seed 1: screen->shader_caps[6].max_instructions = 1195",
    "seed 1: screen->shader_caps[6].max_alu_instructions = 1196",
    "seed 1: screen->shader_caps[6].max_tex_instructions = 1197",
    "seed 1: screen->shader_caps[6].max_tex_indirections = 1198",
    "seed 1: screen->shader_caps[6].max_control_flow_depth = 1199",
    "seed 1: screen->shader_caps[6].max_inputs = 1200",
    "seed 1: screen->shader_caps[6].max_outputs = 1201",
    "seed 1: screen->shader_caps[6].max_const_buffer0_size = 1202",
    "seed 1: screen->shader_caps[6].max_const_buffers = 1203",
    "seed 1: screen->shader_caps[6].max_temps = 1204",
    "seed 1: screen->shader_caps[6].max_texture_samplers = 1205",
    "seed 1: screen->shader_caps[6].max_sampler_views = 1206",
    "seed 1: screen->shader_caps[6].max_shader_buffers = 1207",
    "seed 1: screen->shader_caps[6].max_shader_images = 1208",
    "seed 1: screen->shader_caps[6].max_hw_atomic_counters = 1209",
    "seed 1: screen->shader_caps[6].max_hw_atomic_counter_buffers = 1210",
    "seed 1: screen->shader_caps[6].supported_irs = 1211",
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
    "seed 1: screen->shader_caps[7].max_instructions = 1227",
    "seed 1: screen->shader_caps[7].max_alu_instructions = 1228",
    "seed 1: screen->shader_caps[7].max_tex_instructions = 1229",
    "seed 1: screen->shader_caps[7].max_tex_indirections = 1230",
    "seed 1: screen->shader_caps[7].max_control_flow_depth = 1231",
    "seed 1: screen->shader_caps[7].max_inputs = 1232",
    "seed 1: screen->shader_caps[7].max_outputs = 1233",
    "seed 1: screen->shader_caps[7].max_const_buffer0_size = 1234",
    "seed 1: screen->shader_caps[7].max_const_buffers = 1235",
    "seed 1: screen->shader_caps[7].max_temps = 1236",
    "seed 1: screen->shader_caps[7].max_texture_samplers = 1237",
    "seed 1: screen->shader_caps[7].max_sampler_views = 1238",
    "seed 1: screen->shader_caps[7].max_shader_buffers = 1239",
    "seed 1: screen->shader_caps[7].max_shader_images = 1240",
    "seed 1: screen->shader_caps[7].max_hw_atomic_counters = 1241",
    "seed 1: screen->shader_caps[7].max_hw_atomic_counter_buffers = 1242",
    "seed 1: screen->shader_caps[7].supported_irs = 1243",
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
    "seed 1: screen->caps.user_vertex_buffers = 0",
    "seed 1: screen->caps.compute = 1",
    "seed 1: screen->caps.start_instance = 1",
    "seed 1: screen->caps.query_timestamp = 0",
    "seed 1: screen->caps.texture_multisample = 0",
    "seed 1: screen->caps.cube_map_array = 1",
    "seed 1: screen->caps.texture_buffer_objects = 1",
    "seed 1: screen->caps.buffer_sampler_view_rgba_only = 0",
    "seed 1: screen->caps.tgsi_texcoord = 0",
    "seed 1: screen->caps.query_pipeline_statistics = 1",
    "seed 1: screen->caps.mixed_framebuffer_sizes = 1",
    "seed 1: screen->caps.vs_layer_viewport = 0",
    "seed 1: screen->caps.texture_gather_sm5 = 0",
    "seed 1: screen->caps.buffer_map_persistent_coherent = 1",
    "seed 1: screen->caps.fake_sw_msaa = 1",
    "seed 1: screen->caps.texture_query_lod = 0",
    "seed 1: screen->caps.sample_shading = 0",
    "seed 1: screen->caps.texture_gather_offsets = 1",
    "seed 1: screen->caps.vs_window_space_position = 1",
    "seed 1: screen->caps.draw_indirect = 0",
    "seed 1: screen->caps.fs_fine_derivative = 0",
    "seed 1: screen->caps.uma = 1",
    "seed 1: screen->caps.conditional_render_inverted = 1",
    "seed 1: screen->caps.sampler_view_target = 0",
    "seed 1: screen->caps.clip_halfz = 0",
    "seed 1: screen->caps.polygon_offset_clamp = 1",
    "seed 1: screen->caps.multisample_z_resolve = 1",
    "seed 1: screen->caps.resource_from_user_memory = 0",
    "seed 1: screen->caps.resource_from_user_memory_compute_only = 0",
    "seed 1: screen->caps.device_reset_status_query = 1",
    "seed 1: screen->caps.texture_float_linear = 1",
    "seed 1: screen->caps.texture_half_float_linear = 0",
    "seed 1: screen->caps.depth_bounds_test = 0",
    "seed 1: screen->caps.native_fp32_depth = 1",
    "seed 1: screen->caps.texture_query_samples = 1",
    "seed 1: screen->caps.force_persample_interp = 0",
    "seed 1: screen->caps.shareable_shaders = 0",
    "seed 1: screen->caps.copy_between_compressed_and_plain_formats = 1",
    "seed 1: screen->caps.clear_scissored = 1",
    "seed 1: screen->caps.clear_masked = 0",
    "seed 1: screen->caps.draw_parameters = 0",
    "seed 1: screen->caps.shader_pack_half_float = 1",
    "seed 1: screen->caps.multi_draw_indirect = 1",
    "seed 1: screen->caps.multi_draw_indirect_params = 0",
    "seed 1: screen->caps.multi_draw_indirect_partial_stride = 0",
    "seed 1: screen->caps.fs_position_is_sysval = 1",
    "seed 1: screen->caps.fs_point_is_sysval = 1",
    "seed 1: screen->caps.fs_face_is_integer_sysval = 0",
    "seed 1: screen->caps.invalidate_buffer = 0",
    "seed 1: screen->caps.generate_mipmap = 1",
    "seed 1: screen->caps.string_marker = 1",
    "seed 1: screen->caps.surface_no_compress = 0",
    "seed 1: screen->caps.surface_reinterpret_blocks = 0",
    "seed 1: screen->caps.compressed_surface_reinterpret_blocks_layered = 1",
    "seed 1: screen->caps.query_buffer_object = 1",
    "seed 1: screen->caps.query_memory_info = 0",
    "seed 1: screen->caps.framebuffer_no_attachment = 0",
    "seed 1: screen->caps.robust_buffer_access_behavior = 1",
    "seed 1: screen->caps.cull_distance = 1",
    "seed 1: screen->caps.shader_group_vote = 0",
    "seed 1: screen->caps.shader_array_components = 0",
    "seed 1: screen->caps.stream_output_interleave_buffers = 1",
    "seed 1: screen->caps.native_fence_fd = 1",
    "seed 1: screen->caps.glsl_tess_levels_as_inputs = 0",
    "seed 1: screen->caps.legacy_math_rules = 0",
    "seed 1: screen->caps.fp16 = 1",
    "seed 1: screen->caps.doubles = 1",
    "seed 1: screen->caps.int64 = 0",
    "seed 1: screen->caps.shader_clock = 0",
    "seed 1: screen->caps.shader_realtime_clock = 1",
    "seed 1: screen->caps.polygon_mode_fill_rectangle = 1",
    "seed 1: screen->caps.shader_ballot = 0",
    "seed 1: screen->caps.tes_layer_viewport = 0",
    "seed 1: screen->caps.can_bind_const_buffer_as_vertex = 1",
    "seed 1: screen->caps.allow_mapped_buffers_during_execution = 1",
    "seed 1: screen->caps.post_depth_coverage = 0",
    "seed 1: screen->caps.bindless_texture = 0",
    "seed 1: screen->caps.nir_samplers_as_deref = 1",
    "seed 1: screen->caps.query_so_overflow = 1",
    "seed 1: screen->caps.memobj = 0",
    "seed 1: screen->caps.load_constbuf = 0",
    "seed 1: screen->caps.tile_raster_order = 1",
    "seed 1: screen->caps.signed_vertex_buffer_offset = 1",
    "seed 1: screen->caps.fence_signal = 0",
    "seed 1: screen->caps.packed_uniforms = 0",
    "seed 1: screen->caps.conservative_raster_post_snap_triangles = 1",
    "seed 1: screen->caps.conservative_raster_post_snap_points_lines = 1",
    "seed 1: screen->caps.conservative_raster_pre_snap_triangles = 0",
    "seed 1: screen->caps.conservative_raster_pre_snap_points_lines = 0",
    "seed 1: screen->caps.conservative_raster_post_depth_coverage = 1",
    "seed 1: screen->caps.conservative_raster_inner_coverage = 1",
    "seed 1: screen->caps.programmable_sample_locations = 0",
    "seed 1: screen->caps.texture_mirror_clamp_to_edge = 0",
    "seed 1: screen->caps.surface_sample_count = 1",
    "seed 1: screen->caps.image_atomic_float_add = 1",
    "seed 1: screen->caps.query_pipeline_statistics_single = 0",
    "seed 1: screen->caps.dest_surface_srgb_control = 0",
    "seed 1: screen->caps.compute_grid_info_last_block = 1",
    "seed 1: screen->caps.compute_shader_derivatives = 1",
    "seed 1: screen->caps.image_load_formatted = 0",
    "seed 1: screen->caps.image_store_formatted = 0",
    "seed 1: screen->caps.throttle = 1",
    "seed 1: screen->caps.cl_gl_sharing = 1",
    "seed 1: screen->caps.prefer_compute_for_multimedia = 0",
    "seed 1: screen->caps.fragment_shader_interlock = 0",
    "seed 1: screen->caps.fbfetch_coherent = 1",
    "seed 1: screen->caps.atomic_float_minmax = 1",
    "seed 1: screen->caps.fragment_shader_texture_lod = 0",
    "seed 1: screen->caps.fragment_shader_derivatives = 0",
    "seed 1: screen->caps.fragment_shader_depth = 1",
    "seed 1: screen->caps.texture_shadow_lod = 1",
    "seed 1: screen->caps.shader_samples_identical = 0",
    "seed 1: screen->caps.image_atomic_inc_wrap = 0",
    "seed 1: screen->caps.prefer_imm_arrays_as_constbuf = 1",
    "seed 1: screen->caps.gl_spirv = 1",
    "seed 1: screen->caps.gl_spirv_variable_pointers = 0",
    "seed 1: screen->caps.demote_to_helper_invocation = 0",
    "seed 1: screen->caps.tgsi_tg4_component_in_swizzle = 1",
    "seed 1: screen->caps.flatshade = 1",
    "seed 1: screen->caps.alpha_test = 0",
    "seed 1: screen->caps.two_sided_color = 0",
    "seed 1: screen->caps.opencl_integer_functions = 1",
    "seed 1: screen->caps.integer_multiply_32x16 = 1",
    "seed 1: screen->caps.frontend_noop = 0",
    "seed 1: screen->caps.nir_images_as_deref = 0",
    "seed 1: screen->caps.packed_stream_output = 1",
    "seed 1: screen->caps.viewport_transform_lowered = 1",
    "seed 1: screen->caps.psiz_clamped = 0",
    "seed 1: screen->caps.viewport_swizzle = 0",
    "seed 1: screen->caps.system_svm = 1",
    "seed 1: screen->caps.viewport_mask = 1",
    "seed 1: screen->caps.alpha_to_coverage_dither_control = 0",
    "seed 1: screen->caps.map_unsynchronized_thread_safe = 0",
    "seed 1: screen->caps.nir_atomics_as_deref = 1",
    "seed 1: screen->caps.no_clip_on_copy_tex = 1",
    "seed 1: screen->caps.shader_atomic_int64 = 0",
    "seed 1: screen->caps.device_protected_surface = 0",
    "seed 1: screen->caps.prefer_real_buffer_in_constbuf0 = 1",
    "seed 1: screen->caps.gl_clamp = 1",
    "seed 1: screen->caps.texrect = 0",
    "seed 1: screen->caps.sampler_reduction_minmax = 0",
    "seed 1: screen->caps.sampler_reduction_minmax_arb = 1",
    "seed 1: screen->caps.allow_dynamic_vao_fastpath = 1",
    "seed 1: screen->caps.emulate_nonfixed_primitive_restart = 0",
    "seed 1: screen->caps.prefer_back_buffer_reuse = 0",
    "seed 1: screen->caps.draw_vertex_state = 1",
    "seed 1: screen->caps.prefer_pot_aligned_varyings = 1",
    "seed 1: screen->caps.sparse_texture_full_array_cube_mipmaps = 0",
    "seed 1: screen->caps.query_sparse_texture_residency = 0",
    "seed 1: screen->caps.clamp_sparse_texture_lod = 1",
    "seed 1: screen->caps.allow_draw_out_of_order = 1",
    "seed 1: screen->caps.hardware_gl_select = 0",
    "seed 1: screen->caps.dithering = 0",
    "seed 1: screen->caps.fbfetch_zs = 1",
    "seed 1: screen->caps.timeline_semaphore_import = 1",
    "seed 1: screen->caps.device_protected_context = 0",
    "seed 1: screen->caps.allow_glthread_buffer_subdata_opt = 0",
    "seed 1: screen->caps.null_textures = 1",
    "seed 1: screen->caps.astc_void_extents_need_denorm_flush = 1",
    "seed 1: screen->caps.validate_all_dirty_states = 0",
    "seed 1: screen->caps.has_const_bw = 0",
    "seed 1: screen->caps.performance_monitor = 1",
    "seed 1: screen->caps.texture_sampler_independent = 1",
    "seed 1: screen->caps.astc_decode_mode = 0",
    "seed 1: screen->caps.shader_subgroup_quad_all_stages = 0",
    "seed 1: screen->caps.call_finalize_nir_in_linker = 1",
    "seed 1: screen->caps.mesh_shader = 1",
    "seed 1: screen->caps.representative_fragment_test = 0",
    "seed 1: screen->caps.prefer_persp = 0",
    "seed 1: screen->caps.blit_3d = 1",
    "seed 1: screen->caps.glsl_bindless_handles_are_32bit = 1",
    "seed 1: screen->caps.polygon_stipple = 0",
    "seed 1: screen->caps.disable_custom_border_color_caching = 0",
    "seed 1: screen->caps.needs_split_planar_samplers = 1",
    "seed 1: screen->caps.accelerated = 1467",
    "seed 1: screen->caps.min_texel_offset = 1468",
    "seed 1: screen->caps.max_texel_offset = 1469",
    "seed 1: screen->caps.min_texture_gather_offset = 1470",
    "seed 1: screen->caps.max_texture_gather_offset = 1471",
    "seed 1: screen->caps.max_dual_source_render_targets = 1472",
    "seed 1: screen->caps.max_render_targets = 1473",
    "seed 1: screen->caps.max_texture_2d_size = 1474",
    "seed 1: screen->caps.max_texture_3d_levels = 1475",
    "seed 1: screen->caps.max_texture_cube_levels = 1476",
    "seed 1: screen->caps.max_stream_output_buffers = 1477",
    "seed 1: screen->caps.max_texture_array_layers = 1478",
    "seed 1: screen->caps.max_stream_output_separate_components = 1479",
    "seed 1: screen->caps.max_stream_output_interleaved_components = 1480",
    "seed 1: screen->caps.glsl_feature_level = 1481",
    "seed 1: screen->caps.glsl_feature_level_compatibility = 1482",
    "seed 1: screen->caps.essl_feature_level = 1483",
    "seed 1: screen->caps.constant_buffer_offset_alignment = 1484",
    "seed 1: screen->caps.timer_resolution = 1485",
    "seed 1: screen->caps.min_map_buffer_alignment = 1486",
    "seed 1: screen->caps.texture_buffer_offset_alignment = 1487",
    "seed 1: screen->caps.linear_image_pitch_alignment = 1488",
    "seed 1: screen->caps.linear_image_base_address_alignment = 1489",
    "seed 1: screen->caps.texture_transfer_modes = 1490",
    "seed 1: screen->caps.texture_border_color_quirk = 1491",
    "seed 1: screen->caps.max_texel_buffer_elements = 1492",
    "seed 1: screen->caps.max_viewports = 1493",
    "seed 1: screen->caps.max_geometry_output_vertices = 1494",
    "seed 1: screen->caps.max_geometry_total_output_components = 1495",
    "seed 1: screen->caps.max_texture_gather_components = 1496",
    "seed 1: screen->caps.max_vertex_streams = 1497",
    "seed 1: screen->caps.vendor_id = 1498",
    "seed 1: screen->caps.device_id = 1499",
    "seed 1: screen->caps.video_memory = 1500",
    "seed 1: screen->caps.max_vertex_attrib_stride = 1501",
    "seed 1: screen->caps.max_shader_patch_varyings = 1502",
    "seed 1: screen->caps.shader_buffer_offset_alignment = 1503",
    "seed 1: screen->caps.pci_group = 1504",
    "seed 1: screen->caps.pci_bus = 1505",
    "seed 1: screen->caps.pci_device = 1506",
    "seed 1: screen->caps.pci_function = 1507",
    "seed 1: screen->caps.max_window_rectangles = 1508",
    "seed 1: screen->caps.viewport_subpixel_bits = 1509",
    "seed 1: screen->caps.rasterizer_subpixel_bits = 1510",
    "seed 1: screen->caps.mixed_color_depth_bits = 1511",
    "seed 1: screen->caps.fbfetch = 1512",
    "seed 1: screen->caps.blend_equation_advanced = 1513",
    "seed 1: screen->caps.sparse_buffer_page_size = 1514",
    "seed 1: screen->caps.max_combined_shader_output_resources = 1515",
    "seed 1: screen->caps.framebuffer_msaa_constraints = 1516",
    "seed 1: screen->caps.context_priority_mask = 1517",
    "seed 1: screen->caps.constbuf0_flags = 1518",
    "seed 1: screen->caps.max_conservative_raster_subpixel_precision_bias = 1519",
    "seed 1: screen->caps.max_gs_invocations = 1520",
    "seed 1: screen->caps.max_shader_buffer_size = 1521",
    "seed 1: screen->caps.max_combined_shader_buffers = 1522",
    "seed 1: screen->caps.max_combined_image_uniforms = 1523",
    "seed 1: screen->caps.max_combined_hw_atomic_counters = 1524",
    "seed 1: screen->caps.max_combined_hw_atomic_counter_buffers = 1525",
    "seed 1: screen->caps.max_texture_upload_memory_budget = 1526",
    "seed 1: screen->caps.max_vertex_element_src_offset = 1527",
    "seed 1: screen->caps.max_varyings = 1528",
    "seed 1: screen->caps.ignored_output_varyings[0] = 1529",
    "seed 1: screen->caps.ignored_output_varyings[1] = 1530",
    "seed 1: screen->caps.ignored_output_varyings[2] = 1531",
    "seed 1: screen->caps.ignored_output_varyings[3] = 1532",
    "seed 1: screen->caps.ignored_output_varyings[4] = 1533",
    "seed 1: screen->caps.ignored_output_varyings[5] = 1534",
    "seed 1: screen->caps.ignored_output_varyings[6] = 1535",
    "seed 1: screen->caps.ignored_output_varyings[7] = 1536",
    "seed 1: screen->caps.dmabuf = 1537",
    "seed 1: screen->caps.clip_planes = 1538",
    "seed 1: screen->caps.max_vertex_buffers = 1539",
    "seed 1: screen->caps.gl_begin_end_buffer_size = 1540",
    "seed 1: screen->caps.glsl_zero_init = 1541",
    "seed 1: screen->caps.max_texture_mb = 1542",
    "seed 1: screen->caps.supported_prim_modes = 1543",
    "seed 1: screen->caps.supported_prim_modes_with_restart = 1544",
    "seed 1: screen->caps.max_sparse_texture_size = 1545",
    "seed 1: screen->caps.max_sparse_3d_texture_size = 1546",
    "seed 1: screen->caps.max_sparse_array_texture_layers = 1547",
    "seed 1: screen->caps.max_constant_buffer_size = 1548",
    "seed 1: screen->caps.query_timestamp_bits = 1549",
    "seed 1: screen->caps.shader_subgroup_size = 1550",
    "seed 1: screen->caps.shader_subgroup_supported_stages = 1551",
    "seed 1: screen->caps.shader_subgroup_supported_features = 1552",
    "seed 1: screen->caps.shader_pixel_local_storage_size = 1553",
    "seed 1: screen->caps.shader_pixel_local_storage_fast_size = 1554",
    "seed 1: screen->caps.multiview = 1555",
    "seed 1: screen->caps.max_label_length = 1556",
    "seed 1: screen->caps.max_timeline_semaphore_difference = 1557",
    "seed 1: screen->caps.map_client_pointer = 1558",
    "seed 1: screen->caps.min_vma = 1559",
    "seed 1: screen->caps.max_vma = 1560",
    "seed 1: screen->caps.hw_clear_buffer_sizes = 1561",
    "seed 1: screen->caps.device_type = 1562",
    "seed 1: screen->caps.vertex_input_alignment = 1563",
    "seed 1: screen->caps.endianness = 1564",
    "seed 1: screen->caps.point_size_fixed = 1565",
    "seed 1: screen->caps.min_line_width = 1566.25f",
    "seed 1: screen->caps.min_line_width_aa = 1567.25f",
    "seed 1: screen->caps.max_line_width = 1568.25f",
    "seed 1: screen->caps.max_line_width_aa = 1569.25f",
    "seed 1: screen->caps.line_width_granularity = 1570.25f",
    "seed 1: screen->caps.min_point_size = 1571.25f",
    "seed 1: screen->caps.min_point_size_aa = 1572.25f",
    "seed 1: screen->caps.max_point_size = 1573.25f",
    "seed 1: screen->caps.max_point_size_aa = 1574.25f",
    "seed 1: screen->caps.point_size_granularity = 1575.25f",
    "seed 1: screen->caps.max_texture_anisotropy = 1576.25f",
    "seed 1: screen->caps.max_texture_lod_bias = 1577.25f",
    "seed 1: screen->caps.min_conservative_raster_dilate = 1578.25f",
    "seed 1: screen->caps.max_conservative_raster_dilate = 1579.25f",
    "seed 1: screen->caps.conservative_raster_dilate_granularity = 1580.25f",
    "seed 1: screen->caps.mesh.max_task_work_group_total_count = 1581",
    "seed 1: screen->caps.mesh.max_mesh_work_group_total_count = 1582",
    "seed 1: screen->caps.mesh.max_mesh_work_group_invocations = 1583",
    "seed 1: screen->caps.mesh.max_task_work_group_invocations = 1584",
    "seed 1: screen->caps.mesh.max_task_payload_size = 1585",
    "seed 1: screen->caps.mesh.max_task_shared_memory_size = 1586",
    "seed 1: screen->caps.mesh.max_mesh_shared_memory_size = 1587",
    "seed 1: screen->caps.mesh.max_task_payload_and_shared_memory_size = 1588",
    "seed 1: screen->caps.mesh.max_mesh_payload_and_shared_memory_size = 1589",
    "seed 1: screen->caps.mesh.max_mesh_output_memory_size = 1590",
    "seed 1: screen->caps.mesh.max_mesh_payload_and_output_memory_size = 1591",
    "seed 1: screen->caps.mesh.max_mesh_output_vertices = 1592",
    "seed 1: screen->caps.mesh.max_mesh_output_primitives = 1593",
    "seed 1: screen->caps.mesh.max_mesh_output_components = 1594",
    "seed 1: screen->caps.mesh.max_mesh_output_layers = 1595",
    "seed 1: screen->caps.mesh.max_mesh_multiview_view_count = 1596",
    "seed 1: screen->caps.mesh.mesh_output_per_vertex_granularity = 1597",
    "seed 1: screen->caps.mesh.mesh_output_per_primitive_granularity = 1598",
    "seed 1: screen->caps.mesh.max_preferred_task_work_group_invocations = 1599",
    "seed 1: screen->caps.mesh.max_preferred_mesh_work_group_invocations = 1600",
    "seed 1: screen->caps.mesh.mesh_prefers_local_invocation_vertex_output = 0",
    "seed 1: screen->caps.mesh.mesh_prefers_local_invocation_primitive_output = 1",
    "seed 1: screen->caps.mesh.mesh_prefers_compact_vertex_output = 1",
    "seed 1: screen->caps.mesh.mesh_prefers_compact_primitive_output = 0",
    "seed 1: screen->caps.mesh.max_task_work_group_count[0] = 1605",
    "seed 1: screen->caps.mesh.max_task_work_group_count[1] = 1606",
    "seed 1: screen->caps.mesh.max_task_work_group_count[2] = 1607",
    "seed 1: screen->caps.mesh.max_mesh_work_group_count[0] = 1608",
    "seed 1: screen->caps.mesh.max_mesh_work_group_count[1] = 1609",
    "seed 1: screen->caps.mesh.max_mesh_work_group_count[2] = 1610",
    "seed 1: screen->caps.mesh.max_task_work_group_size[0] = 1611",
    "seed 1: screen->caps.mesh.max_task_work_group_size[1] = 1612",
    "seed 1: screen->caps.mesh.max_task_work_group_size[2] = 1613",
    "seed 1: screen->caps.mesh.max_mesh_work_group_size[0] = 1614",
    "seed 1: screen->caps.mesh.max_mesh_work_group_size[1] = 1615",
    "seed 1: screen->caps.mesh.max_mesh_work_group_size[2] = 1616",
    "seed 1: screen->caps.mesh.pipeline_statistic_queries = 0",
    "seed 1: screen->compute_caps.address_bits = 1618",
    "seed 1: screen->compute_caps.grid_dimension = 1619",
    "seed 1: screen->compute_caps.max_grid_size[0] = 1620",
    "seed 1: screen->compute_caps.max_grid_size[1] = 1621",
    "seed 1: screen->compute_caps.max_grid_size[2] = 1622",
    "seed 1: screen->compute_caps.max_block_size[0] = 1623",
    "seed 1: screen->compute_caps.max_block_size[1] = 1624",
    "seed 1: screen->compute_caps.max_block_size[2] = 1625",
    "seed 1: screen->compute_caps.max_threads_per_block = 1626",
    "seed 1: screen->compute_caps.max_local_size = 1627",
    "seed 1: screen->compute_caps.max_clock_frequency = 1628",
    "seed 1: screen->compute_caps.max_compute_units = 1629",
    "seed 1: screen->compute_caps.max_subgroups = 1630",
    "seed 1: screen->compute_caps.subgroup_sizes = 1631",
    "seed 1: screen->compute_caps.max_variable_threads_per_block = 1632",
    "seed 1: screen->compute_caps.max_mem_alloc_size = 1633",
    "seed 1: screen->compute_caps.max_global_size = 1634",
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

/// The `tex` member of caller.c's `filled_view`.
const VIEW_TEX: wcontainers_gallium::SamplerViewUTex = wcontainers_gallium::SamplerViewUTex { first_layer: 1002, last_layer: 1003, first_level: 14, last_level: 15, min_lod_clamp: 1.25 };

/// The `buf` member of caller.c's `filled_view`.
const VIEW_BUF: wcontainers_gallium::SamplerViewUBuf = wcontainers_gallium::SamplerViewUBuf { offset: 1004, size: 1005 };

/// The `tex2d_from_buf` member of caller.c's `filled_view`.
const VIEW_TEX2D: wcontainers_gallium::Tex2dFromBuf = wcontainers_gallium::Tex2dFromBuf { offset: 1006, row_stride: 1007, width: 1008, height: 1009 };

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
        format: Format::PIPE_FORMAT_R8G8B8A8_UNORM,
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
    let surface = |at: u32, texture| Surface { reference: Reference { count: i32::try_from(10 + at).unwrap_or(i32::MAX) }, format: Format(20 + at), nr_samples: 30 + at, first_layer: 40 + at, last_layer: 50 + at, level: 60 + at, texture };
    let cbufs = std::array::from_fn(|at| {
        let texture = match at {
            0 => Some(&a),
            1 => Some(&b),
            _ => None,
        };
        surface(u32::try_from(at).unwrap_or(u32::MAX), texture)
    });
    let zsbuf = Surface { reference: Reference { count: 70 }, format: Format(71), nr_samples: 72, first_layer: 73, last_layer: 74, level: 75, texture: Some(&b) };
    let state = FramebufferState { width: 1001, height: 1002, layers: 1003, samples: 4, nr_cbufs: 2, pls_enabled, downscale_cbufs, _pad: 5, viewmask: 7, cbufs, zsbuf, resolve: Some(&a) };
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
/// Bounds of p_state.h: PIPE_MAX_SAMPLERS 32 (:68), PIPE_MAX_VIEWPORTS 16 for scissors and viewports (:77),
/// PIPE_MAX_SHADER_SAMPLER_VIEWS 128 (:71), PIPE_MAX_ATTRIBS 32 for vertex elements, which have no slots (:64).
const SLOT_CALLS: [(i32, u32, bool); 5] = [(0, 32, false), (1, 16, false), (2, 16, false), (3, SHADER_SAMPLER_VIEWS, true), (VERTEX_ELEMENTS, 32, false)];

/// `wc_caller_slots`'s number of vertex elements made (a count, no first slot) and given back.
const VERTEX_ELEMENTS: i32 = 4;

/// The (start, count, unbind) lists tried against a bound (no start where there are no `slots`).
///
/// Each term in turn, the others at every pattern of 1 and 0, at: 0, the bound reached, one past it, 2^32 less the
/// others (a 32-bit sum wraps to 0) and u32::MAX; each list once.
///
/// Each pair of terms is past the bound with the rest 0, so a sum leaving one term out accepts a list.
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
            for value in [0, bound - rest, bound - rest + 1, 0_u32.wrapping_sub(rest), u32::MAX] {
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
/// `count` entries from `start`, each none (each scissor and viewport zero), at the fragment stage where the call has
/// one. Vertex elements: the elements made, each zero, then the recording's object `made` given back.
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
        0 => format!("bind_sampler_states shader {fragment:?} start_slot {start} samplers {none:?}"),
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
            same(tried, 95, "lists tried (15 each for samplers, scissors and viewports, 46 for sampler views, 4 for vertex elements; counted apart from slot_cases)")?;
            same(wrong, Vec::<String>::new(), "lists whose outcome is not the bound's")?;
            same(log.alive(), 0, "values of the implementation alive")?;
            same(leaks_now(), false, "memory serve.c allocated is left")
        })(),
        _ => return None,
    };
    Some(result)
}

/// The `pipe_shader_state` caller.c's `filled_shader_state` fills, as the implementation must receive it.
const SHADER_FILLED: &str = "ShaderState { stream_output: StreamOutputInfo { num_outputs: 128, stride: [8002, 8003, 8004, 8005], output: [StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7011, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7017, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7023, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7029, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7035, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7041, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7047, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7053, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7059, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7065, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7071, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7077, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7083, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7089, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7095, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7101, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7107, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7113, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7119, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7125, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7131, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7137, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7143, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7149, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7155, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7161, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7167, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7173, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7179, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7185, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7191, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7197, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7203, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7209, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7215, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7221, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7227, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7233, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7239, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7245, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7251, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7257, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7263, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7269, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7275, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7281, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7287, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7293, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7299, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7305, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7311, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7317, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7323, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7329, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7335, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7341, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7347, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7353, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7359, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7365, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7371, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7377, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7383, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7389, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7395, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7401, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7407, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7413, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7419, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7425, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7431, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7437, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7443, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7449, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7455, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7461, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7467, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7473, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7479, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7485, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7491, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7497, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7503, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7509, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7515, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7521, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7527, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7533, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7539, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7545, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7551, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7557, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7563, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7569, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7575, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7581, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7587, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7593, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7599, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7605, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7611, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7617, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7623, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7629, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7635, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7641, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7647, stream: 1 }, StreamOutput { register_index: 26, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7653, stream: 1 }, StreamOutput { register_index: 32, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7659, stream: 1 }, StreamOutput { register_index: 38, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7665, stream: 1 }, StreamOutput { register_index: 44, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7671, stream: 1 }, StreamOutput { register_index: 50, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7677, stream: 1 }, StreamOutput { register_index: 56, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7683, stream: 1 }, StreamOutput { register_index: 62, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7689, stream: 1 }, StreamOutput { register_index: 5, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7695, stream: 1 }, StreamOutput { register_index: 11, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7701, stream: 1 }, StreamOutput { register_index: 17, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7707, stream: 1 }, StreamOutput { register_index: 23, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7713, stream: 1 }, StreamOutput { register_index: 29, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7719, stream: 1 }, StreamOutput { register_index: 35, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7725, stream: 1 }, StreamOutput { register_index: 41, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7731, stream: 1 }, StreamOutput { register_index: 47, start_component: 3, num_components: 7, output_buffer: 1, dst_offset: 7737, stream: 1 }, StreamOutput { register_index: 53, start_component: 3, num_components: 6, output_buffer: 7, dst_offset: 7743, stream: 1 }, StreamOutput { register_index: 59, start_component: 3, num_components: 5, output_buffer: 6, dst_offset: 7749, stream: 1 }, StreamOutput { register_index: 2, start_component: 3, num_components: 4, output_buffer: 5, dst_offset: 7755, stream: 1 }, StreamOutput { register_index: 8, start_component: 3, num_components: 3, output_buffer: 4, dst_offset: 7761, stream: 1 }, StreamOutput { register_index: 14, start_component: 3, num_components: 2, output_buffer: 3, dst_offset: 7767, stream: 1 }, StreamOutput { register_index: 20, start_component: 3, num_components: 1, output_buffer: 2, dst_offset: 7773, stream: 1 }] }, report_compile_error: true }";

/// The `pipe_compute_state` caller.c's `filled_compute_state` fills, as the implementation must receive it.
const COMPUTE_FILLED: &str = "ComputeState { static_shared_mem: 8775 }";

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
    /// Zero, with streamed outputs counted.
    Zero,
    /// caller.c's own (`filled_shader_state`, `filled_compute_state`).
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
/// The implementation receives the very shader Mesa gave, as the bridge's received program of its stage, with the
/// plain data caller.c filled. A binding or a give back of a program already given back reaches nothing.
///
/// No value of the implementation and no memory is left. A process of its own.
#[test]
fn programs_made_bound_and_given_back() {
    panicking_runs(&["programs".to_string()]).unwrap_or_else(|problem| panic!("{problem}"));
}

/// Every program Mesa gives in a way a driver must refuse is refused, and given back where the driver owns it.
///
/// No structure; a structure of another form (TGSI, or none Mesa declares: no program the driver owns, which its maker
/// then gives back itself); no program; a program of each other stage; more streamed outputs counted than its 128.
///
/// None reaches the implementation, and nothing is left. One counting all 128, each output numbered by its place, is
/// taken as given. A process of its own.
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
                        refused.extend([("one output past", true, NIR, program_of(stage), Filled::Zero, STREAMED_OUTPUTS + 1), ("u32::MAX outputs", true, NIR, program_of(stage), Filled::Zero, u32::MAX)]);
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
    if let Some(result) = resource_run(run).or_else(|| view_run(run)).or_else(|| framebuffer_run(run)).or_else(|| slot_run(run)).or_else(|| program_run(run)) {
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
