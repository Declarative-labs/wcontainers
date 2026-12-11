//! The channel through its trait on one thread, including the waking that the proof does not reach.
//!
//! The write buffers of one channel are one type, so every source array lives as long as the channel and is
//! declared before it.

use std::cell::{Cell, RefCell};
use std::num::NonZeroU64;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::task::{Context, Poll, Wake, Waker};

use wcontainers_channel::{Channel, LentBytes};
use wcontainers_channel_ring_buffer::RingBufferChannel;

type Buffer<'bytes> = RefCell<&'bytes mut [u8]>;

type ByteChannel<'storage, 'bytes> = RingBufferChannel<'storage, Buffer<'bytes>, Cell<Option<Waker>>>;

fn new_channel<'storage, 'bytes>(storage: &'storage mut [u8]) -> ByteChannel<'storage, 'bytes> {
    RingBufferChannel::new(storage, Cell::new(None), Cell::new(None))
}

fn limit(count: u64) -> NonZeroU64 {
    NonZeroU64::new(count).expect("a test limit is above zero")
}

fn copied(bytes: &impl LentBytes) -> Vec<u8> {
    let mut into = vec![u8::MIN; usize::try_from(bytes.len()).expect("lent bytes fit in memory")];
    bytes.read_at(u64::MIN, &mut into);
    into
}

fn read(channel: &mut ByteChannel<'_, '_>, most: u64) -> Option<Vec<u8>> {
    channel.read(limit(most)).ok().map(|bytes| copied(&bytes))
}

#[test]
fn bytes_come_out_once_in_order_across_the_end_of_the_storage() {
    let (mut first, mut second) = ([1, 2, 3], [4, 5, 6, 7, 8]);
    let mut storage = [u8::MIN; 5];
    let mut channel = new_channel(&mut storage);
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(3));
    assert_eq!(read(&mut channel, 2), Some(vec![1, 2]));
    assert_eq!(channel.write(&[RefCell::new(&mut second)]).ok(), Some(4));
    assert_eq!(read(&mut channel, 9), Some(vec![3, 4, 5, 6, 7]));
    assert_eq!(read(&mut channel, 1), None);
}

#[test]
fn a_write_takes_whole_buffers_in_order_then_the_front_of_one() {
    let (mut first, mut empty, mut long, mut last) = ([1, 2], [0u8; 0], [3, 4, 5, 6, 7], [8]);
    let mut storage = [u8::MIN; 6];
    let mut channel = new_channel(&mut storage);
    let buffers =
        [RefCell::new(&mut first[..]), RefCell::new(&mut empty[..]), RefCell::new(&mut long[..]), RefCell::new(&mut last[..])];
    assert_eq!(channel.write(&buffers).ok(), Some(6));
    assert_eq!(read(&mut channel, 6), Some(vec![1, 2, 3, 4, 5, 6]));
}

#[test]
fn a_full_ring_refuses_bytes_and_takes_an_empty_write() {
    let (mut first, mut refused, mut empty) = ([1, 2], [3], [0u8; 0]);
    let mut storage = [u8::MIN; 2];
    let mut channel = new_channel(&mut storage);
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(2));
    assert!(channel.write(&[RefCell::new(&mut refused)]).is_err());
    assert_eq!(channel.write(&[RefCell::new(&mut empty)]).ok(), Some(0));
    assert_eq!(channel.write(&[]).ok(), Some(0));
}

#[test]
fn a_ring_without_storage_refuses_every_byte() {
    let mut refused = [1];
    let mut channel = new_channel(&mut []);
    assert!(channel.write(&[RefCell::new(&mut refused)]).is_err());
    assert_eq!(read(&mut channel, 1), None);
}

#[test]
fn peek_lends_the_next_bytes_and_keeps_them() {
    let mut first = [9, 8, 7];
    let mut storage = [u8::MIN; 4];
    let mut channel = new_channel(&mut storage);
    assert!(channel.peek(limit(1)).is_err());
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(3));
    assert_eq!(channel.peek(limit(2)).ok().map(|bytes| copied(&bytes)), Some(vec![9, 8]));
    assert_eq!(read(&mut channel, 3), Some(vec![9, 8, 7]));
}

#[test]
fn lent_bytes_are_read_from_any_offset_across_the_end_of_the_storage() {
    let (mut first, mut second) = ([1, 2, 3], [4, 5, 6]);
    let expected = [3, 4, 5, 6];
    let mut storage = [u8::MIN; 4];
    let mut channel = new_channel(&mut storage);
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(3));
    assert_eq!(read(&mut channel, 2), Some(vec![1, 2]));
    assert_eq!(channel.write(&[RefCell::new(&mut second)]).ok(), Some(3));
    let bytes = channel.read(limit(4)).ok().expect("four bytes are queued");
    for offset in 0..expected.len() {
        let mut into = vec![u8::MIN; expected.len() - offset];
        bytes.read_at(u64::try_from(offset).expect("small"), &mut into);
        assert_eq!(into, expected[offset..]);
    }
}

#[test]
fn read_into_copies_the_next_bytes() {
    let (mut first, mut into) = ([1, 2, 3], [u8::MIN; 2]);
    let mut storage = [u8::MIN; 3];
    let mut channel = new_channel(&mut storage);
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(3));
    let mut buffer: Buffer<'_> = RefCell::new(&mut into);
    assert_eq!(channel.read_into(&mut buffer, limit(2)).ok(), Some(2));
    assert_eq!(read(&mut channel, 1), Some(vec![3]));
    drop(channel);
    assert_eq!(into, [1, 2]);
}

#[test]
fn read_into_copies_both_ranges_across_the_end_of_the_storage() {
    let (mut first, mut second, mut into) = ([1, 2, 3], [4, 5, 6], [u8::MIN; 5]);
    let mut storage = [u8::MIN; 4];
    let mut channel = new_channel(&mut storage);
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(3));
    assert_eq!(read(&mut channel, 2), Some(vec![1, 2]));
    assert_eq!(channel.write(&[RefCell::new(&mut second)]).ok(), Some(3));
    let mut buffer: Buffer<'_> = RefCell::new(&mut into);
    assert_eq!(channel.read_into(&mut buffer, limit(5)).ok(), Some(4));
    assert!(channel.read_into(&mut buffer, limit(5)).is_err());
    drop(channel);
    assert_eq!(into, [3, 4, 5, 6, u8::MIN]);
}

#[test]
fn a_write_stops_at_a_full_ring_and_leaves_the_later_buffers() {
    let (mut first, mut second, mut third) = ([1, 2, 3], [4, 5], [6]);
    let mut storage = [u8::MIN; 4];
    let mut channel = new_channel(&mut storage);
    let buffers = [RefCell::new(&mut first[..]), RefCell::new(&mut second[..]), RefCell::new(&mut third[..])];
    assert_eq!(channel.write(&buffers).ok(), Some(4));
    assert_eq!(read(&mut channel, 9), Some(vec![1, 2, 3, 4]));
}

/// Counts the times it is woken.
struct CountingWaker(AtomicUsize);

impl Wake for CountingWaker {
    fn wake(self: Arc<Self>) {
        self.0.fetch_add(1, Ordering::SeqCst);
    }
}

#[test]
fn a_write_wakes_the_waiting_reader_and_a_read_of_the_rest_wakes_the_writer() {
    let mut first = [1, 2];
    let mut storage = [u8::MIN; 4];
    let mut channel = new_channel(&mut storage);
    let reader = Arc::new(CountingWaker(AtomicUsize::new(0)));
    let writer = Arc::new(CountingWaker(AtomicUsize::new(0)));
    let reader_waker = Waker::from(Arc::clone(&reader));
    let writer_waker = Waker::from(Arc::clone(&writer));

    assert!(channel.poll_readable(&mut Context::from_waker(&reader_waker)).is_pending());
    assert!(channel.poll_delivered(&mut Context::from_waker(&writer_waker)).is_ready());
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(2));
    assert_eq!(reader.0.load(Ordering::SeqCst), 1);
    assert_eq!(channel.poll_readable(&mut Context::from_waker(&reader_waker)), Poll::Ready(()));

    assert!(channel.poll_delivered(&mut Context::from_waker(&writer_waker)).is_pending());
    assert_eq!(read(&mut channel, 1), Some(vec![1]));
    assert_eq!(writer.0.load(Ordering::SeqCst), 0);
    assert_eq!(read(&mut channel, 1), Some(vec![2]));
    assert_eq!(writer.0.load(Ordering::SeqCst), 1);
    assert_eq!(channel.poll_delivered(&mut Context::from_waker(&writer_waker)), Poll::Ready(()));
}

#[test]
fn read_into_of_the_rest_wakes_the_writer() {
    let (mut first, mut into) = ([1, 2], [u8::MIN; 2]);
    let mut storage = [u8::MIN; 4];
    let mut channel = new_channel(&mut storage);
    let writer = Arc::new(CountingWaker(AtomicUsize::new(0)));
    let writer_waker = Waker::from(Arc::clone(&writer));
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(2));
    assert!(channel.poll_delivered(&mut Context::from_waker(&writer_waker)).is_pending());
    let mut buffer: Buffer<'_> = RefCell::new(&mut into);
    assert_eq!(channel.read_into(&mut buffer, limit(2)).ok(), Some(2));
    assert_eq!(writer.0.load(Ordering::SeqCst), 1);
}
