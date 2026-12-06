//! Runs the suite on a plain map of shards, which must pass, and on wrong versions of it, each of which some suite function
//! must refuse.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU8, AtomicU64, Ordering};

use wcontainers_address_space::{
    AddressRange, AddressSpace, MemoryError, SetPermissionsError, SplitError,
};
use wcontainers_capability_table::{
    CapabilityConfig, CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_shard::{MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::VolatileBytes;

/// Bytes that live as long as the test binary, read only.
#[derive(Clone, Copy)]
struct LeakedBytes {
    bytes: &'static [AtomicU8],
}

fn leaked(length: u64) -> LeakedBytes {
    let length = usize::try_from(length).expect("a test view fits the host's addresses");
    LeakedBytes {
        bytes: Vec::from_iter((usize::MIN..length).map(|_| AtomicU8::new(u8::MIN))).leak(),
    }
}

impl VolatileBytes for LeakedBytes {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let start = usize::try_from(offset).ok()?;
        let range = self.bytes.get(start..start.checked_add(LENGTH)?)?;
        Some(std::array::from_fn(|index| {
            range[index].load(Ordering::SeqCst)
        }))
    }
}

/// How many addresses the reference address space covers.
const LENGTH: u64 = u16::MAX as u64 + 1;

/// Which mistake a wrong version makes; `CORRECT` makes none.
const CORRECT: u8 = 0;
const LOOKUP_ONE_PAST_THE_END: u8 = 1;
const PLACES_OVER_A_HELD_SHARD: u8 = 2;
const PLACES_PAST_THE_END: u8 = 3;
const DROPS_NOTHING: u8 = 4;
const KEEPS_THE_OLD_PERMISSIONS: u8 = 5;
const SETS_PERMISSIONS_INSIDE_A_SHARD: u8 = 6;
const SPLITS_ONE_BYTE_LATE: u8 = 7;
const DUPLICATES_OVER_A_HELD_SHARD: u8 = 8;
const LENGTH_SHRINKS_ON_DROP: u8 = 9;
const NEW_CAPABILITY_EACH_TIME: u8 = 10;
const HOLDS_A_SHARD_WHEN_NEW: u8 = 11;
const LOOKUP_ONE_BEFORE_THE_START: u8 = 12;
const GETS_INSIDE_A_SHARD: u8 = 13;
const TAKEN_START_FAILS_INSTEAD: u8 = 14;
const SPLITS_AT_THE_END: u8 = 15;
const SPLIT_KEEPS_NO_PERMISSIONS: u8 = 16;
const DUPLICATES_FROM_NOTHING: u8 = 17;
const LENGTH_OF_ONE_SHARD_LESS: u8 = 18;
const HOLDS_A_SHARD_AT_THE_LAST_ADDRESS_WHEN_NEW: u8 = 19;
const LOOKUP_ONLY_AT_THE_EDGES: u8 = 20;
const REFUSED_CREATE_LEAVES_A_BYTE_BESIDE: u8 = 21;
const DROPS_THE_SHARD_HOLDING_THE_ADDRESS: u8 = 22;

/// A capability of the reference address space: its number.
#[derive(PartialEq, Debug, Clone, Copy)]
struct Capability(u64);

impl CapabilityConfig<Capability> for Capability {}

static NEXT_CAPABILITY: AtomicU64 = AtomicU64::new(u64::MIN);

/// Shards under their starts in a `BTreeMap`, with the mistake `WRONG`.
struct Reference<const WRONG: u8> {
    shards: BTreeMap<u64, MemoryShard<LeakedBytes>>,
    length: u64,
    capability: u64,
}

impl<const WRONG: u8> MachineOwned for Reference<WRONG> {}

fn copy(shard: &MemoryShard<LeakedBytes>) -> MemoryShard<LeakedBytes> {
    MemoryShard {
        backing: shard.backing,
        permissions: shard.permissions,
    }
}

impl<const WRONG: u8> Reference<WRONG> {
    fn fits(&self, start: u64, length: u64, except: Option<u64>) -> bool {
        let Some(end) = start.checked_add(length) else {
            return false;
        };
        let room = if WRONG == PLACES_PAST_THE_END {
            self.length + 1
        } else {
            self.length
        };
        let overlap_allowed = WRONG == PLACES_OVER_A_HELD_SHARD;
        end <= room
            && (overlap_allowed
                || self.shards.iter().all(|(&other, shard)| {
                    Some(other) == except || end <= other || other + shard.backing.len() <= start
                }))
    }
}

impl<const WRONG: u8>
    CapabilityTable<
        u64,
        MemoryShard<LeakedBytes>,
        MemoryShard<LeakedBytes>,
        MemoryError,
        MemoryError,
        MemoryError,
        MemoryError,
    > for Reference<WRONG>
{
    fn new() -> Result<Self, MemoryError> {
        let mut shards = BTreeMap::new();
        if WRONG == HOLDS_A_SHARD_AT_THE_LAST_ADDRESS_WHEN_NEW {
            shards.insert(
                LENGTH - 1,
                MemoryShard {
                    backing: leaked(1),
                    permissions: MemoryPermissions {
                        data: wcontainers_memory_shard::DataPermission::Read,
                        execute: false,
                    },
                },
            );
        }
        if WRONG == HOLDS_A_SHARD_WHEN_NEW {
            shards.insert(
                u64::MIN,
                MemoryShard {
                    backing: leaked(1),
                    permissions: MemoryPermissions {
                        data: wcontainers_memory_shard::DataPermission::Read,
                        execute: false,
                    },
                },
            );
        }
        Ok(Reference {
            shards,
            length: LENGTH,
            capability: NEXT_CAPABILITY.fetch_add(1, Ordering::SeqCst),
        })
    }

    fn create(
        &mut self,
        identifier: u64,
        config: MemoryShard<LeakedBytes>,
    ) -> Result<(), CreateError<MemoryError>> {
        if self.shards.contains_key(&identifier) {
            return Err(if WRONG == TAKEN_START_FAILS_INSTEAD {
                CreateError::Failed(MemoryError::Overlap)
            } else {
                CreateError::IdentifierTaken
            });
        }
        if !self.fits(identifier, config.backing.len(), None) {
            if WRONG == REFUSED_CREATE_LEAVES_A_BYTE_BESIDE {
                let beside = self
                    .lookup(identifier)
                    .map(|(start, shard)| start + shard.backing.len());
                if let Some(beside) = beside.filter(|beside| !self.shards.contains_key(beside)) {
                    self.shards.insert(
                        beside,
                        MemoryShard {
                            backing: leaked(1),
                            permissions: config.permissions,
                        },
                    );
                }
            }
            return Err(CreateError::Failed(MemoryError::Overlap));
        }
        self.shards.insert(identifier, config);
        Ok(())
    }

    fn get(&self, identifier: &u64) -> Option<&MemoryShard<LeakedBytes>> {
        if WRONG == GETS_INSIDE_A_SHARD {
            return self.lookup(*identifier).map(|(_, shard)| shard);
        }
        self.shards.get(identifier)
    }

    fn drop(&mut self, identifier: &u64) {
        if WRONG == DROPS_NOTHING {
            return;
        }
        if WRONG == DROPS_THE_SHARD_HOLDING_THE_ADDRESS {
            if let Some(start) = self.lookup(*identifier).map(|(start, _)| start) {
                self.shards.remove(&start);
            }
            return;
        }
        if self.shards.remove(identifier).is_some() && WRONG == LENGTH_SHRINKS_ON_DROP {
            self.length -= 1;
        }
    }

    fn duplicate_within(
        &mut self,
        identifier: &u64,
        new_identifier: u64,
    ) -> Result<(), DuplicateWithinError<MemoryError>> {
        let Some(shard) = self.shards.get(identifier).map(copy) else {
            if WRONG == DUPLICATES_FROM_NOTHING && !self.shards.contains_key(&new_identifier) {
                return Ok(());
            }
            return Err(DuplicateWithinError::NothingHeld);
        };
        if self.shards.contains_key(&new_identifier) {
            return Err(DuplicateWithinError::IdentifierTaken);
        }
        if WRONG != DUPLICATES_OVER_A_HELD_SHARD
            && !self.fits(new_identifier, shard.backing.len(), None)
        {
            return Err(DuplicateWithinError::Failed(MemoryError::Overlap));
        }
        self.shards.insert(new_identifier, shard);
        Ok(())
    }

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &u64,
        new_identifier: u64,
    ) -> Result<(), DuplicateFromError<MemoryError>> {
        let Some(shard) = other.shards.get(identifier).map(copy) else {
            return Err(DuplicateFromError::NothingHeld);
        };
        if self.shards.contains_key(&new_identifier) {
            return Err(DuplicateFromError::IdentifierTaken);
        }
        if !self.fits(new_identifier, shard.backing.len(), None) {
            return Err(DuplicateFromError::Failed(MemoryError::Overlap));
        }
        self.shards.insert(new_identifier, shard);
        Ok(())
    }
}

impl<const WRONG: u8> AddressSpace<LeakedBytes> for Reference<WRONG> {
    type AddressSpaceCapability = Capability;

    fn len(&self) -> u64 {
        if WRONG == LENGTH_OF_ONE_SHARD_LESS && !self.shards.is_empty() {
            return self.length - 1;
        }
        self.length
    }

    fn make_capability(&self) -> Capability {
        if WRONG == NEW_CAPABILITY_EACH_TIME {
            return Capability(NEXT_CAPABILITY.fetch_add(1, Ordering::SeqCst));
        }
        Capability(self.capability)
    }

    fn lookup(&self, address: u64) -> Option<(u64, &MemoryShard<LeakedBytes>)> {
        self.shards.iter().find_map(|(&start, shard)| {
            let end = start + shard.backing.len();
            let first = if WRONG == LOOKUP_ONE_BEFORE_THE_START {
                start.saturating_sub(1)
            } else {
                start
            };
            let inside = if WRONG == LOOKUP_ONE_PAST_THE_END {
                address <= end
            } else {
                address < end
            };
            let at_an_edge = address == start || address + 1 == end;
            (first <= address && inside && (WRONG != LOOKUP_ONLY_AT_THE_EDGES || at_an_edge))
                .then_some((start, shard))
        })
    }

    fn set_permissions(
        &mut self,
        address: &u64,
        permissions: MemoryPermissions,
    ) -> Result<(), SetPermissionsError> {
        let start = if WRONG == SETS_PERMISSIONS_INSIDE_A_SHARD {
            self.lookup(*address)
                .map(|(start, _)| start)
                .unwrap_or(*address)
        } else {
            *address
        };
        let Some(shard) = self.shards.get_mut(&start) else {
            return Err(SetPermissionsError::NothingHeld);
        };
        if WRONG != KEEPS_THE_OLD_PERMISSIONS {
            shard.permissions = permissions;
        }
        Ok(())
    }

    fn split(&mut self, address: &u64, offset: u64) -> Result<(), SplitError> {
        let Some(shard) = self.shards.get(address).map(copy) else {
            return Err(SplitError::NothingHeld);
        };
        let at_end_allowed = WRONG == SPLITS_AT_THE_END;
        if offset == u64::MIN || (offset >= shard.backing.len() && !at_end_allowed) {
            return Err(SplitError::OutsideShard);
        }
        let first_length = if WRONG == SPLITS_ONE_BYTE_LATE {
            offset + 1
        } else {
            offset
        }
        .min(shard.backing.len());
        let second_length = shard.backing.len() - first_length;
        let second_permissions = if WRONG == SPLIT_KEEPS_NO_PERMISSIONS {
            MemoryPermissions {
                data: wcontainers_memory_shard::DataPermission::None,
                execute: false,
            }
        } else {
            shard.permissions
        };
        let (first, second) = shard.backing.bytes.split_at(first_length as usize);
        self.shards.insert(
            *address,
            MemoryShard {
                backing: LeakedBytes { bytes: first },
                permissions: shard.permissions,
            },
        );
        if second_length > u64::MIN {
            self.shards.insert(
                *address + offset,
                MemoryShard {
                    backing: LeakedBytes { bytes: second },
                    permissions: second_permissions,
                },
            );
        }
        Ok(())
    }

    fn presumed_translation_lookaside_buffer_may_overlap(
        &self,
        _core_index: u64,
        _ranges: &[AddressRange],
    ) -> bool {
        true
    }
}

/// Whether the suite function, run on the version, panics.
fn refuses(test: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(test)).is_err()
}

/// Runs every suite function on a version; true for each one that refused it.
fn run_all<const WRONG: u8>() -> Vec<bool> {
    vec![
        refuses(
            wcontainers_address_space_conformance::holds_nothing_when_new::<
                LeakedBytes,
                Reference<WRONG>,
            >,
        ),
        refuses(|| {
            wcontainers_address_space_conformance::finds_a_placed_shard_at_each_of_its_addresses::<
                LeakedBytes,
                Reference<WRONG>,
            >(leaked)
        }),
        refuses(|| {
            wcontainers_address_space_conformance::refuses_a_shard_over_a_held_one::<
                LeakedBytes,
                Reference<WRONG>,
            >(leaked)
        }),
        refuses(|| {
            wcontainers_address_space_conformance::refuses_a_shard_past_the_end::<
                LeakedBytes,
                Reference<WRONG>,
            >(leaked)
        }),
        refuses(|| {
            wcontainers_address_space_conformance::drops_a_shard::<LeakedBytes, Reference<WRONG>>(
                leaked,
            )
        }),
        refuses(|| {
            wcontainers_address_space_conformance::sets_the_permissions_of_one_shard::<
                LeakedBytes,
                Reference<WRONG>,
            >(leaked)
        }),
        refuses(|| {
            wcontainers_address_space_conformance::splits_a_shard_in_two::<
                LeakedBytes,
                Reference<WRONG>,
            >(leaked)
        }),
        refuses(|| {
            wcontainers_address_space_conformance::duplicates_a_shard_only_where_it_fits::<
                LeakedBytes,
                Reference<WRONG>,
            >(leaked)
        }),
        refuses(|| {
            wcontainers_address_space_conformance::keeps_its_length_and_capability::<
                LeakedBytes,
                Reference<WRONG>,
            >(leaked)
        }),
    ]
}

#[test]
fn passes_the_correct_reference() {
    assert_eq!(run_all::<CORRECT>(), vec![false; 9]);
}

/// The wrong version and the suite function, by its place in `run_all`, when that function passed the version.
fn passed_by<const WRONG: u8>(target: usize) -> Option<(u8, usize, Vec<bool>)> {
    let refused = run_all::<WRONG>();
    (!refused[target]).then_some((WRONG, target, refused))
}

#[test]
fn refuses_each_wrong_version() {
    let passed: Vec<_> = [
        passed_by::<LOOKUP_ONE_PAST_THE_END>(1),
        passed_by::<PLACES_OVER_A_HELD_SHARD>(2),
        passed_by::<PLACES_PAST_THE_END>(3),
        passed_by::<DROPS_NOTHING>(4),
        passed_by::<KEEPS_THE_OLD_PERMISSIONS>(5),
        passed_by::<SETS_PERMISSIONS_INSIDE_A_SHARD>(5),
        passed_by::<SPLITS_ONE_BYTE_LATE>(6),
        passed_by::<DUPLICATES_OVER_A_HELD_SHARD>(7),
        passed_by::<LENGTH_SHRINKS_ON_DROP>(8),
        passed_by::<NEW_CAPABILITY_EACH_TIME>(8),
        passed_by::<HOLDS_A_SHARD_WHEN_NEW>(0),
        passed_by::<LOOKUP_ONE_BEFORE_THE_START>(1),
        passed_by::<GETS_INSIDE_A_SHARD>(1),
        passed_by::<TAKEN_START_FAILS_INSTEAD>(2),
        passed_by::<SPLITS_AT_THE_END>(6),
        passed_by::<SPLIT_KEEPS_NO_PERMISSIONS>(6),
        passed_by::<DUPLICATES_FROM_NOTHING>(7),
        passed_by::<LENGTH_OF_ONE_SHARD_LESS>(8),
        passed_by::<HOLDS_A_SHARD_AT_THE_LAST_ADDRESS_WHEN_NEW>(0),
        passed_by::<LOOKUP_ONLY_AT_THE_EDGES>(1),
        passed_by::<REFUSED_CREATE_LEAVES_A_BYTE_BESIDE>(2),
        passed_by::<DROPS_THE_SHARD_HOLDING_THE_ADDRESS>(4),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(
        passed.is_empty(),
        "wrong versions a suite function passed (version, function, every refusal): {passed:?}"
    );
}
