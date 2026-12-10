//! The wasmtime embedding calls that need `unsafe`, on this host: each use of `unsafe` is one marked line.
#![cfg(target_os = "linux")]

use core::ffi::c_void;
use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::os::fd::BorrowedFd;
use std::ptr::NonNull;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rustix::fs::SealFlags;
use rustix::mm::{MapFlags, MprotectFlags, ProtFlags};
use wasm_encoder::{ExportKind, ExportSection, MemorySection};
use wasmtime::{
    AsContextMut, Config, Engine, Instance, LinearMemory, Memory, MemoryCreator, MemoryType, Module,
};
use wcontainers_executor::TrapHandler;
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};
use wcontainers_wasmtime::{Errno, Wasmtime};
use wcontainers_wasmtime_direct_memory_bounds::{
    MemoryGrowth, bytes_inside, emptied, file_holds, fits_host_memory, fits_reservation,
    memory_growth, offsets_inside, own_memory_capacity, reserved_bytes, take_matching, whole_pages,
};

/// This process's wasmtime: host memories from its own mappings, and the trap handler kept for this thread.
#[derive(Clone, Default)]
pub struct DirectWasmtime {
    creator: Arc<HostMemories>,
}

/// The memory creator of the engines configured with it: the host memory `new_memory` names, or one of its own.
///
/// It hands wasmtime the host memory `new_memory` names on the same thread, and makes every other memory the engine
/// asks for, such as a heap of its garbage collector, itself.
#[derive(Default)]
struct HostMemories {
    /// The modules that define and export one memory, by engine and type, compiled once each.
    modules: Mutex<Vec<(Engine, MemoryType, Module)>>,
}

/// The name the module of one memory exports it under.
const MEMORY_EXPORT: &str = "memory";
/// The log2 of WebAssembly's default page size.
///
/// <https://webassembly.github.io/spec/core/exec/runtime.html#memory-instances>
const DEFAULT_PAGE_SIZE_LOG2: u8 = 16;
/// The module of one memory's one memory, the first.
const MEMORY_INDEX: u32 = u32::MIN;
/// Why a store's memory was not made: the engine takes its memories from another value.
const NOT_CONFIGURED: &str = "the engine was not configured with this value's host memories";
/// Why a host memory did not grow: past its length.
const GROWN_PAST_LENGTH: &str = "a host memory grows only inside its length";
/// Why an own memory did not grow: past its maximum.
const GROWN_PAST_MAXIMUM: &str = "a memory grows only up to its maximum";

/// A host memory: its reservation, shared by every store's memory over it and every view of its bytes.
#[derive(Clone)]
pub struct DirectHostMemory(Arc<Reservation>);

/// Addresses this process reserved: `length` bytes, then `guard` bytes that allow nothing, private and reserving no swap.
///
/// A host memory's length is all mapped from files; another memory's is readable and writable as far as it has grown.
struct Reservation {
    /// An `AtomicPtr` only so that the type is `Send` and `Sync` without an `unsafe impl`.
    base: AtomicPtr<u8>,
    length: usize,
    guard: usize,
    /// The bytes mapped, one host page at least, as mmap(2) maps no fewer.
    reserved: usize,
}

/// Bytes of a host memory, which keep its reservation mapped.
pub struct DirectBytes {
    bytes: PointerBytes,
    /// Held, never read: while it lives the reservation stays mapped.
    _keeps: Arc<Reservation>,
}

/// A store's memory over a host memory.
struct StoreMemory {
    reservation: Arc<Reservation>,
    size: usize,
}

/// A memory the engine asked for that is no host memory: anonymous pages opened as it grows.
struct OwnMemory {
    reservation: Reservation,
    size: usize,
    /// The most bytes its type allows.
    maximum: Option<usize>,
}

thread_local! {
    /// The handler of the call in progress on this thread, out of the slot while it is lent.
    static TRAP_HANDLER: Cell<Option<NonNull<dyn TrapHandler + 'static>>> = const { Cell::new(None) };
    /// The host memory `new_memory` is making a store's memory over on this thread.
    static NEXT_HOST_MEMORY: RefCell<Option<Asked>> = const { RefCell::new(None) };
}

/// What `new_memory` asked for: a host memory, the memory's type, and the one creator that may take it.
struct Asked {
    reservation: Arc<Reservation>,
    ty: MemoryType,
    creator: Arc<HostMemories>,
}

/// Puts the handler that was in the slot back when dropped, on a panic too.
struct RestoreHandler(Option<NonNull<dyn TrapHandler + 'static>>);

impl Drop for RestoreHandler {
    fn drop(&mut self) {
        TRAP_HANDLER.with(|slot| slot.set(self.0));
    }
}

/// Empties the slot of the next host memory when dropped, on an error too.
struct ClearNext;

impl Drop for ClearNext {
    fn drop(&mut self) {
        NEXT_HOST_MEMORY.with(|next| next.borrow_mut().take());
    }
}

impl Wasmtime for DirectWasmtime {
    type HostMemory = DirectHostMemory;
    type Bytes = DirectBytes;

    fn with_host_memory(&self, config: &mut Config) {
        config.with_host_memory(self.creator.clone());
    }

    fn new_host_memory(
        &self,
        file: BorrowedFd<'_>,
        length: usize,
        guard: usize,
    ) -> Result<DirectHostMemory, Errno> {
        // mmap(2) refuses a length of no bytes with `EINVAL`.
        let page = rustix::param::page_size() as u64;
        if !whole_pages(length as u64, page) || !whole_pages(guard as u64, page) {
            return Err(Errno::INVAL);
        }
        check_file(file, u64::MIN, length)?;
        let reservation = Reservation::new(length, guard)?;
        reservation.map_over(usize::MIN, length, file, u64::MIN)?;
        Ok(DirectHostMemory(Arc::new(reservation)))
    }

    fn map_file(
        &self,
        memory: &DirectHostMemory,
        addresses: Range<u64>,
        file: BorrowedFd<'_>,
        offset: u64,
    ) -> Result<(), Errno> {
        // mmap(2) refuses a start or offset that is not whole pages, or no bytes, with `EINVAL`, but rounds the end up.
        if !whole_pages(addresses.end, rustix::param::page_size() as u64) {
            return Err(Errno::INVAL);
        }
        let (start, length) = memory.0.range(addresses).ok_or(Errno::INVAL)?;
        check_file(file, offset, length)?;
        memory.0.map_over(start, length, file, offset)
    }

    fn host_memory_bytes(
        &self,
        memory: &DirectHostMemory,
        offsets: Range<u64>,
    ) -> Option<DirectBytes> {
        let bytes = memory.0.bytes(offsets)?;
        Some(DirectBytes {
            bytes,
            _keeps: memory.0.clone(),
        })
    }

    fn new_memory(
        &self,
        mut store: impl AsContextMut,
        ty: MemoryType,
        memory: &DirectHostMemory,
    ) -> wasmtime::Result<Memory> {
        // wasmtime makes a memory of `Memory::new` with an allocator of its own that has no creator, so the memory is
        // the one export of an instance of a module that defines it, which the engine's allocator makes on this thread.
        let module = self.creator.module(store.as_context_mut().engine(), &ty)?;
        let asked = Asked {
            reservation: memory.0.clone(),
            ty,
            creator: self.creator.clone(),
        };
        NEXT_HOST_MEMORY.with(|next| *next.borrow_mut() = Some(asked));
        let _clear = ClearNext;
        let instance = Instance::new(&mut store, &module, &[])?;
        let made = NEXT_HOST_MEMORY.with(|next| emptied(&next.borrow()));
        wasmtime::ensure!(made, NOT_CONFIGURED);
        instance
            .get_memory(&mut store, MEMORY_EXPORT)
            .ok_or_else(|| wasmtime::Error::msg("the module of one memory exports it"))
    }

    fn call_with_trap_handler<Returned>(
        &self,
        handler: &mut dyn TrapHandler,
        call: impl FnOnce() -> Returned,
    ) -> Returned {
        let lent = NonNull::from(handler);
        #[expect(
            unsafe_code,
            reason = "a store's data must be 'static, so the handler's lifetime is erased while the call that holds its borrow runs"
        )]
        // SAFETY: only the lifetime changes. The pointer stays in the slot only until `RestoreHandler` puts the one before
        // back, which happens before this function returns and so before the borrow of `handler` ends; while it is lent
        // it is out of the slot, so no two references to the handler live at once.
        let erased = unsafe {
            std::mem::transmute::<NonNull<dyn TrapHandler + '_>, NonNull<dyn TrapHandler + 'static>>(
                lent,
            )
        };
        let before = TRAP_HANDLER.with(|slot| slot.replace(Some(erased)));
        let _restore = RestoreHandler(before);
        call()
    }

    fn with_trap_handler<Returned>(
        &self,
        answer: impl FnOnce(&mut dyn TrapHandler) -> Returned,
    ) -> Option<Returned> {
        let mut taken = TRAP_HANDLER.with(Cell::take)?;
        let _restore = RestoreHandler(Some(taken));
        #[expect(
            unsafe_code,
            reason = "lends the handler a call in progress on this thread put in the slot"
        )]
        // SAFETY: it was in the slot, so `call_with_trap_handler` is running on this thread and its borrow of the handler
        // lives; it is out of the slot while lent, so this is the only reference to it.
        let handler = unsafe { taken.as_mut() };
        Some(answer(handler))
    }
}

impl HostMemories {
    /// Returns the engine's module that defines one memory of the type and exports it, compiled the first time.
    fn module(&self, engine: &Engine, ty: &MemoryType) -> wasmtime::Result<Module> {
        let mut modules = self.modules.lock().unwrap_or_else(PoisonError::into_inner);
        let kept = modules
            .iter()
            .find(|(kept_engine, kept_ty, _)| Engine::same(kept_engine, engine) && kept_ty == ty);
        if let Some((_, _, module)) = kept {
            return Ok(module.clone());
        }
        let page_size_log2 = ty.page_size_log2();
        let mut memories = MemorySection::new();
        memories.memory(wasm_encoder::MemoryType {
            minimum: ty.minimum(),
            maximum: ty.maximum(),
            memory64: ty.is_64(),
            shared: ty.is_shared(),
            page_size_log2: (page_size_log2 != DEFAULT_PAGE_SIZE_LOG2)
                .then_some(u32::from(page_size_log2)),
        });
        let mut exports = ExportSection::new();
        exports.export(MEMORY_EXPORT, ExportKind::Memory, MEMORY_INDEX);
        let mut bytes = wasm_encoder::Module::new();
        bytes.section(&memories).section(&exports);
        let module = Module::new(engine, bytes.finish())?;
        modules.push((engine.clone(), ty.clone(), module.clone()));
        Ok(module)
    }
}

/// Returns `EINVAL` unless the file cannot shrink and holds `length` bytes from the offset.
///
/// Then no page mapped from it ever faults.
fn check_file(file: BorrowedFd<'_>, offset: u64, length: usize) -> Result<(), Errno> {
    if !rustix::fs::fcntl_get_seals(file)?.contains(SealFlags::SHRINK) {
        return Err(Errno::INVAL);
    }
    let size = u64::try_from(rustix::fs::fstat(file)?.st_size).map_err(|_| Errno::INVAL)?;
    if !file_holds(size, offset, length) {
        return Err(Errno::INVAL);
    }
    Ok(())
}

impl Reservation {
    /// Reserves `length` and `guard` bytes anywhere, all inaccessible; `EINVAL` when together they pass the address space.
    fn new(length: usize, guard: usize) -> Result<Reservation, Errno> {
        let reserved =
            reserved_bytes(length, guard, rustix::param::page_size()).ok_or(Errno::INVAL)?;
        #[expect(
            unsafe_code,
            reason = "reserves addresses anywhere the kernel chooses, which rustix declares unsafe for the hint it takes"
        )]
        // SAFETY: a null hint lets the kernel choose addresses nothing else uses; the new mapping allows nothing.
        let base = unsafe {
            rustix::mm::mmap_anonymous(
                std::ptr::null_mut(),
                reserved,
                ProtFlags::empty(),
                MapFlags::PRIVATE.union(MapFlags::NORESERVE),
            )
        }?;
        Ok(Reservation {
            base: AtomicPtr::new(base.cast()),
            length,
            guard,
            reserved,
        })
    }

    fn base(&self) -> *mut u8 {
        self.base.load(Ordering::Relaxed)
    }

    /// Maps `length` bytes of the file from the offset at `start` bytes into the reservation, shared and writable.
    ///
    /// The mapping is also readable. The caller checked both ranges.
    fn map_over(
        &self,
        start: usize,
        length: usize,
        file: BorrowedFd<'_>,
        offset: u64,
    ) -> Result<(), Errno> {
        let at = self.base().wrapping_add(start).cast::<c_void>();
        #[expect(
            unsafe_code,
            reason = "maps a file over addresses of the reservation, which rustix leaves to the caller to keep sound"
        )]
        // SAFETY: the addresses lie inside this reservation, which this value alone made and owns. The kernel replaces
        // what they showed in one step, so each byte stays readable and writable throughout, as the promise of the
        // reservation's bytes asks; the file cannot shrink and holds the range, so no page of it faults.
        let mapped = unsafe {
            rustix::mm::mmap(
                at,
                length,
                ProtFlags::READ.union(ProtFlags::WRITE),
                MapFlags::SHARED.union(MapFlags::FIXED),
                file,
                offset,
            )
        }?;
        debug_assert_eq!(mapped, at, "a fixed mapping lands where it was asked");
        Ok(())
    }

    /// Returns a reservation of `capacity` bytes and this one's guard, its first `opened` open, holding this one's `copied`.
    fn moved(&self, copied: usize, opened: usize, capacity: usize) -> Result<Reservation, Errno> {
        let moved = Reservation::new(capacity, self.guard)?;
        moved.open(opened)?;
        #[expect(
            unsafe_code,
            reason = "copies the opened bytes of one reservation into another, which Rust takes as raw pointers"
        )]
        // SAFETY: two reservations apart, of one memory, the first `copied` bytes of each opened (this one's by the caller,
        // the new one's as `opened` holds them); nothing else touches a growing memory.
        unsafe {
            std::ptr::copy_nonoverlapping(self.base(), moved.base(), copied);
        }
        Ok(moved)
    }

    /// Lets the first `length` bytes be read and written; `EINVAL` for more than the reservation's length.
    fn open(&self, length: usize) -> Result<(), Errno> {
        if !fits_reservation(length, self.length) {
            return Err(Errno::INVAL);
        }
        #[expect(
            unsafe_code,
            reason = "opens the start of the reservation, which rustix takes as a raw pointer"
        )]
        // SAFETY: the start of this value's own private anonymous reservation, which holds the `length` bytes, as checked
        // above, and which no host memory's bytes are lent from.
        unsafe {
            rustix::mm::mprotect(
                self.base().cast::<c_void>(),
                length,
                MprotectFlags::READ.union(MprotectFlags::WRITE),
            )
        }
    }

    /// Returns the start and the length of the offsets; none for offsets past the length or that end before they start.
    fn range(&self, offsets: Range<u64>) -> Option<(usize, usize)> {
        offsets_inside(offsets.start, offsets.end, self.length)
    }

    /// Returns the bytes of a host memory at the offsets, which another party may change; none past its length.
    fn bytes(&self, offsets: Range<u64>) -> Option<PointerBytes> {
        let (start, length) = self.range(offsets)?;
        #[expect(
            unsafe_code,
            reason = "the one promise about a host memory's bytes, on which every copy of them relies"
        )]
        // SAFETY: only host memories lend bytes, only inside the length (`range`). Each page of it shows a file that cannot
        // shrink, each put in place in one step, so the bytes stay readable and writable from any thread and never trap
        // while the reservation lives, which every `DirectBytes` keeps; no reference or slice is formed over them.
        let pointer = unsafe { PointerAndLength::new(self.base().wrapping_add(start), length) };
        Some(PointerBytes::new(pointer))
    }
}

impl Drop for Reservation {
    fn drop(&mut self) {
        #[expect(unsafe_code, reason = "unmaps the reservation this value alone holds")]
        // SAFETY: the reservation is this value's alone; every store memory and view of it held it, so none is left.
        let unmapped = unsafe { rustix::mm::munmap(self.base().cast::<c_void>(), self.reserved) };
        debug_assert!(unmapped.is_ok(), "a reservation is unmapped");
    }
}

#[expect(
    unsafe_code,
    reason = "wasmtime's trait for a memory the embedder made is unsafe"
)]
// SAFETY: the base never moves; `byte_capacity` bytes from it are readable and writable while the reservation lives,
// which this value keeps alive, and `guard` bytes after them allow nothing; `byte_size` never passes the capacity.
unsafe impl LinearMemory for StoreMemory {
    fn byte_size(&self) -> usize {
        self.size
    }

    fn byte_capacity(&self) -> usize {
        self.reservation.length
    }

    fn grow_to(&mut self, new_size: usize) -> wasmtime::Result<()> {
        wasmtime::ensure!(
            fits_reservation(new_size, self.reservation.length),
            GROWN_PAST_LENGTH
        );
        self.size = new_size;
        Ok(())
    }

    fn as_ptr(&self) -> *mut u8 {
        self.reservation.base()
    }
}

#[expect(
    unsafe_code,
    reason = "wasmtime's trait for a memory the embedder made is unsafe"
)]
// SAFETY: `byte_size` bytes from the base are readable and writable, opened as the memory grows, and the rest of the
// capacity and the guard after it allow nothing until then. It moves only past the capacity, which wasmtime asks only
// of a memory that may move.
unsafe impl LinearMemory for OwnMemory {
    fn byte_size(&self) -> usize {
        self.size
    }

    fn byte_capacity(&self) -> usize {
        self.reservation.length
    }

    fn grow_to(&mut self, new_size: usize) -> wasmtime::Result<()> {
        let growth = memory_growth(self.reservation.length, self.maximum, self.size, new_size)
            .ok_or_else(|| wasmtime::Error::msg(GROWN_PAST_MAXIMUM))?;
        self.size = match growth {
            MemoryGrowth::Moved {
                capacity,
                copied,
                size,
            } => {
                self.reservation = self
                    .reservation
                    .moved(copied, size, capacity)
                    .map_err(|error| wasmtime::Error::msg(format!("moving a memory: {error}")))?;
                size
            }
            MemoryGrowth::InPlace { size } => {
                self.reservation
                    .open(size)
                    .map_err(|error| wasmtime::Error::msg(format!("opening a memory: {error}")))?;
                size
            }
        };
        Ok(())
    }

    fn as_ptr(&self) -> *mut u8 {
        self.reservation.base()
    }
}

#[expect(
    unsafe_code,
    reason = "wasmtime's trait for making the memories of an engine is unsafe"
)]
// SAFETY: a memory of the type `new_memory` asked of this creator on this thread is its host memory, whose length holds
// its maximum (so its size) and its reservation, then its guard; one with no maximum is refused. Any other is a fresh
// reservation of that size and guard. Every bounds check wasmtime leaves out lands on a byte or a guard page.
unsafe impl MemoryCreator for HostMemories {
    fn new_memory(
        &self,
        ty: MemoryType,
        minimum: usize,
        maximum: Option<usize>,
        reserved_size_in_bytes: Option<usize>,
        guard_size_in_bytes: usize,
    ) -> Result<Box<dyn LinearMemory>, String> {
        let next = NEXT_HOST_MEMORY.with(|next| {
            let mut next = next.borrow_mut();
            let asked = next.as_ref().is_some_and(|asked| {
                asked.ty == ty && std::ptr::eq(Arc::as_ptr(&asked.creator), self)
            });
            take_matching(&mut next, asked)
        });
        let Some(Asked { reservation, .. }) = next else {
            let capacity = own_memory_capacity(minimum, reserved_size_in_bytes);
            let reservation = Reservation::new(capacity, guard_size_in_bytes)
                .map_err(|error| format!("reserving a memory: {error}"))?;
            reservation
                .open(minimum)
                .map_err(|error| format!("opening a memory: {error}"))?;
            return Ok(Box::new(OwnMemory {
                reservation,
                size: minimum,
                maximum,
            }));
        };
        let fits = fits_host_memory(
            maximum,
            reserved_size_in_bytes,
            guard_size_in_bytes,
            reservation.length,
            reservation.guard,
        );
        if !fits {
            return Err(format!(
                "a memory of {minimum} to {maximum:?} bytes, reserving {reserved_size_in_bytes:?} with a guard of \
                 {guard_size_in_bytes}, does not fit a host memory of {} bytes with a guard of {}",
                reservation.length, reservation.guard
            ));
        }
        Ok(Box::new(StoreMemory {
            reservation,
            size: minimum,
        }))
    }
}

impl VolatileBytes for DirectBytes {
    fn len(&self) -> u64 {
        self.bytes.len()
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> [u8; LENGTH] {
        let mut bytes = [u8::MIN; LENGTH];
        self.read_at(offset, &mut bytes);
        bytes
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) {
        let (at, count) = bytes_inside(self.len(), offset, into.len());
        self.bytes.read_at(at, &mut into[..count]);
    }
}

impl VolatileBytesMut for DirectBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) {
        self.write_at(offset, &bytes);
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) {
        let (at, count) = bytes_inside(self.len(), offset, bytes.len());
        self.bytes.write_at(at, &bytes[..count]);
    }

    fn copy_from(&mut self, offset: u64, source: &DirectBytes, source_offset: u64, length: usize) {
        let (at, count) = bytes_inside(self.len(), offset, length);
        let (source_at, count) = bytes_inside(source.len(), source_offset, count);
        self.bytes.copy_from(at, &source.bytes, source_at, count);
    }
}

#[cfg(test)]
mod tests {
    use std::os::fd::{AsFd, OwnedFd};
    use std::sync::{Arc, PoisonError};

    use rustix::fs::{MemfdFlags, SealFlags};
    use wasmtime::{Config, Engine, LinearMemory, MemoryCreator, MemoryType, Store};
    use wcontainers_wasmtime::{Errno, Wasmtime};

    use super::{
        Asked, DEFAULT_PAGE_SIZE_LOG2, DirectHostMemory, DirectWasmtime, HostMemories,
        NEXT_HOST_MEMORY, Reservation, StoreMemory,
    };

    /// The name of the tests' memory files, which only debugging shows.
    const FILE_NAME: &str = "a host memory of a unit test";

    /// The bytes of a WebAssembly page.
    fn wasm_page() -> usize {
        1 << DEFAULT_PAGE_SIZE_LOG2
    }

    /// Returns a memory file of the length that cannot shrink.
    fn sealed_file(length: usize) -> OwnedFd {
        let file =
            rustix::fs::memfd_create(FILE_NAME, MemfdFlags::CLOEXEC | MemfdFlags::ALLOW_SEALING)
                .expect("a memory file");
        rustix::fs::ftruncate(&file, length as u64).expect("the file's length");
        rustix::fs::fcntl_add_seals(&file, SealFlags::SHRINK).expect("the file's seal");
        file
    }

    /// The length of the tests' host memories: two WebAssembly pages, one more than their guard, so the two differ.
    fn host_length() -> usize {
        2 * wasm_page()
    }

    /// Returns the reservation of a host memory of [`host_length`] and a guard of one WebAssembly page.
    fn host_reservation() -> Arc<Reservation> {
        let length = host_length();
        let file = sealed_file(length);
        DirectWasmtime::default()
            .new_host_memory(file.as_fd(), length, wasm_page())
            .expect("a host memory")
            .0
    }

    /// Puts the host memory in the slot that `new_memory` fills, for a memory of the type asked of the creator.
    fn ask(creator: &Arc<HostMemories>, reservation: &Arc<Reservation>, ty: &MemoryType) {
        let asked = Asked {
            reservation: reservation.clone(),
            ty: ty.clone(),
            creator: creator.clone(),
        };
        NEXT_HOST_MEMORY.with(|next| *next.borrow_mut() = Some(asked));
    }

    /// Whether the slot that `new_memory` fills still holds a host memory.
    fn still_asked() -> bool {
        NEXT_HOST_MEMORY.with(|next| next.borrow().is_some())
    }

    /// A type of one WebAssembly page, and another of one to two.
    fn one_page() -> MemoryType {
        MemoryType::new64(1, Some(1))
    }

    fn one_to_two_pages() -> MemoryType {
        MemoryType::new64(1, Some(2))
    }

    #[test]
    fn store_memory_grows_only_inside_its_host_memory() {
        let reservation = host_reservation();
        let length = host_length();
        let mut memory = StoreMemory {
            reservation,
            size: usize::MIN,
        };
        assert_eq!(
            memory.byte_capacity(),
            length,
            "the capacity is the length, not the guard"
        );
        // Growths to no bytes, to an odd count of bytes, to the guard's length, to a count of pages that is no power of
        // two and to the size it has are taken too.
        let host_page = rustix::param::page_size();
        for inside in [
            usize::MIN,
            host_page + 1,
            wasm_page(),
            length - host_page,
            length,
            length,
        ] {
            assert!(
                memory.grow_to(inside).is_ok(),
                "a growth to {inside:#x}, inside the length"
            );
            assert_eq!(memory.byte_size(), inside, "the size after a growth");
        }
        for past in [length + 1, length + wasm_page()] {
            assert!(
                memory.grow_to(past).is_err(),
                "a growth to {past:#x}, past the length"
            );
        }
        assert_eq!(
            memory.byte_size(),
            length,
            "the size after a refused growth"
        );
    }

    #[test]
    fn store_memory_over_a_guard_as_long_or_longer_grows_only_inside_its_length() {
        let (page, host_page) = (wasm_page(), rustix::param::page_size());
        for guard in [page, 2 * page] {
            let file = sealed_file(page);
            let reservation = DirectWasmtime::default()
                .new_host_memory(file.as_fd(), page, guard)
                .expect("a host memory")
                .0;
            let mut memory = StoreMemory {
                reservation,
                size: usize::MIN,
            };
            for inside in [host_page + 1, page] {
                assert!(
                    memory.grow_to(inside).is_ok(),
                    "a growth to {inside:#x}, inside a length of {page:#x} with a guard of {guard:#x}"
                );
                assert_eq!(memory.byte_size(), inside, "the size after a growth");
            }
            assert!(
                memory.grow_to(page + 1).is_err(),
                "a growth past a length of {page:#x} with a guard of {guard:#x}"
            );
        }
    }

    /// Checks each row of a minimum, a maximum, a reservation and a guard asked over the host memory: whether it fits.
    fn assert_bounds(reservation: &Arc<Reservation>, rows: &[(usize, usize, usize, usize, bool)]) {
        let creator = Arc::new(HostMemories::default());
        for &(minimum, maximum, reserved, guard, fits) in rows {
            ask(&creator, reservation, &one_page());
            let made =
                creator.new_memory(one_page(), minimum, Some(maximum), Some(reserved), guard);
            assert_eq!(
                made.as_ref().map(|memory| memory.as_ptr()).ok(),
                fits.then_some(reservation.base()),
                "a minimum of {minimum:#x}, a maximum of {maximum:#x}, a reservation of {reserved:#x} and a guard of \
                 {guard:#x}"
            );
        }
    }

    #[test]
    fn host_memory_takes_each_bound_from_its_own_argument() {
        let page = wasm_page();
        let host_page = rustix::param::page_size();
        let length = host_length();
        assert_bounds(
            &host_reservation(),
            &[
                (page, length, length, page, true),
                (length, length, length, page, true),
                // A reservation past the maximum fits while it is inside the length.
                (page, page, length, page, true),
                // Bounds that differ from each other and from the host memory's, odd and not powers of two, fit too.
                (host_page - 1, host_page + 1, length - 1, page - 1, true),
                (
                    host_page,
                    length - host_page,
                    host_page,
                    page - host_page,
                    true,
                ),
                (host_page, host_page, length - host_page, usize::MIN, true),
                // A type of no bytes at most fits.
                (usize::MIN, usize::MIN, host_page, page, true),
                // Each of the next six passes one bound alone, its value told apart from the other arguments'.
                (page, length + 1, page, page, false),
                (page, length + page, page, page, false),
                (page, page, length + 1, page, false),
                (page, page, length + page, page, false),
                (page, length, length, page + 1, false),
                (page, length, length, length, false),
                // A reservation that wraps to the length when the maximum is taken from it.
                (page, page, usize::MAX - page + 1, page, false),
                // Each of these passes one bound while the other two are exactly at their own.
                (page, length + 1, length, page, false),
                (page, length + page, length, page, false),
                (page, length, length + 1, page, false),
                (page, length, length + page, page, false),
                // Each of these passes one bound while the others are inside theirs, by as much as it passes.
                (page, page, page, length, false),
                (page, page, length + page, usize::MIN, false),
            ],
        );
    }

    #[test]
    fn host_memory_with_a_guard_longer_than_its_length_takes_each_bound_from_its_own_argument() {
        let page = wasm_page();
        let guard = 2 * page;
        let file = sealed_file(page);
        let reservation = DirectWasmtime::default()
            .new_host_memory(file.as_fd(), page, guard)
            .expect("a host memory")
            .0;
        assert_bounds(
            &reservation,
            &[
                (page, page, page, guard, true),
                (page, guard, page, guard, false),
                (page, page, guard, guard, false),
                (page, page, page, guard + page, false),
            ],
        );
    }

    #[test]
    fn own_memory_opens_up_to_its_reservation_not_its_guard() {
        let page = wasm_page();
        let reserved = host_length();
        let mut made = HostMemories::default()
            .new_memory(
                one_to_two_pages(),
                page,
                Some(reserved),
                Some(reserved),
                page,
            )
            .expect("a memory of its own");
        // Growths to an odd count of bytes and to a count of pages that is no power of two are taken too.
        let host_page = rustix::param::page_size();
        let base = made.as_ptr();
        for inside in [host_page + 1, reserved - host_page, reserved] {
            assert!(
                made.grow_to(inside).is_ok(),
                "a growth to {inside:#x}, inside the reservation"
            );
            assert_eq!(made.byte_size(), inside, "the size after a growth");
            assert_eq!(made.as_ptr(), base, "a growth inside the reservation moved");
        }
        for past in [reserved + 1, reserved + page] {
            assert!(
                made.grow_to(past).is_err(),
                "a growth to {past:#x}, past the reservation, which is the maximum"
            );
        }
        assert_eq!(
            made.byte_size(),
            reserved,
            "the size after a refused growth"
        );
    }

    #[test]
    fn own_memory_reserving_past_its_maximum_grows_only_up_to_its_maximum() {
        let page = wasm_page();
        let reserved = host_length();
        let mut made = HostMemories::default()
            .new_memory(one_page(), page, Some(page), Some(reserved), page)
            .expect("a memory of its own");
        for past in [page + 1, reserved] {
            assert!(
                made.grow_to(past).is_err(),
                "a growth to {past:#x}, past the maximum and inside the reservation"
            );
        }
        assert_eq!(made.byte_size(), page, "the size after a refused growth");
    }

    /// Checks rows of a maximum, a growth from one page reserved, and the capacity after (none: refused); it moves only past the page.
    #[test]
    fn own_memory_moves_past_its_reservation_to_twice_its_length_inside_its_maximum() {
        let page = wasm_page();
        let host_page = rustix::param::page_size();
        for (maximum, grown, capacity) in [
            (None, page, Some(page)),
            // Twice its length, or the size asked when more.
            (None, page + host_page, Some(2 * page)),
            (None, 3 * page, Some(3 * page)),
            (Some(3 * page), page + 1, Some(2 * page)),
            // The maximum, when twice passes it.
            (Some(page + host_page), page + 1, Some(page + host_page)),
            (
                Some(page + host_page),
                page + host_page,
                Some(page + host_page),
            ),
            // Past the maximum.
            (Some(page + host_page), page + host_page + 1, None),
            (Some(page), 2 * page, None),
        ] {
            let mut made = HostMemories::default()
                .new_memory(MemoryType::new64(1, None), page, maximum, Some(page), page)
                .expect("a memory of its own");
            let base = made.as_ptr();
            let row = format!("a maximum of {maximum:#x?} and a growth to {grown:#x}");
            assert_eq!(made.grow_to(grown).is_ok(), capacity.is_some(), "{row}");
            assert_eq!(
                (made.byte_size(), made.byte_capacity()),
                (capacity.map_or(page, |_| grown), capacity.unwrap_or(page)),
                "the size and capacity after {row}"
            );
            assert_eq!(
                made.as_ptr() == base,
                grown <= page || capacity.is_none(),
                "whether it stayed, after {row}"
            );
        }
    }

    /// The pages the copying test grows a memory to, one at a time from one.
    const COPYING_PAGES: usize = 1 << 10;

    /// Grown one page at a time from one page reserved, a memory has copied fewer bytes than twice its size after each growth.
    #[test]
    fn own_memory_grown_a_page_at_a_time_copies_less_than_twice_its_size() {
        let page = wasm_page();
        let mut made = HostMemories::default()
            .new_memory(MemoryType::new64(1, None), page, None, Some(page), page)
            .expect("a memory of its own");
        let mut copied = usize::MIN;
        for pages in 2..=COPYING_PAGES {
            let (base, before) = (made.as_ptr(), made.byte_size());
            assert!(
                made.grow_to(pages * page).is_ok(),
                "a growth to {pages} pages"
            );
            if made.as_ptr() != base {
                copied += before;
            }
            assert!(
                copied < 2 * made.byte_size(),
                "{copied:#x} bytes copied by {pages} pages"
            );
        }
    }

    /// Returns a type built from the fields wasmtime compares two types by: 64-bit, minimum, maximum, shared, page size.
    ///
    /// <https://docs.rs/wasmtime-environ/50.0.1/wasmtime_environ/struct.Memory.html>
    fn memory_type(
        memory64: bool,
        minimum: u64,
        maximum: u64,
        shared: bool,
        page_size_log2: u8,
    ) -> MemoryType {
        MemoryType::builder()
            .memory64(memory64)
            .min(minimum)
            .max(Some(maximum))
            .shared(shared)
            .page_size_log2(page_size_log2)
            .build()
            .expect("a valid memory type")
    }

    /// The types that differ from [`one_page`] in one field each, named by that field.
    fn types_differing_in_one_field() -> [(&'static str, MemoryType); 5] {
        [
            (
                "64-bit",
                memory_type(false, 1, 1, false, DEFAULT_PAGE_SIZE_LOG2),
            ),
            (
                "minimum",
                memory_type(true, u64::MIN, 1, false, DEFAULT_PAGE_SIZE_LOG2),
            ),
            (
                "maximum",
                memory_type(true, 1, 2, false, DEFAULT_PAGE_SIZE_LOG2),
            ),
            (
                "shared",
                memory_type(true, 1, 1, true, DEFAULT_PAGE_SIZE_LOG2),
            ),
            ("page size", memory_type(true, 1, 1, false, u8::MIN)),
        ]
    }

    /// A memory whose type differs from the one asked for in any one field makes its own memory and leaves the host memory.
    #[test]
    fn memory_of_another_type_leaves_the_host_memory_to_the_one_asked_for() {
        let reservation = host_reservation();
        let creator = Arc::new(HostMemories::default());
        let page = wasm_page();
        assert_eq!(
            memory_type(true, 1, 1, false, DEFAULT_PAGE_SIZE_LOG2),
            one_page(),
            "the type asked for, built from its fields"
        );
        ask(&creator, &reservation, &one_page());
        for (field, ty) in types_differing_in_one_field() {
            let other = creator
                .new_memory(ty, page, Some(page), Some(page), page)
                .unwrap_or_else(|error| panic!("a memory of another {field}: {error}"));
            assert!(
                still_asked(),
                "a memory of another {field} took the host memory"
            );
            assert_eq!(
                other.byte_capacity(),
                page,
                "the own reservation of a memory of another {field}"
            );
        }
        let asked = creator
            .new_memory(one_page(), page, Some(page), Some(page), page)
            .expect("the host memory");
        assert!(!still_asked(), "the memory asked for left the host memory");
        assert_eq!(asked.as_ptr(), reservation.base(), "the memory asked for");
    }

    /// The module made for a type defines a memory of exactly that type, for the type asked and each differing in one field.
    #[test]
    fn module_of_one_memory_defines_a_memory_of_its_type() {
        let mut config = Config::new();
        config
            .wasm_memory64(true)
            .wasm_threads(true)
            .wasm_custom_page_sizes(true);
        let engine = Engine::new(&config).expect("an engine");
        let creator = HostMemories::default();
        let types = types_differing_in_one_field();
        let asked = [("asked", one_page())];
        for (field, ty) in asked.iter().chain(&types) {
            let module = creator
                .module(&engine, ty)
                .unwrap_or_else(|error| panic!("the module of the type {field}: {error}"));
            let defined = module
                .get_export(super::MEMORY_EXPORT)
                .and_then(|export| export.memory().cloned());
            assert_eq!(
                defined.as_ref(),
                Some(ty),
                "the memory the module of the type {field} defines"
            );
        }
        assert_eq!(
            creator
                .modules
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .len(),
            asked.len() + types.len(),
            "the modules kept: one for each type"
        );
    }

    #[test]
    fn memory_asked_of_another_creator_leaves_the_host_memory_to_the_one_asked() {
        let reservation = host_reservation();
        let creator = Arc::new(HostMemories::default());
        let page = wasm_page();
        ask(&creator, &reservation, &one_page());
        let other = HostMemories::default()
            .new_memory(one_page(), page, Some(page), Some(page), page)
            .expect("a memory of its own");
        assert!(
            still_asked(),
            "a creator the memory was not asked of took the host memory"
        );
        assert_eq!(
            other.byte_capacity(),
            page,
            "the other creator's own memory, of the reservation it was asked for"
        );
        let asked = creator
            .new_memory(one_page(), page, Some(page), Some(page), page)
            .expect("the host memory");
        assert_eq!(
            asked.as_ptr(),
            reservation.base(),
            "the memory asked of the creator"
        );
    }

    #[test]
    fn host_memory_of_no_maximum_is_refused() {
        let reservation = host_reservation();
        let creator = Arc::new(HostMemories::default());
        let page = wasm_page();
        ask(&creator, &reservation, &one_page());
        assert!(
            creator
                .new_memory(one_page(), page, None, Some(page), page)
                .is_err(),
            "a memory with no maximum was made over a host memory"
        );
    }

    #[test]
    fn host_memory_with_no_reservation_asked_fits() {
        let reservation = host_reservation();
        let creator = Arc::new(HostMemories::default());
        let page = wasm_page();
        ask(&creator, &reservation, &one_page());
        let made = creator
            .new_memory(one_page(), page, Some(page), None, page)
            .expect("the host memory");
        assert_eq!(made.as_ptr(), reservation.base(), "the host memory");
    }

    #[test]
    fn module_of_one_memory_is_compiled_once_for_each_engine() {
        let wasmtime = DirectWasmtime::default();
        let page = wasm_page() as u64;
        let mut config = Config::new();
        config
            .wasm_memory64(true)
            .memory_may_move(false)
            .memory_reservation(page)
            .memory_guard_size(page);
        wasmtime.with_host_memory(&mut config);
        let engines = [
            Engine::new(&config).expect("an engine"),
            Engine::new(&config).expect("another engine"),
        ];
        for engine in &engines {
            for ty in [one_page(), one_page()] {
                let mut store = Store::new(engine, ());
                wasmtime
                    .new_memory(&mut store, ty, &DirectHostMemory(host_reservation()))
                    .expect("a store memory");
            }
        }
        assert_eq!(
            wasmtime
                .creator
                .modules
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .len(),
            engines.len(),
            "the modules kept: one for each engine"
        );
    }

    /// Returns an engine configured by the value, which reserves and guards one WebAssembly page.
    fn engine_of(value: &DirectWasmtime) -> Engine {
        let page = wasm_page() as u64;
        let mut config = Config::new();
        config
            .wasm_memory64(true)
            .memory_may_move(false)
            .memory_reservation(page)
            .memory_guard_size(page);
        value.with_host_memory(&mut config);
        Engine::new(&config).expect("an engine")
    }

    #[test]
    fn store_memory_is_refused_to_an_engine_of_another_value() {
        let (wasmtime, other) = (DirectWasmtime::default(), DirectWasmtime::default());
        let memory = DirectHostMemory(host_reservation());
        let more = (host_length() / wasm_page()) as u64 + 1;
        for ty in [one_page(), MemoryType::new64(more, Some(more))] {
            let mut store = Store::new(&engine_of(&other), ());
            assert!(
                wasmtime
                    .new_memory(&mut store, ty.clone(), &memory)
                    .is_err(),
                "a memory of {ty:?} was made on an engine of another value"
            );
        }
        let mut store = Store::new(&engine_of(&wasmtime), ());
        let made = wasmtime
            .new_memory(&mut store, one_page(), &memory)
            .expect("a store memory on the value's own engine");
        assert_eq!(
            made.data_ptr(&store),
            memory.0.base(),
            "the store memory is the host memory"
        );
    }

    #[test]
    fn own_memory_with_no_reservation_asked_holds_its_minimum() {
        let page = wasm_page();
        let made = HostMemories::default()
            .new_memory(one_to_two_pages(), page, Some(2 * page), None, page)
            .expect("a memory of its own");
        assert_eq!(made.byte_capacity(), page, "its capacity");
        assert_eq!(made.byte_size(), page, "its size");
    }

    /// Opening never reaches the guard: a reservation opens up to its length, and refuses one byte or a page more.
    #[test]
    fn reservation_opens_only_inside_its_length() {
        let (page, host_page) = (wasm_page(), rustix::param::page_size());
        let reservation = Reservation::new(page, page).expect("a reservation");
        for (length, refused) in [
            (usize::MIN, None),
            (host_page + 1, None),
            (page, None),
            (page + 1, Some(Errno::INVAL)),
            (2 * page, Some(Errno::INVAL)),
        ] {
            assert_eq!(
                reservation.open(length).err(),
                refused,
                "opening {length:#x} of a length of {page:#x}"
            );
        }
    }

    /// A WebAssembly memory may hold no pages, so an engine asks for a memory of no bytes, with any guard or none.
    ///
    /// <https://webassembly.github.io/spec/core/syntax/types.html#memory-types>
    #[test]
    fn own_memory_of_no_bytes_is_made() {
        let host_page = rustix::param::page_size();
        for guard in [wasm_page(), usize::MIN, host_page, host_page + 1] {
            let mut made = HostMemories::default()
                .new_memory(
                    MemoryType::new64(u64::MIN, Some(u64::MIN)),
                    usize::MIN,
                    Some(usize::MIN),
                    None,
                    guard,
                )
                .unwrap_or_else(|error| {
                    panic!("a memory of no bytes and a guard of {guard:#x}: {error}")
                });
            assert_eq!(
                made.byte_capacity(),
                usize::MIN,
                "its capacity, with a guard of {guard:#x}"
            );
            assert_eq!(
                made.byte_size(),
                usize::MIN,
                "its size, with a guard of {guard:#x}"
            );
            assert!(
                made.grow_to(usize::MIN).is_ok(),
                "a growth to no bytes, with a guard of {guard:#x}"
            );
            assert!(
                made.grow_to(1).is_err(),
                "a growth past no bytes, with a guard of {guard:#x}"
            );
        }
    }

    /// An engine of no reservation and no guard asks for, and an instance holds, a memory of no bytes and no guard.
    #[test]
    fn engine_of_no_reservation_and_no_guard_makes_a_memory_of_no_pages() {
        let wasmtime = DirectWasmtime::default();
        let mut config = Config::new();
        config
            .wasm_memory64(true)
            .memory_reservation(u64::MIN)
            .memory_guard_size(u64::MIN)
            .memory_reservation_for_growth(u64::MIN);
        wasmtime.with_host_memory(&mut config);
        let engine = Engine::new(&config).expect("an engine");
        let mut store = Store::new(&engine, ());
        let ty = MemoryType::new64(u64::MIN, Some(u64::MIN));
        let module = wasmtime
            .creator
            .module(&engine, &ty)
            .expect("the module of one memory");
        let instance = wasmtime::Instance::new(&mut store, &module, &[])
            .expect("an instance of a memory of no pages");
        let memory = instance
            .get_memory(&mut store, super::MEMORY_EXPORT)
            .expect("its memory");
        assert_eq!(memory.data_size(&store), usize::MIN, "the memory's bytes");
    }
}
