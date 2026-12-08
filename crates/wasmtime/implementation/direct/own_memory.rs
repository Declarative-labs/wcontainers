//! The test modules of one memory of the engine's own and its `memory.grow`, and the engines they run on.

use wasm_encoder::{
    CodeSection, ExportKind, ExportSection, Function, FunctionSection, MemorySection, TypeSection,
    ValType,
};
use wasmtime::{Config, Engine, Instance, Memory, Store, TypedFunc};
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::DirectWasmtime;

/// The bytes of a WebAssembly page.
///
/// <https://webassembly.github.io/spec/core/exec/runtime.html#memory-instances>
pub(crate) const WEBASSEMBLY_PAGE_BYTES: u64 = 1 << 16;
/// The name a test module exports its own memory under, and its `memory.grow`.
pub(crate) const OWN_MEMORY_EXPORT: &str = "own memory";
pub(crate) const GROW_EXPORT: &str = "grow";
/// The test module's one memory, the first, and its one function and type, the first.
pub(crate) const OWN_MEMORY_INDEX: u32 = u32::MIN;
pub(crate) const GROW_FUNCTION: u32 = u32::MIN;
/// The parameter of `grow`: the pages to grow by.
pub(crate) const PAGES_PARAMETER: u32 = u32::MIN;

/// Returns an engine that takes its memories from the value, reserving the bytes, guarding a page, letting them move or not.
pub(crate) fn reserving_engine(
    wasmtime: &DirectWasmtime,
    reservation: u64,
    may_move: bool,
) -> Engine {
    guarded_engine(wasmtime, reservation, WEBASSEMBLY_PAGE_BYTES, may_move)
}

/// Returns an engine that takes its memories from the value, reserving and guarding the bytes, letting them move or not.
pub(crate) fn guarded_engine(
    wasmtime: &DirectWasmtime,
    reservation: u64,
    guard: u64,
    may_move: bool,
) -> Engine {
    let mut config = Config::new();
    config
        .wasm_memory64(true)
        .memory_may_move(may_move)
        .memory_reservation(reservation)
        .memory_guard_size(guard);
    wasmtime.with_host_memory(&mut config);
    Engine::new(&config).expect("an engine")
}

/// Returns a module that defines a 64-bit memory of the pages with no maximum and exports it and its `memory.grow`.
pub(crate) fn own_memory_module(pages: u64) -> Vec<u8> {
    bounded_memory_module(pages, None)
}

/// Returns a module that defines a 64-bit memory of the pages and maximum and exports it and its `memory.grow`.
pub(crate) fn bounded_memory_module(pages: u64, maximum: Option<u64>) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I64], [ValType::I64]);
    let mut functions = FunctionSection::new();
    functions.function(GROW_FUNCTION);
    let mut memories = MemorySection::new();
    memories.memory(wasm_encoder::MemoryType {
        minimum: pages,
        maximum,
        memory64: true,
        shared: false,
        page_size_log2: None,
    });
    let mut exports = ExportSection::new();
    exports.export(OWN_MEMORY_EXPORT, ExportKind::Memory, OWN_MEMORY_INDEX);
    exports.export(GROW_EXPORT, ExportKind::Func, GROW_FUNCTION);
    let mut code = CodeSection::new();
    let mut grow = Function::new([]);
    grow.instructions()
        .local_get(PAGES_PARAMETER)
        .memory_grow(OWN_MEMORY_INDEX)
        .end();
    code.function(&grow);
    let mut module = wasm_encoder::Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&memories)
        .section(&exports)
        .section(&code);
    module.finish()
}

/// Returns the memory and `memory.grow` of an instance of the module.
pub(crate) fn instantiate(
    engine: &Engine,
    store: &mut Store<()>,
    module: &[u8],
) -> (Memory, TypedFunc<u64, u64>) {
    let module = wasmtime::Module::new(engine, module).expect("a module");
    let instance = Instance::new(&mut *store, &module, &[]).expect("an instance");
    let grow = instance
        .get_typed_func(&mut *store, GROW_EXPORT)
        .expect("grow");
    let memory = instance
        .get_memory(&mut *store, OWN_MEMORY_EXPORT)
        .expect("the memory");
    (memory, grow)
}
