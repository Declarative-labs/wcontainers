//! What crosses both glues of @FOLDER@, held to the header's own names.
//!
//! C stands between the calling glue and the serving glue (documented.c, against the Windows headers): it finds each entry of each table, and
//! each field of each structure, by its documented name, and notes what it reads there. The suite's drive of the recorder is made through both
//! glues and it, and each value C read is the one the implementation received or answered: two entries of a table, or two fields of a
//! structure, in each other's place in both glues are right between the glues, and wrong here.

use wcontainers_component_object_model_conformance::answers::Logs;
use wcontainers_component_object_model_conformance::documented::lines_of;
use wcontainers_component_object_model_direct::Raw;
use @DIRECT@::{Library, @SYSTEM@, exports};

#[expect(unsafe_code, reason = "the C between the glues, its functions named for the exports they stand for (documented.c)")]
unsafe extern "system" {
@DECLARED@}

#[expect(unsafe_code, reason = "the C between the glues: its notes, read a character at a time, and the serving glue's exports it calls (between.h)")]
unsafe extern "C" {
    safe fn between_export(at: u32, entry: *const core::ffi::c_void);
    safe fn between_noted() -> usize;
    safe fn between_character(at: usize) -> u8;
    safe fn between_full() -> i32;
    safe fn between_forget();
}

/// The recorder's logs, each call's followed by what C read of it.
const LOGS: Logs = Logs { logged: forgetting_logged, since: since_with_notes, calls: @RECORDER@::calls, lists: @RECORDER@::answer_lists_of };

/// Returns how many lines the recorder logged, C's notes so far forgotten.
fn forgetting_logged() -> usize {
    between_forget();
    @RECORDER@::arguments_logged()
}

fn since_with_notes(from: usize) -> Vec<String> {
    assert_eq!(between_full(), 0, "C's notes hold no more");
    let notes: Vec<u8> = (0..between_noted()).map(|at| between_character(at)).collect();
    @RECORDER@::received_since(from).into_iter().chain(lines_of(&notes)).collect()
}

#[test]
fn every_value_that_crosses_is_what_its_documented_name_reads() {
    let library = exports(@VALUE@);
@EXPORTS@    #[expect(unsafe_code, reason = "the C between the glues, each of its exports the one of the library's of that name")]
    // SAFETY: each entry is C's function of the export's documented signature, which calls the serving glue's own export of that name.
    let api = unsafe { @SYSTEM@::new(Library { @FIELDS@ }) };
    assert_eq!(@SUITE@::drives::misread_by_the_header(&@SUITE@::suite(), api, LOGS), Vec::<String>::new());
}
@TAKEN@
