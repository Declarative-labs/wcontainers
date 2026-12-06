//! The hostile C caller (AC3): a C program, written from the same tables the serving glue fills, that calls every
//! entry of every table and every export with raw pointers and counts of its own choosing, as any C program may.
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

use super::hostile::hostile_alias;
use super::{Glued, Part, Writer, direct_alias, snake};
use crate::emit::{HEADER, Key, package};
use crate::metadata::Method;

/// The glue's limit on array elements, as a number for C (src/glue.rs `MOST_ELEMENTS`).
const MOST: u64 = 1 << 16;

/// What one run counts, in the order the C writes them.
const COUNTED: [&str; 19] = [
    "calls", "swept", "skipped", "succeeded", "failed", "adopted", "released", "stale_this", "wrong_this", "null_this", "garbage_this", "big_counts", "past_limit", "null_pointers", "exports_called", "query_interfaces", "query_left_pointer", "refused", "refused_wrong",
];

/// Whether a glued entry takes the id of the interface it hands out (`REFIID riid, void** ppv`).
fn takes_riid(glued: &Glued) -> bool {
    glued.parts.iter().any(|(_, part)| matches!(part, Part::Riid | Part::InterfaceOut { .. }))
}

/// What the C caller can come to hold, worked out from what each entry and export it calls hands out: the cases of an
/// interface no object it can hold answers are never reached, whatever the run.
struct Reach {
    /// Per case, whether some object the caller can hold answers its interface.
    reachable: Vec<bool>,
    /// The interfaces of the cases never reachable, by name.
    unreachable_interfaces: BTreeSet<String>,
}

/// The C type of a Rust C-side type the glue's `c_signature` names.
fn c_type(rust: &str) -> &'static str {
    match rust {
        "Raw" => "void *",
        "*const u8" => "const uint8_t *",
        "*mut u8" => "uint8_t *",
        "*const Raw" => "void *const *",
        "*mut Raw" => "void **",
        "i8" => "int8_t",
        "u8" => "uint8_t",
        "i16" => "int16_t",
        "u16" => "uint16_t",
        "i32" => "int32_t",
        "u32" => "uint32_t",
        "i64" => "int64_t",
        "u64" => "uint64_t",
        "isize" => "intptr_t",
        "usize" => "uintptr_t",
        "f32" => "float",
        "f64" => "double",
        "()" => "void",
        super::GUID_ABI => "GuidAbi",
        _ => "",
    }
}

/// The C caller written: its source, the exports in C's order (API, field), the entries and exports it calls, each
/// case's name (`Interface::Method`) and what it can reach.
struct Caller {
    c: String,
    exports: Vec<(usize, String)>,
    called: usize,
    case_names: Vec<String>,
    reach: Reach,
    /// The cases the shapes pass calls: each case's index, place and API.
    shaped: Vec<(usize, String, usize)>,
}

/// The C caller's view of the set: every interface, its id, base and table, and the exports.
struct Plan {
    interfaces: Vec<Key>,
    index: BTreeMap<Key, usize>,
}

impl Writer<'_, '_> {
    /// One call of a table entry or an export, as C code inside a `case`: the arguments chosen, the call through the
    /// function read from the table (or the export's address), and what it handed out kept.
    fn c_call(&self, plan: &Plan, glued: &Glued, method: &Method, function: &str, this: Option<&str>) -> Result<String, String> {
        let (parameters, returned) = self.c_signature(glued, method);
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
        let _ = writeln!(text, "        typedef {ret} (*F)({});", if types.is_empty() { "void".to_string() } else { types.join(", ") });
        let _ = writeln!(text, "        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
        // Counts first: each array it counts is allocated by it.
        let mut counts: BTreeMap<usize, String> = BTreeMap::new();
        // A count passed by value of an array out, and a count by pointer, are counts too: C allocates by them.
        let out_counts: Vec<usize> = glued.parts.iter().filter_map(|(_, part)| match part {
            Part::ValuesOut { count, .. } | Part::ObjectsOut { count, .. } => Some(*count),
            _ => None,
        }).collect();
        for (position, (_, part)) in glued.parts.iter().enumerate() {
            if matches!(part, Part::Count | Part::CountByPointer) || out_counts.contains(&position) {
                let _ = writeln!(text, "        uint64_t n{position} = pick_count(s);");
                counts.insert(position, format!("n{position}"));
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
                Part::Count => {
                    let _ = writeln!(text, "        {c} {a} = ({c})n{position};");
                }
                Part::StructIn { coded, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = maybe_bytes(s, {});", coded.size);
                    frees.push(a.clone());
                }
                Part::ValuesIn { count, size, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| "0".to_string());
                    let _ = writeln!(text, "        uint8_t *{a} = elements(s, {n}, {size});");
                    frees.push(a.clone());
                }
                Part::ObjectsIn { count, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| "0".to_string());
                    let _ = writeln!(text, "        void **{a} = (void **)elements(s, {n}, sizeof(void *));");
                    let _ = writeln!(text, "        if ({a}) for (uint64_t i = 0; i < ({n} > MOST ? 1 : {n}); i++) {a}[i] = pick_object(s, 1);");
                    frees.push(a.clone());
                }
                Part::BytesOut { count, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| "0".to_string());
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
                    let n = counts.get(count).cloned().unwrap_or_else(|| "0".to_string());
                    let _ = writeln!(text, "        uint8_t *{a} = out_elements(s, {n}, {size});");
                    frees.push(a.clone());
                }
                Part::ObjectsOut { count, .. } => {
                    let n = counts.get(count).cloned().unwrap_or_else(|| "0".to_string());
                    let _ = writeln!(text, "        void **{a} = (void **)out_elements(s, {n}, sizeof(void *));");
                    let interface = self.out_interface(&method.params[position]).and_then(|key| plan.index.get(&key).copied()).map_or("-1".to_string(), |index| index.to_string());
                    // Within the glue's limit the glue writes every element (a reference or null); past it, none.
                    let _ = writeln!(after, "        if ({a} && {n} <= MOST) for (uint64_t i = 0; i < {n}; i++) adopt(s, ok ? {a}[i] : NULL, {interface});");
                    frees.push(a.clone());
                }
                Part::InitialData { .. } => {
                    let _ = writeln!(text, "        const uint8_t *{a} = NULL;");
                }
                Part::TextIn { wide, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = pick_text(s, {});", if *wide { 2 } else { 1 });
                    frees.push(a.clone());
                }
                Part::ObjectIn { .. } => {
                    let _ = writeln!(text, "        void *{a} = pick_object(s, 1);");
                }
                Part::UnknownIn { .. } => {
                    // A foreign IUnknown is called by the glue: only a live COM object, ours, a released one of ours, or
                    // the caller's own foreign object.
                    let _ = writeln!(text, "        void *{a} = pick_object(s, 0);");
                }
                Part::Riid => {}
                Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } => {
                    let _ = writeln!(text, "        void **{a} = (void **)out_bytes_fixed(s, sizeof(void *));");
                    let interface = match part {
                        Part::ObjectOut { .. } => {
                            let param = &method.params[position];
                            self.out_interface(param).and_then(|key| plan.index.get(&key).copied()).map_or("-1".to_string(), |index| index.to_string())
                        }
                        Part::BoundOut { .. } => glued.parts.iter().position(|(_, p)| matches!(p, Part::Riid)).map_or("-1".to_string(), |riid| format!("a{riid}_interface")),
                        Part::InterfaceOut { riid } => format!("a{riid}_interface"),
                        _ => "-1".to_string(),
                    };
                    let _ = writeln!(after, "        if ({a}) adopt(s, ok ? *{a} : NULL, {interface});");
                    frees.push(a.clone());
                }
                Part::ValueOut { size, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = out_bytes_fixed(s, {size});");
                    frees.push(a.clone());
                }
                Part::StructOut { coded } | Part::LentOut { coded, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = out_bytes_fixed(s, {});", coded.size);
                    frees.push(a.clone());
                }
            }
            args.push(a);
        }
        let call = format!("f({})", args.join(", "));
        if glued.status {
            let _ = writeln!(text, "        int ok = {call} >= 0;");
        } else if ret == "void" {
            let _ = writeln!(text, "        {call};\n        int ok = 1;");
        } else {
            let _ = writeln!(text, "        (void){call};\n        int ok = 1;");
        }
        let _ = writeln!(text, "        s->counted[ok ? SUCCEEDED : FAILED]++;");
        text.push_str(&after);
        for a in frees {
            let _ = writeln!(text, "        free((void *){a});");
        }
        Ok(text)
    }

    /// One call of a table entry in the shapes pass, as C code inside a `case` of `shape_slot`, or none when the entry
    /// takes no list the glue counts and no optional bytes: every count `n`; every array of `n` elements, of zeros, its
    /// objects the first held object of the list's kind at each even entry and null at each odd one; with `nulls`, every
    /// array and bytes out the header lets be null passed null; every other parameter zero, null where optional, or an
    /// object held. Before and after the call it asks `note` (Rust's) whether the call reached the implementation and,
    /// where it did, tells it the shape the implementation must have received, in the hostile implementation's form
    /// (src/glue_record.rs `shape_shown`) and the trait's order.
    fn c_shape_call(&self, plan: &Plan, glued: &Glued, method: &Method, function: &str, which: usize, place: &str) -> Result<Option<String>, String> {
        // (The API of the interface the case is in: `c_caller` sets it for each interface.)
        let api = self.current.get();
        let (inputs, _) = self.trait_signature(method, api, "Self::Api", place);
        let counted = super::record::counted_lists(Some(glued));
        let shaped: Vec<(String, super::record::InputShape)> = inputs.iter().filter_map(|(name, ty)| super::record::input_shape(name, ty, &counted).map(|shape| (name.clone(), shape))).collect();
        if shaped.is_empty() {
            return Ok(None);
        }
        let (parameters, returned) = self.c_signature(glued, method);
        let mut types: Vec<String> = vec!["void *".to_string()];
        for (name, rust) in &parameters {
            let c = c_type(rust);
            if c.is_empty() {
                return Err(format!("{}: parameter {name} of C type {rust} the C caller has no form for", method.name));
            }
            types.push(c.to_string());
        }
        let ret = c_type(&returned);
        let mut text = String::new();
        let _ = writeln!(text, "        typedef {ret} (*F)({});", types.join(", "));
        let _ = writeln!(text, "        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
        // The interface an object of a kind is held as: its root, or any derived from it.
        let held_as = |kind: usize| plan.index.get(&self.g.kinds[kind].root).map_or("-1".to_string(), ToString::to_string);
        let mut args: Vec<String> = vec!["this".to_string()];
        let mut after = String::new();
        let mut frees: Vec<String> = Vec::new();
        for (position, ((_, part), (_, rust))) in glued.parts.iter().zip(&parameters).enumerate() {
            let c = c_type(rust);
            let a = format!("a{position}");
            match part {
                Part::Value { c: value_type, .. } => {
                    if value_type == super::GUID_ABI {
                        let _ = writeln!(text, "        GuidAbi {a}; memset(&{a}, 0, sizeof {a});");
                    } else if glued.parts.iter().any(|(_, p)| matches!(p, Part::ValuesOut { count, .. } | Part::ObjectsOut { count, .. } if *count == position)) {
                        let _ = writeln!(text, "        {c} {a} = ({c})n;");
                    } else {
                        let _ = writeln!(text, "        {c} {a} = ({c})0;");
                    }
                }
                Part::Count => {
                    let _ = writeln!(text, "        {c} {a} = ({c})n;");
                }
                Part::StructIn { optional, coded } => {
                    if *optional {
                        let _ = writeln!(text, "        uint8_t *{a} = NULL;");
                    } else {
                        let _ = writeln!(text, "        uint8_t *{a} = calloc(1, {});", coded.size);
                        frees.push(a.clone());
                    }
                }
                Part::ValuesIn { size, optional, as_option, .. } => {
                    let may_be_null = *optional || *as_option;
                    let _ = writeln!(text, "        uint8_t *{a} = {}calloc(n ? n : 1, {size});", if may_be_null { "nulls ? NULL : " } else { "" });
                    frees.push(a.clone());
                }
                Part::ObjectsIn { kind, optional, .. } => {
                    let _ = writeln!(text, "        void **{a} = {}calloc(n ? n : 1, sizeof(void *));", if *optional { "nulls ? NULL : " } else { "" });
                    let _ = writeln!(text, "        if ({a}) for (uint64_t i = 0; i < n; i += 2) {a}[i] = held_is(s, {});", held_as(*kind));
                    frees.push(a.clone());
                }
                Part::ObjectIn { optional, kinds, .. } => {
                    if *optional || kinds.is_empty() {
                        let _ = writeln!(text, "        void *{a} = NULL;");
                    } else {
                        let _ = writeln!(text, "        void *{a} = held_is(s, {});\n        if (!{a}) {{ s->counted[SKIPPED]++; return; }}", held_as(kinds[0]));
                    }
                }
                Part::UnknownIn { optional } => {
                    let _ = writeln!(text, "        void *{a} = {};", if *optional { "NULL" } else { "&FOREIGN" });
                }
                Part::BytesOut { optional, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = {}calloc(n ? n : 1, 1);", if *optional { "nulls ? NULL : " } else { "" });
                    frees.push(a.clone());
                }
                Part::FixedIn { length, size, optional, .. } => {
                    if *optional {
                        let _ = writeln!(text, "        uint8_t *{a} = NULL;");
                    } else {
                        let _ = writeln!(text, "        uint8_t *{a} = calloc(1, {});", length * size);
                        frees.push(a.clone());
                    }
                }
                Part::FixedOut { length, size, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = calloc(1, {});", length * size);
                    frees.push(a.clone());
                }
                Part::CountByPointer => {
                    let _ = writeln!(text, "        uint32_t *{a} = calloc(1, sizeof(uint32_t));\n        if ({a}) *{a} = (uint32_t)n;");
                    frees.push(a.clone());
                }
                Part::ValuesOut { size, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = calloc(n ? n : 1, {size});");
                    frees.push(a.clone());
                }
                Part::ObjectsOut { .. } => {
                    let _ = writeln!(text, "        void **{a} = calloc(n ? n : 1, sizeof(void *));");
                    let _ = writeln!(after, "        if ({a}) for (uint64_t i = 0; i < n; i++) adopt(s, ok ? {a}[i] : NULL, -1);");
                    frees.push(a.clone());
                }
                Part::InitialData { .. } => {
                    let _ = writeln!(text, "        const uint8_t *{a} = NULL;");
                }
                Part::TextIn { optional, .. } => {
                    if *optional {
                        let _ = writeln!(text, "        uint8_t *{a} = NULL;");
                    } else {
                        let _ = writeln!(text, "        uint8_t *{a} = calloc(1, 2);");
                        frees.push(a.clone());
                    }
                }
                Part::Riid => {
                    let _ = writeln!(text, "        const uint8_t *{a} = IIDS[0];");
                }
                Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } => {
                    let _ = writeln!(text, "        void **{a} = calloc(1, sizeof(void *));");
                    let _ = writeln!(after, "        if ({a}) adopt(s, ok ? *{a} : NULL, -1);");
                    frees.push(a.clone());
                }
                Part::ValueOut { size, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = calloc(1, {size});");
                    frees.push(a.clone());
                }
                Part::StructOut { coded } | Part::LentOut { coded, .. } => {
                    let _ = writeln!(text, "        uint8_t *{a} = calloc(1, {});", coded.size);
                    frees.push(a.clone());
                }
            }
            args.push(a);
        }
        let _ = writeln!(text, "        uint64_t before = note({which}, 0, NULL, 0);");
        let call = format!("f({})", args.join(", "));
        if glued.status {
            let _ = writeln!(text, "        int ok = {call} >= 0;");
        } else if ret == "void" {
            let _ = writeln!(text, "        {call};\n        int ok = 1;");
        } else {
            let _ = writeln!(text, "        (void){call};\n        int ok = 1;");
        }
        let _ = writeln!(text, "        (void)ok;\n        char shown[SHAPE_TEXT];\n        size_t at = 0;\n        char held[3];");
        // The shape received, each input as the hostile implementation shows it.
        for (name, shape) in &shaped {
            let Some(position) = glued.parts.iter().position(|(part_name, _)| part_name == name) else {
                return Err(format!("{}: input {name} is no part of the glue", method.name));
            };
            let a = format!("a{position}");
            let lead = "at ? \" \" : \"\"";
            // An entry's mark: `o` given, `-` none; a null array is that many nulls (the serving glue's rule).
            let marks = format!("for (uint64_t i = 0; i < n && i < sizeof held - 1; i++) held[i] = ({a} && {a}[i]) ? 'o' : '-';\n        held[n < sizeof held - 1 ? n : sizeof held - 1] = 0;");
            match shape {
                super::record::InputShape::List { held: false } => {
                    // An `_opt_` array of values passed null is an empty list.
                    let _ = writeln!(text, "        at += (size_t)snprintf(shown + at, SHAPE_TEXT - at, \"%s{name}.len=%llu\", {lead}, (unsigned long long)({a} ? n : 0));");
                }
                super::record::InputShape::List { held: true } => {
                    let _ = writeln!(text, "        {marks}\n        at += (size_t)snprintf(shown + at, SHAPE_TEXT - at, \"%s{name}.held=%s\", {lead}, held);");
                }
                super::record::InputShape::OptionalList { held: false } => {
                    let as_option = matches!(&glued.parts[position].1, Part::ValuesIn { as_option: true, .. });
                    if as_option {
                        // Taken as an Option: none when null.
                        let _ = writeln!(text, "        if ({a}) at += (size_t)snprintf(shown + at, SHAPE_TEXT - at, \"%s{name}.len=Some(%llu)\", {lead}, (unsigned long long)n);\n        else at += (size_t)snprintf(shown + at, SHAPE_TEXT - at, \"%s{name}.len=None\", {lead});");
                    } else {
                        // Under a count that is not the keep value: given, empty when null.
                        let _ = writeln!(text, "        at += (size_t)snprintf(shown + at, SHAPE_TEXT - at, \"%s{name}.len=Some(%llu)\", {lead}, (unsigned long long)({a} ? n : 0));");
                    }
                }
                super::record::InputShape::OptionalList { held: true } => {
                    let _ = writeln!(text, "        {marks}\n        at += (size_t)snprintf(shown + at, SHAPE_TEXT - at, \"%s{name}.held=Some(\\\"%s\\\")\", {lead}, held);");
                }
                super::record::InputShape::OptionalBytes => {
                    let _ = writeln!(text, "        at += (size_t)snprintf(shown + at, SHAPE_TEXT - at, \"%s{name}.given=%s\", {lead}, {a} ? \"true\" : \"false\");");
                }
            }
        }
        let _ = writeln!(text, "        note({which}, before, shown, at < SHAPE_TEXT ? at : SHAPE_TEXT - 1);");
        text.push_str(&after);
        for a in frees {
            let _ = writeln!(text, "        free((void *){a});");
        }
        Ok(Some(text))
    }

    /// The C caller's source, the exports' fields in the order C takes them, how many entries it calls, the cases'
    /// names and what it can reach.
    fn c_caller(&self, plan: &Plan) -> Result<Caller, String> {
        let g = self.g;
        let mut c = String::new();
        let _ = writeln!(c, "/* {HEADER}\n   The hostile C caller (tools/api-crate-generator/src/glue_c_caller.rs). */\n");
        c.push_str(C_PRELUDE);
        let count = plan.interfaces.len();
        let _ = writeln!(c, "#define INTERFACES {count}\n#define MOST {MOST}u\n");
        // Interface ids, bases and the interfaces each one's slots may be called through.
        let _ = writeln!(c, "static const uint8_t IIDS[INTERFACES][16] = {{");
        for key in &plan.interfaces {
            let guid = g.read.interfaces[key].guid.ok_or_else(|| format!("{}: no interface id", key.1))?;
            let mut bytes: Vec<u8> = guid.data1.to_le_bytes().to_vec();
            bytes.extend(guid.data2.to_le_bytes());
            bytes.extend(guid.data3.to_le_bytes());
            bytes.extend(guid.data4);
            let listed: Vec<String> = bytes.iter().map(|b| format!("{b:#04x}")).collect();
            let _ = writeln!(c, "    {{{}}}, /* {} */", listed.join(", "), key.1);
        }
        let _ = writeln!(c, "}};\n\nstatic const int BASE[INTERFACES] = {{");
        for key in &plan.interfaces {
            let base = g.read.interfaces[key].base.as_ref().and_then(|base| plan.index.get(base)).map_or(-1, |&index| i64::try_from(index).unwrap_or(-1));
            let _ = writeln!(c, "    {base}, /* {} */", key.1);
        }
        let _ = writeln!(c, "}};\n");
        // The cases: each interface's own glued slots, at its place in the table.
        let mut cases = String::new();
        let mut case = 0_usize;
        let mut case_interface: Vec<usize> = Vec::new();
        let mut case_names: Vec<String> = Vec::new();
        let mut case_makes: Vec<Vec<usize>> = Vec::new();
        let mut case_riid: Vec<bool> = Vec::new();
        let mut case_object_out: Vec<bool> = Vec::new();
        let mut export_riid: Vec<bool> = Vec::new();
        let mut export_makes: Vec<usize> = Vec::new();
        // The interfaces the exports hand objects out as (their objects out, not those asked for by an id).
        let mut export_gives: BTreeSet<usize> = BTreeSet::new();
        let mut called = 0_usize;
        let mut shape_cases = String::new();
        let mut shaped: Vec<(usize, String, usize)> = Vec::new();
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
                case_names.push(format!("{}::{}", key.1, slot.method.name));
                case_makes.push(slot.glued.as_ref().map(|glued| self.kinds_made(glued, g.interface_api[key])).unwrap_or_default());
                case_riid.push(slot.glued.as_ref().is_some_and(takes_riid));
                case_object_out.push(slot.glued.as_ref().is_some_and(|glued| glued.parts.iter().any(|(_, part)| matches!(part, Part::ObjectOut { .. } | Part::ObjectsOut { .. }))));
                match &slot.glued {
                    Some(glued) => {
                        cases.push_str(&self.c_call(plan, glued, slot.method, &format!("(*(void ***)right)[{place}]"), Some("this"))?);
                        called += 1;
                        let named = format!("{}::{}", key.1, slot.method.name);
                        if let Some(shape) = self.c_shape_call(plan, glued, slot.method, &format!("(*(void ***)right)[{place}]"), case, &named)? {
                            let _ = writeln!(shape_cases, "    case {case}: {{ /* {named} */\n        void *this = right;\n{shape}        break;\n    }}");
                            shaped.push((case, named, g.interface_api[key]));
                        }
                    }
                    None => {
                        let refusal = self.refusal(slot.method).map_err(|why| format!("{}::{}: {why}", key.1, slot.method.name))?;
                        cases.push_str(&refused_call(&refusal, crate::emit::named(&slot.method.return_type).is_some_and(|k| k.1 == "HRESULT"), &format!("(*(void ***)right)[{place}]"))?);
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
                for (position, (_, part)) in glued.parts.iter().enumerate() {
                    if matches!(part, Part::ObjectOut { .. } | Part::ObjectsOut { .. })
                        && let Some(&index) = self.out_interface(&function.params[position]).and_then(|key| plan.index.get(&key))
                    {
                        export_gives.insert(index);
                    }
                }
                let at = exports.len();
                let _ = writeln!(export_cases, "    case {at}: {{ /* {} */", function.name);
                export_cases.push_str(&self.c_call(plan, &glued, function, &format!("exports[{at}]"), None)?);
                let _ = writeln!(export_cases, "        break;\n    }}");
                exports.push((api, snake(&function.name)));
                called += 1;
            }
        }
        self.not_glued.borrow_mut().truncate(saved);
        let reach = self.reach(plan, &case_interface, &case_makes, &export_makes);
        let _ = writeln!(c, "#define CASES {case}\n#define EXPORTS {}\n", exports.len());
        let gives: Vec<String> = export_gives.iter().map(ToString::to_string).collect();
        let _ = writeln!(
            c,
            "/* The interfaces the exports hand objects out as, by an object out (not by an id asked).\n   The run calls exports until it holds each. */\nstatic const uint16_t EXPORT_GIVES[{}] = {{{}}};\n#define EXPORT_GIVES_COUNT {}\n",
            gives.len().max(1),
            if gives.is_empty() { "0".to_string() } else { gives.join(", ") },
            gives.len()
        );
        let interfaces_of_cases: Vec<String> = case_interface.iter().map(ToString::to_string).collect();
        let _ = writeln!(c, "/* The interface each case's entry is in. */\nstatic const uint16_t CASE_INTERFACE[CASES ? CASES : 1] = {{{}}};\n", if interfaces_of_cases.is_empty() { "0".to_string() } else { interfaces_of_cases.join(", ") });
        let flags = |takes: &[bool]| if takes.is_empty() { "0".to_string() } else { takes.iter().map(|takes| if *takes { "1" } else { "0" }).collect::<Vec<_>>().join(", ") };
        let _ = writeln!(c, "/* Whether each case, and each export, takes the id of the interface it hands out. */\nstatic const uint8_t CASE_RIID[CASES ? CASES : 1] = {{{}}};\nstatic const uint8_t EXPORT_RIID[EXPORTS ? EXPORTS : 1] = {{{}}};\n/* Whether each case hands out an object of a kind its parameters do not name by id. */\nstatic const uint8_t CASE_MAKES[CASES ? CASES : 1] = {{{}}};\n", flags(&case_riid), flags(&export_riid), flags(&case_object_out));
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
                let _ = writeln!(c, "static const uint16_t CASES_OF_{interface_index}[] = {{{}}};\n#define COUNT_OF_{interface_index} {}", listed.join(", "), listed.len());
            }
        }
        let of: Vec<String> = (0..plan.interfaces.len()).map(|at| format!("CASES_OF_{at}")).collect();
        let counts: Vec<String> = (0..plan.interfaces.len()).map(|at| format!("COUNT_OF_{at}")).collect();
        let _ = writeln!(c, "static const uint16_t *const CASES_OF[INTERFACES] = {{{}}};\nstatic const uint32_t CASE_COUNT[INTERFACES] = {{{}}};\n", of.join(", "), counts.join(", "));
        c.push_str(C_RUN);
        let _ = writeln!(c, "static void call_slot(State *s, uint64_t which, void *right) {{\n    switch (which) {{\n{cases}    default: break;\n    }}\n}}\n");
        let _ = writeln!(c, "static void call_export(State *s, const uintptr_t *exports, uint64_t which) {{\n    if (which < EXPORTS) s->reached[CASES + which]++;\n    switch (which) {{\n{export_cases}    default: (void)exports; break;\n    }}\n}}\n");
        c.push_str(C_RUN_ENTRY);
        let listed: Vec<String> = shaped.iter().map(|(case, ..)| case.to_string()).collect();
        let _ = writeln!(c, "/* The cases the shapes pass calls: those taking a list the glue counts or optional bytes. */\nstatic const uint16_t SHAPED[{}] = {{{}}};\n#define SHAPED_COUNT {}\n", listed.len().max(1), if listed.is_empty() { "0".to_string() } else { listed.join(", ") }, listed.len());
        let _ = writeln!(c, "static void shape_slot(State *s, uint64_t which, void *right, uint64_t n, int nulls, ShapeNote note) {{\n    (void)nulls;\n    switch (which) {{\n{shape_cases}    default: (void)right; (void)n; (void)note; (void)s; break;\n    }}\n}}\n");
        c.push_str(C_SHAPES_ENTRY);
        Ok(Caller { c, exports, called, case_names, reach, shaped })
    }

    /// The kinds of object a glued entry or export of `api` can hand out: its objects out, and for an interface asked
    /// by its id any kind of the API (the API's `UnknownObject`, asked for that id).
    fn kinds_made(&self, glued: &Glued, api: usize) -> Vec<usize> {
        let mut made = Vec::new();
        for (_, part) in &glued.parts {
            match part {
                Part::ObjectOut { kinds, .. } => made.extend(kinds.iter().copied()),
                Part::ObjectsOut { kind, .. } => made.push(*kind),
                Part::InterfaceOut { .. } => {
                    made.extend(self.g.kinds.iter().enumerate().filter(|(_, kind)| kind.api == api).map(|(index, _)| index));
                }
                // A bound object is of the kind an API built on this one binds to it (an exception line).
                Part::BoundOut { name } => {
                    for spec in self.g.apis {
                        for exception in spec.exceptions {
                            if let crate::api::Exception::Binds { api: bound_api, name: bound, kind } = exception
                                && *bound_api == self.g.apis[api].folder
                                && bound == name
                                && let Some(kind_key) = self.g.interface_api.keys().find(|key| key.1 == *kind)
                                && let Some(&index) = self.g.kind_of.get(kind_key)
                            {
                                made.push(index);
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        made
    }

    /// The interfaces an object of `kind` answers by QueryInterface: its own chain with every base, and its faces'.
    fn answered(&self, plan: &Plan, kind: usize) -> BTreeSet<usize> {
        let g = self.g;
        let k = &g.kinds[kind];
        let mut keys: BTreeSet<Key> = k.ancestors.clone();
        for face in g.apis[k.api].faces_of(&k.root.1) {
            if let Some(face_key) = g.interface_api.keys().find(|key| key.1 == face) {
                keys.extend(g.bases_of(face_key));
            }
        }
        keys.iter().filter_map(|key| plan.index.get(key).copied()).collect()
    }

    /// From the exports, what the caller can come to hold: every interface of every kind made, and what the entries of
    /// those interfaces make in turn, until nothing more is made.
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

    /// The exports of `api` the serving glue writes, as write_direct selects them.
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

/// A call of an entry that refuses its method: arguments of the right types and any values where it reads and writes
/// nothing, an out-buffer of exactly the size it writes where it writes (null now and then), its answer checked and
/// what it wrote checked to be COM's null or zeros.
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
            "float" | "double" => format!("({c})pick_float(s)"),
            _ if c.ends_with('*') => format!("({c})pick_object(s, 1)"),
            _ => format!("({c})pick_value(s)"),
        });
    }
    let returned = refusal.returned.as_str();
    let ret = c_type(returned);
    if ret.is_empty() {
        return Err(format!("a refused entry's return of C type {returned} the C caller has no form for"));
    }
    let _ = writeln!(text, "        typedef {ret} (*F)({});", c_types.join(", "));
    let _ = writeln!(text, "        F f = (F)({function});\n        if (!f) {{ fprintf(stderr, \"C CALLER: a null entry\\n\"); abort(); }}");
    if status {
        let _ = writeln!(text, "        if (f({}) != (int32_t)0x80004001u) s->counted[REFUSED_WRONG]++;", args.join(", "));
    } else if ret == "void" {
        let _ = writeln!(text, "        f({});", args.join(", "));
    } else {
        let _ = writeln!(text, "        (void)f({});", args.join(", "));
    }
    text.push_str(&checks);
    let _ = writeln!(text, "        s->counted[REFUSED]++;");
    Ok(text)
}

/// Writes the C caller crate beside Direct3D 11's direct crate: caller.c, build.rs, lib.rs, the manifest and the test.
pub(in crate::emit) fn write_c_caller(writer: &Writer<'_, '_>, crates: &Path) -> Result<String, String> {
    let g = writer.g;
    let Some(d3d11) = g.apis.iter().position(|api| api.folder == "direct3d-11") else { return Ok(String::new()) };
    let interfaces: Vec<Key> = g.interface_api.keys().filter(|key| g.read.interfaces.contains_key(*key)).cloned().collect();
    let index: BTreeMap<Key, usize> = interfaces.iter().enumerate().map(|(at, key)| (key.clone(), at)).collect();
    let plan = Plan { interfaces, index };
    let Caller { c, exports, called, case_names, reach, shaped } = writer.c_caller(&plan)?;
    // The interfaces no object the caller can hold answers must be exactly those src/api.rs names, each with its reason.
    let sliced = g.apis.iter().any(|api| !api.only.is_empty());
    let listed: &[(&str, &str)] = if sliced { crate::api::UNREACHABLE_IN_SLICE } else { crate::api::UNREACHABLE_IN_WHOLE };
    let listed_names: BTreeSet<String> = listed.iter().map(|(name, _)| (*name).to_string()).collect();
    if listed_names != reach.unreachable_interfaces {
        return Err(format!(
            "C CALLER REACH: the interfaces no object the caller can hold answers are {:?}; src/api.rs lists {:?}",
            reach.unreachable_interfaces, listed_names
        ));
    }
    let unreachable: Vec<(String, &str)> = case_names
        .iter()
        .zip(&reach.reachable)
        .filter(|(_, reachable)| !**reachable)
        .map(|(name, _)| {
            let interface = name.split("::").next().unwrap_or_default();
            (name.clone(), listed.iter().find(|(listed, _)| *listed == interface).map_or("", |(_, why)| *why))
        })
        .collect();
    let folder = crates.join(g.apis[d3d11].folder).join("implementation").join("direct").join("c-caller");
    std::fs::create_dir_all(folder.join("tests")).map_err(|error| format!("{}: {error}", folder.display()))?;
    std::fs::write(folder.join("caller.c"), c).map_err(|error| error.to_string())?;
    std::fs::write(folder.join("build.rs"), include_str!("../harness/c-caller/build.rs")).map_err(|error| error.to_string())?;
    std::fs::write(folder.join("tests").join("c_caller.rs"), include_str!("../harness/c-caller/c_caller.rs")).map_err(|error| error.to_string())?;
    // lib.rs: the one entry into C, and the exports of the hostile implementation in C's order.
    let mut lib = String::new();
    let _ = writeln!(lib, "//! {HEADER}\n//!\n//! The hostile C caller (src/glue_c_caller.rs): caller.c calls every entry of every table and every export with raw");
    let _ = writeln!(lib, "//! pointers and counts of its own choosing; `run` hands it the exports and returns what it counted.\n");
    let mut uses: Vec<String> = Vec::new();
    for (api, spec) in g.apis.iter().enumerate() {
        if exports.iter().any(|(a, _)| *a == api) {
            uses.push(format!("use {}_direct as {};", package(spec).replace('-', "_"), direct_alias(spec.folder)));
        }
    }
    uses.push(format!("use {}_hostile::HostileLibrary;", package(g.apis[d3d11]).replace('-', "_")));
    // The hostile crates whose implementations a shaped case may reach: its interface's API's, and that of every API with
    // kinds of object (an object of one API may answer another's interface, as its face).
    let mut shaped_apis: Vec<usize> = shaped.iter().map(|(_, _, api)| *api).chain(g.kinds.iter().map(|kind| kind.api)).collect();
    shaped_apis.sort_unstable();
    shaped_apis.dedup();
    for api in &shaped_apis {
        uses.push(format!("use {}_hostile as {};", package(g.apis[*api]).replace('-', "_"), hostile_alias(g.apis[*api].folder)));
    }
    uses.push("use std::collections::BTreeSet;\nuse std::sync::{Mutex, PoisonError};".to_string());
    let _ = writeln!(lib, "{}\n", uses.join("\n"));
    let names: Vec<String> = COUNTED.iter().map(|name| format!("\"{name}\"")).collect();
    let _ = writeln!(lib, "/// What one run counts, in the order the C writes them.\npub const COUNTED: [&str; {}] = [{}];\n", COUNTED.len(), names.join(", "));
    let _ = writeln!(lib, "/// How many exports the C takes.\npub const EXPORTS: usize = {};\n", exports.len());
    let _ = writeln!(lib, "/// How many table entries and exports the C calls.\npub const CALLED: usize = {called};\n");
    let quoted = |names: &mut dyn Iterator<Item = String>| names.map(|name| format!("    \"{name}\",")).collect::<Vec<_>>().join("\n");
    let _ = writeln!(lib, "/// Each case of the C, by its place: the table entry it calls, as `Interface::Method`.\npub const CASES: [&str; {}] = [\n{}\n];\n", case_names.len(), quoted(&mut case_names.iter().cloned()));
    let _ = writeln!(lib, "/// Each export the C calls, by its place after the cases.\npub const EXPORT_NAMES: [&str; {}] = [\n{}\n];\n", exports.len(), quoted(&mut exports.iter().map(|(_, name)| name.clone())));
    let unreachable_rows: Vec<String> = unreachable.iter().map(|(name, why)| format!("    (\"{name}\", \"{why}\"),")).collect();
    let _ = writeln!(
        lib,
        "/// The cases no object the caller can hold answers, by name, each with why (src/api.rs): never reached, whatever the\n/// run. Every other case and export must be reached.\npub const UNREACHABLE: [(&str, &str); {}] = [\n{}\n];\n",
        unreachable.len(),
        unreachable_rows.join("\n")
    );
    let _ = writeln!(lib, "/// What one run counted, and how many times it called each case (then each export) on its own object.\npub struct Counted {{\n    /// In the order of `COUNTED`.\n    pub counts: [u64; {}],\n    /// In the order of `CASES`, then `EXPORT_NAMES`.\n    pub reached: Vec<u64>,\n}}\n", COUNTED.len());
    let _ = writeln!(lib, "#[expect(unsafe_code, reason = \"the hostile C caller's one entry, which build.rs compiles\")]\nunsafe extern \"C\" {{\n    fn hostile_c_run(seed: u64, calls: u64, threads: u32, exports: *const usize, count: usize, report: *mut u64, reached: *mut u64, reached_count: usize) -> i32;\n}}\n");
    let _ = writeln!(lib, "/// The hostile implementation served as the libraries' exports, each as the address C calls, in C's order.\npub fn hostile_exports() -> Vec<usize> {{");
    let mut served: Vec<usize> = exports.iter().map(|(api, _)| *api).collect();
    served.dedup();
    for api in &served {
        let _ = writeln!(lib, "    let library_{api} = {}::exports(HostileLibrary);", direct_alias(g.apis[*api].folder));
    }
    let fields: Vec<String> = exports.iter().map(|(api, name)| format!("library_{api}.{name} as usize")).collect();
    let _ = writeln!(lib, "    vec![{}]\n}}\n", fields.join(", "));
    let _ = writeln!(lib, "/// Runs `calls` calls on each of `threads` threads of C, from `seed`, over `exports` (C's order); returns what C counted,\n/// or none when C refused the arguments.\npub fn run(seed: u64, calls: u64, threads: u32, exports: &[usize]) -> Option<Counted> {{");
    let _ = writeln!(lib, "    if exports.len() != EXPORTS {{\n        return None;\n    }}\n    let mut counts = [0_u64; {}];\n    let mut reached = vec![0_u64; CASES.len() + EXPORT_NAMES.len()];", COUNTED.len());
    let _ = writeln!(lib, "    #[expect(unsafe_code, reason = \"the hostile C caller's entry, given our own serving glue's exports and room for its counts\")]\n    // SAFETY: `hostile_c_run` reads `count` words at `exports`, each the address of an export of the serving glue in the\n    // order caller.c's EXPORTS names them (`hostile_exports`), writes COUNTED's length of words at `report`, and writes\n    // `reached_count` words at `reached`, which it first checks to be its cases and exports.");
    let _ = writeln!(lib, "    let status = unsafe {{ hostile_c_run(seed, calls, threads, exports.as_ptr(), exports.len(), counts.as_mut_ptr(), reached.as_mut_ptr(), reached.len()) }};\n    (status == 0).then_some(Counted {{ counts, reached }})\n}}");
    // The shapes pass: C tells `note` the shape each call's implementation must have received.
    let _ = writeln!(lib, "\n/// What the shapes pass found: calls C made, cases it skipped (no object held as their interface or as one they\n/// require), calls whose shape was checked, calls that did not reach the implementation, shapes not as passed, and each\n/// shape received as passed, as `place input.len=..`.\n#[derive(Default)]\npub struct Shapes {{\n    /// Calls C made.\n    pub called: u64,\n    /// Cases C skipped.\n    pub skipped: u64,\n    /// Calls whose shape was checked.\n    pub checked: u64,\n    /// Calls that did not reach the implementation.\n    pub unreached: u64,\n    /// Shapes not as passed.\n    pub wrong: Vec<String>,\n    /// Each shape received as passed.\n    pub seen: BTreeSet<String>,\n}}\n");
    let _ = writeln!(lib, "static SHAPES: Mutex<Shapes> = Mutex::new(Shapes {{ called: 0, skipped: 0, checked: 0, unreached: 0, wrong: Vec::new(), seen: BTreeSet::new() }});\n");
    let places: Vec<String> = shaped.iter().map(|(_, place, _)| format!("    \"{place}\",")).collect();
    let _ = writeln!(lib, "/// The place of each case the shapes pass calls (those taking a list the glue counts or optional bytes).\npub const SHAPED_PLACES: [&str; {}] = [\n{}\n];\n", shaped.len(), places.join("\n"));
    let _ = writeln!(lib, "/// A shaped case's place.\nfn place_of(which: u64) -> Option<&'static str> {{\n    match which {{");
    for (case, place, _) in &shaped {
        let _ = writeln!(lib, "        {case} => Some(\"{place}\"),");
    }
    let _ = writeln!(lib, "        _ => None,\n    }}\n}}\n");
    let reached: Vec<String> = shaped_apis.iter().map(|api| format!("        ({alias}::reached(place), {alias}::last_received(place)),", alias = hostile_alias(g.apis[*api].folder))).collect();
    let _ = writeln!(lib, "/// Each hostile implementation's calls of `place` that reached it, and what the last of them received.\nfn reached_by_each(place: &str) -> [(u64, Option<String>); {}] {{\n    [\n{}\n    ]\n}}\n", shaped_apis.len(), reached.join("\n"));
    let _ = writeln!(lib, "/// Each hostile implementation's calls of the place of the shaped call under way that had reached it before the call.\nstatic BEFORE: Mutex<Vec<u64>> = Mutex::new(Vec::new());\n");
    let _ = writeln!(lib, "/// C's note of one shaped call: with no shape (before the call), how many calls of the case's place reached the\n/// implementations; with the shape C passed (`length` bytes at `shown`, after the call), checked against what each\n/// implementation the call reached received (`before` is what the note before it answered).\nextern \"C\" fn note(which: u64, before: u64, shown: *const u8, length: usize) -> u64 {{\n    let Some(place) = place_of(which) else {{ return 0 }};\n    let now = reached_by_each(place);\n    let total: u64 = now.iter().map(|(reached, _)| reached).sum();\n    if shown.is_null() {{\n        *BEFORE.lock().unwrap_or_else(PoisonError::into_inner) = now.iter().map(|(reached, _)| *reached).collect();\n        return total;\n    }}");
    let _ = writeln!(lib, "    #[expect(unsafe_code, reason = \"the hostile C caller's shape of a call, written in its own buffer\")]\n    // SAFETY: caller.c's shape cases pass their own buffer `shown` with the `length` bytes of it they wrote (less than\n    // SHAPE_TEXT), alive for the call.\n    let shown = unsafe {{ core::slice::from_raw_parts(shown, length) }};\n    let shown = String::from_utf8_lossy(shown).into_owned();\n    let earlier = core::mem::take(&mut *BEFORE.lock().unwrap_or_else(PoisonError::into_inner));\n    let mut shapes = SHAPES.lock().unwrap_or_else(PoisonError::into_inner);");
    let _ = writeln!(lib, "    let reaching: Vec<&Option<String>> = now.iter().zip(&earlier).filter(|((reached, _), was)| reached > was).map(|((_, received), _)| received).collect();\n    if total <= before || reaching.is_empty() {{\n        shapes.unreached += 1;\n        return 0;\n    }}\n    shapes.checked += 1;\n    for received in reaching {{\n        if received.as_deref() == Some(shown.as_str()) {{\n            shapes.seen.extend(shown.split(' ').map(|piece| format!(\"{{place}} {{piece}}\")));\n        }} else {{\n            shapes.wrong.push(format!(\"{{place}}: received {{received:?}}, passed {{shown}}\"));\n        }}\n    }}\n    0\n}}\n");
    let _ = writeln!(lib, "#[expect(unsafe_code, reason = \"the hostile C caller's shapes pass, which build.rs compiles\")]\nunsafe extern \"C\" {{\n    fn hostile_c_shapes(seed: u64, exports: *const usize, count: usize, note: extern \"C\" fn(u64, u64, *const u8, usize) -> u64, report: *mut u64) -> i32;\n}}\n");
    let _ = writeln!(lib, "/// Runs the shapes pass from `seed` over `exports` (C's order); returns what it found, or none when C refused the\n/// arguments.\npub fn shapes(seed: u64, exports: &[usize]) -> Option<Shapes> {{\n    if exports.len() != EXPORTS {{\n        return None;\n    }}\n    *SHAPES.lock().unwrap_or_else(PoisonError::into_inner) = Shapes::default();\n    let mut report = [0_u64; 2];");
    let _ = writeln!(lib, "    #[expect(unsafe_code, reason = \"the hostile C caller's shapes pass, given our own serving glue's exports, our note and room for its counts\")]\n    // SAFETY: `hostile_c_shapes` reads `count` words at `exports`, each the address of an export of the serving glue in the\n    // order caller.c's EXPORTS names them, calls `note` as its type says, and writes two words at `report`.\n    let status = unsafe {{ hostile_c_shapes(seed, exports.as_ptr(), exports.len(), note, report.as_mut_ptr()) }};");
    let _ = writeln!(lib, "    let mut found = core::mem::take(&mut *SHAPES.lock().unwrap_or_else(PoisonError::into_inner));\n    found.called = report[0];\n    found.skipped = report[1];\n    (status == 0).then_some(found)\n}}");
    std::fs::write(folder.join("lib.rs"), lib).map_err(|error| error.to_string())?;
    let mut manifest = format!(
        "[package]\nname = \"{}-direct-c-caller\"\ndescription = \"The generated hostile C caller over every table of the serving glue, for tests only.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"lib.rs\"\n\n[dependencies]\n",
        package(g.apis[d3d11])
    );
    for (api, spec) in g.apis.iter().enumerate() {
        if served.contains(&api) {
            let _ = writeln!(manifest, "{}-direct = {{ path = \"../../../../{}/implementation/direct\" }}", package(spec), spec.folder);
        }
    }
    let _ = writeln!(manifest, "{}-hostile = {{ path = \"../../hostile\" }}", package(g.apis[d3d11]));
    for api in shaped_apis.iter().filter(|&&api| api != d3d11) {
        let _ = writeln!(manifest, "{}-hostile = {{ path = \"../../../../{}/implementation/hostile\" }}", package(g.apis[*api]), g.apis[*api].folder);
    }
    let _ = writeln!(manifest, "\n[dev-dependencies]\n{}-hostile = {{ path = \"../../hostile\" }}\n{} = {{ path = \"../../..\" }}", package(g.apis[d3d11]), package(g.apis[d3d11]));
    for spec in g.apis.iter() {
        if spec.folder != "direct3d-11" {
            let _ = writeln!(manifest, "{} = {{ path = \"../../../../{}\" }}", package(spec), spec.folder);
        }
    }
    manifest.push_str("\n[build-dependencies]\ncc = \"1\"\n\n# Test scaffolding that calls C: it denies unsafe code and marks each use.\n[lints.rust]\nunsafe_code = \"deny\"\nunsafe_op_in_unsafe_fn = \"deny\"\n\n[lints.clippy]\ntype_complexity = \"allow\"\n");
    std::fs::write(folder.join("Cargo.toml"), manifest).map_err(|error| error.to_string())?;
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

/// The C caller's fixed part: its random numbers, pools of objects, and the helpers each call uses.
const C_PRELUDE: &str = r#"#include <pthread.h>
#include <stdatomic.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>

enum { CALLS, SWEPT, SKIPPED, SUCCEEDED, FAILED, ADOPTED, RELEASED, STALE_THIS, WRONG_THIS, NULL_THIS, GARBAGE_THIS, BIG_COUNTS, PAST_LIMIT, NULL_POINTERS, EXPORTS_CALLED, QUERY_INTERFACES, QUERY_LEFT_POINTER, REFUSED, REFUSED_WRONG, COUNTED };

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
};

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
    static const uint64_t EDGES[] = {0, 1, 2, 3, 4, 7, 8, 16, 0x7f, 0x80, 0xff, 0x100, 0xffff, 0x10000, 0x7fffffff, 0x80000000u, 0xffffffffu, 0x100000000ull, 0x7fffffffffffffffull, 0xffffffffffffffffull};
    switch (below(s, 4)) {
    case 0: return EDGES[below(s, sizeof EDGES / sizeof EDGES[0])];
    case 1: return below(s, 16);
    case 2: return below(s, 1024);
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

/* A count of C's choosing: mostly small, sometimes at the glue's limit, past it, or all ones. */
static uint64_t pick_count(State *s) {
    uint64_t roll = below(s, 1024);
    if (roll == 0) { s->counted[BIG_COUNTS]++; return MOST; }
    if (roll <= 8) { s->counted[PAST_LIMIT]++; return MOST + 1 + below(s, 1000); }
    if (roll <= 16) { s->counted[PAST_LIMIT]++; return 0xffffffffu; }
    if (roll < 64) return 0;
    if (roll < 256) return below(s, 300);
    return below(s, 9);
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

/* `count` elements of `size` bytes at exactly that size, or one element's memory past the glue's limit (which the glue
   must refuse before reading), or null now and then. */
static uint8_t *elements(State *s, uint64_t count, uint64_t size) {
    if (below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t length = (count > MOST ? 1 : count) * size;
    uint8_t *bytes = malloc(length ? length : 1);
    if (bytes) fill(s, bytes, length);
    return bytes;
}

/* Bytes the callee writes: exactly `count` of them, or null now and then and past a mebibyte. */
static uint8_t *out_bytes(State *s, uint64_t count) {
    if (count > (1u << 20) || below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(count ? count : 1);
    if (bytes) memset(bytes, 0xa5, count);
    return bytes;
}

/* Elements the callee writes: exactly `count` of them, or one element's memory past the glue's limit (which the glue
   must refuse before writing), or null now and then. */
static uint8_t *out_elements(State *s, uint64_t count, uint64_t size) {
    if (below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t length = (count > MOST ? 1 : count) * size;
    uint8_t *bytes = malloc(length ? length : 1);
    if (bytes) memset(bytes, 0xa5, length);
    return bytes;
}

/* A count by pointer: the room `count` (cut to 32 bits), or null now and then. */
static uint32_t *count_cell(State *s, uint64_t count) {
    if (below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint32_t *cell = malloc(sizeof(uint32_t));
    if (cell) *cell = (uint32_t)count;
    return cell;
}

static uint8_t *out_bytes_fixed(State *s, uint64_t size) {
    if (below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(size);
    if (bytes) memset(bytes, 0xa5, size);
    return bytes;
}

/* A structure in: zeros, words of small values (which a description's ranges let through now and then), or random. */
static uint8_t *maybe_bytes(State *s, uint64_t size) {
    if (below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(size);
    if (bytes) {
        switch (below(s, 4)) {
        case 0: memset(bytes, 0, size); break;
        case 1:
            for (uint64_t at = 0; at < size; at += 4) {
                uint32_t word = (uint32_t)(below(s, 3) ? 1 + below(s, 4) : below(s, 64));
                memcpy(bytes + at, &word, size - at < 4 ? size - at : 4);
            }
            break;
        default: fill(s, bytes, size); break;
        }
    }
    return bytes;
}

/* A text of `unit`-byte units ending at a zero unit, of a length of C's choosing (some long), or null now and then. */
static uint8_t *pick_text(State *s, uint64_t unit) {
    if (below(s, 16) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint64_t units = below(s, 8) == 0 ? below(s, 70000) : below(s, 40);
    uint8_t *bytes = malloc((units + 1) * unit);
    if (!bytes) return NULL;
    for (uint64_t at = 0; at < units * unit; at++) bytes[at] = (uint8_t)(1 + below(s, 255));
    memset(bytes + units * unit, 0, unit);
    return bytes;
}

static uint8_t *pick_riid(State *s, int *interface) {
    if (s->forced_riid >= 0) {
        uint8_t *forced = malloc(16);
        if (forced) { memcpy(forced, IIDS[s->forced_riid], 16); *interface = s->forced_riid; }
        return forced;
    }
    if (below(s, 32) == 0) { s->counted[NULL_POINTERS]++; return NULL; }
    uint8_t *bytes = malloc(16);
    if (!bytes) return NULL;
    if (below(s, 8) == 0) { fill(s, bytes, 16); return bytes; }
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
    switch (below(s, 16)) {
    case 0: s->counted[NULL_POINTERS]++; return NULL;
    case 1: { void *stale = s->stale[below(s, STALE)]; if (stale) return stale; break; }
    case 2: if (any_address) return (void *)(uintptr_t)((next(s) & 0x00007ffffffffff8ull) | 0x1000); break;
    case 3: return &FOREIGN;
    default: break;
    }
    return any_held(s);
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

/* The shapes pass: what Rust is told of each call (hostile_c_shapes). */
typedef uint64_t (*ShapeNote)(uint64_t which, uint64_t before, const char *shown, size_t length);
#define SHAPE_TEXT 1024

/* The first object held as interface `want` or as one derived from it, or null. */
static void *held_is(State *s, int want) {
    if (want < 0) return NULL;
    for (int at = 0; at < INTERFACES; at++) if (s->count[at] && is_a(at, want)) return s->held[at][0];
    return NULL;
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

/// The shapes pass's entry: on one thread, objects made as a run makes them, then every shaped case called with counts
/// 0, 1 and 2, arrays given and null, each call's shape told to Rust.
const C_SHAPES_ENTRY: &str = r#"
/* The shapes pass, on one thread: a run's start (`start`) makes objects; then each case of SHAPED is called on the
   first object held as its interface with every count 0, 1 and 2, its arrays given and, where the header lets them be,
   null. `note` (Rust's) is asked before each call how many calls of its place reached the implementation and told after
   it the shape the implementation must have received. `report` gets the calls made and the cases skipped (no object
   held as its interface, or as an object it requires). */
int hostile_c_shapes(uint64_t seed, const uintptr_t *exports, size_t count, ShapeNote note, uint64_t *report) {
    if (count != EXPORTS || !note || !report) return 1;
    State *s = calloc(1, sizeof(State));
    if (!s) return 2;
    s->rng = seed;
    s->forced_riid = -1;
    start(s, exports);
    s->counted[SKIPPED] = 0;
    uint64_t called = 0;
    for (uint64_t at = 0; at < SHAPED_COUNT; at++) {
        uint64_t which = SHAPED[at];
        void *right = held_is(s, CASE_INTERFACE[which]);
        if (!right) { s->counted[SKIPPED]++; continue; }
        for (uint64_t n = 0; n <= 2; n++) {
            for (int nulls = 0; nulls <= 1; nulls++) {
                shape_slot(s, which, right, n, nulls, note);
                called++;
            }
        }
    }
    report[0] = called;
    report[1] = s->counted[SKIPPED];
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    free(s);
    return 0;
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

static void sweep(State *s, const uintptr_t *exports) {
    s->exact = 1;
    int quiet = 0;
    for (int pass = 0; pass < SWEEPS && quiet < 2; pass++) {
        int before = interfaces_held(s);
        query_every_interface(s);
        for (uint64_t which = 0; which < EXPORTS; which++) {
            if (!EXPORT_RIID[which]) continue;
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
    s->exact = 0;
}

typedef struct Job { uint64_t seed, calls; const uintptr_t *exports; State *state; } Job;

/* Whether the run holds an object as each interface an export hands one out as. */
static int export_gives_held(State *s) {
    for (int at = 0; at < EXPORT_GIVES_COUNT; at++) if (!s->count[EXPORT_GIVES[at]]) return 0;
    return 1;
}

/* The start of a run: the exports first, until an object is held as every interface an export hands one out as (the
   sweeps reach only the cases of what is held, and an export that makes an object from a description of random bytes
   may take many calls to make one); then the sweeps. */
static void start(State *s, const uintptr_t *exports) {
    for (int tries = 0; tries < 4096; tries++) {
        call_export(s, exports, below(s, EXPORTS ? EXPORTS : 1));
        s->counted[EXPORTS_CALLED]++;
        if (any_held(s) && export_gives_held(s) && tries > 64) break;
    }
    sweep(s, exports);
}

static void *run_thread(void *argument) {
    Job *job = argument;
    State *s = job->state;
    s->rng = job->seed;
    s->forced_riid = -1;
    start(s, job->exports);
    for (uint64_t at = 0; at < job->calls; at++) {
        s->counted[CALLS]++;
        uint64_t roll = below(s, 256);
        if (roll == 0 && EXPORTS) { call_export(s, job->exports, below(s, EXPORTS)); s->counted[EXPORTS_CALLED]++; }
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
    for (int at = 0; at < INTERFACES; at++) while (s->count[at]) release(s, s->held[at][--s->count[at]]);
    return NULL;
}

int hostile_c_run(uint64_t seed, uint64_t calls, uint32_t threads, const uintptr_t *exports, size_t count, uint64_t *report, uint64_t *reached, size_t reached_count) {
    if (count != EXPORTS || reached_count != CASES + EXPORTS || threads == 0 || threads > 64) return 1;
    pthread_t ids[64];
    Job jobs[64];
    State *states = calloc(threads, sizeof(State));
    if (!states) return 2;
    for (uint32_t at = 0; at < threads; at++) {
        jobs[at] = (Job){seed * 0x9e3779b97f4a7c15ull + at + 1, calls, exports, &states[at]};
        if (pthread_create(&ids[at], NULL, run_thread, &jobs[at]) != 0) { free(states); return 3; }
    }
    for (uint32_t at = 0; at < threads; at++) pthread_join(ids[at], NULL);
    for (int counted = 0; counted < COUNTED; counted++) {
        report[counted] = 0;
        for (uint32_t at = 0; at < threads; at++) report[counted] += states[at].counted[counted];
    }
    for (size_t which = 0; which < reached_count; which++) {
        reached[which] = 0;
        for (uint32_t at = 0; at < threads; at++) reached[which] += states[at].reached[which];
    }
    free(states);
    return 0;
}
"#;
