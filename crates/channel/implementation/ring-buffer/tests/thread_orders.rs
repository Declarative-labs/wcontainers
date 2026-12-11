//! Every order of a writer thread and a reader thread that Loom finds, over the channel's own calls and waking.
//!
//! Loom cannot step through the atomics inside vstd's lock, so the lock here is Loom's mutex; the channel, its waking
//! and the callers' poll steps are the ones the two-thread test runs.

use std::cell::{Cell, RefCell};
use std::num::NonZeroU64;
use std::task::{Context, Poll, Wake, Waker};

use loom::sync::{Arc, Mutex};
use loom::thread::{self, Thread};
use wcontainers_channel::{Channel, LentBytes};
use wcontainers_channel_ring_buffer::RingBufferChannel;

type Buffer = RefCell<&'static mut [u8]>;

type ByteChannel = RingBufferChannel<'static, Buffer, Cell<Option<Waker>>>;

/// Few enough bytes for Loom to try every order, more than the ring holds so that the writer waits.
const CARRIED: usize = 3;

/// Smaller than what is carried.
const CAPACITY: usize = 2;

/// The length of each write, so that the second write finds the ring full in some orders.
const WRITE_STEP: usize = 2;

/// Unparks the Loom thread that made it.
struct ThreadWaker(Thread);

impl Wake for ThreadWaker {
    fn wake(self: std::sync::Arc<Self>) {
        self.0.unpark();
    }
}

fn byte(index: usize) -> u8 {
    u8::try_from(index + 1).expect("small")
}

/// Polls the channel under the lock and parks until woken while it is pending.
fn wait(shared: &Mutex<ByteChannel>, poll: impl Fn(&ByteChannel, &mut Context<'_>) -> Poll<()>) {
    let waker = Waker::from(std::sync::Arc::new(ThreadWaker(thread::current())));
    let mut context = Context::from_waker(&waker);
    while poll(&shared.lock().expect("no thread panics"), &mut context).is_pending() {
        thread::park();
    }
}

fn write_all(shared: &Mutex<ByteChannel>, source: &'static mut [u8]) {
    let mut pending: Vec<&'static mut [u8]> = source.chunks_mut(WRITE_STEP).rev().collect();
    while let Some(part) = pending.pop() {
        let buffers = [RefCell::new(part)];
        let wrote = shared.lock().expect("no thread panics").write(&buffers);
        let [buffer] = buffers;
        let part = buffer.into_inner();
        match wrote {
            Ok(count) => {
                let (_, unsent) = part.split_at_mut(count);
                if !unsent.is_empty() {
                    pending.push(unsent);
                }
            }
            Err(_) => {
                wait(shared, |channel, context| channel.poll_delivered(context));
                pending.push(part);
            }
        }
    }
}

fn read_all(shared: &Mutex<ByteChannel>) -> Vec<u8> {
    let one = NonZeroU64::MIN;
    let mut received = Vec::new();
    while received.len() < CARRIED {
        wait(shared, |channel, context| channel.poll_readable(context));
        let mut channel = shared.lock().expect("no thread panics");
        if let Ok(bytes) = channel.read(one) {
            let mut into = [u8::MIN; 1];
            bytes.read_at(u64::MIN, &mut into);
            received.extend_from_slice(&into);
        }
    }
    received
}

/// How many orders the search tried, reported so a run shows its own size.
static ORDERS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

#[test]
fn every_order_delivers_each_byte_once_in_order() {
    loom::model(|| {
        ORDERS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let storage: &'static mut [u8] = Box::leak(vec![u8::MIN; CAPACITY].into_boxed_slice());
        let source: &'static mut [u8] = Box::leak((0..CARRIED).map(byte).collect::<Vec<_>>().into_boxed_slice());
        let shared = Arc::new(Mutex::new(RingBufferChannel::new(storage, Cell::new(None), Cell::new(None))));
        let reading = Arc::clone(&shared);
        let reader = thread::spawn(move || read_all(&reading));
        write_all(&shared, source);
        wait(&shared, |channel, context| channel.poll_delivered(context));
        let received = reader.join().expect("the reader ends");
        assert_eq!(received, (0..CARRIED).map(byte).collect::<Vec<_>>());
    });
    eprintln!("orders tried: {}", ORDERS.load(std::sync::atomic::Ordering::Relaxed));
}
