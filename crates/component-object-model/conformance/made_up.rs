//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! An implementation of three of Direct3D 11's methods, made up for the tests of the drives, and the suite that drives it.
//!
//! It is right, or wrong in one thing; called directly, or as two glues would serve it, with a limit on the one list it takes. Its logs are
//! each test's own.
#![cfg(test)]

use std::cell::{Cell, RefCell};

use wcontainers_memory_write_logs::memory_writer::MemoryWriter as _;
use wcontainers_memory_write_logs_atomic_invariant::MemoryWriter;
use wcontainers_volatile_bytes::{VolatileBytes as _, VolatileBytesMut as _};

use super::answers::{Answers, Logs, SuiteBytes, bytes, one_call, one_limit};
use super::drives::{ObjectsMade, Suite};
use super::known::KnownValues;
use super::whole::ANSWERED;
use super::{Driven, limit_label};

/// The methods it has, and the kinds of the objects they are called on.
pub(crate) const PRIORITY: &str = "ID3D11Resource::GetEvictionPriority";
pub(crate) const DATA: &str = "ID3D11Device::SetPrivateData";
pub(crate) const CERTIFICATE: &str = "ID3D11CryptoSession::GetCertificate";
const BUFFER: &str = "direct3d_11::Buffer";
const DEVICE: &str = "direct3d_11::Device";
const SESSION: &str = "direct3d_11::CryptoSession";

/// The most bytes `DATA` takes through the glues, and what a glue answers of more.
pub(crate) const MOST: usize = 4;
pub(crate) const REFUSED: &str = "Err(HResult(-2147024809))";
/// What is limited, as the suite says it.
pub(crate) const LIMITED: &str = "count DataSize";
/// A failure of the made-up implementation's own, and another method's.
const FAILURES: [&str; 2] = ["Err(HResult(-7))", "Err(HResult(-8))"];
/// A call its glue makes of its own before each of `PRIORITY` and `DATA`.
pub(crate) const EXTRA: &str = "ID3D11Multithread::SetMultithreadProtected(b_mt_protect=true)";

/// The one thing an implementation made up here is wrong in.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(crate) enum Wrong {
    #[default]
    Nothing,
    /// A call panics.
    Panics,
    /// No object is made, so that no call is.
    MakesNothing,
    /// `PRIORITY` answers one more, or a zero.
    AnswersAnother,
    AnswersZero,
    /// `CERTIFICATE` writes other bytes, or answers what no method does.
    WritesAnother,
    /// `DATA` receives its last byte as another.
    ReceivesAnother,
    /// The last call is not made.
    LeavesOneOut,
    /// The log of calls holds no call of `DATA`, or of `PRIORITY` after the first.
    LogsNoCall,
    LogsOneCallAlone,
    /// `DATA` at the limit does not reach the implementation; past it, it is not called, or it does, or answers otherwise.
    RefusesTheLimit,
    LimitNotDriven,
    TakesMore,
    AnswersMoreOtherwise,
    /// Asked to fail, it does not; or `CERTIFICATE` fails as `DATA` does.
    NeverFails,
    FailsAsAnother,
}

/// An implementation, or what two glues make of it.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct MadeUp {
    pub(crate) wrong: Wrong,
    /// Whether it is served and called through glues, which take at most `MOST` bytes and make a call of their own.
    pub(crate) glued: bool,
}

thread_local! {
    static RECEIVED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static CALLED: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    static NOTHING: Cell<bool> = const { Cell::new(false) };
    static FAILING: Cell<bool> = const { Cell::new(false) };
}

/// Has every implementation of this thread answer nothing, or each method that may fail fail.
pub(crate) fn answer_nothing(nothing: bool) {
    NOTHING.set(nothing);
}

pub(crate) fn answer_failures(failing: bool) {
    FAILING.set(failing);
}

pub(crate) const LOGS: Logs = Logs {
    logged: || RECEIVED.with_borrow(Vec::len),
    since: |from| RECEIVED.with_borrow(|received| received[from..].to_vec()),
    calls: |place| {
        CALLED.with_borrow(|called| {
            called
                .iter()
                .filter(|call| *call == place)
                .cloned()
                .collect()
        })
    },
    lists: |_| {},
};

/// Empties the logs of this thread.
pub(crate) fn forget() {
    RECEIVED.take();
    CALLED.take();
}

impl MadeUp {
    pub(crate) fn wrong(wrong: Wrong) -> MadeUp {
        MadeUp {
            wrong,
            glued: false,
        }
    }

    pub(crate) fn through_glues(wrong: Wrong) -> MadeUp {
        MadeUp { wrong, glued: true }
    }

    /// Logs a call of `place` on the one object of `kind`, with its arguments as text.
    fn log(self, place: &str, arguments: &str, kind: &str) {
        RECEIVED.with_borrow_mut(|received| {
            received.push(format!("{place}({arguments}) on #{kind}@7"))
        });
        let logs = match self.wrong {
            Wrong::LogsNoCall => place != DATA,
            Wrong::LogsOneCallAlone => {
                place != PRIORITY
                    || !CALLED.with_borrow(|called| called.iter().any(|call| call == place))
            }
            _ => true,
        };
        if logs {
            CALLED.with_borrow_mut(|called| called.push(place.to_string()));
        }
    }

    /// Logs the call its glue makes of its own, where it is called through one.
    fn log_extra(self) {
        if self.glued {
            RECEIVED.with_borrow_mut(|received| received.push(format!("{EXTRA} on #{DEVICE}@7")));
        }
    }

    /// Returns the answer of a method that may fail, whose own failure is of `FAILURES` at `own`.
    fn result(self, own: usize) -> String {
        let own = if self.wrong == Wrong::FailsAsAnother {
            0
        } else {
            own
        };
        if FAILING.get() && self.wrong != Wrong::NeverFails {
            FAILURES[own].to_string()
        } else {
            "Ok(())".to_string()
        }
    }

    pub(crate) fn priority(self) -> u32 {
        assert!(self.wrong != Wrong::Panics, "a planted panic");
        self.log_extra();
        self.log(PRIORITY, "", BUFFER);
        let known: u32 = KnownValues::answering(NOTHING.get()).draw();
        match self.wrong {
            Wrong::AnswersAnother => known + 1,
            Wrong::AnswersZero => 0,
            _ => known,
        }
    }

    pub(crate) fn set_data(self, data: &[u8]) -> String {
        let most = if self.wrong == Wrong::RefusesTheLimit {
            MOST - 1
        } else {
            MOST
        };
        if self.glued && data.len() > most && self.wrong != Wrong::TakesMore {
            return if self.wrong == Wrong::AnswersMoreOtherwise && data.len() > MOST {
                FAILURES[0]
            } else {
                REFUSED
            }
            .to_string();
        }
        self.log_extra();
        let mut data = data.to_vec();
        if self.wrong == Wrong::ReceivesAnother
            && let Some(last) = data.last_mut()
        {
            *last += 1;
        }
        self.log(DATA, &format!("guid=Guid {{ data1: 2, data2: 3, data3: 4, data4: [5, 6, 7, 8, 9, 10, 11, 12] }}, data=Some({data:?})"), DEVICE);
        self.result(0)
    }

    fn certificate(self, certificate: &mut SuiteBytes) -> String {
        let length = usize::try_from(certificate.len()).unwrap_or_default();
        self.log(
            CERTIFICATE,
            &format!("certificate=\"{length} bytes\""),
            SESSION,
        );
        let salt = super::known::FIRST_NUMBER + usize::from(self.wrong == Wrong::WritesAnother);
        let known: Vec<u8> = (0..length)
            .map(|at| u8::try_from(super::known_byte(salt, at)).unwrap_or_default())
            .collect();
        if !NOTHING.get() {
            certificate.write_at(&mut MemoryWriter::new(), 0, &known);
        }
        self.result(1)
    }
}

/// Returns the suite of the three methods, each a call of its own on one object of its kind.
pub(crate) fn suite() -> Suite<MadeUp, MadeUp> {
    Suite {
        alias: "direct3d_11",
        limits: &[(DATA, LIMITED, Some(REFUSED), false)],
        objects: |api| api,
        make_many: |_| {},
        ask_all,
        drive,
        drive_limits,
        objects_made,
    }
}

/// Asks each object held which it is: another buffer, then the one `PRIORITY` is called on.
fn ask_all(_: &MadeUp) {
    RECEIVED.with_borrow_mut(|received| {
        received
            .extend([3, 7].map(|object| format!("ID3D11Resource::GetType() on #{BUFFER}@{object}")))
    });
}

fn objects_made(_: &MadeUp) -> ObjectsMade {
    vec![
        (BUFFER, 2, "ID3D11Device::CreateBuffer"),
        (DEVICE, 2, "D3D11CreateDevice"),
        (SESSION, 1, ""),
    ]
}

/// Notes the answer `shown` of a call labeled `label`, and `place`'s among those compared.
fn note(answers: &Answers, label: &str, place: &str, shown: &str) -> bool {
    answers.every(format!("{label}{ANSWERED}{shown}"));
    answers.push(format!("{place}{ANSWERED}{shown}"));
    true
}

fn drive(api: &MadeUp, answers: &Answers) -> Driven {
    assert!(super::driving(), "a drive holds the process alone");
    let mut driven = Driven::default();
    let makes = api.wrong != Wrong::MakesNothing;
    one_call(
        &mut driven,
        answers,
        &format!("{PRIORITY} on {BUFFER}"),
        true,
        |label| makes && note(answers, label, PRIORITY, &api.priority().to_string()),
    );
    one_call(
        &mut driven,
        answers,
        &format!("{DATA} on {DEVICE}"),
        true,
        |label| makes && note(answers, label, DATA, &api.set_data(&[21, 22])),
    );
    if api.wrong != Wrong::LeavesOneOut {
        one_call(
            &mut driven,
            answers,
            &format!("{CERTIFICATE} on {SESSION}"),
            true,
            |label| {
                if !makes {
                    return false;
                }
                let mut lent = bytes();
                note(answers, label, CERTIFICATE, &api.certificate(&mut lent));
                answers.bytes(CERTIFICATE, &lent);
                true
            },
        );
    }
    driven
}

fn drive_limits(api: &MadeUp, answers: &Answers, past: bool, lists: fn(Option<u32>)) -> Driven {
    let mut driven = Driven::default();
    lists(None);
    if past && api.wrong == Wrong::LimitNotDriven {
        return driven;
    }
    let data = vec![9; MOST + usize::from(past)];
    one_limit(&mut driven, answers, &limit_label(DATA, LIMITED), || {
        assert!(api.wrong != Wrong::Panics, "a planted panic");
        answers.push(format!("{DATA}{ANSWERED}{}", api.set_data(&data)));
    });
    driven
}
