//! Memory lent across a call pair such as Map and Unmap, in both directions.
//!
//! `ForeignLent` is the system's memory, which the calling glue receives from Map: it holds the objects the memory
//! depends on, so it cannot die while any clone lives, and the calling glue revokes it before the system's Unmap. A
//! view's length never changes (the owner's `VolatileBytes` promises it), so a revoke cannot empty a view a caller
//! still holds: when a clone besides the glue's own lives, the revoke keeps a copy of the bytes as they are just before
//! the system's Unmap, and every later read and write of any clone reaches that copy, never the system's memory. A
//! revoke waits only for a copy under way; no code of either side runs under the lock.
//!
//! `Shadow` is memory of ours the serving glue lends the C side from Map to Unmap, from a pool Rust's allocator never
//! gets back: the C side writes it at any moment, also after its Unmap, and only ever through its address. Blocks
//! come in size classes, powers of two, so that a pool reused by lengths a program chooses stays bounded. A block goes
//! back to the pool only through an Unmap (`give_back`); one whose object died while mapped is never lent again, so
//! that a program writing it after the release cannot reach a later mapping. The implementation's bytes are copied in
//! at Map and out at Unmap through one buffer of ours each, by one `read` and one `write` of the implementation's
//! own view: the two views are of different types, so the owner's `copy_from`, which copies between views of one
//! type, cannot join them.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

use wcontainers_volatile_bytes::{SharedVolatileBytesMut, VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};

use crate::key::GlueKey;
use crate::pointers::fitting;

/// The smallest block of the pool.
const SMALLEST: usize = 64;

/// The system's lent memory, shared by its clones; reached only through `VolatileBytesMut`, and a copy of ours once
/// revoked.
#[derive(Clone)]
pub struct ForeignLent(Arc<ForeignBlock>);

struct ForeignBlock {
    view: RwLock<View>,
    length: usize,
    /// The objects the memory belongs to, released when the last clone drops, under no lock.
    #[expect(dead_code, reason = "held only to keep the objects alive")]
    keep: Vec<Box<dyn Send + Sync>>,
}

/// What a `ForeignLent`'s bytes are: the system's memory until the revoke, then the copy the revoke kept.
enum View {
    Lent(PointerBytes),
    Kept(Vec<u8>),
}

impl ForeignLent {
    /// Returns a view of memory the system lends until its Unmap, kept alive by `keep`; the calling glue runs
    /// `revoke` before that Unmap.
    ///
    /// # Safety
    /// As `PointerAndLength::new`, for `length` bytes at `address`, for as long as the objects in `keep` live and
    /// `revoke` has not been called.
    #[expect(unsafe_code, reason = "memory the system lends us")]
    pub unsafe fn new(address: usize, length: usize, keep: Vec<Box<dyn Send + Sync>>) -> ForeignLent {
        #[deny(unsafe_code)]
        let body = move || {
            let pointer = core::ptr::with_exposed_provenance_mut::<u8>(address);
            #[expect(unsafe_code, reason = "memory the system lends us")]
            // SAFETY: the caller's promise; `keep` goes into the block, so the objects live as long as any clone.
            let config = unsafe { PointerAndLength::new(pointer, length) };
            ForeignLent(Arc::new(ForeignBlock { view: RwLock::new(View::Lent(PointerBytes::new(config))), length, keep }))
        };
        body()
    }

    /// Ends every clone's view of the system's memory, waiting only for a copy under way, and gives up this one. When
    /// another clone lives, its bytes from then on are a copy of the memory as it is now (the copy's buffer comes from
    /// Rust's allocator, which ends the process when it cannot give it, as any `Vec` does); when none does, nothing
    /// outlives the revoke and nothing is copied.
    pub fn revoke(self, _key: GlueKey) {
        let Err(shared) = Arc::try_unwrap(self.0) else { return };
        let mut view = shared.view.write().unwrap_or_else(PoisonError::into_inner);
        let View::Lent(lent) = &*view else { return };
        // Exactly the view's length, which `read_at` requires.
        let mut kept = vec![u8::MIN; shared.length];
        lent.read_at(u64::MIN, &mut kept);
        *view = View::Kept(kept);
    }

    /// Runs `body` on the bytes under the read lock: only copies run there.
    fn reading<R>(&self, body: impl FnOnce(&View) -> R) -> R {
        body(&self.0.view.read().unwrap_or_else(PoisonError::into_inner))
    }

    /// Runs `body` on the bytes under the write lock: only copies run there.
    fn writing<R>(&self, body: impl FnOnce(&mut View) -> R) -> R {
        body(&mut self.0.view.write().unwrap_or_else(PoisonError::into_inner))
    }
}

/// Returns the bytes from `offset` of `bytes` that `count` bytes take, which the caller has cut to `fitting` first.
fn kept_range(bytes: &[u8], offset: u64, count: usize) -> Option<core::ops::Range<usize>> {
    let start = usize::try_from(offset).ok()?;
    let range = start..start.checked_add(count)?;
    bytes.get(range.clone()).map(|_| range)
}

/// Returns a buffer of `length` zero bytes, or none when the allocator cannot give it.
fn buffer(length: usize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length).ok()?;
    bytes.resize(length, 0_u8);
    Some(bytes)
}

/// The trait requires every offset and length to lie inside; a caller that asks past the end anyway (the glue does
/// not trust the implementation that holds this view) gets the bytes that lie inside and nothing past them.
impl VolatileBytes for ForeignLent {
    fn len(&self) -> u64 {
        self.0.length as u64
    }

    /// Reads nothing, and gives zeros, when any byte would lie past the end.
    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        if fitting(VolatileBytes::len(self), offset, LENGTH) == Some(LENGTH) {
            self.read_at(offset, &mut bytes);
        }
        bytes
    }

    /// Reads the bytes that lie inside, into the start of `into`; the rest of `into` is left as it was.
    fn read_at(&self, offset: u64, into: &mut [u8]) {
        let Some(count) = fitting(VolatileBytes::len(self), offset, into.len()) else { return };
        let into = &mut into[..count];
        self.reading(|view| match view {
            View::Lent(lent) => lent.read_at(offset, into),
            View::Kept(bytes) => {
                if let Some(range) = kept_range(bytes, offset, count) {
                    into.copy_from_slice(&bytes[range]);
                }
            }
        });
    }
}

impl VolatileBytesMut for ForeignLent {
    /// Writes nothing when any byte would lie past the end.
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        if fitting(VolatileBytes::len(self), offset, LENGTH) == Some(LENGTH) {
            self.write_at(offset, &bytes);
        }
    }

    /// Writes the start of `bytes` that lies inside.
    fn write_at(&mut self, offset: u64, bytes: &[u8]) {
        let Some(count) = fitting(VolatileBytes::len(self), offset, bytes.len()) else { return };
        let bytes = &bytes[..count];
        self.writing(|view| match view {
            View::Lent(lent) => lent.write_at(offset, bytes),
            View::Kept(kept) => {
                if let Some(range) = kept_range(kept, offset, count) {
                    kept[range].copy_from_slice(bytes);
                }
            }
        });
    }

    /// Copies the source's bytes into a buffer of ours under its lock, then into this view under this view's: the two
    /// may be clones of one block, so no lock is taken while the other is held. Copies as many as lie inside both.
    fn copy_from(&mut self, offset: u64, source: &ForeignLent, source_offset: u64, length: usize) {
        let Some(room) = fitting(VolatileBytes::len(self), offset, length) else { return };
        let Some(count) = fitting(VolatileBytes::len(source), source_offset, room) else { return };
        let mut bytes = vec![u8::MIN; count];
        source.read_at(source_offset, &mut bytes);
        self.write_at(offset, &bytes);
    }
}

/// Memory of ours lent to the C side from Map to Unmap: its block, whose view is cut to the block's first bytes, as many
/// as lent, and the view of the rest of the block, taken back in when the lending ends (none once it has).
pub struct Shadow(Option<(PoolBlock, PointerBytes)>);

/// A block of ours: its view (the whole block while it waits for a lending), address and size class.
struct PoolBlock {
    view: PointerBytes,
    address: usize,
    class: usize,
}

/// Blocks of ours that no shadow holds now.
static POOL: Mutex<Vec<PoolBlock>> = Mutex::new(Vec::new());

/// Blocks whose object died while they were lent, oldest first: lent again only once this many bytes of later ones
/// wait behind them, so that a program writing one after the release reaches no recent mapping, and the memory held
/// stays bounded.
static ABANDONED: Mutex<std::collections::VecDeque<PoolBlock>> = Mutex::new(std::collections::VecDeque::new());

/// The bytes of abandoned blocks kept back from the pool.
const ABANDONED_BYTES: usize = 64 << 20;

/// How many blocks a thread keeps for itself before giving them to the pool, so that a Map and its Unmap on one thread
/// take no lock for their block.
const SPARE_BLOCKS: usize = 4;

/// A thread's own spare blocks, given to the pool when the thread ends.
struct Spare(Vec<PoolBlock>);

impl Drop for Spare {
    fn drop(&mut self) {
        POOL.lock().unwrap_or_else(PoisonError::into_inner).append(&mut self.0);
    }
}

thread_local! {
    static SPARE: core::cell::RefCell<Spare> = const { core::cell::RefCell::new(Spare(Vec::new())) };
}

impl Shadow {
    /// Returns memory of this many bytes, from the pool or new; what it holds at first is unspecified. None when the
    /// allocator cannot give it.
    pub fn allocate(length: usize) -> Option<Shadow> {
        let class = length.max(SMALLEST).checked_next_power_of_two()?;
        let spare = SPARE
            .try_with(|spare| {
                let mut spare = spare.try_borrow_mut().ok()?;
                let at = spare.0.iter().position(|block| block.class == class)?;
                Some(spare.0.swap_remove(at))
            })
            .ok()
            .flatten();
        let reused = spare.or_else(|| {
            let mut pool = POOL.lock().unwrap_or_else(PoisonError::into_inner);
            pool.iter().position(|block| block.class == class).map(|at| pool.swap_remove(at))
        });
        let mut block = match reused {
            Some(block) => block,
            None => {
                let bytes = buffer(class)?;
                let block = Box::into_raw(bytes.into_boxed_slice()).cast::<u8>();
                #[expect(unsafe_code, reason = "a block of ours whose Box was given up, never to be freed")]
                // SAFETY: `Box::into_raw` gave up the block, so no reference covers it; the pool keeps it for life.
                let config = unsafe { PointerAndLength::new(block, class) };
                PoolBlock { view: PointerBytes::new(config), address: block.expose_provenance(), class }
            }
        };
        // Cut at no more than the block's length: `length` is at most its class, which `split_off` requires. The view
        // keeps the bytes lent and its share; the rest goes back in at the end of the lending (`whole`).
        let rest = block.view.split_off(length as u64);
        Some(Shadow(Some((block, rest))))
    }

    /// Returns the address of the first byte, its provenance exposed for C to use.
    pub fn address(&self) -> usize {
        self.0.as_ref().map_or(0, |(block, _)| block.address)
    }

    /// Returns the length lent.
    pub fn length(&self) -> usize {
        self.0.as_ref().map_or(usize::MIN, |(block, _)| usize::try_from(block.view.len()).unwrap_or(usize::MIN))
    }

    /// Copies the bytes in from `source` by one `read` into a buffer of ours, and the whole buffer in after it: bytes
    /// the source did not give are the buffer's zeros or what the source left in it, never an earlier lending's. The
    /// buffer comes from Rust's allocator, which ends the process when it cannot give it, as any `Vec` does: it is no
    /// longer than the block this shadow already holds.
    ///
    /// The caller made this shadow no longer than the source's `len` (the glue asks it once, at Map), which is the
    /// length check `read` requires; the shadow's own view is exactly `self.length()` bytes long.
    pub fn fill_from(&mut self, source: &impl VolatileBytes) {
        let mut bytes = vec![u8::MIN; self.length()];
        source.read(&mut bytes);
        if let Some((block, _)) = &mut self.0 {
            block.view.write_at(u64::MIN, &bytes);
        }
    }

    /// Copies the bytes the C side left out by one `write` of `target`, from a buffer of ours (from Rust's allocator,
    /// as `fill_from`'s).
    ///
    /// The target is the view `fill_from` was given at Map, whose length never changes, and this shadow is no longer
    /// than it: the length check `write` requires.
    pub fn empty_into(&self, target: &mut impl VolatileBytesMut) {
        let mut bytes = vec![u8::MIN; self.length()];
        if let Some((block, _)) = &self.0 {
            block.view.read_at(u64::MIN, &mut bytes);
        }
        target.write(&bytes);
    }

    /// Writes zeros over the bytes lent, so that memory whose contents the API leaves undefined (a discarding Map)
    /// shows nothing of an earlier lending, with no read of the implementation's bytes.
    ///
    /// One write of zeros of exactly the length lent, which `write` requires: a buffer from Rust's allocator, no longer
    /// than the block this shadow holds, as `fill_from`'s.
    pub fn clear(&mut self) {
        let zeros = vec![0_u8; self.length()];
        if let Some((block, _)) = &mut self.0 {
            block.view.write(&zeros);
        }
    }
}

impl Shadow {
    /// Takes the block's whole view back in, with the share of the rest: the block as it was before the lending.
    fn whole(&mut self) -> Option<PoolBlock> {
        let (mut block, rest) = self.0.take()?;
        block.view.unsplit(rest);
        Some(block)
    }

    /// Gives the block back to the pool whole, at the Unmap that ends the lending.
    pub fn give_back(mut self) {
        let mut held = self.whole();
        let _ = SPARE.try_with(|spare| {
            if let Ok(mut spare) = spare.try_borrow_mut()
                && spare.0.len() < SPARE_BLOCKS
                && let Some(block) = held.take()
            {
                spare.0.push(block);
            }
        });
        if let Some(block) = held {
            POOL.lock().unwrap_or_else(PoisonError::into_inner).push(block);
        }
    }
}

impl Drop for Shadow {
    fn drop(&mut self) {
        let Some(block) = self.whole() else { return };
        let released: Vec<PoolBlock> = {
            let mut abandoned = ABANDONED.lock().unwrap_or_else(PoisonError::into_inner);
            abandoned.push_back(block);
            let mut held: usize = abandoned.iter().map(|block| block.class).sum();
            let mut released = Vec::new();
            while held > ABANDONED_BYTES && abandoned.len() > 1 {
                let Some(oldest) = abandoned.pop_front() else { break };
                held -= oldest.class;
                released.push(oldest);
            }
            released
        };
        POOL.lock().unwrap_or_else(PoisonError::into_inner).extend(released);
    }
}

#[cfg(test)]
#[path = "lent_tests.rs"]
mod tests;
