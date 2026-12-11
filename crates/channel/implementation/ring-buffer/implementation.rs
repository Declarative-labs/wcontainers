//! Bytes carried in order, each once, through a ring over storage the caller lends: one copy in, none out.
#![no_std]

use core::cell::Cell;
use core::marker::PhantomData;
use core::num::NonZeroU64;
use core::task::{Context, Poll, Waker};

use vstd::prelude::*;
use wcontainers_channel::{Channel, LentBytes};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

broadcast use vstd::std_specs::nonzero::group_nonzero_axioms;

/// The slot `index` places after `start` in a ring of `capacity` slots.
pub open spec fn ring_slot(start: int, index: int, capacity: int) -> int {
    if start + index < capacity {
        start + index
    } else {
        start + index - capacity
    }
}

/// Whether the slot is one of the `count` slots from `start` in a ring of `capacity` slots.
pub open spec fn in_window(start: int, count: int, capacity: int, slot: int) -> bool {
    if start + count <= capacity {
        start <= slot < start + count
    } else {
        start <= slot || slot < start + count - capacity
    }
}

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

/// The ring's storage is full, so a write with bytes takes none.
pub struct FullError;

/// The ring holds no undelivered byte.
pub struct EmptyError;

/// Where the undelivered bytes lie and what was ever written and delivered.
struct RingState {
    /// The slot of the oldest undelivered byte.
    head: usize,
    /// How many bytes are undelivered.
    queued: usize,
    history: Ghost<Seq<u8>>,
    history_from: Ghost<Seq<wcontainers_volatile_bytes::MemoryViewTarget>>,
    delivered: Ghost<nat>,
}

/// Undelivered bytes in a ring over storage the caller lends, with what was ever written and delivered.
// VERUS: no mutable borrow of a field of a type with a type invariant unless the call cannot unwind, so the ring is a
// type of its own that each write takes out of the channel and puts back.
struct RingBuffer<'storage> {
    storage: &'storage mut [u8],
    state: RingState,
}

/// A channel of bytes from one writer to one reader, held in a ring over storage the caller lends.
// VERUS: no description of `core::cell::Cell` or `core::task::Waker` in vstd, so the two places that keep a waiting
// task are of a type parameter, and the one unchecked item is the implementation of `WaitingTask` that wakes.
pub struct RingBufferChannel<'storage, Buffer: VolatileBytes, WakerSlot> {
    ring: RingBuffer<'storage>,
    waiting_reader: WakerSlot,
    waiting_writer: WakerSlot,
    buffer: PhantomData<Buffer>,
}

/// Bytes of the ring lent to a reader.
pub struct RingBytes<'channel> {
    window: RingWindow<'channel>,
}

/// `count` slots of the storage from `start`, wrapping at its end.
struct RingWindow<'channel> {
    storage: &'channel [u8],
    start: usize,
    count: usize,
}

impl<'channel> RingWindow<'channel> {
    #[verifier::type_invariant]
    spec fn lies_inside(self) -> bool {
        &&& self.count <= self.storage@.len()
        &&& (self.start < self.storage@.len() || self.count == 0)
    }

    /// The byte at the index.
    closed spec fn byte(&self, index: int) -> u8 {
        self.storage@[ring_slot(self.start as int, index, self.storage@.len() as int)]
    }

    /// Copies the bytes from the offset into the whole buffer.
    fn read_at(&self, offset: u64, into: &mut [u8])
        requires
            offset + old(into)@.len() <= self.count,
        ensures
            final(into)@.len() == old(into)@.len(),
            forall|index: int|
                0 <= index < final(into)@.len() ==> #[trigger] final(into)@[index] == self.byte(
                    offset + index,
                ),
    {
        proof {
            use_type_invariant(self);
        }
        if into.is_empty() {
            return;
        }
        let capacity = self.storage.len();
        let offset = offset as usize;
        let first = if offset < capacity - self.start {
            self.start + offset
        } else {
            offset - (capacity - self.start)
        };
        let to_end = capacity - first;
        let length = into.len();
        if length <= to_end {
            into.copy_from_slice(&self.storage[first..first + length]);
        } else {
            let (front, back) = into.split_at_mut(to_end);
            front.copy_from_slice(&self.storage[first..capacity]);
            back.copy_from_slice(&self.storage[usize::MIN..length - to_end]);
        }
    }
}

impl<'channel> LentBytes for RingBytes<'channel> {
    closed spec fn length(&self) -> u64 {
        self.window.count as u64
    }

    closed spec fn ever_held(&self, index: int, value: u8) -> bool {
        0 <= index < self.window.count && self.window.byte(index) == value
    }

    fn len(&self) -> (length: u64) {
        self.window.count as u64
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) {
        self.window.read_at(offset, into)
    }
}

/// Shows where the slots after the undelivered bytes lie in a ring, and that they are none of the undelivered ones.
proof fn lemma_ring_slots(head: int, queued: int, count: int, capacity: int)
    requires
        0 <= head < capacity,
        0 <= queued,
        0 <= count,
        queued + count <= capacity,
    ensures
        forall|index: int|
            0 <= index < queued ==> !in_window(
                ring_slot(head, queued, capacity),
                count,
                capacity,
                #[trigger] ring_slot(head, index, capacity),
            ),
        forall|index: int|
            0 <= index < count ==> #[trigger] ring_slot(
                ring_slot(head, queued, capacity),
                index,
                capacity,
            ) == ring_slot(head, queued + index, capacity),
        forall|index: int|
            0 <= index < capacity ==> 0 <= #[trigger] ring_slot(head, index, capacity) < capacity,
{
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

/// Copies `count` bytes from the start of the buffer into the slots from `tail`, and returns them.
fn copy_into_ring<Buffer: VolatileBytes>(
    storage: &mut [u8],
    tail: usize,
    buffer: &Buffer,
    count: usize,
) -> (copied: Ghost<Seq<u8>>)
    requires
        tail < old(storage)@.len(),
        count <= old(storage)@.len(),
        count <= buffer.spec_view_target().length,
    ensures
        final(storage)@.len() == old(storage)@.len(),
        copied@.len() == count,
        wcontainers_volatile_bytes::ever_holds(buffer.spec_view_target(), 0, copied@),
        forall|index: int|
            0 <= index < count ==> final(storage)@[ring_slot(
                tail as int,
                index,
                old(storage)@.len() as int,
            )] == #[trigger] copied@[index],
        forall|slot: int|
            0 <= slot < old(storage)@.len() && !in_window(
                tail as int,
                count as int,
                old(storage)@.len() as int,
                slot,
            ) ==> #[trigger] final(storage)@[slot] == old(storage)@[slot],
{
    let capacity = storage.len();
    let to_end = capacity - tail;
    if count <= to_end {
        buffer.read_at(u64::MIN, &mut storage[tail..tail + count]);
        let ghost copied = storage@.subrange(tail as int, tail + count);
        assert(forall|index: int|
            0 <= index < count ==> #[trigger] copied[index] == storage@[tail + index]);
        Ghost(copied)
    } else {
        buffer.read_at(u64::MIN, &mut storage[tail..capacity]);
        let ghost front = storage@.subrange(tail as int, capacity as int);
        buffer.read_at(to_end as u64, &mut storage[0..count - to_end]);
        let ghost back = storage@.subrange(0, count - to_end);
        let ghost copied = front + back;
        assert(forall|index: int|
            0 <= index < to_end ==> #[trigger] copied[index] == storage@[tail + index]);
        assert(forall|index: int|
            to_end <= index < count ==> #[trigger] copied[index] == storage@[index - to_end]);
        Ghost(copied)
    }
}

/// Whether the undelivered bytes lie in the storage from the head and every byte ever written was held by its memory.
spec fn holds_ring(contents: Seq<u8>, state: RingState) -> bool {
    let capacity = contents.len();
    &&& state.queued <= capacity
    &&& (state.head < capacity || (capacity == 0 && state.head == 0))
    &&& state.history@.len() == state.delivered@ + state.queued
    &&& state.history_from@.len() == state.history@.len()
    &&& forall|index: int|
        0 <= index < state.queued ==> #[trigger] contents[ring_slot(
            state.head as int,
            index,
            capacity as int,
        )] == state.history@[state.delivered@ + index]
    &&& forall|position: int|
        0 <= position < state.history@.len() ==> wcontainers_volatile_bytes::ever_holds(
            #[trigger] state.history_from@[position],
            0,
            seq![state.history@[position]],
        )
}

impl<'storage> RingBuffer<'storage> {
    #[verifier::type_invariant]
    spec fn is_ring(self) -> bool {
        holds_ring(self.storage@, self.state)
    }

    /// Exactly once, in the order written.
    pub open spec fn delivery_guarantee() -> wcontainers_channel::DeliveryGuarantee {
        wcontainers_channel::DeliveryGuarantee {
            count: wcontainers_channel::DeliveryCount::ExactlyOnce,
            order: wcontainers_channel::DeliveryOrder::AsWritten,
        }
    }

    /// The bytes of the storage.
    closed spec fn contents(&self) -> Seq<u8> {
        self.storage@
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
            vstd::math::min(limit.get() as int, self.state.queued as int) as nat,
            |index: int| (self.state.delivered@ + index) as nat,
        )
    }

    pub closed spec fn write_error_is_applicable(&self, error: FullError) -> bool {
        self.state.queued == self.storage@.len()
    }

    pub closed spec fn read_error_is_applicable(&self, error: EmptyError) -> bool {
        self.state.queued == 0
    }

    pub closed spec fn peek_error_is_applicable(&self, error: EmptyError) -> bool {
        self.state.queued == 0
    }

    /// Shows that a limit is only an upper bound: messages are readable with one limit exactly when with any other.
    pub proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64)
        ensures
            self.readable(first).len() > 0 <==> self.readable(second).len() > 0,
    {
    }

    /// Returns an empty ring over the storage.
    fn new(storage: &'storage mut [u8]) -> (ring: Self)
        ensures
            ring.written() == Seq::<u8>::empty(),
            ring.written_from() == Seq::<wcontainers_volatile_bytes::MemoryViewTarget>::empty(),
            ring.deliveries() == Seq::<nat>::empty(),
    {
        let ring = RingBuffer {
            storage,
            state: RingState {
                head: usize::MIN,
                queued: usize::MIN,
                history: Ghost(Seq::empty()),
                history_from: Ghost(Seq::empty()),
                delivered: Ghost(0),
            },
        };
        proof {
            assert(ring.deliveries() =~= Seq::<nat>::empty());
        }
        ring
    }

    /// Writes whole messages from the buffers in order, once, and returns the number of bytes written.
    fn write<Buffer: VolatileBytes>(&mut self, buffers: &[Buffer]) -> (wrote: Result<
        usize,
        FullError,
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
        let mut taken = RingBuffer::new(&mut []);
        core::mem::swap(self, &mut taken);
        proof {
            use_type_invariant(&taken);
        }
        let RingBuffer { storage: slots, state: before } = taken;
        let ghost targets = wcontainers_channel::view_targets(buffers@);
        let capacity = slots.len();
        let mut state = RingState {
            head: before.head,
            queued: before.queued,
            history: before.history,
            history_from: before.history_from,
            delivered: before.delivered,
        };
        let mut accepted = usize::MIN;
        let mut any_bytes = false;
        let ghost mut held = Seq::<Seq<u8>>::empty();
        let mut index = usize::MIN;
        while index < buffers.len() && !(any_bytes && state.queued == capacity)
            invariant
                index <= buffers@.len(),
                targets == wcontainers_channel::view_targets(buffers@),
                capacity == slots@.len(),
                holds_ring(slots@, state),
                held.len() == index,
                accepted == held.flatten().len(),
                state.head == before.head,
                state.delivered@ == before.delivered@,
                state.queued == before.queued + accepted,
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
                    0 <= earlier < index ==> #[trigger] wcontainers_channel::is_held_in_order(
                        targets,
                        held,
                        earlier,
                    ),
                forall|earlier: int|
                    0 <= earlier < index && held[earlier].len() < targets[earlier].length
                        ==> state.queued == capacity,
                wcontainers_channel::deserialize_each::<u8>(held) == Some(held.flatten()),
                !any_bytes ==> forall|earlier: int|
                    0 <= earlier < index ==> #[trigger] targets[earlier].length == 0,
                any_bytes && accepted == 0 ==> before.queued == capacity,
                accepted > 0 ==> any_bytes,
            decreases buffers.len() - index,
        {
            let buffer = &buffers[index];
            let length = buffer.len();
            let free = capacity - state.queued;
            let take: usize = if length <= free as u64 {
                length as usize
            } else {
                free
            };
            if length > 0 {
                any_bytes = true;
            }
            let ghost copied: Seq<u8>;
            let ghost old_state = state;
            let ghost old_held = held;
            let ghost target = buffer.spec_view_target();
            proof {
                assert(target == targets[index as int]);
            }
            if take > 0 {
                let head = state.head;
                let queued = state.queued;
                let tail = if queued < capacity - head {
                    head + queued
                } else {
                    queued - (capacity - head)
                };
                let ghost old_contents = slots@;
                let Ghost(bytes) = copy_into_ring(slots, tail, buffer, take);
                let ghost from = Seq::new(take as nat, |offset: int| byte_at(target, offset));
                proof {
                    copied = bytes;
                    lemma_ring_slots(head as int, queued as int, take as int, capacity as int);
                }
                state =
                RingState {
                    head,
                    queued: queued + take,
                    history: Ghost(state.history@ + copied),
                    history_from: Ghost(state.history_from@ + from),
                    delivered: state.delivered,
                };
                proof {
                    let length_before = old_state.history@.len();
                    assert forall|offset: int|
                        0 <= offset < state.queued implies #[trigger] slots@[ring_slot(
                        head as int,
                        offset,
                        capacity as int,
                    )] == state.history@[state.delivered@ + offset] by {
                        if offset < queued {
                            assert(old_contents[ring_slot(head as int, offset, capacity as int)]
                                == old_state.history@[old_state.delivered@ + offset]);
                        } else {
                            assert(slots@[ring_slot(tail as int, offset - queued, capacity as int)]
                                == copied[offset - queued]);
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
                    assert(holds_ring(slots@, state));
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
            } else {
                proof {
                    copied = Seq::empty();
                }
            }
            proof {
                held.lemma_flatten_push(copied);
                held = held.push(copied);
                assert(held.drop_last() =~= old_held);
                assert(held.last() == copied);
                assert(held.flatten() =~= old_held.flatten() + copied);
                assert(state.history@ =~= before.history@ + held.flatten());
                assert forall|earlier: int|
                    0 <= earlier < index
                        + 1 implies #[trigger] wcontainers_channel::is_held_in_order(
                    targets,
                    held,
                    earlier,
                ) by {
                    if earlier < index {
                        assert(wcontainers_channel::is_held_in_order(targets, old_held, earlier));
                        assert(held[earlier] == old_held[earlier]);
                        assert forall|before_earlier: int|
                            0 <= before_earlier < earlier implies #[trigger] held[before_earlier]
                            == old_held[before_earlier] by {}
                    } else {
                        assert(held[earlier] == copied);
                        if copied.len() > 0 {
                            assert forall|before_earlier: int|
                                0 <= before_earlier
                                    < earlier implies #[trigger] held[before_earlier].len()
                                == targets[before_earlier].length by {
                                assert(held[before_earlier] == old_held[before_earlier]);
                                assert(wcontainers_channel::is_held_in_order(
                                    targets,
                                    old_held,
                                    before_earlier,
                                ));
                            }
                        }
                    }
                }
                assert forall|earlier: int|
                    0 <= earlier < index + 1 && held[earlier].len()
                        < targets[earlier].length implies state.queued == capacity by {
                    if earlier < index {
                        assert(held[earlier] == old_held[earlier]);
                    }
                }
            }
            accepted += take;
            index += 1;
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
                    assert(wcontainers_channel::is_held_in_order(targets, taken, earlier));
                    assert forall|before_earlier: int|
                        0 <= before_earlier < earlier implies #[trigger] held[before_earlier]
                        == taken[before_earlier] by {}
                }
            }
            assert(held.len() == targets.len());
            assert(state.history@.skip(before.history@.len() as int) =~= held.flatten());
            if accepted == 0 {
                assert(held.flatten() =~= Seq::<u8>::empty());
                assert(state.history@ =~= before.history@);
            }
        }
        *self = RingBuffer { storage: slots, state };
        if accepted == 0 && any_bytes {
            Err(FullError)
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
        self.state.queued
    }

    /// Lends the next messages, at most `limit` of them, which are counted as delivered when the borrowed bytes are dropped.
    fn read(&mut self, limit: NonZeroU64) -> (borrowed: Result<RingBytes<'_>, EmptyError>)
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
        let queued = self.state.queued;
        if queued == 0 {
            return Err(EmptyError);
        }
        let capacity = self.storage.len();
        let head = self.state.head;
        let count = if limit.get() < queued as u64 {
            limit.get() as usize
        } else {
            queued
        };
        let next = if count < capacity - head {
            head + count
        } else {
            count - (capacity - head)
        };
        let ghost delivered = self.state.delivered@;
        proof {
            lemma_ring_slots(head as int, count as int, 0, capacity as int);
            assert forall|index: int|
                0 <= index < queued - count implies #[trigger] self.storage@[ring_slot(
                next as int,
                index,
                capacity as int,
            )] == self.state.history@[delivered + count + index] by {
                assert(ring_slot(next as int, index, capacity as int) == ring_slot(
                    head as int,
                    count + index,
                    capacity as int,
                ));
                assert(self.storage@[ring_slot(head as int, count + index, capacity as int)]
                    == self.state.history@[self.state.delivered@ + (count + index)]);
            }
        }
        self.state = RingState {
            head: next,
            queued: queued - count,
            history: self.state.history,
            history_from: self.state.history_from,
            delivered: Ghost((delivered + count) as nat),
        };
        proof {
            assert(self.deliveries() =~= old(self).deliveries() + old(self).readable(limit));
        }
        let lent = RingBytes { window: RingWindow { storage: &*self.storage, start: head, count } };
        Ok(lent)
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
        let ghost log = buffer.write_log_sequence();
        let bytes = match self.read(limit) {
            Ok(bytes) => bytes,
            Err(error) => {
                return Err(error);
            },
        };
        let window = &bytes.window;
        proof {
            use_type_invariant(window);
        }
        let (storage, start, count) = (window.storage, window.start, window.count);
        let capacity = storage.len();
        let to_end = capacity - start;
        let ghost values: Seq<u8>;
        if count <= to_end {
            let front = &storage[start..start + count];
            buffer.write_at(u64::MIN, front);
            proof {
                values = front@;
                assert forall|index: int| 0 <= index < values.len() implies #[trigger] values[index]
                    == window.byte(index) by {}
            }
        } else {
            let front = &storage[start..capacity];
            let back = &storage[usize::MIN..count - to_end];
            buffer.write_at(u64::MIN, front);
            buffer.write_at(to_end as u64, back);
            proof {
                values = front@ + back@;
                assert(wcontainers_volatile_bytes::writes_to(target, 0, front@)
                    + wcontainers_volatile_bytes::writes_to(target, to_end as u64, back@)
                    =~= wcontainers_volatile_bytes::writes_to(target, 0, values));
                assert forall|index: int| 0 <= index < values.len() implies #[trigger] values[index]
                    == window.byte(index) by {
                    if index >= to_end {
                        assert(values[index] == back@[index - to_end]);
                    }
                }
            }
        }
        proof {
            assert(values.len() == count);
            assert(wcontainers_volatile_bytes::ever_holds(target, 0, values));
            assert(buffer.write_log_sequence() == log + wcontainers_volatile_bytes::writes_to(
                target,
                0,
                values,
            ));
            assert forall|index: int|
                0 <= index < count implies wcontainers_volatile_bytes::ever_holds(
                written_from[positions[index / 1int] as int],
                (index % 1int) as u64,
                seq![#[trigger] values[index]],
            ) by {
                assert(bytes.ever_held(index, values[index]));
            }
        }
        Ok(count)
    }

    /// Lends the next messages, at most `limit` of them, which stay undelivered.
    fn peek(&self, limit: NonZeroU64) -> (peeked: Result<RingBytes<'_>, EmptyError>)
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
        let queued = self.state.queued;
        if queued == 0 {
            return Err(EmptyError);
        }
        let count = if limit.get() < queued as u64 {
            limit.get() as usize
        } else {
            queued
        };
        let window = RingWindow { storage: &*self.storage, start: self.state.head, count };
        Ok(RingBytes { window })
    }

    /// Shows that the next readable messages are delivered in order, each once, and lie in the ring from the head.
    proof fn lemma_lends_next(&self, limit: NonZeroU64)
        requires
            self.is_ring(),
        ensures
            wcontainers_channel::delivers(
                Self::delivery_guarantee(),
                self.written().len(),
                self.deliveries() + self.readable(limit),
            ),
            forall|bytes: RingBytes|
                bytes.window.storage@ == self.contents() && bytes.window.start == self.state.head
                    && bytes.window.count == self.readable(limit).len()
                    ==> #[trigger] wcontainers_channel::lends(
                    bytes,
                    self.written(),
                    self.written_from(),
                    self.readable(limit),
                ),
    {
        let positions = self.deliveries() + self.readable(limit);
        let delivered = self.state.delivered@;
        let readable = self.readable(limit);
        assert(forall|index: int|
            0 <= index < positions.len() ==> #[trigger] positions[index] == index);
        assert forall|bytes: RingBytes|
            bytes.window.storage@ == self.contents() && bytes.window.start == self.state.head
                && bytes.window.count
                == readable.len() implies #[trigger] wcontainers_channel::lends(
            bytes,
            self.written(),
            self.written_from(),
            readable,
        ) by {
            let values = self.written().subrange(
                delivered as int,
                (delivered + readable.len()) as int,
            );
            assert(forall|index: int|
                0 <= index < values.len() ==> bytes.ever_held(index, #[trigger] values[index]));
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
            if self.state.queued > 0 {
                assert(self.readable(one).len() > 0);
            }
        }
        self.state.queued > 0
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
            if self.state.queued == 0 {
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
        self.state.queued == 0
    }
}

impl<'storage, Buffer: VolatileBytes, WakerSlot> RingBufferChannel<'storage, Buffer, WakerSlot> {
    pub closed spec fn written(&self) -> Seq<u8> {
        self.ring.written()
    }

    pub closed spec fn written_from(&self) -> Seq<wcontainers_volatile_bytes::MemoryViewTarget> {
        self.ring.written_from()
    }

    pub closed spec fn deliveries(&self) -> Seq<nat> {
        self.ring.deliveries()
    }

    /// Returns an empty channel over the storage, which holds at most as many undelivered bytes as the storage has.
    pub fn new(
        storage: &'storage mut [u8],
        waiting_reader: WakerSlot,
        waiting_writer: WakerSlot,
    ) -> (channel: Self)
        ensures
            channel.written() == Seq::<u8>::empty(),
            channel.written_from() == Seq::<wcontainers_volatile_bytes::MemoryViewTarget>::empty(),
            channel.deliveries() == Seq::<nat>::empty(),
    {
        RingBufferChannel {
            ring: RingBuffer::new(storage),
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
// `'storage`, `Buffer` and `WakerSlot` need not be `'static`, so the block is unchecked; made `'static` with no
// `where`, it is checked as it stands.
#[verifier::external]
impl<'storage, Buffer: VolatileBytes, WakerSlot: WaitingTask> Channel<u8> for RingBufferChannel<
    'storage,
    Buffer,
    WakerSlot,
> {
    type WriteError = FullError;

    type ReadError = EmptyError;

    type PeekError = EmptyError;

    type WriteBuffer = Buffer;

    type Borrowed<'channel> = RingBytes<'channel> where Self: 'channel;

    type Peeked<'channel> = RingBytes<'channel> where Self: 'channel;

    open spec fn delivery_guarantee() -> wcontainers_channel::DeliveryGuarantee {
        RingBuffer::delivery_guarantee()
    }

    open spec fn written(&self) -> Seq<u8> {
        RingBufferChannel::written(self)
    }

    open spec fn written_from(&self) -> Seq<wcontainers_volatile_bytes::MemoryViewTarget> {
        RingBufferChannel::written_from(self)
    }

    open spec fn deliveries(&self) -> Seq<nat> {
        RingBufferChannel::deliveries(self)
    }

    closed spec fn readable(&self, limit: NonZeroU64) -> Seq<nat> {
        self.ring.readable(limit)
    }

    closed spec fn write_error_is_applicable(&self, error: FullError) -> bool {
        self.ring.write_error_is_applicable(error)
    }

    closed spec fn read_error_is_applicable(&self, error: EmptyError) -> bool {
        self.ring.read_error_is_applicable(error)
    }

    closed spec fn peek_error_is_applicable(&self, error: EmptyError) -> bool {
        self.ring.peek_error_is_applicable(error)
    }

    broadcast proof fn lemma_always_true(&self, first: NonZeroU64, second: NonZeroU64) {
        self.ring.lemma_always_true(first, second)
    }

    fn write(&mut self, buffers: &[Buffer]) -> (wrote: Result<usize, FullError>) {
        let wrote = self.ring.write(buffers);
        if matches!(wrote, Ok(count) if count > usize::MIN) {
            self.waiting_reader.wake();
        }
        wrote
    }

    fn read(&mut self, limit: NonZeroU64) -> (borrowed: Result<RingBytes<'_>, EmptyError>) {
        let undelivered = self.ring.undelivered() as u64;
        if undelivered > u64::MIN && undelivered <= limit.get() {
            self.waiting_writer.wake();
        }
        self.ring.read(limit)
    }

    fn read_into<Bytes: VolatileBytesMut>(
        &mut self,
        buffer: &mut Bytes,
        limit: NonZeroU64,
    ) -> (read: Result<usize, EmptyError>) {
        let undelivered = self.ring.undelivered() as u64;
        if undelivered > u64::MIN && undelivered <= limit.get() {
            self.waiting_writer.wake();
        }
        self.ring.read_into(buffer, limit)
    }

    fn peek(&self, limit: NonZeroU64) -> (peeked: Result<RingBytes<'_>, EmptyError>) {
        self.ring.peek(limit)
    }

    fn poll_readable(&self, context: &mut Context<'_>) -> (polled: Poll<()>) {
        if self.ring.is_readable() {
            proof {
                let limit = choose|limit: NonZeroU64|
                    (#[trigger] self.ring.readable(limit)).len() > 0;
                assert(Channel::<u8>::readable(self, limit).len() > 0);
            }
            return Poll::Ready(());
        }
        self.waiting_reader.keep(context);
        Poll::Pending
    }

    fn poll_delivered(&self, context: &mut Context<'_>) -> (polled: Poll<()>) {
        if self.ring.is_delivered() {
            return Poll::Ready(());
        }
        proof {
            let position = choose|position: nat|
                position < self.ring.written().len() && !self.ring.deliveries().contains(position);
            assert(!Channel::<u8>::deliveries(self).contains(position));
        }
        self.waiting_writer.keep(context);
        Poll::Pending
    }
}

} // verus!
