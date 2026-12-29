//! Writes the crates of one set of APIs: each crate's interface.rs and data files, by the rows of MAPPING.md.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::fmt::Write as _;
use std::path::Path;

use windows_metadata::Type;
use windows_metadata::reader::TypeIndex;

use crate::api::{Api, Exception};
use crate::mapping::Row;
use crate::metadata::{self, ARRAY, BYTES_PARAMETER, COM_OUT_POINTER, COUNT_CONSTANT, COUNT_FIELD, COUNT_PARAMETER, Field, Interface, Literal, MEMORY_SIZE, Method, Param, Record, RecordKind, STATUS_TYPE, attribute_named};
use crate::names::{self, LINE_END, NAME_LIST_SEPARATOR, PATH_SEPARATOR, REFERENCE_SUFFIX, WORD_SEPARATOR};
use crate::rust_types::{self, API_ITSELF, API_OF_AN_OBJECT, API_PARAMETER, GROUP_OPEN, INDENT, LIST_OPEN, RECEIVER, REFERENCE, UNIT};
use crate::tree::{CRATES_FOLDER, HOSTILE_FOLDER, IMPLEMENTATIONS_FOLDER, INTERFACE_FILE, MANIFEST_FILE, RECORDER_FOLDER, RUST_EXTENSION, TESTS_FOLDER};

#[path = "glue.rs"]
mod glue;
#[path = "kinds.rs"]
mod kinds;

/// The tests hand-written beside the generator and copied beside Direct3D 11's recorder.
///
/// They are the hostile tests of the whole APIs' rows and the safe-Rust probes, and reach the recorder through both
/// glues.
const RECORDER_TESTS: &[(&str, &str)] = &[("hostile.rs", include_str!("../harness/whole/hostile.rs")), ("system.rs", include_str!("../harness/whole/system.rs")), ("lending.rs", include_str!("../harness/whole/lending.rs")), ("handed_out.rs", include_str!("../harness/whole/handed_out.rs"))];

/// The guard a test file declares when its tests share the program's counts and must each run alone.
const SERIAL_GUARD: &str = "\nfn serial() -> std::sync::MutexGuard<'static, ()> {\n";

pub const HEADER: &str = "Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.";
/// The metadata's namespace and name of unknwn.h's `IUnknown`.
pub(crate) const UNKNOWN: (&str, &str) = ("Windows.Win32.System.Com", "IUnknown");
pub(crate) const FOUNDATION: &str = "Windows.Win32.Foundation";
/// The type that passes bytes of the caller's with the memory writer that writes them.
pub(crate) const HRESULT_STRUCTURE: &str = "HResult";
/// The end of the name of the type of an object of one of several kinds a method answers.
pub(crate) const OBJECT_OF_KINDS: &str = "Object";
pub(crate) const HELD_BYTES_TYPE: &str = "component_object_model::structures::HeldBytesMut";
/// The type of bytes of the caller's that a method writes, passed with the memory writer that writes them.
pub(crate) const HELD_BYTES: &str = "component_object_model::structures::HeldBytesMut<'_, impl wcontainers_volatile_bytes::VolatileBytesMut>";
const GUID: (&str, &str) = ("System", crate::metadata::GUID_ATTRIBUTE);
/// COM's status codes the glue itself answers with, from the metadata's `Windows.Win32.Foundation`.
const STATUS_CODES: &[&str] = &["S_OK", "S_FALSE", FAILURE, INVALID_ARGUMENT, OUT_OF_MEMORY, "E_NOTIMPL", NO_INTERFACE, NO_POINTER];
pub(crate) const FAILURE: &str = "E_FAIL";
pub(crate) const INVALID_ARGUMENT: &str = "E_INVALIDARG";
pub(crate) const OUT_OF_MEMORY: &str = "E_OUTOFMEMORY";
pub(crate) const NO_INTERFACE: &str = "E_NOINTERFACE";
pub(crate) const NO_POINTER: &str = "E_POINTER";
/// The head of a manifest's packages that only its tests name.
pub(crate) const DEV_DEPENDENCIES: &str = "[dev-dependencies]\n";
const SHARED_ERROR_REASON: &str =
    "every method of a COM interface reports failure as an HRESULT, one to one with the API (MAPPING.md)";

type Key = (String, String);

fn key(namespace: &str, name: &str) -> Key {
    (namespace.to_string(), name.to_string())
}

struct Kind {
    api: usize,
    name: String,
    root: Key,
    /// The newest version: the one member no other member of the chain is a version of.
    newest: Key,
    /// Every interface an object of this kind is: its versions and all their bases.
    ancestors: BTreeSet<Key>,
}

#[derive(Clone, Copy)]
enum Module {
    Structures,
    Enumerations,
    Constants,
    Names,
}

impl Module {
    fn file(self) -> &'static str {
        match self {
            Module::Structures => "structures",
            Module::Enumerations => "enumerations",
            Module::Constants => "constants",
            Module::Names => "names",
        }
    }
}

/// Where a rendering happens: the crate, and how the API's top-level trait is reached from there.
#[derive(Clone, Copy)]
struct At<'s> {
    api: usize,
    /// `Self::Api` inside an interface trait, `Self` inside a top-level trait, `A` inside generic data.
    api_type: &'s str,
}

enum Typedef {
    Bool,
    Status,
    String,
    WideString,
    Newtype,
}

/// The named length of each array of a count the header fixes, by name: length, C name, link.
type NamedLengths = BTreeMap<String, (i128, String, Option<String>)>;

struct Generator<'a> {
    apis: &'a [&'a Api],
    /// Each API's supertraits (src/api.rs `Api::supertraits`), as positions in `apis`.
    supertraits: Vec<Vec<usize>>,
    /// The name of each API's top-level trait, by position in `apis`, for every API with one (`top_names_of`).
    top_names: BTreeMap<usize, &'static str>,
    read: metadata::Namespaces,
    interface_api: BTreeMap<Key, usize>,
    record_api: RefCell<BTreeMap<Key, usize>>,
    record_names: RefCell<HashMap<Key, String>>,
    kinds: Vec<Kind>,
    kind_of: HashMap<Key, usize>,
    trait_names: HashMap<Key, String>,
    rows: RefCell<BTreeMap<Row, usize>>,
    unmapped: RefCell<Vec<String>>,
    needs_ref: RefCell<BTreeSet<Key>>,
    needs_object: RefCell<BTreeSet<Key>>,
    needs_unknown: RefCell<BTreeSet<usize>>,
    generic_memo: RefCell<HashMap<Key, bool>>,
    /// Root interfaces whose subtree's methods never name `Self::Api`, written without that associated type.
    apiless: RefCell<BTreeSet<Key>>,
    /// Per crate, the named length of each array of a count the header fixes: name, length, C name, link.
    lengths: RefCell<BTreeMap<usize, NamedLengths>>,
    /// Every interface's own methods as the metadata has them, before a slice: the C tables keep every entry.
    all_methods: BTreeMap<Key, Vec<Method>>,
    /// Each method's kinds and treatment (src/kinds.rs), once classified.
    classified: RefCell<Option<kinds::Classified>>,
    /// Every ask of the other party the emitted functions make, by value (src/trust.rs).
    asked: RefCell<crate::trust::Ledger>,
    /// The path of the constant of each text of every API's `names` module, by the text, once worked out (`text_path`).
    text_paths: std::cell::OnceCell<HashMap<String, String>>,
    /// The documented name of each constant, and of each id, written into each API's crate.
    constants: RefCell<BTreeMap<usize, Vec<String>>>,
    ids: RefCell<BTreeMap<usize, Vec<String>>>,
    /// The structures each API's interface crate declares.
    structures: RefCell<BTreeMap<usize, Vec<Key>>>,
}

fn alias(api: &Api) -> String {
    names::crate_name(api.folder)
}

fn package(api: &Api) -> String {
    format!("wcontainers-{}", api.folder)
}

/// Where every value the generator writes comes from, for a constant Microsoft documents on no page of its own.
const METADATA_LINK: &str = "https://www.nuget.org/packages/microsoft.windows.sdk.win32metadata/63.0.31";

/// Returns one sentence naming the C item, with Microsoft's page for it, or the metadata's package for a value.
fn doc_line(indent: &str, c_name: &str, link: Option<&str>) -> String {
    match link {
        Some(link) => format!("{indent}/// The header's `{c_name}`, [as Microsoft documents it]({link}).\n"),
        None => format!("{indent}/// The header's `{c_name}`, [as the metadata gives it]({METADATA_LINK}).\n"),
    }
}

fn documentation(attributes: &[metadata::Attribute]) -> Option<String> {
    let attribute = attribute_named(attributes, "Documentation")?;
    match attribute.arguments.first() {
        Some((_, Literal::Text(link))) => Some(link.clone()),
        _ => None,
    }
}

fn integer_argument(attribute: &metadata::Attribute, name: &str) -> Option<i128> {
    attribute.arguments.iter().find_map(|(argument, value)| match value {
        Literal::Integer(value) if argument == name => Some(*value),
        _ => None,
    })
}

fn text_argument(attribute: &metadata::Attribute, name: &str) -> Option<String> {
    attribute.arguments.iter().find_map(|(argument, value)| match value {
        Literal::Text(value) if argument == name => Some(value.clone()),
        _ => None,
    })
}

fn primitive(ty: &Type) -> Option<&'static str> {
    Some(match ty {
        Type::Bool => rust_types::BOOL,
        Type::Char => rust_types::U16,
        Type::I8 => rust_types::I8,
        Type::U8 => rust_types::U8,
        Type::I16 => rust_types::I16,
        Type::U16 => rust_types::U16,
        Type::I32 => rust_types::I32,
        Type::U32 => rust_types::U32,
        Type::I64 => rust_types::I64,
        Type::U64 => rust_types::U64,
        Type::F32 => rust_types::F32,
        Type::F64 => rust_types::F64,
        Type::ISize => rust_types::ISIZE,
        Type::USize => rust_types::USIZE,
        _ => return None,
    })
}

#[cfg(test)]
mod helper_tests {
    use std::collections::HashSet;

    use windows_metadata::Type;

    use super::{enum_integer, integer_argument, literal_text, newtype_integer, pointee, primitive, text_argument, unused_name};
    use crate::metadata::{Attribute, Field, Literal, Record, RecordKind};

    /// Returns a record of `kind` named `Made` with the fields of `types` and the enum integer type `underlying`.
    fn made(kind: RecordKind, types: &[Type], underlying: Option<Type>) -> Record {
        Record {
            namespace: String::new(),
            name: "Made".to_string(),
            kind,
            fields: types.iter().map(|ty| Field { name: "Value".to_string(), ty: ty.clone(), constant: None, attributes: Vec::new() }).collect(),
            nested: Vec::new(),
            attributes: Vec::new(),
            underlying,
            packing: None,
        }
    }

    #[test]
    fn an_enum_is_its_value_field_s_integer_else_c_s_int() {
        let enums = [Some(Type::U8), Some(Type::U32), Some(Type::I64), None].map(|underlying| enum_integer(&made(RecordKind::Enum, &[], underlying)));
        assert_eq!(enums, [std::any::type_name::<u8>(), std::any::type_name::<u32>(), std::any::type_name::<i64>(), std::any::type_name::<i32>()]);
    }

    #[test]
    fn a_typedef_holds_a_pointer_as_usize_and_a_primitive_as_itself() {
        let pointer = Type::PtrMut(Box::new(Type::Void), 1);
        let fields: [&[Type]; 5] = [&[pointer], &[Type::U16], &[Type::I32, Type::U8], &[Type::Void], &[]];
        let held = fields.map(|types| newtype_integer(&made(RecordKind::Typedef, types, None)));
        let usize = std::any::type_name::<usize>();
        assert_eq!(held, [usize, std::any::type_name::<u16>(), std::any::type_name::<i32>(), usize, usize]);
    }

    /// Checks that each primitive of the metadata is the Rust type of its size and sign, and nothing else is one.
    ///
    /// The reference is ECMA-335 II.23.1.16, the element types: a `char` is a UTF-16 code unit.
    #[test]
    fn each_primitive_is_the_rust_type_of_its_size_and_sign() {
        let table = [
            (Type::Bool, crate::rust_types::BOOL),
            (Type::Char, crate::rust_types::U16),
            (Type::I8, crate::rust_types::I8),
            (Type::U8, crate::rust_types::U8),
            (Type::I16, crate::rust_types::I16),
            (Type::U16, crate::rust_types::U16),
            (Type::I32, crate::rust_types::I32),
            (Type::U32, crate::rust_types::U32),
            (Type::I64, crate::rust_types::I64),
            (Type::U64, crate::rust_types::U64),
            (Type::F32, crate::rust_types::F32),
            (Type::F64, crate::rust_types::F64),
            (Type::ISize, crate::rust_types::ISIZE),
            (Type::USize, crate::rust_types::USIZE),
        ];
        for (ty, rust) in table {
            assert_eq!(primitive(&ty), Some(rust), "{ty:?}");
        }
        assert_eq!(primitive(&Type::Void), None);
    }

    /// Checks that a pointer's pointee, its depth and whether it is const; no other type has one.
    #[test]
    fn a_pointer_has_its_pointee_depth_and_constness() {
        let constant = Type::PtrConst(Box::new(Type::U32), 1);
        let mutable = Type::PtrMut(Box::new(Type::U8), 2);
        assert_eq!(pointee(&constant), Some((&Type::U32, 1, true)));
        assert_eq!(pointee(&mutable), Some((&Type::U8, 2, false)));
        assert_eq!(pointee(&Type::U32), None);
    }

    #[test]
    fn a_taken_name_gains_the_fewest_underscores_that_free_it() {
        let mut used = HashSet::new();
        assert_eq!(unused_name("x", &mut used), "x");
        assert_eq!(unused_name("x", &mut used), "x_");
        assert_eq!(unused_name("y", &mut used), "y");
        assert_eq!(unused_name("x", &mut used), "x__");
        let expected: HashSet<String> = ["x", "x_", "y", "x__"].into_iter().map(String::from).collect();
        assert_eq!(used, expected);
    }

    #[test]
    fn an_attribute_argument_is_found_by_its_name() {
        let attribute = Attribute {
            name: "Made".to_string(),
            arguments: vec![
                ("First".to_string(), Literal::Text("one".to_string())),
                ("Second".to_string(), Literal::Text("two".to_string())),
                ("Count".to_string(), Literal::Integer(1)),
                ("Length".to_string(), Literal::Integer(2)),
            ],
        };
        assert_eq!(text_argument(&attribute, "Second").as_deref(), Some("two"));
        assert_eq!(text_argument(&attribute, "Length"), None);
        assert_eq!(integer_argument(&attribute, "Length"), Some(2));
        assert_eq!(integer_argument(&attribute, "Second"), None);
    }

    /// Checks that a literal is written as Rust writes it.
    ///
    /// An integer above 255 is in hexadecimal, any other in decimal (a negative one with its sign); a float of an `f32`
    /// has its suffix; a text is quoted.
    #[test]
    fn a_literal_is_written_as_rust_writes_it() {
        assert_eq!(literal_text(&Literal::Integer(-5), crate::rust_types::I32), "-5");
        assert_eq!(literal_text(&Literal::Integer(255), crate::rust_types::U32), "255");
        assert_eq!(literal_text(&Literal::Integer(256), crate::rust_types::U32), "0x100");
        assert_eq!(literal_text(&Literal::Float(1.5), crate::rust_types::F32), "1.5_f32");
        assert_eq!(literal_text(&Literal::Float(1.5), crate::rust_types::F64), "1.5");
        assert_eq!(literal_text(&Literal::Text("a".to_string()), "&str"), "\"a\"");
        assert_eq!(literal_text(&Literal::Bool(true), crate::rust_types::BOOL), "true");
    }
}

/// Returns the lifetime a structure holding an object borrows it for: its own (`'a`) inside a structure, which is written over the API as `A`.
///
/// The call's (`'_`) in a signature.
fn lifetime(at: At<'_>) -> &'static str {
    if at.api_type == API_PARAMETER { "'a" } else { "'_" }
}

fn named(ty: &Type) -> Option<Key> {
    match ty {
        Type::Name(name) => Some(key(&name.namespace, &name.name)),
        _ => None,
    }
}

fn pointee(ty: &Type) -> Option<(&Type, usize, bool)> {
    match ty {
        Type::PtrConst(inner, depth) => Some((inner, *depth, true)),
        Type::PtrMut(inner, depth) => Some((inner, *depth, false)),
        _ => None,
    }
}

fn literal_text(value: &Literal, rust_type: &str) -> String {
    match value {
        Literal::Integer(value) if *value > 0xff => format!("{value:#x}"),
        Literal::Integer(value) => format!("{value}"),
        Literal::Float(value) if rust_type == rust_types::F32 => format!("{:?}_f32", *value as f32),
        Literal::Float(value) => format!("{value:?}"),
        Literal::Text(text) => format!("{text:?}"),
        Literal::Bool(value) => format!("{value}"),
    }
}

/// Returns the type a newtype holds its typedef's one field as: `usize` for a pointer, else its primitive; none for any other.
fn newtype_inner(field: &Field) -> Option<&'static str> {
    match pointee(&field.ty) {
        Some(_) => Some(rust_types::USIZE),
        None => primitive(&field.ty),
    }
}

/// Returns the C integer type of the enum `record` as Rust names it.
///
/// It is the type of its `value__` field (ECMA-335 II.14.3), else C's `int` (C11 6.7.2.2), `i32`.
fn enum_integer(record: &Record) -> &'static str {
    record.underlying.as_ref().and_then(primitive).unwrap_or(rust_types::I32)
}

/// Returns the C type of the typedef `record`'s one field as Rust names it (`newtype_inner`), else `usize`.
fn newtype_integer(record: &Record) -> &'static str {
    record.fields.first().and_then(newtype_inner).unwrap_or(rust_types::USIZE)
}

/// Returns the Rust name of a record nested in another: the outer record's Rust name and the member's name.
fn nested_name(outer: &str, nested: &str) -> String {
    let cleaned = nested.trim_start_matches(WORD_SEPARATOR).trim_end_matches("_e__Union").trim_end_matches("_e__Struct");
    format!("{outer}{}", names::pascal_case_of_upper_snake(cleaned))
}

/// Returns `base` followed by the fewest `_` that make a name `used` does not hold, which is added to `used`.
///
/// One of the first `used.len() + 1` candidates is always free, so the search is bounded.
fn unused_name(base: &str, used: &mut HashSet<String>) -> String {
    let name = (0..=used.len()).map(|underscores| format!("{base}{}", "_".repeat(underscores))).find(|name| !used.contains(name)).unwrap_or_default();
    used.insert(name.clone());
    name
}

/// Returns the interfaces a type names, through pointers.
fn named_interface(ty: &Type, read: &metadata::Namespaces) -> Option<Key> {
    let inner = pointee(ty).map_or(ty, |(inner, _, _)| inner);
    named(inner).filter(|k| read.interfaces.contains_key(k))
}

/// Cuts each sliced API down to the methods and exports it names, and the interfaces those need.
///
/// The interfaces that hold them, the ones their parameters name, and every base of those.
fn slice(apis: &[&Api], read: &mut metadata::Namespaces, interface_api: &mut BTreeMap<Key, usize>) {
    if apis.iter().all(|api| api.only.is_empty()) {
        return;
    }
    let sliced = |position: usize| !apis[position].only.is_empty();
    for (interface_key, &position) in interface_api.iter() {
        if !sliced(position) {
            continue;
        }
        let only = apis[position].only;
        if let Some(interface) = read.interfaces.get_mut(interface_key) {
            interface.methods.retain(|method| only.contains(&names::path(&interface_key.1, &method.name).as_str()));
        }
    }
    let mut keep: BTreeSet<Key> = BTreeSet::new();
    let mut pending: Vec<Key> = Vec::new();
    for (interface_key, &position) in interface_api.iter() {
        let interface = &read.interfaces[interface_key];
        if !sliced(position) || !interface.methods.is_empty() {
            pending.push(interface_key.clone());
        }
    }
    for ((namespace, _), function) in &read.functions {
        let owner = apis.iter().position(|api| api.namespaces.contains(&namespace.as_str()));
        if owner.is_some_and(|position| apis[position].only.contains(&function.name.as_str())) {
            pending.extend(function.params.iter().filter_map(|param| named_interface(&param.ty, read)));
        }
    }
    while let Some(interface_key) = pending.pop() {
        if !keep.insert(interface_key.clone()) {
            continue;
        }
        let Some(interface) = read.interfaces.get(&interface_key) else { continue };
        pending.extend(interface.base.iter().cloned());
        for method in &interface.methods {
            pending.extend(method.params.iter().filter_map(|param| named_interface(&param.ty, read)));
        }
    }
    interface_api.retain(|interface_key, position| !sliced(*position) || keep.contains(interface_key));
}

/// Returns the newest version of a chain of versions, or a failure naming each newest where the chain branches.
///
/// It is the one member of `members` no other member is a version of (`has_version`); two such members fail the
/// generator, since a kind is bound by one newest interface.
fn newest_of(members: &[Key], has_version: impl Fn(&Key) -> bool) -> Result<Key, String> {
    let newest: Vec<&Key> = members.iter().filter(|member| !has_version(member)).collect();
    match newest.as_slice() {
        [one] => Ok((*one).clone()),
        _ => Err(format!("KIND: {} newest versions ({}); a kind is one chain of versions", newest.len(), newest.iter().map(|key| key.1.as_str()).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR))),
    }
}

#[cfg(test)]
mod newest_tests {
    use super::{key, newest_of};

    /// Checks that a chain A, A1, A2 has the newest version A2; one that branches fails, naming both newest.
    ///
    /// It branches where A2 and A3 are both versions of A1, neither of the other.
    #[test]
    fn a_kind_has_one_newest_version_and_a_branching_chain_fails() {
        let members = [key("N", "A"), key("N", "A1"), key("N", "A2")];
        let versioned = ["A", "A1"];
        assert_eq!(newest_of(&members, |member| versioned.contains(&member.1.as_str())), Ok(key("N", "A2")));
        let branching = [key("N", "A"), key("N", "A1"), key("N", "A2"), key("N", "A3")];
        assert_eq!(
            newest_of(&branching, |member| versioned.contains(&member.1.as_str())),
            Err("KIND: 2 newest versions (A2, A3); a kind is one chain of versions".to_string())
        );
    }
}

/// Returns the metadata of the APIs `apis`, read from `index`, every structure returned by value moved to a pointer parameter.
///
/// It is their namespaces, those they reference, and IUnknown's.
fn read_of(index: &TypeIndex, apis: &[&Api]) -> metadata::Namespaces {
    let mut namespaces: Vec<&str> = vec![UNKNOWN.0];
    for api in apis {
        namespaces.extend(api.namespaces);
        namespaces.extend(api.referenced_namespaces);
    }
    // (A namespace named twice is read once: `metadata::read` asks only whether a type's namespace is among them.)
    let mut read = metadata::read(index, &namespaces);
    returned_structures_through_pointers(&mut read);
    read
}

/// Returns the position in `apis` of the API whose crate holds the constant of that key: a status code is COM's, which is the first.
fn api_of_constant(apis: &[&Api], key: &Key) -> Option<usize> {
    let is_a_status = key.0 == FOUNDATION && STATUS_CODES.contains(&key.1.as_str());
    if is_a_status { Some(0) } else { apis.iter().position(|api| holds_data(api, key)) }
}

/// Returns whether the crate of `api` holds the constant or structure of that namespace and name: not one of a library it leaves out.
fn holds_data(api: &Api, (namespace, name): &Key) -> bool {
    api.namespaces.contains(&namespace.as_str()) && !api.left_out_data.iter().any(|start| name.starts_with(start))
}

/// Returns each API's supertraits as positions in `apis`, in its order.
///
/// It fails where one names an API not among them, names itself, or names one API twice: each supertrait is another
/// API's top-level trait, named once.
fn supertraits_of(apis: &[&Api]) -> Result<Vec<Vec<usize>>, String> {
    apis.iter()
        .map(|api| {
            let mut positions = Vec::new();
            for folder in api.supertraits {
                if *folder == api.folder {
                    return Err(format!("SUPERTRAIT: {folder} extends itself"));
                }
                let position = apis
                    .iter()
                    .position(|other| other.folder == *folder)
                    .ok_or_else(|| format!("SUPERTRAIT: {} extends {folder}, which is not written with it", api.folder))?;
                if positions.contains(&position) {
                    return Err(format!("SUPERTRAIT: {} extends {folder} twice", api.folder));
                }
                positions.push(position);
            }
            Ok(positions)
        })
        .collect()
}

/// Returns the name of each API's top-level trait, by position in `apis`, for every API with one.
///
/// It fails where an API with none (COM's) holds an interface of the set, or is named as a supertrait.
///
/// An interface's trait names its API's top-level trait (`type Api`), as do the API's object kinds (chains of its
/// interfaces) and each API extending it, so every path to a top-level trait the generator writes has its name.
fn top_names_of(apis: &[&Api], supertraits: &[Vec<usize>], interface_api: &BTreeMap<Key, usize>) -> Result<BTreeMap<usize, &'static str>, String> {
    let mut names = BTreeMap::new();
    for (position, api) in apis.iter().enumerate() {
        if let Some(name) = api.top_trait {
            names.insert(position, name);
            continue;
        }
        if let Some((interface_key, _)) = interface_api.iter().find(|(_, held)| **held == position) {
            return Err(format!("TOP: {} holds {} but has no top-level trait", api.folder, interface_key.1));
        }
        if let Some(extending) = supertraits.iter().position(|named| named.contains(&position)) {
            return Err(format!("TOP: {} extends {}, which has no top-level trait", apis[extending].folder, api.folder));
        }
    }
    Ok(names)
}

/// The selected-union line of a structure (src/api.rs `Exception::Selected`).
///
/// Its picking field, its union field, and each value with the member it picks.
pub(crate) type SelectedLine = (&'static str, &'static str, Vec<(i32, &'static str)>);

impl<'a> Generator<'a> {
    /// Returns a generator over the APIs `apis` of the metadata `read` (`read_of`).
    ///
    /// It fails where a chain of interface versions branches.
    fn over(mut read: metadata::Namespaces, apis: &'a [&'a Api]) -> Result<Generator<'a>, String> {
        let supertraits = supertraits_of(apis)?;
        let mut interface_api = BTreeMap::new();
        let mut record_api = BTreeMap::new();
        for (position, api) in apis.iter().enumerate() {
            for (interface_key, interface) in &read.interfaces {
                if api.namespaces.contains(&interface.namespace.as_str()) && !api.left_out.contains(&interface.name.as_str()) {
                    interface_api.insert(interface_key.clone(), position);
                }
            }
            for (record_key, record) in &read.records {
                if holds_data(api, record_key) && record.kind != RecordKind::Delegate {
                    record_api.insert(record_key.clone(), position);
                }
            }
        }
        let all_methods: BTreeMap<Key, Vec<Method>> = read.interfaces.iter().map(|(k, i)| (k.clone(), i.methods.clone())).collect();
        slice(apis, &mut read, &mut interface_api);
        let top_names = top_names_of(apis, &supertraits, &interface_api)?;
        let mut trait_names = HashMap::new();
        for (interface_key, &position) in &interface_api {
            let api = apis[position];
            trait_names.insert(interface_key.clone(), names::strip_first(&interface_key.1, api.interface_prefixes).to_string());
        }
        let mut generator = Generator {
            apis,
            supertraits,
            top_names,
            read,
            interface_api,
            record_api: RefCell::new(record_api),
            record_names: RefCell::new(HashMap::new()),
            kinds: Vec::new(),
            kind_of: HashMap::new(),
            trait_names,
            rows: RefCell::new(BTreeMap::new()),
            unmapped: RefCell::new(Vec::new()),
            needs_ref: RefCell::new(BTreeSet::new()),
            needs_object: RefCell::new(BTreeSet::new()),
            needs_unknown: RefCell::new(BTreeSet::new()),
            generic_memo: RefCell::new(HashMap::new()),
            apiless: RefCell::new(BTreeSet::new()),
            lengths: RefCell::new(BTreeMap::new()),
            all_methods,
            classified: RefCell::new(None),
            asked: RefCell::new(crate::trust::Ledger::default()),
            text_paths: std::cell::OnceCell::new(),
            constants: RefCell::default(),
            ids: RefCell::default(),
            structures: RefCell::default(),
        };
        generator.find_kinds()?;
        Ok(generator)
    }

    fn is_version(&self, interface: &Interface) -> bool {
        let Some(base) = &interface.base else { return false };
        if !self.interface_api.contains_key(base) {
            return false;
        }
        let trimmed = interface.name.trim_end_matches(|c: char| c.is_ascii_digit());
        trimmed.len() < interface.name.len() && trimmed == base.1.trim_end_matches(|c: char| c.is_ascii_digit())
    }

    fn root_of(&self, interface_key: &Key) -> Key {
        let mut current = interface_key.clone();
        while let Some(interface) = self.read.interfaces.get(&current) {
            if !self.is_version(interface) {
                break;
            }
            match &interface.base {
                Some(base) => current = base.clone(),
                None => break,
            }
        }
        current
    }

    /// Returns the interface of the set's crates of the documented name `name`.
    fn interface_named(&self, name: &str) -> Option<&Key> {
        self.interface_api.keys().find(|key| key.1 == name)
    }

    /// Returns the kind of the objects of the interface `name`.
    fn kind_named(&self, name: &str) -> Option<usize> {
        self.interface_named(name).and_then(|key| self.kind_of.get(key)).copied()
    }

    /// Returns the kinds of object of the API at `api`, in order.
    fn kinds_of(&self, api: usize) -> impl Iterator<Item = usize> {
        self.kinds.iter().enumerate().filter(move |(_, kind)| kind.api == api).map(|(at, _)| at)
    }

    /// Returns the name of the trait of the interface `name`.
    fn trait_named(&self, name: &str) -> Option<&str> {
        self.trait_names.iter().find(|(key, _)| key.1 == name).map(|(_, of)| of.as_str())
    }

    /// Returns the structure the parameter `param` of the method at `place` points at.
    fn described_by(&self, place: &str, param: &str) -> Option<Key> {
        let (interface, name) = place.split_once(PATH_SEPARATOR)?;
        let method = self.read.interfaces.get(self.interface_named(interface)?)?.methods.iter().find(|method| method.name == name)?;
        named(pointee(&method.params.iter().find(|of| of.name == param)?.ty)?.0)
    }

    /// Returns the interfaces of other kinds an object of `kind` answers (src/api.rs `faces_of`), each by its key, in that order.
    ///
    /// A face naming no interface of the set's crates (one a slice left out) is not answered.
    fn face_keys(&self, kind: &Kind) -> Vec<Key> {
        self.apis[kind.api].faces_of(&kind.root.1).into_iter().filter_map(|face| self.interface_named(face).cloned()).collect()
    }

    fn bases_of(&self, interface_key: &Key) -> Vec<Key> {
        let mut chain = vec![interface_key.clone()];
        let mut current = interface_key.clone();
        while let Some(base) = self.read.interfaces.get(&current).and_then(|interface| interface.base.clone()) {
            chain.push(base.clone());
            current = base;
        }
        chain
    }

    /// Returns the first interface of a chain of bases that is in one of the set's crates.
    fn chain_root(&self, interface_key: &Key) -> Key {
        self.bases_of(interface_key).into_iter().filter(|base| self.interface_api.contains_key(base)).last().unwrap_or_else(|| interface_key.clone())
    }

    /// Returns the bound by the interface `interface_key` of an associated type of API `api`'s top-level trait.
    ///
    /// It is the interface's trait, bound to the API where its chain names one.
    fn bound_of(&self, interface_key: &Key, api: usize) -> String {
        format!("{}{}", self.trait_path(interface_key, api), self.api_binding(interface_key))
    }

    fn api_binding(&self, interface_key: &Key) -> &'static str {
        if self.apiless.borrow().contains(&self.chain_root(interface_key)) { "" } else { "<Api = Self>" }
    }

    /// Names the length of an array whose count the header fixes, as a constant of the crate.
    fn length_constant(&self, at: At<'_>, method: &Method, param: &Param, length: i128, place: &str) -> String {
        let owner = place.split(PATH_SEPARATOR).next().unwrap_or("");
        let trait_name = self.trait_named(owner).unwrap_or_default();
        let name = format!(
            "{}_{}_{}_LENGTH",
            names::snake_case(trait_name).to_ascii_uppercase(),
            names::snake_case(&method.name).to_ascii_uppercase(),
            names::value_name(&param.name).trim_end_matches(WORD_SEPARATOR).to_ascii_uppercase()
        )
        .trim_start_matches(WORD_SEPARATOR)
        .to_string();
        let c_name = format!("{}({})", place.split(GROUP_OPEN).next().unwrap_or(place), param.name);
        self.lengths.borrow_mut().entry(at.api).or_default().insert(name.clone(), (length, c_name, documentation(&method.attributes)));
        format!("crate::constants::{name}")
    }

    fn find_kinds(&mut self) -> Result<(), String> {
        let mut roots: BTreeMap<Key, Vec<Key>> = BTreeMap::new();
        for interface_key in self.interface_api.keys() {
            let api = self.apis[self.interface_api[interface_key]];
            let root = self.root_of(interface_key);
            if api.abstract_bases.contains(&root.1.as_str()) {
                continue;
            }
            roots.entry(root).or_default().push(interface_key.clone());
        }
        for (root, members) in roots {
            // A member another member names as its base has a newer version: every member's base in the chain is one it
            // is a version of (`root_of` follows only versions).
            let newest = newest_of(&members, |member| members.iter().any(|other| self.read.interfaces[other].base.as_ref() == Some(member)))?;
            let ancestors: BTreeSet<Key> = self.bases_of(&newest).into_iter().collect();
            let index = self.kinds.len();
            for member in &members {
                self.kind_of.insert(member.clone(), index);
            }
            self.kinds.push(Kind {
                api: self.interface_api[&root],
                name: self.trait_names[&root].clone(),
                root,
                newest,
                ancestors,
            });
        }
        Ok(())
    }

    /// Returns the interfaces of the set an object of kind `kind` is: its newest version, then each of its bases in the set.
    fn kind_traits(&self, kind: &Kind) -> Vec<Key> {
        self.bases_of(&kind.newest).into_iter().filter(|base| self.interface_api.contains_key(base)).collect()
    }

    fn count(&self, row: Row) {
        *self.rows.borrow_mut().entry(row).or_default() += 1;
    }

    fn unmapped(&self, row: Row, what: String) {
        self.count(row);
        self.unmapped.borrow_mut().push(what);
    }

    /// Returns the name of API `api`'s top-level trait.
    ///
    /// It is asked only for an API that holds an interface or is a supertrait, which has one (`top_names_of`).
    fn top_name(&self, api: usize) -> &'static str {
        self.top_names[&api]
    }

    /// Returns the path of API `api`'s top-level trait inside its own interface crate.
    fn own_top_path(&self, api: usize) -> String {
        format!("crate::{}", self.top_name(api))
    }

    /// Returns the path of API `api`'s top-level trait from any other crate: through its interface crate's name.
    fn outside_top_path(&self, api: usize) -> String {
        names::path(&alias(self.apis[api]), self.top_name(api))
    }

    /// Returns the path of API `api`'s top-level trait written in API `from`'s interface crate.
    fn top_path(&self, api: usize, from: usize) -> String {
        if api == from { self.own_top_path(api) } else { self.outside_top_path(api) }
    }

    fn trait_path(&self, interface_key: &Key, from: usize) -> String {
        let api = self.interface_api[interface_key];
        let name = &self.trait_names[interface_key];
        if api == from { format!("crate::{name}") } else { format!("{}::{name}", alias(self.apis[api])) }
    }

    fn kind_type(&self, kind: usize, at: At<'_>) -> String {
        let kind = &self.kinds[kind];
        format!("<{} as {}>::{}", at.api_type, self.top_path(kind.api, at.api), kind.name)
    }

    /// Returns the type of an `IUnknown*` of no kind of the set: COM's `Foreign`.
    fn unknown_type(&self, at: At<'_>) -> String {
        self.data_path(0, Module::Structures, "Foreign", at.api)
    }

    /// Returns every exception line of the set's APIs.
    fn exceptions(&self) -> impl Iterator<Item = &'static Exception> + '_ {
        self.apis.iter().flat_map(|api| api.exceptions.iter())
    }

    /// Returns the holds of every pin of `method` in the set's APIs (src/api.rs).
    fn holds_of(&self, method: &str) -> Vec<&'static crate::api::Hold> {
        self.apis.iter().flat_map(|api| api.pins.iter()).filter(|pin| pin.method == method).map(|pin| &pin.hold).collect()
    }

    /// Returns the calling glue's treatment of a method (src/kinds.rs), once classified.
    fn treatment(&self, method: &str) -> Option<kinds::Treatment> {
        self.classified.borrow().as_ref().and_then(|classified| classified.treatments.get(method).cloned())
    }

    /// Returns the checks of enumeration values on a method's parameters passed by value (src/kinds.rs).
    fn value_rules(&self, method: &str) -> Vec<kinds::ValueRule> {
        self.classified.borrow().as_ref().and_then(|classified| classified.rules.get(method).cloned()).unwrap_or_default()
    }

    /// Returns the initial-data exception line of a method's parameter, if any.
    fn initial_data(&self, method: &str, param: &str) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::InitialData { method: m, param: p, .. } if *m == method && *p == param))
    }

    /// Returns the lent-memory exception line of a method, if any.
    fn lent_of(&self, method: &str) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::Lent { method: m, .. } if *m == method))
    }

    /// Returns the Mapped line (src/api.rs `Exception::Mapped`) whose Map or whose Unmap `place` is, if any.
    fn mapped_line_of(&self, place: &str) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::Mapped { method, until, .. } if *method == place || *until == place))
    }

    /// Returns whether `place`'s parameter `param` is the `void**` through which the Mapped line's Map lends memory.
    fn mapped_data(&self, place: &str, param: &str) -> bool {
        self.exceptions().any(|e| matches!(e, Exception::Mapped { method, data, .. } if *method == place && *data == param))
    }

    /// Returns the lent-memory exception line whose record is this one, if any.
    fn lent_record(&self, record: &str) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::Lent { record: r, .. } if *r == record))
    }

    /// Returns whether `record.field` is the read-only bytes of an initial-data exception line.
    fn initial_bytes_field(&self, record: &str, field: &str) -> bool {
        self.exceptions().any(|e| matches!(e, Exception::InitialData { record: r, bytes, .. } if *r == record && *bytes == field))
    }

    /// Returns the length field of `record`'s bytes field `field` (src/api.rs `Exception::BytesField`), when it is one.
    fn bytes_field(&self, record: &str, field: &str) -> Option<&'static str> {
        self.exceptions().find_map(|e| match e {
            Exception::BytesField { record: r, field: f, length } if (*r, *f) == (record, field) => Some(*length),
            _ => None,
        })
    }

    /// Returns whether `record`'s text field `field` may be null (src/api.rs `Exception::TextOrNull`): its Rust form an `Option`.
    pub(crate) fn text_or_null(&self, record: &str, field: &str) -> bool {
        self.exceptions().any(|e| matches!(e, Exception::TextOrNull { record: r, field: f } if (*r, *f) == (record, field)))
    }

    /// Returns the selected-union line of `record` (src/api.rs `Exception::Selected`).
    ///
    /// Its picking field, its union field, and each value with the member it picks.
    pub(crate) fn selected(&self, record: &str) -> Option<SelectedLine> {
        self.exceptions().find_map(|e| match e {
            Exception::Selected { record: r, selector, union, members } if *r == record => {
                let picked = members.iter().map(|member| Some((self.picked_by(r, selector, member)?, *member))).collect::<Option<_>>()?;
                Some((*selector, *union, picked))
            }
            _ => None,
        })
    }

    /// Returns the value of `record`'s field `selector` that picks the union's field `member`: the constant of its name in the field's enumeration.
    fn picked_by(&self, record: &str, selector: &str, member: &str) -> Option<i32> {
        let field = self.read.records.values().find(|of| of.name == record)?.fields.iter().find(|field| field.name == selector)?;
        let enumeration = self.read.records.get(&named(&field.ty)?)?;
        let name = names::enumerator(&enumeration.name, member);
        match enumeration.fields.iter().find(|field| field.name == name)?.constant {
            Some(Literal::Integer(value)) => i32::try_from(value).ok(),
            _ => None,
        }
    }

    /// Returns whether `record`'s field `field` is left out of its Rust form.
    ///
    /// The length of a bytes field (an exception line), or the count of exactly one array field (its `NativeArrayInfo`
    /// names it), which the `Vec`'s length is.
    fn dropped_field(&self, record: &Record, field: &str) -> bool {
        if self.exceptions().any(|e| matches!(e, Exception::BytesField { record: r, length, .. } if *r == record.name && *length == field)) {
            return true;
        }
        record
            .fields
            .iter()
            .filter(|f| matches!(pointee(&f.ty), Some((_, 1, _))) && attribute_named(&f.attributes, ARRAY).and_then(|a| text_argument(a, COUNT_FIELD)).is_some_and(|count| count == field))
            .count()
            == 1
    }

    /// Returns the count-range exception line of a method's count parameter, if any.
    fn count_range(&self, method: &str, count: &str) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::CountRange { method: m, count: c, .. } if *m == method && *c == count))
    }

    /// Returns the status a method answers while what it is asked for is not ready (a not-yet exception line), if any.
    fn not_yet_of(&self, method: &str) -> Option<i32> {
        self.exceptions().find_map(|e| match e {
            Exception::NotYet { method: m, not_yet } if *m == method => Some(*not_yet),
            _ => None,
        })
    }

    /// Returns the upload exception line of a method whose bytes are this parameter, if any.
    fn upload_of(&self, method: &str, param: &str) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::Upload { method: m, bytes, .. } if *m == method && *bytes == param))
    }

    /// Returns the bound-object exception line of a method, if any.
    fn bound_object(&self, method: &str) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::BoundObject { method: m, .. } if *m == method))
    }

    /// Returns the (heap, index) descriptor line of the set, if any (src/api.rs `Exception::Descriptors`).
    fn descriptors_line(&self) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::Descriptors { .. }))
    }

    /// Returns what the descriptor line says of a method's parameter, if it is a descriptor.
    ///
    /// It is the heap's type, the list (count, range flag, most), and whether it is a GPU descriptor (src/api.rs
    /// `Exception::DescriptorOf`).
    #[allow(clippy::type_complexity, reason = "the line's own fields")]
    fn descriptor_of(&self, method: &str, param: &str) -> Option<(i32, Option<(&'static str, &'static str, &'static str)>, bool)> {
        self.exceptions().find_map(|e| match e {
            Exception::DescriptorOf { method: m, param: p, heap_type, list, gpu } if *m == method && *p == param => Some((*heap_type, *list, *gpu)),
            _ => None,
        })
    }

    /// Returns which member of a list of descriptors a method's parameter is, if it is one.
    ///
    /// The count and the range flag are dropped from the trait: the list's length is its slice's.
    fn descriptor_list_member(&self, method: &str, param: &str) -> Option<ListMember> {
        self.exceptions().find_map(|e| match e {
            Exception::DescriptorOf { method: m, list: Some((count, range, _)), .. } if *m == method => {
                if *count == param {
                    Some(ListMember::Count)
                } else if *range == param {
                    Some(ListMember::Range)
                } else {
                    None
                }
            }
            _ => None,
        })
    }

    /// Returns the rule of lengths.rs by which both glues judge parameter `param` of the method at `place`, if any.
    ///
    /// The rule is the one an exception line names (src/api.rs `Exception::Checked`).
    fn checked_rule(&self, place: &str, param: &str) -> Option<&'static str> {
        self.exceptions().find_map(|exception| match exception {
            Exception::Checked { method, param: checked, rule } if *method == place && *checked == param => Some(*rule),
            _ => None,
        })
    }

    /// Returns the path, named from outside the crates, of the constant of the descriptor line's heap type `heap_type`.
    ///
    /// The value of the enumeration its making method's description's `Type` field is of; none when no constant has it.
    fn heap_type_constant(&self, heap_type: i32) -> Option<String> {
        let Some(Exception::Descriptors { made_by, desc, .. }) = self.descriptors_line() else { return None };
        let record = self.read.records.get(&self.described_by(made_by, desc)?)?;
        let kind_key = named(&record.fields.iter().find(|f| f.name == "Type")?.ty)?;
        let value = self.read.records.get(&kind_key)?.fields.iter().find(|f| matches!(f.constant, Some(crate::metadata::Literal::Integer(v)) if v == i128::from(heap_type)))?;
        Some(self.data_path(self.record_owner(&kind_key), Module::Enumerations, &value.name, usize::MAX))
    }

    /// Returns the path of the constant of `value` in the enumeration that `function`'s `param` points at.
    ///
    /// It is named from outside the crates (D3D11CreateDevice's pFeatureLevel: D3D_FEATURE_LEVEL); none when the
    /// parameter points at no enumeration or no constant has the value.
    pub(crate) fn pointed_enum_constant(&self, function: &str, param: &str, value: i32) -> Option<String> {
        let method = self.read.functions.iter().find(|((_, name), _)| name == function)?.1;
        let (inner, _, _) = pointee(&method.params.iter().find(|p| p.name == param)?.ty)?;
        let kind_key = named(inner)?;
        let constant = self.read.records.get(&kind_key)?.fields.iter().find(|f| matches!(f.constant, Some(crate::metadata::Literal::Integer(v)) if v == i128::from(value)))?;
        Some(self.data_path(self.record_owner(&kind_key), Module::Enumerations, &constant.name, usize::MAX))
    }

    /// Returns the path, named from outside the crates, of the API's constant `name` (the most of a list of descriptors).
    fn descriptor_constant(&self, name: &str) -> Option<String> {
        Some(self.data_path(self.descriptor_api()?, Module::Constants, name, usize::MAX))
    }

    /// Returns the API whose interface crate holds the descriptor line's `Descriptor`: the one of its heap's interface.
    fn descriptor_api(&self) -> Option<usize> {
        let Some(Exception::Descriptors { heap, .. }) = self.descriptors_line() else { return None };
        self.interface_api.iter().find(|(k, _)| k.1 == *heap).map(|(_, &api)| api)
    }

    /// Returns the (resource, offset) GPU address line of the set, if any (src/api.rs `Exception::Addresses`).
    fn addresses_line(&self) -> Option<&'static Exception> {
        self.exceptions().find(|e| matches!(e, Exception::Addresses { .. }))
    }

    /// Returns what the system reads from `owner`'s GPU address `field`, if it is one.
    ///
    /// With it comes the field whose zero leaves the address unused (src/api.rs `Exception::AddressOf`).
    fn address_of(&self, owner: &str, field: &str) -> Option<(crate::api::Need, Option<&'static str>)> {
        self.exceptions().find_map(|e| match e {
            Exception::AddressOf { owner: o, field: f, need, unused_when } if *o == owner && *f == field => Some((*need, *unused_when)),
            _ => None,
        })
    }

    /// Returns whether the structure `record` holds GPU addresses of the line.
    ///
    /// It is then generic over the type its addresses are (`u64` as C lays it out, the trait's `GpuAddress` as the call
    /// holds it), and the field whose zero leaves them unused, if any.
    fn address_record(&self, record: &str) -> Option<Option<&'static str>> {
        self.exceptions().find_map(|e| match e {
            Exception::AddressOf { owner, unused_when, .. } if *owner == record => Some(*unused_when),
            _ => None,
        })
    }

    /// Returns the type a GPU address of the line is in the trait, inside the API typed `api_type`.
    ///
    /// `GpuAddress`, or an `Option` of one where a field of its structure leaves it unused.
    fn address_type(&self, api_type: &str, unused_when: Option<&str>) -> String {
        // The line's methods and structures are its own API's, so the path is the crate's own.
        let one = format!("crate::GpuAddress<'_, {api_type}>");
        if unused_when.is_some() { format!("Option<{one}>") } else { one }
    }

    /// Returns the API whose interface crate holds the GPU address line's `GpuAddress`: the one of its resource's interface.
    fn address_api(&self) -> Option<usize> {
        let Some(Exception::Addresses { resource, .. }) = self.addresses_line() else { return None };
        self.interface_api.iter().find(|(k, _)| k.1 == *resource).map(|(_, &api)| api)
    }

    /// Returns the kinds an interface pointer of this type may point at.
    fn kinds_deriving(&self, interface_key: &Key) -> Vec<usize> {
        (0..self.kinds.len()).filter(|&kind| self.kinds[kind].ancestors.contains(interface_key)).collect()
    }

    fn data_path(&self, api: usize, module: Module, name: &str, from: usize) -> String {
        if api == from { format!("crate::{}::{name}", module.file()) } else { self.outside_data_path(api, module, name) }
    }

    /// Returns the path of `name` in API `api`'s data module `module` from any other crate: through its interface crate's name.
    fn outside_data_path(&self, api: usize, module: Module, name: &str) -> String {
        format!("{}::{}::{name}", alias(self.apis[api]), module.file())
    }

    fn guid_path(&self, from: usize) -> String {
        self.data_path(0, Module::Structures, "Guid", from)
    }

    /// Returns the path of COM's `Guid` from any crate but COM's interface crate.
    fn outside_guid_path(&self) -> String {
        self.outside_data_path(0, Module::Structures, "Guid")
    }

    fn status_path(&self, from: usize) -> String {
        self.data_path(0, Module::Structures, HRESULT_STRUCTURE, from)
    }

    /// Returns the path of COM's `HResult` from any crate but COM's interface crate.
    fn outside_status_path(&self) -> String {
        self.outside_data_path(0, Module::Structures, HRESULT_STRUCTURE)
    }

    /// Returns the crate a record goes to: its own API's, or the first crate (COM's) for one met in another namespace.
    fn record_owner(&self, record_key: &Key) -> usize {
        if let Some(&api) = self.record_api.borrow().get(record_key) {
            return api;
        }
        self.record_api.borrow_mut().insert(record_key.clone(), 0);
        0
    }

    fn record_name(&self, record_key: &Key) -> String {
        if let Some(name) = self.record_names.borrow().get(record_key) {
            return name.clone();
        }
        let owner = self.record_owner(record_key);
        let api = self.apis[owner];
        let stripped = names::strip_first(&record_key.1, api.type_prefixes);
        // D3D11_1_...: the prefix less leaves a number first, so the whole name is kept.
        let stripped = if stripped.starts_with(|c: char| c.is_ascii_digit()) { record_key.1.as_str() } else { stripped };
        let mut name = if stripped.contains(WORD_SEPARATOR) || stripped.chars().all(|c| !c.is_ascii_lowercase()) {
            names::pascal_case_of_upper_snake(stripped)
        } else {
            stripped.to_string()
        };
        let record_kind = self.read.records.get(record_key).map(|record| record.kind);
        let clashes = |candidate: &str| {
            self.trait_names.iter().any(|(interface, trait_name)| self.interface_api[interface] == owner && trait_name == candidate)
                || api.top_trait == Some(candidate)
                || self
                    .record_names
                    .borrow()
                    .iter()
                    .any(|(other, other_name)| other != record_key && other_name == candidate && self.record_api.borrow().get(other) == Some(&owner))
                || matches!(candidate, "Guid" | "HResult" | "Foreign")
        };
        if clashes(&name) {
            name.push_str(if record_kind == Some(RecordKind::Enum) { "Kind" } else { "Data" });
        }
        if clashes(&name) {
            name = names::pascal_case_of_upper_snake(&record_key.1);
        }
        self.record_names.borrow_mut().insert(record_key.clone(), name.clone());
        name
    }

    /// Returns a typedef's form, by its name.
    ///
    /// The text, truth and status forms are Foundation's typedefs alone, so a record of another kind is never of one.
    fn typedef_form(&self, record_key: &Key) -> Typedef {
        match (record_key.0.as_str(), record_key.1.as_str()) {
            (FOUNDATION, "BOOL") => Typedef::Bool,
            (FOUNDATION, STATUS_TYPE) => Typedef::Status,
            (FOUNDATION, "PSTR" | "PCSTR") => Typedef::String,
            (FOUNDATION, "PWSTR" | "PCWSTR") => Typedef::WideString,
            _ => Typedef::Newtype,
        }
    }

    /// Returns whether a record holds an object, so that it is generic over the API.
    fn record_is_generic(&self, record_key: &Key) -> bool {
        if let Some(&memo) = self.generic_memo.borrow().get(record_key) {
            return memo;
        }
        self.generic_memo.borrow_mut().insert(record_key.clone(), false);
        let generic = self.read.records.get(record_key).is_some_and(|record| self.fields_generic(record));
        self.generic_memo.borrow_mut().insert(record_key.clone(), generic);
        generic
    }

    fn fields_generic(&self, record: &Record) -> bool {
        record.fields.iter().any(|field| self.type_generic(&field.ty, record))
            || record.nested.iter().any(|nested| self.fields_generic(nested))
    }

    fn type_generic(&self, ty: &Type, outer: &Record) -> bool {
        match ty {
            Type::Name(name) if name.namespace.is_empty() => {
                outer.nested.iter().find(|nested| nested.name == name.name).is_some_and(|nested| self.fields_generic(nested))
            }
            Type::Name(_) => {
                let named_key = named(ty).unwrap_or_default();
                self.kind_of.contains_key(&named_key)
                    || self.interface_api.contains_key(&named_key)
                    // An IUnknown field is the API's `UnknownObject`, generic over the API as well.
                    || named_key == key(UNKNOWN.0, UNKNOWN.1)
                    || (self.read.records.get(&named_key).is_some_and(|r| r.kind == RecordKind::Struct || r.kind == RecordKind::Union)
                        && self.record_is_generic(&named_key))
            }
            Type::ArrayFixed(inner, _) => self.type_generic(inner, outer),
            Type::PtrConst(inner, 1) | Type::PtrMut(inner, 1) => self.type_generic(inner, outer),
            _ => false,
        }
    }

    /// Returns a value of a type, in a field or passed by value.
    fn value(&self, ty: &Type, at: At<'_>, outer: Option<(&Record, &str)>, place: &str) -> String {
        if let Some(rust) = primitive(ty) {
            self.count(Row::Scalar);
            return rust.to_string();
        }
        match ty {
            Type::ArrayFixed(inner, length) => {
                self.count(Row::FixedArrayField);
                let c_name = place.rsplit('.').take(2).collect::<Vec<_>>().into_iter().rev().collect::<Vec<_>>().join(PATH_SEPARATOR);
                let mut name: String = c_name.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { WORD_SEPARATOR }).collect();
                while name.contains("__") {
                    name = name.replace("__", "_");
                }
                let name = format!("{}_LENGTH", name.trim_matches(WORD_SEPARATOR));
                let element = self.value(inner, at, outer, &format!("{place}Element"));
                let length = i128::try_from(*length).unwrap_or_default();
                self.lengths.borrow_mut().entry(at.api).or_default().insert(name.clone(), (length, c_name, None));
                format!("[{element}; crate::constants::{name}]")
            }
            Type::Name(name) if name.namespace.is_empty() => {
                let Some((outer, outer_name)) = outer else {
                    self.unmapped(Row::Unmapped, format!("{place}: nested type {} outside its record", name.name));
                    return rust_types::U8.to_string();
                };
                let generic = outer.nested.iter().find(|nested| nested.name == name.name).is_some_and(|nested| self.fields_generic(nested));
                if outer.nested.iter().any(|nested| nested.name == name.name && nested.kind == RecordKind::Union) {
                    self.count(if self.selected(&outer.name).is_some() { Row::SelectedUnion } else { Row::UnionField });
                } else {
                    self.count(Row::StructureByValue);
                }
                let path = self.data_path(at.api, Module::Structures, &nested_name(outer_name, &name.name), at.api);
                if generic { format!("{path}<{}, {}>", lifetime(at), at.api_type) } else { path }
            }
            Type::Name(_) => {
                let named_key = named(ty).unwrap_or_default();
                if named_key == key(GUID.0, GUID.1) {
                    self.count(Row::Guid);
                    return self.guid_path(at.api);
                }
                if self.interface_api.contains_key(&named_key) || named_key == key(UNKNOWN.0, UNKNOWN.1) {
                    self.count(Row::ObjectField);
                    return format!("Option<{}>", self.object_held(&named_key, at, place));
                }
                let Some(record) = self.read.records.get(&named_key) else {
                    self.unmapped(Row::Unmapped, format!("{place}: type {}.{} not in the metadata read", named_key.0, named_key.1));
                    return rust_types::U8.to_string();
                };
                match record.kind {
                    RecordKind::Typedef => match self.typedef_form(&named_key) {
                        Typedef::Bool => {
                            self.count(Row::Bool);
                            rust_types::BOOL.to_string()
                        }
                        Typedef::Status => {
                            self.count(Row::StatusResult);
                            self.status_path(at.api)
                        }
                        Typedef::String => {
                            self.count(Row::StringField);
                            "std::ffi::CString".to_string()
                        }
                        Typedef::WideString => {
                            self.count(Row::StringField);
                            "Vec<u16>".to_string()
                        }
                        Typedef::Newtype => {
                            self.count(Row::Handle);
                            let owner = self.record_owner(&named_key);
                            self.data_path(owner, Module::Structures, &self.record_name(&named_key), at.api)
                        }
                    },
                    RecordKind::Enum => {
                        self.count(Row::Enumeration);
                        let owner = self.record_owner(&named_key);
                        self.data_path(owner, Module::Enumerations, &self.record_name(&named_key), at.api)
                    }
                    RecordKind::Struct | RecordKind::Union => {
                        self.count(Row::StructureByValue);
                        let owner = self.record_owner(&named_key);
                        let path = self.data_path(owner, Module::Structures, &self.record_name(&named_key), at.api);
                        if self.record_is_generic(&named_key) {
                            format!("{path}<{}, {}>", lifetime(at), at.api_type)
                        } else if let Some(unused_when) = self.address_record(&named_key.1) {
                            // A structure holding GPU addresses of the line: its addresses as the trait holds them.
                            format!("{path}<{}>", self.address_type(at.api_type, unused_when))
                        } else {
                            path
                        }
                    }
                    RecordKind::Delegate => {
                        self.unmapped(Row::Unmapped, format!("{place}: function pointer {}", named_key.1));
                        rust_types::USIZE.to_string()
                    }
                }
            }
            _ => {
                self.unmapped(Row::Unmapped, format!("{place}: {ty:?}"));
                rust_types::U8.to_string()
            }
        }
    }

    /// Returns an object handed out of the interface `interface_key`, owned, and its row.
    ///
    /// Its kind's type where the interface's one deriving kind is its own (ObjectOut), else the enum of the kinds
    /// deriving it, or of every kind and a foreign object for IUnknown (BaseObjectOut); none where no kind derives it
    /// (counted Unmapped and listed, the parameter a base's).
    fn object_owned(&self, interface_key: &Key, at: At<'_>, place: &str) -> (String, Row) {
        if *interface_key == key(UNKNOWN.0, UNKNOWN.1) {
            self.needs_unknown.borrow_mut().insert(at.api);
            return (format!("{}<{}>", self.unknown_object_path(at.api, at.api), at.api_type), Row::BaseObjectOut);
        }
        let deriving = self.kinds_deriving(interface_key);
        match (deriving.as_slice(), self.kind_of.get(interface_key)) {
            // (A kind is an object of each of its own interfaces: its one deriving kind is its own.)
            ([only], Some(_)) => (self.kind_type(*only, at), Row::ObjectOut),
            ([], _) => {
                self.unmapped(Row::Unmapped, format!("{place}: no object kind is an {}", interface_key.1));
                (UNIT.to_string(), Row::BaseObjectOut)
            }
            _ => {
                self.needs_object.borrow_mut().insert(interface_key.clone());
                (format!("{}<{}>", self.enum_path(interface_key, OBJECT_OF_KINDS, at.api), at.api_type), Row::BaseObjectOut)
            }
        }
    }

    fn object_borrowed(&self, interface_key: &Key, at: At<'_>, place: &str) -> (String, Row) {
        if *interface_key == key(UNKNOWN.0, UNKNOWN.1) {
            self.needs_unknown.borrow_mut().insert(at.api);
            return (format!("{}<'_, {}>", self.unknown_ref_path(at.api, at.api), at.api_type), Row::UnknownIn);
        }
        let deriving = self.kinds_deriving(interface_key);
        match (deriving.as_slice(), self.kind_of.get(interface_key)) {
            ([only], Some(_)) => (format!("&{}", self.kind_type(*only, at)), Row::ObjectIn),
            ([], _) => {
                self.unmapped(Row::Unmapped, format!("{place}: no object kind is an {}", interface_key.1));
                (UNIT.to_string(), Row::Unmapped)
            }
            _ => {
                self.needs_ref.borrow_mut().insert(interface_key.clone());
                (format!("{}<'_, {}>", self.enum_path(interface_key, REFERENCE_SUFFIX, at.api), at.api_type), Row::BaseObjectIn)
            }
        }
    }

    /// Returns an object a structure holds, as the call that passes the structure holds it.
    ///
    /// Borrowed for the structure's lifetime (`'a` in the structure, `'_` in a signature).
    fn object_held(&self, interface_key: &Key, at: At<'_>, place: &str) -> String {
        let (borrowed, _) = self.object_borrowed(interface_key, at, place);
        let lifetime = lifetime(at);
        match borrowed.strip_prefix(REFERENCE) {
            Some(kind) => format!("&{lifetime} {kind}"),
            None => borrowed.replacen("<'_,", &format!("<{lifetime},"), 1),
        }
    }

    fn enum_path(&self, interface_key: &Key, suffix: &str, from: usize) -> String {
        let api = self.interface_api[interface_key];
        let name = format!("{}{suffix}", self.trait_names[interface_key]);
        if api == from { format!("crate::{name}") } else { self.outside_enum_path(interface_key, suffix) }
    }

    /// Returns the path of the enumeration `enum_path` names, from any crate but its interface's API's interface crate.
    fn outside_enum_path(&self, interface_key: &Key, suffix: &str) -> String {
        format!("{}::{}{suffix}", alias(self.apis[self.interface_api[interface_key]]), self.trait_names[interface_key])
    }

    fn unknown_ref_path(&self, api: usize, from: usize) -> String {
        if api == from { "crate::UnknownRef".to_string() } else { format!("{}::UnknownRef", alias(self.apis[api])) }
    }

    fn unknown_object_path(&self, api: usize, from: usize) -> String {
        if api == from { "crate::UnknownObject".to_string() } else { format!("{}::UnknownObject", alias(self.apis[api])) }
    }

    fn element_in(&self, ty: &Type, at: At<'_>, place: &str) -> String {
        if let Some(interface_key) = named(ty).filter(|k| self.interface_api.contains_key(k) || *k == key(UNKNOWN.0, UNKNOWN.1)) {
            let (borrowed, _) = self.object_borrowed(&interface_key, at, place);
            return format!("Option<{borrowed}>");
        }
        self.value(ty, at, None, place)
    }

    fn element_out(&self, ty: &Type, at: At<'_>, place: &str) -> String {
        if let Some(interface_key) = named(ty).filter(|k| self.interface_api.contains_key(k) || *k == key(UNKNOWN.0, UNKNOWN.1)) {
            return format!("Option<{}>", self.object_owned(&interface_key, at, place).0);
        }
        self.value(ty, at, None, place)
    }

    /// Returns one method's signature after `&self`, by the rows of MAPPING.md.
    fn signature(&self, method: &Method, at: At<'_>, place: &str) -> (Vec<(String, String)>, String) {
        let mut dropped: HashSet<usize> = HashSet::new();
        let mut returned_counts: HashSet<usize> = HashSet::new();
        for param in &method.params {
            let is_out = param.is_out && !param.is_in;
            for (attribute, argument) in [(ARRAY, COUNT_PARAMETER), (MEMORY_SIZE, BYTES_PARAMETER)] {
                let Some(count) = attribute_named(&param.attributes, attribute).and_then(|a| integer_argument(a, argument)) else {
                    continue;
                };
                let Ok(count) = usize::try_from(count) else { continue };
                let Some(count_param) = method.params.get(count) else { continue };
                let count_is_pointer = pointee(&count_param.ty).is_some();
                let keep = is_out && !count_is_pointer && attribute == ARRAY;
                if !keep {
                    dropped.insert(count);
                }
                if is_out && count_is_pointer && attribute == MEMORY_SIZE {
                    returned_counts.insert(count);
                }
            }
        }
        let mut inputs: Vec<(String, String)> = Vec::new();
        let mut outputs: Vec<String> = Vec::new();
        let bound = self.bound_object(place);
        for (position, param) in method.params.iter().enumerate() {
            let method_place = place;
            let place = format!("{place}({})", param.name);
            if dropped.contains(&position) {
                self.count(Row::CountDropped);
                continue;
            }
            if bound.is_some() && param.name == "riid" {
                // The glue asks the object for the interface itself.
                self.count(Row::ExceptionLine);
                continue;
            }
            if self.descriptor_list_member(method_place, &param.name).is_some() {
                // A list of descriptors' count and range flag: the list's length is its slice's (the descriptor line).
                self.count(Row::ExceptionLine);
                continue;
            }
            if let Some(passed) = self.exception_parameter(method_place, param, at) {
                self.count(if self.descriptor_of(method_place, &param.name).is_some() {
                    Row::Descriptor
                } else if self.address_of(method_place, &param.name).is_some() {
                    Row::GpuAddress
                } else {
                    Row::ExceptionLine
                });
                match passed {
                    Passed::In(rust) => inputs.push((names::value_name(&param.name), rust)),
                    Passed::Out(rust) => outputs.push(rust),
                    Passed::InAndOut(rust_in, rust_out) => {
                        inputs.push((names::value_name(&param.name), rust_in));
                        outputs.push(rust_out);
                    }
                }
                continue;
            }
            let name = names::value_name(&param.name);
            match self.parameter(method, param, at, &place, &returned_counts) {
                Passed::In(rust) => inputs.push((name, rust)),
                Passed::Out(rust) => outputs.push(rust),
                Passed::InAndOut(rust_in, rust_out) => {
                    inputs.push((name, rust_in));
                    outputs.push(rust_out);
                }
            }
        }
        let status = named(&method.return_type).is_some_and(|k| k == key(FOUNDATION, STATUS_TYPE));
        let mut returned: Vec<String> = Vec::new();
        if !status && method.return_type != Type::Void {
            returned.push(self.value(&method.return_type, at, None, &format!("{place} return")));
        }
        returned.extend(outputs);
        let value = match returned.len() {
            1 => returned.remove(0),
            _ => format!("({})", returned.join(NAME_LIST_SEPARATOR)),
        };
        // A not-yet exception line: `true` for S_OK, `false` for its status of success (nothing written).
        let value = if status && value == UNIT && self.not_yet_of(place).is_some() {
            rust_types::BOOL.to_string()
        } else {
            value
        };
        let result = if status {
            self.count(Row::StatusResult);
            format!("Result<{value}, {}>", self.status_path(at.api))
        } else {
            value
        };
        (inputs, result)
    }

    /// Returns a parameter an exception line of src/api.rs maps, if any.
    fn exception_parameter(&self, method: &str, param: &Param, at: At<'_>) -> Option<Passed> {
        if let Some((_, unused_when)) = self.address_of(method, &param.name) {
            // A GPU address (the (resource, offset) line): a resource the call holds and an offset into it.
            return Some(Passed::In(self.address_type(at.api_type, unused_when)));
        }
        if let Some((_, list, _)) = self.descriptor_of(method, &param.name) {
            // A descriptor (the (heap, index) line): a heap the call holds and an index into it; a list of them; an
            // optional one (by pointer: a structure by value is never null) as an `Option`. The line's methods are its
            // own API's, so the path is the crate's own.
            let one = format!("crate::Descriptor<'_, {}>", at.api_type);
            return Some(Passed::In(if list.is_some() {
                format!("&[{one}]")
            } else if param.is_optional {
                format!("Option<{one}>")
            } else {
                one
            }));
        }
        if self.upload_of(method, &param.name).is_some() {
            return Some(Passed::In("&[u8]".to_string()));
        }
        if let Some(Exception::InitialData { per_subresource: true, record, .. }) = self.initial_data(method, &param.name) {
            let record_key = self.read.records.keys().find(|k| k.1 == *record)?.clone();
            let path = self.data_path(self.record_owner(&record_key), Module::Structures, &self.record_name(&record_key), at.api);
            return Some(Passed::In(format!("&[{path}]")));
        }
        if self.mapped_data(method, &param.name) {
            return Some(Passed::Out(format!("<{} as {}>::Mapped", at.api_type, self.own_top_path(at.api))));
        }
        if let Some(Exception::Lent { record, .. }) = self.lent_of(method) {
            let (inner, _, _) = pointee(&param.ty)?;
            let record_key = named(inner).filter(|k| k.1 == *record)?;
            let path = self.data_path(self.record_owner(&record_key), Module::Structures, &self.record_name(&record_key), at.api);
            return Some(Passed::Out(format!("{path}<<{} as {}>::Mapped>", at.api_type, self.own_top_path(at.api))));
        }
        if let Some(Exception::BoundObject { name, .. }) = self.bound_object(method)
            && attribute_named(&param.attributes, COM_OUT_POINTER).is_some()
        {
            return Some(Passed::Out(format!("<{} as {}>::{name}", at.api_type, self.own_top_path(at.api))));
        }
        None
    }

    fn parameter(&self, method: &Method, param: &Param, at: At<'_>, place: &str, returned_counts: &HashSet<usize>) -> Passed {
        let array = attribute_named(&param.attributes, ARRAY);
        let bytes = attribute_named(&param.attributes, MEMORY_SIZE);
        let is_out = param.is_out && !param.is_in;
        let is_in_out = param.is_out && param.is_in;
        let optional = |rust: String| if param.is_optional { format!("Option<{rust}>") } else { rust };
        match pointee(&param.ty) {
            None => {
                if let Some(interface_key) = named(&param.ty).filter(|k| self.interface_api.contains_key(k) || *k == key(UNKNOWN.0, UNKNOWN.1)) {
                    let (borrowed, row) = self.object_borrowed(&interface_key, at, place);
                    self.count(row);
                    return Passed::In(optional(borrowed));
                }
                // (A text's form is its key's, read or not: `typedef_form`.)
                match named(&param.ty).map(|named_key| self.typedef_form(&named_key)) {
                    Some(Typedef::String) => {
                        self.count(Row::StringIn);
                        Passed::In(if param.is_optional { "Option<&std::ffi::CStr>" } else { "&std::ffi::CStr" }.to_string())
                    }
                    Some(Typedef::WideString) => {
                        self.count(Row::WideStringIn);
                        Passed::In(if param.is_optional { "Option<&[u16]>" } else { "&[u16]" }.to_string())
                    }
                    _ => Passed::In(self.value(&param.ty, at, None, place)),
                }
            }
            Some((inner, depth, is_const)) => {
                if depth == 2 && *inner == Type::Void && attribute_named(&param.attributes, COM_OUT_POINTER).is_some() {
                    self.count(Row::InterfaceById);
                    self.needs_unknown.borrow_mut().insert(at.api);
                    return Passed::Out(format!("{}<{}>", self.unknown_object_path(at.api, at.api), at.api_type));
                }
                if depth != 1 {
                    self.unmapped(Row::Unmapped, format!("{place}: pointer of depth {depth} to {inner:?}"));
                    return Passed::In(HELD_BYTES.to_string());
                }
                if let Some(array) = array {
                    if *inner == Type::Void {
                        // An array of void is bytes: the count is a byte count.
                        if is_out || (is_in_out && !is_const) {
                            self.count(Row::BytesOut);
                            return Passed::In(optional(HELD_BYTES.to_string()));
                        }
                        self.count(Row::BytesIn);
                        return Passed::In(optional("&[u8]".to_string()));
                    }
                    if let Some(length) = integer_argument(array, COUNT_CONSTANT) {
                        let length = self.length_constant(at, method, param, length, place);
                        if is_out {
                            self.count(Row::ValueOut);
                            return Passed::Out(format!("[{}; {length}]", self.element_out(inner, at, place)));
                        }
                        self.count(Row::ArrayFixedIn);
                        return Passed::In(optional(format!("&[{}; {length}]", self.element_in(inner, at, place))));
                    }
                    if let Some(count) = integer_argument(array, COUNT_PARAMETER) {
                        let count_param = usize::try_from(count).ok().and_then(|c| method.params.get(c));
                        let count_is_pointer = count_param.is_some_and(|c| pointee(&c.ty).is_some());
                        if is_out || (is_in_out && !is_const) {
                            self.count(if count_is_pointer { Row::ArrayOutCounted } else { Row::ArrayOut });
                            return Passed::Out(format!("Vec<{}>", self.element_out(inner, at, place)));
                        }
                        let method_place = place.split(GROUP_OPEN).next().unwrap_or(place);
                        let keeps = count_param.and_then(|c| self.count_range(method_place, &c.name)).is_some_and(|e| matches!(e, Exception::CountRange { keep: Some(_), .. }));
                        if keeps {
                            // The header's keep value: none, and what is bound stays (an exception line).
                            self.count(Row::ExceptionLine);
                            return Passed::In(format!("Option<&[{}]>", self.element_in(inner, at, place)));
                        }
                        self.count(Row::ArrayIn);
                        return Passed::In(format!("&[{}]", self.element_in(inner, at, place)));
                    }
                    if text_argument(array, COUNT_FIELD).is_some() {
                        self.count(Row::ArrayIn);
                        return Passed::In(format!("&[{}]", self.element_in(inner, at, place)));
                    }
                }
                if let Some(bytes) = bytes {
                    let count = integer_argument(bytes, BYTES_PARAMETER).and_then(|c| usize::try_from(c).ok());
                    if is_out || (is_in_out && !is_const) {
                        if count.is_some_and(|c| returned_counts.contains(&c)) {
                            self.count(Row::BytesOutCounted);
                            return Passed::InAndOut(format!("Option<{HELD_BYTES}>"), rust_types::U32.to_string());
                        }
                        self.count(Row::BytesOut);
                        return Passed::In(optional(HELD_BYTES.to_string()));
                    }
                    self.count(Row::BytesIn);
                    return Passed::In(optional("&[u8]".to_string()));
                }
                if let Some(interface_key) = named(inner).filter(|k| self.interface_api.contains_key(k) || *k == key(UNKNOWN.0, UNKNOWN.1)) {
                    if is_out || attribute_named(&param.attributes, COM_OUT_POINTER).is_some() {
                        let made = attribute_named(&param.attributes, COM_OUT_POINTER).is_some();
                        let (owned, row) = self.object_owned(&interface_key, at, place);
                        self.count(row);
                        return Passed::Out(if made { owned } else { format!("Option<{owned}>") });
                    }
                    self.unmapped(Row::Unmapped, format!("{place}: interface pointer by pointer, not out"));
                    return Passed::In(HELD_BYTES.to_string());
                }
                if *inner == Type::Void {
                    self.unmapped(Row::Unmapped, format!("{place}: void pointer with no size annotation"));
                    return Passed::In(optional(HELD_BYTES.to_string()));
                }
                if let Some(named_key) = named(inner) {
                    if named_key == key(GUID.0, GUID.1) {
                        self.count(Row::Guid);
                        if is_out {
                            return Passed::Out(self.guid_path(at.api));
                        }
                        return Passed::In(optional(format!("&{}", self.guid_path(at.api))));
                    }
                    if matches!(self.typedef_form(&named_key), Typedef::String | Typedef::WideString) {
                        self.unmapped(Row::Unmapped, format!("{place}: pointer to a string pointer"));
                        return Passed::In(HELD_BYTES.to_string());
                    }
                }
                let value = self.value(inner, at, None, place);
                if is_out {
                    self.count(Row::ValueOut);
                    Passed::Out(value)
                } else if is_in_out && !is_const {
                    self.count(Row::StructureInOut);
                    Passed::In(optional(format!("&mut {value}")))
                } else {
                    self.count(Row::StructureIn);
                    Passed::In(optional(format!("&{value}")))
                }
            }
        }
    }

    fn method_text(&self, method: &Method, at: At<'_>, place: &str, out: &mut String) {
        let (inputs, result) = self.signature(method, at, place);
        let name = names::escaped(names::snake_case(&method.name));
        if let Some(link) = documentation(&method.attributes) {
            out.push_str(&doc_line(INDENT, &method.name, Some(&link)));
        }
        if let Some(not_yet) = self.not_yet_of(place) {
            let _ = writeln!(out, "    ///\n    /// Answers `true` for S_OK, the data written, and `false` for {not_yet:#x} (S_FALSE), not yet ready and nothing written.");
        }
        // (Clippy counts the receiver too.)
        if inputs.len() >= rust_types::MOST_ARGUMENTS {
            let _ = writeln!(out, "    #[allow(clippy::too_many_arguments, reason = \"the method's own parameters, one to one (MAPPING.md)\")]");
        }
        let mut parameters = String::from(RECEIVER);
        for (input, rust) in &inputs {
            let _ = write!(parameters, ", {input}: {rust}");
        }
        if result == UNIT {
            let _ = writeln!(out, "    fn {name}({parameters});");
        } else {
            let _ = writeln!(out, "    fn {name}({parameters}) -> {result};");
        }
    }

    fn shared_error_allow(&self, methods: &[&Method], out: &mut String) {
        let status = methods
            .iter()
            .filter(|method| named(&method.return_type).is_some_and(|k| k == key(FOUNDATION, STATUS_TYPE)))
            .count();
        if status > 1 {
            let _ = writeln!(out, "#[allow(reviewable::explicit_shared_error::HResult, reason = \"{SHARED_ERROR_REASON}\")]");
        }
    }

    fn interface_trait(&self, interface_key: &Key, out: &mut String) {
        let interface = &self.read.interfaces[interface_key];
        let api = self.interface_api[interface_key];
        let name = &self.trait_names[interface_key];
        let at = At { api, api_type: API_OF_AN_OBJECT };
        let methods: Vec<&Method> = interface.methods.iter().collect();
        self.shared_error_allow(&methods, out);
        if let Some(link) = documentation(&interface.attributes) {
            out.push_str(&doc_line("", &interface.name, Some(&link)));
        }
        let base = interface.base.clone().unwrap_or_else(|| key(UNKNOWN.0, UNKNOWN.1));
        // (IUnknown, COM's, is no interface of the set: COM's crate holds no namespace.)
        let is_root = !self.interface_api.contains_key(&base);
        if is_root {
            let _ = writeln!(out, "pub trait {name}: Clone + Eq + core::hash::Hash + Send + Sync + 'static {{");
            let _ = writeln!(out, "    type Api: {};", self.top_name(api));
            if !interface.methods.is_empty() {
                out.push(LINE_END);
            }
        } else {
            let _ = writeln!(out, "pub trait {name}: {} {{", self.trait_path(&base, api).trim_start_matches("crate::"));
        }
        for method in &interface.methods {
            self.method_text(method, at, &names::path(&interface.name, &method.name), out);
        }
        out.push_str("}\n\n");
    }

    fn top_trait(&self, api: usize, out: &mut String) {
        let spec = self.apis[api];
        let Some(top) = spec.top_trait else { return };
        let functions: Vec<&Method> = self
            .read
            .functions
            .iter()
            .filter(|((namespace, _), _)| spec.namespaces.contains(&namespace.as_str()))
            .map(|(_, function)| function)
            .filter(|function| spec.library.is_some_and(|library| function.library.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(library))))
            .filter(|function| spec.only.is_empty() || spec.only.contains(&function.name.as_str()))
            .collect();
        self.shared_error_allow(&functions, out);
        let supertraits: Vec<String> = self.supertraits[api].iter().map(|&other| self.outside_top_path(other)).collect();
        let bound = if supertraits.is_empty() { "Sized + Send + Sync + 'static".to_string() } else { format!("Sized + {}", supertraits.join(" + ")) };
        let _ = writeln!(out, "/// {}", spec.summary);
        let _ = writeln!(out, "pub trait {top}: {bound} {{");
        for kind in self.kinds.iter().filter(|kind| kind.api == api) {
            let mut bounds = vec![self.bound_of(&kind.newest, api)];
            // Each face itself: the object answers it, not necessarily any newer version of it.
            bounds.extend(self.face_keys(kind).iter().map(|face_key| self.bound_of(face_key, api)));
            let _ = writeln!(out, "    type {}: {};", kind.name, bounds.join(" + "));
        }
        for exception in spec.exceptions {
            if let Exception::BoundObject { name, kind, .. } = exception
                && let Some(kind_key) = self.interface_named(kind)
            {
                let newest = self.kind_of.get(kind_key).map_or(kind_key, |&k| &self.kinds[k].newest);
                let _ = writeln!(out, "    /// The object an API built on this one hands out as a `{kind}` (an exception line of src/api.rs).");
                let _ = writeln!(out, "    type {name}: {};", self.bound_of(newest, api));
            }
        }
        if spec.exceptions.iter().any(|e| matches!(e, Exception::Lent { .. } | Exception::Mapped { .. })) {
            let _ = writeln!(out, "    /// Memory a Map lends until its Unmap, which the caller may read and write meanwhile (an exception line of");
            let _ = writeln!(out, "    /// src/api.rs).");
            let _ = writeln!(out, "    type Mapped: wcontainers_volatile_bytes::VolatileBytesMut + Send + Sync + 'static;");
        }
        let at = At { api, api_type: API_ITSELF };
        let mut first = true;
        for function in &functions {
            if first {
                out.push(LINE_END);
                first = false;
            }
            let mut renamed = (*function).clone();
            renamed.name = names::strip_first(&function.name, spec.function_prefixes).to_string();
            self.method_text(&renamed, at, &function.name, out);
        }
        out.push_str("}\n\n");
    }

    fn object_enums(&self, api: usize, out: &mut String) {
        // Each part asks for the top-level trait's name only where it writes it: an API with none (COM's) holds no
        // interface, so it reaches none of them (`top_names_of`).
        // The (heap, index) descriptor line's descriptor, in the crate of its heap's interface.
        if let Some(Exception::Descriptors { handle, gpu_handle, heap, .. }) = self.descriptors_line()
            && self.descriptor_api() == Some(api)
            && let Some(kind) = self.kind_named(heap)
        {
            let heap_type = self.kind_type(kind, At { api, api_type: API_PARAMETER });
            let top = self.top_name(api);
            let _ = writeln!(out, "/// The header's `{handle}` or `{gpu_handle}`: the descriptor `heap` holds at `index`, a heap the call holds.");
            let _ = writeln!(out, "///\n/// A glue refuses a heap it did not record, of another device or type, or an index past its count; a GPU descriptor,\n/// a heap not shader visible.");
            let _ = writeln!(out, "pub struct Descriptor<'a, A: {top}> {{\n    pub heap: &'a {heap_type},\n    pub index: u32,\n}}\n");
        }
        // The (resource, offset) GPU address line's address, in the crate of its resource's interface.
        if let Some(Exception::Addresses { resource, .. }) = self.addresses_line()
            && self.address_api() == Some(api)
            && let Some(kind) = self.kind_named(resource)
        {
            let resource_type = self.kind_type(kind, At { api, api_type: API_PARAMETER });
            let top = self.top_name(api);
            let _ = writeln!(out, "/// The header's `D3D12_GPU_VIRTUAL_ADDRESS`: the byte `offset` into `resource`, a buffer the call holds.");
            let _ = writeln!(out, "///\n/// A glue refuses a resource it did not record, not a buffer, of another device, or an offset from which the system\n/// would read past its width.");
            let _ = writeln!(out, "pub struct GpuAddress<'a, A: {top}> {{\n    pub resource: &'a {resource_type},\n    pub offset: u64,\n}}\n");
        }
        for (interface_key, suffix) in self
            .needs_ref
            .borrow()
            .iter()
            .map(|k| (k.clone(), REFERENCE_SUFFIX))
            .chain(self.needs_object.borrow().iter().map(|k| (k.clone(), OBJECT_OF_KINDS)))
        {
            if self.interface_api[&interface_key] != api {
                continue;
            }
            let name = format!("{}{suffix}", self.trait_names[&interface_key]);
            let top = self.top_name(api);
            let at = At { api, api_type: API_PARAMETER };
            let borrowed = suffix == REFERENCE_SUFFIX;
            let _ = writeln!(out, "/// An `{}*`: one of the kinds of object that are one.", interface_key.1);
            if borrowed {
                let _ = writeln!(out, "pub enum {name}<'a, A: {top}> {{");
            } else {
                let _ = writeln!(out, "pub enum {name}<A: {top}> {{");
            }
            for kind in self.kinds_deriving(&interface_key) {
                let kind_type = self.kind_type(kind, at);
                if borrowed {
                    let _ = writeln!(out, "    {}(&'a {kind_type}),", self.kinds[kind].name);
                } else {
                    let _ = writeln!(out, "    {}({kind_type}),", self.kinds[kind].name);
                }
            }
            out.push_str("}\n\n");
        }
        if self.needs_unknown.borrow().contains(&api) {
            let at = At { api, api_type: API_PARAMETER };
            let top = self.top_name(api);
            for (name, borrowed) in [("UnknownRef", true), ("UnknownObject", false)] {
                let _ = writeln!(out, "/// An `IUnknown*`: an object of one of this API's kinds, or of none.");
                if borrowed {
                    let _ = writeln!(out, "pub enum {name}<'a, A: {top}> {{");
                } else {
                    let _ = writeln!(out, "pub enum {name}<A: {top}> {{");
                }
                for kind_index in self.kinds_of(api) {
                    let kind = &self.kinds[kind_index];
                    let kind_type = self.kind_type(kind_index, at);
                    if borrowed {
                        let _ = writeln!(out, "    {}(&'a {kind_type}),", kind.name);
                    } else {
                        let _ = writeln!(out, "    {}({kind_type}),", kind.name);
                    }
                }
                let unknown = self.unknown_type(at);
                if borrowed {
                    let _ = writeln!(out, "    Unknown(&'a {unknown}),");
                } else {
                    let _ = writeln!(out, "    Unknown({unknown}),");
                }
                out.push_str("}\n\n");
            }
        }
    }

    /// Returns whether every field of a record is plain bits, so that the record derives Copy.
    fn fields_copy(&self, record: &Record) -> bool {
        record.fields.iter().all(|field| self.type_copy(&field.ty, record))
    }

    fn type_copy(&self, ty: &Type, outer: &Record) -> bool {
        if primitive(ty).is_some() {
            return true;
        }
        match ty {
            Type::ArrayFixed(inner, _) => self.type_copy(inner, outer),
            Type::Name(name) if name.namespace.is_empty() => {
                outer.nested.iter().find(|nested| nested.name == name.name).is_some_and(|nested| self.fields_copy(nested))
            }
            Type::Name(_) => {
                let named_key = named(ty).unwrap_or_default();
                if named_key == key(GUID.0, GUID.1) {
                    return true;
                }
                match self.read.records.get(&named_key) {
                    Some(record) => match record.kind {
                        RecordKind::Enum | RecordKind::Delegate => true,
                        RecordKind::Typedef => !matches!(self.typedef_form(&named_key), Typedef::String | Typedef::WideString),
                        RecordKind::Struct | RecordKind::Union => self.fields_copy(record),
                    },
                    None => false,
                }
            }
            _ => false,
        }
    }

    fn record_text(&self, record: &Record, name: &str, api: usize, out: &mut String) {
        let at = At { api, api_type: API_PARAMETER };
        let record_key = key(&record.namespace, &record.name);
        let place = format!("{}.{}", record.namespace, record.name);
        out.push_str(&doc_line("", &record.name, documentation(&record.attributes).as_deref()));
        let generic = self.record_is_generic(&record_key);
        let lent = self.lent_record(&record.name);
        let addressed = self.address_record(&record.name).is_some();
        let mut fields: Vec<(String, String)> = Vec::new();
        let selector = self.selected(&record.name).map(|(selector, ..)| selector);
        for field in &record.fields {
            if self.dropped_field(record, &field.name) {
                // A count or length the `Vec` it sizes holds as its length.
                self.count(Row::CountDropped);
                continue;
            }
            if selector == Some(field.name.as_str()) {
                // The field that picks the union's member: the enum's variant (the selected-union line).
                self.count(Row::ExceptionLine);
                continue;
            }
            let rust = match lent {
                Some(Exception::Lent { field: lent_field, .. }) if *lent_field == field.name => {
                    self.count(Row::ExceptionLine);
                    "Bytes".to_string()
                }
                _ if self.initial_bytes_field(&record.name, &field.name) => {
                    self.count(Row::ExceptionLine);
                    rust_types::OWNED_BYTES.to_string()
                }
                _ if self.address_of(&record.name, &field.name).is_some() => {
                    self.count(Row::GpuAddress);
                    glue::ADDRESS_PARAMETER.to_string()
                }
                _ => self.field(field, record, name, at, &place),
            };
            fields.push((names::value_name(&field.name), rust));
        }
        if lent.is_some() {
            let _ = writeln!(out, "#[derive(Clone, Debug, PartialEq)]");
            let _ = writeln!(out, "pub struct {name}<Bytes> {{");
        } else if addressed {
            // Its GPU addresses (the line of src/api.rs): `u64` as C lays them out, the trait's `GpuAddress` as a call holds
            // them.
            let _ = writeln!(out, "///\n/// Generic over its GPU addresses: the trait's `GpuAddress` in a call.");
            let _ = writeln!(out, "#[derive(Clone, Copy, Debug, PartialEq)]");
            let _ = writeln!(out, "pub struct {name}<Address> {{");
        } else if generic {
            let _ = writeln!(out, "pub struct {name}<'a, A: {}> {{", self.own_top_path(api));
        } else {
            let copy = self.fields_copy(record) && !record.fields.iter().any(|field| self.initial_bytes_field(&record.name, &field.name));
            let _ = writeln!(out, "#[derive(Clone, {}Debug, PartialEq)]", if copy { "Copy, " } else { "" });
            let _ = writeln!(out, "pub struct {name} {{");
        }
        for (field_name, rust) in &fields {
            let _ = writeln!(out, "    pub {field_name}: {rust},");
        }
        out.push_str("}\n\n");
        for nested in &record.nested {
            self.record_text_nested(nested, record, &nested_name(name, &nested.name), api, out);
        }
    }

    fn record_text_nested(&self, nested: &Record, outer: &Record, name: &str, api: usize, out: &mut String) {
        let at = At { api, api_type: API_PARAMETER };
        let place = format!("{}.{}::{}", outer.namespace, outer.name, nested.name);
        let generic = self.fields_generic(nested);
        let mut fields: Vec<(String, String)> = Vec::new();
        let mut used: HashSet<String> = HashSet::new();
        for field in &nested.fields {
            if self.dropped_field(nested, &field.name) {
                self.count(Row::CountDropped);
                continue;
            }
            let rust = self.field(field, nested, name, at, &place);
            fields.push((unused_name(&names::value_name(&field.name), &mut used), rust));
        }
        // A union whose member a field picks (the selected-union line): an enum of the members, one variant each.
        if nested.kind == RecordKind::Union
            && let Some((selector, _, members)) = self.selected(&outer.name)
        {
            let _ = writeln!(out, "/// The member of `{}`'s union that its `{selector}` picks, one variant per value (src/api.rs `Selected`).", outer.name);
            if generic {
                let _ = writeln!(out, "pub enum {name}<'a, A: {}> {{", self.own_top_path(api));
            } else {
                let copy = self.fields_copy(nested);
                let _ = writeln!(out, "#[derive(Clone, {}Debug, PartialEq)]", if copy { "Copy, " } else { "" });
                let _ = writeln!(out, "pub enum {name} {{");
            }
            for (value, member) in members {
                let Some((_, rust)) = fields.iter().find(|(field_name, _)| *field_name == names::value_name(member)) else { continue };
                let _ = writeln!(out, "    /// `{selector}` {value}.\n    {}({rust}),", names::pascal_case_of_upper_snake(member));
            }
            out.push_str("}\n\n");
            for inner in &nested.nested {
                self.record_text_nested(inner, nested, &nested_name(name, &inner.name), api, out);
            }
            return;
        }
        if nested.kind == RecordKind::Union {
            let _ = writeln!(out, "/// A C union of `{}`: every member, each read from the same bytes.", outer.name);
        } else {
            let _ = writeln!(out, "/// A nested struct of `{}`.", outer.name);
        }
        if generic {
            let _ = writeln!(out, "pub struct {name}<'a, A: {}> {{", self.own_top_path(api));
        } else {
            let copy = self.fields_copy(nested);
            let _ = writeln!(out, "#[derive(Clone, {}Debug, PartialEq)]", if copy { "Copy, " } else { "" });
            let _ = writeln!(out, "pub struct {name} {{");
        }
        for (field_name, rust) in &fields {
            let _ = writeln!(out, "    pub {field_name}: {rust},");
        }
        out.push_str("}\n\n");
        for inner in &nested.nested {
            self.record_text_nested(inner, nested, &nested_name(name, &inner.name), api, out);
        }
    }

    fn field(&self, field: &Field, record: &Record, record_name: &str, at: At<'_>, place: &str) -> String {
        let place = format!("{place}.{}", field.name);
        match pointee(&field.ty) {
            None => {
                let value = self.value(&field.ty, at, Some((record, record_name)), &place);
                // (Each text-or-null line of src/api.rs names a PSTR field.)
                if self.text_or_null(&record.name, &field.name) {
                    return format!("Option<{value}>");
                }
                value
            }
            Some((inner, 1, _)) => {
                if let Some(array) = attribute_named(&field.attributes, ARRAY)
                    && text_argument(array, COUNT_FIELD).is_some()
                {
                    self.count(Row::ArrayField);
                    return format!("Vec<{}>", self.element_out(inner, at, &place));
                }
                if *inner == Type::Void {
                    if self.bytes_field(&record.name, &field.name).is_some() {
                        self.count(Row::BytesField);
                    } else {
                        self.unmapped(Row::BytesField, format!("{place}: void pointer field, length from an exception line"));
                    }
                    return rust_types::OWNED_BYTES.to_string();
                }
                if let Some(named_key) = named(inner)
                    && (self.interface_api.contains_key(&named_key) || named_key == key(UNKNOWN.0, UNKNOWN.1))
                {
                    self.count(Row::ObjectField);
                    return format!("Vec<Option<{}>>", self.object_held(&named_key, at, &place));
                }
                let element = self.value(inner, at, Some((record, record_name)), &place);
                self.unmapped(Row::Unmapped, format!("{place}: pointer field with no count"));
                format!("Vec<{element}>")
            }
            Some((inner, depth, _)) => {
                self.unmapped(Row::Unmapped, format!("{place}: pointer field of depth {depth} to {inner:?}"));
                rust_types::OWNED_BYTES.to_string()
            }
        }
    }

    fn enumeration_text(&self, record: &Record, name: &str, api: usize, out: &mut String) {
        let underlying = enum_integer(record);
        let link = documentation(&record.attributes);
        out.push_str(&doc_line("", &record.name, link.as_deref()));
        let _ = writeln!(out, "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]");
        let _ = writeln!(out, "pub struct {name}(pub {underlying});\n");
        for field in &record.fields {
            let Some(value) = &field.constant else { continue };
            out.push_str(&doc_line("", &field.name, link.as_deref()));
            let _ = writeln!(out, "pub const {}: {name} = {name}({});", field.name.to_ascii_uppercase(), literal_text(value, underlying));
            self.constants.borrow_mut().entry(api).or_default().push(field.name.clone());
        }
        out.push(LINE_END);
    }

    /// Returns the constant of the id of the interface `interface_key` of API `api`, and lists it; none of an interface that has none.
    fn interface_id(&self, interface_key: &Key, api: usize) -> Option<String> {
        let interface = &self.read.interfaces[interface_key];
        let guid = interface.guid?;
        let prefix = self.apis[api].interface_prefixes.iter().find(|p| interface_key.1.starts_with(**p)).copied().unwrap_or("");
        let rest = &interface_key.1[prefix.len()..];
        let path = self.guid_path(api);
        let documented = format!("IID_{}", interface_key.1);
        let page = doc_line("", &documented, documentation(&interface.attributes).as_deref());
        self.ids.borrow_mut().entry(api).or_default().push(documented);
        Some(format!("{page}pub const {}: {path} = {};\n", names::interface_id_name(prefix, rest), guid_text(guid, &path)))
    }

    fn constant_text(&self, field: &Field, api: usize, out: &mut String) {
        let mut text = String::new();
        self.constant_body(field, api, &mut text);
        if !text.is_empty() {
            out.push_str(&doc_line("", &field.name, documentation(&field.attributes).as_deref()));
            out.push_str(&text);
            let written = if metadata::guid_of(&field.attributes).is_some() { &self.ids } else { &self.constants };
            written.borrow_mut().entry(api).or_default().push(field.name.clone());
        }
    }

    fn constant_body(&self, field: &Field, api: usize, out: &mut String) {
        let name = field.name.to_ascii_uppercase();
        if let Some(guid) = metadata::guid_of(&field.attributes) {
            self.count(Row::Guid);
            let _ = writeln!(out, "pub const {name}: {} = {};", self.guid_path(api), guid_text(guid, &self.guid_path(api)));
            return;
        }
        let Some(value) = &field.constant else {
            self.unmapped(Row::Unmapped, format!("constant {}: no value the generator reads", field.name));
            return;
        };
        if let Some(rust) = primitive(&field.ty) {
            let _ = writeln!(out, "pub const {name}: {rust} = {};", literal_text(value, rust));
            return;
        }
        if field.ty == Type::String {
            let _ = writeln!(out, "pub const {name}: &str = {};", literal_text(value, "&str"));
            return;
        }
        if let Some(named_key) = named(&field.ty) {
            if named_key == key(FOUNDATION, STATUS_TYPE) {
                let status = self.status_path(api);
                let Literal::Integer(code) = value else { return };
                let _ = writeln!(out, "pub const {name}: {status} = {status}({code:#x}_u32 as i32);", code = *code as i64 as u32);
                return;
            }
            if let Some(record) = self.read.records.get(&named_key)
                && record.kind == RecordKind::Enum
            {
                let path = self.data_path(self.record_owner(&named_key), Module::Enumerations, &self.record_name(&named_key), api);
                let underlying = enum_integer(record);
                let _ = writeln!(out, "pub const {name}: {path} = {path}({});", literal_text(value, underlying));
                return;
            }
            // A newtype's constant is the newtype of its value, as `typedef_text` writes the newtype.
            if let Some(record) = self.read.records.get(&named_key)
                && record.kind == RecordKind::Typedef
                && matches!(self.typedef_form(&named_key), Typedef::Newtype)
                && let Some(inner) = record.fields.first().and_then(newtype_inner)
            {
                let path = self.data_path(self.record_owner(&named_key), Module::Structures, &self.record_name(&named_key), api);
                let _ = writeln!(out, "pub const {name}: {path} = {path}({});", literal_text(value, inner));
                return;
            }
        }
        self.unmapped(Row::Unmapped, format!("constant {}: of type {:?}", field.name, field.ty));
    }

    /// Writes a typedef as a newtype of its one field (`newtype_inner`).
    ///
    /// A typedef of any other field, or of none, is listed unmapped and written as nothing.
    fn typedef_text(&self, record: &Record, name: &str, out: &mut String) {
        let Some(inner) = record.fields.first().and_then(newtype_inner) else {
            self.unmapped(Row::Unmapped, format!("typedef {}: of no pointer or primitive", record.name));
            return;
        };
        out.push_str(&doc_line("", &record.name, documentation(&record.attributes).as_deref()));
        let _ = writeln!(out, "#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]");
        let _ = writeln!(out, "pub struct {name}(pub {inner});\n");
    }
}

#[derive(Debug, PartialEq, Eq)]
enum Passed {
    In(String),
    Out(String),
    InAndOut(String, String),
}

fn guid_text(guid: metadata::Guid, path: &str) -> String {
    let bytes: Vec<String> = guid.data4.iter().map(|byte| format!("{byte:#04x}")).collect();
    format!(
        "{path} {{ data1: {:#010x}, data2: {:#06x}, data3: {:#06x}, data4: [{}] }}",
        guid.data1,
        guid.data2,
        guid.data3,
        bytes.join(NAME_LIST_SEPARATOR)
    )
}

/// Adds the `use` lines a file's text needs for the other crates of the set it names.
impl Generator<'_> {
    /// Returns the exports of API `api` its top-level trait carries, by name.
    fn exports(&self, api: usize) -> Vec<&Method> {
        let spec = self.apis[api];
        let mut listed: Vec<&Method> = self
            .read
            .functions
            .iter()
            .filter(|((namespace, _), _)| spec.namespaces.contains(&namespace.as_str()))
            .map(|(_, function)| function)
            .filter(|function| spec.library.is_some_and(|library| function.library.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(library))))
            .filter(|function| spec.only.is_empty() || spec.only.contains(&function.name.as_str()))
            .collect();
        listed.sort_by(|a, b| a.name.cmp(&b.name));
        listed
    }

    /// Returns the texts of API `api`'s methods, exports and object kinds, each by its constant's name.
    ///
    /// A method's is `Interface::Method`, a kind's `alias::Kind` (src/names.rs `text_name`, `kind_name`).
    fn names(&self, api: usize) -> BTreeMap<String, (String, &'static str)> {
        let mut texts: Vec<(String, &'static str)> = Vec::new();
        for (interface_key, _) in self.interface_api.iter().filter(|(_, a)| **a == api) {
            // Every method as the metadata has it, before a slice: a C table keeps every entry.
            for method in self.all_methods.get(interface_key).unwrap_or(&self.read.interfaces[interface_key].methods) {
                texts.push((names::path(&interface_key.1, &method.name), "method"));
            }
        }
        for function in self.exports(api) {
            texts.push((function.name.clone(), "export"));
        }
        let mut named = BTreeMap::new();
        for (text, what) in texts {
            named.insert(names::text_name(&text), (text, what));
        }
        for kind in self.kinds.iter().filter(|kind| kind.api == api) {
            named.insert(names::kind_name(&kind.name), (names::path(&alias(self.apis[api]), &kind.name), "object kind"));
        }
        named
    }

    /// Returns the `names` module of API `api`, one constant per text of `names`.
    ///
    /// Two texts that would share a constant are an error.
    fn names_text(&self, api: usize) -> Result<String, String> {
        let named = self.names(api);
        let mut seen: HashMap<&str, &str> = HashMap::new();
        // One comment for the module: a comment on each constant would outgrow the file's comment budget. An API of no
        // text has no module.
        if named.is_empty() {
            return Ok(String::new());
        }
        let mut text = "// Each text by which every log, answer and label of the set names a method (`Interface::Method`), an export or an\n// object kind (`alias::Kind`).\n\n".to_string();
        for (name, (value, _)) in &named {
            if let Some(other) = seen.insert(value.as_str(), name.as_str()) {
                return Err(format!("{}: the text {value} has two constants, {other} and {name}", self.apis[api].folder));
            }
            let _ = writeln!(text, "pub const {name}: &str = \"{value}\";");
        }
        let expected: usize = self.interface_api.iter().filter(|(_, a)| **a == api).map(|(k, _)| self.all_methods.get(k).unwrap_or(&self.read.interfaces[k].methods).len()).sum::<usize>()
            + self.exports(api).len()
            + self.kinds.iter().filter(|kind| kind.api == api).count();
        if named.len() != expected {
            return Err(format!("{}: {} texts share a constant with another", self.apis[api].folder, expected - named.len()));
        }
        Ok(text)
    }

    /// Returns the path, from a file of the set, of the constant holding `text`, if any API of the set has one.
    ///
    /// A text is a method's (`Interface::Method`), an export's or a kind's (`alias::Kind`); `names` holds them.
    pub(crate) fn text_path(&self, text: &str) -> Option<String> {
        self.text_paths
            .get_or_init(|| {
                (0..self.apis.len())
                    .flat_map(|api| self.names(api).into_iter().map(move |(name, (text, _))| (text, format!("{}::names::{name}", alias(self.apis[api])))))
                    .collect()
            })
            .get(text)
            .cloned()
    }

    /// Returns the path, from a file of the set, of the constant holding the text of kind `kind` (`alias::Kind`).
    pub(crate) fn kind_path(&self, kind: usize) -> String {
        format!("{}::names::{}", alias(self.apis[self.kinds[kind].api]), names::kind_name(&self.kinds[kind].name))
    }
}

fn with_imports(apis: &[&Api], own: usize, header: &str, body: &str) -> String {
    let mut text = String::new();
    let _ = writeln!(text, "//! {HEADER}");
    if !header.is_empty() {
        let _ = writeln!(text, "//!\n//! {header}");
    }
    text.push(LINE_END);
    let mut imports = Vec::new();
    for (position, api) in apis.iter().enumerate() {
        let needle = format!("{}::", alias(api));
        if position != own && body.lines().any(|line| !line.starts_with(glue::IMPORT_START) && line.contains(&needle)) {
            imports.push(format!("use {} as {};", names::crate_name(&package(api)), alias(api)));
        }
    }
    for import in &imports {
        let _ = writeln!(text, "{import}");
    }
    if !imports.is_empty() {
        text.push(LINE_END);
    }
    text.push_str(body.trim_end());
    text.push(LINE_END);
    text
}

pub fn generate(index: &TypeIndex, apis: &[&Api], out: &Path, writes_glue: bool) -> Result<String, String> {
    generate_over(read_of(index, apis), apis, out, writes_glue)
}

#[cfg(test)]
mod named_tests {
    use super::{Generator, key, read_of};

    /// Checks which structures are plain bits, and so copied: of numbers, handles, ids, arrays and unions of those; not one that points or names.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api>, the page of each.)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_structure_of_plain_bits_is_copied() {
        with_a_generator(|generator| {
            let record = |name: &str| generator.read.records.values().find(|record| record.name == name).unwrap_or_else(|| panic!("no {name}"));
            let copied = [
                ("DXGI_RATIONAL", true),
                ("DXGI_ADAPTER_DESC", true),            // An array of 16-bit units, and a LUID.
                ("D3D12_CLEAR_VALUE", true),            // A union of an array and a structure.
                ("DXGI_SWAP_CHAIN_DESC", true),         // Structures, enumerations and a window's handle.
                ("D3D11_AUTHENTICATED_QUERY_INPUT", true), // A GUID and a handle.
                ("D3D11_SUBRESOURCE_DATA", false),      // A pointer.
                ("D3D12_SO_DECLARATION_ENTRY", false),  // A text.
                ("D3D12_RESOURCE_BARRIER", false),      // A union that names resources.
            ];
            for (name, is_copied) in copied {
                assert_eq!(generator.fields_copy(record(name)), is_copied, "{name}");
            }
        });
    }

    /// Checks that an unnamed union of a structure is written as one, which says that its members share their bytes.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/ns-d3d12-d3d12_clear_value>: a color, or a depth and a stencil.)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_unnamed_union_is_written_as_one() {
        with_a_generator(|generator| {
            let record = generator.read.records.values().find(|record| record.name == "D3D12_CLEAR_VALUE").expect("the structure");
            let mut out = String::new();
            generator.record_text(record, "ClearValue", 4, &mut out);
            assert_eq!(out.matches("/// A C union of `D3D12_CLEAR_VALUE`: every member, each read from the same bytes.\n").count(), 1, "{out}");
        });
    }

    /// Checks a constant's text: its page, then its value; and that what is of no value is no constant, and is listed for the headers' check of neither.
    ///
    /// (<https://learn.microsoft.com/windows/win32/direct3d11/overviews-direct3d-11-resources-limits>: a texture has at most 16,384 texels a side.)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_constant_is_written_with_its_page_and_listed() {
        with_a_generator(|generator| {
            let field = |name: &str| generator.read.constants.values().find(|field| field.name == name).unwrap_or_else(|| panic!("no {name}")).clone();
            let written = |field: &crate::metadata::Field| {
                let mut out = String::new();
                generator.constant_text(field, 3, &mut out);
                out
            };
            let limit = field("D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION");
            let text = written(&limit);
            assert!(text.starts_with("/// The header's `D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION`") && text.ends_with("\npub const D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION: u32 = 0x4000;\n"), "{text}");
            assert_eq!(written(&crate::metadata::Field { constant: None, ..limit }), "");
            written(&field("D3D11_DECODER_PROFILE_MPEG2_VLD"));
            assert_eq!([generator.constants.borrow().get(&3).cloned(), generator.ids.borrow().get(&3).cloned()], [Some(vec!["D3D11_REQ_TEXTURE2D_U_OR_V_DIMENSION".to_string()]), Some(vec!["D3D11_DECODER_PROFILE_MPEG2_VLD".to_string()])]);
        });
    }

    /// Checks which value picks each member of a resource barrier's union: TRANSITION is 0, ALIASING 1 and UAV 2.
    ///
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/ne-d3d12-d3d12_resource_barrier_type>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_member_is_picked_by_the_headers_constant_of_its_name() {
        with_a_generator(|generator| {
            assert_eq!(generator.selected("D3D12_RESOURCE_BARRIER"), Some(("Type", "Anonymous", vec![(0, "Transition"), (1, "Aliasing"), (2, "UAV")])));
            assert_eq!(generator.selected("D3D12_RESOURCE_DESC"), None);
            assert_eq!([generator.picked_by("D3D12_RESOURCE_BARRIER", "Type", "MadeUp"), generator.picked_by("D3D12_RESOURCE_BARRIER", "MadeUp", "UAV"), generator.picked_by("D3D12_BOX", "left", "UAV")], [None, None, None]);
        });
    }

    /// Checks which crate holds a constant: a status code's COM's, another's its API's, and none of another system header or of a library left out.
    ///
    /// d3dx11core.h's `D3DX11_DEFAULT` is of the D3DX library, which no crate here carries.
    #[test]
    fn a_status_code_is_coms_and_any_other_constant_its_apis() {
        let set = crate::api::by_name("direct3d-glue").expect("the set");
        let of = |namespace: &str, name: &str| super::api_of_constant(set, &key(&format!("Windows.Win32.{namespace}"), name)).map(|api| set[api].folder);
        assert_eq!([of("Foundation", "E_FAIL"), of("Foundation", "ERROR_ACCESS_DENIED"), of("Made.Up", "E_FAIL")], [Some("component-object-model"), None, None]);
        assert_eq!([of("Graphics.Direct3D11", "D3D11_MAX_DEPTH"), of("Graphics.Direct3D11", "D3DX11_DEFAULT")], [Some("direct3d-11"), None]);
    }

    /// Checks the structures that stand for a descriptor and for an address, which only Direct3D 12 has.
    ///
    /// Each is the heap or the buffer a call holds, and a place in it.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_descriptor_and_an_address_name_what_they_are_in() {
        with_a_generator(|generator| {
            let written = |folder: &str| {
                let mut out = String::new();
                generator.object_enums(generator.apis.iter().position(|api| api.folder == folder).expect("the API"), &mut out);
                out
            };
            let structures = [
                "pub struct Descriptor<'a, A: Direct3D12> {\n    pub heap: &'a <A as crate::Direct3D12>::DescriptorHeap,\n    pub index: u32,\n}\n",
                "pub struct GpuAddress<'a, A: Direct3D12> {\n    pub resource: &'a <A as crate::Direct3D12>::Resource,\n    pub offset: u64,\n}\n",
            ];
            let (twelve, eleven) = (written("direct3d-12"), written("direct3d-11"));
            assert!(structures.iter().all(|structure| twelve.contains(structure)), "{twelve}");
            assert!(!eleven.contains("pub struct "), "{eleven}");
        });
    }

    /// Checks an interface's id, with its page, and that it is listed for the headers' check.
    ///
    /// D3d11.h's `ID3D11Buffer` is 48570b85-d1ee-4fcd-a250-eb350722b037 (<https://learn.microsoft.com/windows/win32/api/d3d11/nn-d3d11-id3d11buffer>)
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_interfaces_id_is_written_with_its_page_and_listed() {
        with_a_generator(|generator| {
            let api = generator.apis.iter().position(|api| api.folder == "direct3d-11").expect("the API");
            let buffer = generator.interface_named("ID3D11Buffer").expect("an interface");
            let guid = "component_object_model::structures::Guid";
            let page = "/// The header's `IID_ID3D11Buffer`, [as Microsoft documents it](https://learn.microsoft.com/windows/win32/api/d3d11/nn-d3d11-id3d11buffer).";
            let id = format!("pub const IID_ID3D11_BUFFER: {guid} = {guid} {{ data1: 0x48570b85, data2: 0xd1ee, data3: 0x4fcd, data4: [0xa2, 0x50, 0xeb, 0x35, 0x07, 0x22, 0xb0, 0x37] }};");
            assert_eq!(generator.interface_id(buffer, api), Some(format!("{page}\n{id}\n")));
            assert_eq!(generator.ids.borrow().get(&api), Some(&vec!["IID_ID3D11Buffer".to_string()]));
        });
    }

    /// Checks the name of the length of an array a parameter points at: its interface's, its method's and its own.
    ///
    /// It is listed with what C names it by.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_arrays_length_is_named_by_its_parameter() {
        with_a_generator(|generator| {
            let context = generator.interface_named("ID3D11DeviceContext").expect("an interface");
            let method = generator.read.interfaces[context].methods.iter().find(|method| method.name == "OMSetBlendState").expect("a method");
            let factor = method.params.iter().find(|param| param.name == "BlendFactor").expect("a parameter");
            let length = generator.length_constant(super::At { api: 3, api_type: super::API_OF_AN_OBJECT }, method, factor, 4, "ID3D11DeviceContext::OMSetBlendState");
            assert_eq!(length, "crate::constants::DEVICE_CONTEXT_OM_SET_BLEND_STATE_BLEND_FACTOR_LENGTH");
            let listed: Vec<(String, i128, String)> = generator.lengths.borrow()[&3].iter().map(|(name, (length, documented, _))| (name.clone(), *length, documented.clone())).collect();
            assert_eq!(listed, [("DEVICE_CONTEXT_OM_SET_BLEND_STATE_BLEND_FACTOR_LENGTH".to_string(), 4, "ID3D11DeviceContext::OMSetBlendState(BlendFactor)".to_string())]);
        });
    }

    #[test]
    fn an_id_is_written_in_the_parts_its_registry_form_has() {
        let guid = crate::metadata::Guid { data1: 0xc, data2: 0x1, data3: 0xffff, data4: [0xc0, 0, 0, 0, 0, 0, 0, 0x46] };
        assert_eq!(super::guid_text(guid, "a::Guid"), "a::Guid { data1: 0x0000000c, data2: 0x0001, data3: 0xffff, data4: [0xc0, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x46] }");
    }

    /// Runs `test` with a generator of the whole Direct3D set.
    fn with_a_generator(test: impl FnOnce(&Generator<'_>)) {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let set = crate::api::by_name("direct3d-glue").expect("the set");
        test(&Generator::over(read_of(&index, set), set).expect("a generator of the set"));
    }

    /// Checks that an interface, its kind, its trait and what a method's description is are each found by the documented name, and none by another.
    ///
    /// `ID3D11Device5` is the newest `ID3D11Device`; `CreateDescriptorHeap` takes a `D3D12_DESCRIPTOR_HEAP_DESC`
    /// (<https://learn.microsoft.com/windows/win32/api/d3d12/nf-d3d12-id3d12device-createdescriptorheap>).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_is_found_by_its_documented_name() {
        with_a_generator(|generator| {
            let names = ["ID3D11Device", "ID3D11Device5", "ID3D12Fence", "IMadeUp"];
            assert_eq!(names.map(|name| generator.interface_named(name).map(|key| key.0.as_str())), [Some("Windows.Win32.Graphics.Direct3D11"), Some("Windows.Win32.Graphics.Direct3D11"), Some("Windows.Win32.Graphics.Direct3D12"), None]);
            assert_eq!(names.map(|name| generator.kind_named(name).map(|kind| generator.kinds[kind].name.as_str())), [Some("Device"), Some("Device"), Some("Fence"), None]);
            assert_eq!(names.map(|name| generator.trait_named(name)), [Some("Device"), Some("Device5"), Some("Fence"), None]);
            let twelve = generator.apis.iter().position(|api| api.folder == "direct3d-12").expect("the API");
            assert_eq!(generator.kinds_of(twelve).map(|kind| generator.kinds[kind].name.as_str()).collect::<std::collections::BTreeSet<_>>(), super::KINDS_OF_TWELVE.into());
            let described = |place: &str, param: &str| generator.described_by(place, param);
            assert_eq!(described("ID3D12Device::CreateDescriptorHeap", "pDescriptorHeapDesc"), Some(key("Windows.Win32.Graphics.Direct3D12", "D3D12_DESCRIPTOR_HEAP_DESC")));
            assert_eq!(described("ID3D12Device::CreateCommittedResource", "pDesc"), Some(key("Windows.Win32.Graphics.Direct3D12", "D3D12_RESOURCE_DESC")));
            assert_eq!([described("ID3D12Device::CreateDescriptorHeap", "pDesc"), described("ID3D12Device::MadeUp", "pDesc"), described("IMadeUp::CreateDescriptorHeap", "pDescriptorHeapDesc"), described("CreateDescriptorHeap", "pDescriptorHeapDesc")], [None, None, None, None]);
        });
    }
}

/// Gives `test` the generator of the trait layer of the APIs `apis`, once it has written that to `out`.
#[cfg(test)]
fn generated(index: &TypeIndex, apis: &[&Api], out: &Path, test: impl FnOnce(&Generator<'_>)) {
    let generator = Generator::over(read_of(index, apis), apis).expect("a generator of the APIs");
    write_over(&generator, apis, out, false).expect("the trait layer");
    test(&generator);
}

/// Returns `generate` over the metadata `read` of the APIs `apis` (`read_of`).
fn generate_over(read: metadata::Namespaces, apis: &[&Api], out: &Path, writes_glue: bool) -> Result<String, String> {
    write_over(&Generator::over(read, apis)?, apis, out, writes_glue)
}

/// Writes what `generator` generates of the APIs `apis` to `out`, and returns its report.
fn write_over(generator: &Generator<'_>, apis: &[&Api], out: &Path, writes_glue: bool) -> Result<String, String> {
    let mut report = String::new();
    // Traits first: they decide which enums and which records of other namespaces the data files hold.
    let mut trait_texts: BTreeMap<Key, String> = BTreeMap::new();
    for interface_key in generator.interface_api.keys() {
        let mut text = String::new();
        generator.interface_trait(interface_key, &mut text);
        trait_texts.insert(interface_key.clone(), text);
    }
    // A root whose subtree never names Self::Api holds no `type Api`: no caller would ever see it.
    for root in trait_texts.keys().filter(|k| generator.chain_root(k) == **k).cloned().collect::<Vec<_>>() {
        let uses = trait_texts.iter().any(|(k, text)| generator.chain_root(k) == root && text.contains(API_OF_AN_OBJECT));
        if !uses {
            let api = generator.interface_api[&root];
            let line = format!("    type Api: {};\n", generator.top_name(api));
            if let Some(text) = trait_texts.get_mut(&root) {
                *text = text.replacen(&format!("{line}\n"), "", 1).replacen(&line, "", 1);
            }
            generator.apiless.borrow_mut().insert(root);
        }
    }
    let mut traits: Vec<String> = vec![String::new(); apis.len()];
    let mut ordered: Vec<&Key> = trait_texts.keys().collect();
    ordered.sort_by_key(|k| (generator.interface_api[*k], generator.trait_names[*k].clone()));
    for interface_key in ordered {
        traits[generator.interface_api[interface_key]].push_str(&trait_texts[interface_key]);
    }
    for api in 0..apis.len() {
        // A first pass only finds what the exports name; the tops are written after the records.
        generator.top_trait(api, &mut String::new());
    }
    // Records: every one of each API's own namespaces, then those of other namespaces they name, until none is new.
    let mut structures: Vec<String> = vec![String::new(); apis.len()];
    let mut enumerations: Vec<String> = vec![String::new(); apis.len()];
    let mut written: BTreeSet<Key> = BTreeSet::new();
    loop {
        let pending: Vec<(Key, usize)> = generator
            .record_api
            .borrow()
            .iter()
            .filter(|(k, _)| !written.contains(*k))
            .map(|(k, &a)| (k.clone(), a))
            .collect();
        if pending.is_empty() {
            break;
        }
        for (record_key, api) in pending {
            written.insert(record_key.clone());
            let Some(record) = generator.read.records.get(&record_key) else { continue };
            let name = generator.record_name(&record_key);
            match record.kind {
                RecordKind::Enum => generator.enumeration_text(record, &name, api, &mut enumerations[api]),
                RecordKind::Typedef => {
                    if let Typedef::Newtype = generator.typedef_form(&record_key) {
                        generator.typedef_text(record, &name, &mut structures[api]);
                    }
                }
                RecordKind::Struct | RecordKind::Union => {
                    generator.record_text(record, &name, api, &mut structures[api]);
                    generator.structures.borrow_mut().entry(api).or_default().push(record_key);
                }
                RecordKind::Delegate => {}
            }
        }
    }
    let mut constants: Vec<String> = vec![String::new(); apis.len()];
    for (constant_key, field) in &generator.read.constants {
        if let Some(api) = api_of_constant(apis, constant_key) {
            generator.constant_text(field, api, &mut constants[api]);
        }
    }
    for (interface_key, &api) in &generator.interface_api {
        constants[api].extend(generator.interface_id(interface_key, api));
    }
    for (api, lengths) in generator.lengths.borrow().iter() {
        for (name, (length, c_name, link)) in lengths {
            constants[*api].push_str(&doc_line("", c_name, link.as_deref()));
            let _ = writeln!(constants[*api], "pub const {name}: usize = {length};");
        }
    }
    let mut tops: Vec<String> = Vec::new();
    for api in 0..apis.len() {
        let mut body = String::new();
        generator.top_trait(api, &mut body);
        tops.push(body);
    }
    // The COM crate's own two types.
    structures[0].insert_str(
        0,
        "/// The header's `GUID`, [as Microsoft documents it](https://learn.microsoft.com/windows/win32/api/guiddef/ns-guiddef-guid).\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Guid {\n    pub data1: u32,\n    pub data2: u16,\n    pub data3: u16,\n    pub data4: [u8; crate::constants::GUID_DATA4_LENGTH],\n}\n\n/// The header's `HRESULT`, [as Microsoft documents it](https://learn.microsoft.com/windows/win32/com/structure-of-com-error-codes).\n#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct HResult(pub i32);\n\n/// A COM object of no kind of these APIs, held by one counted reference while any clone lives; equal to another\n/// holding the same object (COM's identity, its `IUnknown` address).\n#[derive(Clone)]\npub struct Foreign {\n    identity: usize,\n    object: std::sync::Arc<dyn core::any::Any + Send + Sync>,\n}\n\nimpl Foreign {\n    /// Wraps the glue's own holder of an object, told apart by `identity`.\n    pub fn new(identity: usize, object: std::sync::Arc<dyn core::any::Any + Send + Sync>) -> Foreign {\n        Foreign { identity, object }\n    }\n\n    /// Returns the holder, which only the glue that made it can read back.\n    pub fn object(&self) -> &(dyn core::any::Any + Send + Sync) {\n        &*self.object\n    }\n\n    /// Returns the object's identity.\n    pub fn identity(&self) -> usize {\n        self.identity\n    }\n}\n\nimpl PartialEq for Foreign {\n    fn eq(&self, other: &Foreign) -> bool {\n        self.identity == other.identity\n    }\n}\n\nimpl Eq for Foreign {}\n\nimpl core::hash::Hash for Foreign {\n    fn hash<H: core::hash::Hasher>(&self, state: &mut H) {\n        self.identity.hash(state);\n    }\n}\n\nimpl core::fmt::Debug for Foreign {\n    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {\n        formatter.debug_struct(\"Foreign\").field(\"identity\", &self.identity).finish_non_exhaustive()\n    }\n}\n\n/// Bytes another party holds and may change while they are written, with the memory writer that writes them.\npub struct HeldBytesMut<'a, Bytes: wcontainers_volatile_bytes::VolatileBytesMut> {\n    pub bytes: &'a mut Bytes,\n    pub memory_writer: &'a mut Bytes::MemoryWriter,\n}\n\n",
    );
    constants[0].insert_str(
        0,
        "/// The header's `GUID::Data4` length, [as Microsoft documents it](https://learn.microsoft.com/windows/win32/api/guiddef/ns-guiddef-guid).\npub const GUID_DATA4_LENGTH: usize = 8;\n\n",
    );
    for (api, spec) in apis.iter().enumerate() {
        let folder = out.join(CRATES_FOLDER).join(spec.folder);
        std::fs::create_dir_all(&folder).map_err(|error| format!("{}: {error}", folder.display()))?;
        let mut interface = String::new();
        let mut modules = Vec::new();
        let names = generator.names_text(api)?;
        for (module, body) in [(Module::Constants, &constants[api]), (Module::Enumerations, &enumerations[api]), (Module::Structures, &structures[api]), (Module::Names, &names)] {
            if !body.is_empty() {
                modules.push(module.file());
                let text = with_imports(apis, api, "", body);
                std::fs::write(folder.join(format!("{}.rs", module.file())), text).map_err(|error| error.to_string())?;
            }
        }
        for module in &modules {
            let _ = writeln!(interface, "pub mod {module};");
        }
        if !modules.is_empty() {
            interface.push(LINE_END);
        }
        interface.push_str(&tops[api]);
        interface.push_str(&traits[api]);
        let mut enums = String::new();
        generator.object_enums(api, &mut enums);
        interface.push_str(&enums);
        let interface = interface.replace("crate::structures::", "structures::").replace("crate::enumerations::", "enumerations::").replace("crate::constants::", "constants::");
        let interface = rewrite_root_paths(&interface);
        // The status is named as `HResult`, so that each trait's reasoned exclusion of the shared error names it. (COM's own
        // crate names it as `crate::`, never by this path.)
        let interface = if interface.contains("component_object_model::structures::HResult") {
            format!(
                "use wcontainers_component_object_model::structures::HResult;\n\n{}",
                interface.replace("component_object_model::structures::HResult", "HResult")
            )
        } else {
            interface
        };
        std::fs::write(folder.join(INTERFACE_FILE), with_imports(apis, api, spec.summary, &interface)).map_err(|error| error.to_string())?;
        let mut manifest = String::new();
        let _ = writeln!(manifest, "[package]\nname = \"{}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n", package(spec));
        let _ = writeln!(manifest, "[lib]\npath = \"interface.rs\"\n");
        let all_text: String = [&interface, &constants[api], &enumerations[api], &structures[api]].iter().map(|s| s.as_str()).collect();
        let _ = writeln!(manifest, "[dependencies]");
        for (other, other_spec) in apis.iter().enumerate() {
            if other != api && all_text.contains(&format!("{}::", alias(other_spec))) {
                let _ = writeln!(manifest, "{} = {{ path = \"../{}\" }}", package(other_spec), other_spec.folder);
                if !spec.depends_on.contains(&other_spec.folder) {
                    let _ = writeln!(report, "UNDECLARED DEPENDENCY: {} names {} (add it to depends_on in src/api.rs)", spec.folder, other_spec.folder);
                }
            }
        }
        if all_text.contains("wcontainers_volatile_bytes::") {
            let _ = writeln!(manifest, "wcontainers-volatile-bytes = {{ path = \"../volatile-bytes\" }}");
        }
        let _ = writeln!(manifest, "\n[lints]\nworkspace = true");
        std::fs::write(folder.join(MANIFEST_FILE), manifest).map_err(|error| error.to_string())?;
        if api == 0 {
            crate::runtime::write(&folder)?;
        }
        let interfaces = generator.interface_api.values().filter(|&&a| a == api).count();
        let methods: usize = generator
            .interface_api
            .iter()
            .filter(|(_, a)| **a == api)
            .map(|(k, _)| generator.read.interfaces[k].methods.len())
            .sum();
        let kinds = generator.kinds.iter().filter(|kind| kind.api == api).count();
        let _ = writeln!(report, "CRATE {}: interfaces {interfaces} methods {methods} object kinds {kinds}", spec.folder);
    }
    // Default deny: every method's parameters and returns classified by kind, before any glue is written.
    let classified = kinds::classify(generator)?;
    let kinds_report = classified.report.clone();
    *generator.classified.borrow_mut() = Some(classified);
    // The glue: each API's direct crate (AC3); Direct3D 12 is cut to what its users call.
    let mut failures: Vec<String> = Vec::new();
    if writes_glue {
        let writer = glue::Writer::new(generator);
        // The plain data's shapes, which every glue reads (a value that holds nothing is written as literals).
        glue::read_shapes(&writer, &out.join(CRATES_FOLDER));
        for (api, spec) in apis.iter().enumerate().skip(1) {
            let folder = out.join(CRATES_FOLDER).join(spec.folder);
            report.push_str(&glue::write_direct(&writer, api, &folder)?);
        }
        // The APIs with a top-level trait (all but COM), each of which has a recorder, a hostile set and a suite.
        let topped: Vec<(usize, &&Api)> = apis.iter().enumerate().filter(|(_, spec)| spec.top_trait.is_some()).collect();
        // The whole APIs' recorders, which stand for the system in the hostile tests on any machine.
        for &(api, spec) in &topped {
            let folder = out.join(CRATES_FOLDER).join(spec.folder);
            report.push_str(&glue::write_recorder(&writer, api, &folder)?);
            // The served form, which an implementation of our own implements by what it serves.
            report.push_str(&glue::write_served(&writer, api, &folder)?);
            // Direct3D 11's recorder carries the hand-written tests of the recorders.
            if spec.folder == crate::api::DIRECT3D_11.folder {
                let tests = folder.join(IMPLEMENTATIONS_FOLDER).join(RECORDER_FOLDER).join(TESTS_FOLDER);
                std::fs::create_dir_all(&tests).map_err(|error| error.to_string())?;
                for (name, text) in RECORDER_TESTS {
                    // A file whose tests share the recorders' logs and the counts of objects alive declares the guard
                    // `serial`, and each of its tests runs alone (src/glue_write.rs `serialized`).
                    let text = if text.contains(SERIAL_GUARD) { glue::serialized(text) } else { (*text).to_string() };
                    std::fs::write(tests.join(name), text).map_err(|error| format!("{name}: {error}"))?;
                }
            }
        }
        // The hostile implementation set and its driver (src/glue_hostile.rs).
        for &(api, spec) in &topped {
            report.push_str(&glue::write_hostile(&writer, api, &out.join(CRATES_FOLDER).join(spec.folder))?);
        }
        // Each API's conformance suite, run by every implementation of the set (src/glue_hostile.rs).
        for &(api, spec) in &topped {
            report.push_str(&glue::write_suite(&writer, api, &out.join(CRATES_FOLDER).join(spec.folder))?);
        }
        // The hostile C caller over every table and export (src/glue_c_caller.rs).
        report.push_str(&glue::write_c_caller(&writer, &out.join(CRATES_FOLDER))?);
        // The C between the two glues, which reads what crosses by the header's own names (src/glue_between.rs).
        report.push_str(&glue::write_between(&writer, &out.join(CRATES_FOLDER))?);
        // Each recorder, served and hostile crate depends only on the packages its code names.
        for &(_, spec) in &topped {
            for form in [RECORDER_FOLDER, glue::SERVED_FOLDER, HOSTILE_FOLDER] {
                drop_unused_dependencies(&out.join(CRATES_FOLDER).join(spec.folder).join(IMPLEMENTATIONS_FOLDER).join(form)).map_err(|failure| format!("DEPENDENCIES: {failure}"))?;
            }
        }
        let mut glued = writer.glued.borrow().clone();
        glued.sort();
        let _ = writeln!(report, "GLUED {} (the serving glue's entry or export calls the implementation): {}", glued.len(), glued.join(NAME_LIST_SEPARATOR));
        // Every method the serving glue does not carry, with what each glue wrote for it, from the record kept as their
        // text was written (src/glue.rs `Outcome`): the report and the glue cannot disagree.
        let outcomes = writer.outcomes.borrow().clone();
        let not_glued: Vec<(&String, &glue::Outcome)> = outcomes.iter().filter(|(_, outcome)| !outcome.serving.iter().any(|what| what.starts_with(glue::GLUED))).collect();
        let _ = writeln!(report, "NOT GLUED {} (each refused by its form, as each glue wrote it):", not_glued.len());
        let mut by_answer: BTreeMap<String, usize> = BTreeMap::new();
        let mut reasons: BTreeMap<String, usize> = BTreeMap::new();
        for (place, outcome) in &not_glued {
            let reason = outcome.reason.clone().unwrap_or_else(|| "no reason recorded".to_string());
            let serving: Vec<String> = outcome.serving.iter().cloned().collect();
            let calling: Vec<String> = outcome.calling.iter().cloned().collect();
            let calling = if calling.is_empty() { "no trait method (not in the set)".to_string() } else { calling.join(" | ") };
            let _ = writeln!(report, "  {place}: {reason}\n      serving: {}\n      calling: {calling}", serving.join(" | "));
            for what in &outcome.serving {
                *by_answer.entry(format!("serving {what}")).or_default() += 1;
            }
            *reasons.entry(reason.rsplit(": ").next().unwrap_or("").to_string()).or_default() += 1;
        }
        let _ = writeln!(report, "NULL ENTRIES {} (a table entry the generator could not write fails it)", writer.failures.borrow().iter().filter(|f| f.starts_with("NULL ENTRY")).count());
        let _ = writeln!(report, "NOT GLUED BY ENTRY:");
        for (what, count) in &by_answer {
            let _ = writeln!(report, "  {count:>4}  {what}");
        }
        let _ = writeln!(report, "NOT GLUED BY FORM:");
        for (reason, count) in &reasons {
            let _ = writeln!(report, "  {count:>4}  {reason}");
        }
        failures.extend(writer.failures.borrow().iter().cloned());
    }
    let _ = writeln!(report, "ROWS (parameters, fields and returns mapped by each row of MAPPING.md):");
    for &row in Row::ALL {
        let _ = writeln!(report, "  {:>6}  {row:?}: {}", generator.rows.borrow().get(&row).copied().unwrap_or(0), row.statement());
    }
    let unmapped = generator.unmapped.borrow();
    let _ = writeln!(report, "UNMAPPED {} (each needs an exception line in src/api.rs):", unmapped.len());
    for line in unmapped.iter() {
        let _ = writeln!(report, "  {line}");
    }
    // Each row with how many parameters, fields and returns of the set it maps (the report's ROWS), so that a change of
    // what any row maps changes this file.
    let mut mapping = String::from("# The mapping rule\n\nWritten by tools/api-crate-generator from src/mapping.rs; do not edit. Uses: how many parameters, fields\nand returns of the set it was written for each row maps.\n\n| Row | C form -> Rust form | Uses |\n|---|---|---|\n");
    for &row in Row::ALL {
        let _ = writeln!(mapping, "| {row:?} | {} | {} |", row.statement(), generator.rows.borrow().get(&row).copied().unwrap_or(0));
    }
    std::fs::write(out.join("MAPPING.md"), mapping).map_err(|error| error.to_string())?;
    // Each direct crate exports only what another crate of the set names (src/visibility.rs).
    if writes_glue {
        let folders: Vec<&str> = apis.iter().skip(1).map(|api| api.folder).collect();
        report.push_str(&crate::visibility::narrow(out, &folders)?);
    }
    format_written(out)?;
    // No null entry, no panicking body (src/complete.rs).
    if writes_glue {
        report.push_str(&crate::complete::check(out, &failures).map_err(|failure| format!("{report}{failure}"))?);
    }
    report.push_str(&kinds_report);
    // Every mark's reason matched to what it relies on, and every hostile test the rows owe written.
    report.push_str(&crate::undo::check(out)?);
    // Every safe trait of the other party asked once per value: the glue carries the answer (src/trust.rs).
    let asked = crate::trust::check(out, Some(&generator.asked.borrow())).map_err(|failure| format!("{report}{failure}"))?;
    report.push_str(&asked);
    if let Some(classified) = generator.classified.borrow().as_ref() {
        match kinds::check_tests(classified, out, writes_glue) {
            Ok(tests) => report.push_str(&tests),
            // The whole report goes with the failure, so that a reader sees what was written.
            Err(failure) => return Err(format!("{report}{failure}")),
        }
    }
    Ok(report)
}

/// Names the items of a direct crate's own API's interface crate by the crate's alias.
fn rewrite_direct_paths(text: &str, generator: &Generator<'_>, api: usize) -> String {
    text.replace("crate::", &format!("{}::", alias(generator.apis[api])))
}

/// Names the items of the crate's root without `crate::`, as interface.rs does.
fn rewrite_root_paths(text: &str) -> String {
    text.replace("<Self::Api as crate::", "<Self::Api as ").replace("<Self as crate::", "<Self as ").replace("<A as crate::", "<A as ").replace("&crate::", "&").replace("(crate::", "(").replace(" crate::", " ").replace("<crate::", "<").replace("[crate::", "[")
}

/// Formats every Rust file written with the toolchain's rustfmt, so that the output is the formatter's.
fn format_written(out: &Path) -> Result<(), String> {
    let mut files = Vec::new();
    let mut folders = vec![out.to_path_buf()];
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(&folder).map_err(|error| format!("{}: {error}", folder.display()))? {
            let path = entry.map_err(|error| error.to_string())?.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == RUST_EXTENSION) {
                files.push(path);
            }
        }
    }
    files.sort();
    let status = std::process::Command::new("rustfmt")
        .args(["--edition", "2024"])
        .args(&files)
        .status()
        .map_err(|error| format!("rustfmt: {error}"))?;
    if status.success() { Ok(()) } else { Err(format!("rustfmt: {status}")) }
}

/// Adds each line of `dev` to a manifest's `[dev-dependencies]`, but a package the manifest names already.
///
/// The table is made before the manifest's lint tables when it has none.
pub(crate) fn with_dev_dependencies(manifest: &str, dev: &[String]) -> String {
    let named = |line: &str| line.split(' ').next().unwrap_or_default().to_string();
    let present: BTreeSet<String> = manifest.lines().filter(|line| line.contains("= {") || line.contains("= \"")).map(named).collect();
    let mut seen = BTreeSet::new();
    let added: Vec<&String> = dev.iter().filter(|line| !present.contains(&named(line)) && seen.insert(named(line))).collect();
    if added.is_empty() {
        return manifest.to_string();
    }
    let lines: String = added.iter().map(|line| format!("{line}\n")).collect();
    let mut text = manifest.to_string();
    if let Some(at) = text.find(DEV_DEPENDENCIES) {
        text.insert_str(at + DEV_DEPENDENCIES.len(), &lines);
    } else {
        let at = text.find("\n# A C boundary").unwrap_or(text.len());
        text.insert_str(at, &format!("\n[dev-dependencies]\n{lines}"));
    }
    text
}

/// Rewrites the manifest of the package in `folder` so that its library names each of its `[dependencies]`.
///
/// One only its tests name moves to `[dev-dependencies]`, and one nothing names goes. A test is a file under `tests/`
/// or the path of a `[[test]]`, or a module of a file built for tests alone; the library is every other Rust file under the
/// folder; each takes in the files its `#[path = "..."]` lines name.
fn drop_unused_dependencies(folder: &Path) -> Result<(), String> {
    let manifest_path = folder.join(MANIFEST_FILE);
    let manifest = std::fs::read_to_string(&manifest_path).map_err(|error| format!("{}: {error}", manifest_path.display()))?;
    let mut tests: Vec<std::path::PathBuf> = test_paths(&manifest).map(|path| folder.join(path)).collect();
    let mut library = Vec::new();
    let mut folders = vec![folder.to_path_buf()];
    while let Some(at) = folders.pop() {
        for entry in std::fs::read_dir(&at).map_err(|error| format!("{}: {error}", at.display()))?.flatten() {
            let path = entry.path();
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == RUST_EXTENSION) {
                if path.starts_with(folder.join(TESTS_FOLDER)) || tests.contains(&path) {
                    tests.push(path);
                } else {
                    library.push(path);
                }
            }
        }
    }
    let (library_code, own_tests) = apart_from_tests(&code_taken_in(library)?);
    let test_code = code_taken_in(tests)? + &own_tests;
    std::fs::write(&manifest_path, with_dependencies_named(&manifest, &library_code, &test_code)).map_err(|error| format!("{}: {error}", manifest_path.display()))
}

/// The member of a list of descriptors a parameter is (src/api.rs `Exception::DescriptorOf`'s list).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ListMember {
    /// The number of descriptors.
    Count,
    /// The flag that says the descriptors are one range.
    Range,
}

/// Splits `code` into its library's and its modules built for tests alone, each to the brace that ends it at no indent.
fn apart_from_tests(code: &str) -> (String, String) {
    let mut parts = code.split("#[cfg(test)]\nmod ");
    let mut library = parts.next().unwrap_or_default().to_string();
    let mut tests = String::new();
    for part in parts {
        let (test, rest) = part.split_once("\n}\n").unwrap_or((part, ""));
        tests.push_str(test);
        library.push_str(rest);
    }
    (library, tests)
}

/// Returns the text of `files` and of every file they take in by `#[path = "..."]`, each read once.
fn code_taken_in(mut files: Vec<std::path::PathBuf>) -> Result<String, String> {
    let mut read = BTreeSet::new();
    let mut code = String::new();
    while let Some(file) = files.pop() {
        // One file reached by several paths is read once.
        let file = std::fs::canonicalize(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        if !read.insert(file.clone()) {
            continue;
        }
        let text = std::fs::read_to_string(&file).map_err(|error| format!("{}: {error}", file.display()))?;
        files.extend(path_attributes(&text).map(|taken| file.with_file_name(taken)));
        code.push_str(&text);
    }
    Ok(code)
}

/// Returns the files `code` takes in by `#[path = "..."]`, as written.
fn path_attributes(code: &str) -> impl Iterator<Item = &str> {
    code.lines().filter_map(|line| line.trim().strip_prefix("#[path = \"").and_then(|rest| rest.strip_suffix("\"]")))
}

/// Returns the path of each `[[test]]` of `manifest`, as written.
fn test_paths(manifest: &str) -> impl Iterator<Item = &str> {
    let mut section = "";
    manifest.lines().filter_map(move |line| {
        if line.starts_with(LIST_OPEN) {
            section = line;
        }
        line.strip_prefix("path = \"").and_then(|rest| rest.strip_suffix('"')).filter(|_| section == "[[test]]")
    })
}

/// Returns `manifest` with each of its `[dependencies]` kept only where `library` names its crate as a whole word.
///
/// One only `tests` names moves to the end of `[dev-dependencies]` (made before `[lints]` where there is none), and one
/// neither names is dropped.
fn with_dependencies_named(manifest: &str, library: &str, tests: &str) -> String {
    let mut section = "";
    let mut kept = String::new();
    let mut moved = String::new();
    for line in manifest.split_inclusive(LINE_END) {
        if line.starts_with(LIST_OPEN) {
            section = line.trim_end();
        }
        let dependency = names::crate_name(line.split(" = ").next().unwrap_or_default());
        if section != "[dependencies]" || !line.contains(" = ") || names_word(library, &dependency) {
            kept.push_str(line);
        } else if names_word(tests, &dependency) {
            moved.push_str(line);
        }
    }
    if moved.is_empty() {
        return kept;
    }
    match kept.find(DEV_DEPENDENCIES) {
        Some(at) => {
            let end = kept[at..].find("\n\n").map_or(kept.len(), |blank| at + blank + 1);
            kept.insert_str(end, &moved);
        }
        None => {
            let at = kept.find("\n[lints]").map_or(kept.len(), |lints| lints + 1);
            kept.insert_str(at, &format!("[dev-dependencies]\n{moved}\n"));
        }
    }
    kept
}

/// Returns whether `code` holds `word` with no letter, digit or `_` on either side.
fn names_word(code: &str, word: &str) -> bool {
    let part_of_a_word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == WORD_SEPARATOR);
    code.match_indices(word).any(|(at, _)| !part_of_a_word(code[..at].chars().next_back()) && !part_of_a_word(code[at + word.len()..].chars().next()))
}

#[cfg(test)]
mod dependency_tests {
    /// Checks that a module built for tests alone is no part of the library, and what comes after it is.
    #[test]
    fn a_test_module_is_apart_from_the_library() {
        let code = "use a::B;\n#[cfg(test)]\nmod one {\n    use c::D;\n}\nfn after() {}\n#[cfg(test)]\nmod two {\n    fn e() {}\n}\n";
        assert_eq!(super::apart_from_tests(code), ("use a::B;\nfn after() {}\n".to_string(), "one {\n    use c::D;two {\n    fn e() {}".to_string()));
        assert_eq!(super::apart_from_tests("fn alone() {}\n"), ("fn alone() {}\n".to_string(), String::new()));
    }

    use super::{drop_unused_dependencies, names_word, path_attributes, test_paths, with_dependencies_named};

    #[test]
    fn a_file_taken_in_is_each_path_lines_path() {
        let code = "#[path = \"../direct/data.rs\"]\nmod data;\n    #[path = \"inner.rs\"]\n    mod inner;\n// #[path] in prose\n#[path(other)]\n#[doc = \"a\"]\n";
        assert_eq!(path_attributes(code).collect::<Vec<_>>(), vec!["../direct/data.rs", "inner.rs"]);
    }

    /// Checks that a word is named only whole: never as a part of a longer name, on either side.
    #[test]
    fn a_word_is_named_only_whole() {
        assert!(names_word("use wcontainers_a as a;", "wcontainers_a"));
        assert!(names_word("wcontainers_a::X", "wcontainers_a"));
        assert!(names_word("wcontainers_a", "wcontainers_a"));
        assert!(names_word("wcontainers_a_direct::X; wcontainers_a::Y", "wcontainers_a"));
        assert!(!names_word("wcontainers_a_direct::X", "wcontainers_a"));
        assert!(!names_word("wcontainers_a2::X", "wcontainers_a"));
        assert!(!names_word("xwcontainers_a::X", "wcontainers_a"));
        assert!(!names_word("_wcontainers_a::X", "wcontainers_a"));
        assert!(!names_word("", "wcontainers_a"));
    }

    /// Checks that only a dependency nothing names goes, and one only the tests name moves to the end of the dev-dependencies.
    ///
    /// The package's own lines, other sections and the library's dependencies stay, in order.
    #[test]
    fn a_dependency_stays_moves_to_the_tests_or_goes_by_who_names_it() {
        let head = "[package]\nname = \"wcontainers-x\"\n\n[lib]\npath = \"x.rs\"\n\n[[test]]\nname = \"t\"\npath = \"t.rs\"\n\n";
        let dependencies = "[dependencies]\nwcontainers-a = { path = \"../a\" }\nwcontainers-a-direct = { path = \"../a/direct\" }\nwcontainers-b = { path = \"../b\" }\n\n";
        let dev = "[dev-dependencies]\nwcontainers-c = { path = \"../c\" }\n\n";
        let lints = "[lints]\nworkspace = true\n";
        let manifest = format!("{head}{dependencies}{dev}{lints}");
        let library = "use wcontainers_a as a;\nfn f() { wcontainers_b::g() }";
        assert_eq!(with_dependencies_named(&manifest, library, ""), format!("{head}[dependencies]\nwcontainers-a = {{ path = \"../a\" }}\nwcontainers-b = {{ path = \"../b\" }}\n\n{dev}{lints}"));
        assert_eq!(
            with_dependencies_named(&manifest, library, "use wcontainers_a_direct as d;"),
            format!("{head}[dependencies]\nwcontainers-a = {{ path = \"../a\" }}\nwcontainers-b = {{ path = \"../b\" }}\n\n[dev-dependencies]\nwcontainers-c = {{ path = \"../c\" }}\nwcontainers-a-direct = {{ path = \"../a/direct\" }}\n\n{lints}")
        );
        // A name a test's longer one holds is not named by it: the dependency goes.
        assert_eq!(with_dependencies_named(&manifest, library, "use wcontainers_a_directly as d;"), with_dependencies_named(&manifest, library, ""));
        let everything = "use wcontainers_a as a;\nuse wcontainers_a_direct as d;\nuse wcontainers_b as b;";
        assert_eq!(with_dependencies_named(&manifest, everything, ""), manifest);
        // Dev-dependencies that end the manifest gain the moved line at its end.
        let dev_last = format!("{head}{dependencies}[dev-dependencies]\nwcontainers-c = {{ path = \"../c\" }}\n");
        assert_eq!(
            with_dependencies_named(&dev_last, library, "wcontainers_a_direct::f()"),
            format!("{head}[dependencies]\nwcontainers-a = {{ path = \"../a\" }}\nwcontainers-b = {{ path = \"../b\" }}\n\n[dev-dependencies]\nwcontainers-c = {{ path = \"../c\" }}\nwcontainers-a-direct = {{ path = \"../a/direct\" }}\n")
        );
        // With neither dev-dependencies nor lints, they are made at the end.
        let alone = "[dependencies]\nwcontainers-a = { path = \"../a\" }\nwcontainers-a-direct = { path = \"../a/direct\" }\n";
        assert_eq!(with_dependencies_named(alone, library, "wcontainers_a_direct::f()"), "[dependencies]\nwcontainers-a = { path = \"../a\" }\n[dev-dependencies]\nwcontainers-a-direct = { path = \"../a/direct\" }\n\n");
        // With no dev-dependencies, they are made before the lints.
        let without_dev = format!("{head}{dependencies}{lints}");
        assert_eq!(
            with_dependencies_named(&without_dev, library, "wcontainers_a_direct::f()"),
            format!("{head}[dependencies]\nwcontainers-a = {{ path = \"../a\" }}\nwcontainers-b = {{ path = \"../b\" }}\n\n[dev-dependencies]\nwcontainers-a-direct = {{ path = \"../a/direct\" }}\n\n{lints}")
        );
    }

    /// Checks, over a package's folder.
    ///
    /// A dependency its library's Rust files (one taken in by path from outside the folder too) name stays, one only a
    /// test file names moves to the dev-dependencies, and one only a file that is not Rust names goes.
    #[test]
    fn a_packages_dependencies_are_judged_by_its_rust_files() {
        let root = std::env::temp_dir().join(format!("gac-dependencies-{}-{:?}", std::process::id(), std::thread::current().id()));
        let folder = root.join("package");
        let write = |path: &std::path::Path, text: &str| {
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
            std::fs::write(path, text).expect("a file");
        };
        let manifest = "[lib]\npath = \"lib.rs\"\n\n[[test]]\nname = \"t\"\npath = \"t.rs\"\n\n[dependencies]\nwcontainers-a = { path = \"../a\" }\nwcontainers-b = { path = \"../b\" }\nwcontainers-c = { path = \"../c\" }\nwcontainers-d = { path = \"../d\" }\nwcontainers-e = { path = \"../e\" }\n\n[lints]\nworkspace = true\n";
        write(&folder.join(crate::tree::MANIFEST_FILE), manifest);
        write(&folder.join("lib.rs"), "#[path = \"../outside.rs\"]\nmod outside;\nuse wcontainers_a as a;\n");
        write(&root.join("outside.rs"), "use wcontainers_b as b;\n");
        write(&folder.join("t.rs"), "use wcontainers_c as c;\n");
        write(&folder.join(crate::tree::TESTS_FOLDER).join("more.rs"), "use wcontainers_d as d;\n");
        write(&folder.join("notes.txt"), "wcontainers_e\n");
        let answer = drop_unused_dependencies(&folder).and_then(|()| std::fs::read_to_string(folder.join(crate::tree::MANIFEST_FILE)).map_err(|error| error.to_string()));
        let _ = std::fs::remove_dir_all(&root);
        let expected = "[lib]\npath = \"lib.rs\"\n\n[[test]]\nname = \"t\"\npath = \"t.rs\"\n\n[dependencies]\nwcontainers-a = { path = \"../a\" }\nwcontainers-b = { path = \"../b\" }\n\n[dev-dependencies]\nwcontainers-c = { path = \"../c\" }\nwcontainers-d = { path = \"../d\" }\n\n[lints]\nworkspace = true\n";
        assert_eq!(answer, Ok(expected.to_string()));
    }

    #[test]
    fn a_tests_path_is_its_sections_path_line() {
        let manifest = "[lib]\npath = \"x.rs\"\n\n[[test]]\nname = \"t\"\npath = \"t.rs\"\n\n[[bench]]\npath = \"b.rs\"\n\n[[test]]\npath = \"u.rs\"\n";
        assert_eq!(test_paths(manifest).collect::<Vec<_>>(), vec!["t.rs", "u.rs"]);
    }

    /// Checks that a package that cannot be read fails, naming the path and the system's own reason.
    ///
    /// Its manifest missing, a folder it may not list, a file its library or a test takes in by path missing, and a
    /// file taken in that is a folder.
    #[test]
    fn a_package_that_cannot_be_read_fails_naming_the_path_and_why() {
        use std::os::unix::fs::PermissionsExt as _;
        let root = std::env::temp_dir().join(format!("gac-unreadable-{}-{:?}", std::process::id(), std::thread::current().id()));
        let write = |path: &std::path::Path, text: &str| {
            std::fs::create_dir_all(path.parent().expect("a folder")).expect("a folder");
            std::fs::write(path, text).expect("a file");
        };
        let package = |name: &str, library: &str, test: &str| {
            let folder = root.join(name);
            write(&folder.join(crate::tree::MANIFEST_FILE), "[lib]\npath = \"lib.rs\"\n\n[dependencies]\nwcontainers-a = { path = \"../a\" }\n");
            write(&folder.join("lib.rs"), library);
            write(&folder.join(crate::tree::TESTS_FOLDER).join("t.rs"), test);
            folder
        };
        let failure = |path: &std::path::Path, why: std::io::Error| -> Result<(), String> { Err(format!("{}: {why}", path.display())) };
        // Its manifest missing.
        let bare = root.join("bare");
        std::fs::create_dir_all(&bare).expect("a folder");
        let manifest = bare.join(crate::tree::MANIFEST_FILE);
        assert_eq!(drop_unused_dependencies(&bare), failure(&manifest, std::fs::read_to_string(&manifest).expect_err("no manifest")));
        // A folder it may not list.
        let listing = package("shut", "", "");
        let shut = listing.join("shut");
        std::fs::create_dir_all(&shut).expect("a folder");
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o000)).expect("the folder shut");
        let listed = std::fs::read_dir(&shut).map(|_| ());
        let answer = drop_unused_dependencies(&listing);
        std::fs::set_permissions(&shut, std::fs::Permissions::from_mode(0o755)).expect("the folder open");
        assert_eq!(answer, failure(&shut, listed.expect_err("a folder no one may list")));
        // A file the library or a test takes in missing, and one that is a folder.
        let taken = |library: &str, test: &str, at: &str| {
            let folder = package(at, library, test);
            std::fs::create_dir_all(folder.join("inner")).expect("a folder");
            let answer = drop_unused_dependencies(&folder);
            (answer, std::fs::canonicalize(&folder).expect("the folder"))
        };
        let (answer, folder) = taken("#[path = \"gone.rs\"]\nmod gone;\n", "", "library");
        let gone = folder.join("gone.rs");
        assert_eq!(answer, failure(&gone, std::fs::canonicalize(&gone).expect_err("no such file")));
        let (answer, folder) = taken("", "#[path = \"gone.rs\"]\nmod gone;\n", "test");
        let gone = folder.join(crate::tree::TESTS_FOLDER).join("gone.rs");
        assert_eq!(answer, failure(&gone, std::fs::canonicalize(&gone).expect_err("no such file")));
        let (answer, folder) = taken("#[path = \"inner\"]\nmod inner;\n", "", "folder");
        let inner = folder.join("inner");
        assert_eq!(answer, failure(&inner, std::fs::read_to_string(&inner).expect_err("a folder")));
        let _ = std::fs::remove_dir_all(&root);
    }
}

/// Reads each method returning a structure by value as one that writes it through a pointer.
///
/// In C (d3d12.h's `RetVal`), the caller passes the pointer after `this`, and the method also returns it. The method is
/// read as taking that pointer first (`RetVal`, a structure out; every parameter index of its attributes moved by one)
/// and returning nothing, marked `ReturnsPointer`, so that the trait returns the structure as it returns any structure
/// out and both glues return the pointer.
fn returned_structures_through_pointers(read: &mut metadata::Namespaces) {
    let structures: BTreeSet<Key> = read
        .records
        .iter()
        .filter(|(_, record)| matches!(record.kind, RecordKind::Struct | RecordKind::Union))
        .map(|(record_key, _)| record_key.clone())
        .collect();
    for interface in read.interfaces.values_mut() {
        for method in &mut interface.methods {
            if !named(&method.return_type).is_some_and(|returned| structures.contains(&returned)) {
                continue;
            }
            for param in &mut method.params {
                for attribute in &mut param.attributes {
                    for (argument, value) in &mut attribute.arguments {
                        if let (true, metadata::Literal::Integer(index)) = (matches!(argument.as_str(), COUNT_PARAMETER | BYTES_PARAMETER), value) {
                            *index += 1;
                        }
                    }
                }
            }
            let pointer = Type::PtrMut(Box::new(method.return_type.clone()), 1);
            method.params.insert(0, metadata::Param { name: "RetVal".to_string(), ty: pointer, is_in: false, is_out: true, is_optional: false, attributes: Vec::new() });
            method.return_type = Type::Void;
            method.attributes.push(metadata::Attribute { name: "ReturnsPointer".to_string(), arguments: Vec::new() });
        }
    }
}

/// The kinds of object the first version of Direct3D 12 has, as its pages name them (<https://learn.microsoft.com/windows/win32/api/d3d12>).
#[cfg(test)]
pub(crate) const KINDS_OF_TWELVE: [&str; 10] = ["CommandAllocator", "CommandQueue", "DescriptorHeap", "Device", "Fence", "GraphicsCommandList", "PipelineState", "QueryHeap", "Resource", "RootSignature"];

#[cfg(test)]
mod returned_structure_tests {
    /// Returns the parameter `CountParamIndex` names for `param` of `interface::method` in `read`.
    fn count_of(read: &crate::metadata::Namespaces, interface: &str, method: &str, param: &str) -> Option<i128> {
        let interface = read.interfaces.get(&("Windows.Win32.Graphics.Direct3D12".to_string(), interface.to_string()))?;
        let method = interface.methods.iter().find(|m| m.name == method)?;
        let param = method.params.iter().find(|p| p.name == param)?;
        param.attributes.iter().flat_map(|attribute| attribute.arguments.iter()).find_map(|(argument, value)| match (argument.as_str(), value) {
            (crate::metadata::COUNT_PARAMETER, crate::metadata::Literal::Integer(index)) => Some(*index),
            _ => None,
        })
    }

    /// Checks that the count of a method returning a structure moves by one for the structure's pointer.
    ///
    /// ID3D12Device::GetResourceAllocationInfo returns D3D12_RESOURCE_ALLOCATION_INFO by value and counts
    /// pResourceDescs by its parameter 1 (numResourceDescs): once the returned structure's pointer is the first
    /// parameter, the count is parameter 2.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_returned_structure_moves_each_count_index_by_one() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let mut read = crate::metadata::read(&index, &["Windows.Win32.Graphics.Direct3D12"]);
        let before = count_of(&read, "ID3D12Device", "GetResourceAllocationInfo", "pResourceDescs");
        super::returned_structures_through_pointers(&mut read);
        let after = count_of(&read, "ID3D12Device", "GetResourceAllocationInfo", "pResourceDescs");
        assert_eq!((before, after), (Some(1), Some(2)));
    }
}

#[cfg(test)]
mod failing_generation_tests {
    use crate::api::{Api, COMPONENT_OBJECT_MODEL, DIRECT3D_11, DIRECT3D_12, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE, Exception};

    /// Checks that generation itself fails on a writer's failure, here the Direct3D 11 set with a line that has a count of vertices checked.
    ///
    /// No read of the glue's judges a number by such a line: the writer pushes the failure (src/glue_write.rs), and generation fails
    /// with it (src/complete.rs `check`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_writers_failure_fails_generation() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let unread = Exception::Checked { method: "ID3D11DeviceContext::Draw", param: "VertexCount", rule: "made_up" };
        let exceptions: Vec<Exception> = DIRECT3D_11.exceptions.iter().copied().chain([unread]).collect();
        let made_up = Api { exceptions: Box::leak(exceptions.into_boxed_slice()), ..DIRECT3D_11 };
        let out = std::env::temp_dir().join(format!("gac-failing-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let answer = super::generate(&index, &[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &made_up], &out, true);
        let _ = std::fs::remove_dir_all(&out);
        let failure = answer.expect_err("generation fails");
        let expected = "CHECKED ID3D11DeviceContext::Draw(VertexCount): no read of its form judges it";
        assert!(failure.contains("COMPLETE FAILED: 1 findings") && failure.lines().any(|line| line == expected), "{failure}");
    }

    /// Checks that generation fails where a file of the glue cannot be written, at each writer, with the failure the writer gives.
    ///
    /// Made up: the `direct3d-11-glue` set written where one path it writes is already taken, a file where a folder goes
    /// or a folder where a file goes: Direct3D common's recorder, served form and hostile set, Direct3D 11's suite, and
    /// the exact C caller's folder and its two files.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn generation_fails_where_a_file_of_the_glue_cannot_be_written() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11-glue").expect("the set");
        // The two failures' texts, as this system gives them: a folder made where a file is, a file written where a
        // folder is.
        let probe = std::env::temp_dir().join(format!("gac-taken-{}-probe", std::process::id()));
        let _ = std::fs::remove_dir_all(&probe);
        std::fs::create_dir_all(probe.join("folder")).expect("the probe folder made");
        std::fs::write(probe.join("file"), "").expect("the probe file made");
        let exists = std::fs::create_dir(probe.join("file")).expect_err("a folder where a file is").to_string();
        let is_folder = std::fs::write(probe.join("folder"), "").expect_err("a file where a folder is").to_string();
        let _ = std::fs::remove_dir_all(&probe);
        let exact = "crates/direct3d-11/implementation/direct/tests/exact";
        // (the path taken, whether by a folder, and the failure's text after the path where the writer names it)
        let cases = [
            ("crates/direct3d-common/implementation/recorder", false, Some(exists.as_str())),
            ("crates/direct3d-common/implementation/served", false, Some(exists.as_str())),
            ("crates/direct3d-common/implementation/hostile", false, Some(exists.as_str())),
            ("crates/direct3d-11/conformance", false, None),
            (exact, false, Some(exists.as_str())),
            ("crates/direct3d-11/implementation/direct/tests/exact/exact.c", true, None),
            ("crates/direct3d-11/implementation/direct/tests/exact/main.rs", true, None),
        ];
        for (at, (taken, by_folder, named)) in cases.into_iter().enumerate() {
            let out = std::env::temp_dir().join(format!("gac-taken-{}-{at}", std::process::id()));
            let _ = std::fs::remove_dir_all(&out);
            let path = out.join(taken);
            std::fs::create_dir_all(path.parent().expect("a parent")).expect("the parent made");
            if by_folder {
                std::fs::create_dir_all(&path).expect("the folder made");
            } else {
                std::fs::write(&path, "").expect("the file made");
            }
            let answer = super::generate(&index, apis, &out, true);
            let _ = std::fs::remove_dir_all(&out);
            let wanted = match named {
                Some(text) => format!("{}: {text}", path.display()),
                None if by_folder => is_folder.clone(),
                None => exists.clone(),
            };
            assert_eq!(answer, Err(wanted), "{taken}");
        }
    }

    /// Checks that generation fails on a chain of interface versions that branches, naming both newest versions.
    ///
    /// Made up from the Direct3D 11 set: ID3D11Device5's base is moved from ID3D11Device4 to ID3D11Device3, so that both
    /// are versions of ID3D11Device3 and neither is a version of the other.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_branching_chain_of_versions_fails_generation() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let mut read = super::read_of(&index, apis);
        let device = |name: &str| ("Windows.Win32.Graphics.Direct3D11".to_string(), name.to_string());
        read.interfaces.get_mut(&device("ID3D11Device5")).expect("ID3D11Device5").base = Some(device("ID3D11Device3"));
        let out = std::env::temp_dir().join(format!("gac-branching-{}", std::process::id()));
        let answer = super::generate_over(read, apis, &out, false);
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(answer, Err("KIND: 2 newest versions (ID3D11Device4, ID3D11Device5); a kind is one chain of versions".to_string()));
    }

    /// Checks that generation fails, naming both, where an API extends one not written with it.
    ///
    /// Made up: Direct3D 11's set without DXGI, whose top trait is a supertrait of Direct3D 11's (src/api.rs).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_api_extending_one_not_written_fails_generation() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis: [&Api; 3] = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECT3D_11];
        let out = std::env::temp_dir().join(format!("gac-supertrait-{}", std::process::id()));
        let answer = super::generate_over(super::read_of(&index, &apis), &apis, &out, false);
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(answer, Err("SUPERTRAIT: direct3d-11 extends directx-graphics-infrastructure, which is not written with it".to_string()));
    }

    /// Checks that a top-level trait's supertrait is named by the path of the other API's crate, wherever that API sits in the set.
    ///
    /// Made up: d3dcommon first, then DXGI extending it.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_supertrait_is_named_by_its_own_crates_path() {
        const EXTENDING: Api = Api { supertraits: &["direct3d-common"], ..DIRECTX_GRAPHICS_INFRASTRUCTURE };
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis: [&Api; 3] = [&DIRECT3D_COMMON, &COMPONENT_OBJECT_MODEL, &EXTENDING];
        let g = super::Generator::over(super::read_of(&index, &apis), &apis).expect("a generator of the set");
        let mut out = String::new();
        g.top_trait(2, &mut out);
        assert_eq!(out.lines().find(|line| line.starts_with("pub trait ")), Some("pub trait DirectXGraphicsInfrastructure: Sized + direct3d_common::Direct3DCommon {"));
    }

    /// Checks that a set fails where an API with no top-level trait is named as a supertrait or holds an interface once sliced.
    ///
    /// The API is COM's; the failure names it.
    ///
    /// Made up: DXGI extending COM, then COM holding DXGI's namespace, whole and sliced to no method.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_set_naming_or_filling_an_api_with_no_top_trait_fails() {
        const EXTENDING_COM: Api = Api { supertraits: &["component-object-model"], ..DIRECTX_GRAPHICS_INFRASTRUCTURE };
        const HOLDING: Api = Api { namespaces: DIRECTX_GRAPHICS_INFRASTRUCTURE.namespaces, ..COMPONENT_OBJECT_MODEL };
        const HOLDING_NONE_SLICED: Api = Api { only: &["IDXGIAdapter::NoSuchMethod"], ..HOLDING };
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let extending: [&Api; 3] = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &EXTENDING_COM];
        let holding: [&Api; 2] = [&HOLDING, &DIRECT3D_COMMON];
        let failure = |apis: &[&'static Api]| super::Generator::over(super::read_of(&index, apis), apis).err();
        assert_eq!(failure(&extending), Some("TOP: directx-graphics-infrastructure extends component-object-model, which has no top-level trait".to_string()));
        assert_eq!(failure(&holding), Some("TOP: component-object-model holds IDXGIAdapter but has no top-level trait".to_string()));
        let sliced: [&Api; 2] = [&HOLDING_NONE_SLICED, &DIRECT3D_COMMON];
        assert_eq!(failure(&sliced), None, "the slice leaves COM no interface: it holds none");
    }

    /// Checks that each API's supertraits are the positions of the APIs it names (src/api.rs), in its order.
    #[test]
    fn supertraits_are_positions_in_the_set() {
        let apis: [&Api; 5] = [&COMPONENT_OBJECT_MODEL, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_COMMON, &DIRECT3D_11, &DIRECT3D_12];
        assert_eq!(super::supertraits_of(&apis), Ok(vec![vec![], vec![], vec![], vec![2, 1], vec![2]]));
    }
}

#[cfg(test)]
mod face_tests {
    use super::{Generator, key};
    use crate::api::{Api, COMPONENT_OBJECT_MODEL, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE};

    /// DXGI made up with one line of faces: its factory answers IDXGIAdapter and an interface the metadata lacks.
    const FACED: Api = Api { faces: &[("IDXGIFactory", &["IDXGIAdapter", "IDXGINotInTheMetadata"])], every_kind: &[], ..DIRECTX_GRAPHICS_INFRASTRUCTURE };

    /// Checks that a kind answers each face its line names that is an interface of the set, by its key; a face naming none is left out.
    ///
    /// A kind no line names answers none.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_kind_answers_the_faces_of_its_line_found_in_the_set_only() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis: &[&Api] = &[&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &FACED];
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let rooted = |root: &str| g.kinds.iter().find(|kind| kind.root.1 == root).expect("a kind of that root");
        assert_eq!(g.face_keys(rooted("IDXGIFactory")), [key("Windows.Win32.Graphics.Dxgi", "IDXGIAdapter")]);
        assert_eq!(g.face_keys(rooted("IDXGIAdapter")), Vec::<super::Key>::new());
    }
}

#[cfg(test)]
mod version_tests {
    use crate::api::{Api, COMPONENT_OBJECT_MODEL, DIRECT3D_11, DIRECT3D_12, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE, Effects};

    const DIRECT3D_12_NAMESPACE: &str = "Windows.Win32.Graphics.Direct3D12";

    /// The made-up newer versions: each name, the interface it is a version of, and a method of it.
    ///
    /// The method is in the set's slice; the version holds a copy of it, named with `Again` after it.
    const VERSIONS: [(&str, &str, &str); 3] =
        [("ID3D12DescriptorHeap1", "ID3D12DescriptorHeap", "GetDesc"), ("ID3D12Resource1", "ID3D12Resource", "GetDesc"), ("ID3D12Device1", "ID3D12Device", "CreateCommandAllocator")];

    /// Returns the text of the written file `path` under `out`, every white space removed (the files are formatted).
    ///
    /// It is empty where the file is not written.
    fn squeezed(out: &std::path::Path, path: &str) -> String {
        std::fs::read_to_string(out.join(path)).unwrap_or_default().split_whitespace().collect()
    }

    /// Returns the part of `text` from `start` to the first `end` after it.
    fn between<'t>(text: &'t str, start: &str, end: &str) -> &'t str {
        let from = text.find(start).expect("the start");
        let rest = &text[from..];
        &rest[..rest[start.len()..].find(end).expect("the end") + start.len()]
    }

    /// Checks that a kind of two versions is named by its newest version; a face is bound by its own trait.
    ///
    /// The newest version names an object where it is made, asked for and tabled. A face is bound by itself even where
    /// its kind has a newer version.
    ///
    /// Made up from the Direct3D set: ID3D12DescriptorHeap1, ID3D12Resource1 and ID3D12Device1 each a version of the
    /// interface before it, with one method; Direct3D 11's device answers IDXGIDevice2 (IDXGIDevice4 is its kind's newest).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_kind_is_named_by_its_newest_version_and_a_face_by_itself() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let faces: Vec<(&str, &[&str])> =
            DIRECT3D_11.faces.iter().map(|&(root, faces)| if root == "ID3D11Device" { (root, &["IDXGIDevice2", "ID3D11Multithread"][..]) } else { (root, faces) }).collect();
        let direct3d_11 = Api { faces: Box::leak(faces.into_boxed_slice()), ..DIRECT3D_11 };
        let only: Vec<&str> = DIRECT3D_12.only.iter().copied().chain(VERSIONS.map(|(name, _, method)| &*Box::leak(format!("{name}::{method}Again").into_boxed_str()))).collect();
        let effects: Vec<Effects> = DIRECT3D_12.effects.iter().copied().chain([Effects { interfaces: &["ID3D12DescriptorHeap1", "ID3D12Resource1", "ID3D12Device1"], why: "made up" }]).collect();
        let direct3d_12 = Api { only: Box::leak(only.into_boxed_slice()), effects: Box::leak(effects.into_boxed_slice()), ..DIRECT3D_12 };
        let apis = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &direct3d_11, &direct3d_12];
        let mut read = super::read_of(&index, &apis);
        let key = |name: &str| (DIRECT3D_12_NAMESPACE.to_string(), name.to_string());
        for (name, of, method) in VERSIONS {
            let base = read.interfaces[&key(of)].clone();
            let mut copied = base.methods.iter().find(|m| m.name == method).expect("the method").clone();
            copied.name = format!("{method}Again");
            let guid = read.interfaces.get(&key(name)).map_or(base.guid, |own| own.guid);
            read.interfaces.insert(key(name), crate::metadata::Interface { name: name.to_string(), guid, base: Some(key(of)), methods: vec![copied], ..base });
        }
        let out = std::env::temp_dir().join(format!("gac-versions-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let answer = super::generate_over(read, &apis, &out, true).map(|_| ());
        let hostile = squeezed(&out, "crates/direct3d-12/implementation/hostile/hostile.rs");
        let call = squeezed(&out, "crates/direct3d-12/implementation/direct/call.rs");
        let interface = squeezed(&out, "crates/direct3d-11/interface.rs");
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(answer, Ok(()));
        let heaps = between(&hostile, "//Thedescriptorline'sheap(", "//TheGPUaddressline'sbuffer");
        assert!(heaps.contains("&direct3d_12::constants::IID_ID3D12_DESCRIPTOR_HEAP1,"), "{heaps}");
        let buffer = between(&hostile, "//TheGPUaddressline'sbuffer", "o.b0=match");
        assert!(buffer.contains("&direct3d_12::constants::IID_ID3D12_RESOURCE1,"), "{buffer}");
        assert!(call.contains("device:Option<std::sync::Arc<ForeignObject<Device1Table>>>"));
        let device = between(&interface, "typeDevice:", ";");
        assert_eq!(device, "typeDevice:Device5<Api=Self>+directx_graphics_infrastructure::Device2<Api=Self>+Multithread+direct3d_common::DestructionNotifier");
    }

    /// Checks that an enumeration of the objects deriving an interface is named through the crate it is in.
    ///
    /// It is `crate` in its own API's interface crate, and that crate's name in any other.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_enumeration_is_named_through_crate_only_in_its_own_crate() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11, &DIRECT3D_12];
        let g = super::Generator::over(super::read_of(&index, &apis), &apis).expect("a generator of the set");
        let resource = super::key("Windows.Win32.Graphics.Direct3D11", "ID3D11Resource");
        assert_eq!(g.enum_path(&resource, "Ref", 3), "crate::ResourceRef");
        assert_eq!(g.enum_path(&resource, "Ref", 2), "direct3d_11::ResourceRef");
        assert_eq!(g.outside_enum_path(&resource, "Object"), "direct3d_11::ResourceObject");
    }

    /// Checks that generation fails where a crate it writes holds a Rust file it cannot read.
    ///
    /// It reads each file to find the packages the crate names, and names the file and the system's reason.
    ///
    /// Made up: before generation, Direct3D 12's hostile crate holds `stray.rs`, a link to a file that does not exist.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_crate_file_that_cannot_be_read_fails_generation() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = [&COMPONENT_OBJECT_MODEL, &DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE, &DIRECT3D_11, &DIRECT3D_12];
        let out = std::env::temp_dir().join(format!("gac-stray-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let hostile = out.join(crate::tree::CRATES_FOLDER).join("direct3d-12").join(crate::tree::IMPLEMENTATIONS_FOLDER).join(crate::tree::HOSTILE_FOLDER);
        std::fs::create_dir_all(&hostile).expect("a folder");
        let stray = hostile.join("stray.rs");
        std::os::unix::fs::symlink(hostile.join("missing.rs"), &stray).expect("a link");
        let why = std::fs::canonicalize(&stray).expect_err("a link to nothing");
        let answer = super::generate_over(super::read_of(&index, &apis), &apis, &out, true).map(|_| ());
        let _ = std::fs::remove_dir_all(&out);
        assert_eq!(answer, Err(format!("DEPENDENCIES: {}: {why}", stray.display())));
    }
}

#[cfg(test)]
mod place_tests {
    use super::{At, Generator, Key, key, pointee};

    /// Direct3D 11's namespace.
    pub(super) const DIRECT3D_11: &str = "Windows.Win32.Graphics.Direct3D11";
    /// Direct3D 11's place in the `direct3d-11` set.
    const AT: At<'static> = At { api: 3, api_type: crate::rust_types::API_OF_AN_OBJECT };

    /// Runs `test` over a generator of the `direct3d-11` set in which no object kind is any interface.
    fn with_no_kind(test: impl FnOnce(&Generator<'_>)) {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let mut generator = {
            let apis = crate::api::by_name("direct3d-11").expect("the set");
            Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set")
        };
        for kind in &mut generator.kinds {
            kind.ancestors.clear();
        }
        generator.kind_of.clear();
        test(&generator);
    }

    fn method<'g>(generator: &'g Generator<'_>, interface: &str, name: &str) -> &'g crate::metadata::Method {
        let interface: Key = key(DIRECT3D_11, interface);
        generator.read.interfaces[&interface].methods.iter().find(|method| method.name == name).expect("the method")
    }

    /// Checks that an element in, an element out and a held object of an interface no kind is are each unmapped at their place.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_of_no_kind_is_unmapped_at_its_place() {
        with_no_kind(|g| {
            let get_device = method(g, "ID3D11DeviceChild", "GetDevice");
            let device = pointee(&get_device.params[0].ty).expect("a pointer").0;
            let _ = g.element_in(device, AT, "A::In(p)");
            let _ = g.element_out(device, AT, "A::Out(p)");
            let _ = g.object_held(&key(DIRECT3D_11, "ID3D11Device"), AT, "A::Held(p)");
            let no_kind = "no object kind is an ID3D11Device";
            assert_eq!(*g.unmapped.borrow(), [format!("A::In(p): {no_kind}"), format!("A::Out(p): {no_kind}"), format!("A::Held(p): {no_kind}")]);
        });
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_signatures_objects_of_no_kind_are_unmapped_at_their_parameters() {
        with_no_kind(|g| {
            let _ = g.signature(method(g, "ID3D11DeviceContext", "OMSetRenderTargets"), AT, "Set");
            let _ = g.signature(method(g, "ID3D11DeviceContext", "OMGetRenderTargets"), AT, "Get");
            assert_eq!(
                *g.unmapped.borrow(),
                [
                    "Set(ppRenderTargetViews): no object kind is an ID3D11RenderTargetView",
                    "Set(pDepthStencilView): no object kind is an ID3D11DepthStencilView",
                    "Get(ppRenderTargetViews): no object kind is an ID3D11RenderTargetView",
                    "Get(ppDepthStencilView): no object kind is an ID3D11DepthStencilView",
                ]
            );
        });
    }
}

/// What the trait layer writes of a few interfaces, stated here from d3d11.h and Microsoft's documentation.
#[cfg(test)]
mod written_trait_tests {
    use super::{Generator, key, place_tests::DIRECT3D_11};

    /// Microsoft's documentation of the header d3d11.h.
    const DOCUMENTED: &str = "[as Microsoft documents it](https://learn.microsoft.com/windows/win32/api/d3d11/";
    const SHARED_ERROR: &str = "#[allow(reviewable::explicit_shared_error::HResult, reason = \"every method of a COM interface reports failure as an HRESULT, one to one with the API (MAPPING.md)\")]";

    /// Returns the interface `name` as its crate's interface.rs holds it, before it is formatted.
    fn written(name: &str) -> String {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let mut out = String::new();
        Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set").interface_trait(&key(DIRECT3D_11, name), &mut out);
        super::rewrite_root_paths(&out)
    }

    /// Checks a root interface whole: three of its four methods return an HRESULT, so its shared error is allowed.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_root_interface_is_written_whole() {
        let out = written("ID3D11DeviceChild");
        let (guid, status) = ("guid: &component_object_model::structures::Guid", "component_object_model::structures::HResult");
        let bytes = "component_object_model::structures::HeldBytesMut<'_, impl wcontainers_volatile_bytes::VolatileBytesMut>";
        let lines = [
            SHARED_ERROR.to_string(),
            format!("/// The header's `ID3D11DeviceChild`, {DOCUMENTED}nn-d3d11-id3d11devicechild)."),
            "pub trait DeviceChild: Clone + Eq + core::hash::Hash + Send + Sync + 'static {".to_string(),
            "    type Api: Direct3D11;".to_string(),
            String::new(),
            format!("    /// The header's `GetDevice`, {DOCUMENTED}nf-d3d11-id3d11devicechild-getdevice)."),
            "    fn get_device(&self) -> Option<<Self::Api as Direct3D11>::Device>;".to_string(),
            format!("    /// The header's `GetPrivateData`, {DOCUMENTED}nf-d3d11-id3d11devicechild-getprivatedata)."),
            format!("    fn get_private_data(&self, {guid}, data: Option<{bytes}>) -> Result<u32, {status}>;"),
            format!("    /// The header's `SetPrivateData`, {DOCUMENTED}nf-d3d11-id3d11devicechild-setprivatedata)."),
            format!("    fn set_private_data(&self, {guid}, data: Option<&[u8]>) -> Result<(), {status}>;"),
            format!("    /// The header's `SetPrivateDataInterface`, {DOCUMENTED}nf-d3d11-id3d11devicechild-setprivatedatainterface)."),
            format!("    fn set_private_data_interface(&self, {guid}, data: Option<UnknownRef<'_, Self::Api>>) -> Result<(), {status}>;"),
            "}".to_string(),
            String::new(),
        ];
        assert_eq!(out.lines().collect::<Vec<_>>(), lines);
    }

    /// Checks that a trait shares its error from the second method that returns an HRESULT on.
    ///
    /// ID3D11DeviceChild's GetDevice returns nothing; the three after it an HRESULT.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_error_is_shared_by_two_methods_or_more() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let methods: Vec<&crate::metadata::Method> = g.read.interfaces[&key(DIRECT3D_11, "ID3D11DeviceChild")].methods.iter().collect();
        let allowed = |count: usize| {
            let mut out = String::new();
            g.shared_error_allow(&methods[..count], &mut out);
            out
        };
        assert_eq!([1, 2, 3, 4].map(allowed), [String::new(), String::new(), format!("{SHARED_ERROR}\n"), format!("{SHARED_ERROR}\n")]);
    }

    /// Checks an interface that derives another: its base stands for the object's bounds, and no HRESULT is returned to share.
    ///
    /// ID3D11Asynchronous has one method, which returns a number.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_derived_interface_names_its_base() {
        let out = written("ID3D11Asynchronous");
        let expected = format!("/// The header's `ID3D11Asynchronous`, {DOCUMENTED}nn-d3d11-id3d11asynchronous).\npub trait Asynchronous: DeviceChild {{\n    /// The header's `GetDataSize`, {DOCUMENTED}nf-d3d11-id3d11asynchronous-getdatasize).\n    fn get_data_size(&self) -> u32;\n}}\n\n");
        assert_eq!(out, expected);
    }

    /// Checks a method that returns nothing, and one whose status of success says whether anything was written.
    ///
    /// ID3D11DeviceContext::Begin is void; GetData answers S_OK with the data, or S_FALSE (0x1) with nothing written.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_methods_answer_is_nothing_or_whether_data_was_written() {
        let out = written("ID3D11DeviceContext");
        let after = |mark: &str, count: usize| out.lines().skip_while(|line| !line.contains(mark)).skip(1).take(count).collect::<Vec<_>>();
        assert_eq!(after("The header's `Begin`,", 1), ["    fn begin(&self, async_: AsynchronousRef<'_, Self::Api>);"]);
        assert_eq!(
            after("The header's `GetData`,", 3),
            [
                "    ///",
                "    /// Answers `true` for S_OK, the data written, and `false` for 0x1 (S_FALSE), not yet ready and nothing written.",
                "    fn get_data(&self, async_: AsynchronousRef<'_, Self::Api>, data: Option<component_object_model::structures::HeldBytesMut<'_, impl wcontainers_volatile_bytes::VolatileBytesMut>>, get_data_flags: u32) -> Result<bool, component_object_model::structures::HResult>;",
            ]
        );
    }

    /// Checks what a file of an API's crate starts with: its header, then each other crate its text names, and no crate it does not.
    ///
    /// Made up: a text of Direct3D 11's crate (the last of three) naming COM's, naming its own, and holding a `use` of DXGI.
    #[test]
    fn a_file_imports_the_other_crates_it_names() {
        let apis = [&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE, &crate::api::DIRECT3D_11];
        let first = "//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.\n";
        let import = "use wcontainers_component_object_model as component_object_model;\n";
        assert_eq!(super::with_imports(&apis, 2, "", "type A = component_object_model::B;\n"), format!("{first}\n{import}\ntype A = component_object_model::B;\n"));
        assert_eq!(super::with_imports(&apis, 2, "What it is.", "type A = direct3d_11::B;\n\n"), format!("{first}//!\n//! What it is.\n\ntype A = direct3d_11::B;\n"));
        assert_eq!(super::with_imports(&apis, 2, "", "use directx_graphics_infrastructure::B;\n"), format!("{first}\nuse directx_graphics_infrastructure::B;\n"));
    }
}

/// The constants of Direct3D 12's descriptor heap types, by d3d12.h's `D3D12_DESCRIPTOR_HEAP_TYPE`.
#[cfg(test)]
mod heap_type_tests {
    use super::Generator;

    /// Checks that a heap type is named by the constant d3d12.h gives its number, and a number of none by nothing.
    ///
    /// d3d12.h: CBV_SRV_UAV is 0, SAMPLER 1, RTV 2 and DSV 3; NUM_TYPES, 4, is the last.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_heap_type_is_named_by_its_headers_constant() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-glue").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let named = |constant: &str| Some(format!("direct3d_12::enumerations::D3D12_DESCRIPTOR_HEAP_TYPE_{constant}"));
        assert_eq!([0, 1, 2, 3].map(|number| g.heap_type_constant(number)), [named("CBV_SRV_UAV"), named("SAMPLER"), named("RTV"), named("DSV")]);
        assert_eq!(g.heap_type_constant(5), None);
    }
}

/// The rows of MAPPING.md a pointer parameter takes by its direction, its constness and its annotation.
#[cfg(test)]
mod direction_tests {
    use std::collections::HashSet;

    use windows_metadata::Type;

    use super::{At, Generator, Passed};
    use crate::mapping::Row;
    use crate::metadata::{Attribute, Literal, Method, Param};

    /// Direct3D 11's place in the `direct3d-11` set.
    const AT: At<'static> = At { api: 3, api_type: crate::rust_types::API_OF_AN_OBJECT };
    const BYTES_OUT: &str = super::HELD_BYTES;

    /// Returns the parameter `p` of type `ty` as the generator maps it, and the rows it counts but the pointee's own.
    ///
    /// `p` is in, out or both; where `annotation` names an annotation, it names the count parameter `n` (position 1).
    fn mapped(g: &Generator<'_>, ty: Type, (is_in, is_out): (bool, bool), annotation: Option<(&str, &str)>) -> (Passed, Vec<Row>) {
        let attributes = annotation.map(|(name, argument)| Attribute { name: name.to_string(), arguments: vec![(argument.to_string(), Literal::Integer(1))] }).into_iter().collect();
        let param = Param { name: "p".to_string(), ty, is_in, is_out, is_optional: false, attributes };
        let count = Param { name: "n".to_string(), ty: Type::U32, is_in: true, is_out: false, is_optional: false, attributes: Vec::new() };
        let method = Method { name: "M".to_string(), return_type: Type::Void, params: vec![param.clone(), count], library: None, attributes: Vec::new() };
        g.rows.borrow_mut().clear();
        let passed = g.parameter(&method, &param, AT, "A::M(p)", &HashSet::new());
        (passed, g.rows.borrow().keys().copied().filter(|row| *row != Row::Scalar).collect())
    }

    /// Checks that a pointer the system writes is mapped as written memory, one it only reads as read memory.
    ///
    /// The system writes a pointer that is out, or in and out and not const.
    ///
    /// Made up: `p` a pointer to a UINT or to void, of each direction, with no annotation, an array annotation counted by
    /// `n`, or a byte size given by `n`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointer_is_written_memory_where_out_or_in_and_out_and_not_const() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let number = |mutable: bool| if mutable { Type::PtrMut(Box::new(Type::U32), 1) } else { Type::PtrConst(Box::new(Type::U32), 1) };
        let void = || Type::PtrMut(Box::new(Type::Void), 1);
        let (out, both, read) = ((false, true), (true, true), (true, false));
        let array = Some((crate::metadata::ARRAY, crate::metadata::COUNT_PARAMETER));
        let bytes = Some((crate::metadata::MEMORY_SIZE, crate::metadata::BYTES_PARAMETER));
        let cases = [
            (number(true), both, None, Passed::In("&mut u32".to_string()), Row::StructureInOut),
            (number(false), both, None, Passed::In("&u32".to_string()), Row::StructureIn),
            (number(true), out, None, Passed::Out(crate::rust_types::U32.to_string()), Row::ValueOut),
            (void(), out, array, Passed::In(BYTES_OUT.to_string()), Row::BytesOut),
            (void(), both, array, Passed::In(BYTES_OUT.to_string()), Row::BytesOut),
            (void(), read, array, Passed::In("&[u8]".to_string()), Row::BytesIn),
            (number(true), out, array, Passed::Out("Vec<u32>".to_string()), Row::ArrayOut),
            (number(true), both, array, Passed::Out("Vec<u32>".to_string()), Row::ArrayOut),
            (number(false), both, array, Passed::In("&[u32]".to_string()), Row::ArrayIn),
            (void(), out, bytes, Passed::In(BYTES_OUT.to_string()), Row::BytesOut),
            (void(), both, bytes, Passed::In(BYTES_OUT.to_string()), Row::BytesOut),
            (void(), read, bytes, Passed::In("&[u8]".to_string()), Row::BytesIn),
        ];
        for (ty, direction, annotation, passed, row) in cases {
            let what = format!("{ty:?} {direction:?} {annotation:?}");
            assert_eq!(mapped(&g, ty, direction, annotation), (passed, vec![row]), "{what}");
        }
    }

    /// Checks that an array's count given in is kept only where the array is out alone (ArrayOut: how many to write).
    ///
    /// Where the array is read, or read and written, the count is dropped (CountDropped: the slice's length).
    ///
    /// Made up: `p` a pointer to UINTs counted by `n` (position 1), of each direction.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_arrays_count_is_kept_only_where_the_array_is_out_alone() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let count_kept = |(is_in, is_out): (bool, bool)| {
            let attributes = vec![Attribute { name: crate::metadata::ARRAY.to_string(), arguments: vec![(crate::metadata::COUNT_PARAMETER.to_string(), Literal::Integer(1))] }];
            let p = Param { name: "p".to_string(), ty: Type::PtrMut(Box::new(Type::U32), 1), is_in, is_out, is_optional: false, attributes };
            let n = Param { name: "n".to_string(), ty: Type::U32, is_in: true, is_out: false, is_optional: false, attributes: Vec::new() };
            let method = Method { name: "M".to_string(), return_type: Type::Void, params: vec![p, n], library: None, attributes: Vec::new() };
            let (inputs, _) = g.signature(&method, AT, "A::M");
            inputs.iter().any(|(name, _)| name == "n")
        };
        assert_eq!([count_kept((false, true)), count_kept((true, true)), count_kept((true, false))], [true, false, false], "out, in and out, in");
    }

    /// Checks that a pointer to a text pointer has no row: written as the caller's bytes, and listed.
    ///
    /// Made up: `p` a `PCSTR*` in (D3D11_INPUT_ELEMENT_DESC's SemanticName is a PCSTR).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointer_to_a_text_pointer_is_unmapped() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let element = g.read.records.values().find(|record| record.name == "D3D11_INPUT_ELEMENT_DESC").expect("the record");
        let text = element.fields.iter().find(|field| field.name == "SemanticName").expect("the field").ty.clone();
        let passed = mapped(&g, Type::PtrConst(Box::new(text), 1), (true, false), None);
        assert_eq!(passed, (Passed::In(BYTES_OUT.to_string()), vec![Row::Unmapped]));
        assert_eq!(*g.unmapped.borrow(), vec!["A::M(p): pointer to a string pointer".to_string()]);
    }
}

/// The type a bound object's line gives the top-level trait.
#[cfg(test)]
mod bound_tests {
    use super::Generator;

    /// Checks that a bound object's type is bound by its kind's newest version, or by the interface itself where no kind is it.
    ///
    /// Made up from the `direct3d-11` set: DXGI's GetBuffer line (src/api.rs) hands out an IDXGISurface, whose kind's
    /// newest version is IDXGISurface2; then no kind is an IDXGISurface.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_bound_object_is_bound_by_its_kinds_newest_version_or_by_itself() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let mut g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let dxgi = apis.iter().position(|api| api.folder == "directx-graphics-infrastructure").expect("DXGI in the set");
        let line = |g: &Generator<'_>| {
            let mut out = String::new();
            g.top_trait(dxgi, &mut out);
            out.lines().find(|line| line.starts_with("    type Buffer:")).map(str::to_string)
        };
        assert_eq!(line(&g), Some("    type Buffer: crate::Surface2<Api = Self>;".to_string()));
        g.kind_of.retain(|interface, _| interface.1 != "IDXGISurface");
        assert_eq!(line(&g), Some("    type Buffer: crate::Surface<Api = Self>;".to_string()));
    }
}

/// The refusals of a set's supertraits and top-level traits, each over every position of its input.
#[cfg(test)]
mod set_rule_tests {
    use std::collections::BTreeMap;

    use crate::api::{Api, COMPONENT_OBJECT_MODEL, DIRECT3D_11, DIRECT3D_12, DIRECT3D_COMMON, DIRECTX_GRAPHICS_INFRASTRUCTURE};

    use super::{Key, key, supertraits_of, top_names_of};

    const SUBJECT_FOLDER: &str = "directx-graphics-infrastructure";
    /// The APIs besides the subject, each naming no supertrait, in this order.
    const OTHERS: [Api; 4] = [
        COMPONENT_OBJECT_MODEL,
        Api { supertraits: &[], ..DIRECT3D_COMMON },
        Api { supertraits: &[], ..DIRECT3D_11 },
        Api { supertraits: &[], ..DIRECT3D_12 },
    ];

    /// Returns the set of `OTHERS` with the subject, DXGI naming `names`, at `at`; each made for the test's life.
    fn set_with(names: Vec<&'static str>, at: usize) -> Vec<&'static Api> {
        let subject: &'static Api = Box::leak(Box::new(Api { supertraits: Box::leak(names.into_boxed_slice()), ..DIRECTX_GRAPHICS_INFRASTRUCTURE }));
        let mut set: Vec<&'static Api> = OTHERS.iter().collect();
        set.insert(at, subject);
        set
    }

    /// Returns the position in `set_with`'s set of `OTHERS[other]` when the subject is at `at`.
    fn place_of(other: usize, at: usize) -> usize {
        if other < at { other } else { other + 1 }
    }

    /// Checks that an API naming itself fails, named, at every position among its names and every place in the set.
    #[test]
    fn an_api_extending_itself_is_refused_at_every_position() {
        for at in 0..=OTHERS.len() {
            for count in 0..=OTHERS.len() {
                for own in 0..=count {
                    let mut names: Vec<&'static str> = OTHERS[..count].iter().map(|api| api.folder).collect();
                    names.insert(own, SUBJECT_FOLDER);
                    let what = format!("{names:?} at {at}");
                    assert_eq!(supertraits_of(&set_with(names, at)), Err(format!("SUPERTRAIT: {SUBJECT_FOLDER} extends itself")), "{what}");
                }
            }
        }
    }

    /// Checks that an API naming one API twice fails, naming both, at every pair of positions and every place in the set.
    #[test]
    fn an_api_extending_one_api_twice_is_refused_at_every_pair_of_positions() {
        for at in 0..=OTHERS.len() {
            for count in 1..=OTHERS.len() {
                for (repeated, twice) in OTHERS.iter().enumerate().take(count) {
                    for first in 0..=count {
                        for second in first + 1..=count {
                            let mut rest = OTHERS[..count].iter().enumerate().filter(|(other, _)| *other != repeated).map(|(_, api)| api.folder);
                            let names: Vec<&'static str> =
                                (0..=count).map(|place| if place == first || place == second { twice.folder } else { rest.next().unwrap_or_default() }).collect();
                            let what = format!("{names:?} at {at}");
                            let refused = format!("SUPERTRAIT: {SUBJECT_FOLDER} extends {} twice", twice.folder);
                            assert_eq!(supertraits_of(&set_with(names, at)), Err(refused), "{what}");
                        }
                    }
                }
            }
        }
    }

    /// Checks that an API naming one not in the set fails, naming both, wherever that name stands.
    #[test]
    fn an_api_extending_one_not_in_the_set_is_refused_at_every_position() {
        for at in 0..=OTHERS.len() {
            for count in 0..=OTHERS.len() {
                for missing in 0..=count {
                    let mut names: Vec<&'static str> = OTHERS[..count].iter().map(|api| api.folder).collect();
                    names.insert(missing, "direct3d-10");
                    let what = format!("{names:?} at {at}");
                    let refused = format!("SUPERTRAIT: {SUBJECT_FOLDER} extends direct3d-10, which is not written with it");
                    assert_eq!(supertraits_of(&set_with(names, at)), Err(refused), "{what}");
                }
            }
        }
    }

    #[test]
    fn distinct_supertraits_are_their_positions_in_any_order() {
        for at in 0..=OTHERS.len() {
            for count in 0..=OTHERS.len() {
                for turn in 0..count.max(1) {
                    let order: Vec<usize> = (0..count).map(|step| (step + turn) % count).collect();
                    let names = order.iter().map(|&other| OTHERS[other].folder).collect();
                    let mut expected = vec![Vec::new(); OTHERS.len() + 1];
                    expected[at] = order.iter().map(|&other| place_of(other, at)).collect();
                    let what = format!("{order:?} at {at}");
                    assert_eq!(supertraits_of(&set_with(names, at)), Ok(expected), "{what}");
                }
            }
        }
    }

    /// Returns the made-up key of an interface named `name`.
    fn interface(name: &str) -> Key {
        key("Made.Up", name)
    }

    /// Checks that a set's top-level trait names are those of each API with one, by position, wherever COM (with none) stands.
    #[test]
    fn top_names_are_those_of_each_api_with_one() {
        for at in 0..=2 {
            let mut set: Vec<&Api> = vec![&DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE];
            set.insert(at, &COMPONENT_OBJECT_MODEL);
            let held: BTreeMap<Key, usize> = (0..=2).filter(|&api| api != at).map(|api| (interface(&format!("I{api}")), api)).collect();
            let named = vec![Vec::new(); 3];
            let mut expected = BTreeMap::new();
            for (place, name) in (0..=2).filter(|&api| api != at).zip(["Direct3DCommon", "DirectXGraphicsInfrastructure"]) {
                expected.insert(place, name);
            }
            assert_eq!(top_names_of(&set, &named, &held), Ok(expected), "COM at {at}");
        }
    }

    /// Checks that an API with no top-level trait holding an interface fails, naming its first, at every place and every order.
    #[test]
    fn an_api_with_no_top_trait_holding_an_interface_is_refused_everywhere() {
        for at in 0..=2 {
            let mut set: Vec<&Api> = vec![&DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE];
            set.insert(at, &COMPONENT_OBJECT_MODEL);
            let others: Vec<usize> = (0..=2).filter(|&api| api != at).collect();
            for (own, other) in [("IB", "IA"), ("IA", "IB"), ("IB", "IC")] {
                let mut held: BTreeMap<Key, usize> = BTreeMap::new();
                held.insert(interface(other), others[0]);
                held.insert(interface("IZ"), others[1]);
                held.insert(interface(own), at);
                held.insert(interface(&format!("{own}2")), at);
                let named = vec![Vec::new(); 3];
                let refused = format!("TOP: component-object-model holds {own} but has no top-level trait");
                assert_eq!(top_names_of(&set, &named, &held), Err(refused), "COM at {at}, {own} beside {other}");
            }
        }
    }

    /// Checks that an API with no top-level trait named as a supertrait fails, naming the first API extending it, at every place.
    ///
    /// Each API stands at every place in the set and among the names.
    #[test]
    fn an_api_with_no_top_trait_named_as_a_supertrait_is_refused_everywhere() {
        for at in 0..=2 {
            let mut set: Vec<&Api> = vec![&DIRECT3D_COMMON, &DIRECTX_GRAPHICS_INFRASTRUCTURE];
            set.insert(at, &COMPONENT_OBJECT_MODEL);
            let others: Vec<usize> = (0..=2).filter(|&api| api != at).collect();
            let held: BTreeMap<Key, usize> = others.iter().map(|&api| (interface(&format!("I{api}")), api)).collect();
            for extending in [vec![others[0]], vec![others[1]], vec![others[0], others[1]]] {
                for own in 0..=1 {
                    let mut named = vec![Vec::new(); 3];
                    for &api in &extending {
                        let mut names = vec![others[1 - others.iter().position(|&o| o == api).unwrap_or_default()]];
                        names.insert(own, at);
                        named[api] = names;
                    }
                    let refused = format!("TOP: {} extends component-object-model, which has no top-level trait", set[extending[0]].folder);
                    assert_eq!(top_names_of(&set, &named, &held), Err(refused), "COM at {at}, named by {extending:?} at {own}");
                }
            }
        }
    }
}

/// Which interfaces are versions of their base, and which a slice keeps.
#[cfg(test)]
mod version_and_slice_tests {
    use super::place_tests::DIRECT3D_11;
    use super::{Generator, Key, key};
    use crate::api::Api;

    fn index() -> windows_metadata::reader::TypeIndex {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata")
    }

    /// Returns the `direct3d-11` set with Direct3D 11 cut to `only`.
    fn sliced_set(only: &'static [&'static str]) -> Vec<&'static Api> {
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        apis.iter().map(|&api| if api.folder == "direct3d-11" { &*Box::leak(Box::new(Api { only, ..*api })) } else { api }).collect()
    }

    /// Checks that an interface is a version of its base only where its name is the base's with digits added, the base in the set.
    ///
    /// Made up: interfaces of Direct3D 11's namespace, each named and based as its row says.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_interface_is_a_version_where_its_name_is_its_bases_with_digits_added() {
        let index = index();
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let device: Key = key(DIRECT3D_11, "ID3D11Device");
        let outside: Key = key("Windows.Win32.Made.Up", "ID3D11Device");
        let rows: [(&str, Option<&Key>, bool); 7] = [
            ("ID3D11Device7", Some(&device), true),
            ("ID3D11Device12", Some(&device), true),
            ("ID3D11Device", Some(&device), false),
            ("ID3D11Other2", Some(&device), false),
            ("ID3D11Devices2", Some(&device), false),
            ("ID3D11Device7", Some(&outside), false),
            ("ID3D11Device7", None, false),
        ];
        let template = g.read.interfaces[&device].clone();
        for (name, base, version) in rows {
            let interface = crate::metadata::Interface { name: name.to_string(), base: base.cloned(), ..template.clone() };
            assert_eq!(g.is_version(&interface), version, "{name} based on {base:?}");
        }
    }

    /// Checks that a slice keeps the interfaces its named methods and exports need, with their bases, and nothing else.
    ///
    /// Those are the interfaces holding a method it names and those an export it names takes; an export it does not
    /// name keeps nothing.
    ///
    /// Made up: Direct3D 11 cut to one method of ID3D11Buffer, then to D3D11CreateDevice alone.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_slice_keeps_what_its_named_methods_and_exports_need_and_nothing_else() {
        let index = index();
        let kept = |only: &'static [&'static str]| -> Vec<String> {
            let apis = sliced_set(only);
            let position = apis.iter().position(|api| api.folder == "direct3d-11").expect("Direct3D 11 in the set");
            let g = Generator::over(super::read_of(&index, &apis), &apis).expect("a generator of the set");
            g.interface_api.iter().filter(|&(_, &api)| api == position).map(|(interface_key, _)| interface_key.1.clone()).collect()
        };
        assert_eq!(kept(&["ID3D11Buffer::GetDesc"]), ["ID3D11Buffer", "ID3D11DeviceChild", "ID3D11Resource"]);
        assert_eq!(kept(&["D3D11CreateDevice"]), ["ID3D11Device", "ID3D11DeviceChild", "ID3D11DeviceContext"]);
    }

    /// Checks that a record's name clashing with a name of its own crate takes `Data` after it; one clashing with none is kept.
    ///
    /// Its crate's names are its traits, its top-level trait, its other records and the names every crate takes
    /// (`Guid`, `HResult`, `Foreign`); a record of another crate of the same name is no clash.
    ///
    /// Made up: records of Direct3D 11 (and one of DXGI), each named in its row's order.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_record_name_clashing_with_a_name_of_its_crate_takes_data_after_it() {
        const DXGI: &str = "Windows.Win32.Graphics.Dxgi";
        let index = index();
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let position = |folder: &str| apis.iter().position(|api| api.folder == folder).expect("the API in the set");
        let rows: [(&str, &str, &str, &str); 9] = [
            (DIRECT3D_11, "direct3d-11", "D3D11_DEVICE", "DeviceData"),
            (DIRECT3D_11, "direct3d-11", "Direct3D11", "Direct3D11Data"),
            (DIRECT3D_11, "direct3d-11", crate::metadata::GUID_ATTRIBUTE, "GuidData"),
            (DIRECT3D_11, "direct3d-11", "HResult", "HResultData"),
            (DIRECT3D_11, "direct3d-11", "Foreign", "ForeignData"),
            (DIRECT3D_11, "direct3d-11", "D3D11_MADE_UP_ONE", "MadeUpOne"),
            (DIRECT3D_11, "direct3d-11", "MadeUpOne", "MadeUpOneData"),
            (DXGI, "directx-graphics-infrastructure", "MadeUpTwo", "MadeUpTwo"),
            (DIRECT3D_11, "direct3d-11", "MadeUpTwo", "MadeUpTwo"),
        ];
        for (namespace, folder, name, expected) in rows {
            let record: Key = key(namespace, name);
            g.record_api.borrow_mut().insert(record.clone(), position(folder));
            assert_eq!(g.record_name(&record), expected, "{name} of {folder}");
            assert_eq!(g.record_name(&record), expected, "{name} of {folder}, asked again");
        }
    }

    /// Checks that a field holds an object, making its record generic over the API, through any form of type, and never otherwise.
    ///
    /// The forms are an object's pointer, a fixed array of them, a nested record of its own holding one, or a structure
    /// or union holding one.
    ///
    /// Made up from Direct3D 11's records: an object pointer (`CopyResource`'s destination) added to the nested union of
    /// D3D11_SHADER_RESOURCE_VIEW_DESC and to the union D3D11_AUTHENTICATED_PROTECTION_FLAGS.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_field_is_generic_where_it_holds_an_object_through_any_form_of_type() {
        let index = index();
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let mut g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let copy = g.read.interfaces[&key(DIRECT3D_11, "ID3D11DeviceContext")].methods.iter().find(|method| method.name == "CopyResource").expect("CopyResource");
        let object = copy.params[0].ty.clone();
        let field = |name: &str, ty: &windows_metadata::Type| crate::metadata::Field { name: name.to_string(), ty: ty.clone(), constant: None, attributes: Vec::new() };
        // A nested union of the record's own, by its empty namespace.
        let view: Key = key(DIRECT3D_11, "D3D11_SHADER_RESOURCE_VIEW_DESC");
        let mut outer = g.read.records[&view].clone();
        let nested_type = outer.fields.iter().map(|field| field.ty.clone()).find(|ty| matches!(ty, windows_metadata::Type::Name(name) if name.namespace.is_empty())).expect("a nested field");
        assert!(!g.type_generic(&nested_type, &outer), "a nested union of no object");
        for nested in &mut outer.nested {
            nested.fields.push(field("object", &object));
        }
        assert!(g.type_generic(&nested_type, &outer), "a nested union holding an object");
        // An object pointer, and a fixed array of them; plain data is not.
        assert!(g.type_generic(&object, &outer));
        assert!(g.type_generic(&windows_metadata::Type::ArrayFixed(Box::new(object.clone()), 2), &outer));
        assert!(!g.type_generic(&windows_metadata::Type::ArrayFixed(Box::new(windows_metadata::Type::U32), 2), &outer));
        // A union of the namespace, named by a field.
        let query: Key = key(DIRECT3D_11, "D3D11_AUTHENTICATED_QUERY_PROTECTION_OUTPUT");
        let protection: Key = key(DIRECT3D_11, "D3D11_AUTHENTICATED_PROTECTION_FLAGS");
        let holder = g.read.records[&query].clone();
        let union_type = holder.fields.iter().map(|field| field.ty.clone()).find(|ty| super::named(ty) == Some(protection.clone())).expect("the union's field");
        assert_eq!(g.read.records[&protection].kind, crate::metadata::RecordKind::Union);
        assert!(!g.type_generic(&union_type, &holder), "a union of no object");
        g.read.records.get_mut(&protection).expect("the union").fields.push(field("object", &object));
        g.generic_memo.borrow_mut().clear();
        assert!(g.type_generic(&union_type, &holder), "a union holding an object");
    }
}

/// How an interface's objects are typed and how its trait begins, by its kinds and its base.
#[cfg(test)]
mod object_type_tests {
    use super::place_tests::DIRECT3D_11;
    use super::{At, Generator, Key, key};
    use crate::mapping::Row;

    /// Direct3D 11's place in the `direct3d-11` set.
    const AT: At<'static> = At { api: 3, api_type: crate::rust_types::API_OF_AN_OBJECT };

    fn generator(index: &windows_metadata::reader::TypeIndex) -> Generator<'static> {
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        Generator::over(super::read_of(index, apis), apis).expect("a generator of the set")
    }

    /// Checks that an object is its kind's type only where the interface's one deriving kind is its own; otherwise the enum of them.
    ///
    /// That holds owned and borrowed alike; an IUnknown handed out is the API's own enum of every kind and a foreign one.
    ///
    /// Made up from the `direct3d-11` set: ID3D11Device is the Device kind's and only it derives it; ID3D11Resource is no
    /// kind's and several derive it. Each is taken as it is, with its own kind dropped (ID3D11Device), and with a kind
    /// made its own (ID3D11Resource, the Buffer kind).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_object_is_its_kinds_type_only_for_an_interface_of_one_kind_deriving_it_that_is_its_own() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let device: Key = key(DIRECT3D_11, "ID3D11Device");
        let resource: Key = key(DIRECT3D_11, "ID3D11Resource");
        let kind = "<Self::Api as crate::Direct3D11>::Device";
        let device_enums = ("crate::DeviceObject<Self::Api>", "crate::DeviceRef<'_, Self::Api>");
        let resource_enums = ("crate::ResourceObject<Self::Api>", "crate::ResourceRef<'_, Self::Api>");
        // (interface, whose own kind: kept, dropped or the Buffer kind's, owned, its row, borrowed, its row)
        let cases = [
            (&device, "kept", kind.to_string(), Row::ObjectOut, format!("&{kind}"), Row::ObjectIn),
            (&device, "dropped", device_enums.0.to_string(), Row::BaseObjectOut, device_enums.1.to_string(), Row::BaseObjectIn),
            (&resource, "kept", resource_enums.0.to_string(), Row::BaseObjectOut, resource_enums.1.to_string(), Row::BaseObjectIn),
            (&resource, "buffer", resource_enums.0.to_string(), Row::BaseObjectOut, resource_enums.1.to_string(), Row::BaseObjectIn),
        ];
        for (interface, own, owned, out_row, borrowed, row) in cases {
            let mut g = generator(&index);
            match own {
                "dropped" => {
                    g.kind_of.remove(interface);
                }
                "buffer" => {
                    let buffer = g.kinds.iter().position(|kind| kind.name == "Buffer").expect("the Buffer kind");
                    g.kind_of.insert(interface.clone(), buffer);
                }
                _ => {}
            }
            let what = format!("{} {own}", interface.1);
            assert_eq!(g.object_owned(interface, AT, "A::Out(p)"), (owned, out_row), "{what}");
            assert_eq!(g.object_borrowed(interface, AT, "A::In(p)"), (borrowed, row), "{what}");
            assert_eq!(*g.unmapped.borrow(), Vec::<String>::new(), "{what}");
        }
        // IUnknown out: the API's own enum of every kind and a foreign object, a base's row.
        let g = generator(&index);
        let unknown = key(super::UNKNOWN.0, super::UNKNOWN.1);
        assert_eq!(g.object_owned(&unknown, AT, "A::Out(p)"), ("crate::UnknownObject<Self::Api>".to_string(), Row::BaseObjectOut), "IUnknown");
    }

    /// Checks that an interface no kind derives is no type, owned a base's row and borrowed Unmapped, and each is listed unmapped.
    ///
    /// Made up: `ID3D11Nowhere`, an interface of no kind of the `direct3d-11` set.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_interface_no_kind_derives_is_no_type_and_listed_unmapped() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let g = generator(&index);
        let nowhere: Key = key(DIRECT3D_11, "ID3D11Nowhere");
        assert_eq!(g.object_owned(&nowhere, AT, "A::Out(p)"), (crate::rust_types::UNIT.to_string(), Row::BaseObjectOut));
        assert_eq!(g.object_borrowed(&nowhere, AT, "A::In(p)"), (crate::rust_types::UNIT.to_string(), Row::Unmapped));
        assert_eq!(*g.unmapped.borrow(), ["A::Out(p): no object kind is an ID3D11Nowhere", "A::In(p): no object kind is an ID3D11Nowhere"]);
    }

    /// Checks that an interface's trait is a root, bound by its API's top-level trait, where its base is no interface of the set.
    ///
    /// The base is then none, IUnknown, or one of an API not in the set; otherwise the trait extends its base's trait, by
    /// its crate's path.
    ///
    /// Made up from the `direct3d-11` set: ID3D11Multithread's base set to each.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_interface_is_a_root_where_its_base_is_no_interface_of_the_set() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let multithread: Key = key(DIRECT3D_11, "ID3D11Multithread");
        let root = "pub trait Multithread: Clone + Eq + core::hash::Hash + Send + Sync + 'static {";
        // (base, the trait's first line, whether it names `type Api`)
        let cases: [(Option<Key>, &str, bool); 5] = [
            (None, root, true),
            (Some(key("Windows.Win32.System.Com", "IUnknown")), root, true),
            (Some(key("Windows.Win32.Graphics.Direct3D12", "ID3D12Object")), root, true),
            (Some(key(DIRECT3D_11, "ID3D11DeviceChild")), "pub trait Multithread: DeviceChild {", false),
            (Some(key("Windows.Win32.Graphics.Dxgi", "IDXGIObject")), "pub trait Multithread: directx_graphics_infrastructure::Object {", false),
        ];
        for (base, first, names_api) in cases {
            let mut g = generator(&index);
            g.read.interfaces.get_mut(&multithread).expect("ID3D11Multithread").base = base.clone();
            let mut out = String::new();
            g.interface_trait(&multithread, &mut out);
            let head = out.lines().find(|line| line.starts_with("pub trait "));
            let api_line = out.lines().filter(|line| line.starts_with("    type Api")).collect::<Vec<_>>();
            let expected_api_line = if names_api { vec!["    type Api: Direct3D11;"] } else { Vec::new() };
            assert_eq!((head, api_line), (Some(first), expected_api_line), "{base:?}");
        }
    }
}

/// A manifest's development dependencies, and constants of a named type.
#[cfg(test)]
mod written_text_tests {
    use super::{Generator, with_dev_dependencies};
    use crate::metadata::{Field, Literal};

    const PACKAGE: &str = "[package]\nname = \"x\"\n\n[dependencies]\nfoo = { workspace = true }\nbar = \"1\"\n";
    const BOUNDARY: &str = "\n# A C boundary\n[lints]\n";

    /// Checks that each new package's first line is added once, where the manifest keeps its development dependencies.
    ///
    /// That is under an existing `[dev-dependencies]`, else in a new one before the C boundary's tables, else at the end;
    /// a package the manifest names in either form (`= {` or `= "`) is left out.
    #[test]
    fn a_dev_dependency_is_added_once_where_the_manifest_keeps_them() {
        let dev = ["foo = { path = \"y\" }", "baz = \"2\"", "bar = \"3\"", "baz = \"4\"", "qux = { path = \"z\" }"].map(str::to_string);
        let added = "baz = \"2\"\nqux = { path = \"z\" }\n";
        let kept = "[dev-dependencies]\nold = \"1\"\n";
        let cases = [
            (format!("{PACKAGE}{BOUNDARY}"), format!("{PACKAGE}\n[dev-dependencies]\n{added}{BOUNDARY}")),
            (PACKAGE.to_string(), format!("{PACKAGE}\n[dev-dependencies]\n{added}")),
            (format!("{PACKAGE}\n{kept}{BOUNDARY}"), format!("{PACKAGE}\n[dev-dependencies]\n{added}old = \"1\"\n{BOUNDARY}")),
        ];
        for (manifest, expected) in cases {
            assert_eq!(with_dev_dependencies(&manifest, &dev), expected, "{manifest}");
        }
        let present = ["foo = { path = \"y\" }", "bar = \"3\""].map(str::to_string);
        assert_eq!(with_dev_dependencies(PACKAGE, &present), PACKAGE);
    }

    /// Checks that a nested type met outside any record is listed unmapped, named by its place, and stands as a byte.
    ///
    /// Made up from the `direct3d-11` set: DXGI_SWAP_CHAIN_DESC's SampleDesc type, its namespace emptied (a nested type's).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_nested_type_outside_its_record_is_listed_unmapped() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let mut nested = g.read.records.values().find(|r| r.name == "DXGI_SWAP_CHAIN_DESC").expect("the record").fields.iter().find(|f| f.name == "SampleDesc").expect("the field").ty.clone();
        if let windows_metadata::Type::Name(name) = &mut nested {
            name.namespace = String::new();
            name.name = "Inner".to_string();
        }
        g.unmapped.borrow_mut().clear();
        let written = g.value(&nested, super::At { api: 0, api_type: crate::rust_types::API_ITSELF }, None, "A::M(p)");
        assert_eq!((written, g.unmapped.borrow().clone()), (std::any::type_name::<u8>().to_string(), vec!["A::M(p): nested type Inner outside its record".to_string()]));
    }

    /// Checks that a typedef is a newtype of `usize` for a pointer field, of the field's primitive for a primitive one.
    ///
    /// A typedef of any other field, or of none, is listed unmapped and written as nothing.
    ///
    /// Made up from the `direct3d-11` set: HWND (a pointer) as it is, its field made a UINT, made a structure
    /// (DXGI_SAMPLE_DESC), and gone.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_typedef_is_a_newtype_of_a_pointer_or_a_primitive_only() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let window = g.read.records.values().find(|r| r.name == "HWND").expect("HWND").clone();
        let sample = g.read.records.values().find(|r| r.name == "DXGI_SWAP_CHAIN_DESC").expect("the record").fields.iter().find(|f| f.name == "SampleDesc").expect("the field").ty.clone();
        let written = |inner: &str| format!("#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]\npub struct Hwnd(pub {inner});\n\n");
        let with_field = |ty: Option<windows_metadata::Type>| {
            let mut record = window.clone();
            match ty {
                Some(ty) => record.fields[0].ty = ty,
                None => record.fields.clear(),
            }
            record
        };
        let listed = vec!["typedef HWND: of no pointer or primitive".to_string()];
        let cases = [
            (window.clone(), written(crate::rust_types::USIZE), Vec::new()),
            (with_field(Some(windows_metadata::Type::U32)), written(crate::rust_types::U32), Vec::new()),
            (with_field(Some(sample)), String::new(), listed.clone()),
            (with_field(None), String::new(), listed),
        ];
        for (record, expected, unmapped) in cases {
            let what = format!("{:?}", record.fields.first().map(|field| &field.ty));
            g.unmapped.borrow_mut().clear();
            let mut out = String::new();
            g.typedef_text(&record, "Hwnd", &mut out);
            let out = out.lines().filter(|line| !line.starts_with("///")).map(|line| format!("{line}\n")).collect::<String>();
            assert_eq!((out, g.unmapped.borrow().clone()), (expected, unmapped), "{what}");
        }
    }

    /// Checks that a constant of an enumeration's or a newtype's type is that type's value, by its crate's path.
    ///
    /// One of a typedef written as no newtype (BOOL, or one of no pointer or primitive) or of a structure is listed
    /// unmapped.
    ///
    /// Made up from the `direct3d-11` set: a constant typed as D3D11_BUFFER_DESC's Usage (D3D11_USAGE, an enumeration
    /// of Direct3D 11), as DXGI_SWAP_CHAIN_DESC's OutputWindow (HWND, a newtype of the COM crate holding a pointer), as
    /// D3D11_RASTERIZER_DESC's FrontCounterClockwise (BOOL) and as D3D11_TEXTURE2D_DESC's SampleDesc (a structure); then
    /// as HWND again, its field made a structure, and gone. A constant of D3D11_USAGE made an enumeration of `f32` is
    /// written in that type.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_constant_of_an_enumeration_or_a_newtype_is_its_value() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        let mut g = Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set");
        let type_of = |record: &str, field: &str| {
            let record = g.read.records.values().find(|r| r.name == record).expect("the record");
            record.fields.iter().find(|f| f.name == field).expect("the field").ty.clone()
        };
        // (type, the text written, how many places are listed unmapped)
        let cases = [
            (type_of("D3D11_BUFFER_DESC", "Usage"), "pub const MADE_UP: crate::enumerations::Usage = crate::enumerations::Usage(5);\n", 0),
            (type_of("DXGI_SWAP_CHAIN_DESC", "OutputWindow"), "pub const MADE_UP: component_object_model::structures::Hwnd = component_object_model::structures::Hwnd(5);\n", 0),
            (type_of("D3D11_RASTERIZER_DESC", "FrontCounterClockwise"), "", 1),
            (type_of("D3D11_TEXTURE2D_DESC", "SampleDesc"), "", 1),
        ];
        for (ty, expected, unmapped) in cases {
            let what = format!("{ty:?}");
            g.unmapped.borrow_mut().clear();
            let field = Field { name: "MADE_UP".to_string(), ty, constant: Some(Literal::Integer(5)), attributes: Vec::new() };
            let mut out = String::new();
            g.constant_body(&field, 3, &mut out);
            assert_eq!((out.as_str(), g.unmapped.borrow().len()), (expected, unmapped), "{what}");
        }
        // A newtype written as nothing (`typedef_text`): HWND's field made a structure, then gone.
        let window = type_of("DXGI_SWAP_CHAIN_DESC", "OutputWindow");
        let sample = type_of("D3D11_TEXTURE2D_DESC", "SampleDesc");
        let usage_type = type_of("D3D11_BUFFER_DESC", "Usage");
        // The value is written in its enumeration's own type: D3D11_USAGE made an enumeration of `f32` for this case.
        let usage = g.read.records.iter().find(|(_, record)| record.name == "D3D11_USAGE").map(|(key, _)| key.clone()).expect("D3D11_USAGE");
        g.read.records.get_mut(&usage).expect("D3D11_USAGE").underlying = Some(windows_metadata::Type::F32);
        let half = Field { name: "MADE_UP".to_string(), ty: usage_type, constant: Some(Literal::Float(1.5)), attributes: Vec::new() };
        let mut out = String::new();
        g.constant_body(&half, 3, &mut out);
        assert_eq!(out, "pub const MADE_UP: crate::enumerations::Usage = crate::enumerations::Usage(1.5_f32);\n");
        let hwnd = g.read.records.iter().find(|(_, record)| record.name == "HWND").map(|(key, _)| key.clone()).expect("HWND");
        for inner in [Some(sample), None] {
            let what = format!("{inner:?}");
            let record = g.read.records.get_mut(&hwnd).expect("HWND");
            match inner {
                Some(ty) => record.fields[0].ty = ty,
                None => record.fields.clear(),
            }
            g.unmapped.borrow_mut().clear();
            let field = Field { name: "MADE_UP".to_string(), ty: window.clone(), constant: Some(Literal::Integer(5)), attributes: Vec::new() };
            let mut out = String::new();
            g.constant_body(&field, 3, &mut out);
            assert_eq!((out.as_str(), g.unmapped.borrow().len()), ("", 1), "{what}");
        }
    }
}

/// The lookups of an exception line by a pair: a method and a parameter, or a record and a field.
///
/// Each is asked of the lines of src/api.rs as they are: a pair found, and pairs whose halves are of two lines.
#[cfg(test)]
mod exception_pair_tests {
    use super::{Generator, ListMember, Row};
    use crate::api::Exception;

    /// Returns a generator of the Direct3D 11 and 12 glue set, which holds both APIs' exception lines.
    fn direct3d() -> Generator<'static> {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-glue").expect("the set");
        Generator::over(super::read_of(&index, apis), apis).expect("a generator of the set")
    }

    /// Checks the row of MAPPING.md each form of field counts, once, and that only a pointer of no count is listed unmapped.
    ///
    /// d3d11.h and d3d12.h: a nested union (one of its members picked by a field's value, or none picked), a nested structure,
    /// a number, and a list of objects.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_form_of_field_counts_its_row_once() {
        let g = direct3d();
        let at = super::At { api: 3, api_type: crate::rust_types::API_PARAMETER };
        let rows = || g.rows.take().into_iter().collect::<Vec<_>>();
        let record = |name: &str| g.read.records.values().find(|record| record.name == name).expect("the structure");
        let field = |name: &str, field: &str| {
            let record = record(name);
            let _ = g.field(record.fields.iter().find(|of| of.name == field).expect("the field"), record, "Made", at, "P");
        };
        let _ = rows();
        let cases = [
            ("D3D11_SHADER_RESOURCE_VIEW_DESC", "Anonymous", Row::UnionField),
            ("D3D12_RESOURCE_BARRIER", "Anonymous", Row::SelectedUnion),
            ("D3D11_AUTHENTICATED_PROTECTION_FLAGS", "Flags", Row::StructureByValue),
            ("D3D11_SUBRESOURCE_DATA", "SysMemPitch", Row::Scalar),
            ("D3D11_VIDEO_PROCESSOR_STREAM", "ppPastSurfaces", Row::ObjectField),
        ];
        let before = g.unmapped.borrow().len();
        for (of, named, row) in cases {
            field(of, named);
            assert_eq!(rows(), [(row, 1)], "{of}.{named}");
        }
        assert_eq!(g.unmapped.borrow().len(), before, "each has its row");
        field("D3D11_SUBRESOURCE_DATA", "SysMemPitch");
        field("D3D11_SUBRESOURCE_DATA", "SysMemPitch");
        assert_eq!(rows(), [(Row::Scalar, 2)]);
        // The bytes of an initial-data line are the line's, whatever the pointer says.
        g.record_text(record("D3D11_SUBRESOURCE_DATA"), "SubresourceData", 3, &mut String::new());
        assert_eq!(rows(), [(Row::Scalar, 2), (Row::ExceptionLine, 1)]);
        assert_eq!(g.unmapped.borrow().len(), before);
    }

    /// Checks the record and field lookups.
    ///
    /// They are an initial-data line's bytes, a bytes field's length and the record fields a bytes field's length drops.
    /// `D3D11_SUBRESOURCE_DATA::pSysMem` is the initial data's bytes; `D3D12_SHADER_BYTECODE::pShaderBytecode` has
    /// the length `BytecodeLength` and `D3D12_CACHED_PIPELINE_STATE::pCachedBlob` the length `CachedBlobSizeInBytes`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_record_line_is_found_by_record_and_field() {
        let g = direct3d();
        let initial = [("D3D11_SUBRESOURCE_DATA", "pSysMem"), ("D3D11_SUBRESOURCE_DATA", "SysMemPitch"), ("D3D12_SHADER_BYTECODE", "pSysMem")].map(|(record, field)| g.initial_bytes_field(record, field));
        assert_eq!(initial, [true, false, false]);
        let lengths = [
            ("D3D12_SHADER_BYTECODE", "pShaderBytecode"),
            ("D3D12_CACHED_PIPELINE_STATE", "pCachedBlob"),
            ("D3D12_SHADER_BYTECODE", "pCachedBlob"),
            ("D3D12_CACHED_PIPELINE_STATE", "pShaderBytecode"),
        ]
        .map(|(record, field)| g.bytes_field(record, field));
        assert_eq!(lengths, [Some("BytecodeLength"), Some("CachedBlobSizeInBytes"), None, None]);
        let record = |name: &str| g.read.records.get(&("Windows.Win32.Graphics.Direct3D12".to_string(), name.to_string())).expect("a record of the set");
        let dropped = [("D3D12_SHADER_BYTECODE", "BytecodeLength"), ("D3D12_CACHED_PIPELINE_STATE", "CachedBlobSizeInBytes"), ("D3D12_CACHED_PIPELINE_STATE", "BytecodeLength")].map(|(name, field)| g.dropped_field(record(name), field));
        assert_eq!(dropped, [true, true, false]);
    }

    /// Checks the method and parameter lookups.
    ///
    /// They are a Mapped line's data, a count's range, a checked description and the members of a list of descriptors.
    /// `ID3D12Resource::Map` lends through `ppData`; `OMSetRenderTargetsAndUnorderedAccessViews` counts `NumRTVs` to 8
    /// and `NumUAVs` to 64; `CreateBuffer`'s `pDesc` is judged by `lengths::checked_buffer`; `OMSetRenderTargets` counts its
    /// render targets by `NumRenderTargetDescriptors` with the range flag `RTsSingleHandleToDescriptorRange`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_method_line_is_found_by_method_and_parameter() {
        let g = direct3d();
        let mapped = [("ID3D12Resource::Map", "ppData"), ("ID3D12Resource::Unmap", "ppData"), ("ID3D12Resource::Map", "Subresource")].map(|(place, param)| g.mapped_data(place, param));
        assert_eq!(mapped, [true, false, false]);
        let both = "ID3D11DeviceContext::OMSetRenderTargetsAndUnorderedAccessViews";
        let most = |method: &str, count: &str| match g.count_range(method, count) {
            Some(Exception::CountRange { most, .. }) => Some(*most),
            _ => None,
        };
        assert_eq!([most(both, "NumRTVs"), most(both, "NumUAVs"), most("ID3D11DeviceContext::IASetVertexBuffers", "NumUAVs")], [Some(8), Some(64), None]);
        let checked = [("ID3D11Device::CreateBuffer", "pDesc"), ("ID3D11Device::CreateTexture1D", "pDesc"), ("ID3D11Device::CreateBuffer", "pInitialData"), ("ID3D11Device::CreateQuery", "pDesc")].map(|(place, param)| g.checked_rule(place, param));
        assert_eq!(checked, [Some("lengths::checked_buffer"), Some("lengths::checked_texture_1d"), None, None]);
        let list = "ID3D12GraphicsCommandList::OMSetRenderTargets";
        let members = [(list, "NumRenderTargetDescriptors"), (list, "RTsSingleHandleToDescriptorRange"), (list, "pDepthStencilDescriptor"), ("ID3D12GraphicsCommandList::ClearRenderTargetView", "NumRenderTargetDescriptors")].map(|(place, param)| g.descriptor_list_member(place, param));
        assert_eq!(members, [Some(ListMember::Count), Some(ListMember::Range), None, None]);
    }
}
