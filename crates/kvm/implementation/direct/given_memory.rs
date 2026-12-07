//! Memory given to a machine reads and writes as the volatile-bytes interface says, and KVM holds it in the slot and at
//! the guest-physical address asked for, as [KVM_SET_USER_MEMORY_REGION](https://docs.kernel.org/virt/kvm/api.html#kvm-set-user-memory-region)
//! says.

use kvm_ioctls::{Kvm as KvmSystem, VmFd};
use wcontainers_kvm::Kvm;
use wcontainers_kvm_direct::{DirectKvm, SetUserMemoryRegionError};
use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};

/// The length of the memory each test gives a machine: 2 MiB.
const LENGTH: usize = 0x20_0000;

/// Guest-physical addresses far enough apart that slots of `LENGTH` bytes from them never overlap.
const FIRST: u64 = 0x4000_0000;
const SECOND: u64 = 0x5000_0000;
const THIRD: u64 = 0x6000_0000;

fn machine() -> VmFd {
    match KvmSystem::new().and_then(|system| system.create_vm()) {
        Ok(machine) => machine,
        Err(_) => panic!("this host has no KVM"),
    }
}

fn memory(
    machine: &VmFd,
    slot: u32,
    guest_physical_address: u64,
) -> <DirectKvm as Kvm>::GuestMemory {
    DirectKvm::set_user_memory_region(machine, slot, guest_physical_address, LENGTH)
        .expect("KVM takes the memory")
}

#[test]
fn a_length_of_zero_is_refused() {
    // A slot of size zero deletes the slot (KVM_SET_USER_MEMORY_REGION), so no memory of length zero is ever given.
    assert!(matches!(
        DirectKvm::set_user_memory_region(&machine(), 0, FIRST, 0),
        Err(SetUserMemoryRegionError::Empty)
    ));
}

#[test]
fn bytes_by_value_are_the_bytes_at_their_offset_up_to_the_end() {
    let machine = machine();
    let mut memory = memory(&machine, 0, FIRST);
    let end = LENGTH as u64;
    assert_eq!(memory.len(), end);
    memory.write_array_at(end - 4, [1, 2, 3, 4]);
    assert_eq!(memory.read_array_at::<4>(end - 4), [1, 2, 3, 4]);
    assert_eq!(memory.read_array_at::<3>(end - 3), [2, 3, 4]);
    memory.write_array_at(0, [5]);
    assert_eq!(memory.read_array_at::<2>(0), [5, 0]);
}

#[test]
fn bytes_through_buffers_are_the_bytes_at_their_offset_up_to_the_end() {
    let machine = machine();
    let mut memory = memory(&machine, 0, FIRST);
    let end = LENGTH as u64;
    memory.write_at(end - 3, &[6, 7]);
    memory.write_at(end - 1, &[8]);
    let mut into = [u8::MAX; 3];
    memory.read_at(end - 3, &mut into);
    assert_eq!(into, [6, 7, 8]);
    let mut nothing = [u8::MAX; 0];
    memory.read_at(end, &mut nothing);
    memory.write_at(end, &[]);
    assert_eq!(memory.read_array_at::<3>(end - 3), [6, 7, 8]);
}

#[test]
fn a_copy_takes_the_bytes_asked_for() {
    let machine = machine();
    let mut source = memory(&machine, 0, FIRST);
    let mut target = memory(&machine, 1, SECOND);
    let end = LENGTH as u64;
    source.write_array_at(16, [10, 11, 12, 13]);
    source.write_array_at(end - 1, [14]);
    target.copy_from(end - 2, &source, 16, 2);
    assert_eq!(target.read_array_at::<2>(end - 2), [10, 11]);
    target.copy_from(32, &source, end - 1, 1);
    assert_eq!(target.read_array_at::<2>(32), [14, 0]);
    target.copy_from(48, &source, 17, 3);
    assert_eq!(target.read_array_at::<4>(48), [11, 12, 13, 0]);
}

#[test]
fn each_slot_is_the_slot_asked_for() {
    let first = machine();
    let memory = memory(&first, 2, FIRST);
    // Two slots over addresses that do not overlap are both taken.
    let other = self::memory(&first, 1, SECOND);
    // A slot that exists keeps its host memory: asking slot 2 again for other memory is refused, asking it for the same
    // memory at the same address changes nothing and is taken.
    assert!(DirectKvm::set_user_memory_region(&first, 2, THIRD, LENGTH).is_err());
    assert!(DirectKvm::set_user_memory_region_again(&first, 2, FIRST, &memory).is_ok());
    let second = machine();
    DirectKvm::set_user_memory_region_again(&second, 3, SECOND, &memory)
        .expect("KVM takes the memory again");
    // Slot 0 of the second machine is still free, and slot 3 is the memory just given.
    let _free = self::memory(&second, 0, FIRST);
    assert!(DirectKvm::set_user_memory_region_again(&second, 3, SECOND, &memory).is_ok());
    assert!(DirectKvm::set_user_memory_region(&second, 3, THIRD, LENGTH).is_err());
    // The address and the length are the slot's: other memory over its last page is refused, memory right below it and
    // right past it is taken.
    assert!(
        DirectKvm::set_user_memory_region(&second, 4, SECOND + LENGTH as u64 - 0x1000, LENGTH)
            .is_err()
    );
    let _after = self::memory(&second, 5, SECOND + LENGTH as u64);
    let _below = self::memory(&second, 6, SECOND - LENGTH as u64);
    // The same of memory first given: the first machine's slot 2 covers FIRST to its end.
    assert!(
        DirectKvm::set_user_memory_region_again(&first, 7, FIRST + LENGTH as u64 - 0x1000, &other)
            .is_err()
    );
}
