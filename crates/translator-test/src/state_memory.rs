//! The state memory of one guest thread, which the host reads and writes without unsafe code.
//!
//! wasmtime hands out the bytes of a shared memory only as raw cells, so a small WebAssembly module copies them to
//! and from a memory of its own, which wasmtime reads and writes safely.

use crate::runner::engine;
use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock};
use wasm_encoder::{
    CodeSection, EntityType, ExportKind, ExportSection, Function, FunctionSection, ImportSection,
    MemArg, MemArgTarget, MemorySection, TypeSection, ValType,
};
use wasmtime::{Instance, Memory, MemoryType, Module, SharedMemory, Store, TypedFunc};
use wcontainers_translator::contract::WASM_PAGE_BYTES;

/// The two memories of the copying module: the state memory, which it imports, and its own.
const STATE_MEMORY: u32 = 0;
const STAGING_MEMORY: u32 = 1;
/// The bytes one copy moves at most: the module's own memory is one page.
const STAGING_BYTES: usize = WASM_PAGE_BYTES as usize;
/// The most pages a memory with 32-bit addresses has, so that the module takes a state memory of any size.
const MOST_PAGES: u64 = (1 << u32::BITS) / WASM_PAGE_BYTES;
/// The names of the module's exports.
const STAGING: &str = "staging";
const LOAD: &str = "load";
const STORE: &str = "store";
const STORE_WORD: &str = "store_word";
/// The bytes of the word that [`StateMemory::store_word`] stores.
const WORD_BYTES: usize = size_of::<u32>();

#[derive(Clone)]
pub struct StateMemory {
    shared: SharedMemory,
    copier: Arc<Mutex<Copier>>,
}

struct Copier {
    store: Store<()>,
    staging: Memory,
    /// Copies `length` bytes of the state memory from `at` to the start of the module's own memory.
    load: TypedFunc<(i32, i32), ()>,
    /// Copies the first `length` bytes of the module's own memory to `at` in the state memory.
    store_bytes: TypedFunc<(i32, i32), ()>,
    /// Stores a word at `at` in the state memory atomically.
    store_word: TypedFunc<(i32, i32), ()>,
}

impl StateMemory {
    /// A state memory of `pages` WebAssembly pages, all zeros.
    pub fn new(pages: u32) -> Self {
        static MODULE: OnceLock<Module> = OnceLock::new();
        let engine = engine();
        let module =
            MODULE.get_or_init(|| Module::new(&engine, copying_module()).expect("copying module"));
        let shared =
            SharedMemory::new(&engine, MemoryType::shared(pages, pages)).expect("state memory");
        let mut store = Store::new(&engine, ());
        let instance =
            Instance::new(&mut store, module, &[shared.clone().into()]).expect("copying instance");
        let staging = instance
            .get_memory(&mut store, STAGING)
            .expect("the module's own memory");
        let [load, store_bytes, store_word] = [LOAD, STORE, STORE_WORD].map(|name| {
            instance
                .get_typed_func(&mut store, name)
                .expect("a copying function")
        });
        Self {
            shared,
            copier: Arc::new(Mutex::new(Copier {
                store,
                staging,
                load,
                store_bytes,
                store_word,
            })),
        }
    }

    /// The memory itself, for a module to import.
    pub fn shared(&self) -> SharedMemory {
        self.shared.clone()
    }

    pub fn read(&self, at: usize, into: &mut [u8]) {
        let copier = &mut *self.copier.lock().expect("no copy failed");
        for (index, chunk) in into.chunks_mut(STAGING_BYTES).enumerate() {
            let copy = wasm_range(at + index * STAGING_BYTES, chunk.len());
            copier
                .load
                .call(&mut copier.store, copy)
                .expect("a read inside the state memory");
            copier
                .staging
                .read(&copier.store, usize::MIN, chunk)
                .expect("a chunk fits in the module's own memory");
        }
    }

    pub fn write(&self, at: usize, bytes: &[u8]) {
        let copier = &mut *self.copier.lock().expect("no copy failed");
        for (index, chunk) in bytes.chunks(STAGING_BYTES).enumerate() {
            copier
                .staging
                .write(&mut copier.store, usize::MIN, chunk)
                .expect("a chunk fits in the module's own memory");
            let copy = wasm_range(at + index * STAGING_BYTES, chunk.len());
            copier
                .store_bytes
                .call(&mut copier.store, copy)
                .expect("a write inside the state memory");
        }
    }

    /// Runs `work` on a copy of the bytes and writes back the words it changed.
    ///
    /// Words it leaves alone are not written, so a stop flag raised meanwhile is kept.
    pub fn update<R>(&self, range: Range<usize>, work: impl FnOnce(&mut [u8]) -> R) -> R {
        let mut bytes = vec![u8::MIN; range.len()];
        self.read(range.start, &mut bytes);
        let before = bytes.clone();
        let result = work(&mut bytes);
        if bytes == before {
            return result;
        }
        let changed: Vec<usize> = before
            .chunks(WORD_BYTES)
            .zip(bytes.chunks(WORD_BYTES))
            .enumerate()
            .filter(|(_, (old, new))| old != new)
            .map(|(word, _)| word * WORD_BYTES)
            .collect();
        for run in changed.chunk_by(|first, second| first + WORD_BYTES == *second) {
            let start = run[0];
            let end = (start + run.len() * WORD_BYTES).min(bytes.len());
            self.write(range.start + start, &bytes[start..end]);
        }
        result
    }

    /// Stores a word atomically, so another host thread may do it while the guest runs.
    pub fn store_word(&self, at: usize, word: u32) {
        let copier = &mut *self.copier.lock().expect("no copy failed");
        copier
            .store_word
            .call(&mut copier.store, (at as i32, word as i32))
            .expect("a word inside the state memory");
    }
}

/// An offset and a length in the state memory as the module takes them.
fn wasm_range(at: usize, length: usize) -> (i32, i32) {
    let wasm = |value: usize| u32::try_from(value).expect("inside the state memory") as i32;
    (wasm(at), wasm(length))
}

/// The module behind [`StateMemory`]: `load`, `store` and `store_word`, each of two i32.
fn copying_module() -> Vec<u8> {
    let mut types = TypeSection::new();
    types.ty().function([ValType::I32, ValType::I32], []);
    let mut imports = ImportSection::new();
    imports.import(
        "",
        "",
        EntityType::Memory(wasm_encoder::MemoryType {
            minimum: 1,
            maximum: Some(MOST_PAGES),
            memory64: false,
            shared: true,
            page_size_log2: None,
        }),
    );
    let mut memories = MemorySection::new();
    memories.memory(wasm_encoder::MemoryType {
        minimum: 1,
        maximum: Some(1),
        memory64: false,
        shared: false,
        page_size_log2: None,
    });
    let mut functions = FunctionSection::new();
    let mut exports = ExportSection::new();
    exports.export(STAGING, ExportKind::Memory, STAGING_MEMORY);
    let mut code = CodeSection::new();
    for (index, name) in (0..).zip([LOAD, STORE, STORE_WORD]) {
        functions.function(0);
        exports.export(name, ExportKind::Func, index);
        let mut function = Function::new([]);
        let mut sink = function.instructions();
        match name {
            LOAD => sink
                .i32_const(0)
                .local_get(0)
                .local_get(1)
                .memory_copy(STAGING_MEMORY, STATE_MEMORY),
            STORE => sink
                .local_get(0)
                .i32_const(0)
                .local_get(1)
                .memory_copy(STATE_MEMORY, STAGING_MEMORY),
            _ => sink.local_get(0).local_get(1).i32_atomic_store(MemArg {
                offset: 0,
                align: WORD_BYTES.trailing_zeros(),
                target: MemArgTarget::Memory(STATE_MEMORY),
                ordering: None,
            }),
        };
        sink.end();
        code.function(&function);
    }
    let mut module = wasm_encoder::Module::new();
    module
        .section(&types)
        .section(&imports)
        .section(&functions)
        .section(&memories)
        .section(&exports)
        .section(&code);
    module.finish()
}
