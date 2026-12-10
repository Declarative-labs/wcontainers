//! Gallium's recording implementation (AC8 step 2): `crates/gallium/implementation/recording`, an implementation of
//! both traits that records every call with its arguments as the implementation received them (Debug text) and makes
//! a plain object for every object asked for, so the serving glue's tests can see what reached the implementation.
//!
//! Written by `api-crate-generator gallium` from the methods the trait layer wrote.

use std::fmt::Write as _;
use std::path::Path;

const HEADER: &str = "// Written by tools/api-crate-generator from Mesa 26.3.1's Gallium headers and the plan in src/gallium.rs. Do not edit.\n";

/// One parameter text split at its top-level commas (`program: P, state: &S` is two).
fn split_params(params: &[String]) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for text in params {
        let mut depth = 0_i32;
        let mut current = String::new();
        for character in text.chars() {
            match character {
                '<' | '(' | '[' => depth += 1,
                '>' | ')' | ']' => depth -= 1,
                ',' if depth == 0 => {
                    out.push(std::mem::take(&mut current));
                    continue;
                }
                _ => {}
            }
            current.push(character);
        }
        out.push(current);
    }
    out.iter().filter_map(|param| param.trim().split_once(": ").map(|(name, ty)| (name.to_string(), ty.to_string()))).collect()
}

/// The value a recording method (`name`) returns for a return type, or None where no rule makes one: a number, a declared
/// value, a flag or bytes as the log's `Answers` say. Only the screen makes a context (in the context's trait the
/// context is `Self`).
fn returned(name: &str, ret: &str, params: &[(String, String)]) -> Option<String> {
    let last = |text: &str| text.trim_end_matches('>').rsplit("::").next().unwrap_or_default().to_string();
    Some(match ret {
        "" => String::new(),
        "bool" => "self.log.truth()".to_string(),
        "Vec<u8>" => format!("self.log.bytes(\"{name}\")"),
        "u8" | "u16" | "u32" | "u64" | "i32" | "i64" => "self.log.number()".to_string(),
        "Option<Self::Context>" => "(!self.refuses_contexts).then(|| RecordingContext::new(&self.log))".to_string(),
        values if values.starts_with("values::") => format!("{values}(self.log.number())"),
        // (A mapping of its own bytes and strides, each from its number: `mapped`; refused where the answers refuse it.)
        mapped if mapped.starts_with("Option<Mapped<") => "self.log.object(\"Mapping\").map(|mapping| mapped(mapping, &self.log))".to_string(),
        made if made.starts_with("Option<") => format!("self.log.object(\"{}\")", last(made)),
        turned if turned.starts_with("Result<") => {
            // A turn: the object taken by value, handed on as the turned kind (every kind but the context is `Object`),
            // or handed back where the answers refuse this method's turns.
            let (param, _) = params.iter().find(|(_, ty)| !ty.starts_with('&') && !ty.starts_with("Option<") && ty.contains("::"))?;
            format!("if self.log.refuses(\"{name}\") {{ Err({param}) }} else {{ Ok({param}) }}")
        }
        _ => return None,
    })
}

/// The statement keeping each handle of a counted object a parameter gives (`Log::keep`), by the parameter's form.
///
/// One handle, one or none, a list of handles or none, a list of them or none; None for a parameter giving no handle
/// itself.
fn kept(param: &str, ty: &str) -> Option<String> {
    let forms = [
        ("&Arc<", format!("self.log.keep({param});")),
        ("Option<&Arc<", format!("if let Some(handle) = {param} {{\n            self.log.keep(handle);\n        }}")),
        ("&[Option<&Arc<", format!("for handle in {param}.iter().flatten() {{\n            self.log.keep(handle);\n        }}")),
        ("Option<&[Option<&Arc<", format!("for handle in {param}.into_iter().flatten().flatten() {{\n            self.log.keep(handle);\n        }}")),
    ];
    forms.into_iter().find(|(form, _)| ty.starts_with(form)).map(|(_, kept)| kept)
}

/// One recording method's text, calling the log's `during` first where the serving glue lends it a copy of memory Mesa's
/// side may change (`lent`: client bytes, or a list).
///
/// A method lent a copy but given no bytes and no list is refused.
fn method(name: &str, params: &[String], ret: &str, lent: bool) -> Result<String, String> {
    let split = split_params(params);
    let value = returned(name, ret, &split).ok_or_else(|| format!("recording: no value for {name}'s return {ret}"))?;
    // (A program is shown as the bridge's received program shows itself: the shader it holds and its stage. It is given
    // back as the method ends.)
    let shown: Vec<String> = split.iter().map(|(param, ty)| if ty == "Option<&Self::Context>" { format!("{param} {{{param}_shown:?}}") } else { format!("{param} {{{param}:?}}") }).collect();
    let mut body = String::new();
    if lent {
        if !split.iter().any(|(_, ty)| LENT_FORMS.iter().any(|form| ty.starts_with(form))) {
            return Err(format!("recording: {name} is lent a copy but given no bytes and no list"));
        }
        body.push_str(DURING);
    }
    // (A context given is shown by its number: its own Debug would show the whole log.)
    for (param, ty) in &split {
        if ty == "Option<&Self::Context>" {
            let _ = writeln!(body, "        let {param}_shown = {param}.map(|context| context.number);");
        }
    }
    if shown.is_empty() {
        let _ = writeln!(body, "        self.log.record(\"{name}\".to_string());");
    } else {
        let _ = writeln!(body, "        self.log.record(format!(\"{name} {}\"));", shown.join(" "));
    }
    for (param, ty) in &split {
        if let Some(kept) = kept(param, ty) {
            let _ = writeln!(body, "        {kept}");
        }
        // (Bytes the implementation writes: the log's bytes for this method, from the first, the rest left as given.)
        if ty == "&mut [u8]" {
            let _ = writeln!(body, "        for (to, from) in {param}.iter_mut().zip(self.log.bytes(\"{name}\")) {{\n            *to = from;\n        }}");
        }
    }
    // A capability the driver fills (G5): set to the seed's own values when the recording fills them.
    if let Some(filled) = crate::gallium::FILLED.iter().find(|filled| filled.field == name) {
        let stage = if filled.by_stage { ", usize::try_from(stage.0).unwrap_or(usize::MAX)" } else { "" };
        let _ = writeln!(body, "        if let Some(seed) = self.caps_seed {{\n            *caps = filled_{name}(seed{stage});\n        }}");
    }
    if !value.is_empty() {
        let _ = writeln!(body, "        {value}");
    }
    let receiver = std::iter::once("&self".to_string()).chain(params.iter().cloned()).collect::<Vec<_>>().join(", ");
    let arrow = if ret.is_empty() { String::new() } else { format!(" -> {ret}") };
    Ok(format!("    fn {name}({receiver}){arrow} {{\n{body}    }}\n\n"))
}

/// The line a method lent a copy begins with.
const DURING: &str = "        self.log.during();\n";

/// How the type of a lent copy a method is given begins: bytes or a list, or a structure given or not that holds client
/// memory (set_constant_buffer's buffer).
const LENT_FORMS: &[&str] = &["&[", "Option<&"];

/// How a method's record of its call begins.
const RECORD_CALL: &str = "self.log.record(";

/// The folder beside the crates that holds the plant lists, and the name of the recording's.
const PLANT_FOLDER: &str = "plants";
/// The name of the recording's plant list (a file in PLANT_FOLDER, of the extension PLANT_LIST).
const RECORDING_PLANTS: &str = "gallium-recording";

/// The extension of a plant list's file.
const PLANT_LIST: &str = "txt";

/// The plants of the recording's own rules: each one's name, the line it changes (once in the recording) and the change.
///
/// `Log::during` never calling its hook or giving it another number; `Log::record` not counting a panic or not
/// panicking; every context numbered 0.
const RULE_PLANTS: &[(&str, &str, &str)] = &[
    ("Log::during never calls its hook", "            during(recorded);", "            let _ = (during, recorded);"),
    ("Log::during gives one call more", "            during(recorded);", "            during(recorded + 1);"),
    ("Log::record counts no panic", "            self.panicked.lock().unwrap_or_else(PoisonError::into_inner).push(number - 1);", ""),
    ("Log::record panics at no call", "            panic!(\"the recording's call {} panics\", number - 1);", ""),
    ("every context numbered 0", "number: log.contexts.fetch_add(1, Ordering::SeqCst) }", "number: 0 }"),
];

/// The file the recording's plants change, from the repository's root.
const RECORDING_FILE: &str = "crates/gallium/implementation/recording/implementation.rs";

/// The head of the recording's plant list.
const RECORDING_PLANTS_HEAD: &str = "# Gallium's recording, its plant list (written by tools/api-crate-generator, src/gallium_recording.rs `plants`): the\n# rules a test's claim rests on (`RULE_PLANTS`), and in each method the serving glue lends a copy, the hook dropped\n# and the hook called after the method's record. Every plant must make the direct crate's unit tests or\n# tests/served.rs fail. Run from the repository's root, with WCONTAINERS_MESA set, by the plant runner (kept with the\n# evidence, outside the repository): run-plants.py <this list>\ntest: cargo test -q --no-fail-fast --features hostile -p wcontainers-gallium-direct --lib --test served\n";

/// One plant of the recording's list: its name, the exact text it changes (once in `source`) and the change.
fn plant(source: &str, name: &str, old: &str, new: &str) -> Result<String, String> {
    if source.matches(old).count() != 1 {
        return Err(format!("recording plant {name}: its text is not once in the recording"));
    }
    Ok(format!("\nplant: recording {name}\nfile: {RECORDING_FILE}\nold:\n{old}\nnew:\n{new}\nend\n"))
}

/// The recording's plant list, from its source and the texts of the methods lent a copy (each with its name).
fn plants(source: &str, lent: &[(String, String)]) -> Result<String, String> {
    let mut out = RECORDING_PLANTS_HEAD.to_string();
    for (name, old, new) in RULE_PLANTS {
        out.push_str(&plant(source, name, old, new)?);
    }
    let during = DURING.trim_end();
    for (name, text) in lent {
        // (The method's lines from its opening through its record: the hook, then any line showing an argument, then the
        // record.)
        let lines: Vec<&str> = text.lines().collect();
        let record = lines.iter().position(|line| line.trim_start().starts_with(RECORD_CALL)).ok_or_else(|| format!("{name} records nothing"))?;
        let block = lines.get(..=record).ok_or_else(|| format!("{name} records nothing"))?;
        if block.get(1) != Some(&during) {
            return Err(format!("{name}: the hook is not its first line"));
        }
        let old = block.join("\n");
        let dropped = block.iter().filter(|line| **line != during).copied().collect::<Vec<_>>().join("\n");
        out.push_str(&plant(source, &format!("{name} hook dropped"), &old, &dropped)?);
        out.push_str(&plant(source, &format!("{name} hook after its record"), &old, &format!("{dropped}\n{during}"))?);
    }
    Ok(out)
}

/// Writes the recording crate and its plant list (in `<out>/plants`) from the methods: screen's or not, name, parameters, return.
///
/// `lent`: the methods whose glue lends a copy only a change shows (`gallium_serve::lending_copies`), each one method.
pub fn generate(methods: &[(bool, String, Vec<String>, String)], header: &crate::cheader::Header, crate_folder: &Path, lent: &[&str]) -> Result<String, String> {
    let (_, filled) = crate::gallium_glue::caps_filled(header)?;
    for name in lent {
        if methods.iter().filter(|(_, method, _, _)| method == name).count() != 1 {
            return Err(format!("recording: {name} is lent a copy but is not one method"));
        }
    }
    let mut screen = String::new();
    let mut context = String::new();
    let mut lent_texts = Vec::new();
    for (on_screen, name, params, ret) in methods {
        let lends = lent.contains(&name.as_str());
        let text = method(name, params, ret, lends)?;
        if lends {
            lent_texts.push((name.clone(), text.clone()));
        }
        if *on_screen { screen.push_str(&text) } else { context.push_str(&text) }
    }
    let kinds: String = crate::gallium::KINDS
        .iter()
        .filter(|(kind, _)| *kind != "Screen" && *kind != "Context")
        .map(|(kind, _)| format!("    type {kind} = Object;\n"))
        .collect();
    // Every method by the name its log lines start with, once (a screen's and a context's `destroy` are one name).
    let names: std::collections::BTreeSet<&str> = methods.iter().map(|(_, name, _, _)| name.as_str()).collect();
    let listed: String = names.iter().map(|name| format!("    {name:?},\n")).collect();
    let methods_text = format!("\n/// Every method of the traits by the name its log line starts with, each once (the fuzzing test holds that each is\n/// reached).\npub const METHODS: &[&str] = &[\n{listed}];\n");
    let source = format!(
        "{HEADER}//! A Gallium implementation that records every call: each method writes its name and its arguments as it\n//! received them into the shared `Log`, and every object asked for is a plain `Object` with a number of its own.\n//! For the serving glue's tests, which read the log to see what reached the implementation.\n\nuse std::fmt;\nuse std::sync::atomic::{{AtomicIsize, AtomicUsize, Ordering}};\nuse std::sync::{{Arc, Mutex, PoisonError}};\n\nuse wcontainers_gallium::*;\n\n/// The bytes of every mapping the recording implementation lends.\npub const MAPPED_BYTES: usize = 64;\n\n/// A mapping the recording implementation lends: its strides, each a value of the mapping's own number\n/// (`mapped_strides`), and its bytes: the answers' bytes where they say some, else `mapped_bytes` of its number.\nfn mapped(mapping: Object, log: &Log) -> Mapped<Object> {{\n    let (stride, layer_stride) = mapped_strides(mapping.number);\n    let bytes = log.answers.bytes.clone().unwrap_or_else(|| mapped_bytes(mapping.number));\n    Mapped {{ bytes, stride, layer_stride, mapping }}\n}}\n\n/// The bytes of the mapping numbered `number`: MAPPED_BYTES of them, each its own value and none zero.\npub fn mapped_bytes(number: usize) -> Vec<u8> {{\n    (0..MAPPED_BYTES).map(|at| u8::try_from((number * 67 + at) % 255 + 1).unwrap_or(u8::MAX)).collect()\n}}\n\n/// The strides of the mapping numbered `number`: each past 16 bits (the layer's past 32), with its top bit set.\npub fn mapped_strides(number: usize) -> (u32, u64) {{\n    let number = u32::try_from(number).unwrap_or(u32::MAX) & 0xffff;\n    (0x8001_0000 | number, 0x8000_0001_0000_0000 | u64::from(number))\n}}\n\n/// How the drops of a log's values behave.\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]\npub enum Drops {{\n    /// None panics.\n    #[default]\n    Quiet,\n    /// Each panics, but one while another panic unwinds (where a second panic would abort the process).\n    PanicAlone,\n}}\n\n/// The record of what the implementation received, in order, and of the objects it made.\n///\n/// It also holds how a hostile recording misbehaves (its calls' and its drops' panics) and how many of its values live.\n#[derive(Debug, Default)]\npub struct Log {{\n    calls: Mutex<Vec<String>>,\n    made: AtomicUsize,\n    /// The calls that panic once recorded: those numbered (from 0, in the order received) from `.0` to before `.1`.\n    panicking_calls: (usize, usize),\n    /// How each drop of the screen, a context or an object behaves.\n    drops: Drops,\n    /// How many of the screen, the contexts and the objects of this log live.\n    alive: AtomicIsize,\n    /// How many drops of this log's values panicked.\n    panicked_drops: AtomicUsize,\n    /// The numbers of its calls that panicked (of the `panicking_calls` numbers), in order.\n    panicked: Mutex<Vec<usize>>,\n    /// What died, in order: `screen`, `context`, or an object's kind.\n    deaths: Mutex<Vec<&'static str>>,\n    /// How many contexts it made: each is numbered by those made before it.\n    contexts: AtomicUsize,\n    /// What the methods answer.\n    answers: Answers,\n    /// The handles of counted objects the implementation was given and keeps (where its answers say it keeps them).\n    kept: Mutex<Vec<Arc<Object>>>,\n}}\n\n/// What the recording's methods answer.\n///\n/// Every number and declared value one number, every flag one flag, and the bytes of every method answering bytes.\n#[derive(Clone, Debug)]\npub struct Answers {{\n    /// The number (0 by default): a number or a declared value of a type it does not fit is 0.\n    pub number: u64,\n    /// The flag (true by default).\n    pub truth: bool,\n    /// The bytes; none (the default): each method's own name.\n    pub bytes: Option<Vec<u8>>,\n    /// Whether the objects asked for are made (true by default); else each is refused (None).\n    pub objects: bool,\n    /// The kinds of object refused although the others are made, and the methods whose turns are refused.\n    ///\n    /// A turn refused hands its object back. None by default.\n    pub refused: Vec<&'static str>,\n    /// Whether the implementation keeps a handle of every counted object it is given (false by default).\n    ///\n    /// As an implementation may, until `Log::let_go_kept`.\n    pub keeps: bool,\n    /// A function called as each method lent a copy of memory Mesa's side may change begins (none by default): client\n    /// bytes, or a list whose copy has Mesa's own layout.\n    ///\n    /// It is given the number of calls recorded before that method's. A hostile implementation calling back into its caller: a test changes client memory while a call is served.\n    pub during: Option<fn(usize)>,\n}}\n\nimpl Default for Answers {{\n    fn default() -> Answers {{\n        Answers {{ number: 0, truth: true, bytes: None, objects: true, refused: Vec::new(), keeps: false, during: None }}\n    }}\n}}\n\nimpl Log {{\n    /// Makes a log whose calls numbered from `first` to before `past` panic once recorded.\n    ///\n    /// Its values' drops behave as `drops` says.\n    pub fn panicking(first: usize, past: usize, drops: Drops) -> Log {{\n        Log {{ calls: Mutex::default(), made: AtomicUsize::default(), panicking_calls: (first, past), drops, alive: AtomicIsize::default(), panicked_drops: AtomicUsize::default(), panicked: Mutex::default(), deaths: Mutex::default(), contexts: AtomicUsize::default(), answers: Answers::default(), kept: Mutex::default() }}\n    }}\n\n    /// Records one call; then panics if it is one of the panicking calls.\n    pub fn record(&self, call: String) {{\n        let number = {{\n            let mut calls = self.calls.lock().unwrap_or_else(PoisonError::into_inner);\n            calls.push(call);\n            calls.len()\n        }};\n        if number > self.panicking_calls.0 && number <= self.panicking_calls.1 {{\n            self.panicked.lock().unwrap_or_else(PoisonError::into_inner).push(number - 1);\n            panic!(\"the recording's call {{}} panics\", number - 1);\n        }}\n    }}\n\n    /// Every call recorded so far.\n    pub fn calls(&self) -> Vec<String> {{\n        self.calls.lock().unwrap_or_else(PoisonError::into_inner).clone()\n    }}\n\n    /// A new object of a kind.\n    pub fn made(self: &Arc<Self>, kind: &'static str) -> Object {{\n        self.born();\n        Object {{ kind, number: self.made.fetch_add(1, Ordering::Relaxed), log: Some(Arc::clone(self)) }}\n    }}\n\n    /// Keeps a handle of a counted object the implementation was given, where the answers say it keeps them.\n    pub fn keep(&self, handle: &Arc<Object>) {{\n        if self.answers.keeps {{\n            self.kept.lock().unwrap_or_else(PoisonError::into_inner).push(Arc::clone(handle));\n        }}\n    }}\n\n    /// Lets go of every handle kept: each object ends where that was its last (outside the lock).\n    pub fn let_go_kept(&self) {{\n        let kept = std::mem::take(&mut *self.kept.lock().unwrap_or_else(PoisonError::into_inner));\n        drop(kept);\n    }}\n\n    /// A new object of a kind asked for, or None where the answers refuse objects, or objects of that kind.\n    pub fn object(self: &Arc<Self>, kind: &'static str) -> Option<Object> {{\n        (self.answers.objects && !self.answers.refused.contains(&kind)).then(|| self.made(kind))\n    }}\n\n    /// Calls the answers' `during`, where they have one, with the number of calls recorded so far.\n    pub fn during(&self) {{\n        if let Some(during) = self.answers.during {{\n            let recorded = self.calls.lock().unwrap_or_else(PoisonError::into_inner).len();\n            during(recorded);\n        }}\n    }}\n\n    /// Whether the answers refuse a turn of `method` (it hands its object back).\n    pub fn refuses(&self, method: &str) -> bool {{\n        self.answers.refused.contains(&method)\n    }}\n\n    /// How many of the screen, the contexts and the objects of this log live.\n    pub fn alive(&self) -> isize {{\n        self.alive.load(Ordering::SeqCst)\n    }}\n\n    /// How many drops of this log's values panicked.\n    pub fn panicked_drops(&self) -> usize {{\n        self.panicked_drops.load(Ordering::SeqCst)\n    }}\n\n    /// How many of its calls panicked.\n    pub fn panicked_calls(&self) -> usize {{\n        self.panicked.lock().unwrap_or_else(PoisonError::into_inner).len()\n    }}\n\n    /// The numbers of its calls that panicked (from 0, in the order received), in the order they panicked.\n    pub fn panicked(&self) -> Vec<usize> {{\n        self.panicked.lock().unwrap_or_else(PoisonError::into_inner).clone()\n    }}\n\n    /// The number every method answering a number or a declared value gives, in its type (0 where it does not fit).\n    pub fn number<T: TryFrom<u64> + Default>(&self) -> T {{\n        T::try_from(self.answers.number).unwrap_or_default()\n    }}\n\n    /// The flag every method answering a flag gives.\n    pub fn truth(&self) -> bool {{\n        self.answers.truth\n    }}\n\n    /// The bytes `method` answers: the answers' bytes, or the method's own name.\n    pub fn bytes(&self, method: &str) -> Vec<u8> {{\n        self.answers.bytes.clone().unwrap_or_else(|| method.as_bytes().to_vec())\n    }}\n\n    /// What died, in order: `screen`, `context`, or an object's kind.\n    pub fn deaths(&self) -> Vec<&'static str> {{\n        self.deaths.lock().unwrap_or_else(PoisonError::into_inner).clone()\n    }}\n\n    /// One more value of this log lives.\n    fn born(&self) {{\n        self.alive.fetch_add(1, Ordering::SeqCst);\n    }}\n\n    /// Records that one value of this log died (`what`: `screen`, `context`, or an object's kind).\n    ///\n    /// Its drop panics where the log's drops panic.\n    fn died(&self, what: &'static str) {{\n        self.deaths.lock().unwrap_or_else(PoisonError::into_inner).push(what);\n        self.alive.fetch_sub(1, Ordering::SeqCst);\n        if self.drops == Drops::PanicAlone && !std::thread::panicking() {{\n            self.panicked_drops.fetch_add(1, Ordering::SeqCst);\n            panic!(\"a drop of the recording panics\");\n        }}\n    }}\n}}\n\n/// Every object the recording implementation makes, of any kind but the context.\npub struct Object {{\n    /// Its kind, as the trait names it.\n    pub kind: &'static str,\n    /// Its number, in the order made.\n    pub number: usize,\n    /// The log that made it, which its drop tells (none for an object made by `Object::new`).\n    log: Option<Arc<Log>>,\n}}\n\nimpl Object {{\n    /// An object of a kind and number, of no log.\n    pub fn new(kind: &'static str, number: usize) -> Object {{\n        Object {{ kind, number, log: None }}\n    }}\n}}\n\nimpl fmt::Debug for Object {{\n    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {{\n        formatter.debug_struct(\"Object\").field(\"kind\", &self.kind).field(\"number\", &self.number).finish()\n    }}\n}}\n\nimpl PartialEq for Object {{\n    fn eq(&self, other: &Object) -> bool {{\n        self.kind == other.kind && self.number == other.number\n    }}\n}}\n\nimpl Eq for Object {{}}\n\nimpl Drop for Object {{\n    fn drop(&mut self) {{\n        if let Some(log) = &self.log {{\n            log.died(self.kind);\n        }}\n    }}\n}}\n\n/// The recording screen.\n#[derive(Debug)]\npub struct Recording {{\n    /// What every call received.\n    pub log: Arc<Log>,\n    /// The seed of the capabilities it sets (`filled_caps` and the others), or none: Mesa's defaults kept.\n    pub caps_seed: Option<usize>,\n    /// Whether it refuses every context asked of it (`context_create` answers None).\n    pub refuses_contexts: bool,\n}}\n\nimpl Default for Recording {{\n    fn default() -> Self {{\n        Recording::with(Log::default(), None, false)\n    }}\n}}\n\nimpl Drop for Recording {{\n    fn drop(&mut self) {{\n        self.log.died(\"screen\");\n    }}\n}}\n\nimpl Recording {{\n    /// A screen recording into `log`, which counts it alive.\n    fn with(log: Log, caps_seed: Option<usize>, refuses_contexts: bool) -> Recording {{\n        let log = Arc::new(log);\n        log.born();\n        Recording {{ log, caps_seed, refuses_contexts }}\n    }}\n\n    /// A screen recording into a new log, keeping Mesa's default capabilities.\n    pub fn new() -> Recording {{\n        Recording::default()\n    }}\n\n    /// A screen recording into a new log, setting every field of every capability to the seed's own value.\n    pub fn filling_caps(seed: usize) -> Recording {{\n        Recording::with(Log::default(), Some(seed), false)\n    }}\n\n    /// A screen recording into a new log whose methods answer as `answers` say.\n    pub fn answering(answers: Answers) -> Recording {{\n        Recording::with(Log {{ answers, ..Log::default() }}, None, false)\n    }}\n\n    /// A screen recording into a new log that refuses every context asked of it.\n    pub fn refusing_contexts() -> Recording {{\n        Recording::with(Log::default(), None, true)\n    }}\n\n    /// A hostile screen (`Log::panicking`).\n    ///\n    /// Its calls numbered from `first` to before `past` panic once recorded, and its values' drops behave as `drops`\n    /// says.\n    pub fn panicking(first: usize, past: usize, drops: Drops) -> Recording {{\n        Recording::with(Log::panicking(first, past, drops), None, false)\n    }}\n}}\n\n/// A recording context, recording into its screen's log.\n#[derive(Debug)]\npub struct RecordingContext {{\n    /// The screen's log.\n    pub log: Arc<Log>,\n    /// Its number: the contexts of its screen made before it.\n    pub number: usize,\n}}\n\nimpl RecordingContext {{\n    /// A context recording into `log`, which counts it alive.\n    pub fn new(log: &Arc<Log>) -> RecordingContext {{\n        log.born();\n        RecordingContext {{ log: Arc::clone(log), number: log.contexts.fetch_add(1, Ordering::SeqCst) }}\n    }}\n}}\n\nimpl Drop for RecordingContext {{\n    fn drop(&mut self) {{\n        self.log.died(\"context\");\n    }}\n}}\n\nimpl Gallium for Recording {{\n    type Compiler = wcontainers_mesa_compiler_direct::Bridge;\n    type Context = RecordingContext;\n{kinds}\n{screen}}}\n\nimpl GalliumContext for RecordingContext {{\n    type Screen = Recording;\n\n{context}}}\n{filled}"
    );
    let folder = crate_folder.join("implementation").join("recording");
    std::fs::create_dir_all(&folder).map_err(|error| error.to_string())?;
    let planted = plants(&source, &lent_texts)?;
    let plant_folder = crate_folder.ancestors().nth(2).ok_or("the crate's folder is under <out>/crates")?.join(PLANT_FOLDER);
    std::fs::create_dir_all(&plant_folder).map_err(|error| error.to_string())?;
    std::fs::write(plant_folder.join(RECORDING_PLANTS).with_extension(PLANT_LIST), &planted).map_err(|error| error.to_string())?;
    std::fs::write(folder.join("implementation.rs"), source + &methods_text).map_err(|error| error.to_string())?;
    std::fs::write(
        folder.join("Cargo.toml"),
        "[package]\nname = \"wcontainers-gallium-recording\"\ndescription = \"A Gallium implementation that records every call, for the serving glue's tests.\"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\nlicense.workspace = true\nrepository.workspace = true\npublish = false\n\n[lib]\npath = \"implementation.rs\"\n\n[dependencies]\nwcontainers-gallium = { path = \"../..\" }\nwcontainers-mesa-compiler = { path = \"../../../mesa-compiler\" }\nwcontainers-mesa-compiler-direct = { path = \"../../../mesa-compiler/implementation/direct\" }\n\n[lints]\nworkspace = true\n",
    )
    .map_err(|error| error.to_string())?;
    Ok(crate::plants::reported(RECORDING_PLANTS, &planted) + &format!("GALLIUM RECORDING: {} methods, {} lent a copy\n", methods.len(), lent_texts.len()))
}

#[cfg(test)]
mod tests {
    use super::{RECORDING_FILE, kept, method, plants, returned, split_params};

    /// A method lent a copy (bytes, or a list) calls the log's `during` before anything else, and one not lent never does.
    ///
    /// One lent but given no bytes and no list is refused.
    #[test]
    fn only_methods_lent_client_bytes_call_the_hook_first() {
        let lent = method("m", &["data: &[u8]".to_string()], "", true).expect("written");
        assert_eq!(lent, "    fn m(&self, data: &[u8]) {\n        self.log.during();\n        self.log.record(format!(\"m data {data:?}\"));\n    }\n\n");
        let not_lent = method("m", &["data: &[u8]".to_string()], "", false).expect("written");
        assert_eq!(not_lent, "    fn m(&self, data: &[u8]) {\n        self.log.record(format!(\"m data {data:?}\"));\n    }\n\n");
        assert_eq!(method("m", &["n: u32".to_string()], "", true), Err("recording: m is lent a copy but given no bytes and no list".to_string()));
        let list = method("m", &["boxes: &[PipeBox]".to_string()], "", true).expect("written");
        assert_eq!(list, "    fn m(&self, boxes: &[PipeBox]) {\n        self.log.during();\n        self.log.record(format!(\"m boxes {boxes:?}\"));\n    }\n\n");
        let given = method("m", &["boxes: Option<&[PipeBox]>".to_string()], "", true).expect("written");
        assert_eq!(given, "    fn m(&self, boxes: Option<&[PipeBox]>) {\n        self.log.during();\n        self.log.record(format!(\"m boxes {boxes:?}\"));\n    }\n\n");
    }

    /// The plant list holds a plant for each of the recording's rules and two for each method lent a copy.
    ///
    /// The method's hook dropped, and its hook after its record. A rule whose text is not once in the source is refused.
    #[test]
    fn plants_of_the_hook_and_the_record() {
        let lent = method("m", &["data: &[u8]".to_string()], "", true).expect("written");
        let rules = "            during(recorded);\n            self.panicked.lock().unwrap_or_else(PoisonError::into_inner).push(number - 1);\n            panic!(\"the recording's call {} panics\", number - 1);\n        RecordingContext { log: Arc::clone(log), number: log.contexts.fetch_add(1, Ordering::SeqCst) }\n";
        let source = format!("{rules}{lent}");
        let listed = plants(&source, &[("m".to_string(), lent)]).expect("listed");
        assert_eq!(listed.matches("\nplant: ").count(), 7);
        let planted = |name: &str, old: &str, new: &str| format!("\nplant: recording {name}\nfile: {RECORDING_FILE}\nold:\n{old}\nnew:\n{new}\nend\n");
        let counted = "            self.panicked.lock().unwrap_or_else(PoisonError::into_inner).push(number - 1);";
        let panics = "            panic!(\"the recording's call {} panics\", number - 1);";
        for expected in [
            planted("Log::during never calls its hook", "            during(recorded);", "            let _ = (during, recorded);"),
            planted("Log::during gives one call more", "            during(recorded);", "            during(recorded + 1);"),
            planted("Log::record counts no panic", counted, ""),
            planted("Log::record panics at no call", panics, ""),
            planted("every context numbered 0", "number: log.contexts.fetch_add(1, Ordering::SeqCst) }", "number: 0 }"),
        ] {
            assert!(listed.contains(&expected), "{expected}");
        }
        let opening = "    fn m(&self, data: &[u8]) {";
        let record = "        self.log.record(format!(\"m data {data:?}\"));";
        let hook = "        self.log.during();";
        assert!(listed.contains(&planted("m hook dropped", &format!("{opening}\n{hook}\n{record}"), &format!("{opening}\n{record}"))));
        assert!(listed.contains(&planted("m hook after its record", &format!("{opening}\n{hook}\n{record}"), &format!("{opening}\n{record}\n{hook}"))));
        assert_eq!(plants(rules, &[]).map(|listed| listed.matches("\nplant: ").count()), Ok(5));
        assert!(plants(&format!("{rules}{rules}"), &[]).is_err(), "a rule's text twice");
        assert!(plants("", &[]).is_err(), "a rule's text missing");
        // (A line between the hook and the record, a context shown by its number, stays in both plants.)
        let between = method("f", &["ctx: Option<&Self::Context>".to_string(), "boxes: &[PipeBox]".to_string()], "", true).expect("written");
        let shown = "        let ctx_shown = ctx.map(|context| context.number);";
        let opening = "    fn f(&self, ctx: Option<&Self::Context>, boxes: &[PipeBox]) {";
        let record = "        self.log.record(format!(\"f ctx {ctx_shown:?} boxes {boxes:?}\"));";
        let listed = plants(&format!("{rules}{between}"), &[("f".to_string(), between)]).expect("listed");
        assert!(listed.contains(&planted("f hook dropped", &format!("{opening}\n{hook}\n{shown}\n{record}"), &format!("{opening}\n{shown}\n{record}"))), "{listed}");
        assert!(listed.contains(&planted("f hook after its record", &format!("{opening}\n{hook}\n{shown}\n{record}"), &format!("{opening}\n{shown}\n{record}\n{hook}"))), "{listed}");
        let unhooked = method("g", &["data: &[u8]".to_string()], "", false).expect("written");
        assert_eq!(plants(&format!("{rules}{unhooked}"), &[("g".to_string(), unhooked)]), Err("g: the hook is not its first line".to_string()));
    }

    /// A parameter text is split only at its own top-level commas.
    #[test]
    fn parameters_split_at_top_level_commas() {
        let split = split_params(&["a: Result<A, B>, b: [u8; 2]".to_string(), "c: u32".to_string()]);
        let expected = [("a", "Result<A, B>"), ("b", "[u8; 2]"), ("c", "u32")].map(|(name, ty)| (name.to_string(), ty.to_string()));
        assert_eq!(split, expected);
    }

    /// Each form of parameter that gives handles of counted objects keeps each, and no other form keeps anything.
    #[test]
    fn handles_given_are_kept() {
        assert_eq!(kept("a", "&Arc<<Self::Screen as Gallium>::Resource>").as_deref(), Some("self.log.keep(a);"));
        assert_eq!(kept("a", "Option<&Arc<R>>").as_deref(), Some("if let Some(handle) = a {\n            self.log.keep(handle);\n        }"));
        assert_eq!(kept("a", "&[Option<&Arc<R>>]").as_deref(), Some("for handle in a.iter().flatten() {\n            self.log.keep(handle);\n        }"));
        assert_eq!(kept("a", "Option<&[Option<&Arc<R>>]>").as_deref(), Some("for handle in a.into_iter().flatten().flatten() {\n            self.log.keep(handle);\n        }"));
        for given in ["&R", "Option<&R>", "&[u8]", "u32", "&FramebufferState<'_, R>", "Arc<R>"] {
            assert_eq!(kept("a", given), None, "{given}");
        }
    }

    /// A turn hands back the object it took by value (not a reference, an option or a number); numbers, declared values,
    /// flags and bytes are the log's answers (bytes by the method's name); a return no rule makes a value of has none.
    #[test]
    fn returned_values() {
        let params = [("n", "u32"), ("a", "&<Self::Screen as Gallium>::Query"), ("o", "Option<&<Self::Screen as Gallium>::Query>"), ("q", "<Self::Screen as Gallium>::Query")].map(|(name, ty)| (name.to_string(), ty.to_string()));
        assert_eq!(returned("m", "Result<<Self::Screen as Gallium>::ActiveQuery, <Self::Screen as Gallium>::Query>", &params), Some("if self.log.refuses(\"m\") { Err(q) } else { Ok(q) }".to_string()));
        assert_eq!(returned("m", "f32", &params), None);
        assert_eq!(returned("get_name", "Vec<u8>", &params), Some("self.log.bytes(\"get_name\")".to_string()));
        assert_eq!(returned("m", "u64", &params), Some("self.log.number()".to_string()));
        assert_eq!(returned("m", "values::ResetStatus", &params), Some("values::ResetStatus(self.log.number())".to_string()));
        assert_eq!(returned("m", "bool", &params), Some("self.log.truth()".to_string()));
        assert_eq!(returned("m", "[f32; 2]", &params), None);
        assert_eq!(returned("m", "Option<<Self::Screen as Gallium>::Blend>", &params), Some("self.log.object(\"Blend\")".to_string()));
    }
}
