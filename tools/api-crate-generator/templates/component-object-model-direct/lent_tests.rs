//! The system's lent memory keeps its length through a revoke, and a clone a caller still holds then reaches a copy of
//! the bytes as they were, never the system's memory; the owner's conformance tests and his rules at the edges, before
//! and after a revoke; a shadow's pool and its copies.

use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

use super::{ForeignLent, Shadow};
use crate::key::GlueKey;

const LENGTH: usize = 256;
const FILL: u8 = 0x5a;

/// A block of ours given up for the test's life, standing for memory the system lends: its address.
fn block() -> usize {
    Box::into_raw(vec![FILL; LENGTH].into_boxed_slice()).cast::<u8>().expose_provenance()
}

/// Lent memory over the block at `address`.
fn lent_at(address: usize) -> ForeignLent {
    lent_keeping(address, Vec::new())
}

/// Lent memory over the block at `address`, keeping `keep` alive.
fn lent_keeping(address: usize, keep: Vec<Box<dyn Send + Sync>>) -> ForeignLent {
    #[expect(unsafe_code, reason = "the test's own block, standing for memory the system lends")]
    // SAFETY: `block` gave up the block, which is never freed, so it is readable and writable for life.
    unsafe {
        ForeignLent::new(address, LENGTH, keep)
    }
}

/// A caller's clone of lent memory after the glue's revoke: a copy of its own of the bytes as they were.
fn revoked() -> ForeignLent {
    let glue = lent_at(block());
    let caller = glue.clone();
    glue.revoke(GlueKey::OWN);
    caller
}

/// Lent memory, before and after a revoke, keeps the owner's rules for every implementation of his volatile bytes.
mod lent_conformance {
    wcontainers_volatile_bytes_conformance::tests!(super::lent_at(super::block()));
}

mod revoked_conformance {
    wcontainers_volatile_bytes_conformance::tests!(super::revoked());
}

/// Copies the bytes in from `bytes`, as many as both hold, as the C side writes them, and returns how many.
fn fill(shadow: &mut Shadow, bytes: &[u8]) -> usize {
    shadow.1.write_at(u64::MIN, bytes)
}

/// Returns a copy of the bytes lent, as the C side reads them.
fn contents(shadow: &Shadow) -> Vec<u8> {
    let mut bytes = vec![u8::MIN; shadow.length()];
    assert_eq!(shadow.1.read_at(u64::MIN, &mut bytes), bytes.len());
    bytes
}

/// Returns every byte of the view, read from the start.
fn all(bytes: &impl VolatileBytes) -> Vec<u8> {
    let mut into = vec![u8::MIN; LENGTH];
    assert_eq!(bytes.read(&mut into), LENGTH);
    into
}

#[test]
fn a_clone_held_through_a_revoke_keeps_the_length_and_the_bytes_as_they_were() {
    let address = block();
    let glue = lent_at(address);
    let mut caller = glue.clone();
    let mut other = glue.clone();
    assert_eq!(caller.write_at(10, &[1, 2, 3]), 3);
    glue.revoke(GlueKey::OWN);
    let mut expected = vec![FILL; LENGTH];
    expected[10..13].copy_from_slice(&[1, 2, 3]);
    assert_eq!(caller.len(), LENGTH as u64);
    assert_eq!(all(&caller), expected);
    // A write after the revoke reaches the copy, which every clone sees, and never the system's memory.
    assert_eq!(caller.write_at(0, &[7; 4]), 4);
    assert_eq!(other.read_array_at::<4>(0), Some([7; 4]));
    assert_eq!(all(&lent_at(address)), expected);
    // A second revoke, of another clone, keeps the copy.
    caller.clone().revoke(GlueKey::OWN);
    assert_eq!(caller.read_array_at::<4>(0), Some([7; 4]));
    assert_eq!(other.write_at(LENGTH as u64 - 1, &[9, 9]), 1);
    assert_eq!(caller.read_array_at::<1>(LENGTH as u64 - 1), Some([9]));
    assert_eq!(all(&lent_at(address)), expected);
}

/// Counts its drops: an object the system's lent memory keeps alive.
struct Kept(std::sync::Arc<std::sync::atomic::AtomicUsize>);

impl Drop for Kept {
    fn drop(&mut self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }
}

#[test]
fn a_revoke_of_the_only_handle_lets_go_of_what_it_keeps() {
    let dropped = std::sync::Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let lent = lent_keeping(block(), vec![Box::new(Kept(std::sync::Arc::clone(&dropped)))]);
    let caller = lent.clone();
    lent.revoke(GlueKey::OWN);
    assert_eq!(dropped.load(std::sync::atomic::Ordering::SeqCst), 0, "a clone a caller holds keeps the objects");
    drop(caller);
    assert_eq!(dropped.load(std::sync::atomic::Ordering::SeqCst), 1, "the last clone let go of them");
    let only = lent_keeping(block(), vec![Box::new(Kept(std::sync::Arc::clone(&dropped)))]);
    only.revoke(GlueKey::OWN);
    assert_eq!(dropped.load(std::sync::atomic::Ordering::SeqCst), 2, "a revoke of the only handle lets go of them at once");
}

#[test]
fn reads_and_writes_follow_the_owner_rules_at_the_end() {
    for revoked in [false, true] {
        let mut bytes = lent_at(block());
        let held = bytes.clone();
        if revoked {
            bytes.clone().revoke(GlueKey::OWN);
        }
        let end = LENGTH as u64;
        assert_eq!(bytes.read_array_at::<4>(end - 4), Some([FILL; 4]), "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<4>(end - 3), None, "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<0>(end), Some([]), "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<1>(end), None, "revoked {revoked}");
        let mut into = [u8::MIN; 8];
        assert_eq!(bytes.read_at(end - 3, &mut into), 3, "revoked {revoked}");
        assert_eq!(into, [FILL, FILL, FILL, 0, 0, 0, 0, 0], "revoked {revoked}");
        assert_eq!(bytes.read_at(end, &mut into), 0, "revoked {revoked}");
        assert_eq!(bytes.read_at(end + 1, &mut into), 0, "revoked {revoked}");
        assert_eq!(bytes.read_at(u64::MAX, &mut into), 0, "revoked {revoked}");
        // A write that does not fit writes nothing.
        assert!(!bytes.write_array_at(end - 1, [1, 2]), "revoked {revoked}");
        assert_eq!(held.read_array_at::<1>(end - 1), Some([FILL]), "revoked {revoked}");
        assert!(!bytes.write_array_at(u64::MAX, [1]), "revoked {revoked}");
        assert!(bytes.write_array_at(end - 2, [1, 2]), "revoked {revoked}");
        assert_eq!(held.read_array_at::<2>(end - 2), Some([1, 2]), "revoked {revoked}");
        assert_eq!(bytes.write_at(end - 1, &[3, 4, 5]), 1, "revoked {revoked}");
        assert_eq!(bytes.write_at(end, &[3]), 0, "revoked {revoked}");
        assert_eq!(bytes.write_at(end + 1, &[3]), 0, "revoked {revoked}");
        assert_eq!(held.read_array_at::<2>(end - 2), Some([1, 3]), "revoked {revoked}");
    }
}

#[test]
fn copy_from_moves_as_many_as_both_views_hold() {
    let source = lent_at(block());
    let mut source_writer = source.clone();
    let end = LENGTH as u64;
    assert_eq!(source_writer.write_at(0, &[1, 2, 3, 4, 5, 6, 7, 8]), 8);
    assert_eq!(source_writer.write_at(end - 3, &[9, 10, 11]), 3);
    let mut target = lent_at(block());
    // Cut by the target's room, then by the source's.
    assert_eq!(target.copy_from(end - 2, &source, 0, 5), 2);
    assert_eq!(target.read_array_at::<2>(end - 2), Some([1, 2]));
    assert_eq!(target.copy_from(0, &source, end - 3, 5), 3);
    assert_eq!(target.read_array_at::<4>(0), Some([9, 10, 11, FILL]));
    assert_eq!(target.copy_from(4, &source, 2, 3), 3);
    assert_eq!(target.read_array_at::<4>(3), Some([FILL, 3, 4, 5]));
    assert_eq!(target.copy_from(end + 1, &source, 0, 5), 0);
    assert_eq!(target.copy_from(0, &source, end + 1, 5), 0);
    // Between clones of one block, overlapping: as if every byte were read before any is written.
    let mut same = source.clone();
    assert_eq!(same.copy_from(2, &source, 0, 4), 4);
    assert_eq!(source.read_array_at::<8>(0), Some([1, 2, 1, 2, 3, 4, 7, 8]));
}

/// Held by each test that drops a block while lent, so that the abandoned blocks' sums are each test's own.
static ABANDONING: std::sync::Mutex<()> = std::sync::Mutex::new(());

#[test]
fn a_shadow_keeps_what_was_filled_and_goes_back_to_the_pool_only_at_unmap() {
    let _abandoning = ABANDONING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let mut shadow = Shadow::allocate(LENGTH).expect("a small block");
    assert_eq!(shadow.length(), LENGTH);
    assert_eq!(fill(&mut shadow, &[FILL; LENGTH + 1]), LENGTH);
    assert_eq!(contents(&shadow), vec![FILL; LENGTH]);
    let address = shadow.address();
    shadow.give_back();
    let again = Shadow::allocate(LENGTH).expect("a small block");
    assert_eq!(again.address(), address, "a block given back at Unmap comes back from the pool");
    drop(again);
    assert!(abandoned(address) && !pooled(address), "a block dropped while lent waits among the abandoned, out of the pool");
    assert!(Shadow::allocate(usize::MAX).is_none(), "no size class holds the length");
    assert!(Shadow::allocate(1 << 62).is_none(), "the allocator cannot give the block");
}

#[test]
fn a_shadow_fills_from_one_read_and_empties_by_one_write_of_its_own_length() {
    // A length that is no size class, so that the block holds more than is lent.
    let mut shadow = Shadow::allocate(LENGTH - 1).expect("a small block");
    shadow.clear();
    let source = lent_at(block());
    let mut writer = source.clone();
    assert_eq!(writer.write_at(0, &[1, 2, 3]), 3);
    shadow.fill_from(&source);
    let mut expected = vec![FILL; LENGTH - 1];
    expected[..3].copy_from_slice(&[1, 2, 3]);
    assert_eq!(contents(&shadow), expected.clone());
    // A target of other bytes than the shadow's, so that every byte the write leaves out shows.
    let mut target = lent_at(block());
    assert_eq!(target.write(&[u8::MIN; LENGTH]), LENGTH);
    shadow.empty_into(&mut target);
    expected.push(u8::MIN);
    assert_eq!(all(&target), expected);
    shadow.clear();
    assert_eq!(contents(&shadow), vec![u8::MIN; LENGTH - 1]);
    shadow.give_back();
}

/// What an earlier lending left in a block: a byte no read or clear of a later lending may show.
const EARLIER: u8 = 0xee;

/// An implementation's view as a lying one may give it: its length, and a read that writes `wrote` bytes of `value`
/// into the buffer it is given and answers `answered`, whatever it wrote.
struct ShortRead {
    length: u64,
    wrote: usize,
    value: u8,
    answered: usize,
}

impl VolatileBytes for ShortRead {
    fn len(&self) -> u64 {
        self.length
    }

    fn read_array_at<const COUNT: usize>(&self, _offset: u64) -> Option<[u8; COUNT]> {
        None
    }

    fn read_at(&self, _offset: u64, into: &mut [u8]) -> usize {
        let wrote = self.wrote.min(into.len());
        into[..wrote].fill(self.value);
        self.answered
    }
}

/// Returns a shadow of `length` bytes on the block an earlier lending of that length filled with `EARLIER` and gave
/// back at its Unmap.
fn on_an_earlier_lending(length: usize) -> Shadow {
    let mut earlier = Shadow::allocate(length).expect("a block");
    assert_eq!(fill(&mut earlier, &vec![EARLIER; length]), length);
    let address = earlier.address();
    earlier.give_back();
    let shadow = Shadow::allocate(length).expect("a block");
    assert_eq!(shadow.address(), address, "the earlier lending's block comes back from the thread's spares");
    shadow
}

#[test]
fn a_short_read_at_map_shows_zeros_past_it_never_an_earlier_lending() {
    const LENT: usize = 300;
    const GIVEN: usize = 100;
    let mut shadow = on_an_earlier_lending(LENT);
    // An honest short read: the bytes it gave, then zeros.
    shadow.fill_from(&ShortRead { length: LENT as u64, wrote: GIVEN, value: 0x11, answered: GIVEN });
    let mut expected = vec![u8::MIN; LENT];
    expected[..GIVEN].fill(0x11);
    assert_eq!(contents(&shadow), expected);
    // A read that answers fewer bytes than it wrote: every byte it left in our buffer, and none of the earlier lending.
    assert_eq!(fill(&mut shadow, &[EARLIER; LENT]), LENT);
    shadow.fill_from(&ShortRead { length: LENT as u64, wrote: LENT, value: 0x22, answered: 7 });
    assert_eq!(contents(&shadow), vec![0x22; LENT]);
    // A read that gives nothing, answering none or more than it was asked for: zeros.
    for answered in [usize::MIN, LENT + 1, usize::MAX] {
        assert_eq!(fill(&mut shadow, &[EARLIER; LENT]), LENT);
        shadow.fill_from(&ShortRead { length: LENT as u64, wrote: 0, value: 0x33, answered });
        assert_eq!(contents(&shadow), vec![u8::MIN; LENT], "answered {answered}");
    }
    shadow.give_back();
}

#[test]
fn a_clear_zeroes_every_byte_lent_and_no_byte_past_them() {
    // Three whole writes of the clear's zeros and part of a fourth, in a block of 16 KiB.
    const LENT: usize = 3 * 4096 + 100;
    const CLASS: usize = 16 << 10;
    let whole = on_an_earlier_lending(CLASS);
    let address = whole.address();
    whole.give_back();
    let mut shadow = Shadow::allocate(LENT).expect("a block");
    assert_eq!(shadow.address(), address, "the earlier lending's block comes back from the thread's spares");
    shadow.clear();
    assert_eq!(contents(&shadow), vec![u8::MIN; LENT]);
    shadow.give_back();
    let again = Shadow::allocate(CLASS).expect("a block");
    assert_eq!(again.address(), address);
    let mut expected = vec![u8::MIN; LENT];
    expected.resize(CLASS, EARLIER);
    assert_eq!(contents(&again), expected, "the bytes of the block past those lent are not written");
    again.give_back();
}

#[test]
fn a_block_is_lent_only_for_lengths_of_its_size_class() {
    // A size class no other test lends.
    const LENT: usize = 100_000;
    std::thread::spawn(|| {
        // Five small blocks given back: four stay the thread's spares, the fifth goes to the pool.
        let small: Vec<Shadow> = (0..5).map(|_| Shadow::allocate(LENGTH).expect("a small block")).collect();
        let addresses: Vec<usize> = small.iter().map(Shadow::address).collect();
        small.into_iter().for_each(Shadow::give_back);
        let spares: Vec<usize> = super::SPARE.with(|spare| spare.borrow().0.iter().map(|block| block.address).collect());
        assert_eq!(spares, addresses[..super::SPARE_BLOCKS], "a thread keeps its first four blocks given back");
        assert!(pooled(addresses[super::SPARE_BLOCKS]), "the fifth goes to the pool");
        // Neither a spare nor a pooled block of another size class is lent.
        let mut large = Shadow::allocate(LENT).expect("a block");
        assert_eq!(large.length(), LENT);
        assert!(!addresses.contains(&large.address()));
        assert_eq!(fill(&mut large, &[1; LENT + 1]), LENT);
        assert_eq!(contents(&large), vec![1; LENT]);
        large.give_back();
    })
    .join()
    .expect("the thread's checks");
}

/// Whether the block at `address` waits in the pool.
fn pooled(address: usize) -> bool {
    super::POOL.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|block| block.address == address)
}

/// Whether the block at `address` waits among the abandoned.
fn abandoned(address: usize) -> bool {
    super::ABANDONED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|block| block.address == address)
}

#[test]
fn a_thread_gives_its_spare_blocks_to_the_pool_when_it_ends() {
    let address = std::thread::spawn(|| {
        let shadow = Shadow::allocate(LENGTH).expect("a small block");
        let address = shadow.address();
        shadow.give_back();
        assert!(!pooled(address), "a block given back first stays the thread's spare");
        address
    })
    .join()
    .expect("the thread's checks");
    assert!(pooled(address));
}

#[test]
fn abandoned_blocks_go_back_to_the_pool_oldest_first_once_more_than_64_mib_wait_behind_them() {
    // Size classes no other test lends; each block is dropped while lent.
    const THIRD: usize = 32 << 20;
    const LARGE: usize = 128 << 20;
    let _abandoning = ABANDONING.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let drop_lent = |length: usize| {
        let shadow = Shadow::allocate(length).expect("a block");
        let address = shadow.address();
        drop(shadow);
        address
    };
    let first = drop_lent(THIRD);
    let second = drop_lent(THIRD);
    assert!(abandoned(first) && abandoned(second), "64 MiB wait, and no more than 64 MiB goes back");
    let third = drop_lent(THIRD);
    assert!(pooled(first) && !abandoned(first), "the oldest goes back once 96 MiB wait");
    assert!(abandoned(second) && abandoned(third), "and no more than takes the bytes waiting down to 64 MiB");
    let large = drop_lent(LARGE);
    assert!(pooled(second) && pooled(third), "the 64 MiB before a 128 MiB block go back");
    assert!(abandoned(large), "the newest block waits, whatever its size");
}
