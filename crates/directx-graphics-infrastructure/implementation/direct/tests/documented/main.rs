//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What crosses both glues of directx-graphics-infrastructure, held to the header's own names.
//!
//! C stands between the calling glue and the serving glue (documented.c, against the Windows headers): it finds each entry of each table, and
//! each field of each structure, by its documented name, and notes what it reads there. The suite's drive of the recorder is made through both
//! glues and it, and each value C read is the one the implementation received or answered: two entries of a table, or two fields of a
//! structure, in each other's place in both glues are right between the glues, and wrong here.

use wcontainers_component_object_model_conformance::answers::Logs;
use wcontainers_component_object_model_conformance::documented::{entries_misplaced, lines_of};
use wcontainers_component_object_model_direct::Raw;
use wcontainers_directx_graphics_infrastructure_direct::{
    Library, SystemDirectXGraphicsInfrastructure, exports,
};

#[expect(
    unsafe_code,
    reason = "the C between the glues, its functions named for the exports they stand for (documented.c)"
)]
unsafe extern "system" {
    #[link_name = "between_CreateDXGIFactory"]
    fn between_create_dxgi_factory(riid: *const u8, factory: *mut Raw) -> i32;
    #[link_name = "between_CreateDXGIFactory1"]
    fn between_create_dxgi_factory1(riid: *const u8, factory: *mut Raw) -> i32;
    #[link_name = "between_CreateDXGIFactory2"]
    fn between_create_dxgi_factory2(flags: u32, riid: *const u8, factory: *mut Raw) -> i32;
    #[link_name = "between_DXGIDeclareAdapterRemovalSupport"]
    fn between_dxgi_declare_adapter_removal_support() -> i32;
    #[link_name = "between_DXGIDisableVBlankVirtualization"]
    fn between_dxgi_disable_v_blank_virtualization() -> i32;
    #[link_name = "between_DXGIGetDebugInterface1"]
    fn between_dxgi_get_debug_interface1(flags: u32, riid: *const u8, debug: *mut Raw) -> i32;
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
    calls: wcontainers_directx_graphics_infrastructure_recorder::calls,
    lists: wcontainers_directx_graphics_infrastructure_recorder::answer_lists_of,
};

/// Returns how many lines the recorder logged, C's notes so far forgotten.
fn forgetting_logged() -> usize {
    between_forget();
    wcontainers_directx_graphics_infrastructure_recorder::arguments_logged()
}

fn since_with_notes(from: usize) -> Vec<String> {
    wcontainers_directx_graphics_infrastructure_recorder::received_since(from)
        .into_iter()
        .chain(noted())
        .collect()
}

#[test]
fn every_value_that_crosses_is_what_its_documented_name_reads() {
    let _alone = NOTES.lock();
    let library = exports(wcontainers_directx_graphics_infrastructure_recorder::Recorder);
    between_export(0, library.create_dxgi_factory as *const core::ffi::c_void);
    between_export(1, library.create_dxgi_factory1 as *const core::ffi::c_void);
    between_export(2, library.create_dxgi_factory2 as *const core::ffi::c_void);
    between_export(
        3,
        library.dxgi_declare_adapter_removal_support as *const core::ffi::c_void,
    );
    between_export(
        4,
        library.dxgi_disable_v_blank_virtualization as *const core::ffi::c_void,
    );
    between_export(
        5,
        library.dxgi_get_debug_interface1 as *const core::ffi::c_void,
    );
    #[expect(
        unsafe_code,
        reason = "the C between the glues, each of its exports the one of the library's of that name"
    )]
    // SAFETY: each entry is C's function of the export's documented signature, which calls the serving glue's own export of that name.
    let api = unsafe {
        SystemDirectXGraphicsInfrastructure::new(Library {
            create_dxgi_factory: between_create_dxgi_factory,
            create_dxgi_factory1: between_create_dxgi_factory1,
            create_dxgi_factory2: between_create_dxgi_factory2,
            dxgi_declare_adapter_removal_support: between_dxgi_declare_adapter_removal_support,
            dxgi_disable_v_blank_virtualization: between_dxgi_disable_v_blank_virtualization,
            dxgi_get_debug_interface1: between_dxgi_get_debug_interface1,
        })
    };
    assert_eq!(
        wcontainers_directx_graphics_infrastructure_conformance::drives::misread_by_the_header(
            &wcontainers_directx_graphics_infrastructure_conformance::suite(),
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
            &[wcontainers_directx_graphics_infrastructure_direct::ENTRIES],
            &noted()
        ),
        Vec::<String>::new()
    );
}
