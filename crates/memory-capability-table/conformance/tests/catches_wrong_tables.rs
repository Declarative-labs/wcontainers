//! Runs the suite on a plain map of capabilities, which must pass, and on wrong versions of it, each of which some suite
//! function must refuse.

use std::collections::BTreeMap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicU64, Ordering};

use wcontainers_address_space::{
    AddressRange, AddressSpace, MemoryError, SetPermissionsError, SplitError,
};
use wcontainers_capability_table::{
    CapabilityConfig, CapabilityTable, CreateError, DuplicateFromError, DuplicateWithinError,
};
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::{MemoryCapabilityTable, PlacementError};
use wcontainers_memory_shard::{MemoryPermissions, MemoryShard};
use wcontainers_volatile_bytes::VolatileBytes;

/// A view the tests never read: the address spaces here hold no shard.
struct NoBytes;

impl VolatileBytes for NoBytes {
    fn len(&self) -> u64 {
        u64::MIN
    }

    fn read_array_at<const LENGTH: usize>(&self, _offset: u64) -> Option<[u8; LENGTH]> {
        None
    }
}

/// How many addresses every address space here covers.
const LENGTH: u64 = u16::MAX as u64 + 1;

/// A capability: the address space's number and length.
#[derive(PartialEq, Debug, Clone, Copy)]
struct Capability {
    number: u64,
    length: u64,
}

impl CapabilityConfig<Capability> for Capability {}

static NEXT_NUMBER: AtomicU64 = AtomicU64::new(u64::MIN);

/// An address space that holds no shard; the suite only places its capability.
struct Space {
    number: u64,
}

impl MachineOwned for Space {}

impl
    CapabilityTable<
        u64,
        MemoryShard<NoBytes>,
        MemoryShard<NoBytes>,
        MemoryError,
        MemoryError,
        MemoryError,
        MemoryError,
    > for Space
{
    fn new() -> Result<Self, MemoryError> {
        Ok(Space {
            number: NEXT_NUMBER.fetch_add(1, Ordering::SeqCst),
        })
    }

    fn create(
        &mut self,
        _identifier: u64,
        _config: MemoryShard<NoBytes>,
    ) -> Result<(), CreateError<MemoryError>> {
        Err(CreateError::Failed(MemoryError::OutOfMemory))
    }

    fn get(&self, _identifier: &u64) -> Option<&MemoryShard<NoBytes>> {
        None
    }

    fn drop(&mut self, _identifier: &u64) {}

    fn duplicate_within(
        &mut self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateWithinError<MemoryError>> {
        Err(DuplicateWithinError::NothingHeld)
    }

    fn duplicate_from(
        &mut self,
        _other: &mut Self,
        _identifier: &u64,
        _new_identifier: u64,
    ) -> Result<(), DuplicateFromError<MemoryError>> {
        Err(DuplicateFromError::NothingHeld)
    }
}

impl AddressSpace<NoBytes> for Space {
    type AddressSpaceCapability = Capability;

    fn len(&self) -> u64 {
        LENGTH
    }

    fn make_capability(&self) -> Capability {
        Capability {
            number: self.number,
            length: LENGTH,
        }
    }

    fn lookup(&self, _address: u64) -> Option<(u64, &MemoryShard<NoBytes>)> {
        None
    }

    fn set_permissions(
        &mut self,
        _address: &u64,
        _permissions: MemoryPermissions,
    ) -> Result<(), SetPermissionsError> {
        Err(SetPermissionsError::NothingHeld)
    }

    fn split(&mut self, _address: &u64, _offset: u64) -> Result<(), SplitError> {
        Err(SplitError::NothingHeld)
    }

    fn presumed_translation_lookaside_buffer_may_overlap(
        &self,
        _core_index: u64,
        _ranges: &[AddressRange],
    ) -> bool {
        true
    }
}

/// Which mistake a wrong version makes; `CORRECT` makes none.
const CORRECT: u8 = 0;
const LOOKUP_ONE_PAST_THE_END: u8 = 1;
const LOOKUP_ONE_BEFORE_THE_START: u8 = 2;
const PLACES_OVER_A_PLACED_ONE: u8 = 3;
const TAKEN_START_FAILS_INSTEAD: u8 = 4;
const DROPS_NOTHING: u8 = 5;
const HOLDS_ONE_WHEN_NEW: u8 = 6;
const DUPLICATES_OVER_A_PLACED_ONE: u8 = 7;
const DUPLICATES_FROM_NOTHING: u8 = 8;
const LOOKUP_GIVES_THE_FIRST_CAPABILITY: u8 = 9;
const DROPS_EVERYTHING: u8 = 10;
const GETS_INSIDE_AN_ADDRESS_SPACE: u8 = 11;
const DUPLICATE_SHORTER: u8 = 12;
const LOOKUP_REPORTS_THE_ADDRESS_AS_START: u8 = 13;
const DROPS_THE_ONE_HOLDING_THE_ADDRESS: u8 = 14;
const REFUSED_PLACEMENT_LEAVES_ONE_BESIDE: u8 = 15;
const REFUSED_DUPLICATE_LEAVES_ONE_BESIDE: u8 = 16;

/// Capabilities under their starts in a `BTreeMap`, with the mistake `WRONG`.
struct Reference<const WRONG: u8> {
    placed: BTreeMap<u64, Capability>,
}

impl<const WRONG: u8> Reference<WRONG> {
    /// Places the capability right after the placed address space that holds `address`, where nothing starts.
    fn place_beside(&mut self, address: u64, capability: Capability) {
        let beside = self
            .lookup(address)
            .map(|(start, placed)| start + placed.length);
        if let Some(beside) = beside.filter(|beside| !self.placed.contains_key(beside)) {
            self.placed.insert(beside, capability);
        }
    }

    fn fits(&self, start: u64, length: u64) -> bool {
        WRONG == PLACES_OVER_A_PLACED_ONE
            || self.placed.iter().all(|(&other, capability)| {
                start + length <= other || other + capability.length <= start
            })
    }
}

impl<const WRONG: u8>
    CapabilityTable<
        u64,
        Capability,
        Capability,
        PlacementError,
        PlacementError,
        PlacementError,
        PlacementError,
    > for Reference<WRONG>
{
    fn new() -> Result<Self, PlacementError> {
        let mut placed = BTreeMap::new();
        if WRONG == HOLDS_ONE_WHEN_NEW {
            placed.insert(
                u64::MIN,
                Capability {
                    number: u64::MAX,
                    length: LENGTH,
                },
            );
        }
        Ok(Reference { placed })
    }

    fn create(
        &mut self,
        identifier: u64,
        config: Capability,
    ) -> Result<(), CreateError<PlacementError>> {
        if self.placed.contains_key(&identifier) {
            return Err(if WRONG == TAKEN_START_FAILS_INSTEAD {
                CreateError::Failed(PlacementError::Overlap)
            } else {
                CreateError::IdentifierTaken
            });
        }
        if !self.fits(identifier, config.length) {
            if WRONG == REFUSED_PLACEMENT_LEAVES_ONE_BESIDE {
                self.place_beside(identifier, config);
            }
            return Err(CreateError::Failed(PlacementError::Overlap));
        }
        self.placed.insert(identifier, config);
        Ok(())
    }

    fn get(&self, identifier: &u64) -> Option<&Capability> {
        if WRONG == GETS_INSIDE_AN_ADDRESS_SPACE {
            return self.lookup(*identifier).map(|(_, capability)| capability);
        }
        self.placed.get(identifier)
    }

    fn drop(&mut self, identifier: &u64) {
        match WRONG {
            DROPS_NOTHING => {}
            DROPS_EVERYTHING => self.placed.clear(),
            DROPS_THE_ONE_HOLDING_THE_ADDRESS => {
                if let Some(start) = self.lookup(*identifier).map(|(start, _)| start) {
                    self.placed.remove(&start);
                }
            }
            _ => {
                self.placed.remove(identifier);
            }
        }
    }

    fn duplicate_within(
        &mut self,
        identifier: &u64,
        new_identifier: u64,
    ) -> Result<(), DuplicateWithinError<PlacementError>> {
        let Some(&capability) = self.placed.get(identifier) else {
            if WRONG == DUPLICATES_FROM_NOTHING && !self.placed.contains_key(&new_identifier) {
                return Ok(());
            }
            return Err(DuplicateWithinError::NothingHeld);
        };
        if self.placed.contains_key(&new_identifier) {
            return Err(DuplicateWithinError::IdentifierTaken);
        }
        if WRONG != DUPLICATES_OVER_A_PLACED_ONE && !self.fits(new_identifier, capability.length) {
            if WRONG == REFUSED_DUPLICATE_LEAVES_ONE_BESIDE {
                self.place_beside(new_identifier, capability);
            }
            return Err(DuplicateWithinError::Failed(PlacementError::Overlap));
        }
        let copied = if WRONG == DUPLICATE_SHORTER {
            Capability {
                length: capability.length - 1,
                ..capability
            }
        } else {
            capability
        };
        self.placed.insert(new_identifier, copied);
        Ok(())
    }

    fn duplicate_from(
        &mut self,
        other: &mut Self,
        identifier: &u64,
        new_identifier: u64,
    ) -> Result<(), DuplicateFromError<PlacementError>> {
        let Some(&capability) = other.placed.get(identifier) else {
            return Err(DuplicateFromError::NothingHeld);
        };
        if self.placed.contains_key(&new_identifier) {
            return Err(DuplicateFromError::IdentifierTaken);
        }
        if !self.fits(new_identifier, capability.length) {
            return Err(DuplicateFromError::Failed(PlacementError::Overlap));
        }
        self.placed.insert(new_identifier, capability);
        Ok(())
    }
}

impl<const WRONG: u8> MemoryCapabilityTable<NoBytes> for Reference<WRONG> {
    type AddressSpace = Space;

    fn lookup(&self, address: u64) -> Option<(u64, &Capability)> {
        if WRONG == LOOKUP_GIVES_THE_FIRST_CAPABILITY {
            let first = self.placed.values().next()?;
            return self
                .placed
                .iter()
                .find(|(start, capability)| {
                    **start <= address && address < **start + capability.length
                })
                .map(|(start, _)| (*start, first));
        }
        self.placed.iter().find_map(|(&start, capability)| {
            let end = start + capability.length;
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
            let reported = if WRONG == LOOKUP_REPORTS_THE_ADDRESS_AS_START {
                address
            } else {
                start
            };
            (first <= address && inside).then_some((reported, capability))
        })
    }
}

fn refuses(test: impl FnOnce()) -> bool {
    catch_unwind(AssertUnwindSafe(test)).is_err()
}

/// Runs every suite function on a version; true for each one that refused it.
fn run_all<const WRONG: u8>() -> Vec<bool> {
    use wcontainers_memory_capability_table_conformance as suite;
    vec![
        refuses(suite::holds_nothing_when_new::<NoBytes, Reference<WRONG>>),
        refuses(
            suite::finds_a_placed_address_space_at_each_of_its_addresses::<NoBytes, Reference<WRONG>>,
        ),
        refuses(suite::refuses_an_address_space_over_a_placed_one::<NoBytes, Reference<WRONG>>),
        refuses(suite::drops_an_address_space::<NoBytes, Reference<WRONG>>),
        refuses(suite::places_one_address_space_at_two_starts::<NoBytes, Reference<WRONG>>),
    ]
}

#[test]
fn passes_the_correct_reference() {
    assert_eq!(run_all::<CORRECT>(), vec![false; 5]);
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
        passed_by::<LOOKUP_ONE_BEFORE_THE_START>(1),
        passed_by::<PLACES_OVER_A_PLACED_ONE>(2),
        passed_by::<TAKEN_START_FAILS_INSTEAD>(2),
        passed_by::<DROPS_NOTHING>(3),
        passed_by::<HOLDS_ONE_WHEN_NEW>(0),
        passed_by::<DUPLICATES_OVER_A_PLACED_ONE>(4),
        passed_by::<DUPLICATES_FROM_NOTHING>(4),
        passed_by::<LOOKUP_GIVES_THE_FIRST_CAPABILITY>(3),
        passed_by::<DROPS_EVERYTHING>(3),
        passed_by::<GETS_INSIDE_AN_ADDRESS_SPACE>(1),
        passed_by::<DUPLICATE_SHORTER>(4),
        passed_by::<LOOKUP_REPORTS_THE_ADDRESS_AS_START>(1),
        passed_by::<DROPS_THE_ONE_HOLDING_THE_ADDRESS>(3),
        passed_by::<REFUSED_PLACEMENT_LEAVES_ONE_BESIDE>(2),
        passed_by::<REFUSED_DUPLICATE_LEAVES_ONE_BESIDE>(4),
    ]
    .into_iter()
    .flatten()
    .collect();
    assert!(
        passed.is_empty(),
        "wrong versions a suite function passed (version, function, every refusal): {passed:?}"
    );
}
