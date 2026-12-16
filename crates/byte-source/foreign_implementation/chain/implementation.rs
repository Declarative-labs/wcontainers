use vstd::prelude::*;
use wcontainers_chain::Chain;
use wcontainers_volatile_bytes::VolatileBytesMut;

use crate::ByteSource;

verus! {

/// Reads the bytes of the first source and then those of the second, and takes a failure of the first as its end.
impl<First: ByteSource, Second: ByteSource> ByteSource for Chain<First, Second> {
    type Error = Second::Error;

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        match (self.0.will_produce(), self.1.will_produce()) {
            (Some(first), Some(second)) => Some(first + second),
            _ => None,
        }
    }

    fn read(&mut self, into: &mut [u8]) -> (read: Result<usize, Second::Error>) {
        let ghost before = into@;
        let ghost first_expected = self.0.will_produce();
        let ghost second_expected = self.1.will_produce();
        let first = match self.0.read(into) {
            Ok(count) => count,
            Err(_) => {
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
        let read_second = self.1.read(rest);
        let ghost rest_after = rest@;
        proof {
            assert(into@ =~= middle.take(first as int) + rest_after);
            assert(rest_before =~= middle.skip(first as int));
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
        into_offset: u64,
    ) -> (read: Result<u64, Second::Error>) {
        let ghost target = into.spec_view_target();
        let ghost log = into.write_log_sequence();
        let ghost first_expected = self.0.will_produce();
        let ghost second_expected = self.1.will_produce();
        let room = into.len() - into_offset;
        let first = match self.0.read_volatile(into, into_offset) {
            Ok(count) => count,
            Err(_) => {
                let read_second = self.1.read_volatile(into, into_offset);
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
        };
        let ghost head_bytes: Seq<u8> = choose|bytes: Seq<u8>|
            {
                &&& bytes.len() == first
                &&& into.write_log_sequence() == log
                    + #[trigger] wcontainers_volatile_bytes::writes_to(target, into_offset, bytes)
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
        let read_second = self.1.read_volatile(into, second_offset);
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
                        &&& into.write_log_sequence() == log
                            + wcontainers_volatile_bytes::writes_to(target, into_offset, head_bytes)
                            + #[trigger] wcontainers_volatile_bytes::writes_to(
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
                    assert(wcontainers_volatile_bytes::writes_to(target, into_offset, head_bytes)
                        + wcontainers_volatile_bytes::writes_to(target, second_offset, tail_bytes)
                        =~= wcontainers_volatile_bytes::writes_to(target, into_offset, bytes));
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
                        assert(wcontainers_volatile_bytes::writes_to(
                            target,
                            into_offset,
                            head_bytes,
                        ) =~= Seq::empty());
                        assert(into.write_log_sequence() =~= log);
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
                }
                Ok(first)
            },
        }
    }
}

} // verus!
#[cfg(test)]
mod tests {
    use alloc::collections::VecDeque;
    use alloc::vec::Vec;
    use core::cell::RefCell;

    use super::*;
    use crate::BoundedSourceError;
    use thiserror::Error;

    const HEADER: &[u8] = b"head";
    const PAYLOAD: &[u8] = b"the payload";
    /// The offset of the volatile reads that do not start at the start of their buffer.
    const OFFSET: u64 = size_of::<u16>() as u64;
    /// The value of every byte of a buffer that no read has written.
    const UNWRITTEN: u8 = u8::MAX;

    verus! {

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
#[error("the source has given all of its bytes")]
struct Exhausted;

/// A source of one repeated value, with an error type of its own.
struct Repeated {
    value: u8,
    left: usize,
}

impl ByteSource for Repeated {
    type Error = Exhausted;

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        Some(Seq::new(self.left as nat, |index: int| set![self.value]))
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, Exhausted> {
        if self.left == usize::MIN {
            return Err(Exhausted);
        }
        let count = self.left.min(into.len());
        into[..count].fill(self.value);
        self.left -= count;
        Ok(count)
    }

    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        into_offset: u64,
    ) -> Result<u64, Exhausted> {
        if self.left == usize::MIN {
            return Err(Exhausted);
        }
        let room = usize::try_from(into.len() - into_offset).unwrap_or(usize::MAX);
        let count = self.left.min(room);
        into.write_at(into_offset, &Vec::from_iter(core::iter::repeat_n(self.value, count)));
        self.left -= count;
        Ok(count as u64)
    }
}

#[derive(Debug, Error, PartialEq)]
#[verifier::external_derive]
#[error("the bytes of the source are not there yet")]
struct NotYet;

/// Bytes that are not there at the first read, which fails, and are there after it.
struct FailsFirst {
    bytes: &'static [u8],
    failed: bool,
}

impl ByteSource for FailsFirst {
    type Error = NotYet;

    open spec fn will_produce(&self) -> Option<Seq<Set<u8>>> {
        None
    }

    fn read(&mut self, into: &mut [u8]) -> Result<usize, NotYet> {
        if !self.failed {
            self.failed = true;
            return Err(NotYet);
        }
        self.bytes.read(into).map_err(|_| NotYet)
    }

    fn read_volatile<Bytes: VolatileBytesMut>(
        &mut self,
        into: &mut Bytes,
        into_offset: u64,
    ) -> Result<u64, NotYet> {
        if !self.failed {
            self.failed = true;
            return Err(NotYet);
        }
        self.bytes.read_volatile(into, into_offset).map_err(|_| NotYet)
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
                let count =
                    source.read_volatile(&mut RefCell::new(&mut buffer[..]), offset)? as usize;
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
    fn halves_with_different_error_types_fail_with_the_second_error() {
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
                let (bytes, error): (Vec<u8>, Exhausted) = read_to_failure(chain, *room, form);
                let mut expected = HEADER.to_vec();
                expected.extend(core::iter::repeat_n(UNWRITTEN, repeated));
                assert_eq!(bytes, expected, "{form:?}");
                assert_eq!(error, Exhausted, "{form:?}");
            }
        }
    }

    #[test]
    fn a_first_that_fails_before_its_bytes_lets_the_second_be_read_first() {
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
                read_once(&mut chain, room, form).as_deref(),
                Ok(PAYLOAD),
                "{form:?}"
            );
            assert_eq!(
                read_once(&mut chain, room, form).as_deref(),
                Ok(HEADER),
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
    fn an_empty_queue_first_lets_the_second_be_read_before_what_is_pushed_later() {
        for form in READ_FORMS {
            let mut chain = Chain(VecDeque::new(), PAYLOAD);
            let room = rooms()[4];
            assert_eq!(
                read_once(&mut chain, room, form).as_deref(),
                Ok(PAYLOAD),
                "{form:?}"
            );
            chain.0.extend(HEADER);
            assert_eq!(
                read_once(&mut chain, room, form).as_deref(),
                Ok(HEADER),
                "{form:?}"
            );
        }
    }
}
