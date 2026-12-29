//! The text of one API's `implementation/direct` crate.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use super::{BYTES, BYTES_HELPERS, GLUED, Glued, HELD, MEMORY_WRITE_LOGS_DEPENDENCY, MEMORY_WRITER_IMPORT, MOST_ELEMENTS, Part, RAW, VALUE, ValueForm, Writer, Writes, direct_alias, snake, upper};
use crate::api::Exception;
use crate::cheader::LINE_COMMENT_START;
use crate::emit::{FAILURE, HEADER, HELD_BYTES_TYPE, INVALID_ARGUMENT, Key, NO_INTERFACE, NO_POINTER, OUT_OF_MEMORY, alias, package};
use crate::metadata::Method;
use crate::names::{self, LINE_BREAK, LINE_END, NAME_LIST_SEPARATOR, PATH_SEPARATOR};
use crate::rust_types::{self, API_PARAMETER, BLOCK_OPEN, DEFAULT_VALUE, GENERIC_OPEN, GROUP_OPEN, NONE_TEXT, NULL_POINTER, READ_BYTES, UNIT, VOLATILE_BYTES, WRITTEN_BYTES};
use crate::tree::{DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, MANIFEST_FILE, SOURCE_FILE, TESTS_FOLDER};

/// Returns what a serving entry answers an argument it refuses with, where its method has a status and where it has none.
fn refusal(status: bool) -> &'static str {
    if status { "Err(E_INVALIDARG)" } else { NONE_TEXT }
}

/// The unit of the C side's failures the glue answers with.
const STATUS_IMPORTS: &str = "use wcontainers_component_object_model::constants::{E_FAIL, E_INVALIDARG, E_NOINTERFACE, E_NOTIMPL, E_OUTOFMEMORY, E_POINTER};";

/// How a glue implements a trait: what stands before the trait, what its types are generic over, and the API value they are of.
pub(super) struct Head {
    pub(super) implemented: &'static str,
    pub(super) generic: &'static str,
    pub(super) api: &'static str,
}

/// One entry of a C table: the slot's name and its glue, if glued.
pub(super) struct Slot<'m> {
    pub(super) interface: Key,
    pub(super) method: &'m Method,
    pub(super) name: String,
    pub(super) glued: Option<Glued>,
}

impl Writer<'_, '_> {
    pub(super) fn trait_path(&self, interface_key: &Key) -> String {
        names::path(&alias(self.g.apis[self.g.interface_api[interface_key]]), &self.g.trait_names[interface_key])
    }

    /// Returns the first lines of the trait of `interface_key` implemented for the type `object`, as `head` says.
    ///
    /// A chain's first trait names its API, but where no crate of the set has one for it.
    pub(super) fn trait_head(&self, interface_key: &Key, head: &Head, object: &str) -> String {
        let Head { implemented, generic, api } = head;
        let root = self.g.chain_root(interface_key);
        let names_it = root == *interface_key && !self.g.apiless.borrow().contains(&root);
        let api_line = if names_it { format!("    type Api = {api};\n\n") } else { String::new() };
        format!("{implemented} {} for {object}<{generic}> {{\n{api_line}", self.trait_path(interface_key))
    }

    pub(super) fn method_name(method: &Method) -> String {
        names::escaped(snake(&method.name))
    }

    /// Returns the interfaces of a chain from its first in the set to `interface_key`.
    pub(super) fn chain(&self, interface_key: &Key) -> Vec<Key> {
        let mut chain: Vec<Key> = self.g.bases_of(interface_key).into_iter().filter(|k| self.g.interface_api.contains_key(k)).collect();
        chain.reverse();
        chain
    }

    /// Returns whether `slot` is a method of `interface_key` itself that the read holds (a slice of an API keeps only some).
    pub(super) fn own_method(&self, slot: &Slot<'_>, interface_key: &Key) -> bool {
        slot.interface == *interface_key && self.g.read.interfaces[interface_key].methods.iter().any(|m| m.name == slot.method.name)
    }

    pub(super) fn slots(&self, interface_key: &Key) -> Vec<Slot<'_>> {
        let mut slots = Vec::new();
        for member in self.chain(interface_key) {
            let trait_name = &self.g.trait_names[&member];
            let kept: BTreeSet<&str> = self.g.read.interfaces[&member].methods.iter().map(|m| m.name.as_str()).collect();
            for method in self.g.all_methods.get(&member).into_iter().flatten() {
                let name = format!("{}_{}", snake(trait_name), snake(&method.name));
                let glued = if kept.contains(method.name.as_str()) {
                    match self.glue_of(method, &names::path(&member.1, &method.name)) {
                        Ok(glued) => Some(glued),
                        Err(why) => {
                            self.not_glued.borrow_mut().push(format!("{}::{}: {why}", member.1, method.name));
                            self.outcomes.borrow_mut().entry(names::path(&member.1, &method.name)).or_default().reason = Some(why);
                            None
                        }
                    }
                } else {
                    None
                };
                slots.push(Slot { interface: member.clone(), method, name, glued });
            }
        }
        slots
    }

    /// C's parameter list after `this`, and C's return type.
    pub(super) fn c_signature(&self, glued: &Glued) -> (Vec<(String, String)>, String) {
        let mut parameters = Vec::new();
        for (name, part) in &glued.parts {
            let c = match part {
                Part::Value { c, .. } | Part::Count { c } => c.clone(),
                Part::StructIn { .. } | Part::ValuesIn { .. } | Part::InitialData { .. } | Part::Riid | Part::FixedIn { .. } | Part::TextIn { .. } | Part::Upload { .. } | Part::Descriptor { by_pointer: true, .. } | Part::Descriptors { .. } => READ_BYTES.to_string(),
                // A descriptor by value: its one field, the address (a SIZE_T), as the structure crosses by value.
                Part::Descriptor { by_pointer: false, .. } => rust_types::U64.to_string(),
                // A GPU address by value: a UINT64.
                Part::Address { .. } => rust_types::U64.to_string(),
                Part::RangeFlag => rust_types::I32.to_string(),
                Part::ObjectIn { .. } | Part::UnknownIn { .. } => RAW.to_string(),
                Part::ObjectsIn { .. } => "*const Raw".to_string(),
                Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } | Part::ObjectsOut { .. } => "*mut Raw".to_string(),
                Part::ValueOut { .. } | Part::StructOut { .. } | Part::BytesOut { .. } | Part::LentOut { .. } | Part::MappedOut { .. } | Part::FixedOut { .. } | Part::ValuesOut { .. } | Part::CountByPointer => WRITTEN_BYTES.to_string(),
            };
            parameters.push((name.clone(), c));
        }
        let returned = if glued.status {
            rust_types::I32.to_string()
        } else if glued.returns_pointer {
            // d3d12.h's C form of a structure returned by value: the caller's pointer, filled and returned.
            WRITTEN_BYTES.to_string()
        } else {
            match &glued.returned {
                Some(Part::Value { c, .. }) => c.clone(),
                _ => UNIT.to_string(),
            }
        };
        (parameters, returned)
    }

    /// Returns a count of C's type as an `Option<usize>`: no conversion of a count that is already a `usize` (SIZE_T).
    ///
    /// The count is `glued`'s part at `count`, a count or a value, named `name`.
    pub(super) fn to_usize(glued: &Glued, count: usize, name: &str) -> String {
        let is_usize = matches!(glued.parts.get(count), Some((_, Part::Count { c } | Part::Value { c, .. })) if c == rust_types::USIZE);
        if is_usize { format!("Some({name})") } else { format!("usize::try_from({name}).ok()") }
    }

    pub(super) fn fn_type(&self, glued: &Glued, this: bool) -> String {
        let (parameters, returned) = self.c_signature(glued);
        let mut list: Vec<String> = if this { vec![RAW.to_string()] } else { Vec::new() };
        list.extend(parameters.into_iter().map(|(_, c)| c));
        if returned == UNIT {
            format!("unsafe extern \"system\" fn({})", list.join(NAME_LIST_SEPARATOR))
        } else {
            format!("unsafe extern \"system\" fn({}) -> {returned}", list.join(NAME_LIST_SEPARATOR))
        }
    }

    pub(super) fn convert_in(part: &Part, raw: &str) -> String {
        match part {
            Part::Value { form: ValueForm::Bool, .. } => format!("{raw} != 0"),
            Part::Value { form: ValueForm::Newtype, rust, .. } => format!("{rust}({raw})"),
            Part::Value { form: ValueForm::Guid, .. } => format!("{raw}.guid()"),
            _ => raw.to_string(),
        }
    }

    /// Returns an element of an array read from its bytes (`bytes` is an expression of a slice starting at the element).
    pub(super) fn element_read(element: &Part, bytes: &str) -> String {
        match element {
            Part::StructIn { coded, .. } => format!("decode_{}({bytes})", coded.ident),
            Part::Value { c, .. } => Self::convert_in(element, &format!("get_{c}({bytes}, usize::MIN)")),
            _ => format!("get_u32({bytes}, usize::MIN)"),
        }
    }

    /// Returns the statement writing an element of an array (`value` an expression of a reference to it) to its bytes.
    pub(super) fn element_write(element: &Part, value: &str, bytes: &str) -> String {
        match element {
            Part::StructIn { coded, .. } => format!("encode_{}({value}, {bytes});", coded.ident),
            Part::Value { c, form, .. } => {
                // A newtype's field auto-derefs; any other value is copied out of the reference.
                let value = if *form == ValueForm::Newtype { value.to_string() } else { format!("*{value}") };
                format!("put_{c}({bytes}, usize::MIN, {});", Self::convert_out(element, &value))
            }
            _ => String::new(),
        }
    }

    pub(super) fn convert_out(part: &Part, value: &str) -> String {
        match part {
            Part::Value { form: ValueForm::Bool, .. } => format!("i32::from({value})"),
            Part::Value { form: ValueForm::Newtype, .. } => format!("{value}.0"),
            Part::Value { form: ValueForm::Guid, .. } => format!("{}::of(&{value})", super::GUID_ABI),
            _ => value.to_string(),
        }
    }

    // ---- The serving glue.


    /// Returns one serving entry: `this` is the bound on the object's type, or none for an export (whose module is `M`).
    fn serving_entry(&self, fn_name: &str, method: &Method, glued: &Glued, bound: Option<&str>, top: &str, place: &str) -> String {
        let (parameters, returned) = self.c_signature(glued);
        // Every ask of the implementation is made through the model of this entry, by value (src/trust.rs).
        let model = crate::trust::Model::new(&self.g.asked, format!("serving glue {place} ({fn_name})"));
        let api_type = if bound.is_some() { "V::Api" } else { "M" };
        let top_of_api = self.g.outside_top_path(self.current.get());
        // The role `this` plays for an object it relates to: its kind's name (none for an abstract base, a child).
        let this_role = place.split(PATH_SEPARATOR).next().and_then(|interface| self.g.kind_of.iter().find(|(k, _)| k.1 == interface)).map(|(_, &kind)| self.g.kinds[kind].name.clone());
        let status = glued.status;
        let fail = |expression: &str, code: &str| if status { format!("{expression}.ok_or({code})?") } else { format!("{expression}?") };
        let mut c_list: Vec<String> = Vec::new();
        if bound.is_some() {
            c_list.push("this: Raw".to_string());
        }
        c_list.extend(parameters.iter().map(|(name, c)| format!("{name}: {c}")));
        let mut text = String::new();
        let generic = match bound {
            Some(bound) => format!("V: {bound}"),
            None => format!("M: {top}"),
        };
        let returns = if returned == UNIT { String::new() } else { format!(" -> {returned}") };
        let _ = writeln!(text, "/// `{place}` as the C side calls it.\n///\n/// # Safety\n/// Every pointer is what the metadata describes for this entry: a pointer of ours or of the C side's, or null.");
        let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{place}, which the C side calls\")]");
        let _ = writeln!(text, "pub unsafe extern \"system\" fn {fn_name}<{generic}>({}){returns} {{", c_list.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(text, "    #[deny(unsafe_code)]\n    let body = move || {{");
        let mut inner = String::new();
        // Required out-parameters must be writable before anything else is judged or made: a null one is answered
        // E_POINTER first, whatever the other arguments are.
        let mut refused_null: Vec<String> = Vec::new();
        for ((name, part), param) in glued.parts.iter().zip(&method.params) {
            if matches!(part, Part::ObjectOut { .. } | Part::ValueOut { .. } | Part::StructOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. }) && !param.is_optional && status {
                let _ = writeln!(inner, "            if {name}.is_null() {{ return Err(E_POINTER); }}");
                refused_null.push(name.clone());
            }
        }
        // Before the call: the bytes each array out takes, from the count C passed (or the room a count by pointer
        // holds), none past the glue's limit; then nothing of it is written. Each count is judged against the limit once,
        // however many arrays it counts (one comparison per count, which a test reaches at and one past the limit).
        let mut pre = String::new();
        let mut limited_out: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        for ((name, part), _) in glued.parts.iter().zip(&method.params) {
            let (count, size, by_pointer) = match part {
                Part::ValuesOut { count, size, by_pointer, .. } => (*count, size.to_string(), *by_pointer),
                Part::ObjectsOut { count, .. } => (*count, "size_of::<usize>()".to_string(), false),
                _ => continue,
            };
            let count_name = &glued.parts[count].0;
            let count_metadata = &method.params[count].name;
            let first = limited_out.insert(count);
            if by_pointer {
                if first {
                    let _ = writeln!(pre, "    let mut {count_name}_room = [u8::MIN; 4];");
                    let _ = writeln!(pre, "    #[expect(unsafe_code, reason = \"{place}: {count_metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(pre, "    // SAFETY: the metadata's `{count_metadata}` is a UINT in and out: four bytes, readable for the call, or null.");
                    let _ = writeln!(pre, "    let {count_name}_read = unsafe {{ read_bytes({count_name}, &mut {count_name}_room) }};");
                    let _ = writeln!(pre, "    let {count_name}_most: Option<usize> = usize::try_from(get_u32(&{count_name}_room, usize::MIN)).ok().filter(|room| *room <= {MOST_ELEMENTS});");
                }
                let bytes = super::times("room", &size);
                let _ = writeln!(pre, "    let {name}_length: Option<usize> = if !{count_name}_read {{ None }} else if {name}.is_null() {{ Some(0) }} else {{ {count_name}_most.map(|room| {bytes}) }};");
            } else {
                if first {
                    let _ = writeln!(pre, "    let {count_name}_most: Option<usize> = {}.filter(|count| *count <= {MOST_ELEMENTS});", Self::to_usize(glued, count, count_name));
                }
                let bytes = super::times("count", &size);
                let _ = writeln!(pre, "    let {name}_length: Option<usize> = {count_name}_most.map(|count| {bytes});");
            }
            let _ = writeln!(inner, "            let {name}_length = {};", fail(&format!("{name}_length"), INVALID_ARGUMENT));
        }
        let this_lookup = match bound {
            Some(_) => format!("let found = {};", fail("object::<V>(KEY, this.addr())", NO_POINTER)),
            None => format!("let found = {};", fail("module::<M>()", FAILURE)),
        };
        // A getter whose object stays the same (an exception line): answered again below from what the glue recorded.
        let kept = self.g.exceptions().any(|exception| matches!(exception, Exception::Kept { getter, .. } if *getter == place));
        let _ = writeln!(inner, "            {this_lookup}");
        // Counts past the header's range are refused before any array is read; a keep value reads none.
        let refused = refusal(status);
        let mut kept_by: std::collections::BTreeMap<usize, String> = std::collections::BTreeMap::new();
        for (count, most, start, keep, keeps) in &glued.ranges {
            let count_name = &glued.parts[*count].0;
            let keep_test = keep.map_or("false".to_string(), |keep| format!("{count_name} == {keep:#x}"));
            let _ = writeln!(inner, "            let {count_name}_keep = {keep_test};");
            let span = match start {
                Some(start) => format!("{}.checked_add({count_name}).is_none_or(|end| end > {most})", glued.parts[*start].0),
                None => format!("{count_name} > {most}"),
            };
            let _ = writeln!(inner, "            if !{count_name}_keep && {span} {{ return {refused}; }}");
            if keep.is_some() {
                for (position, (_, part)) in glued.parts.iter().enumerate() {
                    if matches!(part, Part::ValuesIn { count: c, .. } | Part::ObjectsIn { count: c, .. } if c == count) || keeps.contains(&position) {
                        kept_by.insert(position, format!("{count_name}_keep"));
                    }
                }
            }
        }
        let mut args = Vec::new();
        let mut outs: Vec<(String, &Part, String)> = Vec::new();
        // Whether the call's device is bound yet (`call_device`), for a descriptor's judgment.
        let mut call_device = false;
        // The counts of arrays in already judged against the glue's limit (once each, however many arrays they count); a
        // count the header's range bounds (an exception line, refused above) needs no limit of the glue's.
        let mut limited_in: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
        let mut count_in = |inner: &mut String, name: &str, count: usize| {
            let count_name = &glued.parts[count].0;
            let usize_of = Self::to_usize(glued, count, count_name);
            let Some(most) = super::count_limit(glued, count) else {
                let _ = writeln!(inner, "            let {name}_count = {};", fail(&usize_of, INVALID_ARGUMENT));
                return;
            };
            // A count that also counts an array out was judged once above (`pre`, the same limit: `count_limit` gives the
            // element limit to a count of any array out); its judgment is taken, not made again.
            if limited_out.contains(&count) && limited_in.insert(count) {
                let _ = writeln!(inner, "            let {count_name}_most = {};", fail(&format!("{count_name}_most"), INVALID_ARGUMENT));
            } else if limited_in.insert(count) {
                let _ = writeln!(inner, "            let {count_name}_most = {};", fail(&format!("{usize_of}.filter(|count| *count <= {most})"), INVALID_ARGUMENT));
            }
            let _ = writeln!(inner, "            let {name}_count = {count_name}_most;");
        };
        // The descriptions judged by the header's ranges as soon as they were read (an exception line), not again below.
        let mut judged_early: Vec<String> = Vec::new();
        for ((name, part), param) in glued.parts.iter().zip(&method.params) {
            let metadata = &param.name;
            match part {
                Part::Value { .. } => {
                    let _ = writeln!(inner, "            let {name} = {};", Self::convert_in(part, name));
                    args.push(name.clone());
                }
                Part::Count { .. } => {}
                Part::StructIn { optional, coded } => {
                    let _ = writeln!(inner, "            let mut {name}_bytes = [u8::MIN; size_of::<{}>()];", coded.mirror);
                    let _ = writeln!(inner, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "            // SAFETY: the metadata's `{metadata}` is `In` and `Const`: one `{}` of {} bytes, readable for the call.", coded.path.rsplit(PATH_SEPARATOR).next().unwrap_or(""), coded.size);
                    let _ = writeln!(inner, "            let {name}_read = unsafe {{ read_bytes({name}, &mut {name}_bytes) }};");
                    let _ = writeln!(inner, "            let {name} = {name}_read.then(|| decode_{}(&{name}_bytes));", coded.ident);
                    if !coded.addresses.is_empty() {
                        // Its GPU addresses (the GPU address line): each judged as one by value is, then the structure as the
                        // trait holds it.
                        self.bind_call_device(&mut inner, place, &mut call_device);
                        let judged = self.addresses_judged(coded, VALUE);
                        let built = self.addresses_built(coded, VALUE, HELD);
                        if *optional {
                            // (Read is false only for null, which is none: `read_bytes`.)
                            let _ = writeln!(inner, "            let {name}_held = match &{name} {{ None => None, Some(value) => Some({}) }};", fail(&judged, INVALID_ARGUMENT));
                            let _ = writeln!(inner, "            let {name} = {name}.as_ref().zip({name}_held.as_ref()).map(|(value, held)| {built});");
                            args.push(format!("{name}.as_ref()"));
                        } else {
                            let (value, held) = (format!("{name}_value"), format!("{name}_held"));
                            let _ = writeln!(inner, "            let {value} = {};", fail(name, INVALID_ARGUMENT));
                            let _ = writeln!(inner, "            let {held} = {};", fail(&self.addresses_judged(coded, &value), INVALID_ARGUMENT));
                            let _ = writeln!(inner, "            let {name} = {};", self.addresses_built(coded, &value, &held));
                            args.push(format!("&{name}"));
                        }
                    } else if !coded.indirect.is_empty() {
                        // Its fields that point at memory of its own, or are objects (src/glue.rs `Indirect`; a structure
                        // given, never optional): each followed once.
                        let _ = writeln!(inner, "            let mut {name} = {};", fail(name, INVALID_ARGUMENT));
                        self.indirect_read(&mut inner, coded, name, place, metadata, api_type, status);
                        args.push(format!("&{name}"));
                    } else if *optional {
                        // (Read is false only for null, which is none: `read_bytes`.)
                        // A description the header's ranges judge (an exception line) is judged as soon as it is read, so
                        // that nothing it counts is read past those ranges.
                        if let Some(rule) = self.g.checked_rule(place, metadata) {
                            let _ = writeln!(inner, "            if {name}.as_ref().is_some_and(|value| !crate::lengths::{rule}(value)) {{ return {}; }}", refusal(status));
                            judged_early.push(name.clone());
                        }
                        args.push(format!("{name}.as_ref()"));
                    } else {
                        let _ = writeln!(inner, "            let {name} = {};", fail(name, INVALID_ARGUMENT));
                        if let Some(rule) = self.g.checked_rule(place, metadata) {
                            let _ = writeln!(inner, "            if !crate::lengths::{rule}(&{name}) {{ return {}; }}", refusal(status));
                            judged_early.push(name.clone());
                        }
                        args.push(format!("&{name}"));
                    }
                }
                Part::ObjectIn { optional, kinds, enum_path } => {
                    let lookup = match enum_path {
                        Some(path) => {
                            let held = format!("{}Found", path.rsplit(PATH_SEPARATOR).next().unwrap_or(""));
                            format!("{held}::<{api_type}>::find({name}.addr())")
                        }
                        None => format!("object::<{}>(KEY, {name}.addr())", self.kind_type(kinds[0], api_type)),
                    };
                    let get = if enum_path.is_some() { "get()" } else { "value()" };
                    let position = glued.parts.iter().position(|(n, _)| n == name).unwrap_or(usize::MAX);
                    let owner = self.argument_owner(kinds, enum_path.is_some(), place, status);
                    if let Some(keep) = kept_by.get(&position) {
                        let _ = writeln!(inner, "            let {name}_found = if {keep} || {name}.is_null() {{ None }} else {{ Some({}) }};", fail(&lookup, INVALID_ARGUMENT));
                        if let Some((owned, refused)) = &owner {
                            let _ = writeln!(inner, "            if let Some(held) = &{name}_found && !{owned} {{ {refused} }}");
                        }
                        args.push(format!("{name}_found.as_ref().map(|held| held.{get})"));
                    } else if *optional {
                        let _ = writeln!(inner, "            let {name}_found = if {name}.is_null() {{ None }} else {{ Some({}) }};", fail(&lookup, INVALID_ARGUMENT));
                        if let Some((owned, refused)) = &owner {
                            let _ = writeln!(inner, "            if let Some(held) = &{name}_found && !{owned} {{ {refused} }}");
                        }
                        args.push(format!("{name}_found.as_ref().map(|held| held.{get})"));
                    } else {
                        let _ = writeln!(inner, "            let {name}_found = {};", fail(&lookup, INVALID_ARGUMENT));
                        if let Some((owned, refused)) = &owner {
                            let _ = writeln!(inner, "            {{ let held = &{name}_found; if !{owned} {{ {refused} }} }}");
                        }
                        args.push(format!("{name}_found.{get}"));
                    }
                }
                Part::ValuesIn { count, element, size, optional, as_option } => {
                    if *as_option {
                        let _ = writeln!(inner, "            let {name}_absent = {name}.is_null();");
                    }
                    let position = glued.parts.iter().position(|(n, _)| n == name).unwrap_or(usize::MAX);
                    let keep = kept_by.get(&position).cloned();
                    if let Some(keep) = &keep {
                        // Kept, or an optional array the caller passes as null (pUAVInitialCounts' `_In_opt_`): none.
                        let absent = if *optional { format!("{keep} || {name}.is_null()") } else { keep.clone() };
                        let _ = writeln!(inner, "            let {name}: Option<Vec<_>> = if {absent} {{ None }} else {{ Some({{");
                    }
                    count_in(&mut inner, name, *count);
                    let empty = if *optional { format!("{name}_count == 0 || {name}.is_null()") } else { format!("{name}_count == 0") };
                    let _ = writeln!(inner, "            let {name}_bytes = if {empty} {{ Some(Vec::new()) }} else {{");
                    let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "                // SAFETY: the metadata's `NativeArrayInfo` names `{}` as the count of `{metadata}`: that many elements of {size} bytes, readable for the call.", method.params[*count].name);
                    let _ = writeln!(inner, "                unsafe {{ read_only_at({name}, {}) }}\n            }};", super::times(&format!("{name}_count"), &super::size_text(element, *size)));
                    let read = Self::element_read(element, "element");
                    let chunk = super::size_argument(element, *size);
                    if let Part::StructIn { coded, .. } = element.as_ref()
                        && let Some(selected) = &coded.selected
                    {
                        // Each element's member, picked by its field (the selected-union line): a value that picks none
                        // refuses the call; each object of the member null, or one of the serving glue's of its kind (of
                        // the call's device where the descriptor line judges the kind by its device), held while the
                        // elements borrow it.
                        let kind_type = self.kind_type(selected.kind, api_type);
                        let ident = &coded.ident;
                        let _ = writeln!(inner, "            let {name}_read = {};", fail(&bytes_of(name), INVALID_ARGUMENT));
                        let _ = writeln!(inner, "            let {name}_elements = {name}_read.as_chunks::<{chunk}>().0;");
                        let _ = writeln!(inner, "            let mut {name}_found = Vec::new();");
                        let _ = writeln!(inner, "            let mut {name}: Vec<_> = {};", fail(&format!("{name}_elements.iter().map(|element| decode_{ident}(element)).collect::<Option<Vec<_>>>()"), INVALID_ARGUMENT));
                        let _ = writeln!(inner, "            for (element, value) in {name}_elements.iter().zip(&{name}) {{");
                        let _ = writeln!(inner, "                for (at, _) in objects_of_{ident}(value) {{");
                        let _ = writeln!(inner, "                    let address = get_usize(element, at);");
                        let _ = writeln!(inner, "                    let object = if address == usize::MIN {{ None }} else {{ Some({}) }};", fail(&format!("object::<{kind_type}>(KEY, address)"), INVALID_ARGUMENT));
                        if self.descriptor_device_kinds(self.current.get()).contains(&selected.kind) {
                            let refused = refusal(status);
                            let _ = writeln!(inner, "                    if object.as_ref().is_some_and(|held| !crate::heaps::owned_by(held, {}.as_ref())) {{ return {refused}; }}", self.call_device_now(place));
                        }
                        let _ = writeln!(inner, "                    {name}_found.push(object);\n                }}\n            }}");
                        let _ = writeln!(inner, "            let mut {name}_objects = {name}_found.iter().map(|object| object.as_ref().map(|object| object.value()));");
                        let _ = writeln!(inner, "            for value in &mut {name} {{\n                fill_{ident}(value, &mut {name}_objects);\n            }}");
                    } else if let Part::StructIn { coded, .. } = element.as_ref()
                        && !coded.texts.is_empty()
                    {
                        // Each element's texts, copied once each up to its first zero unit; an unended text refuses the
                        // call, and so does a null one unless it may be null (`text_kept`).
                        let _ = writeln!(inner, "            let mut {name} = Vec::new();");
                        let _ = writeln!(inner, "            for element in {}.as_chunks::<{chunk}>().0 {{", fail(&bytes_of(name), INVALID_ARGUMENT));
                        let _ = writeln!(inner, "                let mut texts = Vec::new();");
                        for (index, (field, _, _, or_null)) in coded.texts.iter().enumerate() {
                            let _ = writeln!(inner, "                let address = core::ptr::with_exposed_provenance::<u8>(get_usize(element, TEXTS_{}[{index}]));", coded.ident.to_ascii_uppercase());
                            let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}'s {field}, as the header declares it for the C side\")]");
                            let _ = writeln!(inner, "                // SAFETY: each element's `{field}` is a `PSTR` and `In`: bytes ending at the first zero byte, readable for the call, or null.");
                            let _ = writeln!(inner, "                let text = unsafe {{ read_text(address, size_of::<u8>(), MOST_TEXT_UNITS) }};");
                            let _ = writeln!(inner, "                {}", Self::text_kept(*or_null, &fail("text", INVALID_ARGUMENT)));
                        }
                        let _ = writeln!(inner, "                {name}.push(decode_{}_with(element, texts));\n            }}", coded.ident);
                    } else {
                        let _ = writeln!(inner, "            let {name}: Vec<_> = {}.as_chunks::<{chunk}>().0.iter().map(|element| {read}).collect();", fail(&bytes_of(name), INVALID_ARGUMENT));
                    }
                    if let Part::StructIn { coded, .. } = element.as_ref()
                        && !coded.addresses.is_empty()
                    {
                        // Its elements' GPU addresses (the GPU address line): each judged as one by value is, then each
                        // element as the trait holds it. (No array of src/api.rs holding addresses is kept, optional as a
                        // whole or holds texts.)
                        self.bind_call_device(&mut inner, place, &mut call_device);
                        let judged = self.addresses_judged(coded, VALUE);
                        let _ = writeln!(inner, "            let {name}_held: Vec<_> = {};", fail(&format!("{name}.iter().map(|value| {judged}).collect::<Option<Vec<_>>>()"), INVALID_ARGUMENT));
                        let built = self.addresses_built(coded, VALUE, HELD);
                        let _ = writeln!(inner, "            let {name}: Vec<_> = {name}.iter().zip(&{name}_held).map(|(value, held)| {built}).collect();");
                    }
                    if keep.is_some() {
                        let _ = writeln!(inner, "            {name}\n            }}) }};");
                        args.push(format!("{name}.as_deref()"));
                    } else if *as_option {
                        args.push(format!("(!{name}_absent).then_some(&{name}[..])"));
                    } else {
                        args.push(format!("&{name}"));
                    }
                }
                Part::ObjectsIn { count, kinds, enum_path, optional } => {
                    // One kind's objects, or (several kinds) the trait's `<Interface>Ref` of each, found by its `Found` enum.
                    let (lookup, held_type, get) = match enum_path {
                        Some(path) => {
                            let short = path.rsplit(PATH_SEPARATOR).next().unwrap_or("");
                            (format!("{short}Found::<{api_type}>::find(address)"), format!("{path}<'_, {api_type}>"), "get()")
                        }
                        None => {
                            let kind_type = self.kind_type(kinds[0], api_type);
                            (format!("object::<{kind_type}>(KEY, address)"), format!("&{kind_type}"), "value()")
                        }
                    };
                    let owner = self.argument_owner(kinds, enum_path.is_some(), place, status);
                    let position = glued.parts.iter().position(|(n, _)| n == name).unwrap_or(usize::MAX);
                    let keep = kept_by.get(&position).cloned();
                    count_in(&mut inner, name, *count);
                    // A null array of an `_opt_` parameter is that many nulls; under a keep value none is read.
                    let mut empty = format!("{name}_count == 0");
                    if let Some(keep) = &keep {
                        empty = format!("{empty} || {keep}");
                    }
                    let nulls = if *optional { format!("Some(vec![u8::MIN; {name}_count * size_of::<usize>()])") } else { NONE_TEXT.to_string() };
                    let _ = writeln!(inner, "            let {name}_bytes = if {empty} {{ Some(Vec::new()) }} else if {name}.is_null() {{ {nulls} }} else {{");
                    let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "                // SAFETY: the metadata's `NativeArrayInfo` names `{}` as the count of `{metadata}`: that many pointers, readable for the call.", method.params[*count].name);
                    let _ = writeln!(inner, "                unsafe {{ read_only_at({name}.cast::<u8>(), {name}_count * size_of::<usize>()) }}\n            }};");
                    let _ = writeln!(inner, "            let mut {name}_found = Vec::new();");
                    let _ = writeln!(inner, "            for element in {}.as_chunks::<{{ size_of::<usize>() }}>().0 {{", fail(&bytes_of(name), INVALID_ARGUMENT));
                    let _ = writeln!(inner, "                let address = get_usize(element, usize::MIN);");
                    if let Some((owned, refused)) = &owner {
                        let _ = writeln!(inner, "                let element = if address == usize::MIN {{ None }} else {{ Some({}) }};", fail(&lookup, INVALID_ARGUMENT));
                        let _ = writeln!(inner, "                if let Some(held) = &element && !{owned} {{ {refused} }}");
                        let _ = writeln!(inner, "                {name}_found.push(element);");
                    } else {
                        let _ = writeln!(inner, "                {name}_found.push(if address == usize::MIN {{ None }} else {{ Some({}) }});", fail(&lookup, INVALID_ARGUMENT));
                    }
                    let _ = writeln!(inner, "            }}");
                    let _ = writeln!(inner, "            let {name}: Vec<Option<{held_type}>> = {name}_found.iter().map(|held| held.as_ref().map(|held| held.{get})).collect();");
                    match &keep {
                        Some(keep) => args.push(format!("(!{keep}).then_some(&{name}[..])")),
                        None => args.push(format!("&{name}")),
                    }
                }
                Part::BytesOut { count, optional } => {
                    let count_name = &glued.parts[*count].0;
                    let _ = writeln!(inner, "            let {name}_length = {};", fail(&Self::to_usize(glued, *count, count_name), INVALID_ARGUMENT));
                    let _ = writeln!(inner, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "            // SAFETY: the metadata's `MemorySize` names `{}` as the byte count of `{metadata}`, which is `Out`: that many bytes, writable for the call.", method.params[*count].name);
                    if *optional {
                        let _ = writeln!(inner, "            let mut {name} = unsafe {{ writable_at({name}, {name}_length) }};");
                        let _ = writeln!(inner, "            let mut {name}_writer = MemoryWriter::new();");
                        args.push(format!("match {name}.as_mut() {{ Some(bytes) => Some({HELD_BYTES_TYPE} {{ bytes, memory_writer: &mut {name}_writer }}), None => None }}"));
                    } else {
                        let _ = writeln!(inner, "            let {name} = unsafe {{ writable_at({name}, {name}_length) }};");
                        let _ = writeln!(inner, "            let mut {name} = {};", fail(name, INVALID_ARGUMENT));
                        let _ = writeln!(inner, "            let mut {name}_writer = MemoryWriter::new();");
                        args.push(format!("{HELD_BYTES_TYPE} {{ bytes: &mut {name}, memory_writer: &mut {name}_writer }}"));
                    }
                }
                Part::InitialData { desc, shape, per_subresource, size, bytes_at, pitch_at, slice_at, path, fields } => {
                    let desc_name = &glued.parts[*desc].0;
                    let suffix = shape.suffix();
                    let [bytes_field, pitch_field, slice_field] = fields;
                    let _ = writeln!(inner, "            let {name}_records: Vec<{path}> = if {name}.is_null() {{ Vec::new() }} else {{");
                    if *per_subresource && judged_early.contains(desc_name) {
                        // The description was judged by the header's ranges as soon as it was read (an exception line):
                        // its subresources are at most 2048 slices of 15 mips, under the glue's limit, so no limit of the
                        // glue's is reached here.
                        let _ = writeln!(inner, "                let count = {};", fail(&format!("crate::lengths::subresources_{suffix}(&{desc_name})"), INVALID_ARGUMENT));
                    } else if *per_subresource {
                        let _ = writeln!(inner, "                let count = {};", fail(&format!("crate::lengths::subresources_{suffix}(&{desc_name}).filter(|count| *count <= {MOST_ELEMENTS})"), INVALID_ARGUMENT));
                    } else {
                        let _ = writeln!(inner, "                let count = 1;");
                    }
                    let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "                // SAFETY: `{metadata}`'s exception line (src/api.rs): {}, each of {size} bytes, readable for the call.", if *per_subresource { "one record per subresource of the description" } else { "one record" });
                    let _ = writeln!(inner, "                let records = unsafe {{ read_only_at({name}, count * {size}) }};");
                    let _ = writeln!(inner, "                let records = {};", fail("records", INVALID_ARGUMENT));
                    let _ = writeln!(inner, "                let mut read = Vec::new();");
                    let _ = writeln!(inner, "                for (index, record) in records.as_chunks::<{size}>().0.iter().enumerate() {{");
                    let _ = writeln!(inner, "                    let {pitch_field} = get_u32(record, {pitch_at});\n                    let {slice_field} = get_u32(record, {slice_at});");
                    let _ = writeln!(inner, "                    let length = {};", fail(&format!("crate::lengths::initial_length_{suffix}(&{desc_name}, index, {pitch_field}, {slice_field})"), INVALID_ARGUMENT));
                    let _ = writeln!(inner, "                    let address = core::ptr::with_exposed_provenance::<u8>(get_usize(record, {bytes_at}));");
                    let _ = writeln!(inner, "                    #[expect(unsafe_code, reason = \"{place}: {metadata}'s bytes, as the header declares them for the C side\")]");
                    let _ = writeln!(inner, "                    // SAFETY: `{metadata}`'s exception line (src/api.rs): each record's bytes hold the length its shape's rule gives from the description and the pitches, readable for the call.");
                    let _ = writeln!(inner, "                    let {bytes_field} = unsafe {{ read_only_at(address, length) }};");
                    let _ = writeln!(inner, "                    let {bytes_field} = {};", fail(bytes_field, INVALID_ARGUMENT));
                    let _ = writeln!(inner, "                    read.push({path} {{ {bytes_field}, {pitch_field}, {slice_field} }});\n                }}\n                read\n            }};");
                    if *per_subresource {
                        args.push(format!("&{name}_records"));
                    } else {
                        args.push(format!("{name}_records.first()"));
                    }
                }
                Part::Upload { resource, subresource, region, row_pitch, depth_pitch } => {
                    // The length the upload's rule gives from the description the glue recorded, the box and the pitches;
                    // a resource whose description the glue did not record is refused (an exception line of src/api.rs).
                    let resource_name = &glued.parts[*resource].0;
                    let region_name = &glued.parts[*region].0;
                    let (subresource_name, row_name, depth_name) = (&glued.parts[*subresource].0, &glued.parts[*row_pitch].0, &glued.parts[*depth_pitch].0);
                    let _ = writeln!(inner, "            let {name}_length = {};", fail(&format!("upload_length_found(&{resource_name}_found, {subresource_name}, {region_name}.as_ref(), {row_name}, {depth_name})"), INVALID_ARGUMENT));
                    let _ = writeln!(inner, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "            // SAFETY: `{metadata}`'s exception line (src/api.rs): the bytes of the box (or the whole subresource) at the pitches, of the length the shape's rule gives from the description the resource was made with, readable for the call.");
                    let _ = writeln!(inner, "            let {name} = unsafe {{ read_only_at({name}, {name}_length) }};");
                    let _ = writeln!(inner, "            let {name} = {};", fail(name, INVALID_ARGUMENT));
                    args.push(format!("&{name}"));
                }
                Part::TextIn { wide, optional } => {
                    let (unit, typedef) = if *wide { (rust_types::U16, "PWSTR") } else { (rust_types::U8, "PSTR") };
                    if *optional {
                        let _ = writeln!(inner, "            let {name}_null = {name}.is_null();");
                    }
                    let _ = writeln!(inner, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "            // SAFETY: the metadata's `{metadata}` is a `{typedef}` and `In`: units of a `{unit}` ending at the first zero unit, readable for the call, or null.");
                    let _ = writeln!(inner, "            let {name}_text = unsafe {{ read_text({name}, size_of::<{unit}>(), MOST_TEXT_UNITS) }};");
                    let convert = if *wide {
                        "text.as_chunks::<{ size_of::<u16>() }>().0.iter().map(|unit| u16::from_le_bytes(*unit)).collect::<Vec<u16>>()".to_string()
                    } else {
                        "std::ffi::CString::new(text).unwrap_or_default()".to_string()
                    };
                    if *optional {
                        let _ = writeln!(inner, "            if {name}_text.is_none() && !{name}_null {{ return {}; }}", refusal(status));
                        let _ = writeln!(inner, "            let {name} = {name}_text.map(|text| {convert});");
                        args.push(format!("{name}.as_deref()"));
                    } else {
                        let _ = writeln!(inner, "            let text = {};", fail(&format!("{name}_text"), INVALID_ARGUMENT));
                        let _ = writeln!(inner, "            let {name} = {convert};");
                        args.push(format!("&{name}"));
                    }
                }
                Part::UnknownIn { optional } => {
                    let found = format!("UnknownFound::<{api_type}>");
                    let _ = writeln!(inner, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "            // SAFETY: the metadata's `{metadata}` is an `IUnknown*`: null or a live COM object, for the call.");
                    let _ = writeln!(inner, "            let {name}_found = unsafe {{ {found}::find({name}) }};");
                    if *optional {
                        // `find` answers none only for null (any other pointer is ours or the C side's), so none is the
                        // caller's null, passed as none.
                        args.push(format!("{name}_found.as_ref().map(|held| held.get())"));
                    } else {
                        let _ = writeln!(inner, "            let {name}_found = {};", fail(&format!("{name}_found"), INVALID_ARGUMENT));
                        args.push(format!("{name}_found.get()"));
                    }
                }
                Part::Riid => {
                    let _ = writeln!(inner, "            let mut {name}_bytes = [u8::MIN; 16];");
                    let _ = writeln!(inner, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "            // SAFETY: the metadata's `{metadata}` is `In` and `Const`: one GUID, readable for the call.");
                    let _ = writeln!(inner, "            let {name}_read = unsafe {{ read_bytes({name}, &mut {name}_bytes) }};");
                    let _ = writeln!(inner, "            if !{name}_read {{ return {}; }}", refusal(status));
                    let _ = writeln!(inner, "            let {name} = decode_guid(&{name}_bytes);");
                }
                Part::FixedIn { element, length, size, optional } => {
                    let total = length * size;
                    let _ = writeln!(inner, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "            // SAFETY: the metadata's `NativeArrayInfo` gives `{metadata}` {length} elements of {size} bytes ({total} bytes), readable for the call, or null.");
                    let _ = writeln!(inner, "            let {name}_bytes = unsafe {{ read_only_at({name}, {total}) }};");
                    let read = Self::element_read(element, &format!("&bytes[index * {}..]", super::size_text(element, *size)));
                    // (`read_only_at` answers none only for null: a fixed array is a few bytes, which the allocator always
                    // gives.)
                    let _ = writeln!(inner, "            let {name} = {name}_bytes.map(|bytes| core::array::from_fn(|index| {read}));");
                    if *optional {
                        // An optional array the caller passes as null reaches the trait as none.
                        args.push(format!("{name}.as_ref()"));
                    } else {
                        let _ = writeln!(inner, "            let {name} = {};", fail(name, INVALID_ARGUMENT));
                        args.push(format!("&{name}"));
                    }
                }
                Part::Descriptor { heap_type, by_pointer, optional, gpu } => {
                    // The descriptor line (src/api.rs): the C side's address decoded to (heap, index) of one of our heaps,
                    // alive, of the call's device and the type the method takes (a GPU descriptor: of a shader-visible heap),
                    // the index below its count; else refused.
                    let descriptor = self.descriptor_path(&mut inner, place, &mut call_device);
                    let judged = if *gpu { String::new() } else { format!("{}, ", self.heap_type_value(*heap_type)) };
                    let served = if *gpu { "served_gpu_heap" } else { "served_heap" };
                    if *by_pointer {
                        let _ = writeln!(inner, "            let {name}_found = if {name}.is_null() {{ None }} else {{");
                        let _ = writeln!(inner, "                let mut {name}_bytes = [u8::MIN; size_of::<usize>()];");
                        let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                        let _ = writeln!(inner, "                // SAFETY: the metadata's `{metadata}` is `In` and `Const`: one descriptor handle (a SIZE_T), readable for the call, or null.");
                        // Not null, it is read; were it not, its zero bytes would be no descriptor (address 0), refused.
                        let _ = writeln!(inner, "                let _ = unsafe {{ read_bytes({name}, &mut {name}_bytes) }};");
                        let _ = writeln!(inner, "                Some({})\n            }};", fail(&format!("crate::heaps::{served}(get_usize(&{name}_bytes, usize::MIN), {judged}call_device.as_ref())"), INVALID_ARGUMENT));
                        if *optional {
                            args.push(format!("{name}_found.as_ref().map(|(heap, index)| {descriptor} {{ heap: heap.value(), index: *index }})"));
                        } else {
                            let _ = writeln!(inner, "            let {name}_found = {};", fail(&format!("{name}_found"), INVALID_ARGUMENT));
                            args.push(format!("{descriptor} {{ heap: {name}_found.0.value(), index: {name}_found.1 }}"));
                        }
                    } else {
                        let _ = writeln!(inner, "            let {name}_found = {};", fail(&format!("usize::try_from({name}).ok().and_then(|address| crate::heaps::{served}(address, {judged}call_device.as_ref()))"), INVALID_ARGUMENT));
                        args.push(format!("{descriptor} {{ heap: {name}_found.0.value(), index: {name}_found.1 }}"));
                    }
                }
                Part::Address { need } => {
                    // The GPU address line (src/api.rs): the C side's address decoded to (buffer, offset) of one of our
                    // buffers, alive, of the call's device, the bytes the system reads within its width; else refused.
                    self.bind_call_device(&mut inner, place, &mut call_device);
                    let need = Self::need_of(*need, "", false);
                    let _ = writeln!(inner, "            let {name}_found = {};", fail(&format!("crate::buffers::served_buffer({name}, {need}, call_device.as_ref())"), INVALID_ARGUMENT));
                    args.push(format!("{} {{ resource: {name}_found.0.value(), offset: {name}_found.1 }}", self.address_path()));
                }
                Part::Descriptors { count, range, heap_type, most } => {
                    // A list of descriptors (the descriptor line): at most `most`; an array of that many addresses, or one
                    // and that many from it in its heap; each decoded and judged as one descriptor is.
                    let descriptor = self.descriptor_path(&mut inner, place, &mut call_device);
                    let heap_type = self.heap_type_value(*heap_type);
                    let refused = refusal(status);
                    let (count_name, range_name) = (&glued.parts[*count].0, &glued.parts[*range].0);
                    let (count_metadata, range_metadata) = (&method.params[*count].name, &method.params[*range].name);
                    let _ = writeln!(inner, "            if {count_name} > {most} {{ return {refused}; }}");
                    let _ = writeln!(inner, "            let {name}_found = if {count_name} == 0 {{ Vec::new() }} else {{");
                    let _ = writeln!(inner, "                let {name}_length = if {range_name} != 0 {{ 1 }} else {{ {} }};", fail(&format!("usize::try_from({count_name}).ok()"), INVALID_ARGUMENT));
                    let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                    let _ = writeln!(inner, "                // SAFETY: the descriptor line (src/api.rs): `{metadata}` is one descriptor handle (a SIZE_T) when `{range_metadata}` is TRUE, else `{count_metadata}` of them, readable for the call, or null.");
                    let _ = writeln!(inner, "                let {name}_bytes = unsafe {{ read_only_at({name}, {name}_length * size_of::<usize>()) }};");
                    let _ = writeln!(inner, "                let {name}_addresses: Vec<usize> = {}.as_chunks::<{{ size_of::<usize>() }}>().0.iter().map(|element| get_usize(element, usize::MIN)).collect();", fail(&bytes_of(name), INVALID_ARGUMENT));
                    let _ = writeln!(inner, "                {}\n            }};", fail(&format!("crate::heaps::served_list(&{name}_addresses, {range_name} != 0, {count_name}, {heap_type}, call_device.as_ref())"), INVALID_ARGUMENT));
                    let _ = writeln!(inner, "            let {name}: Vec<{descriptor}<'_, {api_type}>> = {name}_found.iter().map(|(heap, index)| {descriptor} {{ heap: heap.value(), index: *index }}).collect();");
                    args.push(format!("&{name}"));
                }
                Part::RangeFlag => {}
                Part::CountByPointer => {}
                Part::ObjectOut { .. } | Part::ValueOut { .. } | Part::StructOut { .. } | Part::LentOut { .. } | Part::MappedOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } | Part::FixedOut { .. } | Part::ValuesOut { .. } | Part::ObjectsOut { .. } => {
                    outs.push((name.clone(), part, metadata.clone()));
                }
            }
        }
        // Counts by pointer: the room C gave, read once before the call; a count by pointer is written after it.
        for ((name, part), param) in glued.parts.iter().zip(&method.params) {
            if matches!(part, Part::CountByPointer) {
                outs.push((name.clone(), part, param.name.clone()));
            }
        }
        // Descriptions past the header's ranges are refused where they are read (above); a checked parameter no read
        // judges fails generation, so that none is left unjudged.
        let checked = self.g.exceptions().filter_map(|exception| match exception {
            Exception::Checked { method: m, param, .. } if *m == place => Some(*param),
            _ => None,
        });
        for param in checked.filter(|param| !judged_early.contains(&names::value_name(param))) {
            self.failures.borrow_mut().push(format!("CHECKED {place}({param}): no read of its form judges it"));
        }
        // Memory lent until a later call: the subresource is held busy before the implementation is asked, so that no
        // second Map of it comes between; a call that ends the lending writes our copy back first.
        let lent_out = outs.iter().find_map(|(_, part, _)| match part {
            Part::LentOut { resource, subresource, .. } => Some((glued.parts[*resource].0.clone(), glued.parts[*subresource].0.clone())),
            _ => None,
        });
        if let Some((resource, subresource)) = &lent_out {
            let _ = writeln!(inner, "            let lendings = {};", fail(&format!("{resource}_found.part::<Lendings>()"), INVALID_ARGUMENT));
            let _ = writeln!(inner, "            let reservation = {};", fail(&format!("lendings.reserve({subresource})"), INVALID_ARGUMENT));
        }
        let ending = self.g.exceptions().find_map(|exception| match exception {
            Exception::Lent { until, resource, subresource, .. } if *until == place => Some((names::value_name(resource), names::value_name(subresource))),
            _ => None,
        });
        if let Some((resource, subresource)) = &ending {
            let _ = writeln!(inner, "            let ending = {resource}_found.part::<Lendings>().and_then(|lendings| lendings.begin_end({subresource}));");
            let _ = writeln!(inner, "            let Some((lent, busy)) = ending else {{ return {}; }};", if status { "Ok(())" } else { "Some(())" });
            let _ = writeln!(inner, "            let lent = lent.downcast::<(Shadow, <{api_type} as {top_of_api}>::Mapped, bool)>().ok().map(|held| *held);");
            // The implementation's Mapped is shielded at once and held so to the end of the entry: its write and the
            // implementation's Unmap run while it is held, and a panic of either drops it alone and caught.
            let _ = writeln!(inner, "            let data = lent.map(|(shadow, data, written_back)| {{");
            let _ = writeln!(inner, "                let mut data = Shield::new(data);");
            let _ = writeln!(inner, "                // Written back before the implementation's Unmap, which ends the memory it lent; memory lent for reading only");
            let _ = writeln!(inner, "                // has nothing to write back (an exception line of src/api.rs).");
            let empty = model.ask("the Mapped lent at Map, ended here", "mapped", "write", "shadow.empty_into(data.get_mut(), &mut MemoryWriter::new());");
            let _ = writeln!(inner, "                if written_back {{ {empty} }}");
            let _ = writeln!(inner, "                shadow.give_back();\n                data\n            }});");
        }
        // A description answered from what the glue recorded when the object was made.
        if self.g.exceptions().any(|exception| matches!(exception, Exception::Recorded { getter, .. } if *getter == place))
            && let [(name, Part::StructOut { coded }, _)] = outs.as_slice()
        {
            let wrap = if status { "Ok" } else { "Some" };
            let _ = writeln!(inner, "            if let Some(Recorded(recorded)) = found.part::<Recorded<{}>>() {{", coded.path);
            let _ = writeln!(inner, "                let mut {name}_bytes = [u8::MIN; size_of::<{}>()];\n                encode_{}(recorded, &mut {name}_bytes);", coded.mirror, coded.ident);
            let _ = writeln!(inner, "                return {wrap}(({name}_bytes,));\n            }}");
        }
        // An index past what the glue recorded is refused before the implementation is asked.
        for exception in self.g.exceptions() {
            if let Exception::IndexRange { method: m, index, record, field } = exception
                && *m == place
                && let Some(record_key) = self.g.read.records.keys().find(|k| k.1 == *record).cloned()
            {
                let path = self.record_path(&record_key);
                let _ = writeln!(inner, "            if let Some(Recorded(recorded)) = found.part::<Recorded<{path}>>()\n                && {} >= recorded.{}\n            {{\n                return {};\n            }}", names::value_name(index), names::value_name(field), refusal(status));
            }
        }
        // A value derived from what the glue recorded when the object was made.
        for exception in self.g.exceptions() {
            let Exception::Derived { getter, sources } = exception else { continue };
            if *getter != place {
                continue;
            }
            let wrap = if status { "Ok" } else { "Some" };
            for (record, rule) in *sources {
                let Some(record_key) = self.g.read.records.keys().find(|k| k.1 == *record).cloned() else { continue };
                let path = self.record_path(&record_key);
                let answer = match (&glued.returned, outs.as_slice()) {
                    (Some(returned), []) => format!("({},)", Self::convert_out(returned, "answer")),
                    (None, [(_, Part::ValueOut { element, .. }, _)]) => {
                        let c = super::value_c(element);
                        // The value's own bytes, as the put helpers write them (little-endian): every byte of the out.
                        format!("({c}::to_le_bytes({}),)", Self::convert_out(element, "answer"))
                    }
                    _ => continue,
                };
                let _ = writeln!(inner, "            if let Some(Recorded(recorded)) = found.part::<Recorded<{path}>>() {{\n                let answer = crate::lengths::{rule}(recorded);\n                return {wrap}({answer});\n            }}");
            }
        }
        // An object handed out again: from what the glue recorded, before asking the implementation; only a getter whose
        // object stays the same (an exception line), every other one asks the implementation at each call.
        let again = kept && !status && outs.len() == 1 && glued.returned.is_none() && matches!(outs[0].1, Part::ObjectOut { made: false, .. }) && bound.is_some();
        let receiver = if bound.is_some() { "found.value()" } else { "found" };
        let method_name = Self::method_name_of(method, bound.is_none(), self);
        let call = model.ask("the implementation's object of the entry", "api-trait", &method_name, format!("{receiver}.{method_name}({})", args.join(NAME_LIST_SEPARATOR)));
        if again {
            if let (name, Part::ObjectOut { kinds, .. }, _) = &outs[0] {
                let kind_type = self.kind_type(kinds[0], api_type);
                let role = &self.g.kinds[kinds[0]].name;
                // No reference is handed out through a null pointer.
                let _ = writeln!(inner, "            if {name}.is_null() {{ return None; }}");
                let _ = writeln!(inner, "            if let Some(recorded) = related_of(&found, \"{role}\", u32::MIN) {{");
                let _ = writeln!(inner, "                return Some((recorded.into_address().get().to_ne_bytes(),));\n            }}");
                // The object the implementation hands out is served at once, before `found` (whose drop may run the
                // implementation's `Drop`) goes: no value of the implementation's is held across its code.
                let _ = writeln!(inner, "            let made = {call};");
                let _ = writeln!(inner, "            let Some(made) = made else {{ return Some((usize::MIN.to_ne_bytes(),)); }};");
                let _ = writeln!(inner, "            let {name} = serve(KEY, made, record(), {}::<{kind_type}>)?;", self.interfaces_fn(kinds[0], self.current.get()));
                let _ = writeln!(inner, "            drop(found);");
                let _ = writeln!(inner, "            if let Some(this_counted) = counted::<V>(KEY, this.addr()) {{");
                if let Some(this_role) = &this_role {
                    let _ = writeln!(inner, "                relate::<{kind_type}>(KEY, {name}.address(), \"{this_role}\", this_counted.weak());");
                }
                let _ = writeln!(inner, "                relate::<V>(KEY, this.addr(), \"{role}\", {name}.weak());\n            }}");
                let _ = writeln!(inner, "            Some(({name}.into_address().get().to_ne_bytes(),))");
            }
        } else {
            let mut names_out: Vec<String> = Vec::new();
            if glued.returned.is_some() {
                names_out.push("returned".to_string());
            }
            names_out.extend(outs.iter().filter(|(_, part, _)| !matches!(part, Part::CountByPointer)).map(|(name, _, _)| format!("{name}_value")));
            let pattern = match (names_out.as_slice(), glued.not_yet) {
                // A not-yet exception line: whether the implementation's answer is ready.
                ([], Some(_)) => "ready".to_string(),
                ([name], _) => name.clone(),
                _ => format!("({})", names_out.join(NAME_LIST_SEPARATOR)),
            };
            // A bound object found again: the one served for this index while it lives, asked for the interface.
            let bound_index = glued.parts.iter().find(|(_, part)| matches!(part, Part::Value { .. })).map(|(name, _)| name.clone());
            let riid = glued.parts.iter().find(|(_, part)| matches!(part, Part::Riid)).map(|(name, _)| name.clone());
            for (_, part, _) in &outs {
                if let (Part::BoundOut { name: bound_name }, Some(index), Some(riid)) = (part, &bound_index, &riid) {
                    let bound_type = format!("<{api_type} as {top_of_api}>::{bound_name}");
                    let _ = writeln!(inner, "            if let Some(recorded) = related_of(&found, \"{bound_name}\", {index}) {{");
                    let _ = writeln!(inner, "                let answered = {};", fail(&format!("query::<{bound_type}>(KEY, recorded.address(), &{riid})"), NO_INTERFACE));
                    let _ = writeln!(inner, "                return Ok((answered.into_address().get().to_ne_bytes(),));\n            }}");
                }
            }
            // The descriptor line's making method: a heap whose descriptors do not fit the span each heap gets is refused,
            // and a number given, before the implementation is asked.
            if let Some((_, desc_name)) = self.made_heap(place)
                && let Some((name, _, _)) = outs.iter().find(|(_, part, _)| matches!(part, Part::InterfaceOut { .. }))
            {
                let _ = writeln!(inner, "            if !crate::heaps::served_heap_fits(&{desc_name}) {{ return {}; }}", refusal(status));
                let _ = writeln!(inner, "            let {name}_number = {};", fail("crate::heaps::number()", OUT_OF_MEMORY));
            }
            // The GPU address line's making method: a buffer's range taken before the implementation is asked (none left
            // refuses the call); a resource that is no buffer gets none.
            if let Some((_, desc_name)) = self.made_buffer(place)
                && let Some((name, _, _)) = outs.iter().find(|(_, part, _)| matches!(part, Part::InterfaceOut { .. }))
            {
                let _ = writeln!(inner, "            let {name}_range = {};", fail(&format!("crate::buffers::range(&{desc_name})"), OUT_OF_MEMORY));
            }
            let _ = writeln!(inner, "            let {pattern} = {call}{};", if status { "?" } else { "" });
            // Every value of the implementation's the call hands over (its objects, and memory it lends) is shielded at
            // once: a check below may return before it is served, and the values left would then drop one after another
            // while the first one's panicking `Drop` unwinds, a second panic aborting the process (the C caller's fuzzing
            // abort, seed 13). A shielded value drops alone and caught; an array's elements each alone.
            for (name, part, _) in &outs {
                match part {
                    Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } | Part::LentOut { .. } => {
                        let _ = writeln!(inner, "            let {name}_value = Shield::new({name}_value);");
                    }
                    Part::ObjectsOut { .. } => {
                        let _ = writeln!(inner, "            let {name}_value: Vec<_> = {name}_value.into_iter().map(Shield::new).collect();");
                    }
                    _ => {}
                }
            }
            // A value the implementation returns that must be one of a list the caller passed (an exception line).
            for exception in self.g.exceptions() {
                if let Exception::OneOf { method: m, value, list, default } = exception
                    && *m == place
                {
                    // Each default by the header's constant of that value (D3D_FEATURE_LEVEL_11_0).
                    let default: Vec<String> = default.iter().map(|level| format!("{}.0", self.value_constant(m, value, *level))).collect();
                    let value = format!("{}_value", names::value_name(value));
                    let list = names::value_name(list);
                    let _ = writeln!(inner, "            let one_of = if {list}.is_empty() {{ [{}].contains(&{value}.0) }} else {{ {list}.contains(&{value}) }};", default.join(NAME_LIST_SEPARATOR));
                    let _ = writeln!(inner, "            if !one_of {{ return {}; }}", if status { "Err(E_FAIL)" } else { NONE_TEXT });
                }
            }
            let mut written = Vec::new();
            let mut served = Vec::new();
            for (name, part, _) in &outs {
                if let Part::LentOut { coded, fields: [data, row, depth], .. } = part
                    && let Some((resource, subresource)) = &lent_out
                {
                    let until = self.g.lent_of(place).and_then(|exception| match exception {
                        Exception::Lent { until, .. } => until.split(PATH_SEPARATOR).nth(1).map(|method| names::escaped(snake(method))),
                        _ => None,
                    }).unwrap_or_default();
                    let expression = coded.path.replace(GENERIC_OPEN, "::<");
                    let _ = writeln!(inner, "            let lent_length = mapped_length_found(&{resource}_found, {subresource}, {name}_value.get().{row}, {name}_value.get().{depth});");
                    let _ = writeln!(inner, "            // The memory lent is the glue's own: whole rows and slices at the pitches the C side is told (bounded by the");
                    let _ = writeln!(inner, "            // description, lengths.rs `within_served_bound_*`); the implementation's bytes fill its start, the rest cleared.");
                    let mapped = format!("the Mapped `{name}` the implementation's {method_name} returned");
                    let length = model.ask(&mapped, "mapped", "len", format!("wcontainers_volatile_bytes::VolatileBytes::len(&{name}_value.get().{data})"));
                    let _ = writeln!(inner, "            let implementation_length = {length};");
                    let _ = writeln!(inner, "            let past_implementation = lent_length.is_some_and(|length| u64::try_from(length).unwrap_or(u64::MAX) > implementation_length);");
                    let _ = writeln!(inner, "            let Some(mut shadow) = lent_length.and_then(|length| Shadow::allocate(length, implementation_length)) else {{");
                    let unmap = model.ask("the implementation's object of the entry", "api-trait", &until, format!("found.value().{until}({resource}_found.get(), {subresource});"));
                    let _ = writeln!(inner, "                {unmap}\n                return Err(E_FAIL);\n            }};");
                    let (how, read_only, discard) = self.g.lent_of(place).and_then(|exception| match exception {
                        Exception::Lent { how, read_only, discard, .. } => Some((names::value_name(how), *read_only, *discard)),
                        _ => None,
                    }).unwrap_or_default();
                    let _ = writeln!(inner, "            // Contents the API leaves undefined are cleared, not read; memory lent for reading only is not written back (an exception line of src/api.rs).");
                    let fill = model.ask(&mapped, "mapped", "read", format!("shadow.fill_from(&{name}_value.get().{data}, &mut MemoryWriter::new());"));
                    let _ = writeln!(inner, "            if {how}.0 == {discard} || past_implementation {{ shadow.clear(); }}");
                    let _ = writeln!(inner, "            if {how}.0 != {discard} {{ {fill} }}");
                    let _ = writeln!(inner, "            let written_back = {how}.0 != {read_only};");
                    let _ = writeln!(inner, "            let {name}_record = {expression} {{ {data}: shadow.address(), {row}: {name}_value.get().{row}, {depth}: {name}_value.get().{depth} }};");
                    let _ = writeln!(inner, "            reservation.settle(Box::new((shadow, {name}_value.take().{data}, written_back)));");
                    let _ = writeln!(inner, "            let mut {name}_bytes = [u8::MIN; size_of::<{}>()];", coded.mirror);
                    let _ = writeln!(inner, "            encode_{}(&{name}_record, &mut {name}_bytes);", coded.ident);
                    written.push(bytes_of(name));
                }
            }
            // The object that made the new ones, related to them in their records before they are served; and (the
            // descriptor line) the device, in every object one of its methods makes.
            let device_maker = bound.is_some() && self.of_descriptor_device(place) && outs.iter().any(|(_, part, _)| matches!(part, Part::InterfaceOut { .. }));
            let relates_maker = device_maker || bound.is_some() && this_role.is_some() && outs.iter().any(|(_, part, _)| matches!(part, Part::ObjectOut { made: true, .. }));
            if relates_maker {
                let _ = writeln!(inner, "            let this_weak = found.weak();");
            }
            let _ = writeln!(inner, "            drop(found);");
            // The implementation's objects no array out hands over are dropped before any object is served: a `Drop`
            // that panics or re-enters then leaves no reference served and never given to C. Each is dropped on its own
            // and caught: a second panic while a `Vec` drops its rest would abort the process.
            for (name, part, _) in &outs {
                if let Part::ObjectsOut { .. } = part {
                    let _ = writeln!(inner, "            let mut {name}_value = {name}_value;\n            let {name}_room = if {name}.is_null() {{ usize::MIN }} else {{ {name}_length / size_of::<usize>() }};");
                    // (Each element is shielded: its drop, here one by one, is caught.)
                    let _ = writeln!(inner, "            {name}_value.truncate({name}_room);");
                }
            }
            for (name, part, _) in &outs {
                match part {
                    Part::BoundOut { name: bound_name } => {
                        let bound_type = format!("<{api_type} as {top_of_api}>::{bound_name}");
                        let index = bound_index.clone().unwrap_or_default();
                        let riid = riid.clone().unwrap_or_default();
                        let _ = writeln!(inner, "            let {name}_interfaces = {};", fail(&format!("bound_{}::<{bound_type}>()", snake(bound_name)), NO_INTERFACE));
                        let _ = writeln!(inner, "            let {name}_served = {};", fail(&format!("serve(KEY, {name}_value.take(), record(), {name}_interfaces)"), OUT_OF_MEMORY));
                        let _ = writeln!(inner, "            relate_at::<V>(KEY, this.addr(), \"{bound_name}\", {index}, {name}_served.weak());");
                        let _ = writeln!(inner, "            let {name}_answer = {};", fail(&format!("query::<{bound_type}>(KEY, {name}_served.address(), &{riid})"), NO_INTERFACE));
                        written.push(format!("{name}_answer"));
                    }
                    Part::InterfaceOut { riid } => {
                        // The object as the kind it is, served, and asked for the interface the caller named; a foreign object is not
                        // passed on (E_NOINTERFACE).
                        let riid_name = &glued.parts[*riid].0;
                        let refused = if status { "return Err(E_NOINTERFACE);" } else { "return None;" };
                        let api_of = self.current.get();
                        let mut arms: Vec<String> = Vec::new();
                        let made_heap = self.made_heap(place);
                        let made_buffer = self.made_buffer(place);
                        for kind in self.g.kinds_of(api_of) {
                            let kind_type = self.kind_type(kind, api_type);
                            let interfaces = self.interfaces_fn(kind, api_of);
                            // A kind the device line judges by its device records it, whichever method of the device made it (a
                            // heap another method made has no number, and no descriptor of it passes; a resource no range).
                            let judged = self.descriptor_device_kinds(api_of).contains(&kind);
                            // A judged kind is served only with its device recorded: refused where the call has none (an
                            // export, a method of another kind, or a device no longer alive).
                            let device = if device_maker { "this_weak" } else { NONE_TEXT };
                            let mut made_record = if judged { fail(&format!("crate::heaps::device_record({device})"), NO_INTERFACE) } else { "record()".to_string() };
                            let mut entered = String::new();
                            // A heap the descriptor line's making method made: its description and number recorded, and the
                            // heap entered in the numbering once served.
                            if let Some((heap_kind, desc_name)) = &made_heap
                                && *heap_kind == kind
                            {
                                made_record = format!("{{ let mut made = {made_record}; made.push(Box::new(Recorded({desc_name}))); made.push(Box::new({name}_number)); made }}");
                                entered = format!("crate::heaps::enter::<{kind_type}>(&served); ");
                            }
                            // A resource the GPU address line's making method made: a buffer's range recorded, and the buffer
                            // entered in the map once served.
                            if let Some((resource_kind, _)) = &made_buffer
                                && *resource_kind == kind
                            {
                                made_record = format!("{{ let mut made = {made_record}; if let Some(range) = {name}_range {{ made.push(Box::new(range)); }} made }}");
                                entered = format!("crate::buffers::enter::<{kind_type}>(&served); ");
                            }
                            let served = fail(&format!("serve(KEY, object, {made_record}, {interfaces}::<{kind_type}>)"), OUT_OF_MEMORY);
                            let answer = fail(&format!("query::<{kind_type}>(KEY, served.address(), &{riid_name})"), NO_INTERFACE);
                            arms.push(format!("{}::UnknownObject::{}(object) => {{ let served = {served}; {entered}{answer} }}", alias(self.g.apis[api_of]), self.g.kinds[kind].name));
                        }
                        arms.push(format!("{}::UnknownObject::Unknown(_) => {{ {refused} }}", alias(self.g.apis[api_of])));
                        let _ = writeln!(inner, "            let {name}_answer = match {name}_value.take() {{ {} }};", arms.join(NAME_LIST_SEPARATOR));
                        written.push(format!("{name}_answer"));
                    }
                    Part::ObjectOut { kinds, made, .. } => {
                        let kind_type = self.kind_type(kinds[0], api_type);
                        let interfaces = self.interfaces_fn(kinds[0], self.current.get());
                        if *made {
                            // Each record goes to the object whose kind answers the getter's interface (or a face). An object
                            // of one of several kinds is served as the kind the implementation made, each with its records.
                            let mut arms: Vec<String> = Vec::new();
                            for &made_kind in kinds {
                                let kind = &self.g.kinds[made_kind];
                                let mut answers: Vec<String> = kind.ancestors.iter().map(|k| k.1.clone()).collect();
                                for api in self.g.apis.iter() {
                                    for face in api.faces_of(&kind.root.1) {
                                        // A face answers its interface's earlier versions too (a texture's IDXGISurface2 is
                                        // its IDXGISurface).
                                        let versions = self.g.kinds.iter().filter(|other| other.ancestors.iter().any(|a| a.1 == *face)).flat_map(|other| other.ancestors.iter().map(|a| a.1.clone()));
                                        answers.extend(versions);
                                        answers.push((*face).to_string());
                                    }
                                }
                                let mut recorded: Vec<String> = Vec::new();
                                for exception in self.g.exceptions() {
                                    if let Exception::Recorded { getter, made_by, resolve } = exception
                                        && let Some((_, param)) = made_by.iter().find(|(m, _)| *m == place)
                                        && getter.split(PATH_SEPARATOR).next().is_some_and(|interface| answers.iter().any(|a| a == interface))
                                    {
                                        let param = names::value_name(param);
                                        let optional = glued.parts.iter().any(|(n, part)| *n == param && matches!(part, Part::StructIn { optional: true, .. }));
                                        let value = match (resolve, optional) {
                                            (Some(rule), false) => format!("Some(crate::lengths::{rule}(&{param}))"),
                                            (Some(rule), true) => format!("{param}.as_ref().map(crate::lengths::{rule})"),
                                            (None, false) => format!("Some({param})"),
                                            (None, true) => param.clone(),
                                        };
                                        if !recorded.contains(&value) {
                                            recorded.push(value);
                                        }
                                    }
                                }
                                let new_record = match (&this_role, bound.is_some()) {
                                    (Some(this_role), true) => format!("this_weak.map_or_else(record, |weak| record_related(\"{this_role}\", weak))"),
                                    _ => "record()".to_string(),
                                };
                                let mut arm = String::new();
                                if recorded.is_empty() {
                                    let _ = writeln!(arm, "            let {name}_record = {new_record};");
                                } else {
                                    let _ = writeln!(arm, "            let mut {name}_record = {new_record};");
                                    for value in &recorded {
                                        let _ = writeln!(arm, "            if let Some(value) = {value} {{ {name}_record.push(Box::new(Recorded(value))); }}");
                                    }
                                }
                                let made_type = self.kind_type(made_kind, api_type);
                                let made_interfaces = self.interfaces_fn(made_kind, self.current.get());
                                let serve_value = if kinds.len() > 1 { VALUE.to_string() } else { format!("{name}_value.take()") };
                                let _ = writeln!(arm, "            {}", fail(&format!("serve(KEY, {serve_value}, {name}_record, {made_interfaces}::<{made_type}>)"), OUT_OF_MEMORY));
                                arms.push(arm);
                            }
                            if kinds.len() > 1 {
                                let interface_key = self.out_interface(&method.params[glued.parts.iter().position(|(n, _)| n == name).unwrap_or(0)]).unwrap_or_default();
                                let owner = self.g.interface_api.get(&interface_key).copied().unwrap_or(self.current.get());
                                let enum_path = format!("{}::{}Object", alias(self.g.apis[owner]), self.g.trait_names[&interface_key]);
                                let _ = writeln!(inner, "            let {name}_served = match {name}_value.take() {{");
                                for (&made_kind, arm) in kinds.iter().zip(&arms) {
                                    let _ = writeln!(inner, "            {enum_path}::{}(value) => {{\n{arm}            }}", self.g.kinds[made_kind].name);
                                }
                                let _ = writeln!(inner, "            }};");
                            } else {
                                let arm = arms.concat();
                                let (records, serve_line) = arm.rsplit_once("            ").unwrap_or(("", &arm));
                                let _ = write!(inner, "{records}");
                                let _ = writeln!(inner, "            let {name}_served = {};", serve_line.trim_end());
                                served.push((name.clone(), kind_type, self.g.kinds[kinds[0]].name.clone()));
                            }
                            written.push(format!("{name}_served"));
                        } else {
                            let _ = writeln!(inner, "            let {name}_served = match {name}_value.take() {{ Some(value) => Some({}), None => None }};", fail(&format!("serve(KEY, value, record(), {interfaces}::<{kind_type}>)"), OUT_OF_MEMORY));
                            written.push(format!("{name}_served"));
                        }
                    }
                    Part::ValueOut { size, element } => {
                        let c = super::value_c(element);
                        let _ = writeln!(inner, "            let mut {name}_bytes = [u8::MIN; {}];", super::size_text(element, *size));
                        let _ = writeln!(inner, "            put_{c}(&mut {name}_bytes, usize::MIN, {});", Self::convert_out(element, &format!("{name}_value")));
                        written.push(bytes_of(name));
                    }
                    Part::StructOut { coded } => {
                        let _ = writeln!(inner, "            let mut {name}_bytes = [u8::MIN; size_of::<{}>()];", coded.mirror);
                        let _ = writeln!(inner, "            encode_{}(&{name}_value, &mut {name}_bytes);", coded.ident);
                        written.push(bytes_of(name));
                    }
                    Part::FixedOut { element, length, size } => {
                        let _ = writeln!(inner, "            let mut {name}_bytes = [u8::MIN; {}];", length * size);
                        let write = Self::element_write(element, VALUE, BYTES);
                        let _ = writeln!(inner, "            for (value, bytes) in {name}_value.iter().zip({name}_bytes.as_chunks_mut::<{}>().0.iter_mut()) {{ {write} }}", super::size_argument(element, *size));
                        written.push(bytes_of(name));
                    }
                    Part::ValuesOut { element, size, by_pointer, .. } => {
                        // Exactly the room C gave: an implementation's longer list is cut, a shorter one ends in zeros.
                        let _ = writeln!(inner, "            let mut {name}_bytes = vec![u8::MIN; {name}_length];");
                        let write = Self::element_write(element, VALUE, BYTES);
                        let _ = writeln!(inner, "            for (value, bytes) in {name}_value.iter().zip({name}_bytes.as_chunks_mut::<{}>().0.iter_mut()) {{ {write} }}", super::size_argument(element, *size));
                        if *by_pointer {
                            // A null array asks how many there are; otherwise the number written.
                            let _ = writeln!(inner, "            let {name}_number = u32::try_from(if {name}.is_null() {{ {name}_value.len() }} else {{ {name}_value.len().min({name}_length / {}) }}).unwrap_or(u32::MAX).to_le_bytes();", super::size_text(element, *size));
                        }
                        written.push(bytes_of(name));
                    }
                    Part::ObjectsOut { kind, .. } => {
                        let kind_type = self.kind_type(*kind, api_type);
                        let interfaces = self.interfaces_fn(*kind, self.current.get());
                        // Exactly the room C gave, each element one reference or null; none served through a null array (its
                        // room is none, so the list was cut to nothing above).
                        let _ = writeln!(inner, "            let mut {name}_bytes = vec![u8::MIN; {name}_length];");
                        let _ = writeln!(inner, "            for (value, bytes) in {name}_value.into_iter().zip({name}_bytes.as_chunks_mut::<{{ size_of::<usize>() }}>().0.iter_mut()) {{");
                        let _ = writeln!(inner, "                let address = value.take().and_then(|value| serve(KEY, value, record(), {interfaces}::<{kind_type}>)).map_or(usize::MIN, |served| served.into_address().get());");
                        let _ = writeln!(inner, "                put_usize(bytes, usize::MIN, address);\n            }}");
                        written.push(bytes_of(name));
                    }
                    Part::CountByPointer => {
                        let array = glued.parts.iter().find(|(_, part)| matches!(part, Part::ValuesOut { by_pointer: true, .. })).map(|(array, _)| array.clone()).unwrap_or_default();
                        written.push(format!("{array}_number"));
                    }
                    _ => {}
                }
            }
            // Objects made together know each other: the immediate context is the device's, and the device the context's.
            for (left, left_type, _) in &served {
                for (right, _, right_role) in &served {
                    if left != right {
                        let _ = writeln!(inner, "            relate::<{left_type}>(KEY, {left}_served.address(), \"{right_role}\", {right}_served.weak());");
                    }
                }
            }
            let mut finals = Vec::new();
            for ((name, part, _), value) in outs.iter().zip(&written) {
                // A reference is handed to the C side only through a pointer it gave: for a null one (Direct3D's
                // validation-only call) the object made is given back here, so that no reference is lost.
                // A pointer refused for null above is not null here: its reference is handed over as is.
                let refused = refused_null.contains(name);
                match part {
                    Part::ObjectOut { made: true, .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } if refused => finals.push(format!("{value}.into_address().get().to_ne_bytes()")),
                    Part::ObjectOut { made: false, .. } if refused => finals.push(format!("{value}.map_or(usize::MIN, |served| served.into_address().get()).to_ne_bytes()")),
                    Part::ObjectOut { made: true, .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } => finals.push(format!("(if {name}.is_null() {{ usize::MIN }} else {{ {value}.into_address().get() }}).to_ne_bytes()")),
                    Part::ObjectOut { made: false, .. } => finals.push(format!("(if {name}.is_null() {{ usize::MIN }} else {{ {value}.map_or(usize::MIN, |served| served.into_address().get()) }}).to_ne_bytes()")),
                    _ => finals.push(value.clone()),
                }
            }
            let tuple = if let Some(returned) = &glued.returned {
                let mut all = vec![Self::convert_out(returned, "returned")];
                all.extend(finals);
                format!("({},)", all.join(NAME_LIST_SEPARATOR))
            } else {
                format!("({},)", finals.join(NAME_LIST_SEPARATOR))
            };
            let tuple = if tuple == "(,)" { UNIT.to_string() } else { tuple };
            let tuple = if glued.not_yet.is_some() { "ready".to_string() } else { tuple };
            let _ = writeln!(inner, "            {}", if status { format!("Ok({tuple})") } else { format!("Some({tuple})") });
        }
        let failed = if status { "Err(E_FAIL)" } else { NONE_TEXT };
        text.push_str(&pre);
        let _ = writeln!(text, "        let answer = guarded({failed}, move || {{\n{inner}        }});");
        // Every out-parameter is written on every path: the answer, or zeros (an array out: none past the glue's limit).
        let offset = usize::from(glued.returned.is_some());
        let answered = if status { "answer.as_ref().ok()" } else { "answer.as_ref()" };
        for (position, (name, part, metadata)) in outs.iter().enumerate() {
            let index = position + offset;
            let array = match part {
                Part::ValuesOut { count, size, .. } => Some((*count, size.to_string())),
                Part::ObjectsOut { count, .. } => Some((*count, "size_of::<usize>()".to_string())),
                _ => None,
            };
            if let Some((count, size)) = &array {
                let count = *count;
                let count_metadata = &method.params[count].name;
                let _ = writeln!(text, "        if let Some(length) = {name}_length {{");
                let _ = writeln!(text, "            let {name}_written = {answered}.map_or_else(|| vec![u8::MIN; length], |written| written.{index}.clone());");
                let _ = writeln!(text, "            #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
                let _ = writeln!(text, "            // SAFETY: the metadata's `NativeArrayInfo` names `{count_metadata}` as the count of `{metadata}`, which is `Out`: that many elements of {size} bytes (`length`), writable for the call, or null.");
                let _ = writeln!(text, "            let _ = unsafe {{ write_bytes({name}.cast::<u8>(), &{name}_written) }};\n        }}");
                continue;
            }
            let size = match part {
                Part::ObjectOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } => "size_of::<usize>()".to_string(),
                Part::LentOut { coded, .. } => format!("size_of::<{}>()", coded.mirror),
                Part::ValueOut { size, element } => super::size_text(element, *size),
                Part::StructOut { coded } => format!("size_of::<{}>()", coded.mirror),
                Part::FixedOut { length, size, .. } => (length * size).to_string(),
                Part::CountByPointer => "size_of::<u32>()".to_string(),
                _ => "0".to_string(),
            };
            let _ = writeln!(text, "        let {name}_written = answer.as_ref().{}.map_or([u8::MIN; {size}], |written| written.{index});", if status { "ok()" } else { "as_ref()" }.replace(".as_ref().as_ref()", ".as_ref()"));
            let promise = match part {
                Part::ObjectOut { made: true, .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } => "`Out` and `ComOutPtr`: one interface pointer to write",
                Part::ObjectOut { .. } => "`Out`: one interface pointer to write",
                _ => "`Out`: one value of this size to write",
            };
            let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"{place}: {metadata}, as the header declares it for the C side\")]");
            let _ = writeln!(text, "        // SAFETY: the metadata's `{metadata}` is {promise}, or null, for the call.");
            let _ = writeln!(text, "        let _ = unsafe {{ write_bytes({name}.cast::<u8>(), &{name}_written) }};");
        }
        if let Some(not_yet) = glued.not_yet {
            // A not-yet exception line: S_OK when ready, its status of success when not.
            let _ = writeln!(text, "        wcontainers_component_object_model_direct::status_ready(&answer, {not_yet:#x})");
        } else if status {
            // By its path: a parameter may be named `status`.
            let _ = writeln!(text, "        wcontainers_component_object_model_direct::status(&answer)");
        } else if glued.returned.is_some() {
            let _ = writeln!(text, "        answer.map_or(Default::default(), |written| written.0)");
        } else if glued.returns_pointer {
            let pointer = glued.parts.first().map_or("ret_val", |(name, _)| name.as_str());
            let _ = writeln!(text, "        let _ = answer;\n        {pointer}");
        } else {
            let _ = writeln!(text, "        let _ = answer;");
        }
        let _ = writeln!(text, "    }};");
        let failed_code = if status {
            "E_FAIL.0".to_string()
        } else if glued.returns_pointer {
            glued.parts.first().map_or("ret_val", |(name, _)| name.as_str()).to_string()
        } else if returned == UNIT {
            UNIT.to_string()
        } else {
            DEFAULT_VALUE.to_string()
        };
        let _ = writeln!(text, "    guarded({failed_code}, body)\n}}\n");
        text
    }

    /// Returns whether the serving glue answers `place` itself: the descriptor line's start or increment, or the GPU address line's address, in its API.
    pub(super) fn answers(&self, place: &str) -> bool {
        (self.descriptor_kinds(self.current.get()).is_some() && matches!(self.g.descriptors_line(), Some(Exception::Descriptors { start, gpu_start, increment, .. }) if *start == place || *gpu_start == place || *increment == place))
            || self.answers_address(place)
    }

    /// Returns whether `place` is the GPU address line's address (`ID3D12Resource::GetGPUVirtualAddress`), in its API.
    pub(super) fn answers_address(&self, place: &str) -> bool {
        self.address_kinds(self.current.get()).is_some() && matches!(self.g.addresses_line(), Some(Exception::Addresses { address, .. }) if *address == place)
    }

    /// Returns the entry the serving glue answers itself, if `place` is the descriptor line's start or increment.
    ///
    /// They are `ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart`, its handle returned through the pointer C
    /// passes, and `ID3D12Device::GetDescriptorHandleIncrementSize`.
    fn answered_entry(&self, slot: &str, place: &str, refusal: &super::Refusal) -> Option<String> {
        if !self.answers(place) {
            return None;
        }
        let mut text = String::new();
        let mut list = vec!["this: Raw".to_string()];
        list.extend(refusal.params.iter().enumerate().map(|(at, (_, c, _))| format!("p{at}: {c}")));
        let returned = &refusal.returned;
        if self.answers_address(place) {
            let _ = writeln!(text, "/// `{place}` as the C side calls it, answered by the serving glue (the GPU address line, src/api.rs): the start of
/// the range it gave the buffer when it served it; zero for an object it gave none (a texture, as d3d12.h answers). The
/// implementation is never asked.
///
/// # Safety
/// Nothing is read or written through a pointer.");
            let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{place}, which the C side calls\")]");
            let _ = writeln!(text, "pub(crate) unsafe extern \"system\" fn {slot}_answered<V: Send + Sync + 'static>({}) -> {returned} {{", list.join(NAME_LIST_SEPARATOR));
            let _ = writeln!(text, "    guarded(0, || object::<V>(KEY, this.addr()).map_or(0, |found| crate::buffers::served_start_of(&found)))\n}}\n");
            return Some(text);
        }
        let Some(Exception::Descriptors { start, gpu_start, .. }) = self.g.descriptors_line() else { return None };
        if place == *start {
            let _ = writeln!(text, "/// `{place}` as the C side calls it, answered by the serving glue (the descriptor line, src/api.rs): the start of the
/// heap's own descriptors, from the number it gave the heap when it served it; zero for an object it gave none. The
/// implementation is never asked.
///
/// # Safety
/// The pointer it writes through is what the metadata describes for this entry: writable for the call, or null.");
            let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{place}, which the C side calls\")]");
            let _ = writeln!(text, "pub(crate) unsafe extern \"system\" fn {slot}_answered<V: Send + Sync + 'static>({}) -> {returned} {{", list.join(NAME_LIST_SEPARATOR));
            let _ = writeln!(text, "    let start = guarded(0, || object::<V>(KEY, this.addr()).map_or(0, |found| crate::heaps::served_start_of(&found)));");
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{place}: RetVal, as the header declares it for the C side\")]\n    // SAFETY: the metadata's `RetVal` is `Out`: one descriptor handle (a SIZE_T) to write, or null, for the call.");
            let _ = writeln!(text, "    let _ = unsafe {{ write_bytes(p0, &start.to_le_bytes()) }};\n    p0\n}}\n");
        } else if place == *gpu_start {
            let _ = writeln!(text, "/// `{place}` as the C side calls it, answered by the serving glue (the descriptor line, src/api.rs): the start of the
/// heap's own GPU descriptors, its CPU start plus `SERVED_GPU_OFFSET`, for a heap it numbered whose description is shader
/// visible; zero for any other object. The implementation is never asked.
///
/// # Safety
/// The pointer it writes through is what the metadata describes for this entry: writable for the call, or null.");
            let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{place}, which the C side calls\")]");
            let _ = writeln!(text, "pub(crate) unsafe extern \"system\" fn {slot}_answered<V: Send + Sync + 'static>({}) -> {returned} {{", list.join(NAME_LIST_SEPARATOR));
            let _ = writeln!(text, "    let start = guarded(0, || object::<V>(KEY, this.addr()).map_or(0, |found| crate::heaps::served_gpu_start_of(&found)));");
            let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{place}: RetVal, as the header declares it for the C side\")]\n    // SAFETY: the metadata's `RetVal` is `Out`: one GPU descriptor handle (a UINT64) to write, or null, for the call.");
            let _ = writeln!(text, "    let _ = unsafe {{ write_bytes(p0, &start.to_le_bytes()) }};\n    p0\n}}\n");
        } else {
            let _ = writeln!(text, "/// `{place}` as the C side calls it, answered by the serving glue (the descriptor line, src/api.rs): its own
/// increment for a heap type, for one of its objects; zero otherwise. The implementation is never asked.
///
/// # Safety
/// Nothing is read or written through a pointer.");
            let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{place}, which the C side calls\")]");
            let _ = writeln!(text, "pub(crate) unsafe extern \"system\" fn {slot}_answered<V: Send + Sync + 'static>({}) -> {returned} {{", list.join(NAME_LIST_SEPARATOR));
            let _ = writeln!(text, "    guarded(0, || if object::<V>(KEY, this.addr()).is_some() {{ crate::descriptors::served_increment(p0) }} else {{ 0 }})\n}}\n");
        }
        Some(text)
    }

    /// Returns whether `place` is a method of the descriptor line's device kind, in the API whose glue is being written.
    pub(super) fn of_descriptor_device(&self, place: &str) -> bool {
        let Some((device_kind, _)) = self.descriptor_kinds(self.current.get()) else { return false };
        self.g.kind_named(place.split(PATH_SEPARATOR).next().unwrap_or_default()) == Some(device_kind)
    }

    /// Returns, when `place` is the GPU address line's making method, the resource kind and the name of its description's parameter.
    pub(super) fn made_buffer(&self, place: &str) -> Option<(usize, String)> {
        let (_, resource_kind) = self.address_kinds(self.current.get())?;
        let Some(Exception::Addresses { made_by, desc, .. }) = self.g.addresses_line() else { return None };
        (*made_by == place).then(|| (resource_kind, names::value_name(desc)))
    }

    /// Returns, when `place` is the descriptor line's making method, the heap kind and the name of its description's parameter.
    pub(super) fn made_heap(&self, place: &str) -> Option<(usize, String)> {
        let (_, heap_kind) = self.descriptor_kinds(self.current.get())?;
        let Some(Exception::Descriptors { made_by, desc, .. }) = self.g.descriptors_line() else { return None };
        (*made_by == place).then(|| (heap_kind, names::value_name(desc)))
    }

    /// Returns whether an object argument `held` is of the call's device, and the statement refusing the call when not.
    ///
    /// `held` is a `Found`, or the `Found` enum of a reference of several kinds. The device line (heaps.rs `owned_by`)
    /// judges an argument every kind of which it judges by its device; none otherwise.
    ///
    /// The device is held for the comparison alone: the call holds no reference of it while the implementation runs.
    fn argument_owner(&self, kinds: &[usize], several: bool, place: &str, status: bool) -> Option<(String, &'static str)> {
        if !super::all_judged(kinds, &self.descriptor_device_kinds(self.current.get())) {
            return None;
        }
        let refused = if status { "return Err(E_INVALIDARG);" } else { "return None;" };
        let device = self.call_device_now(place);
        let owned = if several { format!("crate::heaps::same_device(held.related(crate::heaps::DEVICE_ROLE, 0), {device}.as_ref())") } else { format!("crate::heaps::owned_by(held, {device}.as_ref())") };
        Some((owned, refused))
    }

    /// Returns the path of the trait's `Descriptor` of a serving entry's descriptor.
    ///
    /// Once per entry it also writes the binding of `call_device`, the device the call is of: the object itself for a
    /// method of the device, else the device that made it (its record's relation).
    fn descriptor_path(&self, inner: &mut String, place: &str, bound: &mut bool) -> String {
        self.bind_call_device(inner, place, bound);
        format!("{}::Descriptor", alias(self.g.apis[self.current.get()]))
    }

    /// Binds `call_device`, the device a serving entry's call is of, once per entry (the descriptor and GPU address lines).
    ///
    /// The object itself for a method of the device, else the device that made it (its record's relation).
    fn bind_call_device(&self, inner: &mut String, place: &str, bound: &mut bool) {
        if *bound {
            return;
        }
        *bound = true;
        let _ = writeln!(inner, "            let call_device = {};", self.call_device_now(place));
    }

    /// Returns the device a serving entry's call is of, as an expression of an `Option<Counted>` (the same as `bind_call_device` binds), for one comparison.
    fn call_device_now(&self, place: &str) -> &'static str {
        if self.of_descriptor_device(place) { "crate::heaps::identity_of(&found)" } else { "related_of(&found, crate::heaps::DEVICE_ROLE, u32::MIN)" }
    }

    /// Returns the path of the trait's `GpuAddress`, named from this API's direct crate.
    fn address_path(&self) -> String {
        format!("{}::GpuAddress", alias(self.g.apis[self.current.get()]))
    }

    /// Returns the bytes the system reads from a GPU address, as an expression over the structure holding it.
    ///
    /// `need` says how (src/api.rs `Need`); `value.` is prefixed to a field, and is empty for an address by value;
    /// `wide` says that the field is already a UINT64.
    pub(super) fn need_of(need: crate::api::Need, value: &str, wide: bool) -> String {
        match need {
            crate::api::Need::Within => "1_u64".to_string(),
            crate::api::Need::Field(field) if wide => format!("{value}.{}", crate::names::value_name(field)),
            crate::api::Need::Field(field) => format!("u64::from({value}.{})", crate::names::value_name(field)),
            crate::api::Need::Bytes(bytes) => format!("{bytes}_u64"),
        }
    }

    /// Returns the statement keeping one text of an element the serving glue read (`text`, none for null or an unended text).
    ///
    /// `read` refuses the call for none.
    ///
    /// A text that may be null (src/api.rs `Exception::TextOrNull`) is none for a null address, and only an unended one
    /// refuses the call.
    fn text_kept(or_null: bool, read: &str) -> String {
        if or_null {
            format!("texts.push(if address.is_null() {{ None }} else {{ Some(std::ffi::CString::new({read}).unwrap_or_default()) }});")
        } else {
            format!("texts.push(Some(std::ffi::CString::new({read}).unwrap_or_default()));")
        }
    }

    /// Writes how the serving glue reads each field of `name` that points at memory of its own or is an object.
    ///
    /// The structure is read from C into `{name}_bytes` and decoded into the mutable `name` (src/glue.rs `Indirect`).
    /// What each field points at is copied once, as many elements as its count field says (none past the glue's limit,
    /// `most_of`; none read for a count of zero), each element's texts up to their first zero unit. An object is one of
    /// the serving glue's of the field's kind, or null, and one the descriptor line judges by its device only of the
    /// call's device (heaps.rs `owned_by`). Anything else refuses the call before the implementation is asked.
    #[allow(clippy::too_many_arguments, reason = "the structure's own parts")]
    fn indirect_read(&self, inner: &mut String, coded: &super::Coded, name: &str, place: &str, metadata: &str, api_type: &str, status: bool) {
        let fail = |expression: &str| if status { format!("{expression}.ok_or(E_INVALIDARG)?") } else { format!("{expression}?") };
        let refused = refusal(status);
        let judged = self.descriptor_device_kinds(self.current.get());
        for (index, item) in coded.indirect.iter().enumerate() {
            let at_name = format!("{name}_{index}");
            let label = &item.label;
            let rust = &item.rust;
            let offsets = format!("POINTED_{}[{index}]", coded.ident.to_ascii_uppercase());
            let address = format!("core::ptr::with_exposed_provenance::<u8>(get_usize(&{name}_bytes, {offsets}.0))");
            if let super::Pointed::Object { kind } = &item.what {
                let kind_type = self.kind_type(*kind, api_type);
                let _ = writeln!(inner, "            // `{label}`: null, or an object of the serving glue's.");
                let _ = writeln!(inner, "            let {at_name}_address = get_usize(&{name}_bytes, {offsets}.0);");
                let _ = writeln!(inner, "            let {at_name}_found = if {at_name}_address == usize::MIN {{ None }} else {{ Some({}) }};", fail(&format!("object::<{kind_type}>(KEY, {at_name}_address)")));
                if judged.contains(kind) {
                    // Of the call's device only (the descriptor line's owners), the device held for the comparison alone: the
                    // call holds no reference of it while the implementation runs.
                    let _ = writeln!(inner, "            if {at_name}_found.as_ref().is_some_and(|held| !crate::heaps::owned_by(held, {}.as_ref())) {{ return {refused}; }}", self.call_device_now(place));
                }
                let _ = writeln!(inner, "            {name}.{rust} = {at_name}_found.as_ref().map(|found| found.value());");
                continue;
            }
            let Some((_, _, count_type, count_label)) = &item.count else { continue };
            let count_at = format!("{offsets}.1");
            // The element's size, and as the generated text names it: from its type (`super::size_text`).
            let (size, sized) = match &item.what {
                super::Pointed::Bytes => (1, "1".to_string()),
                super::Pointed::Values { rust, size } => (*size, super::size_text(&Part::Value { c: (*rust).to_string(), rust: (*rust).to_string(), form: ValueForm::Same }, *size)),
                super::Pointed::Records { coded } => (coded.size, super::size_text(&Part::StructIn { optional: false, coded: (**coded).clone() }, coded.size)),
                super::Pointed::Object { .. } => continue,
            };
            let chunk = format!("{{ {sized} }}");
            let count = if *count_type == rust_types::USIZE { format!("Some(get_usize(&{name}_bytes, {count_at}))") } else { format!("usize::try_from(get_{count_type}(&{name}_bytes, {count_at})).ok()") };
            let most = super::most_of(&item.what);
            let _ = writeln!(inner, "            let {at_name}_count = {};", fail(&format!("{count}.filter(|count| *count <= {most})")));
            let _ = writeln!(inner, "            let {at_name}_bytes = if {at_name}_count == 0 {{ Some(Vec::new()) }} else {{");
            let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}'s {label}, as the header declares it for the C side\")]");
            let why = match &item.what {
                super::Pointed::Bytes => format!("the exception line of src/api.rs names `{count_label}` as the length of `{label}`, bytes the system only reads"),
                super::Pointed::Values { .. } | super::Pointed::Records { .. } | super::Pointed::Object { .. } => format!("the metadata's `NativeArrayInfo` names `{count_label}` as the count of `{label}`"),
            };
            let _ = writeln!(inner, "                // SAFETY: {why}: that many elements of {size} bytes, readable for the call.");
            let _ = writeln!(inner, "                unsafe {{ read_only_at({address}, {}) }}\n            }};", super::times(&format!("{at_name}_count"), &sized));
            let _ = writeln!(inner, "            let {at_name}_bytes = {};", fail(&format!("{at_name}_bytes")));
            match &item.what {
                super::Pointed::Bytes => {
                    let _ = writeln!(inner, "            {name}.{rust} = {at_name}_bytes;");
                }
                super::Pointed::Values { rust: element, .. } => {
                    let _ = writeln!(inner, "            {name}.{rust} = {at_name}_bytes.as_chunks::<{chunk}>().0.iter().map(|element| get_{element}(element, usize::MIN)).collect();");
                }
                // (Every array of structures a description of the set points at holds texts: the only form written.)
                super::Pointed::Records { coded: element } => {
                    // Each element's texts, copied once each up to its first zero unit; an unended text refuses the call,
                    // and so does a null one unless it may be null (`text_kept`).
                    let _ = writeln!(inner, "            for element in {at_name}_bytes.as_chunks::<{chunk}>().0 {{");
                    let _ = writeln!(inner, "                let mut texts = Vec::new();");
                    for (text_index, (field, _, _, or_null)) in element.texts.iter().enumerate() {
                        let _ = writeln!(inner, "                let address = core::ptr::with_exposed_provenance::<u8>(get_usize(element, TEXTS_{}[{text_index}]));", element.ident.to_ascii_uppercase());
                        let _ = writeln!(inner, "                #[expect(unsafe_code, reason = \"{place}: {metadata}'s {label}'s {field}, as the header declares it for the C side\")]");
                        let _ = writeln!(inner, "                // SAFETY: each element's `{field}` is a `PSTR` and `In`: bytes ending at the first zero byte, readable for the call, or null.");
                        let _ = writeln!(inner, "                let text = unsafe {{ read_text(address, size_of::<u8>(), MOST_TEXT_UNITS) }};");
                        let _ = writeln!(inner, "                {}", Self::text_kept(*or_null, &fail("text")));
                    }
                    let _ = writeln!(inner, "                {name}.{rust}.push(decode_{}_with(element, texts));\n            }}", element.ident);
                }
                super::Pointed::Object { .. } => {}
            }
        }
    }

    /// Returns an expression judging each GPU address of the structure `value` (its C form, `<u64>`) the serving glue decoded.
    ///
    /// An `Option` of a tuple holding, per address, the buffer found and the offset (an `Option` of them for an address
    /// a field leaves unused, none when unused); none when any is refused.
    fn addresses_judged(&self, coded: &super::Coded, value: &str) -> String {
        let each: Vec<String> = coded
            .addresses
            .iter()
            .map(|(field, need, unused_when, _, wide)| {
                let judged = format!("crate::buffers::served_buffer({value}.{field}, {}, call_device.as_ref())", Self::need_of(*need, value, *wide));
                match unused_when {
                    // Unused (any value) when the field is zero: none, and nothing judged.
                    Some(unused) => format!("if {value}.{unused} == 0 {{ Some(None) }} else {{ {judged}.map(Some) }}"),
                    None => judged,
                }
            })
            .collect();
        if let [one] = each.as_slice() {
            return format!("({one}).map(|a0| (a0,))");
        }
        let bound: Vec<String> = (0..each.len()).map(|at| format!("Some(a{at})")).collect();
        let held: Vec<String> = (0..each.len()).map(|at| format!("a{at}")).collect();
        format!("match ({},) {{ ({},) => Some(({},)), _ => None }}", each.join(NAME_LIST_SEPARATOR), bound.join(NAME_LIST_SEPARATOR), held.join(NAME_LIST_SEPARATOR))
    }

    /// Returns the structure `value` (its C form) as the trait holds it, its GPU addresses from `held` (what `addresses_judged` answered).
    fn addresses_built(&self, coded: &super::Coded, value: &str, held: &str) -> String {
        let path = coded.path.trim_end_matches("<u64>");
        let address = self.address_path();
        let fields: Vec<String> = coded
            .fields
            .iter()
            .map(|field| match coded.addresses.iter().position(|(name, ..)| name == field) {
                Some(at) if coded.addresses[at].2.is_some() => format!("{field}: {held}.{at}.as_ref().map(|(found, offset)| {address} {{ resource: found.value(), offset: *offset }})"),
                Some(at) => format!("{field}: {address} {{ resource: {held}.{at}.0.value(), offset: {held}.{at}.1 }}"),
                None => format!("{field}: {value}.{field}"),
            })
            .collect();
        format!("{path} {{ {} }}", fields.join(NAME_LIST_SEPARATOR))
    }

    fn method_name_of(method: &Method, export: bool, writer: &Writer<'_, '_>) -> String {
        if export {
            let prefixes = writer.g.apis[writer.current.get()].function_prefixes;
            names::escaped(snake(names::strip_first(&method.name, prefixes)))
        } else {
            Self::method_name(method)
        }
    }
}

/// Returns the line of `slot`'s entry in its interface's table: the glue's function, or the refusal of a form it carries not.
///
/// Nothing where the glue knows no calling convention of the form, which fails the generator (no null entry is ever
/// written).
fn table_entry(writer: &Writer<'_, '_>, slot: &Slot<'_>) -> String {
    let Some(glued) = &slot.glued else {
        return match writer.refusal(slot.method) {
            Ok(refusal) => {
                let mut list = vec![RAW.to_string()];
                list.extend(refusal.params.iter().map(|(_, c, _)| c.clone()));
                let returns = if refusal.returned == UNIT { String::new() } else { format!(" -> {}", refusal.returned) };
                format!("    pub {}: unsafe extern \"system\" fn({}){returns},\n", slot.name, list.join(NAME_LIST_SEPARATOR))
            }
            Err(why) => {
                writer.failures.borrow_mut().push(format!("NULL ENTRY {}::{}: {why}", slot.interface.1, slot.method.name));
                String::new()
            }
        };
    };
    format!("    pub {}: {},\n", slot.name, writer.fn_type(glued, true))
}

/// What stands before the places of the tables' entries: the form they are written in, and what they are for.
const ENTRIES_OF_TABLES: &str = r#"/// Writes down where each entry of each table lies.
macro_rules! entries {
    ($($table:ident of $interface:ident { $($of:ident::$method:ident is $entry:ident,)* })*) => {
        &[$($((stringify!($interface), concat!(stringify!($of), "::", stringify!($method)), core::mem::offset_of!($table, $entry)),)*)*]
    };
}

/// Where each entry of each table lies: the table's interface, the method's documented path, and how many bytes into the table it is.
/// The C between the glues (tests/documented) says where the header puts each.
"#;

pub(in crate::emit) fn write_direct(writer: &Writer<'_, '_>, api: usize, crate_folder: &Path) -> Result<String, String> {
    let g = writer.g;
    writer.current.set(api);
    writer.coded.borrow_mut().clear();
    writer.codecs.borrow_mut().clear();
    writer.pointed_written.borrow_mut().clear();
    writer.mirrors.borrow_mut().clear();
    writer.union_tests.borrow_mut().clear();
    let spec = g.apis[api];
    let mut abi = String::new();
    let mut serve = String::new();
    let mut tables = String::new();
    let mut report = String::new();
    let interfaces: Vec<Key> = g.interface_api.iter().filter(|(_, a)| **a == api).map(|(k, _)| k.clone()).collect();
    // The C tables and their serving entries.
    let mut entries_written: BTreeSet<String> = BTreeSet::new();
    let mut entries_laid_out = String::new();
    for interface_key in &interfaces {
        let trait_name = &g.trait_names[interface_key];
        let table = format!("{trait_name}Table");
        let slots = writer.slots(interface_key);
        let _ = writeln!(abi, "/// `{}`'s table of entry points, in the metadata's order; every entry is a function (none is null).", interface_key.1);
        let _ = writeln!(abi, "#[repr(C)]\npub struct {table} {{\n    pub unknown: UnknownTable,");
        let _ = writeln!(entries_laid_out, "    {table} of {} {{", interface_key.1);
        for slot in &slots {
            abi.push_str(&table_entry(writer, slot));
            let _ = writeln!(entries_laid_out, "        {} is {},", names::path(&slot.interface.1, &slot.method.name), slot.name);
        }
        entries_laid_out.push_str("    }\n");
        let _ = writeln!(abi, "}}\n");
        let _ = writeln!(abi, "// SAFETY: `{table}` lays out `{}` as the metadata orders its methods, after IUnknown's three; its objects", interface_key.1);
        let _ = writeln!(abi, "// may be called and released from any thread (COM's free threading), except where a kind's glue says otherwise.");
        let _ = writeln!(abi, "#[expect(unsafe_code, reason = \"the layout and threads of the table of {}\")]", interface_key.1);
        let _ = writeln!(abi, "unsafe impl Interface for {table} {{\n    fn unknown(&self) -> &UnknownTable {{\n        &self.unknown\n    }}\n}}\n");
        // Serving entries for this interface's own methods.
        for slot in slots.iter().filter(|slot| slot.interface == *interface_key) {
            if let Some(glued) = &slot.glued
                && writer.g.mapped_line_of(&names::path(&slot.interface.1, &slot.method.name)).is_none()
                && entries_written.insert(slot.name.clone())
            {
                let bound = writer.trait_path(&slot.interface);
                let place = names::path(&slot.interface.1, &slot.method.name);
                serve.push_str(&writer.serving_entry(&slot.name, slot.method, glued, Some(&bound), "", &place));
                writer.outcomes.borrow_mut().entry(place.clone()).or_default().serving.insert(format!("{GLUED}: the entry calls the implementation"));
                writer.glued.borrow_mut().push(place);
            }
        }
        // Entries that refuse a method no form of the glue carries: nothing read, COM's null through each out-pointer and
        // zeros through each value out of a fixed size, and the API's refusal answered (E_NOTIMPL, or no result).
        // The Mapped line's Map and Unmap: refused by the serving glue (src/api.rs `Exception::Mapped`), whose entry keeps the
        // C signature the calling glue calls the system with.
        for slot in slots.iter().filter(|slot| slot.interface == *interface_key) {
            let place = names::path(&slot.interface.1, &slot.method.name);
            if writer.g.mapped_line_of(&place).is_none() {
                continue;
            }
            let Some(glued) = &slot.glued else { continue };
            if !entries_written.insert(slot.name.clone()) {
                continue;
            }
            serve.push_str(&writer.mapped_refusal_entry(&format!("{}_refused", slot.name), &place, glued, slot.method));
            let mut outcomes = writer.outcomes.borrow_mut();
            let outcome = outcomes.entry(place.clone()).or_default();
            outcome.reason.get_or_insert_with(|| "the Mapped line's: the serving glue could lend C only a copy of its own as the mapped memory, which a program can tell apart (d3d12.h lets a resource stay mapped while the GPU uses it), so it refuses Map and Unmap; the calling glue lends a buffer's own memory".to_string());
            outcome.serving.insert(if glued.status { "refused by the Mapped line: reads nothing, writes null through the address it would lend, answers E_NOTIMPL; the implementation is never asked".to_string() } else { "refused by the Mapped line: reads nothing, does nothing; the implementation is never asked".to_string() });
        }
        // (Each entry the glue carries is written above.)
        for slot in slots.iter().filter(|slot| slot.interface == *interface_key) {
            let Ok(refusal) = writer.refusal(slot.method) else { continue };
            if !entries_written.insert(slot.name.clone()) {
                continue;
            }
            let place = names::path(&slot.interface.1, &slot.method.name);
            // The descriptor line's start and increment: answered by the serving glue itself, never asking the
            // implementation (neither is a trait method).
            if let Some(answered) = writer.answered_entry(&slot.name, &place, &refusal) {
                serve.push_str(&answered);
                let mut outcomes = writer.outcomes.borrow_mut();
                let outcome = outcomes.entry(place.clone()).or_default();
                if writer.answers_address(&place) {
                    outcome.serving.insert("answered: the serving glue answers its own value (the GPU address line), never asking the implementation".to_string());
                    outcome.reason.get_or_insert_with(|| "the GPU address line's: the serving glue answers it, the calling glue asks it only to record a buffer it made".to_string());
                } else {
                    outcome.serving.insert("answered: the serving glue answers its own value (the descriptor line), never asking the implementation".to_string());
                    outcome.reason.get_or_insert_with(|| "the descriptor line's: the serving glue answers it, the calling glue asks it only to record a heap it made".to_string());
                }
                continue;
            }
            if !serve.contains("static REFUSALS_REACHED") {
                serve.push_str(REFUSAL_COUNT);
            }
            serve.push_str(&refusal_entry(&format!("{}_refused", slot.name), &place, &refusal));
            let writes: Vec<String> = refusal.params.iter().filter_map(|(param, _, writes)| match writes {
                Writes::Null => Some(format!("null through {param}")),
                Writes::Zeros(size) => Some(format!("{size} zero bytes through {param}")),
                Writes::Nothing => None,
            }).collect();
            let writes = if writes.is_empty() { "writes nothing".to_string() } else { format!("writes {}", writes.join(NAME_LIST_SEPARATOR)) };
            let mut outcomes = writer.outcomes.borrow_mut();
            let outcome = outcomes.entry(place.clone()).or_default();
            outcome.serving.insert(format!("refused: reads nothing, {writes}, answers {}", refusal.stated));
            if !g.read.interfaces[&slot.interface].methods.iter().any(|m| m.name == slot.method.name) {
                outcome.reason.get_or_insert_with(|| "left out of the set (src/api.rs `only`)".to_string());
            }
            drop(outcomes);
        }
        // The table, filled with the entries, for any object type that is this interface.
        // A table only another API's face uses, or none (an older version of a kind), is still written: one per interface.
        let _ = writeln!(tables, "#[allow(dead_code, reason = \"every interface's table is written; a kind's own uses its newest, a face another API's\")]");
        let _ = writeln!(tables, "impl<V: {}> Tables<V> {{", writer.trait_path(interface_key));
        let _ = writeln!(tables, "    /// `{}`'s table for objects of type `V`.", interface_key.1);
        let _ = writeln!(tables, "    pub const {}: &'static {table} = &{table} {{\n        unknown: unknown_table::<V>(),", upper(trait_name));
        for slot in &slots {
            if slot.glued.is_some() && writer.g.mapped_line_of(&names::path(&slot.interface.1, &slot.method.name)).is_some() {
                let _ = writeln!(tables, "        {}: {}_refused,", slot.name, slot.name);
            } else if slot.glued.is_some() {
                let _ = writeln!(tables, "        {}: {}::<V>,", slot.name, slot.name);
            } else if writer.answers(&names::path(&slot.interface.1, &slot.method.name)) {
                let _ = writeln!(tables, "        {}: {}_answered::<V>,", slot.name, slot.name);
            } else {
                let _ = writeln!(tables, "        {}: {}_refused,", slot.name, slot.name);
            }
        }
        let _ = writeln!(tables, "    }};\n}}\n");
    }
    let _ = writeln!(abi, "{ENTRIES_OF_TABLES}pub const ENTRIES: &[(&str, &str, usize)] = entries! {{\n{entries_laid_out}}};\n");
    // Interfaces each kind answers.
    let mut kinds_text = String::new();
    for kind in g.kinds.iter().filter(|kind| kind.api == api) {
        let fn_name = format!("{}_interfaces", snake(&kind.name));
        let mut bounds = vec![writer.trait_path(&kind.newest)];
        let faces = g.face_keys(kind);
        bounds.extend(faces.iter().map(|face| writer.trait_path(face)));
        let _ = writeln!(kinds_text, "/// The tables an object of the kind `{}` answers, by interface; IUnknown's is the first.", kind.name);
        let _ = writeln!(kinds_text, "pub fn {fn_name}<V: {}>(interface: &Guid) -> Option<Table> {{", bounds.join(" + "));
        let newest = &kind.newest;
        let ancestors: Vec<String> = g.kind_traits(kind).iter().map(|k| writer.iid(k)).collect();
        let table_const = format!("Tables::<V>::{}", upper(&g.trait_names[newest]));
        let _ = writeln!(kinds_text, "    if *interface == IID_IUNKNOWN || [{}].contains(interface) {{", ancestors.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(kinds_text, "        #[expect(unsafe_code, reason = \"a table of entry points the C side calls\")]");
        let _ = writeln!(kinds_text, "        // SAFETY: `{}Table` lays out `{}`, and each of its entries checks the type of the object it finds.", g.trait_names[newest], newest.1);
        let _ = writeln!(kinds_text, "        return Some(unsafe {{ Table::new({table_const}) }});\n    }}");
        for face in &faces {
            let face_api = g.interface_api[face];
            let ancestors: Vec<String> = g.bases_of(face).iter().filter(|k| g.interface_api.contains_key(*k)).map(|k| writer.iid(k)).collect();
            let table_const = if face_api == api { format!("Tables::<V>::{}", upper(&g.trait_names[face])) } else { format!("{}::Tables::<V>::{}", direct_alias(g.apis[face_api].folder), upper(&g.trait_names[face])) };
            let _ = writeln!(kinds_text, "    if [{}].contains(interface) {{", ancestors.join(NAME_LIST_SEPARATOR));
            let _ = writeln!(kinds_text, "        #[expect(unsafe_code, reason = \"a table of entry points the C side calls\")]");
            let _ = writeln!(kinds_text, "        // SAFETY: `{}Table` lays out `{}`, and each of its entries checks the type of the object it finds.", g.trait_names[face], face.1);
            let _ = writeln!(kinds_text, "        return Some(unsafe {{ Table::new({table_const}) }});\n    }}");
        }
        let _ = writeln!(kinds_text, "    None\n}}\n");
    }
    // Exports.
    let functions = writer.exports_of(api);
    let top = g.outside_top_path(api);
    let mut library = String::new();
    let mut exports_fn = String::new();
    // The test of `exports`, written as a test binary of its own (tests/modules.rs).
    let mut modules_tests = None;
    let mut export_fields = Vec::new();
    let mut system_entries = Vec::new();
    // Per export, per parameter: whether C may pass null for none (the test of `exports` passes null there).
    let mut absent: Vec<Vec<bool>> = Vec::new();
    for function in &functions {
        match writer.glue_of(function, &function.name) {
            Ok(glued) => {
                let name = snake(&function.name);
                let entry = format!("export_{name}");
                serve.push_str(&writer.serving_entry(&entry, function, &glued, None, &top, &function.name));
                system_entries.push((function.name.clone(), name.clone(), writer.c_signature(&glued)));
                absent.push(glued.parts.iter().map(|(_, part)| may_be_absent(part)).collect::<Vec<bool>>());
                export_fields.push((name, writer.fn_type(&glued, false), entry, glued));
                writer.outcomes.borrow_mut().entry(function.name.clone()).or_default().serving.insert(format!("{GLUED}: the export calls the implementation"));
                writer.glued.borrow_mut().push(function.name.clone());
            }
            Err(why) => {
                writer.not_glued.borrow_mut().push(format!("{}: {why}", function.name));
                let mut outcomes = writer.outcomes.borrow_mut();
                let outcome = outcomes.entry(function.name.clone()).or_default();
                outcome.reason = Some(why);
                outcome.serving.insert("not exported: C finds no such symbol in the served library".to_string());
            }
        }
    }
    if !export_fields.is_empty() {
        let _ = writeln!(library, "/// The library's exports, as C calls them.\n#[derive(Clone, Copy)]\npub struct Library {{");
        for (name, ty, _, _) in &export_fields {
            let _ = writeln!(library, "    pub {name}: {ty},");
        }
        let _ = writeln!(library, "}}\n");
        let _ = writeln!(exports_fn, "/// Every module served, for the life of the program: the exports find theirs by type.");
        let _ = writeln!(exports_fn, "static MODULES: Mutex<std::collections::BTreeMap<core::any::TypeId, Arc<dyn Any + Send + Sync>>> = Mutex::new(std::collections::BTreeMap::new());\n");
        let _ = writeln!(exports_fn, "fn module<M: Send + Sync + 'static>() -> Option<Arc<M>> {{");
        let _ = writeln!(exports_fn, "    let held = MODULES.lock().unwrap_or_else(PoisonError::into_inner).get(&core::any::TypeId::of::<M>()).cloned();");
        let _ = writeln!(exports_fn, "    held.and_then(|module| module.downcast::<M>().ok())\n}}\n");
        let _ = writeln!(exports_fn, "/// Keeps `offered` as the module of its type unless one is kept already, so that the first module of a type stays the");
        let _ = writeln!(exports_fn, "/// one the exports reach; the caller drops one not kept after the lock is given back.");
        let _ = writeln!(exports_fn, "fn keep_first(module_type: core::any::TypeId, offered: &Arc<dyn Any + Send + Sync>) {{");
        let _ = writeln!(exports_fn, "    MODULES.lock().unwrap_or_else(PoisonError::into_inner).entry(module_type).or_insert_with(|| Arc::clone(offered));\n}}\n");
        let _ = writeln!(exports_fn, "/// Serves `module` as the library: the exports C calls, which call it. A module of a type already served");
        let _ = writeln!(exports_fn, "/// is not replaced.");
        let mut wheres = Vec::new();
        let mut binds = Vec::new();
        for exception in spec.exceptions {
            let Exception::Binds { api: other_folder, name, kind } = exception else { continue };
            let Some(other) = g.apis.iter().position(|a| a.folder == *other_folder) else { continue };
            let Some(kind_index) = g.kind_named(kind) else { continue };
            let kind_type = writer.kind_type(kind_index, "M");
            wheres.push(format!("M: {}<{name} = {kind_type}>", g.outside_top_path(other)));
            binds.push(format!("    {}::bind_{}::<{kind_type}>({}::<{kind_type}>);", direct_alias(other_folder), snake(name), writer.interfaces_fn(kind_index, api)));
        }
        let signature = if wheres.is_empty() { format!("pub fn exports<M: {top}>(module: M) -> Library") } else { format!("pub fn exports<M>(module: M) -> Library\nwhere\n    M: {top},\n    {},", wheres.join(",\n    ")) };
        let _ = writeln!(exports_fn, "{signature} {{");
        for bind in &binds {
            let _ = writeln!(exports_fn, "{bind}");
        }
        // The first module of a type is kept; one not kept is dropped after the lock is given back (no code of the
        // module's runs under a lock of the glue's).
        let _ = writeln!(exports_fn, "    let offered: Arc<dyn Any + Send + Sync> = Arc::new(module);");
        let _ = writeln!(exports_fn, "    keep_first(core::any::TypeId::of::<M>(), &offered);");
        let _ = writeln!(exports_fn, "    drop(offered);");
        let fields: Vec<String> = export_fields.iter().map(|(name, _, entry, _)| format!("{name}: {entry}::<M>")).collect();
        let _ = writeln!(exports_fn, "    Library {{ {} }}\n}}\n", fields.join(NAME_LIST_SEPARATOR));
        // Any implementation reached as if it were the system's library: the calling glue over our own exports of it.
        if let Some(top_name) = spec.top_trait {
            let served = signature.replacen("pub fn exports<", "pub fn served<", 1).replacen("-> Library", &format!("-> crate::System{top_name}"), 1);
            let _ = writeln!(exports_fn, "/// The calling glue over the serving glue's own exports of `module`: `module` reached through both glues, as if\n/// it were the system's library.");
            let _ = writeln!(exports_fn, "{served} {{\n    let library = exports(module);");
            let _ = writeln!(exports_fn, "    #[expect(unsafe_code, reason = \"our own serving glue's exports, which take what the metadata gives\")]");
            let _ = writeln!(exports_fn, "    // SAFETY: each entry of `library` is this crate's serving export of that name, written from the same metadata.");
            let _ = writeln!(exports_fn, "    unsafe {{ crate::System{top_name}::new(library) }}\n}}\n");
            // Each export by its constant in its API's `names` module, as the test's crate names that crate.
            let named = |c_name: &str| g.text_path(c_name).map_or_else(|| format!("\"{c_name}\""), |path| format!("wcontainers_{path}"));
            modules_tests = Some(modules_test(top_name, &names::crate_name(&package(spec)), &system_entries, &absent, &named));
            if let Some(dll) = spec.library {
                exports_fn.push_str(&system_library(top_name, dll, &system_entries));
            }
            writer.system_entries.borrow_mut().insert(api, system_entries);
        }
    }
    // Held lookups of base-interface pointers (`ResourceRef` and the like) for the serving glue.
    let mut found_enums = String::new();
    for interface_key in g.needs_ref.borrow().iter().filter(|k| g.interface_api[*k] == api) {
        let name = format!("{}Ref", g.trait_names[interface_key]);
        let path = format!("{}::{name}", alias(spec));
        let held = format!("{name}Found");
        let _ = writeln!(found_enums, "/// A `{}*` the C side passed, found as one of our objects and held for the call.", interface_key.1);
        let _ = writeln!(found_enums, "pub enum {held}<A: {top}> {{");
        let kinds = g.kinds_deriving(interface_key);
        for &kind in &kinds {
            let _ = writeln!(found_enums, "    {}(Found<{}>),", g.kinds[kind].name, writer.kind_type(kind, API_PARAMETER));
        }
        let _ = writeln!(found_enums, "}}\n\nimpl<A: {top}> {held}<A> {{");
        let _ = writeln!(found_enums, "    /// Finds the object at this address, of any of the kinds, or none.\n    pub fn find(address: usize) -> Option<{held}<A>> {{");
        for &kind in &kinds {
            let _ = writeln!(found_enums, "        if let Some(found) = object::<{}>(KEY, address) {{ return Some({held}::{}(found)); }}", writer.kind_type(kind, API_PARAMETER), g.kinds[kind].name);
        }
        let _ = writeln!(found_enums, "        None\n    }}\n\n    /// The object as the trait takes it.\n    pub fn get(&self) -> {path}<'_, A> {{\n        match self {{");
        for &kind in &kinds {
            let _ = writeln!(found_enums, "            {held}::{0}(found) => {path}::{0}(found.value()),", g.kinds[kind].name);
        }
        let _ = writeln!(found_enums, "        }}\n    }}\n\n    /// The part of what the glue recorded about the object that is of type `R`, if any.\n    pub fn part<R: Any>(&self) -> Option<&R> {{\n        match self {{");
        for &kind in &kinds {
            let _ = writeln!(found_enums, "            {held}::{}(found) => found.part::<R>(),", g.kinds[kind].name);
        }
        let _ = writeln!(found_enums, "        }}\n    }}");
        // Where the device line judges objects by their device: the object related to it as `role`, as `related_of` answers.
        if writer.descriptor_kinds(api).is_some() {
            let _ = writeln!(found_enums, "\n    /// The object related to it as `role` at `index` in what the glue recorded, if any is alive (`related_of`).\n    pub fn related(&self, role: &'static str, index: u32) -> Option<wcontainers_component_object_model_direct::Counted> {{\n        match self {{");
            for &kind in &kinds {
                let _ = writeln!(found_enums, "            {held}::{}(found) => related_of(found, role, index),", g.kinds[kind].name);
            }
            let _ = writeln!(found_enums, "        }}\n    }}");
        }
        let _ = writeln!(found_enums, "}}\n");
    }
    // An `IUnknown*` the C side passed: one of our objects of the API's kinds, or any other COM object.
    if g.needs_unknown.borrow().contains(&api) {
        let path = format!("{}::UnknownRef", alias(spec));
        let _ = writeln!(found_enums, "/// An `IUnknown*` the C side passed: one of our objects of a kind of this API, held for the call, or any other.");
        let _ = writeln!(found_enums, "pub enum UnknownFound<A: {top}> {{");
        let own: Vec<usize> = g.kinds_of(api).collect();
        for &kind in &own {
            let _ = writeln!(found_enums, "    {}(Found<{}>),", g.kinds[kind].name, writer.kind_type(kind, API_PARAMETER));
        }
        let _ = writeln!(found_enums, "    Unknown(Foreign),\n}}\n\nimpl<A: {top}> UnknownFound<A> {{");
        let _ = writeln!(found_enums, "    /// Finds the object at this address: one of ours, else the C side's, of which it takes a reference; none for null.\n    ///\n    /// # Safety\n    /// `raw` is null or a live COM object, for the call.");
        let _ = writeln!(found_enums, "    #[expect(unsafe_code, reason = \"an IUnknown* the C side passes in\")]\n    pub unsafe fn find(raw: Raw) -> Option<UnknownFound<A>> {{\n        #[deny(unsafe_code)]\n        let body = move || {{\n            let address = raw.addr();");
        for &kind in &own {
            let _ = writeln!(found_enums, "            if let Some(found) = object::<{}>(KEY, address) {{ return Some(UnknownFound::{}(found)); }}", writer.kind_type(kind, API_PARAMETER), g.kinds[kind].name);
        }
        let _ = writeln!(found_enums, "            #[expect(unsafe_code, reason = \"an IUnknown* the C side passes in\")]\n            // SAFETY: the caller's promise.\n            let foreign = unsafe {{ ForeignUnknown::from_borrowed(raw) }}?;");
        let _ = writeln!(found_enums, "            Some(UnknownFound::Unknown(Foreign::new(address, Arc::new(foreign))))\n        }};\n        body()\n    }}\n");
        let _ = writeln!(found_enums, "    /// The object as the trait takes it.\n    pub fn get(&self) -> {path}<'_, A> {{\n        match self {{");
        for &kind in &own {
            let _ = writeln!(found_enums, "            UnknownFound::{0}(found) => {path}::{0}(found.value()),", g.kinds[kind].name);
        }
        let _ = writeln!(found_enums, "            UnknownFound::Unknown(foreign) => {path}::Unknown(foreign),\n        }}\n    }}\n}}\n");
    }
    // The length of memory lent by Map, by the resource's shape: the calling glue views what the documentation lets a
    // program view (`mapped_length_*`), the serving glue lends whole rows and slices at the pitches (`lent_length_*`).
    for exception in spec.exceptions {
        let Exception::Lent { method, resource, .. } = exception else { continue };
        let Some((interface, method_name)) = method.split_once(PATH_SEPARATOR) else { continue };
        let Some(method) = g.read.interfaces.iter().find(|(k, _)| k.1 == interface).and_then(|(_, i)| i.methods.iter().find(|m| m.name == method_name)) else { continue };
        let Some(resource_key) = method.params.iter().find(|p| p.name == *resource).and_then(|p| crate::emit::named(&p.ty)) else { continue };
        let path = format!("{}::{}Ref", alias(spec), g.trait_names[&resource_key]);
        let _ = writeln!(found_enums, "/// The bytes of the system's memory Map lends that the calling glue views, for a subresource of `resource` whose rows\n/// start `row_pitch` apart and slices `depth_pitch` apart, by the shape's rule from its description; none for a shape no\n/// rule covers.");
        let _ = writeln!(found_enums, "pub fn mapped_length<A: {top}>(resource: &{path}<'_, A>, subresource: u32, row_pitch: u32, depth_pitch: u32) -> Option<usize> {{\n    match resource {{");
        for kind in g.kinds_deriving(&resource_key) {
            let kind_name = &g.kinds[kind].name;
            let shape = [crate::api::Shape::Buffer, crate::api::Shape::Texture1D, crate::api::Shape::Texture2D, crate::api::Shape::Texture3D].into_iter().find(|shape| shape.kind() == **kind_name);
            match shape {
                Some(shape) => {
                    let trait_path = writer.trait_path(&g.kinds[kind].root);
                    let _ = writeln!(found_enums, "        {path}::{kind_name}(object) => crate::lengths::mapped_length_{}(&{trait_path}::get_desc(*object), subresource, row_pitch, depth_pitch),", shape.suffix());
                }
                None => {
                    let _ = writeln!(found_enums, "        {path}::{kind_name}(_) => None,");
                }
            }
        }
        let _ = writeln!(found_enums, "    }}\n}}\n");
        // The serving glue's form: the description the caller made the resource with, if recorded.
        let found_path = format!("{}Found", path.rsplit(PATH_SEPARATOR).next().unwrap_or(""));
        let _ = writeln!(found_enums, "/// The bytes the serving glue lends for a subresource of one of our resources mapped at the implementation's pitches:\n/// whole rows and slices, from the description it was made with, when the glue recorded one.");
        let _ = writeln!(found_enums, "pub fn mapped_length_found<A: {top}>(resource: &{found_path}<A>, subresource: u32, row_pitch: u32, depth_pitch: u32) -> Option<usize> {{\n    match resource {{");
        for kind in g.kinds_deriving(&resource_key) {
            let kind_name = &g.kinds[kind].name;
            let shape = [crate::api::Shape::Buffer, crate::api::Shape::Texture1D, crate::api::Shape::Texture2D, crate::api::Shape::Texture3D].into_iter().find(|shape| shape.kind() == **kind_name);
            match shape {
                Some(shape) => {
                    let root = &g.kinds[kind].root;
                    let trait_path = writer.trait_path(root);
                    let desc_path = g.read.interfaces[root].methods.iter().find(|m| m.name == "GetDesc").and_then(|m| m.params.first()).and_then(|p| crate::emit::pointee(&p.ty)).and_then(|(inner, _, _)| crate::emit::named(inner)).map(|k| writer.record_path(&k)).unwrap_or_default();
                    let _ = writeln!(found_enums, "        {found_path}::{kind_name}(found) => {{\n            let desc = found.part::<Recorded<{desc_path}>>().map_or_else(|| {trait_path}::get_desc(found.value()), |recorded| recorded.0);");
                    let _ = writeln!(found_enums, "            crate::lengths::lent_length_{0}(&desc, subresource, row_pitch, depth_pitch).filter(|length| crate::lengths::within_served_bound_{0}(&desc, subresource, *length))\n        }}", shape.suffix());
                }
                None => {
                    let _ = writeln!(found_enums, "        {found_path}::{kind_name}(_) => None,");
                }
            }
        }
        let _ = writeln!(found_enums, "    }}\n}}\n");
    }
    // The length of bytes uploaded into a subresource, by the resource's shape: the same rule in both glues, the serving
    // glue's only from a recorded description.
    if let Some(Exception::Upload { method, resource, .. }) = spec.exceptions.iter().find(|e| matches!(e, Exception::Upload { .. }))
        && let Some((interface, method_name)) = method.split_once(PATH_SEPARATOR)
        && let Some(method) = g.read.interfaces.iter().find(|(k, _)| k.1 == interface).and_then(|(_, i)| i.methods.iter().find(|m| m.name == method_name))
        && let Some(resource_key) = method.params.iter().find(|p| p.name == *resource).and_then(|p| crate::emit::named(&p.ty))
    {
        let path = format!("{}::{}Ref", alias(spec), g.trait_names[&resource_key]);
        let found_path = format!("{}Found", path.rsplit(PATH_SEPARATOR).next().unwrap_or(""));
        let region_path = format!("{}::structures::Box", alias(spec));
        let _ = writeln!(found_enums, "/// The bytes an upload into a subresource of `resource` reads: the box's (the whole subresource's for none), rows\n/// `row_pitch` and slices `depth_pitch` apart, by the shape's rule from its description; none for a shape no rule covers or\n/// a box outside the subresource.");
        let _ = writeln!(found_enums, "pub fn upload_length<A: {top}>(resource: &{path}<'_, A>, subresource: u32, region: Option<&{region_path}>, row_pitch: u32, depth_pitch: u32) -> Option<usize> {{\n    match resource {{");
        for kind in g.kinds_deriving(&resource_key) {
            let kind_name = &g.kinds[kind].name;
            let shape = [crate::api::Shape::Buffer, crate::api::Shape::Texture1D, crate::api::Shape::Texture2D, crate::api::Shape::Texture3D].into_iter().find(|shape| shape.kind() == **kind_name);
            match shape {
                Some(shape) => {
                    let trait_path = writer.trait_path(&g.kinds[kind].root);
                    let _ = writeln!(found_enums, "        {path}::{kind_name}(object) => crate::lengths::upload_length_{}(&{trait_path}::get_desc(*object), subresource, region, row_pitch, depth_pitch),", shape.suffix());
                }
                None => {
                    let _ = writeln!(found_enums, "        {path}::{kind_name}(_) => None,");
                }
            }
        }
        let _ = writeln!(found_enums, "    }}\n}}\n");
        let _ = writeln!(found_enums, "/// `upload_length` for one of our resources: only from the description it was made with, which the glue recorded;\n/// none for a resource it did not record.");
        let _ = writeln!(found_enums, "pub fn upload_length_found<A: {top}>(resource: &{found_path}<A>, subresource: u32, region: Option<&{region_path}>, row_pitch: u32, depth_pitch: u32) -> Option<usize> {{\n    match resource {{");
        for kind in g.kinds_deriving(&resource_key) {
            let kind_name = &g.kinds[kind].name;
            let shape = [crate::api::Shape::Buffer, crate::api::Shape::Texture1D, crate::api::Shape::Texture2D, crate::api::Shape::Texture3D].into_iter().find(|shape| shape.kind() == **kind_name);
            match shape {
                Some(shape) => {
                    let root = &g.kinds[kind].root;
                    let desc_path = g.read.interfaces[root].methods.iter().find(|m| m.name == "GetDesc").and_then(|m| m.params.first()).and_then(|p| crate::emit::pointee(&p.ty)).and_then(|(inner, _, _)| crate::emit::named(inner)).map(|k| writer.record_path(&k)).unwrap_or_default();
                    let _ = writeln!(found_enums, "        {found_path}::{kind_name}(found) => found.part::<Recorded<{desc_path}>>().and_then(|recorded| crate::lengths::upload_length_{}(&recorded.0, subresource, region, row_pitch, depth_pitch)),", shape.suffix());
                }
                None => {
                    let _ = writeln!(found_enums, "        {found_path}::{kind_name}(_) => None,");
                }
            }
        }
        let _ = writeln!(found_enums, "    }}\n}}\n");
    }
    // A bound object: the tables of the type an API built on this one binds, which that API's glue registers.
    for exception in spec.exceptions {
        let Exception::BoundObject { name, .. } = exception else { continue };
        let snake_name = snake(name);
        let upper_name = snake_name.to_ascii_uppercase();
        let _ = writeln!(found_enums, "/// The tables of each type served as a `{name}`, by the glue of the API that binds it.\nstatic BOUND_{upper_name}: Mutex<std::collections::BTreeMap<core::any::TypeId, Interfaces>> = Mutex::new(std::collections::BTreeMap::new());\n");
        let _ = writeln!(found_enums, "/// Registers the tables of `B`, the type an API built on this one binds as its `{name}`.\npub fn bind_{snake_name}<B: 'static>(interfaces: Interfaces) {{");
        let _ = writeln!(found_enums, "    BOUND_{upper_name}.lock().unwrap_or_else(PoisonError::into_inner).entry(core::any::TypeId::of::<B>()).or_insert(interfaces);\n}}\n");
        let _ = writeln!(found_enums, "/// Returns the tables registered for `B`, if any.\npub fn bound_{snake_name}<B: 'static>() -> Option<Interfaces> {{");
        let _ = writeln!(found_enums, "    BOUND_{upper_name}.lock().unwrap_or_else(PoisonError::into_inner).get(&core::any::TypeId::of::<B>()).copied()\n}}\n");
    }
    let calling = writer.calling(api, &export_fields.iter().map(|(n, _, _, gl)| (n.clone(), gl)).collect::<Vec<_>>(), &functions);
    // The crate's files.
    let folder = crate_folder.join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER);
    std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
    let codecs = writer.codecs.replace(String::new());
    let data = format!("//! {HEADER}\n//!\n//! Every structure this crate passes, as the bytes C lays it out in.\n\n#![allow(dead_code, unused_imports, reason = \"each structure's both forms are written; a method may use one\")]\n{BYTES_HELPERS}\n{codecs}");
    let mut serving = String::new();
    let _ = writeln!(serving, "//! {HEADER}\n//!\n//! The serving glue: raw C calls in, any implementation of the traits out.\n");
    serving.push_str("#![allow(unused_variables, unused_imports, non_snake_case, clippy::let_unit_value, clippy::unit_arg, reason = \"generated: every method has the same shape\")]\n\n");
    let _ = writeln!(serving, "use core::marker::PhantomData;\nuse std::any::Any;\nuse std::sync::{{Arc, Mutex, PoisonError}};\n");
    let _ = writeln!(serving, "use wcontainers_component_object_model::structures::Guid;");
    serving.push_str(STATUS_IMPORTS);
    serving.push(LINE_END);
    let _ = writeln!(serving, "use wcontainers_component_object_model::structures::Foreign;");
    let _ = writeln!(serving, "{MEMORY_WRITER_IMPORT}");
    let _ = writeln!(serving, "use wcontainers_component_object_model_direct::{{IID_IUNKNOWN, MOST_TEXT_UNITS, ForeignUnknown, Found, Interfaces, Lendings, Raw, Recorded, Shadow, Shield, Table, counted, guarded, object, query, read_bytes, read_only_at, read_text, record, record_related, related_of, relate, relate_at, related, related_at, serve, status, unknown_table, writable_at, write_bytes}};\n");
    let _ = writeln!(serving, "use crate::KEY;\nuse crate::abi::*;\nuse crate::data::*;\n");
    let _ = writeln!(serving, "/// The tables of this API's interfaces, for objects of type `V`.\npub struct Tables<V>(PhantomData<V>);\n");
    serving.push_str(&tables);
    serving.push_str(&kinds_text);
    serving.push_str(&found_enums);
    serving.push_str(&exports_fn);
    serving.push_str(&serve);
    let abi_text = format!("//! {HEADER}\n//!\n//! The C tables of this API's interfaces, and its library's exports.\n\nuse wcontainers_component_object_model_direct::{{Interface, Raw, UnknownTable}};\n\n{abi}{library}");
    let has_lengths = spec.exceptions.iter().any(|e| matches!(e, Exception::InitialData { .. } | Exception::Lent { .. } | Exception::Checked { .. }));
    // The rules, and the reference they are tested against (templates/direct3d-11-direct/lengths_reference.rs).
    let lengths_module = if has_lengths { "#[path = \"lengths.rs\"]\nmod lengths;\n#[cfg(test)]\n#[path = \"lengths_reference.rs\"]\nmod lengths_reference;\n#[cfg(test)]\n#[path = \"lengths_tests.rs\"]\nmod lengths_tests;\n" } else { "" };
    // Direct3D 12's descriptor rules (templates/direct3d-12-direct/descriptors.rs), the (heap, index) line's.
    let descriptors = spec.folder == "direct3d-12";
    // The GPU address line's rules and records (templates/direct3d-12-direct/addresses.rs and buffers.rs), where the API has
    // the line.
    let addresses = writer.address_kinds(api).is_some();
    let lengths_module = if descriptors { format!("{lengths_module}#[path = \"descriptors.rs\"]\nmod descriptors;\n#[path = \"heaps.rs\"]\nmod heaps;\n") } else { lengths_module.to_string() };
    let lengths_module = if addresses { format!("#[path = \"addresses.rs\"]\nmod addresses;\n#[path = \"buffers.rs\"]\nmod buffers;\n{lengths_module}") } else { lengths_module };
    // The Mapped line's records (templates/direct3d-12-direct/mapped.rs), where the API has the line: its lengths are the
    // GPU address line's records of buffers (crate::buffers), which an API with the line has.
    let mapped = spec.exceptions.iter().any(|e| matches!(e, Exception::Mapped { .. }));
    let lengths_module = if mapped { format!("{lengths_module}#[path = \"mapped.rs\"]\nmod mapped;\n") } else { lengths_module };
    let lib = format!(
        "//! {HEADER}\n//!\n//! {} through its C ABI: the serving glue (raw C calls in, any implementation of the traits out) and the\n//! calling glue (the C side's objects as an implementation of the traits). Every `unsafe` of the API is here, each marked.\n\n#[path = \"abi.rs\"]\nmod abi;\n#[path = \"call.rs\"]\nmod call;\n#[path = \"data.rs\"]\nmod data;\n{lengths_module}#[path = \"serve.rs\"]\nmod serve;\n\npub use data::LAYOUTS;\n#[allow(unused_imports, reason = \"what another crate of the set names is public; a module may have none\")]\npub use abi::*;\n#[allow(unused_imports, reason = \"what another crate of the set names is public; a module may have none\")]\npub use call::*;\n#[allow(unused_imports, reason = \"what another crate of the set names is public; a module may have none\")]\npub use serve::*;\n{heaps_use}\nuse wcontainers_component_object_model_direct::GlueKey;\n\n#[expect(unsafe_code, reason = \"the glue's key, which only this crate's glue holds\")]\n// SAFETY: kept in this private static and passed only to the COM crate's glue functions.\nstatic KEY: GlueKey = unsafe {{ GlueKey::new() }};\n",
        spec.summary.trim_end_matches('.'),
        heaps_use = [
            match (descriptors, addresses) {
                (true, true) => "pub use buffers::buffers_ranged;\npub use heaps::heaps_numbered;\n",
                (true, false) => "pub use heaps::heaps_numbered;\n",
                _ => "",
            },
            if mapped { "pub use mapped::mapped_outstanding;\n" } else { "" }
        ]
        .concat()
    );
    // A codec no glue of the crate calls is reached by nothing: it is not written.
    let users = format!("{lib}{abi_text}{serving}{calling}");
    let mut data = without_unused_codecs(&data, &users);
    let (layouts, structures) = super::layouts_of(&writer.mirrors.borrow(), &data);
    data.push_str(&layouts);
    writer.structures.borrow_mut().insert(api, structures);
    for (ident, test) in writer.union_tests.replace(Vec::new()) {
        // (A test reads its value with the record's decode, which a crate reading no such record does not hold.)
        if data.contains(&format!("fn encode_{ident}(")) && data.contains(&format!("fn decode_{ident}(")) {
            data.push(LINE_END);
            data.push_str(&test);
        }
    }
    let mut files = vec![(SOURCE_FILE, lib), ("abi.rs", abi_text), ("serve.rs", serving), ("call.rs", calling), ("data.rs", data)];
    if has_lengths {
        files.push(("lengths.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-11-direct/lengths.rs"))));
        files.push(("lengths_reference.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-11-direct/lengths_reference.rs"))));
        files.push(("lengths_tests.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-11-direct/lengths_tests.rs"))));
    }
    if descriptors {
        files.push(("descriptors.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/descriptors.rs"))));
        files.push(("descriptors_tests.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/descriptors_tests.rs"))));
        files.push(("heaps.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/heaps.rs"))));
        files.push(("heaps_tests.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/heaps_tests.rs"))));
    }
    if addresses {
        files.push(("addresses.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/addresses.rs"))));
        files.push(("addresses_tests.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/addresses_tests.rs"))));
        files.push(("buffers.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/buffers.rs"))));
        files.push(("buffers_tests.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/buffers_tests.rs"))));
    }
    if mapped {
        files.push(("mapped.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/mapped.rs"))));
        files.push(("mapped_tests.rs", format!("//! {HEADER}\n//!\n{}", include_str!("../templates/direct3d-12-direct/mapped_tests.rs"))));
    }
    // Every interface crate, and every direct crate.
    let mut aliases = interface_aliases(g);
    aliases.extend(g.apis.iter().map(|other| (direct_alias(other.folder), format!("{}_direct", names::crate_name(&package(other))))));
    let mut all = String::new();
    for (name, text) in &files {
        let text = with_aliases(text, &aliases);
        all.push_str(&text);
        std::fs::write(folder.join(name), text).map_err(|error| format!("{name}: {error}"))?;
    }
    // `exports`'s promise, tested in a binary of its own: the modules served are one table for the whole program, so no
    // other test of the binary can serve a module of the type first.
    if let Some(test) = modules_tests {
        std::fs::create_dir_all(folder.join(TESTS_FOLDER)).map_err(|error| error.to_string())?;
        std::fs::write(folder.join(TESTS_FOLDER).join("modules.rs"), format!("//! {HEADER}\n//!\n{test}")).map_err(|error| format!("tests/modules.rs: {error}"))?;
    }
    // A caller under `forbid` reaching the system's library through `system()` (Windows only), with hostile arguments.
    if let Some(test) = system_test(spec.folder) {
        std::fs::create_dir_all(folder.join(TESTS_FOLDER)).map_err(|error| error.to_string())?;
        std::fs::write(folder.join(TESTS_FOLDER).join("system.rs"), format!("//! {HEADER}\n//!\n{test}")).map_err(|error| format!("tests/system.rs: {error}"))?;
    }
    let mut manifest = format!(
        "[package]\nname = \"{}-direct\"\ndescription = \"{} through its C ABI: both glues, and every unsafe of the API, each marked.\"\nversion = \"0.1.0\"\nedition = \"2024\"\npublish = false\n\n[lib]\npath = \"implementation.rs\"\n\n[dependencies]\n",
        package(spec),
        spec.summary.trim_end_matches('.')
    );
    let _ = writeln!(manifest, "{} = {{ path = \"../..\" }}", package(spec));
    for (other, other_spec) in g.apis.iter().enumerate() {
        if other == api {
            continue;
        }
        let interface_alias = format!("{}::", alias(other_spec));
        if all.contains(&interface_alias) || other == 0 {
            let _ = writeln!(manifest, "{} = {{ path = \"../../../{}\" }}", package(other_spec), other_spec.folder);
        }
        let direct = format!("{}::", direct_alias(other_spec.folder));
        if all.contains(&direct) || other == 0 {
            let _ = writeln!(manifest, "{}-direct = {{ path = \"../../../{}/implementation/direct\" }}", package(other_spec), other_spec.folder);
        }
    }
    if all.contains(VOLATILE_BYTES) {
        let _ = writeln!(manifest, "wcontainers-volatile-bytes = {{ path = \"../../../volatile-bytes\" }}");
    }
    if all.contains(MEMORY_WRITER_IMPORT) {
        let _ = writeln!(manifest, "{MEMORY_WRITE_LOGS_DEPENDENCY}");
    }
    // The descriptor line's C test (tests/descriptors): its C compiled by build.rs only under the `c-caller` feature, which
    // the suite's job turns on; the recorder is the serving glue's implementation there.
    if descriptors {
        let _ = writeln!(manifest, "\n[features]\n# The C test (tests/descriptors): build.rs compiles its C only with this feature, which the suite's job turns on.\nc-caller = [\"dep:cc\"]\n\n[build-dependencies]\ncc = {{ version = \"1\", optional = true }}\n\n[[test]]\nname = \"descriptors\"\npath = \"tests/descriptors/main.rs\"\nrequired-features = [\"c-caller\"]\n\n[dev-dependencies]\n{}-recorder = {{ path = \"../recorder\" }}", package(spec));
        let tests = folder.join(TESTS_FOLDER).join("descriptors");
        std::fs::create_dir_all(&tests).map_err(|error| format!("{}: {error}", tests.display()))?;
        std::fs::write(tests.join("descriptors.c"), include_str!("../templates/direct3d-12-direct/descriptors_c.c")).map_err(|error| format!("descriptors.c: {error}"))?;
        std::fs::write(tests.join("main.rs"), format!("//! {HEADER}\n//!\n{}", serialized(include_str!("../templates/direct3d-12-direct/descriptors_c.rs")))).map_err(|error| format!("main.rs: {error}"))?;
    }
    manifest.push_str("\n# A C boundary: its own table only so that unsafe code is denied, not forbidden, each use marked with its reason;\n# every other line is the workspace's ([workspace.lints] of the root manifest).\n[lints.rust]\nunsafe_code = \"deny\"\nunsafe_op_in_unsafe_fn = \"deny\"\n\n[lints.clippy]\ntype_complexity = \"allow\"\n");
    std::fs::write(folder.join(MANIFEST_FILE), manifest).map_err(|error| error.to_string())?;
    let _ = writeln!(report, "DIRECT {}: {} interfaces with tables", spec.folder, interfaces.len());
    Ok(report)
}

/// What opens each test of a test file whose tests share the process's state: the file's own `serial()` guard, held for the test's whole run.
const SERIAL_LINE: &str = "    let _serial = serial();";

/// Returns the test file `text` with every test opened by `SERIAL_LINE`.
///
/// A test is a `#[test]` line, any attribute lines, then its `fn` line, each at the line's start. The guard makes the
/// tests run one at a time on any number of test threads.
pub(crate) fn serialized(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut in_test = false;
    for line in text.lines() {
        out.push_str(line);
        out.push(LINE_END);
        if line == "#[test]" {
            in_test = true;
        } else if in_test && line.starts_with("fn ") && line.ends_with(BLOCK_OPEN) {
            out.push_str(SERIAL_LINE);
            out.push(LINE_END);
            in_test = false;
        } else if !line.starts_with("#[") {
            in_test = false;
        }
    }
    out
}

/// The count of calls that reached an entry the serving glue refuses by its form, and how a test reads it.
const REFUSAL_COUNT: &str = "/// How many calls reached an entry this serving glue refuses by its form, in the whole program.\nstatic REFUSALS_REACHED: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);\n\n/// Returns how many calls reached an entry this serving glue refuses by its form, in the whole program: none, where\n/// every caller is the calling glue, which refuses each such call itself.\npub fn refusals_reached() -> usize {\n    REFUSALS_REACHED.load(core::sync::atomic::Ordering::Relaxed)\n}\n\n";

/// Returns the entry of a method no form of the glue carries (`refusal`).
///
/// It reads nothing, calls nothing, writes COM's null through each out-pointer and zeros through each value out of a
/// fixed size, and answers the API's refusal.
fn refusal_entry(fn_name: &str, place: &str, refusal: &super::Refusal) -> String {
    let mut text = String::new();
    let writes: Vec<&(String, String, Writes)> = refusal.params.iter().filter(|(_, _, writes)| *writes != Writes::Nothing).collect();
    let mut list = vec!["_this: Raw".to_string()];
    for (at, (_, c, writes)) in refusal.params.iter().enumerate() {
        let prefix = if *writes == Writes::Nothing { "_" } else { "" };
        list.push(format!("{prefix}p{at}: {c}"));
    }
    let returns = if refusal.returned == UNIT { String::new() } else { format!(" -> {}", refusal.returned) };
    let _ = writeln!(text, "/// `{place}` as the C side calls it, refused by its form: nothing is read, the method is not called, and it\n/// answers {}. The call is counted (`refusals_reached`).", refusal.stated);
    if writes.is_empty() {
        let _ = writeln!(text, "pub extern \"system\" fn {fn_name}({}){returns} {{\n    REFUSALS_REACHED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);\n    {}\n}}\n", list.join(NAME_LIST_SEPARATOR), refusal.answer);
        return text;
    }
    let _ = writeln!(text, "///\n/// # Safety\n/// Every pointer it writes through is what the metadata describes for this entry: writable for the call, or null.");
    let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{place}, which the C side calls\")]");
    let _ = writeln!(text, "pub unsafe extern \"system\" fn {fn_name}({}){returns} {{", list.join(NAME_LIST_SEPARATOR));
    let _ = writeln!(text, "    REFUSALS_REACHED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);");
    for (at, (param, _, writes)) in refusal.params.iter().enumerate() {
        let Some(bytes) = writes.bytes() else { continue };
        let promise = if *writes == Writes::Null { "`Out`: one pointer to write (COM's null on failure)" } else { "`Out`: one value of this size to write" };
        let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{place}: {param}, as the header declares it for the C side\")]");
        let _ = writeln!(text, "    // SAFETY: the metadata's `{param}` is {promise}, or null, for the call.");
        let _ = writeln!(text, "    let _ = unsafe {{ write_bytes(p{at}, &{bytes}) }};");
    }
    let _ = writeln!(text, "    {}\n}}\n", refusal.answer);
    text
}

impl Writer<'_, '_> {
    /// Returns the serving entry of the Mapped line's Map or Unmap (src/api.rs `Exception::Mapped`), in the C signature both glues share.
    ///
    /// It reads nothing and asks nothing of the implementation; Map writes null through the address it would lend
    /// (COM's null on failure) and answers E_NOTIMPL, Unmap does nothing.
    ///
    /// Not counted as a refusal by form: the calling glue calls it, as it calls the system's.
    fn mapped_refusal_entry(&self, fn_name: &str, place: &str, glued: &Glued, method: &Method) -> String {
        let mut text = String::new();
        let (parameters, returned) = self.c_signature(glued);
        let data = glued.parts.iter().position(|(_, part)| matches!(part, Part::MappedOut { .. }));
        let list: Vec<String> = parameters.iter().enumerate().map(|(at, (_, c))| if Some(at) == data { format!("p{at}: {c}") } else { format!("_p{at}: {c}") }).collect();
        let returns = if returned == UNIT { String::new() } else { format!(" -> {returned}") };
        let _ = writeln!(text, "/// `{place}` as the C side calls it, refused by the Mapped line (src/api.rs): the serving glue lends C no copy of its own\n/// as mapped memory, which a program could tell apart; nothing is read and the implementation is never asked.");
        let Some(data) = data else {
            let _ = writeln!(text, "pub extern \"system\" fn {fn_name}(_this: Raw, {}){returns} {{}}\n", list.join(NAME_LIST_SEPARATOR));
            return text;
        };
        let param = method.params.get(data).map_or("", |param| param.name.as_str());
        let _ = writeln!(text, "///\n/// # Safety\n/// `{param}` is what the metadata describes: one pointer to write, or null, for the call.");
        let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{place}, which the C side calls\")]");
        let _ = writeln!(text, "pub unsafe extern \"system\" fn {fn_name}(_this: Raw, {}){returns} {{", list.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{place}: {param}, as the header declares it for the C side\")]");
        let _ = writeln!(text, "    // SAFETY: the metadata's `{param}` is `Out`: one pointer to write (COM's null on failure), or null, for the call.");
        let _ = writeln!(text, "    let _ = unsafe {{ write_bytes(p{data}, &[u8::MIN; size_of::<usize>()]) }};");
        let _ = writeln!(text, "    wcontainers_component_object_model::constants::E_NOTIMPL.0\n}}\n");
        text
    }
}

/// The system's own library on Windows, linked by name, and the calling glue's safe constructor over it.
///
/// The name is `dll`, for example `d3d11.dll`.
///
/// Each entry (C name, field name, C parameters and result) is declared with the parameters the metadata gives and
/// taken as that field of `Library`, so the promise `new` asks for is kept here, not by its caller. Exports a library's
/// import library on the MinGW toolchain does not carry (each newer than it): `system()` cannot link them by name, so a
/// function of ours looks each up by name in the loaded library when called and calls it, and answers E_NOTIMPL, as a
/// system without the export would, when the library has none. MEASURED 2026-11-27 (the check of 63badaa79): MinGW's
/// libdxgi.a holds dxgi.dll's other five exports and not this one.
const NOT_LINKED: &[(&str, &str)] = &[("dxgi.dll", "DXGIDisableVBlankVirtualization")];

/// The end of the system API's summary when an export of `NOT_LINKED` is among its entries.
const LOOKED_UP_BY_NAME: &str = " (an export newer than MinGW's import library is looked up by name when called)";

/// Returns whether `dll`'s export `export` is one `NOT_LINKED` names.
fn not_linked(dll: &str, export: &str) -> bool {
    NOT_LINKED.iter().any(|(library, name)| *library == dll && *name == export)
}

/// An export of a system library as `system_library` takes it: its name, its Rust name, and its parameters (name, type) with its return type.
pub(super) type LibraryEntry = (String, String, (Vec<(String, String)>, String));

/// Returns whether C may pass null for `part`, an input left out.
fn may_be_absent(part: &Part) -> bool {
    match part {
        Part::StructIn { optional, .. }
        | Part::ObjectIn { optional, .. }
        | Part::ValuesIn { optional, .. }
        | Part::ObjectsIn { optional, .. }
        | Part::UnknownIn { optional }
        | Part::FixedIn { optional, .. }
        | Part::TextIn { optional, .. }
        | Part::BytesOut { optional, .. }
        | Part::Descriptor { optional, .. } => *optional,
        _ => false,
    }
}

/// Returns the test of `exports`' promise, "A module of a type already served is not replaced", made through `exports` itself.
///
/// Two modules of one type (the calling glue over two libraries of stand-ins, which answer two failures no glue makes
/// of its own), the second served after the first, and every export that answers an HRESULT called with the metadata's
/// parameters (null for an interface and for an input C may leave out, zeroed memory of ours for any other pointer,
/// zero for a value): each answer is the first module's.
///
/// The test of `exports`'s promise, the whole of a test binary of the direct crate `crate_name`: no other test of the
/// binary serves a module of the type before it does.
fn modules_test(top_name: &str, crate_name: &str, entries: &[LibraryEntry], absent: &[Vec<bool>], named: &dyn Fn(&str) -> String) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "//! `exports`: \"A module of a type already served is not replaced\". The modules served are one table for the whole\n//! program, so this test is a binary of its own: no other test serves a module of the type before it does.\n");
    let _ = writeln!(text, "#[cfg(test)]\nmod modules_tests {{\n    use wcontainers_component_object_model::structures::HResult;\n    use wcontainers_component_object_model_direct::Raw;\n    use {crate_name}_direct::{{Library, System{top_name}, exports}};\n");
    let _ = writeln!(text, "    /// What every export of the first module served answers: a failure no glue makes of its own.\n    const FIRST: HResult = HResult(i32::MIN + 1);");
    let _ = writeln!(text, "    /// What every export of a second module of the same type answers.\n    const SECOND: HResult = HResult(i32::MIN + 2);");
    let _ = writeln!(text, "    /// How many zeroed elements stand behind a pointer the test passes: more than any one parameter reads.\n    const ROOM: usize = 4096;\n");
    for (which, answer) in [("first", "FIRST"), ("second", "SECOND")] {
        for (c_name, field, (parameters, returned)) in entries {
            let list: Vec<String> = parameters.iter().map(|(name, c)| format!("_{name}: {c}")).collect();
            let (returns, body) = if returned == UNIT { (String::new(), String::new()) } else { (format!(" -> {returned}"), format!(" {answer}.0 ")) };
            let _ = writeln!(text, "    /// `{c_name}` of the {which} module's library: answers `{answer}`, touching nothing.\n    extern \"system\" fn {which}_{field}({}){returns} {{{body}}}\n", list.join(NAME_LIST_SEPARATOR));
        }
    }
    let _ = writeln!(text, "    /// `exports`: \"A module of a type already served is not replaced\": with a second module of the type served after");
    let _ = writeln!(text, "    /// the first, every export of either library still reaches the first, which answers `FIRST`.");
    let _ = writeln!(text, "    #[test]\n    fn a_module_of_a_type_already_served_is_not_replaced() {{");
    for which in ["first", "second"] {
        let fields: Vec<String> = entries.iter().map(|(_, field, _)| format!("{field}: {which}_{field}")).collect();
        let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"the test's functions standing for the library's exports\")]");
        let _ = writeln!(text, "        // SAFETY: each entry is a function of ours of the parameters the metadata gives, which touches none of them.");
        let _ = writeln!(text, "        let {which} = unsafe {{ System{top_name}::new(Library {{ {} }}) }};", fields.join(NAME_LIST_SEPARATOR));
    }
    let _ = writeln!(text, "        let libraries = [exports(first), exports(second)];");
    let _ = writeln!(text, "        let mut answers = Vec::new();\n        let mut wanted = Vec::new();\n        for library in libraries {{");
    for ((c_name, field, (parameters, returned)), absent) in entries.iter().zip(absent) {
        if returned == UNIT {
            continue;
        }
        let _ = writeln!(text, "            {{");
        let mut arguments = Vec::new();
        for (at, (_, c)) in parameters.iter().enumerate() {
            let c = c.trim();
            if c == RAW || (c.starts_with("*const ") && absent.get(at).copied().unwrap_or(false)) {
                arguments.push(if c == RAW { NULL_POINTER } else { "core::ptr::null()" }.to_string());
            } else if let Some(element) = c.strip_prefix("*mut ") {
                let _ = writeln!(text, "                let mut place_{at} = [<{element}>::default(); ROOM];");
                arguments.push(format!("place_{at}.as_mut_ptr()"));
            } else if let Some(element) = c.strip_prefix("*const ") {
                let _ = writeln!(text, "                let place_{at} = [<{element}>::default(); ROOM];");
                arguments.push(format!("place_{at}.as_ptr()"));
            } else {
                arguments.push(DEFAULT_VALUE.to_string());
            }
        }
        let _ = writeln!(text, "                #[expect(unsafe_code, reason = \"our own serving glue's exports: `{c_name}`\")]");
        let _ = writeln!(text, "                // SAFETY: the serving glue's own export, given the metadata's parameters: null for an interface, else zeroed memory of ours");
        let _ = writeln!(text, "                // that outlives the call.");
        let _ = writeln!(text, "                let answer = unsafe {{ (library.{field})({}) }};", arguments.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(text, "                answers.push(({}, answer));\n                wanted.push(({}, FIRST.0));\n            }}", named(c_name), named(c_name));
    }
    let _ = writeln!(text, "        }}\n        assert_eq!(answers, wanted, \"every export reaches the first module served\");\n    }}\n}}\n");
    text
}

fn system_library(top_name: &str, dll: &str, entries: &[LibraryEntry]) -> String {
    let mut text = String::new();
    if entries.is_empty() {
        return text;
    }
    let link = dll.strip_suffix(".dll").unwrap_or(dll);
    let _ = writeln!(text, "#[cfg(windows)]\n#[link(name = \"{link}\")]");
    let _ = writeln!(text, "#[expect(unsafe_code, reason = \"{dll}'s own exports, declared with the parameters the metadata gives\")]");
    let _ = writeln!(text, "unsafe extern \"system\" {{");
    for (c_name, field, (parameters, returned)) in entries.iter().filter(|(c_name, _, _)| !not_linked(dll, c_name)) {
        let list: Vec<String> = parameters.iter().map(|(name, c)| format!("{name}: {c}")).collect();
        let returns = if returned == UNIT { String::new() } else { format!(" -> {returned}") };
        let _ = writeln!(text, "    #[link_name = \"{c_name}\"]\n    fn system_{field}({}){returns};", list.join(NAME_LIST_SEPARATOR));
    }
    let _ = writeln!(text, "}}\n");
    if entries.iter().any(|(c_name, _, _)| not_linked(dll, c_name)) {
        let _ = writeln!(text, "#[cfg(windows)]\n#[link(name = \"kernel32\")]");
        let _ = writeln!(text, "#[expect(unsafe_code, reason = \"kernel32.dll's GetModuleHandleW and GetProcAddress (libloaderapi.h), by which an export is looked up by name in the loaded library\")]");
        let _ = writeln!(text, "unsafe extern \"system\" {{\n    fn GetModuleHandleW(module: *const u16) -> Raw;\n    fn GetProcAddress(module: Raw, name: *const core::ffi::c_char) -> Option<unsafe extern \"system\" fn() -> isize>;\n}}\n");
        let module: Vec<String> = dll.encode_utf16().chain([0]).map(|unit| unit.to_string()).collect();
        let _ = writeln!(text, "/// {dll}'s name, NUL-terminated UTF-16, for GetModuleHandleW.\n#[cfg(windows)]\nconst SYSTEM_MODULE: [u16; {}] = [{}];\n", module.len(), module.join(NAME_LIST_SEPARATOR));
    }
    for (c_name, field, (parameters, returned)) in entries {
        if !not_linked(dll, c_name) {
            continue;
        }
        assert!(returned == rust_types::I32, "{c_name}: an export left unlinked answers an HRESULT");
        let list: Vec<String> = parameters.iter().map(|(name, c)| format!("{name}: {c}")).collect();
        let types: Vec<&str> = parameters.iter().map(|(_, c)| c.as_str()).collect();
        let names: Vec<&str> = parameters.iter().map(|(name, _)| name.as_str()).collect();
        let _ = writeln!(text, "/// `{c_name}`, which MinGW's import library of {dll} does not carry: looked up by name in the loaded {dll} when\n/// called, and called with what our caller passed; E_NOTIMPL, as a system without the export answers, when it has none.\n#[cfg(windows)]\nextern \"system\" fn system_{field}({}) -> i32 {{", list.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{dll}'s handle, by which an export is looked up by name in the loaded library\")]\n    // SAFETY: `SYSTEM_MODULE` is a NUL-terminated UTF-16 name of ours; the handle answered takes no reference.\n    let module = unsafe {{ GetModuleHandleW(SYSTEM_MODULE.as_ptr()) }};\n    if module.is_null() {{\n        return E_NOTIMPL.0;\n    }}");
        let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{c_name}, looked up by name in the loaded library\")]\n    // SAFETY: `module` is the handle GetModuleHandleW answered for a library this process keeps loaded (system() links\n    // its other exports); the name is a NUL-terminated C string of ours.\n    let Some(found) = (unsafe {{ GetProcAddress(module, c\"{c_name}\".as_ptr()) }}) else {{\n        return E_NOTIMPL.0;\n    }};");
        let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{c_name}, looked up by name in the loaded library, of the parameters the metadata gives\")]\n    // SAFETY: {dll}'s export of this name takes the metadata's parameters and returns an HRESULT.\n    let export = unsafe {{ core::mem::transmute::<unsafe extern \"system\" fn() -> isize, unsafe extern \"system\" fn({}) -> i32>(found) }};", types.join(NAME_LIST_SEPARATOR));
        let _ = writeln!(text, "    #[expect(unsafe_code, reason = \"{c_name}, looked up by name in the loaded library, called with our caller's arguments\")]\n    // SAFETY: the export takes the metadata's parameters, each passed on as our caller gave it.\n    unsafe {{ export({}) }}\n}}\n", names.join(NAME_LIST_SEPARATOR));
    }
    let fields: Vec<String> = entries.iter().map(|(_, field, _)| format!("{field}: system_{field}")).collect();
    let _ = writeln!(text, "#[cfg(windows)]\nimpl crate::System{top_name} {{");
    let _ = writeln!(text, "    /// Returns the API over the system's {dll}, linked by name: each entry is that library's own export of its");
    let _ = writeln!(text, "    /// name, declared here with the parameters the metadata gives{}.", if entries.iter().any(|(c_name, _, _)| not_linked(dll, c_name)) { LOOKED_UP_BY_NAME } else { "" });
    let _ = writeln!(text, "    pub fn system() -> crate::System{top_name} {{");
    let _ = writeln!(text, "        let library = Library {{ {} }};", fields.join(NAME_LIST_SEPARATOR));
    let _ = writeln!(text, "        #[expect(unsafe_code, reason = \"{dll}'s own exports, linked by name above\")]");
    let _ = writeln!(text, "        // SAFETY: each entry of `library` is {dll}'s export of that name, declared above with the metadata's parameters, or a function of ours of those parameters.");
    let _ = writeln!(text, "        unsafe {{ crate::System{top_name}::new(library) }}\n    }}\n}}\n");
    text
}

/// Returns `data` without the codecs (`encode_*`, `decode_*`, each with its doc comment) that nothing reaches.
///
/// A codec is reached when `users`, the rest of `data`, or the body of a reached codec names it.
fn without_unused_codecs(data: &str, users: &str) -> String {
    fn words(text: &str) -> BTreeSet<String> {
        text.split(|c: char| !(names::in_a_word(c))).map(str::to_string).collect()
    }
    let lines: Vec<&str> = data.lines().collect();
    // Each codec: its name and its lines, from its doc comment to its closing brace at the line's start.
    let mut codecs: Vec<(String, usize, usize)> = Vec::new();
    for (at, line) in lines.iter().enumerate() {
        let Some(name) = line.strip_prefix("pub fn ").and_then(|rest| rest.split([GROUP_OPEN, GENERIC_OPEN]).next()) else { continue };
        if !(name.starts_with("encode_") || name.starts_with("decode_")) {
            continue;
        }
        let Some(end) = lines[at..].iter().position(|line| *line == "}").map(|offset| at + offset) else { continue };
        codecs.push((name.to_string(), at.saturating_sub(1), end));
    }
    let in_codec = |at: usize| codecs.iter().any(|(_, start, end)| (*start..=*end).contains(&at));
    let mut named = words(users);
    named.extend(words(&lines.iter().enumerate().filter(|(at, _)| !in_codec(*at)).map(|(_, line)| *line).collect::<Vec<_>>().join(LINE_BREAK)));
    let mut reached: BTreeSet<&str> = BTreeSet::new();
    // Each round reaches at least one more codec or ends: at most one round per codec, and one more that finds none.
    for _ in 0..=codecs.len() {
        let before = reached.len();
        for (name, start, end) in &codecs {
            if named.contains(name) && reached.insert(name.as_str()) {
                named.extend(words(&lines[*start..=*end].join(LINE_BREAK)));
            }
        }
        if reached.len() == before {
            break;
        }
    }
    let unreached: Vec<(usize, usize)> = codecs.iter().filter(|(name, _, _)| !reached.contains(name.as_str())).map(|(_, start, end)| (*start, *end)).collect();
    let mut out: String = lines.iter().enumerate().filter(|(at, _)| !unreached.iter().any(|(start, end)| (*start..=*end).contains(at))).map(|(_, line)| *line).collect::<Vec<_>>().join(LINE_BREAK);
    out.push(LINE_END);
    out
}

/// Returns the Windows test of an API's `system()` (templates/system), for the APIs that have one.
fn system_test(folder: &str) -> Option<&'static str> {
    match folder {
        "direct3d-11" => Some(include_str!("../templates/system/direct3d-11.rs")),
        "directx-graphics-infrastructure" => Some(include_str!("../templates/system/directx-graphics-infrastructure.rs")),
        "direct3d-12" => Some(include_str!("../templates/system/direct3d-12.rs")),
        _ => None,
    }
}

/// Returns the alias each interface crate of the set is named by in a generated file, with the crate's own name.
pub(super) fn interface_aliases(g: &crate::emit::Generator<'_>) -> Vec<(String, String)> {
    g.apis.iter().map(|api| (alias(api), names::crate_name(&package(api)))).collect()
}

/// Returns the file `text` with a `use` line for each of `crates` it names by its alias.
///
/// A crate is its alias and its own name; the lines stand after the file's doc comment and inner attributes.
///
/// A name in a `use` line or in a comment line is none.
pub(super) fn with_aliases(text: &str, crates: &[(String, String)]) -> String {
    let named = |alias: &str| {
        let path = format!("{alias}{PATH_SEPARATOR}");
        text.lines().any(|line| !line.starts_with(IMPORT_START) && !line.starts_with(LINE_COMMENT_START) && line.contains(&path))
    };
    let imports: String = crates.iter().filter(|(alias, _)| named(alias)).map(|(alias, own)| format!("{IMPORT_START}{own} as {alias};\n")).collect();
    if imports.is_empty() {
        return text.to_string();
    }
    let head: String = text.split_inclusive(LINE_END).take_while(|line| line.starts_with(FILE_COMMENT_START) || line.starts_with(FILE_ATTRIBUTE_START) || line.trim().is_empty()).collect();
    format!("{head}{imports}\n{}", &text[head.len()..])
}

/// Returns the name of the bytes the serving glue holds of the argument `name`.
fn bytes_of(name: &str) -> String {
    format!("{name}_bytes")
}

/// The start of an import, of a file's doc comment and of a file's attribute.
pub(crate) const IMPORT_START: &str = "use ";
const FILE_COMMENT_START: &str = "//!";
const FILE_ATTRIBUTE_START: &str = "#![";

#[cfg(test)]
mod refusal_tests {
    use super::refusal;

    /// Checks that a method with a status refuses with E_INVALIDARG and one without answers `None`.
    #[test]
    fn a_method_refuses_by_its_status_where_it_has_one() {
        assert_eq!([refusal(true), refusal(false)], ["Err(E_INVALIDARG)", crate::rust_types::NONE_TEXT]);
    }
}

#[cfg(test)]
mod alias_tests {
    use super::with_aliases;

    /// Checks that a crate named by its alias in code gains its line after the file's comment and attributes.
    ///
    /// One named only in a comment, in an import or as a part of no path gains none, and a file naming none is left as
    /// it is.
    #[test]
    fn a_crate_named_in_code_is_imported_after_the_files_head() {
        let crates = ["a", "b", "c", "d"].map(|alias| (alias.to_string(), format!("crate_{alias}")));
        let head = "//! Of b::X.\n#![allow(x)]\n\n";
        let body = "use c::Y;\nfn f(x: a::X) { d(x) }\n// b::Z\n";
        assert_eq!(with_aliases(&format!("{head}{body}"), &crates), format!("{head}use crate_a as a;\n\n{body}"));
        assert_eq!(with_aliases(head, &crates), head);
    }
}

/// Returns the test of every kind's answers to QueryInterface (serve.rs `*_interfaces`), run on the recorder's types.
///
/// Each branch's interfaces answer a table, IUnknown too, and every other interface of the set, and one nobody
/// declares, answer none.
///
/// None for an API that serves no kind.
pub(super) fn interface_answers(writer: &Writer<'_, '_>, api: usize) -> Option<String> {
    let g = writer.g;
    let spec = g.apis[api];
    let recorder = format!("{}_recorder::Recorder", names::crate_name(&package(spec)));
    let direct = format!("{}_direct", names::crate_name(&package(spec)));
    let every: BTreeSet<String> = g.interface_api.keys().map(|key| writer.iid(key)).collect();
    let mut calls = String::new();
    for kind_index in g.kinds_of(api) {
        let kind = &g.kinds[kind_index];
        let faces = g.face_keys(kind);
        let mut listed: BTreeSet<String> = BTreeSet::new();
        for interface in std::iter::once(&kind.newest).chain(&faces) {
            listed.extend(g.bases_of(interface).iter().filter(|k| g.interface_api.contains_key(*k)).map(|k| writer.iid(k)));
        }
        let fn_name = format!("{}_interfaces", snake(&kind.name));
        let kind_type = writer.kind_type(kind_index, &recorder);
        let listed: Vec<String> = listed.into_iter().collect();
        let _ = writeln!(calls, "    answers_as_listed(\"{}\", {direct}::{fn_name}::<{kind_type}>, &[{}]);", kind.name, listed.join(NAME_LIST_SEPARATOR));
    }
    if calls.is_empty() {
        return None;
    }
    let every: Vec<String> = every.into_iter().collect();
    let mut text = format!("//! {HEADER}\n//!\n//! Every kind's answers to QueryInterface (serve.rs `*_interfaces`) on the recorder's types: each interface a branch\n//! of the kind lists, and IUnknown, answers a table; every other interface of the set, and one nobody declares, answers\n//! none, so that an object never hands out a table of an interface it is not.\n\n@IMPORTS@\nuse wcontainers_component_object_model::structures::Guid;\nuse wcontainers_component_object_model_direct::{{IID_IUNKNOWN, Table}};\n\n");
    let _ = writeln!(text, "/// An interface id no interface declares.\nconst UNDECLARED: Guid = Guid {{ data1: 0x5afe_5afe, data2: 0x5afe, data3: 0x5afe, data4: [0xa5; 8] }};\n");
    let _ = writeln!(text, "/// Every interface of the set, which each kind is asked for.\nconst EVERY: &[Guid] = &[{}];\n", every.join(NAME_LIST_SEPARATOR));
    let _ = writeln!(text, "/// Asks `answers` for IUnknown, each interface `listed`, every other interface of the set and one nobody declares.\nfn answers_as_listed(kind: &str, answers: fn(&Guid) -> Option<Table>, listed: &[Guid]) {{\n    assert!(answers(&IID_IUNKNOWN).is_some(), \"{{kind}}: IUnknown answers none\");\n    for interface in listed {{\n        assert!(answers(interface).is_some(), \"{{kind}}: {{interface:?}}, which it lists, answers none\");\n    }}\n    for interface in EVERY.iter().chain([&UNDECLARED]) {{\n        if !listed.contains(interface) {{\n            assert!(answers(interface).is_none(), \"{{kind}}: {{interface:?}}, which it does not list, answers\");\n        }}\n    }}\n}}\n");
    let _ = writeln!(text, "#[test]\nfn every_kind_answers_the_interfaces_it_lists_and_no_other() {{\n{calls}}}");
    let mut imports: Vec<String> = Vec::new();
    for other in g.apis.iter() {
        let named = [" ", "[", "<"].iter().any(|before| text.contains(&format!("{before}{}::", alias(other))));
        if named {
            imports.push(format!("use {} as {};", names::crate_name(&package(other)), alias(other)));
        }
    }
    Some(text.replace("@IMPORTS@", &imports.join(LINE_BREAK)))
}

/// Which exports are looked up by name instead of linked.
#[cfg(test)]
mod not_linked_tests {
    use super::{not_linked, system_library};

    /// Checks how a library's exports are declared for Windows: each linked by its own name, with its parameters and its return.
    ///
    /// Made up: two exports of d3d11.dll, one returning an HRESULT and one nothing; no declaration at all of a library of none.
    #[test]
    fn an_export_is_declared_with_its_return() {
        let entry = |name: &str, field: &str, parameters: &[(&str, &str)], returned: &str| (name.to_string(), field.to_string(), (parameters.iter().map(|(name, c)| (name.to_string(), c.to_string())).collect(), returned.to_string()));
        let text = system_library("Direct3D11", "d3d11.dll", &[entry("MakeIt", "make_it", &[("adapter", "Raw"), ("flags", crate::rust_types::U32)], crate::rust_types::I32), entry("ForgetIt", "forget_it", &[], crate::rust_types::UNIT)]);
        let declared: Vec<&str> = text.lines().take(8).collect();
        assert_eq!(
            declared,
            [
                "#[cfg(windows)]",
                "#[link(name = \"d3d11\")]",
                "#[expect(unsafe_code, reason = \"d3d11.dll's own exports, declared with the parameters the metadata gives\")]",
                "unsafe extern \"system\" {",
                "    #[link_name = \"MakeIt\"]",
                "    fn system_make_it(adapter: Raw, flags: u32) -> i32;",
                "    #[link_name = \"ForgetIt\"]",
                "    fn system_forget_it();",
            ]
        );
        assert_eq!(system_library("Direct3DCommon", "", &[]), "");
    }

    /// Checks that an export is left unlinked only by its own library and its own name.
    ///
    /// dxgi.dll's `DXGIDisableVBlankVirtualization` is newer than MinGW's import library; dxgi.dll's
    /// `CreateDXGIFactory1` and an export of that name in d3d11.dll are linked.
    #[test]
    fn an_export_is_unlinked_by_library_and_name() {
        let found = [("dxgi.dll", "DXGIDisableVBlankVirtualization"), ("dxgi.dll", "CreateDXGIFactory1"), ("d3d11.dll", "DXGIDisableVBlankVirtualization")].map(|(dll, export)| not_linked(dll, export));
        assert_eq!(found, [true, false, false]);
    }
}

#[cfg(test)]
mod serialized_tests {
    use super::serialized;

    /// Checks that only attribute lines may stand between a test's mark and its function.
    ///
    /// Each is at the line's start. A `#[test]` followed by an indented `fn` line, a comment or an indented attribute is no
    /// test, nor is the `fn` line after it.
    #[test]
    fn a_test_s_lines_after_its_mark_are_attributes_then_its_function() {
        let text = "#[test]\n    fn indented() {\n}\nfn plain() {\n}\n#[test]\n// a comment\nfn after_comment() {\n}\n#[test]\n  #[expect(unsafe_code, reason = \"r\")]\nfn after_indented_attribute() {\n}\n#[test]\n#[ignore]\n#[expect(unsafe_code, reason = \"r\")]\nfn opened() {\n}\n";
        let expected = "#[test]\n    fn indented() {\n}\nfn plain() {\n}\n#[test]\n// a comment\nfn after_comment() {\n}\n#[test]\n  #[expect(unsafe_code, reason = \"r\")]\nfn after_indented_attribute() {\n}\n#[test]\n#[ignore]\n#[expect(unsafe_code, reason = \"r\")]\nfn opened() {\n    let _serial = serial();\n}\n";
        assert_eq!(serialized(text), expected);
    }

    /// Checks that a test is a `#[test]` line alone at the line's start, then its attributes, then its `fn` line.
    ///
    /// A commented `#[test]` and a test inside a module are not opened.
    #[test]
    fn every_test_and_only_a_test_is_opened_by_the_guard() {
        let text = "fn helper() {\n}\n#[test]\nfn first() {\n    one();\n}\n#[test]\n#[expect(unsafe_code, reason = \"r\")]\nfn second() {\n}\nfn after() {\n}\n// #[test]\nfn commented() {\n}\nmod inner {\n    #[test]\n    fn indented() {\n    }\n}\nfn last() {\n}\n";
        let expected = "fn helper() {\n}\n#[test]\nfn first() {\n    let _serial = serial();\n    one();\n}\n#[test]\n#[expect(unsafe_code, reason = \"r\")]\nfn second() {\n    let _serial = serial();\n}\nfn after() {\n}\n// #[test]\nfn commented() {\n}\nmod inner {\n    #[test]\n    fn indented() {\n    }\n}\nfn last() {\n}\n";
        assert_eq!(serialized(text), expected);
    }

    #[test]
    fn the_descriptor_tests_are_each_opened_by_the_guard_once() {
        opened_once(include_str!("../templates/direct3d-12-direct/descriptors_c.rs"));
    }

    #[test]
    fn the_c_caller_and_whole_hostile_tests_are_each_opened_by_the_guard_once() {
        opened_once(include_str!("../harness/c-caller/c_caller.rs"));
        opened_once(include_str!("../harness/whole/hostile.rs"));
    }

    #[test]
    fn every_test_sharing_the_program_s_counts_is_opened_by_the_guard_once() {
        opened_once(include_str!("../harness/hostile/lies.rs"));
        opened_once(include_str!("../harness/hostile/effects.rs"));
        opened_once(include_str!("../harness/hostile/planned.rs"));
        opened_once(include_str!("../harness/whole/handed_out.rs"));
        opened_once(include_str!("../harness/whole/lending.rs"));
        opened_once(include_str!("../templates/direct3d-12-direct/fuzz.rs"));
    }

    /// Checks that every test of `template` (none opened by the template itself) is opened by the guard exactly once.
    fn opened_once(template: &str) {
        let tests = template.matches("\n#[test]\n").count();
        assert!(tests > 0, "the template has tests");
        assert_eq!(template.matches("let _serial").count(), 0, "the template opens none itself");
        assert_eq!(serialized(template).matches("\n    let _serial = serial();\n").count(), tests);
    }
}

#[cfg(test)]
mod table_entry_tests {
    use windows_metadata::Type;

    use super::super::with_writer_of_no_api;
    use super::{Slot, table_entry};
    use crate::metadata::Method;

    /// Checks that a slot of a form of no known calling convention writes no entry and fails generation.
    ///
    /// The form is a fixed array returned by value; the failure names the slot and why.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_slot_of_no_known_calling_convention_fails_generation() {
        with_writer_of_no_api(|writer| {
            let method = Method { name: "Get".to_string(), return_type: Type::ArrayFixed(Box::new(Type::U8), 4), params: Vec::new(), library: None, attributes: Vec::new() };
            let slot = Slot { interface: ("A".to_string(), "IA".to_string()), method: &method, name: "get".to_string(), glued: None };
            assert_eq!(table_entry(writer, &slot), "");
            assert_eq!(*writer.failures.borrow(), vec![format!("NULL ENTRY IA::Get: return: {:?} by value", Type::ArrayFixed(Box::new(Type::U8), 4))]);
        });
    }
}

#[cfg(test)]
mod value_tests {
    use super::super::{Coded, Part, Refusal, ValueForm, Writer, Writes};
    use super::{LibraryEntry, may_be_absent, modules_test, refusal_entry, without_unused_codecs};
    use crate::rust_types;

    fn value(c: &str, rust: &str, form: ValueForm) -> Part {
        Part::Value { c: c.to_string(), rust: rust.to_string(), form }
    }

    fn coded(ident: &str) -> Coded {
        Coded { size: 8, mirror: String::new(), ident: ident.to_string(), path: String::new(), texts: Vec::new(), fields: Vec::new(), addresses: Vec::new(), indirect: Vec::new(), selected: None }
    }

    /// Checks how C's value becomes Rust's and back, by its form.
    ///
    /// A BOOL is true where it is not 0, and passes as 1 or 0; a newtype holds C's number in its one field; a GUID by value is guiddef.h's structure; any
    /// other value is C's own.
    #[test]
    fn each_form_of_a_value_becomes_its_rust_value_and_back() {
        let forms = [value(rust_types::I32, rust_types::BOOL, ValueForm::Bool), value(rust_types::I32, "Level", ValueForm::Newtype), value("GuidAbi", "Id", ValueForm::Guid), value(rust_types::U32, rust_types::U32, ValueForm::Same)];
        assert_eq!(forms.each_ref().map(|part| Writer::convert_in(part, "raw")), ["raw != 0", "Level(raw)", "raw.guid()", "raw"]);
        assert_eq!(forms.each_ref().map(|part| Writer::convert_out(part, "given")), ["i32::from(given)", "given.0", "component_object_model_direct::GuidAbi::of(&given)", "given"]);
    }

    /// Checks that an element is read from its bytes and written to them as the type C has: a structure by its codec, a value by its width.
    ///
    /// A value is copied out of the reference to it; a newtype's field is reached through it.
    #[test]
    fn an_element_crosses_in_its_own_bytes() {
        let elements = [Part::StructIn { optional: false, coded: coded("rect") }, value(rust_types::U16, rust_types::U16, ValueForm::Same), value(rust_types::I32, "Level", ValueForm::Newtype), Part::Riid];
        assert_eq!(elements.each_ref().map(|element| Writer::element_read(element, "at")), ["decode_rect(at)", "get_u16(at, usize::MIN)", "Level(get_i32(at, usize::MIN))", "get_u32(at, usize::MIN)"]);
        assert_eq!(elements.each_ref().map(|element| Writer::element_write(element, "one", "at")), ["encode_rect(one, at);", "put_u16(at, usize::MIN, *one);", "put_i32(at, usize::MIN, one.0);", ""]);
    }

    /// Checks that an input may be left out exactly where its own annotation says so, whatever its form; a value never may.
    #[test]
    fn an_input_may_be_absent_where_it_is_optional() {
        let forms = |optional: bool| {
            [
                Part::StructIn { optional, coded: coded("rect") },
                Part::ObjectIn { optional, kinds: Vec::new(), enum_path: None },
                Part::ValuesIn { count: 0, element: Box::new(Part::Riid), size: 4, optional, as_option: false },
                Part::ObjectsIn { count: 0, kinds: Vec::new(), enum_path: None, optional },
                Part::UnknownIn { optional },
                Part::FixedIn { element: Box::new(Part::Riid), length: 4, size: 4, optional },
                Part::TextIn { wide: false, optional },
                Part::BytesOut { count: 0, optional },
                Part::Descriptor { heap_type: 0, by_pointer: true, optional, gpu: false },
            ]
        };
        assert_eq!(forms(true).each_ref().map(may_be_absent), [true; 9]);
        assert_eq!(forms(false).each_ref().map(may_be_absent), [false; 9]);
        assert!(!may_be_absent(&value(rust_types::U32, rust_types::U32, ValueForm::Same)));
    }

    fn refusal(params: &[(&str, &str, Writes)], returned: &str, answer: &str) -> Refusal {
        Refusal { params: params.iter().map(|(name, c, writes)| (name.to_string(), c.to_string(), writes.clone())).collect(), returned: returned.to_string(), answer: answer.to_string(), stated: answer.to_string() }
    }

    /// Checks a refused method's entry: it writes null through a pointer out and zeros of its size through a value out, and nothing else.
    ///
    /// "The method must set the pointer to NULL" on failure (<https://learn.microsoft.com/windows/win32/learnwin32/error-handling-in-com>).
    /// One that writes nothing is safe to call, and one of no result returns none.
    #[test]
    fn a_refused_entry_writes_what_its_failure_leaves() {
        let writing = refusal_entry("make", "IA::Make", &refusal(&[("Flags", rust_types::U32, Writes::Nothing), ("ppMade", "*mut Raw", Writes::Null), ("pSize", rust_types::WRITTEN_BYTES, Writes::Zeros(4))], rust_types::I32, "E_NOTIMPL.0"));
        let lines: Vec<&str> = writing.lines().filter(|line| line.contains("fn make") || line.contains("SAFETY") || line.contains("write_bytes")).collect();
        assert_eq!(
            lines,
            [
                "pub unsafe extern \"system\" fn make(_this: Raw, _p0: u32, p1: *mut Raw, p2: *mut u8) -> i32 {",
                "    // SAFETY: the metadata's `ppMade` is `Out`: one pointer to write (COM's null on failure), or null, for the call.",
                "    let _ = unsafe { write_bytes(p1, &[u8::MIN; size_of::<usize>()]) };",
                "    // SAFETY: the metadata's `pSize` is `Out`: one value of this size to write, or null, for the call.",
                "    let _ = unsafe { write_bytes(p2, &[u8::MIN; 4]) };",
            ]
        );
        assert!(writing.ends_with("    E_NOTIMPL.0\n}\n\n"), "{writing}");
        let quiet = refusal_entry("set", "IA::Set", &refusal(&[("Flags", rust_types::U32, Writes::Nothing)], rust_types::UNIT, ""));
        assert!(quiet.ends_with("answers . The call is counted (`refusals_reached`).\npub extern \"system\" fn set(_this: Raw, _p0: u32) {\n    REFUSALS_REACHED.fetch_add(1, core::sync::atomic::Ordering::Relaxed);\n    \n}\n\n"), "{quiet}");
    }

    /// Checks how the test of `exports` calls each export that answers: null for an interface and for an input that may be left out, else memory.
    ///
    /// An export of no result is declared with none, and is never asked for one.
    #[test]
    fn each_export_that_answers_is_called_with_what_it_may_be_given() {
        let entry = |name: &str, field: &str, parameters: &[(&str, &str)], returned: &str| -> LibraryEntry { (name.to_string(), field.to_string(), (parameters.iter().map(|(name, c)| (name.to_string(), c.to_string())).collect(), returned.to_string())) };
        let entries = [entry("MakeIt", "make_it", &[("adapter", super::RAW), ("levels", rust_types::READ_BYTES), ("desc", rust_types::READ_BYTES), ("made", "*mut Raw"), ("flags", rust_types::U32)], rust_types::I32), entry("ForgetIt", "forget_it", &[("flags", rust_types::U32)], rust_types::UNIT)];
        let text = modules_test("Direct3D11", "wcontainers_direct3d_11", &entries, &[vec![false, true, false, false, false], vec![false]], &|name| format!("\"{name}\""));
        assert!(text.contains("    extern \"system\" fn first_make_it(_adapter: Raw, _levels: *const u8, _desc: *const u8, _made: *mut Raw, _flags: u32) -> i32 { FIRST.0 }\n"), "{text}");
        assert!(text.contains("    extern \"system\" fn second_forget_it(_flags: u32) {}\n"), "{text}");
        assert!(text.contains("(library.make_it)(core::ptr::null_mut(), core::ptr::null(), place_2.as_ptr(), place_3.as_mut_ptr(), Default::default())"), "{text}");
        assert!(!text.contains("(library.forget_it)"), "{text}");
    }

    /// Checks that a codec is kept where what is kept names it, however many codecs stand between, and another is not.
    ///
    /// Each stands before the one that names it, so that each is reached a round after the next.
    #[test]
    fn a_codec_another_kept_codec_names_is_kept() {
        let codec = |name: &str, body: &str| format!("/// Reads one.\npub fn decode_{name}(bytes: &[u8]) {{\n    {body}\n}}\n\n");
        let data = [codec("third", "third;"), codec("second", "decode_third(bytes);"), codec("first", "decode_second(bytes);"), codec("unused", "decode_first(bytes);")].concat();
        let kept = without_unused_codecs(&data, "decode_first(bytes)");
        assert_eq!(["third", "second", "first", "unused"].map(|name| kept.contains(&format!("pub fn decode_{name}("))), [true, true, true, false], "{kept}");
    }
}

#[cfg(test)]
mod placed_tests {
    use super::super::{Glued, Writer, coded_of, writing};
    use super::{Slot, table_entry};
    use crate::metadata::Method;

    /// Returns the method at `place` as the metadata has it, with the interface that declares it.
    fn method_at<'g>(writer: &Writer<'g, '_>, place: &str) -> (crate::emit::Key, &'g Method) {
        let (interface, name) = place.split_once(super::PATH_SEPARATOR).expect("an interface and its method");
        let (key, methods) = writer.g.all_methods.iter().find(|(key, _)| key.1 == interface).expect("an interface");
        (key.clone(), methods.iter().find(|method| method.name == name).expect("a method"))
    }

    fn glued(writer: &Writer<'_, '_>, place: &str) -> Glued {
        writer.glue_of(method_at(writer, place).1, place).unwrap_or_else(|why| panic!("{place}: {why}"))
    }

    /// Returns the kind of the interface `name`.
    fn kind(writer: &Writer<'_, '_>, name: &str) -> usize {
        writer.g.kind_named(name).expect("a kind")
    }

    /// Checks the C types of three methods, as d3d11.h declares them (<https://learn.microsoft.com/windows/win32/api/d3d11>).
    ///
    /// `HRESULT CreateBuffer(const D3D11_BUFFER_DESC *, const D3D11_SUBRESOURCE_DATA *, ID3D11Buffer **)`, `void Draw(UINT, UINT)` and
    /// `UINT GetDataSize()`; the object comes first, but for an export, which has none.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_methods_c_type_is_the_headers() {
        writing("direct3d-11", |writer| {
            let typed = |place: &str, this: bool| writer.fn_type(&glued(writer, place), this);
            assert_eq!(typed("ID3D11Device::CreateBuffer", true), "unsafe extern \"system\" fn(Raw, *const u8, *const u8, *mut Raw) -> i32");
            assert_eq!(typed("ID3D11DeviceContext::Draw", true), "unsafe extern \"system\" fn(Raw, u32, u32)");
            assert_eq!(typed("ID3D11Asynchronous::GetDataSize", true), "unsafe extern \"system\" fn(Raw) -> u32");
            assert_eq!(typed("ID3D11DeviceContext::Draw", false), "unsafe extern \"system\" fn(u32, u32)");
        });
    }

    /// Checks the entry of a method no form carries: its C types alone, and its result only where it has one.
    ///
    /// `ID3D11DeviceContext::GetResourceMinLOD` returns a `FLOAT` and `SetResourceMinLOD` nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_refused_methods_entry_has_the_headers_c_type() {
        writing("direct3d-11", |writer| {
            let entry = |place: &str| {
                let (interface, method) = method_at(writer, place);
                table_entry(writer, &Slot { interface, method, name: "slot".to_string(), glued: None })
            };
            assert_eq!(entry("ID3D11DeviceContext::GetResourceMinLOD"), "    pub slot: unsafe extern \"system\" fn(Raw, Raw) -> f32,\n");
            assert_eq!(entry("ID3D11DeviceContext::SetResourceMinLOD"), "    pub slot: unsafe extern \"system\" fn(Raw, Raw, f32),\n");
        });
    }

    /// Checks the name of an export's method, which is the export's less what its library's names start with, and of an interface's, which is its own.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_exports_method_is_named_less_its_librarys_prefix() {
        writing("direct3d-11", |writer| {
            let create = writer.g.read.functions.values().find(|function| function.name == "D3D11CreateDevice").expect("the export");
            assert_eq!(Writer::method_name_of(create, true, writer), "create_device");
            assert_eq!(Writer::method_name_of(method_at(writer, "ID3D11Device::CreateBuffer").1, false, writer), "create_buffer");
        });
    }

    /// The places the serving glue answers itself, each with the function of its own that answers.
    ///
    /// They are where a heap's descriptors start, how far apart they lie, and where a buffer lies.
    const ANSWERED: [(&str, &str); 4] = [
        ("ID3D12DescriptorHeap::GetCPUDescriptorHandleForHeapStart", "crate::heaps::served_start_of("),
        ("ID3D12DescriptorHeap::GetGPUDescriptorHandleForHeapStart", "crate::heaps::served_gpu_start_of("),
        ("ID3D12Device::GetDescriptorHandleIncrementSize", "crate::descriptors::served_increment("),
        ("ID3D12Resource::GetGPUVirtualAddress", "crate::buffers::served_start_of("),
    ];

    /// Checks that the serving glue answers the places of `ANSWERED` alone, each by its own function, and in Direct3D 12's glue alone.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn the_serving_glue_answers_a_heaps_start_an_increment_and_an_address() {
        writing("direct3d-12", |writer| {
            let answered = |place: &str| writer.answered_entry("slot", place, &writer.refusal(method_at(writer, place).1).unwrap_or_else(|why| panic!("{place}: {why}")));
            for (place, own) in ANSWERED {
                let text = answered(place).unwrap_or_else(|| panic!("{place} is not answered"));
                assert_eq!(ANSWERED.iter().filter(|(_, by)| text.contains(by)).map(|(_, by)| *by).collect::<Vec<_>>(), [own], "{place}: {text}");
            }
            assert_eq!(answered("ID3D12Device::CreateFence"), None);
            assert_eq!(ANSWERED.map(|(place, _)| writer.answers_address(place)), [false, false, false, true]);
            assert!(!writer.answers("ID3D12Device::CreateFence"));
        });
        writing("direct3d-11", |writer| assert_eq!(ANSWERED.map(|(place, _)| (writer.answers(place), writer.answers_address(place))), [(false, false); 4]));
    }

    /// Checks which device a call is of: the object itself for a method of the device, else the one that made the object.
    ///
    /// Every child of a device is of the one that made it (<https://learn.microsoft.com/windows/win32/api/d3d12/nn-d3d12-id3d12devicechild>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_call_is_of_the_device_or_of_the_device_that_made_its_object() {
        writing("direct3d-12", |writer| {
            let places = ["ID3D12Device::CreateFence", "ID3D12GraphicsCommandList::Close", "IMadeUp::Close"];
            let (itself, maker) = ("crate::heaps::identity_of(&found)", "related_of(&found, crate::heaps::DEVICE_ROLE, u32::MIN)");
            assert_eq!(places.map(|place| writer.of_descriptor_device(place)), [true, false, false]);
            assert_eq!(places.map(|place| writer.call_device_now(place)), [itself, maker, maker]);
            // It is bound once for each entry.
            let (mut inner, mut bound) = (String::new(), false);
            for _ in 0..2 {
                assert_eq!(writer.descriptor_path(&mut inner, places[1], &mut bound), "direct3d_12::Descriptor");
            }
            assert_eq!(inner, format!("            let call_device = {maker};\n"));
        });
        writing("direct3d-11", |writer| assert!(!writer.of_descriptor_device("ID3D12Device::CreateFence")));
    }

    /// Checks that an object given to a call is held to the call's device where it is a child of one, and that a refusal answers as the call does.
    ///
    /// An argument of no kind, and one that may be a device, is held to none.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_given_is_held_to_the_calls_device() {
        writing("direct3d-12", |writer| {
            let [heap, device] = ["ID3D12DescriptorHeap", "ID3D12Device"].map(|name| kind(writer, name));
            let owner = |kinds: &[usize], several: bool, status: bool| writer.argument_owner(kinds, several, "ID3D12Device::CreateFence", status);
            assert_eq!(owner(&[heap], false, true), Some(("crate::heaps::owned_by(held, crate::heaps::identity_of(&found).as_ref())".to_string(), "return Err(E_INVALIDARG);")));
            assert_eq!(owner(&[heap], true, false), Some(("crate::heaps::same_device(held.related(crate::heaps::DEVICE_ROLE, 0), crate::heaps::identity_of(&found).as_ref())".to_string(), "return None;")));
            assert_eq!([owner(&[heap, device], true, true), owner(&[], false, true)], [None, None]);
        });
    }

    /// Checks the first lines of a trait's implementation: a chain's first trait names the API, unless no crate has one for it, and no other does.
    ///
    /// `ID3D11Texture2D` is an `ID3D11Resource`, that an `ID3D11DeviceChild`, whose own base is COM's
    /// (<https://learn.microsoft.com/windows/win32/api/d3d11/nn-d3d11-id3d11texture2d>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_chains_first_trait_names_the_api() {
        writing("direct3d-11", |writer| {
            let head = |name: &str| writer.trait_head(writer.g.interface_named(name).expect("an interface"), &super::Head { implemented: "impl<A: Of>", generic: "A", api: "A" }, "Held");
            assert_eq!(head("ID3D11Texture2D"), "impl<A: Of> direct3d_11::Texture2D for Held<A> {\n");
            assert_eq!(head("ID3D11DeviceChild"), "impl<A: Of> direct3d_11::DeviceChild for Held<A> {\n    type Api = A;\n\n");
            writer.g.apiless.borrow_mut().insert(writer.g.interface_named("ID3D11DeviceChild").expect("an interface").clone());
            assert_eq!(head("ID3D11DeviceChild"), "impl<A: Of> direct3d_11::DeviceChild for Held<A> {\n");
        });
    }

    /// Checks which method makes a buffer that has an address and which a heap of descriptors, each with its description's parameter.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_buffer_and_a_heap_are_each_made_by_one_method() {
        let places = ["ID3D12Device::CreateCommittedResource", "ID3D12Device::CreateDescriptorHeap", "ID3D12Device::CreateFence"];
        writing("direct3d-12", |writer| {
            let [resource, heap] = ["ID3D12Resource", "ID3D12DescriptorHeap"].map(|name| kind(writer, name));
            assert_eq!(places.map(|place| writer.made_buffer(place)), [Some((resource, "desc".to_string())), None, None]);
            assert_eq!(places.map(|place| writer.made_heap(place)), [None, Some((heap, "descriptor_heap_desc".to_string())), None]);
        });
        writing("direct3d-11", |writer| assert_eq!(places.map(|place| (writer.made_buffer(place), writer.made_heap(place))), [(None, None), (None, None), (None, None)]));
    }

    /// Checks how the addresses of two structures are judged and held (<https://learn.microsoft.com/windows/win32/api/d3d12>, the page of each).
    ///
    /// An index buffer's is of a buffer that holds its `SizeInBytes`; a stream output's two are unused where its size is zero, and its filled size is a
    /// number of 4 bytes.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_address_of_a_structure_is_judged_by_what_is_read_there() {
        writing("direct3d-12", |writer| {
            let index = coded_of(writer, "D3D12_INDEX_BUFFER_VIEW");
            assert_eq!(writer.addresses_judged(&index, "view"), "(crate::buffers::served_buffer(view.buffer_location, u64::from(view.size_in_bytes), call_device.as_ref())).map(|a0| (a0,))");
            let built = writer.addresses_built(&index, "view", "found");
            assert!(built.ends_with(" { buffer_location: direct3d_12::GpuAddress { resource: found.0.0.value(), offset: found.0.1 }, size_in_bytes: view.size_in_bytes, format: view.format }"), "{built}");
            let stream = coded_of(writer, "D3D12_STREAM_OUTPUT_BUFFER_VIEW");
            let judged = |field: &str, need: &str| format!("if view.size_in_bytes == 0 {{ Some(None) }} else {{ crate::buffers::served_buffer(view.{field}, {need}, call_device.as_ref()).map(Some) }}");
            assert_eq!(writer.addresses_judged(&stream, "view"), format!("match ({}, {},) {{ (Some(a0), Some(a1),) => Some((a0, a1,)), _ => None }}", judged("buffer_location", "view.size_in_bytes"), judged("buffer_filled_size_location", "4_u64")));
            let built = writer.addresses_built(&stream, "view", "found");
            let held = |field: &str, at: usize| format!("{field}: found.{at}.as_ref().map(|(found, offset)| direct3d_12::GpuAddress {{ resource: found.value(), offset: *offset }})");
            assert!(built.ends_with(&format!(" {{ {}, size_in_bytes: view.size_in_bytes, {} }}", held("buffer_location", 0), held("buffer_filled_size_location", 1))), "{built}");
        });
    }

    /// Checks that a count beside a pointer is read in its own C type: a program's length is a `SIZE_T`, a stream output's count of strides a `UINT`.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_graphics_pipeline_state_desc>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_count_beside_a_pointer_is_read_in_its_own_type() {
        writing("direct3d-12", |writer| {
            let coded = coded_of(writer, "D3D12_GRAPHICS_PIPELINE_STATE_DESC");
            let mut inner = String::new();
            writer.indirect_read(&mut inner, &coded, "desc", "ID3D12Device::CreateGraphicsPipelineState", "pDesc", "V::Api", true);
            let read = |label: &str| {
                let at = coded.indirect.iter().position(|item| item.label == label).unwrap_or_else(|| panic!("no {label}"));
                let line = inner.lines().find(|line| line.contains(&format!("let desc_{at}_count = "))).unwrap_or_else(|| panic!("{label} is not counted: {inner}"));
                line.split(" = ").nth(1).and_then(|read| read.split(&format!("[{at}].1)")).next()).unwrap_or_default().trim_start_matches("usize::try_from(").to_string()
            };
            let ident = coded.ident.to_ascii_uppercase();
            assert_eq!(read("VS.pShaderBytecode"), format!("Some(get_usize(&desc_bytes, POINTED_{ident}"));
            assert_eq!(read("StreamOutput.pBufferStrides"), format!("get_u32(&desc_bytes, POINTED_{ident}"));
        });
    }

    /// Checks what the serving glue does with an object an implementation makes: it serves it as its own kind, asks it for the interface the caller named,
    /// and refuses one of another implementation; a heap of descriptors is entered where it is made, no other object.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12device-createdescriptorheap>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_made_is_served_as_its_kind_and_asked_for_its_interface() {
        writing("direct3d-12", |writer| {
            let entry = |place: &str| writer.serving_entry("make", method_at(writer, place).1, &glued(writer, place), Some("direct3d_12::Device"), "", place);
            for (place, entered) in [("ID3D12Device::CreateDescriptorHeap", 1), ("ID3D12Device::CreateFence", 0)] {
                let text = entry(place);
                assert_eq!(text.matches("crate::heaps::enter::<").count(), entered, "{place}: {text}");
                for kind in ["DescriptorHeap", "Fence", "Resource"] {
                    assert!(text.contains(&format!("direct3d_12::UnknownObject::{kind}(")), "{place}: {kind}: {text}");
                }
                assert!(text.contains("direct3d_12::UnknownObject::Unknown(_) => { return Err(E_NOINTERFACE); }"), "{place}: {text}");
            }
        });
    }

    /// Checks the test of what each kind answers when asked for an interface: those of its chain and of the others it answers, by the headers' ids.
    ///
    /// `ID3D12Fence` is an `ID3D12Pageable`, an `ID3D12DeviceChild` and an `ID3D12Object`
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/nn-d3d12-id3d12fence>); an API of no objects has no such test.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_kind_is_asked_for_the_interfaces_of_its_chain() {
        writing("direct3d-12", |writer| {
            let api_in = |folder: &str| super::super::api_in(writer, folder);
            let text = super::interface_answers(writer, api_in("direct3d-12")).expect("a test");
            let fence = text.lines().find(|line| line.contains("answers_as_listed(\"Fence\", ")).unwrap_or_else(|| panic!("no fence: {text}"));
            let ids: Vec<&str> = fence.split("&[").nth(1).and_then(|ids| ids.split(']').next()).unwrap_or_default().split(", ").map(|id| id.rsplit("::").next().unwrap_or_default()).collect();
            assert_eq!(ids, ["IID_ID3D12_DEVICE_CHILD", "IID_ID3D12_FENCE", "IID_ID3D12_OBJECT", "IID_ID3D12_PAGEABLE"]);
            assert_eq!(text.matches("    answers_as_listed(").count(), 10);
            assert_eq!(super::interface_answers(writer, api_in("component-object-model")), None);
        });
    }

    /// Checks the entries of a resource's Map and Unmap, which the serving glue refuses: Map writes null through its last parameter, Unmap nothing.
    ///
    /// `HRESULT Map(UINT, const D3D12_RANGE *, void **)` and `void Unmap(UINT, const D3D12_RANGE *)`
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12resource-map>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_refused_map_writes_null_and_a_refused_unmap_nothing() {
        writing("direct3d-12", |writer| {
            let entry = |place: &str| writer.mapped_refusal_entry("slot", place, &glued(writer, place), method_at(writer, place).1);
            let map = entry("ID3D12Resource::Map");
            assert!(map.contains("\npub unsafe extern \"system\" fn slot(_this: Raw, _p0: u32, _p1: *const u8, p2: *mut u8) -> i32 {\n"), "{map}");
            assert!(map.contains("`ppData` is `Out`") && map.ends_with("write_bytes(p2, &[u8::MIN; size_of::<usize>()]) };\n    wcontainers_component_object_model::constants::E_NOTIMPL.0\n}\n\n"), "{map}");
            let unmap = entry("ID3D12Resource::Unmap");
            assert!(unmap.ends_with("\npub extern \"system\" fn slot(_this: Raw, _p0: u32, _p1: *const u8) {}\n\n"), "{unmap}");
        });
    }
}

#[cfg(test)]
mod checked_tests {
    use windows_metadata::Type;

    use super::super::{Glued, Part, ValueForm, with_writer_of};
    use crate::metadata::{Method, Param};

    /// A made-up DXGI over d3dcommon whose one exception line checks a number passed by value, a form no read judges.
    const CHECKING: crate::api::Api = crate::api::Api {
        supertraits: &["direct3d-common"],
        exceptions: &[crate::api::Exception::Checked { method: "IA::Set", param: "Value", rule: "planted" }],
        ..crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE
    };

    /// Checks what a GPU address needs of its buffer: a byte, a structure's size widened where it is no UINT64, or a number of bytes.
    #[test]
    fn what_an_address_needs_is_a_uint64() {
        use crate::api::Need;
        let need = |need: Need, wide: bool| super::Writer::need_of(need, "value", wide);
        assert_eq!([need(Need::Field("SizeInBytes"), true), need(Need::Field("SizeInBytes"), false)], ["value.size_in_bytes", "u64::from(value.size_in_bytes)"]);
        assert_eq!([need(Need::Within, false), need(Need::Bytes(8), true)], ["1_u64", "8_u64"]);
    }

    /// Checks that a value of a list of defaults is the header's constant, and that one the header does not name fails.
    ///
    /// d3dcommon.h: D3D_FEATURE_LEVEL_11_0 is 0xb000, and 1 is no feature level.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_default_is_named_by_the_headers_constant_or_fails() {
        with_writer_of(crate::api::by_name("direct3d-11").expect("the set"), |writer| {
            assert_eq!(writer.value_constant("D3D11CreateDevice", "pFeatureLevel", 0xb000), "direct3d_common::enumerations::D3D_FEATURE_LEVEL_11_0");
            assert!(writer.failures.borrow().is_empty());
            writer.value_constant("D3D11CreateDevice", "pFeatureLevel", 1);
            assert_eq!(*writer.failures.borrow(), ["NO CONSTANT: D3D11CreateDevice's pFeatureLevel: the header names none of value 0x1"]);
        });
    }

    /// Checks that a checked parameter of a form no read judges fails generation, naming its place: it is never left unjudged.
    ///
    /// A line of another method fails nothing here.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_checked_parameter_no_read_judges_fails_generation() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECT3D_COMMON, &CHECKING], |writer| {
            writer.current.set(2);
            let value = Param { name: "Value".to_string(), ty: Type::U32, is_in: true, is_out: false, is_optional: false, attributes: Vec::new() };
            let method = Method { name: "Set".to_string(), return_type: Type::Void, params: vec![value], library: None, attributes: Vec::new() };
            let part = Part::Value { c: crate::rust_types::U32.to_string(), rust: crate::rust_types::U32.to_string(), form: ValueForm::Same };
            let glued = Glued { parts: vec![("value".to_string(), part)], ranges: Vec::new(), status: false, returned: None, not_yet: None, returns_pointer: false };
            let _ = writer.serving_entry("set", &method, &glued, None, "Top", "IA::Set");
            assert_eq!(*writer.failures.borrow(), vec!["CHECKED IA::Set(Value): no read of its form judges it".to_string()]);
            writer.failures.borrow_mut().clear();
            let _ = writer.serving_entry("set", &method, &glued, None, "Top", "IA::Other");
            assert_eq!(*writer.failures.borrow(), Vec::<String>::new(), "a line of another method is not this one's");
        });
    }

    /// Checks that an out-parameter of a method that also returns a value is written from the answer's second field.
    ///
    /// The returned value is the first (`offset`).
    ///
    /// Made up: `IA::Get` returns a number and writes one through `pValue`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_out_of_a_method_returning_a_value_is_the_answers_second_field() {
        with_writer_of(&[&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECT3D_COMMON, &CHECKING], |writer| {
            writer.current.set(2);
            let out = Param { name: "pValue".to_string(), ty: Type::U32, is_in: false, is_out: true, is_optional: false, attributes: Vec::new() };
            let method = Method { name: "Get".to_string(), return_type: Type::U32, params: vec![out], library: None, attributes: Vec::new() };
            let value = || Part::Value { c: crate::rust_types::U32.to_string(), rust: crate::rust_types::U32.to_string(), form: ValueForm::Same };
            let part = Part::ValueOut { size: 4, element: Box::new(value()) };
            let glued = Glued { parts: vec![("value".to_string(), part)], ranges: Vec::new(), status: false, returned: Some(value()), not_yet: None, returns_pointer: false };
            let text = writer.serving_entry("get", &method, &glued, None, "Top", "IA::Get");
            assert_eq!(text.matches("|written| written.1);").count(), 1, "{text}");
            assert_eq!(text.matches("|written| written.0);").count(), 0, "{text}");
        });
    }
}

#[cfg(test)]
mod own_method_tests {
    use windows_metadata::Type;

    use super::super::with_writer_of_no_api;
    use super::Slot;
    use crate::emit::{UNKNOWN, key};
    use crate::metadata::Method;

    fn slot<'m>(method: &'m Method, interface: &str) -> Slot<'m> {
        Slot { interface: (UNKNOWN.0.to_string(), interface.to_string()), method, name: "slot".to_string(), glued: None }
    }

    /// Checks that a slot is IUnknown's own method only when it is of IUnknown and IUnknown's read methods hold its name.
    ///
    /// They are QueryInterface, AddRef and Release, as unknwn.h declares them; a method of the same name of another
    /// interface is not.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_slot_is_an_interfaces_own_method_by_its_interface_and_its_name() {
        with_writer_of_no_api(|writer| {
            let named = |name: &str| Method { name: name.to_string(), return_type: Type::U32, params: Vec::new(), library: None, attributes: Vec::new() };
            let (add_ref, missing) = (named("AddRef"), named("Missing"));
            let unknown = key(UNKNOWN.0, UNKNOWN.1);
            assert!(writer.own_method(&slot(&add_ref, UNKNOWN.1), &unknown));
            assert!(!writer.own_method(&slot(&add_ref, "IOther"), &unknown));
            assert!(!writer.own_method(&slot(&missing, UNKNOWN.1), &unknown));
        });
    }
}
