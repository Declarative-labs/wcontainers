//! Values the back end builds up piece by piece, stated for none, one, two and three pieces.
//!
//! `memory::pieces` splits a range into the copies, merges and dispatches a device's limits
//! allow, and `layout::dynamic_offsets` hands out a pipeline layout's dynamic offsets: WebGPU
//! counts them across a layout's groups (`maxDynamicUniformBuffersPerPipelineLayout`), the
//! interface allows `MAX_GROUP_DYNAMIC` in one group.
//!
//! Needs no device.

use crate::draw::MAX_GROUP_DYNAMIC;
use crate::layout::{GroupEntries, dynamic_offsets};
use crate::memory::pieces;
use wgpu::{BindGroupLayoutEntry, BindingType, BufferBindingType, ShaderStages};

/// Ranges of 0 to 12 bytes in pieces of at most 4: whole pieces, then the rest.
#[test]
fn ranges_split_into_whole_pieces_then_the_rest() {
    let cases: [(u64, &[(u64, u64)]); 6] = [
        (0, &[]),
        (3, &[(0, 3)]),
        (4, &[(0, 4)]),
        (8, &[(0, 4), (4, 4)]),
        (10, &[(0, 4), (4, 4), (8, 2)]),
        (12, &[(0, 4), (4, 4), (8, 4)]),
    ];
    for (total, want) in cases {
        assert_eq!(pieces(total, 4).collect::<Vec<_>>(), want, "{total} bytes");
    }
    assert_eq!(pieces(5, 1).count(), 5);
    assert_eq!(
        pieces(u64::MAX, u64::MAX).collect::<Vec<_>>(),
        [(0, u64::MAX)]
    );
}

/// A group of buffers at bindings `0..`, `true` for a uniform buffer, `false` for storage.
fn group(uniform: &[bool]) -> Vec<BindGroupLayoutEntry> {
    uniform
        .iter()
        .enumerate()
        .map(|(binding, &u)| BindGroupLayoutEntry {
            binding: binding as u32,
            visibility: ShaderStages::FRAGMENT,
            ty: BindingType::Buffer {
                ty: if u {
                    BufferBindingType::Uniform
                } else {
                    BufferBindingType::Storage { read_only: true }
                },
                has_dynamic_offset: false,
                min_binding_size: None,
            },
            count: None,
        })
        .collect()
}

/// Which buffers of each group got a dynamic offset.
fn dynamic(groups: &GroupEntries) -> Vec<Vec<bool>> {
    groups
        .iter()
        .filter(|g| !g.is_empty())
        .map(|g| {
            g.iter()
                .map(|e| {
                    matches!(
                        e.ty,
                        BindingType::Buffer {
                            has_dynamic_offset: true,
                            ..
                        }
                    )
                })
                .collect()
        })
        .collect()
}

/// Uniform buffers get dynamic offsets in order, within both limits.
///
/// Dynamic offsets go to uniform buffers only, in group and binding order, until the layout's
/// limit across one, two and three groups, and at most `MAX_GROUP_DYNAMIC` in one group.
#[test]
fn dynamic_offsets_go_in_order_up_to_both_limits() {
    let u = true;
    let s = false;
    let many = vec![u; MAX_GROUP_DYNAMIC + 2];
    let cases: [(u32, Vec<Vec<bool>>, Vec<Vec<bool>>); 5] = [
        (8, vec![vec![u, u, s, u]], vec![vec![u, u, s, u]]),
        (2, vec![vec![u, u, s, u]], vec![vec![u, u, s, s]]),
        (
            3,
            vec![vec![u, u], vec![u, u]],
            vec![vec![u, u], vec![u, s]],
        ),
        (
            4,
            vec![vec![u], vec![s, u, u], vec![u, u]],
            vec![vec![u], vec![s, u, u], vec![u, s]],
        ),
        (
            40,
            vec![many, vec![u, u, u], vec![u, u]],
            vec![
                [vec![u; MAX_GROUP_DYNAMIC], vec![s, s]].concat(),
                vec![u, u, u],
                vec![u, u],
            ],
        ),
    ];
    for (max, groups, want) in cases {
        let mut entries: GroupEntries = Default::default();
        for (slot, g) in entries.iter_mut().zip(&groups) {
            *slot = group(g);
        }
        dynamic_offsets(&mut entries, max);
        assert_eq!(dynamic(&entries), want, "{max} at most, {groups:?}");
    }
}
