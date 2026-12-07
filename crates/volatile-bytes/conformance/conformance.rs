//! The tests every implementation of wcontainers-volatile-bytes runs, written against its traits alone.

use wcontainers_byte_sink::ByteSink;
use wcontainers_byte_source::ByteSource;
use wcontainers_volatile_bytes::{ExtendableVolatileBytesMut, SharedVolatileBytesMut, VolatileBytesMut};

/// The byte the tests write.
const WRITTEN: u8 = u8::MAX;

/// Returns the number of bytes the subject holds, which the tests need to be more than none.
fn count_bytes<T: VolatileBytesMut>(subject: &T) -> usize {
    let length = usize::try_from(subject.len()).expect("the bytes are no longer than the host can address");
    assert!(!subject.is_empty() && length > usize::MIN, "the suite needs bytes that hold at least one byte");
    length
}

/// Returns the bytes the offset tests fill the subject with: each differs from the bytes beside it and from `WRITTEN`, so
/// a copy one byte off reads or writes a value that shows it.
fn numbered(count: usize) -> Vec<u8> {
    (0..count).map(|index| (index % usize::from(u8::MAX)) as u8).collect()
}

/// Fills the subject with `numbered` bytes and returns them.
fn fill_numbered<T: VolatileBytesMut>(subject: &mut T, length: usize) -> Vec<u8> {
    let bytes = numbered(length);
    assert_eq!(subject.write(&bytes), length);
    bytes
}

/// Returns all the subject's bytes.
fn read_all<T: VolatileBytesMut>(subject: &T, length: usize) -> Vec<u8> {
    let mut read = vec![WRITTEN; length];
    assert_eq!(subject.read(&mut read), length);
    read
}

/// Returns an index into the subject as an offset.
fn offset_of(index: usize) -> u64 {
    u64::try_from(index).expect("an index fits an offset")
}

/// Checks that the bytes written to the start are the bytes read back, and that a buffer longer than the bytes is cut to them.
pub fn reads_back_what_was_written<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let longer = vec![WRITTEN; length + size_of::<u64>()];
    assert_eq!(subject.write(&longer), length);
    let mut read = vec![u8::MIN; length + size_of::<u64>()];
    assert_eq!(subject.read(&mut read), length);
    assert_eq!(read[..length], longer[..length]);
    assert!(read[length..].iter().all(|&byte| byte == u8::MIN));
}

/// Checks that a write shorter than the bytes changes only the start.
pub fn writes_only_the_start<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    assert_eq!(subject.write(&vec![u8::MIN; length]), length);
    assert_eq!(subject.write(&[WRITTEN]), size_of::<u8>());
    let mut read = vec![WRITTEN; length];
    assert_eq!(subject.read(&mut read), length);
    assert_eq!(read[0], WRITTEN);
    assert!(read[1..].iter().all(|&byte| byte == u8::MIN));
}

/// Checks that a sink receives all the bytes in one write.
pub fn reads_all_the_bytes_to_a_sink<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    assert_eq!(subject.write(&vec![WRITTEN; length]), length);
    let mut sink = Vec::new();
    assert_eq!(sink.write(&subject).ok(), Some(length));
    assert_eq!(sink, vec![WRITTEN; length]);
}

/// Checks that a source longer than the bytes fills all of them in one read and keeps the rest.
pub fn writes_all_the_bytes_from_a_source<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let held = vec![WRITTEN; length + size_of::<u64>()];
    let mut source = held.as_slice();
    assert_eq!(source.read(&mut subject).ok(), Some(length));
    assert_eq!(source.len(), size_of::<u64>());
    let mut read = vec![u8::MIN; length];
    assert_eq!(subject.read(&mut read), length);
    assert_eq!(read, held[..length]);
}

/// Checks that a source shorter than the bytes changes only the start.
pub fn writes_only_what_a_source_holds<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    assert_eq!(subject.write(&vec![u8::MIN; length]), length);
    let mut source: &[u8] = &[WRITTEN];
    assert_eq!(source.read(&mut subject).ok(), Some(size_of::<u8>()));
    let mut read = vec![WRITTEN; length];
    assert_eq!(subject.read(&mut read), length);
    assert_eq!(read[0], WRITTEN);
    assert!(read[1..].iter().all(|&byte| byte == u8::MIN));
}

/// Checks that a read from an offset inside copies the bytes from there, a buffer shorter than what is left taking only
/// its own length, and that a write there changes exactly the buffer's bytes.
pub fn reads_and_writes_at_an_offset_inside<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, length);
    let offset = length / 2;
    let count = (length - offset).div_ceil(2);
    let mut read = vec![WRITTEN; count + 1];
    assert_eq!(subject.read_at(offset_of(offset), &mut read[..count]), count);
    assert_eq!(read[..count], expected[offset..offset + count]);
    assert_eq!(read[count], WRITTEN);
    assert_eq!(subject.write_at(offset_of(offset), &vec![WRITTEN; count]), count);
    expected[offset..offset + count].fill(WRITTEN);
    assert_eq!(read_all(&subject, length), expected);
}

/// Checks that an offset at the last byte reads and writes that one byte, whatever the buffer's length.
pub fn reads_and_writes_the_last_byte<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, length);
    let last = offset_of(length - 1);
    let mut read = [WRITTEN; size_of::<u64>()];
    assert_eq!(subject.read_at(last, &mut read), size_of::<u8>());
    assert_eq!(read[0], expected[length - 1]);
    assert!(read[1..].iter().all(|&byte| byte == WRITTEN));
    assert_eq!(subject.write_at(last, &[WRITTEN; size_of::<u64>()]), size_of::<u8>());
    expected[length - 1] = WRITTEN;
    assert_eq!(read_all(&subject, length), expected);
}

/// Checks that an offset equal to the length reads and writes nothing, and is no error.
pub fn reads_and_writes_nothing_at_the_length<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, length);
    let mut read = [WRITTEN; size_of::<u64>()];
    assert_eq!(subject.read_at(offset_of(length), &mut read), usize::MIN);
    assert_eq!(read, [WRITTEN; size_of::<u64>()]);
    assert_eq!(subject.write_at(offset_of(length), &[WRITTEN; size_of::<u64>()]), usize::MIN);
    assert_eq!(read_all(&subject, length), expected);
}

/// Checks that offsets past the end read and write nothing, including those whose sum with the buffer's length, or
/// whose value in a 32-bit address, would wrap.
pub fn reads_and_writes_nothing_past_the_end<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, length);
    let wide = offset_of(length) + (u64::from(u32::MAX) + 1);
    for offset in [offset_of(length) + 1, wide, 1 << (u64::BITS - 1), u64::MAX - (size_of::<u64>() as u64 - 1)] {
        let mut read = [WRITTEN; 2 * size_of::<u64>()];
        assert_eq!(subject.read_at(offset, &mut read), usize::MIN, "{offset}");
        assert_eq!(read, [WRITTEN; 2 * size_of::<u64>()], "{offset}");
        assert_eq!(subject.write_at(offset, &[WRITTEN; 2 * size_of::<u64>()]), usize::MIN, "{offset}");
        assert_eq!(read_all(&subject, length), expected, "{offset}");
    }
}

/// Checks that the largest offset reads and writes nothing.
pub fn reads_and_writes_nothing_at_the_largest_offset<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, length);
    let mut read = vec![WRITTEN; length];
    assert_eq!(subject.read_at(u64::MAX, &mut read), usize::MIN);
    assert_eq!(read, vec![WRITTEN; length]);
    assert_eq!(subject.write_at(u64::MAX, &vec![WRITTEN; length]), usize::MIN);
    assert_eq!(read_all(&subject, length), expected);
}

/// Checks that a buffer longer than what is left from the offset is cut to it, and that the rest of the buffer is left
/// as it was.
pub fn reads_and_writes_what_is_left_of_a_longer_buffer<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, length);
    let offset = length / 2;
    let left = length - offset;
    let mut read = vec![WRITTEN; left + size_of::<u64>()];
    assert_eq!(subject.read_at(offset_of(offset), &mut read), left);
    assert_eq!(read[..left], expected[offset..]);
    assert!(read[left..].iter().all(|&byte| byte == WRITTEN));
    assert_eq!(subject.write_at(offset_of(offset), &vec![WRITTEN; left + size_of::<u64>()]), left);
    expected[offset..].fill(WRITTEN);
    assert_eq!(read_all(&subject, length), expected);
}

/// Checks that an empty buffer reads and writes nothing at any offset inside or at the end.
pub fn reads_and_writes_nothing_with_an_empty_buffer<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, length);
    for offset in [0, length / 2, length - 1, length].map(offset_of) {
        assert_eq!(subject.read_at(offset, &mut []), usize::MIN, "{offset}");
        assert_eq!(subject.write_at(offset, &[]), usize::MIN, "{offset}");
    }
    assert_eq!(read_all(&subject, length), expected);
}

/// Checks that a write at an offset leaves every byte before and after the bytes it writes as it was.
pub fn writes_at_an_offset_leave_every_other_byte<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, length);
    for offset in [0, length / 2, length - 1] {
        assert_eq!(subject.write_at(offset_of(offset), &[WRITTEN]), size_of::<u8>(), "{offset}");
        expected[offset] = WRITTEN;
        assert_eq!(read_all(&subject, length), expected, "{offset}");
    }
}

/// Checks that `read` and `write` are `read_at` and `write_at` from the start, for a buffer shorter than, as long as and
/// longer than the bytes.
pub fn reads_and_writes_as_from_the_start<T: VolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, length);
    for buffer in [length - 1, length, length + size_of::<u64>()] {
        let (mut read, mut read_at) = (vec![WRITTEN; buffer], vec![WRITTEN; buffer]);
        let count = buffer.min(length);
        assert_eq!(subject.read(&mut read), count, "{buffer}");
        assert_eq!(subject.read_at(u64::MIN, &mut read_at), count, "{buffer}");
        assert_eq!(read, read_at, "{buffer}");
        assert_eq!(read[..count], expected[..count], "{buffer}");
    }
    let mut written = numbered(length - 1);
    written.reverse();
    let mut changed = expected.clone();
    changed[..length - 1].copy_from_slice(&written);
    assert_eq!(subject.write(&written), length - 1);
    assert_eq!(read_all(&subject, length), changed);
    assert_eq!(subject.write(&expected), length);
    assert_eq!(subject.write_at(u64::MIN, &written), length - 1);
    assert_eq!(read_all(&subject, length), changed);
}

/// The array the by-value tests read and write.
type Word = [u8; size_of::<u64>()];

/// Checks that an array read from inside is the bytes there, and that an array written there changes only its bytes.
pub fn reads_and_writes_arrays_inside<T: VolatileBytesMut>(mut subject: T) {
    let (length, word) = (count_bytes(&subject), size_of::<Word>());
    assert!(length > word, "the suite needs bytes that hold more than one array");
    let mut expected = fill_numbered(&mut subject, length);
    for offset in [usize::MIN, length / 2, length - word] {
        let read: Option<Word> = subject.read_array_at(offset_of(offset));
        assert_eq!(read.as_ref().map(<Word>::as_slice), Some(&expected[offset..offset + word]), "{offset}");
        assert!(subject.write_array_at(offset_of(offset), [WRITTEN; size_of::<Word>()]), "{offset}");
        expected[offset..offset + word].fill(WRITTEN);
        assert_eq!(read_all(&subject, length), expected, "{offset}");
    }
    assert_eq!(subject.read_array_at(offset_of(length - 1)), Some([expected[length - 1]]));
    assert_eq!(subject.read_array_at(offset_of(length)), Some([u8::MIN; usize::MIN]));
}

/// Checks that an array any byte of which would lie past the end is not read, and is not written even in part.
pub fn reads_and_writes_no_array_past_the_end<T: VolatileBytesMut>(mut subject: T) {
    let (length, word) = (count_bytes(&subject), size_of::<Word>());
    assert!(length > word, "the suite needs bytes that hold more than one array");
    let expected = fill_numbered(&mut subject, length);
    let end = offset_of(length);
    for offset in [offset_of(length - word + 1), offset_of(length - 1), end, end + 1, u64::MAX] {
        assert_eq!(subject.read_array_at::<{ size_of::<Word>() }>(offset), None, "{offset}");
        assert!(!subject.write_array_at(offset, [WRITTEN; size_of::<Word>()]), "{offset}");
        assert_eq!(read_all(&subject, length), expected, "{offset}");
    }
    assert_eq!(subject.read_array_at::<{ usize::MIN }>(end + 1), None);
}

/// Returns an offset into the subject as an index.
fn index_of(offset: u64) -> usize {
    usize::try_from(offset).expect("an offset inside the bytes fits an index")
}

/// Copies into the subject from the source and checks the count, that the `count` bytes from the subject's offset are
/// the source's from its offset as they were before the copy, and that every other byte is as it was.
fn copies_and_checks<T: VolatileBytesMut>(subject: &mut T, source: &T, offsets: (u64, u64), length: usize, count: usize) {
    let (held, source_held) = (count_bytes(subject), count_bytes(source));
    let (mut expected, from) = (read_all(subject, held), read_all(source, source_held));
    let (offset, source_offset) = offsets;
    let copied = subject.copy_from(offset, source, source_offset, length);
    assert_eq!(copied, count, "{offset} {source_offset} {length}");
    if count > usize::MIN {
        let (to, from_at) = (index_of(offset), index_of(source_offset));
        expected[to..to + count].copy_from_slice(&from[from_at..from_at + count]);
    }
    assert_eq!(read_all(subject, held), expected, "{offset} {source_offset} {length}");
}

/// Checks that a copy from a view of other bytes moves as many as both hold from the offsets, all of them, part at
/// either end, none for no length, and none from or to an offset at or past the end.
pub fn copies_from_another_view<T: VolatileBytesMut>(mut subject: T, mut source: T) {
    let (length, word) = (count_bytes(&subject), size_of::<u64>());
    assert_eq!(count_bytes(&source), length, "the suite needs two views of one length");
    assert!(length > 2 * word, "the suite needs bytes that hold more than two arrays");
    fill_numbered(&mut source, length);
    let (end, half) = (offset_of(length), offset_of(length / 2));
    let wide = end + (u64::from(u32::MAX) + 1);
    let largest_array = u64::MAX - (word as u64 - 1);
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
        ((offset_of(length - word), offset_of(length - 2 * word)), length, word),
        ((offset_of(length - 2 * word), offset_of(length - word)), length, word),
        // No length.
        ((u64::MIN, u64::MIN), usize::MIN, usize::MIN),
        ((half, half), usize::MIN, usize::MIN),
        // At the end and past it, on either side.
        ((end, u64::MIN), length, usize::MIN),
        ((u64::MIN, end), length, usize::MIN),
        ((end + 1, u64::MIN), length, usize::MIN),
        ((u64::MIN, end + 1), length, usize::MIN),
        ((wide, u64::MIN), length, usize::MIN),
        ((u64::MIN, wide), length, usize::MIN),
        ((largest_array, u64::MIN), word, usize::MIN),
        ((u64::MIN, largest_array), word, usize::MIN),
        ((u64::MAX, u64::MAX), usize::MAX, usize::MIN),
    ];
    for (offsets, asked, count) in cases {
        assert_eq!(subject.write(&vec![WRITTEN; length]), length);
        copies_and_checks(&mut subject, &source, offsets, asked, count);
    }
}

/// Runs each suite function above as its own test on a value made anew for every test.
///
/// List every suite function here, in the order above, and nothing else.
#[macro_export]
macro_rules! tests {
    ($value:expr) => {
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
        fn reads_and_writes_nothing_past_the_end() {
            $crate::reads_and_writes_nothing_past_the_end($value);
        }

        #[test]
        fn reads_and_writes_nothing_at_the_largest_offset() {
            $crate::reads_and_writes_nothing_at_the_largest_offset($value);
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
        fn reads_and_writes_no_array_past_the_end() {
            $crate::reads_and_writes_no_array_past_the_end($value);
        }

        #[test]
        fn copies_from_another_view() {
            $crate::copies_from_another_view($value, $value);
        }
    };
}

/// Checks that two narrowed views cut the bytes in two at the start, inside and at the end, each a view of its part.
pub fn narrows_to_the_bytes_from_the_offset<T: SharedVolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    for offset in [usize::MIN, length / 2, length] {
        let expected = fill_numbered(&mut subject, length);
        let mut first = subject.narrow(u64::MIN, offset_of(offset));
        let mut second = subject.narrow(offset_of(offset), offset_of(length - offset));
        assert_eq!((first.len(), second.len()), (offset_of(offset), offset_of(length - offset)), "{offset}");
        assert_eq!(read_all(&first, offset), expected[..offset], "{offset}");
        assert_eq!(read_all(&second, length - offset), expected[offset..], "{offset}");
        assert_eq!(first.write(&vec![WRITTEN; length]), offset, "{offset}");
        assert_eq!(second.write(&[u8::MIN]), usize::from(offset < length), "{offset}");
        let mut changed = expected.clone();
        changed[..offset].fill(WRITTEN);
        if offset < length {
            changed[offset] = u8::MIN;
        }
        assert_eq!(read_all(&subject, length), changed, "{offset}");
    }
}

/// Checks that narrowing to all the bytes gives a view of the same bytes: a write through either is read through both.
pub fn narrows_to_all_the_bytes_as_the_same_view<T: SharedVolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let expected = fill_numbered(&mut subject, length);
    let mut whole = subject.narrow(u64::MIN, offset_of(length));
    assert_eq!(whole.len(), subject.len());
    assert_eq!(read_all(&whole, length), expected);
    assert_eq!(whole.write(&vec![WRITTEN; length]), length);
    assert_eq!(read_all(&subject, length), vec![WRITTEN; length]);
    assert_eq!(subject.write(&expected), length);
    assert_eq!(read_all(&whole, length), expected);
}

/// Checks that taking a narrowed view back in leaves the bytes written through it, and the length as it was.
pub fn takes_a_narrowed_view_back_in<T: SharedVolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    let mut expected = fill_numbered(&mut subject, length);
    let mut half = subject.narrow(u64::MIN, offset_of(length / 2));
    assert_eq!(half.write(&vec![WRITTEN; length]), length / 2);
    subject.combine(half);
    expected[..length / 2].fill(WRITTEN);
    assert_eq!(subject.len(), offset_of(length));
    assert_eq!(read_all(&subject, length), expected);
}

/// Checks that a copy between two views of the same bytes whose ranges overlap, toward the end and toward the start, is
/// as if every source byte were read before any is written, and that a copy onto itself leaves the bytes as they were.
pub fn copies_overlapping_bytes_of_one_view<T: SharedVolatileBytesMut>(mut subject: T) {
    let length = count_bytes(&subject);
    for shift in [size_of::<u8>(), size_of::<u64>(), length / 2, usize::MIN] {
        for offsets in [(shift, usize::MIN), (usize::MIN, shift)] {
            fill_numbered(&mut subject, length);
            let whole = subject.narrow(u64::MIN, offset_of(length));
            let offsets = (offset_of(offsets.0), offset_of(offsets.1));
            copies_and_checks(&mut subject, &whole, offsets, length, length - shift);
        }
    }
}

/// Runs each suite function for bytes that several views may hold as its own test, on values made anew for every test.
///
/// List every suite function between the two macros here, in their order, and nothing else.
#[macro_export]
macro_rules! shared_tests {
    ($value:expr) => {
        #[test]
        fn narrows_to_the_bytes_from_the_offset() {
            $crate::narrows_to_the_bytes_from_the_offset($value);
        }

        #[test]
        fn narrows_to_all_the_bytes_as_the_same_view() {
            $crate::narrows_to_all_the_bytes_as_the_same_view($value);
        }

        #[test]
        fn takes_a_narrowed_view_back_in() {
            $crate::takes_a_narrowed_view_back_in($value);
        }

        #[test]
        fn copies_overlapping_bytes_of_one_view() {
            $crate::copies_overlapping_bytes_of_one_view($value);
        }
    };
}

/// Truncates the subject to nothing and grows it back, and checks the bytes revealed hold what the store expects.
pub fn grows_back_with_the_expected_bytes<T: ExtendableVolatileBytesMut>(mut subject: T, expected: Option<u8>) {
    let length = count_bytes(&subject);
    assert_eq!(subject.write(&vec![WRITTEN; length]), length);
    assert!(subject.set_length(u64::MIN).is_ok() && subject.is_empty());
    assert!(subject.set_length(offset_of(length)).is_ok());
    assert_eq!(subject.len(), offset_of(length));
    if let Some(byte) = expected {
        assert_eq!(read_all(&subject, length), vec![byte; length]);
    }
}

/// Runs the suite function above on a value made anew, given the byte its store expects revealed bytes to hold.
#[macro_export]
macro_rules! extendable_tests {
    ($value:expr, $expected:expr) => {
        #[test]
        fn grows_back_with_the_expected_bytes() {
            $crate::grows_back_with_the_expected_bytes($value, $expected);
        }
    };
}
