//! A window of `length` bytes into a view, `offset` bytes in: what a table lends for one access.
use vstd::prelude::*;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

verus! {

pub struct Window<V: VolatileBytes> {
    view: V,
    offset: u64,
    length: u64,
}

impl<V: VolatileBytes> Window<V> {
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
        Window { view, offset, length }
    }
}

impl<V: VolatileBytes> VolatileBytes for Window<V> {
    closed spec fn spec_view_target(&self) -> wcontainers_volatile_bytes::MemoryViewTarget {
        wcontainers_volatile_bytes::MemoryViewTarget {
            allocation: self.view.spec_view_target().allocation,
            start: (self.view.spec_view_target().start + self.offset) as nat,
            length: self.length,
        }
    }

    fn len(&self) -> (length: u64) {
        self.length
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> (bytes: Option<[u8; LENGTH]>) {
        proof {
            use_type_invariant(self);
        }
        if offset as u128 + LENGTH as u128 > self.length as u128 {
            return None;
        }
        let read = self.view.read_array_at::<LENGTH>(self.offset + offset);
        match read {
            Some(bytes) => {
                proof {
                    let target = self.spec_view_target();
                    assert forall|index: int|
                        0 <= index
                            < LENGTH implies wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                    target.allocation, target.start as int + offset + index, bytes@[index]) by {
                        assert(target.start as int + offset + index
                            == self.view.spec_view_target().start as int + (self.offset + offset)
                            + index);
                    }
                }
                Some(bytes)
            },
            None => None,
        }
    }
}

impl<V: VolatileBytesMut + Copy> VolatileBytesMut for Window<V> {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> (written:
        bool) {
        proof {
            use_type_invariant(&*self);
        }
        if offset as u128 + LENGTH as u128 > self.length as u128 {
            return false;
        }
        let ghost before = self.view;
        let at = self.offset + offset;
        let mut view = self.view;
        let written = view.write_array_at::<LENGTH>(at, bytes);
        *self = Window { view, offset: self.offset, length: self.length };
        proof {
            let target = self.spec_view_target();
            assert forall|index: int|
                0 <= index
                    < LENGTH implies wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
            target.allocation, target.start as int + offset + index, bytes@[index]) by {
                assert(before.spec_view_target().allocation == target.allocation);
                assert(target.start as int + offset + index
                    == before.spec_view_target().start as int + at + index);
            }
        }
        written
    }

    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> (count: usize) {
        proof {
            use_type_invariant(&*self);
            use_type_invariant(source);
        }
        let ghost start = *self;
        let into = if offset >= self.length {
            0
        } else if (length as u64) <= self.length - offset {
            length as u64
        } else {
            self.length - offset
        };
        let total = if source_offset >= source.length {
            0
        } else if into <= source.length - source_offset {
            into
        } else {
            source.length - source_offset
        };
        let count = total as usize;
        proof {
            assert(into == wcontainers_volatile_bytes::copied(
                start.spec_view_target().length,
                offset,
                length as nat,
            ));
            assert(total == wcontainers_volatile_bytes::copied(
                source.spec_view_target().length,
                source_offset,
                into as nat,
            ));
            assert(total <= length);
        }
        let ghost mut moved: Seq<u8> = Seq::empty();
        let mut index: usize = 0;
        while index < count
            invariant
                index <= count,
                count == total,
                total <= into,
                into == 0 || offset + into <= start.spec_view_target().length,
                total == 0 || source_offset + total <= source.spec_view_target().length,
                moved.len() == index,
                self.spec_view_target() == start.spec_view_target(),
                forall|position: int|
                    0 <= position < index
                        ==> wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                        source.spec_view_target().allocation,
                        source.spec_view_target().start as int + source_offset + position,
                        #[trigger] moved[position],
                    ),
                forall|position: int|
                    0 <= position < index
                        ==> wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                        start.spec_view_target().allocation,
                        start.spec_view_target().start as int + offset + position,
                        #[trigger] moved[position],
                    ),
            decreases count - index,
        {
            let at = index as u64;
            let byte = match source.read_array_at::<1>(source_offset + at) {
                Some(byte) => byte,
                None => {
                    proof {
                        assert(false);
                    }
                    return 0;
                },
            };
            let ghost before_write = *self;
            let written = self.write_array_at::<1>(offset + at, byte);
            proof {
                assert(written);
                assert(wcontainers_volatile_bytes::ever_holds(
                    source.spec_view_target(),
                    (source_offset + at) as u64,
                    byte@,
                    1,
                ));
                assert(wcontainers_volatile_bytes::ever_holds(
                    before_write.spec_view_target(),
                    (offset + at) as u64,
                    byte@,
                    1,
                ));
                assert(wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                    source.spec_view_target().allocation,
                    source.spec_view_target().start as int + (source_offset + at) as u64 + 0,
                    byte@[0],
                ));
                assert(wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                    start.spec_view_target().allocation,
                    start.spec_view_target().start as int + (offset + at) as u64 + 0,
                    byte@[0],
                ));
                let pushed = moved.push(byte@[0]);
                assert forall|position: int|
                    0 <= position < index
                        + 1 implies wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(

                    source.spec_view_target().allocation,
                    source.spec_view_target().start as int + source_offset + position,
                    #[trigger] pushed[position],
                ) && wcontainers_volatile_bytes::memory_allocation::allocation_ever_holds(
                    start.spec_view_target().allocation,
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
                moved = pushed;
            }
            index = index + 1;
        }
        proof {
            assert(wcontainers_volatile_bytes::ever_holds(
                source.spec_view_target(),
                source_offset,
                moved,
                count,
            ));
            assert(wcontainers_volatile_bytes::ever_holds(
                start.spec_view_target(),
                offset,
                moved,
                count,
            ));
        }
        count
    }
}

} // verus!
