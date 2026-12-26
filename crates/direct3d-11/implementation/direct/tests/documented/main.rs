//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What crosses both glues of direct3d-11, held to the header's own names.
//!
//! C stands between the calling glue and the serving glue (documented.c, against the Windows headers): it finds each entry of each table, and
//! each field of each structure, by its documented name, and notes what it reads there. The suite's drive of the recorder is made through both
//! glues and it, and each value C read is the one the implementation received or answered: two entries of a table, or two fields of a
//! structure, in each other's place in both glues are right between the glues, and wrong here.

use wcontainers_component_object_model_conformance::answers::Logs;
use wcontainers_component_object_model_conformance::documented::{entries_misplaced, lines_of};
use wcontainers_component_object_model_direct::Raw;
use wcontainers_direct3d_11_direct::{Library, SystemDirect3D11, exports};

#[expect(
    unsafe_code,
    reason = "the C between the glues, its functions named for the exports they stand for (documented.c)"
)]
unsafe extern "system" {
    #[link_name = "between_D3D11CreateDevice"]
    fn between_d_3d11_create_device(
        adapter: Raw,
        driver_type: i32,
        software: usize,
        flags: u32,
        feature_levels: *const u8,
        feature_levels_: u32,
        sdk_version: u32,
        device: *mut Raw,
        feature_level: *mut u8,
        immediate_context: *mut Raw,
    ) -> i32;
    #[link_name = "between_D3D11CreateDeviceAndSwapChain"]
    fn between_d_3d11_create_device_and_swap_chain(
        adapter: Raw,
        driver_type: i32,
        software: usize,
        flags: u32,
        feature_levels: *const u8,
        feature_levels_: u32,
        sdk_version: u32,
        swap_chain_desc: *const u8,
        swap_chain: *mut Raw,
        device: *mut Raw,
        feature_level: *mut u8,
        immediate_context: *mut Raw,
    ) -> i32;
}

#[expect(
    unsafe_code,
    reason = "the C between the glues: its notes, read a character at a time, and the serving glue's exports it calls (between.h)"
)]
unsafe extern "C" {
    safe fn between_export(at: u32, entry: *const core::ffi::c_void);
    safe fn between_noted() -> usize;
    safe fn between_character(at: usize) -> u8;
    safe fn between_full() -> i32;
    safe fn between_forget();
    safe fn between_tables();
}

/// Held by each test while it reads C's notes, which are the whole process's.
static NOTES: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Returns C's notes since they were last forgotten, a line each.
fn noted() -> Vec<String> {
    assert_eq!(between_full(), 0, "C's notes hold no more");
    lines_of(
        &(0..between_noted())
            .map(|at| between_character(at))
            .collect::<Vec<u8>>(),
    )
}

/// The recorder's logs, each call's followed by what C read of it.
const LOGS: Logs = Logs {
    logged: forgetting_logged,
    since: since_with_notes,
    calls: wcontainers_direct3d_11_recorder::calls,
    lists: wcontainers_direct3d_11_recorder::answer_lists_of,
};

/// Returns how many lines the recorder logged, C's notes so far forgotten.
fn forgetting_logged() -> usize {
    between_forget();
    wcontainers_direct3d_11_recorder::arguments_logged()
}

fn since_with_notes(from: usize) -> Vec<String> {
    wcontainers_direct3d_11_recorder::received_since(from)
        .into_iter()
        .chain(noted())
        .collect()
}

#[test]
fn every_value_that_crosses_is_what_its_documented_name_reads() {
    let _alone = NOTES.lock();
    let library = exports(recorder());
    between_export(0, library.d_3d11_create_device as *const core::ffi::c_void);
    between_export(
        1,
        library.d_3d11_create_device_and_swap_chain as *const core::ffi::c_void,
    );
    #[expect(
        unsafe_code,
        reason = "the C between the glues, each of its exports the one of the library's of that name"
    )]
    // SAFETY: each entry is C's function of the export's documented signature, which calls the serving glue's own export of that name.
    let api = unsafe {
        SystemDirect3D11::new(Library {
            d_3d11_create_device: between_d_3d11_create_device,
            d_3d11_create_device_and_swap_chain: between_d_3d11_create_device_and_swap_chain,
        })
    };
    assert_eq!(
        wcontainers_direct3d_11_conformance::drives::misread_by_the_header(
            &wcontainers_direct3d_11_conformance::suite(),
            api,
            LOGS
        ),
        Vec::<String>::new()
    );
}

/// Each entry of each table lies where the header puts the method of its name, whether a call reaches it or the glue refuses it.
#[test]
fn every_entry_of_every_table_lies_where_the_header_puts_it() {
    let _alone = NOTES.lock();
    between_forget();
    between_tables();
    assert_eq!(
        entries_misplaced(
            &[
                wcontainers_direct3d_common_direct::ENTRIES,
                wcontainers_directx_graphics_infrastructure_direct::ENTRIES,
                wcontainers_direct3d_11_direct::ENTRIES
            ],
            &noted()
        ),
        Vec::<String>::new()
    );
}

/// Returns the recorder, whose getters of a bound object answer one from now on.
fn recorder() -> wcontainers_direct3d_11_recorder::Recorder {
    wcontainers_direct3d_11_recorder::answer_bound(true);
    wcontainers_direct3d_11_recorder::Recorder
}
