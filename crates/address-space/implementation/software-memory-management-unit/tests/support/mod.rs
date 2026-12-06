//! What the tests of the software memory management unit share: views of bytes of their own, machines and makers.
#![allow(dead_code, reason = "each test target uses some of these")]

use std::sync::atomic::{AtomicU8, Ordering};

pub use wcontainers_address_space_software_memory_management_unit::machine::{
    SoftwareAddressSpace, SoftwareLogicalCore,
};
pub use wcontainers_address_space_software_memory_management_unit::numbers::SpaceNumbers;
pub use wcontainers_address_space_software_memory_management_unit::table::SoftwareMemoryCapabilityTable;
pub use wcontainers_capability_table::CapabilityTable;
pub use wcontainers_volatile_bytes::{SharedVolatileBytes, VolatileBytes, VolatileBytesMut};

/// How many addresses the tests' address spaces cover.
pub const SPACE_LENGTH: u64 = u16::MAX as u64 + 1;

/// How many cores the larger test machine has.
pub const MANY_CORES: u64 = u8::BITS as u64;

/// A view of a range of bytes that live as long as the test binary, each test's bytes its own.
#[derive(Clone, Copy)]
pub struct LeakedBytes {
    bytes: &'static [AtomicU8],
}

/// Makes a view of `length` bytes of their own, each the low byte of its offset.
pub fn leaked(length: u64) -> LeakedBytes {
    let length = usize::try_from(length).expect("a test view fits the host's addresses");
    LeakedBytes {
        bytes: Vec::from_iter((usize::MIN..length).map(|offset| AtomicU8::new(offset as u8)))
            .leak(),
    }
}

impl LeakedBytes {
    /// Returns the bytes from `offset` for `LENGTH` bytes, if they lie inside.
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
        Some(std::array::from_fn(|index| {
            range[index].load(Ordering::SeqCst)
        }))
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

    fn copy_from(
        &mut self,
        offset: u64,
        source: &Self,
        source_offset: u64,
        length: usize,
    ) -> usize {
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
        LeakedBytes {
            bytes: &self.bytes[start..end],
        }
    }
}

/// Makes an empty task's table.
pub fn new_table() -> SoftwareMemoryCapabilityTable<LeakedBytes> {
    SoftwareMemoryCapabilityTable::new().expect("an empty table")
}

/// Returns a kind for each of `cores` cores, each its own: the core's number past the largest a byte holds.
pub fn kinds_of(cores: u64) -> Vec<u64> {
    (u64::MIN..cores)
        .map(|number| number + u64::from(u8::MAX))
        .collect()
}

/// Makes the last core of a new machine of `cores` cores, and the machine's numbers of address spaces.
pub fn last_core(cores: u64) -> (SoftwareLogicalCore<LeakedBytes>, SpaceNumbers) {
    let (mut made, numbers) = SoftwareLogicalCore::new_machine(&kinds_of(cores), &new_table());
    assert_eq!(made.len() as u64, cores);
    let core = made.pop().expect("the machine has a core");
    (core, numbers)
}

/// Makes an empty address space of `length` addresses on the machine.
pub fn space_on(numbers: &mut SpaceNumbers, length: u64) -> SoftwareAddressSpace<LeakedBytes> {
    SoftwareAddressSpace::new_on(numbers, length)
        .expect("the machine numbers another address space")
}

/// Makes the last core of a new machine of `cores` cores, with makers of what it reads through.
pub fn machine(
    cores: u64,
) -> wcontainers_logical_core_conformance::CoreUnderTest<
    SoftwareLogicalCore<LeakedBytes>,
    impl FnMut() -> SoftwareAddressSpace<LeakedBytes>,
    impl Fn() -> SoftwareMemoryCapabilityTable<LeakedBytes>,
    impl Fn(u64) -> LeakedBytes,
> {
    let (core, mut numbers) = last_core(cores);
    wcontainers_logical_core_conformance::CoreUnderTest {
        core,
        new_space: move || space_on(&mut numbers, SPACE_LENGTH),
        new_table,
        make_view: leaked,
    }
}
