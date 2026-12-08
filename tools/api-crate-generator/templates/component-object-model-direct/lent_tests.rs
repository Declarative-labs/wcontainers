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

/// The C side's bytes as an implementation is lent them, over the block at `address`.
fn checked_at(address: usize) -> crate::pointers::CheckedBytes {
    #[expect(unsafe_code, reason = "the test's own block, standing for the C side's output bytes")]
    // SAFETY: `block` gave up the block, which is never freed, so it is readable and writable for life.
    unsafe { crate::pointers::writable_at(core::ptr::with_exposed_provenance_mut::<u8>(address), LENGTH) }.expect("not null")
}

mod checked_conformance {
    wcontainers_volatile_bytes_conformance::tests!(super::checked_at(super::block()));
}

/// write_bytes writes exactly the bytes given at the pointer, nothing before or past them, and refuses null.
#[test]
fn write_bytes_writes_exactly_its_bytes() {
    const UNTOUCHED: u8 = 0xee;
    let mut buffer = [UNTOUCHED; 5];
    let given = [1_u8, 2, 3, 4];
    #[expect(unsafe_code, reason = "the test's own buffer, standing for the C side's output bytes")]
    // SAFETY: `buffer` holds five bytes, live and ours for the call, of which four are asked.
    let written = unsafe { crate::pointers::write_bytes(buffer.as_mut_ptr(), &given) };
    assert!(written, "a pointer that is not null is written");
    assert_eq!(buffer, [1, 2, 3, 4, UNTOUCHED], "the four bytes given at the start, the byte past them untouched");
    #[expect(unsafe_code, reason = "a null pointer standing for the C side's missing output, which write_bytes refuses before it makes a view")]
    // SAFETY: write_bytes refuses null before any write.
    let refused = unsafe { crate::pointers::write_bytes(core::ptr::null_mut(), &given) };
    assert!(!refused, "a null pointer is refused");
}

/// An implementation lent the C side's bytes may ask past their end, which the trait forbids: only the bytes inside
/// are read or written. The block is one byte longer than the view, so a write one past the end shows in it.
#[test]
fn the_c_side_s_bytes_lent_to_an_implementation_reach_only_the_bytes_inside() {
    let address = Box::into_raw(vec![FILL; LENGTH + 1].into_boxed_slice()).cast::<u8>().expose_provenance();
    let mut bytes = checked_at(address);
    let whole = lent_keeping_length(address, LENGTH + 1);
    let end = LENGTH as u64;
    assert_eq!(bytes.len(), end);
    let mut into = [0x11_u8; 4];
    bytes.read_at(end - 2, &mut into);
    assert_eq!(into, [FILL, FILL, 0x11, 0x11], "the two bytes inside, and nothing past them");
    for offset in [end, end + 1, u64::MAX] {
        let mut into = [0x11_u8; 4];
        bytes.read_at(offset, &mut into);
        assert_eq!(into, [0x11; 4], "offset {offset}");
    }
    assert_eq!(bytes.read_array_at::<4>(end - 2), [u8::MIN; 4], "an array that does not fit reads nothing");
    assert_eq!(bytes.read_array_at::<2>(end - 2), [FILL; 2]);
    bytes.write_at(end - 1, &[1, 2, 3]);
    bytes.write_array_at(end - 1, [4, 5]);
    bytes.write_at(end, &[6]);
    bytes.write_at(u64::MAX, &[6]);
    bytes.write_array_at(u64::MAX, [6]);
    let mut source = checked_at(block());
    source.write(&[7; LENGTH]);
    bytes.copy_from(end - 1, &source, 0, 4);
    assert_eq!(bytes.read_array_at::<1>(end - 1), [7], "a copy past the end copies the byte inside");
    bytes.copy_from(0, &source, end - 1, 4);
    bytes.copy_from(end, &source, 0, 4);
    bytes.copy_from(0, &source, u64::MAX, 4);
    let mut expected = vec![FILL; LENGTH + 1];
    expected[0] = 7;
    expected[LENGTH - 1] = 7;
    let mut seen = vec![u8::MIN; LENGTH + 1];
    whole.read(&mut seen);
    assert_eq!(seen, expected, "the byte past the view was never written");
}

/// A text the C side passes is read up to its first zero unit, without it, for units of one byte and of two, within the
/// glue's own most (MOST_TEXT_UNITS, 2^16 units); with no zero unit within the most it is refused.
#[test]
fn a_text_is_read_to_its_zero_unit_within_the_most() {
    let read = |bytes: &[u8], unit: usize, most: usize| {
        #[expect(unsafe_code, reason = "the test's own block of bytes, each text with a zero unit inside it")]
        // SAFETY: every unit up to and including the first zero unit lies inside `bytes`, live for the call; a call with
        // fewer units than that reads no further than its most.
        unsafe {
            crate::pointers::read_text(bytes.as_ptr(), unit, most)
        }
    };
    let narrow = [b'a', b'b', b'c', 0, b'd'];
    let wide = [1, 0, 2, 0, 0, 0, 3, 0];
    assert_eq!(read(&narrow, 1, crate::pointers::MOST_TEXT_UNITS), Some(b"abc".to_vec()));
    assert_eq!(read(&wide, 2, crate::pointers::MOST_TEXT_UNITS), Some(vec![1, 0, 2, 0]));
    assert_eq!(read(&narrow, 1, 3), None, "no zero unit within three units");
    assert_eq!(read(&narrow, 1, 4), Some(b"abc".to_vec()), "the zero unit is the fourth");
}

/// Lent memory of `length` bytes over the block at `address`.
fn lent_keeping_length(address: usize, length: usize) -> ForeignLent {
    #[expect(unsafe_code, reason = "the test's own block, standing for memory the system lends")]
    // SAFETY: the caller's block was given up and is never freed, so its `length` bytes are readable and writable.
    unsafe {
        ForeignLent::new(address, length, Vec::new())
    }
}

/// Copies the bytes in from `bytes`, as many as both hold, as the C side writes them, and returns how many: the
/// shadow's view is cut to first, which `write_at` requires.
fn fill(shadow: &mut Shadow, bytes: &[u8]) -> usize {
    let count = bytes.len().min(shadow.length());
    let (block, _) = shadow.0.as_mut().expect("a shadow lent");
    block.view.write_at(u64::MIN, &bytes[..count]);
    count
}

/// Returns a copy of the bytes lent, as the C side reads them.
fn contents(shadow: &Shadow) -> Vec<u8> {
    let mut bytes = vec![u8::MIN; shadow.length()];
    let (block, _) = shadow.0.as_ref().expect("a shadow lent");
    block.view.read_at(u64::MIN, &mut bytes);
    bytes
}

/// Returns every byte of the view, read from the start.
fn all(bytes: &impl VolatileBytes) -> Vec<u8> {
    assert_eq!(bytes.len(), LENGTH as u64, "every view here is the block's length, which `read` requires");
    let mut into = vec![u8::MIN; LENGTH];
    bytes.read(&mut into);
    into
}

#[test]
fn a_clone_held_through_a_revoke_keeps_the_length_and_the_bytes_as_they_were() {
    let address = block();
    let glue = lent_at(address);
    let mut caller = glue.clone();
    let mut other = glue.clone();
    caller.write_at(10, &[1, 2, 3]);
    glue.revoke(GlueKey::OWN);
    let mut expected = vec![FILL; LENGTH];
    expected[10..13].copy_from_slice(&[1, 2, 3]);
    assert_eq!(caller.len(), LENGTH as u64);
    assert_eq!(all(&caller), expected);
    // A write after the revoke reaches the copy, which every clone sees, and never the system's memory.
    caller.write_at(0, &[7; 4]);
    assert_eq!(other.read_array_at::<4>(0), [7; 4]);
    assert_eq!(all(&lent_at(address)), expected);
    // A second revoke, of another clone, keeps the copy.
    caller.clone().revoke(GlueKey::OWN);
    assert_eq!(caller.read_array_at::<4>(0), [7; 4]);
    // Past the end, which the trait's requirement forbids and an implementation may still ask: only the byte inside.
    other.write_at(LENGTH as u64 - 1, &[9, 9]);
    assert_eq!(caller.read_array_at::<1>(LENGTH as u64 - 1), [9]);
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

/// The trait requires every read and write to lie inside; the implementation the glue lends this view to is not
/// trusted to keep that, so a call past the end touches only the bytes inside, and none past them.
#[test]
fn reads_and_writes_past_the_end_reach_only_the_bytes_inside() {
    for revoked in [false, true] {
        let mut bytes = lent_at(block());
        let held = bytes.clone();
        if revoked {
            bytes.clone().revoke(GlueKey::OWN);
        }
        let end = LENGTH as u64;
        assert_eq!(bytes.read_array_at::<4>(end - 4), [FILL; 4], "revoked {revoked}");
        // An array that does not fit reads nothing and gives zeros.
        assert_eq!(bytes.read_array_at::<4>(end - 3), [u8::MIN; 4], "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<0>(end), [], "revoked {revoked}");
        assert_eq!(bytes.read_array_at::<1>(end), [u8::MIN], "revoked {revoked}");
        let mut into = [u8::MIN; 8];
        bytes.read_at(end - 3, &mut into);
        assert_eq!(into, [FILL, FILL, FILL, 0, 0, 0, 0, 0], "revoked {revoked}");
        for offset in [end, end + 1, u64::MAX] {
            let mut into = [0x11_u8; 8];
            bytes.read_at(offset, &mut into);
            assert_eq!(into, [0x11; 8], "revoked {revoked}, offset {offset}");
        }
        // A write that does not fit writes nothing.
        bytes.write_array_at(end - 1, [1, 2]);
        assert_eq!(held.read_array_at::<2>(end - 2), [FILL; 2], "revoked {revoked}");
        bytes.write_array_at(u64::MAX, [1]);
        bytes.write_array_at(end - 2, [1, 2]);
        assert_eq!(held.read_array_at::<2>(end - 2), [1, 2], "revoked {revoked}");
        bytes.write_at(end - 1, &[3, 4, 5]);
        bytes.write_at(end, &[6]);
        bytes.write_at(end + 1, &[6]);
        bytes.write_at(u64::MAX, &[6]);
        assert_eq!(held.read_array_at::<2>(end - 2), [1, 3], "revoked {revoked}");
        let mut expected = vec![FILL; LENGTH];
        expected[LENGTH - 2..].copy_from_slice(&[1, 3]);
        assert_eq!(all(&held), expected, "revoked {revoked}: nothing else written");
    }
}

#[test]
fn copy_from_moves_as_many_as_both_views_hold() {
    let source = lent_at(block());
    let mut source_writer = source.clone();
    let end = LENGTH as u64;
    source_writer.write_at(0, &[1, 2, 3, 4, 5, 6, 7, 8]);
    source_writer.write_at(end - 3, &[9, 10, 11]);
    let mut target = lent_at(block());
    // Past the end, which the trait forbids and an implementation may still ask: cut by the target's room, then by
    // the source's.
    target.copy_from(end - 2, &source, 0, 5);
    assert_eq!(target.read_array_at::<3>(end - 3), [FILL, 1, 2]);
    target.copy_from(0, &source, end - 3, 5);
    assert_eq!(target.read_array_at::<4>(0), [9, 10, 11, FILL]);
    target.copy_from(4, &source, 2, 3);
    assert_eq!(target.read_array_at::<5>(3), [FILL, 3, 4, 5, FILL]);
    let before = all(&target);
    target.copy_from(end + 1, &source, 0, 5);
    target.copy_from(0, &source, end + 1, 5);
    target.copy_from(u64::MAX, &source, 0, 5);
    target.copy_from(0, &source, u64::MAX, 5);
    assert_eq!(all(&target), before, "an offset past the end copies nothing");
    // Between clones of one block, overlapping: as if every byte were read before any is written.
    let mut same = source.clone();
    same.copy_from(2, &source, 0, 4);
    assert_eq!(source.read_array_at::<8>(0), [1, 2, 1, 2, 3, 4, 7, 8]);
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
    // Fewer bytes than its size class, so that the block is cut for this lending and must be whole again once abandoned.
    let again = Shadow::allocate(LENGTH - 1).expect("a small block");
    assert_eq!(again.address(), address, "a block given back at Unmap comes back from the pool");
    assert_eq!(again.length(), LENGTH - 1);
    drop(again);
    assert!(abandoned(address) && !pooled(address), "a block dropped while lent waits among the abandoned, whole, out of the pool");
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
    writer.write_at(0, &[1, 2, 3]);
    shadow.fill_from(&source);
    let mut expected = vec![FILL; LENGTH - 1];
    expected[..3].copy_from_slice(&[1, 2, 3]);
    assert_eq!(contents(&shadow), expected.clone());
    // A target of other bytes than the shadow's, so that every byte the write leaves out shows.
    let mut target = lent_at(block());
    target.write(&[u8::MIN; LENGTH]);
    shadow.empty_into(&mut target);
    expected.push(u8::MIN);
    assert_eq!(all(&target), expected);
    shadow.clear();
    assert_eq!(contents(&shadow), vec![u8::MIN; LENGTH - 1]);
    shadow.give_back();
}

/// What an earlier lending left in a block: a byte no read or clear of a later lending may show.
const EARLIER: u8 = 0xee;

/// An implementation's view as a lying one may give it: its length, and a read that writes only `wrote` bytes of
/// `value` into the buffer it is given, whatever the trait promises.
struct ShortRead {
    length: u64,
    wrote: usize,
    value: u8,
}

impl VolatileBytes for ShortRead {
    fn len(&self) -> u64 {
        self.length
    }

    fn read_array_at<const COUNT: usize>(&self, _offset: u64) -> [u8; COUNT] {
        [u8::MIN; COUNT]
    }

    fn read_at(&self, _offset: u64, into: &mut [u8]) {
        let wrote = self.wrote.min(into.len());
        into[..wrote].fill(self.value);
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
    // A read that fills only part of the buffer: the bytes it gave, then zeros.
    shadow.fill_from(&ShortRead { length: LENT as u64, wrote: GIVEN, value: 0x11 });
    let mut expected = vec![u8::MIN; LENT];
    expected[..GIVEN].fill(0x11);
    assert_eq!(contents(&shadow), expected);
    // A whole read: every byte it left in our buffer, and none of the earlier lending.
    assert_eq!(fill(&mut shadow, &[EARLIER; LENT]), LENT);
    shadow.fill_from(&ShortRead { length: LENT as u64, wrote: LENT, value: 0x22 });
    assert_eq!(contents(&shadow), vec![0x22; LENT]);
    // A read that gives nothing: zeros.
    assert_eq!(fill(&mut shadow, &[EARLIER; LENT]), LENT);
    shadow.fill_from(&ShortRead { length: LENT as u64, wrote: 0, value: 0x33 });
    assert_eq!(contents(&shadow), vec![u8::MIN; LENT]);
    shadow.give_back();
}

#[test]
fn a_clear_zeroes_every_byte_lent_and_no_byte_past_them() {
    // A length past one page and not a whole number of them, in a block of 16 KiB.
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
    // Size classes no other test lends (the pool is shared by the tests running at once: a block of a class another test
    // lends could leave the pool before it is looked for).
    const LENT: usize = 100_000;
    const SMALL: usize = 1024;
    std::thread::spawn(|| {
        // Five small blocks given back: four stay the thread's spares, the fifth goes to the pool.
        let small: Vec<Shadow> = (0..5).map(|_| Shadow::allocate(SMALL).expect("a small block")).collect();
        let addresses: Vec<usize> = small.iter().map(Shadow::address).collect();
        small.into_iter().for_each(Shadow::give_back);
        let spares: Vec<(usize, u64)> = super::SPARE.with(|spare| spare.borrow().0.iter().map(|block| (block.address, block.view.len())).collect());
        let whole: Vec<(usize, u64)> = addresses[..super::SPARE_BLOCKS].iter().map(|address| (*address, SMALL as u64)).collect();
        assert_eq!(spares, whole, "a thread keeps its first four blocks given back, each whole");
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

/// Whether the block at `address` waits in the pool, whole: its view the length of its size class again, every byte cut
/// off for a lending taken back in.
fn pooled(address: usize) -> bool {
    super::POOL.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|block| block.address == address && whole(block))
}

/// Whether the block at `address` waits among the abandoned, whole (as `pooled`).
fn abandoned(address: usize) -> bool {
    super::ABANDONED.lock().unwrap_or_else(std::sync::PoisonError::into_inner).iter().any(|block| block.address == address && whole(block))
}

/// Whether a block's view is its whole size class.
fn whole(block: &super::PoolBlock) -> bool {
    usize::try_from(block.view.len()) == Ok(block.class)
}

#[test]
fn a_thread_gives_its_spare_blocks_to_the_pool_when_it_ends() {
    // A size class no other test lends, so that no other test takes the block from the pool before it is looked for.
    const LENT: usize = 2048;
    let address = std::thread::spawn(|| {
        let shadow = Shadow::allocate(LENT).expect("a small block");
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
