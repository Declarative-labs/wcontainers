//! A kernel core that keeps its address spaces in a `Vec` beside their capabilities and finds them with `==`.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use vstd::prelude::*;
use wcontainers_address_space::{AddressSpace, AddressSpaceCapability, MemoryError, OutOfMemory};
use wcontainers_capability_table::CapabilityTable;
use wcontainers_guest_executor::{Execution, Stop};
use wcontainers_infallible_clone::InfallibleClone;
use wcontainers_kernel_core::{
    AddressSpacesMutError, DestroyAddressSpaceError, KernelCore, KernelMemory, NewError, Task,
    TaskRunner,
};
use wcontainers_logical_core::LogicalCore;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_machine_owned::MachineIdentifier;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_processor::Processor;
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_standard_library_assumptions::GetDisjointMutIndexSpec;
use wcontainers_standard_library_assumptions::{
    fill_array, new_vector, pop_vector, swap_remove_vector, try_push_vector, try_reserve_vector,
};
#[allow(
    unused_imports,
    reason = "only specifications use them, which a build without Verus drops"
)]
use wcontainers_volatile_bytes::VolatileBytes as _;
use wcontainers_volatile_bytes::memory_allocation::MemoryAllocationIdentifier;

verus! {

broadcast use vstd::seq::Seq::to_set_ensures;

/// The logical core type of a machine's processor.
type CoreOf<Machine, Tables> = <<Machine as wcontainers_machine::Machine<
    Tables,
>>::Processor as Processor<
    <Machine as wcontainers_machine::Machine<Tables>>::Memory,
    Tables,
>>::Core;

/// The capability type of the address spaces a task's memory capabilities hold.
type CapabilityOf<Machine, Tables> = wcontainers_logical_core::AddressSpaceCapability<
    <Machine as wcontainers_machine::Machine<Tables>>::Memory,
    Tables,
>;

/// The map from each capability to the address space at the same place, for two lists of one length.
pub open spec fn listed_equal<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
) -> Map<Capability, Space> {
    Map::new(
        capabilities.to_set(),
        |capability: Capability|
            address_spaces[choose|index: int|
                0 <= index < capabilities.len() && capabilities[index] == capability],
    )
}

proof fn lemma_listed_index<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
    index: int,
)
    requires
        capabilities.no_duplicates(),
        0 <= index < capabilities.len(),
    ensures
        listed_equal(capabilities, address_spaces).contains_key(capabilities[index]),
        listed_equal(capabilities, address_spaces).index(capabilities[index])
            == address_spaces[index],
{
    let capability = capabilities[index];
    let chosen = choose|other: int|
        0 <= other < capabilities.len() && capabilities[other] == capability;
    assert(0 <= chosen < capabilities.len() && capabilities[chosen] == capability);
    assert(chosen == index);
}

proof fn lemma_listed_push<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
    capability: Capability,
    address_space: Space,
)
    requires
        capabilities.no_duplicates(),
        capabilities.len() == address_spaces.len(),
        !capabilities.contains(capability),
    ensures
        capabilities.push(capability).no_duplicates(),
        listed_equal(capabilities.push(capability), address_spaces.push(address_space))
            == listed_equal(capabilities, address_spaces).insert(capability, address_space),
{
    let longer = capabilities.push(capability);
    let spaces = address_spaces.push(address_space);
    assert forall|first: int, second: int|
        0 <= first < longer.len() && 0 <= second < longer.len() && first
            != second implies longer[first] != longer[second] by {
        if first == capabilities.len() {
            assert(capabilities[second] == longer[second]);
        } else if second == capabilities.len() {
            assert(capabilities[first] == longer[first]);
        }
    }
    let before = listed_equal(capabilities, address_spaces);
    let after = listed_equal(longer, spaces);
    assert forall|other: Capability| #[trigger] after.contains_key(other) implies after.index(other)
        == before.insert(capability, address_space).index(other) && before.insert(
        capability,
        address_space,
    ).contains_key(other) by {
        let index = choose|index: int| 0 <= index < longer.len() && longer[index] == other;
        lemma_listed_index(longer, spaces, index);
        if index < capabilities.len() {
            lemma_listed_index(capabilities, address_spaces, index);
        }
    }
    assert forall|other: Capability| #[trigger]
        before.insert(capability, address_space).contains_key(other) implies after.contains_key(
        other,
    ) by {
        if other == capability {
            lemma_listed_index(longer, spaces, capabilities.len() as int);
        } else {
            let index = choose|index: int|
                0 <= index < capabilities.len() && capabilities[index] == other;
            lemma_listed_index(longer, spaces, index);
        }
    }
    assert(after =~= before.insert(capability, address_space));
}

/// How many places both lists have.
pub open spec fn paired<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
) -> int {
    if capabilities.len() <= address_spaces.len() {
        capabilities.len() as int
    } else {
        address_spaces.len() as int
    }
}

/// The map from each capability to the address space at the same place, over the places both lists have.
pub open spec fn listed<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
) -> Map<Capability, Space> {
    let length = paired(capabilities, address_spaces);
    listed_equal(capabilities.take(length), address_spaces.take(length))
}

proof fn lemma_take_keeps_no_duplicates<Capability>(capabilities: Seq<Capability>, length: int)
    requires
        capabilities.no_duplicates(),
        0 <= length <= capabilities.len(),
    ensures
        capabilities.take(length).no_duplicates(),
{
    assert forall|first: int, second: int|
        0 <= first < length && 0 <= second < length && first != second implies capabilities.take(
        length,
    )[first] != capabilities.take(length)[second] by {
        assert(capabilities.take(length)[first] == capabilities[first]);
        assert(capabilities.take(length)[second] == capabilities[second]);
    }
}

proof fn lemma_listed_at<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
    index: int,
)
    requires
        capabilities.no_duplicates(),
        0 <= index < paired(capabilities, address_spaces),
    ensures
        listed(capabilities, address_spaces).contains_key(capabilities[index]),
        listed(capabilities, address_spaces).index(capabilities[index]) == address_spaces[index],
{
    let length = paired(capabilities, address_spaces);
    lemma_take_keeps_no_duplicates(capabilities, length);
    assert(capabilities.take(length)[index] == capabilities[index]);
    assert(address_spaces.take(length)[index] == address_spaces[index]);
    lemma_listed_index(capabilities.take(length), address_spaces.take(length), index);
}

proof fn lemma_listed_absent<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
    capability: Capability,
)
    requires
        capabilities.no_duplicates(),
        !capabilities.contains(capability) || exists|index: int|
            paired(capabilities, address_spaces) <= index < capabilities.len()
                && capabilities[index] == capability,
    ensures
        !listed(capabilities, address_spaces).contains_key(capability),
{
    let length = paired(capabilities, address_spaces);
    if listed(capabilities, address_spaces).contains_key(capability) {
        assert(capabilities.take(length).contains(capability));
        let at = choose|at: int| 0 <= at < length && capabilities.take(length)[at] == capability;
        assert(capabilities[at] == capability);
        if capabilities.contains(capability) {
            let other = choose|other: int|
                length <= other < capabilities.len() && capabilities[other] == capability;
            assert(at != other);
        }
    }
}

proof fn lemma_listed_append<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
    capability: Capability,
    address_space: Space,
)
    requires
        capabilities.no_duplicates(),
        capabilities.len() == address_spaces.len(),
        !capabilities.contains(capability),
    ensures
        capabilities.push(capability).no_duplicates(),
        listed(capabilities.push(capability), address_spaces.push(address_space)) == listed(
            capabilities,
            address_spaces,
        ).insert(capability, address_space),
{
    assert(capabilities.take(capabilities.len() as int) =~= capabilities);
    assert(address_spaces.take(address_spaces.len() as int) =~= address_spaces);
    assert(capabilities.push(capability).take((capabilities.len() + 1) as int)
        =~= capabilities.push(capability));
    assert(address_spaces.push(address_space).take((address_spaces.len() + 1) as int)
        =~= address_spaces.push(address_space));
    lemma_listed_push(capabilities, address_spaces, capability, address_space);
}

proof fn lemma_listed_paired<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
)
    requires
        capabilities.no_duplicates(),
    ensures
        capabilities.take(paired(capabilities, address_spaces)).no_duplicates(),
        listed(
            capabilities.take(paired(capabilities, address_spaces)),
            address_spaces.take(paired(capabilities, address_spaces)),
        ) == listed(capabilities, address_spaces),
{
    let length = paired(capabilities, address_spaces);
    lemma_take_keeps_no_duplicates(capabilities, length);
    assert(capabilities.take(length).take(length) =~= capabilities.take(length));
    assert(address_spaces.take(length).take(length) =~= address_spaces.take(length));
}

proof fn lemma_listed_whole<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
)
    requires
        capabilities.len() == address_spaces.len(),
    ensures
        listed(capabilities, address_spaces) == listed_equal(capabilities, address_spaces),
{
    assert(capabilities.take(capabilities.len() as int) =~= capabilities);
    assert(address_spaces.take(address_spaces.len() as int) =~= address_spaces);
}

proof fn lemma_listed_swap_remove<Capability, Space>(
    capabilities: Seq<Capability>,
    address_spaces: Seq<Space>,
    index: int,
)
    requires
        capabilities.no_duplicates(),
        capabilities.len() == address_spaces.len(),
        0 <= index < capabilities.len(),
    ensures
        capabilities.update(index, capabilities.last()).drop_last().no_duplicates(),
        listed(
            capabilities.update(index, capabilities.last()).drop_last(),
            address_spaces.update(index, address_spaces.last()).drop_last(),
        ) == listed(capabilities, address_spaces).remove(capabilities[index]),
{
    let last = capabilities.len() - 1;
    let shorter = capabilities.update(index, capabilities.last()).drop_last();
    let spaces = address_spaces.update(index, address_spaces.last()).drop_last();
    assert forall|at: int| 0 <= at < shorter.len() && at != index implies #[trigger] shorter[at]
        == capabilities[at] && spaces[at] == address_spaces[at] by {}
    assert(index < shorter.len() ==> shorter[index] == capabilities[last] && spaces[index]
        == address_spaces[last]);
    assert forall|first: int, second: int|
        0 <= first < shorter.len() && 0 <= second < shorter.len() && first
            != second implies shorter[first] != shorter[second] by {
        let a = if first == index {
            last
        } else {
            first
        };
        let b = if second == index {
            last
        } else {
            second
        };
        assert(shorter[first] == capabilities[a]);
        assert(shorter[second] == capabilities[b]);
    }
    lemma_listed_whole(capabilities, address_spaces);
    lemma_listed_whole(shorter, spaces);
    let gone = capabilities[index];
    let before = listed_equal(capabilities, address_spaces);
    let after = listed_equal(shorter, spaces);
    assert forall|other: Capability| #[trigger] after.contains_key(other) implies before.remove(
        gone,
    ).contains_key(other) && after.index(other) == before.remove(gone).index(other) by {
        let at = choose|at: int| 0 <= at < shorter.len() && shorter[at] == other;
        let old_at = if at == index {
            last
        } else {
            at
        };
        assert(capabilities[old_at] == other);
        assert(old_at != index);
        lemma_listed_index(shorter, spaces, at);
        lemma_listed_index(capabilities, address_spaces, old_at);
    }
    assert forall|other: Capability| #[trigger]
        before.remove(gone).contains_key(other) implies after.contains_key(other) by {
        let old_at = choose|old_at: int|
            0 <= old_at < capabilities.len() && capabilities[old_at] == other;
        assert(old_at != index);
        let at = if old_at == last {
            index
        } else {
            old_at
        };
        assert(shorter[at] == other);
    }
    assert(after =~= before.remove(gone));
}

/// Cuts both lists to the length both have.
fn pair_up<Capability, Space>(lists: &mut AddressSpaceLists<Capability, Space>)
    ensures
        final(lists).capabilities@ == old(lists).capabilities@.take(
            paired(old(lists).capabilities@, old(lists).address_spaces@),
        ),
        final(lists).address_spaces@ == old(lists).address_spaces@.take(
            paired(old(lists).capabilities@, old(lists).address_spaces@),
        ),
        final(lists).destroyed@ == old(lists).destroyed@,
    no_unwind
{
    let ghost length = paired(old(lists).capabilities@, old(lists).address_spaces@);
    proof {
        assert(lists.capabilities@ =~= old(lists).capabilities@.take(
            lists.capabilities@.len() as int,
        ));
        assert(lists.address_spaces@ =~= old(lists).address_spaces@.take(
            lists.address_spaces@.len() as int,
        ));
    }
    // VERUS: no `no_unwind` on vstd's description of `Vec::truncate`, so the extra elements are popped one by one.
    while lists.capabilities.len() > lists.address_spaces.len()
        invariant
            length == paired(old(lists).capabilities@, old(lists).address_spaces@),
            length <= lists.capabilities@.len() <= old(lists).capabilities@.len(),
            lists.capabilities@ == old(lists).capabilities@.take(lists.capabilities@.len() as int),
            lists.address_spaces@ == old(lists).address_spaces@,
            lists.destroyed@ == old(lists).destroyed@,
        decreases lists.capabilities@.len(),
    {
        let _ = pop_vector(&mut lists.capabilities);
        proof {
            assert(lists.capabilities@ =~= old(lists).capabilities@.take(
                lists.capabilities@.len() as int,
            ));
        }
    }
    while lists.address_spaces.len() > lists.capabilities.len()
        invariant
            length == paired(old(lists).capabilities@, old(lists).address_spaces@),
            length <= lists.address_spaces@.len() <= old(lists).address_spaces@.len(),
            lists.capabilities@.len() == length,
            lists.address_spaces@ == old(lists).address_spaces@.take(
                lists.address_spaces@.len() as int,
            ),
            lists.capabilities@ == old(lists).capabilities@.take(length),
            lists.destroyed@ == old(lists).destroyed@,
        decreases lists.address_spaces@.len(),
    {
        let _ = pop_vector(&mut lists.address_spaces);
        proof {
            assert(lists.address_spaces@ =~= old(lists).address_spaces@.take(
                lists.address_spaces@.len() as int,
            ));
        }
    }
    proof {
        assert(lists.address_spaces@.len() == length);
    }
}

/// Finds where a capability of the machine is in a list of capabilities of the machine.
fn position<Capability: AddressSpaceCapability>(
    capabilities: &[Capability],
    capability: &Capability,
) -> (found: Option<usize>)
    requires
        forall|index: int|
            0 <= index < capabilities@.len() ==> (#[trigger] capabilities@[index]).machine()
                == capability.machine(),
    ensures
        match found {
            Some(index) => index < capabilities@.len() && capabilities@[index as int]
                == *capability,
            None => !capabilities@.contains(*capability),
        },
    no_unwind
{
    let mut index = usize::MIN;
    while index < capabilities.len()
        invariant
            index <= capabilities@.len(),
            forall|other: int|
                0 <= other < capabilities@.len() ==> (#[trigger] capabilities@[other]).machine()
                    == capability.machine(),
            forall|other: int|
                0 <= other < index ==> #[trigger] capabilities@[other] != *capability,
        decreases capabilities@.len() - index,
    {
        if capabilities[index].eq(capability) {
            return Some(index);
        }
        index += 1;
    }
    None
}

/// The capabilities of the live address spaces and the address spaces at the same places, and the capabilities of the destroyed ones.
struct AddressSpaceLists<Capability, Space> {
    capabilities: Vec<Capability>,
    address_spaces: Vec<Space>,
    destroyed: Vec<Capability>,
}

/// Why the kernel core could not make an address space.
pub enum CreateAddressSpaceError {
    Memory(OutOfMemory),
    CapabilityGivenBefore,
    ListOutOfMemory,
}

/// The machine's memory and the address spaces made from it.
struct AddressSpaceTable<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> {
    memory: Machine::Memory,
    lists: AddressSpaceLists<CapabilityOf<Machine, Tables>, Tables::AddressSpace>,
}

/// A kernel core: the address spaces of its tasks, and the share of each allocation it counts.
pub struct VecKernelCore<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> {
    table: AddressSpaceTable<Machine, Tables>,
    #[allow(dead_code, reason = "only Verus reads a ghost field")]
    expected_shares: Ghost<spec_fn(MemoryAllocationIdentifier) -> real>,
}

impl<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> AddressSpaceTable<Machine, Tables> {
    #[verifier::type_invariant]
    spec fn is_well_listed(&self) -> bool {
        &&& Tables::type_requirements()
        &&& <Tables::AddressSpace>::type_requirements()
        &&& self.lists.capabilities@.no_duplicates()
        &&& forall|index: int|
            0 <= index < self.lists.capabilities@.len() ==> (
            #[trigger] self.lists.capabilities@[index]).machine() == self.memory.machine()
        &&& forall|index: int|
            0 <= index < self.lists.destroyed@.len() ==> (
            #[trigger] self.lists.destroyed@[index]).machine() == self.memory.machine()
    }
}

impl<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> MachineOwned for VecKernelCore<Machine, Tables> {
    closed spec fn machine(&self) -> MachineIdentifier {
        self.table.memory.machine()
    }
}

impl<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> KernelMemory<Machine> for VecKernelCore<Machine, Tables> {
    type MemoryCapabilities = Tables;

    type CreateAddressSpaceError = CreateAddressSpaceError;

    closed spec fn address_spaces(&self) -> Map<
        CapabilityOf<Machine, Tables>,
        Tables::AddressSpace,
    > {
        listed(self.table.lists.capabilities@, self.table.lists.address_spaces@)
    }

    closed spec fn destroyed_capabilities(&self) -> Set<CapabilityOf<Machine, Tables>> {
        self.table.lists.destroyed@.to_set()
    }

    closed spec fn expected_allocation_share(
        &self,
        allocation: MemoryAllocationIdentifier,
    ) -> real {
        (self.expected_shares@)(allocation)
    }

    fn create_address_space(&mut self) -> (created: Result<
        CapabilityOf<Machine, Tables>,
        CreateAddressSpaceError,
    >) {
        proof {
            use_type_invariant(&self.table);
        }
        let made = match <Tables::AddressSpace>::new(&self.table.memory) {
            Ok(made) => made,
            Err(error) => return Err(CreateAddressSpaceError::Memory(error)),
        };
        proof {
            made.lemma_ensures_on_new(&self.table.memory);
            made.lemma_always_true();
        }
        let capability = made.as_capability().clone();
        // VERUS: no mutable borrow of a field of a type with a type invariant, so the lists are taken out and put back.
        let mut lists = AddressSpaceLists {
            capabilities: new_vector(),
            address_spaces: new_vector(),
            destroyed: new_vector(),
        };
        core::mem::swap(&mut self.table.lists, &mut lists);
        let ghost taken = lists;
        // VERUS: a type invariant cannot keep the two lists one length while `address_spaces_mut` lends the
        // address spaces, so both are cut to the length both have.
        pair_up(&mut lists);
        proof {
            lemma_listed_paired(taken.capabilities@, taken.address_spaces@);
            assert forall|index: int| 0 <= index < lists.capabilities@.len() implies (
            #[trigger] lists.capabilities@[index]).machine() == self.table.memory.machine() by {
                assert(lists.capabilities@[index] == taken.capabilities@[index]);
            }
        }
        if position(lists.capabilities.as_slice(), &capability).is_some() || position(
            lists.destroyed.as_slice(),
            &capability,
        ).is_some() {
            core::mem::swap(&mut self.table.lists, &mut lists);
            return Err(CreateAddressSpaceError::CapabilityGivenBefore);
        }
        let copy = capability.clone();
        proof {
            lemma_listed_append(lists.capabilities@, lists.address_spaces@, capability, made);
            lemma_listed_absent(lists.capabilities@, lists.address_spaces@, capability);
        }
        let ghost cut = lists;
        if try_push_vector(&mut lists.capabilities, copy).is_err() {
            core::mem::swap(&mut self.table.lists, &mut lists);
            return Err(CreateAddressSpaceError::ListOutOfMemory);
        }
        if try_push_vector(&mut lists.address_spaces, made).is_err() {
            let _ = pop_vector(&mut lists.capabilities);
            proof {
                assert(lists.capabilities@ =~= cut.capabilities@);
            }
            core::mem::swap(&mut self.table.lists, &mut lists);
            return Err(CreateAddressSpaceError::ListOutOfMemory);
        }
        proof {
            assert(lists.capabilities@.last() == capability);
            assert forall|index: int| 0 <= index < lists.capabilities@.len() implies (
            #[trigger] lists.capabilities@[index]).machine() == self.table.memory.machine() by {
                if index < lists.capabilities@.len() - 1 {
                    assert(lists.capabilities@[index] == cut.capabilities@[index]);
                }
            }
        }
        core::mem::swap(&mut self.table.lists, &mut lists);
        proof {
            lemma_listed_at(
                self.table.lists.capabilities@,
                self.table.lists.address_spaces@,
                self.table.lists.capabilities@.len() - 1,
            );
        }
        Ok(capability)
    }

    #[verifier::loop_isolation(false)]
    fn address_spaces_mut<const N: usize>(
        &mut self,
        capabilities: [&CapabilityOf<Machine, Tables>; N],
    ) -> (address_spaces: Result<[&mut Tables::AddressSpace; N], AddressSpacesMutError>) {
        proof {
            use_type_invariant(&self.table);
        }
        let ghost before = *self;
        let ghost final_self = *final(self);
        proof {
            // Names the map through the trait, so the types in the requires meet the types here.
            let _ = <Self as KernelMemory<Machine>>::address_spaces(&before);
            assert(forall|index: int|
                #![trigger capabilities[index]]
                0 <= index < N ==> capabilities[index].machine() == before.table.memory.machine());
        }
        let ghost names = self.table.lists.capabilities@;
        let ghost spaces = self.table.lists.address_spaces@;
        let mut positions: [usize; N] = fill_array(usize::MIN);
        let mut missing: Option<usize> = None;
        let mut next = usize::MIN;
        while next < N
            invariant
                0 <= next <= N,
                *self == before,
                forall|i: int|
                    #![trigger positions@[i]]
                    0 <= i < next ==> positions@[i] < paired(names, spaces)
                        && names[positions@[i] as int] == *capabilities@[i],
                missing matches Some(at) ==> at < N && !listed(names, spaces).contains_key(
                    *capabilities@[at as int],
                ),
            decreases N - next,
        {
            let found = position(self.table.lists.capabilities.as_slice(), capabilities[next]);
            match found {
                Some(index) if index < self.table.lists.address_spaces.len() => {
                    positions[next] = index;
                },
                _ => {
                    proof {
                        lemma_listed_absent(names, spaces, *capabilities@[next as int]);
                    }
                    missing = Some(next);
                    break;
                },
            }
            next += 1;
        }
        if missing.is_some() {
            proof {
                let at = missing->Some_0;
                assert(!<Self as KernelMemory<Machine>>::address_spaces(&before).contains_key(
                    *capabilities[at as int],
                ));
                assert(<Self as KernelMemory<Machine>>::address_spaces(&final_self)
                    == <Self as KernelMemory<Machine>>::address_spaces(&before));
            }
            return Err(AddressSpacesMutError::AddressSpaceNotFound);
        }
        proof {
            assert(next == N);
        }
        let ghost after = final_self.table.lists.address_spaces@;
        let found = match self.table.lists.address_spaces.as_mut_slice().get_disjoint_mut(
            positions,
        ) {
            Ok(found) => found,
            Err(core::slice::GetDisjointMutError::IndexOutOfBounds) => {
                proof {
                    let i = choose|i: int|
                        0 <= i < N && !GetDisjointMutIndexSpec::spec_is_in_bounds(
                            &positions@[i],
                            before.table.lists.address_spaces.len(),
                        );
                    assert(positions@[i] < paired(names, spaces));
                    assert(after =~= spaces);
                }
                return Err(AddressSpacesMutError::AddressSpaceNotFound);
            },
            Err(core::slice::GetDisjointMutError::OverlappingIndices) => {
                proof {
                    let (i, j) = choose|i: int, j: int|
                        0 <= i < j < N && GetDisjointMutIndexSpec::spec_is_overlapping(
                            &positions@[j],
                            &positions@[i],
                        );
                    assert(*capabilities[i] == *capabilities[j]);
                    assert(after =~= spaces);
                }
                return Err(AddressSpacesMutError::OverlappingCapabilities);
            },
        };
        proof {
            assert(after.len() == spaces.len());
            assert(paired(names, after) == paired(names, spaces));
            assert forall|i: int, j: int| 0 <= i < j < N implies *#[trigger] capabilities@[i]
                != *#[trigger] capabilities@[j] by {
                assert(!GetDisjointMutIndexSpec::spec_is_overlapping(
                    &positions@[j],
                    &positions@[i],
                ));
                assert(names.no_duplicates());
            }
            assert forall|i: int| 0 <= i < N implies listed(names, spaces).contains_key(
                *#[trigger] capabilities@[i],
            ) && *found@[i] == listed(names, spaces).index(*capabilities@[i]) && listed(
                names,
                after,
            ).index(*capabilities@[i]) == *final(found@[i]) by {
                lemma_listed_at(names, spaces, positions@[i] as int);
                lemma_listed_at(names, after, positions@[i] as int);
            }
            assert forall|capability|
                listed(names, after).contains_key(capability) == listed(names, spaces).contains_key(
                    capability,
                ) by {
                let length = paired(names, spaces);
                if listed(names, spaces).contains_key(capability) {
                    let at = choose|at: int|
                        0 <= at < length && names.take(length)[at] == capability;
                    assert(names[at] == capability);
                    lemma_listed_at(names, after, at);
                }
                if listed(names, after).contains_key(capability) {
                    let at = choose|at: int|
                        0 <= at < length && names.take(length)[at] == capability;
                    assert(names[at] == capability);
                    lemma_listed_at(names, spaces, at);
                }
            }
            assert(listed(names, after).dom() =~= listed(names, spaces).dom());
            assert forall|capability|
                listed(names, spaces).contains_key(capability) && (forall|i: int|
                    #![trigger capabilities@[i]]
                    0 <= i < N ==> *capabilities@[i] != capability) implies #[trigger] listed(
                names,
                after,
            ).index(capability) == listed(names, spaces).index(capability) by {
                let length = paired(names, spaces);
                let at = choose|at: int| 0 <= at < length && names.take(length)[at] == capability;
                assert(names[at] == capability);
                assert forall|i: int| 0 <= i < N implies !GetDisjointMutIndexSpec::spec_contains(
                    &positions@[i],
                    at,
                ) by {
                    if positions@[i] == at {
                        assert(*capabilities@[i] == capability);
                    }
                }
                assert(after[at] == spaces[at]);
                lemma_listed_at(names, spaces, at);
                lemma_listed_at(names, after, at);
            }
        }
        Ok(found)
    }

    fn destroy_address_space(&mut self, capability: &CapabilityOf<Machine, Tables>) -> (destroyed:
        Result<(), DestroyAddressSpaceError>) {
        proof {
            use_type_invariant(&self.table);
            let length = paired(self.table.lists.capabilities@, self.table.lists.address_spaces@);
            assert(self.table.lists.capabilities@.take(length).contains(*capability));
            let index = choose|index: int|
                0 <= index < length && self.table.lists.capabilities@.take(length)[index]
                    == *capability;
            assert(self.table.lists.capabilities@[index] == *capability);
            assert(self.table.lists.capabilities@[index].machine() == self.table.memory.machine());
        }
        // VERUS: no mutable borrow of a field of a type with a type invariant, so the lists are taken out and put back.
        let mut lists = AddressSpaceLists {
            capabilities: new_vector(),
            address_spaces: new_vector(),
            destroyed: new_vector(),
        };
        core::mem::swap(&mut self.table.lists, &mut lists);
        let ghost taken = lists;
        // VERUS: a type invariant cannot keep the two lists one length while `address_spaces_mut` lends the
        // address spaces, so both are cut to the length both have.
        pair_up(&mut lists);
        proof {
            lemma_listed_paired(taken.capabilities@, taken.address_spaces@);
            assert forall|other: int| 0 <= other < lists.capabilities@.len() implies (
            #[trigger] lists.capabilities@[other]).machine() == self.table.memory.machine() by {
                assert(lists.capabilities@[other] == taken.capabilities@[other]);
            }
        }
        let index = match position(lists.capabilities.as_slice(), capability) {
            Some(index) => index,
            None => {
                proof {
                    lemma_listed_absent(lists.capabilities@, lists.address_spaces@, *capability);
                }
                vstd::pervasive::unreached()
            },
        };
        let copy = capability.clone();
        let ghost cut = lists;
        proof {
            lemma_listed_swap_remove(lists.capabilities@, lists.address_spaces@, index as int);
        }
        if try_push_vector(&mut lists.destroyed, copy).is_err() {
            core::mem::swap(&mut self.table.lists, &mut lists);
            return Err(DestroyAddressSpaceError::OutOfMemory);
        }
        let _ = swap_remove_vector(&mut lists.capabilities, index);
        let _ = swap_remove_vector(&mut lists.address_spaces, index);
        proof {
            assert forall|other: int| 0 <= other < lists.capabilities@.len() implies (
            #[trigger] lists.capabilities@[other]).machine() == self.table.memory.machine() by {
                if other == index {
                    assert(lists.capabilities@[other] == cut.capabilities@.last());
                } else {
                    assert(lists.capabilities@[other] == cut.capabilities@[other]);
                }
            }
            assert forall|other: int| 0 <= other < lists.destroyed@.len() implies (
            #[trigger] lists.destroyed@[other]).machine() == self.table.memory.machine() by {
                if other < old(self).table.lists.destroyed@.len() {
                    assert(lists.destroyed@[other] == old(self).table.lists.destroyed@[other]);
                }
            }
        }
        core::mem::swap(&mut self.table.lists, &mut lists);
        proof {
            assert(self.table.lists.destroyed@.to_set() =~= old(
                self,
            ).table.lists.destroyed@.to_set().insert(*capability)) by {
                assert forall|other| #[trigger]
                    self.table.lists.destroyed@.to_set().contains(other) == old(
                        self,
                    ).table.lists.destroyed@.to_set().insert(*capability).contains(other) by {
                    if other == *capability {
                        assert(self.table.lists.destroyed@[self.table.lists.destroyed@.len() - 1]
                            == other);
                    }
                    if old(self).table.lists.destroyed@.contains(other) {
                        let at = choose|at: int|
                            0 <= at < old(self).table.lists.destroyed@.len() && old(
                                self,
                            ).table.lists.destroyed@[at] == other;
                        assert(self.table.lists.destroyed@[at] == other);
                    }
                    if self.table.lists.destroyed@.contains(other) && other != *capability {
                        let at = choose|at: int|
                            0 <= at < self.table.lists.destroyed@.len()
                                && self.table.lists.destroyed@[at] == other;
                        assert(at < old(self).table.lists.destroyed@.len());
                    }
                }
            }
        }
        Ok(())
    }
}

/// A logical core, and whether its last stop was accounted for; only the core is run-time data.
pub struct LogicalCoreRunner<Core> {
    core: Core,
    accounted: Ghost<bool>,
}

/// The share of each allocation after the changes a log gained were counted.
pub open spec fn counted_shares(
    shares: spec_fn(MemoryAllocationIdentifier) -> real,
    earlier: Seq<wcontainers_memory::allocation_log::MemoryAllocationChange>,
    later: Seq<wcontainers_memory::allocation_log::MemoryAllocationChange>,
) -> spec_fn(MemoryAllocationIdentifier) -> real {
    |allocation: MemoryAllocationIdentifier|
        shares(allocation) + wcontainers_memory::allocation_log::allocation_count_change(
            later.skip(earlier.len() as int),
            allocation,
        ) as real
}

proof fn lemma_keeps_dropped<Memory: wcontainers_memory::Memory, Space: AddressSpace<Memory>>(
    before: Space,
    after: Space,
)
    requires
        before.ensures_on_change(&after),
        forall|address: u64| #[trigger]
            before.state().contains_key(address) ==> after.state().contains_key(address),
    ensures
        after.dropped_memory_shards() == before.dropped_memory_shards(),
        after.capability() == before.capability(),
{
    before.lemma_ensures_on_change(&after);
    let gone = before.state().dom().filter(|address: u64| !after.state().contains_key(address));
    assert(gone =~= Set::empty());
    let fresh = gone.map(
        |address: u64|
            wcontainers_address_space::DroppedMemoryShardIdentifier {
                address,
                drop_epoch: before.next_drop_epoch(),
            },
    );
    assert(fresh =~= Set::empty()) by {
        assert forall|dropped: wcontainers_address_space::DroppedMemoryShardIdentifier|
            !fresh.contains(dropped) by {
            gone.lemma_map_contains(
                |address: u64|
                    wcontainers_address_space::DroppedMemoryShardIdentifier {
                        address,
                        drop_epoch: before.next_drop_epoch(),
                    },
                dropped,
            );
        }
    }
    assert(before.dropped_memory_shards().union_prefer_right(
        Map::new(
            fresh,
            |dropped: wcontainers_address_space::DroppedMemoryShardIdentifier|
                before.state().index(dropped.address),
        ),
    ) =~= before.dropped_memory_shards());
}

proof fn lemma_prefix_of_itself(
    log: Seq<wcontainers_memory::allocation_log::MemoryAllocationChange>,
)
    ensures
        log.is_prefix_of(log),
{
    assert(log =~= log.subrange(0, log.len() as int));
}

impl<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> TaskRunner<
    Machine::Memory,
    Tables,
    CoreOf<Machine, Tables>,
    Machine,
    VecKernelCore<Machine, Tables>,
> for LogicalCoreRunner<CoreOf<Machine, Tables>> {
    closed spec fn logical_core(&self) -> CoreOf<Machine, Tables> {
        self.core
    }

    closed spec fn last_stop_is_accounted_for(&self) -> bool {
        self.accounted@
    }

    proof fn lemma_account_for_stop(
        tracked &mut self,
        tracked kernel: &VecKernelCore<Machine, Tables>,
    ) {
        self.accounted = Ghost(
            forall|allocation: MemoryAllocationIdentifier| #[trigger]
                kernel.expected_allocation_share(allocation)
                    == wcontainers_kernel_core::address_spaces_allocation_share::<
                    Machine::Memory,
                    _,
                    _,
                >(kernel.address_spaces(), allocation),
        );
    }

    proof fn lemma_index_is_unique(tracked &mut self, tracked other: &Self) {
        self.core.lemma_index_is_unique(&other.core);
    }

    proof fn borrow_logical_core(tracked &self) -> (tracked core: &CoreOf<Machine, Tables>) {
        &self.core
    }

    fn core_index(&self) -> (core_index: u64) {
        self.core.core_index()
    }

    fn kind(&self) -> (kind: <CoreOf<Machine, Tables> as LogicalCore<
        Machine::Memory,
        Tables,
    >>::Kind) {
        self.core.kind()
    }

    fn run<
        Architecture: wcontainers_processor_architecture::ProcessorArchitecture,
        Flag: wcontainers_interrupter::InterruptFlag,
        Run: Execution<Architecture, Machine::Memory, Flag>,
        PreciseSet: wcontainers_precise_instruction_set::PreciseInstructionSet<Architecture>,
    >(
        &mut self,
        task: &mut Task<Tables, Architecture::ProcessorState>,
        execution: Run,
        precise_instruction_set: &PreciseSet,
    ) -> (ran: Stop<Flag::InterruptReceipt>) where
        Architecture::PreciseInstruction: wcontainers_processor_architecture::InstructionBehavior<
            Architecture,
        >,
     {
        let ran = match &mut task.saved_processor_state {
            Some(processor_state) => execution.run(
                &mut self.core,
                &mut task.memory_writer,
                &task.memory_capabilities,
                precise_instruction_set,
                processor_state,
            ),
            None => vstd::pervasive::unreached(),
        };
        self.accounted = Ghost(false);
        ran
    }

    fn set_memory_capabilities<'capabilities>(
        &mut self,
        memory_capabilities: &'capabilities Tables,
        address_spaces: &mut [&mut Tables::AddressSpace],
    ) -> (missing: Option<&'capabilities CapabilityOf<Machine, Tables>>) {
        self.core.set_memory_capabilities(memory_capabilities, address_spaces)
    }

    fn borrow_for_read<'memory>(
        &'memory mut self,
        memory_writer: &'memory mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
        address: u64,
        length: u64,
        access: wcontainers_memory_shard::Access,
    ) -> (borrowed: Result<
        <CoreOf<Machine, Tables> as LogicalCore<Machine::Memory, Tables>>::ReadOnlyBytes<'memory>,
        wcontainers_logical_core::BorrowForReadError,
    >) {
        self.core.borrow_for_read(memory_writer, address, length, access)
    }

    fn borrow_for_write<'memory>(
        &'memory mut self,
        memory_writer: &'memory mut wcontainers_volatile_bytes::memory_writer::MemoryWriter,
        address: u64,
        length: u64,
    ) -> (borrowed: Result<
        <CoreOf<Machine, Tables> as LogicalCore<Machine::Memory, Tables>>::WritableBytes<'memory>,
        wcontainers_logical_core::BorrowForWriteError,
    >) {
        self.core.borrow_for_write(memory_writer, address, length)
    }

    fn invalidate_translation_lookaside_buffer(
        &mut self,
        address_spaces: &mut [wcontainers_logical_core::AddressSpaceRanges<
            '_,
            Tables::AddressSpace,
        >],
    ) {
        self.core.invalidate_translation_lookaside_buffer(address_spaces)
    }

    fn allocate_and_place(
        &mut self,
        kernel: &mut VecKernelCore<Machine, Tables>,
        capability: &CapabilityOf<Machine, Tables>,
        address: u64,
        length: u64,
        permissions: wcontainers_memory_shard::MemoryPermissions,
    ) -> (placed: Result<(), MemoryError>) {
        proof {
            use_type_invariant(&kernel.table);
            // Names the map through the trait, so the types in the requires meet the types here.
            let _ = <VecKernelCore<Machine, Tables> as KernelMemory<Machine>>::address_spaces(
                &*kernel,
            );
        }
        let ghost log_before = self.core.allocation_log_sequence();
        let ghost shares = kernel.expected_shares@;
        let ghost before = kernel.address_spaces().index(*capability);
        proof {
            before.lemma_always_true();
            assert(kernel.address_spaces().insert(*capability, before) =~= kernel.address_spaces());
        }
        if address > capability.len() || length > capability.len() - address {
            proof {
                kernel.expected_shares = Ghost(
                    counted_shares(shares, log_before, self.core.allocation_log_sequence()),
                );
            }
            return Err(MemoryError::OutsideAddressSpace);
        }
        let ghost core_before = self.core;
        let view = match self.core.allocate(length) {
            Ok(view) => view,
            Err(_error) => {
                proof {
                    assert(wcontainers_kernel_core::allocates(
                        core_before,
                        self.core,
                        length,
                        Err(_error),
                    ));
                    lemma_prefix_of_itself(core_before.allocation_log_sequence());
                    kernel.expected_shares = Ghost(
                        counted_shares(shares, log_before, self.core.allocation_log_sequence()),
                    );
                }
                return Err(MemoryError::OutOfMemory);
            },
        };
        let ghost core_allocated = self.core;
        let ghost allocated_view = view;
        let shard = wcontainers_memory_shard::MemoryShard { backing: view, permissions };
        let wanted = [capability];
        let spaces = match kernel.address_spaces_mut(wanted) {
            Ok(spaces) => spaces,
            Err(_) => {
                proof {
                    assert(*wanted[0] == *capability);
                }
                vstd::pervasive::unreached()
            },
        };
        let [space] = spaces;
        let ghost space_before = *space;
        let created = space.create(address, shard);
        proof {
            space_before.lemma_ensures_on_change(&*space);
            assert forall|kept_address: u64| #[trigger]
                space_before.state().contains_key(kept_address) implies space.state().contains_key(
                kept_address,
            ) by {
                if created is Ok {
                    assert(space.state().remove(address).contains_key(kept_address));
                }
            }
            lemma_keeps_dropped::<Machine::Memory, Tables::AddressSpace>(space_before, *space);
            let lost = space_before.state().kv_pairs().difference(space.state().kv_pairs());
            assert forall|placed| lost.contains(placed) implies false by {
                assert(space_before.state().contains_key(placed.0));
                assert(space_before.state()[placed.0] == placed.1);
                if created is Ok {
                    assert(space.state().remove(address).contains_key(placed.0));
                    assert(space.state().remove(address)[placed.0] == placed.1);
                }
                assert(space.state().kv_pairs().contains(placed));
            }
            assert(lost =~= Set::empty());
            assert forall|core| #[trigger]
                space.presumed_translation_lookaside_buffers().contains_key(
                    core,
                ) implies space.presumed_translation_lookaside_buffers()[core]
                == space_before.presumed_translation_lookaside_buffers()[core] by {
                assert(space_before.presumed_translation_lookaside_buffers()[core].union(lost)
                    =~= space_before.presumed_translation_lookaside_buffers()[core]);
            }
            assert(space.presumed_translation_lookaside_buffers()
                =~= space_before.presumed_translation_lookaside_buffers());
        }
        match created {
            Ok(_) => {
                proof {
                    use_type_invariant(&kernel.table);
                    kernel.expected_shares = Ghost(
                        counted_shares(shares, log_before, self.core.allocation_log_sequence()),
                    );
                }
                Ok(())
            },
            Err((_, returned)) => {
                self.core.deallocate(returned.backing);
                proof {
                    assert(wcontainers_kernel_core::allocates(
                        core_before,
                        core_allocated,
                        length,
                        Ok(allocated_view),
                    ));
                    assert(wcontainers_kernel_core::deallocates(
                        core_allocated,
                        self.core,
                        allocated_view.spec_view_target().ownership@,
                    ));
                    use_type_invariant(&kernel.table);
                    kernel.expected_shares = Ghost(
                        counted_shares(shares, log_before, self.core.allocation_log_sequence()),
                    );
                }
                Err(MemoryError::Overlap)
            },
        }
    }

    fn destroy_allocation(
        &mut self,
        _kernel: &mut VecKernelCore<Machine, Tables>,
        view: <Machine::Memory as wcontainers_memory::Memory>::View,
    ) {
        let ghost log_before = self.core.allocation_log_sequence();
        let ghost shares = _kernel.expected_shares@;
        self.core.deallocate(view);
        proof {
            use_type_invariant(&_kernel.table);
            _kernel.expected_shares = Ghost(
                counted_shares(shares, log_before, self.core.allocation_log_sequence()),
            );
        }
    }
}

impl<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory> + Send,
> KernelCore<Machine> for VecKernelCore<Machine, Tables> {
    type CreateTaskError = OutOfMemory;

    type TaskRunner = LogicalCoreRunner<CoreOf<Machine, Tables>>;

    fn new(machine: Machine) -> (made: Result<
        (Self, Vec<LogicalCoreRunner<CoreOf<Machine, Tables>>>),
        NewError<<Machine::Processor as Processor<Machine::Memory, Tables>>::IntoCoresError>,
    >) {
        let ghost indices = machine.processor().core_indices();
        let (memory, processor) = machine.into_parts();
        let mut cores = match processor.into_cores() {
            Ok(cores) => cores,
            Err(error) => return Err(NewError::IntoCores(error)),
        };
        let ghost handed = cores@;
        proof {
            handed.to_set_ensures();
            handed.map_values(|core: CoreOf<Machine, Tables>| core.index()).to_set_ensures();
        }
        let mut runners: Vec<LogicalCoreRunner<CoreOf<Machine, Tables>>> = new_vector();
        if try_reserve_vector(&mut runners, cores.len()).is_err() {
            return Err(NewError::OutOfMemory);
        }
        while !cores.is_empty()
            invariant
                runners@.len() + cores@.len() == handed.len(),
                forall|position: int|
                    0 <= position < cores@.len() ==> #[trigger] cores@[position]
                        == handed[position],
                forall|position: int|
                    0 <= position < runners@.len() ==> (#[trigger] runners@[position]).core
                        == handed[handed.len() - 1 - position],
            decreases cores@.len(),
        {
            let ghost remaining = cores@;
            if let Some(core) = pop_vector(&mut cores) {
                proof {
                    assert(core == remaining[remaining.len() - 1]);
                }
                if try_push_vector(
                    &mut runners,
                    LogicalCoreRunner { core, accounted: Ghost(false) },
                ).is_err() {
                    return Err(NewError::OutOfMemory);
                }
            }
        }
        proof {
            let by_runner = runners@.map_values(
                |runner: LogicalCoreRunner<CoreOf<Machine, Tables>>| runner.core.index(),
            );
            let by_core = handed.map_values(|core: CoreOf<Machine, Tables>| core.index());
            by_runner.to_set_ensures();
            by_core.to_set_ensures();
            assert forall|index: wcontainers_address_space::CoreIndex| #[trigger]
                by_runner.to_set().contains(index) == by_core.to_set().contains(index) by {
                if by_runner.contains(index) {
                    let at = choose|at: int| 0 <= at < by_runner.len() && by_runner[at] == index;
                    assert(by_core[handed.len() - 1 - at] == index);
                }
                if by_core.contains(index) {
                    let at = choose|at: int| 0 <= at < by_core.len() && by_core[at] == index;
                    assert(by_runner[handed.len() - 1 - at] == index);
                }
            }
            assert(by_runner.to_set() =~= indices);
            assert(runners@.map_values(
                |runner: <Self as KernelCore<Machine>>::TaskRunner|
                    <LogicalCoreRunner<CoreOf<Machine, Tables>> as TaskRunner<
                        Machine::Memory,
                        Tables,
                        CoreOf<Machine, Tables>,
                        Machine,
                        Self,
                    >>::logical_core(&runner).index(),
            ) =~= by_runner);
            assert forall|position: int| 0 <= position < runners@.len() implies (
            #[trigger] runners@[position]).core.allocation_log_sequence().len() == 0 by {
                assert(runners@[position].core == handed[handed.len() - 1 - position]);
            }
        }
        let lists = AddressSpaceLists {
            capabilities: new_vector(),
            address_spaces: new_vector(),
            destroyed: new_vector(),
        };
        let ghost no_address_spaces = listed(lists.capabilities@, lists.address_spaces@);
        proof {
            assert(lists.capabilities@.take(0).to_set() =~= Set::empty());
            assert(no_address_spaces.dom() =~= Set::empty());
            assert(no_address_spaces =~= Map::empty());
        }
        let ghost no_shares = |allocation: MemoryAllocationIdentifier|
            wcontainers_kernel_core::address_spaces_allocation_share::<Machine::Memory, _, _>(
                no_address_spaces,
                allocation,
            );
        let made = VecKernelCore {
            table: AddressSpaceTable { memory, lists },
            expected_shares: Ghost(no_shares),
        };
        Ok((made, runners))
    }

    fn create_task<ProcessorState>(&mut self) -> (created: Result<
        Task<Tables, ProcessorState>,
        OutOfMemory,
    >) {
        proof {
            use_type_invariant(&self.table);
        }
        match Tables::new(&self.table.memory) {
            Ok(table) => {
                proof {
                    table.lemma_ensures_on_new(&self.table.memory);
                }
                Ok(
                    Task {
                        memory_capabilities: table,
                        saved_processor_state: None,
                        memory_writer: wcontainers_volatile_bytes::memory_writer::MemoryWriter {
                            writer_logs: Tracked(
                                wcontainers_volatile_bytes::memory_writer::WriterLogs::new(),
                            ),
                        },
                    },
                )
            },
            Err(error) => Err(error),
        }
    }
}

} // verus!
