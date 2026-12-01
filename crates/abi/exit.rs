//! Why a guest thread came back from the CPU side, and how the kernel sends it off again.

/// How many argument registers a system call has on arm64 and x86-64: x0 to x5, and rdi, rsi,
/// rdx, r10, r8, r9 (<https://man7.org/linux/man-pages/man2/syscall.2.html>).
pub const SYSTEM_CALL_ARGUMENT_COUNT: usize = 6;

/// A system call's number as the guest's number register holds it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SystemCallNumber(pub u64);

/// One system call as the guest made it: the number from x8 and the raw values from x0 to x5.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SystemCallRequest {
    pub number: SystemCallNumber,
    pub arguments: [u64; SYSTEM_CALL_ARGUMENT_COUNT],
}

/// What a memory access was trying to do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Access {
    Read,
    Write,
    /// Running code from the page.
    Execute,
}

/// Why a thread came back. Its registers on the CPU side are exact, with `pc` at the instruction named
/// below, unless the variant says otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// The guest ran a system call instruction. `pc` is the instruction after it.
    Syscall(SystemCallRequest),
    /// The stop flag was raised. The CPU side has already cleared it.
    Stop,
    /// An access the page's permissions do not allow. `pc` is the instruction that tried.
    MemoryFault { address: u64, access: Access },
    /// An access outside the whole address space, stopped by the host's engine. The registers are lost, so
    /// the process can only be killed; no handler may run.
    MemoryFaultWithoutRegisters,
    /// Something the CPU requires to be aligned was not: a load or store through a stack pointer that is not
    /// a multiple of 16 (`pc` is that instruction, `address` the stack pointer), or a jump to an address
    /// that is not a multiple of 4 (`pc` and `address` are that address). Linux sends SIGBUS, BUS_ADRALN.
    AlignmentFault { address: u64 },
    /// An instruction the CPU we present does not have. `pc` is that instruction.
    IllegalInstruction,
    /// A breakpoint instruction (`brk`), with its 16 bit comment field. `pc` is that instruction.
    Breakpoint { comment: u16 },
}
