//! What every executor of the process shares: the engine, the thread module, the probe's answer and the translations.
//!
//! The compiled translations are kept by the code they were made from.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use wasmtime::{Config, Engine, Instance, Module, Store};
use wcontainers_arm64::{Addresses, Arm64, KeptRegisters, Offer};
use wcontainers_guest_cpu::Guest;
use wcontainers_translator::contract;
use wcontainers_translator::{LookAhead, Optimise, ProgressCount, translate};
use wcontainers_wasmtime::Wasmtime;
use wcontainers_wasmtime_direct::DirectWasmtime;

use crate::space::{GUEST_BYTES, GUEST_GUARD_BYTES};

/// The engine and everything made once for it.
pub(crate) struct Shared {
    pub(crate) engine: Engine,
    pub(crate) wasmtime: DirectWasmtime,
    pub(crate) thread_module: Module,
    /// What the engine does where WebAssembly leaves results open, which translations are made for.
    host: <Arm64 as Guest>::Host,
    translations: Mutex<HashMap<TranslationKey, Arc<Translated>>>,
}

/// What every program on this executor is told: registers EL1 keeps trap, and data reaches 2^48 bytes of addresses.
///
/// The kernel answers each trapped access as Linux does, the counter from its own clock, which replay needs; data
/// reaches the addresses through the space's windows.
pub(crate) const OFFER: Offer = Offer {
    kept_registers: KeptRegisters::Trapped,
    addresses: Addresses::Windows,
};

/// Tuning number: the most translations kept for their code; all are let go when one more is made.
///
/// Each compiled module holds mappings of its own and a process may map only so many (a single instruction's
/// translation is one module, and the agreement test makes millions).
///
/// <https://github.com/Declarative-labs/wcontainers/blob/executor-wasmtime/docs/status-executor-wasmtime.md#tuning-numbers>
const KEPT_TRANSLATIONS: usize = 1 << 16;

/// The translator's progress count, which bounds a run by the slice of its configuration.
pub(crate) const PROGRESS: ProgressCount = ProgressCount::Kept;

/// What a translation is kept under: the hash of its code bytes, the start and the look-ahead.
///
/// The hash covers the bytes' length too: <https://github.com/BLAKE3-team/BLAKE3-specs/blob/master/blake3.pdf>
#[derive(Clone, PartialEq, Eq, Hash)]
struct TranslationKey {
    hash: [u8; blake3::OUT_LEN],
    start: u64,
    look_ahead: LookAhead,
}

/// A translation as wasmtime compiled it: its modules with their pieces, and the code offsets it read.
///
/// Each module's pieces are code offsets in slot order.
pub(crate) struct Translated {
    pub(crate) modules: Vec<(Module, Vec<u64>)>,
    pub(crate) read: Vec<Range<u64>>,
}

impl Translated {
    /// Counts the pieces the translation puts in the lookup table.
    pub(crate) fn pieces(&self) -> usize {
        self.modules.iter().map(|(_, pieces)| pieces.len()).sum()
    }
}

impl Shared {
    /// Returns the process's one engine and what was made for it, made the first time.
    pub(crate) fn get() -> Arc<Shared> {
        static SHARED: OnceLock<Arc<Shared>> = OnceLock::new();
        SHARED.get_or_init(|| Arc::new(Shared::new())).clone()
    }

    fn new() -> Shared {
        let wasmtime = DirectWasmtime::default();
        let mut config = Config::new();
        config
            .wasm_tail_call(true)
            .wasm_function_references(true)
            .wasm_gc(true)
            .wasm_exceptions(true)
            .wasm_threads(true)
            .wasm_memory64(true)
            .wasm_multi_memory(true)
            .shared_memory(true)
            .memory_may_move(false)
            .memory_reservation(GUEST_BYTES)
            .memory_guard_size(GUEST_GUARD_BYTES);
        wasmtime.with_host_memory(&mut config);
        let engine = Engine::new(&config).expect("a wasmtime engine for the translator's output");
        let thread_module = Module::new(
            &engine,
            wcontainers_translator::thread_module::<Arm64>(PROGRESS),
        )
        .expect("wasmtime compiles the thread module");
        Shared {
            engine,
            wasmtime,
            thread_module,
            host: probe(),
            translations: Mutex::new(HashMap::new()),
        }
    }

    /// Returns the compiled translation of the code from the start offset, kept or made now.
    ///
    /// None when the translator refuses the code.
    pub(crate) fn translate(
        &self,
        code: &[u8],
        start: u64,
        look_ahead: LookAhead,
    ) -> Option<Arc<Translated>> {
        let key = TranslationKey {
            hash: *blake3::hash(code).as_bytes(),
            start,
            look_ahead,
        };
        if let Some(kept) = self.kept().get(&key) {
            return Some(kept.clone());
        }
        let length = u64::try_from(code.len()).expect("code fits in an address");
        let translation = translate::<Arm64>(
            code,
            0..length,
            None,
            &[start],
            look_ahead,
            Optimise::Speed,
            PROGRESS,
            self.host,
            OFFER,
        )
        .ok()?;
        let modules = translation
            .modules
            .iter()
            .map(|module| {
                let compiled = Module::new(&self.engine, &module.wasm)
                    .expect("wasmtime compiles what the translator makes");
                (compiled, module.pieces.clone())
            })
            .collect();
        let translated = Arc::new(Translated {
            modules,
            read: translation.read,
        });
        let mut kept = self.kept();
        if kept.len() >= KEPT_TRANSLATIONS {
            kept.clear();
        }
        kept.insert(key, translated.clone());
        Some(translated)
    }

    fn kept(&self) -> std::sync::MutexGuard<'_, HashMap<TranslationKey, Arc<Translated>>> {
        self.translations
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }
}

/// Runs the guest's probe module on an engine of its own, with no host memory, and returns its answer.
fn probe() -> <Arm64 as Guest>::Host {
    let engine = Engine::default();
    let module =
        Module::new(&engine, Arm64::probe_module()).expect("wasmtime compiles the probe module");
    let mut store = Store::new(&engine, ());
    let instance = Instance::new(&mut store, &module, &[]).expect("an instance of the probe");
    let probe = instance
        .get_typed_func::<(), i32>(&mut store, contract::PROBE)
        .expect("the probe's export");
    Arm64::host_from_probe(probe.call(&mut store, ()).expect("the probe runs"))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;
    use std::sync::Arc;

    use wcontainers_abi::{LOWEST_ADDRESS, PAGE_SIZE};
    use wcontainers_arm64::INSTRUCTION_BYTES;
    use wcontainers_translator::LookAhead;
    use wcontainers_translator::contract::EMPTY_SLOT;

    use super::Shared;
    use crate::space::Space;

    /// [MOV X5, X5](https://developer.arm.com/documentation/ddi0602/latest/Base-Instructions/MOV--register---Move-register-value--an-alias-of-ORR--shifted-register--).
    ///
    /// It changes nothing and goes on to the next instruction.
    const MOVE_IN_PLACE: u32 = 0xAA05_03E5;

    /// The same code translated from each of its instructions, at each look-ahead, has the pieces the translator gives.
    ///
    /// Look-ahead none gives a piece for every instruction the start reaches; a bounded one gives one piece, at the start
    /// (the translator's `LookAhead`). Each instruction here reaches the next.
    #[test]
    fn code_translated_from_each_start_has_the_pieces_of_that_start() {
        let shared = Shared::get();
        let code = moves(3);
        for look_ahead in [LookAhead::AT_RUN_TIME, LookAhead::None] {
            for start in (0..code.len()).step_by(INSTRUCTION_BYTES) {
                let translated = shared
                    .translate(&code, start as u64, look_ahead)
                    .expect("the translator takes the code");
                let mut pieces: Vec<u64> = translated
                    .modules
                    .iter()
                    .flat_map(|(_, pieces)| pieces.iter().copied())
                    .collect();
                pieces.sort_unstable();
                let expected: Vec<u64> = match look_ahead {
                    LookAhead::None => (start..code.len())
                        .step_by(INSTRUCTION_BYTES)
                        .map(|offset| offset as u64)
                        .collect(),
                    _ => vec![start as u64],
                };
                assert_eq!(
                    pieces, expected,
                    "the pieces from {start} at look-ahead {look_ahead:?}"
                );
            }
        }
    }

    /// Returns the bytes of the count of [`MOVE_IN_PLACE`].
    fn moves(count: usize) -> Vec<u8> {
        vec![MOVE_IN_PLACE; count]
            .iter()
            .flat_map(|word| word.to_le_bytes())
            .collect()
    }

    /// A translation made is kept: the same code from the same start gives it again after other code was translated.
    ///
    /// The start, the fourth instruction, is one no other test translates from, and the other code is one longer, so its
    /// translation at look-ahead none has a piece at the start and the next (the translator's `LookAhead`).
    #[test]
    fn a_translation_is_kept_while_others_are_made() {
        let shared = Shared::get();
        let start = 3 * INSTRUCTION_BYTES as u64;
        let (code, other) = (moves(4), moves(5));
        let made = shared
            .translate(&code, start, LookAhead::None)
            .expect("the translator takes the code");
        let between = shared
            .translate(&other, start, LookAhead::None)
            .expect("the translator takes the other code");
        let again = shared
            .translate(&code, start, LookAhead::None)
            .expect("the translator takes the code again");
        let mut pieces: Vec<u64> = between
            .modules
            .iter()
            .flat_map(|(_, pieces)| pieces.iter().copied())
            .collect();
        pieces.sort_unstable();
        assert_eq!(
            pieces,
            [start, start + INSTRUCTION_BYTES as u64],
            "the other code's pieces"
        );
        assert!(Arc::ptr_eq(&made, &again), "the translation kept");
    }

    /// Two translations placed one after the other give each piece of both a slot of its own, and none the empty slot.
    #[test]
    fn pieces_of_two_loads_each_get_a_slot_of_their_own() {
        let shared = Shared::get();
        let space = Space::create(shared.clone()).expect("a space");
        let mut slots = BTreeSet::new();
        let mut pieces = usize::MIN;
        for (load_address, instructions) in [(LOWEST_ADDRESS, 3), (LOWEST_ADDRESS + PAGE_SIZE, 2)] {
            let code = moves(instructions);
            let translated = shared
                .translate(&code, u64::MIN, LookAhead::None)
                .expect("the translator takes the code");
            let offsets: Vec<u64> = translated
                .modules
                .iter()
                .flat_map(|(_, offsets)| offsets.iter().copied())
                .collect();
            space.change(None, || {
                space.add_load_locked(translated, load_address, false)
            });
            for offset in offsets {
                slots.insert(space.slot(load_address + offset));
                pieces += 1;
            }
        }
        assert_eq!(slots.len(), pieces, "a slot for each piece: {slots:?}");
        assert!(
            !slots.contains(&EMPTY_SLOT.cast_unsigned()),
            "a piece left with the empty slot"
        );
    }
}
