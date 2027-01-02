//! The hostile C caller (AC3).
//!
//! A C program, written from the same tables the serving glue fills, that calls every entry of every table and every
//! export with raw pointers and counts of its own choosing, as any C program may.
//!
//! What it passes stays inside the C contract the serving glue's marks rest on (each pointer null or covering what
//! the metadata says it covers, for the count C chose), and is hostile everywhere else: `this` null, released
//! (stale), an object of another kind, or an address that is no object; object parameters the same; counts of 0,
//! small, past the header's ranges, at and past the glue's limit (`MOST_ELEMENTS`, then with one element's memory,
//! which the glue must refuse before reading) and all ones; every buffer allocated at exactly the size the count gives,
//! so that AddressSanitizer reports a read or write one byte past it; structures of random bytes; interface ids known
//! and random; out-pointers null or garbage-filled. Objects the calls hand out are kept per interface and used again,
//! released at random, and every reference given back at the end of a round. Initial data is passed as null (C would
//! have to know the length the shape's rule gives; the slice's harness tests it). Written into
//! `crates/direct3d-11/implementation/direct/c-caller`, with a Rust test that serves the hostile implementation's
//! exports to it under a lie picked per round.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use super::{Glued, Part, RAW, Writer, direct_alias, snake};
use crate::c_types;
use crate::emit::{HEADER, Key, package};
use crate::metadata::{ARRAY, COUNT_PARAMETER, MEMORY_SIZE, Method, STATUS_TYPE};
use crate::names::{self, LINE_BREAK, NAME_LIST_SEPARATOR, PATH_SEPARATOR};
use crate::rust_types::{self, READ_BYTES, UNIT, WRITTEN_BYTES};
use crate::tree::{DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, TESTS_FOLDER};

/// The number zero in C, also what an empty table holds.
const C_ZERO: &str = "0";

/// The glue's limit on array elements, as a number for C (src/glue.rs `MOST_ELEMENTS`).
const MOST: u64 = super::MOST_ELEMENTS_NUMBER;

/// The glue's limit on bytes (a structure's field of bytes, an array of bytes), as a number for C (src/glue.rs `MOST_BYTES`).
const MOST_BYTES: u64 = super::MOST_BYTES_NUMBER;

/// The serving glue's limit on a text, its zero unit included (component-object-model's pointers.rs `MOST_TEXT_UNITS`; a test checks the two agree).
const MOST_TEXT_UNITS: u64 = 1 << 16;

/// A count or a text a call of the C caller draws, in the order it draws them.
///
/// The most elements, bytes or units of it the serving glue takes (none where it keeps no limit), and what it is.
struct Pick {
    most: Option<u64>,
    what: String,
}

/// Returns a limit of src/glue.rs's, as caller.c names it: of bytes, or of elements (what the glue keeps no limit of is counted as elements).
fn limit_in_c(text: Option<&str>) -> &'static str {
    if text == Some(super::MOST_BYTES) { "MOST_BYTES" } else { "MOST" }
}

/// Returns the C statement binding `count` to the number `n`, as wide as the count's C type: a UINT, or a SIZE_T.
fn count_in_c(count_type: &str, n: &str) -> String {
    if count_type == rust_types::U32 { format!("uint32_t count = (uint32_t){n};") } else { format!("uint64_t count = {n};") }
}

/// How many calls the null sweep makes of one out-pointer of one case at most, until one succeeds having asked the implementation as the case asks it.
const NULL_TRIES: u32 = 1024;

/// How many calls the limit sweep makes of one limit at most, until one at the limit reaches the implementation.
const LIMIT_TRIES: u64 = 4096;

/// What one run counts, in the order the C writes them.
const COUNTED: [&str; 36] = [
    "calls", "swept", "skipped", "succeeded", "failed", "adopted", "released", "stale_this", "wrong_this", "null_this", "garbage_this", "big_counts", "past_limit", "null_pointers", "exports_called", "query_interfaces", "query_left_pointer", "refused", "refused_wrong", "null_outs", "null_out_accepted", "checked_calls", "checked_accepted", "answered", "answered_wrong", "descriptors_passed", "outs_compared", "outs_dropped", "addresses_passed", "failed_outs", "failed_out_wrong", "null_riids", "null_riid_accepted", "starts_answered", "addresses_answered", "made_answered",
];

/// The bit of a case's word in `answered` (caller.c) that says the case was called with its checked description zeroed.
///
/// The bits below it are its out-pointers' (bit n: a call with out-pointer n null succeeded).
const CHECKED_BIT: u32 = 32;
/// The bit of a word of `answered` set when a case or export reached its answer with its interface id passed null.
const NULL_RIID_BIT: u32 = 33;

/// Returns the size in C of a single out the serving glue writes zeros to when the call fails.
///
/// Every out is written on every path, zeros on failure (src/glue_write.rs). None for an array out (zeros only within
/// the glue's limit), a fixed array out (no entry that can fail has one) and a mapping (the lent memory's own rule).
fn failure_zeroed_size(part: &Part) -> Option<String> {
    match part {
        Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } => Some("sizeof(void *)".to_string()),
        Part::ValueOut { size, .. } => Some(size.to_string()),
        Part::StructOut { coded } | Part::LentOut { coded, .. } => Some(coded.size.to_string()),
        Part::CountByPointer => Some("sizeof(uint32_t)".to_string()),
        _ => None,
    }
}

/// Returns whether a glued entry takes the id of the interface it hands out (`REFIID riid, void** ppv`).
fn takes_riid(glued: &Glued) -> bool {
    glued.parts.iter().any(|(_, part)| matches!(part, Part::Riid | Part::InterfaceOut { .. }))
}

/// What the C caller can come to hold, worked out from what each entry and export it calls hands out.
///
/// The cases of an interface no object it can hold answers are never reached, whatever the run.
struct Reach {
    /// Per case, whether some object the caller can hold answers its interface.
    reachable: Vec<bool>,
    /// The interfaces of the cases never reachable, by name.
    unreachable_interfaces: BTreeSet<String>,
}

/// Returns the C type of a Rust C-side type the glue's `c_signature` names.
fn c_type(rust: &str) -> &'static str {
    match rust {
        RAW => "void *",
        READ_BYTES => "const uint8_t *",
        WRITTEN_BYTES => "uint8_t *",
        "*const Raw" => "void *const *",
        "*mut Raw" => "void **",
        UNIT => c_types::VOID,
        super::GUID_ABI => "GuidAbi",
        _ => c_types::of_rust(rust).unwrap_or_default(),
    }
}

/// The C caller written: its source, what it calls and what it can reach.
///
/// It holds the exports in C's order (API, field), the entries and exports it calls, and each case's name
/// (`Interface::Method`).
struct Caller {
    c: String,
    exports: Vec<(usize, String)>,
    called: usize,
    case_names: Vec<String>,
    /// Per case: the API of the interface whose entry it calls.
    case_apis: Vec<usize>,
    reach: Reach,
    /// Per case, then per export: the out-pointers (bit n: parameter n) through which, passed null, the call goes on and hands out nothing (`null_answered`).
    null_answered: Vec<u32>,
    /// Per case, then per export: whether it takes a description an exception line has the glues judge.
    checked: Vec<bool>,
    /// Per case, then per export: whether it takes an interface id.
    riids: Vec<bool>,
    /// Per case, then per export: every optional out-pointer by the header's annotation, with its kind.
    optional_outs: Vec<Vec<(u32, OutKind)>>,
    /// Per case, then per export: whether the glues serve it (else it is refused, E_NOTIMPL, and asks nothing).
    glued: Vec<bool>,
    /// Per case, then per export: the optional out-pointers the comparing sweep passes null while another out of a fixed size is written (`compared_outs`).
    compared: Vec<u32>,
    /// Every limit of the serving glue a call draws a count or a text against.
    limits: Vec<Limit>,
}

/// A limit of the serving glue on a count or a text a case (or an export, numbered after the cases) draws.
///
/// The case, its name, the pick's number in its call, the limit, and what is drawn.
struct Limit {
    which: usize,
    name: String,
    pick: usize,
    most: u64,
    what: String,
}

/// The C caller's view of the set: every interface, its id, base and table, and the exports.
struct Plan {
    interfaces: Vec<Key>,
    index: BTreeMap<Key, usize>,
}

impl Plan {
    /// Returns the C caller's number of the interface `key`; an error naming `what` hands it out where the set holds none.
    fn number(&self, key: Option<&Key>, what: &str) -> Result<usize, String> {
        key.and_then(|key| self.index.get(key)).copied().ok_or_else(|| format!("{what}: an object of no interface the C caller lists"))
    }
}

impl Writer<'_, '_> {
    /// Returns one call of a table entry or an export, as C code inside a `case`.
    ///
    /// The arguments chosen, the call through the function read from the table (or the export's address), and what it
    /// handed out kept.
    fn c_call(&self, plan: &Plan, glued: &Glued, method: &Method, place: &str, function: &str, this: Option<&str>) -> Result<(String, Vec<Pick>), String> {
        let (parameters, returned) = self.c_signature(glued);
        let mut types: Vec<String> = Vec::new();
        if this.is_some() {
            types.push("void *".to_string());
        }
        for (name, rust) in &parameters {
            let c = c_type(rust);
            if c.is_empty() {
                return Err(format!("{}: parameter {name} of C type {rust} the C caller has no form for", method.name));
            }
            types.push(c.to_string());
        }
        let ret = c_type(&returned);
        if ret.is_empty() {
            return Err(format!("{}: a return of C type {returned} the C caller has no form for", method.name));
        }
        let mut text = String::new();
        let _ = writeln!(text, "        typedef {ret} (*F)({});", if types.is_empty() { c_types::VOID.to_string() } else { types.join(NAME_LIST_SEPARATOR) });
        let _ = writeln!(text, "        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
        // Counts first: each array it counts is allocated by it.
        let mut counts: BTreeMap<usize, String> = BTreeMap::new();
        // Every count and text the call draws, in the order it draws them (the limit sweep's numbering), each with the
        // serving glue's limit on it, if any.
        let mut picks: Vec<Pick> = Vec::new();
        // A count passed by value of an array out, and a count by pointer, are counts too: C allocates by them.
        let out_counts: Vec<usize> = glued.parts.iter().filter_map(|(_, part)| match part {
            Part::ValuesOut { count, .. } | Part::ObjectsOut { count, .. } => Some(*count),
            _ => None,
        }).collect();
        // Each count's limit as C names it, by the count's place.
        let mut most_of_count: BTreeMap<usize, &str> = BTreeMap::new();
        for (position, (_, part)) in glued.parts.iter().enumerate() {
            if matches!(part, Part::Count { .. } | Part::CountByPointer) || out_counts.contains(&position) {
                // Against the glue's limit on what it counts (src/glue.rs `count_limit`): bytes or elements.
                let most = super::count_limit(glued, position);
                let c_most = limit_in_c(most);
                let _ = writeln!(text, "        uint64_t n{position} = pick_count_most(s, {c_most});");
                counts.insert(position, format!("n{position}"));
                most_of_count.insert(position, c_most);
                // Where the glue keeps none of its own, the header's: a range's end, or a constant's number of descriptors.
                let ranged = glued.ranges.iter().find(|(count, ..)| *count == position).map(|(_, most, ..)| u64::from(*most));
                let of_descriptors = || {
                    glued.parts.iter().find_map(|(_, part)| match part {
                        Part::Descriptors { most, .. } => self.constant_number(most),
                        _ => None,
                    })
                };
                picks.push(Pick { most: most.map(super::limit_number).or(ranged).or_else(of_descriptors), what: format!("count {}", method.params[position].name) });
            }
            // A list of descriptors' range flag, which the list's allocation reads (the descriptor line).
            if matches!(part, Part::RangeFlag) {
                let _ = writeln!(text, "        int32_t a{position} = (int32_t)below(s, 2);");
            }
        }
        // A parameter whose GUID names the interface an object out is of: an interface id C chooses, known or not.
        let riids: Vec<usize> = glued.parts.iter().filter_map(|(_, part)| match part {
            Part::InterfaceOut { riid } => Some(*riid),
            _ => None,
        }).collect();
        let mut args: Vec<String> = Vec::new();
        if let Some(this) = this {
            args.push(this.to_string());
        }
        let mut after = String::new();
        let mut frees: Vec<String> = Vec::new();
        for (position, ((_, part), (_, rust))) in glued.parts.iter().zip(&parameters).enumerate() {
            let c = c_type(rust);
            let a = format!("a{position}");
            if riids.contains(&position) || matches!(part, Part::Riid) {
                let _ = writeln!(text, "        int {a}_interface = -1;\n        uint8_t *{a} = pick_riid(s, &{a}_interface);");
                frees.push(a.clone());
                args.push(a);
                continue;
            }
            match part {
                Part::Value { .. } if out_counts.contains(&position) => {
                    let _ = writeln!(text, "        {c} {a} = ({c})n{position};");
                }
                Part::Value { c: value_type, .. } => {
                    let value = if value_type == super::GUID_ABI {
                        "pick_guid(s)".to_string()
                    } else if value_type.starts_with('f') {
                        format!("({c})pick_float(s)")
                    } else {
                        format!("({c})pick_value(s)")
                    };
                    let _ = writeln!(text, "        {c} {a} = {value};");
                }
                Part::Count { .. } => {
                    let _ = writeln!(text, "        {c} {a} = ({c})n{position};");
                }
                Part::StructIn { coded, .. } if self.checked_param(place, &method.params[position].name) => {
                    // A description the header's ranges judge (an exception line): zeros while the checked sweep runs,
                    // which no rule lets through (every rule wants a size or a count of at least one).
                    let _ = writeln!(text, "        uint8_t *{a} = s->zero_checked ? zeroed(s, {size}) : maybe_bytes(s, {size});", size = coded.size);
                    frees.push(a.clone());
                }
                Part::StructIn { coded, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = maybe_bytes(s, {});", coded.size);
                    // Its GPU addresses (the GPU address line): each of C's choosing, mostly a buffer's.
                    for (_, _, _, offset, _) in &coded.addresses {
                        let _ = writeln!(text, "        if ({a}) {{ uint64_t value = pick_address(s); memcpy({a} + {offset}, &value, 8); }}");
                    }
                    frees.push(a.clone());
                    // Its fields that point at memory of their own (src/glue.rs `Indirect`): each at elements of C's (null now
                    // and then), as many as a count of C's choosing, each element's texts a text of ours or null; an object
                    // field one of C's choosing.
                    for (index, item) in coded.indirect.iter().enumerate() {
                        let p = format!("{a}_{index}");
                        let at = item.at_number;
                        let (size, texts) = match &item.what {
                            super::Pointed::Object { kind } => {
                                // In the limit sweep, an object of the field's kind (or null), so that the call goes on.
                                let interface = plan.number(Some(&self.g.kinds[*kind].root), &names::path(place, &method.params[position].name))?;
                                let _ = writeln!(text, "        if ({a}) {{ void *object = s->limit_on ? held_kind_polite(s, {interface}, 1) : pick_object(s, 1); memcpy({a} + {at}, &object, sizeof object); }}");
                                continue;
                            }
                            super::Pointed::Bytes => (1, Vec::new()),
                            super::Pointed::Values { size, .. } => (*size, Vec::new()),
                            super::Pointed::Records { coded: element } => (element.size, element.texts.iter().map(|(_, _, offset, _)| *offset).collect()),
                        };
                        let Some((_, count_at, count_type, _)) = &item.count else { continue };
                        // Against the glue's limit on what the field points at (src/glue.rs `most_of`).
                        let most = limit_in_c(Some(super::most_of(&item.what)));
                        let _ = writeln!(text, "        uint64_t {p}_n = pick_count_most(s, {most});\n        uint8_t *{p} = elements_most(s, {p}_n, {size}, {most});");
                        picks.push(Pick { most: Some(super::limit_number(super::most_of(&item.what))), what: format!("{} field {}", method.params[position].name, item.label) });
                        for offset in texts {
                            let _ = writeln!(text, "        if ({p}) for (uint64_t i = 0; i < ROOM(s, {p}_n, MOST); i++) put_text(s, {p} + i * {size} + {offset});");
                        }
                        let count = count_in_c(count_type, &format!("{p}_n"));
                        let _ = writeln!(text, "        if ({a}) {{ {count} memcpy({a} + {count_at}, &count, sizeof count); memcpy({a} + {at}, &{p}, sizeof {p}); }}");
                        frees.push(p);
                    }
                }
                Part::ValuesIn { count, size, element, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| C_ZERO.to_string());
                    let most = most_of_count.get(count).copied().unwrap_or("MOST");
                    let _ = writeln!(text, "        uint8_t *{a} = elements_most(s, {n}, {size}, {most});");
                    // A structure's texts: each a text of ours or null, never the random bytes' address.
                    if let Part::StructIn { coded, .. } = element.as_ref() {
                        for (_, _, offset, _) in &coded.texts {
                            let _ = writeln!(text, "        if ({a}) for (uint64_t i = 0; i < ROOM(s, {n}, MOST); i++) put_text(s, {a} + i * {size} + {offset});");
                        }
                        // Its GPU addresses (the GPU address line): each of C's choosing, mostly a buffer's; in the limit sweep
                        // every element zero but its addresses, each the start of the one buffer the call chose (sizes of
                        // zero), so that the call goes on.
                        if !coded.addresses.is_empty() {
                            let _ = writeln!(text, "        if ({a} && s->limit_on) memset({a}, 0, ROOM(s, {n}, MOST) * {size});");
                        }
                        // A union whose member a field picks (the selected-union line): in the limit sweep every element
                        // picks a member and holds no object, so that the call goes on; otherwise seven in eight pick one,
                        // each object of the member one of C's choosing, and the rest keep the picking field's random bytes.
                        if let Some(selected) = &coded.selected {
                            let values: Vec<String> = selected.members.iter().map(|(value, _)| value.to_string()).collect();
                            let mut cases = String::new();
                            for (value, offsets) in &selected.members {
                                let puts: String = offsets.iter().map(|offset| format!(" o = s->limit_on ? NULL : pick_object(s, 1); memcpy(e + {offset}, &o, sizeof o);")).collect();
                                let _ = write!(cases, " case {value}:{puts} break;");
                            }
                            let _ = writeln!(text, "        if ({a}) for (uint64_t i = 0; i < ROOM(s, {n}, MOST); i++) {{\n            uint8_t *e = {a} + i * {size};\n            if (!s->limit_on && below(s, 8) == 0) continue;\n            static const int32_t picked[] = {{{}}};\n            int32_t pick = picked[below(s, {})];\n            memcpy(e + {}, &pick, sizeof pick);\n            void *o;\n            switch (pick) {{{cases} }}\n        }}", values.join(NAME_LIST_SEPARATOR), values.len(), selected.at);
                        }
                        for (_, _, _, offset, _) in &coded.addresses {
                            let _ = writeln!(text, "        if ({a}) for (uint64_t i = 0; i < ROOM(s, {n}, MOST); i++) {{ uint64_t value = pick_address(s); memcpy({a} + i * {size} + {offset}, &value, 8); }}");
                        }
                    }
                    frees.push(a.clone());
                }
                Part::ObjectsIn { count, kinds, .. } => {
                    let kind = &kinds[0];
                    let n = counts.get(count).cloned().unwrap_or_else(|| C_ZERO.to_string());
                    let _ = writeln!(text, "        void **{a} = (void **)elements(s, {n}, sizeof(void *));");
                    // In the limit sweep, objects of the array's kind (or null), so that the call goes on.
                    let interface = plan.number(Some(&self.g.kinds[*kind].root), &names::path(place, &method.params[position].name))?;
                    let _ = writeln!(text, "        if ({a}) for (uint64_t i = 0; i < ROOM(s, {n}, MOST); i++) {a}[i] = s->limit_on ? held_kind_polite(s, {interface}, 1) : pick_object(s, 1);");
                    frees.push(a.clone());
                }
                Part::BytesOut { count, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| C_ZERO.to_string());
                    let _ = writeln!(text, "        uint8_t *{a} = out_bytes(s, {n});");
                    frees.push(a.clone());
                }
                Part::FixedIn { length, size, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = maybe_bytes(s, {});", length * size);
                    frees.push(a.clone());
                }
                Part::FixedOut { length, size, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = out_bytes_fixed(s, {});", length * size);
                    frees.push(a.clone());
                }
                Part::CountByPointer => {
                    let _ = writeln!(text, "        uint8_t *{a} = (uint8_t *)count_cell(s, n{position});");
                    frees.push(a.clone());
                }
                Part::ValuesOut { count, size, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| C_ZERO.to_string());
                    let _ = writeln!(text, "        uint8_t *{a} = out_elements(s, {n}, {size});");
                    frees.push(a.clone());
                }
                Part::ObjectsOut { count, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| C_ZERO.to_string());
                    let _ = writeln!(text, "        void **{a} = (void **)out_elements(s, {n}, sizeof(void *));");
                    let interface = plan.number(self.out_interface(&method.params[position]).as_ref(), &names::path(place, &method.params[position].name))?;
                    // Within the glue's limit the glue writes every element (a reference or null); past it, none.
                    let _ = writeln!(after, "        if ({a} && {n} <= MOST) for (uint64_t i = 0; i < {n}; i++) adopt(s, ok ? {a}[i] : NULL, {interface});");
                    frees.push(a.clone());
                }
                Part::Descriptor { by_pointer: false, .. } => {
                    let _ = writeln!(text, "        {c} {a} = ({c})pick_descriptor(s);");
                }
                Part::Address { .. } => {
                    let _ = writeln!(text, "        {c} {a} = ({c})pick_address(s);");
                }
                Part::Descriptor { by_pointer: true, .. } => {
                    // One descriptor handle by pointer, or null now and then (none).
                    let _ = writeln!(text, "        uint8_t *{a} = below(s, 4) ? elements(s, 1, 8) : NULL;\n        if ({a}) {{ uint64_t value = pick_descriptor(s); memcpy({a}, &value, 8); }}");
                    frees.push(a.clone());
                }
                Part::Descriptors { count, range, .. } => {
                    // That many descriptor handles (one for a range), each of C's choosing; the count as C chose it.
                    let n = counts.get(count).cloned().unwrap_or_else(|| C_ZERO.to_string());
                    let _ = writeln!(text, "        uint64_t {a}_n = a{range} ? 1 : {n};\n        uint8_t *{a} = elements(s, {a}_n, 8);");
                    let _ = writeln!(text, "        if ({a}) for (uint64_t i = 0; i < ROOM(s, {a}_n, MOST); i++) {{ uint64_t value = pick_descriptor(s); memcpy({a} + i * 8, &value, 8); }}");
                    frees.push(a.clone());
                }
                // Chosen with the counts, above.
                Part::RangeFlag => {}
                Part::InitialData { .. } | Part::Upload { .. } => {
                    // The bytes' length follows from a description C does not hold: none passed, which the glue refuses.
                    let _ = writeln!(text, "        const uint8_t *{a} = NULL;");
                }
                Part::TextIn { wide, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = pick_text(s, {});", if *wide { 2 } else { 1 });
                    // The serving glue copies a text of at most `MOST_TEXT_UNITS` units, its zero unit included
                    // (component-object-model's pointers.rs `read_text`): that many units but one, then the zero.
                    picks.push(Pick { most: Some(MOST_TEXT_UNITS - 1), what: format!("text {}", method.params[position].name) });
                    frees.push(a.clone());
                }
                Part::ObjectIn { optional, .. } => {
                    // While the out-pointers are swept: an object of the kind the parameter names, so that the call goes on;
                    // while the caller is polite, that or (for an optional one) null, never an object of another kind. The
                    // metadata types an interface in as the interface itself (its pointer is implied).
                    let param = &method.params[position];
                    let interface = plan.number(crate::emit::named(&param.ty).or_else(|| self.out_interface(param)).as_ref(), &names::path(place, &param.name))?;
                    let _ = writeln!(text, "        void *{a} = s->polite ? held_kind_polite(s, {interface}, {}) : s->null_out >= 0 || s->keep_mode ? held_kind(s, {interface}) : pick_object(s, 1);", i32::from(*optional));
                }
                Part::UnknownIn { .. } => {
                    // A foreign IUnknown is called by the glue: only a live COM object, ours, a released one of ours, or
                    // the caller's own foreign object.
                    let _ = writeln!(text, "        void *{a} = pick_object(s, 0);");
                }
                Part::Riid => {}
                Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } => {
                    let _ = writeln!(text, "        void **{a} = (void **)out_bytes_fixed(s, sizeof(void *));");
                    let param = &method.params[position];
                    // The interface asked for by its id, an argument before the object; else the one the parameter is typed as.
                    let asked = match part {
                        Part::InterfaceOut { riid } => Some(*riid),
                        _ => glued.parts.iter().position(|(_, part)| matches!(part, Part::Riid)),
                    };
                    let interface = match asked {
                        Some(riid) => format!("a{riid}_interface"),
                        None => plan.number(self.out_interface(param).as_ref(), &names::path(place, &param.name))?.to_string(),
                    };
                    let _ = writeln!(after, "        if ({a}) adopt(s, ok ? *{a} : NULL, {interface});");
                    frees.push(a.clone());
                }
                Part::ValueOut { size, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = out_bytes_fixed(s, {size});");
                    frees.push(a.clone());
                }
                Part::MappedOut { .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = out_bytes_fixed(s, sizeof(void *));");
                    frees.push(a.clone());
                }
                Part::StructOut { coded } | Part::LentOut { coded, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = out_bytes_fixed(s, {});", coded.size);
                    frees.push(a.clone());
                }
            }
            args.push(a);
        }
        // While the sweep passes one out-pointer null: that one is null.
        for (position, (_, part)) in glued.parts.iter().enumerate() {
            if is_out_pointer(part) {
                let a = format!("a{position}");
                let _ = writeln!(text, "        if (s->null_out == {position}) {{ free((void *){a}); {a} = NULL; }}");
            }
        }
        let call = format!("f({})", args.join(NAME_LIST_SEPARATOR));
        if glued.status {
            let _ = writeln!(text, "        int32_t st = {call};\n        int ok = st >= 0;");
            // A zeroed checked description is refused E_INVALIDARG before the implementation is asked.
            if self.has_checked(glued, method, place) {
                let _ = writeln!(text, "        if (s->zero_checked) {{ s->counted[CHECKED_CALLS]++; if (st != (int32_t)0x80070057u) s->counted[CHECKED_ACCEPTED]++; }}");
            }
            // An interface id passed null is refused E_INVALIDARG before the implementation is asked.
            if !riids.is_empty() || glued.parts.iter().any(|(_, part)| matches!(part, Part::Riid)) {
                let _ = writeln!(text, "        if (s->null_riid) {{ s->counted[NULL_RIIDS]++; s->riid_seen = 1; if (st != (int32_t)0x80070057u) s->counted[NULL_RIID_ACCEPTED]++; }}");
            }
            // A required out-pointer passed null is answered E_POINTER before anything else.
            for (position, ((_, part), param)) in glued.parts.iter().zip(&method.params).enumerate() {
                if matches!(part, Part::ObjectOut { .. } | Part::ValueOut { .. } | Part::StructOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. }) && !param.is_optional {
                    let _ = writeln!(text, "        if (s->null_out == {position} && st != (int32_t)0x80004003u) s->counted[NULL_OUT_ACCEPTED]++;");
                }
            }
        } else {
            let _ = writeln!(text, "        (void){call};\n        int ok = 1;");
        }
        let _ = writeln!(text, "        s->counted[ok ? SUCCEEDED : FAILED]++;\n        s->last_ok = ok;");
        // A failed call writes zeros to every single out given (src/glue_write.rs: "Every out-parameter is written on every
        // path: the answer, or zeros"; COM: an [out] interface pointer is null on failure), over the 0xa5 C put there.
        if glued.status {
            for (position, (_, part)) in glued.parts.iter().enumerate() {
                if let Some(size) = failure_zeroed_size(part) {
                    let _ = writeln!(text, "        if (!ok && a{position}) {{ s->counted[FAILED_OUTS]++; if (!all_zero((const uint8_t *)a{position}, {size})) s->counted[FAILED_OUT_WRONG]++; }}");
                }
            }
        }
        // Every value out of a fixed size the call wrote, which the comparing sweep keeps or compares (`note_out`).
        for (position, (_, part)) in glued.parts.iter().enumerate() {
            if let Some(size) = fixed_out_size(part) {
                let _ = writeln!(text, "        if (ok && s->keep_mode) note_out(s, {position}, a{position}, {size});");
            }
        }
        text.push_str(&after);
        for a in frees {
            let _ = writeln!(text, "        free((void *){a});");
        }
        Ok((text, picks))
    }

    /// Returns the C caller's source, the exports' fields in the order C takes them, how many entries it calls, the cases' names and what it can reach.
    fn c_caller(&self, plan: &Plan) -> Result<Caller, String> {
        let g = self.g;
        let mut c = String::new();
        let _ = writeln!(c, "/* {HEADER}\n   The hostile C caller (tools/api-crate-generator/src/glue_c_caller.rs). */\n");
        c.push_str(C_PRELUDE);
        let count = plan.interfaces.len();
        let _ = writeln!(c, "#define INTERFACES {count}\n#define MOST {MOST}u\n#define MOST_BYTES {MOST_BYTES}u\n#define CHECKED_BIT {CHECKED_BIT}\n#define NULL_RIID_BIT {NULL_RIID_BIT}\n#define NULL_TRIES {NULL_TRIES}\n#define LIMIT_TRIES {LIMIT_TRIES}\n");
        // Interface ids, bases and the interfaces each one's slots may be called through.
        let _ = writeln!(c, "static const uint8_t IIDS[INTERFACES][16] = {{");
        for key in &plan.interfaces {
            let guid = g.read.interfaces[key].guid.ok_or_else(|| format!("{}: no interface id", key.1))?;
            let mut bytes: Vec<u8> = guid.data1.to_le_bytes().to_vec();
            bytes.extend(guid.data2.to_le_bytes());
            bytes.extend(guid.data3.to_le_bytes());
            bytes.extend(guid.data4);
            let listed: Vec<String> = bytes.iter().map(|b| format!("{b:#04x}")).collect();
            let _ = writeln!(c, "    {{{}}}, /* {} */", listed.join(NAME_LIST_SEPARATOR), key.1);
        }
        let _ = writeln!(c, "}};\n\nstatic const int BASE[INTERFACES] = {{");
        for key in &plan.interfaces {
            let base = g.read.interfaces[key].base.as_ref().and_then(|base| plan.index.get(base)).and_then(|&index| i64::try_from(index).ok()).unwrap_or(-1);
            let _ = writeln!(c, "    {base}, /* {} */", key.1);
        }
        let _ = writeln!(c, "}};\n");
        // The cases: each interface's own glued slots, at its place in the table.
        let mut cases = String::new();
        let mut case = 0_usize;
        let mut case_interface: Vec<usize> = Vec::new();
        let mut case_names: Vec<String> = Vec::new();
        let mut case_apis: Vec<usize> = Vec::new();
        let mut case_makes: Vec<Vec<usize>> = Vec::new();
        let mut case_riid: Vec<bool> = Vec::new();
        let mut case_object_out: Vec<bool> = Vec::new();
        let mut case_outs: Vec<u32> = Vec::new();
        let mut case_checked: Vec<bool> = Vec::new();
        let mut case_null_answered: Vec<u32> = Vec::new();
        // How many calls of the implementation each case's call makes on the caller's thread: none for a getter answered
        // from what the glue recorded (an exception line), else one.
        let mut case_asks: Vec<bool> = Vec::new();
        let mut export_null_answered: Vec<u32> = Vec::new();
        // Per case, then per export: every optional out-pointer by its annotation, and whether the case is glued.
        let mut case_optional_outs: Vec<Vec<(u32, OutKind)>> = Vec::new();
        let mut case_glued: Vec<bool> = Vec::new();
        let mut case_compared: Vec<u32> = Vec::new();
        let mut export_compared: Vec<u32> = Vec::new();
        let mut export_optional_outs: Vec<Vec<(u32, OutKind)>> = Vec::new();
        let mut export_checked: Vec<bool> = Vec::new();
        let mut export_outs: Vec<u32> = Vec::new();
        let mut export_riid: Vec<bool> = Vec::new();
        let mut export_makes: Vec<usize> = Vec::new();
        let mut called = 0_usize;
        // Every limit of the serving glue the cases draw a count or text against, with the pick's number in its call.
        let mut limits: Vec<Limit> = Vec::new();
        let limits_of = |which: usize, name: &str, picks: Vec<Pick>| -> Vec<Limit> {
            picks.into_iter().enumerate().filter_map(|(pick, Pick { most, what })| Some(Limit { which, name: name.to_string(), pick, most: most?, what })).collect()
        };
        let saved = self.not_glued.borrow().len();
        for (interface_index, key) in plan.interfaces.iter().enumerate() {
            self.current.set(g.interface_api[key]);
            let slots = self.slots(key);
            for (position, slot) in slots.iter().enumerate() {
                if slot.interface != *key {
                    continue;
                }
                let place = 3 + position;
                let _ = writeln!(cases, "    case {case}: {{ /* {}::{} */", key.1, slot.method.name);
                // Reached: the entry called with `this` the object whose table it is in.
                let _ = writeln!(cases, "        void *this = pick_this(s, right);\n        if (this == right) s->reached[{case}]++;");
                case_interface.push(interface_index);
                case_names.push(names::path(&key.1, &slot.method.name));
                case_apis.push(g.interface_api[key]);
                let case_place = names::path(&key.1, &slot.method.name);
                // The Mapped line's Map and Unmap: the serving glue refuses both (src/api.rs `Exception::Mapped`).
                let serving_glued = slot.glued.as_ref().filter(|_| g.mapped_line_of(&case_place).is_none());
                case_asks.push(!g.exceptions().any(|exception| matches!(exception, crate::api::Exception::Kept { getter, .. } if *getter == case_place)));
                case_makes.push(serving_glued.map(|glued| self.kinds_made(glued, g.interface_api[key])).unwrap_or_default());
                case_riid.push(serving_glued.is_some_and(takes_riid));
                case_object_out.push(serving_glued.is_some_and(|glued| glued.parts.iter().any(|(_, part)| matches!(part, Part::ObjectOut { .. } | Part::ObjectsOut { .. }))));
                case_null_answered.push(match serving_glued {
                    Some(glued) => null_answered(glued, slot.method, &case_place)?,
                    None => 0,
                });
                case_optional_outs.push(optional_outs(slot.method));
                case_glued.push(serving_glued.is_some());
                case_compared.push(serving_glued.map_or(0, |glued| compared_outs(glued, *case_null_answered.last().unwrap_or(&0))));
                case_checked.push(serving_glued.is_some_and(|glued| self.has_checked(glued, slot.method, &names::path(&key.1, &slot.method.name))));
                case_outs.push(serving_glued.map_or(0, out_bits));
                match serving_glued {
                    Some(glued) => {
                        let (call, picks) = self.c_call(plan, glued, slot.method, &names::path(&key.1, &slot.method.name), &format!("(*(void ***)right)[{place}]"), Some("this"))?;
                        cases.push_str(&call);
                        limits.extend(limits_of(case, &case_place, picks));
                        called += 1;
                    }
                    None if self.answers(&case_place) => {
                        let refusal = self.refusal(slot.method).map_err(|why| format!("{}::{}: {why}", key.1, slot.method.name))?;
                        cases.push_str(&self.answered_call(&case_place, &refusal, &format!("(*(void ***)right)[{place}]"))?);
                        called += 1;
                    }
                    None => {
                        let refusal = self.refusal(slot.method).map_err(|why| format!("{}::{}: {why}", key.1, slot.method.name))?;
                        cases.push_str(&refused_call(&refusal, crate::emit::named(&slot.method.return_type).is_some_and(|k| k.1 == STATUS_TYPE), &format!("(*(void ***)right)[{place}]"))?);
                        called += 1;
                    }
                }
                let _ = writeln!(cases, "        break;\n    }}");
                case += 1;
            }
        }
        // The exports, each from the address Rust gave, in the order of `exports`.
        let mut exports: Vec<(usize, String)> = Vec::new();
        let mut export_cases = String::new();
        for (api, spec) in g.apis.iter().enumerate().skip(1) {
            if spec.top_trait.is_none() {
                continue;
            }
            self.current.set(api);
            for function in self.export_functions(api) {
                let Ok(glued) = self.glue_of(function, &function.name) else { continue };
                export_makes.extend(self.kinds_made(&glued, api));
                export_riid.push(takes_riid(&glued));
                export_null_answered.push(null_answered(&glued, function, &function.name)?);
                export_compared.push(compared_outs(&glued, *export_null_answered.last().unwrap_or(&0)));
                export_optional_outs.push(optional_outs(function));
                export_checked.push(self.has_checked(&glued, function, &function.name));
                export_outs.push(out_bits(&glued));
                let at = exports.len();
                let _ = writeln!(export_cases, "    case {at}: {{ /* {} */", function.name);
                let (call, picks) = self.c_call(plan, &glued, function, &function.name, &format!("exports[{at}]"), None)?;
                export_cases.push_str(&call);
                limits.extend(limits_of(case + at, &function.name, picks));
                let _ = writeln!(export_cases, "        break;\n    }}");
                exports.push((api, snake(&function.name)));
                called += 1;
            }
        }
        self.not_glued.borrow_mut().truncate(saved);
        let reach = self.reach(plan, &case_interface, &case_makes, &export_makes);
        let _ = writeln!(c, "#define CASES {case}\n#define EXPORTS {}\n", exports.len());
        let interfaces_of_cases: Vec<String> = case_interface.iter().map(ToString::to_string).collect();
        let _ = writeln!(c, "/* The interface each case's entry is in. */\nstatic const uint16_t CASE_INTERFACE[CASES ? CASES : 1] = {{{}}};\n", if interfaces_of_cases.is_empty() { C_ZERO.to_string() } else { interfaces_of_cases.join(NAME_LIST_SEPARATOR) });
        let flags = |takes: &[bool]| if takes.is_empty() { C_ZERO.to_string() } else { takes.iter().map(|takes| if *takes { "1" } else { C_ZERO }).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR) };
        let _ = writeln!(c, "/* Whether each case, and each export, takes the id of the interface it hands out. */\nstatic const uint8_t CASE_RIID[CASES ? CASES : 1] = {{{}}};\nstatic const uint8_t EXPORT_RIID[EXPORTS ? EXPORTS : 1] = {{{}}};\n/* Whether each case hands out an object of a kind its parameters do not name by id. */\nstatic const uint8_t CASE_MAKES[CASES ? CASES : 1] = {{{}}};\n", flags(&case_riid), flags(&export_riid), flags(&case_object_out));
        let _ = writeln!(c, "/* Whether each case's call asks the implementation once (else never: a getter answered from what the glue recorded,\n   an exception line); every export's asks it once. */\nstatic const uint8_t CASE_ASKS[CASES ? CASES : 1] = {{{}}};\n", flags(&case_asks));
        let _ = writeln!(c, "/* Whether each case, and each export, takes a description the header's ranges judge (an exception line). */\nstatic const uint8_t CASE_CHECKED[CASES ? CASES : 1] = {{{}}};\nstatic const uint8_t EXPORT_CHECKED[EXPORTS ? EXPORTS : 1] = {{{}}};\n", flags(&case_checked), flags(&export_checked));
        // For each interface, the cases an object obtained as it may be called with: its own slots and its bases'.
        for (interface_index, _) in plan.interfaces.iter().enumerate() {
            let mut ancestors = vec![interface_index];
            let mut at = interface_index;
            while let Some(base) = g.read.interfaces[&plan.interfaces[at]].base.as_ref().and_then(|base| plan.index.get(base)) {
                ancestors.push(*base);
                at = *base;
            }
            let listed: Vec<String> = case_interface.iter().enumerate().filter(|(_, owner)| ancestors.contains(owner)).map(|(which, _)| which.to_string()).collect();
            if listed.is_empty() {
                let _ = writeln!(c, "static const uint16_t CASES_OF_{interface_index}[1] = {{0}};\n#define COUNT_OF_{interface_index} 0");
            } else {
                let _ = writeln!(c, "static const uint16_t CASES_OF_{interface_index}[] = {{{}}};\n#define COUNT_OF_{interface_index} {}", listed.join(NAME_LIST_SEPARATOR), listed.len());
            }
        }
        let of: Vec<String> = (0..plan.interfaces.len()).map(|at| format!("CASES_OF_{at}")).collect();
        let counts: Vec<String> = (0..plan.interfaces.len()).map(|at| format!("COUNT_OF_{at}")).collect();
        let _ = writeln!(c, "static const uint16_t *const CASES_OF[INTERFACES] = {{{}}};\nstatic const uint32_t CASE_COUNT[INTERFACES] = {{{}}};\n", of.join(NAME_LIST_SEPARATOR), counts.join(NAME_LIST_SEPARATOR));
        let outs: Vec<String> = case_outs.iter().map(|mask| format!("{mask:#x}u")).collect();
        let _ = writeln!(c, "/* Each case's out-pointers, by parameter position (bit n: parameter n). */\nstatic const uint32_t CASE_OUTS[CASES ? CASES : 1] = {{{}}};\n", if outs.is_empty() { C_ZERO.to_string() } else { outs.join(NAME_LIST_SEPARATOR) });
        let export_masks: Vec<String> = export_outs.iter().map(|mask| format!("{mask:#x}u")).collect();
        let _ = writeln!(c, "/* Each export's out-pointers, by parameter position. */\nstatic const uint32_t EXPORT_OUTS[EXPORTS ? EXPORTS : 1] = {{{}}};\n", if export_masks.is_empty() { C_ZERO.to_string() } else { export_masks.join(NAME_LIST_SEPARATOR) });
        let made = self.answers_of_made(plan, &case_names)?;
        let rows: Vec<String> = made.iter().map(|[maker, answerer, interface, first]| format!("{{{maker}, {answerer}, {interface}, {first}}}")).collect();
        let _ = writeln!(c, "/* Each answer the serving glue gives itself of an object it made (a heap's starts, a buffer's address): the case that\n   makes the object, the case that answers, the interface asked for, and the first word of the object's description (a\n   heap's type, a resource's dimension). */\n#define MADE_ANSWERS {}\nstatic const uint16_t MADE_ANSWER[MADE_ANSWERS ? MADE_ANSWERS : 1][4] = {{{}}};\n", rows.len(), if rows.is_empty() { "{0}".to_string() } else { rows.join(NAME_LIST_SEPARATOR) });
        c.push_str(C_RUN);
        let _ = writeln!(c, "static void call_slot(State *s, uint64_t which, void *right) {{\n    switch (which) {{\n{cases}{SELF_CASES}    default: break;\n    }}\n}}\n");
        let _ = writeln!(c, "static void call_export(State *s, const uintptr_t *exports, uint64_t which) {{\n    if (which < EXPORTS) s->reached[CASES + which]++;\n    switch (which) {{\n{export_cases}    default: (void)exports; break;\n    }}\n}}\n");
        c.push_str(C_RUN_ENTRY);
        let export_glued = vec![true; export_optional_outs.len()];
        Ok(Caller {
            c,
            exports,
            called,
            case_names,
            case_apis,
            reach,
            null_answered: case_null_answered.into_iter().chain(export_null_answered).collect(),
            checked: case_checked.into_iter().chain(export_checked).collect(),
            riids: case_riid.iter().chain(&export_riid).copied().collect(),
            optional_outs: case_optional_outs.into_iter().chain(export_optional_outs).collect(),
            glued: case_glued.into_iter().chain(export_glued).collect(),
            compared: case_compared.into_iter().chain(export_compared).collect(),
            limits,
        })
    }

    /// Returns each answer the serving glue gives itself of an object it made (the descriptor and GPU address lines).
    ///
    /// Each is the case that makes the object, the case that answers, both by `cases` (every case's method), the number of
    /// the interface the object is asked for as, and the first word of its description: a heap of each type a method takes
    /// a descriptor of, and a buffer.
    fn answers_of_made(&self, plan: &Plan, cases: &[String]) -> Result<Vec<[usize; 4]>, String> {
        let mut rows: BTreeSet<(&str, &str, &str, i32)> = BTreeSet::new();
        if let Some(crate::api::Exception::Descriptors { heap, made_by, start, gpu_start, .. }) = self.g.descriptors_line() {
            rows.extend(self.g.exceptions().filter_map(|line| match line {
                crate::api::Exception::DescriptorOf { heap_type, gpu, .. } => Some((*made_by, if *gpu { *gpu_start } else { *start }, *heap, *heap_type)),
                _ => None,
            }));
        }
        if let Some(crate::api::Exception::Addresses { resource, address, made_by, .. }) = self.g.addresses_line() {
            rows.insert((*made_by, *address, *resource, BUFFER_DIMENSION));
        }
        let case = |method: &str| cases.iter().position(|case| case == method).ok_or_else(|| format!("{method}: no case of the C caller"));
        let number = |interface: &str, maker: &str| plan.number(plan.interfaces.iter().find(|key| key.1 == interface), maker);
        rows.into_iter().map(|(maker, answerer, interface, first)| Ok([case(maker)?, case(answerer)?, number(interface, maker)?, usize::try_from(first).map_err(|error| error.to_string())?])).collect()
    }

    /// Returns the number of the constant at `path`, as the header names it.
    fn constant_number(&self, path: &str) -> Option<u64> {
        let name = path.rsplit(PATH_SEPARATOR).next()?;
        let (_, field) = self.g.read.constants.iter().find(|((_, constant), _)| constant == name)?;
        match field.constant {
            Some(crate::metadata::Literal::Integer(number)) => u64::try_from(number).ok(),
            _ => None,
        }
    }

    /// Returns whether `param` of the method at `place` is a description of a length, which the glues judge and refuse where it is of zeros.
    fn checked_param(&self, place: &str, param: &str) -> bool {
        self.g.checked_rule(place, param).is_some_and(|rule| rule.starts_with(super::write::LENGTHS_RULES))
    }

    /// Returns whether a glued entry takes a description an exception line has the glues judge.
    fn has_checked(&self, glued: &Glued, method: &Method, place: &str) -> bool {
        glued.parts.iter().zip(&method.params).any(|((_, part), param)| matches!(part, Part::StructIn { .. }) && self.checked_param(place, &param.name))
    }

    /// Returns the kinds of object a glued entry or export of `api` can hand out.
    ///
    /// Its objects out, and for an interface asked by its id any kind of the API (the API's `UnknownObject`, asked for
    /// that id).
    fn kinds_made(&self, glued: &Glued, api: usize) -> Vec<usize> {
        let mut made = Vec::new();
        for (_, part) in &glued.parts {
            match part {
                Part::ObjectOut { kinds, .. } => made.extend(kinds.iter().copied()),
                Part::ObjectsOut { kind, .. } => made.push(*kind),
                Part::InterfaceOut { .. } => {
                    made.extend(self.g.kinds_of(api));
                }
                // A bound object is of the kind an API built on this one binds to it (an exception line).
                Part::BoundOut { name } => {
                    let built_on = (0..self.g.apis.len()).filter(|on| *on != api).flat_map(|on| self.bound_names(api, on));
                    made.extend(built_on.filter(|(bound, _)| bound == name).map(|(_, kind)| kind));
                }
                _ => {}
            }
        }
        made
    }

    /// Returns the interfaces an object of `kind` answers by QueryInterface: its own chain with every base, and its faces'.
    fn answered(&self, plan: &Plan, kind: usize) -> BTreeSet<usize> {
        let g = self.g;
        let k = &g.kinds[kind];
        let mut keys: BTreeSet<Key> = k.ancestors.clone();
        for face_key in g.face_keys(k) {
            keys.extend(g.bases_of(&face_key));
        }
        keys.iter().filter_map(|key| plan.index.get(key).copied()).collect()
    }

    /// Returns, from the exports, what the caller can come to hold.
    ///
    /// Every interface of every kind made, and what the entries of those interfaces make in turn, until nothing more is
    /// made.
    fn reach(&self, plan: &Plan, case_interface: &[usize], case_makes: &[Vec<usize>], export_makes: &[usize]) -> Reach {
        let g = self.g;
        let is_a = |have: usize, want: usize| g.bases_of(&plan.interfaces[have]).iter().any(|base| plan.index.get(base) == Some(&want));
        let mut made: BTreeSet<usize> = export_makes.iter().copied().collect();
        let mut held: BTreeSet<usize> = BTreeSet::new();
        loop {
            let before = (made.len(), held.len());
            for &kind in &made {
                held.extend(self.answered(plan, kind));
            }
            for (case, &interface) in case_interface.iter().enumerate() {
                if held.iter().any(|&have| is_a(have, interface)) {
                    made.extend(case_makes[case].iter().copied());
                }
            }
            if (made.len(), held.len()) == before {
                break;
            }
        }
        let reachable: Vec<bool> = case_interface.iter().map(|&interface| held.iter().any(|&have| is_a(have, interface))).collect();
        let unreachable_interfaces = case_interface.iter().zip(&reachable).filter(|(_, reached)| !**reached).map(|(&interface, _)| plan.interfaces[interface].1.clone()).collect();
        Reach { reachable, unreachable_interfaces }
    }

    /// Returns the APIs whose hostile crates count the calls they are asked (src/glue_hostile.rs HOSTILE_ASKED).
    ///
    /// The API of each case and export of the C caller, whose null sweep reads those counts.
    ///
    /// Worked out once from the C caller itself.
    pub(super) fn asked_apis(&self) -> Result<BTreeSet<usize>, String> {
        if let Some(apis) = self.asked.borrow().as_ref() {
            return Ok(apis.clone());
        }
        let g = self.g;
        let interfaces: Vec<Key> = g.interface_api.keys().filter(|key| g.read.interfaces.contains_key(*key)).cloned().collect();
        let index: BTreeMap<Key, usize> = interfaces.iter().enumerate().map(|(at, key)| (key.clone(), at)).collect();
        let previous = self.current.get();
        let caller = self.c_caller(&Plan { interfaces, index });
        self.current.set(previous);
        let caller = caller?;
        let apis: BTreeSet<usize> = caller.case_apis.iter().copied().chain(caller.exports.iter().map(|(api, _)| *api)).collect();
        *self.asked.borrow_mut() = Some(apis.clone());
        Ok(apis)
    }

    /// Returns the exports of `api` the serving glue writes, as write_direct selects them.
    fn export_functions(&self, api: usize) -> Vec<&Method> {
        let g = self.g;
        let spec = g.apis[api];
        g.read
            .functions
            .iter()
            .filter(|((namespace, _), _)| spec.namespaces.contains(&namespace.as_str()))
            .map(|(_, function)| function)
            .filter(|function| spec.library.is_some_and(|library| function.library.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(library))))
            .filter(|function| spec.only.is_empty() || spec.only.contains(&function.name.as_str()))
            .collect()
    }
}

/// The four kinds of out-pointer the header's annotation gives, read from the metadata's flags and attributes alone (no part of the glue).
///
/// In and out (`_Inout_`); an array whose length another parameter holds (`_Out_writes_(n)`, `_Out_writes_bytes_(n)`:
/// `NativeArrayInfo`'s `CountParamIndex`, or `MemorySize`; no parameter of the sets is counted by a field,
/// `CountFieldName`, which only fields are); an array of a fixed length (`NativeArrayInfo`'s `CountConst`); else a
/// single one (`_Out_`). Checked in that order: the first that holds is the kind.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum OutKind {
    Single,
    Array,
    Counted,
    InOut,
}

impl OutKind {
    /// Every kind, in the order the C caller's crate lists their counts.
    pub(super) const ALL: [OutKind; 4] = [OutKind::Single, OutKind::Array, OutKind::Counted, OutKind::InOut];

    /// Returns the kind's name in the C caller's crate.
    pub(super) fn name(self) -> &'static str {
        match self {
            OutKind::Single => "single",
            OutKind::Array => "array",
            OutKind::Counted => "counted",
            OutKind::InOut => "in-out",
        }
    }

    /// Returns the kind of out-pointer `param` is, from its annotation; none for a parameter the callee does not write.
    pub(super) fn of(param: &crate::metadata::Param) -> Option<OutKind> {
        if !param.is_out {
            return None;
        }
        if param.is_in {
            return Some(OutKind::InOut);
        }
        let array = crate::metadata::attribute_named(&param.attributes, ARRAY);
        let counted_by = |name: &str| array.is_some_and(|array| array.arguments.iter().any(|(argument, _)| argument == name));
        if counted_by(COUNT_PARAMETER) || crate::metadata::attribute_named(&param.attributes, MEMORY_SIZE).is_some() {
            return Some(OutKind::Counted);
        }
        if array.is_some() {
            return Some(OutKind::Array);
        }
        Some(OutKind::Single)
    }
}

/// D3D12_RESOURCE_DIMENSION_BUFFER, the first word of a buffer's description (d3d12.h).
const BUFFER_DIMENSION: i32 = 1;

/// The width of each call's masks of parameters: a mask is a `u32` (`CASE_OUTS`, `EXPORT_OUTS`, `NULL_ANSWERED`).
const OUT_BITS: usize = 32;

/// Returns each out-pointer of a glued call, one bit per parameter.
///
/// Read after `null_answered` passed the call, which refuses an out-pointer past `OUT_BITS`, where the bits end.
fn out_bits(glued: &Glued) -> u32 {
    let bits = std::iter::successors(Some(1_u32), |bit| bit.checked_shl(1));
    glued.parts.iter().zip(bits).filter(|((_, part), _)| is_out_pointer(part)).map(|(_, bit)| bit).sum()
}

/// Returns the out-pointers of an entry that may be null, by the header's promise.
///
/// Passed null, the call goes on, reaches the implementation exactly as with it given and hands nothing out through it:
/// every parameter the header annotates as optional and written (`OutKind::of`, of whatever kind).
///
/// A required one passed null is outside the header's contract: the sweep still passes it null (a status answers
/// E_POINTER, and nothing may leak), but promises no more. One bit per parameter: an out-pointer past the mask's width
/// fails generation here, the first reading of every glued call, so every mask after it holds all of its call's
/// out-pointers. The C caller's sweep passes null exactly the pointers the glue reads as written (`is_out_pointer`);
/// the two readings must name the same parameters, or nothing is written.
fn null_answered(glued: &Glued, method: &Method, place: &str) -> Result<u32, String> {
    let mut mask = 0_u32;
    for (position, ((_, part), param)) in glued.parts.iter().zip(&method.params).enumerate() {
        let written = OutKind::of(param).is_some();
        if written != is_out_pointer(part) {
            return Err(format!("{place}: parameter {position} ({}) is {} by its annotation but {} by the glue's reading", param.name, if written { "written" } else { "not written" }, if written { "not written" } else { "written" }));
        }
        if written && position >= OUT_BITS {
            return Err(format!("{place}: an out-pointer at parameter {position}, past the C caller's {OUT_BITS} bits"));
        }
        if written && param.is_optional {
            mask |= 1 << position;
        }
    }
    Ok(mask)
}

/// Returns every parameter of `method` the header annotates as optional and written, with its kind: one row per parameter.
fn optional_outs(method: &Method) -> Vec<(u32, OutKind)> {
    method
        .params
        .iter()
        .enumerate()
        .filter(|(_, param)| param.is_optional)
        .filter_map(|(position, param)| Some((u32::try_from(position).ok()?, OutKind::of(param)?)))
        .collect()
}

/// Returns the bytes a value out of a fixed size writes (a value, a structure, a fixed array), which the comparing sweep compares.
///
/// None for any other part.
fn fixed_out_size(part: &Part) -> Option<u64> {
    match part {
        Part::ValueOut { size, .. } => Some(*size),
        Part::StructOut { coded } => Some(coded.size),
        Part::FixedOut { length, size, .. } => Some(length * size),
        _ => None,
    }
}

/// Returns the optional out-pointers the comparing sweep passes null while another out is written.
///
/// The other out is of a fixed size, bit n stands for parameter n, and `optional` holds the entry's optional ones
/// (`null_answered`'s, each below 32). A call with it null must write every other out as a call with it given does: the
/// header's promise that a null optional out drops only its own answer.
fn compared_outs(glued: &Glued, optional: u32) -> u32 {
    let fixed: Vec<u32> = glued.parts.iter().enumerate().filter(|(_, (_, part))| fixed_out_size(part).is_some()).filter_map(|(position, _)| u32::try_from(position).ok()).collect();
    (0..u32::BITS).filter(|position| optional >> position & 1 == 1 && fixed.iter().any(|other| other != position)).map(|position| 1 << position).fold(0, core::ops::BitOr::bitor)
}

/// Returns whether a part is a pointer the callee writes through (an out-pointer, which the sweep passes null).
fn is_out_pointer(part: &Part) -> bool {
    matches!(part, Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } | Part::ValueOut { .. } | Part::StructOut { .. } | Part::LentOut { .. } | Part::MappedOut { .. } | Part::FixedOut { .. } | Part::BytesOut { .. } | Part::ValuesOut { .. } | Part::ObjectsOut { .. } | Part::CountByPointer)
}

/// Returns a call of an entry that refuses its method.
///
/// Arguments of the right types and any values, a pointer's too, where it reads and writes nothing, an out-buffer of exactly the size it
/// writes where it writes (null now and then), its answer checked and what it wrote checked to be COM's null or zeros.
fn refused_call(refusal: &super::Refusal, status: bool, function: &str) -> Result<String, String> {
    let mut c_types = vec!["void *".to_string()];
    let mut args = vec!["this".to_string()];
    let mut text = String::new();
    let mut checks = String::new();
    for (at, (_, ty, writes)) in refusal.params.iter().enumerate() {
        let c = c_type(ty);
        if c.is_empty() {
            return Err(format!("a refused entry's parameter of C type {ty} the C caller has no form for"));
        }
        c_types.push(c.to_string());
        if let Some(size) = writes.c_size() {
            let _ = writeln!(text, "        uint8_t *w{at} = out_bytes_fixed(s, {size});");
            let _ = writeln!(checks, "        if (w{at}) {{ for (uint64_t i = 0; i < {size}; i++) if (w{at}[i]) {{ s->counted[REFUSED_WRONG]++; break; }} free(w{at}); }}");
            args.push(format!("w{at}"));
            continue;
        }
        args.push(match c {
            "GuidAbi" => "pick_guid(s)".to_string(),
            _ if c_types::FLOATS.contains(&c) => format!("({c})pick_float(s)"),
            _ => format!("({c})pick_value(s)"),
        });
    }
    let returned = refusal.returned.as_str();
    let ret = c_type(returned);
    if ret.is_empty() {
        return Err(format!("a refused entry's return of C type {returned} the C caller has no form for"));
    }
    let _ = writeln!(text, "        typedef {ret} (*F)({});", c_types.join(NAME_LIST_SEPARATOR));
    let _ = writeln!(text, "        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
    if status {
        let _ = writeln!(text, "        if (f({}) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;", args.join(NAME_LIST_SEPARATOR));
    } else {
        let _ = writeln!(text, "        (void)f({});", args.join(NAME_LIST_SEPARATOR));
    }
    text.push_str(&checks);
    let _ = writeln!(text, "        s->counted[REFUSED]++;");
    Ok(text)
}

impl Writer<'_, '_> {
    /// Returns a case of an entry the serving glue answers itself (the descriptor line's start or increment).
    ///
    /// The call, its answer kept (a start, for descriptors to come) and checked against what the line promises.
    fn answered_call(&self, place: &str, refusal: &super::Refusal, function: &str) -> Result<String, String> {
        let mut text = String::new();
        if self.answers_address(place) {
            // A buffer's GPU address: zero (no buffer of ours), or a start of the serving glue's ranges, above every 32-bit
            // number and aligned to 64 KiB (the GPU address line).
            let returned = c_type(&refusal.returned);
            let _ = writeln!(text, "        typedef {returned} (*F)(void *);\n        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
            let _ = writeln!(text, "        {returned} address = f(this);\n        s->counted[ANSWERED]++;");
            let _ = writeln!(text, "        if (address && (address < (1ull << 32) || address % (1ull << 16))) s->counted[ANSWERED_WRONG]++;\n        remember_address(s, address);");
            return Ok(text);
        }
        let Some(crate::api::Exception::Descriptors { start, gpu_start, .. }) = self.g.descriptors_line() else { return Err("an answered entry with no descriptor line".to_string()) };
        if place == *start || place == *gpu_start {
            // RetVal: the handle written through the caller's pointer, which is answered; zero, or the start of a heap's
            // span (2^44 and a whole number of 2^32 spans past it), 16 more for a GPU start.
            let offset = if place == *gpu_start { 16 } else { 0 };
            let _ = writeln!(text, "        typedef uint8_t *(*F)(void *, uint8_t *);\n        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
            let _ = writeln!(text, "        uint8_t *w0 = out_bytes_fixed(s, 8);\n        uint8_t *returned = f(this, w0);\n        s->counted[ANSWERED]++;");
            let _ = writeln!(text, "        if (returned != w0) s->counted[ANSWERED_WRONG]++;");
            let _ = writeln!(text, "        if (w0) {{\n            uint64_t value;\n            memcpy(&value, w0, 8);\n            if (value && (value < (1ull << 44) + {offset}u || (value - (1ull << 44) - {offset}u) % (1ull << 32))) s->counted[ANSWERED_WRONG]++;\n            remember_start(s, value);\n            free(w0);\n        }}");
        } else {
            // The increment: 32 for each heap type (0 to 3) of a device of ours, zero for any other type; zero or 32 for
            // any `this`.
            let returned = c_type(&refusal.returned);
            let parameter = refusal.params.first().map_or("", |(_, c, _)| c_type(c));
            let _ = writeln!(text, "        typedef {returned} (*F)(void *, {parameter});\n        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
            let _ = writeln!(text, "        {parameter} type = ({parameter})pick_value(s);\n        {returned} increment = f(this, type);\n        s->counted[ANSWERED]++;");
            let _ = writeln!(text, "        if (increment != ((type >= 0 && type < 4) ? 32u : 0u) && !(increment == 0 && this != right)) s->counted[ANSWERED_WRONG]++;");
        }
        Ok(text)
    }
}

/// Writes the C caller crate beside Direct3D 11's direct crate: caller.c, build.rs, lib.rs, the manifest and the test.
pub(in crate::emit) fn write_c_caller(writer: &Writer<'_, '_>, crates: &Path) -> Result<String, String> {
    let g = writer.g;
    let Some(d3d11) = g.apis.iter().position(|api| api.folder == crate::api::DIRECT3D_11.folder) else { return Ok(String::new()) };
    let interfaces: Vec<Key> = g.interface_api.keys().filter(|key| g.read.interfaces.contains_key(*key)).cloned().collect();
    let index: BTreeMap<Key, usize> = interfaces.iter().enumerate().map(|(at, key)| (key.clone(), at)).collect();
    let plan = Plan { interfaces, index };
    let Caller { c, exports, called, case_names, reach, null_answered, checked, riids, optional_outs, glued, compared, limits, .. } = writer.c_caller(&plan)?;
    // The interfaces no object the caller can hold answers must be exactly those src/api.rs names, each with its reason.
    let listed: &[(&str, &str)] = crate::api::UNREACHABLE_IN_WHOLE;
    let listed_names: BTreeSet<String> = listed.iter().map(|(name, _)| (*name).to_string()).collect();
    if listed_names != reach.unreachable_interfaces {
        return Err(format!(
            "C CALLER REACH: the interfaces no object the caller can hold answers are {:?}; src/api.rs lists {:?}",
            reach.unreachable_interfaces, listed_names
        ));
    }
    let reasons: BTreeMap<&str, &str> = listed.iter().copied().collect();
    let unreachable: Vec<(String, &str)> = case_names
        .iter()
        .zip(&reach.reachable)
        .filter(|(_, reachable)| !**reachable)
        .map(|(name, _)| {
            let interface = name.split(PATH_SEPARATOR).next().unwrap_or_default();
            (name.clone(), reasons.get(interface).copied().unwrap_or_default())
        })
        .collect();
    // The C caller is the direct crate's own integration test (tests/c_caller), its C compiled by the direct crate's
    // build.rs only under the `c-caller` feature, which the suite's job turns on: the root manifest is not changed.
    let direct = crates.join(g.apis[d3d11].folder).join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER);
    let folder = direct.join(TESTS_FOLDER).join("c_caller");
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    std::fs::write(folder.join("caller.c"), c).map_err(|error| error.to_string())?;
    let main = super::write::serialized(include_str!("../harness/c-caller/c_caller.rs")).replace("use wcontainers_direct3d_11_direct_c_caller::", "mod caller;\n\nuse caller::");
    std::fs::write(folder.join("main.rs"), main).map_err(|error| error.to_string())?;
    // The exactly sized C caller and stand-in system (tests/exact): they need every shape's rules and the reference
    // (lengths_reference.rs).
    let exact = direct.join(TESTS_FOLDER).join("exact");
    std::fs::create_dir_all(&exact).map_err(|error| format!("{}: {error}", exact.display()))?;
    std::fs::write(exact.join("exact.c"), include_str!("../templates/direct3d-11-direct/exact.c")).map_err(|error| error.to_string())?;
    std::fs::write(exact.join("main.rs"), format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-11-direct/exact.rs"))).map_err(|error| error.to_string())?;
    // lib.rs: the one entry into C, and the exports of the hostile implementation in C's order.
    let mut lib = String::new();
    let _ = writeln!(lib, "//! {HEADER}\n//!\n//! The hostile C caller (src/glue_c_caller.rs): caller.c calls every entry of every table and every export with raw");
    let _ = writeln!(lib, "//! pointers and counts of its own choosing; `run` hands it the exports and returns what it counted.\n");
    let mut uses: Vec<String> = Vec::new();
    for (api, spec) in g.apis.iter().enumerate() {
        if exports.iter().any(|(a, _)| *a == api) {
            uses.push(format!("use {}_direct as {};", names::crate_name(&package(spec)), direct_alias(spec.folder)));
        }
    }
    uses.push(format!("use {}_hostile::HostileLibrary;", names::crate_name(&package(g.apis[d3d11]))));
    let _ = writeln!(lib, "{}\n", uses.join(LINE_BREAK));
    let names: Vec<String> = COUNTED.iter().map(|name| format!("\"{name}\"")).collect();
    let _ = writeln!(lib, "/// What one run counts, in the order the C writes them.\npub const COUNTED: [&str; {}] = [{}];\n", COUNTED.len(), names.join(NAME_LIST_SEPARATOR));
    let _ = writeln!(lib, "/// How many exports the C takes.\npub const EXPORTS: usize = {};\n", exports.len());
    let _ = writeln!(lib, "/// How many table entries and exports the C calls.\npub const CALLED: usize = {called};\n");
    // A method's or an export's text by its constant in its API's `names` module (src/emit.rs `text_path`), any other
    // text as itself.
    let named = |text: &str| g.text_path(text).map_or_else(|| format!("\"{text}\""), |path| format!("wcontainers_{path}"));
    let quoted = |names: &mut dyn Iterator<Item = String>| names.map(|name| format!("    {},", named(&name))).collect::<Vec<_>>().join(LINE_BREAK);
    let _ = writeln!(lib, "/// Each case of the C, by its place: the table entry it calls, as `Interface::Method`.\npub const CASES: [&str; {}] = [\n{}\n];\n", case_names.len(), quoted(&mut case_names.iter().cloned()));
    let _ = writeln!(lib, "/// Each export the C calls, by its place after the cases.\npub const EXPORT_NAMES: [&str; {}] = [\n{}\n];\n", exports.len(), quoted(&mut exports.iter().map(|(_, name)| name.clone())));
    let unreachable_rows: Vec<String> = unreachable.iter().map(|(name, why)| format!("    ({}, \"{why}\"),", named(name))).collect();
    let _ = writeln!(
        lib,
        "/// The cases no object the caller can hold answers, by name, each with why (src/api.rs): never reached, whatever the\n/// run. Every other case and export must be reached.\npub const UNREACHABLE: [(&str, &str); {}] = [\n{}\n];\n",
        unreachable.len(),
        unreachable_rows.join(LINE_BREAK)
    );
    let words = |of: Vec<String>| of.chunks(16).map(|chunk| format!("    {},", chunk.join(NAME_LIST_SEPARATOR))).collect::<Vec<_>>().join(LINE_BREAK);
    let _ = writeln!(
        lib,
        "/// Per case, then per export: the out-pointers (bit n: parameter n) through which, passed null, the call goes on and\n/// hands out nothing, having asked the implementation as the call asks it: every out-pointer the header annotates optional,\n/// of an entry the glues serve.\npub const NULL_ANSWERED: [u32; {}] = [\n{}\n];\n",
        null_answered.len(),
        words(null_answered.iter().map(|mask| format!("{mask:#x}")).collect())
    );
    let entries: Vec<&String> = case_names.iter().chain(exports.iter().map(|(_, name)| name)).collect();
    let rows: Vec<String> = entries
        .iter()
        .zip(&optional_outs)
        .flat_map(|(name, outs)| outs.iter().map(move |(position, kind)| format!("    ({}, {position}, \"{}\"),", named(name), kind.name())))
        .collect();
    let kinds: Vec<String> = OutKind::ALL.iter().map(|kind| format!("\"{}\"", kind.name())).collect();
    let _ = writeln!(lib, "/// The kinds of out-pointer the header's annotation gives (src/glue_c_caller.rs `OutKind`).\npub const OUT_KINDS: [&str; {}] = [{}];\n", kinds.len(), kinds.join(NAME_LIST_SEPARATOR));
    let _ = writeln!(
        lib,
        "/// Every out-pointer of every case, then every export, the header annotates as optional and written: the entry, the\n/// parameter's place and its kind (`OUT_KINDS`).\npub const OPTIONAL_OUTS: [(&str, u32, &str); {}] = [\n{}\n];\n",
        rows.len(),
        rows.join(LINE_BREAK)
    );
    let _ = writeln!(
        lib,
        "/// Per case, then per export: whether the glues serve it (else it is refused before the implementation is asked).\npub const GLUED: [bool; {}] = [\n{}\n];\n",
        glued.len(),
        words(glued.iter().map(ToString::to_string).collect())
    );
    let _ = writeln!(
        lib,
        "/// Per case, then per export: whether it takes a description an exception line has the glues judge (src/api.rs).\npub const CHECKED: [bool; {}] = [\n{}\n];\n",
        checked.len(),
        words(checked.iter().map(ToString::to_string).collect())
    );
    let _ = writeln!(lib, "/// The bit of a word of `Counted::answered` set when the case was called with its checked description zeroed.\npub const CHECKED_BIT: u32 = {CHECKED_BIT};\n");
    let _ = writeln!(
        lib,
        "/// Per case, then per export: whether it takes an interface id (the null id sweep calls it with none).\npub const RIIDS: [bool; {}] = [\n{}\n];\n",
        riids.len(),
        words(riids.iter().map(ToString::to_string).collect())
    );
    let _ = writeln!(lib, "/// The bit of a word of `Counted::answered` set when the case reached its answer with its interface id null.\npub const NULL_RIID_BIT: u32 = {NULL_RIID_BIT};\n");
    let _ = writeln!(lib, "/// What one run counted, how many times it called each case (then each export) on its own object, and what its sweeps\n/// saw answered.\npub struct Counted {{\n    /// In the order of `COUNTED`.\n    pub counts: [u64; {}],\n    /// In the order of `CASES`, then `EXPORT_NAMES`.\n    pub reached: Vec<u64>,\n    /// In the same order: bit n (n below `CHECKED_BIT`) set when a call with out-pointer n null succeeded, and bit\n    /// `CHECKED_BIT` when the case was called with its checked description zeroed.\n    pub answered: Vec<u64>,\n}}\n", COUNTED.len());
    let _ = writeln!(
        lib,
        "/// Per case, then per export: the optional out-pointers the comparing sweep passes null while another out of a fixed size\n/// is written (bit n: parameter n), each of which must leave every other out as a call with it given writes it.\npub const COMPARED: [u32; {}] = [\n{}\n];\n",
        compared.len(),
        words(compared.iter().map(|mask| format!("{mask:#x}")).collect())
    );
    let _ = writeln!(lib, "#[expect(unsafe_code, reason = \"the hostile C caller's entries, which build.rs compiles\")]\nunsafe extern \"C\" {{\n    fn hostile_c_run(seed: u64, calls: u64, threads: u32, exports: *const usize, count: usize, report: *mut u64, reached: *mut u64, answered: *mut u64, reached_count: usize, asked: extern \"C\" fn() -> u64) -> i32;\n    fn hostile_c_compare(seed: u64, calls: u64, exports: *const usize, count: usize, report: *mut u64, compared: *mut u64, dropped: *mut u64, compared_count: usize, asked: extern \"C\" fn() -> u64) -> i32;\n    fn hostile_c_self_test(results: *mut u64) -> i32;\n    fn hostile_c_limits(seed: u64, calls: u64, exports: *const usize, count: usize, entries: *const u64, entry_count: usize, results: *mut u64, asked: extern \"C\" fn() -> u64) -> i32;\n}}\n");
    let _ = writeln!(lib, "/// The hostile implementation served as the libraries' exports, each as the address C calls, in C's order.\npub fn hostile_exports() -> Vec<usize> {{");
    let mut served: Vec<usize> = exports.iter().map(|(api, _)| *api).collect();
    served.dedup();
    // Direct3D 11's hostile library implements its own top trait and its supertraits' (DXGI, d3dcommon); an API outside
    // them (Direct3D 12) is served by its own hostile crate's library.
    let own_library = |api: usize| api != d3d11 && !g.supertraits[d3d11].contains(&api);
    for api in &served {
        let library = if own_library(*api) { format!("{}_hostile::HostileLibrary", names::crate_name(&package(g.apis[*api]))) } else { "HostileLibrary".to_string() };
        let _ = writeln!(lib, "    let library_{api} = {}::exports({library});", direct_alias(g.apis[*api].folder));
    }
    let fields: Vec<String> = exports.iter().map(|(api, name)| format!("library_{api}.{name} as usize")).collect();
    let _ = writeln!(lib, "    vec![{}]\n}}\n", fields.join(NAME_LIST_SEPARATOR));
    // The recorders, whose answers are known values, the same for the same call: the comparing sweep's implementations,
    // whose own logs count the calls they are asked (the sweep runs on one thread).
    // (Each API's objects are its own recorder crate's types, each crate with a log of its own.)
    let recorders: Vec<String> = g.apis.iter().filter(|spec| spec.top_trait.is_some()).map(|spec| format!("{}_recorder::logged()", names::crate_name(&package(spec)))).collect();
    let _ = writeln!(lib, "/// How many calls the recorders logged so far, which the comparing sweep reads before and after a call of its own.\nextern \"C\" fn recorders_asked() -> u64 {{\n    let logged = [{}];\n    logged.iter().map(|count| u64::try_from(*count).unwrap_or(u64::MAX)).fold(0, u64::wrapping_add)\n}}\n", recorders.join(NAME_LIST_SEPARATOR));
    let recorder_of = |api: usize| format!("{}_recorder::Recorder", names::crate_name(&package(g.apis[if own_library(api) { api } else { d3d11 }])));
    let _ = writeln!(lib, "/// The recorders served as the libraries' exports, each as the address C calls, in C's order.\npub fn recorder_exports() -> Vec<usize> {{");
    for api in &served {
        let _ = writeln!(lib, "    let library_{api} = {}::exports({});", direct_alias(g.apis[*api].folder), recorder_of(*api));
    }
    let _ = writeln!(lib, "    vec![{}]\n}}\n", fields.join(NAME_LIST_SEPARATOR));
    // Every hostile crate whose objects answer an entry or export the null sweep calls with an out-pointer null that is
    // answered by handing out nothing: each counts the calls it is asked on each thread.
    let hostiles: Vec<usize> = writer.asked_apis()?.into_iter().collect();
    let sums: Vec<String> = hostiles.iter().map(|&api| format!("{}_hostile::asked_here()", names::crate_name(&package(g.apis[api])))).collect();
    let _ = writeln!(lib, "/// How many calls of the APIs' methods reached the hostile implementations on this thread, which C reads before and\n/// after a call of its own.\nextern \"C\" fn asked_here() -> u64 {{\n    {}\n}}\n", sums.join("\n        .wrapping_add(") + &")".repeat(sums.len().saturating_sub(1)));
    let _ = writeln!(lib, "/// Runs `calls` calls on each of `threads` threads of C, from `seed`, over `exports` (C's order); returns what C counted,\n/// or none when C refused the arguments.\npub fn run(seed: u64, calls: u64, threads: u32, exports: &[usize]) -> Option<Counted> {{");
    let _ = writeln!(lib, "    if exports.len() != EXPORTS {{\n        return None;\n    }}\n    let mut counts = [0_u64; {}];\n    let mut reached = vec![0_u64; CASES.len() + EXPORT_NAMES.len()];\n    let mut answered = vec![0_u64; CASES.len() + EXPORT_NAMES.len()];", COUNTED.len());
    let _ = writeln!(lib, "    #[expect(unsafe_code, reason = \"the hostile C caller's entry, given our own serving glue's exports and room for its counts\")]\n    // SAFETY: `hostile_c_run` reads `count` words at `exports`, each the address of an export of the serving glue in the\n    // order caller.c's EXPORTS names them (`hostile_exports`), writes COUNTED's length of words at `report`, and writes\n    // `reached_count` words at `reached` and at `answered`, which it first checks to be its cases and exports, and calls\n    // `asked_here`, a function of ours, from its threads.");
    let _ = writeln!(lib, "    let status = unsafe {{ hostile_c_run(seed, calls, threads, exports.as_ptr(), exports.len(), counts.as_mut_ptr(), reached.as_mut_ptr(), answered.as_mut_ptr(), reached.len(), asked_here) }};\n    (status == 0).then_some(Counted {{ counts, reached, answered }})\n}}\n");
    let _ = writeln!(lib, "/// The sweeps' judgment over C's own stand-in entries (caller.c `hostile_c_self_test`, in its order): answered for the\n/// honest entry, the skipping one and the failing one; then compared and dropped for the honest, the zeroing, the odd, the\n/// lone and the late entry.\npub fn self_test() -> Option<[u64; 13]> {{\n    let mut results = [0_u64; 13];\n    #[expect(unsafe_code, reason = \"the hostile C caller's self-test, given room for its thirteen results\")]\n    // SAFETY: `hostile_c_self_test` writes thirteen words at `results` and reads nothing of ours.\n    let status = unsafe {{ hostile_c_self_test(results.as_mut_ptr()) }};\n    (status == 0).then_some(results)\n}}\n");
    let _ = writeln!(lib, "/// What the comparing sweep counted, and per case then per export the out-pointers whose null call wrote every other\n/// fixed out as the call with every out given did.\n#[derive(Clone)]\npub struct Compared {{\n    /// In the order of `COUNTED`.\n    pub counts: [u64; {}],\n    /// In the order of `CASES`, then `EXPORT_NAMES`.\n    pub compared: Vec<u64>,\n    /// In the same order: bit n set when a call with out-pointer n null wrote another fixed out differently.\n    pub dropped: Vec<u64>,\n}}\n", COUNTED.len());
    let _ = writeln!(lib, "/// Runs the comparing sweep from `seed` over `exports` (C's order) on one thread of C, after `calls` calls at random; none\n/// when C refused the arguments.\npub fn compare(seed: u64, calls: u64, exports: &[usize]) -> Option<Compared> {{");
    let _ = writeln!(lib, "    if exports.len() != EXPORTS {{\n        return None;\n    }}\n    let mut counts = [0_u64; {}];\n    let mut compared = vec![0_u64; CASES.len() + EXPORT_NAMES.len()];\n    let mut dropped = vec![0_u64; compared.len()];", COUNTED.len());
    let _ = writeln!(lib, "    #[expect(unsafe_code, reason = \"the hostile C caller's comparing entry, given our own serving glue's exports and room for its counts\")]\n    // SAFETY: `hostile_c_compare` reads `count` words at `exports`, each the address of an export of the serving glue in\n    // the order caller.c's EXPORTS names them, writes COUNTED's length of words at `report` and `compared_count` words at\n    // `compared` and at `dropped`, which it first checks to be its cases and exports, and calls `recorders_asked`, a\n    // function of ours.");
    let _ = writeln!(lib, "    let status = unsafe {{ hostile_c_compare(seed, calls, exports.as_ptr(), exports.len(), counts.as_mut_ptr(), compared.as_mut_ptr(), dropped.as_mut_ptr(), compared.len(), recorders_asked) }};\n    (status == 0).then_some(Compared {{ counts, compared, dropped }})\n}}");
    // The limit sweep: every limit of the serving glue on a count or a text the C side draws, each the case (or export) by
    // its number, its name, the pick's number in its call, the limit and what is drawn.
    let limit_rows: Vec<String> = limits.iter().map(|limit| format!("    ({}, {}, {}, {}, \"{}\"),", limit.which, named(&limit.name), limit.pick, limit.most, limit.what)).collect();
    let _ = writeln!(
        lib,
        "\n/// Every limit of the serving glue on a count or a text the C caller passes, an argument's or a field's of a description\n/// (src/glue.rs `count_limit`, `most_of`; component-object-model's `MOST_TEXT_UNITS`): the case (exports numbered after the\n/// cases), its name, the pick's number among the counts and texts its call draws, the most it takes, and what it is.\npub const LIMITS: [(usize, &str, u32, u64, &str); {}] = [\n{}\n];\n",
        limit_rows.len(),
        limit_rows.join(LINE_BREAK)
    );
    let _ = writeln!(lib, "/// Each limit of `LIMITS` judged by the limit sweep from `seed` over `exports` (C's order), after `calls` calls at random:\n/// per limit the tries the call at the limit took to reach the implementation (`LIMIT_TRIES` when none did), the\n/// implementation's calls it made, and those the same call one past the limit made; none when C refused the arguments.\npub fn limits(seed: u64, calls: u64, exports: &[usize]) -> Option<Vec<[u64; 3]>> {{\n    if exports.len() != EXPORTS {{\n        return None;\n    }}\n    let entries: Vec<u64> = LIMITS.iter().flat_map(|(which, _, pick, most, _)| [u64::try_from(*which).unwrap_or(u64::MAX), u64::from(*pick), *most]).collect();\n    let mut results = vec![0_u64; LIMITS.len() * 3];");
    let _ = writeln!(lib, "    #[expect(unsafe_code, reason = \"the hostile C caller's limit sweep, given our own serving glue's exports and room for its results\")]\n    // SAFETY: `hostile_c_limits` reads `count` words at `exports`, each the address of an export of the serving glue in the\n    // order caller.c's EXPORTS names them, reads three words per entry at `entries` and writes three per entry at `results`,\n    // and calls `recorders_asked`, a function of ours.");
    let _ = writeln!(lib, "    let status = unsafe {{ hostile_c_limits(seed, calls, exports.as_ptr(), exports.len(), entries.as_ptr(), LIMITS.len(), results.as_mut_ptr(), recorders_asked) }};\n    (status == 0).then(|| results.chunks(3).map(|chunk| [chunk[0], chunk[1], chunk[2]]).collect())\n}}\n\n/// The tries the limit sweep makes of a call at the limit before it gives up (caller.c `LIMIT_TRIES`).\npub const LIMIT_TRIES: u64 = {LIMIT_TRIES};");
    std::fs::write(folder.join("caller.rs"), lib).map_err(|error| error.to_string())?;
    // The direct crate's manifest: the feature, cc only under it, the tests' own crates, and the two tests needing it.
    let manifest_path = direct.join(MANIFEST_FILE);
    let mut manifest = std::fs::read_to_string(&manifest_path).map_err(|error| error.to_string())?;
    let mut dev = Vec::new();
    for spec in served.iter().filter(|&&api| api != d3d11).map(|&api| g.apis[api]) {
        dev.push(format!("{}-direct = {{ path = \"../../../{}/implementation/direct\" }}", package(spec), spec.folder));
    }
    dev.push(format!("{}-hostile = {{ path = \"../hostile\" }}", package(g.apis[d3d11])));
    for &api in served.iter().filter(|&&api| own_library(api)) {
        dev.push(format!("{}-hostile = {{ path = \"../../../{}/implementation/hostile\" }}", package(g.apis[api]), g.apis[api].folder));
    }
    // The hostile crates whose counts the C caller reads (`with_dev_dependencies` keeps the first line of each package).
    for &api in &hostiles {
        dev.push(format!("{}-hostile = {{ path = \"../../../{}/implementation/hostile\" }}", package(g.apis[api]), g.apis[api].folder));
    }
    dev.push(format!("{} = {{ path = \"../..\" }}", package(g.apis[d3d11])));
    for spec in g.apis.iter() {
        if spec.folder != crate::api::DIRECT3D_11.folder {
            dev.push(format!("{} = {{ path = \"../../../{}\" }}", package(spec), spec.folder));
        }
    }
    // Every recorder: those the comparing sweep serves (`recorder_exports`) and whose logs it reads (`recorders_asked`),
    // Direct3D 11's own, and DXGI's, whose factory the exact tests reach through DXGI's serving glue.
    for spec in g.apis.iter().filter(|spec| spec.top_trait.is_some()) {
        dev.push(format!("{}-recorder = {{ path = \"../../../{}/implementation/recorder\" }}", package(spec), spec.folder));
    }
    dev.push("wcontainers-component-object-model-conformance = { path = \"../../../component-object-model/conformance\" }".to_string());
    let tests = "\n[[test]]\nname = \"c_caller\"\npath = \"tests/c_caller/main.rs\"\nrequired-features = [\"c-caller\"]\n\n[[test]]\nname = \"exact\"\npath = \"tests/exact/main.rs\"\nrequired-features = [\"c-caller\"]\n";
    let section = format!(
        "\n[features]\n# The C tests (tests/c_caller, tests/exact): build.rs compiles their C only with this feature, which the suite's job\n# turns on; COM's shadow memory is then exactly the length lent.\nc-caller = [\"dep:cc\", \"wcontainers-component-object-model-direct/exact-shadow\"]\n\n[build-dependencies]\ncc = {{ version = \"1\", optional = true }}\n{tests}"
    );
    let at = manifest.find("\n# A C boundary").unwrap_or(manifest.len());
    manifest.insert_str(at, &section);
    manifest = crate::emit::with_dev_dependencies(&manifest, &dev);
    std::fs::write(&manifest_path, manifest).map_err(|error| error.to_string())?;
    let mut line = format!(
        "C CALLER: {} interfaces; {} cases and {} exports written ({called} entries and exports); {} cases no object the caller can hold answers, excluded by name (src/api.rs), every other case and export must be reached at run time or its test fails\n",
        plan.interfaces.len(),
        case_names.len(),
        exports.len(),
        unreachable.len()
    );
    for (name, why) in &unreachable {
        let _ = writeln!(line, "  UNREACHABLE {name}: {why}");
    }
    Ok(line)
}

/// The self-test's stand-in entries (`hostile_c_self_test`), cases of `call_slot` past every real case and export.
///
/// Each writes a value through its out-pointer 1, and through its out-pointer 0 when given. `SELF_HONEST` asks its
/// implementation (a count of C's own) on every call and succeeds; `SELF_SKIPS` skips it when out-pointer 0 is null;
/// `SELF_FAILS` fails when out-pointer 0 is null; `SELF_ZEROES` writes zero through out-pointer 1 when out-pointer 0 is
/// null; `SELF_ODD` asks its implementation only when out-pointer 0 is null; `SELF_ALONE` has no out-pointer 1;
/// `SELF_LATE` writes out-pointer 1 only when out-pointer 0 is null.
const SELF_CASES: &str = r#"    case SELF_HONEST:
    case SELF_SKIPS:
    case SELF_FAILS:
    case SELF_ZEROES:
    case SELF_ODD:
    case SELF_ALONE:
    case SELF_LATE: {
        (void)right;
        uint32_t first = 0x11111111u;
        uint32_t *out0 = s->null_out == 0 ? NULL : &first;
        int asks = which == SELF_SKIPS ? out0 != NULL : which == SELF_ODD ? out0 == NULL : 1;
        if (asks) SELF_ASKED++;
        if (out0) *out0 = 7;
        uint32_t second = which == SELF_ZEROES && !out0 ? 0 : which == SELF_LATE ? 5 : 9;
        s->last_ok = !(which == SELF_FAILS && !out0);
        if (s->keep_mode && s->last_ok) {
            if (out0) note_out(s, 0, (const uint8_t *)out0, 4);
            if (which != SELF_ALONE && !(which == SELF_LATE && out0)) note_out(s, 1, (const uint8_t *)&second, 4);
        }
        break;
    }
"#;

/// The C caller's fixed part: its random numbers, pools of objects, and the helpers each call uses.
const C_PRELUDE: &str = r#"#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { CALLS, SWEPT, SKIPPED, SUCCEEDED, FAILED, ADOPTED, RELEASED, STALE_THIS, WRONG_THIS, NULL_THIS, GARBAGE_THIS, BIG_COUNTS, PAST_LIMIT, NULL_POINTERS, EXPORTS_CALLED, QUERY_INTERFACES, QUERY_LEFT_POINTER, REFUSED, REFUSED_WRONG, NULL_OUTS, NULL_OUT_ACCEPTED, CHECKED_CALLS, CHECKED_ACCEPTED, ANSWERED, ANSWERED_WRONG, DESCRIPTORS_PASSED, OUTS_COMPARED, OUTS_DROPPED, ADDRESSES_PASSED, FAILED_OUTS, FAILED_OUT_WRONG, NULL_RIIDS, NULL_RIID_ACCEPTED, STARTS_ANSWERED, ADDRESSES_ANSWERED, MADE_ANSWERED, COUNTED };

typedef struct GuidAbi { uint32_t data1; uint16_t data2, data3; uint8_t data4[8]; } GuidAbi;

#define POOL 24
#define STALE 64

typedef struct State State;
static int is_a(int have, int want);

/* The caller's own COM object, foreign to the glue: answers no interface, counts its references. */
typedef struct Foreign { void **table; atomic_long references; } Foreign;
static int32_t foreign_query(void *self, const uint8_t *riid, void **out) { (void)self; (void)riid; if (out) *out = NULL; return (int32_t)0x80004002u; }
static uint32_t foreign_add_ref(void *self) { return (uint32_t)atomic_fetch_add(&((Foreign *)self)->references, 1) + 1; }
static uint32_t foreign_release(void *self) { return (uint32_t)atomic_fetch_sub(&((Foreign *)self)->references, 1) - 1; }
static void *FOREIGN_TABLE[3] = {(void *)foreign_query, (void *)foreign_add_ref, (void *)foreign_release};
static Foreign FOREIGN = {FOREIGN_TABLE, 1};
"#;

/// The C caller's run: per thread a state, rounds of calls, every reference given back at the end.
const C_RUN: &str = r#"
struct State {
    uint64_t rng;
    void *held[INTERFACES][POOL];
    uint32_t count[INTERFACES];
    void *stale[STALE];
    uint32_t stale_at;
    uint64_t counted[COUNTED];
    /* How many times each case (then each export) was called on its own object. */
    uint64_t reached[CASES + EXPORTS + 1];
    /* While sweeping: `this` is always the object whose table is used, and an interface id asked is this one's
       (when not negative). */
    int exact;
    int forced_riid;
    /* The first word of each structure passed in, by `ask_answers_of_made`; negative for one of the caller's choosing. */
    int32_t first_word;
    /* While sweeping the out-pointers: the parameter passed as null (none when negative), and whether the last call
       succeeded. */
    int null_out;
    int last_ok;
    /* While set, every choice is one a well-behaved caller makes: no null pointer where the call needs one, no object
       of another kind, a released one or an address that is no object, counts of 0 or 1 and small values. */
    int polite;
    /* While set, a description the header's ranges judge is passed as zeros (the checked sweep). */
    int zero_checked;
    /* While set, every interface id is passed null (the null id sweep); set by a call that reached its answer then. */
    int null_riid, riid_seen;
    /* How many calls of the implementation's methods were made on this thread so far (Rust's, from the hostile
       implementations' own counts). */
    uint64_t (*asked)(void);
    /* Per case, then per export: bit n (n < 32) set when a call with out-pointer n null succeeded, having asked the
       implementation exactly as often as the case asks it where a null one is answered by handing out nothing (once, or
       never for a getter answered from what the glue recorded); bit 32 when the case was called with its checked
       description zeroed. */
    uint64_t answered[CASES + EXPORTS + 1];
    /* The heaps' starts the serving glue answered (the descriptor line), the newest last, of which a descriptor is made. */
    uint64_t starts[16];
    uint32_t starts_count, starts_at;
    /* The buffers' GPU addresses the serving glue answered (the GPU address line), the newest last, of which an address is
       made. */
    uint64_t addresses[16];
    uint32_t addresses_count, addresses_at;
    /* The comparing sweep (`compare_outs`): `keep_mode` 1 while a call with every out given keeps the fixed outs it wrote,
       2 while a call with one out null is compared with them; how many outs the call compared and found different; and,
       per case then per export, bit n set when a call with out-pointer n null wrote every other fixed out as given. */
    int compare_outs, keep_mode;
    uint8_t kept[32][256];
    uint32_t kept_size[32], kept_valid, compared_now, dropped_now;
    uint64_t compared[CASES + EXPORTS + 1], dropped[CASES + EXPORTS + 1];
    /* The limit sweep (`hostile_c_limits`): while `limit_on`, the call's pick numbered `limit_pick` (its counts and texts
       in the order the case draws them, `picks` so far) is `limit_count`, every other count 0 or 1 and every text short;
       every array is allocated whole, past the glue's limit too, and every element of it made as within the limit. */
    int limit_on, limit_pick, picks;
    uint64_t limit_count, limit_address, limit_descriptor;
};

/* How many elements of an array of `n` the caller makes: all, within the glue's limit `most` or in the limit sweep; else
   one element's memory only (which the glue must refuse before reading). */
#define ROOM(s, n, most) ((s)->limit_on || (n) <= (most) ? (n) : 1)

/* The self-test's stand-in entries (SELF_CASES), numbered past every case and export, and the count of the calls they ask
   their implementation, which the self-test reads as the sweeps read the implementations'. */
#define SELF_HONEST (CASES + EXPORTS + 1)
#define SELF_SKIPS (CASES + EXPORTS + 2)
#define SELF_FAILS (CASES + EXPORTS + 3)
#define SELF_ZEROES (CASES + EXPORTS + 4)
#define SELF_ODD (CASES + EXPORTS + 5)
#define SELF_ALONE (CASES + EXPORTS + 6)
#define SELF_LATE (CASES + EXPORTS + 7)
static uint64_t SELF_ASKED;
static uint64_t self_asked(void) { return SELF_ASKED; }

/* A fixed out a call wrote: kept (keep_mode 1), or compared with the one kept (keep_mode 2), but the out passed null. */
static void note_out(State *s, int position, const uint8_t *bytes, uint64_t size) {
    /* (The out passed null has no bytes: it is never compared.) */
    if (!bytes || position >= 32 || size > sizeof s->kept[0]) return;
    if (s->keep_mode == 1) {
        memcpy(s->kept[position], bytes, size);
        s->kept_size[position] = (uint32_t)size;
        s->kept_valid |= 1u << position;
        return;
    }
    if (!(s->kept_valid >> position & 1) || s->kept_size[position] != size) return;
    s->counted[OUTS_COMPARED]++;
    s->compared_now++;
    if (memcmp(s->kept[position], bytes, size) != 0) {
        s->counted[OUTS_DROPPED]++;
        s->dropped_now++;
    }
}

static uint64_t next(State *s) {
    uint64_t z = (s->rng += 0x9e3779b97f4a7c15ull);
    z = (z ^ (z >> 30)) * 0xbf58476d1ce4e5b9ull;
    z = (z ^ (z >> 27)) * 0x94d049bb133111ebull;
    return z ^ (z >> 31);
}

static uint64_t below(State *s, uint64_t bound) { return bound ? next(s) % bound : 0; }

static int is_a(int have, int want) {
    for (int at = have; at >= 0; at = BASE[at]) if (at == want) return 1;
    return 0;
}

static uint64_t pick_value(State *s) {
    if (s->polite) return below(s, 2) ? 0 : below(s, 4);
    static const uint64_t EDGES[] = {0, 1, 2, 3, 4, 7, 8, 16, 0x7f, 0x80, 0xff, 0x100, 0xffff, 0x10000, 0x7fffffff, 0x80000000u, 0xffffffffu, 0x100000000ull, 0x7fffffffffffffffull, 0xffffffffffffffffull};
    switch (below(s, 4)) {
    case 0: return EDGES[below(s, sizeof EDGES / sizeof EDGES[0])];
    case 1: return below(s, 16);
    case 2: return below(s, 1024);
    default: return next(s);
    }
}

/* The descriptor line: a start the serving glue answered, kept for descriptors to come; every other value, none. */
static void remember_start(State *s, uint64_t start) {
    if (!start) return;
    s->counted[STARTS_ANSWERED]++;
    s->starts[s->starts_at] = start;
    s->starts_at = (s->starts_at + 1) % 16;
    if (s->starts_count < 16) s->starts_count++;
}

/* A descriptor's address of C's choosing: mostly one of a heap the serving glue answered a start for (a live one, or one
   released since: stale), at a small index; else null, between two descriptors, in the next heap's span, below every
   heap, or random. */
static uint64_t pick_descriptor(State *s) {
    s->counted[DESCRIPTORS_PASSED]++;
    if (s->limit_on) return s->limit_descriptor;
    uint64_t start = s->starts_count ? s->starts[below(s, s->starts_count)] : (1ull << 44);
    if (s->polite || below(s, 2)) return start + 32 * below(s, 3);
    switch (below(s, 6)) {
    case 0: return 0;
    case 1: return start + 1 + below(s, 31);
    case 2: return start + (1ull << 32);
    case 3: return start - 32;
    case 4: return start + 32 * pick_value(s);
    default: return next(s);
    }
}

static void remember_address(State *s, uint64_t address) {
    if (!address) return;
    s->counted[ADDRESSES_ANSWERED]++;
    s->addresses[s->addresses_at] = address;
    s->addresses_at = (s->addresses_at + 1) % 16;
    if (s->addresses_count < 16) s->addresses_count++;
}

/* A GPU address of C's choosing: mostly one of a buffer the serving glue answered an address for (a live one, or one
   released since: stale), at a small offset; else null, just below a buffer, far past its start, or random. */
static uint64_t pick_address(State *s) {
    s->counted[ADDRESSES_PASSED]++;
    if (s->limit_on) return s->limit_address;
    uint64_t start = s->addresses_count ? s->addresses[below(s, s->addresses_count)] : (1ull << 32);
    if (s->polite || below(s, 2)) return start + 16 * below(s, 4);
    switch (below(s, 5)) {
    case 0: return 0;
    case 1: return start - 1;
    case 2: return start + (1ull << 16);
    case 3: return start + pick_value(s);
    default: return next(s);
    }
}

static GuidAbi pick_guid(State *s) {
    GuidAbi guid;
    uint64_t words[2] = {next(s), next(s)};
    memcpy(&guid, words, sizeof guid);
    return guid;
}

static double pick_float(State *s) {
    static const double EDGES[] = {0.0, -0.0, 1.0, -1.0, 0.5, 1e30, -1e30, 1e-30};
    if (below(s, 2)) return EDGES[below(s, sizeof EDGES / sizeof EDGES[0])];
    uint32_t bits = (uint32_t)next(s);
    float value;
    memcpy(&value, &bits, sizeof value);
    return value;
}

/* A count of C's choosing: mostly small, sometimes at the glue's limit `most`, past it, or all ones. */
static uint64_t pick_count_most(State *s, uint64_t most) {
    if (s->limit_on) return s->picks++ == s->limit_pick ? s->limit_count : below(s, 2);
    if (s->polite) return below(s, 2);
    uint64_t roll = below(s, 1024);
    if (roll == 0) { s->counted[BIG_COUNTS]++; return most; }
    if (roll <= 8) { s->counted[PAST_LIMIT]++; return most + 1 + below(s, 1000); }
    if (roll <= 16) { s->counted[PAST_LIMIT]++; return 0xffffffffu; }
    if (roll < 64) return 0;
    if (roll < 256) return below(s, 300);
    return below(s, 9);
}

/* Words of small values, which a description's ranges let through now and then. */
static void small_words(State *s, uint8_t *bytes, uint64_t length) {
    for (uint64_t at = 0; at < length; at += 4) {
        uint32_t word = (uint32_t)(below(s, 3) ? 1 + below(s, 4) : below(s, 64));
        memcpy(bytes + at, &word, length - at < 4 ? length - at : 4);
    }
}

/* Zero bytes of a description (the checked sweep). */
static uint8_t *zeroed(State *s, uint64_t size) {
    (void)s;
    return calloc(1, size ? size : 1);
}

static void fill(State *s, uint8_t *bytes, uint64_t length) {
    if (!bytes) return;
    if (length > 4096) {
        memset(bytes, (int)below(s, 256), length);
        return;
    }
    for (uint64_t at = 0; at < length; at += 8) {
        uint64_t word = next(s);
        memcpy(bytes + at, &word, length - at < 8 ? length - at : 8);
    }
}

/* A count of C's choosing against the glue's limit on elements. */
static uint64_t pick_count(State *s) { return pick_count_most(s, MOST); }

/* `count` elements of `size` bytes at exactly that size, or one element's memory past the glue's limit `most` (which the
   glue must refuse before reading), or null now and then. */
static uint8_t *elements_most(State *s, uint64_t count, uint64_t size, uint64_t most) {
    if (s->polite) {
        uint64_t length = ROOM(s, count, most) * size;
        uint8_t *bytes = malloc(length ? length : 1);
        if (bytes) small_words(s, bytes, length);
        return bytes;
    }
    if (below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t length = (count > most ? 1 : count) * size;
    uint8_t *bytes = malloc(length ? length : 1);
    if (bytes) fill(s, bytes, length);
    return bytes;
}

/* The same against the glue's limit on elements. */
static uint8_t *elements(State *s, uint64_t count, uint64_t size) { return elements_most(s, count, size, MOST); }

/* Bytes the callee writes: exactly `count` of them, or null now and then and past a mebibyte. */
static uint8_t *out_bytes(State *s, uint64_t count) {
    if (count > (1u << 20) || (!s->polite && below(s, 32) == 0)) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(count ? count : 1);
    if (bytes) memset(bytes, 0xa5, count);
    return bytes;
}

/* Elements the callee writes: exactly `count` of them, or one element's memory past the glue's limit (which the glue
   must refuse before writing), or null now and then. */
static uint8_t *out_elements(State *s, uint64_t count, uint64_t size) {
    if (!s->polite && below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t length = ROOM(s, count, MOST) * size;
    uint8_t *bytes = malloc(length ? length : 1);
    if (bytes) memset(bytes, 0xa5, length);
    return bytes;
}

/* A count by pointer: the room `count` (cut to 32 bits), or null now and then. */
static uint32_t *count_cell(State *s, uint64_t count) {
    if (!s->polite && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint32_t *cell = malloc(sizeof(uint32_t));
    if (cell) *cell = (uint32_t)count;
    return cell;
}

/* Whether all `size` bytes at `bytes` are zero. */
static int all_zero(const uint8_t *bytes, uint64_t size) {
    for (uint64_t i = 0; i < size; i++) if (bytes[i]) return 0;
    return 1;
}

static uint8_t *out_bytes_fixed(State *s, uint64_t size) {
    /* (The comparing sweep's pair of calls writes every out but the one passed null, so that each is compared.) */
    if (!s->polite && !s->keep_mode && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(size);
    if (bytes) memset(bytes, 0xa5, size);
    return bytes;
}

/* A structure in: zeros, words of small values (which a description's ranges let through now and then), or random; words of
   small values after the first word asked for, where one is (`ask_answers_of_made`). */
static uint8_t *maybe_bytes(State *s, uint64_t size) {
    if (!s->polite && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(size);
    if (bytes && s->first_word >= 0) {
        small_words(s, bytes, size);
        memcpy(bytes, &s->first_word, sizeof s->first_word);
        return bytes;
    }
    if (bytes) {
        switch (s->polite ? below(s, 2) : below(s, 4)) {
        case 0: memset(bytes, 0, size); break;
        case 1: small_words(s, bytes, size); break;
        default: fill(s, bytes, size); break;
        }
    }
    return bytes;
}

/* A text of `unit`-byte units ending at a zero unit, of a length of C's choosing (some long), or null now and then. */
static uint8_t *pick_text(State *s, uint64_t unit) {
    if (!s->polite && below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t units = s->limit_on ? (s->picks++ == s->limit_pick ? s->limit_count : below(s, 40)) : below(s, 8) == 0 ? below(s, 70000) : below(s, 40);
    uint8_t *bytes = malloc((units + 1) * unit);
    if (!bytes) return NULL;
    for (uint64_t at = 0; at < units * unit; at++) bytes[at] = (uint8_t)(1 + below(s, 255));
    memset(bytes + units * unit, 0, unit);
    return bytes;
}

/* A text past the glue's limit of 65,536 units (a range designator, which GCC and Clang take). */
static const char LONG_TEXT[70001] = { [0 ... 69999] = 'A' };

/* Writes at `at` the address of a text of ours inside a structure: short, empty, past the glue's limit, or null now and
   then; never the address random bytes would make. */
static void put_text(State *s, uint8_t *at) {
    static const char *const TEXTS[] = { "POSITION", "TEXCOORD", "SV_Position", "", "COLOR" };
    const char *text;
    if (s->limit_on) text = TEXTS[below(s, 3)];
    else if (below(s, 16) == 0) { s->counted[NULL_POINTERS]++; text = NULL; }
    else if (below(s, 16) == 0) text = LONG_TEXT;
    else text = TEXTS[below(s, sizeof TEXTS / sizeof TEXTS[0])];
    memcpy(at, &text, sizeof text);
}

static uint8_t *pick_riid(State *s, int *interface) {
    if (s->null_riid) return NULL;
    if (s->forced_riid >= 0) {
        uint8_t *forced = malloc(16);
        if (forced) { memcpy(forced, IIDS[s->forced_riid], 16); *interface = s->forced_riid; }
        return forced;
    }
    if (!s->polite && below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(16);
    if (!bytes) return NULL;
    if (!s->polite && below(s, 8) == 0) { fill(s, bytes, 16); return bytes; }
    int at = (int)below(s, INTERFACES);
    memcpy(bytes, IIDS[at], 16);
    *interface = at;
    return bytes;
}

static void *any_held(State *s) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (s->count[at]) return s->held[at][below(s, s->count[at])];
    }
    return NULL;
}

/* An object parameter: one of ours (any kind), null, a released one, an address that is no object, or (`foreign`) the
   caller's own COM object. Without `foreign`, only what a COM call may be made on. */
static void *pick_object(State *s, int any_address) {
    if (s->polite) return any_held(s);
    switch (below(s, 16)) {
    case 0: s->counted[NULL_POINTERS]++; return NULL;
    case 1: { void *stale = s->stale[below(s, STALE)]; if (stale) return stale; break; }
    case 2: if (any_address) return (void *)(uintptr_t)((next(s) & 0x00007ffffffffff8ull) | 0x1000); break;
    case 3: return &FOREIGN;
    default: break;
    }
    return any_held(s);
}

/* While sweeping the out-pointers: a held object of the kind a parameter names (or of a kind deriving from it), else
   any object parameter. */
static void *held_kind(State *s, int interface) {
    if (interface >= 0)
        for (uint64_t at = 0; at < INTERFACES; at++)
            if (s->count[at] && is_a((int)at, interface)) return s->held[at][below(s, s->count[at])];
    return pick_object(s, 1);
}

/* While the caller is polite: a held object of the kind a parameter names (or of a kind deriving from it), else null
   for an optional parameter and any held object for a required one. */
static void *held_kind_polite(State *s, int interface, int optional) {
    if (interface >= 0)
        for (uint64_t at = 0; at < INTERFACES; at++)
            if (s->count[at] && is_a((int)at, interface)) return s->held[at][below(s, s->count[at])];
    return optional ? NULL : any_held(s);
}

/* A held object and the interface it was obtained as. */
static void *held_as(State *s, int *interface) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (s->count[at]) { *interface = (int)at; return s->held[at][below(s, s->count[at])]; }
    }
    return NULL;
}

/* `this`: mostly the object whose table is used, else null, a released object, an object of any kind, or an address
   that is no object (the glue finds its objects by address, never reading one it does not know). */
static void *pick_this(State *s, void *right) {
    if (s->exact) return right;
    switch (below(s, 16)) {
    case 0: s->counted[NULL_THIS]++; return NULL;
    case 1: { void *stale = s->stale[below(s, STALE)]; if (stale) { s->counted[STALE_THIS]++; return stale; } return right; }
    case 2: s->counted[GARBAGE_THIS]++; return (void *)(uintptr_t)((next(s) & 0x00007ffffffffff8ull) | 0x1000);
    case 3: { void *other = any_held(s); s->counted[WRONG_THIS]++; return other ? other : right; }
    default: return right;
    }
}

typedef uint32_t (*Counting)(void *);
typedef int32_t (*Querying)(void *, const uint8_t *, void **);

static void release(State *s, void *object) {
    if (!object) return;
    ((Counting)(*(void ***)object)[2])(object);
    s->counted[RELEASED]++;
}

/* One reference handed out, kept as the interface it was asked as; given back when the pool is full or the
   interface is not one the caller knows. */
static void adopt(State *s, void *object, int interface) {
    if (!object) return;
    if (interface < 0 || s->count[interface] >= POOL) { release(s, object); return; }
    s->held[interface][s->count[interface]++] = object;
    s->counted[ADOPTED]++;
}

/* Gives one held reference back and keeps its address as a released one. */
static void release_one(State *s) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (!s->count[at]) continue;
        uint32_t which = (uint32_t)below(s, s->count[at]);
        void *object = s->held[at][which];
        s->held[at][which] = s->held[at][--s->count[at]];
        release(s, object);
        s->stale[s->stale_at++ % STALE] = object;
        return;
    }
}

static void query_one(State *s) {
    void *object = any_held(s);
    if (!object) return;
    int interface = -1;
    uint8_t *riid = pick_riid(s, &interface);
    void *out = (void *)0x1;
    void **into = below(s, 16) ? &out : NULL;
    int32_t status = ((Querying)(*(void ***)object)[0])(pick_this(s, object), riid, into);
    s->counted[QUERY_INTERFACES]++;
    if (into && status >= 0) adopt(s, out, interface);
    else if (into && out != NULL) s->counted[QUERY_LEFT_POINTER]++;
    free(riid);
}

static void add_ref_one(State *s) {
    uint64_t start = below(s, INTERFACES);
    for (uint64_t step = 0; step < INTERFACES; step++) {
        uint64_t at = (start + step) % INTERFACES;
        if (!s->count[at] || s->count[at] >= POOL) continue;
        void *object = s->held[at][below(s, s->count[at])];
        ((Counting)(*(void ***)object)[1])(object);
        s->held[at][s->count[at]++] = object;
        return;
    }
}
"#;

/// The C caller's entry: threads of rounds, each begun by sweeps that reach every case some held object answers.
const C_RUN_ENTRY: &str = r#"
/* Sweeps at the start of each run: each asks every held kind for every interface it is not yet held as, calls each export
   and each case that takes an interface id once for every interface not yet held, then calls every case twice on an
   object held as its interface or one derived from it. A sweep's calls make objects the next one uses; sweeps go on
   until two in a row hold no new interface. */
#define SWEEPS 12

static int interfaces_held(State *s) {
    int held = 0;
    for (int at = 0; at < INTERFACES; at++) held += s->count[at] != 0;
    return held;
}

static void query_every_interface(State *s) {
    for (int have = 0; have < INTERFACES; have++) {
        if (!s->count[have]) continue;
        void *object = s->held[have][0];
        for (int want = 0; want < INTERFACES; want++) {
            if (s->count[want] || is_a(have, want)) continue;
            void *out = NULL;
            int32_t status = ((Querying)(*(void ***)object)[0])(object, IIDS[want], &out);
            s->counted[QUERY_INTERFACES]++;
            if (status >= 0) adopt(s, out, want);
            else if (out != NULL) s->counted[QUERY_LEFT_POINTER]++;
        }
    }
}

/* The comparing sweep's first call: the case (or, with `exports`, the export) called with every out given and its fixed
   outs kept, the random numbers put back after it, so that the call with one out null that follows makes the same choices.
   The out to be passed null is restored too; the call after it compares (keep_mode 2) only when this one asked the
   implementation as the case asks it (`wants`). */
static void keep_outs(State *s, uint64_t which, void *right, const uintptr_t *exports, uint64_t wants) {
    uint64_t rng = s->rng;
    int null_out = s->null_out;
    s->null_out = -1;
    s->keep_mode = 1;
    s->kept_valid = 0;
    uint64_t asked_before = s->asked();
    if (exports) call_export(s, exports, which);
    else call_slot(s, which, right);
    /* (A call that failed wrote nothing the case's code keeps: its outs are kept only when it succeeds.) */
    int kept = s->asked() - asked_before == wants;
    s->rng = rng;
    s->null_out = null_out;
    s->keep_mode = kept ? 2 : 0;
    s->compared_now = 0;
    s->dropped_now = 0;
}

/* After the call with out `position` null: noted in `bits` when it compared some other fixed out and each was as the call
   with every out given wrote it, in `dropped` when one was not. (A pair whose first call did not ask the implementation as
   the case asks it compares nothing: `keep_outs` left the comparing off; a call that failed notes no out.) */
static void compared_with_kept(State *s, uint64_t *bits, uint64_t *dropped, int position) {
    s->keep_mode = 0;
    if (s->compared_now && !s->dropped_now) *bits |= 1ull << position;
    if (s->dropped_now) *dropped |= 1ull << position;
}

/* One out-pointer of a case (or, with `exports`, of an export) passed null: the call tried until it succeeds having asked
   the implementation exactly as the case asks it (`wants`: the null out-pointer drops only the answer, never the call), up
   to NULL_TRIES times, its other arguments drawn anew each time, every other try politely (so that its objects and
   descriptions are sometimes ones it takes), a case asking an interface by id (`riid`) asking each id in turn. Such a call
   is noted in `answered` (bit `position`); which out-pointers must be is the Rust side's (`NULL_ANSWERED`). In the comparing
   sweep each try is a pair (`keep_outs`, `compared_with_kept`), every try made, noted in `compared` or `dropped` instead. */
static void try_null_out(State *s, uint64_t which, void *right, const uintptr_t *exports, int position, int riid, uint64_t wants,
                         uint64_t *answered, uint64_t *compared, uint64_t *dropped) {
    s->null_out = position;
    for (int again = 0; again < NULL_TRIES; again++) {
        if (riid) s->forced_riid = again % INTERFACES;
        s->polite = again % 2;
        if (s->compare_outs) keep_outs(s, which, right, exports, wants);
        uint64_t asked_before = s->asked();
        if (exports) call_export(s, exports, which);
        else call_slot(s, which, right);
        uint64_t asked = s->asked() - asked_before;
        s->polite = 0;
        s->counted[NULL_OUTS]++;
        /* The comparing sweep tries every pair: one that differs on any try is seen. */
        if (s->compare_outs) {
            compared_with_kept(s, compared, dropped, position);
            continue;
        }
        if (s->last_ok && asked == wants) { *answered |= 1ull << position; break; }
    }
    s->forced_riid = -1;
    s->null_out = -1;
}

/* Each answer the serving glue gives itself of an object it made: the object made, politely, by the method that makes it, then
   the answer asked, until one is not zero (a description the glue numbers, of the first word the row names and small words,
   is drawn within a few tries), up to NULL_TRIES times. Each answered is counted MADE_ANSWERED. */
static void ask_answers_of_made(State *s) {
    for (int row = 0; row < MADE_ANSWERS; row++) {
        const uint16_t maker = MADE_ANSWER[row][0], answerer = MADE_ANSWER[row][1], interface = MADE_ANSWER[row][2];
        void *device = NULL;
        for (uint64_t at = 0; at < INTERFACES && !device; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[maker])) device = s->held[at][0];
        uint64_t before = s->counted[STARTS_ANSWERED] + s->counted[ADDRESSES_ANSWERED];
        for (int again = 0; device && again < NULL_TRIES && s->counted[STARTS_ANSWERED] + s->counted[ADDRESSES_ANSWERED] == before; again++) {
            if (s->count[interface] == POOL) release(s, s->held[interface][--s->count[interface]]);
            uint32_t held = s->count[interface];
            s->forced_riid = interface;
            s->first_word = MADE_ANSWER[row][3];
            s->polite = 1;
            call_slot(s, maker, device);
            s->polite = 0;
            s->first_word = -1;
            s->forced_riid = -1;
            if (s->count[interface] > held) call_slot(s, answerer, s->held[interface][held]);
        }
        if (s->counted[STARTS_ANSWERED] + s->counted[ADDRESSES_ANSWERED] != before) s->counted[MADE_ANSWERED]++;
    }
}

static void sweep(State *s, const uintptr_t *exports) {
    s->exact = 1;
    int quiet = 0;
    for (int pass = 0; pass < SWEEPS && quiet < 2; pass++) {
        int before = interfaces_held(s);
        query_every_interface(s);
        for (uint64_t which = 0; which < EXPORTS; which++) {
            /* An export that takes no interface id (D3D11CreateDevice) is called a few times a pass, so that the objects
               it makes are held by the sweeps however many other cases the set has. */
            if (!EXPORT_RIID[which]) {
                for (int again = 0; again < 8; again++) call_export(s, exports, which);
                s->counted[SWEPT]++;
                continue;
            }
            for (int want = 0; want < INTERFACES; want++) {
                if (s->count[want]) continue;
                s->forced_riid = want;
                call_export(s, exports, which);
                s->forced_riid = -1;
                s->counted[SWEPT]++;
            }
        }
        for (uint64_t which = 0; which < CASES; which++) {
            void *right = NULL;
            uint64_t start = below(s, INTERFACES);
            for (uint64_t step = 0; step < INTERFACES && !right; step++) {
                uint64_t at = (start + step) % INTERFACES;
                if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][below(s, s->count[at])];
            }
            if (!right) continue;
            if (CASE_RIID[which]) {
                for (int want = 0; want < INTERFACES; want++) {
                    if (s->count[want]) continue;
                    s->forced_riid = want;
                    call_slot(s, which, right);
                    s->forced_riid = -1;
                    s->counted[SWEPT]++;
                }
            }
            /* A case that makes objects from a description is tried until it hands one out, up to 48 times. */
            int tries = CASE_MAKES[which] ? 48 : 2;
            for (int again = 0; again < tries; again++) {
                uint64_t adopted = s->counted[ADOPTED];
                call_slot(s, which, right);
                s->counted[SWEPT]++;
                if (CASE_MAKES[which] && again >= 1 && s->counted[ADOPTED] > adopted) break;
            }
        }
        quiet = interfaces_held(s) == before ? quiet + 1 : 0;
    }
    ask_answers_of_made(s);
    /* Each case once with each of its out-pointers null: a required one is answered E_POINTER before anything else
       (counted NULL_OUT_ACCEPTED otherwise), and no reference is handed through a null one (the run's end sees every
       object the implementation made released). */
    for (uint64_t which = 0; which < CASES; which++) {
        if (!CASE_OUTS[which]) continue;
        void *right = NULL;
        for (uint64_t at = 0; at < INTERFACES && !right; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][0];
        if (!right) continue;
        for (int position = 0; position < 32; position++) {
            if (!(CASE_OUTS[which] >> position & 1)) continue;
            try_null_out(s, which, right, NULL, position, CASE_RIID[which], CASE_ASKS[which], &s->answered[which], &s->compared[which], &s->dropped[which]);
        }
    }
    /* The exports too, each out-pointer null in turn, every other try politely, until a call succeeds having asked the
       implementation once (up to NULL_TRIES tries). */
    for (uint64_t which = 0; which < EXPORTS; which++) {
        for (int position = 0; position < 32; position++) {
            if (!(EXPORT_OUTS[which] >> position & 1)) continue;
            try_null_out(s, which, NULL, exports, position, EXPORT_RIID[which], 1, &s->answered[CASES + which], &s->compared[CASES + which], &s->dropped[CASES + which]);
        }
    }
    /* Each case and export taking a description the header's ranges judge, called politely with that description
       zeroed: refused E_INVALIDARG before the implementation is asked (counted CHECKED_ACCEPTED otherwise). */
    s->zero_checked = 1;
    s->polite = 1;
    for (uint64_t which = 0; which < CASES; which++) {
        if (!CASE_CHECKED[which]) continue;
        void *right = NULL;
        for (uint64_t at = 0; at < INTERFACES && !right; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][0];
        if (!right) continue;
        for (int again = 0; again < 8; again++) call_slot(s, which, right);
        s->answered[which] |= 1ull << CHECKED_BIT;
    }
    for (uint64_t which = 0; which < EXPORTS; which++) {
        if (!EXPORT_CHECKED[which]) continue;
        for (int again = 0; again < 8; again++) call_export(s, exports, which);
        s->answered[CASES + which] |= 1ull << CHECKED_BIT;
    }
    s->polite = 0;
    s->zero_checked = 0;
    /* Each case and export taking an interface id, called politely with the id null: refused E_INVALIDARG before the
       implementation is asked (counted NULL_RIID_ACCEPTED otherwise), every out given left zeros (FAILED_OUT_WRONG
       otherwise). */
    s->null_riid = 1;
    s->polite = 1;
    for (uint64_t which = 0; which < CASES; which++) {
        if (!CASE_RIID[which]) continue;
        void *right = NULL;
        for (uint64_t at = 0; at < INTERFACES && !right; at++)
            if (s->count[at] && is_a((int)at, CASE_INTERFACE[which])) right = s->held[at][0];
        if (!right) continue;
        s->riid_seen = 0;
        for (int again = 0; again < 8 && !s->riid_seen; again++) {
            uint64_t asked_before = s->asked();
            call_slot(s, which, right);
            if (s->asked() != asked_before) s->counted[NULL_RIID_ACCEPTED]++;
        }
        if (s->riid_seen) s->answered[which] |= 1ull << NULL_RIID_BIT;
    }
    for (uint64_t which = 0; which < EXPORTS; which++) {
        if (!EXPORT_RIID[which]) continue;
        s->riid_seen = 0;
        for (int again = 0; again < 8 && !s->riid_seen; again++) {
            uint64_t asked_before = s->asked();
            call_export(s, exports, which);
            if (s->asked() != asked_before) s->counted[NULL_RIID_ACCEPTED]++;
        }
        if (s->riid_seen) s->answered[CASES + which] |= 1ull << NULL_RIID_BIT;
    }
    s->polite = 0;
    s->null_riid = 0;
    s->exact = 0;
}

/* `calls` calls picked at random: mostly an entry of an object held, now and then an export, a release, a query or an
   added reference. */
static void random_calls(State *s, const uintptr_t *exports, uint64_t calls) {
    for (uint64_t at = 0; at < calls; at++) {
        s->counted[CALLS]++;
        uint64_t roll = below(s, 256);
        if (roll == 0 && EXPORTS) { call_export(s, exports, below(s, EXPORTS)); s->counted[EXPORTS_CALLED]++; }
        else if (roll < 6) release_one(s);
        else if (roll < 14) query_one(s);
        else if (roll < 16) add_ref_one(s);
        else {
            int interface = -1;
            void *right = held_as(s, &interface);
            if (!right) s->counted[SKIPPED]++;
            else if (CASE_COUNT[interface]) call_slot(s, CASES_OF[interface][below(s, CASE_COUNT[interface])], right);
            else s->counted[SKIPPED]++;
        }
    }
}

typedef struct Job { uint64_t seed, calls; const uintptr_t *exports; State *state; uint64_t (*asked)(void); } Job;

static void *run_thread(void *argument) {
    Job *job = argument;
    State *s = job->state;
    s->rng = job->seed;
    s->asked = job->asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    /* The exports first, until some object is held. */
    for (int tries = 0; tries < 4096; tries++) {
        call_export(s, job->exports, below(s, EXPORTS ? EXPORTS : 1));
        s->counted[EXPORTS_CALLED]++;
        if (any_held(s) && tries > 64) break;
    }
    sweep(s, job->exports);
    random_calls(s, job->exports, job->calls);
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    return NULL;
}

/* The self-test of the sweeps' judgment, over the stand-in entries (SELF_CASES). `results` gets whether the null sweep
   noted out-pointer 0 answered for the honest entry, the skipping one and the failing one; then, for the honest, the
   zeroing, the odd, the lone and the late entry in turn, whether the comparing sweep noted it compared and dropped. */
int hostile_c_self_test(uint64_t *results) {
    State *s = calloc(1, sizeof(State));
    if (!s) return 2;
    s->asked = self_asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    s->exact = 1;
    static const uint64_t SWEPT[3] = {SELF_HONEST, SELF_SKIPS, SELF_FAILS};
    static const uint64_t COMPARED_ONES[5] = {SELF_HONEST, SELF_ZEROES, SELF_ODD, SELF_ALONE, SELF_LATE};
    uint64_t unused = 0;
    for (int at = 0; at < 3; at++) {
        uint64_t answered = 0;
        try_null_out(s, SWEPT[at], NULL, NULL, 0, 0, 1, &answered, &unused, &unused);
        results[at] = answered & 1;
    }
    s->compare_outs = 1;
    for (int at = 0; at < 5; at++) {
        uint64_t compared = 0, dropped = 0;
        try_null_out(s, COMPARED_ONES[at], NULL, NULL, 0, 0, 1, &unused, &compared, &dropped);
        results[3 + 2 * at] = compared & 1;
        results[4 + 2 * at] = dropped & 1;
    }
    free(s);
    return 0;
}

/* The comparing sweep, on one thread: the exports until some object is held, `calls` calls at random to hold objects of
   more kinds, then the sweeps, each null out-pointer's call paired with a call with every out given (`keep_outs`); writes
   what it counted and, per case then per export, the out-pointers whose null call wrote every other fixed out as the given
   call did, and those whose did not. */
int hostile_c_compare(uint64_t seed, uint64_t calls, const uintptr_t *exports, size_t count, uint64_t *report, uint64_t *compared, uint64_t *dropped, size_t compared_count, uint64_t (*asked)(void)) {
    if (count != EXPORTS || compared_count != CASES + EXPORTS || !asked) return 1;
    State *s = calloc(1, sizeof(State));
    if (!s) return 2;
    s->rng = seed * 0x9e3779b97f4a7c15ull + 1;
    s->asked = asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    s->compare_outs = 1;
    for (int tries = 0; tries < 4096; tries++) {
        call_export(s, exports, below(s, EXPORTS ? EXPORTS : 1));
        if (any_held(s) && tries > 64) break;
    }
    random_calls(s, exports, calls);
    sweep(s, exports);
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    for (int counted = 0; counted < COUNTED; counted++) report[counted] = s->counted[counted];
    for (size_t which = 0; which < compared_count; which++) {
        compared[which] = s->compared[which];
        dropped[which] = s->dropped[which];
    }
    free(s);
    return 0;
}

/* The limit sweep, on one thread: the exports until some object is held, `calls` calls at random and the sweeps to hold an
   object of every kind the caller can, then each limit of `entries` (a case or export, the pick's number in its call, the
   limit: three words each) judged on its own. The call is made politely on its own object with that pick at the limit,
   every other count 0 or 1, until it reaches the implementation (up to LIMIT_TRIES tries, each with other choices); then
   the same call again, every choice the same (the random numbers put back), with that pick one past the limit. Writes
   three words per entry: the tries the first call took (LIMIT_TRIES when none reached the implementation), the calls of
   the implementation the call at the limit made, and those the call one past it made. */

int hostile_c_limits(uint64_t seed, uint64_t calls, const uintptr_t *exports, size_t count, const uint64_t *entries, size_t entry_count, uint64_t *results, uint64_t (*asked)(void)) {
    if (count != EXPORTS || !asked) return 1;
    State *s = calloc(1, sizeof(State));
    if (!s) return 2;
    s->rng = seed * 0x9e3779b97f4a7c15ull + 1;
    s->asked = asked;
    s->forced_riid = -1;
    s->first_word = -1;
    s->null_out = -1;
    for (int tries = 0; tries < 4096; tries++) {
        call_export(s, exports, below(s, EXPORTS ? EXPORTS : 1));
        if (any_held(s) && tries > 64) break;
    }
    random_calls(s, exports, calls);
    sweep(s, exports);
    for (size_t at = 0; at < entry_count; at++) {
        uint64_t which = entries[3 * at], pick = entries[3 * at + 1], most = entries[3 * at + 2];
        results[3 * at] = LIMIT_TRIES;
        results[3 * at + 1] = 0;
        results[3 * at + 2] = 0;
        if (which >= CASES + EXPORTS) continue;
        s->exact = 1;
        s->polite = 1;
        s->limit_on = 1;
        s->limit_pick = (int)pick;
        for (uint64_t again = 0; again < LIMIT_TRIES; again++) {
            void *right = NULL;
            if (which < CASES) {
                uint64_t start = below(s, INTERFACES);
                for (uint64_t step = 0; step < INTERFACES && !right; step++) {
                    uint64_t of = (start + step) % INTERFACES;
                    if (s->count[of] && is_a((int)of, CASE_INTERFACE[which])) right = s->held[of][below(s, s->count[of])];
                }
                if (!right) break;
            }
            /* One buffer's start for every address of the call, and one heap's for every descriptor (a live one's or not: the
               next try chooses again). */
            s->limit_address = s->addresses_count ? s->addresses[below(s, s->addresses_count)] : 0;
            s->limit_descriptor = s->starts_count ? s->starts[below(s, s->starts_count)] : 0;
            uint64_t rng = s->rng;
            s->picks = 0;
            s->limit_count = most;
            uint64_t before = s->asked();
            if (which < CASES) call_slot(s, which, right);
            else call_export(s, exports, which - CASES);
            uint64_t reached = s->asked() - before;
            if (!reached) continue;
            s->rng = rng;
            s->picks = 0;
            s->limit_count = most + 1;
            before = s->asked();
            if (which < CASES) call_slot(s, which, right);
            else call_export(s, exports, which - CASES);
            results[3 * at] = again;
            results[3 * at + 1] = reached;
            results[3 * at + 2] = s->asked() - before;
            break;
        }
        s->limit_on = 0;
        s->polite = 0;
        s->exact = 0;
    }
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    free(s);
    return 0;
}

int hostile_c_run(uint64_t seed, uint64_t calls, uint32_t threads, const uintptr_t *exports, size_t count, uint64_t *report, uint64_t *reached, uint64_t *answered, size_t reached_count, uint64_t (*asked)(void)) {
    if (count != EXPORTS || reached_count != CASES + EXPORTS || threads == 0 || threads > 64 || !asked) return 1;
    pthread_t ids[64];
    Job jobs[64];
    State *states = calloc(threads, sizeof(State));
    if (!states) return 2;
    for (uint32_t at = 0; at < threads; at++) {
        jobs[at] = (Job){seed * 0x9e3779b97f4a7c15ull + at + 1, calls, exports, &states[at], asked};
        if (pthread_create(&ids[at], NULL, run_thread, &jobs[at]) != 0) { free(states); return 3; }
    }
    for (uint32_t at = 0; at < threads; at++) pthread_join(ids[at], NULL);
    for (int counted = 0; counted < COUNTED; counted++) {
        report[counted] = 0;
        for (uint32_t at = 0; at < threads; at++) report[counted] += states[at].counted[counted];
    }
    for (size_t which = 0; which < reached_count; which++) {
        reached[which] = 0;
        answered[which] = 0;
        for (uint32_t at = 0; at < threads; at++) {
            reached[which] += states[at].reached[which];
            answered[which] |= states[at].answered[which];
        }
    }
    free(states);
    return 0;
}
"#;

#[cfg(test)]
mod tests {
    use windows_metadata::Type;

    use super::{Glued, OutKind, Part, c_type, compared_outs, count_in_c, limit_in_c, null_answered, optional_outs, takes_riid};
    use crate::metadata::{Method, Param};

    /// Checks that a limit is named as caller.c defines it, and that a count is written as wide as C's type of it.
    ///
    /// UINT is 4 bytes and SIZE_T 8 (x86-64 and ARM64 Windows).
    #[test]
    fn a_limit_and_a_count_are_written_as_c_has_them() {
        assert_eq!([Some(super::super::MOST_BYTES), Some(super::super::MOST_ELEMENTS), None].map(limit_in_c), ["MOST_BYTES", "MOST", "MOST"]);
        assert_eq!(count_in_c(crate::rust_types::U32, "n"), "uint32_t count = (uint32_t)n;");
        assert_eq!(count_in_c(crate::rust_types::USIZE, "n"), "uint64_t count = n;");
    }

    fn param(name: &str, is_in: bool, is_out: bool, is_optional: bool) -> Param {
        Param { name: name.to_string(), ty: Type::U32, is_in, is_out, is_optional, attributes: Vec::new() }
    }

    fn method(params: Vec<Param>) -> Method {
        Method { name: "Planted".to_string(), return_type: Type::Void, params, library: None, attributes: Vec::new() }
    }

    fn glued(parts: Vec<Part>) -> Glued {
        let parts = parts.into_iter().enumerate().map(|(at, part)| (format!("p{at}"), part)).collect();
        Glued { parts, ranges: Vec::new(), status: true, returned: None, not_yet: None, returns_pointer: false }
    }

    fn value() -> Part {
        Part::Value { c: crate::rust_types::U32.to_string(), rust: crate::rust_types::U32.to_string(), form: super::super::ValueForm::Same }
    }

    fn value_out() -> Part {
        Part::ValueOut { size: 4, element: Box::new(value()) }
    }

    /// Checks that a call takes an interface's id where one is among its parts, or where an object is handed out by the id it asks for.
    #[test]
    fn a_call_takes_an_id_where_a_part_is_one_or_is_asked_for_by_one() {
        assert_eq!([vec![value(), Part::Riid], vec![Part::InterfaceOut { riid: 0 }], vec![value(), value_out()]].map(|parts| takes_riid(&glued(parts))), [true, true, false]);
    }

    /// Checks the kind of each out-pointer, by its annotation; what is only read is of none.
    ///
    /// It is in and out, a list another parameter counts or whose size is told, one of a fixed length, or one alone.
    #[test]
    fn an_out_pointer_is_of_the_kind_its_annotation_says() {
        use crate::metadata::{ARRAY, Attribute, BYTES_PARAMETER, COUNT_CONSTANT, COUNT_PARAMETER, Literal, MEMORY_SIZE};
        let annotated = |name: &str, argument: &str| Param { attributes: vec![Attribute { name: name.to_string(), arguments: vec![(argument.to_string(), Literal::Integer(4))] }], ..param("pOut", false, true, false) };
        let params = [param("pBoth", true, true, false), annotated(ARRAY, COUNT_PARAMETER), annotated(MEMORY_SIZE, BYTES_PARAMETER), annotated(ARRAY, COUNT_CONSTANT), param("pOut", false, true, false), param("Value", true, false, false)];
        assert_eq!(params.each_ref().map(OutKind::of), [Some(OutKind::InOut), Some(OutKind::Counted), Some(OutKind::Counted), Some(OutKind::Array), Some(OutKind::Single), None]);
        assert_eq!(OutKind::ALL.map(OutKind::name), ["single", "array", "counted", "in-out"]);
    }

    /// Checks which optional out-pointers are passed null while another is compared: those of a call that writes another of a fixed size.
    ///
    /// Its first is a value, its second and third optional outs, the third of no fixed size; and one whose only fixed out is the optional one itself.
    #[test]
    fn an_optional_out_is_compared_where_another_is_written() {
        let params = vec![param("Value", true, false, false), param("pFirst", false, true, true), param("pSecond", false, true, true)];
        assert_eq!(optional_outs(&method(params)), [(1, OutKind::Single), (2, OutKind::Single)]);
        let call = glued(vec![value(), value_out(), Part::CountByPointer]);
        assert_eq!(compared_outs(&call, 0b110), 0b100, "the second alone: no other of a fixed size is beside the first");
        assert_eq!(compared_outs(&glued(vec![value(), value_out(), value_out()]), 0b110), 0b110);
        assert_eq!([compared_outs(&call, 0b010), compared_outs(&call, 0)], [0, 0]);
    }

    /// Checks which description the glues judge: the one an exception line names, of the method it names, passed as a structure.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_description_a_line_names_is_judged() {
        super::super::writing("direct3d-11", |writer| {
            let judged = |place: &str, param: &str| writer.checked_param(place, param);
            assert_eq!([judged("ID3D11Device::CreateBuffer", "pDesc"), judged("ID3D11Device::CreateBuffer", "pInitialData"), judged("ID3D11Device::CreateQuery", "pDesc")], [true, false, false]);
            // (A view of zeros is of a kind unknown, and passes: only one that holds an address is refused.)
            assert!(writer.g.checked_rule("ID3D12Device::CreateShaderResourceView", "pDesc").is_some() && !judged("ID3D12Device::CreateShaderResourceView", "pDesc"));
            let described = |name: &str| (glued(vec![Part::StructIn { optional: false, coded: super::super::coded_of(writer, "D3D11_BUFFER_DESC") }]), method(vec![param(name, true, false, false)]));
            let has = |(glued, method): (Glued, Method), place: &str| writer.has_checked(&glued, &method, place);
            assert_eq!([has(described("pDesc"), "ID3D11Device::CreateBuffer"), has(described("pOther"), "ID3D11Device::CreateBuffer"), has((glued(vec![value()]), method(vec![param("pDesc", true, false, false)])), "ID3D11Device::CreateBuffer")], [true, false, false]);
        });
    }

    /// Checks the most of each count and text a call draws: the header's own range or number of descriptors where it has one, else the glue's limit.
    ///
    /// There are 32 slots of vertex buffers and 8 render targets
    /// (<https://learn.microsoft.com/windows/win32/direct3d11/overviews-direct3d-11-resources-limits>); the glue takes 16 MiB of bytes, 65,536 of any
    /// other element, and a text of one unit fewer, which ends at a zero.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_count_and_text_drawn_has_its_own_most() {
        let drawn = [
            ("direct3d-11", "ID3D11DeviceContext::IASetVertexBuffers", &[(32, "count NumBuffers")][..]),
            ("direct3d-12", "ID3D12GraphicsCommandList::OMSetRenderTargets", &[(8, "count NumRenderTargetDescriptors")]),
            ("direct3d-11", "ID3D11Device::CreateVertexShader", &[(16_777_216, "count BytecodeLength")]),
            ("direct3d-12", "ID3D12CommandQueue::ExecuteCommandLists", &[(65_536, "count NumCommandLists")]),
            ("direct3d-12", "ID3D12Device::CreateComputePipelineState", &[(16_777_216, "pDesc field CS.pShaderBytecode"), (16_777_216, "pDesc field CachedPSO.pCachedBlob")]),
            ("direct3d-11", "ID3DUserDefinedAnnotation::SetMarker", &[(65_535, "text Name")]),
        ];
        for (folder, place, drawn) in drawn {
            super::super::writing(folder, |writer| {
                let interfaces: Vec<super::Key> = writer.g.interface_api.keys().cloned().collect();
                let plan = super::Plan { index: interfaces.iter().enumerate().map(|(at, key)| (key.clone(), at)).collect(), interfaces };
                let (interface, name) = place.split_once(crate::names::PATH_SEPARATOR).expect("an interface and its method");
                let method = writer.g.all_methods[writer.g.interface_named(interface).expect("an interface")].iter().find(|method| method.name == name).expect("a method");
                let glued = writer.glue_of(method, place).unwrap_or_else(|why| panic!("{place}: {why}"));
                let (_, picks) = writer.c_call(&plan, &glued, method, place, "entry", Some("this")).unwrap_or_else(|why| panic!("{place}: {why}"));
                assert_eq!(picks.iter().map(|pick| (pick.most.expect("a most"), pick.what.as_str())).collect::<Vec<_>>(), drawn, "{place}");
            });
        }
    }

    /// Checks the call of each place the serving glue answers itself, and what its answer is held to.
    ///
    /// A buffer's address is a multiple of 64 KiB past every 32-bit number, a heap's descriptors start past 2^44, those of the GPU 16 bytes further, and
    /// each is 32 bytes from the next (src/api.rs, the lines that say so).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_place_the_glue_answers_is_held_to_what_its_line_says() {
        super::super::writing("direct3d-12", |writer| {
            let call = |place: &str| {
                let method = writer.g.all_methods.iter().flat_map(|(key, methods)| methods.iter().map(move |method| (key, method))).find(|(key, method)| format!("{}::{}", key.1, method.name) == place).expect("a method").1;
                writer.answered_call(place, &writer.refusal(method).unwrap_or_else(|why| panic!("{place}: {why}")), "entry").expect("a call")
            };
            let held = [
                ("ID3D12Resource::GetGPUVirtualAddress", "if (address && (address < (1ull << 32) || address % (1ull << 16))) s->counted[ANSWERED_WRONG]++;"),
                ("ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart", "if (value && (value < (1ull << 44) + 0u || (value - (1ull << 44) - 0u) % (1ull << 32))) s->counted[ANSWERED_WRONG]++;"),
                ("ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart", "if (value && (value < (1ull << 44) + 16u || (value - (1ull << 44) - 16u) % (1ull << 32))) s->counted[ANSWERED_WRONG]++;"),
                ("ID3D12Device::GetDescriptorHandleIncrementSize", "if (increment != ((type >= 0 && type < 4) ? 32u : 0u) && !(increment == 0 && this != right)) s->counted[ANSWERED_WRONG]++;"),
            ];
            for (place, line) in held {
                let text = call(place);
                assert_eq!(held.iter().filter(|(_, line)| text.contains(line)).map(|(_, line)| *line).collect::<Vec<_>>(), [line], "{place}: {text}");
            }
        });
    }

    #[test]
    fn the_annotations_reading_and_the_glues_must_name_the_same_out_pointers() {
        let out_read_as_in = null_answered(&glued(vec![value()]), &method(vec![param("pOut", false, true, true)]), "I::M");
        assert_eq!(out_read_as_in, Err("I::M: parameter 0 (pOut) is written by its annotation but not written by the glue's reading".to_string()));
        let in_read_as_out = null_answered(&glued(vec![value_out()]), &method(vec![param("Value", true, false, false)]), "I::M");
        assert_eq!(in_read_as_out, Err("I::M: parameter 0 (Value) is not written by its annotation but written by the glue's reading".to_string()));
    }

    /// Checks that each answer the serving glue gives itself of an object it made names the cases of the methods that make and answer it.
    ///
    /// A descriptor heap is made by CreateDescriptorHeap and answers its CPU start for each heap type a method takes a descriptor of, and its GPU
    /// start for a shader-visible one (<https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12device-createdescriptorheap>); a buffer
    /// made by CreateCommittedResource answers its address (<https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12resource-getgpuvirtualaddress>).
    #[test]
    fn each_answer_of_a_made_object_names_the_cases_of_its_methods() {
        super::super::writing("direct3d-12", |writer| {
            let (heap, resource) = ("ID3D12DescriptorHeap", "ID3D12Resource");
            let (made_heap, cpu, gpu) = ("ID3D12Device::CreateDescriptorHeap", "ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart", "ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart");
            let (made_buffer, address) = ("ID3D12Device::CreateCommittedResource", "ID3D12Resource::GetGPUVirtualAddress");
            // (In another order than any table has, so that a case is found by its name alone.)
            let cases: Vec<String> = [address, made_buffer, gpu, cpu, made_heap].map(ToString::to_string).to_vec();
            let key = |name: &str| ("Windows.Win32.Graphics.Direct3D12".to_string(), name.to_string());
            let plan = super::Plan { interfaces: vec![key(resource), key(heap)], index: [(key(resource), 0), (key(heap), 1)].into_iter().collect() };
            let made = writer.answers_of_made(&plan, &cases).expect("the answers of made objects");
            let named: std::collections::BTreeSet<(&str, &str, usize, usize)> = made.iter().map(|[maker, answerer, interface, first]| (cases[*maker].as_str(), cases[*answerer].as_str(), *interface, *first)).collect();
            // The heap types: CBV_SRV_UAV 0, RTV 2 and DSV 3 of the CPU's, CBV_SRV_UAV of the GPU's; a buffer's dimension, BUFFER 1.
            let expected = [(made_heap, cpu, 1, 0), (made_heap, cpu, 1, 2), (made_heap, cpu, 1, 3), (made_heap, gpu, 1, 0), (made_buffer, address, 0, 1)];
            assert_eq!(named, expected.into_iter().collect());
        });
    }

    /// Checks that an interface's number is its place in the list, and that one not listed, or none at all, fails with what hands it out.
    #[test]
    fn an_interface_not_listed_fails_generation() {
        let key = |name: &str| ("Made".to_string(), name.to_string());
        let plan = super::Plan { interfaces: vec![key("IFirst"), key("ISecond")], index: [(key("IFirst"), 0), (key("ISecond"), 1)].into_iter().collect() };
        assert_eq!([plan.number(Some(&key("IFirst")), "p"), plan.number(Some(&key("ISecond")), "p")], [Ok(0), Ok(1)]);
        let failure = Err("I::M::ppOut: an object of no interface the C caller lists".to_string());
        assert_eq!([plan.number(Some(&key("IThird")), "I::M::ppOut"), plan.number(None, "I::M::ppOut")], [failure.clone(), failure]);
    }

    /// Checks that a refused entry is called with a random number of each parameter's own C type.
    ///
    /// A floating-point parameter gets a floating-point one, whatever its width, and an id by value an id.
    #[test]
    fn a_refused_entry_is_called_with_floats_for_its_floats() {
        let params = [crate::rust_types::F32, crate::rust_types::F64, crate::rust_types::U32, super::super::GUID_ABI].map(|ty| (String::new(), ty.to_string(), super::super::Writes::Nothing)).to_vec();
        let refusal = super::super::Refusal { params, returned: crate::rust_types::UNIT.to_string(), answer: String::new(), stated: String::new() };
        let called = super::refused_call(&refusal, false, "entry").expect("a form for every type");
        assert!(called.contains("        (void)f(this, (float)pick_float(s), (double)pick_float(s), (uint32_t)pick_value(s), pick_guid(s));\n"), "{called}");
    }

    #[test]
    fn the_text_limit_is_the_one_component_object_models_pointers_state() {
        let pointers = include_str!("../templates/component-object-model-direct/pointers.rs");
        assert!(pointers.contains("pub const MOST_TEXT_UNITS: usize = 1 << 16;"));
        assert_eq!(super::MOST_TEXT_UNITS, 65_536);
    }

    /// Checks that each Rust type the glue's C side names is the C type of the same width and signedness.
    ///
    /// The C types are `<stdint.h>`'s, with `intptr_t` and `uintptr_t` for the pointer-sized integers; a type of no
    /// form is none.
    #[test]
    fn each_rust_type_of_the_c_side_is_the_c_type_of_its_width() {
        let pairs = [
            ("Raw", "void *"),
            (crate::rust_types::READ_BYTES, "const uint8_t *"),
            (crate::rust_types::WRITTEN_BYTES, "uint8_t *"),
            ("*const Raw", "void *const *"),
            ("*mut Raw", "void **"),
            (crate::rust_types::I16, crate::c_types::I16),
            (crate::rust_types::UNIT, crate::c_types::VOID),
            (super::super::GUID_ABI, "GuidAbi"),
            ("u128", ""),
        ];
        for (rust, c) in pairs {
            assert_eq!(c_type(rust), c, "{rust}");
        }
    }

    /// Checks that an out-pointer at parameter 31 has its bit; one at parameter 32, past the masks' 32 bits, fails generation, whether optional or not.
    #[test]
    fn an_out_pointer_past_the_masks_width_fails_generation() {
        let with_out_at = |at: usize, optional: bool| {
            let mut params: Vec<Param> = (0..at).map(|n| param(&format!("p{n}"), true, false, false)).collect();
            params.push(param("pLast", false, true, optional));
            let mut parts = vec![value(); at];
            parts.push(value_out());
            null_answered(&glued(parts), &method(params), "I::M")
        };
        assert_eq!(with_out_at(31, true), Ok(1 << 31));
        assert_eq!(with_out_at(31, false), Ok(0));
        assert_eq!(with_out_at(32, false), Err("I::M: an out-pointer at parameter 32, past the C caller's 32 bits".to_string()));
        assert_eq!(with_out_at(32, true), Err("I::M: an out-pointer at parameter 32, past the C caller's 32 bits".to_string()));
        let thirty_three_in: Vec<Param> = (0..33).map(|n| param(&format!("p{n}"), true, false, false)).collect();
        assert_eq!(null_answered(&glued(vec![value(); 33]), &method(thirty_three_in), "I::M"), Ok(0), "a value past 32 bits is no out-pointer");
    }

    /// Checks that a limit the header names by a constant is that constant's number, and that none is where it names no integer.
    ///
    /// d3d12.h: D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT is 8 and D3D12_FLOAT32_MAX a float.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_limit_named_by_a_constant_is_the_headers_number() {
        super::super::with_writer_of(crate::api::by_name("direct3d-glue").expect("the set"), |writer| {
            let numbers = ["direct3d_12::constants::D3D12_SIMULTANEOUS_RENDER_TARGET_COUNT", "direct3d_12::constants::D3D12_FLOAT32_MAX", "direct3d_12::constants::NONE_OF_THAT_NAME"].map(|path| writer.constant_number(path));
            assert_eq!(numbers, [Some(8), None, None]);
        });
    }

    /// Checks that the kinds a call's parts make.
    ///
    /// An array of objects out its one kind, a bound object out the kind its API's line binds, and nothing for a name
    /// or an API no line binds.
    ///
    /// Made up: parts over the Direct3D 11 set (with DXGI). Its one Binds line (src/api.rs) binds DXGI's `Buffer` to
    /// ID3D11Texture2D.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn the_kinds_a_call_makes_are_those_its_parts_hand_out() {
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        super::super::with_writer_of(apis, |writer| {
            let g = writer.g;
            let api_of = |folder: &str| g.apis.iter().position(|spec| spec.folder == folder).expect("the API");
            let kind_named = |interface: &str| g.kind_of.iter().find(|(key, _)| key.1 == interface).map(|(_, &kind)| kind).expect("the kind");
            let dxgi = api_of("directx-graphics-infrastructure");
            let direct3d_11 = api_of("direct3d-11");
            let view = kind_named("ID3D11ShaderResourceView");
            let texture = kind_named("ID3D11Texture2D");
            let bound = |name: &str| glued(vec![Part::BoundOut { name: name.to_string() }]);
            assert_eq!(writer.kinds_made(&glued(vec![Part::ObjectsOut { count: 0, kind: view }]), direct3d_11), vec![view]);
            assert_eq!(writer.kinds_made(&bound("Buffer"), dxgi), vec![texture]);
            assert_eq!(writer.kinds_made(&bound("Other"), dxgi), Vec::<usize>::new());
            assert_eq!(writer.kinds_made(&bound("Buffer"), direct3d_11), Vec::<usize>::new());
        });
    }

    #[test]
    fn only_optional_out_pointers_are_answered_with_null() {
        let params = vec![param("Value", true, false, false), param("pOptional", false, true, true), param("pRequired", false, true, false), param("pInOut", true, true, true)];
        let parts = vec![value(), value_out(), value_out(), Part::CountByPointer];
        assert_eq!(null_answered(&glued(parts), &method(params), "I::M"), Ok(0b1010), "the optional out (1) and the optional in-out (3)");
    }
}
