//! What a run's handler does with a signal at each part of a run, as the record of its signal stack places them.

use crate::{Handling, RUN_STOP_SIGNAL, SignalStackRecord, handling};

/// Where the parts of a made-up run lie: its entry, its last instruction the breakpoint that resumes, and its exit.
const ENTRY_FIRST: u64 = 0x1000;
const RESUME: u64 = 0x1040;
const EXIT_FIRST: u64 = 0x2000;
const EXIT_END: u64 = 0x2010;
/// An address of the run's instructions, outside every part of its own.
const INSTRUCTIONS: u64 = 0x9000;
/// No fault: no address, syndrome or code.
const NO_FAULT: (u64, u64, i32) = (0, 0, 0);

fn running() -> SignalStackRecord {
    SignalStackRecord {
        own: 0,
        running: 1,
        pending: 0,
        entry_first: ENTRY_FIRST,
        exit_first: EXIT_FIRST,
        exit_end: EXIT_END,
        abort: 0,
        saved: 0,
        resume: RESUME,
    }
}

/// Only the breakpoint at the resume's place resumes: a stop that lands there came before the instructions started,
/// so the run ends before them, as at any other place of its entry; a breakpoint elsewhere in the entry is not the
/// run's.
#[test]
fn only_the_resume_s_breakpoint_resumes_and_a_stop_there_ends_the_run_before_its_instructions() {
    let record = running();
    let stop = RUN_STOP_SIGNAL.as_raw();
    let cases = [
        (libc::SIGTRAP, RESUME, Handling::Resume),
        (stop, RESUME, Handling::Abort),
        (stop, ENTRY_FIRST, Handling::Abort),
        (libc::SIGTRAP, ENTRY_FIRST, Handling::Earlier),
        (
            stop,
            INSTRUCTIONS,
            Handling::End {
                address: 0,
                detail: 0,
            },
        ),
    ];
    for (signal, pc, wanted) in cases {
        assert_eq!(
            handling(signal, pc, 0, Some(&record), NO_FAULT),
            wanted,
            "signal {signal} at {pc:#x}"
        );
    }
}

/// A breakpoint at any other place past the resume's, as a `brk` in the run's instructions or a SIGTRAP sent to the
/// thread, ends the run there with its address and no detail: it never resumes.
#[test]
fn a_breakpoint_past_the_resume_s_place_ends_the_run() {
    let record = running();
    let sent = (0, 0, libc::SI_TKILL);
    let breakpoint = (INSTRUCTIONS, 0, libc::TRAP_BRKPT);
    let cases = [
        (RESUME + 4, sent, 0),
        (INSTRUCTIONS, sent, 0),
        (INSTRUCTIONS, breakpoint, INSTRUCTIONS),
        (EXIT_END, breakpoint, INSTRUCTIONS),
    ];
    for (pc, fault, address) in cases {
        assert_eq!(
            handling(libc::SIGTRAP, pc, 0, Some(&record), fault),
            Handling::End { address, detail: 0 },
            "a breakpoint at {pc:#x}"
        );
    }
}
