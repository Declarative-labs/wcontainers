//! The numbers of the ioctls this crate makes itself that no test on this host can tell from a wrong one, against
//! Linux's encoding of an ioctl number
//! ([include/uapi/asm-generic/ioctl.h](https://github.com/torvalds/linux/blob/v7.0/include/uapi/asm-generic/ioctl.h)):
//! the direction in bits 31 and 30 (1 write, 2 read), the argument's size in bits 29 to 16, the type in bits 15 to 8
//! (KVM's 0xae) and the number in bits 7 to 0.

use std::ffi::c_ulong;

use crate::{KVM_ARM_MTE_COPY_TAGS, KVM_PRE_FAULT_MEMORY};

/// `_IOWR(KVMIO, 0xd5, struct kvm_pre_fault_memory)`: read and write, 64 bytes (gpa, size, flags and five words of
/// padding).
const PRE_FAULT_MEMORY: c_ulong = 0xc040_aed5;
/// `_IOR(KVMIO, 0xb4, struct kvm_arm_copy_mte_tags)`: read, 48 bytes (guest_ipa, length, addr, flags and two reserved
/// words).
const MTE_COPY_TAGS: c_ulong = 0x8030_aeb4;

/// Graviton4 has no MTE, and its Linux 7.0 answers `KVM_CAP_PRE_FAULT_MEMORY` with 0, so there every number of these
/// two gets the same error.
#[test]
fn the_numbers_no_host_here_answers_are_linux_s() {
    assert_eq!(
        (KVM_PRE_FAULT_MEMORY, KVM_ARM_MTE_COPY_TAGS),
        (PRE_FAULT_MEMORY, MTE_COPY_TAGS)
    );
}

/// An attribute call that fails with `ENXIO` says the attribute is absent; any other failure is the call's error
/// ([KVM_HAS_DEVICE_ATTR](https://docs.kernel.org/virt/kvm/api.html#kvm-has-device-attr)).
#[test]
fn only_enxio_says_an_attribute_is_absent() {
    use wcontainers_kvm::Errno;
    let failed =
        |number: Errno| crate::has_attribute(Err(kvm_ioctls::Error::new(number.raw_os_error())));
    assert_eq!(crate::has_attribute(Ok(())), Ok(true));
    assert_eq!(failed(Errno::NXIO), Ok(false));
    for raw in (1..=LAST_ERROR_NUMBER).filter(|&raw| raw != Errno::NXIO.raw_os_error()) {
        let number = Errno::from_raw_os_error(raw);
        assert_eq!(failed(number), Err(number), "error number {raw}");
    }
}

/// The largest error number a Linux call returns, `MAX_ERRNO`
/// ([include/linux/err.h](https://github.com/torvalds/linux/blob/v7.0/include/linux/err.h)).
const LAST_ERROR_NUMBER: i32 = 4095;

/// A slot keeps a hold of the memory it is given for as long as it has pages, and none once a call of either kind
/// takes it away with a size of 0, whether or not the call names the memory.
#[test]
fn a_slot_holds_its_memory_until_it_is_taken_away() {
    use crate::DirectKvm;
    use std::sync::Arc;
    use wcontainers_kvm::Kvm;
    let kvm = DirectKvm;
    let system = kvm.open().expect("this host has KVM");
    let vm = kvm.create_vm(&system, u64::MIN).expect("a VM");
    let memory = kvm.create_user_memory(PAGES).expect("a memory");
    let held = || Arc::strong_count(&memory.mapping) - 1;
    let size = PAGES as u64;
    let region2 = |memory_size, memory| {
        kvm.set_user_memory_region2(&vm, SLOT, 0, ADDRESS, memory_size, memory, None, 0)
    };
    kvm.set_user_memory_region(&vm, SLOT, 0, ADDRESS, Some(&memory))
        .expect("the memory as a slot");
    assert_eq!(held(), 1);
    region2(0, Some(&memory)).expect("the slot taken away, naming its memory");
    assert_eq!(held(), 0);
    region2(size, Some(&memory)).expect("the memory as a slot of the second kind");
    assert_eq!(held(), 1);
    region2(0, None).expect("the slot taken away");
    assert_eq!(held(), 0);
}

/// The bytes of the slot's memory, its slot and its guest address.
const PAGES: usize = 1 << 16;
const SLOT: u32 = 3;
const ADDRESS: u64 = 1 << 32;

/// The user memory's file is closed on exec, so that no child keeps the guest's memory, holds the length, and is
/// sealed against shrinking and nothing more
/// ([memfd_create(2)](https://man7.org/linux/man-pages/man2/memfd_create.2.html),
/// [fcntl(2)](https://man7.org/linux/man-pages/man2/fcntl.2.html)).
#[test]
fn the_memory_file_is_closed_on_exec_and_sealed_against_shrinking_only() {
    let file = crate::create_memory_file(PAGES).expect("a memory file");
    assert_eq!(
        rustix::io::fcntl_getfd(&file),
        Ok(rustix::io::FdFlags::CLOEXEC)
    );
    assert_eq!(
        rustix::fs::fcntl_get_seals(&file),
        Ok(rustix::fs::SealFlags::SHRINK)
    );
    assert_eq!(
        rustix::fs::fstat(&file).map(|status| status.st_size),
        Ok(i64::try_from(PAGES).expect("a length a file holds"))
    );
}
