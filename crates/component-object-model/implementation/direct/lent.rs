//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Memory lent across a call pair such as Map and Unmap, in both directions.
//!
//! `ForeignLent` is the system's memory, which the calling glue receives from Map: it holds the objects the memory
//! depends on, so it cannot die while any clone lives, and the calling glue revokes it before the system's Unmap. A
//! revoke waits only for a copy under way, never for code of either side: only memcpy runs under the view's lock. Once
//! revoked, the view keeps its length and stands for memory of nobody's: a read gives zeros and a write goes nowhere,
//! so that the owner's `VolatileBytes` promises (a length that never changes, every copy as long as both hold) still
//! hold for a clone kept past the Unmap.
//!
//! `Shadow` is memory of ours the serving glue lends the C side from Map to Unmap, from a pool Rust's allocator never
//! gets back: the C side writes it at any moment, also after its Unmap, and only ever through its address. Blocks
//! come in size classes, powers of two, so that a pool reused by lengths a program chooses stays bounded. A block goes
//! back to the pool only through an Unmap (`give_back`); one whose object died while mapped is never lent again, so
//! that a program writing it after the release cannot reach a later mapping.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

use wcontainers_volatile_bytes::{StandaloneVolatileBytes, VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};

use crate::key::GlueKey;

/// The smallest block of the pool.
#[cfg(not(feature = "exact-shadow"))]
const SMALLEST: usize = 64;

/// The system's lent memory, shared by its clones; reached only through `VolatileBytes`, and nobody's once revoked.
#[derive(Clone)]
pub struct ForeignLent(Arc<ForeignBlock>);

struct ForeignBlock {
    view: RwLock<Option<PointerBytes>>,
    length: usize,
    /// The objects the memory belongs to, released when the last clone drops, under no lock.
    #[expect(dead_code, reason = "held only to keep the objects alive")]
    keep: Vec<Box<dyn Send + Sync>>,
}

impl ForeignLent {
    /// Returns a view of memory the system lends until its Unmap, kept alive by `keep`; the calling glue runs
    /// `revoke` before that Unmap.
    ///
    /// # Safety
    /// As `PointerAndLength::new`, for `length` bytes at `address`, for as long as the objects in `keep` live and
    /// `revoke` has not been called.
    #[expect(unsafe_code, reason = "memory the system lends us")]
    pub unsafe fn new(
        address: usize,
        length: usize,
        keep: Vec<Box<dyn Send + Sync>>,
    ) -> ForeignLent {
        #[deny(unsafe_code)]
        let body = move || {
            let pointer = core::ptr::with_exposed_provenance_mut::<u8>(address);
            #[expect(unsafe_code, reason = "memory the system lends us")]
            // SAFETY: the caller's promise; `keep` goes into the block, so the objects live as long as any clone.
            let config = unsafe { PointerAndLength::new(pointer, length) };
            ForeignLent(Arc::new(ForeignBlock {
                view: RwLock::new(Some(PointerBytes::new(config))),
                length,
                keep,
            }))
        };
        body()
    }

    /// Returns the length lent, also after a revoke.
    pub fn length(&self) -> usize {
        self.0.length
    }

    /// Takes the system's memory from the view of every clone, waiting only for a copy under way.
    pub fn revoke(&self, _key: GlueKey) {
        *self.0.view.write().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Runs `body` on the view under the read lock, or `revoked` once revoked: only copies by memcpy run there.
    fn with_view<R>(
        &self,
        revoked: impl FnOnce() -> R,
        body: impl FnOnce(&PointerBytes) -> R,
    ) -> R {
        self.0
            .view
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .as_ref()
            .map_or_else(revoked, body)
    }

    /// Runs `body` on the view under the write lock, or `revoked` once revoked: only copies by memcpy run there.
    fn with_view_mut<R>(
        &mut self,
        revoked: impl FnOnce() -> R,
        body: impl FnOnce(&mut PointerBytes) -> R,
    ) -> R {
        self.0
            .view
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
            .map_or_else(revoked, body)
    }

    /// How many bytes a copy of `buffer` bytes at `offset` moves: the shorter of the buffer and the rest of the view.
    fn copied(&self, offset: u64, buffer: usize) -> usize {
        usize::try_from(offset)
            .ok()
            .and_then(|at| self.0.length.checked_sub(at))
            .map_or(0, |rest| rest.min(buffer))
    }
}

/// Returns a buffer of `length` zero bytes, or none when the allocator cannot give it.
fn buffer(length: usize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length).ok()?;
    bytes.resize(length, 0_u8);
    Some(bytes)
}

/// The length is the one lent, also after a revoke; a revoked view reads zeros.
impl VolatileBytes for ForeignLent {
    fn len(&self) -> u64 {
        self.0.length as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        if self.copied(offset, LENGTH) < LENGTH {
            return None;
        }
        self.with_view(
            || Some([u8::MIN; LENGTH]),
            |view| view.read_array_at(offset),
        )
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        let count = self.copied(offset, into.len());
        let read = self.with_view(|| None, |view| Some(view.read_at(offset, &mut *into)));
        read.unwrap_or_else(|| {
            into[..count].fill(u8::MIN);
            count
        })
    }
}

/// A revoked view takes a write and keeps none of it.
impl VolatileBytesMut for ForeignLent {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let fits = self.copied(offset, LENGTH) == LENGTH;
        self.with_view_mut(|| fits, |view| view.write_array_at(offset, bytes))
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        let count = self.copied(offset, bytes.len());
        self.with_view_mut(|| count, |view| view.write_at(offset, bytes))
    }

    /// Reads into a buffer of ours, then writes it, so that no view's lock is held while another's is taken: a clone
    /// shares its view.
    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
        let mut moved = vec![u8::MIN; source.copied(source_offset, length)];
        source.read_at(source_offset, &mut moved);
        self.write_at(offset, &moved)
    }
}

/// Memory of ours lent to the C side from Map to Unmap.
pub struct Shadow(Option<PoolBlock>, usize);

/// A block of ours: its whole view, address and size class.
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
static ABANDONED: Mutex<std::collections::VecDeque<PoolBlock>> =
    Mutex::new(std::collections::VecDeque::new());

/// The bytes of abandoned blocks kept back from the pool.
const ABANDONED_BYTES: usize = 64 << 20;

/// How many blocks a thread keeps for itself before giving them to the pool, so that a Map and its Unmap on one thread
/// take no lock for their block.
const SPARE_BLOCKS: usize = 4;

/// A thread's own spare blocks, given to the pool when the thread ends.
struct Spare(Vec<PoolBlock>);

impl Drop for Spare {
    fn drop(&mut self) {
        POOL.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .append(&mut self.0);
    }
}

thread_local! {
    static SPARE: core::cell::RefCell<Spare> = const { core::cell::RefCell::new(Spare(Vec::new())) };
}

impl Shadow {
    /// Returns memory of this many bytes, from the pool or new; what it holds at first is unspecified. None when the
    /// allocator cannot give it.
    pub fn allocate(length: usize) -> Option<Shadow> {
        #[cfg(not(feature = "exact-shadow"))]
        let class = length.max(SMALLEST).checked_next_power_of_two()?;
        // Exactly the length lent (at least one byte), so that a touch past it lands outside the block.
        #[cfg(feature = "exact-shadow")]
        let class = length.max(1);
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
            pool.iter()
                .position(|block| block.class == class)
                .map(|at| pool.swap_remove(at))
        });
        let block = match reused {
            Some(block) => block,
            None => {
                let bytes = buffer(class)?;
                let block = Box::into_raw(bytes.into_boxed_slice()).cast::<u8>();
                #[expect(
                    unsafe_code,
                    reason = "a block of ours whose Box was given up, never to be freed"
                )]
                // SAFETY: `Box::into_raw` gave up the block, so no reference covers it; the pool keeps it for life.
                let config = unsafe { PointerAndLength::new(block, class) };
                PoolBlock {
                    view: PointerBytes::new(config),
                    address: block.expose_provenance(),
                    class,
                }
            }
        };
        Some(Shadow(Some(block), length))
    }

    /// Returns the address of the first byte, its provenance exposed for C to use.
    pub fn address(&self) -> usize {
        self.0.as_ref().map_or(0, |block| block.address)
    }

    /// Returns the length lent.
    pub fn length(&self) -> usize {
        self.1
    }

    /// Copies the bytes in from `source`'s one `read` into a buffer of ours the length lent, as many as both hold (a
    /// count past the buffer is the buffer's).
    pub fn fill_from(&mut self, source: &impl VolatileBytes) {
        let Some(mut bytes) = buffer(self.1) else {
            return;
        };
        let read = source.read(&mut bytes).min(bytes.len());
        self.fill(&bytes[..read]);
    }

    /// Copies the bytes the C side left out to `target` by its one `write`, from a copy of ours.
    pub fn empty_into(&self, target: &mut impl VolatileBytesMut) {
        let Some(bytes) = self.contents() else { return };
        let _ = target.write(&bytes);
    }

    /// Writes zeros over the bytes lent, so that memory whose contents the API leaves undefined (a discarding Map)
    /// shows nothing of an earlier lending, with no read of the implementation's bytes.
    pub fn clear(&mut self) {
        const ZEROS: [u8; 4096] = [0; 4096];
        let Some(block) = self.0.as_mut() else { return };
        let mut at = 0_u64;
        let end = self.1 as u64;
        while at < end {
            let written = block
                .view
                .write_at(at, &ZEROS[..within(ZEROS.len(), at, end)]);
            if written == 0 {
                return;
            }
            at += written as u64;
        }
    }

    /// Copies the bytes in from `bytes`, as many as both hold, and returns how many.
    pub fn fill(&mut self, bytes: &[u8]) -> usize {
        let length = self.1 as u64;
        self.0.as_mut().map_or(0, |block| {
            block.view.write(&bytes[..within(bytes.len(), 0, length)])
        })
    }

    /// Returns a copy of the bytes the C side left, or none when the allocator cannot give it.
    pub fn contents(&self) -> Option<Vec<u8>> {
        let mut bytes = buffer(self.1)?;
        let read = self
            .0
            .as_ref()
            .map_or(0, |block| block.view.read(&mut bytes));
        bytes.truncate(read);
        Some(bytes)
    }
}

impl Shadow {
    /// Gives the block back to the pool, at the Unmap that ends the lending.
    pub fn give_back(mut self) {
        let mut held = self.0.take();
        let _ = SPARE.try_with(|spare| {
            if let Ok(mut spare) = spare.try_borrow_mut()
                && spare.0.len() < SPARE_BLOCKS
                && let Some(block) = held.take()
            {
                spare.0.push(block);
            }
        });
        if let Some(block) = held {
            POOL.lock()
                .unwrap_or_else(PoisonError::into_inner)
                .push(block);
        }
    }
}

impl Drop for Shadow {
    fn drop(&mut self) {
        let Some(block) = self.0.take() else { return };
        let released: Vec<PoolBlock> = {
            let mut abandoned = ABANDONED.lock().unwrap_or_else(PoisonError::into_inner);
            abandoned.push_back(block);
            let mut held: usize = abandoned.iter().map(|block| block.class).sum();
            let mut released = Vec::new();
            while held > ABANDONED_BYTES && abandoned.len() > 1 {
                let Some(oldest) = abandoned.pop_front() else {
                    break;
                };
                held -= oldest.class;
                released.push(oldest);
            }
            released
        };
        POOL.lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend(released);
    }
}

#[cfg(test)]
#[path = "lent_tests.rs"]
mod tests;

/// How many of a buffer's `count` bytes fit from `at` to `end`.
fn within(count: usize, at: u64, end: u64) -> usize {
    usize::try_from(end.saturating_sub(at)).map_or(count, |room| count.min(room))
}
