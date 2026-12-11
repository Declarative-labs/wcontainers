//! Bytes carried in order, each once, in a list that grows while memory lasts: one copy in, none out.
#![no_std]

extern crate alloc;

use alloc::vec::Vec;
use core::cell::Cell;
use core::marker::PhantomData;
use core::num::NonZeroU64;
use core::task::{Context, Poll, Waker};

use vstd::prelude::*;
use wcontainers_channel::{Channel, LentBytes};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

broadcast use vstd::std_specs::nonzero::group_nonzero_axioms;

/// The one byte `offset` bytes into the memory.
pub open spec fn byte_at(
    target: wcontainers_volatile_bytes::MemoryViewTarget,
    offset: int,
) -> wcontainers_volatile_bytes::MemoryViewTarget {
    wcontainers_volatile_bytes::MemoryViewTarget {
        ownership: target.ownership,
        start: (target.start + offset) as nat,
        length: 1,
    }
}

/// The allocator refused the memory that the bytes of a write need.
pub struct OutOfMemoryError;

/// The list holds no undelivered byte.
pub struct EmptyError;

/// Where the undelivered bytes start and what was ever written and delivered.
struct ListState {
    /// The index in the list of the oldest undelivered byte.
    head: usize,
    history: Ghost<Seq<u8>>,
    history_from: Ghost<Seq<wcontainers_volatile_bytes::MemoryViewTarget>>,
    delivered: Ghost<nat>,
}

/// Undelivered bytes at the end of a list, with what was ever written and delivered.
// VERUS: no mutable borrow of a field of a type with a type invariant unless the call cannot unwind, so the list is a
// type of its own that each write takes out of the channel and puts back.
struct ByteList {
    bytes: Vec<u8>,
    state: ListState,
}

/// A channel of bytes from one writer to one reader, held in a list that grows while memory lasts.
// VERUS: no description of `core::cell::Cell` or `core::task::Waker` in vstd, so the two places that keep a waiting
// task are of a type parameter, and the one unchecked item is the implementation of `WaitingTask` that wakes.
pub struct UnboundedListChannel<Buffer: VolatileBytes, WakerSlot> {
    list: ByteList,
    waiting_reader: WakerSlot,
    waiting_writer: WakerSlot,
    buffer: PhantomData<Buffer>,
}

/// Bytes of the list lent to a reader.
pub struct ListBytes<'channel> {
    bytes: &'channel [u8],
}

impl<'channel> LentBytes for ListBytes<'channel> {
    closed spec fn length(&self) -> u64 {
        self.bytes@.len() as u64
    }

    closed spec fn ever_held(&self, index: int, value: u8) -> bool {
        0 <= index < self.bytes@.len() && self.bytes@[index] == value
    }

    fn len(&self) -> (length: u64) {
        self.bytes.len() as u64
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) {
        proof {
            assert(self.bytes.len() as u64 == self.length());
        }
        let start = offset as usize;
        into.copy_from_slice(&self.bytes[start..start + into.len()]);
    }
}

/// Copies the whole buffer into the slots from `start` to the end, and returns the bytes copied.
fn copy_into_list<Buffer: VolatileBytes>(
    slots: &mut [u8],
    start: usize,
    buffer: &Buffer,
) -> (copied: Ghost<Seq<u8>>)
    requires
        start + buffer.spec_view_target().length == old(slots)@.len(),
    ensures
        final(slots)@.len() == old(slots)@.len(),
        final(slots)@.subrange(0, start as int) == old(slots)@.subrange(0, start as int),
        copied@ == final(slots)@.subrange(start as int, final(slots)@.len() as int),
        wcontainers_volatile_bytes::ever_holds(buffer.spec_view_target(), 0, copied@),
{
    let end = slots.len();
    buffer.read_at(u64::MIN, &mut slots[start..end]);
    Ghost(slots@.subrange(start as int, end as int))
}

/// Shows that buffers a write never reached add no byte and no message to the ones it took.
proof fn lemma_untaken_buffers_hold_nothing(taken: Seq<Seq<u8>>, untaken: nat)
    requires
        wcontainers_channel::deserialize_each::<u8>(taken) == Some(taken.flatten()),
    ensures
        ({
            let held = taken + Seq::new(untaken, |later: int| Seq::<u8>::empty());
            &&& held.flatten() == taken.flatten()
            &&& wcontainers_channel::deserialize_each::<u8>(held) == Some(taken.flatten())
            &&& forall|index: int|
                0 <= index < taken.len() ==> #[trigger] held[index] == taken[index]
            &&& forall|index: int|
                taken.len() <= index < held.len() ==> #[trigger] held[index] == Seq::<u8>::empty()
        }),
    decreases untaken,
{
    let held = taken + Seq::new(untaken, |later: int| Seq::<u8>::empty());
    if untaken == 0 {
        assert(held =~= taken);
    } else {
        lemma_untaken_buffers_hold_nothing(taken, (untaken - 1) as nat);
        let shorter = taken + Seq::new((untaken - 1) as nat, |later: int| Seq::<u8>::empty());
        assert(held =~= shorter.push(Seq::<u8>::empty()));
        shorter.lemma_flatten_push(Seq::<u8>::empty());
        assert(held.drop_last() =~= shorter);
        assert(shorter.flatten() + Seq::<u8>::empty() =~= shorter.flatten());
        assert(taken.flatten() + Seq::<u8>::empty() =~= taken.flatten());
    }
}

/// Whether the undelivered bytes are the list from the head on and every byte ever written was held by its memory.
spec fn holds_list(contents: Seq<u8>, state: ListState) -> bool {
    &&& state.head <= contents.len()
    &&& state.history@.len() == state.delivered@ + (contents.len() - state.head)
    &&& state.history_from@.len() == state.history@.len()
    &&& forall|slot: int|
        state.head <= slot < contents.len() ==> #[trigger] contents[slot]
            == state.history@[state.delivered@ + slot - state.head]
    &&& forall|position: int|
        0 <= position < state.history@.len() ==> wcontainers_volatile_bytes::ever_holds(
            #[trigger] state.history_from@[position],
            0,
            seq![state.history@[position]],
        )
}

impl ByteList {
    #[verifier::type_invariant]
    spec fn is_list(self) -> bool {
        holds_list(self.bytes@, self.state)
    }

    /// Exactly once, in the order written.
    pub open spec fn delivery_guarantee() -> wcontainers_channel::DeliveryGuarantee {
        wcontainers_channel::DeliveryGuarantee {
            count: wcontainers_channel::DeliveryCount::ExactlyOnce,
            order: wcontainers_channel::DeliveryOrder::AsWritten,
        }
    }

    /// The number of bytes written and not yet delivered.
    closed spec fn queued(&self) -> int {
        self.bytes@.len() - self.state.head
    }

    pub closed spec fn written(&self) -> Seq<u8> {
        self.state.history@
    }

    pub closed spec fn written_from(&self) -> Seq<wcontainers_volatile_bytes::MemoryViewTarget> {
        self.state.history_from@
    }

    pub closed spec fn deliveries(&self) -> Seq<nat> {
        Seq::new(self.state.delivered@, |position: int| position as nat)
    }

    pub closed spec fn readable(&self, limit: NonZeroU64) -> Seq<nat> {
        Seq::new(
            vstd::math::min(limit.get() as int, self.queued()) as nat,
            |index: int| (self.state.delivered@ + index) as nat,
        )
    }

    /// The allocator's refusal is no state of the list, so the error is applicable in every state.
    pub closed spec fn write_error_is_applicable(&self, error: OutOfMemoryError) -> bool {
        true
    }

    pub closed spec fn read_error_is_applicable(&self, error: EmptyError) -> bool {
        self.queued() == 0
    }

    pub closed spec fn peek_error_is_applicable(&self, error: EmptyError) -> bool {
        self.queued() == 0
    }

    /// Shows that a limit is only an upper bound: messages are readable with one limit exactly when with any other.
    pub proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64)
        ensures
            self.readable(first).len() > 0 <==> self.readable(second).len() > 0,
    {
    }

    /// Returns an empty list, which holds no memory yet.
    fn new() -> (list: Self)
        ensures
            list.written() == Seq::<u8>::empty(),
            list.written_from() == Seq::<wcontainers_volatile_bytes::MemoryViewTarget>::empty(),
            list.deliveries() == Seq::<nat>::empty(),
    {
        let list = ByteList {
            bytes: Vec::new(),
            state: ListState {
                head: usize::MIN,
                history: Ghost(Seq::empty()),
                history_from: Ghost(Seq::empty()),
                delivered: Ghost(0),
            },
        };
        proof {
            assert(list.deliveries() =~= Seq::<nat>::empty());
        }
        list
    }

    /// Writes whole messages from the buffers in order, once, and returns the number of bytes written.
    fn write<Buffer: VolatileBytes>(&mut self, buffers: &[Buffer]) -> (wrote: Result<
        usize,
        OutOfMemoryError,
    >)
        ensures
            final(self).deliveries() == old(self).deliveries(),
            old(self).written_from().is_prefix_of(final(self).written_from()),
            forall|index: int|
                old(self).written().len() <= index < final(self).written().len()
                    ==> wcontainers_channel::lies_in(
                    #[trigger] final(self).written_from()[index],
                    <u8 as wcontainers_channel::Message>::length(),
                    wcontainers_channel::view_targets(buffers@),
                ),
            match wrote {
                Ok(count) => {
                    &&& count == 0 ==> wcontainers_channel::are_empty(
                        wcontainers_channel::view_targets(buffers@),
                    )
                    &&& old(self).written().is_prefix_of(final(self).written())
                    &&& wcontainers_channel::deserializes_to(
                        wcontainers_channel::view_targets(buffers@),
                        count,
                        final(self).written().skip(old(self).written().len() as int),
                    )
                },
                Err(error) => final(self).written() == old(self).written() && old(
                    self,
                ).write_error_is_applicable(error),
            },
    {
        let mut taken = ByteList::new();
        core::mem::swap(self, &mut taken);
        proof {
            use_type_invariant(&taken);
        }
        let ByteList { bytes: mut list, state: before } = taken;
        let ghost targets = wcontainers_channel::view_targets(buffers@);
        // Delivered bytes are dropped once they are at least as many as the undelivered ones, so each byte moves at
        // most once on average.
        let mut head = before.head;
        let length = list.len();
        if head >= length - head {
            let ghost kept = list@;
            list.as_mut_slice().copy_within(head..length, usize::MIN);
            list.truncate(length - head);
            proof {
                assert forall|slot: int| 0 <= slot < list@.len() implies #[trigger] list@[slot]
                    == kept[head + slot] by {}
            }
            head = usize::MIN;
        }
        let mut state = ListState {
            head,
            history: before.history,
            history_from: before.history_from,
            delivered: before.delivered,
        };
        let mut accepted = usize::MIN;
        let mut refused = false;
        let ghost mut held = Seq::<Seq<u8>>::empty();
        let mut index = usize::MIN;
        while index < buffers.len() && !refused
            invariant
                index <= buffers@.len(),
                targets == wcontainers_channel::view_targets(buffers@),
                holds_list(list@, state),
                held.len() == index,
                accepted == held.flatten().len(),
                accepted <= list@.len(),
                state.delivered@ == before.delivered@,
                state.history@ == before.history@ + held.flatten(),
                before.history_from@.is_prefix_of(state.history_from@),
                forall|position: int|
                    before.history@.len() <= position < state.history_from@.len()
                        ==> wcontainers_channel::lies_in(
                        #[trigger] state.history_from@[position],
                        1,
                        targets,
                    ),
                forall|earlier: int|
                    0 <= earlier < index ==> #[trigger] held[earlier].len()
                        == targets[earlier].length,
                forall|earlier: int|
                    0 <= earlier < index ==> wcontainers_volatile_bytes::ever_holds(
                        targets[earlier],
                        0,
                        #[trigger] held[earlier],
                    ),
                wcontainers_channel::deserialize_each::<u8>(held) == Some(held.flatten()),
                accepted == 0 ==> forall|earlier: int|
                    0 <= earlier < index ==> #[trigger] targets[earlier].length == 0,
            decreases
                    buffers.len() - index + if refused {
                        0int
                    } else {
                        1int
                    },
        {
            let buffer = &buffers[index];
            let length = buffer.len();
            let start = list.len();
            let ghost target = buffer.spec_view_target();
            let ghost mut copied = Seq::<u8>::empty();
            let ghost old_state = state;
            let ghost old_held = held;
            proof {
                assert(target == targets[index as int]);
            }
            let reserved = if length == u64::MIN {
                true
            } else if length <= (usize::MAX - start) as u64 {
                list.try_reserve(length as usize).is_ok()
            } else {
                false
            };
            if !reserved {
                refused = true;
            } else if length > u64::MIN {
                let end = start + length as usize;
                let ghost old_contents = list@;
                list.resize(end, u8::MIN);
                let ghost resized = list@;
                proof {
                    assert(resized.subrange(0, start as int) =~= old_contents);
                }
                let Ghost(bytes) = copy_into_list(list.as_mut_slice(), start, buffer);
                let ghost from = Seq::new(length as nat, |offset: int| byte_at(target, offset));
                proof {
                    copied = bytes;
                    assert(list@.subrange(0, start as int) == resized.subrange(0, start as int));
                    assert(list@.subrange(0, start as int) == old_contents);
                }
                state =
                ListState {
                    head: state.head,
                    history: Ghost(state.history@ + copied),
                    history_from: Ghost(state.history_from@ + from),
                    delivered: state.delivered,
                };
                proof {
                    let length_before = old_state.history@.len();
                    assert forall|slot: int|
                        state.head <= slot < list@.len() implies #[trigger] list@[slot]
                        == state.history@[state.delivered@ + slot - state.head] by {
                        if slot < start {
                            assert(list@[slot] == list@.subrange(0, start as int)[slot]);
                            assert(old_contents[slot] == old_state.history@[old_state.delivered@
                                + slot - old_state.head]);
                        } else {
                            assert(list@[slot] == copied[slot - start]);
                        }
                    }
                    assert forall|position: int|
                        0 <= position
                            < state.history@.len() implies wcontainers_volatile_bytes::ever_holds(
                        #[trigger] state.history_from@[position],
                        0,
                        seq![state.history@[position]],
                    ) by {
                        if position >= length_before {
                            let offset = position - length_before;
                            assert(state.history_from@[position] == byte_at(target, offset));
                            assert(state.history@[position] == copied[offset]);
                            assert(wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                            target.ownership@, target.start as int + 0 + offset, copied[offset]));
                            assert(seq![copied[offset]][0] == copied[offset]);
                        } else {
                            assert(state.history_from@[position]
                                == old_state.history_from@[position]);
                            assert(state.history@[position] == old_state.history@[position]);
                        }
                    }
                    assert(holds_list(list@, state));
                    assert forall|position: int|
                        before.history@.len() <= position
                            < state.history_from@.len() implies wcontainers_channel::lies_in(
                        #[trigger] state.history_from@[position],
                        1,
                        targets,
                    ) by {
                        if position >= length_before {
                            let offset = position - length_before;
                            assert(state.history_from@[position] == byte_at(target, offset));
                            assert(targets[index as int].ownership@ == target.ownership@);
                        } else {
                            assert(state.history_from@[position]
                                == old_state.history_from@[position]);
                        }
                    }
                }
                accepted += length as usize;
            }
            if !refused {
                proof {
                    held.lemma_flatten_push(copied);
                    held = held.push(copied);
                    assert(held.drop_last() =~= old_held);
                    assert(held.last() == copied);
                    assert(held.flatten() =~= old_held.flatten() + copied);
                    assert(state.history@ =~= before.history@ + held.flatten());
                    assert forall|earlier: int|
                        0 <= earlier < index + 1 implies #[trigger] held[earlier].len()
                        == targets[earlier].length by {
                        if earlier < index {
                            assert(held[earlier] == old_held[earlier]);
                        }
                    }
                    assert forall|earlier: int|
                        0 <= earlier < index + 1 implies wcontainers_volatile_bytes::ever_holds(
                        targets[earlier],
                        0,
                        #[trigger] held[earlier],
                    ) by {
                        if earlier < index {
                            assert(held[earlier] == old_held[earlier]);
                        }
                    }
                }
                index += 1;
            }
        }
        proof {
            let taken = held;
            lemma_untaken_buffers_hold_nothing(taken, (targets.len() - index) as nat);
            held =
            taken + Seq::new((targets.len() - index) as nat, |later: int| Seq::<u8>::empty());
            assert forall|earlier: int|
                0 <= earlier
                    < targets.len() implies #[trigger] wcontainers_channel::is_held_in_order(
                targets,
                held,
                earlier,
            ) by {
                if earlier < index {
                    assert(held[earlier] == taken[earlier]);
                    assert forall|before_earlier: int|
                        0 <= before_earlier < earlier implies #[trigger] held[before_earlier].len()
                        == targets[before_earlier].length by {
                        assert(held[before_earlier] == taken[before_earlier]);
                    }
                }
            }
            assert(held.len() == targets.len());
            assert(state.history@.skip(before.history@.len() as int) =~= held.flatten());
            if accepted == 0 {
                assert(held.flatten() =~= Seq::<u8>::empty());
                assert(state.history@ =~= before.history@);
            }
        }
        *self = ByteList { bytes: list, state };
        if refused && accepted == 0 {
            Err(OutOfMemoryError)
        } else {
            Ok(accepted)
        }
    }

    /// Counts the messages written and not yet delivered.
    fn undelivered(&self) -> (count: usize)
        ensures
            count == self.written().len() - self.deliveries().len(),
    {
        proof {
            use_type_invariant(self);
        }
        self.bytes.len() - self.state.head
    }

    /// Lends the next messages, at most `limit` of them, which are counted as delivered when the borrowed bytes are dropped.
    fn read(&mut self, limit: NonZeroU64) -> (borrowed: Result<ListBytes<'_>, EmptyError>)
        ensures
            final(self).written() == old(self).written(),
            final(self).written_from() == old(self).written_from(),
            final(self).deliveries() == old(self).deliveries() + old(self).readable(limit),
            wcontainers_channel::delivers(
                Self::delivery_guarantee(),
                old(self).written().len(),
                old(self).deliveries() + old(self).readable(limit),
            ),
            match borrowed {
                Ok(bytes) => {
                    &&& old(self).readable(limit).len() > 0
                    &&& old(self).readable(limit).len() <= limit.get()
                    &&& wcontainers_channel::lends(
                        bytes,
                        old(self).written(),
                        old(self).written_from(),
                        old(self).readable(limit),
                    )
                },
                Err(error) => old(self).readable(limit).len() == 0 && old(
                    self,
                ).read_error_is_applicable(error),
            },
    {
        proof {
            use_type_invariant(&*self);
            self.lemma_lends_next(limit);
        }
        let head = self.state.head;
        let queued = self.bytes.len() - head;
        if queued == 0 {
            return Err(EmptyError);
        }
        let count = if limit.get() < queued as u64 {
            limit.get() as usize
        } else {
            queued
        };
        let ghost delivered = self.state.delivered@;
        self.state = ListState {
            head: head + count,
            history: self.state.history,
            history_from: self.state.history_from,
            delivered: Ghost((delivered + count) as nat),
        };
        proof {
            assert(self.deliveries() =~= old(self).deliveries() + old(self).readable(limit));
        }
        Ok(ListBytes { bytes: &self.bytes.as_slice()[head..head + count] })
    }

    /// Copies the next messages, at most `limit` of them, into the buffer, and returns the number of bytes placed.
    fn read_into<Bytes: VolatileBytesMut>(
        &mut self,
        buffer: &mut Bytes,
        limit: NonZeroU64,
    ) -> (read: Result<usize, EmptyError>)
        requires
            old(buffer).spec_view_target().length == <u8 as wcontainers_channel::Message>::length()
                * limit.get(),
        ensures
            final(self).written() == old(self).written(),
            final(self).written_from() == old(self).written_from(),
            final(self).deliveries() == old(self).deliveries() + old(self).readable(limit),
            wcontainers_channel::delivers(
                Self::delivery_guarantee(),
                old(self).written().len(),
                old(self).deliveries() + old(self).readable(limit),
            ),
            final(buffer).spec_view_target() == old(buffer).spec_view_target(),
            match read {
                Ok(count) => {
                    &&& 0 < old(self).readable(limit).len() <= limit.get()
                    &&& count == vstd::math::min(
                        (<u8 as wcontainers_channel::Message>::length() * old(self).readable(
                            limit,
                        ).len()) as int,
                        usize::MAX as int,
                    )
                    &&& wcontainers_channel::wrote_written_bytes::<u8>(
                        old(buffer).write_log_sequence(),
                        final(buffer).write_log_sequence(),
                        old(buffer).spec_view_target(),
                        count,
                        old(self).written_from(),
                        old(self).readable(limit),
                    )
                },
                Err(error) => old(self).readable(limit).len() == 0 && old(
                    self,
                ).read_error_is_applicable(error) && *final(buffer) == *old(buffer),
            },
    {
        let ghost positions = old(self).readable(limit);
        let ghost written_from = old(self).written_from();
        let ghost target = buffer.spec_view_target();
        let lent = match self.read(limit) {
            Ok(lent) => lent,
            Err(error) => {
                return Err(error);
            },
        };
        let count = lent.bytes.len();
        proof {
            assert(count as u64 == lent.length());
        }
        buffer.write_at(u64::MIN, lent.bytes);
        proof {
            let values = lent.bytes@;
            assert forall|index: int|
                0 <= index < values.len() implies wcontainers_volatile_bytes::ever_holds(
                written_from[positions[index / 1int] as int],
                (index % 1int) as u64,
                seq![#[trigger] values[index]],
            ) by {
                assert(lent.ever_held(index, values[index]));
            }
        }
        Ok(count)
    }

    /// Lends the next messages, at most `limit` of them, which stay undelivered.
    fn peek(&self, limit: NonZeroU64) -> (peeked: Result<ListBytes<'_>, EmptyError>)
        ensures
            wcontainers_channel::delivers(
                Self::delivery_guarantee(),
                self.written().len(),
                self.deliveries() + self.readable(limit),
            ),
            match peeked {
                Ok(bytes) => {
                    &&& self.readable(limit).len() > 0
                    &&& self.readable(limit).len() <= limit.get()
                    &&& wcontainers_channel::lends(
                        bytes,
                        self.written(),
                        self.written_from(),
                        self.readable(limit),
                    )
                },
                Err(error) => self.readable(limit).len() == 0 && self.peek_error_is_applicable(
                    error,
                ),
            },
    {
        proof {
            use_type_invariant(self);
            self.lemma_lends_next(limit);
        }
        let head = self.state.head;
        let queued = self.bytes.len() - head;
        if queued == 0 {
            return Err(EmptyError);
        }
        let count = if limit.get() < queued as u64 {
            limit.get() as usize
        } else {
            queued
        };
        Ok(ListBytes { bytes: &self.bytes.as_slice()[head..head + count] })
    }

    /// Shows that the next readable messages are delivered in order, each once, and lie in the list from the head.
    proof fn lemma_lends_next(&self, limit: NonZeroU64)
        requires
            self.is_list(),
        ensures
            wcontainers_channel::delivers(
                Self::delivery_guarantee(),
                self.written().len(),
                self.deliveries() + self.readable(limit),
            ),
            forall|bytes: ListBytes|
                bytes.bytes@ == self.bytes@.subrange(
                    self.state.head as int,
                    self.state.head + self.readable(limit).len(),
                ) ==> #[trigger] wcontainers_channel::lends(
                    bytes,
                    self.written(),
                    self.written_from(),
                    self.readable(limit),
                ),
    {
        let positions = self.deliveries() + self.readable(limit);
        let delivered = self.state.delivered@;
        let readable = self.readable(limit);
        let head = self.state.head as int;
        assert(forall|index: int|
            0 <= index < positions.len() ==> #[trigger] positions[index] == index);
        assert forall|bytes: ListBytes|
            bytes.bytes@ == self.bytes@.subrange(
                head,
                head + readable.len(),
            ) implies #[trigger] wcontainers_channel::lends(
            bytes,
            self.written(),
            self.written_from(),
            readable,
        ) by {
            let values = self.written().subrange(
                delivered as int,
                (delivered + readable.len()) as int,
            );
            assert forall|index: int| 0 <= index < values.len() implies bytes.ever_held(
                index,
                #[trigger] values[index],
            ) by {
                assert(self.bytes@[head + index] == self.written()[delivered + index]);
            }
            assert(wcontainers_channel::delivered_messages(self.written(), readable) =~= values);
            assert(<u8 as wcontainers_channel::Message>::deserialize(values) == Some(
                wcontainers_channel::delivered_messages(self.written(), readable),
            ));
            assert forall|index: int, value: u8| #[trigger]
                bytes.ever_held(index, value) implies wcontainers_volatile_bytes::ever_holds(
                self.written_from()[readable[index / 1int] as int],
                (index % 1int) as u64,
                seq![value],
            ) by {
                assert(index / 1int == index);
                assert(index % 1int == 0);
                assert(self.bytes@[head + index] == self.written()[delivered + index]);
                assert(value == self.written()[delivered + index]);
            }
        }
    }

    /// Tells whether a `read` would lend messages.
    fn is_readable(&self) -> (readable: bool)
        ensures
            readable <==> exists|limit: NonZeroU64| (#[trigger] self.readable(limit)).len() > 0,
    {
        proof {
            use_type_invariant(self);
            let one = vstd::std_specs::nonzero::nonzero_from_primitive(1u64);
            assert(one.get() == 1);
            if self.queued() > 0 {
                assert(self.readable(one).len() > 0);
            }
        }
        self.bytes.len() > self.state.head
    }

    /// Tells whether every message in `written()` has been delivered.
    fn is_delivered(&self) -> (delivered: bool)
        ensures
            delivered <==> forall|position: nat|
                position < self.written().len() ==> #[trigger] self.deliveries().contains(position),
    {
        proof {
            use_type_invariant(self);
            let deliveries = self.deliveries();
            if self.queued() == 0 {
                assert forall|position: nat|
                    position < self.written().len() implies #[trigger] deliveries.contains(
                    position,
                ) by {
                    assert(deliveries[position as int] == position);
                }
            } else {
                let missing = self.state.delivered@;
                assert(!deliveries.contains(missing));
            }
        }
        self.bytes.len() == self.state.head
    }
}

impl<Buffer: VolatileBytes, WakerSlot> UnboundedListChannel<Buffer, WakerSlot> {
    pub closed spec fn written(&self) -> Seq<u8> {
        self.list.written()
    }

    pub closed spec fn written_from(&self) -> Seq<wcontainers_volatile_bytes::MemoryViewTarget> {
        self.list.written_from()
    }

    pub closed spec fn deliveries(&self) -> Seq<nat> {
        self.list.deliveries()
    }

    /// Returns an empty channel, which takes memory only when bytes are written.
    pub fn new(waiting_reader: WakerSlot, waiting_writer: WakerSlot) -> (channel: Self)
        ensures
            channel.written() == Seq::<u8>::empty(),
            channel.written_from() == Seq::<wcontainers_volatile_bytes::MemoryViewTarget>::empty(),
            channel.deliveries() == Seq::<nat>::empty(),
    {
        UnboundedListChannel {
            list: ByteList::new(),
            waiting_reader,
            waiting_writer,
            buffer: PhantomData,
        }
    }
}

/// A place that keeps the task waiting on one side of a channel.
pub trait WaitingTask {
    /// Wakes the kept task, if there is one, and keeps none.
    fn wake(&self);

    /// Keeps the task of the context, unless the kept one would wake the same task.
    fn keep(&self, context: &mut Context<'_>);
}

// VERUS: no description of `core::cell::Cell` or `core::task::Waker` in vstd, so this is unchecked.
#[verifier::external]
impl WaitingTask for Cell<Option<Waker>> {
    fn wake(&self) {
        if let Some(waker) = self.take() {
            waker.wake();
        }
    }

    fn keep(&self, context: &mut Context<'_>) {
        let kept = self.take();
        let same = kept.as_ref().is_some_and(|kept| kept.will_wake(context.waker()));
        self.set(
            if same {
                kept
            } else {
                Some(context.waker().clone())
            },
        );
    }
}

// VERUS: no `where` clause on a generic associated type of a trait implementation, which Rust requires here because
// `Buffer` and `WakerSlot` need not be `'static`, so the block is unchecked; made `'static` with no `where`, it is
// checked as it stands.
#[verifier::external]
impl<Buffer: VolatileBytes, WakerSlot: WaitingTask> Channel<u8> for UnboundedListChannel<
    Buffer,
    WakerSlot,
> {
    type WriteError = OutOfMemoryError;

    type ReadError = EmptyError;

    type PeekError = EmptyError;

    type WriteBuffer = Buffer;

    type Borrowed<'channel> = ListBytes<'channel> where Self: 'channel;

    type Peeked<'channel> = ListBytes<'channel> where Self: 'channel;

    open spec fn delivery_guarantee() -> wcontainers_channel::DeliveryGuarantee {
        ByteList::delivery_guarantee()
    }

    open spec fn written(&self) -> Seq<u8> {
        UnboundedListChannel::written(self)
    }

    open spec fn written_from(&self) -> Seq<wcontainers_volatile_bytes::MemoryViewTarget> {
        UnboundedListChannel::written_from(self)
    }

    open spec fn deliveries(&self) -> Seq<nat> {
        UnboundedListChannel::deliveries(self)
    }

    closed spec fn readable(&self, limit: NonZeroU64) -> Seq<nat> {
        self.list.readable(limit)
    }

    closed spec fn write_error_is_applicable(&self, error: OutOfMemoryError) -> bool {
        self.list.write_error_is_applicable(error)
    }

    closed spec fn read_error_is_applicable(&self, error: EmptyError) -> bool {
        self.list.read_error_is_applicable(error)
    }

    closed spec fn peek_error_is_applicable(&self, error: EmptyError) -> bool {
        self.list.peek_error_is_applicable(error)
    }

    broadcast proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64) {
        self.list.lemma_always_true(first, second)
    }

    fn write(&mut self, buffers: &[Buffer]) -> (wrote: Result<usize, OutOfMemoryError>) {
        let wrote = self.list.write(buffers);
        if matches!(wrote, Ok(count) if count > usize::MIN) {
            self.waiting_reader.wake();
        }
        wrote
    }

    fn read(&mut self, limit: NonZeroU64) -> (borrowed: Result<ListBytes<'_>, EmptyError>) {
        let undelivered = self.list.undelivered() as u64;
        if undelivered > u64::MIN && undelivered <= limit.get() {
            self.waiting_writer.wake();
        }
        self.list.read(limit)
    }

    fn read_into<Bytes: VolatileBytesMut>(
        &mut self,
        buffer: &mut Bytes,
        limit: NonZeroU64,
    ) -> (read: Result<usize, EmptyError>) {
        let undelivered = self.list.undelivered() as u64;
        if undelivered > u64::MIN && undelivered <= limit.get() {
            self.waiting_writer.wake();
        }
        self.list.read_into(buffer, limit)
    }

    fn peek(&self, limit: NonZeroU64) -> (peeked: Result<ListBytes<'_>, EmptyError>) {
        self.list.peek(limit)
    }

    fn poll_readable(&self, context: &mut Context<'_>) -> (polled: Poll<()>) {
        if self.list.is_readable() {
            proof {
                let limit = choose|limit: NonZeroU64|
                    (#[trigger] self.list.readable(limit)).len() > 0;
                assert(Channel::<u8>::readable(self, limit).len() > 0);
            }
            return Poll::Ready(());
        }
        self.waiting_reader.keep(context);
        Poll::Pending
    }

    fn poll_delivered(&self, context: &mut Context<'_>) -> (polled: Poll<()>) {
        if self.list.is_delivered() {
            return Poll::Ready(());
        }
        proof {
            let position = choose|position: nat|
                position < self.list.written().len() && !self.list.deliveries().contains(position);
            assert(!Channel::<u8>::deliveries(self).contains(position));
        }
        self.waiting_writer.keep(context);
        Poll::Pending
    }
}

} // verus!
