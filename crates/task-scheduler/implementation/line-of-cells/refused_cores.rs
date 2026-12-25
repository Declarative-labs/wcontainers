// Sets of the logical cores that have to join an address space that another task is changing.
use alloc::vec::Vec;
use vstd::prelude::*;
use wcontainers_machine_owned::CoreIndex;
use wcontainers_standard_library_assumptions::{new_vector, try_push_vector};

verus! {

/// How many logical cores with consecutive indices have their bits in one word.
const CORES_IN_BLOCK: u64 = u64::BITS as u64;

/// Whether the bit is set.
spec fn has_bit(bits: u64, bit: u64) -> bool {
    bit < 64 && (bits >> bit) & 1 == 1
}

/// Some of the logical cores of one block, with one bit for each.
struct CoresOfBlock {
    block: u64,
    bits: u64,
}

impl CoresOfBlock {
    spec fn has(self, core_index: CoreIndex) -> bool {
        core_index / 64 == self.block && has_bit(self.bits, (core_index % 64) as u64)
    }

    fn contains(&self, core_index: u64) -> (contained: bool)
        ensures
            contained == self.has(core_index as CoreIndex),
        no_unwind
    {
        core_index / CORES_IN_BLOCK == self.block && (self.bits >> (core_index % CORES_IN_BLOCK))
            & 1 == 1
    }

    /// Adds the logical core, which is one of the block's.
    fn add(&mut self, core_index: u64)
        requires
            core_index / 64 == old(self).block,
        ensures
            final(self).block == old(self).block,
            forall|other: CoreIndex| #[trigger]
                final(self).has(other) == (old(self).has(other) || other == core_index),
        no_unwind
    {
        let ghost before = self.bits;
        let bit = core_index % CORES_IN_BLOCK;
        self.bits = self.bits | (1u64 << bit);
        proof {
            let after = self.bits;
            assert forall|other: u64| #[trigger]
                has_bit(after, other) == (has_bit(before, other) || other == bit) by {
                assert(bit < 64 && other < 64 && after == before | (1u64 << bit) ==> (((after
                    >> other) & 1 == 1) == ((before >> other) & 1 == 1 || other == bit)))
                    by (bit_vector);
            }
            assert forall|other: CoreIndex| #[trigger]
                self.has(other) == (old(self).has(other) || other == core_index) by {
                assert(has_bit(after, (other % 64) as u64) == (has_bit(before, (other % 64) as u64)
                    || (other % 64) as u64 == bit));
            }
        }
    }
}

/// Logical cores that have to join one address space, each of which found that another task was changing it.
pub(crate) struct RefusedCores {
    /// The bits of the cores of the first block.
    first: u64,
    /// The cores that are not of the first block, for which memory is allocated only when there is one.
    others: Vec<CoresOfBlock>,
}

impl View for RefusedCores {
    type V = ISet<CoreIndex>;

    closed spec fn view(&self) -> ISet<CoreIndex> {
        ISet::new(
            |core_index: CoreIndex|
                core_index < 64 && has_bit(self.first, core_index as u64) || exists|at: int|
                    0 <= at < self.others@.len() && (#[trigger] self.others@[at]).has(core_index),
        )
    }
}

impl RefusedCores {
    /// Makes an empty set, for which nothing is allocated.
    pub(crate) fn none() -> (made: Self)
        ensures
            made@ == ISet::<CoreIndex>::empty(),
        no_unwind
    {
        let made = RefusedCores { first: u64::MIN, others: new_vector() };
        proof {
            assert forall|bit: u64| !#[trigger] has_bit(0, bit) by {
                assert(bit < 64 ==> (0u64 >> bit) & 1 != 1) by (bit_vector);
            }
            assert(made@ =~= ISet::<CoreIndex>::empty());
        }
        made
    }

    pub(crate) fn contains(&self, core_index: u64) -> (contained: bool)
        ensures
            contained ==> self@.contains(core_index as CoreIndex),
        no_unwind
    {
        if core_index < CORES_IN_BLOCK {
            return (self.first >> core_index) & 1 == 1;
        }
        let mut at: usize = usize::MIN;
        while at < self.others.len()
            decreases self.others@.len() - at,
        {
            if self.others[at].contains(core_index) {
                assert(self.others@[at as int].has(core_index as CoreIndex));
                return true;
            }
            at += 1;
        }
        false
    }

    /// Adds the logical core, or nothing when no memory is left for it.
    pub(crate) fn add(&mut self, core_index: u64)
        ensures
            final(self)@.subset_of(old(self)@.insert(core_index as CoreIndex)),
        no_unwind
    {
        if core_index < CORES_IN_BLOCK {
            let mut first = CoresOfBlock { block: u64::MIN, bits: self.first };
            let ghost before = first;
            first.add(core_index);
            self.first = first.bits;
            proof {
                assert forall|core: CoreIndex| #[trigger] self@.contains(core) implies core
                    == core_index || old(self)@.contains(core) by {
                    if core < 64 && has_bit(self.first, core as u64) {
                        assert(first.has(core));
                        assert(core == core_index || before.has(core));
                    }
                }
            }
            return;
        }
        let block = core_index / CORES_IN_BLOCK;
        let ghost before = self.others@;
        let mut at: usize = usize::MIN;
        while at < self.others.len()
            invariant
                self.others@ == before,
                *self == *old(self),
                block == core_index / 64,
            decreases self.others@.len() - at,
        {
            if self.others[at].block == block {
                self.others[at].add(core_index);
                proof {
                    assert forall|other: int, core: CoreIndex|
                        0 <= other < self.others@.len() && #[trigger] self.others@[other].has(
                            core,
                        ) implies core == core_index || before[other].has(core) by {
                        if other != at {
                            assert(self.others@[other] == before[other]);
                        }
                    }
                }
                return;
            }
            at += 1;
        }
        let mut cores = CoresOfBlock { block, bits: u64::MIN };
        let ghost none = cores;
        cores.add(core_index);
        let _ = try_push_vector(&mut self.others, cores);
        proof {
            assert forall|bit: u64| !#[trigger] has_bit(0, bit) by {
                assert(bit < 64 ==> (0u64 >> bit) & 1 != 1) by (bit_vector);
            }
            assert forall|other: int, core: CoreIndex|
                0 <= other < self.others@.len() && #[trigger] self.others@[other].has(
                    core,
                ) implies core == core_index || exists|earlier: int|
                0 <= earlier < before.len() && (#[trigger] before[earlier]).has(core) by {
                if other < before.len() {
                    assert(before[other] == self.others@[other]);
                } else {
                    assert(!none.has(core));
                }
            }
        }
    }
}

} // verus!
