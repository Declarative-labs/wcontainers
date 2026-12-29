//! Each API's `implementation/direct` crate.
//!
//! The C tables, the serving glue (raw C calls in, any implementation of the traits out) and the calling glue (a raw
//! foreign object wrapped as an implementation), method by method from the metadata, by the same rows of MAPPING.md the
//! traits were written by. A method with a parameter of a form the glue does not carry gets an entry that refuses it
//! (src/glue.rs `refusal`: nothing read, COM's null and zeros written through its out-parameters, E_NOTIMPL or no
//! result answered), never a null entry; its calling form answers the same refusal, never a panic. The report lists
//! each such method with what each glue wrote, from the same record.
//!
//! The glue trusts neither side (SPIKE.md's invariants): every structure is copied once at the size C's layout
//! gives; every implementation call runs under `guarded` and no lock; every out-parameter is written on every path;
//! an object handed out again comes from what the glue recorded when it crossed; each `unsafe` block is one
//! operation with its own mark, its reason naming the metadata fact it rests on.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::fmt::Write as _;

use windows_metadata::Type;

use super::{FOUNDATION, GUID, Generator, Key, ListMember, Module, Typedef, UNKNOWN, alias, enum_integer, key, named, nested_name, newtype_integer, pointee, primitive, unused_name};
use crate::api::{Exception, Shape};
use crate::layout::Layouts;
use crate::metadata::{ARRAY, BYTES_PARAMETER, COM_OUT_POINTER, COUNT_CONSTANT, COUNT_FIELD, COUNT_PARAMETER, MEMORY_SIZE, Method, Param, Record, RecordKind, STATUS_TYPE, attribute_named};
use crate::names::{self, NAME_LIST_SEPARATOR, REFERENCE_SUFFIX, WORD_SEPARATOR};
use crate::rust_types::{self, API_PARAMETER, DEFAULT_VALUE, DEREFERENCE, EMPTY_LIST, GENERIC_OPEN, NONE_TEXT, NULL_POINTER, READ_BYTES, UNIT, WRITTEN_BYTES};

/// The most elements an array parameter may hold before the glue refuses it, so that no count C passes can make it allocate without bound.
///
/// The generated code names COM's bookkeeping crate's constant
/// (templates/component-object-model-direct/implementation.rs), never the number.
const MOST_ELEMENTS: &str = "wcontainers_component_object_model_direct::MOST_ELEMENTS";
/// The written crates' import of the trait whose `new` makes a memory writer of the type a call infers.
const MEMORY_WRITER_IMPORT: &str = "use wcontainers_memory_write_logs::memory_writer::MemoryWriter;";
/// The manifest line of the crate of that trait, for a crate under `implementation/`.
const MEMORY_WRITE_LOGS_DEPENDENCY: &str = "wcontainers-memory-write-logs = { path = \"../../../memory-write-logs\" }";
/// The manifest line of the crate of the memory writer the written implementations' own bytes take, for a crate under `implementation/`.
const ATOMIC_INVARIANT_DEPENDENCY: &str = "wcontainers-memory-write-logs-atomic-invariant = { path = \"../../../memory-write-logs/implementation/atomic-invariant\" }";

/// What the written glue names a value, the bytes that hold it, what is held of it, and a pointer whose type C alone knows.
const VALUE: &str = "value";
const BYTES: &str = "bytes";
const HELD: &str = "held";
const RAW: &str = "Raw";

/// The most bytes a structure's field of bytes (src/api.rs `Exception::BytesField`: a shader, a cached state) may hold before either glue refuses it.
///
/// A limit of its own, as such bytes are not elements, so that no length C passes can make the serving glue allocate
/// without bound. (d3d12.h states no limit; a shader or a cached state past 16 MiB is refused.) Named as
/// `MOST_ELEMENTS` is.
const MOST_BYTES: &str = "wcontainers_component_object_model_direct::MOST_BYTES";

/// `MOST_ELEMENTS` as a number, for the generator's own judgments and the C caller (a test checks the two agree).
const MOST_ELEMENTS_NUMBER: u64 = 1 << 16;

/// `MOST_BYTES` as a number, for the C caller (a test checks the two agree).
const MOST_BYTES_NUMBER: u64 = 1 << 24;

/// Returns the number the limit named `most` (`MOST_ELEMENTS` or `MOST_BYTES`) is.
fn limit_number(most: &str) -> u64 {
    if most == MOST_BYTES { MOST_BYTES_NUMBER } else { MOST_ELEMENTS_NUMBER }
}

/// Returns the limit on what an `Indirect` field points at: `MOST_BYTES` for bytes, `MOST_ELEMENTS` for elements.
fn most_of(what: &Pointed) -> &'static str {
    if matches!(what, Pointed::Bytes) { MOST_BYTES } else { MOST_ELEMENTS }
}

/// Returns the glue's limit on the count at `count` of a glued entry's parts, in both glues.
///
/// `MOST_BYTES` when every array it counts is of bytes (a shader, private data: bytes, not elements, as a structure's
/// field of bytes), `MOST_ELEMENTS` for any other array; none when it counts no array, or counts only arrays in whose
/// count the header's range (an exception line, which the serving glue judges first) already bounds under
/// `MOST_ELEMENTS`.
fn count_limit(glued: &Glued, count: usize) -> Option<&'static str> {
    let counted: Vec<(bool, bool)> = glued
        .parts
        .iter()
        .filter_map(|(_, part)| match part {
            Part::ValuesIn { count: c, size, .. } if *c == count => Some((true, *size == 1)),
            Part::ObjectsIn { count: c, .. } if *c == count => Some((true, false)),
            Part::ValuesOut { count: c, .. } | Part::ObjectsOut { count: c, .. } if *c == count => Some((false, false)),
            _ => None,
        })
        .collect();
    let ranged = glued.ranges.iter().any(|(c, most, ..)| *c == count && u64::from(*most) <= MOST_ELEMENTS_NUMBER);
    if counted.is_empty() || (ranged && counted.iter().all(|(input, _)| *input)) {
        return None;
    }
    Some(if counted.iter().all(|(_, bytes)| *bytes) { MOST_BYTES } else { MOST_ELEMENTS })
}

/// Where a rendering is: a direct crate, which names every API by its alias, never as `crate`.
const NOWHERE: usize = usize::MAX;

/// Returns the offset of element `index` of an array at `at`, each element of the mirror type `element`.
fn element_at(at: &str, element: &str) -> String {
    format!("{at} + index * size_of::<{element}>()")
}

/// Returns the end of a record whose mirror is `mirror`, at `at`.
fn end_of(at: &str, mirror: &str) -> String {
    format!("{at} + size_of::<{mirror}>()")
}

/// Returns the name of a record's `#[repr(C)]` mirror, from its codec's identifier.
fn mirror_name(ident: &str) -> String {
    let mut name: String = ident.split(WORD_SEPARATOR).filter(|part| !part.is_empty()).map(|part| {
        let mut chars = part.chars();
        chars.next().map_or_else(String::new, |first| first.to_ascii_uppercase().to_string() + chars.as_str())
    }).collect();
    name.push_str("Layout");
    name
}

/// How a type of Rust's is laid out as C lays it out.
const AS_C: &str = "C";

/// Returns the identifier of the byte form of the record `record_key`, which no other record's is.
fn codec_ident(record_key: &Key) -> String {
    format!("{}_{}", snake(&record_key.0.replace('.', "_")), snake(&record_key.1)).to_ascii_lowercase()
}

/// Returns the type `mirror` that lays the record `record` out as C does, with its `fields`.
fn mirror_text(record: &str, repr: &str, keyword: &str, mirror: &str, fields: &str) -> String {
    format!("/// `{record}` as C lays it out: its offsets and size are this type's.\n#[derive(Clone, Copy)]\n#[repr({repr})]\npub(crate) {keyword} {mirror} {{\n{fields}}}\n\n")
}

fn snake(name: &str) -> String {
    names::snake_case(name)
}

fn upper(name: &str) -> String {
    names::snake_case(name).to_ascii_uppercase()
}

fn direct_alias(api_folder: &str) -> String {
    format!("{}_direct", names::crate_name(api_folder))
}

/// The start of the name of a member the header leaves unnamed: its own members are those of what it is in.
pub(super) const UNNAMED: &str = "Anonymous";
/// The start of the name the metadata gives an integer whose parts alone the header names.
const PARTS: &str = "_bitfield";

/// The `#[repr(C)]` mirror of a record, by the names C reads its fields by.
pub(super) struct Mirror {
    /// The record's documented name, or the one the metadata gives a record that is `is_nested` in another.
    record: String,
    is_nested: bool,
    /// The mirror's own name in data.rs.
    name: String,
    fields: Vec<MirrorField>,
}

/// A field of a mirror: its documented name, its name in data.rs, and what C reads by those.
struct MirrorField {
    documented: String,
    name: String,
    holds: Holds,
}

enum Holds {
    Itself,
    /// The fields of the mirror of this name, each as one of what the field is in.
    Unnamed(String),
    /// The members of a union kept as bytes, each at its start.
    Members(Vec<String>),
}

/// A structure by its documented name, with those of its fields that have a place of their own.
pub(super) type Structure = (String, Vec<String>);

/// Returns each field C reads in `mirror` by a name of its own, with the path of it that `offset_of!` takes, which starts with `within`.
fn fields_by_name(mirrors: &[Mirror], mirror: &Mirror, within: &str) -> Vec<(String, String)> {
    let of_field = |field: &MirrorField| {
        let path = format!("{within}{}", field.name);
        match &field.holds {
            Holds::Unnamed(of) => mirrors.iter().filter(|mirror| mirror.name == *of).flat_map(|mirror| fields_by_name(mirrors, mirror, &format!("{path}."))).collect(),
            Holds::Members(members) => members.iter().map(|member| (member.clone(), path.clone())).collect(),
            Holds::Itself if field.documented.starts_with(PARTS) => Vec::new(),
            Holds::Itself => vec![(field.documented.clone(), path)],
        }
    };
    mirror.fields.iter().flat_map(of_field).collect()
}

/// Returns the rows of how each structure of the crate whose data.rs is `data` is laid out, and those structures: each of `mirrors` that `data` holds.
fn layouts_of(mirrors: &[Mirror], data: &str) -> (String, Vec<Structure>) {
    let (mut text, mut structures) = (String::new(), Vec::new());
    for mirror in mirrors.iter().filter(|mirror| !mirror.is_nested && data.contains(&format!(" {} {{", mirror.name))) {
        let (names, paths): (Vec<String>, Vec<String>) = fields_by_name(mirrors, mirror, "").into_iter().unzip();
        let places: String = names.iter().zip(paths).map(|(name, path)| format!(" {name} at {path},")).collect();
        let _ = writeln!(text, "    {} of {} {{{places} }}", mirror.name, mirror.record);
        structures.push((mirror.record.clone(), names));
    }
    (text, structures)
}

/// A record's byte form: its size and the name of its functions.
#[derive(Clone)]
struct Coded {
    size: u64,
    /// The `#[repr(C)]` mirror of the record in data.rs, whose `size_of` and `offset_of!` the byte form is written with.
    mirror: String,
    ident: String,
    path: String,
    /// The record's own text fields (`PSTR`): each one's name, offset (as the mirror gives it, and a number), and
    /// whether it may be null.
    ///
    /// A record with one is carried only in an array in (src/api.rs `Exception::TextOrNull`): the calling glue passes
    /// each text's address (null for none), and the serving glue copies each text once (none for a null one that may
    /// be).
    texts: Vec<(String, String, u64, bool)>,
    /// Each field's name in the record's Rust form, in order.
    fields: Vec<String>,
    /// The record's GPU addresses (the line of src/api.rs, `AddressOf`).
    ///
    /// Each field's name, what the system reads from it, the field whose zero leaves it unused, its offset, and whether
    /// the size field it reads (`Need::Field`) is already a UINT64. A record holding any is generic over its addresses:
    /// it crosses as `<u64>`, and each glue maps its addresses to or from the trait's `GpuAddress`.
    addresses: Vec<(String, crate::api::Need, Option<String>, u64, bool)>,
    /// The fields, at any depth of the structures it holds by value, that point at memory of their own or are an object (`Indirect`).
    ///
    /// A structure holding any crosses only as a structure passed in, each such field followed by the serving glue and
    /// pointed at a copy of the calling glue's own.
    indirect: Vec<Indirect>,
    /// For a structure whose union's member a field picks (src/api.rs `Selected`).
    ///
    /// Its decoder answers none for a value that picks no member, each object of the member left none;
    /// `objects_of_<ident>` gives a value's objects with their offsets in C's bytes, and `fill_<ident>` sets them.
    selected: Option<Selected>,
}

/// A union whose member a field of its structure picks (src/api.rs `Selected`), as C lays it out.
#[derive(Clone)]
struct Selected {
    /// The kind of every object its members hold.
    kind: usize,
    /// The picking field's offset in the structure.
    at: u64,
    /// Each value that picks a member, with the offsets of that member's objects in the structure.
    members: Vec<(i32, Vec<u64>)>,
}

/// How an argument of a call of the conformance suite's limit drive is at a glue's limit.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Limited {
    /// An array: the one element the suite passes, `at` times.
    Array,
    /// A count of arrays out: `at`.
    Count,
    /// A structure whose field at this Rust path (`vs.shader_bytecode`) points at elements: the elements the suite puts there, repeated to `at`.
    Field(String),
    /// An argument the drive sets to this expression.
    ///
    /// The start of a count a header's range bounds with its start (zero, so that the count alone reaches the range's
    /// end).
    Value(String),
}

/// A field of a structure passed in that points at memory of its own, or is an object, at any depth of the structures it holds by value.
#[derive(Clone)]
struct Indirect {
    /// The field's path in the Rust form, from the outermost structure (`vs.shader_bytecode`).
    rust: String,
    /// The C field's path as the header names it (`VS.pShaderBytecode`), for the reasons.
    label: String,
    /// The pointer's offset in the outermost structure's bytes: an expression of the mirrors, and its number.
    at: String,
    at_number: u64,
    /// The count's or length's offset (expression and number), C type and name; none for an object.
    count: Option<(String, u64, &'static str, String)>,
    what: Pointed,
}

/// What an `Indirect` field points at.
#[derive(Clone)]
enum Pointed {
    /// Bytes of the length another field states (src/api.rs `Exception::BytesField`).
    Bytes,
    /// Values of a primitive (its Rust type, and its size), as many as the count field says.
    Values { rust: &'static str, size: u64 },
    /// Structures C lays out, each with its texts, as many as the count field says.
    Records { coded: Box<Coded> },
    /// An object of a kind of the set, or null.
    Object { kind: usize },
}

/// One parameter of a method, as the glue passes it.
#[derive(Clone)]
enum Part {
    /// By value: the C type, the Rust type, and how one becomes the other.
    Value { c: String, rust: String, form: ValueForm },
    StructIn { optional: bool, coded: Coded },
    ObjectIn { optional: bool, kinds: Vec<usize>, enum_path: Option<String> },
    /// An array of values and the index of its count; `as_option` when the trait takes it as an `Option` (bytes `_opt_`).
    ValuesIn { count: usize, element: Box<Part>, size: u64, optional: bool, as_option: bool },
    /// An array of objects, each may be null, and the index of its count.
    ///
    /// Of one kind, or (with `enum_path`, the trait's `<Interface>Ref`) of any of several kinds that derive the
    /// interface.
    ObjectsIn { count: usize, kinds: Vec<usize>, enum_path: Option<String>, optional: bool },
    /// A count another parameter names, dropped from the trait: C's type of it as Rust names it, `c`.
    Count { c: String },
    ObjectOut { kinds: Vec<usize>, made: bool },
    ValueOut { size: u64, element: Box<Part> },
    StructOut { coded: Coded },
    /// `void*` written by the callee, with the index of its byte count; the trait passes `&impl VolatileBytes`.
    BytesOut { count: usize, optional: bool },
    /// Initial data (an exception line): one record, or one per subresource, of the description at index `desc`.
    ///
    /// Each record's bytes field is read-only, of the length the shape's rule gives. `mirror` lays the record out by the names of `fields`: those bytes,
    /// and the two pitches.
    InitialData { desc: usize, shape: Shape, per_subresource: bool, mirror: String, path: String, fields: [String; 3] },
    /// Memory lent until a later call (an exception line).
    ///
    /// Map's record out, with the indices of the resource and the subresource, and the names of the record's three
    /// fields.
    LentOut { coded: Coded, resource: usize, subresource: usize, fields: [String; 3] },
    /// Memory lent until a later call (the Mapped line): the `void**` the system writes the memory's address through, with the index of the subresource.
    ///
    /// The trait returns the top trait's `Mapped`.
    MappedOut { subresource: usize },
    /// An `IUnknown*` in: one of the API's kinds, or any other COM object.
    UnknownIn { optional: bool },
    /// The interface id a bound object is asked for (an exception line).
    Riid,
    /// A bound object out (an exception line), of the top trait's associated type `name`.
    BoundOut { name: String },
    /// `void**` out of the interface the GUID at index `riid` names: the API's `UnknownObject`, one reference.
    InterfaceOut { riid: usize },
    /// A fixed array in (`CountConst`): `length` elements of `size` bytes each.
    FixedIn { element: Box<Part>, length: u64, size: u64, optional: bool },
    /// A fixed array out (`CountConst`): `length` elements of `size` bytes each.
    FixedOut { element: Box<Part>, length: u64, size: u64 },
    /// An array of values the callee writes, and the index of its count.
    ///
    /// Passed by value (kept in the trait), or by pointer (in, the room C gave; out, how many were written).
    ValuesOut { count: usize, element: Box<Part>, size: u64, by_pointer: bool },
    /// An array of objects the callee writes, each one reference handed over or null, and the index of its count, passed by value.
    ObjectsOut { count: usize, kind: usize },
    /// A count passed by pointer that an array out names: the room in, the number written out.
    CountByPointer,
    /// A text in (`PSTR` or `PWSTR` by value, `In`): units ending at the first zero unit, copied once by the serving glue; the trait's `&CStr` or `&[u16]`.
    TextIn { wide: bool, optional: bool },
    /// Bytes uploaded into a subresource (an exception line).
    ///
    /// The indices of the resource, the subresource, the box and the two pitches their length follows from; the trait's
    /// `&[u8]`.
    Upload { resource: usize, subresource: usize, region: usize, row_pitch: usize, depth_pitch: usize },
    /// A descriptor (the descriptor line of src/api.rs): C's handle by value (the address, a `u64`), or by pointer to one (`optional`: null for none).
    ///
    /// Of a heap of type `heap_type`, or with `gpu` a GPU descriptor handle, of a shader-visible heap of any type. The
    /// trait's `Descriptor { heap, index }`.
    Descriptor { heap_type: i32, by_pointer: bool, optional: bool, gpu: bool },
    /// A list of descriptors (the descriptor line).
    ///
    /// The indices of its count and of its range flag, at most `most` (the path of the API's constant), of a heap of
    /// type `heap_type`. The trait's `&[Descriptor]`.
    Descriptors { count: usize, range: usize, heap_type: i32, most: String },
    /// A list of descriptors' range flag (a BOOL): whether the list is that many from the one given; dropped from the trait.
    RangeFlag,
    /// A GPU address by value (the GPU address line of src/api.rs).
    ///
    /// C's `u64`, the trait's `GpuAddress { resource, offset }`, from which the system reads what `need` says.
    Address { need: crate::api::Need },
}

/// What an entry that refuses its method writes through one of its parameters.
#[derive(Clone, PartialEq)]
pub(super) enum Writes {
    /// Nothing: an input, an array or bytes out (no count of them is trusted), or a parameter in and out.
    Nothing,
    /// A null pointer: COM's rule for an out-pointer on failure.
    Null,
    /// Zero bytes of this size: a value out, which holds nothing.
    Zeros(u64),
}

impl Writes {
    /// Returns the bytes written, as the generated text names them; none for `Nothing`.
    pub(super) fn bytes(&self) -> Option<String> {
        match self {
            Writes::Nothing => None,
            Writes::Null => Some("[u8::MIN; size_of::<usize>()]".to_string()),
            Writes::Zeros(size) => Some(format!("[u8::MIN; {size}]")),
        }
    }

    /// Returns the bytes written, for C.
    pub(super) fn c_size(&self) -> Option<String> {
        match self {
            Writes::Nothing => None,
            Writes::Null => Some("sizeof(void *)".to_string()),
            Writes::Zeros(size) => Some(size.to_string()),
        }
    }
}

/// The entry of a method no form of the glue carries.
///
/// Its C types by calling convention only, what it writes through each parameter (out-pointers nulled, values out
/// zeroed, nothing read), and the refusal it answers.
#[derive(Clone)]
pub(super) struct Refusal {
    /// Each parameter after `this`: its name in the metadata, its C type, and what the entry writes through it.
    pub(super) params: Vec<(String, String, Writes)>,
    /// C's return type.
    pub(super) returned: String,
    /// The Rust expression the entry answers (empty for no result).
    pub(super) answer: String,
    /// The answer as the report states it.
    pub(super) stated: String,
}

/// What an outcome starts with where the glue calls the other side.
pub(super) const GLUED: &str = "glued";

/// What each glue does with one method, recorded when its text is written.
///
/// The report is printed from this, so that the report and the glue cannot disagree.
#[derive(Clone, Default)]
pub(super) struct Outcome {
    /// Why no form of the glue carries it, if none does.
    pub(super) reason: Option<String>,
    /// What the serving glue's table entry does.
    pub(super) serving: BTreeSet<String>,
    /// What the calling glue's method does.
    pub(super) calling: BTreeSet<String>,
}

#[derive(Clone, Copy, PartialEq)]
enum ValueForm {
    Same,
    Bool,
    Newtype,
    /// A GUID by value: C passes guiddef.h's structure (`GuidAbi`).
    Guid,
}

/// The type the glue passes a GUID by value as.
const GUID_ABI: &str = "component_object_model_direct::GuidAbi";

/// What the glue writes for one method.
///
/// A count with a range: the count's index, the most, the start's index, the keep value, and the indices the keep value
/// leaves unread.
type CountRange = (usize, u32, Option<usize>, Option<u32>, Vec<usize>);

struct Glued {
    parts: Vec<(String, Part)>,
    /// Counts with a range (an exception line): the count's index, the most, the start's index, the keep value, and the indices the keep value leaves unread.
    ranges: Vec<CountRange>,
    status: bool,
    /// A value the method returns, not a status.
    returned: Option<Part>,
    /// The status of success that means not yet ready, nothing written (a not-yet exception line).
    not_yet: Option<i32>,
    /// A structure returned by value.
    ///
    /// In the C form of a COM method (d3d12.h's `RetVal`) the caller passes a pointer to it after `this`, which the
    /// method fills and returns; it is the first part, a structure out.
    returns_pointer: bool,
}

pub(super) struct Writer<'g, 'a> {
    g: &'g Generator<'a>,
    layouts: Layouts<'g>,
    coded: RefCell<BTreeMap<String, Option<Coded>>>,
    codecs: RefCell<String>,
    pub(super) glued: RefCell<Vec<String>>,
    pub(super) not_glued: RefCell<Vec<String>>,
    /// What each glue wrote for each method, by its place (`Interface::Method`, or an export's name).
    pub(super) outcomes: RefCell<BTreeMap<String, Outcome>>,
    /// What the generator could not write without a panic or a null entry: each fails the generator.
    pub(super) failures: RefCell<Vec<String>>,
    /// The APIs whose hostile crates count their asks, once worked out (src/glue_c_caller.rs `asked_apis`).
    pub(super) asked: RefCell<Option<std::collections::BTreeSet<usize>>>,
    /// The API whose direct crate is being written: its own items are named without a crate path.
    current: std::cell::Cell<usize>,
    /// Whether the recorder being written is the hostile one (src/glue_hostile.rs).
    hostile: std::cell::Cell<bool>,
    /// The kind whose methods the recorder being written answers (none for the exports), which the log of arguments names.
    recorded_kind: std::cell::Cell<Option<usize>>,
    /// For the recorder and the hostile implementation: a value of each structure they can make, by its path (a decoder of zero bytes, or `Default`).
    struct_values: RefCell<BTreeMap<String, String>>,
    /// For the recorder's known answers: the set's structures and enumerations, read from the interface crates.
    shapes: RefCell<hostile::Shapes>,
    /// While the conformance suite writes one call: what it names and lists so far (none while any other writer writes a call).
    passed: RefCell<Option<hostile::Passed>>,
    /// The lists of the call written now, each longer than the one before it.
    lists: RefCell<hostile::Lists>,
    /// The objects the conformance suite being written needs of each field of its `Objects`.
    wanted: RefCell<BTreeMap<String, hostile::Wanted>>,
    /// While the conformance suite writes a call of its limit drive: the limit, an expression of a `usize`.
    suite_most: RefCell<String>,
    /// The mirrors written so far for the crate being written.
    pub(super) mirrors: RefCell<Vec<Mirror>>,
    /// The rows of where each entry of each API's tables lies, and of how each of its structures is laid out (src/glue_between.rs `LAID_OUT`).
    laid_out: RefCell<BTreeMap<usize, [String; 2]>>,
    /// The structures each API's direct crate has a mirror of, by their documented names, each with those of its fields.
    pub(super) structures: RefCell<BTreeMap<usize, Vec<Structure>>>,
    /// Each API's exports as its serving glue writes them: the documented name, the field of `Library`, and what it takes and returns.
    system_entries: RefCell<BTreeMap<usize, Vec<write::LibraryEntry>>>,
    /// Each union codec of the crate being written and its test that every member alone is written: (ident, test).
    pub(super) union_tests: RefCell<Vec<(String, String)>>,
    /// The structures whose offsets of fields pointing at memory (`POINTED_`) the crate being written holds.
    pointed_written: RefCell<BTreeSet<String>>,
    /// While the conformance suite writes a call of its limit drive: the arguments at a glue's limit, by name, each with how it is at the limit.
    suite_limit: RefCell<Vec<(String, Limited)>>,
    /// While the conformance suite writes a call of its null-element drive: every element of an array of objects that may each be none is none.
    suite_none: std::cell::Cell<bool>,
    /// While a call that makes the objects the drives hold is written: its arguments are those src/api.rs `MAKER_ARGUMENTS` gives.
    making: std::cell::Cell<bool>,
    /// Every random choice the arguments of the methods of the hostile crate being written have, by the method's place (`CHOICES`).
    listed_choices: RefCell<Vec<(String, choices::Choice)>>,
    /// While the conformance suite is written.
    ///
    /// Each method it compares no answer of, with the kind it is called on (none for an export), in the order met
    /// (src/glue_hostile.rs `compared`).
    pub(super) not_compared: RefCell<Vec<(String, Option<usize>)>>,
    /// While the conformance suite writes the calls of a kind: that kind (none for the exports).
    suite_kind: std::cell::Cell<Option<usize>>,
    /// The kinds the conformance suite last written has a maker of (`made(` by a method that hands one out).
    pub(super) suite_made: RefCell<BTreeSet<usize>>,
    /// Each method's answer as the body being written answers it (src/glue_record.rs `Answer`).
    recorded_answers: RefCell<BTreeMap<String, record::Answer>>,
    /// Each method's answer as the recorders' bodies answer it, kept from `recorded_answers` once a recorder is written.
    ///
    /// Every recorder answers a method alike, whichever API's recorder writes it (an object of one API's recorder answers
    /// another API's methods).
    recorders_answers: RefCell<BTreeMap<String, record::Answer>>,
}

impl<'g, 'a> Writer<'g, 'a> {
    pub(super) fn new(g: &'g Generator<'a>) -> Writer<'g, 'a> {
        Writer {
            g,
            layouts: Layouts { read: &g.read },
            coded: RefCell::new(BTreeMap::new()),
            codecs: RefCell::new(String::new()),
            glued: RefCell::new(Vec::new()),
            not_glued: RefCell::new(Vec::new()),
            outcomes: RefCell::new(BTreeMap::new()),
            failures: RefCell::new(Vec::new()),
            asked: RefCell::new(None),
            current: std::cell::Cell::new(NOWHERE),
            hostile: std::cell::Cell::new(false),
            recorded_kind: std::cell::Cell::new(None),
            struct_values: RefCell::new(BTreeMap::new()),
            shapes: RefCell::new(hostile::Shapes::default()),
            passed: RefCell::new(None),
            lists: RefCell::default(),
            wanted: RefCell::default(),
            suite_most: RefCell::default(),
            mirrors: RefCell::default(),
            laid_out: RefCell::default(),
            structures: RefCell::default(),
            system_entries: RefCell::default(),
            union_tests: RefCell::new(Vec::new()),
            pointed_written: RefCell::new(BTreeSet::new()),
            suite_limit: RefCell::new(Vec::new()),
            suite_none: std::cell::Cell::new(false),
            making: std::cell::Cell::new(false),
            listed_choices: RefCell::new(Vec::new()),
            not_compared: RefCell::new(Vec::new()),
            suite_kind: std::cell::Cell::new(None),
            suite_made: RefCell::new(BTreeSet::new()),
            recorded_answers: RefCell::new(BTreeMap::new()),
            recorders_answers: RefCell::new(BTreeMap::new()),
        }
    }

    fn top(&self, api: usize) -> String {
        self.g.outside_top_path(api)
    }

    /// Returns the constant in its API's `names` module holding a method's text (`Interface::Method`) or an export's.
    ///
    /// A text the set holds no constant of is a failure of the generator (src/emit.rs `text_path`).
    pub(super) fn text_constant(&self, text: &str) -> String {
        self.g.text_path(text).unwrap_or_else(|| {
            self.failures.borrow_mut().push(format!("NO NAMED TEXT {text}"));
            format!("{text:?}")
        })
    }

    /// Returns the constant in the `names` module of the API of alias `api` holding the text of its kind `name`.
    ///
    /// A kind's text is `alias::Kind`.
    pub(super) fn kind_constant(api: &str, name: &str) -> String {
        format!("{api}::names::{}", crate::names::kind_name(name))
    }

    fn kind_type(&self, kind: usize, api_type: &str) -> String {
        let k = &self.g.kinds[kind];
        format!("<{api_type} as {}>::{}", self.top(k.api), k.name)
    }

    fn system_type(&self, kind: usize, from: usize) -> String {
        let k = &self.g.kinds[kind];
        if k.api == from { format!("System{}", k.name) } else { format!("{}::System{}", direct_alias(self.g.apis[k.api].folder), k.name) }
    }

    fn interfaces_fn(&self, kind: usize, from: usize) -> String {
        let k = &self.g.kinds[kind];
        let name = format!("{}_interfaces", snake(&k.name));
        if k.api == from { name } else { format!("{}::{name}", direct_alias(self.g.apis[k.api].folder)) }
    }


    fn iid(&self, interface_key: &Key) -> String {
        let api = self.g.interface_api[interface_key];
        let spec = self.g.apis[api];
        let prefix = spec.interface_prefixes.iter().find(|p| interface_key.1.starts_with(**p)).copied().unwrap_or("");
        format!("{}::constants::{}", alias(spec), names::interface_id_name(prefix, &interface_key.1[prefix.len()..]))
    }

    // ---- Records as bytes.

    fn record_path(&self, record_key: &Key) -> String {
        let owner = self.g.record_owner(record_key);
        self.g.outside_data_path(owner, Module::Structures, &self.g.record_name(record_key))
    }

    /// Writes the mirror of a structure the glues read and write a field at a time, once, and returns its name; none where a field has no mirror.
    ///
    /// A pointer in it is its address.
    fn mirror_alone(&self, record_key: &Key) -> Option<String> {
        let record = self.g.read.records.get(record_key)?;
        let mirror = mirror_name(&codec_ident(record_key));
        if self.mirrors.borrow().iter().any(|written| written.name == mirror) {
            return Some(mirror);
        }
        let (mut text, mut fields) = (String::new(), Vec::new());
        for field in &record.fields {
            let name = names::value_name(&field.name);
            let ty = if pointee(&field.ty).is_some() { rust_types::USIZE.to_string() } else { self.mirror_type(&field.ty, record, &record.name)? };
            let _ = writeln!(text, "    pub(crate) {name}: {ty},");
            fields.push(MirrorField { documented: field.name.clone(), name, holds: Holds::Itself });
        }
        self.codecs.borrow_mut().push_str(&mirror_text(&record.name, AS_C, crate::cheader::STRUCT, &mirror, &text));
        self.mirrors.borrow_mut().push(Mirror { record: record.name.clone(), is_nested: false, name: mirror.clone(), fields });
        Some(mirror)
    }

    fn codec_of(&self, record_key: &Key) -> Option<Coded> {
        let record = self.g.read.records.get(record_key)?;
        let path = self.record_path(record_key);
        let ident = codec_ident(record_key);
        let owner_name = self.g.record_name(record_key);
        self.codec(record, &path, &ident, &owner_name)
    }

    fn codec(&self, record: &Record, path: &str, ident: &str, rust_name: &str) -> Option<Coded> {
        if let Some(done) = self.coded.borrow().get(ident) {
            return done.clone();
        }
        self.coded.borrow_mut().insert(ident.to_string(), None);
        let places = self.layouts.field_places(record)?;
        let (size, _) = self.layouts.of_record(record)?;
        let mirror = mirror_name(ident);
        let mut mirror_fields = String::new();
        let mut mirror_names: Vec<String> = Vec::new();
        // A union's members, each with the bytes of the union it covers and its writing, in declaration order.
        let mut union_members: Vec<(String, BTreeSet<u64>, String)> = Vec::new();
        let mut decode = String::new();
        let mut encode = String::new();
        let union = record.kind == RecordKind::Union;
        let mut texts: Vec<(String, String, u64, bool)> = Vec::new();
        let mut decode_with = String::new();
        // A lent record crosses with its memory's address: `Record<usize>`.
        let lent_field = match self.g.lent_record(&record.name) {
            Some(Exception::Lent { field, .. }) => Some(*field),
            _ => None,
        };
        // Every field's name in the mirror, first: a count may come after the field it counts.
        let all_names: Vec<String> = record.fields.iter().map(|field| names::value_name(&field.name)).collect();
        let mut rust_fields: Vec<String> = Vec::new();
        let mut indirect: Vec<Indirect> = Vec::new();
        // A union whose member a field picks (src/api.rs `Selected`): the picking field's offset, then each member's decoding,
        // encoding and objects' offsets, by value; the kind of their objects.
        let selected = self.g.selected(&record.name);
        let mut selector_at: Option<(String, u64)> = None;
        let mut selected_kind: Option<usize> = None;
        let mut selected_members: Vec<(i32, Vec<u64>)> = Vec::new();
        let mut select_decode = String::new();
        let mut select_encode = String::new();
        let mut select_fill = String::new();
        let mut select_of = String::new();
        let mut union_rust = String::new();
        for (field_index, field) in record.fields.iter().enumerate() {
            let name = all_names[field_index].clone();
            mirror_names.push(name.clone());
            let at = format!("offset_of!({mirror}, {name})");
            // (`field_places` gives each field its place.)
            let (field_at, _) = places.get(field_index).copied().unwrap_or_default();
            if let Some((selector, union_name, members)) = &selected {
                if field.name == *selector {
                    let field_mirror = self.mirror_type(&field.ty, record, rust_name)?;
                    let _ = writeln!(mirror_fields, "    pub(crate) {name}: {field_mirror},");
                    selector_at = Some((at.clone(), field_at));
                    continue;
                }
                if field.name == *union_name {
                    let Type::Name(type_name) = &field.ty else { return None };
                    let nested = record.nested.iter().find(|nested| nested.name == type_name.name)?;
                    // The union as bytes of its size and alignment: no member is read but the one picked.
                    let (union_size, align) = self.layouts.of_record(nested)?;
                    // (C aligns a union at 1, 2, 4 or 8 bytes: words of that many bytes.)
                    let word = format!("u{}", align * 8);
                    let words = union_size / align;
                    let _ = writeln!(mirror_fields, "    pub(crate) {name}: [{word}; {words}],");
                    let picking = selector_at.clone()?.0;
                    let owner = self.g.record_owner(&key(&record.namespace, &record.name));
                    let enum_path = self.g.outside_data_path(owner, Module::Structures, &nested_name(rust_name, &nested.name));
                    for (value, member) in members {
                        let member_field = nested.fields.iter().find(|f| f.name == *member)?;
                        let coded = self.field_coded(&member_field.ty)?;
                        let variant = names::pascal_case_of_upper_snake(member);
                        let end = end_of(&at, &coded.mirror);
                        let mut fills = Vec::new();
                        let mut offsets = Vec::new();
                        let mut objects = Vec::new();
                        for item in &coded.indirect {
                            // (Only objects, all of one kind: a member pointing at memory is no form carried.)
                            let Pointed::Object { kind } = item.what else { return None };
                            if selected_kind.is_some_and(|known| known != kind) {
                                return None;
                            }
                            selected_kind = Some(kind);
                            fills.push(format!("member.{} = objects.next().flatten();", item.rust));
                            offsets.push(field_at + item.at_number);
                            objects.push(format!("({at} + {}, member.{})", item.at, item.rust));
                        }
                        selected_members.push((*value, offsets));
                        let _ = writeln!(select_decode, "            {value} => {enum_path}::{variant}(decode_{}(&bytes[{at}..{end}])),", coded.ident);
                        let _ = writeln!(select_encode, "        {enum_path}::{variant}(member) => {{\n            put_i32(bytes, {picking}, {value});\n            encode_{}(member, &mut bytes[{at}..{end}]);\n        }}", coded.ident);
                        let _ = writeln!(select_fill, "        {enum_path}::{variant}(member) => {{\n            {}\n        }}", fills.join("\n            "));
                        let _ = writeln!(select_of, "        {enum_path}::{variant}(member) => vec![{}],", objects.join(NAME_LIST_SEPARATOR));
                    }
                    selected_kind?;
                    union_rust = name.clone();
                    rust_fields.push(name.clone());
                    let _ = writeln!(decode, "        {name}: match get_i32(bytes, {picking}) {{\n{select_decode}            _ => return None,\n        }},");
                    let _ = writeln!(encode, "    match &value.{name} {{\n{select_encode}    }}");
                    continue;
                }
            }
            // A count or length the `Vec` it sizes holds as its length: in the mirror only; each glue reads or writes it
            // with the field it counts (`Indirect`).
            if self.g.dropped_field(record, &field.name) {
                let field_mirror = self.mirror_type(&field.ty, record, rust_name)?;
                let _ = writeln!(mirror_fields, "    pub(crate) {name}: {field_mirror},");
                continue;
            }
            rust_fields.push(name.clone());
            // A text field (`PSTR`) of a structure: its address crosses; the text itself is the array-in path's.
            if !union
                && let Some(text_key) = named(&field.ty)
                && self.g.read.records.get(&text_key).is_some_and(|r| r.kind == RecordKind::Typedef)
                && matches!(self.g.typedef_form(&text_key), Typedef::String)
            {
                let or_null = self.g.text_or_null(&record.name, &field.name);
                let _ = writeln!(mirror_fields, "    pub(crate) {name}: usize,");
                if or_null {
                    let _ = writeln!(decode, "        {name}: None,");
                    let _ = writeln!(decode_with, "        {name}: texts.next().flatten(),");
                    let _ = writeln!(encode, "    put_usize(bytes, {at}, value.{name}.as_ref().map_or(usize::MIN, |text| text.as_ptr().expose_provenance()));");
                } else {
                    let _ = writeln!(decode, "        {name}: std::ffi::CString::default(),");
                    let _ = writeln!(decode_with, "        {name}: texts.next().flatten().unwrap_or_default(),");
                    let _ = writeln!(encode, "    put_usize(bytes, {at}, value.{name}.as_ptr().expose_provenance());");
                }
                texts.push((name.clone(), at.clone(), places.get(field_index).map_or(0, |place| place.0), or_null));
                continue;
            }
            if lent_field == Some(field.name.as_str()) {
                let _ = writeln!(mirror_fields, "    pub(crate) {name}: usize,");
                let _ = writeln!(decode, "        {name}: get_usize(bytes, {at}),");
                let _ = writeln!(decode_with, "        {name}: get_usize(bytes, {at}),");
                let _ = writeln!(encode, "    put_usize(bytes, {at}, value.{name});");
                continue;
            }
            // A field pointing at memory of its own, or an object: its address crosses, empty or none in the byte forms; the
            // glues follow it (`Indirect`).
            if let Some((what, count)) = self.pointed(record, field).ok()? {
                if union {
                    return None;
                }
                let count = match count {
                    Some(count_name) => {
                        let index = record.fields.iter().position(|f| f.name == count_name)?;
                        let c = primitive(&record.fields[index].ty).filter(|p| is_count_integer(p))?;
                        Some((format!("offset_of!({mirror}, {})", all_names[index]), places.get(index)?.0, c, count_name))
                    }
                    None => None,
                };
                let empty = if matches!(what, Pointed::Object { .. }) { NONE_TEXT } else { EMPTY_LIST };
                let _ = writeln!(mirror_fields, "    pub(crate) {name}: usize,");
                let _ = writeln!(decode, "        {name}: {empty},");
                let _ = writeln!(decode_with, "        {name}: {empty},");
                indirect.push(Indirect { rust: name.clone(), label: field.name.clone(), at: at.clone(), at_number: field_at, count, what });
                continue;
            }
            // A structure held by value: the fields it points at, as this structure's, from its offset.
            if let Some(inner) = self.field_coded(&field.ty)
                && !inner.indirect.is_empty()
            {
                if union {
                    return None;
                }
                for item in &inner.indirect {
                    indirect.push(Indirect {
                        rust: format!("{name}.{}", item.rust),
                        label: format!("{}.{}", field.name, item.label),
                        at: format!("{at} + {}", item.at),
                        at_number: field_at + item.at_number,
                        count: item.count.as_ref().map(|(expression, number, c, label)| (format!("{at} + {expression}"), field_at + number, *c, format!("{}.{label}", field.name))),
                        what: item.what.clone(),
                    });
                }
            }
            // (An array of structures that point at memory is no form the glues carry.)
            if let Type::ArrayFixed(element, _) = &field.ty
                && self.field_coded(element).is_some_and(|inner| !inner.indirect.is_empty())
            {
                return None;
            }
            let field_mirror = self.mirror_type(&field.ty, record, rust_name)?;
            let _ = writeln!(mirror_fields, "    pub(crate) {name}: {field_mirror},");
            // (A value with no writing has no reading either: one carrier for both.)
            let (read, statement) = self.read_value(&field.ty, record, rust_name, &at).zip(self.write_value(&field.ty, record, rust_name, &at, &format!("value.{name}")))?;
            let _ = writeln!(decode, "        {name}: {read},");
            let _ = writeln!(decode_with, "        {name}: {read},");
            if union {
                let writing = format!("    if bytes[..size_of::<{mirror}>()] == [u8::MIN; size_of::<{mirror}>()] {{\n        {statement}\n    }}\n");
                union_members.push((name.clone(), self.layouts.covered(&field.ty, record)?, writing));
            } else {
                let _ = writeln!(encode, "    {statement}");
            }
        }
        if union {
            // A union is written as the first of its members that is not all zeros, those covering the most bytes first and, of
            // those covering as many, the one declared first: exact for a value read from C (every member holds the same bytes)
            // and for one built with the other members zeroed.
            // One no member of which covers every byte another covers would lose bytes read from C: it is not carried.
            let every: BTreeSet<u64> = union_members.iter().flat_map(|(_, covered, _)| covered.iter().copied()).collect();
            union_members.sort_by_key(|(_, covered, _)| std::cmp::Reverse(covered.len()));
            if union_members.first().is_some_and(|(_, covered, _)| *covered != every) {
                return None;
            }
            encode = union_members.iter().map(|(_, _, writing)| writing.as_str()).collect();
            // Each member alone (the others zero) is the one written, and every member as read from C is read back the same:
            // of bytes of 1 to 126, and of one byte alone at each place, where the member's other bytes are all zero.
            let mut test = format!("/// `{}`: each member alone, the others zero, is the member written, whichever of its bytes is not zero; of two, the one\n/// that covers the more bytes, or the one declared first.\n#[cfg(test)]\n#[test]\nfn {ident}_writes_each_member_alone() {{\n    const SIZE: usize = size_of::<{mirror}>();\n    let written = |value| {{\n        let mut bytes = [u8::MIN; SIZE];\n        encode_{ident}(&value, &mut bytes);\n        decode_{ident}(&bytes)\n    }};\n    let pattern: [u8; SIZE] = core::array::from_fn(|at| u8::try_from(at % 126 + 1).unwrap_or(1));\n    let one_byte = |place| core::array::from_fn(|at| u8::from(at == place));\n", record.name);
            // A union of one member has no other to zero.
            let others = if mirror_names.len() > 1 {
                let _ = writeln!(test, "    let zero = decode_{ident}(&[u8::MIN; SIZE]);");
                ", ..zero"
            } else {
                ""
            };
            let _ = writeln!(test, "    for bytes in core::iter::once(pattern).chain((0..SIZE).map(one_byte)) {{\n        let full = decode_{ident}(&bytes);");
            for member in &mirror_names {
                let _ = writeln!(test, "        assert_eq!(written({path} {{ {member}: full.{member}{others} }}).{member}, full.{member}, \"{} member {member} alone, of {{bytes:?}}\");", record.name);
            }
            let _ = writeln!(test, "        assert_eq!(written(full), full, \"{} every member, of {{bytes:?}}\");\n    }}", record.name);
            // Of two members, each not all zeros and holding other bytes, the one written: stated of each two declared, from
            // what each covers.
            let rest = if mirror_names.len() > 2 { ", ..zero" } else { "" };
            if mirror_names.len() > 1 {
                let _ = writeln!(test, "    let full = decode_{ident}(&pattern);\n    let ones = decode_{ident}(&[u8::MAX; SIZE]);");
            }
            let covers = |member: &String| union_members.iter().find(|(name, ..)| name == member).map_or(0, |(_, covered, _)| covered.len());
            for (at, first) in mirror_names.iter().enumerate() {
                for second in &mirror_names[at + 1..] {
                    let (kept, lost) = if covers(first) >= covers(second) { (first, second) } else { (second, first) };
                    let _ = writeln!(test, "    assert_eq!(written({path} {{ {kept}: full.{kept}, {lost}: ones.{lost}{rest} }}).{kept}, full.{kept}, \"{} {kept} before {lost}\");", record.name);
                }
            }
            test.push_str("}\n");
            self.union_tests.borrow_mut().push((ident.to_string(), test));
        }
        let mut text = String::new();
        // The mirror: the record's fields in C's types and order, laid out by Rust's `repr(C)` with the record's packing. The C between
        // the glues holds it to the header's own structure (src/glue_between.rs `LAID_OUT`).
        let repr = record.packing.map_or_else(|| AS_C.to_string(), |pack| format!("{AS_C}, packed({pack})"));
        let keyword = if union { crate::cheader::UNION } else { crate::cheader::STRUCT };
        text.push_str(&mirror_text(&record.name, &repr, keyword, &mirror, &mirror_fields));
        let mut fields = Vec::new();
        for (field, name) in record.fields.iter().zip(&mirror_names) {
            let holds = match &selected {
                Some((_, union_name, members)) if field.name == *union_name => Holds::Members(members.iter().map(|(_, member)| (*member).to_string()).collect()),
                _ if field.name.starts_with(UNNAMED) => Holds::Unnamed(self.mirror_type(&field.ty, record, rust_name)?),
                _ => Holds::Itself,
            };
            fields.push(MirrorField { documented: field.name.clone(), name: name.clone(), holds });
        }
        self.mirrors.borrow_mut().push(Mirror { record: record.name.clone(), is_nested: record.namespace.is_empty(), name: mirror.clone(), fields });
        let wide = |need: crate::api::Need| matches!(need, crate::api::Need::Field(size) if record.fields.iter().any(|field| field.name == size && field.ty == Type::U64));
        let addresses: Vec<(String, crate::api::Need, Option<String>, u64, bool)> = record
            .fields
            .iter()
            .zip(&mirror_names)
            .zip(&places)
            .filter_map(|((field, name), place)| self.g.address_of(&record.name, &field.name).map(|(need, unused_when)| (name.clone(), need, unused_when.map(names::value_name), place.0, wide(need))))
            .collect();
        let path = if lent_field.is_some() {
            format!("{path}<usize>")
        } else if !addresses.is_empty() {
            // Its GPU addresses as C lays them out.
            format!("{path}<u64>")
        } else {
            path.to_string()
        };
        let path = path.as_str();
        // A structure holding an object is generic over the top trait of the object's API.
        let generic = indirect.iter().find_map(|item| match item.what {
            Pointed::Object { kind } => Some(self.g.outside_top_path(self.g.kinds[kind].api)),
            _ => None,
        });
        let generic = generic.or_else(|| selected_kind.map(|kind| self.g.outside_top_path(self.g.kinds[kind].api)));
        // (Its objects are borrowed for the structure's lifetime, `'a`: none decoded, so any.)
        let (bound, typed, expression, encode_bound, encode_typed) = match &generic {
            Some(top) => (format!("<'a, A: {top}>"), format!("{path}<'a, A>"), path.to_string(), format!("<A: {top}>"), format!("{path}<'_, A>")),
            None => (String::new(), path.to_string(), path.replace(GENERIC_OPEN, "::<"), String::new(), path.to_string()),
        };
        // (One line of doc comment: src/glue_write.rs `without_unused_codecs` and the hostile crate's codecs read it.)
        let followed = if indirect.is_empty() { "" } else { "; each field pointing at memory of its own, or an object, read as empty (the serving glue follows it)" };
        if selected_kind.is_none() {
            let _ = writeln!(text, "/// Reads `{}` from the {size} bytes C lays it out in{followed}.", record.name);
        }
        // (A structure every field of which the glues follow reads none of its bytes here.)
        let unread = if decode.contains("bytes") { "" } else { "    let _ = bytes;\n" };
        if let (Some(kind), Some((selector, ..))) = (selected_kind, &selected) {
            // The member its field picks, each object of it none, or none for a value that picks no member; then its objects,
            // and their filling.
            let kind_type = self.kind_type(kind, API_PARAMETER);
            let _ = writeln!(text, "/// Reads `{}` from the {size} bytes C lays it out in, the member its `{selector}` picks with each object of it none; none for a `{selector}` that picks no member.", record.name);
            let _ = writeln!(text, "pub fn decode_{ident}{bound}(bytes: &[u8]) -> Option<{typed}> {{\n    Some({expression} {{\n{decode}    }})\n}}\n");
            let _ = writeln!(text, "/// The objects of `value`'s member, each with its offset in the bytes C lays `{}` out in.\npub fn objects_of_{ident}<'a, A: {}>(value: &{path}<'a, A>) -> Vec<(usize, Option<&'a {kind_type}>)> {{\n    match &value.{union_rust} {{\n{select_of}    }}\n}}\n", record.name, generic.clone().unwrap_or_default());
            let _ = writeln!(text, "/// Sets each object of `value`'s member to the next of `objects`, in the order `objects_of_{ident}` gives them.\npub fn fill_{ident}<'a, A: {}>(value: &mut {path}<'a, A>, objects: &mut impl Iterator<Item = Option<&'a {kind_type}>>) {{\n    match &mut value.{union_rust} {{\n{select_fill}    }}\n}}\n", generic.clone().unwrap_or_default());
        } else {
            let _ = writeln!(text, "pub fn decode_{ident}{bound}(bytes: &[u8]) -> {typed} {{\n{unread}    {expression} {{\n{decode}    }}\n}}\n");
        }
        if !texts.is_empty() {
            let offsets: Vec<&str> = texts.iter().map(|(_, at, _, _)| at.as_str()).collect();
            let _ = writeln!(text, "/// The offsets of `{}`'s texts, in the order of its fields.\npub(crate) const TEXTS_{}: [usize; {}] = [{}];\n", record.name, ident.to_ascii_uppercase(), texts.len(), offsets.join(NAME_LIST_SEPARATOR));
            let _ = writeln!(text, "/// Reads `{}` from the {size} bytes C lays it out in, its texts the ones given, in the order of its fields{}.", record.name, if texts.iter().any(|text| text.3) { " (none for a null one that may be)" } else { "" });
            let _ = writeln!(text, "pub fn decode_{ident}_with(bytes: &[u8], texts: Vec<Option<std::ffi::CString>>) -> {path} {{\n    let mut texts = texts.into_iter();\n    {expression} {{\n{decode_with}    }}\n}}\n");
        }
        let left = if indirect.is_empty() { "" } else { "; each field pointing at memory of its own, or an object, and its count left zero (the calling glue writes them)" };
        let _ = writeln!(text, "/// Writes `{}` as the {size} bytes C lays it out in{left}.", record.name);
        let unwritten = if encode.trim().is_empty() { "    let _ = value;\n" } else { "" };
        // Every byte of the layout is written: zeros first, so that no byte a field does not cover (padding, a union's
        // rest, a field the calling glue fills) holds what the buffer held before.
        let _ = writeln!(text, "pub fn encode_{ident}{encode_bound}(value: &{encode_typed}, bytes: &mut [u8]) {{\n{unwritten}    bytes[..size_of::<{mirror}>()].fill(u8::MIN);\n{encode}}}\n");
        // The same value written over a buffer of zeros and one of ones gives the same bytes (src/glue_write.rs
        // `write_direct` keeps it only for a record whose codec takes no generic: none with a selected member).
        let test = format!("/// `{}`: every byte of its layout is written, whatever the buffer held.\n#[cfg(test)]\n#[test]\nfn {ident}_writes_every_byte_of_its_layout() {{\n    let value = decode_{ident}(&[u8::MAX; size_of::<{mirror}>()]);\n    let mut over_zeros = [u8::MIN; size_of::<{mirror}>()];\n    let mut over_ones = [u8::MAX; size_of::<{mirror}>()];\n    encode_{ident}(&value, &mut over_zeros);\n    encode_{ident}(&value, &mut over_ones);\n    assert_eq!(over_zeros, over_ones);\n}}\n", record.name);
        self.union_tests.borrow_mut().push((ident.to_string(), test));
        self.codecs.borrow_mut().push_str(&text);
        let coded = Coded { size, mirror, ident: ident.to_string(), path: path.to_string(), texts, fields: rust_fields, addresses, indirect, selected: selected_kind.zip(selector_at.as_ref()).map(|(kind, (_, at))| Selected { kind, at: *at, members: selected_members }) };
        self.coded.borrow_mut().insert(ident.to_string(), Some(coded.clone()));
        Some(coded)
    }

    /// Writes, once per crate, where a structure's fields that point at memory of their own or are objects lie.
    ///
    /// `POINTED_<IDENT>`, which both glues read and write those fields at, holds each offset with its count's (zero for
    /// an object), in the order of `indirect`.
    fn pointed_constant(&self, coded: &Coded) {
        if self.pointed_written.borrow_mut().insert(coded.ident.clone()) {
            let offsets: Vec<String> = coded.indirect.iter().map(|item| format!("({}, {})", item.at, item.count.as_ref().map_or("0".to_string(), |(at, ..)| at.clone()))).collect();
            let labels: Vec<&str> = coded.indirect.iter().map(|item| item.label.as_str()).collect();
            let _ = writeln!(self.codecs.borrow_mut(), "/// The offsets in `{}` of {}, each with its count's or length's (zero for an object).\npub(crate) const POINTED_{}: [(usize, usize); {}] = [{}];\n", coded.mirror, labels.join(NAME_LIST_SEPARATOR), coded.ident.to_ascii_uppercase(), offsets.len(), offsets.join(NAME_LIST_SEPARATOR));
        }
    }

    /// Returns what a field of `record` points at, when it points at memory of its own or is an object (an `Indirect`): an object of one kind of the set.
    ///
    /// Bytes of the length an exception line names (src/api.rs `Exception::BytesField`); or an array of primitives or
    /// of structures C lays out, its count the field its `NativeArrayInfo` names, which counts it alone.
    ///
    /// With the name of the count or length field. An error for a pointer of any other form (the record is then no form
    /// the glues carry); none for a field that is neither.
    fn pointed(&self, record: &Record, field: &crate::metadata::Field) -> Result<Option<(Pointed, Option<String>)>, ()> {
        let Some((inner, depth, _)) = pointee(&field.ty) else {
            let Some(interface_key) = named(&field.ty).filter(|k| self.g.interface_api.contains_key(k)) else { return Ok(None) };
            // (An object of one kind: a field of several kinds, which the set has none of, is no form carried.)
            return match self.g.kinds_deriving(&interface_key).as_slice() {
                [kind] => Ok(Some((Pointed::Object { kind: *kind }, None))),
                _ => Err(()),
            };
        };
        if depth != 1 {
            return Err(());
        }
        if *inner == Type::Void {
            return self.g.bytes_field(&record.name, &field.name).map(|length| Some((Pointed::Bytes, Some(length.to_string())))).ok_or(());
        }
        let count = attribute_named(&field.attributes, ARRAY).and_then(|array| super::text_argument(array, COUNT_FIELD)).ok_or(())?;
        if !self.g.dropped_field(record, &count) {
            return Err(());
        }
        if let Some(rust) = primitive(inner).filter(|p| *p != rust_types::BOOL) {
            let (size, _) = primitive_or_record_size(&self.layouts, inner).ok_or(())?;
            return Ok(Some((Pointed::Values { rust, size }, Some(count))));
        }
        let element_key = named(inner).ok_or(())?;
        let element = self.g.read.records.get(&element_key).ok_or(())?;
        if element.kind != RecordKind::Struct {
            return Err(());
        }
        // (An element holding a union or a GPU address writes no glue that compiles: its byte forms differ from the Rust form.)
        let coded = self.codec_of(&element_key).ok_or(())?;
        if !coded.indirect.is_empty() {
            return Err(());
        }
        Ok(Some((Pointed::Records { coded: Box::new(coded) }, Some(count))))
    }

    /// Returns the byte form of a named structure a field holds by value (`ty`); none for any other type (a nested record of the set points at no memory).
    fn field_coded(&self, ty: &Type) -> Option<Coded> {
        let named_key = named(ty)?;
        let record = self.g.read.records.get(&named_key)?;
        if !matches!(record.kind, RecordKind::Struct | RecordKind::Union) {
            return None;
        }
        self.codec_of(&named_key)
    }

    /// Returns the byte form of the record nested in `outer` (whose Rust name is `outer_name`) named `name`, named after `outer`.
    ///
    /// None where `outer` nests no such record or the glues carry no form of it.
    fn nested_codec(&self, outer: &Record, outer_name: &str, name: &str) -> Option<Coded> {
        let nested = outer.nested.iter().find(|nested| nested.name == name)?;
        let owner = self.g.record_owner(&key(&outer.namespace, &outer.name));
        let rust = nested_name(outer_name, &nested.name);
        let path = self.g.outside_data_path(owner, Module::Structures, &rust);
        let ident = format!("{}_{}", snake(&outer.namespace.replace('.', "_")), snake(&rust)).to_ascii_lowercase();
        self.codec(nested, &path, &ident, &rust)
    }

    /// Returns the type a field of `ty` has in a record's `#[repr(C)]` mirror: C's primitive, the mirror of a record, an array of those.
    ///
    /// None where the byte forms have no reading either.
    fn mirror_type(&self, ty: &Type, outer: &Record, outer_name: &str) -> Option<String> {
        if let Some(p) = primitive(ty) {
            return (p != rust_types::BOOL).then(|| p.to_string());
        }
        match ty {
            Type::ArrayFixed(inner, length) => Some(format!("[{}; {length}]", self.mirror_type(inner, outer, outer_name)?)),
            Type::Name(name) if name.namespace.is_empty() => {
                Some(self.nested_codec(outer, outer_name, &name.name)?.mirror)
            }
            Type::Name(_) => {
                let named_key = named(ty)?;
                if named_key == key(GUID.0, GUID.1) {
                    return Some("GuidLayout".to_string());
                }
                let record = self.g.read.records.get(&named_key)?;
                match record.kind {
                    RecordKind::Enum => Some(enum_integer(record).to_string()),
                    RecordKind::Typedef => match self.g.typedef_form(&named_key) {
                        Typedef::Bool | Typedef::Status => Some(rust_types::I32.to_string()),
                        Typedef::Newtype => Some(newtype_integer(record).to_string()),
                        _ => None,
                    },
                    RecordKind::Struct | RecordKind::Union => Some(self.codec_of(&named_key)?.mirror),
                    RecordKind::Delegate => None,
                }
            }
            _ => None,
        }
    }

    /// Returns the expression reading a value of `ty` at byte offset `at` of `bytes`.
    fn read_value(&self, ty: &Type, outer: &Record, outer_name: &str, at: &str) -> Option<String> {
        if let Some(p) = primitive(ty) {
            if p == rust_types::BOOL {
                return None;
            }
            return Some(format!("get_{p}(bytes, {at})"));
        }
        match ty {
            Type::ArrayFixed(inner, _) => {
                let element_type = self.mirror_type(inner, outer, outer_name)?;
                let element = self.read_value(inner, outer, outer_name, &element_at(at, &element_type))?;
                Some(format!("core::array::from_fn(|index| {element})"))
            }
            Type::Name(name) if name.namespace.is_empty() => {
                let coded = self.nested_codec(outer, outer_name, &name.name)?;
                if !coded.texts.is_empty() {
                    return None;
                }
                Some(format!("decode_{}(&bytes[{at}..{}])", coded.ident, end_of(at, &coded.mirror)))
            }
            Type::Name(_) => {
                let named_key = named(ty)?;
                if named_key == key(GUID.0, GUID.1) {
                    return Some(format!("get_guid(bytes, {at})"));
                }
                let record = self.g.read.records.get(&named_key)?;
                match record.kind {
                    RecordKind::Enum => {
                        let underlying = enum_integer(record);
                        let path = self.g.outside_data_path(self.g.record_owner(&named_key), Module::Enumerations, &self.g.record_name(&named_key));
                        Some(format!("{path}(get_{underlying}(bytes, {at}))"))
                    }
                    RecordKind::Typedef => match self.g.typedef_form(&named_key) {
                        Typedef::Bool => Some(format!("get_i32(bytes, {at}) != 0")),
                        Typedef::Status => Some(format!("{}(get_i32(bytes, {at}))", self.g.outside_status_path())),
                        Typedef::Newtype => {
                            let inner = newtype_integer(record);
                            Some(format!("{}(get_{inner}(bytes, {at}))", self.record_path(&named_key)))
                        }
                        _ => None,
                    },
                    RecordKind::Struct | RecordKind::Union => {
                        let coded = self.codec_of(&named_key)?;
                        if !coded.texts.is_empty() {
                            return None;
                        }
                        Some(format!("decode_{}(&bytes[{at}..{}])", coded.ident, end_of(at, &coded.mirror)))
                    }
                    RecordKind::Delegate => None,
                }
            }
            _ => None,
        }
    }

    /// Returns the statement writing `value` of `ty` at byte offset `at` of `bytes`.
    fn write_value(&self, ty: &Type, outer: &Record, outer_name: &str, at: &str, value: &str) -> Option<String> {
        if let Some(p) = primitive(ty) {
            return Some(format!("put_{p}(bytes, {at}, {value});"));
        }
        match ty {
            Type::ArrayFixed(inner, _) => {
                let element_type = self.mirror_type(inner, outer, outer_name)?;
                let element = self.write_value(inner, outer, outer_name, &element_at(at, &element_type), "*item")?;
                Some(format!("for (index, item) in {value}.iter().enumerate() {{ {element} }}"))
            }
            Type::Name(name) if name.namespace.is_empty() => {
                let coded = self.nested_codec(outer, outer_name, &name.name)?;
                // An array's element is already a reference: `*item` is passed as `item`, not reborrowed.
                let reference = value.strip_prefix(DEREFERENCE).map_or_else(|| format!("&{value}"), str::to_string);
                Some(format!("encode_{}({reference}, &mut bytes[{at}..{}]);", coded.ident, end_of(at, &coded.mirror)))
            }
            Type::Name(_) => {
                let named_key = named(ty)?;
                if named_key == key(GUID.0, GUID.1) {
                    return Some(format!("put_guid(bytes, {at}, {});", value.strip_prefix(DEREFERENCE).map_or_else(|| format!("&{value}"), str::to_string)));
                }
                let record = self.g.read.records.get(&named_key)?;
                match record.kind {
                    // A newtype's one field (an array's element, `*item`, is a reference: its field read through it).
                    RecordKind::Enum => {
                        let underlying = enum_integer(record);
                        Some(format!("put_{underlying}(bytes, {at}, {}.0);", value.trim_start_matches(DEREFERENCE)))
                    }
                    RecordKind::Typedef => match self.g.typedef_form(&named_key) {
                        Typedef::Bool => Some(format!("put_i32(bytes, {at}, i32::from({value}));")),
                        Typedef::Status => Some(format!("put_i32(bytes, {at}, {}.0);", value.trim_start_matches(DEREFERENCE))),
                        Typedef::Newtype => {
                            let inner = newtype_integer(record);
                            Some(format!("put_{inner}(bytes, {at}, {}.0);", value.trim_start_matches(DEREFERENCE)))
                        }
                        _ => None,
                    },
                    RecordKind::Struct | RecordKind::Union => {
                        let coded = self.codec_of(&named_key)?;
                        // An array's element is already a reference: `*item` is passed as `item`, not reborrowed.
                        let reference = value.strip_prefix(DEREFERENCE).map_or_else(|| format!("&{value}"), str::to_string);
                        Some(format!("encode_{}({reference}, &mut bytes[{at}..{}]);", coded.ident, end_of(at, &coded.mirror)))
                    }
                    RecordKind::Delegate => None,
                }
            }
            _ => None,
        }
    }

    // ---- Parameters.

    fn is_object(&self, k: &Key) -> bool {
        self.g.interface_api.contains_key(k) || *k == key(UNKNOWN.0, UNKNOWN.1)
    }

    /// Returns the part of a count of `ty` passed by value, in C's type of it; an error for one of no value form.
    fn count_part(&self, ty: &Type) -> Result<Part, String> {
        match self.value_part(ty) {
            Ok(Part::Value { c, .. }) => Ok(Part::Count { c }),
            _ => Err("a count of no value form".to_string()),
        }
    }

    /// Returns a value passed by value: C's type, Rust's type and how one becomes the other.
    fn value_part(&self, ty: &Type) -> Result<Part, String> {
        if let Some(p) = primitive(ty) {
            if p == rust_types::BOOL {
                return Err("a C99 bool".to_string());
            }
            return Ok(Part::Value { c: p.to_string(), rust: p.to_string(), form: ValueForm::Same });
        }
        let named_key = named(ty).ok_or_else(|| format!("{ty:?}"))?;
        let record = self.g.read.records.get(&named_key).ok_or_else(|| format!("{} not read", named_key.1))?;
        match record.kind {
            RecordKind::Enum => {
                let underlying = enum_integer(record);
                let path = self.g.outside_data_path(self.g.record_owner(&named_key), Module::Enumerations, &self.g.record_name(&named_key));
                Ok(Part::Value { c: underlying.to_string(), rust: path, form: ValueForm::Newtype })
            }
            RecordKind::Typedef => match self.g.typedef_form(&named_key) {
                Typedef::Bool => Ok(Part::Value { c: rust_types::I32.to_string(), rust: rust_types::BOOL.to_string(), form: ValueForm::Bool }),
                Typedef::Newtype => {
                    let inner = newtype_integer(record);
                    Ok(Part::Value { c: inner.to_string(), rust: self.record_path(&named_key), form: ValueForm::Newtype })
                }
                _ => Err(format!("a {} by value", named_key.1)),
            },
            _ => Err(format!("a {} by value", named_key.1)),
        }
    }

    /// Returns a heap type of the descriptor line as the glue writes it.
    ///
    /// Its enumeration's constant's value (`...RTV.0`), or the number where no constant has it.
    fn heap_type_value(&self, heap_type: i32) -> String {
        self.g.heap_type_constant(heap_type).map_or(heap_type.to_string(), |constant| format!("{constant}.0"))
    }

    /// Returns the kinds an interface pointer may be, and the path of its `Ref` enum when there are several.
    ///
    /// An error for an interface no kind of the set is (one left out to another API), which the trait does not carry
    /// either.
    fn object_kinds(&self, interface_key: &Key) -> Result<(Vec<usize>, Option<String>), String> {
        let kinds = self.g.kinds_deriving(interface_key);
        if kinds.is_empty() || !self.g.interface_api.contains_key(interface_key) {
            return Err(format!("no object kind of the set is an {}", interface_key.1));
        }
        let single = kinds.len() == 1 && self.g.kind_of.get(interface_key) == kinds.first();
        let enum_path = (!single).then(|| self.g.outside_enum_path(interface_key, REFERENCE_SUFFIX));
        Ok((kinds, enum_path))
    }

    /// Returns whether a record holds only integers (no float, at any depth).
    ///
    /// Passed by value as one integer of its size by both x64 calling conventions when it is 1, 2, 4 or 8 bytes.
    fn integer_record(&self, record: &Record) -> bool {
        record.fields.iter().all(|field| match primitive(&field.ty) {
            Some(p) => !p.starts_with('f'),
            None => match &field.ty {
                Type::ArrayFixed(inner, _) => primitive(inner).is_some_and(|p| !p.starts_with('f')),
                Type::Name(name) if name.namespace.is_empty() => record.nested.iter().find(|nested| nested.name == name.name).is_some_and(|nested| self.integer_record(nested)),
                _ => named(&field.ty).and_then(|k| self.g.read.records.get(&k)).is_some_and(|inner| match inner.kind {
                    RecordKind::Enum => true,
                    RecordKind::Typedef => !matches!(self.g.typedef_form(&key(&inner.namespace, &inner.name)), Typedef::String | Typedef::WideString),
                    RecordKind::Struct | RecordKind::Union => self.integer_record(inner),
                    RecordKind::Delegate => false,
                }),
            },
        })
    }

    /// Returns the C type a value passes by in an entry that reads nothing: its calling convention only.
    fn by_value_c(&self, ty: &Type) -> Result<String, String> {
        if let Ok(Part::Value { c, .. }) = self.value_part(ty) {
            return Ok(c);
        }
        let named_key = named(ty).ok_or_else(|| format!("{ty:?} by value"))?;
        let record = self.g.read.records.get(&named_key).ok_or_else(|| format!("{} not read", named_key.1))?;
        match record.kind {
            RecordKind::Typedef if matches!(self.g.typedef_form(&named_key), Typedef::String | Typedef::WideString) => Ok(READ_BYTES.to_string()),
            RecordKind::Delegate => Ok(rust_types::USIZE.to_string()),
            RecordKind::Struct | RecordKind::Union => {
                let (size, _) = self.layouts.of_record(record).ok_or_else(|| format!("{}: no layout", named_key.1))?;
                if !self.integer_record(record) {
                    return Err(format!("a {} by value holding a float", named_key.1));
                }
                match size {
                    1 => Ok(rust_types::U8.to_string()),
                    2 => Ok(rust_types::U16.to_string()),
                    4 => Ok(rust_types::U32.to_string()),
                    8 => Ok(rust_types::U64.to_string()),
                    _ => Err(format!("a {} of {size} bytes by value", named_key.1)),
                }
            }
            _ => Err(format!("a {} by value", named_key.1)),
        }
    }

    /// Returns the entry of a method a form of the glue does not carry: every parameter by its calling convention only, and what it writes.
    ///
    /// COM's null through each out-pointer to one object or pointer, zero bytes through each value out of a fixed size,
    /// nothing through arrays and bytes (no count of them is trusted) or anything else.
    ///
    /// An error names a parameter or return whose calling convention the glue does not know; the generator fails on it,
    /// for a table never holds a null entry.
    pub(super) fn refusal(&self, method: &Method) -> Result<Refusal, String> {
        let mut params = Vec::new();
        for param in &method.params {
            let entry = if let Some((inner, depth, _)) = pointee(&param.ty) {
                let only_out = param.is_out && !param.is_in;
                let counted = attribute_named(&param.attributes, ARRAY).is_some() || attribute_named(&param.attributes, MEMORY_SIZE).is_some();
                let writes = if !only_out || counted {
                    Writes::Nothing
                } else if depth >= 2 || named(inner).is_some_and(|k| self.g.read.interfaces.contains_key(&k)) {
                    Writes::Null
                } else if *inner == Type::Void {
                    Writes::Nothing
                } else {
                    primitive_or_record_size(&self.layouts, inner).map_or(Writes::Nothing, |(size, _)| Writes::Zeros(size))
                };
                (WRITTEN_BYTES.to_string(), writes)
            } else if named(&param.ty).is_some_and(|k| self.g.read.interfaces.contains_key(&k)) {
                // An interface pointer, of the set or of an interface a slice leaves out (IUnknown's namespace is always read).
                (RAW.to_string(), Writes::Nothing)
            } else if named(&param.ty).is_some_and(|k| k == key(GUID.0, GUID.1)) {
                (GUID_ABI.to_string(), Writes::Nothing)
            } else {
                (self.by_value_c(&param.ty).map_err(|why| format!("{}: {why}", param.name))?, Writes::Nothing)
            };
            params.push((param.name.clone(), entry.0, entry.1));
        }
        if attribute_named(&method.attributes, "ReturnsPointer").is_some() {
            // Read as its pointer first (src/emit.rs `returned_structures_through_pointers`): zeros written through it,
            // which is answered.
            return Ok(Refusal { params, returned: WRITTEN_BYTES.to_string(), answer: "p0".to_string(), stated: "the caller's pointer, zero bytes written through it".to_string() });
        }
        let (returned, answer, stated) = if named(&method.return_type).is_some_and(|k| k == key(FOUNDATION, STATUS_TYPE)) {
            (rust_types::I32.to_string(), "wcontainers_component_object_model::constants::E_NOTIMPL.0".to_string(), "E_NOTIMPL".to_string())
        } else if method.return_type == Type::Void {
            (UNIT.to_string(), String::new(), "no result (nothing done)".to_string())
        } else if pointee(&method.return_type).is_some() {
            (WRITTEN_BYTES.to_string(), NULL_POINTER.to_string(), "null".to_string())
        } else {
            let c = self.by_value_c(&method.return_type).map_err(|why| format!("return: {why}"))?;
            if c == READ_BYTES {
                (WRITTEN_BYTES.to_string(), NULL_POINTER.to_string(), "null".to_string())
            } else {
                (c, DEFAULT_VALUE.to_string(), "zero".to_string())
            }
        };
        Ok(Refusal { params, returned, answer, stated })
    }

    fn glue_of(&self, method: &Method, place: &str) -> Result<Glued, String> {
        // Direct3D 12's GPU virtual addresses (D3D12_GPU_VIRTUAL_ADDRESS, a UINT64 the metadata does not name) and its
        // descriptor handles' addresses are addresses, not numbers: each UINT64 and SIZE_T the method reaches is judged
        // by src/api.rs `UINT64_JUDGED`; an address, or one not judged, refuses the method until a (resource, offset) or
        // (heap, index) line carries it (default deny).
        if place.starts_with("ID3D12") {
            let mut seen = BTreeSet::new();
            let mut found = Vec::new();
            // A descriptor's address is carried by its own line, as (heap, index).
            for param in method.params.iter().filter(|param| self.g.descriptor_of(place, &param.name).is_none()) {
                uint64s(&self.g.read.records, [place, &param.name], &param.ty, None, &mut seen, &mut found);
            }
            uint64s(&self.g.read.records, [place, crate::cheader::RETURN], &method.return_type, None, &mut seen, &mut found);
            // A GPU address is carried by its own line, as (resource, offset).
            found.retain(|(owner, field)| self.g.address_of(owner, field).is_none());
            let is_checked = method.params.iter().any(|param| self.g.checked_rule(place, &param.name).is_some());
            let refused = uint64_refusals(found, crate::api::UINT64_JUDGED, is_checked);
            if !refused.is_empty() {
                return Err(refused.join("; "));
            }
        }
        // A count the trait drops (it follows from a slice's length) is a `Count`; a count by value of arrays out only is
        // kept in the trait as a value (the room the caller asks for); a count by pointer of an array out is the room in
        // and the number written out. The same rule as the trait's (src/emit.rs `signature`).
        let mut counts: BTreeSet<usize> = BTreeSet::new();
        let mut by_pointer: BTreeSet<usize> = BTreeSet::new();
        for param in &method.params {
            let is_out = param.is_out && !param.is_in;
            for (attribute, argument) in [(ARRAY, COUNT_PARAMETER), (MEMORY_SIZE, BYTES_PARAMETER)] {
                if let Some(count) = attribute_named(&param.attributes, attribute).and_then(|a| super::integer_argument(a, argument)) {
                    let count = usize::try_from(count).map_err(|_| "a negative count index".to_string())?;
                    let count_is_pointer = method.params.get(count).is_some_and(|c| pointee(&c.ty).is_some());
                    if count_is_pointer && is_out && attribute == ARRAY {
                        by_pointer.insert(count);
                    } else if !(is_out && !count_is_pointer && attribute == ARRAY) {
                        counts.insert(count);
                    }
                }
            }
        }
        let mut parts = Vec::new();
        let mut used = HashSet::new();
        for (position, param) in method.params.iter().enumerate() {
            let name = unused_name(&names::value_name(&param.name), &mut used);
            let part = if by_pointer.contains(&position) {
                if counts.contains(&position) {
                    return Err(format!("{}: a count passed by pointer of bytes or an array in", param.name));
                }
                match pointee(&param.ty) {
                    Some((inner, 1, _)) if primitive(inner) == Some(rust_types::U32) => Part::CountByPointer,
                    _ => return Err(format!("{}: a count by pointer that is not a UINT", param.name)),
                }
            } else if counts.contains(&position) {
                if pointee(&param.ty).is_some() {
                    return Err(format!("{}: a count passed by pointer of bytes or an array in", param.name));
                }
                self.count_part(&param.ty).map_err(|why| format!("{}: {why}", param.name))?
            } else if let Some(part) = self.exception_part(place, method, param).map_err(|why| format!("{}: {why}", param.name))? {
                part
            } else if matches!(pointee(&param.ty), Some((Type::Void, 2, _))) && attribute_named(&param.attributes, COM_OUT_POINTER).is_some() {
                // `REFIID riid, void** ppv`: the object is of the interface the nearest GUID before it names.
                let is_guid = |p: &Param| pointee(&p.ty).is_some_and(|(inner, depth, _)| depth == 1 && named(inner).is_some_and(|k| k == key(GUID.0, GUID.1)));
                let riid = method.params[..position].iter().rposition(is_guid).ok_or_else(|| format!("{}: an interface out with no interface id before it", param.name))?;
                Part::InterfaceOut { riid }
            } else {
                self.part(method, param).map_err(|why| format!("{}: {why}", param.name))?
            };
            parts.push((name, part));
        }
        // An array out counted by pointer is asked twice of the system (its count, then its elements): only when it is
        // the method's one out-parameter (each such array is an out of its own, counted by a pointer of its own).
        if parts.iter().any(|(_, part)| matches!(part, Part::CountByPointer)) {
            let outs = parts.iter().filter(|(_, part)| !matches!(part, Part::Value { .. } | Part::Count { .. } | Part::CountByPointer | Part::StructIn { .. } | Part::ValuesIn { .. } | Part::ObjectIn { .. })).count();
            if outs != 1 {
                return Err("an array out counted by pointer beside other outs".to_string());
            }
        }
        let status = named(&method.return_type).is_some_and(|k| k == key(FOUNDATION, STATUS_TYPE));
        // A structure returned by value: read as a pointer the caller passes first, out (src/emit.rs
        // `returned_structures_through_pointers`); both glues return that pointer.
        let returns_pointer = attribute_named(&method.attributes, "ReturnsPointer").is_some();
        let returned = if status || method.return_type == Type::Void {
            None
        } else {
            Some(self.value_part(&method.return_type).map_err(|why| format!("return: {why}"))?)
        };
        let mut ranges = Vec::new();
        for exception in self.g.exceptions() {
            if let Exception::CountRange { method: m, count, most, start, keep, keeps } = exception
                && *m == place
            {
                let index = |name: &str| method.params.iter().position(|p| p.name == name);
                let Some(count) = index(count) else { return Err(format!("no count {count}")) };
                ranges.push((count, *most, start.and_then(index), *keep, keeps.iter().filter_map(|k| index(k)).collect()));
            }
        }
        let not_yet = self.g.not_yet_of(place);
        if not_yet.is_some() {
            let outs = parts.iter().any(|(_, part)| matches!(part, Part::ObjectOut { .. } | Part::ValueOut { .. } | Part::StructOut { .. } | Part::LentOut { .. } | Part::MappedOut { .. } | Part::BoundOut { .. } | Part::InterfaceOut { .. } | Part::FixedOut { .. } | Part::ValuesOut { .. } | Part::ObjectsOut { .. }));
            // (A method with a status returns nothing else.)
            if !status || outs {
                return Err("a not-yet exception line on a method with no status, or with an out-parameter but bytes".to_string());
            }
        }
        Ok(Glued { parts, ranges, status, returned, not_yet, returns_pointer })
    }

    /// Returns a parameter an exception line of src/api.rs maps, if any.
    fn exception_part(&self, place: &str, method: &Method, param: &Param) -> Result<Option<Part>, String> {
        let position = |name: &str| method.params.iter().position(|p| p.name == name).ok_or_else(|| format!("no parameter {name}"));
        // The descriptor line: a descriptor, a list of them, and a list's count and range flag.
        // (A line naming a parameter of another type, which src/api.rs never does, would write glue the crate does not
        // compile: the handle's type is the trait's `Descriptor`.)
        // The GPU address line: an address by value. (A line on a parameter that is no UINT64, or naming a field of a
        // structure, which src/api.rs never writes, would write glue the crate does not compile.)
        if let Some((need, _)) = self.g.address_of(place, &param.name) {
            return Ok(Some(Part::Address { need }));
        }
        if let Some((heap_type, list, gpu)) = self.g.descriptor_of(place, &param.name) {
            return Ok(Some(match list {
                Some((count, range, most)) => Part::Descriptors { count: position(count)?, range: position(range)?, heap_type, most: self.g.descriptor_constant(most).ok_or("the descriptor line's API")? },
                None => Part::Descriptor { heap_type, by_pointer: pointee(&param.ty).is_some(), optional: param.is_optional, gpu },
            }));
        }
        if let Some(member) = self.g.descriptor_list_member(place, &param.name) {
            return Ok(Some(match member {
                ListMember::Range => Part::RangeFlag,
                ListMember::Count => self.count_part(&param.ty)?,
            }));
        }
        if let Some(Exception::Upload { resource, subresource, region, row_pitch, depth_pitch, .. }) = self.g.upload_of(place, &param.name) {
            return Ok(Some(Part::Upload {
                resource: position(resource)?,
                subresource: position(subresource)?,
                region: position(region)?,
                row_pitch: position(row_pitch)?,
                depth_pitch: position(depth_pitch)?,
            }));
        }
        if let Some(Exception::InitialData { desc, shape, per_subresource, record, bytes, pitch, slice_pitch, .. }) = self.g.initial_data(place, &param.name) {
            let record_key = self.g.read.records.keys().find(|k| k.1 == *record).cloned().ok_or("the record of an exception line")?;
            let (size, _) = self.layouts.of_record(&self.g.read.records[&record_key]).ok_or("the record's size")?;
            if size % 8 != 0 {
                return Err("a record of initial data whose size is not a whole number of words".to_string());
            }
            return Ok(Some(Part::InitialData {
                desc: position(desc)?,
                shape: *shape,
                per_subresource: *per_subresource,
                mirror: self.mirror_alone(&record_key).ok_or("the record's layout")?,
                path: self.record_path(&record_key),
                fields: [names::value_name(bytes), names::value_name(pitch), names::value_name(slice_pitch)],
            }));
        }
        if let Some(Exception::Mapped { subresource, data, .. }) = self.g.mapped_line_of(place)
            && param.name == *data
        {
            return Ok(Some(Part::MappedOut { subresource: position(subresource)? }));
        }
        if let Some(Exception::Lent { record, resource, subresource, field, row_pitch, depth_pitch, .. }) = self.g.lent_of(place)
            && let Some((inner, 1, _)) = pointee(&param.ty)
            && named(inner).is_some_and(|k| k.1 == *record)
        {
            let record_key = named(inner).unwrap_or_default();
            let coded = self.codec_of(&record_key).ok_or("a lent record the glue cannot copy as bytes")?;
            let fields = [names::value_name(field), names::value_name(row_pitch), names::value_name(depth_pitch)];
            return Ok(Some(Part::LentOut { coded, resource: position(resource)?, subresource: position(subresource)?, fields }));
        }
        if let Some(Exception::BoundObject { name, .. }) = self.g.bound_object(place) {
            if param.name == "riid" {
                return Ok(Some(Part::Riid));
            }
            if attribute_named(&param.attributes, COM_OUT_POINTER).is_some() {
                return Ok(Some(Part::BoundOut { name: (*name).to_string() }));
            }
        }
        Ok(None)
    }

    /// Returns the names of the text fields of the structure `ty`, if it holds any.
    fn texts_of(&self, ty: &Type) -> Option<String> {
        let named_key = named(ty)?;
        let record = self.g.read.records.get(&named_key)?;
        if !matches!(record.kind, RecordKind::Struct | RecordKind::Union) {
            return None;
        }
        let coded = self.codec_of(&named_key)?;
        (!coded.texts.is_empty()).then(|| coded.texts.iter().map(|(name, _, _, _)| name.as_str()).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR))
    }

    /// Returns an element of an array: a value, or a structure the glue copies as bytes both ways.
    fn element_part(&self, inner: &Type) -> Result<(Part, u64), String> {
        let (size, _) = primitive_or_record_size(&self.layouts, inner).ok_or("an element of unknown size")?;
        if let Ok(value) = self.value_part(inner) {
            return Ok((value, size));
        }
        let named_key = named(inner).ok_or("an element of no name")?;
        if let Some(record) = self.g.read.records.get(&named_key)
            && matches!(record.kind, RecordKind::Struct | RecordKind::Union)
        {
            let coded = self.codec_of(&named_key).ok_or_else(|| format!("an array of {} the glue cannot copy as bytes", named_key.1))?;
            if !coded.indirect.is_empty() {
                return Err(format!("an array of {}, which points at memory of its own", named_key.1));
            }
            return Ok((Part::StructIn { optional: false, coded }, size));
        }
        Err(format!("an array of {}", named_key.1))
    }

    fn part(&self, method: &Method, param: &Param) -> Result<Part, String> {
        let is_out = param.is_out && !param.is_in;
        let array = attribute_named(&param.attributes, ARRAY);
        let bytes = attribute_named(&param.attributes, MEMORY_SIZE);
        let Some((inner, depth, is_const)) = pointee(&param.ty) else {
            if let Some(interface_key) = named(&param.ty).filter(|k| self.is_object(k)) {
                if interface_key == key(UNKNOWN.0, UNKNOWN.1) {
                    return Ok(Part::UnknownIn { optional: param.is_optional });
                }
                let (kinds, enum_path) = self.object_kinds(&interface_key)?;
                if kinds.is_empty() {
                    return Err(format!("no kind is an {}", interface_key.1));
                }
                return Ok(Part::ObjectIn { optional: param.is_optional, kinds, enum_path });
            }
            if named(&param.ty).is_some_and(|k| k == key(GUID.0, GUID.1)) {
                return Ok(Part::Value { c: GUID_ABI.to_string(), rust: self.g.outside_guid_path(), form: ValueForm::Guid });
            }
            if let Some(named_key) = named(&param.ty)
                && self.g.read.records.get(&named_key).is_some_and(|record| record.kind == RecordKind::Typedef)
                && let form @ (Typedef::String | Typedef::WideString) = self.g.typedef_form(&named_key)
            {
                if param.is_out {
                    return Err(format!("a {} out, whose room the metadata links to no parameter", named_key.1));
                }
                return Ok(Part::TextIn { wide: matches!(form, Typedef::WideString), optional: param.is_optional });
            }
            return self.value_part(&param.ty);
        };
        if depth != 1 {
            return Err(format!("a pointer of depth {depth}"));
        }
        // The callee writes through the pointer: out only, or in and out through a pointer to memory that is not const.
        let written = param.is_out && (!param.is_in || !is_const);
        if let Some(array) = array {
            // A structure holding texts crosses only in an array in (each text copied once by the serving glue).
            let in_array = !written && super::integer_argument(array, COUNT_CONSTANT).is_none();
            if !in_array && let Some(texts) = self.texts_of(inner) {
                return Err(format!("a structure holding texts ({texts}) other than in an array in"));
            }
            if let Some(length) = super::integer_argument(array, COUNT_CONSTANT) {
                let length = u64::try_from(length).map_err(|_| "a negative length")?;
                if named(inner).is_some_and(|k| self.is_object(&k)) {
                    return Err("a fixed array of objects".to_string());
                }
                let (element, size) = self.element_part(inner)?;
                if written {
                    return Ok(Part::FixedOut { element: Box::new(element), length, size });
                }
                return Ok(Part::FixedIn { element: Box::new(element), length, size, optional: param.is_optional });
            }
            let count = super::integer_argument(array, COUNT_PARAMETER).ok_or("an array whose count is neither a parameter nor a constant")?;
            let count = usize::try_from(count).map_err(|_| "a negative count")?;
            if *inner == Type::Void && !written {
                // An array of void in is bytes (the trait's `&[u8]`), its count a byte count.
                return Ok(Part::ValuesIn { count, element: Box::new(bytes_element()), size: 1, optional: param.is_optional, as_option: param.is_optional });
            }
            if written {
                let by_pointer = method.params.get(count).is_some_and(|c| pointee(&c.ty).is_some());
                if let Some(interface_key) = named(inner).filter(|k| self.is_object(k)) {
                    if by_pointer {
                        return Err("an array of objects out counted by pointer".to_string());
                    }
                    if interface_key == key(UNKNOWN.0, UNKNOWN.1) {
                        return Err("an array of IUnknown out".to_string());
                    }
                    let kinds = self.g.kinds_deriving(&interface_key);
                    let single = kinds.len() == 1 && self.g.kind_of.get(&interface_key) == kinds.first();
                    if !single {
                        return Err("an array out of objects of several kinds".to_string());
                    }
                    return Ok(Part::ObjectsOut { count, kind: kinds[0] });
                }
                if *inner == Type::Void {
                    return Err("an array of void out".to_string());
                }
                let (element, size) = self.element_part(inner)?;
                return Ok(Part::ValuesOut { count, element: Box::new(element), size, by_pointer });
            }
            if let Some(interface_key) = named(inner).filter(|k| self.is_object(k)) {
                let (kinds, enum_path) = self.object_kinds(&interface_key)?;
                return Ok(Part::ObjectsIn { count, kinds, enum_path, optional: param.is_optional });
            }
            let (element, size) = self.element_part(inner)?;
            return Ok(Part::ValuesIn { count, element: Box::new(element), size, optional: param.is_optional, as_option: false });
        }
        if let Some(texts) = self.texts_of(inner) {
            return Err(format!("a structure holding texts ({texts}) other than in an array in"));
        }
        if let Some(bytes) = bytes {
            if !written {
                // Bytes in (the trait's `&[u8]`): copied once from C, as an array of bytes of that count.
                let count = super::integer_argument(bytes, BYTES_PARAMETER).ok_or("bytes whose count is not a parameter")?;
                let count = usize::try_from(count).map_err(|_| "a negative count")?;
                return Ok(Part::ValuesIn { count, element: Box::new(bytes_element()), size: 1, optional: param.is_optional, as_option: param.is_optional });
            }
            let count = super::integer_argument(bytes, BYTES_PARAMETER).ok_or("bytes whose count is not a parameter")?;
            return Ok(Part::BytesOut { count: usize::try_from(count).map_err(|_| "a negative count")?, optional: param.is_optional });
        }
        if let Some(interface_key) = named(inner).filter(|k| self.is_object(k)) {
            if !(is_out || attribute_named(&param.attributes, COM_OUT_POINTER).is_some()) {
                return Err("an interface pointer by pointer, not out".to_string());
            }
            if interface_key == key(UNKNOWN.0, UNKNOWN.1) {
                return Err("an IUnknown out".to_string());
            }
            let made = attribute_named(&param.attributes, COM_OUT_POINTER).is_some();
            let mut kinds = self.g.kinds_deriving(&interface_key);
            let single = kinds.len() == 1 && self.g.kind_of.get(&interface_key) == kinds.first();
            if !single {
                // An object made of one of several kinds (CreateQuery's query or predicate): the calling glue asks it for
                // each kind's newest interface, the most derived kind first; the serving glue serves the kind the
                // implementation made. An object handed out again is answered from a record of one kind only.
                if !made || kinds.len() < 2 {
                    return Err("an object out of several kinds".to_string());
                }
                kinds.sort_by_key(|&kind| (core::cmp::Reverse(self.g.kinds[kind].ancestors.len()), kind));
            }
            return Ok(Part::ObjectOut { kinds, made });
        }
        if *inner == Type::Void {
            return Err("a void pointer".to_string());
        }
        let named_key = named(inner);
        if let Some(named_key) = &named_key
            && let Some(record) = self.g.read.records.get(named_key)
            && matches!(record.kind, RecordKind::Struct | RecordKind::Union)
        {
            let coded = self.codec_of(named_key).ok_or("a structure the glue cannot copy as bytes")?;
            // A structure pointing at memory of its own, or holding an object, is followed only passed in and given (src/glue_write.rs
            // `indirect_read`, src/glue_call.rs `indirect_written`): the set passes none out, optional or holding GPU addresses.
            if !coded.indirect.is_empty() {
                self.pointed_constant(&coded);
            }
            if is_out {
                return Ok(Part::StructOut { coded });
            }
            if param.is_out {
                return Err("a structure in and out".to_string());
            }
            return Ok(Part::StructIn { optional: param.is_optional, coded });
        }
        if named_key.as_ref().is_some_and(|k| *k == key(GUID.0, GUID.1)) {
            let coded = Coded { size: 16, mirror: "GuidLayout".to_string(), ident: "guid".to_string(), path: self.g.outside_guid_path(), texts: Vec::new(), fields: Vec::new(), addresses: Vec::new(), indirect: Vec::new(), selected: None };
            if is_out {
                return Ok(Part::StructOut { coded });
            }
            return Ok(Part::StructIn { optional: param.is_optional, coded });
        }
        if is_out {
            let element = self.value_part(inner)?;
            let (size, _) = primitive_or_record_size(&self.layouts, inner).ok_or("a value of unknown size")?;
            return Ok(Part::ValueOut { size, element: Box::new(element) });
        }
        Err("a pointer to a value in".to_string())
    }
}

/// Returns `count * size` as text, with no multiplication by one.
fn times(count: &str, size: &str) -> String {
    if size == "1" { count.to_string() } else { format!("{count} * {size}") }
}

/// Returns the size of one element of `size` bytes as the generated text names it.
///
/// `size_of` of the type it is read and written as (a value's Rust primitive, COM's GUID mirror, a structure's
/// `#[repr(C)]` mirror), so that the size comes from a type and no number stands alone; the number for an element of no
/// such type.
fn size_text(element: &Part, size: u64) -> String {
    match element {
        Part::Value { c, .. } if primitive_size(c) == Some(size) || c == GUID_ABI => format!("size_of::<{c}>()"),
        Part::StructIn { coded, .. } | Part::StructOut { coded } if coded.size == size => format!("size_of::<{}>()", coded.mirror),
        _ => size.to_string(),
    }
}

/// Returns `size_text` where it stands as a constant generic argument: a `size_of` in braces.
fn size_argument(element: &Part, size: u64) -> String {
    let text = size_text(element, size);
    if text.starts_with("size_of") { format!("{{ {text} }}") } else { text }
}

/// Returns the size in bytes of the Rust primitive named `c`, as the generated code (on a 64-bit target, the metadata's) lays it out.
///
/// None for any other name.
fn primitive_size(c: &str) -> Option<u64> {
    let (size, _) = rust_types::number_layout(c)?;
    u64::try_from(size).ok()
}

/// Returns whether the glues read a count field of C's type `c`, as Rust names it.
///
/// They read an unsigned integer of at least 32 bits: `UINT`, `UINT64` and `SIZE_T`.
fn is_count_integer(c: &str) -> bool {
    matches!(c, rust_types::U32 | rust_types::U64 | rust_types::USIZE)
}

/// Returns the C type of a value part as Rust names it.
///
/// Any other part gives `UINT`, `u32`: an element or a count is always a value.
fn value_c(part: &Part) -> String {
    match part {
        Part::Value { c, .. } => c.clone(),
        _ => rust_types::U32.to_string(),
    }
}

/// Returns one byte of an array of bytes.
fn bytes_element() -> Part {
    Part::Value { c: rust_types::U8.to_string(), rust: rust_types::U8.to_string(), form: ValueForm::Same }
}

fn primitive_or_record_size(layouts: &Layouts<'_>, ty: &Type) -> Option<(u64, u64)> {
    let empty = Record {
        namespace: String::new(),
        name: String::new(),
        kind: RecordKind::Struct,
        fields: Vec::new(),
        nested: Vec::new(),
        attributes: Vec::new(),
        underlying: None,
        packing: None,
    };
    layouts.of_type(ty, &empty)
}

/// The helpers every direct crate's byte forms use: one getter and one putter per primitive.
const BYTES_HELPERS: &str = r#"
use core::mem::offset_of;

macro_rules! primitive_bytes {
    ($($get:ident $put:ident $type:ty;)*) => {$(
        /// Reads the value at this offset, as C lays it out (little-endian).
        pub(crate) fn $get(bytes: &[u8], at: usize) -> $type {
            let mut value = [u8::MIN; size_of::<$type>()];
            value.copy_from_slice(&bytes[at..at + size_of::<$type>()]);
            <$type>::from_le_bytes(value)
        }

        /// Writes the value at this offset, as C lays it out (little-endian).
        pub(crate) fn $put(bytes: &mut [u8], at: usize, value: $type) {
            bytes[at..at + size_of::<$type>()].copy_from_slice(&value.to_le_bytes());
        }
    )*};
}

primitive_bytes! {
    get_u8 put_u8 u8;
    get_i8 put_i8 i8;
    get_u16 put_u16 u16;
    get_i16 put_i16 i16;
    get_u32 put_u32 u32;
    get_i32 put_i32 i32;
    get_u64 put_u64 u64;
    get_i64 put_i64 i64;
    get_f32 put_f32 f32;
    get_f64 put_f64 f64;
    get_usize put_usize usize;
    get_isize put_isize isize;
}

/// Reads a GUID at this offset.
pub fn get_guid(bytes: &[u8], at: usize) -> wcontainers_component_object_model::structures::Guid {
    let mut value = [u8::MIN; wcontainers_component_object_model_direct::GUID_SIZE];
    value.copy_from_slice(&bytes[at..at + wcontainers_component_object_model_direct::GUID_SIZE]);
    wcontainers_component_object_model_direct::guid_from(&value)
}

/// Writes a GUID at this offset.
pub fn put_guid(bytes: &mut [u8], at: usize, value: &wcontainers_component_object_model::structures::Guid) {
    let value = wcontainers_component_object_model_direct::guid_bytes(value);
    bytes[at..at + value.len()].copy_from_slice(&value);
}

/// Reads a GUID from its 16 bytes.
pub fn decode_guid(bytes: &[u8]) -> wcontainers_component_object_model::structures::Guid {
    get_guid(bytes, usize::MIN)
}

/// Writes a GUID as its 16 bytes.
pub fn encode_guid(value: &wcontainers_component_object_model::structures::Guid, bytes: &mut [u8]) {
    put_guid(bytes, usize::MIN, value);
}

/// A GUID as C lays it out: its 16 bytes, aligned as its first field (a 32-bit word).
#[derive(Clone, Copy)]
#[repr(C)]
pub(crate) struct GuidLayout([u32; wcontainers_component_object_model_direct::GUID_SIZE / size_of::<u32>()]);
"#;

#[path = "glue_call.rs"]
mod call;
#[path = "glue_write.rs"]
mod write;
#[path = "glue_record.rs"]
mod record;
#[path = "glue_hostile.rs"]
mod hostile;
#[path = "glue_choices.rs"]
mod choices;
#[path = "glue_c_caller.rs"]
mod c_caller;
#[path = "glue_between.rs"]
mod between;
#[path = "glue_served.rs"]
mod served;

pub(super) use between::write_between;
pub(super) use c_caller::write_c_caller;
pub(super) use choices::ADDRESS_PARAMETER;
pub(super) use hostile::{read_shapes, write_hostile, write_suite};
pub(super) use record::write_recorder;
pub(super) use served::{SERVED_FOLDER, write_served};
pub(super) use write::{IMPORT_START, serialized, write_direct};

/// Runs `test` with a writer over a generator of no API, read from the pinned metadata (`GAC_WINMD`).
///
/// For tests that drive a writer with made-up types and places. It panics without the metadata, so such a test never
/// passes having checked nothing.
#[cfg(test)]
fn with_writer_of_no_api(test: impl FnOnce(&Writer<'_, '_>)) {
    with_writer_of(&[], test);
}

/// Runs `test` with a writer over a generator of the APIs `apis`, read from the pinned metadata (`GAC_WINMD`).
#[cfg(test)]
fn with_writer_of(apis: &[&crate::api::Api], test: impl FnOnce(&Writer<'_, '_>)) {
    let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
    let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
    let generator = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the APIs");
    test(&Writer::new(&generator));
}

/// Runs `test` with a writer of the whole Direct3D set, the glue of the API in `folder` being written.
#[cfg(test)]
fn writing(folder: &str, test: impl FnOnce(&Writer<'_, '_>)) {
    with_writer_of(crate::api::by_name("direct3d-glue").expect("the set"), |writer| {
        writer.current.set(api_in(writer, folder));
        test(writer);
    });
}

/// Returns the position in the set of the API in `folder`.
#[cfg(test)]
fn api_in(writer: &Writer<'_, '_>, folder: &str) -> usize {
    writer.g.apis.iter().position(|api| api.folder == folder).expect("an API of the set")
}

/// Returns the byte form of the structure `name`.
#[cfg(test)]
fn coded_of(writer: &Writer<'_, '_>, name: &str) -> Coded {
    writer.codec_of(writer.g.read.records.keys().find(|key| key.1 == name).expect("a structure")).expect("its byte form")
}

impl Writer<'_, '_> {
    /// Returns the header's constant of `value` in the enumeration the parameter `param` of `place` points at.
    ///
    /// A value the header has no constant for fails the generation.
    fn value_constant(&self, place: &str, param: &str, value: i32) -> String {
        self.g.pointed_enum_constant(place, param, value).unwrap_or_else(|| {
            self.failures.borrow_mut().push(format!("NO CONSTANT: {place}'s {param}: the header names none of value {value:#x}"));
            String::new()
        })
    }
}

/// Returns what generation answers for the failures `failures` alone (src/complete.rs `check`), over an empty tree.
#[cfg(test)]
fn generation_with(failures: &[String]) -> Result<String, String> {
    let out = std::env::temp_dir().join(format!("gac-failures-{}-{:?}", std::process::id(), std::thread::current().id()));
    std::fs::create_dir_all(out.join(crate::tree::CRATES_FOLDER)).expect("an empty tree");
    let answer = crate::complete::check(&out, failures);
    let _ = std::fs::remove_dir_all(&out);
    answer
}

/// Returns the refusals of the UINT64s and SIZE_Ts a Direct3D 12 method reaches, by `judged`.
///
/// Each is (method or structure, field). A number (src/api.rs `UINT64_JUDGED`) passes; an address, or one no line
/// judges, refuses the method (default deny). `is_checked` is whether a line judges a description the method is given.
fn uint64_refusals(found: Vec<(String, String)>, judged: &[(&str, &str, crate::api::Uint64)], is_checked: bool) -> Vec<String> {
    found
        .into_iter()
        .filter_map(|(owner, field)| match judged.iter().find(|(o, f, _)| *o == owner && *f == field) {
            Some((_, _, crate::api::Uint64::Number)) => None,
            Some((_, _, crate::api::Uint64::InARefusedDescription)) if is_checked => None,
            Some((_, _, crate::api::Uint64::InARefusedDescription)) => Some(format!("{owner}.{field}: a GPU virtual address in a description no line of src/api.rs judges")),
            Some((_, _, crate::api::Uint64::GpuAddress)) => Some(format!("{owner}.{field}: a GPU virtual address, carried only as (resource, offset) checked against the resource's recorded size, a line not yet written")),
            Some((_, _, crate::api::Uint64::DescriptorAddress)) => Some(format!("{owner}.{field}: an address of a descriptor heap's memory, carried only as (heap, index) checked against the heap's recorded description, a line not yet written")),
            None => {
                eprintln!("UNJUDGED UINT64 {owner}.{field}");
                Some(format!("{owner}.{field}: a UINT64 src/api.rs has not judged an address or a number"))
            }
        })
        .collect()
}

/// Finds every UINT64 `ty` reaches among `records`, as (method or structure, parameter or field).
///
/// The type itself (a parameter of `owner` named `name`), what it points at, each element of a fixed array, and the
/// fields of each structure or union it holds, once per structure (`seen`). Those of a type `within` declares for itself are its own.
fn uint64s(records: &BTreeMap<Key, Record>, [owner, name]: [&str; 2], ty: &Type, within: Option<&Record>, seen: &mut BTreeSet<String>, found: &mut Vec<(String, String)>) {
    match ty {
        Type::U64 | Type::I64 | Type::USize | Type::ISize => found.push((owner.to_string(), name.to_string())),
        Type::PtrConst(..) | Type::PtrMut(..) => {
            if let Some((inner, _, _)) = pointee(ty) {
                uint64s(records, [owner, name], inner, within, seen, found);
            }
        }
        Type::ArrayFixed(inner, _) => uint64s(records, [owner, name], inner, within, seen, found),
        _ => {
            let Some(record_key) = named(ty) else { return };
            if let Some(nested) = within.and_then(|within| within.nested.iter().find(|nested| nested.name == record_key.1)) {
                nested.fields.iter().for_each(|field| uint64s(records, [owner, &field.name], &field.ty, Some(nested), seen, found));
                return;
            }
            let Some(record) = records.get(&record_key) else { return };
            if !matches!(record.kind, RecordKind::Struct | RecordKind::Union) || !seen.insert(record_key.1.clone()) {
                return;
            }
            for field in &record.fields {
                uint64s(records, [&record.name, &field.name], &field.ty, Some(record), seen, found);
            }
        }
    }
}

/// Returns whether `one` and `other` name one kind: both present and equal (none on either side is no kind).
fn same_present(one: Option<usize>, other: Option<usize>) -> bool {
    one.is_some() && one == other
}

/// Returns whether an object argument of `kinds` is judged by its device.
///
/// Some kind, and every one of them in `judged` (an argument of no kind is judged by nothing).
fn all_judged(kinds: &[usize], judged: &BTreeSet<usize>) -> bool {
    !kinds.is_empty() && kinds.iter().all(|kind| judged.contains(kind))
}

#[cfg(test)]
mod layout_tests {
    use super::{Holds, Mirror, MirrorField, layouts_of};

    fn mirror(record: &str, name: &str, is_nested: bool, fields: Vec<(&str, &str, Holds)>) -> Mirror {
        let fields = fields.into_iter().map(|(documented, name, holds)| MirrorField { documented: documented.to_string(), name: name.to_string(), holds }).collect();
        Mirror { record: record.to_string(), is_nested, name: name.to_string(), fields }
    }

    /// Checks the place of each form of field, by the name C reads it by.
    ///
    /// They are one of a name of its own, those of a member left unnamed at any depth, the members of a union kept as bytes, and the
    /// parts of an integer, which have no place. A mirror the crate does not hold, or of a record in another, is none.
    #[test]
    fn each_field_is_laid_out_by_the_name_c_reads_it_by() {
        let unnamed = |name: &str| Holds::Unnamed(name.to_string());
        let mirrors = [
            mirror("Anonymous_e__Struct", "InnerLayout", true, vec![("Deep", "deep", Holds::Itself)]),
            mirror("Anonymous_e__Union", "UnionLayout", true, vec![("Wide", "wide", Holds::Itself), (super::UNNAMED, "anonymous", unnamed("InnerLayout"))]),
            mirror("MADE", "MadeLayout", false, vec![("First", "first", Holds::Itself), (super::UNNAMED, "anonymous1", unnamed("UnionLayout")), ("_bitfield1", "bitfield1", Holds::Itself), ("_11", "_11", Holds::Itself)]),
            mirror("PICKED", "PickedLayout", false, vec![("Type", "type_", Holds::Itself), (super::UNNAMED, "anonymous", Holds::Members(vec!["One".to_string(), "Other".to_string()]))]),
            mirror("DROPPED", "DroppedLayout", false, vec![("A", "a", Holds::Itself)]),
            mirror("NONE", "NoneLayout", false, Vec::new()),
        ];
        let data = "struct InnerLayout {\nunion UnionLayout {\nstruct MadeLayout {\nstruct PickedLayout {\nstruct NotDroppedLayout {\nstruct NoneLayout {\n";
        let rows = "    MadeLayout of MADE { First at first, Wide at anonymous1.wide, Deep at anonymous1.anonymous.deep, _11 at _11, }
    PickedLayout of PICKED { Type at type_, One at anonymous, Other at anonymous, }
    NoneLayout of NONE { }
";
        let structure = |name: &str, fields: &[&str]| (name.to_string(), fields.iter().map(|field| (*field).to_string()).collect::<Vec<_>>());
        let structures = vec![structure("MADE", &["First", "Wide", "Deep", "_11"]), structure("PICKED", &["Type", "One", "Other"]), structure("NONE", &[])];
        assert_eq!(layouts_of(&mirrors, data), (rows.to_string(), structures));
        assert_eq!(layouts_of(&[], data), (String::new(), Vec::new()));
    }
}

#[cfg(test)]
mod kind_tests {
    use std::collections::BTreeSet;

    use super::{all_judged, same_present};

    #[test]
    fn two_kinds_are_one_only_when_both_are_present_and_equal() {
        assert!(same_present(Some(3), Some(3)));
        assert!(!same_present(Some(3), Some(4)));
        assert!(!same_present(None, Some(3)));
        assert!(!same_present(Some(3), None));
        assert!(!same_present(None, None));
    }

    #[test]
    fn an_argument_is_judged_only_when_it_has_kinds_and_each_is_judged() {
        let judged = BTreeSet::from([1, 2]);
        assert!(all_judged(&[1, 2], &judged));
        assert!(all_judged(&[2], &judged));
        assert!(!all_judged(&[1, 3], &judged));
        assert!(!all_judged(&[3], &judged));
        assert!(!all_judged(&[], &judged));
        assert!(!all_judged(&[], &BTreeSet::new()));
    }
}

#[cfg(test)]
mod uint64_tests {
    use super::uint64_refusals;
    use crate::api::{UINT64_JUDGED, Uint64};

    fn found(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(owner, field)| (owner.to_string(), field.to_string())).collect()
    }

    #[test]
    fn a_judged_number_passes() {
        assert_eq!(uint64_refusals(found(&[("ID3D12Fence::Signal", "Value"), ("D3D12_RESOURCE_DESC", "Width")]), UINT64_JUDGED, false), Vec::<String>::new());
    }

    #[test]
    fn an_unjudged_uint64_refuses_the_method() {
        // Planted: a UINT64 no line judges (the fence's value with its line taken out of the table).
        let without: Vec<(&str, &str, Uint64)> = UINT64_JUDGED.iter().copied().filter(|(owner, field, _)| !(*owner == "ID3D12Fence::Signal" && *field == "Value")).collect();
        assert_eq!(without.len(), UINT64_JUDGED.len() - 1);
        assert_eq!(
            uint64_refusals(found(&[("ID3D12Fence::Signal", "Value")]), &without, true),
            vec!["ID3D12Fence::Signal.Value: a UINT64 src/api.rs has not judged an address or a number".to_string()]
        );
        // And one the table never held.
        assert_eq!(
            uint64_refusals(found(&[("ID3D12Planted::Method", "Planted")]), UINT64_JUDGED, true),
            vec!["ID3D12Planted::Method.Planted: a UINT64 src/api.rs has not judged an address or a number".to_string()]
        );
    }

    #[test]
    fn addresses_refuse_the_method_by_their_kind() {
        assert_eq!(
            uint64_refusals(found(&[("ID3D12Resource::GetGPUVirtualAddress", crate::cheader::RETURN), ("D3D12_CPU_DESCRIPTOR_HANDLE", "ptr"), ("D3D12_RANGE", "End")]), UINT64_JUDGED, true),
            vec![
                "ID3D12Resource::GetGPUVirtualAddress.return: a GPU virtual address, carried only as (resource, offset) checked against the resource's recorded size, a line not yet written".to_string(),
                "D3D12_CPU_DESCRIPTOR_HANDLE.ptr: an address of a descriptor heap's memory, carried only as (heap, index) checked against the heap's recorded description, a line not yet written".to_string(),
            ]
        );
    }

    /// Checks that an address in a description passes only where a line judges that description, which both glues then refuse.
    #[test]
    fn an_address_in_a_description_no_line_judges_refuses_the_method() {
        let of = |is_checked| uint64_refusals(found(&[("D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV", "Location")]), UINT64_JUDGED, is_checked);
        assert_eq!(of(true), Vec::<String>::new());
        assert_eq!(of(false), ["D3D12_RAYTRACING_ACCELERATION_STRUCTURE_SRV.Location: a GPU virtual address in a description no line of src/api.rs judges"]);
    }

    /// Checks that a UINT64 in a fixed array is found, one place for the array.
    #[test]
    fn a_uint64_in_an_array_is_found_once() {
        use std::collections::{BTreeMap, BTreeSet};
        use windows_metadata::Type;
        let mut seen = BTreeSet::new();
        let mut found = Vec::new();
        super::uint64s(&BTreeMap::new(), ["M", "p"], &Type::ArrayFixed(Box::new(Type::U64), 4), None, &mut seen, &mut found);
        assert_eq!(found, vec![("M".to_string(), "p".to_string())]);
    }

    /// Checks that a structure reached twice is walked once.
    ///
    /// The fields of D3D12_RANGE (Begin and End, SIZE_T), through ID3D12Resource::Unmap's pWrittenRange in the pinned
    /// metadata; the second walk adds nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_uint64_structure_is_walked_once() {
        use std::collections::BTreeSet;
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let mut seen = BTreeSet::new();
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let read = crate::metadata::read(&index, &["Windows.Win32.Graphics.Direct3D12"]);
        let unmap = read.interfaces[&("Windows.Win32.Graphics.Direct3D12".to_string(), "ID3D12Resource".to_string())].methods.iter().find(|m| m.name == "Unmap").expect("Unmap");
        let range = &unmap.params.iter().find(|p| p.name == "pWrittenRange").expect("pWrittenRange").ty;
        let mut found = Vec::new();
        super::uint64s(&read.records, ["M", "p"], range, None, &mut seen, &mut found);
        super::uint64s(&read.records, ["M", "p"], range, None, &mut seen, &mut found);
        assert_eq!(found, vec![("D3D12_RANGE".to_string(), "Begin".to_string()), ("D3D12_RANGE".to_string(), "End".to_string())]);
    }
}

#[cfg(test)]
mod value_c_tests {
    use std::any::type_name;

    use super::{Part, ValueForm, bytes_element, is_count_integer, value_c};
    use crate::rust_types;

    /// Checks that a count the glues read is an unsigned integer of at least 32 bits, and nothing else is.
    #[test]
    fn a_count_is_an_unsigned_integer_of_at_least_32_bits() {
        let counts = [type_name::<u32>(), type_name::<u64>(), type_name::<usize>()];
        let others = [type_name::<u8>(), type_name::<u16>(), type_name::<i32>(), type_name::<i64>(), type_name::<isize>(), type_name::<f32>(), type_name::<bool>()];
        assert_eq!(counts.map(is_count_integer), [true; 3]);
        assert_eq!(others.map(is_count_integer), [false; 7]);
    }

    /// Checks that a value part's C type is its own, and any other part's `UINT`'s, `u32`.
    #[test]
    fn a_value_s_c_type_is_its_own_and_any_other_part_s_a_uint() {
        let value = Part::Value { c: type_name::<i16>().to_string(), rust: rust_types::I16.to_string(), form: ValueForm::Same };
        assert_eq!([value_c(&value), value_c(&Part::Riid)], [type_name::<i16>(), type_name::<u32>()]);
    }

    /// Checks that a byte of an array of bytes is C's and Rust's `u8`, passed as it is.
    #[test]
    fn a_byte_of_an_array_of_bytes_is_a_u8_passed_as_it_is() {
        let byte = type_name::<u8>();
        assert!(matches!(bytes_element(), Part::Value { c, rust, form: ValueForm::Same } if c == byte && rust == byte));
    }
}

#[cfg(test)]
mod size_tests {
    use super::{Coded, GUID_ABI, Part, ValueForm, primitive_size, size_argument, size_text};

    fn value(c: &str) -> Part {
        Part::Value { c: c.to_string(), rust: c.to_string(), form: ValueForm::Same }
    }

    fn structure(size: u64) -> Part {
        let coded = Coded { size, mirror: "ThingLayout".to_string(), ident: "thing".to_string(), path: "Thing".to_string(), texts: Vec::new(), fields: Vec::new(), addresses: Vec::new(), indirect: Vec::new(), selected: None };
        Part::StructIn { optional: false, coded }
    }

    #[test]
    fn each_primitive_is_the_size_the_rust_reference_gives_on_a_64_bit_target() {
        // The Rust reference's "Primitive data layout" table; usize and isize are 8 bytes on a 64-bit target.
        let rows = [(crate::rust_types::U8, 1), (crate::rust_types::I8, 1), (crate::rust_types::U16, 2), (crate::rust_types::I16, 2), (crate::rust_types::U32, 4), (crate::rust_types::I32, 4), (crate::rust_types::F32, 4), (crate::rust_types::U64, 8), (crate::rust_types::I64, 8), (crate::rust_types::F64, 8), (crate::rust_types::USIZE, 8), (crate::rust_types::ISIZE, 8)];
        for (name, size) in rows {
            assert_eq!(primitive_size(name), Some(size), "{name}");
        }
        assert_eq!(primitive_size(crate::rust_types::BOOL), None);
        assert_eq!(primitive_size("u128"), None);
    }

    #[test]
    fn a_size_is_named_by_its_type_only_when_the_type_is_that_size() {
        assert_eq!(size_text(&value(crate::rust_types::U32), 4), "size_of::<u32>()");
        assert_eq!(size_text(&value(crate::rust_types::U16), 2), "size_of::<u16>()");
        assert_eq!(size_text(&value(crate::rust_types::U32), 8), "8");
        assert_eq!(size_text(&value(crate::rust_types::U16), 4), "4");
        assert_eq!(size_text(&value("Other"), 4), "4");
        assert_eq!(size_text(&value(GUID_ABI), 16), format!("size_of::<{GUID_ABI}>()"));
        assert_eq!(size_text(&structure(24), 24), "size_of::<ThingLayout>()");
        assert_eq!(size_text(&structure(24), 16), "16");
        assert_eq!(size_argument(&value(crate::rust_types::U32), 4), "{ size_of::<u32>() }");
        assert_eq!(size_argument(&value(crate::rust_types::U32), 8), "8");
    }
}

#[cfg(test)]
mod limit_tests {
    /// Returns the value a limit's text (`1 << n`) states, as the emitted code computes it.
    fn shifted(text: &str) -> Option<u64> {
        let (one, shift) = text.split_once(" << ")?;
        (one == "1").then_some(())?;
        1_u64.checked_shl(shift.parse().ok()?)
    }

    /// Returns the text COM's bookkeeping crate defines the constant the limit `path` names as.
    fn defined(path: &str) -> Option<&'static str> {
        let name = path.strip_prefix("wcontainers_component_object_model_direct::")?;
        let template = include_str!("../templates/component-object-model-direct/implementation.rs");
        let line = template.lines().find(|line| line.starts_with(&format!("pub const {name}: usize = ")))?;
        line.split_once(" = ")?.1.strip_suffix(';')
    }

    #[test]
    fn each_limit_is_one_number_in_both_forms() {
        assert_eq!(defined(super::MOST_ELEMENTS).and_then(shifted), Some(super::MOST_ELEMENTS_NUMBER));
        assert_eq!(defined(super::MOST_BYTES).and_then(shifted), Some(super::MOST_BYTES_NUMBER));
        assert_eq!(super::MOST_ELEMENTS_NUMBER, 65_536);
        assert_eq!(super::MOST_BYTES_NUMBER, 16_777_216);
    }
}

#[cfg(test)]
mod mirror_tests {
    use super::{coded_of, fields_by_name, writing};

    /// Checks the fields C reads of three structures as they are laid out, by the names the header gives each.
    ///
    /// A clear value's union and a barrier's have no name, so their members are the structure's own; a barrier's `Type` picks one of them
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_resource_barrier>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_structure_is_laid_out_by_the_names_of_its_header() {
        writing("direct3d-12", |writer| {
            let laid_out: [(&str, &[&str]); 3] = [
                ("D3D12_BOX", &["left", "top", "front", "right", "bottom", "back"]),
                ("D3D12_CLEAR_VALUE", &["Format", "Color", "DepthStencil"]),
                ("D3D12_RESOURCE_BARRIER", &["Type", "Flags", "Transition", "Aliasing", "UAV"]),
            ];
            for (name, fields) in laid_out {
                let coded = coded_of(writer, name);
                let mirrors = writer.mirrors.borrow();
                let mirror = mirrors.iter().find(|mirror| mirror.record == name).unwrap_or_else(|| panic!("no mirror of {name}"));
                assert_eq!((mirror.is_nested, &mirror.name), (false, &coded.mirror), "{name}");
                assert_eq!(fields_by_name(&mirrors, mirror, "").into_iter().map(|(documented, _)| documented).collect::<Vec<_>>(), fields, "{name}");
            }
            assert!(writer.mirrors.borrow().iter().any(|mirror| mirror.is_nested), "the clear value's union is of no structure's own name");
            // Of the barrier alone a value may pick no member, and then none is read; its objects are read from the member picked.
            let codecs = writer.codecs.borrow();
            let read = |name: &str, start: &str| codecs.contains(&format!("pub fn {start}{}", coded_of(writer, name).ident));
            assert_eq!(laid_out.map(|(name, _)| (read(name, "decode_"), read(name, "objects_of_"), read(name, "fill_"))), [(true, false, false), (true, false, false), (true, true, true)]);
        });
    }
}

#[cfg(test)]
mod named_tests {
    use super::{MOST_BYTES, MOST_ELEMENTS, Pointed, Writer, Writes, api_in, direct_alias, limit_number, most_of, times, upper, writing};
    use crate::rust_types;

    #[test]
    fn a_name_is_written_as_rust_has_it() {
        assert_eq!([upper("CreateBuffer"), direct_alias("direct3d-11"), Writer::kind_constant("direct3d_11", "DeviceContext")], ["CREATE_BUFFER", "direct3d_11_direct", "direct3d_11::names::DEVICE_CONTEXT_KIND"]);
        assert_eq!([times("count", "1"), times("count", "4")], ["count", "count * 4"]);
    }

    /// Checks each limit of a field that points at memory: 16 MiB of bytes, 65,536 of any other element.
    #[test]
    fn bytes_have_a_limit_of_their_own() {
        let kinds = [Pointed::Bytes, Pointed::Values { rust: rust_types::U32, size: 4 }];
        assert_eq!(kinds.each_ref().map(most_of), [MOST_BYTES, MOST_ELEMENTS]);
        assert_eq!(kinds.each_ref().map(|kind| limit_number(most_of(kind))), [16_777_216, 65_536]);
    }

    /// Checks what a refused entry writes, as each side names it: null through a pointer out, and zeros of a value's size.
    #[test]
    fn a_refusal_writes_the_same_bytes_in_rust_and_in_c() {
        let writes = [Writes::Nothing, Writes::Null, Writes::Zeros(16)];
        assert_eq!(writes.each_ref().map(Writes::bytes), [None, Some("[u8::MIN; size_of::<usize>()]".to_string()), Some("[u8::MIN; 16]".to_string())]);
        assert_eq!(writes.each_ref().map(Writes::c_size), [None, Some("sizeof(void *)".to_string()), Some("16".to_string())]);
    }

    /// Checks the names of a kind's types: the trait's, and the calling glue's from its own crate and from another's.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_kinds_types_are_named_by_its_own_crate() {
        writing("direct3d-11", |writer| {
            let context = writer.g.kind_named("ID3D11DeviceContext").expect("a kind");
            let from = ["direct3d-11", "direct3d-12"].map(|folder| api_in(writer, folder));
            assert_eq!(writer.kind_type(context, "A"), "<A as direct3d_11::Direct3D11>::DeviceContext");
            assert_eq!(from.map(|from| writer.system_type(context, from)), ["SystemDeviceContext", "direct3d_11_direct::SystemDeviceContext"]);
            assert_eq!(from.map(|from| writer.interfaces_fn(context, from)), ["device_context_interfaces", "direct3d_11_direct::device_context_interfaces"]);
        });
    }
}

#[cfg(test)]
mod count_limit_tests {
    use super::{Glued, MOST_BYTES, MOST_ELEMENTS, Part, ValueForm, bytes_element, count_limit};

    fn u32_value() -> Part {
        Part::Value { c: crate::rust_types::U32.to_string(), rust: crate::rust_types::U32.to_string(), form: ValueForm::Same }
    }

    fn count() -> Part {
        Part::Count { c: crate::rust_types::U32.to_string() }
    }

    fn glued(parts: Vec<Part>, ranges: Vec<super::CountRange>) -> Glued {
        let parts = parts.into_iter().enumerate().map(|(at, part)| (format!("p{at}"), part)).collect();
        Glued { parts, ranges, status: true, returned: None, not_yet: None, returns_pointer: false }
    }

    fn values_in(count: usize, size: u64) -> Part {
        let element = if size == 1 { bytes_element() } else { u32_value() };
        Part::ValuesIn { count, element: Box::new(element), size, optional: false, as_option: false }
    }

    #[test]
    fn a_count_of_bytes_takes_the_byte_limit_and_any_other_the_element_limit() {
        let bytes = glued(vec![count(), values_in(0, 1)], Vec::new());
        assert_eq!(count_limit(&bytes, 0), Some(MOST_BYTES));
        let words = glued(vec![count(), values_in(0, 4)], Vec::new());
        assert_eq!(count_limit(&words, 0), Some(MOST_ELEMENTS));
        let mixed = glued(vec![count(), values_in(0, 1), values_in(0, 4)], Vec::new());
        assert_eq!(count_limit(&mixed, 0), Some(MOST_ELEMENTS));
        let objects = glued(vec![count(), Part::ObjectsIn { count: 0, kinds: vec![0], enum_path: None, optional: true }], Vec::new());
        assert_eq!(count_limit(&objects, 0), Some(MOST_ELEMENTS));
        let out = glued(vec![u32_value(), Part::ObjectsOut { count: 0, kind: 0 }], Vec::new());
        assert_eq!(count_limit(&out, 0), Some(MOST_ELEMENTS));
        let out_bytes = glued(vec![u32_value(), Part::ValuesOut { count: 0, element: Box::new(bytes_element()), size: 1, by_pointer: false }], Vec::new());
        assert_eq!(count_limit(&out_bytes, 0), Some(MOST_ELEMENTS));
        // A list another count counts is none of this one's.
        for other in [values_in(1, 1), Part::ObjectsIn { count: 1, kinds: vec![0], enum_path: None, optional: true }, Part::ObjectsOut { count: 1, kind: 0 }] {
            assert_eq!([0, 1].map(|at| count_limit(&glued(vec![count(), count(), other.clone()], Vec::new()), at).is_some()), [false, true]);
        }
    }

    /// Checks that a count is taken as a `usize` as it is only when C's type of it is `SIZE_T`, a `usize`.
    ///
    /// That holds for a part the trait drops and for a value; any other count is converted, as is a count by pointer.
    #[test]
    fn a_count_is_a_usize_as_it_is_only_when_c_s_type_of_it_is_size_t() {
        let (size, word) = (std::any::type_name::<usize>(), std::any::type_name::<u32>());
        let value = |c: &str| Part::Value { c: c.to_string(), rust: c.to_string(), form: ValueForm::Same };
        let dropped = |c: &str| Part::Count { c: c.to_string() };
        let (kept, converted) = ("Some(n)", "usize::try_from(n).ok()");
        let cases = [(dropped(size), kept), (dropped(word), converted), (value(size), kept), (value(word), converted), (Part::CountByPointer, converted)];
        for (part, wanted) in cases {
            assert_eq!(super::Writer::to_usize(&glued(vec![part], Vec::new()), 0, "n"), wanted);
        }
    }

    #[test]
    fn a_count_of_no_array_or_one_the_header_ranges_under_the_limit_has_none() {
        let none = glued(vec![count(), u32_value()], Vec::new());
        assert_eq!(count_limit(&none, 0), None);
        let ranged = glued(vec![count(), values_in(0, 4)], vec![(0, 32, None, None, Vec::new())]);
        assert_eq!(count_limit(&ranged, 0), None);
        let wide_range = glued(vec![count(), values_in(0, 4)], vec![(0, 1 << 20, None, None, Vec::new())]);
        assert_eq!(count_limit(&wide_range, 0), Some(MOST_ELEMENTS));
        // Another count's range says nothing of this one.
        let other = glued(vec![count(), values_in(0, 4), count(), values_in(2, 4)], vec![(2, 8, None, None, Vec::new())]);
        assert_eq!(count_limit(&other, 0), Some(MOST_ELEMENTS));
        assert_eq!(count_limit(&other, 2), None);
    }
}

#[cfg(test)]
mod by_value_tests {
    use windows_metadata::Type;

    use super::{FOUNDATION, Generator, Writer};
    use crate::metadata::{Field, Record, RecordKind};

    /// Returns a type naming `namespace`.`name`, made from `template`, a named type the metadata holds.
    pub(super) fn named_type(template: &Type, namespace: &str, name: &str) -> Type {
        let mut ty = template.clone();
        if let Type::Name(type_name) = &mut ty {
            type_name.namespace = namespace.to_string();
            type_name.name = name.to_string();
        }
        ty
    }

    /// Returns a record of `kind` with `fields` (name, type) and the nested records `nested`.
    pub(super) fn record(namespace: &str, name: &str, kind: RecordKind, fields: Vec<(&str, Type)>, nested: Vec<Record>) -> Record {
        Record {
            namespace: namespace.to_string(),
            name: name.to_string(),
            kind,
            fields: fields.into_iter().map(|(field, ty)| Field { name: field.to_string(), ty, constant: None, attributes: Vec::new() }).collect(),
            nested,
            attributes: Vec::new(),
            underlying: None,
            packing: None,
        }
    }

    /// Checks that a value passed by its calling convention alone.
    ///
    /// A record of integers only (in arrays, nested records, records it names, and typedefs of a number) as the
    /// unsigned integer of its 1, 2, 4 or 8 bytes; a record holding a float, or of another size, fails; a text typedef
    /// is a pointer to bytes; COM's status by value fails.
    ///
    /// Made up: records of the namespace `Made`, and the Foundation typedefs PSTR and HRESULT as the header declares them.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_value_passes_as_the_integer_of_its_size_only_when_it_holds_no_float() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let mut read = super::super::read_of(&index, &[]);
        let template = read.records.values().flat_map(|r| &r.fields).map(|f| &f.ty).find(|ty| matches!(ty, Type::Name(name) if !name.namespace.is_empty())).cloned().expect("a named field type");
        let made = |name: &str| named_type(&template, "Made", name);
        let nested = |name: &str| named_type(&template, "", name);
        let records = [
            record("Made", "ONE", RecordKind::Struct, vec![("a", Type::U8)], Vec::new()),
            record("Made", "TWO", RecordKind::Struct, vec![("a", Type::U16)], Vec::new()),
            record("Made", "FOUR", RecordKind::Struct, vec![("a", Type::U32)], Vec::new()),
            record("Made", "EIGHT", RecordKind::Struct, vec![("a", Type::U32), ("b", Type::I32)], Vec::new()),
            record("Made", "TWELVE", RecordKind::Struct, vec![("a", Type::U32), ("b", Type::U32), ("c", Type::U32)], Vec::new()),
            record("Made", "FLOATS", RecordKind::Struct, vec![("a", Type::F32), ("b", Type::F32)], Vec::new()),
            record("Made", "ARRAY", RecordKind::Struct, vec![("a", Type::ArrayFixed(Box::new(Type::U32), 2))], Vec::new()),
            record("Made", "FLOAT_ARRAY", RecordKind::Struct, vec![("a", Type::ArrayFixed(Box::new(Type::F32), 2))], Vec::new()),
            record(
                "Made",
                "NESTING",
                RecordKind::Struct,
                vec![("a", nested("INTEGERS")), ("b", Type::U32)],
                vec![record("", "FLOAT", RecordKind::Struct, vec![("a", Type::F32)], Vec::new()), record("", "INTEGERS", RecordKind::Struct, vec![("a", Type::U32)], Vec::new())],
            ),
            record("Made", "NESTING_FLOAT", RecordKind::Struct, vec![("a", nested("FLOAT")), ("b", Type::U32)], vec![record("", "FLOAT", RecordKind::Struct, vec![("a", Type::F32)], Vec::new())]),
            record("Made", "HOLDING", RecordKind::Struct, vec![("a", made("FOUR")), ("b", Type::U32)], Vec::new()),
            record("Made", "NUMBER", RecordKind::Typedef, vec![("Value", Type::I32)], Vec::new()),
            record("Made", "HOLDING_NUMBER", RecordKind::Struct, vec![("a", made("NUMBER")), ("b", Type::U32)], Vec::new()),
            record(FOUNDATION, "PSTR", RecordKind::Typedef, vec![("Value", Type::PtrMut(Box::new(Type::U8), 1))], Vec::new()),
            record(FOUNDATION, crate::metadata::STATUS_TYPE, RecordKind::Typedef, vec![("Value", Type::I32)], Vec::new()),
        ];
        for made_record in records {
            read.records.insert((made_record.namespace.clone(), made_record.name.clone()), made_record);
        }
        let generator = Generator::over(read, &[]).expect("a generator of no API");
        let writer = Writer::new(&generator);
        let holding_a_float = |name: &str| Err(format!("a {name} by value holding a float"));
        let cases = [
            ("ONE", Ok(crate::rust_types::U8.to_string())),
            ("TWO", Ok(crate::rust_types::U16.to_string())),
            ("FOUR", Ok(crate::rust_types::U32.to_string())),
            ("EIGHT", Ok(crate::rust_types::U64.to_string())),
            ("TWELVE", Err("a TWELVE of 12 bytes by value".to_string())),
            ("FLOATS", holding_a_float("FLOATS")),
            ("ARRAY", Ok(crate::rust_types::U64.to_string())),
            ("FLOAT_ARRAY", holding_a_float("FLOAT_ARRAY")),
            ("NESTING", Ok(crate::rust_types::U64.to_string())),
            ("NESTING_FLOAT", holding_a_float("NESTING_FLOAT")),
            ("HOLDING", Ok(crate::rust_types::U64.to_string())),
            ("HOLDING_NUMBER", Ok(crate::rust_types::U64.to_string())),
        ];
        for (name, answer) in cases {
            assert_eq!(writer.by_value_c(&made(name)), answer, "{name}");
        }
        assert_eq!(writer.by_value_c(&named_type(&template, FOUNDATION, "PSTR")), Ok(crate::rust_types::READ_BYTES.to_string()));
        assert_eq!(writer.by_value_c(&named_type(&template, FOUNDATION, crate::metadata::STATUS_TYPE)), Err("a HRESULT by value".to_string()));
    }
}

#[cfg(test)]
mod union_tests {
    use windows_metadata::Type;

    use super::by_value_tests::{named_type, record};
    use super::{Generator, Writer, with_writer_of_no_api};
    use crate::metadata::RecordKind;

    /// Checks that a union is carried only where one member covers every byte another covers.
    ///
    /// Made up, in Direct3D 11's namespace: `PADDED` is a byte and a 32-bit value, which covers bytes 0 and 4 to 7 of 8.
    /// Beside a 16-bit value, byte 1 is the 16-bit value's alone; beside a byte none is; beside a 64-bit value, that one
    /// covers all, though it is declared last.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_union_no_member_of_which_covers_every_byte_is_not_carried() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let mut read = super::super::read_of(&index, apis);
        let namespace = "Windows.Win32.Graphics.Direct3D11";
        let template = read.records.values().flat_map(|r| &r.fields).map(|f| &f.ty).find(|ty| matches!(ty, Type::Name(name) if !name.namespace.is_empty())).cloned().expect("a named field type");
        read.records.insert((namespace.to_string(), "PADDED".to_string()), record(namespace, "PADDED", RecordKind::Struct, vec![("First", Type::U8), ("Word", Type::U32)], Vec::new()));
        let generator = Generator::over(read, apis).expect("a generator of the set");
        let writer = Writer::new(&generator);
        let carried = |name: &str, beside: Type| {
            let union = record(namespace, name, RecordKind::Union, vec![("Padded", named_type(&template, namespace, "PADDED")), ("Beside", beside)], Vec::new());
            writer.codec(&union, "a::Either", &name.to_ascii_lowercase(), name).is_some()
        };
        assert_eq!([carried("HALF", Type::U16), carried("BYTE", Type::U8), carried("LONG", Type::U64)], [false, true, true]);
    }

    /// Checks the test written beside a union: every member alone, then every two of them, the one covering more kept.
    ///
    /// Made up: unions of a 16-bit value `half`, a 32-bit `word` and another, `same`, declared in that order, of all three, of the
    /// first two, and of the first alone, which has no other member to zero and no two to compare.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_unions_test_states_each_member_and_each_two() {
        with_writer_of_no_api(|writer| {
            let members = [("half", Type::U16), ("word", Type::U32), ("same", Type::U32)];
            // The lines after the values' own, each trimmed.
            let stated = |ident: &str, count: usize| -> Vec<String> {
                let union = record("Made", "MADE", RecordKind::Union, members[..count].to_vec(), Vec::new());
                assert!(writer.codec(&union, "a::Made", ident, "Made").is_some(), "{ident}");
                let tests = writer.union_tests.borrow();
                let (_, test) = tests.iter().find(|(of, test)| of == ident && test.contains("_writes_each_member_alone")).expect("the union's test");
                test.lines().skip_while(|line| !line.contains("let one_byte")).skip(1).map(|line| line.trim().to_string()).collect()
            };
            let alone = |member: &str, others: &str| format!("assert_eq!(written(a::Made {{ {member}: full.{member}{others} }}).{member}, full.{member}, \"MADE member {member} alone, of {{bytes:?}}\");");
            let two = |kept: &str, lost: &str, others: &str| format!("assert_eq!(written(a::Made {{ {kept}: full.{kept}, {lost}: ones.{lost}{others} }}).{kept}, full.{kept}, \"MADE {kept} before {lost}\");");
            let each = "for bytes in core::iter::once(pattern).chain((0..SIZE).map(one_byte)) {";
            let whole = "assert_eq!(written(full), full, \"MADE every member, of {bytes:?}\");";
            let ends = ["let zero = decode_three(&[u8::MIN; SIZE]);", each, "let full = decode_three(&bytes);"].map(str::to_string);
            let pairs = ["let full = decode_three(&pattern);", "let ones = decode_three(&[u8::MAX; SIZE]);"].map(str::to_string);
            let three = [
                ends.to_vec(),
                ["half", "word", "same"].map(|member| alone(member, ", ..zero")).to_vec(),
                vec![whole.to_string(), "}".to_string()],
                pairs.to_vec(),
                vec![two("word", "half", ", ..zero"), two("same", "half", ", ..zero"), two("word", "same", ", ..zero"), "}".to_string()],
            ]
            .concat();
            assert_eq!(stated("three", 3), three);
            let of_two = |line: &String| line.replace("decode_three", "decode_two");
            let two_members = [
                ends.iter().map(of_two).collect(),
                ["half", "word"].map(|member| alone(member, ", ..zero")).to_vec(),
                vec![whole.to_string(), "}".to_string()],
                pairs.iter().map(of_two).collect(),
                vec![two("word", "half", ""), "}".to_string()],
            ]
            .concat();
            assert_eq!(stated("two", 2), two_members);
            assert_eq!(stated("one", 1), [each, "let full = decode_one(&bytes);", &alone("half", ""), whole, "}", "}"]);
        });
    }
}

#[cfg(test)]
mod pointed_tests {
    use windows_metadata::Type;

    use super::by_value_tests::record;
    use super::{Pointed, with_writer_of_no_api};
    use crate::metadata::{Attribute, Literal, RecordKind};

    /// Checks that a counted array of C99 bools is no form the glues carry, while one of words is.
    ///
    /// A field pointing at values its `NativeArrayInfo` counts is an array of them by the count field, unless they are C99
    /// bools, which have no byte form.
    ///
    /// Made up: a record of a `u32` count and one pointer, to `u32` values or to C99 bools, which the count counts.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_array_of_c99_bools_is_no_form_the_glues_carry() {
        with_writer_of_no_api(|writer| {
            let counted = |element: Type| {
                let mut made = record("Made", "COUNTED", RecordKind::Struct, vec![("values", Type::PtrConst(Box::new(element), 1)), ("count", Type::U32)], Vec::new());
                made.fields[0].attributes = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_FIELD.to_string(), Literal::Text("count".to_string()))] }];
                made
            };
            let words = counted(Type::U32);
            let found = writer.pointed(&words, &words.fields[0]);
            assert!(matches!(&found, Ok(Some((Pointed::Values { rust, size: 4 }, Some(count)))) if *rust == std::any::type_name::<u32>() && count == "count"));
            let bools = counted(Type::Bool);
            assert!(writer.pointed(&bools, &bools.fields[0]).is_err());
        });
    }
}

#[cfg(test)]
mod made_up_tests {
    use windows_metadata::Type;

    use super::by_value_tests::{named_type, record};
    use super::{FOUNDATION, GUID, GUID_ABI, Generator, Part, ValueForm, Writer, Writes, key};
    use crate::api::{Api, COMPONENT_OBJECT_MODEL, DIRECT3D_11, DIRECT3D_12, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE};
    use crate::metadata::{Attribute, Field, Literal, Method, Param, RecordKind};

    /// Runs `test` with a writer over a generator of `apis`, read from the pinned metadata (`GAC_WINMD`), its records changed by `change` first.
    fn with_changed_writer(apis: &[&Api], change: impl FnOnce(&mut crate::metadata::Namespaces), test: impl FnOnce(&Writer<'_, '_>)) {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let mut read = super::super::read_of(&index, apis);
        change(&mut read);
        let generator = Generator::over(read, apis).expect("a generator of the APIs");
        test(&Writer::new(&generator));
    }

    /// Returns a named field type the metadata holds, to make named types from.
    fn template(read: &crate::metadata::Namespaces) -> Type {
        read.records.values().flat_map(|r| &r.fields).map(|f| &f.ty).find(|ty| matches!(ty, Type::Name(name) if !name.namespace.is_empty())).cloned().expect("a named field type")
    }

    /// Checks that Win32's `BOOL` passes by value as C's `int`, an `i32`, and stands in the trait as a Rust `bool`.
    ///
    /// Made up: `BOOL` as the header declares it, a typedef of an `int`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_win32_bool_passes_as_an_int_and_stands_as_a_bool() {
        let made = |read: &mut crate::metadata::Namespaces| {
            read.records.insert((FOUNDATION.to_string(), "BOOL".to_string()), record(FOUNDATION, "BOOL", RecordKind::Typedef, vec![("Value", Type::I32)], Vec::new()));
        };
        with_changed_writer(&[], made, |writer| {
            let bool_type = named_type(&template(&writer.g.read), FOUNDATION, "BOOL");
            let part = writer.value_part(&bool_type);
            assert!(matches!(&part, Ok(Part::Value { c, rust, form: ValueForm::Bool }) if c == std::any::type_name::<i32>() && rust == std::any::type_name::<bool>()));
        });
    }

    /// Checks that a typedef of a number, or an enumeration, is C's number of its own type in every glue.
    ///
    /// That is by value, in a structure's mirror, and read and written in a structure's bytes; a typedef of a pointer
    /// is a `usize`.
    ///
    /// Made up: in COM's set, typedefs `Made.SMALL` (a `u8`), `Made.COLOR` (a `u32`), `Made.WIDE` (an `i64`) and
    /// `Made.HANDLE` (a pointer), and enumerations `Made.E_U8` (of `u8`) and `Made.E_I64` (of `i64`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_typedef_or_an_enumeration_is_its_own_number_in_every_glue() {
        use std::any::type_name;
        let typedefs = [("SMALL", Type::U8), ("COLOR", Type::U32), ("WIDE", Type::I64), ("HANDLE", Type::PtrMut(Box::new(Type::Void), 1))];
        let enumerations = [("E_U8", Type::U8), ("E_I64", Type::I64)];
        let made = |read: &mut crate::metadata::Namespaces| {
            for (name, ty) in typedefs.clone() {
                read.records.insert(("Made".to_string(), name.to_string()), record("Made", name, RecordKind::Typedef, vec![("Value", ty)], Vec::new()));
            }
            for (name, ty) in enumerations.clone() {
                let mut enumeration = record("Made", name, RecordKind::Enum, Vec::new(), Vec::new());
                enumeration.underlying = Some(ty);
                read.records.insert(("Made".to_string(), name.to_string()), enumeration);
            }
            read.records.insert(("Made".to_string(), "OUTER".to_string()), record("Made", "OUTER", RecordKind::Struct, vec![("a", Type::U32)], Vec::new()));
        };
        let wanted = [("SMALL", type_name::<u8>()), ("COLOR", type_name::<u32>()), ("WIDE", type_name::<i64>()), ("HANDLE", type_name::<usize>()), ("E_U8", type_name::<u8>()), ("E_I64", type_name::<i64>())];
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], made, |writer| {
            let outer = writer.g.read.records.get(&key("Made", "OUTER")).expect("the structure");
            for (name, number) in wanted {
                let ty = named_type(&template(&writer.g.read), "Made", name);
                let part = writer.value_part(&ty);
                assert!(matches!(&part, Ok(Part::Value { c, form: ValueForm::Newtype, .. }) if c == number), "{name}");
                assert_eq!(writer.mirror_type(&ty, outer, "Outer").as_deref(), Some(number), "{name}");
                let read = writer.read_value(&ty, outer, "Outer", "0").unwrap_or_default();
                assert!(read.ends_with(&format!("(get_{number}(bytes, 0))")), "{name}: {read}");
                assert_eq!(writer.write_value(&ty, outer, "Outer", "0", "value"), Some(format!("put_{number}(bytes, 0, value.0);")), "{name}");
            }
        });
    }

    /// Checks that a count is in C's type of it, and that a count of no value form is refused.
    ///
    /// Both hold for a count its array's `NativeArrayInfo` names and for one the descriptor line names.
    ///
    /// Made up: in the Direct3D 12 set, a method counting a `u32` array by an `i32` and by a C99 bool, and
    /// OMSetRenderTargets's descriptor count (`NumRenderTargetDescriptors`) as an `i32` and as a C99 bool.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_count_is_in_its_own_c_type_and_one_of_no_value_form_is_refused() {
        let apis: [&Api; 5] = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11, &DIRECT3D_12];
        with_changed_writer(&apis, |_| {}, |writer| {
            let int = std::any::type_name::<i32>();
            let counted = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_PARAMETER.to_string(), Literal::Integer(0))] }];
            let array = |count: Type| method("M", vec![param("count", count, true, false, Vec::new()), param("pIn", Type::PtrConst(Box::new(Type::U32), 1), true, false, counted.clone())]);
            let signed = writer.glue_of(&array(Type::I32), "IMade::M").expect("glued");
            assert!(matches!(&signed.parts[0].1, Part::Count { c } if c == int));
            assert_eq!(writer.glue_of(&array(Type::Bool), "IMade::M").err(), Some("count: a count of no value form".to_string()));
            let listed = |count: Type| {
                let set = method("OMSetRenderTargets", vec![param("NumRenderTargetDescriptors", count, true, false, Vec::new())]);
                writer.exception_part("ID3D12GraphicsCommandList::OMSetRenderTargets", &set, &set.params[0])
            };
            assert!(matches!(listed(Type::I32), Ok(Some(Part::Count { c })) if c == int));
            assert_eq!(listed(Type::Bool).err(), Some("a count of no value form".to_string()));
        });
    }

    /// Checks that a structure's array is counted only by a field of an unsigned integer of 32 bits or more.
    ///
    /// With any other count field the structure has no byte form.
    ///
    /// Made up: in COM's set, a structure `Made.COUNTED_<n>` of a pointer to `u32` values and the field counting them,
    /// of each integer type.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_structures_array_is_counted_only_by_an_unsigned_field_of_32_bits_or_more() {
        use std::any::type_name;
        let counts = [
            (Type::U8, None),
            (Type::U16, None),
            (Type::U32, Some(type_name::<u32>())),
            (Type::U64, Some(type_name::<u64>())),
            (Type::USize, Some(type_name::<usize>())),
            (Type::I8, None),
            (Type::I16, None),
            (Type::I32, None),
            (Type::I64, None),
            (Type::ISize, None),
        ];
        let made = |read: &mut crate::metadata::Namespaces| {
            for (at, (count, _)) in counts.iter().enumerate() {
                let name = format!("COUNTED_{at}");
                let mut counted = record("Made", &name, RecordKind::Struct, vec![("values", Type::PtrConst(Box::new(Type::U32), 1)), ("count", count.clone())], Vec::new());
                counted.fields[0].attributes = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_FIELD.to_string(), Literal::Text("count".to_string()))] }];
                read.records.insert(("Made".to_string(), name), counted);
            }
        };
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], made, |writer| {
            for (at, (count, wanted)) in counts.iter().enumerate() {
                let coded = writer.codec_of(&key("Made", &format!("COUNTED_{at}")));
                let counted_by = coded.map(|coded| coded.indirect.iter().map(|item| item.count.as_ref().map(|(_, _, c, _)| *c)).collect::<Vec<_>>());
                assert_eq!(counted_by, wanted.map(|c| vec![Some(c)]), "{count:?}");
            }
        });
    }

    /// Checks that a structure holding a structure with a text, by value or in an array, has no byte form.
    ///
    /// An array of a structure with a text crosses in only, counted by a parameter.
    ///
    /// An array of a nested structure is read and written element by element through the nested structure's own byte
    /// form, named after the structure holding it and its namespace, each element passed as the reference it already
    /// is; a nested type the structure does not nest has none.
    ///
    /// Made up: in COM's set, `Made.TEXTED` (a `PSTR`), `Made.HOLDS_TEXT` and `Made.TEXTS` holding it by value and in an
    /// array of two, and `made.up.ARRAY_NESTED` holding an array of two of its nested `ANON` (a `u32`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_held_text_has_no_byte_form_and_a_nested_array_is_coded_by_element() {
        let made_records = |read: &mut crate::metadata::Namespaces| {
            let template = template(read);
            let made = |name: &str| named_type(&template, "Made", name);
            let records = [
                record(FOUNDATION, "PSTR", RecordKind::Typedef, vec![("Value", Type::PtrMut(Box::new(Type::U8), 1))], Vec::new()),
                record("Made", "TEXTED", RecordKind::Struct, vec![("name", named_type(&template, FOUNDATION, "PSTR"))], Vec::new()),
                record("Made", "HOLDS_TEXT", RecordKind::Struct, vec![("a", made("TEXTED"))], Vec::new()),
                record("Made", "TEXTS", RecordKind::Struct, vec![("a", Type::ArrayFixed(Box::new(made("TEXTED")), 2))], Vec::new()),
                record(
                    "made.up",
                    "ARRAY_NESTED",
                    RecordKind::Struct,
                    vec![("a", Type::ArrayFixed(Box::new(named_type(&template, "", "ANON")), 2))],
                    vec![record("", "ANON", RecordKind::Struct, vec![("x", Type::U32)], Vec::new())],
                ),
            ];
            for made_record in records {
                read.records.insert((made_record.namespace.clone(), made_record.name.clone()), made_record);
            }
        };
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], made_records, |writer| {
            assert!(writer.codec_of(&key("Made", "TEXTED")).is_some_and(|coded| coded.texts.len() == 1));
            assert!(writer.codec_of(&key("Made", "HOLDS_TEXT")).is_none());
            assert!(writer.codec_of(&key("Made", "TEXTS")).is_none());
            // An array of TEXTED crosses in only.
            let texted = Type::PtrMut(Box::new(named_type(&template(&writer.g.read), "Made", "TEXTED")), 1);
            let counted = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_PARAMETER.to_string(), Literal::Integer(0))] }];
            let fixed = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_CONSTANT.to_string(), Literal::Integer(2))] }];
            let arrays = method(
                "M",
                vec![
                    param("count", Type::U32, true, false, Vec::new()),
                    param("pIn", texted.clone(), true, false, counted.clone()),
                    param("pOut", texted.clone(), false, true, counted),
                    param("pFixed", texted, true, false, fixed),
                ],
            );
            assert!(matches!(writer.part(&arrays, &arrays.params[1]), Ok(Part::ValuesIn { .. })));
            let refused = Some("a structure holding texts (name) other than in an array in".to_string());
            assert_eq!(writer.part(&arrays, &arrays.params[2]).err(), refused);
            assert_eq!(writer.part(&arrays, &arrays.params[3]).err(), refused);
            let nesting = key("made.up", "ARRAY_NESTED");
            let coded = writer.codec_of(&nesting).expect("a byte form");
            assert_eq!((coded.ident.as_str(), coded.mirror.as_str()), ("made_up_array_nested", "MadeUpArrayNestedLayout"));
            let codecs = writer.codecs.borrow().clone();
            let element = "offset_of!(MadeUpArrayNestedLayout, a) + index * size_of::<MadeUpArrayNestedAnonLayout>()";
            let bytes = format!("&bytes[{element}..{element} + size_of::<MadeUpArrayNestedAnonLayout>()]");
            let read = format!("        a: core::array::from_fn(|index| decode_made_up_array_nested_anon({bytes})),\n");
            let write = format!("    for (index, item) in value.a.iter().enumerate() {{ encode_made_up_array_nested_anon(item, &mut {}); }}\n", &bytes[1..]);
            let nested = "pub fn decode_made_up_array_nested_anon(bytes: &[u8]) -> component_object_model::structures::ArrayNestedAnon {\n";
            assert!(codecs.contains(&read) && codecs.contains(&write) && codecs.contains(nested), "{codecs}");
            let outer = writer.g.read.records.get(&nesting).expect("the structure");
            let missing = named_type(&template(&writer.g.read), "", "MISSING");
            assert_eq!(writer.read_value(&missing, outer, "ArrayNested", "0"), None);
            assert_eq!(writer.write_value(&missing, outer, "ArrayNested", "0", "value"), None);
        });
    }

    /// Checks that a GUID by pointer, in or out, is COM's `Guid` laid out in its 16 bytes, holding no text, field, GPU address, pointer or picked member.
    ///
    /// A GUID by value is COM's `Guid` crossing as its C form.
    ///
    /// Made up: a method `M` taking a `const GUID*` in and a `GUID*` out, and one taking a GUID by value.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_guid_by_pointer_is_the_sixteen_bytes_of_coms_guid() {
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], |_| {}, |writer| {
            let guid = named_type(&template(&writer.g.read), GUID.0, GUID.1);
            let param = |name: &str, ty: Type, is_out: bool| Param { name: name.to_string(), ty, is_in: !is_out, is_out, is_optional: false, attributes: Vec::new() };
            let method = Method {
                name: "M".to_string(),
                return_type: Type::Void,
                params: vec![param("pIn", Type::PtrConst(Box::new(guid.clone()), 1), false), param("pOut", Type::PtrMut(Box::new(guid), 1), true)],
                library: None,
                attributes: Vec::new(),
            };
            let coded_of = |part: Result<Part, String>| match part {
                Ok(Part::StructIn { optional: false, coded } | Part::StructOut { coded }) => Some(coded),
                _ => None,
            };
            let in_and_out: Vec<bool> = method.params.iter().map(|param| matches!(writer.part(&method, param), Ok(Part::StructOut { .. }))).collect();
            assert_eq!(in_and_out, [false, true]);
            for param in &method.params {
                let coded = coded_of(writer.part(&method, param)).expect("a structure");
                assert_eq!((coded.size, coded.mirror.as_str(), coded.ident.as_str(), coded.path.as_str()), (16, "GuidLayout", "guid", "component_object_model::structures::Guid"));
                assert!(coded.texts.is_empty() && coded.fields.is_empty() && coded.addresses.is_empty() && coded.indirect.is_empty() && coded.selected.is_none());
            }
            let by_value = Method { name: "N".to_string(), return_type: Type::Void, params: vec![param("value", named_type(&template(&writer.g.read), GUID.0, GUID.1), false)], library: None, attributes: Vec::new() };
            let value = writer.part(&by_value, &by_value.params[0]);
            assert!(matches!(value, Ok(Part::Value { c, rust, form: ValueForm::Guid }) if c == GUID_ABI && rust == "component_object_model::structures::Guid"));
        });
    }

    /// Checks that the offset of the field that picks a union's member is the field's own, wherever it lies.
    ///
    /// Made up from the Direct3D set: D3D12_RESOURCE_BARRIER has a `u32` before its `Type`, which then lies at 4.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn the_picking_fields_offset_is_its_own() {
        let barrier = key("Windows.Win32.Graphics.Direct3D12", "D3D12_RESOURCE_BARRIER");
        let apis: [&Api; 5] = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11, &DIRECT3D_12];
        let moved = |read: &mut crate::metadata::Namespaces| {
            let record = read.records.get_mut(&barrier).expect("the structure");
            record.fields.insert(0, Field { name: "Before".to_string(), ty: Type::U32, constant: None, attributes: Vec::new() });
        };
        with_changed_writer(&apis, moved, |writer| {
            let at = writer.codec_of(&barrier).and_then(|coded| coded.selected).map(|selected| selected.at);
            assert_eq!(at, Some(4));
        });
    }

    /// Checks that a fixed array is out exactly when the callee writes it.
    ///
    /// Out: one out only, through a const pointer or not, and one in and out through a pointer that is not const. In: one
    /// in only, and one in and out through a const pointer. Made up: in COM's set, a method taking six fixed arrays of four
    /// `u32`s, one for each of those cases.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_fixed_array_is_out_when_the_callee_writes_it() {
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], |_| {}, |writer| {
            let fixed = || vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_CONSTANT.to_string(), Literal::Integer(4))] }];
            let mutable = || Type::PtrMut(Box::new(Type::U32), 1);
            let constant = || Type::PtrConst(Box::new(Type::U32), 1);
            let arrays = method(
                "M",
                vec![
                    param("outMutable", mutable(), false, true, fixed()),
                    param("outConst", constant(), false, true, fixed()),
                    param("bothMutable", mutable(), true, true, fixed()),
                    param("bothConst", constant(), true, true, fixed()),
                    param("inMutable", mutable(), true, false, fixed()),
                    param("inConst", constant(), true, false, fixed()),
                ],
            );
            let out: Vec<Option<bool>> = arrays
                .params
                .iter()
                .map(|param| match writer.part(&arrays, param) {
                    Ok(Part::FixedOut { length: 4, size: 4, .. }) => Some(true),
                    Ok(Part::FixedIn { length: 4, size: 4, .. }) => Some(false),
                    _ => None,
                })
                .collect();
            assert_eq!(out, [Some(true), Some(true), Some(true), Some(false), Some(false), Some(false)]);
        });
    }

    /// Returns a parameter of `ty` named `name`, in or out as `is_in` and `is_out` say, with `attributes`.
    fn param(name: &str, ty: Type, is_in: bool, is_out: bool, attributes: Vec<Attribute>) -> Param {
        Param { name: name.to_string(), ty, is_in, is_out, is_optional: false, attributes }
    }

    /// Returns a method named `name` taking `params` and returning nothing.
    fn method(name: &str, params: Vec<Param>) -> Method {
        Method { name: name.to_string(), return_type: Type::Void, params, library: None, attributes: Vec::new() }
    }

    /// Checks that a refusing entry writes through each pointer out only and not counted.
    ///
    /// Null for an object of the set or not, or for an address (a pointer to a pointer); zeros of a value's size;
    /// nothing through a pointer to void, one in, or one counted.
    ///
    /// Made up: in COM's set, a method out-pointing at IStream (an interface of IUnknown's namespace outside the set), at
    /// IUnknown, at a pointer, at a `u32` and at void, and in-pointing and counted-pointing at a `u32`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_refusal_writes_null_zeros_or_nothing_by_what_a_pointer_out_points_at() {
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], |_| {}, |writer| {
            let com = |name: &str| named_type(&template(&writer.g.read), "Windows.Win32.System.Com", name);
            let to = |ty: Type| Type::PtrMut(Box::new(ty), 1);
            let counted = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_PARAMETER.to_string(), Literal::Integer(0))] }];
            let refused = method(
                "M",
                vec![
                    param("stream", to(com("IStream")), false, true, Vec::new()),
                    param("unknown", to(com("IUnknown")), false, true, Vec::new()),
                    param("address", Type::PtrMut(Box::new(Type::Void), 2), false, true, Vec::new()),
                    param("number", to(Type::U32), false, true, Vec::new()),
                    param("bytes", to(Type::Void), false, true, Vec::new()),
                    param("read", to(Type::U32), true, false, Vec::new()),
                    param("counted", to(Type::U32), false, true, counted),
                ],
            );
            let writes: Vec<(String, Writes)> = writer.refusal(&refused).expect("a refusal").params.into_iter().map(|(name, _, writes)| (name, writes)).collect();
            let expected = [("stream", Writes::Null), ("unknown", Writes::Null), ("address", Writes::Null), ("number", Writes::Zeros(4)), ("bytes", Writes::Nothing), ("read", Writes::Nothing), ("counted", Writes::Nothing)];
            assert!(writes.iter().map(|(name, writes)| (name.as_str(), writes)).eq(expected.iter().map(|(name, writes)| (*name, writes))));
        });
    }

    /// Checks that a Direct3D 12 method reaching a UINT64 no line of src/api.rs judges is refused.
    ///
    /// The UINT64 is a parameter, or a field of a structure the method points at or returns, and is named once.
    ///
    /// Made up: `ID3D12Made::M` taking a UINT64 `Planted` and two pointers to `Made.S`, whose field `Wide` is a UINT64 and whose union without a
    /// name holds a UINT64 `Deep`, and returning a pointer to `Made.T`, which holds a UINT64 `Long` and an `S`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_unjudged_uint64_a_direct3d_12_method_reaches_refuses_it() {
        let made = |read: &mut crate::metadata::Namespaces| {
            let template = template(read);
            let of_its_own = record("", "_Anonymous_e__Union", RecordKind::Union, vec![("Deep", Type::U64)], Vec::new());
            let s = record("Made", "S", RecordKind::Struct, vec![("Wide", Type::U64), (super::UNNAMED, named_type(&template, "", "_Anonymous_e__Union"))], vec![of_its_own]);
            let t = record("Made", "T", RecordKind::Struct, vec![("Long", Type::U64), ("Inner", named_type(&template, "Made", "S"))], Vec::new());
            for made in [s, t] {
                read.records.insert((made.namespace.clone(), made.name.clone()), made);
            }
        };
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], made, |writer| {
            let to = |name: &str| Type::PtrConst(Box::new(named_type(&template(&writer.g.read), "Made", name)), 1);
            let params = vec![param("Planted", Type::U64, true, false, Vec::new()), param("pS", to("S"), true, false, Vec::new()), param("pAgain", to("S"), true, false, Vec::new())];
            let reaching = Method { return_type: to("T"), ..method("M", params) };
            let unjudged = |owner: &str| format!("{owner}: a UINT64 src/api.rs has not judged an address or a number");
            assert_eq!(writer.glue_of(&reaching, "ID3D12Made::M").err(), Some([unjudged("ID3D12Made::M.Planted"), unjudged("S.Wide"), unjudged("S.Deep"), unjudged("T.Long")].join("; ")));
        });
    }

    /// Checks that a pointer the callee writes through is one out only, or in and out to memory that is not const.
    ///
    /// An array it writes is an array out, any other an array in, and an array of void is bytes in or refused out; a
    /// structure both in and out is refused.
    ///
    /// Made up: in COM's set, a method counting `u32` arrays by its first parameter: in to memory that is not const, out
    /// to const memory, in and out to const memory, and in and out to memory that is not const; and one taking a structure
    /// `Made.P` (a `u32`) in and out.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointer_written_through_is_out_only_or_in_and_out_not_const() {
        let made = |read: &mut crate::metadata::Namespaces| {
            let made = record("Made", "P", RecordKind::Struct, vec![("a", Type::U32)], Vec::new());
            read.records.insert((made.namespace.clone(), made.name.clone()), made);
        };
        with_changed_writer(&[&COMPONENT_OBJECT_MODEL], made, |writer| {
            let counted = || vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_PARAMETER.to_string(), Literal::Integer(0))] }];
            let mutable = Type::PtrMut(Box::new(Type::U32), 1);
            let constant = Type::PtrConst(Box::new(Type::U32), 1);
            let arrays = method(
                "M",
                vec![
                    param("count", Type::U32, true, false, Vec::new()),
                    param("inMutable", mutable.clone(), true, false, counted()),
                    param("outConst", constant.clone(), false, true, counted()),
                    param("bothConst", constant, true, true, counted()),
                    param("bothMutable", mutable, true, true, counted()),
                ],
            );
            let out: Vec<bool> = arrays.params[1..].iter().map(|param| matches!(writer.part(&arrays, param), Ok(Part::ValuesOut { .. }))).collect();
            assert_eq!(out, [false, true, false, true]);
            // An array of void is bytes in, and refused out.
            let bytes = method("V", vec![param("count", Type::U32, true, false, Vec::new()), param("pIn", Type::PtrConst(Box::new(Type::Void), 1), true, false, counted()), param("pOut", Type::PtrMut(Box::new(Type::Void), 1), false, true, counted())]);
            assert!(matches!(writer.part(&bytes, &bytes.params[1]), Ok(Part::ValuesIn { size: 1, .. })));
            assert_eq!(writer.part(&bytes, &bytes.params[2]).err(), Some("an array of void out".to_string()));
            let both = || param("pBoth", Type::PtrMut(Box::new(named_type(&template(&writer.g.read), "Made", "P")), 1), true, true, Vec::new());
            assert_eq!(writer.part(&method("N", vec![both()]), &both()).err(), Some("a structure in and out".to_string()));
        });
    }

    /// Checks that the counting rules of a method's parameters, each refusing what it does not carry.
    ///
    /// A count of an array in and out is dropped from the trait; a count by pointer is a UINT; an interface out takes
    /// the nearest GUID by pointer before it as its id; an array out counted by pointer is carried only as the method's
    /// one out; a not-yet line needs a status and no out.
    ///
    /// Made up: in the Direct3D 11 set, methods `M` of COM's set of each shape, and a method `GetData` returning nothing
    /// at Direct3D 11's not-yet line (`ID3D11DeviceContext::GetData`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_counting_rule_of_a_method_refuses_what_it_does_not_carry() {
        let made = |read: &mut crate::metadata::Namespaces| {
            let made = record("Made", "P", RecordKind::Struct, vec![("a", Type::U32)], Vec::new());
            read.records.insert((made.namespace.clone(), made.name.clone()), made);
        };
        let apis: [&Api; 4] = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11];
        with_changed_writer(&apis, made, |writer| {
            let counted = || vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_PARAMETER.to_string(), Literal::Integer(0))] }];
            let template = template(&writer.g.read);
            let structure = Type::PtrConst(Box::new(named_type(&template, "Made", "P")), 1);
            let guid = Type::PtrConst(Box::new(named_type(&template, GUID.0, GUID.1)), 1);
            let glued = |params: Vec<Param>| writer.glue_of(&method("M", params), "IMade::M");
            // A count of an array in and out is no argument of the trait.
            let in_and_out = glued(vec![param("count", Type::U32, true, false, Vec::new()), param("both", Type::PtrConst(Box::new(Type::U32), 1), true, true, counted())]).expect("glued");
            assert!(matches!(&in_and_out.parts[0].1, Part::Count { c } if c == std::any::type_name::<u32>()));
            // A count by pointer of a UINT64.
            let wide = glued(vec![param("pCount", Type::PtrMut(Box::new(Type::U64), 1), true, true, Vec::new()), param("pArray", Type::PtrMut(Box::new(Type::U32), 1), false, true, counted())]);
            assert_eq!(wide.err(), Some("pCount: a count by pointer that is not a UINT".to_string()));
            // The nearest GUID before the interface out, past a structure in.
            let com_out = vec![Attribute { name: crate::metadata::COM_OUT_POINTER.to_string(), arguments: Vec::new() }];
            let asked = glued(vec![param("riid", guid, true, false, Vec::new()), param("pDesc", structure, true, false, Vec::new()), param("ppv", Type::PtrMut(Box::new(Type::Void), 2), false, true, com_out)]).expect("glued");
            assert!(matches!(asked.parts[2].1, Part::InterfaceOut { riid: 0 }));
            // An array out counted by pointer beside another out.
            let beside = glued(vec![
                param("pCount", Type::PtrMut(Box::new(Type::U32), 1), true, true, Vec::new()),
                param("pArray", Type::PtrMut(Box::new(Type::U32), 1), false, true, counted()),
                param("pOther", Type::PtrMut(Box::new(Type::U32), 1), false, true, Vec::new()),
            ]);
            assert_eq!(beside.err(), Some("an array out counted by pointer beside other outs".to_string()));
            let alone = glued(vec![param("pCount", Type::PtrMut(Box::new(Type::U32), 1), true, true, Vec::new()), param("pArray", Type::PtrMut(Box::new(Type::U32), 1), false, true, counted())]).expect("glued");
            assert!(matches!(alone.parts[0].1, Part::CountByPointer) && matches!(alone.parts[1].1, Part::ValuesOut { by_pointer: true, .. }));
            // A not-yet line on a method with no status, or with a status and an out; with a status alone it is carried.
            let not_yet = |return_type: Type, params: Vec<Param>| writer.glue_of(&Method { return_type, ..method("GetData", params) }, "ID3D11DeviceContext::GetData");
            let refused = Some("a not-yet exception line on a method with no status, or with an out-parameter but bytes".to_string());
            let status = || named_type(&template, FOUNDATION, crate::metadata::STATUS_TYPE);
            assert_eq!(not_yet(Type::Void, Vec::new()).err(), refused);
            assert_eq!(not_yet(status(), vec![param("pOut", Type::PtrMut(Box::new(Type::U32), 1), false, true, Vec::new())]).err(), refused);
            assert!(not_yet(status(), Vec::new()).is_ok_and(|glued| glued.status && glued.not_yet.is_some()));
        });
    }

    /// Checks that an object made of an interface several kinds derive is of one of them.
    ///
    /// It is asked for the most derived first (of kinds equally derived, the first found); an array of such objects out
    /// is refused.
    ///
    /// Both hold where the interface is recorded as one of those kinds' own.
    ///
    /// Made up: in the Direct3D 11 set, ID3D11Asynchronous (the base of the counter, of the query and of the query's
    /// predicate, the predicate and the query each of five interfaces and the counter of four) recorded as the counter's
    /// own, and a method making one and handing out an array of them.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_several_kinds_derive_is_asked_for_the_most_derived_first() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis: [&Api; 4] = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11];
        let mut generator = Generator::over(super::super::read_of(&index, &apis), &apis).expect("a generator of the APIs");
        let asynchronous = key("Windows.Win32.Graphics.Direct3D11", "ID3D11Asynchronous");
        let counter = generator.kinds.iter().position(|kind| kind.root.1 == "ID3D11Counter").expect("the counter's kind");
        generator.kind_of.insert(asynchronous.clone(), counter);
        let writer = Writer::new(&generator);
        let interface = Type::PtrMut(Box::new(named_type(&template(&writer.g.read), &asynchronous.0, &asynchronous.1)), 1);
        let made = vec![Attribute { name: crate::metadata::COM_OUT_POINTER.to_string(), arguments: Vec::new() }];
        let counted = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_PARAMETER.to_string(), Literal::Integer(0))] }];
        let handing = method("M", vec![param("count", Type::U32, true, false, Vec::new()), param("ppOne", interface.clone(), false, true, made), param("ppMany", interface, false, true, counted)]);
        let Ok(Part::ObjectOut { kinds, made: true }) = writer.part(&handing, &handing.params[1]) else { panic!("an object made") };
        let roots: Vec<&str> = kinds.iter().map(|&kind| generator.kinds[kind].root.1.as_str()).collect();
        assert_eq!(roots, ["ID3D11Predicate", "ID3D11Query", "ID3D11Counter"]);
        assert_eq!(writer.part(&handing, &handing.params[2]).err(), Some("an array out of objects of several kinds".to_string()));
    }
}
