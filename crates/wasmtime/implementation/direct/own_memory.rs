//! The test modules of one memory of the engine's own and its `memory.grow`, and the engines they run on.

use wasm_encoder::{
    CodeSection, ExportKind, ExportSection, Function, FunctionSection, MemArg, MemArgTarget,
    MemorySection, TypeSection, ValType,
};
use wasmtime::{Config, Engine, Instance, Memory, Store, TypedFunc};
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::DirectWasmtime;

/// The bytes of a WebAssembly page.
///
/// <https://webassembly.github.io/spec/core/exec/runtime.html#memory-instances>
pub(crate) const WEBASSEMBLY_PAGE_BYTES: u64 = 1 << 16;
/// The name a test module exports its own memory under, its `memory.grow`, and its load of the byte a page on.
pub(crate) const OWN_MEMORY_EXPORT: &str = "own memory";
pub(crate) const GROW_EXPORT: &str = "grow";
pub(crate) const LOAD_EXPORT: &str = "load";
/// The test module's one memory, the first; its functions and their types, in order: `grow`, then the load.
pub(crate) const OWN_MEMORY_INDEX: u32 = u32::MIN;
pub(crate) const GROW_FUNCTION: u32 = u32::MIN;
pub(crate) const LOAD_FUNCTION: u32 = 1;
/// The one parameter of each function: the pages to grow by, or the address a page before the byte to load.
pub(crate) const FIRST_PARAMETER: u32 = u32::MIN;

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

/// Returns a module that defines a 64-bit memory of the pages and maximum and exports it, its `memory.grow` and a load.
///
/// The load takes an address and gives the byte one page past it, unsigned; a byte past the size traps. With the page as
/// its static offset, an engine may check only the address against the size and leave the byte to the closed pages past
/// it.
pub(crate) fn bounded_memory_module(pages: u64, maximum: Option<u64>) -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I64], [ValType::I64]);
    types.ty().function([ValType::I64], [ValType::I32]);
    let mut functions = FunctionSection::new();
    functions.function(GROW_FUNCTION);
    functions.function(LOAD_FUNCTION);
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
    exports.export(LOAD_EXPORT, ExportKind::Func, LOAD_FUNCTION);
    let mut code = CodeSection::new();
    let mut grow = Function::new([]);
    grow.instructions()
        .local_get(FIRST_PARAMETER)
        .memory_grow(OWN_MEMORY_INDEX)
        .end();
    code.function(&grow);
    let mut load = Function::new([]);
    load.instructions()
        .local_get(FIRST_PARAMETER)
        .i32_load8_u(MemArg {
            offset: WEBASSEMBLY_PAGE_BYTES,
            align: u32::MIN,
            target: MemArgTarget::Memory(OWN_MEMORY_INDEX),
            ordering: None,
        })
        .end();
    code.function(&load);
    let mut module = wasm_encoder::Module::new();
    module
        .section(&types)
        .section(&functions)
        .section(&memories)
        .section(&exports)
        .section(&code);
    module.finish()
}

/// Returns the memory, `memory.grow` and the load of an instance of the module.
pub(crate) fn instantiate(
    engine: &Engine,
    store: &mut Store<()>,
    module: &[u8],
) -> (Memory, TypedFunc<u64, u64>, TypedFunc<u64, u32>) {
    let module = wasmtime::Module::new(engine, module).expect("a module");
    let instance = Instance::new(&mut *store, &module, &[]).expect("an instance");
    let grow = instance
        .get_typed_func(&mut *store, GROW_EXPORT)
        .expect("grow");
    let load = instance
        .get_typed_func(&mut *store, LOAD_EXPORT)
        .expect("the load");
    let memory = instance
        .get_memory(&mut *store, OWN_MEMORY_EXPORT)
        .expect("the memory");
    (memory, grow, load)
}
