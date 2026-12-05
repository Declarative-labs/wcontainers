//! The memory a machine is given stays mapped until the process ends, as the interface says, from the address KVM was
//! given: read from the kernel's own list of this process's mappings.

use std::fs;

use kvm_ioctls::Kvm as KvmSystem;
use wcontainers_kvm::Kvm;
use wcontainers_kvm_direct::DirectKvm;

/// The guest-physical address and the length of the memory each test gives a machine.
const GUEST_MEMORY: (u64, usize) = (1 << 30, 1 << 21);

/// Whether one of the [mappings](https://man7.org/linux/man-pages/man5/proc_pid_maps.5.html) of this process covers the
/// `length` bytes from `address`.
fn is_mapped(address: usize, length: usize) -> bool {
    let maps = fs::read_to_string("/proc/self/maps").expect("Linux lists this process's mappings");
    maps.lines().any(|line| {
        let range = line
            .split(' ')
            .next()
            .expect("each line starts with its range");
        let (start, end) = range.split_once('-').expect("a range is start-end");
        let start = usize::from_str_radix(start, 16).expect("a hexadecimal address");
        let end = usize::from_str_radix(end, 16).expect("a hexadecimal address");
        start <= address && address + length <= end
    })
}

fn machine() -> kvm_ioctls::VmFd {
    match KvmSystem::new().and_then(|system| system.create_vm()) {
        Ok(machine) => machine,
        Err(_) => panic!("this host has no KVM"),
    }
}

// One test, so that no other test of this binary maps or unmaps memory while it reads the mappings.
#[test]
fn memory_stays_mapped_as_the_interface_says() {
    memory_given_to_a_machine_stays_mapped_after_the_machine_and_its_view_are_gone();
    memory_given_again_is_a_slot_of_the_second_machine();
}

fn memory_given_to_a_machine_stays_mapped_after_the_machine_and_its_view_are_gone() {
    let (start, length) = GUEST_MEMORY;
    let address = {
        let first = machine();
        DirectKvm::set_user_memory_region(&first, 0, start, length)
            .expect("KVM takes the memory")
            .address()
    };
    assert!(is_mapped(address, length));
}

fn memory_given_again_is_a_slot_of_the_second_machine() {
    let (start, length) = GUEST_MEMORY;
    let address = {
        let first = machine();
        let memory = DirectKvm::set_user_memory_region(&first, 0, start, length)
            .expect("KVM takes the memory");
        let second = machine();
        DirectKvm::set_user_memory_region_again(&second, 0, start, &memory)
            .expect("KVM takes the memory again");
        // [KVM_SET_USER_MEMORY_REGION](https://docs.kernel.org/virt/kvm/api.html#kvm-set-user-memory-region) refuses a
        // slot over guest-physical addresses another slot of the machine holds, so the second machine holds slot 0.
        assert!(DirectKvm::set_user_memory_region(&second, 1, start, length).is_err());
        memory.address()
    };
    assert!(is_mapped(address, length));
}
