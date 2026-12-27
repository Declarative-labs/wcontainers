//! C between the two glues: what crosses, read by the header's own names.
//!
//! Both glues are written from one table, so that two entries of a method table in each other's place, or two fields of a structure, are
//! right between them and wrong to Windows. Here C stands between them (harness/documented/between.h), compiled against the headers a C
//! compiler has: every object handed out gets a table of the header's own type, filled by the documented name of each method, and each entry
//! notes every argument and every field by its documented name before and after it calls the serving glue's entry of the same name. The suite's
//! drive is made through it, and what C read is held to what the implementation received and answered (templates/suite_documented.rs).
//!
//! The names alone are written here, from the metadata: no offset and no slot number.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use windows_metadata::Type;

use super::super::{GUID, HEADER, Key, UNKNOWN, enum_integer, integer_argument, named, newtype_integer, package, pointee, primitive, text_argument};
use super::Writer;
use crate::api::Exception;
use crate::metadata::{ARRAY, Attribute, BYTES_PARAMETER, COM_OUT_POINTER, COUNT_CONSTANT, COUNT_FIELD, COUNT_PARAMETER, Literal, MEMORY_SIZE, Method, Param, Record, RecordKind, STATUS_TYPE, attribute_named};
use crate::names::{self, NAME_LIST_SEPARATOR};
use crate::tree::{DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, TESTS_FOLDER};
use crate::{c_types, rust_types};

/// The folder of a direct crate's C between the glues, under its tests.
const FOLDER: &str = "documented";
/// The types that are a text, with what notes each.
const TEXTS: [(&str, &str); 4] = [("PSTR", "note_text"), ("PCSTR", "note_text"), ("PWSTR", "note_units"), ("PCWSTR", "note_units")];
/// The fields of a texture's description that say how many subresources it has.
const MIP_LEVELS: &str = "MipLevels";
const ARRAY_SIZE: &str = "ArraySize";
/// What the documented name of a member of a union is noted after.
const OF_A_UNION: &str = "|";
/// The start of the name of a member the header leaves unnamed.
const UNNAMED: &str = "Anonymous";
/// What a function returns is noted as.
const RESULT: &str = "return";
/// The attribute of a structure whose fields are parts of one integer.
const BIT_FIELDS: &str = "NativeBitfield";
/// C's name of a globally unique identifier, and of a pointer to anything.
const GUID_IN_C: &str = "GUID";
const ADDRESS: &str = "void *";
/// The files written, and the feature under which they are compiled.
const CALLS_FILE: &str = "calls.h";
const C_FILE: &str = "documented.c";
const TEST_FILE: &str = "main.rs";
const BUILD_FILE: &str = "build.rs";
const FEATURE: &str = "c-caller";

/// A value as C has it, which says how it is passed and how it is noted.
#[derive(Clone, Debug, PartialEq)]
enum What {
    /// A number, by Rust's name of its type.
    Number(&'static str),
    /// A pointer the system gives as a value.
    Handle,
    /// An object of an interface.
    Object,
    /// A text, by what notes it.
    Text(&'static str),
    Id,
    Structure(Key),
    /// A pointer the header says no more of here.
    Memory,
}

/// Where a value lies: the C expression of it, the name it is noted by, and what it is in.
#[derive(Clone, Copy)]
struct Place<'a> {
    value: &'a str,
    name: &'a str,
    /// Whether it is a member of a union, whose other members may be what was written: no pointer in it is followed.
    in_a_union: bool,
}

/// The C written for one API: the structures whose reader is written, and the readers, each after those it calls.
struct Calls<'w, 'g, 'a> {
    writer: &'w Writer<'g, 'a>,
    read: BTreeSet<Key>,
    readers: String,
}

/// Returns the type of a pointer to elements that are each passed as `element`.
fn pointer_to(element: &str) -> String {
    if element == ADDRESS { "void *const *".to_string() } else { format!("const {element} *") }
}

impl Calls<'_, '_, '_> {
    /// Returns what a value of type `ty` is; none of a type no header has.
    fn what(&self, ty: &Type) -> Option<What> {
        if let Some(number) = primitive(ty) {
            return Some(What::Number(number));
        }
        if pointee(ty).is_some() {
            return Some(What::Memory);
        }
        let name = named(ty)?;
        let read = &self.writer.g.read;
        // (The metadata names an interface without the pointer C has it by.)
        if read.interfaces.contains_key(&name) || name.1 == UNKNOWN.1 {
            return Some(What::Object);
        }
        if let Some((_, note)) = TEXTS.iter().find(|(text, _)| *text == name.1) {
            return Some(What::Text(note));
        }
        if name.1 == GUID.1 {
            return Some(What::Id);
        }
        let record = read.records.get(&name)?;
        Some(match record.kind {
            RecordKind::Enum => What::Number(enum_integer(record)),
            RecordKind::Typedef if record.fields.iter().any(|field| pointee(&field.ty).is_some()) => What::Handle,
            RecordKind::Typedef => What::Number(newtype_integer(record)),
            RecordKind::Delegate => What::Memory,
            RecordKind::Struct | RecordKind::Union => What::Structure(name),
        })
    }

    /// Returns the C type `what` is passed as.
    fn passed_as(what: &What) -> Option<&str> {
        match what {
            What::Number(number) => c_types::of_rust(number),
            What::Handle | What::Object | What::Text(_) | What::Memory => Some(ADDRESS),
            What::Id => Some(GUID_IN_C),
            What::Structure((_, name)) => Some(name),
        }
    }

    /// Returns the statement that notes the value `what` at `place`, whose path is entered; none where a field of it is of no type known.
    fn note(&mut self, what: &What, place: Place<'_>) -> Option<String> {
        let value = place.value;
        Some(match what {
            What::Number(rust_types::F32) => format!("note_float({value})"),
            What::Number(number) if number.starts_with('i') => format!("note_signed({value})"),
            What::Number(_) => format!("note_unsigned({value})"),
            What::Handle => format!("note_unsigned((uintptr_t){value})"),
            What::Object => format!("note_object({value})"),
            What::Text(note) if !place.in_a_union => format!("{note}({value})"),
            What::Text(_) | What::Memory => format!("note_memory({value})"),
            What::Id => format!("note_id(&{value})"),
            What::Structure(name) => {
                self.reader(name)?;
                format!("read_{}(&{value})", name.1)
            }
        })
    }

    /// Returns how many elements the memory a field or a parameter points at holds, as its attributes say.
    ///
    /// `parameters` are those of its method, `within` the expression before a field of its structure.
    fn count(attributes: &[Attribute], parameters: &[Param], within: &str) -> Option<String> {
        let of_parameter = |position: i128| {
            let count = parameters.get(usize::try_from(position).ok()?)?;
            Some(if pointee(&count.ty).is_some() { format!("COUNT_AT({})", count.name) } else { count.name.clone() })
        };
        if let Some(array) = attribute_named(attributes, ARRAY) {
            let by_field = text_argument(array, COUNT_FIELD).map(|field| format!("{within}{field}"));
            let by_parameter = || integer_argument(array, COUNT_PARAMETER).and_then(of_parameter);
            return by_field.or_else(by_parameter).or_else(|| integer_argument(array, COUNT_CONSTANT).map(|count| count.to_string()));
        }
        attribute_named(attributes, MEMORY_SIZE).and_then(|size| integer_argument(size, BYTES_PARAMETER)).and_then(of_parameter)
    }

    /// Returns how many elements what `param` points at holds, by the metadata, or by the documentation a line of src/api.rs tells.
    fn count_of(&self, place: &str, method: &Method, param: &Param) -> Option<String> {
        let by_a_line = |exception: &Exception| match exception {
            Exception::DescriptorOf { method, param: of, list: Some((count, ..)), .. } if (*method, *of) == (place, &param.name) => Some((*count).to_string()),
            Exception::InitialData { method: of_method, param: of, desc, per_subresource: true, .. } if (*of_method, *of) == (place, &param.name) => {
                let described = method.params.iter().find(|param| param.name == *desc).and_then(|param| named(pointee(&param.ty)?.0))?;
                let levels = |field: &str| format!("((const {} *){desc})->{field}", described.1);
                let is_an_array = self.writer.g.read.records.get(&described)?.fields.iter().any(|field| field.name == ARRAY_SIZE);
                Some(if is_an_array { format!("{} * {}", levels(MIP_LEVELS), levels(ARRAY_SIZE)) } else { levels(MIP_LEVELS) })
            }
            _ => None,
        };
        Self::count(&param.attributes, &method.params, "").or_else(|| self.writer.g.apis.iter().flat_map(|api| api.exceptions).find_map(by_a_line))
    }

    /// Returns the statement that notes what the pointer at `place`, of type `ty`, leads to: a list of `count`, or one.
    fn follow(&mut self, ty: &Type, place: Place<'_>, count: Option<&str>) -> Option<String> {
        let (inner, depth, _) = pointee(ty)?;
        let Place { value, name, in_a_union } = place;
        let what = match (inner, depth) {
            (Type::Void, 1) if count.is_none() => return Some(format!("VALUE(\"{name}\", note_memory({value}));\n")),
            _ if in_a_union => return Some(format!("VALUE(\"{name}\", note_memory({value}));\n")),
            (Type::Void, 1) => What::Number(rust_types::U8),
            _ if depth > 1 => What::Object,
            _ => self.what(inner)?,
        };
        let held = format!("(({}){value})", pointer_to(Self::passed_as(&what)?));
        let at = |at: &str| format!("{held}[{at}]");
        Some(match count {
            Some(count) => format!("EACH(\"{name}\", {value}, {count}, {});\n", self.note(&what, Place { value: &at("at"), ..place })?),
            None => format!("ONE(\"{name}\", {value}, {});\n", self.note(&what, Place { value: &at("0"), ..place })?),
        })
    }

    /// Returns the part of an integer that the header gives a name and `bits` the place and the length of, in its place.
    fn part_of_an_integer(bits: &Attribute, within: &str) -> Option<String> {
        match bits.arguments.iter().map(|(_, value)| value).collect::<Vec<_>>()[..] {
            [Literal::Text(name), Literal::Integer(from), Literal::Integer(_)] => Some(format!("((uint64_t){within}{name} << {from})")),
            _ => None,
        }
    }

    /// Returns the statements that note each field of `record`, whose values are read by `within` and the field's name.
    fn fields(&mut self, record: &Record, within: &str, in_a_union: bool) -> Option<String> {
        let mut text = String::new();
        let in_a_union = in_a_union || record.kind == RecordKind::Union;
        for field in &record.fields {
            // (A member the header leaves unnamed: its own are the structure's.)
            if field.name.starts_with(UNNAMED) {
                let nested = named(&field.ty).and_then(|name| record.nested.iter().find(|nested| nested.name == name.1))?;
                text.push_str(&self.fields(nested, within, in_a_union)?);
                continue;
            }
            let bits: Vec<&Attribute> = field.attributes.iter().filter(|attribute| attribute.name == BIT_FIELDS).collect();
            if !bits.is_empty() {
                let parts: Option<Vec<String>> = bits.iter().map(|bits| Self::part_of_an_integer(bits, within)).collect();
                let _ = writeln!(text, "VALUE(\"{}\", note_unsigned({}));", field.name, parts?.join(" | "));
                continue;
            }
            let value = format!("{within}{}", field.name);
            let name = format!("{}{}", if in_a_union { OF_A_UNION } else { "" }, field.name);
            let place = Place { value: &value, name: &name, in_a_union };
            if let Type::ArrayFixed(element, length) = &field.ty {
                let what = self.what(element)?;
                let noted = self.note(&what, Place { value: &format!("{value}[at]"), ..place })?;
                let _ = writeln!(text, "EACH(\"{name}\", {value}, {length}, {noted});");
            } else if pointee(&field.ty).is_some() {
                text.push_str(&self.follow(&field.ty, place, Self::count(&field.attributes, &[], within).as_deref())?);
            } else {
                let what = self.what(&field.ty)?;
                let _ = writeln!(text, "VALUE(\"{name}\", {});", self.note(&what, place)?);
            }
        }
        Some(text)
    }

    /// Writes what reads the structure `name`, once; none where a field of it is of no type known.
    fn reader(&mut self, name: &Key) -> Option<()> {
        if self.read.insert(name.clone()) {
            let g = self.writer.g;
            let body = indented(&self.fields(g.read.records.get(name)?, "of->", false)?);
            let of = &name.1;
            let _ = writeln!(self.readers, "#ifndef READS_{of}\n#define READS_{of}\nstatic void read_{of}(const {of} *of) {{\n{body}}}\n#endif\n");
        }
        Some(())
    }

    /// Returns the statements that note the parameter `param` before the call of `method`, at `place`, and after it.
    fn parameter(&mut self, place: &str, method: &Method, param: &Param) -> Option<[String; 2]> {
        let name = &param.name;
        let at = Place { value: name, name, in_a_union: false };
        if pointee(&param.ty).is_none() {
            let what = self.what(&param.ty)?;
            return Some([format!("VALUE(\"{name}\", {});\n", self.note(&what, at)?), String::new()]);
        }
        let count = self.count_of(place, method, param);
        let followed = self.follow(&param.ty, at, count.as_deref())?;
        if !param.is_out {
            return Some([followed, String::new()]);
        }
        // What is only written is no value before; how many elements it has room for is.
        let room = || count.as_ref().map_or_else(String::new, |count| format!("ROOM(\"{name}\", {name}, {count});\n"));
        let before = if param.is_in { followed.clone() } else { room() };
        let adopted = self.interface_handed_out(method, param).map(|id| format!("ADOPT({name}, {}, {id});\n", count.as_deref().unwrap_or("1")));
        Some([before, followed + &adopted.unwrap_or_default()])
    }

    /// Returns the id of the interface of the objects `param` of `method` hands out; none where it hands out no object.
    fn interface_handed_out(&self, method: &Method, param: &Param) -> Option<String> {
        let name = |param: &Param| named(pointee(&param.ty)?.0);
        if attribute_named(&param.attributes, COM_OUT_POINTER).is_some()
            && let Some(id) = method.params.iter().find(|param| name(param).is_some_and(|name| name.1 == GUID.1))
        {
            return Some(id.name.clone());
        }
        name(param).filter(|name| self.writer.g.read.interfaces.contains_key(name) || name.1 == UNKNOWN.1).map(|name| format!("&IID_{}", name.1))
    }

    /// Returns C's function `function` that stands for `method`, whose place is `place`, calling the serving glue's by `callee`.
    ///
    /// `of_an_object`: it is called on an object, its first parameter. `carried`: the set carries it; one it does not, which the glues may call
    /// for themselves, is called, and of what it is given the object alone is noted.
    fn entry(&mut self, method: &Method, place: &str, function: &str, callee: &str, of_an_object: bool, carried: bool) -> Option<String> {
        let mut parameters = if of_an_object { vec!["void *This".to_string()] } else { Vec::new() };
        let mut passed = if of_an_object { vec!["This"] } else { Vec::new() };
        let mut before = if of_an_object { "VALUE(\"This\", note_object(This));\n".to_string() } else { String::new() };
        let mut after = String::new();
        for param in &method.params {
            let what = self.what(&param.ty)?;
            parameters.push(format!("{} {}", Self::passed_as(&what)?, param.name));
            passed.push(&param.name);
            if carried {
                let [given, handed_out] = self.parameter(place, method, param)?;
                before.push_str(&given);
                after.push_str(&handed_out);
            }
        }
        let call = format!("{callee}({})", passed.join(", "));
        let (result, call, end) = if method.return_type == Type::Void {
            (c_types::VOID.to_string(), format!("{call};\nhanding_out(\"{place}\");\n"), "")
        } else {
            // (A structure is returned as no C compiler of another system returns it: the metadata has each written through a parameter.)
            let what = self.what(&method.return_type).filter(|what| !matches!(what, What::Structure(_)))?;
            let result = Self::passed_as(&what)?.to_string();
            let noted = self.note(&what, Place { value: "answer", name: RESULT, in_a_union: false })?;
            let failed = if named(&method.return_type).is_some_and(|name| name.1 == STATUS_TYPE) { "if (answer < 0) return answer;\n" } else { "" };
            let call = format!("{result} answer = {call};\nhanding_out(\"{place}\");\nVALUE(\"{RESULT}\", {noted});\n{failed}");
            (result, call, "return answer;\n")
        };
        let parameters = if parameters.is_empty() { c_types::VOID.to_string() } else { parameters.join(", ") };
        Some(format!("{result} STDMETHODCALLTYPE {function}({parameters}) {{\n{}}}\n\n", indented(&format!("giving(\"{place}\");\n{before}{call}{after}{end}"))))
    }
}

/// Returns `text` with each line a step in.
fn indented(text: &str) -> String {
    text.lines().map(|line| format!("    {line}\n")).collect()
}

impl<'g> Writer<'g, '_> {
    /// Returns the exports of the library of the API at `api` that the set carries; none of an API that is no library's.
    pub(super) fn exports_of(&self, api: usize) -> Vec<&'g Method> {
        let g = self.g;
        let spec = g.apis[api];
        let carried = |namespace: &str, function: &Method| {
            let of_the_library = spec.library.is_some_and(|library| function.library.as_deref().is_some_and(|of| of.eq_ignore_ascii_case(library)));
            spec.top_trait.is_some() && spec.namespaces.contains(&namespace) && of_the_library && (spec.only.is_empty() || spec.only.contains(&function.name.as_str()))
        };
        g.read.functions.iter().filter(|((namespace, _), function)| carried(namespace, function)).map(|(_, function)| function).collect()
    }
}

/// Returns `calls.h` of the API at `api`: what stands for each of its methods and exports.
fn calls_of(writer: &Writer<'_, '_>, api: usize) -> Result<String, String> {
    let g = writer.g;
    let spec = g.apis[api];
    let alias = names::crate_name(spec.folder);
    let mut calls = Calls { writer, read: BTreeSet::new(), readers: String::new() };
    let (mut entries, mut tables, mut rows, mut places) = (String::new(), String::new(), String::new(), String::new());
    let unknown = |place: &str| format!("C BETWEEN: {place} passes a value of a type no header has");
    // Each interface after those it extends.
    let extended = |name: &Key| std::iter::successors(Some(name), |name| g.read.interfaces.get(*name)?.base.as_ref()).count();
    let mut interfaces: Vec<&Key> = g.interface_api.iter().filter(|(_, of)| **of == api).map(|(key, _)| key).collect();
    interfaces.sort_by_key(|name| extended(name));
    for name in interfaces {
        let interface = &g.read.interfaces[name];
        let base = interface.base.as_ref().map_or(UNKNOWN.1, |base| base.1.as_str());
        let of = &name.1;
        let _ = writeln!(tables, "static void fill_{of}(void *table) {{\n    fill_{base}(table);\n    {of}Vtbl *entries = table;\n    (void)entries;");
        for method in &g.all_methods[name] {
            let place = names::path(of, &method.name);
            let function = format!("between_{of}_{}", method.name);
            let carried = interface.methods.iter().any(|carried| carried.name == method.name);
            let entry = calls.entry(method, &place, &function, &format!("((const {of}Vtbl *)of_the_glue(This))->{}", method.name), true, carried);
            let _ = write!(entries, "static {}", entry.ok_or_else(|| unknown(&place))?);
            let _ = writeln!(tables, "    ENTRY(entries, {}, {function});", method.name);
            let _ = writeln!(places, "    {{\"{place}\", offsetof({of}Vtbl, {})}}, \\", method.name);
        }
        tables.push_str("}\n\n");
        let _ = writeln!(rows, "    {{&IID_{of}, fill_{of}}}, \\");
    }
    let functions = writer.exports_of(api);
    for (at, function) in functions.iter().enumerate() {
        let name = &function.name;
        let entry = calls.entry(function, name, &format!("between_{name}"), &format!("((__typeof__(&{name}))exports_{alias}[{at}])"), false, true);
        entries.push_str(&entry.ok_or_else(|| unknown(name))?);
    }
    let exports = if functions.is_empty() { String::new() } else { format!("static const void *exports_{alias}[{}];\n\n", functions.len()) };
    let guard = format!("CALLS_{}", alias.to_ascii_uppercase());
    Ok(format!("/* {HEADER}\n *\n * What stands between the glues for each method of {}: every argument and every field by its documented name (src/glue_between.rs). */\n#ifndef {guard}\n#define {guard}\n\n{exports}{}{entries}{tables}#define KNOWN_{guard} \\\n{rows}\n#define ENTRIES_{guard} \\\n{places}\n#endif\n", spec.folder, calls.readers))
}

/// Returns how a declaration says that it gives back `ty`: with nothing where that is nothing.
fn returning(ty: &str) -> String {
    if ty == rust_types::UNIT { String::new() } else { format!(" -> {ty}") }
}

/// Returns `path` with its folder made.
fn made(path: std::path::PathBuf) -> Result<std::path::PathBuf, String> {
    std::fs::create_dir_all(path.parent().unwrap_or(Path::new("."))).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(path)
}

/// Writes the C between the glues beside each direct crate of an API with a library, the test that drives its suite through it, and what builds it.
pub(in crate::emit) fn write_between(writer: &Writer<'_, '_>, crates: &Path) -> Result<String, String> {
    let g = writer.g;
    let folder_of = |folder: &str| crates.join(folder).join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER);
    let write = |path: std::path::PathBuf, text: &str| made(path).and_then(|path| std::fs::write(&path, text).map_err(|error| format!("{}: {error}", path.display())));
    for (name, text) in [("windows_types.h", include_str!("../harness/documented/windows_types.h")), ("absent.h", include_str!("../harness/documented/absent.h")), ("between.h", include_str!("../harness/documented/between.h"))] {
        write(folder_of(g.apis[0].folder).join(TESTS_FOLDER).join(FOLDER).join(name), text)?;
    }
    for (api, spec) in g.apis.iter().enumerate().filter(|(_, spec)| spec.top_trait.is_some()) {
        write(folder_of(spec.folder).join(TESTS_FOLDER).join(FOLDER).join(CALLS_FILE), &calls_of(writer, api)?)?;
    }
    let mut report = String::new();
    for (api, spec) in g.apis.iter().enumerate() {
        let entries = writer.system_entries.borrow().get(&api).cloned().unwrap_or_default();
        let Some(top) = spec.top_trait.filter(|_| !entries.is_empty()) else { continue };
        let alias = names::crate_name(spec.folder);
        let direct = folder_of(spec.folder);
        // C: this API's calls, and those of each API its objects answer or its methods take the objects of.
        let within: Vec<&str> = g.apis.iter().filter(|other| other.folder == spec.folder || (other.top_trait.is_some() && spec.depends_on.contains(&other.folder))).map(|other| other.folder).collect();
        let mut c = format!("/* {HEADER}\n *\n * The C between {}'s two glues (src/glue_between.rs). */\n#include \"between.h\"\n\n", spec.folder);
        for folder in &within {
            let _ = writeln!(c, "#include \"../../../../../{folder}/{IMPLEMENTATIONS_FOLDER}/{DIRECT_FOLDER}/{TESTS_FOLDER}/{FOLDER}/{CALLS_FILE}\"");
        }
        let rows = |of: &str| within.iter().map(|folder| format!("{of}_CALLS_{}", names::crate_name(folder).to_ascii_uppercase())).collect::<Vec<_>>().join(" ");
        let _ = write!(c, "\nKNOWN({})\nHEADER_TABLES({})\n\nvoid between_export(uint32_t at, const void *entry) {{ exports_{alias}[at] = entry; }}\n", rows("KNOWN"), rows("ENTRIES"));
        write(direct.join(TESTS_FOLDER).join(FOLDER).join(C_FILE), &c)?;
        // The test: C's function in place of each export.
        let (mut declared, mut exports, mut fields) = (String::new(), String::new(), Vec::new());
        for (at, (name, field, (parameters, returned))) in entries.iter().enumerate() {
            let parameters: Vec<String> = parameters.iter().map(|(name, ty)| format!("{name}: {ty}")).collect();
            let _ = writeln!(declared, "    #[link_name = \"between_{name}\"]\n    fn between_{field}({}){};", parameters.join(", "), returning(returned));
            let _ = writeln!(exports, "    between_export({at}, library.{field} as *const core::ffi::c_void);");
            fields.push(format!("{field}: between_{field}"));
        }
        let crate_of = |form: &str| format!("{}_{form}", names::crate_name(&package(spec)));
        let (value, taken) = super::hostile::recorder_value(spec, &crate_of("recorder"));
        let laid_out: Vec<String> = within.iter().map(|folder| format!("wcontainers_{}_direct::ENTRIES", names::crate_name(folder))).collect();
        let test = [("@ENTRIES@", laid_out.join(NAME_LIST_SEPARATOR)), ("@FOLDER@", spec.folder.to_string()), ("@DECLARED@", declared), ("@EXPORTS@", exports), ("@FIELDS@", fields.join(", ")), ("@SYSTEM@", format!("System{top}")), ("@TAKEN@", taken), ("@VALUE@", value), ("@DIRECT@", crate_of("direct")), ("@RECORDER@", crate_of("recorder")), ("@SUITE@", crate_of("conformance"))]
            .iter()
            .fold(include_str!("../harness/documented/main.rs").to_string(), |text, (mark, with)| text.replace(mark, with));
        write(direct.join(TESTS_FOLDER).join(FOLDER).join(TEST_FILE), &format!("//! {HEADER}\n//!\n{test}"))?;
        write(direct.join(BUILD_FILE), include_str!("../harness/documented/build.rs"))?;
        let path = direct.join(crate::tree::MANIFEST_FILE);
        let manifest = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        write(path, &with_the_test(&manifest, spec.folder, &within))?;
        let _ = writeln!(report, "C BETWEEN {}: {} exports, {} interfaces of {}", spec.folder, entries.len(), g.interface_api.iter().filter(|(_, of)| within.contains(&g.apis[**of].folder)).count(), within.join(" "));
    }
    Ok(report)
}

/// Returns the manifest of the direct crate of the API in `folder` with the test between the glues, and the feature and the compiler it needs,
/// and the direct crate of each API of `within`, whose tables the test holds to the header.
fn with_the_test(manifest: &str, folder: &str, within: &[&str]) -> String {
    let mut section = String::new();
    if !manifest.contains(&format!("\n{FEATURE} = ")) {
        let _ = write!(section, "\n[features]\n# The C test (tests/{FOLDER}): build.rs compiles its C only with this feature, which the suite's job turns on.\n{FEATURE} = [\"dep:cc\"]\n\n[build-dependencies]\ncc = {{ version = \"1\", optional = true }}\n");
    }
    let _ = write!(section, "\n[[test]]\nname = \"{FOLDER}\"\npath = \"tests/{FOLDER}/main.rs\"\nrequired-features = [\"{FEATURE}\"]\n");
    let at = manifest.find("\n[dev-dependencies]").or_else(|| manifest.find("\n# A C boundary")).unwrap_or(manifest.len());
    let mut whole = manifest.to_string();
    whole.insert_str(at, &section);
    let own = [
        ("wcontainers-component-object-model-conformance".to_string(), "../../../component-object-model/conformance".to_string()),
        (format!("wcontainers-{folder}-conformance"), "../../conformance".to_string()),
        (format!("wcontainers-{folder}-recorder"), "../recorder".to_string()),
    ];
    let others = within.iter().filter(|other| **other != folder).map(|other| (format!("wcontainers-{other}-direct"), format!("../../../{other}/{IMPLEMENTATIONS_FOLDER}/{DIRECT_FOLDER}")));
    let dev: Vec<String> = own.into_iter().chain(others).map(|(name, path)| format!("{name} = {{ path = \"{path}\" }}")).collect();
    crate::emit::with_dev_dependencies(&whole, &dev)
}

#[cfg(test)]
mod tests {
    use super::super::with_writer_of;
    use super::*;

    /// Gives `test` the C written for each API of the whole set, by its folder.
    fn with_the_calls(test: impl FnOnce(&Writer<'_, '_>, &dyn Fn(&str) -> String)) {
        with_writer_of(crate::api::by_name("direct3d-glue").expect("the set"), |writer| {
            let calls = |folder: &str| calls_of(writer, writer.g.apis.iter().position(|api| api.folder == folder).expect("an API")).expect("the C");
            test(writer, &calls);
        });
    }

    /// Returns the function of `text` whose first line holds `head`, from its line to its closing brace.
    fn function<'t>(text: &'t str, head: &str) -> &'t str {
        let at = text.find(head).unwrap_or_else(|| panic!("no {head}"));
        let start = text[..at].rfind('\n').map_or(0, |at| at + 1);
        let end = text[at..].find("\n}\n").expect("an end") + at;
        &text[start..end]
    }

    /// Each entry as the header declares it (<https://learn.microsoft.com/windows/win32/api>, the page of each method).
    ///
    /// Its parameters are in their order, each noted by its name before the call it is given to or after the call that writes it.
    const ENTRIES: [(&str, &str, &str); 9] = [
        // A list whose count the documentation gives alone, and a pointer to one structure that may be null.
        ("direct3d-12", "between_ID3D12GraphicsCommandList_OMSetRenderTargets(", r#"static void STDMETHODCALLTYPE between_ID3D12GraphicsCommandList_OMSetRenderTargets(void *This, uint32_t NumRenderTargetDescriptors, void * pRenderTargetDescriptors, int32_t RTsSingleHandleToDescriptorRange, void * pDepthStencilDescriptor) {
    giving("ID3D12GraphicsCommandList::OMSetRenderTargets");
    VALUE("This", note_object(This));
    VALUE("NumRenderTargetDescriptors", note_unsigned(NumRenderTargetDescriptors));
    EACH("pRenderTargetDescriptors", pRenderTargetDescriptors, NumRenderTargetDescriptors, read_D3D12_CPU_DESCRIPTOR_HANDLE(&((const D3D12_CPU_DESCRIPTOR_HANDLE *)pRenderTargetDescriptors)[at]));
    VALUE("RTsSingleHandleToDescriptorRange", note_signed(RTsSingleHandleToDescriptorRange));
    ONE("pDepthStencilDescriptor", pDepthStencilDescriptor, read_D3D12_CPU_DESCRIPTOR_HANDLE(&((const D3D12_CPU_DESCRIPTOR_HANDLE *)pDepthStencilDescriptor)[0]));
    ((const ID3D12GraphicsCommandListVtbl *)of_the_glue(This))->OMSetRenderTargets(This, NumRenderTargetDescriptors, pRenderTargetDescriptors, RTsSingleHandleToDescriptorRange, pDepthStencilDescriptor);
    handing_out("ID3D12GraphicsCommandList::OMSetRenderTargets");"#),
        // One the set leaves out, which the calling glue calls for itself.
        ("direct3d-12", "between_ID3D12Device_GetDescriptorHandleIncrementSize(", r#"static uint32_t STDMETHODCALLTYPE between_ID3D12Device_GetDescriptorHandleIncrementSize(void *This, int32_t DescriptorHeapType) {
    giving("ID3D12Device::GetDescriptorHandleIncrementSize");
    VALUE("This", note_object(This));
    uint32_t answer = ((const ID3D12DeviceVtbl *)of_the_glue(This))->GetDescriptorHandleIncrementSize(This, DescriptorHeapType);
    handing_out("ID3D12Device::GetDescriptorHandleIncrementSize");
    VALUE("return", note_unsigned(answer));
    return answer;"#),
        // One record of initial data for each level of each texture, and an object of the interface its type names.
        ("direct3d-11", "between_ID3D11Device_CreateTexture2D(", r#"static int32_t STDMETHODCALLTYPE between_ID3D11Device_CreateTexture2D(void *This, void * pDesc, void * pInitialData, void * ppTexture2D) {
    giving("ID3D11Device::CreateTexture2D");
    VALUE("This", note_object(This));
    ONE("pDesc", pDesc, read_D3D11_TEXTURE2D_DESC(&((const D3D11_TEXTURE2D_DESC *)pDesc)[0]));
    EACH("pInitialData", pInitialData, ((const D3D11_TEXTURE2D_DESC *)pDesc)->MipLevels * ((const D3D11_TEXTURE2D_DESC *)pDesc)->ArraySize, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[at]));
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateTexture2D(This, pDesc, pInitialData, ppTexture2D);
    handing_out("ID3D11Device::CreateTexture2D");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppTexture2D", ppTexture2D, note_object(((void *const *)ppTexture2D)[0]));
    ADOPT(ppTexture2D, 1, &IID_ID3D11Texture2D);
    return answer;"#),
        // A list of objects written, as many as there is room for.
        ("direct3d-11", "between_ID3D11DeviceContext_VSGetConstantBuffers(", r#"static void STDMETHODCALLTYPE between_ID3D11DeviceContext_VSGetConstantBuffers(void *This, uint32_t StartSlot, uint32_t NumBuffers, void * ppConstantBuffers) {
    giving("ID3D11DeviceContext::VSGetConstantBuffers");
    VALUE("This", note_object(This));
    VALUE("StartSlot", note_unsigned(StartSlot));
    VALUE("NumBuffers", note_unsigned(NumBuffers));
    ROOM("ppConstantBuffers", ppConstantBuffers, NumBuffers);
    ((const ID3D11DeviceContextVtbl *)of_the_glue(This))->VSGetConstantBuffers(This, StartSlot, NumBuffers, ppConstantBuffers);
    handing_out("ID3D11DeviceContext::VSGetConstantBuffers");
    EACH("ppConstantBuffers", ppConstantBuffers, NumBuffers, note_object(((void *const *)ppConstantBuffers)[at]));
    ADOPT(ppConstantBuffers, NumBuffers, &IID_ID3D11Buffer);"#),
        // A wide text, and an object of the interface asked for.
        ("direct3d-11", "between_ID3D11Device1_OpenSharedResourceByName(", r#"static int32_t STDMETHODCALLTYPE between_ID3D11Device1_OpenSharedResourceByName(void *This, void * lpName, uint32_t dwDesiredAccess, void * returnedInterface, void * ppResource) {
    giving("ID3D11Device1::OpenSharedResourceByName");
    VALUE("This", note_object(This));
    VALUE("lpName", note_units(lpName));
    VALUE("dwDesiredAccess", note_unsigned(dwDesiredAccess));
    ONE("returnedInterface", returnedInterface, note_id(&((const GUID *)returnedInterface)[0]));
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->OpenSharedResourceByName(This, lpName, dwDesiredAccess, returnedInterface, ppResource);
    handing_out("ID3D11Device1::OpenSharedResourceByName");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppResource", ppResource, note_object(((void *const *)ppResource)[0]));
    ADOPT(ppResource, 1, returnedInterface);
    return answer;"#),
        // A count given and answered through one pointer.
        ("directx-graphics-infrastructure", "between_IDXGIOutput_GetDisplayModeList(", r#"static int32_t STDMETHODCALLTYPE between_IDXGIOutput_GetDisplayModeList(void *This, int32_t EnumFormat, uint32_t Flags, void * pNumModes, void * pDesc) {
    giving("IDXGIOutput::GetDisplayModeList");
    VALUE("This", note_object(This));
    VALUE("EnumFormat", note_signed(EnumFormat));
    VALUE("Flags", note_unsigned(Flags));
    ONE("pNumModes", pNumModes, note_unsigned(((const uint32_t *)pNumModes)[0]));
    ROOM("pDesc", pDesc, COUNT_AT(pNumModes));
    int32_t answer = ((const IDXGIOutputVtbl *)of_the_glue(This))->GetDisplayModeList(This, EnumFormat, Flags, pNumModes, pDesc);
    handing_out("IDXGIOutput::GetDisplayModeList");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pNumModes", pNumModes, note_unsigned(((const uint32_t *)pNumModes)[0]));
    EACH("pDesc", pDesc, COUNT_AT(pNumModes), read_DXGI_MODE_DESC(&((const DXGI_MODE_DESC *)pDesc)[at]));
    return answer;"#),
        // An id by value.
        ("directx-graphics-infrastructure", "between_IDXGIDebug_ReportLiveObjects(", r#"static int32_t STDMETHODCALLTYPE between_IDXGIDebug_ReportLiveObjects(void *This, GUID apiid, int32_t flags) {
    giving("IDXGIDebug::ReportLiveObjects");
    VALUE("This", note_object(This));
    VALUE("apiid", note_id(&apiid));
    VALUE("flags", note_signed(flags));
    int32_t answer = ((const IDXGIDebugVtbl *)of_the_glue(This))->ReportLiveObjects(This, apiid, flags);
    handing_out("IDXGIDebug::ReportLiveObjects");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    return answer;"#),
        // A function's address, memory of no length told, and a number written.
        ("direct3d-common", "between_ID3DDestructionNotifier_RegisterDestructionCallback(", r#"static int32_t STDMETHODCALLTYPE between_ID3DDestructionNotifier_RegisterDestructionCallback(void *This, void * callbackFn, void * pData, void * pCallbackID) {
    giving("ID3DDestructionNotifier::RegisterDestructionCallback");
    VALUE("This", note_object(This));
    VALUE("callbackFn", note_memory(callbackFn));
    VALUE("pData", note_memory(pData));
    int32_t answer = ((const ID3DDestructionNotifierVtbl *)of_the_glue(This))->RegisterDestructionCallback(This, callbackFn, pData, pCallbackID);
    handing_out("ID3DDestructionNotifier::RegisterDestructionCallback");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("pCallbackID", pCallbackID, note_unsigned(((const uint32_t *)pCallbackID)[0]));
    return answer;"#),
        // An export: the third of the library's, by name.
        ("directx-graphics-infrastructure", "between_CreateDXGIFactory2(", r#"int32_t STDMETHODCALLTYPE between_CreateDXGIFactory2(uint32_t Flags, void * riid, void * ppFactory) {
    giving("CreateDXGIFactory2");
    VALUE("Flags", note_unsigned(Flags));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    int32_t answer = ((__typeof__(&CreateDXGIFactory2))exports_directx_graphics_infrastructure[2])(Flags, riid, ppFactory);
    handing_out("CreateDXGIFactory2");
    VALUE("return", note_signed(answer));
    if (answer < 0) return answer;
    ONE("ppFactory", ppFactory, note_object(((void *const *)ppFactory)[0]));
    ADOPT(ppFactory, 1, riid);
    return answer;"#),
    ];

    /// Each line of a call that notes one parameter in a form no entry of `ENTRIES` has.
    const LINES: [(&str, &str, &str); 7] = [
        ("direct3d-11", "between_ID3D11Device_CreateTexture3D(", "EACH(\"pInitialData\", pInitialData, ((const D3D11_TEXTURE3D_DESC *)pDesc)->MipLevels, read_D3D11_SUBRESOURCE_DATA(&((const D3D11_SUBRESOURCE_DATA *)pInitialData)[at]));"),
        ("direct3d-11", "between_ID3D11DeviceContext_GetData(", "ROOM(\"pData\", pData, DataSize);"),
        ("direct3d-11", "between_ID3D11DeviceContext_GetData(", "EACH(\"pData\", pData, DataSize, note_unsigned(((const uint8_t *)pData)[at]));"),
        ("direct3d-11", "between_ID3D11DeviceContext_ClearRenderTargetView(", "EACH(\"ColorRGBA\", ColorRGBA, 4, note_float(((const float *)ColorRGBA)[at]));"),
        ("directx-graphics-infrastructure", "between_IDXGIFactory_MakeWindowAssociation(", "VALUE(\"WindowHandle\", note_unsigned((uintptr_t)WindowHandle));"),
        ("direct3d-11", "between_ID3D11DeviceContext_VSSetSamplers(", "EACH(\"ppSamplers\", ppSamplers, NumSamplers, note_object(((void *const *)ppSamplers)[at]));"),
        ("directx-graphics-infrastructure", "between_IDXGIDevice_CreateSurface(", "ADOPT(ppSurface, NumSurfaces, &IID_IDXGISurface);"),
    ];

    /// Each structure as the header declares it, one or more for each form a field takes.
    ///
    /// They are a list its own field counts, a text, an array, a structure in it, parts of one integer, and the members of an unnamed union.
    const STRUCTURES: [(&str, &str, &str); 6] = [
        ("direct3d-12", "read_D3D12_STREAM_OUTPUT_DESC(", r#"static void read_D3D12_STREAM_OUTPUT_DESC(const D3D12_STREAM_OUTPUT_DESC *of) {
    EACH("pSODeclaration", of->pSODeclaration, of->NumEntries, read_D3D12_SO_DECLARATION_ENTRY(&((const D3D12_SO_DECLARATION_ENTRY *)of->pSODeclaration)[at]));
    VALUE("NumEntries", note_unsigned(of->NumEntries));
    EACH("pBufferStrides", of->pBufferStrides, of->NumStrides, note_unsigned(((const uint32_t *)of->pBufferStrides)[at]));
    VALUE("NumStrides", note_unsigned(of->NumStrides));
    VALUE("RasterizedStream", note_unsigned(of->RasterizedStream));"#),
        ("direct3d-12", "read_D3D12_SO_DECLARATION_ENTRY(", r#"static void read_D3D12_SO_DECLARATION_ENTRY(const D3D12_SO_DECLARATION_ENTRY *of) {
    VALUE("Stream", note_unsigned(of->Stream));
    VALUE("SemanticName", note_text(of->SemanticName));
    VALUE("SemanticIndex", note_unsigned(of->SemanticIndex));
    VALUE("StartComponent", note_unsigned(of->StartComponent));
    VALUE("ComponentCount", note_unsigned(of->ComponentCount));
    VALUE("OutputSlot", note_unsigned(of->OutputSlot));"#),
        ("direct3d-12", "read_D3D12_RESOURCE_BARRIER(", r#"static void read_D3D12_RESOURCE_BARRIER(const D3D12_RESOURCE_BARRIER *of) {
    VALUE("Type", note_signed(of->Type));
    VALUE("Flags", note_signed(of->Flags));
    VALUE("|Transition", read_D3D12_RESOURCE_TRANSITION_BARRIER(&of->Transition));
    VALUE("|Aliasing", read_D3D12_RESOURCE_ALIASING_BARRIER(&of->Aliasing));
    VALUE("|UAV", read_D3D12_RESOURCE_UAV_BARRIER(&of->UAV));"#),
        ("directx-graphics-infrastructure", "read_DXGI_ADAPTER_DESC(", r#"static void read_DXGI_ADAPTER_DESC(const DXGI_ADAPTER_DESC *of) {
    EACH("Description", of->Description, 128, note_unsigned(of->Description[at]));
    VALUE("VendorId", note_unsigned(of->VendorId));
    VALUE("DeviceId", note_unsigned(of->DeviceId));
    VALUE("SubSysId", note_unsigned(of->SubSysId));
    VALUE("Revision", note_unsigned(of->Revision));
    VALUE("DedicatedVideoMemory", note_unsigned(of->DedicatedVideoMemory));
    VALUE("DedicatedSystemMemory", note_unsigned(of->DedicatedSystemMemory));
    VALUE("SharedSystemMemory", note_unsigned(of->SharedSystemMemory));
    VALUE("AdapterLuid", read_LUID(&of->AdapterLuid));"#),
        ("direct3d-11", "read_D3D11_VIDEO_PROCESSOR_COLOR_SPACE(", r#"static void read_D3D11_VIDEO_PROCESSOR_COLOR_SPACE(const D3D11_VIDEO_PROCESSOR_COLOR_SPACE *of) {
    VALUE("_bitfield", note_unsigned(((uint64_t)of->Usage << 0) | ((uint64_t)of->RGB_Range << 1) | ((uint64_t)of->YCbCr_Matrix << 2) | ((uint64_t)of->YCbCr_xvYCC << 3) | ((uint64_t)of->Nominal_Range << 4) | ((uint64_t)of->Reserved << 6)));"#),
        ("direct3d-11", "read_D3D11_SUBRESOURCE_DATA(", r#"static void read_D3D11_SUBRESOURCE_DATA(const D3D11_SUBRESOURCE_DATA *of) {
    VALUE("pSysMem", note_memory(of->pSysMem));
    VALUE("SysMemPitch", note_unsigned(of->SysMemPitch));
    VALUE("SysMemSlicePitch", note_unsigned(of->SysMemSlicePitch));"#),
    ];

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_value_is_read_by_its_documented_name() {
        with_the_calls(|_, calls| {
            for (folder, head, stated) in ENTRIES.into_iter().chain(STRUCTURES) {
                assert_eq!(function(&calls(folder), head), stated);
            }
            for (folder, head, line) in LINES {
                let calls = calls(folder);
                let function = function(&calls, head);
                assert!(function.lines().any(|of| of.trim_start() == line), "{line}: {function}");
            }
        });
    }

    /// Checks that each table is filled by the names of the interface it extends, then its own, and that each structure has one reader.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_table_is_filled_by_documented_names() {
        with_the_calls(|_, calls| {
            let [common, of_twelve] = ["direct3d-common", "direct3d-12"].map(calls);
            assert_eq!(function(&of_twelve, "fill_ID3D12CommandQueue(void *table)").lines().take(6).collect::<Vec<_>>(), ["static void fill_ID3D12CommandQueue(void *table) {", "    fill_ID3D12Pageable(table);", "    ID3D12CommandQueueVtbl *entries = table;", "    (void)entries;", "    ENTRY(entries, UpdateTileMappings, between_ID3D12CommandQueue_UpdateTileMappings);", "    ENTRY(entries, CopyTileMappings, between_ID3D12CommandQueue_CopyTileMappings);"]);
            assert!(function(&common, "fill_ID3DBlob(void *table)").contains("    fill_IUnknown(table);\n"));
            let at = |text: &str| of_twelve.find(text).unwrap_or_else(|| panic!("no {text}"));
            assert!(at("static void fill_ID3D12Object(") < at("static void fill_ID3D12DeviceChild(") && at("static void fill_ID3D12DeviceChild(") < at("static void fill_ID3D12Pageable(") && at("static void fill_ID3D12Pageable(") < at("static void fill_ID3D12Fence("));
            assert_eq!(of_twelve.matches("static void read_DXGI_SAMPLE_DESC(").count(), 1);
            assert!(at("static void read_DXGI_SAMPLE_DESC(") < at("static void read_D3D12_RESOURCE_DESC("));
            assert!(common.contains("#define KNOWN_CALLS_DIRECT3D_COMMON \\\n    {&IID_ID3DBlob, fill_ID3DBlob}, \\\n    {&IID_ID3DDestructionNotifier, fill_ID3DDestructionNotifier}, \\\n\n#define ENTRIES_CALLS_DIRECT3D_COMMON \\\n    {\"ID3DBlob::GetBufferPointer\", offsetof(ID3DBlobVtbl, GetBufferPointer)}, \\\n"), "{common}");
            assert!(common.contains("\n#ifndef CALLS_DIRECT3D_COMMON\n#define CALLS_DIRECT3D_COMMON\n") && !common.contains("exports_") && !common.contains("static static"));
            assert!(of_twelve.contains("\nstatic const void *exports_direct3d_12[1];\n") && calls("directx-graphics-infrastructure").contains("\nstatic const void *exports_directx_graphics_infrastructure[6];\n"));
        });
    }

    /// Checks that the exports are the library's alone that the set carries, and none of an API that is no library's.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn the_exports_are_the_librarys_the_set_carries() {
        with_the_calls(|writer, _| {
            let exports: Vec<Vec<&str>> = (0..writer.g.apis.len()).map(|api| writer.exports_of(api).iter().map(|function| function.name.as_str()).collect()).collect();
            let of_graphics = vec!["CreateDXGIFactory", "CreateDXGIFactory1", "CreateDXGIFactory2", "DXGIDeclareAdapterRemovalSupport", "DXGIDisableVBlankVirtualization", "DXGIGetDebugInterface1"];
            assert_eq!(exports, [Vec::new(), Vec::new(), of_graphics, vec!["D3D11CreateDevice", "D3D11CreateDeviceAndSwapChain"], vec!["D3D12CreateDevice"]]);
        });
    }

    fn param(name: &str, ty: Type, attributes: Vec<Attribute>) -> Param {
        Param { name: name.to_string(), ty, is_in: true, is_out: false, is_optional: false, attributes }
    }

    fn attribute(name: &str, arguments: &[(&str, Literal)]) -> Attribute {
        Attribute { name: name.to_string(), arguments: arguments.iter().map(|(name, value)| (name.to_string(), value.clone())).collect() }
    }

    /// Checks that a list is counted by a field, else by a parameter, else by a number, bytes by a parameter, and other memory by nothing.
    #[test]
    fn a_list_is_counted_as_its_attributes_say() {
        let parameters = [param("NumViews", Type::U32, Vec::new()), param("pNumModes", Type::PtrMut(Box::new(Type::U32), 1), Vec::new())];
        let count = |name: &str, arguments: &[(&str, Literal)]| Calls::count(&[attribute(name, arguments)], &parameters, "of->");
        let field = (COUNT_FIELD, Literal::Text("NumEntries".to_string()));
        assert_eq!(count(ARRAY, &[(COUNT_CONSTANT, Literal::Integer(4)), (COUNT_PARAMETER, Literal::Integer(0)), field]).as_deref(), Some("of->NumEntries"));
        assert_eq!(count(ARRAY, &[(COUNT_CONSTANT, Literal::Integer(4)), (COUNT_PARAMETER, Literal::Integer(0))]).as_deref(), Some("NumViews"));
        assert_eq!(count(ARRAY, &[(COUNT_PARAMETER, Literal::Integer(1))]).as_deref(), Some("COUNT_AT(pNumModes)"));
        assert_eq!(count(ARRAY, &[(COUNT_CONSTANT, Literal::Integer(4))]).as_deref(), Some("4"));
        assert_eq!(count(MEMORY_SIZE, &[(BYTES_PARAMETER, Literal::Integer(0))]).as_deref(), Some("NumViews"));
        assert_eq!([count(ARRAY, &[(COUNT_PARAMETER, Literal::Integer(2))]), count("Const", &[]), Calls::count(&[], &parameters, "")], [None, None, None]);
    }

    /// Checks that a type no header has, a structure returned by value and parts of an integer told otherwise are not written.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn what_c_is_not_told_is_not_written() {
        with_the_calls(|writer, _| {
            let mut calls = Calls { writer, read: BTreeSet::new(), readers: String::new() };
            let named = |namespace: &str, name: &str| Type::named(namespace, name);
            let graphics = "Windows.Win32.Graphics.Dxgi.Common";
            assert_eq!(calls.what(&named("Made", "MADE")), None);
            assert_eq!(calls.what(&named(graphics, "DXGI_SAMPLE_DESC")), Some(What::Structure((graphics.to_string(), "DXGI_SAMPLE_DESC".to_string()))));
            let method = |return_type: Type| Method { name: "Draw".to_string(), return_type, params: vec![param("Count", Type::U32, Vec::new())], library: None, attributes: Vec::new() };
            assert_eq!(calls.entry(&method(named(graphics, "DXGI_SAMPLE_DESC")), "I::Draw", "draw", "callee", true, true), None);
            assert_eq!(calls.entry(&method(Type::F32), "I::Draw", "draw", "callee", false, true).as_deref(), Some("float STDMETHODCALLTYPE draw(uint32_t Count) {\n    giving(\"I::Draw\");\n    VALUE(\"Count\", note_unsigned(Count));\n    float answer = callee(Count);\n    handing_out(\"I::Draw\");\n    VALUE(\"return\", note_float(answer));\n    return answer;\n}\n\n"));
            let none = Method { params: Vec::new(), ..method(Type::Void) };
            assert_eq!(calls.entry(&none, "I::Draw", "draw", "callee", false, true).as_deref(), Some("void STDMETHODCALLTYPE draw(void) {\n    giving(\"I::Draw\");\n    callee();\n    handing_out(\"I::Draw\");\n}\n\n"));
            // Of a union's member no pointer is followed: another member may be what was written.
            let numbers = Type::PtrConst(Box::new(Type::U32), 1);
            let mut read = |in_a_union: bool| {
                let place = Place { value: "of->Name", name: "Name", in_a_union };
                [calls.note(&What::Text("note_text"), place), calls.follow(&numbers, place, None)]
            };
            assert_eq!(read(false), ["note_text(of->Name)", "ONE(\"Name\", of->Name, note_unsigned(((const uint32_t *)of->Name)[0]));\n"].map(|text| Some(text.to_string())));
            assert_eq!(read(true), ["note_memory(of->Name)", "VALUE(\"Name\", note_memory(of->Name));\n"].map(|text| Some(text.to_string())));
            let bits = |arguments: &[(&str, Literal)]| Calls::part_of_an_integer(&attribute(BIT_FIELDS, arguments), "of->");
            assert_eq!(bits(&[("", Literal::Text("Usage".to_string())), ("", Literal::Integer(3)), ("", Literal::Integer(1))]).as_deref(), Some("((uint64_t)of->Usage << 3)"));
            assert_eq!(bits(&[("", Literal::Text("Usage".to_string()))]), None);
        });
    }

    /// Checks that the test stands beside those the crate has, under one feature, and names the crates it uses once.
    #[test]
    fn a_declaration_says_only_what_it_gives_back() {
        assert_eq!([returning(rust_types::UNIT), returning(rust_types::U32)], ["", " -> u32"]);
    }

    #[test]
    fn a_manifest_gains_the_test_once() {
        let boundary = "\n# A C boundary: its own table\n";
        let bare = with_the_test(&format!("[package]\n{boundary}"), "a-b", &["c-d", "a-b"]);
        let test = "\n[[test]]\nname = \"documented\"\npath = \"tests/documented/main.rs\"\nrequired-features = [\"c-caller\"]\n";
        let dev = "wcontainers-component-object-model-conformance = { path = \"../../../component-object-model/conformance\" }\nwcontainers-a-b-conformance = { path = \"../../conformance\" }\nwcontainers-a-b-recorder = { path = \"../recorder\" }\nwcontainers-c-d-direct = { path = \"../../../c-d/implementation/direct\" }\n";
        let feature = "\n[features]\n# The C test (tests/documented): build.rs compiles its C only with this feature, which the suite's job turns on.\nc-caller = [\"dep:cc\"]\n\n[build-dependencies]\ncc = { version = \"1\", optional = true }\n";
        assert_eq!(bare, format!("[package]\n{feature}{test}\n[dev-dependencies]\n{dev}{boundary}"));
        let held = format!("[package]\n\n[features]\nc-caller = [\"dep:cc\"]\n\n[dev-dependencies]\nwcontainers-a-b-recorder = {{ path = \"../recorder\" }}\n{boundary}");
        let gained = with_the_test(&held, "a-b", &["a-b"]);
        assert!(gained.contains(&format!("c-caller = [\"dep:cc\"]\n{test}\n[dev-dependencies]\n")) && gained.matches("[features]").count() == 1 && gained.matches("wcontainers-a-b-recorder").count() == 1, "{gained}");
        assert!(with_the_test("[package]\n", "a-b", &[]).contains(test));
    }
}
