//! The calling glue: the C side's objects, each held by one counted reference, as an implementation of the traits.
//!
//! Checked first, one call out per block, and an answer adopted only after a success.

use std::collections::BTreeSet;
use std::fmt::Write as _;

use super::write::Head;
use super::{BYTES, GLUED, Glued, MOST_ELEMENTS, Part, VALUE, Writer, direct_alias, snake};
use crate::api::{Exception, Hold};
use crate::emit::{At, HEADER, HELD_BYTES_TYPE, Key, alias};
use crate::metadata::{COM_OUT_POINTER, Method};

/// Marks, in a call's arguments, an array the system is asked for twice (how many, then that many), until the two calls are written.
///
/// Null in the first, the room in the second.
const ASKED_ARRAY: &str = "@ASKED@";

/// How this glue implements a trait.
const HEAD: Head = Head { implemented: "impl<A: System>", generic: "A", api: "A" };

impl Writer<'_, '_> {
    fn system_path(&self, kind: usize, api_type: &str) -> String {
        format!("{}::<{api_type}>", self.system_type(kind, self.current.get()))
    }

    /// Returns the descriptor line's device kind and heap kind, when this API's crate holds the line (src/api.rs `Exception::Descriptors`).
    pub(super) fn descriptor_kinds(&self, api: usize) -> Option<(usize, usize)> {
        let Some(Exception::Descriptors { heap, device, .. }) = self.g.descriptors_line() else { return None };
        if self.g.descriptor_api() != Some(api) {
            return None;
        }
        Some((self.g.kind_named(device)?, self.g.kind_named(heap)?))
    }

    /// Returns the expression of the system's object for `held`, an object argument.
    ///
    /// It is a reference to the calling glue's object, or the trait's `<Interface>Ref` of several kinds (`enum_path`).
    /// For kinds the device line judges by their device, `fail` comes first unless the device that made it is the
    /// call's (heaps.rs `same_owner`).
    fn owned_raw(&self, kinds: &[usize], enum_path: Option<&str>, place: &str, fail: &str) -> String {
        let owner = |object: &str| {
            if self.judged_argument(kinds) {
                format!("if !crate::heaps::same_owner({object}.device.as_ref().map(|device| device.raw()), {}) {{ {fail} }} ", self.call_device(place))
            } else {
                String::new()
            }
        };
        match enum_path {
            Some(path) => {
                let raw = |owner: String| if owner.is_empty() { "object.raw()".to_string() } else { format!("{{ {owner}object.raw() }}") };
                let variants: Vec<String> = self.g.kinds_deriving(&self.enum_interface(path)).iter().map(|&k| format!("{path}::{}(object) => {}", self.g.kinds[k].name, raw(owner("object")))).collect();
                format!("match held {{ {} }}", variants.join(NAME_LIST_SEPARATOR))
            }
            None if self.judged_argument(kinds) => format!("{{ {}held.raw() }}", owner("held")),
            None => "held.raw()".to_string(),
        }
    }

    /// Returns whether an object argument of `kinds` passes only to a call of its own device.
    ///
    /// Every one of them a kind the device line judges (none for no kinds).
    fn judged_argument(&self, kinds: &[usize]) -> bool {
        super::all_judged(kinds, &self.descriptor_device_kinds(self.current.get()))
    }

    /// Returns the device a call of the calling glue is of, as a `Raw` of an `Option` (the descriptor line).
    ///
    /// The object itself for a method of the device, else the device that made the object, if any.
    fn call_device(&self, place: &str) -> String {
        if self.of_descriptor_device(place) { "Some(self.object.raw())".to_string() } else { "self.device.as_ref().map(|device| device.raw())".to_string() }
    }

    /// Returns the calling glue's field of the table entry of the Mapped line's Unmap, for the Map at `place`.
    fn mapped_until_slot(&self, place: &str) -> Option<String> {
        let Some(Exception::Mapped { until, .. }) = self.g.mapped_line_of(place) else { return None };
        self.entry_named(until)
    }

    /// Returns the name of the entry of the method at `place` in its interface's table.
    fn entry_named(&self, place: &str) -> Option<String> {
        let (interface, method) = place.split_once(PATH_SEPARATOR)?;
        Some(format!("{}_{}", snake(self.g.trait_named(interface)?), snake(method)))
    }

    /// Returns the kinds of the GPU address line in this API, when its crate holds the line (src/api.rs `Exception::Addresses`).
    ///
    /// The descriptor line's device kind, whose rule of owners it shares, and the resource kind.
    pub(super) fn address_kinds(&self, api: usize) -> Option<(usize, usize)> {
        let Some(Exception::Addresses { resource, .. }) = self.g.addresses_line() else { return None };
        if self.g.address_api() != Some(api) {
            return None;
        }
        let (device_kind, _) = self.descriptor_kinds(api)?;
        Some((device_kind, self.g.kind_named(resource)?))
    }

    /// Returns an expression converting the structure `value`, as the trait holds it, to its C form (`<u64>`).
    ///
    /// Each GPU address is the system's of a buffer the calling glue recorded, of the call's device `device`, the bytes
    /// read within its width; an address a field leaves unused is passed as zero.
    ///
    /// None when any is refused.
    fn addresses_converted(&self, coded: &super::Coded, value: &str, device: &str) -> String {
        let system = |address: &str, need: &str| format!("crate::buffers::system_buffer_address({address}.resource.buffer.as_deref(), {address}.resource.device.as_ref().map(|device| device.raw()), {device}, {address}.offset, {need})");
        let each: Vec<String> = coded
            .addresses
            .iter()
            .map(|(field, need, unused_when, _, wide)| {
                let need = Self::need_of(*need, value, *wide);
                match unused_when {
                    Some(unused) => format!("if {value}.{unused} == 0 {{ Some(0) }} else {{ {value}.{field}.as_ref().and_then(|address| {}) }}", system("address", &need)),
                    None => system(&format!("{value}.{field}"), &need),
                }
            })
            .collect();
        let fields: Vec<String> = coded
            .fields
            .iter()
            .map(|field| match coded.addresses.iter().position(|(name, ..)| name == field) {
                Some(at) => format!("{field}: a{at}"),
                None => format!("{field}: {value}.{field}"),
            })
            .collect();
        let built = format!("{} {{ {} }}", coded.path.replace(GENERIC_OPEN, "::<"), fields.join(NAME_LIST_SEPARATOR));
        if let [one] = each.as_slice() {
            return format!("({one}).map(|a0| {built})");
        }
        let bound: Vec<String> = (0..each.len()).map(|at| format!("Some(a{at})")).collect();
        format!("match ({},) {{ ({},) => Some({built}), _ => None }}", each.join(NAME_LIST_SEPARATOR), bound.join(NAME_LIST_SEPARATOR))
    }

    /// Writes how the calling glue writes each field of `name` that points at memory of its own or is an object.
    ///
    /// The structure is encoded into `{name}_bytes` (src/glue.rs `Indirect`). Each field points at a copy of the glue's
    /// own, its count the copy's length, none past the glue's limit (`most_of`, the serving glue's own). An object is
    /// the system's, of the call's device where the descriptor line judges its kind by its device (heaps.rs
    /// `same_owner`); else `fail`.
    fn indirect_written(&self, body: &mut String, coded: &super::Coded, name: &str, place: &str, fail: &str) {
        let judged = self.descriptor_device_kinds(self.current.get());
        for (index, item) in coded.indirect.iter().enumerate() {
            let at_name = format!("{name}_{index}");
            let (label, rust) = (&item.label, &item.rust);
            let offsets = format!("POINTED_{}[{index}]", coded.ident.to_ascii_uppercase());
            let at = format!("{offsets}.0");
            let _ = writeln!(body, "        // `{label}`.");
            // Its count, the copy's length, within the glue's limit and the C count's type; else `fail`.
            if let Some((_, _, count_type, _)) = &item.count {
                // The limit (a `usize`) judged on the length, then the length in the count's type.
                let converted = if *count_type == rust_types::USIZE { String::new() } else { format!(".and_then(|count| {count_type}::try_from(count).ok())") };
                let _ = writeln!(body, "        let Some({at_name}_count) = Some({name}.{rust}.len()).filter(|count| *count <= {}){converted} else {{ {fail} }};", super::most_of(&item.what));
            }
            let pointer = match &item.what {
                super::Pointed::Object { kind } => {
                    let owner = if judged.contains(kind) {
                        format!("if !crate::heaps::same_owner(held.device.as_ref().map(|device| device.raw()), {}) {{ {fail} }} ", self.call_device(place))
                    } else {
                        String::new()
                    };
                    let _ = writeln!(body, "        let {at_name}: usize = match {name}.{rust}.as_ref() {{ None => usize::MIN, Some(held) => {{ {owner}held.raw().addr() }} }};");
                    let _ = writeln!(body, "        put_usize(&mut {name}_bytes.0, {at}, {at_name});");
                    continue;
                }
                super::Pointed::Bytes | super::Pointed::Values { .. } => {
                    let _ = writeln!(body, "        let {at_name} = {name}.{rust}.clone();");
                    format!("{at_name}.as_ptr().expose_provenance()")
                }
                super::Pointed::Records { coded: element } => {
                    // Structures copied as C lays them out, into words so that the system reads them aligned.
                    let mirror = &element.mirror;
                    // (Within the glue's limit, checked above: the length cannot overflow.)
                    let _ = writeln!(body, "        let mut {at_name}_bytes = vec![u8::MIN; ({name}.{rust}.len() * size_of::<{mirror}>()).next_multiple_of(size_of::<u64>())];");
                    let _ = writeln!(body, "        for (value, bytes) in {name}.{rust}.iter().zip({at_name}_bytes.as_chunks_mut::<{{ size_of::<{mirror}>() }}>().0.iter_mut()) {{ encode_{}(value, bytes); }}", element.ident);
                    let _ = writeln!(body, "        let {at_name}: Vec<u64> = {at_name}_bytes.as_chunks::<{{ size_of::<u64>() }}>().0.iter().map(|word| u64::from_ne_bytes(*word)).collect();");
                    format!("{at_name}.as_ptr().expose_provenance()")
                }
            };
            let Some((_, _, count_type, _)) = &item.count else { continue };
            let count_at = format!("{offsets}.1");
            // None given is null, as the header's empty array is.
            let _ = writeln!(body, "        put_usize(&mut {name}_bytes.0, {at}, if {name}.{rust}.is_empty() {{ usize::MIN }} else {{ {pointer} }});");
            let _ = writeln!(body, "        put_{count_type}(&mut {name}_bytes.0, {count_at}, {at_name}_count);");
        }
    }

    /// Returns the table of the descriptor line's device kind (its newest interface's).
    fn device_table(&self, device_kind: usize) -> String {
        let k = &self.g.kinds[device_kind];
        format!("{}Table", self.g.trait_names[&k.newest])
    }

    /// Returns the kinds whose objects the device line judges by the device that made them.
    ///
    /// Every kind of the API holding the descriptor line but the device's.
    ///
    /// Each such object is recorded with the device whose method made it, and passes as an argument, a field of a
    /// description or an element of a list only to a call of that device (d3d12.h's objects are each of one device:
    /// "the device that created" it, ID3D12DeviceChild::GetDevice).
    pub(super) fn descriptor_device_kinds(&self, api: usize) -> BTreeSet<usize> {
        let Some((device_kind, _)) = self.descriptor_kinds(api) else { return BTreeSet::new() };
        self.g.kinds_of(api).filter(|kind| *kind != device_kind).collect()
    }

    /// Returns the calling glue's own fields of a kind's object type beyond its object, each with its type.
    ///
    /// The descriptor line's device that made the object (`descriptor_device_kinds`), and a heap's record.
    fn kind_fields(&self, kind: usize) -> Vec<(&'static str, String)> {
        let Some((device_kind, heap_kind)) = self.descriptor_kinds(self.g.kinds[kind].api) else { return Vec::new() };
        let mut fields = Vec::new();
        if self.descriptor_device_kinds(self.g.kinds[kind].api).contains(&kind) {
            fields.push(("device", format!("Option<std::sync::Arc<ForeignObject<{}>>>", self.device_table(device_kind))));
        }
        if kind == heap_kind {
            fields.push(("descriptors", "Option<std::sync::Arc<crate::heaps::HeapRecord>>".to_string()));
        }
        if self.address_kinds(self.g.kinds[kind].api).is_some_and(|(_, resource)| resource == kind) {
            fields.push(("buffer", "Option<std::sync::Arc<crate::buffers::BufferRecord>>".to_string()));
        }
        fields
    }

    /// Returns a kind's own fields as a new object of the calling glue holds them: none recorded yet.
    fn new_fields(&self, kind: usize) -> String {
        self.kind_fields(kind).iter().map(|(field, _)| format!(", {field}: None")).collect()
    }

    /// Returns an export's method on the top-level trait of its API `api`.
    ///
    /// Its name (the API's function prefix stripped, in snake case), its arguments and its result, as the trait states
    /// them.
    pub(super) fn export_signature(&self, function: &Method, api: usize) -> (String, Vec<(String, String)>, String) {
        let stripped = crate::names::strip_first(&function.name, self.g.apis[api].function_prefixes);
        let (inputs, result) = self.trait_signature(function, api, API_ITSELF, &function.name);
        (names::escaped(snake(stripped)), inputs, result)
    }

    /// Returns the trait signature of a method, as the interface writes it, rendered from a direct crate.
    pub(super) fn trait_signature(&self, method: &Method, api: usize, api_type: &str, place: &str) -> (Vec<(String, String)>, String) {
        let rows = self.g.rows.borrow().clone();
        let unmapped = self.g.unmapped.borrow().len();
        let at = At { api, api_type };
        let (inputs, result) = self.g.signature(method, at, place);
        *self.g.rows.borrow_mut() = rows;
        self.g.unmapped.borrow_mut().truncate(unmapped);
        let fix = |text: String| super::super::rewrite_direct_paths(&text, self.g, api);
        (inputs.into_iter().map(|(name, ty)| (name, fix(ty))).collect(), fix(result))
    }

    /// Returns a value of the trait type `ty` that holds nothing, which a refused method with no status answers.
    ///
    /// No list, no object, zeros (a structure decoded from zero bytes); none for a type of which no such value can be
    /// written, which fails the generator rather than write a panic.
    pub(super) fn nothing_of(&self, ty: &str) -> Option<String> {
        rust_types::holding_nothing(ty, &|ty| self.nothing_of_one(ty))
    }

    /// Returns `nothing_of`'s value of a type that is no list, optional value, tuple or fixed array.
    fn nothing_of_one(&self, ty: &str) -> Option<String> {
        if ty == rust_types::BOOL {
            return Some("false".to_string());
        }
        if ty == self.g.outside_guid_path() {
            return Some(DEFAULT_VALUE.to_string());
        }
        if ty.contains(STRUCTURES_MODULE) {
            let record_key = self.g.read.records.keys().find(|k| self.record_path(k) == ty)?.clone();
            // A handle's newtype derives `Default` (zero); a structure is its fields' zeros as literals, or (a union) zero
            // bytes decoded.
            if !matches!(self.g.read.records[&record_key].kind, crate::metadata::RecordKind::Struct | crate::metadata::RecordKind::Union) {
                return Some(DEFAULT_VALUE.to_string());
            }
            if let Some(zero) = self.shapes.borrow().zero(ty) {
                return Some(zero);
            }
            let coded = self.codec_of(&record_key)?;
            return Some(format!("decode_{}(&[u8::MIN; size_of::<{}>()])", coded.ident, coded.mirror));
        }
        if ty.contains(" as ") || ty.starts_with(GENERIC_OPEN) || ty.starts_with(REFERENCE) {
            return None;
        }
        // A primitive, or an enumeration's or handle's newtype, each of which derives `Default` (zero).
        Some(DEFAULT_VALUE.to_string())
    }

    /// Records what the calling glue wrote for a method.
    fn calling_outcome(&self, place: &str, what: String) {
        self.outcomes.borrow_mut().entry(place.to_string()).or_default().calling.insert(what);
    }

    /// Returns one export of another API's library (`other`) on this API's System, which never loads that library.
    ///
    /// Each argument unused, and the refusal its result can hold (`refused_answer`, naming the export where none can be
    /// written).
    fn other_export_text(&self, function: &Method, other: usize) -> String {
        let (rust_name, inputs, result) = self.export_signature(function, other);
        let mut text = String::new();
        let parameters: String = inputs.iter().map(|(n, t)| format!(", {n}: {t}")).collect();
        let returns = if result == UNIT { String::new() } else { format!(" -> {result}") };
        let _ = writeln!(text, "    fn {rust_name}(&self{parameters}){returns} {{");
        for (n, _) in &inputs {
            let _ = writeln!(text, "        let _ = {n};");
        }
        let (answer, _) = self.refused_answer(&result, &function.name);
        let _ = writeln!(text, "        // Another library's export: its own API's System calls it; this one never loads that library.\n        {answer}\n    }}");
        text
    }

    /// Returns what a method of the calling glue answers when it does nothing, and that answer in words.
    ///
    /// The API's refusal (E_NOTIMPL) for a result with a status, nothing for no result, no object for an optional one,
    /// else a value that holds nothing; never a panic (a type of which none can be written fails the generator, naming
    /// `place`).
    fn refused_answer(&self, result: &str, place: &str) -> (String, String) {
        if result.starts_with(RESULT_START) {
            return (super::served::NOT_IMPLEMENTED.to_string(), "E_NOTIMPL".to_string());
        }
        if result == UNIT {
            return (String::new(), "no result (nothing done)".to_string());
        }
        if result.starts_with(OPTION_START) {
            return (NONE_TEXT.to_string(), "no object".to_string());
        }
        let nothing = self.nothing_of(result).unwrap_or_else(|| {
            self.failures.borrow_mut().push(format!("PANIC BODY calling glue {place}: no value that holds nothing of {result}"));
            DEFAULT_VALUE.to_string()
        });
        let words = format!("a value that holds nothing (`{nothing}`)");
        (nothing, words)
    }

    /// Returns one method of the calling glue, called through `object` or through a library's export.
    ///
    /// `object` is an expression of a `ForeignObject` whose table holds `slot`; for an export, `slot` is the export's
    /// field.
    #[allow(clippy::too_many_arguments, reason = "the method's own parts")]
    fn calling_method(&self, method: &Method, glued: Option<&Glued>, rust_name: &str, inputs: &[(String, String)], result: &str, call_target: &str, slot: &str, this: bool, api_type: &str, place: &str, face: Option<(&str, &str)>) -> String {
        let mut text = String::new();
        // Every ask of the caller's values is made through the model of this function, by value (src/trust.rs).
        let model = crate::trust::Model::new(&self.g.asked, format!("calling glue {place}{}", face.map_or(String::new(), |(table, _)| format!(" through {table}"))));
        let parameters: String = inputs.iter().map(|(name, ty)| format!(", {name}: {ty}")).collect();
        let returns = if result == UNIT { String::new() } else { format!(" -> {result}") };
        let _ = writeln!(text, "    fn {rust_name}(&self{parameters}){returns} {{");
        let status = glued.is_some_and(|g| g.status);
        let refused = self.refused_answer(result, place);
        let fail = if result.starts_with(RESULT_START) {
            "return Err(E_INVALIDARG);".to_string()
        } else if result == UNIT {
            "return;".to_string()
        } else {
            format!("return {};", refused.0)
        };
        // Default deny (src/kinds.rs): a part of a kind the system trusts, or memory lent until later, with no row.
        if let Some(crate::emit::kinds::Treatment::Refused(why)) = self.g.treatment(place) {
            for (name, _) in inputs {
                let _ = writeln!(text, "        let _ = {name};");
            }
            let why = why.join("; ").replace(LINE_END, " ");
            let _ = writeln!(text, "        // Refused by its kinds (src/kinds.rs), the system never called: {why}.\n        {}", refused.0);
            text.push_str("    }\n");
            self.calling_outcome(place, format!("refused by its kinds: the system is not called; answers {}", refused.1));
            return text;
        }
        let Some(glued) = glued else {
            for (name, _) in inputs {
                let _ = writeln!(text, "        let _ = {name};");
            }
            let _ = writeln!(text, "        // Refused by its form (the report's NOT GLUED): the system is not called.\n        {}", refused.0);
            text.push_str("    }\n");
            self.calling_outcome(place, format!("refused by its form: the system is not called; answers {}", refused.1));
            return text;
        };
        let mut body = String::new();
        // The pins of the method (src/api.rs, checked by src/undo.rs): what could undo a fact a mark relies on.
        let holds = self.g.holds_of(place);
        let pinned_body = holds.iter().find_map(|hold| match hold {
            Hold::NotCalled { why } => {
                self.calling_outcome(place, format!("pinned never called: the system is not called; answers {}", refused.1));
                Some(format!("        // Pinned (src/api.rs): never called by the calling glue: {why}.\n        {}\n", refused.0))
            }
            Hold::Answers { value, why } => Some({
                self.calling_outcome(place, format!("pinned answered: the system is not called; answers {value}"));
                format!("        // Pinned (src/api.rs): answered, the system never called: {why}.\n        {value}\n")
            }),
            _ => None,
        });
        if let Some(pinned) = pinned_body {
            for (name, _) in inputs {
                let _ = writeln!(text, "        let _ = {name};");
            }
            text.push_str(&pinned);
            text.push_str("    }\n");
            return text;
        }
        // Bytes the trait takes as an `Option`: a slice from here on, and whether one was given.
        for (name, part) in &glued.parts {
            if let Part::ValuesIn { as_option: true, .. } = part {
                let _ = writeln!(body, "        let {name}_given = {name}.is_some();\n        let {name}: &[u8] = {name}.unwrap_or_default();");
            }
        }
        for hold in &holds {
            match hold {
                Hold::Refuses { param, when, why } => {
                    let name = crate::names::value_name(param);
                    let _ = writeln!(body, "        // Pinned (src/api.rs): {why}.");
                    let _ = writeln!(body, "        if {} {{ {fail} }}", when.replace("{}", &name));
                }
                Hold::Clears { param, mask, why } => {
                    let name = crate::names::value_name(param);
                    let _ = writeln!(body, "        // Pinned (src/api.rs): {why}.");
                    let _ = writeln!(body, "        let {name} = {name} & !{mask:#x};");
                }
                Hold::NullOnly { param, why } => {
                    let name = crate::names::value_name(param);
                    let _ = writeln!(body, "        // Pinned (src/api.rs): `{param}` passes only as null: {why}.");
                    let _ = writeln!(body, "        if {name}.0 != 0 {{ {fail} }}");
                }
                _ => {}
            }
        }
        // Each enumeration's judgment on a parameter passed by value (src/kinds.rs): special values cleared or refused,
        // and only declared values passed where so judged.
        for rule in self.g.value_rules(place) {
            let name = crate::names::value_name(&rule.param);
            let newtype = newtype_value(glued, &name);
            body.push_str(&crate::emit::kinds::rule_checks(&rule, &name, newtype, &fail));
        }
        // The caller's bytes (src/trust.rs): each length is asked once, before anything of the call is under way, and
        // that one answer both sizes our buffer and is the count the system is told; the caller's `write` runs last.
        let mut writes_back = String::new();
        for (position, (name, part)) in glued.parts.iter().enumerate() {
            let Part::BytesOut { optional, .. } = part else { continue };
            // The value is the method's parameter at this place in the metadata, whatever the text calls it.
            let value = format!("parameter {position} ({})", method.params.get(position).map_or("", |param| param.name.as_str()));
            // The bytes and the memory writer that writes them, apart.
            if *optional {
                let _ = writeln!(body, "        let ({name}, {name}_writer) = match {name} {{ Some(held) => (Some(held.bytes), Some(held.memory_writer)), None => (None, None) }};");
            } else {
                let _ = writeln!(body, "        let {HELD_BYTES_TYPE} {{ bytes: {name}, memory_writer: {name}_writer }} = {name};");
            }
            let length = model.ask(&value, "caller-bytes", "len", if *optional { format!("{name}.as_ref().map_or(0, |bytes| bytes.len())") } else { format!("{name}.len()") });
            let _ = writeln!(body, "        let Ok({name}_length) = usize::try_from({length}) else {{ {fail} }};");
            let _ = writeln!(body, "        let mut {name}_buffer = Vec::new();\n        if {name}_buffer.try_reserve_exact({name}_length).is_err() {{ {} }}\n        {name}_buffer.resize({name}_length, u8::MIN);", if status { "return Err(E_OUTOFMEMORY);" } else { &fail });
            let write = model.ask(&value, "caller-bytes", "write", if *optional { format!("if let Some(bytes) = {name} {{ if let Some(memory_writer) = {name}_writer {{ bytes.write(memory_writer, &{name}_buffer); }} }}") } else { format!("{name}.write({name}_writer, &{name}_buffer);") });
            let _ = writeln!(writes_back, "        {write}");
        }
        let mut args: Vec<String> = Vec::new();
        let mut after = String::new();
        // An array out counted by pointer: what runs between the call asking how many and the call that fills them.
        let mut by_pointer = String::new();
        // The arrays asked for twice (by pointer): their names, marked in `args` until the two calls are written.
        let mut asked: Vec<String> = Vec::new();
        let mut outs: Vec<String> = Vec::new();
        for exception in self.g.exceptions() {
            if let Exception::Checked { method: m, param, rule } = exception
                && *m == place
            {
                let name = crate::names::value_name(param);
                let optional = glued.parts.iter().any(|(n, part)| *n == name && matches!(part, Part::StructIn { optional: true, .. }));
                let _ = writeln!(body, "        // The ranges the header states (an exception line of src/api.rs): refused before the system sees them.");
                if optional {
                    let _ = writeln!(body, "        if {name}.is_some_and(|value| !crate::lengths::{rule}(value)) {{ {fail} }}");
                } else {
                    let _ = writeln!(body, "        if !crate::lengths::{rule}({name}) {{ {fail} }}");
                }
            }
            if let Exception::Mapped { until, subresource, .. } = exception
                && *until == place
            {
                let subresource = crate::names::value_name(subresource);
                let _ = writeln!(body, "        // The Mapped line (src/api.rs): an Unmap passes only after a Map of this subresource through this glue; the last");
                let _ = writeln!(body, "        // one's view is revoked before the system's Unmap (crate::mapped).");
                let _ = writeln!(body, "        let Some(last) = crate::mapped::lent_key(self.object.raw().addr(), {subresource}).and_then(|key| crate::mapped::VIEWS.ended(key)) else {{ {fail} }};");
                let _ = writeln!(body, "        if let Some(view) = last {{\n            view.revoke(crate::KEY);\n        }}");
            }
            if let Exception::Lent { until, resource, subresource, .. } = exception
                && *until == place
            {
                let resource = crate::names::value_name(resource);
                let subresource = crate::names::value_name(subresource);
                let enum_path = glued.parts.iter().find(|(n, _)| *n == resource).and_then(|(_, part)| match part {
                    Part::ObjectIn { enum_path: Some(path), .. } => Some(path.clone()),
                    _ => None,
                });
                if let Some(enum_path) = enum_path {
                    let (raw, _) = self.ref_raw_and_keep(&enum_path, &resource);
                    let _ = writeln!(body, "        // The system's memory lent by Map goes first: every view of it is emptied before its Unmap.");
                    let _ = writeln!(body, "        let lent_resource: Raw = {raw};");
                    let _ = writeln!(body, "        if let Some(lent) = end_foreign_lent((self.object.raw().addr(), lent_resource.addr(), {subresource})) {{ lent.revoke(crate::KEY); }}");
                }
            }
        }
        if let Some((face_table, face_iid)) = face {
            let _ = writeln!(body, "        #[expect(unsafe_code, reason = \"QueryInterface for another interface the object answers\")]");
            let _ = writeln!(body, "        // SAFETY: `{face_iid}` names the interface `{face_table}` lays out.");
            let _ = writeln!(body, "        let Some(object) = (unsafe {{ self.object.query::<{face_table}>(&{face_iid}) }}) else {{ {} }};", if result.starts_with(RESULT_START) { "return Err(E_NOINTERFACE);" } else { &fail });
        }
        // The counts of arrays out already judged against the glue's limit: once each, however many arrays they count (one
        // comparison per count, which a test reaches at and one past the limit).
        let mut limited: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        for ((name, part), param) in glued.parts.iter().zip(&method.params) {
            match part {
                // A value a pin lets pass only as zero (false, null) is passed as that zero: the caller's value never reaches
                // the system.
                Part::Value { .. } if holds.iter().any(|hold| match hold {
                    Hold::Refuses { param, when, .. } => crate::names::value_name(param) == *name && (*when == "{}" || *when == "{} != 0"),
                    Hold::NullOnly { param, .. } => crate::names::value_name(param) == *name,
                    _ => false,
                }) =>
                {
                    args.push("0".to_string());
                }
                Part::Value { .. } => args.push(Self::convert_out(part, name)),
                Part::Count { c } => {
                    let position = glued.parts.iter().position(|(n, _)| n == name).unwrap_or(0);
                    let users: Vec<(&String, &Part)> = glued
                        .parts
                        .iter()
                        .filter(|(_, p)| matches!(p, Part::ValuesIn { count, .. } | Part::ObjectsIn { count, .. } | Part::BytesOut { count, .. } | Part::Descriptors { count, .. } if *count == position))
                        .map(|(n, p)| (n, p))
                        .collect();
                    let range = glued.ranges.iter().find(|(count, ..)| *count == position);
                    // The caller's bytes were asked their length once, above; a slice's length is the language's.
                    let length = |(user, part): &(&String, &Part)| match part {
                        Part::BytesOut { .. } => format!("{user}_length"),
                        _ => format!("{user}.len()"),
                    };
                    // An `_opt_` array of values may be empty for none, whatever the count.
                    let required: Vec<&(&String, &Part)> = users.iter().filter(|(_, part)| !matches!(part, Part::ValuesIn { optional: true, .. })).collect();
                    if let Some((_, most, start, Some(keep), _)) = range {
                        // The header's keep value when every array it counts is none (an exception line).
                        let first = required.first().copied().or(users.first()).map(|(user, _)| (*user).clone()).unwrap_or_default();
                        let _ = writeln!(body, "        let {name}: {c} = match {first} {{ None => {keep:#x}, Some(values) => {{ let Ok(count) = {c}::try_from(values.len()) else {{ {fail} }}; count }} }};");
                        for (user, _) in users.iter().filter(|(_, part)| matches!(part, Part::ValuesIn { optional: true, .. })) {
                            let _ = writeln!(body, "        if {user}.is_some_and(|values| !values.is_empty() && {c}::try_from(values.len()).ok() != Some({name})) {{ {fail} }}");
                        }
                        if let [_, (another, _), ..] = required.as_slice() {
                            self.failures.borrow_mut().push(format!("KEPT COUNT: {place}'s {name} counts {first} and {another}, which nothing compares"));
                        }
                        let span = match start {
                            Some(start) => format!("{}.checked_add({name}).is_none_or(|end| end > {most})", glued.parts[*start].0),
                            None => format!("{name} > {most}"),
                        };
                        let _ = writeln!(body, "        if {name} != {keep:#x} && {span} {{ {fail} }}");
                    } else if let Some(first) = required.first().copied().or(users.first()) {
                        if c == rust_types::USIZE {
                            let _ = writeln!(body, "        let {name}: usize = {};", length(first));
                        } else {
                            let _ = writeln!(body, "        let Ok({name}) = {c}::try_from({}) else {{ {fail} }};", length(first));
                        }
                        for other in users.iter().filter(|other| other.0 != first.0) {
                            if matches!(other.1, Part::ValuesIn { optional: true, .. }) {
                                let _ = writeln!(body, "        if !{}.is_empty() && {c}::try_from({}).ok() != Some({name}) {{ {fail} }}", other.0, length(other));
                            } else {
                                let _ = writeln!(body, "        if {c}::try_from({}).ok() != Some({name}) {{ {fail} }}", length(other));
                            }
                        }
                        if let Some((_, most, start, None, _)) = range {
                            let span = match start {
                                Some(start) => format!("{}.checked_add({name}).is_none_or(|end| end > {most})", glued.parts[*start].0),
                                None => format!("{name} > {most}"),
                            };
                            let _ = writeln!(body, "        if {span} {{ {fail} }}");
                        }
                    } else {
                        let _ = writeln!(body, "        let {name}: {c} = 0;");
                    }
                    args.push(name.clone());
                }
                Part::StructIn { optional, coded } => {
                    let size = format!("{{ size_of::<{}>() }}", coded.mirror);
                    if !coded.addresses.is_empty() {
                        // Its GPU addresses (the GPU address line): each the system's address of a buffer this glue
                        // recorded, of the call's device, the bytes read within its width; else refused.
                        let converted = self.addresses_converted(coded, VALUE, &self.call_device(place));
                        if *optional {
                            let _ = writeln!(body, "        let {name}: Option<{}> = match {name} {{ None => None, Some(value) => {{ let Some(converted) = {converted} else {{ {fail} }}; Some(converted) }} }};", coded.path);
                            let _ = writeln!(body, "        let {name} = {name}.as_ref();");
                        } else {
                            let _ = writeln!(body, "        let Some({name}) = {{ let value = {name}; {converted} }} else {{ {fail} }};");
                            let _ = writeln!(body, "        let {name} = &{name};");
                        }
                    }
                    if *optional {
                        let _ = writeln!(body, "        let {name}_bytes = {name}.map(|value| {{ let mut bytes = Aligned::<{size}>::default(); encode_{}(value, &mut bytes.0); bytes }});", coded.ident);
                        args.push(format!("{name}_bytes.as_ref().map_or(null(), |bytes| bytes.0.as_ptr())"));
                    } else {
                        let _ = writeln!(body, "        let mut {name}_bytes = Aligned::<{size}>::default();\n        encode_{}({name}, &mut {name}_bytes.0);", coded.ident);
                        self.indirect_written(&mut body, coded, name, place, &fail);
                        args.push(format!("{name}_bytes.0.as_ptr()"));
                    }
                }
                Part::ObjectIn { optional, enum_path, kinds } => {
                    let raw = self.owned_raw(kinds, enum_path.as_deref(), place, &fail);
                    if !self.judged_argument(kinds) {
                        let raw = self.owned_raw(&[], enum_path.as_deref(), place, &fail);
                        if *optional {
                            args.push(format!("{name}.map_or(null_mut(), |held| {raw})"));
                        } else if enum_path.is_some() {
                            args.push(format!("{{ let held = &{name}; {raw} }}"));
                        } else {
                            args.push(format!("{{ let held = {name}; {raw} }}"));
                        }
                        continue;
                    }
                    // Judged before the call (a refusal returns from the method, never from inside the call's expression).
                    if *optional {
                        let _ = writeln!(body, "        let {name}_raw: Raw = match {name} {{ None => null_mut(), Some(held) => {raw} }};");
                    } else if enum_path.is_some() {
                        let _ = writeln!(body, "        let {name}_raw: Raw = {{ let held = &{name}; {raw} }};");
                    } else {
                        let _ = writeln!(body, "        let {name}_raw: Raw = {{ let held = {name}; {raw} }};");
                    }
                    args.push(format!("{name}_raw"));
                }
                Part::ValuesIn { element, optional, size, .. } if matches!(element.as_ref(), Part::StructIn { .. }) => {
                    // Structures copied as C lays them out, into words so that the system reads them aligned. (No count's keep value
                    // of src/api.rs keeps an array of structures.)
                    let mut source = name.clone();
                    if let Part::StructIn { coded, .. } = element.as_ref()
                        && !coded.addresses.is_empty()
                    {
                        // Its elements' GPU addresses (the GPU address line): each converted as one structure's are; any
                        // refused refuses the call.
                        let converted = self.addresses_converted(coded, VALUE, &self.call_device(place));
                        let _ = writeln!(body, "        let Some({name}_converted) = {source}.iter().map(|value| {converted}).collect::<Option<Vec<_>>>() else {{ {fail} }};");
                        source = format!("{name}_converted");
                    }
                    let mut write = Self::element_write(element, VALUE, BYTES);
                    if let Part::StructIn { coded, .. } = element.as_ref()
                        && let Some(kind) = coded.selected.as_ref().map(|selected| selected.kind)
                    {
                        // Each element's member as its variant picks it (the selected-union line), then each object of it:
                        // the system's, of the call's device where the descriptor line judges the kind by its device.
                        let owner = if self.descriptor_device_kinds(self.current.get()).contains(&kind) {
                            format!("if !crate::heaps::same_owner(held.device.as_ref().map(|device| device.raw()), {}) {{ {fail} }} ", self.call_device(place))
                        } else {
                            String::new()
                        };
                        write = format!("{write} for (at, object) in objects_of_{}(value) {{ let address: usize = match object {{ None => usize::MIN, Some(held) => {{ {owner}held.raw().addr() }} }}; put_usize(bytes, at, address); }}", coded.ident);
                    }
                    let _ = writeln!(body, "        let Some({name}_length) = {source}.len().checked_mul({}) else {{ {fail} }};", super::size_text(element, *size));
                    let _ = writeln!(body, "        let mut {name}_bytes = vec![u8::MIN; {name}_length.next_multiple_of(size_of::<u64>())];");
                    let _ = writeln!(body, "        for (value, bytes) in {source}.iter().zip({name}_bytes.as_chunks_mut::<{}>().0.iter_mut()) {{ {write} }}", super::size_argument(element, *size));
                    let _ = writeln!(body, "        let {name}_c: Vec<u64> = {name}_bytes.as_chunks::<{{ size_of::<u64>() }}>().0.iter().map(|word| u64::from_ne_bytes(*word)).collect();");
                    if *optional {
                        args.push(format!("if {name}_c.is_empty() {{ null() }} else {{ {name}_c.as_ptr().cast::<u8>() }}"));
                    } else {
                        args.push(format!("{name}_c.as_ptr().cast::<u8>()"));
                    }
                }
                Part::FixedIn { element, length, size, optional } => {
                    let total = length * size;
                    let write = Self::element_write(element, VALUE, BYTES);
                    let _ = writeln!(body, "        let mut {name}_bytes = Aligned::<{total}>::default();");
                    if *optional {
                        let _ = writeln!(body, "        if let Some(values) = {name} {{ for (value, bytes) in values.iter().zip({name}_bytes.0.as_chunks_mut::<{}>().0.iter_mut()) {{ {write} }} }}", super::size_argument(element, *size));
                        args.push(format!("if {name}.is_some() {{ {name}_bytes.0.as_ptr() }} else {{ null() }}"));
                    } else {
                        let _ = writeln!(body, "        for (value, bytes) in {name}.iter().zip({name}_bytes.0.as_chunks_mut::<{}>().0.iter_mut()) {{ {write} }}", super::size_argument(element, *size));
                        args.push(format!("{name}_bytes.0.as_ptr()"));
                    }
                }
                Part::FixedOut { element, length, size } => {
                    let total = length * size;
                    let _ = writeln!(body, "        let mut {name} = Aligned::<{total}>::default();");
                    args.push(format!("{name}.0.as_mut_ptr()"));
                    let read = Self::element_read(element, &format!("&{name}.0[index * {}..]", super::size_text(element, *size)));
                    let _ = writeln!(after, "        let {name} = core::array::from_fn(|index| {read});");
                    outs.push(name.clone());
                }
                Part::ValuesOut { element, size, by_pointer: false, count } => {
                    let count_name = &glued.parts[*count].0;
                    if limited.insert(*count) {
                        let _ = writeln!(body, "        let Some({count_name}_most) = {}.filter(|count| *count <= {MOST_ELEMENTS}) else {{ {fail} }};", Self::to_usize(glued, *count, count_name));
                    }
                    let _ = writeln!(body, "        let {name}_length = {};", super::times(&format!("{count_name}_most"), &super::size_text(element, *size)));
                    let _ = writeln!(body, "        let mut {name}_words = vec![u64::MIN; {name}_length.div_ceil(size_of::<u64>())];");
                    args.push(format!("{name}_words.as_mut_ptr().cast::<u8>()"));
                    let read = Self::element_read(element, "element");
                    let _ = writeln!(after, "        let {name}_bytes: Vec<u8> = {name}_words.iter().flat_map(|word| word.to_ne_bytes()).collect();");
                    let _ = writeln!(after, "        let {name}: Vec<_> = {name}_bytes.get(..{name}_length).unwrap_or_default().as_chunks::<{}>().0.iter().map(|element| {read}).collect();", super::size_argument(element, *size));
                    outs.push(name.clone());
                }
                Part::ValuesOut { element, size, by_pointer: true, count } => {
                    // Asked twice of the system (see the call below): how many, then that many, none past the glue's limit.
                    let count_name = &glued.parts[*count].0;
                    // The first call passes no array (null), the second the room the first's count asked for.
                    args.push(format!("{ASKED_ARRAY}{name}{ASKED_ARRAY}"));
                    asked.push(name.clone());
                    if limited.insert(*count) {
                        let _ = writeln!(by_pointer, "        let Some({count_name}_most) = usize::try_from({count_name}_cell).ok().filter(|count| *count <= {MOST_ELEMENTS}) else {{ {fail} }};");
                    }
                    let _ = writeln!(by_pointer, "        let {name}_room = {count_name}_most;");
                    let _ = writeln!(by_pointer, "        let mut {name}_words = vec![u64::MIN; ({}).div_ceil(size_of::<u64>()).max(1)];", super::times(&format!("{name}_room"), &super::size_text(element, *size)));
                    let _ = writeln!(by_pointer, "        let Ok(room) = u32::try_from({name}_room) else {{ {fail} }};\n        {count_name}_cell = room;");
                    let read = Self::element_read(element, "element");
                    let _ = writeln!(after, "        let {name}_number = usize::try_from({count_name}_cell).unwrap_or(usize::MAX).min({name}_room);");
                    let _ = writeln!(after, "        let {name}_bytes: Vec<u8> = {name}_words.iter().flat_map(|word| word.to_ne_bytes()).collect();");
                    let _ = writeln!(after, "        let {name}: Vec<_> = {name}_bytes.get(..{}).unwrap_or_default().as_chunks::<{}>().0.iter().map(|element| {read}).collect();", super::times(&format!("{name}_number"), &super::size_text(element, *size)), super::size_argument(element, *size));
                    outs.push(name.clone());
                }
                Part::CountByPointer => {
                    let _ = writeln!(body, "        let mut {name}_cell: u32 = u32::MIN;");
                    args.push(format!("(&raw mut {name}_cell).cast::<u8>()"));
                }
                Part::ObjectsOut { count, kind } => {
                    let count_name = &glued.parts[*count].0;
                    let param_name = &param.name;
                    let interface_key = self.out_interface(param);
                    let adopt = if Some(&self.g.kinds[*kind].newest) == interface_key.as_ref() { "from_owned" } else { "from_owned_older" };
                    let system = self.system_path(*kind, api_type);
                    if limited.insert(*count) {
                        let _ = writeln!(body, "        let Some({count_name}_most) = {}.filter(|count| *count <= {MOST_ELEMENTS}) else {{ {fail} }};", Self::to_usize(glued, *count, count_name));
                    }
                    let _ = writeln!(body, "        let {name}_count = {count_name}_most;");
                    let _ = writeln!(body, "        let mut {name}: Vec<Raw> = vec![null_mut(); {name}_count];");
                    args.push(format!("{name}.as_mut_ptr()"));
                    let _ = writeln!(after, "        let mut {name}_adopted = Vec::new();\n        for raw in {name} {{");
                    let _ = writeln!(after, "            #[expect(unsafe_code, reason = \"{place}: {param_name}, an object the metadata's Out hands over\")]");
                    let _ = writeln!(after, "            // SAFETY: the metadata's `{param_name}` is `Out` with `{count_name}` its count: after the call, each element null or one reference to an object of `{}`.", interface_key.as_ref().map_or("", |k| k.1.as_str()));
                    let _ = writeln!(after, "            {name}_adopted.push(unsafe {{ {system}::{adopt}(raw) }});\n        }}");
                    let _ = writeln!(after, "        let {name} = {name}_adopted;");
                    outs.push(name.clone());
                }
                Part::ValuesIn { as_option: true, .. } => {
                    let _ = writeln!(body, "        let {name}_c: Vec<u8> = {name}.to_vec();");
                    args.push(format!("if {name}_given {{ {name}_c.as_ptr() }} else {{ null() }}"));
                }
                Part::ValuesIn { element, count, optional, .. } => {
                    let kept = count_kept(glued, *count);
                    let c = super::value_c(element);
                    let mapped = match element.as_ref() {
                        Part::Value { form: super::ValueForm::Newtype, .. } => ".map(|value| value.0)".to_string(),
                        Part::Value { form: super::ValueForm::Same, .. } => ".copied()".to_string(),
                        other => format!(".map(|value| {})", Self::convert_out(other, "*value")),
                    };
                    let source = if kept { format!("{name}.unwrap_or_default()") } else { name.clone() };
                    if mapped == ".copied()" {
                        let _ = writeln!(body, "        let {name}_c: Vec<{c}> = {source}.to_vec();");
                    } else {
                        let _ = writeln!(body, "        let {name}_c: Vec<{c}> = {source}.iter(){mapped}.collect();");
                    }
                    if *optional || kept {
                        args.push(format!("if {name}_c.is_empty() {{ null() }} else {{ {name}_c.as_ptr().cast::<u8>() }}"));
                    } else {
                        args.push(format!("{name}_c.as_ptr().cast::<u8>()"));
                    }
                }
                Part::ObjectsIn { count, kinds, enum_path, .. } => {
                    let kept = count_kept(glued, *count);
                    let source = if kept { format!("{name}.unwrap_or_default()") } else { name.clone() };
                    let raw = self.owned_raw(kinds, enum_path.as_deref(), place, &fail);
                    if self.judged_argument(kinds) || enum_path.is_some() {
                        let _ = writeln!(body, "        let mut {name}_raw: Vec<Raw> = Vec::with_capacity({source}.len());");
                        let _ = writeln!(body, "        for held in {source} {{ {name}_raw.push(match held {{ None => null_mut(), Some(held) => {raw} }}); }}");
                    } else {
                        let _ = writeln!(body, "        let {name}_raw: Vec<Raw> = {source}.iter().map(|held| held.map_or(null_mut(), |held| held.raw())).collect();");
                    }
                    if kept {
                        args.push(format!("if {name}.is_none() {{ null() }} else {{ {name}_raw.as_ptr() }}"));
                    } else {
                        args.push(format!("{name}_raw.as_ptr()"));
                    }
                }
                Part::BytesOut { optional, .. } => {
                    // Our buffer, sized by the one length asked above; the caller's bytes are written from it last.
                    if *optional {
                        args.push(format!("if {name}.is_some() {{ {name}_buffer.as_mut_ptr() }} else {{ null_mut() }}"));
                    } else {
                        args.push(format!("{name}_buffer.as_mut_ptr()"));
                    }
                }
                Part::InitialData { desc, shape, per_subresource, mirror, path, fields: [bytes_field, pitch_field, slice_field] } => {
                    let desc_name = &glued.parts[*desc].0;
                    let suffix = shape.suffix();
                    if *per_subresource {
                        let _ = writeln!(body, "        let {name}_list: &[{path}] = {name};");
                        let _ = writeln!(body, "        if !{name}_list.is_empty() && crate::lengths::subresources_{suffix}({desc_name}) != Some({name}_list.len()) {{ {fail} }}");
                    } else {
                        let _ = writeln!(body, "        let {name}_list: &[{path}] = {name}.map_or(&[], core::slice::from_ref);");
                    }
                    let _ = writeln!(body, "        let mut {name}_words: Vec<u64> = Vec::new();");
                    let _ = writeln!(body, "        for (index, record) in {name}_list.iter().enumerate() {{");
                    let _ = writeln!(body, "            // The system reads the length the shape's rule gives (an exception line of src/api.rs): no fewer bytes are passed.");
                    let _ = writeln!(body, "            let Some(needed) = crate::lengths::initial_length_{suffix}({desc_name}, index, record.{pitch_field}, record.{slice_field}) else {{ {fail} }};");
                    let _ = writeln!(body, "            if record.{bytes_field}.len() < needed {{ {fail} }}");
                    let _ = writeln!(body, "            let mut bytes = [u8::MIN; size_of::<{mirror}>()];");
                    let _ = writeln!(body, "            put_usize(&mut bytes, core::mem::offset_of!({mirror}, {bytes_field}), record.{bytes_field}.as_ptr().expose_provenance());");
                    let _ = writeln!(body, "            put_u32(&mut bytes, core::mem::offset_of!({mirror}, {pitch_field}), record.{pitch_field});\n            put_u32(&mut bytes, core::mem::offset_of!({mirror}, {slice_field}), record.{slice_field});");
                    let _ = writeln!(body, "            {name}_words.extend(bytes.as_chunks::<{{ size_of::<u64>() }}>().0.iter().map(|word| u64::from_ne_bytes(*word)));\n        }}");
                    args.push(format!("if {name}_list.is_empty() {{ null() }} else {{ {name}_words.as_ptr().cast::<u8>() }}"));
                }
                Part::Descriptor { heap_type, by_pointer, optional, gpu } => {
                    // The descriptor line (src/api.rs): the system's address of (heap, index), only of a heap this glue made
                    // and recorded, of the call's device and the type the method takes (a GPU descriptor: of a shader-visible
                    // heap, at the system's GPU address), and an index below its count.
                    let device = self.call_device(place);
                    let heap_type = self.heap_type_value(*heap_type);
                    let address = |value: &str| format!("crate::heaps::system_descriptor({value}.heap.descriptors.as_deref(), {value}.heap.device.as_ref().map(|device| device.raw()), {device}, {heap_type}, {value}.index)");
                    if *gpu {
                        // A GPU descriptor handle is a UINT64 by value in every method of d3d12.h; one by pointer would pass
                        // this value where the entry's type is a pointer, which does not compile.
                        let _ = writeln!(body, "        let Some({name}_address) = crate::heaps::system_gpu_descriptor({name}.heap.descriptors.as_deref(), {name}.heap.device.as_ref().map(|device| device.raw()), {device}, {name}.index) else {{ {fail} }};");
                        args.push(format!("{name}_address"));
                    } else if *by_pointer {
                        let given = if *optional { name.clone() } else { format!("Some({name})") };
                        let _ = writeln!(body, "        let {name}_address: Option<usize> = match &{given} {{ None => None, Some(descriptor) => {{ let Some(address) = {} else {{ {fail} }}; Some(address) }} }};", address("descriptor"));
                        let _ = writeln!(body, "        let {name}_bytes = {name}_address.map(|address| {{ let mut bytes = Aligned::<{{ size_of::<usize>() }}>::default(); put_usize(&mut bytes.0, usize::MIN, address); bytes }});");
                        args.push(format!("{name}_bytes.as_ref().map_or(null(), |bytes| bytes.0.as_ptr())"));
                    } else {
                        let _ = writeln!(body, "        let Some({name}_address) = {} else {{ {fail} }};", address(name));
                        let _ = writeln!(body, "        let Ok({name}_address) = u64::try_from({name}_address) else {{ {fail} }};");
                        args.push(format!("{name}_address"));
                    }
                }
                Part::Address { need } => {
                    // The GPU address line (src/api.rs): the system's address of (buffer, offset), only of a buffer this glue
                    // made and recorded, of the call's device, the bytes the system reads within its width.
                    let device = self.call_device(place);
                    let need = Self::need_of(*need, "", false);
                    let _ = writeln!(body, "        let Some({name}_address) = crate::buffers::system_buffer_address({name}.resource.buffer.as_deref(), {name}.resource.device.as_ref().map(|device| device.raw()), {device}, {name}.offset, {need}) else {{ {fail} }};");
                    args.push(format!("{name}_address"));
                }
                Part::Descriptors { heap_type, most, .. } => {
                    // A list of descriptors (the descriptor line): at most `most`, each judged as one, passed as an array.
                    let device = self.call_device(place);
                    let heap_type = self.heap_type_value(*heap_type);
                    let _ = writeln!(body, "        if u32::try_from({name}.len()).is_ok_and(|length| length > {most}) {{ {fail} }}");
                    let _ = writeln!(body, "        let mut {name}_c: Vec<usize> = Vec::new();");
                    let _ = writeln!(body, "        for descriptor in {name} {{\n            let Some(address) = crate::heaps::system_descriptor(descriptor.heap.descriptors.as_deref(), descriptor.heap.device.as_ref().map(|device| device.raw()), {device}, {heap_type}, descriptor.index) else {{ {fail} }};\n            {name}_c.push(address);\n        }}");
                    args.push(format!("if {name}_c.is_empty() {{ null() }} else {{ {name}_c.as_ptr().cast::<u8>() }}"));
                }
                Part::RangeFlag => {
                    // The list is always passed as an array: FALSE.
                    args.push("i32::from(false)".to_string());
                }
                Part::Upload { resource, subresource, region, row_pitch, depth_pitch } => {
                    // The system reads the length the upload's rule gives (an exception line of src/api.rs): no fewer bytes
                    // are passed.
                    let (resource_name, subresource_name, region_name) = (&glued.parts[*resource].0, &glued.parts[*subresource].0, &glued.parts[*region].0);
                    let (row_name, depth_name) = (&glued.parts[*row_pitch].0, &glued.parts[*depth_pitch].0);
                    let _ = writeln!(body, "        let Some({name}_needed) = upload_length(&{resource_name}, {subresource_name}, {region_name}, {row_name}, {depth_name}) else {{ {fail} }};");
                    let _ = writeln!(body, "        if {name}.len() < {name}_needed {{ {fail} }}");
                    args.push(rust_types::pointer_of(name));
                }
                Part::TextIn { wide, optional } => {
                    // A text crosses NUL-terminated: a `&CStr` is one already; `&[u16]` is copied with a zero unit after its
                    // first zero unit or its end.
                    if *wide {
                        let units = "text.iter().copied().take_while(|unit| *unit != u16::MIN).chain(core::iter::once(u16::MIN)).collect::<Vec<u16>>()";
                        if *optional {
                            let _ = writeln!(body, "        let {name}_units = {name}.map(|text| {units});");
                            args.push(format!("{name}_units.as_ref().map_or(null(), |units| units.as_ptr().cast::<u8>())"));
                        } else {
                            let _ = writeln!(body, "        let {name}_units = {{ let text = {name}; {units} }};");
                            args.push(format!("{name}_units.as_ptr().cast::<u8>()"));
                        }
                    } else if *optional {
                        args.push(format!("{name}.map_or(null(), |text| text.as_ptr().cast::<u8>())"));
                    } else {
                        args.push(format!("{name}.as_ptr().cast::<u8>()"));
                    }
                }
                Part::UnknownIn { optional } => {
                    // The UnknownRef of the API whose interface holds the method (a face's is its own API's).
                    let owner = place.split_once(PATH_SEPARATOR).and_then(|(interface, _)| self.g.interface_api.iter().find(|(k, _)| k.1 == interface).map(|(_, &a)| a)).unwrap_or(self.current.get());
                    let kinds: Vec<usize> = self.g.kinds_of(owner).collect();
                    let path = format!("{}::UnknownRef", alias(self.g.apis[owner]));
                    // An `_opt_` pointer reaches the trait as an `Option`; a required one as the reference itself.
                    let wrap = |pattern: String| if *optional { format!("Some({pattern})") } else { pattern };
                    let mut arms: Vec<String> = kinds.iter().map(|&k| format!("{} => object.raw()", wrap(format!("{path}::{}(object)", self.g.kinds[k].name)))).collect();
                    arms.push(format!("{} => match foreign.object().downcast_ref::<ForeignUnknown>() {{ Some(held) => held.raw(), None => {{ {fail} }} }}", wrap(format!("{path}::Unknown(foreign)"))));
                    if *optional {
                        arms.push("None => null_mut()".to_string());
                    }
                    let _ = writeln!(body, "        let {name}_raw: Raw = match {name} {{ {} }};", arms.join(NAME_LIST_SEPARATOR));
                    args.push(format!("{name}_raw"));
                }
                Part::Riid => {
                    let bound = glued.parts.iter().find_map(|(_, part)| match part {
                        Part::BoundOut { name } => Some(name.clone()),
                        _ => None,
                    }).unwrap_or_default();
                    let top = self.g.outside_top_path(self.current.get());
                    let _ = writeln!(body, "        let {name} = guid_bytes(&<<{api_type} as {top}>::{bound} as Adopt>::INTERFACE);");
                    args.push(rust_types::pointer_of(name));
                }
                Part::BoundOut { name: bound } => {
                    let top = self.g.outside_top_path(self.current.get());
                    let _ = writeln!(body, "        let mut {name}: Raw = null_mut();");
                    args.push(format!("&raw mut {name}"));
                    let _ = writeln!(after, "        #[expect(unsafe_code, reason = \"{place}: {}, Out and ComOutPtr\")]", param.name);
                    let _ = writeln!(after, "        // SAFETY: the metadata's `{}` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `riid` named, which is `Adopt::INTERFACE`.", param.name);
                    let _ = writeln!(after, "        let Some({name}) = (unsafe {{ <<{api_type} as {top}>::{bound} as Adopt>::adopt({name}) }}) else {{ return Err(E_FAIL); }};");
                    outs.push(name.clone());
                }
                Part::InterfaceOut { riid } => {
                    // The UnknownObject of the API whose interface holds the method (a face's is its own API's).
                    let owner = place.split_once(PATH_SEPARATOR).and_then(|(interface, _)| self.g.interface_api.iter().find(|(k, _)| k.1 == interface).map(|(_, &a)| a)).unwrap_or(self.current.get());
                    let adopt = if owner == self.current.get() { "unknown_object_of".to_string() } else { format!("{}::unknown_object_of", direct_alias(self.g.apis[owner].folder)) };
                    let riid_name = &glued.parts[*riid].0;
                    let _ = writeln!(body, "        let mut {name}: Raw = null_mut();");
                    args.push(format!("&raw mut {name}"));
                    let _ = writeln!(after, "        #[expect(unsafe_code, reason = \"{place}: {}, Out and ComOutPtr\")]", param.name);
                    let _ = writeln!(after, "        // SAFETY: the metadata's `{}` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of the interface `{riid_name}` names.", param.name);
                    let _ = writeln!(after, "        let Some({name}) = (unsafe {{ {adopt}::<{api_type}>({riid_name}, {name}) }}) else {{ return Err(E_FAIL); }};");
                    // The descriptor line: what a method of the device made records the device; a heap the line's making
                    // method made records where the system's descriptors start, their count, type and increment.
                    if owner == self.current.get() && self.of_descriptor_device(place) && face.is_none() {
                        let _ = writeln!(after, "        let {name} = made_by_device({name}, &self.object);");
                        if let Some((_, desc)) = self.made_heap(place) {
                            let _ = writeln!(after, "        let {name} = record_heap({name}, &self.object, {desc});");
                        }
                        if let Some((_, desc)) = self.made_buffer(place) {
                            let _ = writeln!(after, "        let {name} = record_buffer({name}, {desc});");
                        }
                    }
                    outs.push(name.clone());
                }
                Part::LentOut { coded, resource, subresource, fields: [data, row, depth] } => {
                    let resource_name = &glued.parts[*resource].0;
                    let subresource_name = &glued.parts[*subresource].0;
                    let Some(Part::ObjectIn { enum_path: Some(enum_path), .. }) = glued.parts.get(*resource).map(|(_, part)| part) else { continue };
                    let (raw, keep) = self.ref_raw_and_keep(enum_path, resource_name);
                    let until_slot = self.g.lent_of(place).and_then(|exception| match exception {
                        Exception::Lent { until, .. } => self.entry_named(until),
                        _ => None,
                    }).unwrap_or_default();
                    let _ = writeln!(body, "        let lent_resource: Raw = {raw};");
                    let _ = writeln!(body, "        let lent_key = (self.object.raw().addr(), lent_resource.addr(), {subresource_name});");
                    let _ = writeln!(body, "        // A subresource mapped through us is not mapped again: the first one's memory would die under its view.");
                    let _ = writeln!(body, "        let Some(pending) = PendingLent::reserve(lent_key) else {{ {fail} }};");
                    let _ = writeln!(body, "        let mut {name} = Aligned::<{{ size_of::<{}>() }}>::default();", coded.mirror);
                    args.push(format!("{name}.0.as_mut_ptr()"));
                    let _ = writeln!(after, "        let {name}_record = decode_{}(&{name}.0);", coded.ident);
                    let _ = writeln!(after, "        let lent_length = mapped_length(&{resource_name}, {subresource_name}, {name}_record.{row}, {name}_record.{depth});");
                    let _ = writeln!(after, "        let Some(lent_length) = lent_length.filter(|_| {name}_record.{data} != 0) else {{");
                    let _ = writeln!(after, "            #[expect(unsafe_code, reason = \"{place}: the system's Unmap of memory no view holds\")]");
                    let _ = writeln!(after, "            // SAFETY: a live object whose table holds Unmap where the metadata orders it; the resource lives while `{resource_name}` does.");
                    let _ = writeln!(after, "            unsafe {{ (self.object.entry_points().{until_slot})(self.object.raw(), lent_resource, {subresource_name}) }};");
                    let _ = writeln!(after, "            return Err(E_FAIL);\n        }};");
                    let _ = writeln!(after, "        let lent_keep: Vec<Box<dyn Send + Sync>> = vec![Box::new(self.clone()), {keep}];");
                    let _ = writeln!(after, "        #[expect(unsafe_code, reason = \"{place}: {}, memory the system lends until its Unmap\")]", param.name);
                    let _ = writeln!(after, "        // SAFETY: `{}`'s exception line (src/api.rs): after a success the system lends `lent_length` bytes at `{data}` (the shape's rule from the description and the pitches it returned) until its Unmap of this resource and subresource, which this glue calls only after revoking the view; `lent_keep` holds the context and the resource.", param.name);
                    let _ = writeln!(after, "        let lent = unsafe {{ ForeignLent::new({name}_record.{data}, lent_length, lent_keep) }};");
                    let _ = writeln!(after, "        pending.settle(lent.clone());");
                    let record_path = coded.path.trim_end_matches("<usize>").to_string();
                    let _ = writeln!(after, "        let {name} = {record_path} {{ {data}: lent, {row}: {name}_record.{row}, {depth}: {name}_record.{depth} }};");
                    outs.push(name.clone());
                }
                Part::MappedOut { subresource } => {
                    // The Mapped line (src/api.rs): only a buffer the glue recorded is lent, its one subresource, its width long
                    // (templates/direct3d-12-direct/mapped.rs); the view is shared by nested Maps and ended at the last Unmap.
                    let subresource_name = &glued.parts[*subresource].0;
                    let until_slot = self.mapped_until_slot(place).unwrap_or_default();
                    let _ = writeln!(body, "        let Some(mapped_length) = crate::mapped::mapped_length(self.buffer.as_deref(), {subresource_name}) else {{ {fail} }};");
                    let _ = writeln!(body, "        let mut {name}: usize = 0;");
                    args.push(format!("(&raw mut {name}).cast::<u8>()"));
                    let _ = writeln!(after, "        let fresh = if {name} == 0 {{\n            None\n        }} else {{");
                    let _ = writeln!(after, "            #[expect(unsafe_code, reason = \"{place}: {}, memory the system lends until its Unmap\")]", param.name);
                    let _ = writeln!(after, "            // SAFETY: the Mapped line (src/api.rs): after a success the system lends the buffer's data, `mapped_length` bytes (its width, recorded at its making), at `{name}` until its Unmap of this subresource ends the last Map; this glue records the view only now, after the system's Map, and revokes it before the system's Unmap of the last Map through it (crate::mapped), so the system's count is never below the glue's; the view holds the resource.");
                    let _ = writeln!(after, "            Some(unsafe {{ ForeignLent::new({name}, mapped_length, vec![Box::new(self.clone())]) }})\n        }};");
                    let _ = writeln!(after, "        let (view, unused) = match fresh {{\n            Some(fresh) => crate::mapped::VIEWS.shared(self.object.raw().addr(), {name}, fresh),\n            None => (None, None),\n        }};");
                    let _ = writeln!(after, "        drop(unused);");
                    let _ = writeln!(after, "        let Some({name}) = view else {{");
                    let _ = writeln!(after, "            #[expect(unsafe_code, reason = \"{place}: the system's Unmap of memory no view holds, a Map this glue refuses\")]");
                    let _ = writeln!(after, "            // SAFETY: a live object whose table holds `{until_slot}` where the metadata orders it; no view holds the memory of this Map (it lent none, or another address than the view's), and a null range is the header's \"the CPU might have modified any data\".");
                    let _ = writeln!(after, "            unsafe {{ (self.object.entry_points().{until_slot})(self.object.raw(), {subresource_name}, null()) }};");
                    let _ = writeln!(after, "            return Err(E_FAIL);\n        }};");
                    outs.push(name.clone());
                }
                Part::ObjectOut { kinds, .. } if kinds.len() > 1 => {
                    // An object of one of several kinds: asked for each kind's newest interface, the most derived first.
                    let _ = writeln!(body, "        let mut {name}: Raw = null_mut();");
                    args.push(format!("&raw mut {name}"));
                    let interface_key = self.out_interface(param).unwrap_or_default();
                    let adopt = self.several_of(&interface_key);
                    let _ = writeln!(after, "        #[expect(unsafe_code, reason = \"{place}: {}, Out and ComOutPtr\")]", param.name);
                    let _ = writeln!(after, "        // SAFETY: the metadata's `{}` is `Out` and `ComOutPtr`: after a success, null or one reference to an object of `{}`.", param.name, interface_key.1);
                    let _ = writeln!(after, "        let Some({name}) = (unsafe {{ {adopt}::<{api_type}>({name}) }}) else {{ return Err(E_FAIL); }};");
                    outs.push(name.clone());
                }
                Part::ObjectOut { kinds, made, .. } => {
                    let _ = writeln!(body, "        let mut {name}: Raw = null_mut();");
                    args.push(format!("&raw mut {name}"));
                    let interface_key = self.out_interface(param);
                    let adopt = if Some(&self.g.kinds[kinds[0]].newest) == interface_key.as_ref() { "from_owned" } else { "from_owned_older" };
                    let system = self.system_path(kinds[0], api_type);
                    let _ = writeln!(after, "        #[expect(unsafe_code, reason = \"{place}: {}, {}\")]", param.name, if *made { "Out and ComOutPtr" } else { "an object the metadata's Out hands over" });
                    let _ = writeln!(after, "        // SAFETY: the metadata's `{}` is `Out`{}: after a success, null or one reference to an object of `{}`.", param.name, if *made { " and `ComOutPtr`" } else { "" }, interface_key.as_ref().map_or("", |k| k.1.as_str()));
                    if *made {
                        let _ = writeln!(after, "        let Some({name}) = (unsafe {{ {system}::{adopt}({name}) }}) else {{ return Err(E_FAIL); }};");
                        let protected = self.g.exceptions().any(|exception| matches!(exception, Exception::ProtectThreads { kind, .. } if self.g.kinds[kinds[0]].root.1 == *kind));
                        if protected && !this {
                            let _ = writeln!(after, "        protect_threads(&{name})?;");
                        }
                    } else {
                        let _ = writeln!(after, "        let {name} = unsafe {{ {system}::{adopt}({name}) }};");
                    }
                    outs.push(name.clone());
                }
                Part::ValueOut { size, element } => {
                    let c = super::value_c(element);
                    let _ = writeln!(body, "        let mut {name} = Aligned::<{}>::default();", super::size_argument(element, *size));
                    args.push(format!("{name}.0.as_mut_ptr()"));
                    let _ = writeln!(after, "        let {name} = {};", Self::convert_in(element, &format!("get_{c}(&{name}.0, usize::MIN)")));
                    outs.push(name.clone());
                }
                Part::StructOut { coded } => {
                    let _ = writeln!(body, "        let mut {name} = Aligned::<{{ size_of::<{}>() }}>::default();", coded.mirror);
                    args.push(format!("{name}.0.as_mut_ptr()"));
                    let _ = writeln!(after, "        let {name} = decode_{}(&{name}.0);", coded.ident);
                    outs.push(name.clone());
                }
            }
        }
        let target = if face.is_some() { "object".to_string() } else { call_target.to_string() };
        let callee = if this { format!("({target}.entry_points().{slot})({target}.raw(){})", args.iter().map(|a| format!(", {a}")).collect::<String>()) } else { format!("({target}.{slot})({})", args.join(NAME_LIST_SEPARATOR)) };
        let (first_callee, callee) = asked.iter().fold((callee.clone(), callee), |(first, second), name| {
            let mark = format!("{ASKED_ARRAY}{name}{ASKED_ARRAY}");
            (first.replace(&mark, "null_mut()"), second.replace(&mark, &format!("{name}_words.as_mut_ptr().cast::<u8>()")))
        });
        let _ = writeln!(body, "        #[expect(unsafe_code, reason = \"{place}{}, called out\")]", if this { "" } else { ", the library's export" });
        if this {
            let _ = writeln!(body, "        // SAFETY: a live object whose table holds `{place}` where the metadata orders it; every pointer passed is ours for the call.");
        } else {
            let _ = writeln!(body, "        // SAFETY: the library's export `{place}`, as `new`'s caller promised; every pointer passed is ours for the call.");
        }
        if !by_pointer.is_empty() {
            // First the system is asked how many (a null array), then that many are passed room for.
            let _ = writeln!(body, "        let first = unsafe {{ {first_callee} }};");
            if status {
                let _ = writeln!(body, "        succeeded(first)?;");
            } else {
                let _ = writeln!(body, "        let () = first;");
            }
            body.push_str(&by_pointer);
            let _ = writeln!(body, "        #[expect(unsafe_code, reason = \"{place}{}, called out\")]", if this { "" } else { ", the library's export" });
            let _ = writeln!(body, "        // SAFETY: a live object whose table holds `{place}` where the metadata orders it; every pointer passed is ours for the call, the array the room its count says.");
        }
        let _ = writeln!(body, "        let returned = unsafe {{ {callee} }};");
        if status {
            let _ = writeln!(body, "        succeeded(returned)?;");
        }
        if let Some(not_yet) = glued.not_yet {
            // A not-yet exception line: the system wrote nothing, and nothing is written to the caller's bytes.
            let _ = writeln!(body, "        if returned == {not_yet:#x} {{ return Ok(false); }}");
        }
        body.push_str(&after);
        body.push_str(&writes_back);
        let mut values: Vec<String> = Vec::new();
        if let Some(returned) = &glued.returned {
            values.push(Self::convert_in(returned, "returned"));
        } else if glued.returns_pointer {
            // The structure returned by value is in our buffer; the pointer the system returns is that buffer's.
            let _ = writeln!(body, "        let _ = returned;");
        } else if !status {
            let _ = writeln!(body, "        let () = returned;");
        }
        values.extend(outs);
        let value = match values.len() {
            1 => values.remove(0),
            _ => format!("({})", values.join(NAME_LIST_SEPARATOR)),
        };
        let value = if glued.not_yet.is_some() { "true".to_string() } else { value };
        if status {
            let _ = writeln!(body, "        Ok({value})");
        } else if value != UNIT {
            let _ = writeln!(body, "        {value}");
        }
        text.push_str(&body);
        text.push_str("    }\n");
        self.calling_outcome(place, format!("{GLUED}: calls the system"));
        text
    }

    /// Returns the raw pointer of a `<Interface>Ref` of the calling glue's objects, and a clone of the object, boxed.
    fn ref_raw_and_keep(&self, enum_path: &str, value: &str) -> (String, String) {
        let kinds = self.g.kinds_deriving(&self.enum_interface(enum_path));
        let raw: Vec<String> = kinds.iter().map(|&k| format!("{enum_path}::{}(object) => object.raw()", self.g.kinds[k].name)).collect();
        let keep: Vec<String> = kinds.iter().map(|&k| format!("{enum_path}::{}(object) => Box::new((*object).clone())", self.g.kinds[k].name)).collect();
        (format!("match &{value} {{ {} }}", raw.join(NAME_LIST_SEPARATOR)), format!("match &{value} {{ {} }}", keep.join(NAME_LIST_SEPARATOR)))
    }

    /// Returns the interface a `<Interface>Ref` enum is of, by its path.
    ///
    /// Two APIs may each have a trait of that name (Direct3D 11's and DXGI's `Resource`), so the crate alias the path
    /// starts with picks the API, and the smallest key decides any tie, never a hash map's order.
    pub(super) fn enum_interface(&self, enum_path: &str) -> Key {
        let (prefix, last) = enum_path.rsplit_once(PATH_SEPARATOR).unwrap_or(("", enum_path));
        let name = last.trim_end_matches(REFERENCE_SUFFIX);
        let api = self.g.apis.iter().position(|spec| alias(spec) == prefix);
        self.g
            .trait_names
            .iter()
            .filter(|(k, trait_name)| *trait_name == name && api.is_none_or(|api| self.g.interface_api.get(*k) == Some(&api)))
            .map(|(k, _)| k.clone())
            .min()
            .unwrap_or_default()
    }

    /// Returns the calling glue's function adopting an object of the interface `interface_key`, which several kinds are.
    ///
    /// Of the API that owns the interface, named from the current one.
    fn several_of(&self, interface_key: &Key) -> String {
        let owner = self.g.interface_api.get(interface_key).copied().unwrap_or(self.current.get());
        let name = format!("{}_object_of", snake(&self.g.trait_names[interface_key]));
        if owner == self.current.get() { name } else { format!("{}::{name}", direct_alias(self.g.apis[owner].folder)) }
    }

    pub(super) fn out_interface(&self, param: &crate::metadata::Param) -> Option<Key> {
        let (inner, _, _) = crate::emit::pointee(&param.ty)?;
        crate::emit::named(inner)
    }

    pub(super) fn calling(&self, api: usize, exports: &[(String, &Glued)], functions: &[&Method]) -> String {
        let g = self.g;
        let spec = g.apis[api];
        let top = g.outside_top_path(api);
        let mut text = String::new();
        let _ = writeln!(text, "//! {HEADER}\n//!\n//! The calling glue: the C side's objects as an implementation of the traits.\n");
        text.push_str("#![allow(unused_variables, unused_imports, non_snake_case, clippy::let_unit_value, clippy::unit_arg, clippy::needless_return, reason = \"generated: every method has the same shape\")]\n\n");
        text.push_str("use core::hash::{Hash, Hasher};\nuse core::marker::PhantomData;\nuse core::ptr::{null, null_mut};\n\n");
        text.push_str("use wcontainers_component_object_model::constants::{E_FAIL, E_INVALIDARG, E_NOINTERFACE, E_NOTIMPL, E_OUTOFMEMORY};\n");
        text.push_str("use wcontainers_component_object_model::structures::{Guid, HResult};\n");
        text.push_str("use wcontainers_component_object_model_direct::{Adopt, Aligned, ForeignLent, ForeignObject, ForeignUnknown, Raw, UnknownTable, guid_bytes, succeeded};\n");
        text.push_str("use wcontainers_volatile_bytes::{VolatileBytes, VolatileBytesMut};\n\nuse crate::abi::*;\nuse crate::data::*;\nuse crate::serve::*;\n\n");
        // Memory the system lends from Map to Unmap, by context, resource and subresource.
        if spec.exceptions.iter().any(|e| matches!(e, Exception::Lent { .. })) {
            text.push_str(LENT_BOOKKEEPING);
        }
        // Multithread protection, turned on for each new object of a kind that needs it.
        for exception in spec.exceptions {
            let Exception::ProtectThreads { kind, interface, method } = exception else { continue };
            let Some(kind_index) = g.kind_named(kind) else { continue };
            let Some(interface_key) = g.interface_named(interface).cloned() else { continue };
            let trait_name = &g.trait_names[&interface_key];
            let table = format!("{trait_name}Table");
            let slot = format!("{}_{}", snake(trait_name), snake(method));
            let system = format!("System{}", g.kinds[kind_index].name);
            let iid = self.iid(&interface_key);
            let _ = writeln!(text, "/// Turns on the system's multithread protection of a new object (an exception line of src/api.rs), under which it and the");
            let _ = writeln!(text, "/// context made with it are free threaded, as their `Send` and `Sync` promise; refuses the object when it cannot.");
            let _ = writeln!(text, "fn protect_threads<A>(object: &{system}<A>) -> Result<(), HResult> {{");
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"QueryInterface for {interface}\")]\n    // SAFETY: `{iid}` names the interface `{table}` lays out.");
            let _ = writeln!(text, "    let Some(protection) = (unsafe {{ object.object.query::<{table}>(&{iid}) }}) else {{ return Err(E_NOINTERFACE); }};");
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{interface}::{method}, called out\")]\n    // SAFETY: a live object whose table holds `{method}` where the metadata orders it; TRUE is a BOOL.");
            let _ = writeln!(text, "    let _ = unsafe {{ (protection.entry_points().{slot})(protection.raw(), 1) }};\n    Ok(())\n}}\n");
        }
        // The object types, one per kind.
        let own_kinds: Vec<usize> = g.kinds_of(api).collect();
        for &kind in &own_kinds {
            let k = &g.kinds[kind];
            let newest = &k.newest;
            let table = format!("{}Table", g.trait_names[newest]);
            let name = format!("System{}", k.name);
            let iid = self.iid(newest);
            let _ = writeln!(text, "/// An object of the C side's of the kind `{}`, held by one counted reference.", k.name);
            let own: String = self.kind_fields(kind).iter().map(|(field, ty)| format!("    {field}: {ty},\n")).collect();
            let fields = self.new_fields(kind);
            let _ = writeln!(text, "pub struct {name}<A> {{\n    object: ForeignObject<{table}>,\n    api: PhantomData<fn() -> A>,\n{own}}}\n");
            let _ = writeln!(text, "impl<A> {name}<A> {{");
            let _ = writeln!(text, "    /// The object's pointer, live while this lives.\n    pub fn raw(&self) -> Raw {{\n        self.object.raw()\n    }}\n");
            let _ = writeln!(text, "    /// Takes over a reference to an object of `{}`, or returns none for null.\n    ///\n    /// # Safety\n    /// `raw` is null or a live object of `{0}` whose reference the caller gives up, and which may be called from any\n    /// thread as `Interface` states (a context only under the system's multithread protection, never a deferred one).", newest.1);
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"the promise that a pointer is a live object of an interface\")]");
            let _ = writeln!(text, "    pub unsafe fn from_owned(raw: Raw) -> Option<{name}<A>> {{\n        #[deny(unsafe_code)]\n        let body = move || {{");
            let _ = writeln!(text, "            #[expect(unsafe_code, reason = \"the promise of the caller: a live object of {}\")]\n            // SAFETY: the caller's promise.", newest.1);
            let _ = writeln!(text, "            let object = unsafe {{ ForeignObject::<{table}>::from_owned(raw) }}?;\n            Some({name} {{ object, api: PhantomData{fields} }})\n        }};\n        body()\n    }}\n");
            let _ = writeln!(text, "    /// Takes over a reference to an object of an older interface of the kind, asking it for `{}`.\n    ///\n    /// # Safety\n    /// `raw` is null or a live COM object whose reference the caller gives up, and which may be called from any thread\n    /// as `Interface` states (a context only under the system's multithread protection, never a deferred one).", newest.1);
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"the promise that a pointer is a live COM object\")]");
            let _ = writeln!(text, "    pub unsafe fn from_owned_older(raw: Raw) -> Option<{name}<A>> {{\n        #[deny(unsafe_code)]\n        let body = move || {{");
            let _ = writeln!(text, "            #[expect(unsafe_code, reason = \"the promise of the caller: a live COM object, which is an IUnknown\")]\n            // SAFETY: the caller's promise: any COM object is an IUnknown.");
            let _ = writeln!(text, "            let unknown = unsafe {{ ForeignObject::<UnknownTable>::from_owned(raw) }}?;");
            let _ = writeln!(text, "            #[expect(unsafe_code, reason = \"QueryInterface for the newest interface of the kind\")]\n            // SAFETY: `{iid}` names the interface `{table}` lays out.");
            let _ = writeln!(text, "            let object = unsafe {{ unknown.query::<{table}>(&{iid}) }}?;\n            Some({name} {{ object, api: PhantomData{fields} }})\n        }};\n        body()\n    }}\n}}\n");
            let _ = writeln!(text, "impl<A> Adopt for {name}<A> {{\n    const INTERFACE: Guid = {iid};\n");
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"the promise that a pointer is a live object of an interface\")]\n    unsafe fn adopt(raw: Raw) -> Option<{name}<A>> {{\n        #[deny(unsafe_code)]\n        let body = move || {{");
            let _ = writeln!(text, "            #[expect(unsafe_code, reason = \"the promise of the caller: a live object of {}, the newest interface of the kind\")]\n            // SAFETY: the caller's promise, for `INTERFACE`'s interface, the newest of the kind.", newest.1);
            let _ = writeln!(text, "            unsafe {{ {name}::from_owned(raw) }}\n        }};\n        body()\n    }}\n}}\n");
            let cloned: String = self.kind_fields(kind).iter().map(|(field, _)| format!(", {field}: self.{field}.clone()")).collect();
            let _ = writeln!(text, "impl<A> Clone for {name}<A> {{\n    fn clone(&self) -> {name}<A> {{\n        {name} {{ object: self.object.clone(), api: PhantomData{cloned} }}\n    }}\n}}\n");
            let _ = writeln!(text, "impl<A> PartialEq for {name}<A> {{\n    fn eq(&self, other: &{name}<A>) -> bool {{\n        self.object == other.object\n    }}\n}}\n\nimpl<A> Eq for {name}<A> {{}}\n");
            let _ = writeln!(text, "impl<A> Hash for {name}<A> {{\n    fn hash<H: Hasher>(&self, state: &mut H) {{\n        self.object.hash(state);\n    }}\n}}\n");
        }
        // An object handed out by interface id: as the kind that answers it, else as a foreign object.
        if g.needs_unknown.borrow().contains(&api) {
            let enum_path = format!("{}::UnknownObject", alias(spec));
            let _ = writeln!(text, "/// Takes over a reference to an object of the interface `riid` names: as the kind of this API that answers it (each");
            let _ = writeln!(text, "/// candidate asked by QueryInterface), else as a foreign object; none for null.\n///\n/// # Safety");
            let _ = writeln!(text, "/// `raw` is null or a live COM object of the interface `riid` names, whose reference the caller gives up, and which may be\n/// called from any thread as `Interface` states (a context only under the system's multithread protection).");
            let _ = writeln!(text, "#[expect(unsafe_code, reason = \"the promise that a pointer is a live COM object\")]");
            let _ = writeln!(text, "pub unsafe fn unknown_object_of<A: System>(riid: &Guid, raw: Raw) -> Option<{enum_path}<A>> {{\n    #[deny(unsafe_code)]\n    let body = move || {{");
            let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"the promise of the caller: a live COM object, which is an IUnknown\")]\n        // SAFETY: the caller's promise: any COM object is an IUnknown; the reference it gave up is released when this drops.");
            let _ = writeln!(text, "        let unknown = unsafe {{ ForeignObject::<UnknownTable>::from_owned(raw) }}?;");
            for kind in g.kinds_of(api) {
                let k = &g.kinds[kind];
                let newest = &k.newest;
                let table = format!("{}Table", g.trait_names[newest]);
                let iids: Vec<String> = k.ancestors.iter().filter(|a| g.interface_api.contains_key(*a)).map(|a| self.iid(a)).collect();
                let protected = self.g.exceptions().any(|exception| matches!(exception, Exception::ProtectThreads { kind: protected, .. } if k.root.1 == *protected));
                let _ = writeln!(text, "        if [{}].contains(riid) {{", iids.join(NAME_LIST_SEPARATOR));
                let _ = writeln!(text, "            #[expect(unsafe_code, reason = \"QueryInterface for the newest interface of the kind\")]\n            // SAFETY: `{}` names the interface `{table}` lays out.", self.iid(newest));
                let _ = writeln!(text, "            if let Some(object) = unsafe {{ unknown.query::<{table}>(&{}) }} {{", self.iid(newest));
                let _ = writeln!(text, "                let object = System{} {{ object, api: PhantomData{} }};", k.name, self.new_fields(kind));
                if protected {
                    let _ = writeln!(text, "                protect_threads(&object).ok()?;");
                }
                let _ = writeln!(text, "                return Some({enum_path}::{}(object));\n            }}\n        }}", k.name);
            }
            let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"the promise of the caller: a live COM object, which is an IUnknown\")]\n        // SAFETY: the caller's promise; a reference of our own is taken.");
            let _ = writeln!(text, "        let foreign = unsafe {{ ForeignUnknown::from_borrowed(unknown.raw()) }}?;");
            let _ = writeln!(text, "        Some({enum_path}::Unknown(wcontainers_component_object_model::structures::Foreign::new(unknown.raw().addr(), std::sync::Arc::new(foreign))))\n    }};\n    body()\n}}\n");
        }
        // An object made of one of several kinds: each interface of this API that several kinds are and some method of the
        // set makes, adopted as the most derived kind whose newest interface it answers.
        let mut several: BTreeSet<Key> = BTreeSet::new();
        for (interface_key, interface) in &g.read.interfaces {
            if !g.interface_api.contains_key(interface_key) {
                continue;
            }
            for method in &interface.methods {
                for param in &method.params {
                    let Some((inner, 1, _)) = crate::emit::pointee(&param.ty) else { continue };
                    let Some(out_key) = crate::emit::named(inner) else { continue };
                    if g.interface_api.get(&out_key) == Some(&api) && crate::metadata::attribute_named(&param.attributes, COM_OUT_POINTER).is_some() && g.kinds_deriving(&out_key).len() > 1 {
                        several.insert(out_key);
                    }
                }
            }
        }
        for out_key in &several {
            let mut kinds = g.kinds_deriving(out_key);
            kinds.sort_by_key(|&kind| (core::cmp::Reverse(g.kinds[kind].ancestors.len()), kind));
            let enum_path = format!("{}::{}Object", alias(spec), g.trait_names[out_key]);
            let name = format!("{}_object_of", snake(&g.trait_names[out_key]));
            let _ = writeln!(text, "/// Takes over a reference to an object of `{}`, which several kinds are: as the most derived kind whose newest interface\n/// it answers (each asked by QueryInterface); none for null or an object that answers none.\n///\n/// # Safety", out_key.1);
            let _ = writeln!(text, "/// `raw` is null or a live object of `{}` whose reference the caller gives up, and which may be called from any thread as\n/// `Interface` states.", out_key.1);
            let _ = writeln!(text, "#[expect(unsafe_code, reason = \"the promise that a pointer is a live COM object\")]");
            let _ = writeln!(text, "pub unsafe fn {name}<A: System>(raw: Raw) -> Option<{enum_path}<A>> {{\n    #[deny(unsafe_code)]\n    let body = move || {{");
            let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"the promise of the caller: a live COM object, which is an IUnknown\")]\n        // SAFETY: the caller's promise: any COM object is an IUnknown; the reference it gave up is released when this drops.");
            let _ = writeln!(text, "        let unknown = unsafe {{ ForeignObject::<UnknownTable>::from_owned(raw) }}?;");
            for &kind in &kinds {
                let k = &g.kinds[kind];
                let newest = &k.newest;
                let table = format!("{}Table", g.trait_names[newest]);
                let system = if k.api == api { format!("System{}", k.name) } else { format!("{}::System{}", direct_alias(g.apis[k.api].folder), k.name) };
                let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"QueryInterface for the newest interface of the kind\")]\n        // SAFETY: `{}` names the interface `{table}` lays out.", self.iid(newest));
                let _ = writeln!(text, "        if let Some(object) = unsafe {{ unknown.query::<{table}>(&{}) }} {{", self.iid(newest));
                let _ = writeln!(text, "            return Some({enum_path}::{}({system} {{ object, api: PhantomData{} }}));\n        }}", k.name, self.new_fields(kind));
            }
            let _ = writeln!(text, "        None\n    }};\n    body()\n}}\n");
        }
        // The descriptor line (src/api.rs `Exception::Descriptors`): the device that made each object, and a heap's record.
        if let Some((device_kind, heap_kind)) = self.descriptor_kinds(api)
            && g.needs_unknown.borrow().contains(&api)
            && let Some(Exception::Descriptors { start, gpu_start, increment, made_by, desc, .. }) = g.descriptors_line()
        {
            let enum_path = format!("{}::UnknownObject", alias(spec));
            let device_table = self.device_table(device_kind);
            let _ = writeln!(text, "/// Records the device in a heap, or an object whose methods take descriptors, that one of its methods made (the\n/// descriptor line, src/api.rs): a descriptor is passed to the system only for a call of its heap's own device.");
            let _ = writeln!(text, "fn made_by_device<A: System>(made: {enum_path}<A>, device: &ForeignObject<{device_table}>) -> {enum_path}<A> {{\n    match made {{");
            for kind in self.descriptor_device_kinds(api) {
                let kind_name = &g.kinds[kind].name;
                let _ = writeln!(text, "        {enum_path}::{kind_name}(mut object) => {{\n            object.device = Some(std::sync::Arc::new(device.clone()));\n            {enum_path}::{kind_name}(object)\n        }}");
            }
            let _ = writeln!(text, "        other => other,\n    }}\n}}\n");
            let slot_of = |place: &str| self.entry_named(place).unwrap_or_default();
            let heap_name = &g.kinds[heap_kind].name;
            // The description's type: what `desc` of the making method points at.
            let desc_path = g.described_by(made_by, desc).map(|of| self.record_path(&of)).unwrap_or_default();
            let _ = writeln!(text, "/// Records in a heap made with `desc` where the system's descriptors start (and, shader visible, its GPU descriptors) and\n/// the device's increment for its type (the descriptor line, src/api.rs); a heap whose start the system answers as zero\n/// gets no record, and no descriptor of it passes.");
            let _ = writeln!(text, "fn record_heap<A: System>(made: {enum_path}<A>, device: &ForeignObject<{device_table}>, desc: &{desc_path}) -> {enum_path}<A> {{");
            let _ = writeln!(text, "    let {enum_path}::{heap_name}(mut heap) = made else {{ return made; }};");
            let _ = writeln!(text, "    let mut start = Aligned::<{{ size_of::<usize>() }}>::default();");
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{start}, called out\")]\n    // SAFETY: a live object whose table holds `{start}` where the metadata orders it; the structure it returns by value (one SIZE_T) is written to our buffer, which it is passed.");
            let _ = writeln!(text, "    let _ = unsafe {{ (heap.object.entry_points().{})(heap.object.raw(), start.0.as_mut_ptr()) }};", slot_of(start));
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{increment}, called out\")]\n    // SAFETY: a live object whose table holds `{increment}` where the metadata orders it; a heap type by value.");
            let _ = writeln!(text, "    let increment = unsafe {{ (device.entry_points().{})(device.raw(), desc.type_.0) }};", slot_of(increment));
            let _ = writeln!(text, "    let mut gpu_start = Aligned::<{{ size_of::<u64>() }}>::default();\n    if crate::heaps::shader_visible(desc) {{");
            let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"{gpu_start}, called out\")]\n        // SAFETY: a live object whose table holds `{gpu_start}` where the metadata orders it; the structure it returns by value (one UINT64) is written to our buffer, which it is passed.");
            let _ = writeln!(text, "        let _ = unsafe {{ (heap.object.entry_points().{})(heap.object.raw(), gpu_start.0.as_mut_ptr()) }};\n    }}", slot_of(gpu_start));
            let _ = writeln!(text, "    heap.descriptors = crate::heaps::HeapRecord::new(desc, get_usize(&start.0, usize::MIN), get_u64(&gpu_start.0, usize::MIN), increment).map(std::sync::Arc::new);
    {enum_path}::{heap_name}(heap)
}}
");
            // The GPU address line (src/api.rs `Exception::Addresses`): a buffer's record.
            if let Some((_, resource_kind)) = self.address_kinds(api)
                && let Some(Exception::Addresses { address, made_by, desc, .. }) = g.addresses_line()
            {
                let resource_name = &g.kinds[resource_kind].name;
                let desc_path = g.described_by(made_by, desc).map(|of| self.record_path(&of)).unwrap_or_default();
                let _ = writeln!(text, "/// Records in a resource made with `desc` the system's GPU address of a buffer and its width (the GPU address line,\n/// src/api.rs); a resource that is no buffer (whose address d3d12.h answers as zero), or whose address the system\n/// answers as zero, gets no record, and no address of it passes.");
                let _ = writeln!(text, "fn record_buffer<A: System>(made: {enum_path}<A>, desc: &{desc_path}) -> {enum_path}<A> {{");
                let _ = writeln!(text, "    let {enum_path}::{resource_name}(mut resource) = made else {{ return made; }};");
                let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{address}, called out\")]\n    // SAFETY: a live object whose table holds `{address}` where the metadata orders it; it takes nothing and returns a UINT64.");
                let _ = writeln!(text, "    let start = unsafe {{ (resource.object.entry_points().{})(resource.object.raw()) }};", slot_of(address));
                let _ = writeln!(text, "    resource.buffer = crate::buffers::BufferRecord::new(desc, start).map(std::sync::Arc::new);\n    {enum_path}::{resource_name}(resource)\n}}\n");
            }
        }
        // The trait every API value of the calling glue meets: its kinds are this crate's object types.
        let mut bindings: Vec<String> = own_kinds.iter().map(|&k| format!("{} = System{}<Self>", g.kinds[k].name, g.kinds[k].name)).collect();
        for exception in spec.exceptions {
            if let Exception::BoundObject { name, .. } = exception {
                bindings.push(format!("{name}: Adopt"));
            }
        }
        // Memory a Map lends (an exception line), once for the API.
        if spec.exceptions.iter().any(|exception| matches!(exception, Exception::Lent { .. } | Exception::Mapped { .. })) {
            bindings.push("Mapped = ForeignLent".to_string());
        }
        let supers: Vec<String> = g.supertraits[api].iter().map(|&other| format!("{}::System", direct_alias(g.apis[other].folder))).collect();
        if spec.top_trait.is_some() {
            let mut bound = format!("{top}<{}>", bindings.join(NAME_LIST_SEPARATOR));
            for s in &supers {
                bound.push_str(&format!(" + {s}"));
            }
            let _ = writeln!(text, "/// An API value whose objects are the C side's: every kind is this crate's object type.\npub trait System: {bound} {{}}\n");
        }
        // Each kind's traits.
        for &kind in &own_kinds {
            let k = &g.kinds[kind];
            let name = format!("System{}", k.name);
            let traits = g.kind_traits(k);
            // Each trait once per type: a face's chain may share bases with the kind's or another face's.
            let mut implemented: Vec<Key> = traits.clone();
            for interface_key in &traits {
                text.push_str(&self.trait_head(interface_key, &HEAD, &name));
                let slots = self.slots(interface_key);
                for slot in slots.iter().filter(|slot| self.own_method(slot, interface_key)) {
                    let place = names::path(&interface_key.1, &slot.method.name);
                    let (inputs, result) = self.trait_signature(slot.method, api, API_OF_AN_OBJECT, &place);
                    text.push_str(&self.calling_method(slot.method, slot.glued.as_ref(), &Self::method_name(slot.method), &inputs, &result, "self.object", &slot.name, true, API_PARAMETER, &place, None));
                }
                let _ = writeln!(text, "}}\n");
            }
            // The interfaces of another API the kind's objects also answer.
            let faces = g.face_keys(k);
            for face in &faces {
                let face_api = g.interface_api[face];
                let face_table = if face_api == api { format!("{}Table", g.trait_names[face]) } else { format!("{}::{}Table", direct_alias(g.apis[face_api].folder), g.trait_names[face]) };
                let face_iid = self.iid(face);
                for interface_key in self.chain(face) {
                    if implemented.contains(&interface_key) {
                        continue;
                    }
                    implemented.push(interface_key.clone());
                    text.push_str(&self.trait_head(&interface_key, &HEAD, &name));
                    let saved = self.current.replace(face_api);
                    let slots = self.slots(face);
                    for slot in slots.iter().filter(|slot| self.own_method(slot, &interface_key)) {
                        let place = names::path(&interface_key.1, &slot.method.name);
                        // The face's trait names its own API's types (its UnknownRef, its Object enums).
                        let (inputs, result) = self.trait_signature(slot.method, face_api, API_OF_AN_OBJECT, &place);
                        self.current.set(saved);
                        text.push_str(&self.calling_method(slot.method, slot.glued.as_ref(), &Self::method_name(slot.method), &inputs, &result, "self.object", &slot.name, true, API_PARAMETER, &place, Some((&face_table, &face_iid))));
                        self.current.set(face_api);
                    }
                    self.current.set(saved);
                    let _ = writeln!(text, "}}\n");
                }
            }
        }
        // The API value: the library's exports, and the libraries of the APIs it extends.
        if let Some(top_name) = spec.top_trait {
            let name = format!("System{top_name}");
            let mut fields = Vec::new();
            if !exports.is_empty() {
                fields.push(("library".to_string(), "Library".to_string()));
            }
            let _ = writeln!(text, "/// The C side's library, as an implementation of the API's top-level trait and of those it extends.");
            if fields.is_empty() {
                let _ = writeln!(text, "pub struct {name};\n");
            } else {
                let _ = writeln!(text, "pub struct {name} {{");
                for (field, ty) in &fields {
                    let _ = writeln!(text, "    {field}: {ty},");
                }
                let _ = writeln!(text, "}}\n\nimpl {name} {{");
                let parameters: Vec<String> = fields.iter().map(|(f, t)| format!("{f}: {t}")).collect();
                let names_list: Vec<String> = fields.iter().map(|(f, _)| f.clone()).collect();
                let _ = writeln!(text, "    /// Returns the API over the C side's library.\n    ///\n    /// # Safety\n    /// Each entry is the library's own export of that name, which takes the parameters its metadata gives.");
                let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"the promise that each entry is the library's export\")]");
                let _ = writeln!(text, "    pub unsafe fn new({}) -> {name} {{\n        {name} {{ {} }}\n    }}\n}}\n", parameters.join(NAME_LIST_SEPARATOR), names_list.join(NAME_LIST_SEPARATOR));
            }
            let mut top_bindings: Vec<String> = own_kinds.iter().map(|&k| format!("    type {} = System{}<Self>;", g.kinds[k].name, g.kinds[k].name)).collect();
            top_bindings.extend(self.bound_names(api, api).into_iter().map(|(name, kind)| format!("    type {name} = System{}<Self>;", g.kinds[kind].name)));
            // Memory a Map lends (an exception line), once for the API.
            if spec.exceptions.iter().any(|exception| matches!(exception, Exception::Lent { .. } | Exception::Mapped { .. })) {
                top_bindings.push("    type Mapped = ForeignLent;".to_string());
            }
            let _ = writeln!(text, "impl {top} for {name} {{\n{}\n", top_bindings.join(LINE_BREAK));
            for function in functions {
                let (rust_name, inputs, result) = self.export_signature(function, api);
                let glued = exports.iter().find(|(n, _)| *n == snake(&function.name)).map(|(_, g)| *g);
                text.push_str(&self.calling_method(function, glued, &rust_name, &inputs, &result, "self.library", &snake(&function.name), false, API_ITSELF, &function.name, None));
            }
            let _ = writeln!(text, "}}\n\nimpl System for {name} {{}}\n");
            // The APIs this one extends, with their kinds from their own direct crates.
            for &other in &g.supertraits[api] {
                let folder = &g.apis[other].folder;
                let other_top = g.outside_top_path(other);
                let other_direct = direct_alias(folder);
                let mut lines: Vec<String> = g.kinds_of(other).map(|k| format!("    type {} = {other_direct}::System{}<Self>;", g.kinds[k].name, g.kinds[k].name)).collect();
                lines.extend(self.bound_names(other, api).into_iter().map(|(name, kind)| format!("    type {name} = System{}<Self>;", g.kinds[kind].name)));
                let mut other_functions = String::new();
                let other_spec = g.apis[other];
                let mut listed: Vec<&Method> = g
                    .read
                    .functions
                    .iter()
                    .filter(|((namespace, _), _)| other_spec.namespaces.contains(&namespace.as_str()))
                    .map(|(_, function)| function)
                    .filter(|function| other_spec.library.is_some_and(|library| function.library.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(library))))
                    .filter(|function| other_spec.only.is_empty() || other_spec.only.contains(&function.name.as_str()))
                    .collect();
                listed.sort_by(|a, b| a.name.cmp(&b.name));
                for function in listed {
                    other_functions.push_str(&self.other_export_text(function, other));
                }
                let _ = writeln!(text, "impl {other_top} for {name} {{\n{}\n{other_functions}}}\n", lines.join(LINE_BREAK));
                let _ = writeln!(text, "impl {other_direct}::System for {name} {{}}\n");
            }
        }
        text
    }
}

use crate::names::{self, LINE_BREAK, LINE_END, NAME_LIST_SEPARATOR, PATH_SEPARATOR, REFERENCE_SUFFIX};
use crate::rust_types::{self, API_ITSELF, API_OF_AN_OBJECT, API_PARAMETER, DEFAULT_VALUE, GENERIC_OPEN, NONE_TEXT, OPTION_START, REFERENCE, RESULT_START, STRUCTURES_MODULE, UNIT};

/// The calling glue's record of the system's memory lent by Map, until its Unmap: by context, resource and subresource.
const LENT_BOOKKEEPING: &str = r#"/// The system's memory each Map lent and no Unmap has ended, by context, resource and subresource; none while a Map of
/// it is under way.
static FOREIGN_LENT: std::sync::Mutex<Vec<((usize, usize, u32), Option<ForeignLent>)>> = std::sync::Mutex::new(Vec::new());

/// A subresource held busy while the system's Map runs, freed when this drops unless settled.
struct PendingLent((usize, usize, u32));

impl PendingLent {
    /// Marks the subresource busy, or returns none when it is lent or busy.
    fn reserve(key: (usize, usize, u32)) -> Option<PendingLent> {
        let mut held = FOREIGN_LENT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if held.iter().any(|(other, _)| *other == key) {
            return None;
        }
        held.push((key, None));
        Some(PendingLent(key))
    }

    /// Records the memory lent, until the Unmap that ends it.
    fn settle(self, lent: ForeignLent) {
        let mut held = FOREIGN_LENT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(entry) = held.iter_mut().find(|(other, _)| *other == self.0) {
            entry.1 = Some(lent);
        }
        drop(held);
        core::mem::forget(self);
    }
}

impl Drop for PendingLent {
    fn drop(&mut self) {
        let removed = {
            let mut held = FOREIGN_LENT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
            held.iter().position(|(other, _)| *other == self.0).map(|at| held.swap_remove(at))
        };
        drop(removed);
    }
}

/// Returns how many subresources the system has lent through this glue and no Unmap has ended, which a test reads.
pub fn foreign_lent_outstanding() -> usize {
    FOREIGN_LENT.lock().unwrap_or_else(std::sync::PoisonError::into_inner).len()
}

/// Takes the memory lent for the subresource, which the caller revokes before the system's Unmap.
fn end_foreign_lent(key: (usize, usize, u32)) -> Option<ForeignLent> {
    let mut held = FOREIGN_LENT.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let at = held.iter().position(|(other, lent)| *other == key && lent.is_some())?;
    held.swap_remove(at).1
}

"#;

/// Returns whether the count at `count` keeps its argument (an exception line's keep value, src/api.rs `CountRange`).
///
/// The list it counts is then optional, none passed as null.
fn count_kept(glued: &Glued, count: usize) -> bool {
    glued.ranges.iter().any(|(c, _, _, keep, _)| *c == count && keep.is_some())
}

/// Returns whether the part named `name` is a value passed as a newtype (its number is the newtype's field).
fn newtype_value(glued: &Glued, name: &str) -> bool {
    glued.parts.iter().any(|(n, part)| n == name && matches!(part, Part::Value { form: super::ValueForm::Newtype, .. }))
}

#[cfg(test)]
mod placed_tests {
    use std::collections::BTreeSet;

    use super::super::{api_in, coded_of, writing};
    use super::NAME_LIST_SEPARATOR;
    use crate::emit::Key;

    const REFUSED: &str = "return Err(E_INVALIDARG);";

    /// Checks which kinds the Direct3D 12 glue judges by their device: every kind of the API but the device's, and none of another API.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/nn-d3d12-id3d12devicechild>: each is "a child of" the device that made it.)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn every_child_of_a_device_is_judged_by_it() {
        writing("direct3d-12", |writer| {
            let api = api_in(writer, "direct3d-12");
            let judged: BTreeSet<&str> = writer.descriptor_device_kinds(api).into_iter().map(|kind| writer.g.kinds[kind].name.as_str()).collect();
            assert_eq!(judged, BTreeSet::from(["CommandAllocator", "CommandQueue", "DescriptorHeap", "Fence", "GraphicsCommandList", "PipelineState", "QueryHeap", "Resource", "RootSignature"]));
            assert!(writer.descriptor_device_kinds(api_in(writer, "direct3d-11")).is_empty());
            let name = |kind: usize| writer.g.kinds[kind].name.as_str();
            assert_eq!(writer.descriptor_kinds(api).map(|(device, heap)| [name(device), name(heap)]), Some(["Device", "DescriptorHeap"]));
            assert_eq!(writer.address_kinds(api).map(|(device, resource)| [name(device), name(resource)]), Some(["Device", "Resource"]));
        });
    }

    /// Checks what the calling glue holds beside each kind of object: the device that made it, and a heap's and a buffer's record; none for the device.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_is_held_with_its_maker_and_its_record() {
        writing("direct3d-12", |writer| {
            let kinds = ["ID3D12Device", "ID3D12Fence", "ID3D12DescriptorHeap", "ID3D12Resource"].map(|name| writer.g.kind_named(name).expect("a kind"));
            let fields = |kind: usize| writer.kind_fields(kind).into_iter().map(|(field, _)| field).collect::<Vec<_>>();
            assert_eq!(kinds.map(fields), [vec![], vec!["device"], vec!["device", "descriptors"], vec!["device", "buffer"]]);
            assert_eq!(kinds.map(|kind| writer.new_fields(kind)), ["", ", device: None", ", device: None, descriptors: None", ", device: None, buffer: None"]);
        });
    }

    /// Checks how the system's object is taken from the calling glue's: one of the calls' device, or of any where its kind is judged by none.
    ///
    /// Of an argument several kinds are, it is that of whichever is given.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_is_passed_only_to_its_own_device() {
        writing("direct3d-12", |writer| {
            let [fence, device] = ["ID3D12Fence", "ID3D12Device"].map(|name| writer.g.kind_named(name).expect("a kind"));
            let same = |of: &str| format!("if !crate::heaps::same_owner(held.device.as_ref().map(|device| device.raw()), {of}) {{ {REFUSED} }} ");
            assert_eq!(writer.owned_raw(&[fence], None, "ID3D12Device::CreateHeap", REFUSED), format!("{{ {}held.raw() }}", same("Some(self.object.raw())")));
            assert_eq!(writer.owned_raw(&[fence], None, "ID3D12CommandQueue::Signal", REFUSED), format!("{{ {}held.raw() }}", same("self.device.as_ref().map(|device| device.raw())")));
            assert_eq!([writer.owned_raw(&[device], None, "ID3D12CommandQueue::Signal", REFUSED), writer.owned_raw(&[], None, "ID3D12CommandQueue::Signal", REFUSED)], ["held.raw()", "held.raw()"]);
        });
        writing("direct3d-11", |writer| {
            let each = |then: &str| ["Buffer", "Texture1D", "Texture2D", "Texture3D"].map(|kind| format!("direct3d_11::ResourceRef::{kind}(object) => {then}")).join(NAME_LIST_SEPARATOR);
            assert_eq!(writer.owned_raw(&[], Some("direct3d_11::ResourceRef"), "ID3D11DeviceContext::CopyResource", REFUSED), format!("match held {{ {} }}", each("object.raw()")));
            let (raw, kept) = writer.ref_raw_and_keep("direct3d_11::ResourceRef", "resource");
            assert_eq!([raw, kept], [each("object.raw()"), each("Box::new((*object).clone())")].map(|arms| format!("match &resource {{ {arms} }}")));
        });
    }

    /// Checks the types the calling glue gives each trait of an API: its own of each kind, that of another API's crate of that API's kinds, and what a swap
    /// chain's buffer is.
    ///
    /// It is a surface by itself and a texture where Direct3D 11 is built on it
    /// (<https://learn.microsoft.com/windows/win32/api/dxgi/nf-dxgi-idxgiswapchain-getbuffer>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_kind_is_an_object_of_its_own_apis_glue() {
        let types = |folder: &str, of: &str| {
            let mut types = Vec::new();
            writing(folder, |writer| {
                let text = writer.calling(api_in(writer, folder), &[], &[]);
                let at = text.find(&format!("\nimpl {of} for System")).unwrap_or_else(|| panic!("no {of} in {folder}"));
                types = text[at..].lines().skip(2).map_while(|line| line.trim().strip_prefix("type ")).map(|line| line.trim_end_matches(';').to_string()).collect();
            });
            types
        };
        let graphics = "directx_graphics_infrastructure::DirectXGraphicsInfrastructure";
        let twelve = types("direct3d-12", "direct3d_12::Direct3D12");
        let kinds = ["CommandAllocator", "CommandQueue", "DescriptorHeap", "Device", "Fence", "GraphicsCommandList", "PipelineState", "QueryHeap", "Resource", "RootSignature"];
        assert_eq!(BTreeSet::from_iter(twelve), kinds.map(|kind| format!("{kind} = System{kind}<Self>")).into_iter().chain(["Mapped = ForeignLent".to_string()]).collect());
        let own = types("directx-graphics-infrastructure", graphics);
        assert!(own.contains(&"Buffer = SystemSurface<Self>".to_string()) && own.contains(&"Device = SystemDevice<Self>".to_string()) && !own.iter().any(|ty| ty.contains("::")), "{own:?}");
        let extended = types("direct3d-11", graphics);
        assert!(extended.contains(&"Buffer = SystemTexture2D<Self>".to_string()), "{extended:?}");
        assert!(extended.iter().filter(|ty| !ty.starts_with("Buffer ")).all(|ty| ty.contains(" = directx_graphics_infrastructure_direct::System")), "{extended:?}");
        assert_eq!(extended.len(), own.len());
    }

    /// Checks that a pointer to an object of any interface is taken from an object of each kind of the API the method is of, or from one of another
    /// implementation: `SetPrivateDataInterface` takes "a pointer to the IUnknown-based interface"
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12object-setprivatedatainterface>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_of_any_interface_is_one_of_each_kind_of_the_methods_api() {
        writing("direct3d-11", |writer| {
            for (place, alias, count) in [("ID3D11DeviceChild::SetPrivateDataInterface", "direct3d_11", 49), ("IDXGIObject::SetPrivateDataInterface", "directx_graphics_infrastructure", 16)] {
                let (interface, name) = place.split_once(super::PATH_SEPARATOR).expect("an interface and its method");
                let slots = writer.slots(writer.g.interface_named(interface).expect("an interface"));
                let slot = slots.iter().find(|slot| slot.method.name == name).expect("a method");
                let (inputs, result) = writer.trait_signature(slot.method, api_in(writer, "direct3d-11"), super::API_OF_AN_OBJECT, place);
                let text = writer.calling_method(slot.method, slot.glued.as_ref(), "set", &inputs, &result, "self.object", &slot.name, true, super::API_PARAMETER, place, None);
                let arms = |then: &str| text.matches(&format!("(object)) => {then}")).count();
                assert_eq!((arms("object.raw()"), text.matches(&format!("Some({alias}::UnknownRef::")).count()), (count, count + 1), "{place}: {text}");
            }
        });
    }

    /// Checks what the calling glue records of an object it is handed: the device that made it, and of a heap of descriptors and of a buffer where they lie.
    ///
    /// Only an object a method of the device makes is so recorded, and only where the device is called by its own interface, not through another's.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_made_is_recorded_with_its_device() {
        let recorded = |folder: &str, place: &str, face: Option<(&str, &str)>| {
            let mut lines = Vec::new();
            writing(folder, |writer| {
                let api = api_in(writer, folder);
                let (interface, name) = place.split_once(super::PATH_SEPARATOR).expect("an interface and its method");
                let key = writer.g.interface_named(interface).expect("an interface");
                let slots = writer.slots(key);
                let slot = slots.iter().find(|slot| slot.interface == *key && slot.method.name == name).expect("a method");
                assert!(slot.glued.is_some(), "{place} is carried");
                let (inputs, result) = writer.trait_signature(slot.method, api, super::API_OF_AN_OBJECT, place);
                let text = writer.calling_method(slot.method, slot.glued.as_ref(), "make", &inputs, &result, "self.object", &slot.name, true, super::API_PARAMETER, place, face);
                lines = text.lines().map(str::trim).filter(|line| line.contains(" = made_by_device(") || line.contains(" = record_")).map(str::to_string).collect();
            });
            lines
        };
        let of_its_own = |place: &str| recorded("direct3d-12", place, None);
        assert_eq!(of_its_own("ID3D12Device::CreateFence"), ["let fence = made_by_device(fence, &self.object);"]);
        assert_eq!(of_its_own("ID3D12Device::CreateDescriptorHeap"), ["let ppv_heap = made_by_device(ppv_heap, &self.object);", "let ppv_heap = record_heap(ppv_heap, &self.object, descriptor_heap_desc);"]);
        assert_eq!(of_its_own("ID3D12Device::CreateCommittedResource"), ["let ppv_resource = made_by_device(ppv_resource, &self.object);", "let ppv_resource = record_buffer(ppv_resource, desc);"]);
        assert!(recorded("direct3d-12", "ID3D12Device::CreateFence", Some(("DeviceTable", "IID"))).is_empty());
        assert!(recorded("direct3d-11", "ID3D11Device1::OpenSharedResource1", None).is_empty());
    }

    /// Checks the name of a method's entry in its interface's table, and which gives back the memory a resource's Map lends: that of the pair's Unmap.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12resource-unmap>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_maps_memory_is_given_back_by_the_entry_of_unmap() {
        writing("direct3d-12", |writer| {
            assert_eq!(["ID3D12Resource::Map", "ID3D12Resource::Unmap", "ID3D12Device::CreateFence"].map(|place| writer.mapped_until_slot(place)), [Some("resource_unmap".to_string()), Some("resource_unmap".to_string()), None]);
            assert_eq!(["ID3D11DeviceContext::Unmap", "IMadeUp::Unmap", "Unmap"].map(|place| writer.entry_named(place)), [Some("device_context_unmap".to_string()), None, None]);
        });
    }

    /// Checks how the addresses of an index buffer and of a stream output are passed to the system.
    ///
    /// Each is of a buffer of the call's device that holds what is read there; those of a stream output of no size are zero
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_stream_output_buffer_view>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_address_is_converted_with_what_is_read_there() {
        writing("direct3d-12", |writer| {
            let system = |address: &str, need: &str| format!("crate::buffers::system_buffer_address({address}.resource.buffer.as_deref(), {address}.resource.device.as_ref().map(|device| device.raw()), device, {address}.offset, {need})");
            let index = writer.addresses_converted(&coded_of(writer, "D3D12_INDEX_BUFFER_VIEW"), "view", "device");
            assert!(index.starts_with(&format!("({}).map(|a0| ", system("view.buffer_location", "u64::from(view.size_in_bytes)"))), "{index}");
            assert!(index.ends_with(" { buffer_location: a0, size_in_bytes: view.size_in_bytes, format: view.format })"), "{index}");
            let stream = writer.addresses_converted(&coded_of(writer, "D3D12_STREAM_OUTPUT_BUFFER_VIEW"), "view", "device");
            let unless_unused = |field: &str, need: &str| format!("if view.size_in_bytes == 0 {{ Some(0) }} else {{ view.{field}.as_ref().and_then(|address| {}) }}", system("address", need));
            assert!(stream.starts_with(&format!("match ({}, {},) {{ (Some(a0), Some(a1),) => Some(", unless_unused("buffer_location", "view.size_in_bytes"), unless_unused("buffer_filled_size_location", "4_u64"))), "{stream}");
            assert!(stream.ends_with(" { buffer_location: a0, size_in_bytes: view.size_in_bytes, buffer_filled_size_location: a1 }), _ => None }"), "{stream}");
        });
    }

    /// Checks that a count beside a pointer is written in its own C type: a program's length is a `SIZE_T`, a stream output's count of strides a `UINT`.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_graphics_pipeline_state_desc>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_count_beside_a_pointer_is_written_in_its_own_type() {
        writing("direct3d-12", |writer| {
            let coded = coded_of(writer, "D3D12_GRAPHICS_PIPELINE_STATE_DESC");
            let mut body = String::new();
            writer.indirect_written(&mut body, &coded, "desc", "ID3D12Device::CreateGraphicsPipelineState", REFUSED);
            let written = |label: &str| {
                let at = coded.indirect.iter().position(|item| item.label == label).unwrap_or_else(|| panic!("no {label}"));
                let line = body.lines().find(|line| line.contains(&format!("let Some(desc_{at}_count) = "))).unwrap_or_else(|| panic!("{label} is not counted: {body}"));
                (line.contains(".and_then(|count| u32::try_from(count).ok())"), body.contains(&format!("put_usize(&mut desc_bytes.0, POINTED_{}[{at}].1, desc_{at}_count);", coded.ident.to_ascii_uppercase())))
            };
            assert_eq!([written("VS.pShaderBytecode"), written("StreamOutput.pBufferStrides")], [(false, true), (true, false)]);
        });
    }

    /// Checks the function that takes over an object several kinds are: the API's own that has the interface, named from another by its crate.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_of_several_kinds_is_taken_over_by_its_own_api() {
        for (folder, named) in [("direct3d-11", "resource_object_of"), ("direct3d-12", "direct3d_11_direct::resource_object_of")] {
            writing(folder, |writer| {
                let resource: Key = writer.g.interface_named("ID3D11Resource").expect("an interface").clone();
                assert_eq!(writer.several_of(&resource), named, "from {folder}");
            });
        }
    }

    /// Checks the value that holds nothing of a handle, which is its zero, and of a structure, which is read from zero bytes.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_handle_that_holds_nothing_is_zero_and_a_structure_is_read_from_none() {
        writing("directx-graphics-infrastructure", |writer| {
            let nothing = |name: &str| writer.nothing_of_one(&writer.record_path(writer.g.read.records.keys().find(|key| key.1 == name).expect("a type"))).expect("a value");
            assert_eq!(nothing("HMONITOR"), super::DEFAULT_VALUE);
            assert!(nothing("DXGI_RATIONAL").starts_with("decode_windows_win32_graphics_dxgi_common_dxgi_rational(&[u8::MIN; size_of::<"), "{}", nothing("DXGI_RATIONAL"));
        });
    }
}

#[cfg(test)]
mod calling_rule_tests {
    use super::super::{Glued, Part, ValueForm};
    use super::{count_kept, newtype_value};

    /// Checks that a count keeps its argument only where a range of that count has a keep value.
    ///
    /// Made up: a range of the count at 1 with a keep value, and one of the count at 3 without.
    #[test]
    fn a_count_keeps_its_argument_only_where_its_own_range_has_a_keep_value() {
        let glued = Glued { parts: Vec::new(), ranges: vec![(1, 8, None, Some(0), Vec::new()), (3, 8, None, None, Vec::new())], status: true, returned: None, not_yet: None, returns_pointer: false };
        assert_eq!([0, 1, 2, 3].map(|count| count_kept(&glued, count)), [false, true, false, false]);
    }

    /// Checks that a part is a newtype value only where the part of that name is a value passed as a newtype.
    ///
    /// Made up: `kind` a newtype value, `count` a value passed as itself, `list` no value.
    #[test]
    fn a_part_is_a_newtype_value_only_where_its_own_part_is_one() {
        let value = |form| Part::Value { c: crate::rust_types::U32.to_string(), rust: crate::rust_types::U32.to_string(), form };
        let parts = vec![("kind".to_string(), value(ValueForm::Newtype)), ("count".to_string(), value(ValueForm::Same)), ("list".to_string(), Part::Count { c: crate::rust_types::U32.to_string() })];
        let glued = Glued { parts, ranges: Vec::new(), status: true, returned: None, not_yet: None, returns_pointer: false };
        assert_eq!(["kind", "count", "list", "other"].map(|name| newtype_value(&glued, name)), [true, false, false, false]);
    }

    /// Checks that a list whose count's range keeps its argument is optional: none passed as null, and the list read as empty.
    ///
    /// A list whose count has no such range is passed as it is.
    ///
    /// That holds for a list of values and a list of objects.
    ///
    /// Made up: `A::Set(list, n)`, the list at 0 counted by `n` at 1, with a range of `n` that keeps, then of another count.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_list_whose_count_keeps_its_argument_is_optional() {
        use windows_metadata::Type;
        super::super::with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            let params = ["list", "n"].map(|name| crate::metadata::Param { name: name.to_string(), ty: Type::U32, is_in: true, is_out: false, is_optional: false, attributes: Vec::new() }).to_vec();
            let method = crate::metadata::Method { name: "Set".to_string(), return_type: Type::Void, params, library: None, attributes: Vec::new() };
            let values = Part::ValuesIn { count: 1, element: Box::new(Part::Value { c: crate::rust_types::U32.to_string(), rust: crate::rust_types::U32.to_string(), form: ValueForm::Same }), size: 4, optional: false, as_option: false };
            let objects = Part::ObjectsIn { count: 1, kinds: Vec::new(), enum_path: None, optional: false };
            for (list, what) in [(values, "values"), (objects, "objects")] {
                let body = |kept_count: usize| {
                    let glued = Glued { parts: vec![("list".to_string(), list.clone()), ("n".to_string(), Part::Count { c: crate::rust_types::U32.to_string() })], ranges: vec![(kept_count, 8, None, Some(0), Vec::new())], status: false, returned: None, not_yet: None, returns_pointer: false };
                    writer.calling_method(&method, Some(&glued), "set", &[("list".to_string(), "Option<&[u32]>".to_string())], crate::rust_types::UNIT, "target", "slot", true, "A", "A::Set", None)
                };
                assert!(body(1).contains("list.unwrap_or_default()"), "{what}, its count kept: {}", body(1));
                assert!(!body(2).contains("unwrap_or_default"), "{what}, another count kept: {}", body(2));
            }
        });
    }

    /// Checks that an export's method is named with its API's function prefix stripped.
    ///
    /// Its signature follows the exception lines of the export's own name.
    ///
    /// Made up: DXGI with the function prefix `Create` and a bound object line on CreateDXGIFactory (its interface id then
    /// asked by the glue, not the caller); then DXGI as it is.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_exports_method_strips_its_prefix_and_follows_the_lines_of_its_own_name() {
        use crate::api::{Api, COMPONENT_OBJECT_MODEL, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE, Exception};
        const PREFIXED: Api = Api {
            function_prefixes: &["Create"],
            exceptions: &[Exception::BoundObject { method: "CreateDXGIFactory", name: "Factory", kind: "IDXGIFactory" }],
            ..DIRECTX_GRAPHICS_INFRASTRUCTURE
        };
        let named = |apis: &[&Api]| {
            let mut out = None;
            super::super::with_writer_of(apis, |writer| {
                let function = writer.g.read.functions.values().find(|function| function.name == "CreateDXGIFactory").expect("the export");
                let (rust_name, inputs, _) = writer.export_signature(function, 2);
                out = Some((rust_name, inputs.into_iter().map(|(name, _)| name).collect::<Vec<String>>()));
            });
            out.expect("a signature")
        };
        assert_eq!(named(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &PREFIXED]), ("dxgi_factory".to_string(), Vec::new()));
        assert_eq!(named(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE]), ("create_dxgi_factory".to_string(), vec!["riid".to_string()]));
        // A name that is a Rust keyword once the prefix is stripped takes the keyword's mark (`names::escaped`).
        let mut keyword = None;
        super::super::with_writer_of(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &PREFIXED], |writer| {
            let made_up = crate::metadata::Method { name: "CreateType".to_string(), return_type: windows_metadata::Type::Void, params: Vec::new(), library: None, attributes: Vec::new() };
            keyword = Some(writer.export_signature(&made_up, 2).0);
        });
        assert_eq!(keyword.as_deref(), Some("type_"), "CreateType with the prefix Create");
    }

    /// Checks that another library's export on this API's System answers the refusal its result can hold, each argument unused.
    ///
    /// One handing out an object, which no value can hold nothing of, fails generation naming the export.
    ///
    /// Made up: DXGI's export `MakeOutput`, of IDXGISwapChain::GetContainingOutput's one parameter (an IDXGIOutput out),
    /// returning nothing; then of no parameter, returning HRESULT, then nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn another_librarys_export_answers_its_refusal_or_fails_generation_naming_it() {
        use crate::api::{COMPONENT_OBJECT_MODEL, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE};
        super::super::with_writer_of(&[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE], |writer| {
            let g = writer.g;
            let swap_chain = g.read.interfaces.iter().find(|(key, _)| key.1 == "IDXGISwapChain").map(|(_, interface)| interface).expect("IDXGISwapChain");
            let out = swap_chain.methods.iter().find(|method| method.name == "GetContainingOutput").map(|method| method.params.clone()).expect("its method");
            let made_up = |return_type, params| crate::metadata::Method { name: "MakeOutput".to_string(), return_type, params, library: None, attributes: Vec::new() };
            let text = writer.other_export_text(&made_up(windows_metadata::Type::Void, out), 2);
            assert!(text.contains("        Default::default()\n    }"), "{text}");
            assert_eq!(writer.failures.borrow().len(), 1, "{:?}", writer.failures.borrow());
            assert!(writer.failures.borrow()[0].starts_with("PANIC BODY calling glue MakeOutput: no value that holds nothing of "), "{:?}", writer.failures.borrow());
            writer.failures.borrow_mut().clear();
            let status = g.read.functions.values().find(|function| function.name == "CreateDXGIFactory").map(|function| function.return_type.clone()).expect("an export of a status");
            let text = writer.other_export_text(&made_up(status, Vec::new()), 2);
            assert!(text.starts_with("    fn make_output(&self) -> Result<"), "{text}");
            assert!(text.contains("        Err(E_NOTIMPL)\n    }"), "{text}");
            let text = writer.other_export_text(&made_up(windows_metadata::Type::Void, Vec::new()), 2);
            assert!(text.starts_with("    fn make_output(&self) {\n"), "no result, no arrow: {text}");
            assert!(text.ends_with("this one never loads that library.\n        \n    }\n"), "no result, nothing answered: {text}");
            assert!(writer.failures.borrow().is_empty(), "{:?}", writer.failures.borrow());
        });
    }

    /// Checks that a method answers, when it does nothing, the refusal its result can hold, said in words.
    ///
    /// A status: E_NOTIMPL; no result: nothing; an optional result: no object; any other: a value that holds nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_method_doing_nothing_answers_the_refusal_its_result_can_hold() {
        super::super::with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            let answers = ["Result<u32, HResult>", crate::rust_types::UNIT, "Option<u32>", crate::rust_types::BOOL, crate::rust_types::OWNED_BYTES].map(|result| writer.refused_answer(result, "A::Get"));
            let words = |answer: &str, words: &str| (answer.to_string(), words.to_string());
            assert_eq!(
                answers,
                [
                    words("Err(E_NOTIMPL)", "E_NOTIMPL"),
                    words("", "no result (nothing done)"),
                    words(crate::rust_types::NONE_TEXT, "no object"),
                    words("false", "a value that holds nothing (`false`)"),
                    words(crate::rust_types::EMPTY_LIST, "a value that holds nothing (`Vec::new()`)"),
                ]
            );
            assert!(writer.failures.borrow().is_empty());
        });
    }
}

#[cfg(test)]
mod failure_tests {
    use windows_metadata::Type;

    use super::super::with_writer_of;
    use crate::metadata::Method;

    /// Checks that a calling glue's method answering a type it can write no value of that holds nothing fails generation.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_answer_of_no_value_that_holds_nothing_fails_generation() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            let method = Method { name: "Get".to_string(), return_type: Type::Void, params: Vec::new(), library: None, attributes: Vec::new() };
            let _ = writer.calling_method(&method, None, "get", &[], "a::structures::Unknown", "target", "slot", true, "A", "A::Get", None);
            assert_eq!(*writer.failures.borrow(), vec!["PANIC BODY calling glue A::Get: no value that holds nothing of a::structures::Unknown".to_string()]);
        });
    }

    /// Checks that no value holds nothing of a type naming an associated type (` as `), of a generic one (`<`), or of a reference.
    ///
    /// Made up: each form alone.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn no_value_holds_nothing_of_an_associated_generic_or_borrowed_type() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            for ty in ["Wrapped<<A as crate::T>::K>", "<A>::K", "&u8"] {
                assert_eq!(writer.nothing_of(ty), None, "{ty}");
            }
        });
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_tuple_holding_nothing_holds_nothing_in_each_whole_part() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL], |writer| {
            assert_eq!(writer.nothing_of("(Option<Pair<u8, u16>>, Vec<u32>)").as_deref(), Some("(None, Vec::new())"));
        });
    }
}
