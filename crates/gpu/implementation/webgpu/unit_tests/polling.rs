//! Asking whether work is done moves it on.
//!
//! Asking whether work is done moves it on: a fence or a read back asked again and again, with no
//! wait between, comes to say done, and a fence says done only once the work before it is.
//!
//! Needs a GPU; `WEBGPU_API` as in unit_tests/scenes.rs.

use super::writes::{buffer, device, read_buffer_back};

use std::time::{Duration, Instant};
use wcontainers_gpu::{
    Gpu, error::DeviceStatus, resource::BufferUsage, resource::MapIntent, resource::ReadState,
    resource::WriteMode,
};

/// The longest a test asks before it calls the work stuck.
const PATIENCE: Duration = Duration::from_secs(120);

/// Enough copying that the work still runs when the fence is first asked.
///
/// Bytes copied before the fence: enough that the copy is still running when the fence is first
/// asked about.
const BYTES: u64 = 64 << 20;

/// Polling a fence alone brings it to done, and only after its work.
///
/// A fence asked about alone, with nothing else waiting, comes to say done; once it does, a read
/// back recorded before it is ready without any wait.
#[test]
fn a_fence_asked_again_and_again_comes_to_say_done_after_its_work() {
    let mut b = device();
    let src = buffer(&mut b, BYTES, BufferUsage::empty(), MapIntent::Rarely);
    let dst = buffer(&mut b, BYTES, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&src, BYTES - 4, &[1, 2, 3, 4], WriteMode::Ordered);
    for _ in 0..4 {
        b.copy_buffer(&src, 0, &dst, 0, BYTES);
        b.copy_buffer(&dst, 0, &src, 0, BYTES);
    }
    let rb = read_buffer_back(&mut b, &src, BYTES);
    let fence = b.submit();
    let start = Instant::now();
    while !b.fence_done(&fence) {
        assert!(
            start.elapsed() < PATIENCE,
            "the fence never came to say done"
        );
    }
    assert_eq!(b.read_state(&rb), ReadState::Ready);
    assert_eq!(b.status(), DeviceStatus::Ok);
}

/// A read back asked about alone, with nothing else waiting, comes to say ready.
#[test]
fn a_read_back_asked_again_and_again_comes_to_say_ready() {
    let mut b = device();
    let src = buffer(&mut b, BYTES, BufferUsage::empty(), MapIntent::Rarely);
    b.write_buffer(&src, 0, &[7; 16], WriteMode::Ordered);
    let rb = read_buffer_back(&mut b, &src, 16);
    b.submit();
    let start = Instant::now();
    while b.read_state(&rb) == ReadState::Pending {
        assert!(
            start.elapsed() < PATIENCE,
            "the read back never came to say ready"
        );
    }
    let mut got = [0; 16];
    b.finish_read(rb, &mut got);
    assert_eq!(got, [7; 16]);
    assert_eq!(b.status(), DeviceStatus::Ok);
}
