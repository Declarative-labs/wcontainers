//! The comparison of two memories, and of two execution states, by what they hold, whatever the order of their mutations.

#![no_std]

extern crate alloc;

use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::ops::Range;
use core::ptr;

use rangemap::RangeMap;
use wcontainers_processor_architecture::{
    ExecutionState, ExecutionStateExpectation, MemoryDelta, MemorySnapshot, ProcessorArchitecture,
};
use wcontainers_sink::Sink;

/// Gives the memory sink each mutation that turns the old snapshot into the new one, bytes before permissions.
pub fn find_memory_difference<Architecture: ProcessorArchitecture, SinkError>(
    old_snapshot: &MemorySnapshot<'_, '_, Architecture>,
    new_snapshot: &MemorySnapshot<'_, '_, Architecture>,
    memory_sink: &mut impl for<'delta> Sink<MemoryDelta<'delta, Architecture>, Error = SinkError>,
) -> Result<(), SinkError> {
    let (old, new) = (old_snapshot.mutations, new_snapshot.mutations);
    /// Returns whether the two mutations assign the same thing to the same addresses, the same slice of bytes first.
    fn is_same_mutation<Architecture: ProcessorArchitecture>(
        first: &MemoryDelta<'_, Architecture>,
        second: &MemoryDelta<'_, Architecture>,
    ) -> bool {
        match (first, second) {
            (
                MemoryDelta::PermissionAssignment {
                    addresses: first_addresses,
                    permission: first_permission,
                },
                MemoryDelta::PermissionAssignment {
                    addresses: second_addresses,
                    permission: second_permission,
                },
            ) => first_addresses == second_addresses && first_permission == second_permission,
            (
                MemoryDelta::ValueAssignment {
                    start: first_start,
                    bytes: first_bytes,
                },
                MemoryDelta::ValueAssignment {
                    start: second_start,
                    bytes: second_bytes,
                },
            ) => {
                first_start == second_start
                    && (ptr::eq(&**first_bytes, &**second_bytes) || first_bytes == second_bytes)
            }
            _ => false,
        }
    }

    /// Records the addresses an unpaired mutation reaches: the bytes it writes, or that it assigns a permission.
    // VERUS: no closure that captures a mutable reference, so what is recorded is passed in.
    fn add_unpaired(
        mutation: &MemoryDelta<'_, impl ProcessorArchitecture>,
        written: &mut Vec<Range<u128>>,
        has_unpaired_permission: &mut bool,
    ) {
        match mutation {
            MemoryDelta::ValueAssignment { start, bytes } => {
                let end = u128::from(*start) + bytes.len() as u128;
                // A write that runs past the last address goes on from zero, in a second range.
                let ranges_around_wrap = [
                    u128::from(*start)..end.min(ADDRESSES_END),
                    0..end.saturating_sub(ADDRESSES_END),
                ];
                written.extend(
                    ranges_around_wrap
                        .into_iter()
                        .filter(|addresses| !addresses.is_empty()),
                );
            }
            MemoryDelta::PermissionAssignment { addresses, .. } => {
                *has_unpaired_permission |= !addresses.is_empty();
            }
        }
    }

    /// Writes into `rendered` what the mutations leave at its addresses from `start` on, which is zero where none wrote.
    fn resolve_bytes(
        mutations: &[MemoryDelta<'_, impl ProcessorArchitecture>],
        start: u64,
        length: usize,
        rendered: &mut Vec<u8>,
    ) {
        rendered.clear();
        rendered.resize(length, u8::MIN);
        for mutation in mutations {
            if let MemoryDelta::ValueAssignment {
                start: mutation_start,
                bytes,
            } = mutation
            {
                // Addresses wrap after the last one, so the offsets are taken modulo 2^64.
                let rendered_start_in_bytes = start.wrapping_sub(*mutation_start);
                let bytes_start_in_rendered = mutation_start.wrapping_sub(start);
                if rendered_start_in_bytes < bytes.len() as u64 {
                    let copied = (bytes.len() - rendered_start_in_bytes as usize).min(length);
                    rendered[..copied]
                        .copy_from_slice(&bytes[rendered_start_in_bytes as usize..][..copied]);
                } else if bytes_start_in_rendered < length as u64 {
                    let copied = bytes.len().min(length - bytes_start_in_rendered as usize);
                    rendered[bytes_start_in_rendered as usize..][..copied]
                        .copy_from_slice(&bytes[..copied]);
                }
            }
        }
    }

    /// Returns the permission of every range of addresses once the mutations are applied, keyed by address range.
    fn resolve_permissions<Architecture: ProcessorArchitecture>(
        mutations: &[MemoryDelta<'_, Architecture>],
    ) -> RangeMap<u64, Architecture::PagePermission> {
        let mut rendered = RangeMap::new();
        for mutation in mutations {
            if let MemoryDelta::PermissionAssignment {
                addresses,
                permission,
            } = mutation
                && !addresses.is_empty()
            {
                rendered.insert(addresses.clone(), *permission);
            }
        }
        rendered
    }

    // Mutations both lists make in the same order leave the same memory wherever no other mutation reaches, so only
    // what the unpaired mutations reach can differ.
    const ADDRESSES_END: u128 = 1 << u64::BITS;
    let (mut written, mut has_unpaired_permission) = (Vec::new(), false);
    let mut rest = new;
    for mutation in old {
        match rest
            .iter()
            .position(|other| is_same_mutation(mutation, other))
        {
            Some(index) => {
                for skipped in &rest[..index] {
                    add_unpaired(skipped, &mut written, &mut has_unpaired_permission);
                }
                rest = &rest[index + 1..];
            }
            None => add_unpaired(mutation, &mut written, &mut has_unpaired_permission),
        }
    }
    for unpaired in rest {
        add_unpaired(unpaired, &mut written, &mut has_unpaired_permission);
    }
    written.sort_unstable_by_key(|addresses| addresses.start);
    // Overlapping and touching ranges become one, so that each address is compared once.
    written.dedup_by(|addresses, merged| {
        let touching = addresses.start <= merged.end;
        if touching {
            merged.end = merged.end.max(addresses.end);
        }
        touching
    });
    let (mut old_bytes, mut new_bytes) = (Vec::new(), Vec::new());
    for addresses in written {
        let start = addresses.start as u64;
        let length = (addresses.end - addresses.start) as usize;
        resolve_bytes(old, start, length, &mut old_bytes);
        resolve_bytes(new, start, length, &mut new_bytes);
        let is_same_at = |offset: &usize| old_bytes[*offset] == new_bytes[*offset];
        // Each run of bytes the two lists leave different is one mutation.
        let mut run_end = usize::MIN;
        while let Some(run_start) = (run_end..length).find(|offset| !is_same_at(offset)) {
            run_end = (run_start..length).find(is_same_at).unwrap_or(length);
            memory_sink.receive(MemoryDelta::ValueAssignment {
                start: start + run_start as u64,
                bytes: Cow::Borrowed(&new_bytes[run_start..run_end]),
            })?;
        }
    }
    if !has_unpaired_permission {
        return Ok(());
    }
    let old_permissions = resolve_permissions(old);
    let new_permissions = resolve_permissions(new);
    let mut bounds: Vec<u64> = old_permissions
        .iter()
        .chain(new_permissions.iter())
        .flat_map(|(addresses, _)| [addresses.start, addresses.end])
        .collect();
    bounds.sort_unstable();
    bounds.dedup();
    let read_permission = |permissions: &RangeMap<u64, Architecture::PagePermission>, address| {
        *permissions
            .get(&address)
            .unwrap_or(&Architecture::DEFAULT_PERMISSION)
    };
    // Between two neighboring bounds each list leaves one permission.
    let mut bounds = bounds.into_iter();
    let Some(mut start) = bounds.next() else {
        return Ok(());
    };
    for end in bounds {
        let addresses = start..end;
        start = end;
        let permission = read_permission(&new_permissions, addresses.start);
        if read_permission(&old_permissions, addresses.start) != permission {
            memory_sink.receive(MemoryDelta::PermissionAssignment {
                addresses,
                permission,
            })?;
        }
    }
    Ok(())
}

/// Returns whether the two snapshots hold the same memory, regardless of the order of mutations.
pub fn are_same_memory<Architecture: ProcessorArchitecture>(
    first: &MemorySnapshot<'_, '_, Architecture>,
    second: &MemorySnapshot<'_, '_, Architecture>,
) -> bool {
    // The unit sink is closed, so the search fails on the first change, which means the two memories differ.
    find_memory_difference(first, second, &mut ()).is_ok()
}

/// Returns whether the two states hold the same processor and the same memory.
pub fn are_same_states<Architecture: ProcessorArchitecture>(
    first: &ExecutionState<Architecture, Vec<MemoryDelta<'_, Architecture>>>,
    second: &ExecutionState<Architecture, Vec<MemoryDelta<'_, Architecture>>>,
) -> bool {
    first.processor == second.processor
        && are_same_memory(
            &MemorySnapshot {
                mutations: &first.memory_mutations,
            },
            &MemorySnapshot {
                mutations: &second.memory_mutations,
            },
        )
}

/// Returns whether the observed state has the memory and every processor value the expectation holds.
pub fn meets_expectations<Architecture: ProcessorArchitecture>(
    observed: &ExecutionState<Architecture, Vec<MemoryDelta<'_, Architecture>>>,
    expectation: &ExecutionStateExpectation<'_, Architecture>,
) -> bool {
    are_same_memory(
        &MemorySnapshot {
            mutations: &observed.memory_mutations,
        },
        &MemorySnapshot {
            mutations: &expectation.memory_mutations,
        },
    ) && Architecture::meets_expectations(&observed.processor, &expectation.processor)
}

/// Returns whether the two expectations hold the same processor expectation and the same memory.
pub fn are_same_expectations<Architecture: ProcessorArchitecture>(
    first: &ExecutionStateExpectation<'_, Architecture>,
    second: &ExecutionStateExpectation<'_, Architecture>,
) -> bool {
    first.processor == second.processor
        && are_same_memory(
            &MemorySnapshot {
                mutations: &first.memory_mutations,
            },
            &MemorySnapshot {
                mutations: &second.memory_mutations,
            },
        )
}
