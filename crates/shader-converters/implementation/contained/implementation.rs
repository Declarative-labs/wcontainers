//! The converters' WebAssembly module under wasmtime: compiled once per process, instantiated afresh
//! for every conversion, so a shader that breaks the converter's memory reaches no other shader and
//! every conversion starts from the same state. Its run is bounded in memory and in instructions
//! (wasmtime's fuel), both deterministic, so the same shader is refused the same way on every
//! machine. Instances come from wasmtime's pool, whose memories keep their first pages mapped between
//! instances, so a fresh instance costs no page faults where the converters work; while the pool has
//! none free, a conversion waits for one.

use core::cell::{Cell, RefCell};
use std::sync::{Arc, Condvar, Mutex, OnceLock};

use wasmtime::{
    Caller, Config, Engine, Export, Instance, InstanceAllocationStrategy, InstancePre, Linker,
    Memory, Module, PoolConcurrencyLimitError, PoolingAllocationConfig, ResourceLimiter, Store,
    Trap, TypedFunc, Val,
};
use wcontainers_shader_converters::{
    ALLOCATE, BUFFER_SLOTS, Buffers, CONVERTER_NAMES, ELEMENT_SIZES, EXPORT_NAMES, FREE, Failure,
    Function, NO_BUFFER, SLOT_COUNT, SLOT_FIRST, SLOT_REASON, SLOT_REASON_LENGTH, SLOT_SECOND,
    SUCCEEDED, ShaderConverters, StandaloneShaderConverters,
};

#[cfg(test)]
mod unit_tests;

/// The module, built by the linked implementation's `build.rs` from the converters' sources.
const MODULE: &[u8] = include_bytes!("converters.wasm");

/// The most memory one shader's instance may grow to, 256 MiB: 26 times the most any shader of the
/// corpora reaches (9.9 MB).
const MEMORY_BOUND: usize = 1 << 28;

/// The first bytes of a pooled memory kept mapped and zeroed between instances: the module's stack,
/// its data and the heap a typical conversion reaches.
const KEPT_RESIDENT: usize = 4 << 20;

/// The most instructions (wasmtime's fuel units) one conversion may run, over all its calls: twice
/// what the slowest shader of the corpora needs (5.9e11, a game's DXBC shader that runs for a
/// minute), and 900 times what any other needs.
const FUEL_BOUND: u64 = 1 << 40;

/// The most of what the module writes to its standard error that a refusal keeps.
const KEPT_ERROR_BYTES: usize = 4096;

/// The bytes of the slots a boundary function fills, which the shader it reads follows.
const SLOT_BYTES: usize = SLOT_COUNT * size_of::<u32>();

/// The WASI module the C library imports from.
const WASI: &str = "wasi_snapshot_preview1";

/// The reactor's initialiser (the C++ static constructors), run once per instance.
const INITIALIZE: &str = "_initialize";

/// WASI's errno values the host gives
/// ([`errno`](https://github.com/WebAssembly/WASI/blob/main/legacy/preview1/docs.md#-errno-variant)):
/// success, and `nosys` for any call it does not answer.
const SUCCESS: i32 = 0;
const NO_SYSTEM_CALL: i32 = 52;

/// The module, compiled, and the pool its instances come from.
struct Pool {
    engine: Engine,
    module: InstancePre<State>,
    /// How many instances went back to the pool, for conversions waiting on a full one.
    returned: Mutex<u64>,
    went_back: Condvar,
}

/// What one call's store holds: its memory bound's state and the standard error it wrote.
#[derive(Default)]
struct State {
    /// Whether the module asked to grow past `MEMORY_BOUND`.
    past_memory_bound: bool,
    /// The instance's memory, once it exists.
    memory: Option<Memory>,
    error: Vec<u8>,
}

impl ResourceLimiter for State {
    fn memory_growing(
        &mut self,
        _current: usize,
        desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        self.past_memory_bound |= desired > MEMORY_BOUND;
        Ok(!self.past_memory_bound)
    }

    /// The module's one table is its function table, made at its declared size, which the C++ never
    /// grows.
    fn table_growing(
        &mut self,
        _current: usize,
        _desired: usize,
        _maximum: Option<usize>,
    ) -> wasmtime::Result<bool> {
        Ok(true)
    }
}

/// The pool of every conversion of the process, its module compiled once.
///
/// It holds as many instances as the host runs threads: a conversion is bound by the processor, so more gain nothing,
/// and the converters' memory together stays within that many bounds.
fn shared() -> &'static Arc<Pool> {
    static SHARED: OnceLock<Arc<Pool>> = OnceLock::new();
    SHARED.get_or_init(|| {
        let instances = std::thread::available_parallelism()
            .map_or(1, |n| u32::try_from(n.get()).unwrap_or(u32::MAX));
        Arc::new(Pool::new(instances))
    })
}

impl Pool {
    /// A pool of `instances`; a conversion finding every one taken waits for one.
    fn new(instances: u32) -> Pool {
        let mut config = Config::new();
        let mut pool = PoolingAllocationConfig::default();
        pool.max_memory_size(MEMORY_BOUND)
            .linear_memory_keep_resident(KEPT_RESIDENT)
            .total_core_instances(instances)
            .total_memories(instances)
            .total_tables(instances);
        config
            .consume_fuel(true)
            .allocation_strategy(InstanceAllocationStrategy::Pooling(pool));
        let engine = Engine::new(&config).expect("wasmtime runs on this host");
        let module = Module::new(&engine, MODULE).expect("the converters' module compiles");
        let mut linker = Linker::new(&engine);
        for import in module.imports() {
            let ty = import.ty();
            let Some(ty) = ty.func() else { continue };
            let (wasi, name) = (import.module(), String::from(import.name()));
            assert_eq!(wasi, WASI, "the converters' module imports only WASI");
            linker
                .func_new(
                    wasi,
                    &name.clone(),
                    ty.clone(),
                    move |caller, params, results| system_call(caller, &name, params, results),
                )
                .expect("one definition per import");
        }
        let module = linker
            .instantiate_pre(&module)
            .expect("every import of the converters' module is defined");
        Pool {
            engine,
            module,
            returned: Mutex::new(0),
            went_back: Condvar::new(),
        }
    }

    /// How many instances went back so far.
    fn returned(&self) -> u64 {
        *self.returned.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Tells a conversion waiting on a full pool that an instance went back.
    fn give_back(&self) {
        *self.returned.lock().unwrap_or_else(|e| e.into_inner()) += 1;
        self.went_back.notify_one();
    }

    /// Waits until more instances went back than the `seen` counted before.
    fn wait_past(&self, seen: u64) {
        let count = self.returned.lock().unwrap_or_else(|e| e.into_inner());
        drop(
            self.went_back
                .wait_while(count, |count| *count == seen)
                .unwrap_or_else(|e| e.into_inner()),
        );
    }
}

/// The C library's calls into WASI: what it writes is kept (the converters write only to standard
/// error, their failures' text), the environment and arguments are empty (so the C library asks for
/// neither), and anything else is refused as `nosys`.
fn system_call(
    mut caller: Caller<'_, State>,
    name: &str,
    params: &[Val],
    results: &mut [Val],
) -> wasmtime::Result<()> {
    let arg = |i: usize| params.get(i).and_then(Val::i32).unwrap_or_default();
    let status = match name {
        wasi::WRITE => {
            let memory = memory_of(&caller)?;
            let (kept, written) = gathered(
                memory.data(&caller),
                address(arg(wasi::write::VECTORS)),
                arg(wasi::write::VECTOR_COUNT),
            )?;
            let state = caller.data_mut();
            let room = KEPT_ERROR_BYTES.saturating_sub(state.error.len());
            state.error.extend(kept.into_iter().take(room));
            let at = address(arg(wasi::write::WRITTEN));
            memory.write(&mut caller, at, &written.to_le_bytes())?;
            SUCCESS
        }
        wasi::ENVIRONMENT_SIZES | wasi::ARGUMENT_SIZES => {
            let memory = memory_of(&caller)?;
            for at in wasi::SIZES.map(arg) {
                memory.write(&mut caller, address(at), &0u32.to_le_bytes())?;
            }
            SUCCESS
        }
        _ => NO_SYSTEM_CALL,
    };
    if let Some(result) = results.first_mut() {
        *result = Val::I32(status);
    }
    Ok(())
}

/// The bytes the `count` vectors (`iovec`s) at `vectors` of `data` hold, in order, and how many they
/// are: what `fd_write` writes and answers it wrote.
fn gathered(data: &[u8], vectors: usize, count: i32) -> wasmtime::Result<(Vec<u8>, u32)> {
    let mut written = 0u32;
    let mut kept = Vec::new();
    for vector in 0..count {
        let at = vectors + address(vector) * wasi::write::VECTOR_BYTES;
        let (base, len) = (word(data, at)?, word(data, at + size_of::<u32>())?);
        let bytes = data
            .get(address(base as i32)..address(base as i32) + len as usize)
            .ok_or_else(|| wasmtime::Error::msg("a write outside the module's memory"))?;
        kept.extend_from_slice(bytes);
        written = written.wrapping_add(len);
    }
    Ok((kept, written))
}

/// The calls of WASI's
/// [first preview](https://github.com/WebAssembly/WASI/blob/main/legacy/preview1/docs.md#-wasi_snapshot_preview1)
/// the host answers by name, and the parameters it reads.
mod wasi {
    pub(crate) const WRITE: &str = "fd_write";
    pub(crate) const ENVIRONMENT_SIZES: &str = "environ_sizes_get";
    pub(crate) const ARGUMENT_SIZES: &str = "args_sizes_get";
    /// The two counts' addresses a size call writes.
    pub(crate) const SIZES: [usize; 2] = [0, 1];

    /// `fd_write(fd, iovs, iovs_len, nwritten)`.
    pub(crate) mod write {
        pub(crate) const VECTORS: usize = 1;
        pub(crate) const VECTOR_COUNT: usize = 2;
        pub(crate) const WRITTEN: usize = 3;
        /// An `iovec`: its base and its length, a word each.
        pub(crate) const VECTOR_BYTES: usize = 2 * size_of::<u32>();
    }
}

/// The memory of the instance the caller runs in.
fn memory_of(caller: &Caller<'_, State>) -> wasmtime::Result<Memory> {
    caller
        .data()
        .memory
        .ok_or_else(|| wasmtime::Error::msg("the module exports no memory"))
}

/// A 32-bit address of the module as an index of its memory.
fn address(value: i32) -> usize {
    value as u32 as usize
}

/// The little-endian word at `at` of `data`.
fn word(data: &[u8], at: usize) -> wasmtime::Result<u32> {
    data.get(at..at + size_of::<u32>())
        .and_then(|w| w.try_into().ok())
        .map(u32::from_le_bytes)
        .ok_or_else(|| wasmtime::Error::msg("a read outside the module's memory"))
}

/// One conversion's instance, kept for the calls that follow on the same shader (a DXIL conversion
/// makes several) until the conversion ends, so every conversion starts from a fresh instance and
/// pays for one.
struct Session {
    store: Store<State>,
    instance: Instance,
    memory: Memory,
    free: TypedFunc<i32, ()>,
    /// The slots the boundary fills, in the module's memory, and the length of the shader after them.
    slots: i32,
    length: i32,
    shader: Vec<u8>,
    /// Declared last, so it tells waiting conversions after the instance went back to the pool.
    from: Returned,
}

/// Counts its instance back into its pool when dropped.
struct Returned(Arc<Pool>);

impl Drop for Returned {
    fn drop(&mut self) {
        self.0.give_back();
    }
}

thread_local! {
    static SESSION: RefCell<Option<Session>> = const { RefCell::new(None) };
    /// How many `Conversion`s are open on this thread.
    static OPEN: Cell<u32> = const { Cell::new(0) };
}

/// The converters run as their own module, one instance a conversion: while values live on a thread, its calls on
/// the same shader share one instance, which goes back to the pool when the last of them is dropped.
pub struct ContainedShaderConverters {
    pool: Arc<Pool>,
    _open: Open,
}

impl ContainedShaderConverters {
    /// A conversion whose instance comes from `pool`.
    fn of(pool: &Arc<Pool>) -> ContainedShaderConverters {
        OPEN.set(OPEN.get() + 1);
        ContainedShaderConverters {
            pool: pool.clone(),
            _open: Open,
        }
    }
}

impl StandaloneShaderConverters for ContainedShaderConverters {
    type Config = ();

    fn new(_config: ()) -> ContainedShaderConverters {
        ContainedShaderConverters::of(shared())
    }
}

/// One open conversion on this thread, counted in `OPEN` while it lives.
struct Open;

/// Ends the outermost conversion's session, giving its instance back to the pool.
impl Drop for Open {
    fn drop(&mut self) {
        OPEN.set(OPEN.get() - 1);
        if OPEN.get() == 0 {
            SESSION.take();
        }
    }
}

impl ShaderConverters for ContainedShaderConverters {
    fn call(&self, function: Function, bytes: &[u8], flags: u32) -> Result<Buffers, Failure> {
        call(&self.pool, function, bytes, flags)
    }
}

/// Runs `function` on `data` in the session of this thread's conversion, started afresh from `pool` for another
/// shader or from another pool.
fn call(pool: &Arc<Pool>, entry: Function, data: &[u8], samples: u32) -> Result<Buffers, Failure> {
    SESSION.with_borrow_mut(|session| {
        let serves = |s: &Session| s.shader == data && Arc::ptr_eq(&s.from.0, pool);
        if !session.as_ref().is_some_and(serves) {
            *session = None;
            *session = Some(started(pool, entry, data)?);
        }
        let started = session.as_mut().expect("a session for this shader");
        let state = started.store.data_mut();
        state.past_memory_bound = false;
        state.error.clear();
        match run(started, entry, samples) {
            Ok(outputs) => Ok(outputs),
            Err(Run::Refused(reason)) => Err(Failure::Refused(reason)),
            Err(Run::Ended(e)) => {
                let reason = ended(entry, &started.store, &e);
                *session = None;
                Err(Failure::Ended(reason))
            }
        }
    })
}

/// A fresh session holding `data`, once the pool has an instance free; or why it ended.
fn started(pool: &Arc<Pool>, entry: Function, data: &[u8]) -> Result<Session, Failure> {
    loop {
        let seen = pool.returned();
        let mut store = Store::new(&pool.engine, State::default());
        store.limiter(|state| state);
        store
            .set_fuel(FUEL_BOUND)
            .expect("fuel is on in the engine");
        match start(store, pool, data) {
            Err((_, e)) if e.downcast_ref::<PoolConcurrencyLimitError>().is_some() => {
                pool.wait_past(seen);
            }
            Err((store, e)) => {
                let reason = ended(entry, &store, &e);
                drop(store);
                pool.give_back();
                return Err(Failure::Ended(reason));
            }
            Ok(started) => return Ok(started),
        }
    }
}

/// A fresh instance holding `data`, or the store and why it ended.
fn start(
    mut store: Store<State>,
    pool: &Arc<Pool>,
    data: &[u8],
) -> Result<Session, (Store<State>, wasmtime::Error)> {
    let parts = (|| {
        let instance: Instance = pool.module.instantiate(&mut store)?;
        if let Ok(initialize) = instance.get_typed_func::<(), ()>(&mut store, INITIALIZE) {
            initialize.call(&mut store, ())?;
        }
        let memory = instance
            .exports(&mut store)
            .find_map(Export::into_memory)
            .ok_or_else(|| wasmtime::Error::msg("the module exports no memory"))?;
        store.data_mut().memory = Some(memory);
        let allocate = instance.get_typed_func::<i32, i32>(&mut store, ALLOCATE)?;
        let free = instance.get_typed_func::<i32, ()>(&mut store, FREE)?;
        let length = i32::try_from(SLOT_BYTES + data.len())
            .map_err(|_| wasmtime::Error::msg("a shader larger than the module's memory"))?;
        let slots = allocate.call(&mut store, length)?;
        if slots == 0 {
            return Err(wasmtime::Error::msg("the module's allocator gave nothing"));
        }
        memory
            .write(&mut store, address(slots) + SLOT_BYTES, data)
            .map_err(wasmtime::Error::from)?;
        Ok((instance, memory, free, slots, length - SLOT_BYTES as i32))
    })();
    match parts {
        Ok((instance, memory, free, slots, length)) => Ok(Session {
            store,
            instance,
            memory,
            free,
            slots,
            length,
            shader: data.to_vec(),
            from: Returned(pool.clone()),
        }),
        Err(e) => Err((store, e)),
    }
}

/// Why a run gave nothing, before it is described.
enum Run {
    Refused(String),
    Ended(wasmtime::Error),
}

impl From<wasmtime::Error> for Run {
    fn from(e: wasmtime::Error) -> Self {
        Run::Ended(e)
    }
}

/// The refusal of a run that ended: by its bound where it reached one, otherwise the trap, with what
/// the converter wrote to standard error.
fn ended(entry: Function, store: &Store<State>, e: &wasmtime::Error) -> String {
    let converter = CONVERTER_NAMES[entry as usize];
    let state = store.data();
    let what = if state.past_memory_bound {
        format!("ran past its memory bound of {MEMORY_BOUND} bytes")
    } else if e.downcast_ref::<Trap>() == Some(&Trap::OutOfFuel) {
        format!("ran past its bound of {FUEL_BOUND} instructions")
    } else {
        match e.downcast_ref::<Trap>() {
            Some(trap) => format!("stopped: {trap}"),
            None => format!("stopped: {e}"),
        }
    };
    let error = String::from_utf8_lossy(&state.error);
    match error.trim() {
        "" => format!("{converter} {what}"),
        error => format!("{converter} {what}: {error}"),
    }
}

/// Calls `entry` on the session's shader, copies out what it gave and frees that in the module.
fn run(session: &mut Session, entry: Function, samples: u32) -> Result<Buffers, Run> {
    let Session {
        store,
        instance,
        memory,
        free,
        slots,
        length,
        ..
    } = session;
    let function = instance
        .get_typed_func::<(i32, i32, i32, i32), i32>(&mut *store, EXPORT_NAMES[entry as usize])?;
    let input = *slots + SLOT_BYTES as i32;
    let status = function.call(&mut *store, (input, *length, samples as i32, *slots))?;
    let data = memory.data(&*store);
    let at = |slot: usize| word(data, address(*slots) + slot * size_of::<u32>());
    let given = [SLOT_FIRST, SLOT_SECOND, SLOT_REASON].map(&at);
    let result = if status != SUCCEEDED {
        let (reason, length) = (address(at(SLOT_REASON)? as i32), at(SLOT_REASON_LENGTH)?);
        // Every failure of the boundary gives its reason (`cpp/`); only a reason it could not
        // allocate would be missing, at address 0 with no length, and is then empty.
        let bytes = data
            .get(reason..reason.saturating_add(length as usize))
            .ok_or_else(|| wasmtime::Error::msg("a reason outside the module's memory"))?;
        Err(Run::Refused(String::from_utf8_lossy(bytes).into_owned()))
    } else {
        let mut outputs = core::array::from_fn(|_| Vec::new());
        let sizes = ELEMENT_SIZES[entry as usize]
            .into_iter()
            .take_while(|size| *size != NO_BUFFER);
        for ((output, size), [buffer, count]) in outputs.iter_mut().zip(sizes).zip(BUFFER_SLOTS) {
            let (out, count) = (address(at(buffer)? as i32), at(count)? as usize);
            let bytes = count
                .checked_mul(size)
                .and_then(|n| data.get(out..out.checked_add(n)?))
                .ok_or_else(|| wasmtime::Error::msg("an output outside the module's memory"))?;
            *output = bytes.to_vec();
        }
        Ok(outputs)
    };
    for address in given {
        match address? {
            0 => {}
            address => free.call(&mut *store, address as i32)?,
        }
    }
    result
}
