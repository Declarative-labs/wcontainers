use vstd::prelude::*;
use wcontainers_chain::Chain;
use wcontainers_memory_write_logs::MemoryViewTarget;
use wcontainers_memory_write_logs::memory_allocation::WriterEvent;
use wcontainers_memory_write_logs::memory_writer::{MemoryWriter, MemoryWriterState};
use wcontainers_volatile_bytes::VolatileBytesMut;

use crate::{BoundedSourceError, ByteSource};

verus! {

/// Reads the bytes of the first source and, once the first answers `Closed`, those of the second.
impl<
    Failure,
    First: ByteSource<Error = BoundedSourceError<Failure>>,
    Second: ByteSource<Error = BoundedSourceError<Failure>>,
> ByteSource for Chain<First, Second> {
    type Error = BoundedSourceError<Failure>;

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        match (self.0.will_produce(), self.1.will_produce()) {
            (Some(first), Some(second)) if forall|source: First, error: BoundedSourceError<Failure>|

                source.will_produce() is Some && #[trigger] source.is_applicable(error)
                    ==> error is Closed => Some(first + second),
            _ => None,
        }
    }

    open spec fn is_applicable(&self, error: BoundedSourceError<Failure>) -> bool {
        ||| !(error is Closed) && self.0.is_applicable(error)
        ||| self.1.is_applicable(error)
    }

    fn read(&mut self, into: &mut [u8]) -> (read: Result<usize, BoundedSourceError<Failure>>) {
        let ghost before = into@;
        let ghost first_expected = self.0.will_produce();
        let ghost second_expected = self.1.will_produce();
        let first = match self.0.read(into) {
            Ok(count) => count,
            Err(BoundedSourceError::Closed) => {
                let read_second = self.1.read(into);
                proof {
                    if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                        assert(head + tail =~= tail);
                        if let Ok(second) = read_second {
                            assert(head + tail.skip(second as int) =~= tail.skip(second as int));
                        }
                    }
                }
                return read_second;
            },
            Err(error) => {
                return Err(error);
            },
        };
        proof {
            if let Some(expected) = first_expected {
                assert(expected.skip(0) =~= expected);
            }
        }
        if first == into.len() {
            proof {
                if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                    let whole = head + tail;
                    assert forall|index: int| 0 <= index < first implies (
                    #[trigger] whole[index]).contains(into@[index]) by {
                        assert(whole[index] == head[index]);
                    }
                    assert(head.skip(first as int) + tail =~= whole.skip(first as int));
                }
            }
            return Ok(first);
        }
        let ghost middle = into@;
        let (_, rest) = into.split_at_mut(first);
        let ghost rest_before = rest@;
        proof {
            assert(rest_before =~= middle.skip(first as int));
            if let Some(expected) = first_expected {
                assert(expected.skip(first as int).len() == 0);
            }
        }
        match self.0.read(rest) {
            Err(BoundedSourceError::Closed) => {},
            Err(_) => {
                proof {
                    assert(into@ =~= middle.take(first as int) + rest@);
                    assert(into@ =~= middle);
                }
                return Ok(first);
            },
            Ok(more) => {
                proof {
                    let rest_after = rest@;
                    assert(into@ =~= middle.take(first as int) + rest_after);
                    assert(middle.skip(first as int) == before.skip(first as int));
                    assert(rest_after.skip(more as int) == rest_before.skip(more as int));
                    assert(into@.skip(first + more) =~= rest_after.skip(more as int));
                    assert(before.skip(first + more) =~= before.skip(first as int).skip(
                        more as int,
                    ));
                }
                return Ok(first + more);
            },
        }
        let read_second = self.1.read(rest);
        let ghost rest_after = rest@;
        proof {
            assert(into@ =~= middle.take(first as int) + rest_after);
            if let Some(expected) = second_expected {
                assert(expected.skip(0) =~= expected);
            }
        }
        match read_second {
            Ok(second) => {
                proof {
                    if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                        let whole = head + tail;
                        assert(first == head.len());
                        assert forall|index: int| 0 <= index < first + second implies (
                        #[trigger] whole[index]).contains(into@[index]) by {
                            if index < first {
                                assert(whole[index] == head[index]);
                                assert(into@[index] == middle[index]);
                            } else {
                                assert(whole[index] == tail[index - first]);
                                assert(into@[index] == rest_after[index - first]);
                            }
                        }
                        assert(head.skip(first as int) + tail.skip(second as int) =~= whole.skip(
                            first + second,
                        ));
                    }
                    assert(middle.skip(first as int) == before.skip(first as int));
                    assert(rest_after.skip(second as int) == rest_before.skip(second as int));
                    assert(into@.skip(first + second) =~= rest_after.skip(second as int));
                    assert(before.skip(first + second) =~= before.skip(first as int).skip(
                        second as int,
                    ));
                }
                Ok(first + second)
            },
            Err(error) => {
                if first == usize::MIN {
                    proof {
                        assert(middle.skip(0) =~= middle);
                        assert(before.skip(0) =~= before);
                        assert(rest_after.skip(0) =~= rest_after);
                        assert(rest_before.skip(0) =~= rest_before);
                        assert(into@ =~= before);
                    }
                    return Err(error);
                }
                proof {
                    assert(into@ =~= middle);
                    if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                        let whole = head + tail;
                        assert(first == head.len());
                        assert(tail.len() == 0);
                        assert forall|index: int| 0 <= index < first implies (
                        #[trigger] whole[index]).contains(into@[index]) by {
                            assert(whole[index] == head[index]);
                        }
                        assert(head.skip(first as int) + tail =~= whole.skip(first as int));
                    }
                }
                Ok(first)
            },
        }
    }

    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
        into_offset: u64,
    ) -> (read: Result<u64, BoundedSourceError<Failure>>) {
        let ghost target = into.spec_view_target();
        let ghost before = memory_writer.writer_state();
        let ghost first_expected = self.0.will_produce();
        let ghost second_expected = self.1.will_produce();
        let room = into.len() - into_offset;
        let first = match self.0.read_volatile(into, memory_writer, into_offset) {
            Ok(count) => count,
            Err(BoundedSourceError::Closed) => {
                let ghost closed = memory_writer.writer_state();
                let read_second = self.1.read_volatile(into, memory_writer, into_offset);
                proof {
                    if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                        assert(head + tail =~= tail);
                        if let Ok(second) = read_second {
                            assert(head + tail.skip(second as int) =~= tail.skip(second as int));
                        }
                    }
                    if let Ok(second) = read_second {
                        let tail_bytes = choose|bytes: Seq<u8>|
                            {
                                &&& bytes.len() == second
                                &&& #[trigger] wcontainers_memory_write_logs::writes_are_logged(
                                    memory_writer.writer_state(),
                                    closed,
                                    target,
                                    into_offset,
                                    bytes,
                                )
                                &&& second_expected matches Some(expected) ==> forall|index: int|
                                    0 <= index < second ==> (#[trigger] expected[index]).contains(
                                        bytes[index],
                                    )
                            };
                        assert(wcontainers_memory_write_logs::writes_are_logged(
                            memory_writer.writer_state(),
                            before,
                            target,
                            into_offset,
                            tail_bytes,
                        ));
                    }
                }
                return read_second;
            },
            Err(error) => {
                return Err(error);
            },
        };
        let ghost head_bytes: Seq<u8> = choose|bytes: Seq<u8>|
            {
                &&& bytes.len() == first
                &&& #[trigger] wcontainers_memory_write_logs::writes_are_logged(
                    memory_writer.writer_state(),
                    before,
                    target,
                    into_offset,
                    bytes,
                )
                &&& first_expected matches Some(expected) ==> forall|index: int|
                    0 <= index < first ==> (#[trigger] expected[index]).contains(bytes[index])
            };
        proof {
            if let Some(expected) = first_expected {
                assert(expected.skip(0) =~= expected);
            }
        }
        if first == room {
            proof {
                if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                    let whole = head + tail;
                    assert forall|index: int| 0 <= index < first implies (
                    #[trigger] whole[index]).contains(head_bytes[index]) by {
                        assert(whole[index] == head[index]);
                    }
                    assert(head.skip(first as int) + tail =~= whole.skip(first as int));
                }
            }
            return Ok(first);
        }
        let second_offset = into_offset + first;
        let ghost middle = memory_writer.writer_state();
        proof {
            if let Some(expected) = first_expected {
                assert(expected.skip(first as int).len() == 0);
            }
            Bytes::MemoryWriter::lemma_may_write_any_after_writes(
                before,
                middle,
                target,
                into_offset,
                head_bytes,
                target.length - into_offset,
            );
        }
        match self.0.read_volatile(into, memory_writer, second_offset) {
            Err(BoundedSourceError::Closed) => {},
            Err(_) => {
                proof {
                    assert(wcontainers_memory_write_logs::writes_are_logged(
                        memory_writer.writer_state(),
                        before,
                        target,
                        into_offset,
                        head_bytes,
                    ));
                }
                return Ok(first);
            },
            Ok(more) => {
                let ghost more_bytes: Seq<u8> = choose|bytes: Seq<u8>|
                    {
                        &&& bytes.len() == more
                        &&& #[trigger] wcontainers_memory_write_logs::writes_are_logged(
                            memory_writer.writer_state(),
                            middle,
                            target,
                            second_offset,
                            bytes,
                        )
                    };
                proof {
                    lemma_two_runs_of_writes(
                        before,
                        middle,
                        memory_writer.writer_state(),
                        target,
                        into_offset,
                        head_bytes,
                        more_bytes,
                    );
                }
                return Ok(first + more);
            },
        }
        let ghost closed = memory_writer.writer_state();
        proof {
            assert(wcontainers_memory_write_logs::writes_are_logged(
                closed,
                before,
                target,
                into_offset,
                head_bytes,
            ));
            Bytes::MemoryWriter::lemma_may_write_any_after_writes(
                before,
                closed,
                target,
                into_offset,
                head_bytes,
                target.length - into_offset,
            );
        }
        let read_second = self.1.read_volatile(into, memory_writer, second_offset);
        proof {
            if let Some(expected) = second_expected {
                assert(expected.skip(0) =~= expected);
            }
        }
        match read_second {
            Ok(second) => {
                let ghost tail_bytes: Seq<u8> = choose|bytes: Seq<u8>|
                    {
                        &&& bytes.len() == second
                        &&& #[trigger] wcontainers_memory_write_logs::writes_are_logged(
                            memory_writer.writer_state(),
                            closed,
                            target,
                            second_offset,
                            bytes,
                        )
                        &&& second_expected matches Some(expected) ==> forall|index: int|
                            0 <= index < second ==> (#[trigger] expected[index]).contains(
                                bytes[index],
                            )
                    };
                proof {
                    let bytes = head_bytes + tail_bytes;
                    lemma_two_runs_of_writes(
                        before,
                        closed,
                        memory_writer.writer_state(),
                        target,
                        into_offset,
                        head_bytes,
                        tail_bytes,
                    );
                    if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                        let whole = head + tail;
                        assert(first == head.len());
                        assert forall|index: int| 0 <= index < first + second implies (
                        #[trigger] whole[index]).contains(bytes[index]) by {
                            if index < first {
                                assert(whole[index] == head[index]);
                            } else {
                                assert(whole[index] == tail[index - first]);
                            }
                        }
                        assert(head.skip(first as int) + tail.skip(second as int) =~= whole.skip(
                            first + second,
                        ));
                    }
                }
                Ok(first + second)
            },
            Err(error) => {
                if first == u64::MIN {
                    proof {
                        assert(head_bytes.len() == 0);
                        assert(memory_writer.writer_state() == before);
                    }
                    return Err(error);
                }
                proof {
                    if let (Some(head), Some(tail)) = (first_expected, second_expected) {
                        let whole = head + tail;
                        assert(first == head.len());
                        assert(tail.len() == 0);
                        assert forall|index: int| 0 <= index < first implies (
                        #[trigger] whole[index]).contains(head_bytes[index]) by {
                            assert(whole[index] == head[index]);
                        }
                        assert(head.skip(first as int) + tail =~= whole.skip(first as int));
                    }
                    assert(wcontainers_memory_write_logs::writes_are_logged(
                        memory_writer.writer_state(),
                        before,
                        target,
                        into_offset,
                        head_bytes,
                    ));
                }
                Ok(first)
            },
        }
    }
}

/// Shows that a run of writes and the run right after it are logged as one run.
proof fn lemma_two_runs_of_writes(
    before: MemoryWriterState,
    middle: MemoryWriterState,
    after: MemoryWriterState,
    target: MemoryViewTarget,
    offset: u64,
    first: Seq<u8>,
    second: Seq<u8>,
)
    requires
        offset + first.len() <= u64::MAX,
        wcontainers_memory_write_logs::writes_are_logged(middle, before, target, offset, first),
        wcontainers_memory_write_logs::writes_are_logged(
            after,
            middle,
            target,
            (offset + first.len()) as u64,
            second,
        ),
    ensures
        wcontainers_memory_write_logs::writes_are_logged(
            after,
            before,
            target,
            offset,
            first + second,
        ),
    decreases second.len(),
{
    use wcontainers_memory_write_logs::memory_writer::{is_after_checkpoint, with_event};
    use wcontainers_memory_write_logs::{writes_are_logged, writes_to};
    let from = (offset + first.len()) as u64;
    let all = first + second;
    if second.len() == 0 {
        assert(all =~= first);
    } else {
        let (earlier, checkpointed) = choose|
            earlier: MemoryWriterState,
            checkpointed: MemoryWriterState,
        |
            #![trigger is_after_checkpoint(checkpointed, earlier, target.attachment)]
            writes_are_logged(earlier, middle, target, from, second.drop_last())
                && is_after_checkpoint(checkpointed, earlier, target.attachment) && after
                == with_event(
                checkpointed,
                target.attachment,
                WriterEvent::Write(writes_to(checkpointed, target, from, second).last()),
            );
        lemma_two_runs_of_writes(
            before,
            middle,
            earlier,
            target,
            offset,
            first,
            second.drop_last(),
        );
        assert(all.drop_last() =~= first + second.drop_last());
        assert(writes_to(checkpointed, target, offset, all).last() == writes_to(
            checkpointed,
            target,
            from,
            second,
        ).last());
        assert(is_after_checkpoint(checkpointed, earlier, target.attachment));
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use alloc::collections::VecDeque;
    use alloc::vec::Vec;
    use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
    use wcontainers_volatile_bytes::VolatileBytes;
    use wcontainers_volatile_bytes_exclusive_slice::ExclusiveSlice;

    use core::convert::Infallible;

    use super::*;

    const HEADER: &[u8] = b"head";
    const PAYLOAD: &[u8] = b"the payload";
    /// The offset of the volatile reads that do not start at the start of their buffer.
    const OFFSET: u64 = size_of::<u16>() as u64;
    /// The value of every byte of a buffer that no read has written.
    const UNWRITTEN: u8 = u8::MAX;

    verus! {

/// A source of one repeated value.
struct Repeated {
    value: u8,
    left: usize,
}

impl ByteSource for Repeated {
    type Error = BoundedSourceError<Infallible>;

    open spec fn is_applicable(&self, error: BoundedSourceError<Infallible>) -> bool {
        error is Closed && self.left == 0
    }

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        Some(Seq::new(self.left as nat, |index: int| set![self.value]))
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, BoundedSourceError<Infallible>> {
        if self.left == usize::MIN {
            return Err(BoundedSourceError::Closed);
        }
        let count = self.left.min(into.len());
        into[..count].fill(self.value);
        self.left -= count;
        Ok(count)
    }

    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
        into_offset: u64,
    ) -> Result<u64, BoundedSourceError<Infallible>> {
        if self.left == usize::MIN {
            return Err(BoundedSourceError::Closed);
        }
        let room = usize::try_from(into.len() - into_offset).unwrap_or(usize::MAX);
        let count = self.left.min(room);
        into.write_at(
            memory_writer,
            into_offset,
            &Vec::from_iter(core::iter::repeat_n(self.value, count)),
        );
        self.left -= count;
        Ok(count as u64)
    }
}

/// Bytes that are not there at the first read, which fails, and are there after it.
struct FailsFirst {
    bytes: &'static [u8],
    failed: bool,
}

impl ByteSource for FailsFirst {
    type Error = BoundedSourceError<Infallible>;

    open spec fn is_applicable(&self, error: BoundedSourceError<Infallible>) -> bool {
        error is Empty || error is Closed
    }

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        None
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, BoundedSourceError<Infallible>> {
        if !self.failed {
            self.failed = true;
            return Err(BoundedSourceError::Empty);
        }
        self.bytes.read(into)
    }

    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        memory_writer: &mut Bytes::MemoryWriter,
        into_offset: u64,
    ) -> Result<u64, BoundedSourceError<Infallible>> {
        if !self.failed {
            self.failed = true;
            return Err(BoundedSourceError::Empty);
        }
        self.bytes.read_volatile(into, memory_writer, into_offset)
    }
}

} // verus!
    /// One way to read a source once into a buffer of `room` bytes, returning what the read returned and the bytes it wrote.
    #[derive(Clone, Copy, Debug)]
    enum ReadForm {
        Plain,
        Volatile { offset: u64 },
    }

    const READ_FORMS: [ReadForm; 3] = [
        ReadForm::Plain,
        ReadForm::Volatile { offset: u64::MIN },
        ReadForm::Volatile { offset: OFFSET },
    ];

    /// Reads once with the form and returns the result with the bytes read, checking that no other byte of the buffer changed.
    fn read_once<Source: ByteSource>(
        source: &mut Source,
        room: usize,
        form: ReadForm,
    ) -> Result<Vec<u8>, Source::Error> {
        match form {
            ReadForm::Plain => {
                let mut buffer = Vec::from_iter(core::iter::repeat_n(UNWRITTEN, room));
                let count = source.read(&mut buffer)?;
                assert!(count <= room);
                assert!(buffer[count..].iter().all(|&byte| byte == UNWRITTEN));
                buffer.truncate(count);
                Ok(buffer)
            }
            ReadForm::Volatile { offset } => {
                let start = offset as usize;
                let mut buffer = Vec::from_iter(core::iter::repeat_n(UNWRITTEN, start + room));
                let mut memory_writer = <ExclusiveSlice as VolatileBytes>::MemoryWriter::new();
                let count = source.read_volatile(
                    &mut ExclusiveSlice::new(
                        &mut buffer[..],
                        Ghost::assume_new(),
                        &mut memory_writer,
                    ),
                    &mut memory_writer,
                    offset,
                )? as usize;
                assert!(count <= room);
                assert!(buffer[..start].iter().all(|&byte| byte == UNWRITTEN));
                assert!(
                    buffer[start + count..]
                        .iter()
                        .all(|&byte| byte == UNWRITTEN)
                );
                Ok(buffer[start..start + count].to_vec())
            }
        }
    }

    /// Checks one read of the chain of the two slices with each form: as many of their bytes, in order, as the buffer holds.
    fn check_one_read(first: &[u8], second: &[u8], room: usize) {
        let joined = [first, second].concat();
        for form in READ_FORMS {
            let mut chain = Chain(first, second);
            let read = read_once(&mut chain, room, form);
            if joined.is_empty() {
                assert_eq!(read, Err(BoundedSourceError::Closed), "{form:?}");
                continue;
            }
            let count = joined.len().min(room);
            assert_eq!(read.as_deref(), Ok(&joined[..count]), "{form:?}");
            let from_first = first.len().min(count);
            assert_eq!(chain.0, &first[from_first..], "{form:?}");
            assert_eq!(chain.1, &second[count - from_first..], "{form:?}");
        }
    }

    /// Reads the source with the form until it fails, and returns every byte read, in order, with the error.
    fn read_to_failure<Source: ByteSource>(
        mut source: Source,
        room: usize,
        form: ReadForm,
    ) -> (Vec<u8>, Source::Error) {
        let mut bytes = Vec::new();
        loop {
            match read_once(&mut source, room, form) {
                Ok(read) => bytes.extend(read),
                Err(error) => return (bytes, error),
            }
        }
    }

    /// Checks that reading the chain of the two slices to its end, with each form, gives their bytes in order and then `Closed`.
    fn check_whole_chain(first: &[u8], second: &[u8], room: usize) {
        for form in READ_FORMS {
            let (bytes, error) = read_to_failure(Chain(first, second), room, form);
            assert_eq!(bytes, [first, second].concat(), "{form:?}");
            assert_eq!(error, BoundedSourceError::Closed, "{form:?}");
        }
    }

    /// Returns the buffer lengths that each pair of sources is read with, from none to longer than both.
    fn rooms() -> [usize; 5] {
        let one = size_of::<u8>();
        [
            usize::MIN,
            HEADER.len() - one,
            HEADER.len(),
            HEADER.len() + one,
            HEADER.len() + PAYLOAD.len() + one,
        ]
    }

    #[test]
    fn a_buffer_shorter_than_the_header_gets_the_start_of_the_header() {
        check_one_read(HEADER, PAYLOAD, rooms()[1]);
    }

    #[test]
    fn a_buffer_as_long_as_the_header_gets_the_header_and_leaves_the_payload() {
        check_one_read(HEADER, PAYLOAD, rooms()[2]);
    }

    #[test]
    fn a_buffer_between_gets_the_header_and_the_start_of_the_payload() {
        check_one_read(HEADER, PAYLOAD, rooms()[3]);
    }

    #[test]
    fn a_buffer_longer_than_both_gets_both_in_one_read() {
        check_one_read(HEADER, PAYLOAD, rooms()[4]);
    }

    #[test]
    fn an_empty_buffer_gets_nothing() {
        check_one_read(HEADER, PAYLOAD, rooms()[0]);
    }

    #[test]
    fn each_buffer_length_reads_the_header_then_the_payload_then_closed() {
        for room in &rooms()[1..] {
            check_whole_chain(HEADER, PAYLOAD, *room);
        }
    }

    #[test]
    fn an_empty_header_reads_as_the_payload() {
        for room in rooms() {
            check_one_read(&[], PAYLOAD, room);
        }
        for room in &rooms()[1..] {
            check_whole_chain(&[], PAYLOAD, *room);
        }
    }

    #[test]
    fn an_empty_payload_reads_as_the_header() {
        for room in rooms() {
            check_one_read(HEADER, &[], room);
        }
        for room in &rooms()[1..] {
            check_whole_chain(HEADER, &[], *room);
        }
    }

    #[test]
    fn two_empty_sources_are_closed() {
        for room in rooms() {
            check_one_read(&[], &[], room);
        }
    }

    #[test]
    fn a_chain_of_chains_reads_its_three_sources_in_order() {
        let trailer: &[u8] = b"trailer";
        for room in &rooms()[1..] {
            for form in READ_FORMS {
                let (bytes, error) =
                    read_to_failure(Chain(Chain(HEADER, PAYLOAD), trailer), *room, form);
                assert_eq!(bytes, [HEADER, PAYLOAD, trailer].concat(), "{form:?}");
                assert_eq!(error, BoundedSourceError::Closed, "{form:?}");
            }
        }
    }

    #[test]
    fn a_second_of_another_type_is_read_after_the_first() {
        let repeated = size_of::<u64>();
        for room in &rooms()[1..] {
            for form in READ_FORMS {
                let chain = Chain(
                    HEADER,
                    Repeated {
                        value: UNWRITTEN,
                        left: repeated,
                    },
                );
                let (bytes, error) = read_to_failure(chain, *room, form);
                let mut expected = HEADER.to_vec();
                expected.extend(core::iter::repeat_n(UNWRITTEN, repeated));
                assert_eq!(bytes, expected, "{form:?}");
                assert_eq!(error, BoundedSourceError::Closed, "{form:?}");
            }
        }
    }

    #[test]
    fn a_first_with_no_bytes_yet_holds_the_second_back() {
        for form in READ_FORMS {
            let mut chain = Chain(
                FailsFirst {
                    bytes: HEADER,
                    failed: false,
                },
                PAYLOAD,
            );
            let room = rooms()[4];
            assert_eq!(
                read_once(&mut chain, room, form),
                Err(BoundedSourceError::Empty),
                "{form:?}"
            );
            assert_eq!(chain.1, PAYLOAD, "{form:?}");
            assert_eq!(
                read_once(&mut chain, room, form),
                Ok([HEADER, PAYLOAD].concat()),
                "{form:?}"
            );
            assert_eq!(
                read_once(&mut chain, room, form),
                Err(BoundedSourceError::Closed),
                "{form:?}"
            );
        }
    }

    #[test]
    fn an_empty_queue_first_holds_the_second_back_until_the_queue_ends() {
        for form in READ_FORMS {
            let mut chain = Chain(VecDeque::new(), PAYLOAD);
            let room = rooms()[4];
            assert_eq!(
                read_once(&mut chain, room, form),
                Err(BoundedSourceError::Empty),
                "{form:?}"
            );
            chain.0.extend(HEADER);
            assert_eq!(
                read_once(&mut chain, room, form).as_deref(),
                Ok(HEADER),
                "{form:?}"
            );
            assert_eq!(
                read_once(&mut chain, room, form),
                Err(BoundedSourceError::Empty),
                "{form:?}"
            );
            assert_eq!(chain.1, PAYLOAD, "{form:?}");
        }
    }
}
