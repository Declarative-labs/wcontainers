//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! Memory lent across a call pair such as Map and Unmap, in both directions.
//!
//! `ForeignLent` is the system's memory, which the calling glue receives from Map: it holds the objects the memory
//! depends on, so it cannot die while any clone lives, and the calling glue revokes it before the system's Unmap. A
//! revoke waits only for a copy under way, never for code of either side: only memcpy runs under the view's lock. Once
//! revoked, the view keeps its length and stands for memory of nobody's: a read gives zeros and a write goes nowhere,
//! so that the owner's `VolatileBytes` promises (a length that never changes) still hold for a clone kept past the
//! Unmap. Every request is cut to the bytes that lie inside (`BoundedBytes`), so that no request of the program's
//! reaches past the memory lent.
//!
//! `Shadow` is memory of ours the serving glue lends the C side from Map to Unmap, from a pool Rust's allocator never
//! gets back: the C side writes it at any moment, also after its Unmap, and only ever through its address. Blocks
//! come in size classes, powers of two, so that a pool reused by lengths a program chooses stays bounded. A block goes
//! back to the pool only through an Unmap (`give_back`); one whose object died while mapped is never lent again, so
//! that a program writing it after the release cannot reach a later mapping.

use std::sync::{Arc, Mutex, PoisonError, RwLock};

use vstd::prelude::Ghost;
use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};

use crate::bounded::{BoundedBytes, inside};
use crate::key::GlueKey;

/// The smallest block of the pool.
#[cfg(not(feature = "exact-shadow"))]
const SMALLEST: usize = 64;

/// The system's lent memory, shared by its clones; reached only through `VolatileBytes`, and nobody's once revoked.
#[derive(Clone)]
pub struct ForeignLent(Arc<ForeignBlock>);

struct ForeignBlock {
    view: RwLock<Option<BoundedBytes<PointerBytes>>>,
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
            let config = unsafe { PointerAndLength::new(pointer, length, Ghost::assume_new()) };
            let view = BoundedBytes::new(PointerBytes::new(
                config,
                Ghost::assume_new(),
                &mut MemoryWriter::new(),
            ));
            ForeignLent(Arc::new(ForeignBlock {
                view: RwLock::new(Some(view)),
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
        body: impl FnOnce(&BoundedBytes<PointerBytes>) -> R,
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
        body: impl FnOnce(&mut BoundedBytes<PointerBytes>) -> R,
    ) -> R {
        self.0
            .view
            .write()
            .unwrap_or_else(PoisonError::into_inner)
            .as_mut()
            .map_or_else(revoked, body)
    }
}

/// Returns a buffer of `length` zero bytes, or none when the allocator cannot give it.
fn buffer(length: usize) -> Option<Vec<u8>> {
    let mut bytes = Vec::new();
    bytes.try_reserve_exact(length).ok()?;
    bytes.resize(length, 0_u8);
    Some(bytes)
}

/// The length is the one lent, also after a revoke; a revoked view reads zeros. A request past the end moves only the
/// bytes inside, as `BoundedBytes` says.
impl VolatileBytes for ForeignLent {
    type MemoryWriter = MemoryWriter;

    fn len(&self) -> u64 {
        self.0.length as u64
    }

    fn read_array_at<const LENGTH: usize>(
        &self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
    ) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        self.read_at(memory_writer, offset, &mut bytes);
        bytes
    }

    fn read_at(&self, memory_writer: &mut MemoryWriter, offset: u64, into: &mut [u8]) {
        let read = self.with_view(
            || false,
            |view| {
                view.read_at(memory_writer, offset, &mut *into);
                true
            },
        );
        if !read {
            let count = inside(self.len(), offset, into.len());
            into[..count].fill(u8::MIN);
        }
    }
}

/// A revoked view takes a write and keeps none of it.
impl VolatileBytesMut for ForeignLent {
    fn write_array_at<const LENGTH: usize>(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        bytes: [u8; LENGTH],
    ) {
        self.write_at(memory_writer, offset, &bytes);
    }

    fn write_at(&mut self, memory_writer: &mut MemoryWriter, offset: u64, bytes: &[u8]) {
        self.with_view_mut(|| (), |view| view.write_at(memory_writer, offset, bytes));
    }

    /// Reads into a buffer of ours, then writes it, so that no view's lock is held while another's is taken: a clone
    /// shares its view.
    fn copy_from(
        &mut self,
        memory_writer: &mut MemoryWriter,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) {
        let mut moved = vec![u8::MIN; inside(source.len(), source_offset, length)];
        source.read_at(memory_writer, source_offset, &mut moved);
        self.write_at(memory_writer, offset, &moved);
    }
}

/// Memory of ours lent to the C side from Map to Unmap.
pub struct Shadow {
    block: Option<PoolBlock>,
    /// The length lent to the C side.
    length: usize,
    /// How many of its first bytes stand for the implementation's bytes: the shorter of the length lent and the one
    /// length the implementation answered, so that no read or write of them reaches past the implementation's end.
    implementation: usize,
}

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
    /// Returns memory of `length` bytes, from the pool or new, standing for the implementation's bytes of
    /// `implementation_length` (the one length it answered); what it holds at first is unspecified. None when the
    /// allocator cannot give it.
    pub fn allocate(length: usize, implementation_length: u64) -> Option<Shadow> {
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
                let config = unsafe { PointerAndLength::new(block, class, Ghost::assume_new()) };
                PoolBlock {
                    view: PointerBytes::new(config, Ghost::assume_new(), &mut MemoryWriter::new()),
                    address: block.expose_provenance(),
                    class,
                }
            }
        };
        Some(Shadow {
            block: Some(block),
            length,
            implementation: inside(implementation_length, 0, length),
        })
    }

    /// Returns the address of the first byte, its provenance exposed for C to use.
    pub fn address(&self) -> usize {
        self.block.as_ref().map_or(0, |block| block.address)
    }

    /// Copies the implementation's bytes in by `source`'s one `read` with `memory_writer`, of as many bytes as both
    /// hold: no more than the one length the implementation answered, so the read's requirement holds.
    pub fn fill_from<Writer>(
        &mut self,
        source: &impl VolatileBytes<MemoryWriter = Writer>,
        memory_writer: &mut Writer,
    ) {
        let Some(mut bytes) = buffer(self.implementation) else {
            return;
        };
        source.read(memory_writer, &mut bytes);
        self.fill(&bytes);
    }

    /// Copies the bytes the C side left out to `target` by its one `write` with `memory_writer`, from a copy of ours: as
    /// many as both hold, no more than the one length the implementation answered, so the write's requirement holds.
    pub fn empty_into<Writer>(
        &self,
        target: &mut impl VolatileBytesMut<MemoryWriter = Writer>,
        memory_writer: &mut Writer,
    ) {
        let Some(bytes) = self.contents() else { return };
        target.write(memory_writer, &bytes[..self.implementation]);
    }

    /// Writes zeros over the bytes lent, so that memory whose contents the API leaves undefined (a discarding Map)
    /// shows nothing of an earlier lending, with no read of the implementation's bytes.
    pub fn clear(&mut self) {
        const ZEROS: [u8; 4096] = [0; 4096];
        let Some(block) = self.block.as_mut() else {
            return;
        };
        let end = self.length as u64;
        // One run from every multiple of 4096 below the length lent, each inside it (no longer than the block's view).
        for at in (0..end).step_by(ZEROS.len()) {
            let run = inside(end, at, ZEROS.len());
            block
                .view
                .write_at(&mut MemoryWriter::new(), at, &ZEROS[..run]);
        }
    }

    /// Copies the bytes in from `bytes`, as many as both hold, and returns how many.
    pub fn fill(&mut self, bytes: &[u8]) -> usize {
        let count = inside(self.length as u64, 0, bytes.len());
        let Some(block) = self.block.as_mut() else {
            return 0;
        };
        // The count lies inside the length lent, which is no longer than the block's view.
        block.view.write(&mut MemoryWriter::new(), &bytes[..count]);
        count
    }

    /// Returns a copy of the bytes the C side left, or none when the allocator cannot give it (none either once the
    /// block is gone, which only `give_back` and `Drop` take).
    pub fn contents(&self) -> Option<Vec<u8>> {
        let block = self.block.as_ref()?;
        let mut bytes = buffer(self.length)?;
        // The length lent is no longer than the block's view.
        block.view.read(&mut MemoryWriter::new(), &mut bytes);
        Some(bytes)
    }
}

impl Shadow {
    /// Gives the block back to the pool, at the Unmap that ends the lending.
    pub fn give_back(mut self) {
        let mut held = self.block.take();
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
        let Some(block) = self.block.take() else {
            return;
        };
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
