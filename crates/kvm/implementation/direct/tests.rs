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
