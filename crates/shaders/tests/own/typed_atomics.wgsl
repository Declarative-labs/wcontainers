// Every atomic operation of wcontainers_shaders::typed, as another route hands it: `counts` (an
// r32uint view at u0) and `signs` (an r32sint view at u1) each a storage buffer at its slot's
// binding with stand-ins for its functions, and the values each operation gives in `returned` (u2).

@group(0) @binding(160) var<storage, read_write> counts: array<u32>;
@group(0) @binding(161) var<storage, read_write> signs: array<u32>;
@group(0) @binding(162) var<storage, read_write> returned: array<u32>;

fn counts_add(index: u32, value: u32) -> u32 { return 0u; }
fn counts_subtract(index: u32, value: u32) -> u32 { return 0u; }
fn counts_and(index: u32, value: u32) -> u32 { return 0u; }
fn counts_xor(index: u32, value: u32) -> u32 { return 0u; }
fn counts_or(index: u32, value: u32) -> u32 { return 0u; }
fn counts_min(index: u32, value: u32) -> u32 { return 0u; }
fn counts_max(index: u32, value: u32) -> u32 { return 0u; }
fn counts_exchange(index: u32, value: u32) -> u32 { return 0u; }
fn counts_compare_exchange(index: u32, value: u32, compare: u32) -> u32 { return 0u; }
fn signs_min(index: u32, value: i32) -> i32 { return 0i; }
fn signs_max(index: u32, value: i32) -> i32 { return 0i; }

@compute @workgroup_size(1, 1, 1)
fn main() {
    returned[0] = counts_add(0u, 5u);
    returned[1] = counts_subtract(1u, 3u);
    returned[2] = counts_and(2u, 10u);
    returned[3] = counts_xor(3u, 10u);
    returned[4] = counts_or(4u, 10u);
    returned[5] = counts_min(5u, 3u);
    returned[6] = counts_max(6u, 30u);
    returned[7] = counts_exchange(7u, 99u);
    returned[8] = counts_compare_exchange(8u, 77u, 10u);
    returned[9] = counts_compare_exchange(9u, 55u, 4u);
    returned[10] = counts_min(10u, 4294967280u);
    returned[11] = counts_add(12u, 1u);
    returned[12] = bitcast<u32>(signs_min(0u, 3i));
    returned[13] = bitcast<u32>(signs_max(1u, 3i));
}
