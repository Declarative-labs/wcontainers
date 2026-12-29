//! C between the two glues: what crosses, read by the header's own names, and what the headers say of each name the glues take.
//!
//! Both glues are written from one table: a fault they share is right between them and wrong to Windows. The C notes, by the headers' names, what crosses
//! and what they declare. The names alone are written here.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::path::Path;

use windows_metadata::Type;

use super::super::{GUID, HEADER, Key, UNKNOWN, enum_integer, integer_argument, named, newtype_integer, package, pointee, primitive, text_argument};
use super::{PARTS, UNNAMED, Writer};
use crate::api::Exception;
use crate::metadata::{ARRAY, Attribute, BYTES_PARAMETER, COM_OUT_POINTER, COUNT_CONSTANT, COUNT_FIELD, COUNT_PARAMETER, Field, Literal, MEMORY_SIZE, Method, Param, Record, RecordKind, STATUS_TYPE, attribute_named};
use crate::names::{self, NAME_LIST_SEPARATOR, PATH_SEPARATOR};
use crate::tree::{DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, RECORDER_FOLDER, TESTS_FOLDER};
use crate::{c_types, rust_types};

/// The folder of a direct crate's C between the glues, under its tests.
const FOLDER: &str = "documented";
/// The types that are a text, with what notes each.
const TEXTS: &[(&str, &str)] = &[("PSTR", "note_text"), ("PCSTR", "note_text"), ("PWSTR", "note_units"), ("PCWSTR", "note_units")];
/// The fields of a texture's description that say how many subresources it has.
const MIP_LEVELS: &str = "MipLevels";
const ARRAY_SIZE: &str = "ArraySize";
/// How the number a parameter points at is read (between.h), and the room for one value.
const COUNT_AT: &str = "COUNT_AT(";
const ONE: &str = "1";
/// What stands before the name of a field, after what it is a field of.
const OF_IT: &str = ".";
/// What a function returns is noted as.
const RESULT: &str = "return";
/// The attribute of a structure whose fields are parts of one integer.
const BIT_FIELDS: &str = "NativeBitfield";
/// The attribute of a method whose structure C returns by the pointer it is written through.
const RETURNS_POINTER: &str = "ReturnsPointer";
/// The rows of COM's one structure written by hand (src/emit.rs), an id: of its fields, and of the one that is an array.
const GUID_FIELDS: &[(&str, &str)] = &[("Data1", c_types::U32), ("Data2", c_types::U16), ("Data3", c_types::U16), ("Data4", "uint8_t [8]")];
const GUID_LENGTH: &str = "row(\"GUID::Data4\", GUID, Data4, uint8_t)";
/// C's name of a globally unique identifier, and of a pointer to anything.
const GUID_IN_C: &str = "GUID";
const ADDRESS: &str = "void *";
/// The files written by hand, which the C of every API includes.
const BY_HAND: &[(&str, &str)] = &[
    ("declared.c", include_str!("../harness/documented/declared.c")),
    ("windows_types.h", include_str!("../harness/documented/windows_types.h")),
    ("absent_constants.h", include_str!("../harness/documented/absent_constants.h")),
    ("absent.h", include_str!("../harness/documented/absent.h")),
    ("newer.h", include_str!("../harness/documented/newer.h")),
    ("headers.h", include_str!("../harness/documented/headers.h")),
    ("between.h", include_str!("../harness/documented/between.h")),
    ("facts.h", include_str!("../harness/documented/facts.h")),
    ("signatures.h", include_str!("../harness/documented/signatures.h")),
    ("made_up.h", include_str!("../harness/documented/made_up.h")),
];
/// The files written of each API, and of each with a library.
const NAMES_FILE: &str = "names.h";
const CALLS_FILE: &str = "calls.h";
const C_FILE: &str = "documented.c";
const SIGNATURES_FILE: &str = "signatures.c";
const LAID_OUT_FILE: &str = "laid_out.rs";
/// What says where each entry and each field of a direct crate lies, in its own files compiled again: what stands in it is each crate's own.
const LAID_OUT: &str = include_str!("../harness/documented/laid_out.rs");
const LAID_OUT_MARKS: &[&str] = &["@UNREAD@", "@DATA@", "@FOLDER@", "@ENTRIES@", "@LAYOUTS@"];
/// What stands for `@UNREAD@` where the crate has a library, whose functions stand beside the tables.
const UNREAD: &str = "#[expect(dead_code, reason = \"the library's functions are not read here\")]\n";
/// What stands for `@DATA@` where the crate lays out a structure.
const DATA_READ: &str = "#[path = \"../../data.rs\"]\nmod data;\nuse data::*;\n";
/// The lists of an API's documented names, each with what it gives every name to.
const LISTS: &[(&str, &str)] = &[("INTERFACES", ROW), ("METHODS", ROW), ("EXPORTS", ROW), ("STRUCTURES", "size, field"), ("FIELDS", ROW), ("LENGTHS", ROW), ("IDS", ROW), ("CONSTANTS", ROW)];
const ROW: &str = "row";
/// The lists whose rows hold a type, which is compared by itself (signatures.h).
const OF_TYPES: &[&str] = &["METHODS", "EXPORTS", "FIELDS"];
/// The columns a line of a list is kept within.
const WIDTH: usize = 150;
/// The test and what builds it, written once for every API: what stands in their place is each API's own.
const TEST: &str = include_str!("../harness/documented/main.rs");
const BUILD: &str = include_str!("../harness/documented/build.rs");
/// What stands in `TEST` for what is each API's own, in the order `write_between` gives it.
const MARKS: &[&str] = &["@LAID_OUT@", "@ENTRIES@", "@LAYOUTS@", "@APIS@", "@FOLDER@", "@DECLARED@", "@EXPORTS@", "@FIELDS@", "@SYSTEM@", "@TAKEN@", "@VALUE@", "@DIRECT@", "@RECORDER@", "@SUITE@"];
/// The folder of an API's conformance suite.
const SUITE_FOLDER: &str = "conformance";
/// The feature under which the C is compiled, and the other files of the test.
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
    /// Whether it is a member of a union no field picks one of, any of which may be what was written: no pointer in it is followed.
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
            Some(if pointee(&count.ty).is_some() { format!("{COUNT_AT}{})", count.name) } else { count.name.clone() })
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
        record.fields.iter().map(|field| self.field(record, field, within, in_a_union)).collect()
    }

    /// Returns the statements that note the field `field` of `record`: those of its own members where the header leaves it unnamed.
    fn field(&mut self, record: &Record, field: &Field, within: &str, in_a_union: bool) -> Option<String> {
        let in_a_union = in_a_union || record.kind == RecordKind::Union;
        let nested = named(&field.ty).and_then(|name| record.nested.iter().find(|nested| nested.name == name.1));
        if field.name.starts_with(UNNAMED) {
            return match self.writer.g.selected(&record.name) {
                Some((selector, ..)) => self.member_picked(record, selector, nested?, within),
                None => self.fields(nested?, within, in_a_union),
            };
        }
        if let Some(nested) = nested {
            let of_its_own = self.fields(nested, &[within, &field.name, OF_IT].concat(), in_a_union)?;
            return Some(format!("VALUE(\"{}\",\n{});\n", field.name, indented(&of_its_own)));
        }
        let bits: Vec<&Attribute> = field.attributes.iter().filter(|attribute| attribute.name == BIT_FIELDS).collect();
        if field.name.starts_with(PARTS) {
            let parts: Option<Vec<String>> = bits.iter().map(|bits| Self::part_of_an_integer(bits, within)).collect();
            return Some(format!("VALUE(\"{}\", note_unsigned({}));\n", field.name, parts?.join(" | ")));
        }
        let name = &field.name;
        let value = format!("{within}{name}");
        let place = Place { value: &value, name, in_a_union };
        if let Type::ArrayFixed(element, length) = &field.ty {
            // (The metadata has an array of arrays as one, of every element.)
            let what = self.what(element)?;
            let element = format!("(({}){value})[at]", pointer_to(Self::passed_as(&what)?));
            let noted = self.note(&what, Place { value: &element, ..place })?;
            return Some(format!("EACH(\"{name}\", {value}, {length}, {noted});\n"));
        }
        if pointee(&field.ty).is_some() {
            return self.follow(&field.ty, place, Self::count(&field.attributes, &[], within).as_deref());
        }
        let what = self.what(&field.ty)?;
        Some(format!("VALUE(\"{name}\", {});\n", self.note(&what, place)?))
    }

    /// Returns the statements that note the one member of `union` that the field `selector` of `record` picks, by the header's own constant.
    fn member_picked(&mut self, record: &Record, selector: &str, union: &Record, within: &str) -> Option<String> {
        let enumeration = record.fields.iter().find(|field| field.name == selector).and_then(|field| named(&field.ty))?.1;
        union
            .fields
            .iter()
            .map(|member| {
                let picked = format!("{within}{selector} == {}", names::enumerator(&enumeration, &member.name));
                Some(format!("if ({picked}) {}", self.field(record, member, within, false)?))
            })
            .collect()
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

    /// Returns the statements that note the parameter `param` before the call of `method`, at `place`, after it failed, and after it did not.
    fn parameter(&mut self, place: &str, method: &Method, param: &Param) -> Option<[String; 3]> {
        let name = &param.name;
        let at = Place { value: name, name, in_a_union: false };
        let count = self.count_of(place, method, param);
        let room = || format!("ROOM(\"{name}\", {name}, {});\n", count.as_deref().unwrap_or(ONE));
        if pointee(&param.ty).is_none() {
            let what = self.what(&param.ty)?;
            let noted = format!("VALUE(\"{name}\", {});\n", self.note(&what, at)?);
            // (A text the call writes is one after it alone.)
            return Some(if param.is_out { [room(), String::new(), noted] } else { [noted, String::new(), String::new()] });
        }
        // (Memory of a size in bytes is bytes, whatever the header says they hold: the traits pass it so.)
        let bytes = Type::PtrMut(Box::new(Type::Void), 1);
        let ty = if attribute_named(&param.attributes, MEMORY_SIZE).is_some() { &bytes } else { &param.ty };
        let followed = self.follow(ty, at, count.as_deref())?;
        if !param.is_out {
            return Some([followed, String::new(), String::new()]);
        }
        // What is only written is no value before; how many elements it has room for is. (Of memory of no length told, there is that it is there.)
        let is_of_no_length = count.is_none() && matches!(pointee(ty), Some((Type::Void, 1, _)));
        let is_of_objects = pointee(ty).is_some_and(|(inner, depth, _)| depth > 1 || self.what(inner) == Some(What::Object));
        // (A call that fails hands out no object, and says nothing of what else it wrote, how many there are among it.)
        let is_of_a_failure = is_of_objects && !count.as_ref().is_some_and(|count| count.starts_with(COUNT_AT));
        let adopted = self.interface_handed_out(method, param).map(|id| format!("ADOPT({name}, {}, {id});\n", count.as_deref().unwrap_or(ONE))).unwrap_or_default();
        let left = if is_of_objects && !param.is_in { format!("LEAVE({name}, {});\n", count.as_deref().unwrap_or(ONE)) } else { String::new() };
        let before = if param.is_in || is_of_no_length { followed.clone() } else { room() + &left };
        Some([before, if is_of_a_failure { followed.clone() } else { String::new() }, followed + &adopted])
    }

    /// Returns the id of the interface of the objects `param` of `method` hands out; none where it hands out no object.
    ///
    /// It is the interface the parameter is of, or, of a pointer to anything, the one the id before it asks for.
    fn interface_handed_out(&self, method: &Method, param: &Param) -> Option<String> {
        let name = |param: &Param| named(pointee(&param.ty)?.0);
        if let Some(name) = name(param) {
            return (self.writer.g.read.interfaces.contains_key(&name) || name.1 == UNKNOWN.1).then(|| format!("&IID_{}", name.1));
        }
        attribute_named(&param.attributes, COM_OUT_POINTER)?;
        let before = method.params.iter().take_while(|before| before.name != param.name);
        before.filter(|before| name(before).is_some_and(|name| name.1 == GUID.1)).last().map(|id| id.name.clone())
    }

    /// Returns C's function `function` that stands for `method`, whose place is `place`, calling the serving glue's by `callee`.
    ///
    /// `of_an_object`: it is called on an object, its first parameter. It notes everything it is given, then everything it answers.
    fn entry(&mut self, method: &Method, place: &str, function: &str, callee: &str, of_an_object: bool) -> Option<String> {
        let mut parameters = if of_an_object { vec!["void *This".to_string()] } else { Vec::new() };
        let mut passed = if of_an_object { vec!["This"] } else { Vec::new() };
        let mut before = if of_an_object { "VALUE(\"This\", note_object(This));\n".to_string() } else { String::new() };
        let (mut of_a_failure, mut after) = (String::new(), String::new());
        for param in &method.params {
            let what = self.what(&param.ty)?;
            parameters.push(format!("{} {}", Self::passed_as(&what)?, param.name));
            passed.push(&param.name);
            let [given, left, handed_out] = self.parameter(place, method, param)?;
            before.push_str(&given);
            of_a_failure.push_str(&left);
            after.push_str(&handed_out);
        }
        let call = format!("{callee}({})", passed.join(NAME_LIST_SEPARATOR));
        let answers = "return answer;\n";
        let (result, call, end) = if attribute_named(&method.attributes, RETURNS_POINTER).is_some() {
            let written = &method.params.first()?.name;
            (ADDRESS.to_string(), format!("{ADDRESS}answer = {call};\nhanding_out(\"{place}\");\nVALUE(\"{RESULT}\", note_unsigned(answer == {written}));\n"), answers)
        } else if method.return_type == Type::Void {
            (c_types::VOID.to_string(), format!("{call};\nhanding_out(\"{place}\");\n"), "")
        } else {
            // (A structure is returned as no C compiler of another system returns it: the metadata has each written through a parameter.)
            let what = self.what(&method.return_type).filter(|what| !matches!(what, What::Structure(_)))?;
            let result = Self::passed_as(&what)?.to_string();
            let noted = self.note(&what, Place { value: "answer", name: RESULT, in_a_union: false })?;
            let is_a_status = named(&method.return_type).is_some_and(|name| name.1 == STATUS_TYPE);
            let failed = if is_a_status { format!("if (answer < 0) {{\n{}}}\n", indented(&format!("{of_a_failure}{answers}"))) } else { String::new() };
            let call = format!("{result} answer = {call};\nhanding_out(\"{place}\");\nVALUE(\"{RESULT}\", {noted});\n{failed}");
            (result, call, answers)
        };
        let parameters = if parameters.is_empty() { c_types::VOID.to_string() } else { parameters.join(NAME_LIST_SEPARATOR) };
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

/// Returns C's type of what is of type `ty`, as the headers declare it; none for a type they have no name of.
///
/// What is constant of it is left out, which signatures.h does not compare.
fn declared(writer: &Writer<'_, '_>, ty: &Type) -> Option<String> {
    let (inner, depth, _) = pointee(ty).unwrap_or((ty, 0, false));
    let name = match (inner, primitive(inner)) {
        (Type::Void, _) => c_types::VOID.to_string(),
        (_, Some(number)) => c_types::of_rust(number)?.to_string(),
        _ => named(inner).map(|name| if name.1 == GUID.1 { GUID_IN_C.to_string() } else { name.1 })?,
    };
    // (The metadata names an interface without the pointer C has it by.)
    let is_an_object = named(inner).is_some_and(|name| writer.g.read.interfaces.contains_key(&name) || name.1 == UNKNOWN.1);
    Some(format!("{name} {}", "*".repeat(depth + usize::from(is_an_object))).trim_end().to_string())
}

/// Returns what stands in a list for the type of `method`: what it returns, then each parameter, in their order.
///
/// C returns a structure by the pointer it is written through, which is the first parameter.
fn type_of(writer: &Writer<'_, '_>, method: &Method) -> Option<Vec<String>> {
    let parameters = method.params.iter().map(|param| declared(writer, &param.ty)).collect::<Option<Vec<String>>>()?;
    let returned = if attribute_named(&method.attributes, RETURNS_POINTER).is_some() { parameters.first()?.clone() } else { declared(writer, &method.return_type)? };
    Some([vec![returned], parameters].concat())
}

/// Returns each field of `record` that has a type C has a name of, by its path after `within`, with that type.
///
/// Those of a member the header leaves unnamed are its own; what is some bits of an integer has no type to compare.
fn fields_of(writer: &Writer<'_, '_>, record: &Record, within: &str) -> Option<Vec<(String, String)>> {
    let of_field = |field: &Field| {
        let path = format!("{within}{}", field.name);
        if let Some(nested) = named(&field.ty).and_then(|name| record.nested.iter().find(|nested| nested.name == name.1)) {
            let within = if field.name.starts_with(UNNAMED) { within.to_string() } else { path + OF_IT };
            return fields_of(writer, nested, &within);
        }
        if field.name.starts_with(PARTS) {
            return Some(Vec::new());
        }
        let ty = if let Type::ArrayFixed(element, length) = &field.ty { format!("{} [{length}]", declared(writer, element)?) } else { declared(writer, &field.ty)? };
        Some(vec![(path, ty)])
    };
    record.fields.iter().map(of_field).collect::<Option<Vec<_>>>().map(|fields| fields.concat())
}

/// Returns `rows` as the lines of a C macro, as many on each as its columns hold.
fn in_lines(rows: &[String]) -> String {
    let mut lines: Vec<String> = Vec::new();
    for row in rows {
        match lines.last_mut() {
            Some(line) if line.len() + row.len() < WIDTH => line.extend([" ", row]),
            _ => lines.push(format!("    {row}")),
        }
    }
    lines.iter().map(|line| format!("{line} \\\n")).collect()
}

/// Returns `names.h` of the API at `api`: the documented name of everything both glues take from the table, in the lists of `LISTS`.
fn names_of(writer: &Writer<'_, '_>, api: usize) -> Result<String, String> {
    let g = writer.g;
    let spec = g.apis[api];
    let interfaces: Vec<&Key> = g.interface_api.iter().filter(|(_, of)| **of == api).map(|(key, _)| key).collect();
    let typed = |place: &str, method: &Method| type_of(writer, method).ok_or_else(|| format!("C BETWEEN: {place} is of a type no header has"));
    let (mut methods, mut exports) = (Vec::new(), Vec::new());
    for name in &interfaces {
        for method in &g.all_methods[*name] {
            methods.push(format!("{ROW}({}, {}, {})", name.1, method.name, typed(&names::path(&name.1, &method.name), method)?.join(NAME_LIST_SEPARATOR)));
        }
    }
    for function in writer.exports_of(api) {
        let mut types = typed(&function.name, function)?;
        if function.params.is_empty() {
            types.push(c_types::VOID.to_string());
        }
        exports.push(format!("{ROW}({}, {})", function.name, types.join(NAME_LIST_SEPARATOR)));
    }
    let structure = |(name, fields): &super::Structure| [vec![format!("size({name})")], fields.iter().map(|field| format!("field({name}, {field})")).collect()].concat();
    let structures = writer.structures.borrow().get(&api).map(|of| of.iter().flat_map(structure).collect::<Vec<String>>()).unwrap_or_default();
    let mut fields: Vec<String> = if api == 0 { GUID_FIELDS.iter().map(|(field, ty)| format!("{ROW}({GUID_IN_C}, {field}, {ty})")).collect() } else { Vec::new() };
    for name in g.structures.borrow().get(&api).into_iter().flatten() {
        let typed = fields_of(writer, &g.read.records[name], "").ok_or_else(|| format!("C BETWEEN: a field of {} is of a type no header has", name.1))?;
        fields.extend(typed.into_iter().map(|(field, ty)| format!("{ROW}({}, {field}, {ty})", name.1)));
    }
    // (An array's length by the structure and the field it is of, and what each element is, of all its dimensions; one of a parameter, which C
    // has as a pointer, is no header's to say.)
    let length = |name: &str| {
        let (of, fields) = name.split_once(PATH_SEPARATOR)?;
        let mut record = g.read.records.values().find(|record| record.name == of)?;
        for part in fields.split(PATH_SEPARATOR) {
            if let Some(nested) = record.nested.iter().find(|nested| nested.name == part) {
                record = nested;
                continue;
            }
            let Type::ArrayFixed(element, _) = &record.fields.iter().find(|field| field.name == part)?.ty else { return None };
            return Some(format!("{ROW}(\"{name}\", {of}, {part}, {})", declared(writer, element)?));
        }
        None
    };
    let lengths = g.lengths.borrow();
    let mut lengths: Vec<String> = lengths.get(&api).into_iter().flatten().filter_map(|(_, (_, name, _))| length(name)).collect();
    lengths.extend((api == 0).then(|| GUID_LENGTH.to_string()));
    let rows_of = |names: Option<&Vec<String>>| names.into_iter().flatten().map(|name| format!("{ROW}({name})")).collect::<Vec<String>>();
    let interfaces: Vec<String> = interfaces.into_iter().map(|name| name.1.clone()).collect();
    let rows: [Vec<String>; LISTS.len()] = [rows_of(Some(&interfaces)), methods, exports, structures, fields, lengths, rows_of(g.ids.borrow().get(&api)), rows_of(g.constants.borrow().get(&api))];
    let of = names::crate_name(spec.folder).to_ascii_uppercase();
    let lists: String = LISTS.iter().zip(&rows).map(|((list, parameters), rows)| format!("#define {list}_{of}({parameters}) \\\n{}\n", in_lines(rows))).collect();
    Ok(format!("/* {HEADER}\n *\n * The documented names of what both glues of {} take from the generator's table (src/glue_between.rs). */\n#ifndef NAMES_{of}\n#define NAMES_{of}\n\n{lists}#endif\n", spec.folder))
}

/// Returns the lines that name the lists `lists` of each API of `within` as one, each API's names.h included first.
fn lists_of(within: &[&str], lists: &[&str]) -> String {
    let mut text: String = within.iter().map(|folder| format!("#include \"{}\"\n", of_the_api(folder, NAMES_FILE))).collect();
    for (list, parameters) in LISTS.iter().filter(|(list, _)| lists.contains(list)) {
        let each: Vec<String> = within.iter().map(|folder| format!("{list}_{}({parameters})", names::crate_name(folder).to_ascii_uppercase())).collect();
        let _ = writeln!(text, "#define {list}({parameters}) {}", each.join(" "));
    }
    text
}

/// Returns the path of the file `name` of the C of the API in `folder`, from that of another.
fn of_the_api(folder: &str, name: &str) -> String {
    format!("../../../../../{folder}/{IMPLEMENTATIONS_FOLDER}/{DIRECT_FOLDER}/{TESTS_FOLDER}/{FOLDER}/{name}")
}

/// Returns `calls.h` of the API at `api`: what stands for each of its methods and exports.
fn calls_of(writer: &Writer<'_, '_>, api: usize) -> Result<String, String> {
    let g = writer.g;
    let spec = g.apis[api];
    let alias = names::crate_name(spec.folder);
    let mut calls = Calls { writer, read: BTreeSet::new(), readers: String::new() };
    let (mut entries, mut tables) = (String::new(), String::new());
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
            let entry = calls.entry(method, &place, &function, &format!("((const {of}Vtbl *)of_the_glue(This))->{}", method.name), true);
            let _ = write!(entries, "static {}", entry.ok_or_else(|| unknown(&place))?);
            let _ = writeln!(tables, "    ENTRY(entries, {}, {function});", method.name);
        }
        tables.push_str("}\n\n");
    }
    let functions = writer.exports_of(api);
    for (at, function) in functions.iter().enumerate() {
        let name = &function.name;
        let entry = calls.entry(function, name, &format!("between_{name}"), &format!("((__typeof__(&{name}))exports_{alias}[{at}])"), false);
        entries.push_str(&entry.ok_or_else(|| unknown(name))?);
    }
    let exports = if functions.is_empty() { String::new() } else { format!("static const void *exports_{alias}[{}];\n\n", functions.len()) };
    let guard = format!("CALLS_{}", alias.to_ascii_uppercase());
    Ok(format!("/* {HEADER}\n *\n * What stands between the glues for each method of {}: every argument and every field by its documented name (src/glue_between.rs). */\n#ifndef {guard}\n#define {guard}\n\n{exports}{}{entries}{tables}#endif\n", spec.folder, calls.readers))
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
    let documented = |folder: &str| folder_of(folder).join(TESTS_FOLDER).join(FOLDER);
    for (name, text) in BY_HAND {
        write(documented(g.apis[0].folder).join(name), text)?;
    }
    for (api, spec) in g.apis.iter().enumerate() {
        write(documented(spec.folder).join(NAMES_FILE), &names_of(writer, api)?)?;
        if spec.top_trait.is_some() {
            write(documented(spec.folder).join(CALLS_FILE), &calls_of(writer, api)?)?;
            let laid_out = writer.laid_out.borrow().get(&api).cloned().unwrap_or_default();
            let of = |is_so: bool, text: &str| if is_so { text.to_string() } else { String::new() };
            let has_a_structure = laid_out.last().is_some_and(|layouts| !layouts.is_empty());
            let own = [of(spec.library.is_some(), UNREAD), of(has_a_structure, DATA_READ), spec.folder.to_string()].into_iter().chain(laid_out);
            write(documented(spec.folder).join(LAID_OUT_FILE), &format!("//! {HEADER}\n//!\n{}", LAID_OUT_MARKS.iter().zip(own).fold(LAID_OUT.to_string(), |text, (mark, with)| text.replace(mark, &with))))?;
        }
    }
    let mut report = String::new();
    for (api, spec) in g.apis.iter().enumerate() {
        let entries = writer.system_entries.borrow().get(&api).cloned().unwrap_or_default();
        let Some(top) = spec.top_trait.filter(|_| !entries.is_empty()) else { continue };
        let alias = names::crate_name(spec.folder);
        let direct = folder_of(spec.folder);
        // C: this API's calls, and those of each API its objects answer or its methods take the objects of; their names, and COM's.
        let within: Vec<&str> = g.apis.iter().filter(|other| other.folder == spec.folder || (other.top_trait.is_some() && spec.depends_on.contains(&other.folder))).map(|other| other.folder).collect();
        let named: Vec<&str> = [g.apis[0].folder].into_iter().chain(within.iter().copied()).collect();
        let calls: String = within.iter().map(|folder| format!("#include \"{}\"\n", of_the_api(folder, CALLS_FILE))).collect();
        let every: Vec<&str> = LISTS.iter().map(|(list, _)| *list).collect();
        let c = format!(
            "/* {HEADER}\n *\n * The C between {}'s two glues (src/glue_between.rs). */\n{}\n#include \"between.h\"\n{calls}#include \"facts.h\"\n#include \"made_up.h\"\n\nvoid between_export(uint32_t at, const void *entry) {{ exports_{alias}[at] = entry; }}\n",
            spec.folder,
            lists_of(&named, &every)
        );
        write(documented(spec.folder).join(C_FILE), &c)?;
        let signatures = format!("/* {HEADER}\n *\n * The types of the functions and the fields of {}, held to the headers' (src/glue_between.rs). */\n{}\n#include \"signatures.h\"\n", spec.folder, lists_of(&named, OF_TYPES));
        write(documented(spec.folder).join(SIGNATURES_FILE), &signatures)?;
        // The test: C's function in place of each export.
        let (mut declared, mut exports, mut fields) = (String::new(), String::new(), Vec::new());
        for (at, (name, field, (parameters, returned))) in entries.iter().enumerate() {
            let parameters: Vec<String> = parameters.iter().map(|(name, ty)| format!("{name}: {ty}")).collect();
            let _ = writeln!(declared, "    #[link_name = \"between_{name}\"]\n    fn between_{field}({}){};", parameters.join(NAME_LIST_SEPARATOR), returning(returned));
            let _ = writeln!(exports, "        between_export({at}, library.{field} as *const core::ffi::c_void);");
            fields.push(format!("{field}: between_{field}"));
        }
        let crate_of = |form: &str| format!("{}_{form}", names::crate_name(&package(spec)));
        let (value, taken) = super::hostile::recorder_value(spec, &crate_of(RECORDER_FOLDER));
        let laid_out = |list: &str| within.iter().map(|folder| format!("{}::{list}", names::crate_name(folder))).collect::<Vec<String>>().join(NAME_LIST_SEPARATOR);
        let modules: String = within.iter().map(|folder| format!("#[path = \"{}\"]\nmod {};\n", of_the_api(folder, LAID_OUT_FILE), names::crate_name(folder))).collect();
        let of_the_set: Vec<String> = named.iter().map(|folder| format!("{:?}", names::crate_name(folder))).collect();
        let own: [String; MARKS.len()] = [
            modules,
            laid_out("ENTRIES"),
            laid_out("LAYOUTS"),
            of_the_set.join(NAME_LIST_SEPARATOR),
            spec.folder.to_string(),
            declared,
            exports,
            fields.join(NAME_LIST_SEPARATOR),
            format!("System{top}"),
            taken,
            value,
            crate_of(DIRECT_FOLDER),
            crate_of(RECORDER_FOLDER),
            crate_of(SUITE_FOLDER),
        ];
        let test = MARKS.iter().zip(&own).fold(TEST.to_string(), |text, (mark, with)| text.replace(mark, with));
        write(documented(spec.folder).join(TEST_FILE), &format!("//! {HEADER}\n//!\n{test}"))?;
        write(direct.join(BUILD_FILE), BUILD)?;
        let path = direct.join(crate::tree::MANIFEST_FILE);
        let manifest = std::fs::read_to_string(&path).map_err(|error| format!("{}: {error}", path.display()))?;
        write(path, &with_the_test(&manifest, spec.folder, &within))?;
        let _ = writeln!(report, "C BETWEEN {}: {} exports, {} interfaces of {}", spec.folder, entries.len(), g.interface_api.iter().filter(|(_, of)| within.contains(&g.apis[**of].folder)).count(), within.join(" "));
    }
    Ok(report)
}

/// Returns the `manifest` of the direct crate in `folder` with the test between the glues, and what that needs.
///
/// It needs a feature, a C compiler, and the direct crate of each API of `within`, whose tables it holds to the header.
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
        (super::hostile::SUITE_CHECKS_PACKAGE.to_string(), "../../../component-object-model/conformance".to_string()),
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
    const ENTRIES: [(&str, &str, &str); 11] = [
        // A structure returned: C returns it by the pointer it is written through.
        ("direct3d-12", "between_ID3D12DescriptorHeap_GetDesc(", r#"static void * STDMETHODCALLTYPE between_ID3D12DescriptorHeap_GetDesc(void *This, void * RetVal) {
    giving("ID3D12DescriptorHeap::GetDesc");
    VALUE("This", note_object(This));
    ROOM("RetVal", RetVal, 1);
    void *answer = ((const ID3D12DescriptorHeapVtbl *)of_the_glue(This))->GetDesc(This, RetVal);
    handing_out("ID3D12DescriptorHeap::GetDesc");
    VALUE("return", note_unsigned(answer == RetVal));
    ONE("RetVal", RetVal, read_D3D12_DESCRIPTOR_HEAP_DESC(&((const D3D12_DESCRIPTOR_HEAP_DESC *)RetVal)[0]));
    return answer;"#),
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
        // One the set leaves out, which the calling glue calls for itself, noted as any other.
        ("direct3d-12", "between_ID3D12Device_GetDescriptorHandleIncrementSize(", r#"static uint32_t STDMETHODCALLTYPE between_ID3D12Device_GetDescriptorHandleIncrementSize(void *This, int32_t DescriptorHeapType) {
    giving("ID3D12Device::GetDescriptorHandleIncrementSize");
    VALUE("This", note_object(This));
    VALUE("DescriptorHeapType", note_signed(DescriptorHeapType));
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
    ROOM("ppTexture2D", ppTexture2D, 1);
    LEAVE(ppTexture2D, 1);
    int32_t answer = ((const ID3D11DeviceVtbl *)of_the_glue(This))->CreateTexture2D(This, pDesc, pInitialData, ppTexture2D);
    handing_out("ID3D11Device::CreateTexture2D");
    VALUE("return", note_signed(answer));
    if (answer < 0) {
        ONE("ppTexture2D", ppTexture2D, note_object(((void *const *)ppTexture2D)[0]));
        return answer;
    }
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
    LEAVE(ppConstantBuffers, NumBuffers);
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
    ROOM("ppResource", ppResource, 1);
    LEAVE(ppResource, 1);
    int32_t answer = ((const ID3D11Device1Vtbl *)of_the_glue(This))->OpenSharedResourceByName(This, lpName, dwDesiredAccess, returnedInterface, ppResource);
    handing_out("ID3D11Device1::OpenSharedResourceByName");
    VALUE("return", note_signed(answer));
    if (answer < 0) {
        ONE("ppResource", ppResource, note_object(((void *const *)ppResource)[0]));
        return answer;
    }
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
    if (answer < 0) {
        return answer;
    }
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
    if (answer < 0) {
        return answer;
    }
    return answer;"#),
        // A function's address, memory of no length told, and a number written.
        ("direct3d-common", "between_ID3DDestructionNotifier_RegisterDestructionCallback(", r#"static int32_t STDMETHODCALLTYPE between_ID3DDestructionNotifier_RegisterDestructionCallback(void *This, void * callbackFn, void * pData, void * pCallbackID) {
    giving("ID3DDestructionNotifier::RegisterDestructionCallback");
    VALUE("This", note_object(This));
    VALUE("callbackFn", note_memory(callbackFn));
    VALUE("pData", note_memory(pData));
    ROOM("pCallbackID", pCallbackID, 1);
    int32_t answer = ((const ID3DDestructionNotifierVtbl *)of_the_glue(This))->RegisterDestructionCallback(This, callbackFn, pData, pCallbackID);
    handing_out("ID3DDestructionNotifier::RegisterDestructionCallback");
    VALUE("return", note_signed(answer));
    if (answer < 0) {
        return answer;
    }
    ONE("pCallbackID", pCallbackID, note_unsigned(((const uint32_t *)pCallbackID)[0]));
    return answer;"#),
        // Texts the call writes, each with the room its length says there is.
        ("direct3d-11", "between_ID3D11ClassInstance_GetInstanceName(", r#"static void STDMETHODCALLTYPE between_ID3D11ClassInstance_GetInstanceName(void *This, void * pInstanceName, void * pBufferLength) {
    giving("ID3D11ClassInstance::GetInstanceName");
    VALUE("This", note_object(This));
    ROOM("pInstanceName", pInstanceName, COUNT_AT(pBufferLength));
    ONE("pBufferLength", pBufferLength, note_unsigned(((const uintptr_t *)pBufferLength)[0]));
    ((const ID3D11ClassInstanceVtbl *)of_the_glue(This))->GetInstanceName(This, pInstanceName, pBufferLength);
    handing_out("ID3D11ClassInstance::GetInstanceName");
    VALUE("pInstanceName", note_text(pInstanceName));
    ONE("pBufferLength", pBufferLength, note_unsigned(((const uintptr_t *)pBufferLength)[0]));"#),
        // An export: the third of the library's, by name.
        ("directx-graphics-infrastructure", "between_CreateDXGIFactory2(", r#"int32_t STDMETHODCALLTYPE between_CreateDXGIFactory2(uint32_t Flags, void * riid, void * ppFactory) {
    giving("CreateDXGIFactory2");
    VALUE("Flags", note_unsigned(Flags));
    ONE("riid", riid, note_id(&((const GUID *)riid)[0]));
    ROOM("ppFactory", ppFactory, 1);
    LEAVE(ppFactory, 1);
    int32_t answer = ((__typeof__(&CreateDXGIFactory2))exports_directx_graphics_infrastructure[2])(Flags, riid, ppFactory);
    handing_out("CreateDXGIFactory2");
    VALUE("return", note_signed(answer));
    if (answer < 0) {
        ONE("ppFactory", ppFactory, note_object(((void *const *)ppFactory)[0]));
        return answer;
    }
    ONE("ppFactory", ppFactory, note_object(((void *const *)ppFactory)[0]));
    ADOPT(ppFactory, 1, riid);
    return answer;"#),
    ];

    /// Each line of a call that notes one parameter in a form no entry of `ENTRIES` has.
    const LINES: [(&str, &str, &str); 11] = [
        // The interface of an object handed out is the parameter's own, whatever other ids the method takes, and the one asked for where it has none.
        ("direct3d-11", "between_ID3D11VideoDevice_CreateCryptoSession(", "ADOPT(ppCryptoSession, 1, &IID_ID3D11CryptoSession);"),
        ("direct3d-11", "between_ID3D11Device1_OpenSharedResource1(", "ADOPT(ppResource, 1, returnedInterface);"),
        // Memory of a size in bytes is bytes, whatever the header says they hold.
        ("directx-graphics-infrastructure", "between_IDXGIOutputDuplication_GetFrameDirtyRects(", "EACH(\"pDirtyRectsBuffer\", pDirtyRectsBuffer, DirtyRectsBufferSize, note_unsigned(((const uint8_t *)pDirtyRectsBuffer)[at]));"),
        ("directx-graphics-infrastructure", "between_IDXGIOutputDuplication_GetFrameDirtyRects(", "ROOM(\"pDirtyRectsBuffer\", pDirtyRectsBuffer, DirtyRectsBufferSize);"),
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
    /// They are a list its own field counts, a text, an array, a structure in it, parts of one integer, and the members of an unnamed union: the one
    /// a field picks, or each, of whose pointers none is followed.
    const STRUCTURES: [(&str, &str, &str); 7] = [
        ("direct3d-11", "read_D3D11_DEPTH_STENCIL_VIEW_DESC(", r#"static void read_D3D11_DEPTH_STENCIL_VIEW_DESC(const D3D11_DEPTH_STENCIL_VIEW_DESC *of) {
    VALUE("Format", note_signed(of->Format));
    VALUE("ViewDimension", note_signed(of->ViewDimension));
    VALUE("Flags", note_unsigned(of->Flags));
    VALUE("Texture1D", read_D3D11_TEX1D_DSV(&of->Texture1D));
    VALUE("Texture1DArray", read_D3D11_TEX1D_ARRAY_DSV(&of->Texture1DArray));
    VALUE("Texture2D", read_D3D11_TEX2D_DSV(&of->Texture2D));
    VALUE("Texture2DArray", read_D3D11_TEX2D_ARRAY_DSV(&of->Texture2DArray));
    VALUE("Texture2DMS", read_D3D11_TEX2DMS_DSV(&of->Texture2DMS));
    VALUE("Texture2DMSArray", read_D3D11_TEX2DMS_ARRAY_DSV(&of->Texture2DMSArray));"#),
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
    if (of->Type == D3D12_RESOURCE_BARRIER_TYPE_TRANSITION) VALUE("Transition", read_D3D12_RESOURCE_TRANSITION_BARRIER(&of->Transition));
    if (of->Type == D3D12_RESOURCE_BARRIER_TYPE_ALIASING) VALUE("Aliasing", read_D3D12_RESOURCE_ALIASING_BARRIER(&of->Aliasing));
    if (of->Type == D3D12_RESOURCE_BARRIER_TYPE_UAV) VALUE("UAV", read_D3D12_RESOURCE_UAV_BARRIER(&of->UAV));"#),
        ("directx-graphics-infrastructure", "read_DXGI_ADAPTER_DESC(", r#"static void read_DXGI_ADAPTER_DESC(const DXGI_ADAPTER_DESC *of) {
    EACH("Description", of->Description, 128, note_unsigned(((const uint16_t *)of->Description)[at]));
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

    /// What Microsoft states of the parameters of each method and export, a line each (the file says from where).
    const STATED: &str = include_str!("../tests/documented-parameters.txt");
    /// The same of COM's own three (<https://learn.microsoft.com/windows/win32/api/unknwn/nn-unknwn-iunknown>).
    const STATED_OF_COM: [&str; 3] = ["IUnknown::QueryInterface: riid in, ppvObject out", "IUnknown::AddRef:", "IUnknown::Release:"];

    /// Returns each function of C's text `c` that notes less than it is given and answers, or is none of `stated`, and each stated that C has not.
    ///
    /// Each argument is noted before the call. The value returned is noted after it, and so is what is written through each pointer the pages say is
    /// written or that is noted before as mere room. A place for an object is told apart from one left as it was, and is noted of a call that failed.
    fn unnoted(c: &str, stated: &[&str]) -> Vec<String> {
        const NOTES: [&str; 4] = ["VALUE(\"", "ONE(\"", "EACH(\"", "ROOM(\""];
        let noted = |text: &str, notes: &[&str], name: &str| notes.iter().any(|note| text.lines().any(|line| line.trim_start().starts_with(&format!("{note}{name}\", "))));
        let mut stated: std::collections::BTreeMap<String, &str> = stated.iter().filter_map(|line| line.rsplit_once(':')).map(|(place, parameters)| (place.replace(PATH_SEPARATOR, "_"), parameters)).collect();
        let mut wrong = Vec::new();
        for definition in c.split("\n}\n").filter_map(|text| Some(&text[text.rfind(" STDMETHODCALLTYPE between_")? + 1..])) {
            let (head, body) = definition.split_once(" {\n").expect("a body");
            let (name, parameters) = head["STDMETHODCALLTYPE between_".len()..].split_once('(').expect("its parameters");
            let returns_nothing = c.contains(&format!("void {head} {{")) && !c.contains(&format!("void * {head} {{"));
            let names = parameters.trim_end_matches(')').split(NAME_LIST_SEPARATOR).filter(|parameter| *parameter != c_types::VOID).filter_map(|parameter| parameter.rsplit([' ', '*']).next());
            let call = body.lines().find(|line| line.contains("of_the_glue(This))->") || line.contains(")exports_")).expect("a call of the glue");
            let (before, after) = body.split_once(call).expect("the call");
            let mut say = |what: &str| wrong.push(format!("{name}: {what}"));
            for parameter in names {
                if !noted(before, &NOTES, parameter) {
                    say(&format!("{parameter} is not noted before the call"));
                }
                let is_mere_room = noted(before, &NOTES[3..], parameter) && !noted(before, &NOTES[..3], parameter);
                let is_written = stated.get(name).is_some_and(|stated| stated.split(NAME_LIST_SEPARATOR).any(|of| of.trim().split(' ').next().is_some_and(|of| of.eq_ignore_ascii_case(parameter)) && of.split(' ').any(|word| word == "out")));
                if (is_mere_room || is_written) && !noted(after, &NOTES[..3], parameter) {
                    say(&format!("{parameter} is not noted after the call"));
                }
                if after.contains(&format!("ADOPT({parameter}, ")) && !before.contains(&format!("LEAVE({parameter}, ")) {
                    say(&format!("{parameter} may be left as it was"));
                }
                let of_a_failure = after.split_once("if (answer < 0) {\n").and_then(|(_, rest)| rest.split_once("return answer;"));
                if after.contains(&format!("ADOPT({parameter}, ")) && of_a_failure.is_some_and(|(of_a_failure, _)| !noted(of_a_failure, &NOTES[..3], parameter)) {
                    say(&format!("{parameter} is not noted of a failure"));
                }
            }
            if !returns_nothing && !noted(after, &NOTES[..1], RESULT) {
                say("what it returns is not noted");
            }
            if stated.remove(name).is_none() {
                say("no page states it");
            }
        }
        wrong.extend(stated.keys().map(|place| format!("{place}: C has no function for it")));
        wrong
    }

    /// Checks that every function of the C between the glues notes everything it is given and everything it answers, and that there is one for each method.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_function_notes_all_it_is_given_and_answers() {
        with_the_calls(|_, calls| {
            let every = ["direct3d-common", "directx-graphics-infrastructure", "direct3d-11", "direct3d-12"].map(calls).concat() + include_str!("../harness/documented/between.h");
            let stated: Vec<&str> = STATED.lines().filter(|line| !line.starts_with('#')).chain(STATED_OF_COM).collect();
            assert_eq!(unnoted(&every, &stated), Vec::<String>::new());
            assert_eq!(stated.len(), 767, "the methods and the exports, and COM's own");
            // The same with one note gone, or one function more or less, is told.
            let less = |note: &str| unnoted(&every.replacen(note, "", 1), &stated);
            assert_eq!(less("    ONE(\"riid\", riid, note_id(riid));\n"), ["IUnknown_QueryInterface: riid is not noted before the call"]);
            assert_eq!(less("    ONE(\"ppvObject\", ppvObject, note_object(*ppvObject));\n"), ["IUnknown_QueryInterface: ppvObject is not noted after the call"]);
            let of_the_factory = function(&every, "between_CreateDXGIFactory2(");
            assert_eq!(unnoted(&every.replacen(of_the_factory, &of_the_factory.replace("    VALUE(\"return\", note_signed(answer));\n", ""), 1), &stated), ["CreateDXGIFactory2: what it returns is not noted"]);
            assert_eq!(unnoted(&every.replacen(of_the_factory, &of_the_factory.replacen("        ONE(\"ppFactory\", ", "        (\"ppFactory\", ", 1), 1), &stated), ["CreateDXGIFactory2: ppFactory is not noted of a failure"]);
            assert_eq!(less("    LEAVE(ppFactory, 1);\n").len(), 1, "of one of the three that make a factory");
            assert_eq!(unnoted(&every, &stated[1..]).len(), 1);
            assert_eq!(unnoted(&every, &[&stated[..], &["Made::Up: Value in"]].concat()), ["Made_Up: C has no function for it"]);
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
            assert!(common.contains("\n#ifndef CALLS_DIRECT3D_COMMON\n#define CALLS_DIRECT3D_COMMON\n") && !common.contains("exports_") && !common.contains("static static"));
            assert!(of_twelve.contains("\nstatic const void *exports_direct3d_12[1];\n") && calls("directx-graphics-infrastructure").contains("\nstatic const void *exports_directx_graphics_infrastructure[6];\n"));
        });
    }

    /// The rows of the lists of each API's documented names, one or more of each form.
    ///
    /// A method is its interface's, by what it returns and its parameters as its page declares them
    /// (<https://learn.microsoft.com/windows/win32/api>), less what is constant of them.
    const ROWS: [(&str, &str, &str); 31] = [
        ("direct3d-11", "INTERFACES", "row(ID3D11Buffer)"),
        ("direct3d-11", "METHODS", "row(ID3D11Device, CreateTexture2D, HRESULT, D3D11_TEXTURE2D_DESC *, D3D11_SUBRESOURCE_DATA *, ID3D11Texture2D **)"),
        ("direct3d-11", "METHODS", "row(ID3D11DeviceContext, VSSetConstantBuffers, void, uint32_t, uint32_t, ID3D11Buffer **)"),
        ("direct3d-11", "METHODS", "row(ID3D11DeviceChild, SetPrivateDataInterface, HRESULT, GUID *, IUnknown *)"),
        ("direct3d-11", "METHODS", "row(ID3D11DeviceContext, ClearRenderTargetView, void, ID3D11RenderTargetView *, float *)"),
        ("direct3d-11", "METHODS", "row(ID3D11Device1, OpenSharedResource1, HRESULT, HANDLE, GUID *, void **)"),
        ("direct3d-11", "METHODS", "row(ID3D11DeviceContext, Flush, void)"),
        ("direct3d-12", "METHODS", "row(ID3D12DescriptorHeap, GetDesc, D3D12_DESCRIPTOR_HEAP_DESC *, D3D12_DESCRIPTOR_HEAP_DESC *)"),
        ("direct3d-12", "METHODS", "row(ID3D12Fence, GetCompletedValue, uint64_t)"),
        ("directx-graphics-infrastructure", "EXPORTS", "row(DXGIDeclareAdapterRemovalSupport, HRESULT, void)"),
        ("directx-graphics-infrastructure", "EXPORTS", "row(CreateDXGIFactory2, HRESULT, DXGI_CREATE_FACTORY_FLAGS, GUID *, void **)"),
        ("component-object-model", "LENGTHS", super::GUID_LENGTH),
        ("direct3d-11", "LENGTHS", "row(\"D3D11_BLEND_DESC::RenderTarget\", D3D11_BLEND_DESC, RenderTarget, D3D11_RENDER_TARGET_BLEND_DESC)"),
        ("direct3d-11", "LENGTHS", "row(\"D3D11_TRACE_REGISTER::_Anonymous_e__Union::Index2D\", D3D11_TRACE_REGISTER, Index2D, uint16_t)"),
        ("direct3d-11", "IDS", "row(IID_ID3D11Buffer)"),
        ("direct3d-11", "IDS", "row(D3D11_DECODER_PROFILE_H264_VLD_NOFGT)"),
        ("component-object-model", "CONSTANTS", "row(E_FAIL)"),
        ("direct3d-11", "CONSTANTS", "row(D3D11_SDK_VERSION)"),
        ("direct3d-11", "CONSTANTS", "row(D3D11_QUERY_OCCLUSION)"),
        ("directx-graphics-infrastructure", "CONSTANTS", "row(DXGI_ERROR_INVALID_CALL)"),
        ("direct3d-11", "STRUCTURES", "size(MADE)"),
        ("direct3d-11", "STRUCTURES", "field(MADE, First)"),
        ("direct3d-11", "STRUCTURES", "field(MADE, Last)"),
        ("direct3d-11", "STRUCTURES", "size(MADE_TOO)"),
        ("component-object-model", "FIELDS", "row(GUID, Data1, uint32_t)"),
        ("direct3d-11", "FIELDS", "row(D3D11_BOX, left, uint32_t)"),
        ("direct3d-11", "FIELDS", "row(D3D11_BLEND_DESC, RenderTarget, D3D11_RENDER_TARGET_BLEND_DESC [8])"),
        ("direct3d-12", "FIELDS", "row(D3D12_RESOURCE_BARRIER, Transition, D3D12_RESOURCE_TRANSITION_BARRIER)"),
        ("direct3d-12", "FIELDS", "row(D3D12_SHADER_RESOURCE_VIEW_DESC, Texture2D, D3D12_TEX2D_SRV)"),
        ("direct3d-12", "FIELDS", "row(D3D12_CLEAR_VALUE, DepthStencil, D3D12_DEPTH_STENCIL_VALUE)"),
        ("direct3d-12", "FIELDS", "row(D3D12_INDIRECT_ARGUMENT_DESC, Constant.Num32BitValuesToSet, uint32_t)"),
    ];

    /// Returns the rows of the list `list` of `names`, whichever line each stands on.
    fn rows(names: &str, list: &str) -> Vec<String> {
        let (_, after) = names.split_once(&format!("#define {list}_")).unwrap_or_else(|| panic!("no {list}"));
        let lines = after.lines().skip(1).take_while(|line| line.ends_with('\\'));
        lines.flat_map(|line| line.trim_end_matches('\\').trim().split_inclusive(')')).map(|row| row.trim().to_string()).filter(|row| !row.is_empty()).collect()
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_name_of_the_table_stands_in_its_list() {
        let out = std::env::temp_dir().join(format!("gac-names-{}", std::process::id()));
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        // (The constants and ids are those the interface crates were written with.)
        super::super::super::generated(&index, crate::api::by_name("direct3d-glue").expect("the set"), &out, |generator| {
            let writer = Writer::new(generator);
            let of = |folder: &str| writer.g.apis.iter().position(|api| api.folder == folder).expect("an API");
            let made = vec![("MADE".to_string(), vec!["First".to_string(), "Last".to_string()]), ("MADE_TOO".to_string(), Vec::new())];
            writer.structures.borrow_mut().insert(of("direct3d-11"), made);
            let names = |folder: &str| names_of(&writer, of(folder)).expect("the names");
            for (folder, list, row) in ROWS {
                assert_eq!(rows(&names(folder), list).iter().filter(|of| *of == row).count(), 1, "{folder} {list} {row}");
            }
            // (COM's own structure is of COM's list alone.)
            assert_eq!(["component-object-model", "direct3d-common", "direct3d-11", "direct3d-12"].map(|folder| names(folder).contains("row(GUID, Data1, uint32_t)")), [true, false, false, false]);
            let of_eleven = names("direct3d-11");
            assert!(of_eleven.starts_with(&format!("/* {HEADER}\n *\n * The documented names of what both glues of direct3d-11 take from")) && of_eleven.contains("\n#ifndef NAMES_DIRECT3D_11\n#define NAMES_DIRECT3D_11\n\n#define INTERFACES_DIRECT3D_11(row) \\\n") && of_eleven.contains("\n#define STRUCTURES_DIRECT3D_11(size, field) \\\n    size(MADE) field(MADE, First) field(MADE, Last) size(MADE_TOO) \\\n\n") && of_eleven.ends_with("\n#endif\n"));
            // Each interface once, in the order of their names; and none of a length only a page says, or of a library left out.
            let interfaces = rows(&of_eleven, "INTERFACES");
            assert!(interfaces.len() == 77 && interfaces.is_sorted());
            assert!(rows(&of_eleven, "LENGTHS").iter().all(|row| !row.contains("ClearRenderTargetView")) && !of_eleven.contains("D3DX11_") && !of_eleven.contains("D3DCSX_"));
            assert_eq!(["INTERFACES", "METHODS", "EXPORTS", "STRUCTURES", "IDS"].map(|list| rows(&names("component-object-model"), list).len()), [0; 5]);
        });
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn as_many_rows_stand_on_a_line_as_fit() {
        let row = |length: usize| "r".repeat(length);
        assert_eq!(in_lines(&[]), "");
        assert_eq!(in_lines(&[row(1), row(2)]), "    r rr \\\n");
        // A line of 149 columns takes no more, and one of 148 takes one more.
        assert_eq!(in_lines(&[row(140), row(5), row(1)]), format!("    {} {} \\\n    r \\\n", row(140), row(5)));
        assert_eq!(in_lines(&[row(140), row(6)]), format!("    {} \\\n    {} \\\n", row(140), row(6)));
    }

    #[test]
    fn the_lists_of_several_apis_are_one() {
        let names = |folder: &str| format!("#include \"../../../../../{folder}/implementation/direct/tests/documented/names.h\"\n");
        assert_eq!(lists_of(&["a-b", "c"], &["METHODS", "STRUCTURES"]), format!("{}{}#define METHODS(row) METHODS_A_B(row) METHODS_C(row)\n#define STRUCTURES(size, field) STRUCTURES_A_B(size, field) STRUCTURES_C(size, field)\n", names("a-b"), names("c")));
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
        with_the_calls(|writer, calls| {
            // Memory written under an id is no object of that id: a pointer to anything is one only where it is said to be.
            let private = calls("direct3d-11");
            assert!(!function(&private, "between_ID3D11DeviceChild_GetPrivateData(").contains("ADOPT("), "{private}");
            let mut calls = Calls { writer, read: BTreeSet::new(), readers: String::new() };
            let named = |namespace: &str, name: &str| Type::named(namespace, name);
            let graphics = "Windows.Win32.Graphics.Dxgi.Common";
            assert_eq!(calls.what(&named("Made", "MADE")), None);
            assert_eq!(calls.what(&named(graphics, "DXGI_SAMPLE_DESC")), Some(What::Structure((graphics.to_string(), "DXGI_SAMPLE_DESC".to_string()))));
            let method = |return_type: Type| Method { name: "Draw".to_string(), return_type, params: vec![param("Count", Type::U32, Vec::new())], library: None, attributes: Vec::new() };
            assert_eq!(calls.entry(&method(named(graphics, "DXGI_SAMPLE_DESC")), "I::Draw", "draw", "callee", true), None);
            assert_eq!(calls.entry(&method(Type::F32), "I::Draw", "draw", "callee", false).as_deref(), Some("float STDMETHODCALLTYPE draw(uint32_t Count) {\n    giving(\"I::Draw\");\n    VALUE(\"Count\", note_unsigned(Count));\n    float answer = callee(Count);\n    handing_out(\"I::Draw\");\n    VALUE(\"return\", note_float(answer));\n    return answer;\n}\n\n"));
            let none = Method { params: Vec::new(), ..method(Type::Void) };
            assert_eq!(calls.entry(&none, "I::Draw", "draw", "callee", false).as_deref(), Some("void STDMETHODCALLTYPE draw(void) {\n    giving(\"I::Draw\");\n    callee();\n    handing_out(\"I::Draw\");\n}\n\n"));
            // Of a union's member no pointer is followed: another member may be what was written.
            let numbers = Type::PtrConst(Box::new(Type::U32), 1);
            let mut read = |in_a_union: bool| {
                let place = Place { value: "of->Name", name: "Name", in_a_union };
                [calls.note(&What::Text("note_text"), place), calls.follow(&numbers, place, None)]
            };
            assert_eq!(read(false), ["note_text(of->Name)", "ONE(\"Name\", of->Name, note_unsigned(((const uint32_t *)of->Name)[0]));\n"].map(|text| Some(text.to_string())));
            assert_eq!(read(true), ["note_memory(of->Name)", "VALUE(\"Name\", note_memory(of->Name));\n"].map(|text| Some(text.to_string())));
            for (kind, noted) in [(RecordKind::Struct, "ONE(\"Name\", of->Name, note_unsigned(((const uint32_t *)of->Name)[0]));\n"), (RecordKind::Union, "VALUE(\"Name\", note_memory(of->Name));\n")] {
                let field = Field { name: "Name".to_string(), ty: numbers.clone(), constant: None, attributes: Vec::new() };
                let record = Record { namespace: String::new(), name: "MADE".to_string(), kind, fields: vec![field], nested: Vec::new(), attributes: Vec::new(), underlying: None, packing: None };
                assert_eq!(calls.fields(&record, "of->", false).as_deref(), Some(noted), "{kind:?}");
            }
            // The parts of an integer are read by what says so of them, whatever else is said of it.
            let parts = Field { name: format!("{PARTS}1"), ty: Type::U32, constant: None, attributes: vec![attribute("Documentation", &[]), attribute(BIT_FIELDS, &[("", Literal::Text("Usage".to_string())), ("", Literal::Integer(3)), ("", Literal::Integer(1))])] };
            let of_parts = Record { namespace: String::new(), name: "MADE".to_string(), kind: RecordKind::Struct, fields: vec![parts], nested: Vec::new(), attributes: Vec::new(), underlying: None, packing: None };
            assert_eq!(calls.fields(&of_parts, "of->", false).as_deref(), Some("VALUE(\"_bitfield1\", note_unsigned(((uint64_t)of->Usage << 3)));\n"));
            // An object is of the interface whose id comes before it, not of one that comes after.
            let id = |name: &str| param(name, Type::PtrConst(Box::new(named(GUID.0, GUID.1)), 1), Vec::new());
            let object = param("ppObject", Type::PtrMut(Box::new(Type::Void), 2), vec![attribute(COM_OUT_POINTER, &[])]);
            let count = param("pCount", numbers.clone(), Vec::new());
            let asked = Method { params: vec![id("first"), id("riid"), count, object.clone(), id("other")], ..method(Type::Void) };
            assert_eq!(calls.interface_handed_out(&asked, &object).as_deref(), Some("riid"));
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
