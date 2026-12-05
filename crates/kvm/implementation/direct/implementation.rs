//! The KVM calls kvm-ioctls leaves unsafe, made on fresh anonymous memory that is never unmapped.

use std::io;
use std::mem;

use kvm_bindings::kvm_userspace_memory_region;
use kvm_ioctls::VmFd;
use memmap2::{MmapOptions, MmapRaw};
use thiserror::Error;
use wcontainers_kvm::Kvm;
use wcontainers_volatile_bytes::{StandaloneVolatileBytes, VolatileBytes, VolatileBytesMut};
use wcontainers_volatile_bytes_pointer::{PointerAndLength, PointerBytes};

/// KVM, called directly through kvm-ioctls.
pub struct DirectKvm;

/// Memory a machine was given: anonymous memory mapped here and never unmapped, reached only through `PointerBytes`.
pub struct GuestMemory {
    /// The bytes, made only by `set_user_memory_region` once the machine took them.
    bytes: PointerBytes,
    /// The address of the first byte, which KVM was given.
    address: usize,
}

impl GuestMemory {
    /// Returns the address of the first byte, the host address the machine was given.
    pub fn address(&self) -> usize {
        self.address
    }
}

#[derive(Debug, Error)]
pub enum SetUserMemoryRegionError {
    #[error("the length is zero")]
    Empty,
    #[error("the host refused the memory: {0}")]
    Mapping(#[from] io::Error),
    #[error("KVM refused the memory slot: {0}")]
    Refused(#[from] kvm_ioctls::Error),
}

/// Why KVM refused memory given again.
#[derive(Debug, Error)]
#[error("KVM refused the memory slot: {0}")]
pub struct SetUserMemoryRegionAgainError(#[from] kvm_ioctls::Error);

impl Kvm for DirectKvm {
    type GuestMemory = GuestMemory;
    type SetUserMemoryRegionError = SetUserMemoryRegionError;
    type SetUserMemoryRegionAgainError = SetUserMemoryRegionAgainError;

    /// Maps fresh anonymous memory; once KVM takes it, it is never unmapped. Memory KVM refuses is unmapped at once.
    fn set_user_memory_region(
        machine: &VmFd,
        slot: u32,
        guest_physical_address: u64,
        length: usize,
    ) -> Result<GuestMemory, SetUserMemoryRegionError> {
        if length == 0 {
            return Err(SetUserMemoryRegionError::Empty);
        }
        let map = MmapRaw::from(MmapOptions::new().len(length).map_anon()?);
        let pointer = map.as_mut_ptr();
        let region = kvm_userspace_memory_region {
            slot,
            flags: 0,
            guest_phys_addr: guest_physical_address,
            memory_size: map.len() as u64,
            userspace_addr: pointer.addr() as u64,
        };
        register(machine, region)?;
        // The machine, and every virtual CPU made from it, may reach the memory until the process ends.
        mem::forget(map);
        Ok(GuestMemory {
            bytes: PointerBytes::new(view(pointer, length)),
            address: pointer.addr(),
        })
    }

    /// Registers memory an earlier machine took, which is therefore never unmapped.
    fn set_user_memory_region_again(
        machine: &VmFd,
        slot: u32,
        guest_physical_address: u64,
        memory: &GuestMemory,
    ) -> Result<(), SetUserMemoryRegionAgainError> {
        let region = kvm_userspace_memory_region {
            slot,
            flags: 0,
            guest_phys_addr: guest_physical_address,
            memory_size: memory.len(),
            userspace_addr: memory.address as u64,
        };
        register(machine, region)?;
        Ok(())
    }
}

/// Gives the machine the region, whose memory is mapped and, once taken, never unmapped.
#[expect(
    unsafe_code,
    reason = "KVM keeps the host addresses for as long as the machine lives, so they must stay mapped"
)]
fn register(machine: &VmFd, region: kvm_userspace_memory_region) -> Result<(), kvm_ioctls::Error> {
    // SAFETY: the region's host addresses are a mapping that is mapped now and, once this call succeeds, never unmapped
    // (`set_user_memory_region` forgets its map right after; `set_user_memory_region_again` takes only memory made that
    // way), so it stays mapped, readable and writable longer than any machine can use it. If the call fails, KVM keeps
    // nothing.
    unsafe { machine.set_user_memory_region(region) }
}

/// The view of the `length` bytes of anonymous memory from `pointer`, a map that is never unmapped.
#[expect(
    unsafe_code,
    reason = "memory the host mapped and never unmaps, which only the base type reaches"
)]
fn view(pointer: *mut u8, length: usize) -> PointerAndLength {
    // SAFETY: each promise of `PointerAndLength::new`, for as long as the process lives:
    // - valid for reads and writes from any thread: the bytes are a private anonymous map, readable and writable, whose
    //   `MmapRaw` was forgotten, so they stay mapped until the process ends;
    // - reaching them never traps: anonymous memory has no file behind it to fail;
    // - no one forms a reference or a slice over them: the forgotten `MmapRaw` is never dereferenced, the only owner is
    //   the `GuestMemory` made from this view, which reaches the bytes only through `PointerBytes`, and the machine
    //   writes them through KVM, never through a Rust reference.
    unsafe { PointerAndLength::new(pointer, length) }
}

/// Forwards to the base type.
impl VolatileBytes for GuestMemory {
    fn len(&self) -> u64 {
        self.bytes.len()
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        self.bytes.read_array_at(offset)
    }

    fn read_at(&self, offset: u64, into: &mut [u8]) -> usize {
        self.bytes.read_at(offset, into)
    }
}

/// Forwards to the base type.
impl VolatileBytesMut for GuestMemory {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        self.bytes.write_array_at(offset, bytes)
    }

    fn write_at(&mut self, offset: u64, bytes: &[u8]) -> usize {
        self.bytes.write_at(offset, bytes)
    }

    fn copy_from(
        &mut self,
        offset: u64,
        source: &GuestMemory,
        source_offset: u64,
        length: usize,
    ) -> usize {
        self.bytes
            .copy_from(offset, &source.bytes, source_offset, length)
    }
}
