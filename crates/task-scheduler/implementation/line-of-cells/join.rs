// The join of a logical core to the address spaces of a dequeued task, each through the table's `change`, before the task runs.
use core::marker::PhantomData;
use vstd::prelude::*;
use wcontainers_address_space::{AddressSpace, AddressSpaceCapability as _};
use wcontainers_capability_table::{
    CapabilityConfig as _, CapabilityConfigFraction, CapabilityConfigLoc, CapabilityTable,
};
use wcontainers_infallible_closure::InfallibleClosure;
use wcontainers_kernel_core::TaskRunner;
use wcontainers_logical_core::LogicalCore;
use wcontainers_machine_owned::MachineOwned;
use wcontainers_memory_capability_table::MemoryCapabilityTable;
use wcontainers_processor::Processor;

verus! {

/// The logical core type of a machine's processor.
pub(crate) type CoreOf<Machine, Tables> = <<Machine as wcontainers_machine::Machine<
    Tables,
>>::Processor as Processor<
    <Machine as wcontainers_machine::Machine<Tables>>::Memory,
    Tables,
>>::Core;

/// Whether the task runner is the same but for what its logical core reads through and the copies it has.
pub(crate) open spec fn is_same_runner<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory>,
    Runner: TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
>(after: Runner, before: Runner) -> bool {
    &&& after.past_uses() == before.past_uses()
    &&& after.address_space_source() == before.address_space_source()
    &&& after.logical_core().index() == before.logical_core().index()
    &&& after.logical_core().machine() == before.logical_core().machine()
    &&& after.logical_core().preempter() == before.logical_core().preempter()
    &&& after.logical_core().allocation_log_sequence()
        == before.logical_core().allocation_log_sequence()
}

/// The work in which a runner's logical core joins an address space of a task, whichever cores have joined it already.
pub(crate) struct JoinAddressSpace<'runner, Machine, Runner> {
    pub(crate) runner: &'runner mut Runner,
    pub(crate) machine: PhantomData<Machine>,
}

impl<
    'runner,
    'change,
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory>,
    Runner: TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
> InfallibleClosure<(&'change Tables, &'change mut Tables::AddressSpace)> for JoinAddressSpace<
    'runner,
    Machine,
    Runner,
> {
    type Output = ();

    closed spec fn requires(
        self,
        arguments: (&'change Tables, &'change mut Tables::AddressSpace),
    ) -> bool {
        &&& arguments.0.machine() == self.runner.logical_core().machine()
        &&& (*arguments.1).machine() == self.runner.logical_core().machine()
    }

    #[verifier::prophetic]
    closed spec fn ensures(
        self,
        arguments: (&'change Tables, &'change mut Tables::AddressSpace),
        output: (),
    ) -> bool {
        let table = arguments.0;
        let before = *arguments.1;
        let after = *final(arguments.1);
        let copies_before = self.runner.logical_core().translation_lookaside_buffer();
        let copies = final(self.runner).logical_core().translation_lookaside_buffer();

        &&& is_same_runner::<Machine, Tables, Runner>(*final(self.runner), *self.runner)
        &&& wcontainers_logical_core::keeps_memory_shards_and_capability::<Machine::Memory, _>(
            before,
            after,
        )
        &&& after.machine() == before.machine()
        &&& table.state().values().contains(before.capability()) ==> copies.contains_key(
            before.capability(),
        )
        &&& forall|
            capability: <Tables::AddressSpace as AddressSpace<
                Machine::Memory,
            >>::AddressSpaceCapability,
        |
            capability != before.capability() ==> (#[trigger] copies.contains_key(capability)
                == copies_before.contains_key(capability))
    }

    fn call(self, arguments: (&'change Tables, &'change mut Tables::AddressSpace)) -> (output: ()) {
        let (table, address_space) = arguments;
        let ghost before = *address_space;
        let ghost core_before = self.runner.logical_core();
        proof {
            self.runner.borrow_logical_core().lemma_presumed_translation_lookaside_buffer_covers_this_core(
            &*address_space);
        }
        let mut handed = [address_space];
        let ghost handed_before = handed@;
        let _ = self.runner.set_memory_capabilities(table, &mut handed);
        proof {
            assert(*handed_before[0] == before);
            let after = *handed@[0];
            assert(wcontainers_logical_core::keeps_memory_shards_and_capability::<
                Machine::Memory,
                _,
            >(before, after));
            before.lemma_always_true();
            after.lemma_always_true();
            let copies_before = core_before.translation_lookaside_buffer();
            let copies = self.runner.logical_core().translation_lookaside_buffer();
            assert forall|
                capability: <Tables::AddressSpace as AddressSpace<
                    Machine::Memory,
                >>::AddressSpaceCapability,
            |
                capability != before.capability() implies (#[trigger] copies.contains_key(
                capability,
            ) == copies_before.contains_key(capability)) by {
                if copies.contains_key(capability) != copies_before.contains_key(capability) {
                    let index = choose|index: int|
                        0 <= index < handed_before.len()
                            && #[trigger] handed_before[index].capability() == capability;
                    assert(index == 0);
                }
            }
        }
    }
}

/// Whether a logical core that had the copies `before` left no address space that it had joined.
pub(crate) open spec fn keeps_joined_address_spaces<Capability, Shards>(
    after: Map<Capability, Shards>,
    before: Map<Capability, Shards>,
) -> bool {
    forall|capability: Capability| #[trigger]
        before.contains_key(capability) ==> after.contains_key(capability)
}

/// The starts of the address spaces of memory capabilities that a logical core with these copies has not joined.
pub(crate) open spec fn starts_not_joined<Capability, Shards>(
    capabilities: Map<u64, Capability>,
    copies: Map<Capability, Shards>,
) -> Set<u64> {
    capabilities.dom().filter(|start: u64| !copies.contains_key(capabilities.index(start)))
}

/// Shows that memory capabilities are their own after no join at all.
pub(crate) proof fn lemma_memory_capabilities_are_after_no_join<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(memory_capabilities: Tables)
    ensures
        wcontainers_task_scheduler::is_after_joining_address_spaces::<Memory, Tables>(
            memory_capabilities,
            memory_capabilities,
        ),
{
}

/// Shows that memory capabilities after joins, and then after more joins, are the first ones after joins.
pub(crate) proof fn lemma_joins_after_joins<
    Memory: wcontainers_memory::Memory,
    Tables: MemoryCapabilityTable<Memory>,
>(third: Tables, second: Tables, first: Tables)
    requires
        wcontainers_task_scheduler::is_after_joining_address_spaces::<Memory, Tables>(
            second,
            first,
        ),
        wcontainers_task_scheduler::is_after_joining_address_spaces::<Memory, Tables>(
            third,
            second,
        ),
    ensures
        wcontainers_task_scheduler::is_after_joining_address_spaces::<Memory, Tables>(third, first),
{
    first.lemma_always_true();
    second.lemma_always_true();
    assert forall|identity: CapabilityConfigLoc| #[trigger]
        third.unowned_fraction(identity) == first.unowned_fraction(identity) by {
        assert(second.unowned_fraction(identity) == first.unowned_fraction(identity));
    }
    assert forall|start: u64| #[trigger] first.configs().contains_key(start) implies {
        let own_after = third.configs().index(start);
        let own_before = first.configs().index(start);
        &&& own_after == (CapabilityConfigFraction { config: own_after.config, ..own_before })
        &&& own_before.fraction == 1real
            ==> wcontainers_logical_core::keeps_memory_shards_and_capability::<Memory, _>(
            own_before.config,
            own_after.config,
        )
    } by {
        assert(first.configs().dom().contains(start));
        assert(second.configs().dom().contains(start));
        assert(second.configs().contains_key(start));
    }
}

/// Joins the runner's logical core to each address space it lacks, or returns the start of one whose change the table refused.
pub(crate) fn join_address_spaces<
    Machine: wcontainers_machine::Machine<Tables>,
    Tables: MemoryCapabilityTable<Machine::Memory>,
    Runner: TaskRunner<Machine::Memory, Tables, CoreOf<Machine, Tables>>,
>(runner: &mut Runner, memory_capabilities: &mut Tables) -> (refused: Option<u64>)
    requires
        old(memory_capabilities).machine() == old(runner).logical_core().machine(),
    ensures
        is_same_runner::<Machine, Tables, Runner>(*final(runner), *old(runner)),
        keeps_joined_address_spaces(
            final(runner).logical_core().translation_lookaside_buffer(),
            old(runner).logical_core().translation_lookaside_buffer(),
        ),
        final(memory_capabilities).machine() == old(memory_capabilities).machine(),
        wcontainers_task_scheduler::is_after_joining_address_spaces::<Machine::Memory, Tables>(
            *final(memory_capabilities),
            *old(memory_capabilities),
        ),
        match refused {
            // The table refused the change of that address space, because another table is changing it.
            Some(start) => {
                let table = *final(memory_capabilities);

                &&& table.state().contains_key(start)
                &&& !final(runner).logical_core().translation_lookaside_buffer().contains_key(
                    table.state().index(start),
                )
                &&& table.configs().index(start).fraction + table.unowned_fraction(
                    table.configs().index(start).identity,
                ) < 1real
            },
            // The logical core reads through the memory capabilities and has joined every address space of them.
            None => {
                let table = *final(memory_capabilities);

                &&& final(runner).logical_core().memory_capabilities() == table
                &&& wcontainers_logical_core::has_joined_every_address_space(
                    final(runner).logical_core().translation_lookaside_buffer(),
                    table,
                )
            },
        },
    no_unwind
{
    let ghost dequeued = *memory_capabilities;
    let ghost capabilities = memory_capabilities.state();
    proof {
        lemma_memory_capabilities_are_after_no_join::<Machine::Memory, Tables>(
            *memory_capabilities,
        );
    }
    // Switch: no address space is given, so nothing that another core reaches is touched.
    let mut none: [&mut Tables::AddressSpace; usize::MIN] = [];
    let mut missing = match runner.set_memory_capabilities(&*memory_capabilities, &mut none) {
        Some((start, _)) => Some(start),
        None => None,
    };
    while missing.is_some()
        invariant
            is_same_runner::<Machine, Tables, Runner>(*runner, *old(runner)),
            keeps_joined_address_spaces(
                runner.logical_core().translation_lookaside_buffer(),
                old(runner).logical_core().translation_lookaside_buffer(),
            ),
            memory_capabilities.machine() == dequeued.machine(),
            wcontainers_task_scheduler::is_after_joining_address_spaces::<Machine::Memory, Tables>(
                *memory_capabilities,
                dequeued,
            ),
            dequeued == *old(memory_capabilities),
            capabilities == dequeued.state(),
            dequeued.machine() == old(runner).logical_core().machine(),
            runner.logical_core().memory_capabilities() == *memory_capabilities,
            missing matches Some(start) ==> capabilities.contains_key(start)
                && !runner.logical_core().translation_lookaside_buffer().contains_key(
                capabilities.index(start),
            ),
            missing is None ==> wcontainers_logical_core::has_joined_every_address_space(
                runner.logical_core().translation_lookaside_buffer(),
                *memory_capabilities,
            ),
        decreases
                starts_not_joined(
                    capabilities,
                    runner.logical_core().translation_lookaside_buffer(),
                ).len(),
    {
        let start = match missing {
            Some(start) => start,
            None => vstd::pervasive::unreached(),
        };
        let ghost known = *memory_capabilities;
        let ghost copies_before = runner.logical_core().translation_lookaside_buffer();
        proof {
            known.lemma_always_true();
            assert(known.configs().dom().contains(start));
        }
        let work = JoinAddressSpace::<Machine, _> { runner: &mut *runner, machine: PhantomData };
        proof {
            assert forall|table: &Tables, config: &mut Tables::AddressSpace|
                table.state() == known.state() && known.ensures_on_change(table)
                    && config.describes(known.state().index(start)) && known.create_requirements(
                    start,
                    *config,
                ) && (known.configs().index(start).fraction == 1real ==> *config
                    == known.configs().index(start).config) implies #[trigger] work.requires(
                (table, config),
            ) by {
                known.lemma_ensures_on_change(table);
                (*config).lemma_always_true();
            }
            assert forall|table: &Tables, config: &mut Tables::AddressSpace, output: ()|
                table.state() == known.state() && known.ensures_on_change(table)
                    && config.describes(known.state().index(start)) && known.create_requirements(
                    start,
                    *config,
                ) && (known.configs().index(start).fraction == 1real ==> *config
                    == known.configs().index(start).config) && #[trigger] work.ensures(
                    (table, config),
                    output,
                ) implies final(config).describes(known.state().index(start))
                && known.create_requirements(start, *final(config)) by {
                (*config).lemma_always_true();
                (*final(config)).lemma_always_true();
            }
        }
        match memory_capabilities.change(&start, work) {
            Ok(()) => {},
            // Another table is changing that address space: the step runs nothing.
            Err((_, returned)) => {
                // VERUS: a borrow inside a value dropped unnamed is not seen to end, so the returned work's borrow of the runner is named.
                let JoinAddressSpace { runner: _runner, machine: _ } = returned;
                proof {
                    known.lemma_ensures_on_change(&*memory_capabilities);
                    lemma_joins_after_joins::<Machine::Memory, Tables>(
                        *memory_capabilities,
                        known,
                        dequeued,
                    );
                }
                return Some(start);
            },
        }
        proof {
            let (table, config) = choose|table: &Tables, config: &mut Tables::AddressSpace|
                {
                    &&& table.state() == known.state()
                    &&& known.ensures_on_change(table)
                    &&& config.describes(known.state().index(start))
                    &&& known.create_requirements(start, *config)
                    &&& known.configs().index(start).fraction == 1real ==> *config
                        == known.configs().index(start).config
                    &&& #[trigger] work.ensures((table, config), ())
                    &&& memory_capabilities.configs() == known.configs().insert(
                        start,
                        CapabilityConfigFraction {
                            config: *final(config),
                            ..known.configs().index(start)
                        },
                    )
                };
            known.lemma_ensures_on_change(&*memory_capabilities);
            (*config).lemma_always_true();
            assert((*config).capability() == capabilities.index(start));
            assert(table.state().values().contains((*config).capability())) by {
                assert(table.state().contains_key(start));
            }
            assert(wcontainers_task_scheduler::is_after_joining_address_spaces::<
                Machine::Memory,
                Tables,
            >(*memory_capabilities, known)) by {
                memory_capabilities.lemma_always_true();
            }
            lemma_joins_after_joins::<Machine::Memory, Tables>(
                *memory_capabilities,
                known,
                dequeued,
            );
        }
        let ghost copies_joined = runner.logical_core().translation_lookaside_buffer();
        // Switch again: the logical core reads through the task's memory capabilities as the join left them.
        let mut none: [&mut Tables::AddressSpace; usize::MIN] = [];
        missing =
        match runner.set_memory_capabilities(&*memory_capabilities, &mut none) {
            Some((start, _)) => Some(start),
            None => None,
        };
        proof {
            // The logical core has joined one more address space of the task and left none: fewer starts are not joined.
            let copies = runner.logical_core().translation_lookaside_buffer();
            assert(copies_joined.contains_key(capabilities.index(start)));
            assert forall|
                capability: <Tables::AddressSpace as AddressSpace<
                    Machine::Memory,
                >>::AddressSpaceCapability,
            | #[trigger]
                copies.contains_key(capability) == copies_joined.contains_key(capability) by {}
            let not_before = starts_not_joined(capabilities, copies_before);
            let not_after = starts_not_joined(capabilities, copies);
            assert(not_before.contains(start));
            assert(not_after.subset_of(not_before.remove(start))) by {
                assert forall|other: u64| not_after.contains(other) implies not_before.remove(
                    start,
                ).contains(other) by {
                    if other == start {
                    } else if capabilities.index(other) == capabilities.index(start) {
                    } else {
                        assert(copies_joined.contains_key(capabilities.index(other))
                            == copies_before.contains_key(capabilities.index(other)));
                    }
                }
            }
            vstd::set_lib::lemma_len_subset(not_after, not_before.remove(start));
        }
    }
    None
}

} // verus!
