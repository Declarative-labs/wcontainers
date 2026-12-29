//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What crosses both glues of directx-graphics-infrastructure, held to the header's own names.
//!
//! C stands between the glues (documented.c, against the Windows headers) and notes each argument and each field by its documented name, and
//! what the headers declare of every name both glues take from the generator's table. What both glues have wrong is right between them, and wrong
//! here.

use wcontainers_component_object_model_conformance::answers::Logs;
use wcontainers_component_object_model_conformance::documented::{
    answered_otherwise, by_order, facts_differing, lines_of, words_differing,
};
use wcontainers_component_object_model_conformance::drives::while_made;
use wcontainers_component_object_model_direct::Raw;
use wcontainers_directx_graphics_infrastructure_direct::{
    Library, SystemDirectXGraphicsInfrastructure, exports,
};

#[path = "../../../../../directx-graphics-infrastructure/implementation/direct/tests/documented/laid_out.rs"]
mod directx_graphics_infrastructure;

/// The text of the headers, as the C preprocessor leaves it (build.rs).
const HEADERS: &str = include_str!(concat!(env!("OUT_DIR"), "/headers.txt"));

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
    safe fn between_next() -> i32;
    safe fn between_ask_all();
    safe fn between_facts();
    safe fn between_words();
    safe fn between_made_up();
}

/// Held by each test while it reads C's notes, which are the whole process's (`turn`).
static NOTES: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// Returns the turn of the one test that reads C's notes now, those that others left forgotten.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    let turn = NOTES
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner);
    noted();
    turn
}

/// Returns C's notes since they were last read, a line each.
fn noted() -> Vec<String> {
    lines_of(&std::iter::from_fn(|| u8::try_from(between_next()).ok()).collect::<Vec<u8>>())
}

/// The recorder's logs, each call's followed by what C read of it.
const LOGS: Logs = Logs {
    logged: forgetting_logged,
    since: since_with_notes,
    calls: wcontainers_directx_graphics_infrastructure_recorder::calls,
    lists: wcontainers_directx_graphics_infrastructure_recorder::answer_lists_of,
};

/// Returns how many lines the recorder logged, C's notes of the call before forgotten.
fn forgetting_logged() -> usize {
    READ.with_borrow_mut(Vec::clear);
    wcontainers_directx_graphics_infrastructure_recorder::arguments_logged()
}

thread_local! {
    /// C's notes of the call made now, kept for whoever reads them again.
    static READ: std::cell::RefCell<Vec<String>> = const { std::cell::RefCell::new(Vec::new()) };
}

fn since_with_notes(from: usize) -> Vec<String> {
    let notes = READ.with_borrow_mut(|read| {
        read.extend(noted());
        read.clone()
    });
    wcontainers_directx_graphics_infrastructure_recorder::received_since(from)
        .into_iter()
        .chain(notes)
        .collect()
}

/// Returns the recorder through both glues, C between them.
fn through_c() -> SystemDirectXGraphicsInfrastructure {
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
    unsafe {
        SystemDirectXGraphicsInfrastructure::new(Library {
            create_dxgi_factory: between_create_dxgi_factory,
            create_dxgi_factory1: between_create_dxgi_factory1,
            create_dxgi_factory2: between_create_dxgi_factory2,
            dxgi_declare_adapter_removal_support: between_dxgi_declare_adapter_removal_support,
            dxgi_disable_v_blank_virtualization: between_dxgi_disable_v_blank_virtualization,
            dxgi_get_debug_interface1: between_dxgi_get_debug_interface1,
        })
    }
}

#[test]
fn every_value_that_crosses_is_what_its_documented_name_reads() {
    use wcontainers_directx_graphics_infrastructure_recorder::{
        answer_failures, answer_none, answer_one_short,
    };
    let _turn = turn();
    assert_eq!(
        wcontainers_directx_graphics_infrastructure_conformance::drives::misread_by_the_header(
            &wcontainers_directx_graphics_infrastructure_conformance::suite(),
            through_c,
            LOGS,
            &[answer_failures, answer_none, answer_one_short]
        ),
        Vec::<String>::new()
    );
}

/// Asks each object C holds for each interface there is, and for one there is not.
///
/// It answers S_OK with an object, and E_NOINTERFACE without one.
#[test]
fn every_interface_is_answered_or_refused_by_its_status() {
    let _turn = turn();
    let suite = wcontainers_directx_graphics_infrastructure_conformance::suite();
    let asked = while_made(&suite, through_c(), || {
        noted();
        between_ask_all();
        noted()
    });
    assert_eq!(
        answered_otherwise(suite.alias, &asked),
        Vec::<String>::new()
    );
}

/// Each name both glues take from the generator's table is what the headers declare under it, whether a call reaches it or none does.
///
/// It is where each entry of a table lies, the type of each function and each field, each id, each constant, and the layout of each structure. And each
/// name the headers declare is one of them, or is said to be left out.
#[test]
fn every_name_is_what_the_headers_declare() {
    let _turn = turn();
    between_facts();
    assert_eq!(
        facts_differing(
            &["component_object_model", "directx_graphics_infrastructure"],
            &[directx_graphics_infrastructure::ENTRIES],
            &[directx_graphics_infrastructure::LAYOUTS],
            HEADERS,
            &noted()
        ),
        Vec::<String>::new()
    );
}

/// What C notes of the values and the objects it makes up itself (tests/documented/made_up.h), in order.
const MADE_UP: &[&str] = &[
    "C in Made::Itself=9",
    "C in Made::Values Least=-9223372036854775808",
    "C in Made::Values Less=-20",
    "C in Made::Values Zero=0",
    "C in Made::Values Signed=105",
    "C in Made::Values Most=18446744073709551615",
    "C in Made::Values Half=float 1056964608",
    "C in Made::Values Quarter=double 4598175219545276416",
    "C in Made::Values Object=object #0",
    "C in Made::Values Object=null",
    "C in Made::Values Memory=memory",
    "C in Made::Values Memory=null",
    "C in Made::Values Text=text made up",
    "C in Made::Values Text=null",
    "C in Made::Values Id=id 175455695 50392 19345 173 246 190 90 96 217 90 118",
    "C in Made::Values One=7",
    "C in Made::Values One=null",
    "C in Made::Values Each=list 2",
    "C in Made::Values Each[0]=7",
    "C in Made::Values Each[1]=8",
    "C in Made::Values Each=null",
    "C in Made::Values Room=room 2",
    "C in Made::Values Room=null",
    "C in Made::Values Texts=list 2",
    "C in Made::Values Texts[0]=list 2",
    "C in Made::Values Texts[0][0]=104",
    "C in Made::Values Texts[0][1]=105",
    "C in Made::Values Texts[1]=null",
    "C in Made::Values Outer.Inner=3",
    "C out Made::Objects undeclared=id 0 0 0 192 0 0 0 0 0 0 71",
    "C out Made::Objects KeepsTheGlues=1",
    "C out Made::Objects IsOfC=1",
    "C out Made::Objects IsOneTable=1",
    "C out Made::Objects IsItsOwn=1",
    "C out Made::Objects CallsTheGlues=1",
    "C out Made::Objects CallsItsOwn=1",
    "C in IUnknown::QueryInterface This=object #1",
    "C in IUnknown::QueryInterface riid=id 0 0 0 192 0 0 0 0 0 0 70",
    "C in IUnknown::QueryInterface ppvObject=room 1",
    "C out IUnknown::QueryInterface return=0",
    "C out IUnknown::QueryInterface ppvObject=object #2",
    "C out Made::Objects IsAnswered=1",
    "C in IUnknown::QueryInterface This=object #1",
    "C in IUnknown::QueryInterface riid=id 0 0 0 192 0 0 0 0 0 0 71",
    "C in IUnknown::QueryInterface ppvObject=room 1",
    "C out IUnknown::QueryInterface return=-2147467262",
    "C out IUnknown::QueryInterface ppvObject=null",
    // Handed out twice and answered once, all of one object, then added to: four references, given back by either interface.
    "C in IUnknown::AddRef This=object #1",
    "C out IUnknown::AddRef return=5",
    "C out IUnknown::AddRef references=4",
    "C in IUnknown::Release This=object #2",
    "C out IUnknown::Release return=4",
    "C out IUnknown::Release references=3",
    "C in IUnknown::Release This=object #1",
    "C out IUnknown::Release return=4",
    "C out IUnknown::Release references=2",
    "C in IUnknown::Release This=object #1",
    "C out IUnknown::Release return=4",
    "C out IUnknown::Release references=1",
    "C in IUnknown::Release This=object #1",
    "C out IUnknown::Release return=4",
    "C out IUnknown::Release references=0",
    // What is next at the two addresses is two objects.
    "C in IUnknown::AddRef This=object #1",
    "C out IUnknown::AddRef return=5",
    "C out IUnknown::AddRef references=1",
    "C in IUnknown::AddRef This=object #2",
    "C out IUnknown::AddRef return=5",
    "C out IUnknown::AddRef references=1",
    "C in IUnknown::Release This=object #1",
    "C out IUnknown::Release return=4",
    "C out IUnknown::Release references=0",
    "C in IUnknown::Release This=object #2",
    "C out IUnknown::Release return=4",
    "C out IUnknown::Release references=0",
    "C in IUnknown::Release This=object #3",
    "C out IUnknown::Release return=4",
    "C out IUnknown::Release references=0",
    "C in IUnknown::Release This=object #4",
    "C out IUnknown::Release return=5",
    "C out IUnknown::Release references=0",
    "C out Made::Objects AreHeld=0",
    "C type Made::Itself=1 HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count)",
    "C type Made::OfAnotherParameter=0 HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, INT count)",
    "C type Made::OfAnotherOrder=0 HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT count, UINT *values)",
    "C type Made::OfAParameterLess=0 HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values)",
    "C type Made::OfAnotherResult=0 UINT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count)",
    "C type Made::OfAnotherConvention=0 HRESULT (SYSTEM_CONVENTION *)(IUnknown *This, UINT *values, UINT count)",
    "C type Made::OfItsEnumeration=1 D3D11_BLEND_OP",
    "C type Made::OfAnotherEnumeration=0 D3D11_BLEND",
    "C type Made::OfASignedNumber=0 INT",
    "C type Made::OfAnyMemory=1 void *",
    "C type Made::OfAHandle=1 HWND",
    "C type Made::OfAnotherHandle=0 HMONITOR",
];

#[test]
fn c_notes_each_kind_of_value_as_it_is() {
    let _turn = turn();
    between_made_up();
    assert_eq!(by_order(noted()), MADE_UP);
    assert_eq!(noted(), Vec::<String>::new(), "a note is read once");
}

#[test]
fn a_test_reads_its_own_notes_alone() {
    let first = turn();
    assert!(NOTES.try_lock().is_err(), "no other test has its turn");
    between_words();
    drop(first);
    let _second = turn();
    assert_eq!(
        noted(),
        Vec::<String>::new(),
        "what another turn left is forgotten"
    );
}

#[test]
fn every_word_c_writes_is_read() {
    let _turn = turn();
    between_words();
    assert_eq!(words_differing(&noted()), Vec::<String>::new());
}
