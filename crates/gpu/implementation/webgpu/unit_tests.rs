//! The back end's own tests of what no call of the interface reports.
//!
//! What its caches made (pipelines and bind groups cached, writes staged, textures renamed, rings made),
//! how its depth probe found 24-bit depth stored, and the checks shared with the scenes page, counted here
//! where the page cannot count them. Each needs a GPU, or lavapipe where the Vulkan loader names it alone;
//! `WEBGPU_API` picks wgpu's API (dx12, vulkan, metal).

use wcontainers_graphics_test::scene;

#[allow(dead_code)]
#[path = "tests/scenes/draw.rs"]
mod draw;

#[allow(dead_code)]
#[path = "tests/allowance/mod.rs"]
mod allowance;

#[allow(dead_code)]
#[path = "tests/scenes/renames.rs"]
mod renames;

#[path = "tests/scenes/pool.rs"]
mod pool;

#[allow(dead_code)]
#[path = "tests/scenes/views.rs"]
mod views;

#[allow(dead_code)]
#[path = "tests/scenes/clears.rs"]
mod clears;

#[allow(dead_code)]
#[path = "tests/scenes/depth16.rs"]
mod depth16;

#[allow(dead_code)]
#[path = "tests/scenes/gaps.rs"]
mod gaps;

#[allow(dead_code)]
#[path = "tests/scenes/prepare.rs"]
mod prepare;

#[allow(dead_code)]
#[path = "tests/scenes/pulled.rs"]
mod pulled;

#[allow(dead_code)]
#[path = "tests/scenes/queries.rs"]
mod queries;

/// The side in texels of the square targets the draw tests draw into.
const TARGET_SIDE: u32 = 4;

/// The channels of such a target of four.
const CHANNELS: usize = 4 * (TARGET_SIDE * TARGET_SIDE) as usize;

/// WGSL's types of one to four words.
const WORDS: [&str; 4] = ["u32", "vec2u", "vec3u", "vec4u"];

/// The immediates programs are tested with: how many words they hold, their type, and what reads word `i` of `value`, for
/// each type of [`WORDS`] and for as many words as `b` takes, up to the channels of a draw test's target.
fn immediate_types(b: &WebGpu) -> Vec<(usize, String, fn(usize) -> String)> {
    let most = b.caps().limits.immediate_bytes.min(4 * CHANNELS as u32) as usize / 4;
    let few = (1..).zip(WORDS).map(|(n, ty)| {
        let word: fn(usize) -> String = match n {
            1 => |_| "value".into(),
            _ => |i| format!("value[{i}]"),
        };
        (n, ty.into(), word)
    });
    let all: fn(usize) -> String = |i| format!("value[{}][{}]", i / 4, i % 4);
    few.chain([(most, format!("array<vec4u, {}>", most / 4), all)])
        .collect()
}

/// The immediates of `n` words, each its own number from 1.
fn immediates_of(n: usize) -> Vec<u8> {
    (1..=n as u32).flat_map(u32::to_le_bytes).collect()
}

/// The shader `entry` of `text`, a program that reads immediates, of the content key all `key`.
fn with_immediates(
    b: &mut WebGpu,
    text: &str,
    entry: &str,
    stage: ShaderStage,
    key: usize,
) -> crate::Shader {
    use naga::valid::{Capabilities, ValidationFlags, Validator};
    let module = naga::front::wgsl::parse_str(text).unwrap();
    let info = Validator::new(ValidationFlags::all(), Capabilities::IMMEDIATES)
        .validate(&module)
        .unwrap();
    b.create_shader(&ShaderModule {
        module,
        info,
        entry_point: entry.into(),
        stage,
        key: [key as u8; 32],
    })
    .unwrap()
}

mod arena_ranges;
mod arena_slices;
mod bc_blocks;
mod bindings;
mod bounds;
mod call_rules;
mod carried_queries;
mod clear_values;
mod convert_tables;
mod copies;
mod copy_routes;
mod depth_probe;
mod depth_routes;
mod derivations;
mod dispatch_args;
mod draw_inputs;
mod draw_state;
mod edge_costs;
mod fills;
mod first_draws;
mod format_caps;
mod keys;
mod layout_kinds;
mod ordering;
mod packed_blend;
mod pieces;
mod pipeline_rules;
mod polling;
mod pulled_costs;
mod query_layout;
mod query_sets;
mod refusals;
mod released;
mod resolve_places;
mod route_choices;
mod scenes;
mod series;
mod several;
mod shadow_counts;
mod staging;
mod stream_elements;
mod texture_copy_routes;
mod texture_writes;
mod unorm16_read;
mod unorm24_read;
mod vertex_reach;
mod writes;

use crate::WebGpu;
use wcontainers_gpu::Gpu;
use wcontainers_gpu::shader::{ShaderModule, ShaderStage};

/// Reads what the checks shared with the scenes page count from the back end's own counters.
fn made(b: &WebGpu) -> Option<draw::Made> {
    let c = b.counters();
    Some(draw::Made {
        pipelines: c.pipelines,
        bind_groups: c.bind_groups,
        texture_renames: c.texture_renames,
        spares_reused: c.spares_reused,
        spares_dropped: c.spares_dropped,
        query_rings: c.query_rings,
    })
}
