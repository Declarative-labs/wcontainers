//! A window of `length` bytes into a view, `offset` bytes in: what a table lends for one access.
use core::marker::PhantomData;
use vstd::prelude::*;
#[cfg(verus_keep_ghost)]
use wcontainers_volatile_bytes::{ever_holds, writes_to, MemoryViewTarget};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

/// The window lives no longer than the borrow it was lent for, so a kernel cannot keep it once the core moves on.
pub struct Window<'memory, V: VolatileBytes> {
    view: V,
    offset: u64,
    length: u64,
    lent: PhantomData<&'memory ()>,
}

impl<'memory, V: VolatileBytes> Window<'memory, V> {
    #[verifier::type_invariant]
    spec fn fits(self) -> bool {
        self.offset + self.length <= self.view.spec_view_target().length
    }

    pub fn new(view: V, offset: u64, length: u64) -> (window: Self)
        requires
            offset + length <= view.spec_view_target().length,
        ensures
            wcontainers_volatile_bytes::views_bytes_of(window, view, offset as int, length as int),
    {
        Window { view, offset, length, lent: PhantomData }
    }
}

impl<'memory, V: VolatileBytes> VolatileBytes for Window<'memory, V> {
    closed spec fn spec_view_target(&self) -> MemoryViewTarget {
        MemoryViewTarget {
            ownership: self.view.spec_view_target().ownership,
            start: (self.view.spec_view_target().start + self.offset) as nat,
            length: self.length,
        }
    }

    fn len(&self) -> (length: u64) {
        self.length
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: [u8; LENGTH]) {
        proof {
            use_type_invariant(self);
        }
        let bytes = self.view.read_array_at::<LENGTH>(self.offset + offset);
        proof {
            let target = self.spec_view_target();
            assert forall|index: int|
                0 <= index
                    < bytes@.len() implies wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
            target.ownership@, target.start as int + offset + index, #[trigger] bytes@[index]) by {
                assert(target.start as int + offset + index
                    == self.view.spec_view_target().start as int + (self.offset + offset) + index);
            }
        }
        bytes
    }
}

impl<'memory, V: VolatileBytesMut + Copy> VolatileBytesMut for Window<'memory, V> {
    closed spec fn write_log_sequence(&self) -> Seq<
        wcontainers_volatile_bytes::memory_allocation::MemoryWrite,
    > {
        self.view.write_log_sequence()
    }

    proof fn borrow_write_log(tracked &self) -> (tracked log:
        &wcontainers_volatile_bytes::memory_allocation::MemoryWriteLog) {
        self.view.borrow_write_log()
    }

    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        proof {
            use_type_invariant(&*self);
        }
        let ghost before = self.view;
        let at = self.offset + offset;
        let mut view = self.view;
        view.write_array_at::<LENGTH>(at, bytes);
        *self = Window { view, offset: self.offset, length: self.length, lent: PhantomData };
        proof {
            let target = self.spec_view_target();
            assert forall|index: int|
                0 <= index
                    < bytes@.len() implies wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
            target.ownership@, target.start as int + offset + index, #[trigger] bytes@[index]) by {
                assert(before.spec_view_target().ownership@ == target.ownership@);
                assert(target.start as int + offset + index
                    == before.spec_view_target().start as int + at + index);
            }
            assert(writes_to(before.spec_view_target(), at, bytes@) =~= writes_to(
                old(self).spec_view_target(),
                offset,
                bytes@,
            ));
        }
    }

    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(source);
        }
        let ghost start = *self;
        let ghost mut moved: Seq<u8> = Seq::empty();
        let mut index: usize = 0;
        while index < length
            invariant
                index <= length,
                offset + length <= start.spec_view_target().length,
                source_offset + length <= source.spec_view_target().length,
                moved.len() == index,
                self.spec_view_target() == start.spec_view_target(),
                ever_holds(source.spec_view_target(), source_offset, moved),
                ever_holds(start.spec_view_target(), offset, moved),
                self.write_log_sequence() == start.write_log_sequence() + writes_to(
                    start.spec_view_target(),
                    offset,
                    moved,
                ),
            decreases length - index,
        {
            let at = index as u64;
            let byte = source.read_array_at::<1>(source_offset + at);
            let ghost before_write = *self;
            self.write_array_at::<1>(offset + at, byte);
            proof {
                assert(wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                    source.spec_view_target().ownership@,
                    source.spec_view_target().start as int + (source_offset + at) as u64 + 0,
                    byte@[0],
                ));
                assert(wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                    start.spec_view_target().ownership@,
                    start.spec_view_target().start as int + (offset + at) as u64 + 0,
                    byte@[0],
                ));
                let pushed = moved.push(byte@[0]);
                assert forall|position: int|
                    0 <= position
                        < pushed.len() implies wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(

                    source.spec_view_target().ownership@,
                    source.spec_view_target().start as int + source_offset + position,
                    #[trigger] pushed[position],
                ) && wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                    start.spec_view_target().ownership@,
                    start.spec_view_target().start as int + offset + position,
                    pushed[position],
                ) by {
                    if position < index {
                        assert(pushed[position] == moved[position]);
                    } else {
                        assert(pushed[position] == byte@[0]);
                        assert(source.spec_view_target().start as int + source_offset + position
                            == source.spec_view_target().start as int + (source_offset + at) as u64
                            + 0);
                        assert(start.spec_view_target().start as int + offset + position
                            == start.spec_view_target().start as int + (offset + at) as u64 + 0);
                    }
                }
                assert(writes_to(start.spec_view_target(), offset, pushed) =~= writes_to(
                    start.spec_view_target(),
                    offset,
                    moved,
                ) + writes_to(before_write.spec_view_target(), (offset + at) as u64, byte@));
                moved = pushed;
            }
            index = index + 1;
        }
    }
}

/// A window lent for reading: the same bytes as a window, with no way to write them.
pub struct ReadWindow<'memory, V: VolatileBytes> {
    window: Window<'memory, V>,
}

impl<'memory, V: VolatileBytes> ReadWindow<'memory, V> {
    pub(crate) fn new(view: V, offset: u64, length: u64) -> (read: Self)
        requires
            offset + length <= view.spec_view_target().length,
        ensures
            wcontainers_volatile_bytes::views_bytes_of(read, view, offset as int, length as int),
    {
        ReadWindow { window: Window::new(view, offset, length) }
    }
}

impl<'memory, V: VolatileBytes> VolatileBytes for ReadWindow<'memory, V> {
    closed spec fn spec_view_target(&self) -> MemoryViewTarget {
        self.window.spec_view_target()
    }

    fn len(&self) -> (length: u64) {
        self.window.len()
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: [u8; LENGTH]) {
        self.window.read_array_at(offset)
    }
}

} // verus!
