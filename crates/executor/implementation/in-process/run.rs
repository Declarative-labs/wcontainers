//! Form I's runs of translated instructions on a thread of this process (docs/native-without-virtual-machine.md section 5):
//! the floor, whose every entry at the in-process way's [`IN_PROCESS_ENTRIES`] ends a run, and a thread's frame, whose
//! own words are the thread's register page and the words after it.

use std::sync::OnceLock;

use rustix::io::Errno;
use wcontainers_arm64::Way;
use wcontainers_arm64::thread_state::{PAGE, RegisterPage, SCRATCH};
use wcontainers_arm64::way::{
    AFTER_PAGE_WORDS, BASE, IN_PROCESS_ENTRIES, IN_PROCESS_WITHHELD_AT, PROCESS_ENTRY_BYTES,
};
use wcontainers_executor_arm64_stop::{
    AfterPage, FloatStatus, GENERAL, GuestState, Interrupted, Taken, in_process,
};
use wcontainers_linux_process::{
    Arm64Registers, EXIT_BYTES, EXIT_SCRATCH_REGISTER, Entry, FRAME_REGISTER, GENERAL_REGISTERS,
    LinuxProcess, RUN_FRAME_WORDS, RunEnd, RunFrame, VECTOR_REGISTERS, WINDOW_BASE_REGISTER,
};
use wcontainers_linux_process_direct::{
    DirectInstructionMapping, DirectLinuxProcess, DirectRunThread,
};

use crate::memory::GUEST_PAGE;

/// The page the floor's entries are in.
const FLOOR_PAGE: u64 = IN_PROCESS_ENTRIES & !(GUEST_PAGE - 1);
/// The bytes of an instruction: the branch into the floor is the one before its link.
const INSTRUCTION_BYTES: u64 = wcontainers_processor_architecture_arm64::INSTRUCTION_SIZE;
/// The register page's address in the hardware a piece is entered with: none, since the run itself puts its frame's
/// address there.
const FRAME_SET_BY_THE_RUN: u64 = 0;
/// Where the words after the register page start, in the frame's own words: right after the page's, as the way has
/// them (`IN_PROCESS_WITHHELD_AT` is the page's size).
const AFTER_PAGE_AT: usize = IN_PROCESS_WITHHELD_AT / size_of::<u64>();

// The way's instructions find their page in x28 and the window's base in x24, and call the floor through x30,
// keeping t in x23, as the exits do; an exit is one entry long; the page and the words after it are the frame's own.
const _: () = assert!(
    FRAME_REGISTER == PAGE
        && WINDOW_BASE_REGISTER == BASE
        && EXIT_SCRATCH_REGISTER == SCRATCH
        && EXIT_BYTES as u64 == PROCESS_ENTRY_BYTES
        && GENERAL_REGISTERS == GENERAL
        && AFTER_PAGE_AT + AFTER_PAGE_WORDS <= RUN_FRAME_WORDS
);

/// The floor of this process: a page of exits where the in-process way's instructions call its entries.
#[derive(Debug)]
pub struct Floor {
    _exits: DirectInstructionMapping,
}

static FLOOR: OnceLock<Result<Floor, Errno>> = OnceLock::new();

/// This process's floor, mapped on first use: `EEXIST` where something else holds its page.
pub fn floor() -> Result<&'static Floor, Errno> {
    FLOOR
        .get_or_init(|| {
            let linux = DirectLinuxProcess;
            let exits = linux
                .exit_instructions()
                .repeat(GUEST_PAGE as usize / EXIT_BYTES);
            // The floor's window is none, since no run starts in it: its exits are reached only by a branch from a
            // piece, as displaced instructions.
            linux
                .map_instructions(
                    FLOOR_PAGE as usize,
                    &exits,
                    core::ops::Range::default(),
                    true,
                )
                .map(|exits| Floor { _exits: exits })
        })
        .as_ref()
        .map_err(|error| *error)
}

/// Where a run ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Exit {
    /// A call into the floor, with its code.
    Call(u16),
    /// An exit at no entry of the floor, which translated instructions never reach.
    Elsewhere,
    /// The host refused the run: its stack pointer is not one the piece may start with, or a resume had nothing to go
    /// on from.
    Refused,
    /// The stop came before the instructions started: the thread is as it was entered.
    NotEntered,
    /// The stop came while the instructions ran, at the hardware's pc.
    Stopped,
    /// The stop came inside an exit before it changed a register: a resume makes the call.
    CallStopped,
    /// An exception of the instructions, at the hardware's pc.
    Taken(Taken),
}

/// A thread of form I: its frame, which holds its registers between runs, on a host thread prepared to run code.
#[derive(Debug)]
pub struct InProcessThread {
    linux: DirectLinuxProcess,
    frame: Box<RunFrame>,
    host: DirectRunThread,
}

impl InProcessThread {
    /// A thread whose registers are all zero, run on this host thread; refused where the floor cannot be mapped or
    /// this host thread already runs one.
    pub fn new() -> Result<Self, Errno> {
        floor()?;
        let linux = DirectLinuxProcess;
        Ok(Self {
            host: linux.prepare_run_thread()?,
            linux,
            frame: Box::default(),
        })
    }

    /// Makes the thread go on from the guest's `state` for `way`, at the first instruction of the piece it next starts;
    /// its vector registers and thread pointer stay as they are.
    pub fn enter(&mut self, way: Way, state: &GuestState, page: RegisterPage, float: &FloatStatus) {
        let (hardware, page, after) =
            in_process::rejoin(way, state, page, float, FRAME_SET_BY_THE_RUN);
        self.set_hardware(&hardware);
        self.set_page(&page);
        self.frame.words[AFTER_PAGE_AT..AFTER_PAGE_AT + AFTER_PAGE_WORDS].copy_from_slice(&after);
    }

    /// Runs the piece's instructions from its first one, or from where they last called the floor, until they call
    /// the floor, take an exception or are stopped; a stop inside an exit, or before the instructions start, goes on,
    /// and an interrupt it was sent for is seen after the piece.
    pub fn run(&mut self, instructions: &DirectInstructionMapping, entry: Entry) -> Exit {
        let mut entry = entry;
        loop {
            let end =
                self.linux
                    .run_instructions(&mut self.host, instructions, entry, &mut self.frame);
            match going_on(entry, ended(&mut self.frame.registers, end)) {
                Ok(next) => entry = next,
                Err(exit) => return exit,
            }
        }
    }

    /// The address of the thread's frame, which a run keeps in its frame register.
    #[cfg(test)]
    pub fn frame_address(&self) -> u64 {
        core::ptr::from_ref(&*self.frame).addr() as u64
    }

    /// The hardware as the thread left it, its pc at its branch into the floor after a call.
    pub fn hardware(&self) -> Interrupted {
        let registers = &self.frame.registers;
        Interrupted {
            x: registers.x,
            sp: registers.sp,
            pc: registers.pc,
            state: registers.nzcv,
            fpsr: registers.fpsr as u32,
            fpcr: registers.fpcr as u32,
        }
    }

    fn set_hardware(&mut self, hardware: &Interrupted) {
        let registers = &mut self.frame.registers;
        registers.x = hardware.x;
        registers.sp = hardware.sp;
        registers.pc = hardware.pc;
        registers.nzcv = hardware.state;
        registers.fpsr = hardware.fpsr.into();
        registers.fpcr = hardware.fpcr.into();
    }

    /// The thread's register page.
    pub fn page(&self) -> RegisterPage {
        let mut words = self.frame.words.iter().copied();
        let mut next = || words.next().unwrap_or_default();
        let mut page = RegisterPage::default();
        for word in page.withheld.iter_mut().chain(&mut page.saved) {
            *word = next();
        }
        page.link = next();
        page.set_exclusive([next(), next(), next(), next()]);
        page
    }

    fn set_page(&mut self, page: &RegisterPage) {
        let words = (page.withheld.iter().chain(&page.saved))
            .copied()
            .chain([page.link])
            .chain(page.exclusive());
        for (into, word) in self.frame.words.iter_mut().zip(words) {
            *into = word;
        }
    }

    /// The words after the register page.
    pub fn after(&self) -> AfterPage {
        let mut after = [0; AFTER_PAGE_WORDS];
        after.copy_from_slice(&self.frame.words[AFTER_PAGE_AT..AFTER_PAGE_AT + AFTER_PAGE_WORDS]);
        after
    }

    /// The vector registers.
    pub fn vectors(&self) -> [u128; VECTOR_REGISTERS] {
        self.frame.registers.v
    }

    pub fn set_vectors(&mut self, vectors: [u128; VECTOR_REGISTERS]) {
        self.frame.registers.v = vectors;
    }

    /// The thread pointer, TPIDR_EL0.
    pub fn thread_pointer(&self) -> u64 {
        self.frame.registers.tpidr_el0
    }

    pub fn set_thread_pointer(&mut self, pointer: u64) {
        self.frame.registers.tpidr_el0 = pointer;
    }
}

/// How a piece entered at `entry` goes on after a run that ended at `exit`: a stop inside an exit resumes, so that
/// the call is made once; a stop before the instructions started enters them as that run would have; any other end
/// is the piece's.
fn going_on(entry: Entry, exit: Exit) -> Result<Entry, Exit> {
    match exit {
        Exit::CallStopped => Ok(Entry::Resume),
        Exit::NotEntered => Ok(entry),
        exit => Err(exit),
    }
}

/// Where a run that ended so ended, with the `registers` it left; a call's pc is made its branch into the floor.
fn ended(registers: &mut Arm64Registers, end: RunEnd) -> Exit {
    match end {
        // As every way gives a call to the stop crate: the pc at the branch into the floor, not after it.
        RunEnd::Exit(exit) => {
            registers.pc -= INSTRUCTION_BYTES;
            call_at(exit)
        }
        RunEnd::Refused => Exit::Refused,
        RunEnd::NotEntered => Exit::NotEntered,
        RunEnd::Stopped if registers.pc & !(GUEST_PAGE - 1) == FLOOR_PAGE => Exit::CallStopped,
        RunEnd::Stopped => Exit::Stopped,
        RunEnd::Fault {
            address,
            write,
            alignment,
        } => {
            // The stop crate tells an alignment fault through the stack pointer by the access's operand.
            Exit::Taken(Taken::Access {
                alignment,
                fault: address,
                write,
            })
        }
        RunEnd::Raised(_) => Exit::Taken(Taken::Other),
    }
}

/// Where a run that ended at the exit at `exit` ended.
fn call_at(exit: u64) -> Exit {
    match exit
        .checked_sub(IN_PROCESS_ENTRIES)
        .filter(|offset| offset.is_multiple_of(PROCESS_ENTRY_BYTES))
        .and_then(|offset| u16::try_from(offset / PROCESS_ENTRY_BYTES).ok())
    {
        Some(code) => Exit::Call(code),
        None => Exit::Elsewhere,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The address of a `blr` into the floor, the address after it, the exit it calls, and that exit's code.
    ///
    /// The `blr` links the address after it, each A64 instruction being four bytes
    /// ([Arm ARM, C6.2 BLR](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/BLR--Branch-with-link-to-register-)).
    const BRANCH: u64 = 0x4_0010;
    const AFTER_BRANCH: u64 = 0x4_0014;
    const A64_INSTRUCTION: usize = 4;
    const EXIT_CODE: u16 = 3;
    const EXIT: u64 = IN_PROCESS_ENTRIES + EXIT_CODE as u64 * PROCESS_ENTRY_BYTES;
    /// The link register, which holds the address after a call into the floor.
    const LINK: usize = GENERAL - 1;

    /// The registers a call into the floor leaves at `pc`, x30 the address after its `blr`.
    fn called(pc: u64) -> Arm64Registers {
        let mut registers = Arm64Registers {
            pc,
            ..Arm64Registers::default()
        };
        registers.x[LINK] = AFTER_BRANCH;
        registers
    }

    /// A call's pc is its `blr` where its run ended at the exit; a stop inside the exit, at any of its instructions,
    /// is one a resume goes on from, the registers as it left them; a stop in the piece is the piece's.
    #[test]
    fn a_call_s_pc_is_its_branch_and_a_stop_inside_its_exit_is_resumed() {
        let mut registers = called(AFTER_BRANCH);
        assert_eq!(
            ended(&mut registers, RunEnd::Exit(EXIT)),
            Exit::Call(EXIT_CODE)
        );
        assert_eq!(registers.pc, BRANCH);
        for at in (EXIT..EXIT + PROCESS_ENTRY_BYTES).step_by(A64_INSTRUCTION) {
            let mut registers = called(at);
            assert_eq!(
                ended(&mut registers, RunEnd::Stopped),
                Exit::CallStopped,
                "{at:#x}"
            );
            assert_eq!(registers, called(at), "{at:#x}");
        }
        let mut registers = called(BRANCH);
        assert_eq!(ended(&mut registers, RunEnd::Stopped), Exit::Stopped);
        assert_eq!(registers.pc, BRANCH);
    }

    /// A stop inside an exit goes on by a resume whichever entry the run had, so that the instruction before it is not
    /// run again; a stop before the instructions keeps the entry; every other end is returned as it is.
    #[test]
    fn a_stop_inside_an_exit_resumes_and_one_before_the_instructions_enters_again() {
        for entry in [Entry::Start, Entry::Resume] {
            assert_eq!(going_on(entry, Exit::CallStopped), Ok(Entry::Resume));
            assert_eq!(going_on(entry, Exit::NotEntered), Ok(entry));
            for exit in [
                Exit::Call(EXIT_CODE),
                Exit::Elsewhere,
                Exit::Refused,
                Exit::Stopped,
                Exit::Taken(Taken::Other),
            ] {
                assert_eq!(going_on(entry, exit), Err(exit), "{exit:?}");
            }
        }
    }
}
