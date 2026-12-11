//! A writer thread and a reader thread share the channel through the standard library's mutex, each waiting by a poll
//! step.

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::num::NonZeroU64;
use std::sync::Arc;
use std::task::{Context, Poll, Wake, Waker};
use std::sync::Mutex;
use std::thread::{self, Thread};

use wcontainers_channel::{Channel, LentBytes};
use wcontainers_channel_ring_buffer::RingBufferChannel;

type Buffer<'bytes> = RefCell<&'bytes mut [u8]>;

type ByteChannel<'storage, 'bytes> = RingBufferChannel<'storage, Buffer<'bytes>, Cell<Option<Waker>>>;

type Shared<'storage, 'bytes> = Mutex<ByteChannel<'storage, 'bytes>>;

/// The number of bytes carried, enough for the ring to wrap many times under both threads.
const CARRIED: usize = 1 << 20;

/// A prime capacity, so that the writes and reads below fall on every offset of the storage.
const CAPACITY: usize = 61;

/// The largest single write and read, both above the capacity so that some fill the ring.
const LARGEST_STEP: usize = 97;

/// Unparks the thread that made it.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }
}

fn byte(index: usize) -> u8 {
    u8::try_from(index % usize::from(u8::MAX)).expect("below u8::MAX")
}

/// Polls the channel under the lock and parks until woken while it is pending.
fn wait(shared: &Shared<'_, '_>, poll: impl Fn(&ByteChannel<'_, '_>, &mut Context<'_>) -> Poll<()>) {
    let waker = Waker::from(Arc::new(ThreadWaker(thread::current())));
    let mut context = Context::from_waker(&waker);
    while poll(&shared.lock().expect("no thread panics"), &mut context).is_pending() {
        thread::park();
    }
}

/// Writes every byte of the source in steps of changing length, sending again what a write did not take.
fn write_all<'bytes>(shared: &Shared<'_, 'bytes>, source: &'bytes mut [u8]) {
    let mut pending: VecDeque<&'bytes mut [u8]> = VecDeque::from([source]);
    let mut step = 1;
    while let Some(piece) = pending.pop_front() {
        let length = step.min(piece.len());
        let (part, remainder) = piece.split_at_mut(length);
        if !remainder.is_empty() {
            pending.push_front(remainder);
        }
        let buffers = [RefCell::new(part)];
        let wrote = shared.lock().expect("no thread panics").write(&buffers);
        let [buffer] = buffers;
        let part = buffer.into_inner();
        match wrote {
            Ok(count) => {
                let (_, unsent) = part.split_at_mut(count);
                if !unsent.is_empty() {
                    pending.push_front(unsent);
                }
            }
            Err(_) => {
                wait(shared, |channel, context| channel.poll_delivered(context));
                pending.push_front(part);
            }
        }
        step = step % LARGEST_STEP + 1;
    }
}

fn read_all(shared: &Shared<'_, '_>) -> Vec<u8> {
    let mut received = Vec::with_capacity(CARRIED);
    let mut step = LARGEST_STEP;
    while received.len() < CARRIED {
        wait(shared, |channel, context| channel.poll_readable(context));
        let most = NonZeroU64::new(u64::try_from(step).expect("small")).expect("above zero");
        let mut channel = shared.lock().expect("no thread panics");
        if let Ok(bytes) = channel.read(most) {
            let mut into = vec![u8::MIN; usize::try_from(bytes.len()).expect("small")];
            bytes.read_at(u64::MIN, &mut into);
            received.extend_from_slice(&into);
        }
        drop(channel);
        step = if step == 1 { LARGEST_STEP } else { step - 1 };
    }
    received
}

#[test]
fn every_byte_arrives_once_in_order_between_two_threads() {
    let mut source: Vec<u8> = (0..CARRIED).map(byte).collect();
    let mut storage = [u8::MIN; CAPACITY];
    let shared: Shared<'_, '_> = Mutex::new(RingBufferChannel::new(&mut storage, Cell::new(None), Cell::new(None)));
    let received = thread::scope(|scope| {
        let reader = scope.spawn(|| read_all(&shared));
        write_all(&shared, &mut source);
        reader.join().expect("the reader ends")
    });
    assert_eq!(received.len(), CARRIED);
    assert!(received.iter().enumerate().all(|(index, value)| *value == byte(index)));
}
