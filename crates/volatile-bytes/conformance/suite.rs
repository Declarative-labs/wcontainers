//! The tests every implementation of wcontainers-volatile-bytes runs, written against its traits alone.

use wcontainers_byte_sink::ByteSink;
use wcontainers_byte_source::ByteSource;
use vstd::prelude::Ghost;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter;
use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytesMut};

/// The byte the tests write.
const WRITTEN: u8 = u8::MAX;

/// Returns the number of bytes the subject holds, which the tests need to be more than none.
fn count_bytes(subject: &impl VolatileBytesMut) -> usize {
    let length =
        usize::try_from(subject.len()).expect("the bytes are no longer than the host can address");
    assert!(
        !subject.is_empty() && length > usize::MIN,
        "the suite needs bytes that hold at least one byte"
    );
    length
}

/// Returns the bytes the offset tests fill the subject with: each differs from the bytes beside it and from `WRITTEN`, so
/// a copy one byte off reads or writes a value that shows it.
fn numbered(count: usize) -> Vec<u8> {
    (0..count)
        .map(|index| (index % usize::from(u8::MAX)) as u8)
        .collect()
}

/// Fills the subject with `numbered` bytes and returns them.
fn fill_numbered<T: VolatileBytesMut>(
    subject: &mut T,
    memory_writer: &mut T::MemoryWriter,
    length: usize,
) -> Vec<u8> {
    let bytes = numbered(length);
    subject.write(memory_writer, &bytes);
    bytes
}

/// Returns all the subject's bytes.
fn read_all<T: VolatileBytesMut>(
    subject: &T,
    memory_writer: &mut T::MemoryWriter,
    length: usize,
) -> Vec<u8> {
    let mut read = vec![WRITTEN; length];
    subject.read(memory_writer, &mut read);
    read
}

/// Returns an index into the subject as an offset.
fn offset_of(index: usize) -> u64 {
    u64::try_from(index).expect("an index fits an offset")
}

/// Returns how many of the wanted bytes from the index lie inside the subject, as a caller wanting as many as fit counts them.
fn fitting(subject: &impl VolatileBytesMut, index: usize, wanted: usize) -> usize {
    let length =
        usize::try_from(subject.len()).expect("the bytes are no longer than the host can address");
    wanted.min(
        length
            .checked_sub(index)
            .expect("the index lies inside the bytes or at their end"),
    )
}

/// Checks that the bytes written to the start are read back, a longer buffer cut to them first.
pub fn reads_back_what_was_written<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let longer = vec![WRITTEN; length + size_of::<u64>()];
    let count = fitting(&subject, usize::MIN, longer.len());
    assert_eq!(count, length);
    subject.write(&mut memory_writer, &longer[..count]);
    let mut read = vec![u8::MIN; length + size_of::<u64>()];
    subject.read(&mut memory_writer, &mut read[..count]);
    assert_eq!(read[..length], longer[..length]);
    assert!(read[length..].iter().all(|&byte| byte == u8::MIN));
}

/// Checks that a write shorter than the bytes changes only the start.
pub fn writes_only_the_start<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    subject.write(&mut memory_writer, &vec![u8::MIN; length]);
    subject.write(&mut memory_writer, &[WRITTEN]);
    let mut read = vec![WRITTEN; length];
    subject.read(&mut memory_writer, &mut read);
    assert_eq!(read[0], WRITTEN);
    assert!(read[1..].iter().all(|&byte| byte == u8::MIN));
}

/// Checks that a sink receives all the bytes in one write.
pub fn reads_all_the_bytes_to_a_sink<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    subject.write(&mut memory_writer, &vec![WRITTEN; length]);
    let mut sink = Vec::new();
    assert_eq!(
        sink.write_volatile(&subject, &mut memory_writer).ok(),
        Some(length)
    );
    assert_eq!(sink, vec![WRITTEN; length]);
}

/// Checks that a source longer than the bytes fills all of them in one read and keeps the rest.
pub fn writes_all_the_bytes_from_a_source<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let held = vec![WRITTEN; length + size_of::<u64>()];
    let mut source = held.as_slice();
    assert_eq!(
        source
            .read_volatile(&mut subject, &mut memory_writer, u64::MIN)
            .ok(),
        Some(length as u64)
    );
    assert_eq!(source.len(), size_of::<u64>());
    let mut read = vec![u8::MIN; length];
    subject.read(&mut memory_writer, &mut read);
    assert_eq!(read, held[..length]);
}

/// Checks that a source shorter than the bytes changes only the start.
pub fn writes_only_what_a_source_holds<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    subject.write(&mut memory_writer, &vec![u8::MIN; length]);
    let mut source: &[u8] = &[WRITTEN];
    assert_eq!(
        source
            .read_volatile(&mut subject, &mut memory_writer, u64::MIN)
            .ok(),
        Some(size_of::<u8>() as u64)
    );
    let mut read = vec![WRITTEN; length];
    subject.read(&mut memory_writer, &mut read);
    assert_eq!(read[0], WRITTEN);
    assert!(read[1..].iter().all(|&byte| byte == u8::MIN));
}

/// Checks that a read from an offset inside copies the bytes from there, a buffer shorter than what is left taking only
/// its own length, and that a write there changes exactly the buffer's bytes.
pub fn reads_and_writes_at_an_offset_inside<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, &mut memory_writer, length);
    let offset = length / 2;
    let count = (length - offset).div_ceil(2);
    let mut read = vec![WRITTEN; count + 1];
    subject.read_at(&mut memory_writer, offset_of(offset), &mut read[..count]);
    assert_eq!(read[..count], expected[offset..offset + count]);
    assert_eq!(read[count], WRITTEN);
    subject.write_at(
        &mut memory_writer,
        offset_of(offset),
        &vec![WRITTEN; count],
    );
    expected[offset..offset + count].fill(WRITTEN);
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
}

/// Checks that an offset at the last byte reads and writes that one byte, a longer buffer cut to it first.
pub fn reads_and_writes_the_last_byte<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, &mut memory_writer, length);
    let last = offset_of(length - 1);
    let mut read = [WRITTEN; size_of::<u64>()];
    let count = fitting(&subject, length - 1, read.len());
    assert_eq!(count, size_of::<u8>());
    subject.read_at(&mut memory_writer, last, &mut read[..count]);
    assert_eq!(read[0], expected[length - 1]);
    assert!(read[1..].iter().all(|&byte| byte == WRITTEN));
    subject.write_at(
        &mut memory_writer,
        last,
        &[WRITTEN; size_of::<u64>()][..count],
    );
    expected[length - 1] = WRITTEN;
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
}

/// Checks that an offset equal to the length reads and writes nothing, and is no error.
pub fn reads_and_writes_nothing_at_the_length<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, &mut memory_writer, length);
    let mut read = [WRITTEN; size_of::<u64>()];
    let count = fitting(&subject, length, read.len());
    assert_eq!(count, usize::MIN);
    subject.read_at(&mut memory_writer, offset_of(length), &mut read[..count]);
    assert_eq!(read, [WRITTEN; size_of::<u64>()]);
    subject.write_at(
        &mut memory_writer,
        offset_of(length),
        &[WRITTEN; size_of::<u64>()][..count],
    );
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
}

/// Checks that a buffer longer than what is left from the offset, cut to it first, reads and writes only what is left.
pub fn reads_and_writes_what_is_left_of_a_longer_buffer<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, &mut memory_writer, length);
    let offset = length / 2;
    let left = length - offset;
    let mut read = vec![WRITTEN; left + size_of::<u64>()];
    let count = fitting(&subject, offset, read.len());
    assert_eq!(count, left);
    subject.read_at(&mut memory_writer, offset_of(offset), &mut read[..count]);
    assert_eq!(read[..left], expected[offset..]);
    assert!(read[left..].iter().all(|&byte| byte == WRITTEN));
    subject.write_at(
        &mut memory_writer,
        offset_of(offset),
        &vec![WRITTEN; left + size_of::<u64>()][..count],
    );
    expected[offset..].fill(WRITTEN);
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
}

/// Checks that an empty buffer reads and writes nothing at any offset inside or at the end.
pub fn reads_and_writes_nothing_with_an_empty_buffer<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, &mut memory_writer, length);
    for offset in [0, length / 2, length - 1, length].map(offset_of) {
        subject.read_at(&mut memory_writer, offset, &mut []);
        subject.write_at(&mut memory_writer, offset, &[]);
    }
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
}

/// Checks that a write at an offset leaves every byte before and after the bytes it writes as it was.
pub fn writes_at_an_offset_leave_every_other_byte<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, &mut memory_writer, length);
    for offset in [0, length / 2, length - 1] {
        subject.write_at(
            &mut memory_writer,
            offset_of(offset),
            &[WRITTEN],
        );
        expected[offset] = WRITTEN;
        assert_eq!(
            read_all(&subject, &mut memory_writer, length),
            expected,
            "{offset}"
        );
    }
}

/// Checks that `read` and `write` are `read_at` and `write_at` from the start, for a buffer shorter than, as long as and
/// longer than the bytes, each cut to the bytes first.
pub fn reads_and_writes_as_from_the_start<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, &mut memory_writer, length);
    for buffer in [length - 1, length, length + size_of::<u64>()] {
        let (mut read, mut read_at) = (vec![WRITTEN; buffer], vec![WRITTEN; buffer]);
        let count = fitting(&subject, usize::MIN, buffer);
        assert_eq!(count, buffer.min(length), "{buffer}");
        subject.read(&mut memory_writer, &mut read[..count]);
        subject.read_at(&mut memory_writer, u64::MIN, &mut read_at[..count]);
        assert_eq!(read, read_at, "{buffer}");
        assert_eq!(read[..count], expected[..count], "{buffer}");
        assert!(
            read[count..].iter().all(|&byte| byte == WRITTEN),
            "{buffer}"
        );
    }
    let mut written = numbered(length - 1);
    written.reverse();
    let mut changed = expected.clone();
    changed[..length - 1].copy_from_slice(&written);
    subject.write(&mut memory_writer, &written);
    assert_eq!(read_all(&subject, &mut memory_writer, length), changed);
    subject.write(&mut memory_writer, &expected);
    subject.write_at(&mut memory_writer, u64::MIN, &written);
    assert_eq!(read_all(&subject, &mut memory_writer, length), changed);
}

/// The array the by-value tests read and write.
type Word = [u8; size_of::<u64>()];

/// Checks that an array read from inside is the bytes there, and that an array written there changes only its bytes.
pub fn reads_and_writes_arrays_inside<T: VolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let (length, word) = (count_bytes(&subject), size_of::<Word>());
    assert!(
        length > word,
        "the suite needs bytes that hold more than one array"
    );
    let mut expected = fill_numbered(&mut subject, &mut memory_writer, length);
    for offset in [usize::MIN, length / 2, length - word] {
        let read: Word = subject.read_array_at(&mut memory_writer, offset_of(offset));
        assert_eq!(read[..], expected[offset..offset + word], "{offset}");
        subject.write_array_at(
            &mut memory_writer,
            offset_of(offset),
            [WRITTEN; size_of::<Word>()],
        );
        expected[offset..offset + word].fill(WRITTEN);
        assert_eq!(
            read_all(&subject, &mut memory_writer, length),
            expected,
            "{offset}"
        );
    }
    assert_eq!(
        subject.read_array_at(&mut memory_writer, offset_of(length - 1)),
        [expected[length - 1]]
    );
    assert_eq!(
        subject.read_array_at(&mut memory_writer, offset_of(length)),
        [u8::MIN; usize::MIN]
    );
}

/// Returns an offset into the subject as an index.
fn index_of(offset: u64) -> usize {
    usize::try_from(offset).expect("an offset inside the bytes fits an index")
}

/// Copies as many of the asked bytes as both views hold from the offsets and checks the count and every byte after.
fn copies_and_checks<T: VolatileBytesMut>(
    subject: &mut T,
    memory_writer: &mut T::MemoryWriter,
    source: &T,
    offsets: (u64, u64),
    asked: usize,
    count: usize,
) {
    let (held, source_held) = (count_bytes(subject), count_bytes(source));
    let (mut expected, from) = (
        read_all(subject, memory_writer, held),
        read_all(source, memory_writer, source_held),
    );
    let (offset, source_offset) = offsets;
    let (to, from_at) = (index_of(offset), index_of(source_offset));
    let fits = fitting(source, from_at, fitting(subject, to, asked));
    assert_eq!(fits, count, "{offset} {source_offset} {asked}");
    subject.copy_from(
        memory_writer,
        offset,
        source,
        source_offset,
        fits,
    );
    expected[to..to + fits].copy_from_slice(&from[from_at..from_at + fits]);
    assert_eq!(
        read_all(subject, memory_writer, held),
        expected,
        "{offset} {source_offset} {asked}"
    );
}

/// Checks copies from a view of other bytes, cut first to what both hold: all, part at either end, and none.
pub fn copies_from_another_view<T: VolatileBytesMut>(mut subject: T, mut source: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let (length, word) = (count_bytes(&subject), size_of::<u64>());
    assert_eq!(
        count_bytes(&source),
        length,
        "the suite needs two views of one length"
    );
    assert!(
        length > 2 * word,
        "the suite needs bytes that hold more than two arrays"
    );
    fill_numbered(&mut source, &mut memory_writer, length);
    let (end, half) = (offset_of(length), offset_of(length / 2));
    let cases = [
        // All of them, and all of them when asked for more.
        ((u64::MIN, u64::MIN), length, length),
        ((u64::MIN, u64::MIN), length + word, length),
        ((u64::MIN, u64::MIN), usize::MAX, length),
        // Part from inside, as long as asked.
        ((offset_of(word), half), word, word),
        // Part at the end of this view, then at the end of the source, then at the end of the shorter of the two.
        ((offset_of(length - word), u64::MIN), length, word),
        ((u64::MIN, offset_of(length - word)), length, word),
        (
            (offset_of(length - word), offset_of(length - 2 * word)),
            length,
            word,
        ),
        (
            (offset_of(length - 2 * word), offset_of(length - word)),
            length,
            word,
        ),
        // No length.
        ((u64::MIN, u64::MIN), usize::MIN, usize::MIN),
        ((half, half), usize::MIN, usize::MIN),
        // At the end, on either side.
        ((end, u64::MIN), length, usize::MIN),
        ((u64::MIN, end), length, usize::MIN),
        ((end, end), length, usize::MIN),
    ];
    for (offsets, asked, count) in cases {
        subject.write(&mut memory_writer, &vec![WRITTEN; length]);
        copies_and_checks(
            &mut subject,
            &mut memory_writer,
            &source,
            offsets,
            asked,
            count,
        );
    }
}

/// Checks that two slices cut the bytes in two at the start, inside and at the end, each a view of its part.
pub fn slices_the_bytes_from_the_offset<T: SharedVolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    for offset in [usize::MIN, length / 2, length] {
        let expected = fill_numbered(&mut subject, &mut memory_writer, length);
        let mut first = subject.slice(u64::MIN, offset_of(offset));
        let mut second = subject.slice(offset_of(offset), offset_of(length - offset));
        assert_eq!(
            (first.len(), second.len()),
            (offset_of(offset), offset_of(length - offset)),
            "{offset}"
        );
        assert_eq!(
            read_all(&first, &mut memory_writer, offset),
            expected[..offset],
            "{offset}"
        );
        assert_eq!(
            read_all(&second, &mut memory_writer, length - offset),
            expected[offset..],
            "{offset}"
        );
        let to_first = fitting(&first, usize::MIN, length);
        let to_second = fitting(&second, usize::MIN, size_of::<u8>());
        assert_eq!(
            (to_first, to_second),
            (offset, usize::from(offset < length)),
            "{offset}"
        );
        first.write(
            &mut memory_writer,
            &vec![WRITTEN; length][..to_first],
        );
        second.write(&mut memory_writer, &[u8::MIN][..to_second]);
        let mut changed = expected.clone();
        changed[..offset].fill(WRITTEN);
        if offset < length {
            changed[offset] = u8::MIN;
        }
        assert_eq!(
            read_all(&subject, &mut memory_writer, length),
            changed,
            "{offset}"
        );
    }
}

/// Checks that slicing all the bytes gives a view of the same bytes: a write through either is read through both.
pub fn slices_all_the_bytes_as_the_same_view<T: SharedVolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, &mut memory_writer, length);
    let mut whole = subject.slice(u64::MIN, offset_of(length));
    assert_eq!(whole.len(), subject.len());
    assert_eq!(read_all(&whole, &mut memory_writer, length), expected);
    whole.write(&mut memory_writer, &vec![WRITTEN; length]);
    assert_eq!(
        read_all(&subject, &mut memory_writer, length),
        vec![WRITTEN; length]
    );
    subject.write(&mut memory_writer, &expected);
    assert_eq!(read_all(&whole, &mut memory_writer, length), expected);
}

/// Checks that taking a slice back in leaves the bytes written through it, and the length as it was.
pub fn takes_a_slice_back_in<T: SharedVolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, &mut memory_writer, length);
    let mut half = subject.slice(u64::MIN, offset_of(length / 2));
    let count = fitting(&half, usize::MIN, length);
    assert_eq!(count, length / 2);
    half.write(
        &mut memory_writer,
        &vec![WRITTEN; length][..count],
    );
    subject.combine(half);
    expected[..length / 2].fill(WRITTEN);
    assert_eq!(subject.len(), offset_of(length));
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
}

/// Checks that a copy between two views of the same bytes whose ranges overlap, toward the end and toward the start, is
/// as if every source byte were read before any is written, and that a copy onto itself leaves the bytes as they were.
pub fn copies_overlapping_bytes_of_one_view<T: SharedVolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    for shift in [size_of::<u8>(), size_of::<u64>(), length / 2, usize::MIN] {
        for offsets in [(shift, usize::MIN), (usize::MIN, shift)] {
            fill_numbered(&mut subject, &mut memory_writer, length);
            let whole = subject.slice(u64::MIN, offset_of(length));
            let offsets = (offset_of(offsets.0), offset_of(offsets.1));
            copies_and_checks(
                &mut subject,
                &mut memory_writer,
                &whole,
                offsets,
                length,
                length - shift,
            );
        }
    }
}

/// Checks that splitting off cuts the bytes in two at the start, inside and at the end, and that taking the rest back in restores them.
pub fn splits_off_the_rest_and_takes_it_back_in<T: SharedVolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, &mut memory_writer, length);
    for offset in [usize::MIN, length / 2, length] {
        let rest = subject.split_off(offset_of(offset));
        assert_eq!(
            (subject.len(), rest.len()),
            (offset_of(offset), offset_of(length - offset)),
            "{offset}"
        );
        assert_eq!(
            read_all(&subject, &mut memory_writer, offset),
            expected[..offset],
            "{offset}"
        );
        assert_eq!(
            read_all(&rest, &mut memory_writer, length - offset),
            expected[offset..],
            "{offset}"
        );
        subject.rejoin(rest);
        assert_eq!(subject.len(), offset_of(length), "{offset}");
        assert_eq!(
            read_all(&subject, &mut memory_writer, length),
            expected,
            "{offset}"
        );
    }
}

/// Checks that destroying a second attachment of the bytes leaves their length and values, and that what is then written is read back.
pub fn destroys_a_second_attachment_of_the_bytes<T: SharedVolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, &mut memory_writer, length);
    // `attach_subsequent`, which makes a view an attachment of its own, is a proof step: at run time the second attachment is a view of all the bytes.
    let second = subject.slice(u64::MIN, offset_of(length));
    assert_eq!(read_all(&second, &mut memory_writer, length), expected);
    subject.destroy_attachment_into(second);
    assert_eq!(subject.len(), offset_of(length));
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
    subject.write(&mut memory_writer, &vec![WRITTEN; length]);
    assert_eq!(
        read_all(&subject, &mut memory_writer, length),
        vec![WRITTEN; length]
    );
}

/// Checks that bytes whose policy is replaced keep their length and their values, and read back what is then written.
pub fn replaces_the_policy_of_the_bytes<T: SharedVolatileBytesMut>(mut subject: T) {
    let mut memory_writer = T::MemoryWriter::new();
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, &mut memory_writer, length);
    let mut subject = subject.replace_policy(&memory_writer, Ghost::assume_new());
    assert_eq!(subject.len(), offset_of(length));
    assert_eq!(read_all(&subject, &mut memory_writer, length), expected);
    subject.write(&mut memory_writer, &vec![WRITTEN; length]);
    assert_eq!(
        read_all(&subject, &mut memory_writer, length),
        vec![WRITTEN; length]
    );
}

/// Runs each suite function above as its own test on a value made anew for every test.
///
/// The tests of `VolatileBytesMut` and of `SharedVolatileBytesMut` run only where the value has that trait.
#[macro_export]
macro_rules! tests {
    (@VolatileBytesMut yes ($value:expr)) => {
        $crate::tests!(@VolatileBytesMut yes ($value) ($value));
    };
    (@VolatileBytesMut yes ($base:expr) ($value:expr)) => {
        mod volatile_bytes_mut {
            #[test]
            fn reads_back_what_was_written() {
                $crate::reads_back_what_was_written($value);
            }

            #[test]
            fn writes_only_the_start() {
                $crate::writes_only_the_start($value);
            }

            #[test]
            fn reads_all_the_bytes_to_a_sink() {
                $crate::reads_all_the_bytes_to_a_sink($value);
            }

            #[test]
            fn writes_all_the_bytes_from_a_source() {
                $crate::writes_all_the_bytes_from_a_source($value);
            }

            #[test]
            fn writes_only_what_a_source_holds() {
                $crate::writes_only_what_a_source_holds($value);
            }

            #[test]
            fn reads_and_writes_at_an_offset_inside() {
                $crate::reads_and_writes_at_an_offset_inside($value);
            }

            #[test]
            fn reads_and_writes_the_last_byte() {
                $crate::reads_and_writes_the_last_byte($value);
            }

            #[test]
            fn reads_and_writes_nothing_at_the_length() {
                $crate::reads_and_writes_nothing_at_the_length($value);
            }

            #[test]
            fn reads_and_writes_what_is_left_of_a_longer_buffer() {
                $crate::reads_and_writes_what_is_left_of_a_longer_buffer($value);
            }

            #[test]
            fn reads_and_writes_nothing_with_an_empty_buffer() {
                $crate::reads_and_writes_nothing_with_an_empty_buffer($value);
            }

            #[test]
            fn writes_at_an_offset_leave_every_other_byte() {
                $crate::writes_at_an_offset_leave_every_other_byte($value);
            }

            #[test]
            fn reads_and_writes_as_from_the_start() {
                $crate::reads_and_writes_as_from_the_start($value);
            }

            #[test]
            fn reads_and_writes_arrays_inside() {
                $crate::reads_and_writes_arrays_inside($value);
            }

            #[test]
            fn copies_from_another_view() {
                $crate::copies_from_another_view($value, $value);
            }
        }
    };
    (@VolatileBytesMut no ($value:expr)) => {
        mod volatile_bytes_mut {
            #[test]
            fn lacks_volatile_bytes_mut() {
                struct Probe<T>(::core::marker::PhantomData<T>);
                impl<T> ::core::clone::Clone for Probe<T> {
                    fn clone(&self) -> Self {
                        Probe(::core::marker::PhantomData)
                    }
                }
                struct Implemented;
                #[allow(dead_code)]
                impl<T: ::wcontainers_volatile_bytes::VolatileBytesMut> Probe<T> {
                    fn clone(&self) -> Implemented {
                        Implemented
                    }
                }
                fn probe_of<T>(_value: &T) -> Probe<T> {
                    Probe(::core::marker::PhantomData)
                }
                let _: Probe<_> = probe_of(&$value).clone();
            }
        }
    };
    (@SharedVolatileBytesMut yes ($value:expr)) => {
        $crate::tests!(@SharedVolatileBytesMut yes ($value) ($value));
    };
    (@SharedVolatileBytesMut yes ($base:expr) ($value:expr)) => {
        mod shared_volatile_bytes_mut {
            #[test]
            fn slices_the_bytes_from_the_offset() {
                $crate::slices_the_bytes_from_the_offset($value);
            }

            #[test]
            fn slices_all_the_bytes_as_the_same_view() {
                $crate::slices_all_the_bytes_as_the_same_view($value);
            }

            #[test]
            fn takes_a_slice_back_in() {
                $crate::takes_a_slice_back_in($value);
            }

            #[test]
            fn copies_overlapping_bytes_of_one_view() {
                $crate::copies_overlapping_bytes_of_one_view($value);
            }

            #[test]
            fn splits_off_the_rest_and_takes_it_back_in() {
                $crate::splits_off_the_rest_and_takes_it_back_in($value);
            }

            #[test]
            fn destroys_a_second_attachment_of_the_bytes() {
                $crate::destroys_a_second_attachment_of_the_bytes($value);
            }

            #[test]
            fn replaces_the_policy_of_the_bytes() {
                $crate::replaces_the_policy_of_the_bytes($value);
            }
        }
    };
    (@SharedVolatileBytesMut no ($value:expr)) => {
        mod shared_volatile_bytes_mut {
            #[test]
            fn lacks_shared_volatile_bytes_mut() {
                struct Probe<T>(::core::marker::PhantomData<T>);
                impl<T> ::core::clone::Clone for Probe<T> {
                    fn clone(&self) -> Self {
                        Probe(::core::marker::PhantomData)
                    }
                }
                struct Implemented;
                #[allow(dead_code)]
                impl<T: ::wcontainers_volatile_bytes::SharedVolatileBytesMut> Probe<T> {
                    fn clone(&self) -> Implemented {
                        Implemented
                    }
                }
                fn probe_of<T>(_value: &T) -> Probe<T> {
                    Probe(::core::marker::PhantomData)
                }
                let _: Probe<_> = probe_of(&$value).clone();
            }
        }
    };
    ($value:expr; VolatileBytesMut: $volatile_bytes_mut:ident $(($volatile_bytes_mut_value:expr))?; SharedVolatileBytesMut: $shared_volatile_bytes_mut:ident $(($shared_volatile_bytes_mut_value:expr))?) => {
        $crate::tests!(@VolatileBytesMut $volatile_bytes_mut ($value) $(($volatile_bytes_mut_value))?);
        $crate::tests!(@SharedVolatileBytesMut $shared_volatile_bytes_mut ($value) $(($shared_volatile_bytes_mut_value))?);
    };
}
