//! Runs the address space, memory capability table and logical core suites on the software memory management unit.

use std::sync::atomic::{AtomicU8, Ordering};

use wcontainers_address_space_software_memory_management_unit::machine::{SoftwareAddressSpace, SoftwareLogicalCore};
use wcontainers_address_space_software_memory_management_unit::numbers::SpaceNumbers;
use wcontainers_address_space_software_memory_management_unit::shared::SPACE_LENGTH;
use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
use wcontainers_capability_table::CapabilityTable;
use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

/// A view of a range of bytes that live as long as the test binary, each test's bytes its own.
#[derive(Clone, Copy)]
struct LeakedBytes {
    bytes: &'static [AtomicU8],
}

/// Makes a view of `length` bytes of their own, all zero.
fn leaked(length: u64) -> LeakedBytes {
    let length = usize::try_from(length).expect("a test view fits the host's addresses");
    LeakedBytes { bytes: Vec::from_iter((usize::MIN..length).map(|_| AtomicU8::new(u8::MIN))).leak() }
}

impl LeakedBytes {
    /// The bytes from `offset` for `LENGTH` bytes, if they lie inside.
    fn range<const LENGTH: usize>(&self, offset: u64) -> Option<&'static [AtomicU8]> {
        let start = usize::try_from(offset).ok()?;
        self.bytes.get(start..start.checked_add(LENGTH)?)
    }
}

impl VolatileBytes for LeakedBytes {
    fn len(&self) -> u64 {
        self.bytes.len() as u64
    }

    fn read_array_at<const LENGTH: usize>(&self, offset: u64) -> Option<[u8; LENGTH]> {
        let range = self.range::<LENGTH>(offset)?;
        Some(std::array::from_fn(|index| range[index].load(Ordering::SeqCst)))
    }
}

impl VolatileBytesMut for LeakedBytes {
    fn write_array_at<const LENGTH: usize>(&mut self, offset: u64, bytes: [u8; LENGTH]) -> bool {
        let Some(range) = self.range::<LENGTH>(offset) else {
            return false;
        };
        for (byte, written) in range.iter().zip(bytes) {
            byte.store(written, Ordering::SeqCst);
        }
        true
    }

    fn copy_from(&mut self, offset: u64, source: &Self, source_offset: u64, length: usize) -> usize {
        let mut count = usize::MIN;
        while count < length {
            match source.read_array_at::<1>(source_offset + count as u64) {
                Some(byte) if self.write_array_at(offset + count as u64, byte) => count += 1,
                _ => break,
            }
        }
        count
    }
}

impl SharedVolatileBytes for LeakedBytes {
    fn narrow(&mut self, offset: u64, length: u64) -> Self {
        let start = usize::try_from(offset).expect("an offset inside the view");
        let end = start + usize::try_from(length).expect("a length inside the view");
        LeakedBytes { bytes: &self.bytes[start..end] }
    }
}

/// One core of a new machine, and a function that makes address spaces of that machine.
fn machine() -> (SoftwareLogicalCore<LeakedBytes>, impl FnMut() -> SoftwareAddressSpace<LeakedBytes>) {
    let Ok(table) = SoftwareMemoryCapabilityTable::<LeakedBytes>::new() else {
        panic!("an empty table could not be made");
    };
    let (mut cores, mut numbers): (Vec<_>, SpaceNumbers) = SoftwareLogicalCore::new_machine(&table);
    let core = cores.pop().expect("the machine has a core");
    let new_space = move || {
        SoftwareAddressSpace::new_on(&mut numbers, SPACE_LENGTH).expect("the machine numbers another address space")
    };
    (core, new_space)
}

mod address_space {
    use super::*;

    wcontainers_address_space_conformance::tests!(LeakedBytes, SoftwareAddressSpace<LeakedBytes>, leaked);
}

mod memory_capability_table {
    use super::*;

    wcontainers_memory_capability_table_conformance::tests!(LeakedBytes, SoftwareMemoryCapabilityTable<LeakedBytes>);
}

mod logical_core {
    use super::*;

    wcontainers_logical_core_conformance::tests!(
        LeakedBytes,
        SoftwareMemoryCapabilityTable<LeakedBytes>,
        machine(),
        leaked
    );
}
