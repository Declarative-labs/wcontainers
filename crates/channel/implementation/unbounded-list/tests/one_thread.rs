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
use wcontainers_channel_unbounded_list::UnboundedListChannel;

type Buffer<'bytes> = RefCell<&'bytes mut [u8]>;

type ByteChannel<'bytes> = UnboundedListChannel<Buffer<'bytes>, Cell<Option<Waker>>>;

fn new_channel<'bytes>() -> ByteChannel<'bytes> {
    UnboundedListChannel::new(Cell::new(None), Cell::new(None))
}

fn limit(count: u64) -> NonZeroU64 {
    NonZeroU64::new(count).expect("a test limit is above zero")
}

fn copied(bytes: &impl LentBytes) -> Vec<u8> {
    let mut into = vec![u8::MIN; usize::try_from(bytes.len()).expect("lent bytes fit in memory")];
    bytes.read_at(u64::MIN, &mut into);
    into
}

fn read(channel: &mut ByteChannel<'_>, most: u64) -> Option<Vec<u8>> {
    channel.read(limit(most)).ok().map(|bytes| copied(&bytes))
}

#[test]
fn every_buffer_is_taken_whole_and_read_once_in_order() {
    let (mut first, mut empty, mut second) = ([1, 2, 3], [0u8; 0], [4, 5]);
    let mut channel = new_channel();
    let buffers = [RefCell::new(&mut first[..]), RefCell::new(&mut empty[..]), RefCell::new(&mut second[..])];
    assert_eq!(channel.write(&buffers).ok(), Some(5));
    assert_eq!(read(&mut channel, 2), Some(vec![1, 2]));
    assert_eq!(read(&mut channel, 9), Some(vec![3, 4, 5]));
    assert_eq!(read(&mut channel, 1), None);
    assert_eq!(channel.write(&[]).ok(), Some(0));
}

#[test]
fn a_reader_that_lags_gets_every_byte_after_the_list_drops_delivered_ones() {
    let mut sources: Vec<[u8; 3]> = (0..40u8).map(|step| [step, step, step]).collect();
    let mut channel = new_channel();
    let mut received = Vec::new();
    for source in &mut sources {
        assert_eq!(channel.write(&[RefCell::new(&mut source[..])]).ok(), Some(3));
        received.extend(read(&mut channel, 2).expect("bytes are queued"));
    }
    while let Some(rest) = read(&mut channel, 7) {
        received.extend(rest);
    }
    let expected: Vec<u8> = (0..40u8).flat_map(|step| [step, step, step]).collect();
    assert_eq!(received, expected);
}

#[test]
fn peek_lends_the_next_bytes_and_keeps_them() {
    let mut first = [9, 8, 7];
    let mut channel = new_channel();
    assert!(channel.peek(limit(1)).is_err());
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(3));
    assert_eq!(channel.peek(limit(2)).ok().map(|bytes| copied(&bytes)), Some(vec![9, 8]));
    assert_eq!(read(&mut channel, 3), Some(vec![9, 8, 7]));
}

#[test]
fn read_into_copies_the_next_bytes() {
    let (mut first, mut into) = ([1, 2, 3], [u8::MIN; 2]);
    let mut channel = new_channel();
    assert_eq!(channel.write(&[RefCell::new(&mut first)]).ok(), Some(3));
    let mut buffer: Buffer<'_> = RefCell::new(&mut into);
    assert_eq!(channel.read_into(&mut buffer, limit(2)).ok(), Some(2));
    assert_eq!(read(&mut channel, 1), Some(vec![3]));
    assert!(channel.read_into(&mut buffer, limit(2)).is_err());
    drop(channel);
    assert_eq!(into, [1, 2]);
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
    let mut channel = new_channel();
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
