//! Default deny: every parameter and return the set carries is of a kind with one rule for the calling glue.
//!
//! The kinds are a closed list, and a type's place in the metadata decides which it is.
//!
//! A type that fits no kind fails the generator. A kind the system trusts and acts on (a module, a function pointer, a
//! raw pointer, an integer of pointer width, an object of no kind of the set), or memory lent until a later call that
//! no exception line holds, makes the calling glue refuse the method unless a row of src/api.rs (`pins`) gives the rule
//! for that exact method with its reason and hostile test. Every enumeration met is judged value by value (src/api.rs
//! `judged` and `specials`), and every interface's effects are judged (`effects`). The report prints, for every method,
//! the kind of each parameter and its treatment, and the count of methods per treatment.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::path::Path;

use windows_metadata::Type;

use super::{GUID, Generator, Key, Typedef, UNKNOWN, enum_integer, integer_argument, key, named, pointee, primitive};
use crate::api::{Exception, HANDLES, HandleKind, Hold, Special, Values};
use crate::metadata::{ARRAY, Attribute, BYTES_PARAMETER, COM_OUT_POINTER, COUNT_PARAMETER, Literal, MEMORY_SIZE, Method, Record, RecordKind, attribute_named};
use crate::names::{self, LINE_BREAK, NAME_LIST_SEPARATOR, PATH_SEPARATOR};
use crate::rust_types::{self, GROUP_OPEN};
use crate::tree::{CRATES_FOLDER, DIRECT_FOLDER, IMPLEMENTATIONS_FOLDER, RUST_EXTENSION, TESTS_FOLDER};

/// The closed list of kinds a parameter, a return or a field is of.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    /// An integer, a float, a BOOL, an HRESULT or a GUID by value.
    Number,
    /// A value of an enumeration (by its type, or a number whose `AssociatedEnum` names it).
    Flags(String),
    /// A COM object of a kind of the set (or `IUnknown`, an object of the set or one the system handed over).
    Object(String),
    /// Memory the caller lends for the call: what it holds, and whether the system writes it.
    Lends { what: Box<Kind>, out: bool },
    /// Memory lent until a later call, and whether an exception line of src/api.rs holds it until its end.
    LentUntil { what: String, line: bool },
    /// A handle the system's kernel checks.
    KernelHandle(String),
    /// A handle or address the system trusts and acts on as it is.
    Trusted(String),
    /// Text: a string pointer by value.
    Text,
    /// A structure (or union), by its label: its fields are of these kinds.
    Structure(String),
}

/// Each kind's name and its one rule, in the order of `Kind`.
pub(super) const RULES: [(&str, &str); 9] = [
    ("number", "passed as the value: the system reads a number"),
    ("flags", "its enumeration's judgment: every value plain, or only the declared ones; a special value cleared or refused"),
    ("object", "a counted reference of ours, live for the call; one handed out is adopted, one reference"),
    ("lends", "a buffer of the glue's own, of the length the glue computes, for the call only, copied in or out"),
    ("lent-until", "refused unless an exception line of src/api.rs holds the memory until its end and revokes it first"),
    ("kernel-handle", "passed: the kernel looks it up in this process's tables and checks it before acting"),
    ("trusted", "refused unless a row of src/api.rs gives the rule for that exact method, with its reason and hostile test"),
    ("text", "copied with its terminator into a buffer of the glue's own for the call"),
    ("structure", "copied as the bytes C lays it out in; each field treated by its own kind (a trusting field makes it trusting)"),
];

impl Kind {
    fn name(&self) -> &'static str {
        let index = match self {
            Kind::Number => 0,
            Kind::Flags(_) => 1,
            Kind::Object(_) => 2,
            Kind::Lends { .. } => 3,
            Kind::LentUntil { .. } => 4,
            Kind::KernelHandle(_) => 5,
            Kind::Trusted(_) => 6,
            Kind::Text => 7,
            Kind::Structure(_) => 8,
        };
        RULES[index].0
    }

    fn text(&self) -> String {
        match self {
            Kind::Number | Kind::Text => self.name().to_string(),
            Kind::Flags(name) | Kind::Object(name) | Kind::KernelHandle(name) | Kind::Structure(name) => format!("{} {name}", self.name()),
            Kind::Lends { what, out } => format!("lends{}({})", if *out { "-out" } else { "" }, what.text()),
            Kind::LentUntil { what, line } => format!("lent-until({what}{})", if *line { "; held by its exception line" } else { "" }),
            Kind::Trusted(what) => format!("trusted({what})"),
        }
    }
}

/// How the calling glue treats one method.
#[derive(Clone, Debug)]
pub(super) enum Treatment {
    /// Every part is of a kind passed by its rule.
    Passed,
    /// Passed after checks: values cleared or refused, a handle that passes only as null.
    Checked(Vec<String>),
    /// A row: answered by the glue, the system never called.
    Answered,
    /// A row: never called.
    NotCalled,
    /// A part of a kind the system trusts, or memory lent until later, with no row: refused, the system never called.
    Refused(Vec<String>),
}

impl Treatment {
    fn name(&self) -> &'static str {
        match self {
            Treatment::Passed => "passed",
            Treatment::Checked(_) => "checked",
            Treatment::Answered => "answered",
            Treatment::NotCalled => "never-called",
            Treatment::Refused(_) => "refused",
        }
    }
}

/// The checks of an enumeration's values on one parameter passed by value.
#[derive(Clone, Debug)]
pub(super) struct ValueRule {
    /// The parameter's metadata name.
    pub(super) param: String,
    pub(super) enumeration: String,
    /// The parameter's integer type.
    pub(super) integer: &'static str,
    pub(super) flags: bool,
    /// The declared values, when only they pass.
    pub(super) declared: Option<Vec<i128>>,
    pub(super) clear: Vec<i128>,
    pub(super) refuse: Vec<i128>,
}

/// A hostile test a row or a special value owes, for a method the set carries.
#[derive(Clone, Debug)]
pub(super) struct Owed {
    pub(super) what: String,
    pub(super) folder: &'static str,
    pub(super) method: String,
    pub(super) test: &'static str,
    /// A never-called row, which the glue written can show instead: its calling form holds no call out.
    pub(super) not_called: bool,
}

/// What the classification found: each method's treatment, the value checks, the report and the tests owed.
pub(super) struct Classified {
    pub(super) treatments: BTreeMap<String, Treatment>,
    pub(super) rules: BTreeMap<String, Vec<ValueRule>>,
    pub(super) report: String,
    pub(super) owed: Vec<Owed>,
}

/// What an exception line puts in place of one field of the record a parameter points at.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Override {
    None,
    /// Initial data: the field holds read-only bytes of the length the line's rule gives.
    InitialBytes(String),
    /// Map's record: the field holds memory lent until the line's end.
    Lent(String, String),
}

struct Classifier<'g, 'a> {
    g: &'g Generator<'a>,
    /// Each structure's fields, by label.
    structures: RefCell<BTreeMap<String, Vec<(String, Kind)>>>,
    /// Every enumeration met, with whether it was met in memory passed in (where only `Any` without specials holds).
    enumerations: RefCell<BTreeMap<String, Key>>,
    /// Numbers named as flags, masks or options the metadata links to no enumeration, by `place(parameter)`.
    unlinked: RefCell<BTreeSet<String>>,
    failures: RefCell<Vec<String>>,
}

fn associated_enum(attributes: &[Attribute]) -> Option<String> {
    attribute_named(attributes, "AssociatedEnum").and_then(|attribute| {
        attribute.arguments.iter().find_map(|(_, value)| match value {
            Literal::Text(text) => Some(text.clone()),
            _ => None,
        })
    })
}

impl Classifier<'_, '_> {
    fn fail(&self, what: String) {
        self.failures.borrow_mut().push(what);
    }

    /// Returns the kind of an enumeration's value, by the enumeration's name.
    fn enumeration(&self, name: &str, place: &str) -> Kind {
        let found = self.g.read.records.iter().find(|(k, record)| k.1 == name && record.kind == RecordKind::Enum).map(|(k, _)| k.clone());
        match found {
            Some(record_key) => {
                self.enumerations.borrow_mut().insert(name.to_string(), record_key);
                Kind::Flags(name.to_string())
            }
            None => {
                self.fail(format!("NO KIND: {place}: the enumeration {name} is not in the metadata read"));
                Kind::Trusted(format!("an enumeration not read ({name})"))
            }
        }
    }

    /// Returns the kind of a value of `ty` (a parameter by value, a field, a return, or what a pointer points at).
    fn of_value(&self, ty: &Type, attributes: &[Attribute], out: bool, outer: Option<(&Record, &str)>, place: &str) -> Kind {
        if primitive(ty).is_some()
            && let Some(enumeration) = associated_enum(attributes)
        {
            return self.enumeration(&enumeration, place);
        }
        // A pointer is classified by what it points at.
        if let Some(pointer) = pointee(ty) {
            return self.of_pointer(pointer, attributes, out, outer, place, &Override::None, false);
        }
        match ty {
            Type::Bool | Type::Char | Type::I8 | Type::U8 | Type::I16 | Type::U16 | Type::I32 | Type::U32 | Type::I64 | Type::U64 | Type::F32 | Type::F64 => Kind::Number,
            // A size the system hands back is a number; one passed in may be an address the system acts on.
            Type::ISize | Type::USize if out => Kind::Number,
            Type::ISize | Type::USize => Kind::Trusted("an integer of pointer width, which the system may take as an address".to_string()),
            Type::ArrayFixed(inner, _) => self.of_value(inner, &[], out, outer, place),
            Type::Name(name) if name.namespace.is_empty() => {
                let Some((record, id)) = outer else {
                    self.fail(format!("NO KIND: {place}: a nested type {} outside its record", name.name));
                    return Kind::Trusted("a nested type outside its record".to_string());
                };
                match record.nested.iter().find(|nested| nested.name == name.name) {
                    Some(nested) => self.structure(nested, &format!("{id}.{}", nested.name), out, &Override::None, place),
                    None => {
                        self.fail(format!("NO KIND: {place}: no nested type {} in {}", name.name, record.name));
                        Kind::Trusted("a nested type not found".to_string())
                    }
                }
            }
            Type::Name(_) => {
                let named_key = named(ty).unwrap_or_default();
                if named_key == key(GUID.0, GUID.1) {
                    return Kind::Number;
                }
                if named_key == key(UNKNOWN.0, UNKNOWN.1) {
                    return Kind::Object("IUnknown".to_string());
                }
                if self.g.read.interfaces.contains_key(&named_key) {
                    if self.g.interface_api.contains_key(&named_key) && !self.g.kinds_deriving(&named_key).is_empty() {
                        return Kind::Object(named_key.1);
                    }
                    return Kind::Trusted(format!("a COM object of no kind of the set ({}), whose code the system would call", named_key.1));
                }
                let Some(record) = self.g.read.records.get(&named_key) else {
                    self.fail(format!("NO KIND: {place}: the type {}.{} is not in the metadata read", named_key.0, named_key.1));
                    return Kind::Trusted(format!("a type not read ({})", named_key.1));
                };
                match record.kind {
                    RecordKind::Enum => self.enumeration(&named_key.1, place),
                    RecordKind::Typedef => match self.g.typedef_form(&named_key) {
                        Typedef::Bool | Typedef::Status => Kind::Number,
                        Typedef::String | Typedef::WideString => Kind::Text,
                        Typedef::Newtype => match HANDLES.iter().find(|(name, _, _)| *name == named_key.1) {
                            Some((name, HandleKind::Kernel, _)) => Kind::KernelHandle((*name).to_string()),
                            Some((name, HandleKind::Trusted, why)) => Kind::Trusted(format!("{name}: {why}")),
                            Some((_, HandleKind::Number, _)) => Kind::Number,
                            None => {
                                self.fail(format!("NO KIND: {place}: the typedef {} fits no kind (src/api.rs HANDLES names it not)", named_key.1));
                                Kind::Trusted(format!("a typedef of no kind ({})", named_key.1))
                            }
                        },
                    },
                    RecordKind::Struct | RecordKind::Union => {
                        self.structure(record, &named_key.1, out, &Override::None, place)
                    }
                    RecordKind::Delegate => Kind::Trusted(format!("the function pointer {}, whose code the system would run", named_key.1)),
                }
            }
            _ => {
                self.fail(format!("NO KIND: {place}: the type {ty:?} fits no kind"));
                Kind::Trusted("a type of no kind".to_string())
            }
        }
    }

    /// Returns the kind of a pointer: memory lent for the call, an object, or a trusted address.
    #[allow(clippy::too_many_arguments, reason = "the pointer's own facts")]
    fn of_pointer(&self, pointer: (&Type, usize, bool), attributes: &[Attribute], out: bool, outer: Option<(&Record, &str)>, place: &str, over: &Override, in_field: bool) -> Kind {
        let (inner, depth, is_const) = pointer;
        let written = out || !is_const && !in_field;
        let sized = attribute_named(attributes, MEMORY_SIZE).is_some() || attribute_named(attributes, ARRAY).is_some();
        if depth >= 2 {
            if *inner == Type::Void && attribute_named(attributes, COM_OUT_POINTER).is_some() {
                return Kind::Object("the interface its riid names".to_string());
            }
            if out {
                return Kind::LentUntil { what: format!("an address the system writes (a {depth}-deep pointer), valid until a later call the metadata does not name"), line: false };
            }
            return Kind::Trusted(format!("a {depth}-deep pointer, whose inner pointer the system follows"));
        }
        if in_field && out {
            // A pointer the system writes into a structure it hands back: its memory, valid until some later call.
            return Kind::LentUntil { what: "an address the system writes into a structure, valid until a later call the metadata does not name".to_string(), line: false };
        }
        if *inner == Type::Void {
            if sized {
                return Kind::Lends { what: Box::new(Kind::Number), out: written };
            }
            return Kind::Trusted("a raw pointer with no size, which the system reads or writes as it likes".to_string());
        }
        let inner_key = named(inner);
        if let Some(inner_key) = &inner_key
            && matches!(self.g.typedef_form(inner_key), Typedef::String | Typedef::WideString)
        {
            if out {
                return Kind::LentUntil { what: "a text pointer the system writes, valid until a later call the metadata does not name".to_string(), line: false };
            }
            return Kind::Trusted("a pointer to a text pointer, which the system follows".to_string());
        }
        let what = match (inner_key, over) {
            (Some(inner_key), Override::InitialBytes(_)) => match self.g.read.records.get(&inner_key) {
                Some(record) => self.structure(record, &inner_key.1, out, over, place),
                None => self.of_value(inner, attributes, out, outer, place),
            },
            _ => self.of_value(inner, &[], out, outer, place),
        };
        if let Kind::Object(_) = what
            && !sized
        {
            // An object handed out through a pointer: the object itself, adopted.
            return what;
        }
        Kind::Lends { what: Box::new(what), out: written }
    }

    /// Returns the kind of a structure, classifying its fields once per label.
    fn structure(&self, record: &Record, id: &str, out: bool, over: &Override, place: &str) -> Kind {
        let mut label = id.to_string();
        if out {
            label.push_str(" out");
        }
        match over {
            Override::None => {}
            Override::InitialBytes(field) => label.push_str(&format!(" (its {field}: read-only bytes by its exception line)")),
            Override::Lent(field, until) => label.push_str(&format!(" (its {field}: lent until {until} by its exception line)")),
        }
        if self.structures.borrow().contains_key(&label) {
            return Kind::Structure(label);
        }
        self.structures.borrow_mut().insert(label.clone(), Vec::new());
        let mut fields = Vec::new();
        for field in &record.fields {
            let field_place = format!("{place}/{}.{}", record.name, field.name);
            let kind = match over {
                Override::InitialBytes(bytes) if *bytes == field.name => Kind::Lends { what: Box::new(Kind::Number), out: false },
                Override::Lent(lent, until) if *lent == field.name => Kind::LentUntil { what: format!("memory the system lends until {until}"), line: true },
                // Bytes of the length another field states (an exception line of src/api.rs), which the system reads.
                _ if self.g.bytes_field(&record.name, &field.name).is_some() => Kind::Lends { what: Box::new(Kind::Number), out },
                _ => match (pointee(&field.ty), &field.ty) {
                    (Some(pointer), _) => self.of_pointer(pointer, &field.attributes, out, Some((record, id)), &field_place, &Override::None, true),
                    // A field of pointer width src/api.rs `UINT64_JUDGED` judges a number by the header's declaration (an
                    // offset, a size): never an address.
                    (None, Type::ISize | Type::USize) if crate::api::UINT64_JUDGED.iter().any(|(owner, name, judged)| *owner == record.name && *name == field.name && *judged == crate::api::Uint64::Number) => Kind::Number,
                    (None, other) => self.of_value(other, &field.attributes, out, Some((record, id)), &field_place),
                },
            };
            fields.push((field.name.clone(), kind));
        }
        self.structures.borrow_mut().insert(label.clone(), fields);
        Kind::Structure(label)
    }

    /// Returns the kind of one parameter of `method`, with what an exception line of src/api.rs says of it.
    fn parameter(&self, place: &str, method: &Method, position: usize, counts: &BTreeSet<usize>) -> Kind {
        let param = &method.params[position];
        let param_place = format!("{place}({})", param.name);
        let out = param.is_out && !param.is_in;
        if counts.contains(&position) {
            if pointee(&param.ty).is_some() {
                return Kind::Lends { what: Box::new(Kind::Number), out: param.is_out };
            }
            return Kind::Number;
        }
        if self.g.upload_of(place, &param.name).is_some() {
            // Bytes the caller lends for the call, of the length the upload's rule gives (an exception line).
            return Kind::Lends { what: Box::new(Kind::Number), out: false };
        }
        if self.g.address_of(place, &param.name).is_some() {
            // A GPU address, which the calling glue makes from (resource, offset) by its exception line and refuses past the
            // resource it recorded.
            return Kind::Number;
        }
        if self.g.descriptor_of(place, &param.name).is_some() {
            // A descriptor's address, which the calling glue makes from (heap, index) by its exception line and refuses
            // past the heap it recorded: the system is told no address of the caller's (a pointer to one, or to a list of
            // them, is the glue's own, read for the call).
            return if pointee(&param.ty).is_some() { Kind::Lends { what: Box::new(Kind::Number), out: false } } else { Kind::Number };
        }
        if let Some(Exception::InitialData { bytes, .. }) = self.g.initial_data(place, &param.name) {
            let Some(pointer) = pointee(&param.ty) else {
                self.fail(format!("NO KIND: {param_place}: its initial data line names no pointer"));
                return Kind::Trusted("an initial data line's parameter that is no pointer".to_string());
            };
            return self.of_pointer(pointer, &param.attributes, false, None, &param_place, &Override::InitialBytes((*bytes).to_string()), false);
        }
        if self.g.mapped_data(place, &param.name) {
            // The Mapped line's `void**`: memory the system lends until the line's Unmap (src/api.rs).
            return Kind::LentUntil { what: "memory the system lends until its Unmap".to_string(), line: true };
        }
        // The lent structure the system writes, its field classified by the line.
        if let Some(Exception::Lent { record, field, until, .. }) = self.g.lent_of(place)
            && let Some((inner, 1, _)) = pointee(&param.ty)
            && let Some(lent) = named(inner).filter(|k| k.1 == *record).and_then(|k| self.g.read.records.get(&k))
        {
            let what = self.structure(lent, &lent.name, true, &Override::Lent((*field).to_string(), (*until).to_string()), &param_place);
            return Kind::Lends { what: Box::new(what), out: true };
        }
        let kind = match pointee(&param.ty) {
            Some(pointer) => self.of_pointer(pointer, &param.attributes, out, None, &param_place, &Override::None, false),
            None => self.of_value(&param.ty, &param.attributes, false, None, &param_place),
        };
        // A number named as flags, a mask or options that the metadata links to no enumeration: judged as one of its own.
        if kind == Kind::Number && matches!(param.ty, Type::I32 | Type::U32 | Type::I64 | Type::U64) && ["Flag", "Mask", "Option"].iter().any(|part| param.name.contains(part)) {
            self.unlinked.borrow_mut().insert(param_place.clone());
            return Kind::Flags(param_place);
        }
        kind
    }

    /// Finds what in `kind` the calling glue cannot pass by its rule.
    ///
    /// A trusted part, memory lent until later with no line, or an enumeration in memory passed in whose judgment the
    /// glue checks only on a parameter by value.
    fn refusals(&self, kind: &Kind, in_memory: bool, seen: &mut BTreeSet<String>, found: &mut Vec<String>) {
        match kind {
            Kind::Trusted(what) => found.push(what.clone()),
            Kind::LentUntil { what, line: false } => found.push(what.clone()),
            Kind::Lends { what, out } => self.refusals(what, !out, seen, found),
            Kind::Structure(label) => {
                if !seen.insert(label.clone()) {
                    return;
                }
                let fields = self.structures.borrow().get(label).cloned().unwrap_or_default();
                let passed_in = in_memory && !label.ends_with(" out") && !label.contains(" out ");
                for (field, kind) in fields {
                    let mut inner = Vec::new();
                    self.refusals(&kind, passed_in, seen, &mut inner);
                    found.extend(inner.into_iter().map(|why| format!("{label}.{field}: {why}")));
                }
            }
            Kind::Flags(name) if in_memory => {
                let (values, specials) = self.judgment(name);
                if values != Some(Values::Any) || specials > 0 {
                    found.push(format!("the enumeration {name} in memory passed in, judged by declared or special values, which the glue checks only on a parameter by value"));
                }
            }
            _ => {}
        }
    }

    /// Returns an enumeration's judgment and how many special values it has.
    fn judgment(&self, name: &str) -> (Option<Values>, usize) {
        let values = self.g.apis.iter().flat_map(|api| api.judged.iter()).find(|judged| judged.enumerations.contains(&name)).map(|judged| judged.values);
        let specials = self.g.apis.iter().flat_map(|api| api.specials.iter()).filter(|special| special.enumeration == name).count();
        (values, specials)
    }

    /// Returns the checks of an enumeration on a parameter passed by value.
    fn value_rule(&self, param: &str, integer: &'static str, name: &str) -> Option<ValueRule> {
        let record_key = self.enumerations.borrow().get(name).cloned()?;
        let record = self.g.read.records.get(&record_key)?;
        let flags = attribute_named(&record.attributes, "Flags").is_some();
        let value_of = |field: &str| {
            record.fields.iter().find(|f| f.name == field).and_then(|f| match f.constant {
                Some(Literal::Integer(value)) => Some(value),
                _ => None,
            })
        };
        let declared: Vec<i128> = record.fields.iter().filter_map(|f| match f.constant {
            Some(Literal::Integer(value)) => Some(value),
            _ => None,
        }).collect();
        let (values, _) = self.judgment(name);
        let mut rule = ValueRule {
            param: param.to_string(),
            enumeration: name.to_string(),
            integer,
            flags,
            declared: (values == Some(Values::Declared)).then_some(declared),
            clear: Vec::new(),
            refuse: Vec::new(),
        };
        for special in self.g.apis.iter().flat_map(|api| api.specials.iter()).filter(|special| special.enumeration == name) {
            match value_of(special.value) {
                Some(value) => match special.rule {
                    Special::Clear => rule.clear.push(value),
                    Special::Refuse => rule.refuse.push(value),
                },
                None => self.fail(format!("STALE SPECIAL: {name} has no value {}", special.value)),
            }
        }
        (rule.declared.is_some() || !rule.clear.is_empty() || !rule.refuse.is_empty()).then_some(rule)
    }
}

/// Returns every place the set's calling glue carries: interface methods (`Interface::Method`) and exports, with the folder of the API that owns each.
fn carried<'m>(g: &'m Generator<'_>) -> Vec<(String, String, &'m Method, usize)> {
    let mut places = Vec::new();
    for (interface_key, &api) in &g.interface_api {
        for method in &g.read.interfaces[interface_key].methods {
            places.push((names::path(&interface_key.1, &method.name), interface_key.1.clone(), method, api));
        }
    }
    for (position, spec) in g.apis.iter().enumerate() {
        if spec.top_trait.is_none() {
            continue;
        }
        for ((namespace, _), function) in &g.read.functions {
            if spec.namespaces.contains(&namespace.as_str())
                && spec.library.is_some_and(|library| function.library.as_deref().is_some_and(|l| l.eq_ignore_ascii_case(library)))
                && (spec.only.is_empty() || spec.only.contains(&function.name.as_str()))
            {
                places.push((function.name.clone(), function.name.clone(), function, position));
            }
        }
    }
    places
}

/// Returns the index of every parameter another one names as its count.
fn counts_of(method: &Method) -> BTreeSet<usize> {
    let mut counts = BTreeSet::new();
    for param in &method.params {
        for (attribute, argument) in [(ARRAY, COUNT_PARAMETER), (MEMORY_SIZE, BYTES_PARAMETER)] {
            if let Some(count) = attribute_named(&param.attributes, attribute).and_then(|a| integer_argument(a, argument))
                && let Ok(count) = usize::try_from(count)
            {
                counts.insert(count);
            }
        }
    }
    counts
}

/// Classifies every method the set carries.
///
/// A type of no kind, an enumeration not judged, an interface whose effects are not judged, or a stale row fails.
pub(super) fn classify(g: &Generator<'_>) -> Result<Classified, String> {
    let classifier = Classifier { g, structures: RefCell::new(BTreeMap::new()), enumerations: RefCell::new(BTreeMap::new()), unlinked: RefCell::new(BTreeSet::new()), failures: RefCell::new(Vec::new()) };
    let places = carried(g);
    let mut treatments = BTreeMap::new();
    let mut rules: BTreeMap<String, Vec<ValueRule>> = BTreeMap::new();
    let mut lines = String::new();
    let mut by_kind: BTreeMap<&'static str, usize> = BTreeMap::new();
    let mut owed = Vec::new();
    for (place, owner, method, api) in &places {
        let counts = counts_of(method);
        let kinds: Vec<(String, Kind)> = (0..method.params.len()).map(|position| (method.params[position].name.clone(), classifier.parameter(place, method, position, &counts))).collect();
        let returned = match &method.return_type {
            Type::Void => None,
            Type::PtrConst(..) | Type::PtrMut(..) => Some(Kind::LentUntil { what: "an address the system returns, valid until a later call the metadata does not name".to_string(), line: false }),
            other => Some(classifier.of_value(other, &method.attributes, true, None, &format!("{place} return"))),
        };
        for (_, kind) in &kinds {
            *by_kind.entry(kind.name()).or_default() += 1;
        }
        if let Some(kind) = &returned {
            *by_kind.entry(kind.name()).or_default() += 1;
        }
        let pins: Vec<&crate::api::Pin> = g.apis.iter().flat_map(|spec| spec.pins.iter()).filter(|pin| pin.method == place).collect();
        let mut refused = Vec::new();
        for (name, kind) in &kinds {
            let mut found = Vec::new();
            classifier.refusals(kind, false, &mut BTreeSet::new(), &mut found);
            let held = pins.iter().any(|pin| matches!(pin.hold, Hold::NullOnly { param, .. } if param == name));
            if !held {
                refused.extend(found.into_iter().map(|why| format!("{name}: {why}")));
            }
        }
        if let Some(kind) = &returned {
            let mut found = Vec::new();
            classifier.refusals(kind, false, &mut BTreeSet::new(), &mut found);
            refused.extend(found.into_iter().map(|why| format!("return: {why}")));
        }
        let mut checks = Vec::new();
        for (param, (name, kind)) in method.params.iter().zip(&kinds) {
            if let Kind::Flags(enumeration) = kind {
                let integer = primitive(&param.ty).or_else(|| {
                    let record_key = classifier.enumerations.borrow().get(enumeration).cloned()?;
                    g.read.records.get(&record_key).map(enum_integer)
                });
                if let Some(integer) = integer
                    && let Some(rule) = classifier.value_rule(name, integer, enumeration)
                {
                    let mut text = format!("{name}: {enumeration}");
                    if rule.declared.is_some() {
                        text.push_str(" declared values only");
                    }
                    if !rule.clear.is_empty() {
                        text.push_str(&format!(", clears {:?}", rule.clear));
                    }
                    if !rule.refuse.is_empty() {
                        text.push_str(&format!(", refuses {:?}", rule.refuse));
                    }
                    checks.push(text);
                    for special in g.apis.iter().flat_map(|spec| spec.specials.iter()).filter(|special| special.enumeration == enumeration) {
                        owed.push(Owed { what: format!("{enumeration}::{} on {place}", special.value), folder: g.apis[*api].folder, method: place.clone(), test: special.test, not_called: false });
                    }
                    rules.entry(place.clone()).or_default().push(rule);
                }
            }
        }
        let mut treatment = if refused.is_empty() { if checks.is_empty() { Treatment::Passed } else { Treatment::Checked(checks.clone()) } } else { Treatment::Refused(refused.clone()) };
        for pin in &pins {
            let relies: Vec<String> = pin.relies.iter().map(|reliance| format!("{reliance:?}")).collect();
            owed.push(Owed { what: format!("the row of {place} (holds: {})", if relies.is_empty() { "a parameter's kind".to_string() } else { relies.join(NAME_LIST_SEPARATOR) }), folder: g.apis[*api].folder, method: place.clone(), test: pin.test, not_called: matches!(pin.hold, Hold::NotCalled { .. }) });
            match pin.hold {
                Hold::NotCalled { .. } => treatment = Treatment::NotCalled,
                Hold::Answers { .. } => {
                    if !matches!(treatment, Treatment::NotCalled) {
                        treatment = Treatment::Answered;
                    }
                }
                Hold::Clears { param, mask, .. } => {
                    if method.params.iter().all(|p| p.name != param) {
                        classifier.fail(format!("STALE ROW: {place} has no parameter {param}"));
                    }
                    if let Treatment::Passed | Treatment::Checked(_) = treatment {
                        let mut list = if let Treatment::Checked(list) = &treatment { list.clone() } else { Vec::new() };
                        list.push(format!("{param}: clears {mask:#x}"));
                        treatment = Treatment::Checked(list);
                    }
                }
                Hold::Refuses { param, when, .. } => {
                    if method.params.iter().all(|p| p.name != param) {
                        classifier.fail(format!("STALE ROW: {place} has no parameter {param}"));
                    }
                    if let Treatment::Passed | Treatment::Checked(_) = treatment {
                        let mut list = if let Treatment::Checked(list) = &treatment { list.clone() } else { Vec::new() };
                        list.push(format!("{param}: refused when {}", when.replace("{}", param)));
                        treatment = Treatment::Checked(list);
                    }
                }
                Hold::NullOnly { param, .. } => {
                    let kind = kinds.iter().find(|(name, _)| name == param).map(|(_, kind)| kind);
                    if !matches!(kind, Some(Kind::Trusted(_))) {
                        classifier.fail(format!("STALE ROW: {place}'s {param} is not of a trusted kind ({:?}), so its null-only row is not needed", kind.map(Kind::text)));
                    }
                    if let Treatment::Passed | Treatment::Checked(_) = treatment {
                        let mut list = if let Treatment::Checked(list) = &treatment { list.clone() } else { Vec::new() };
                        list.push(format!("{param}: null only"));
                        treatment = Treatment::Checked(list);
                    }
                }
            }
        }
        let why = match &treatment {
            Treatment::Refused(list) | Treatment::Checked(list) => format!(" [{}]", list.join("; ")),
            _ => String::new(),
        };
        let parameters: Vec<String> = kinds.iter().map(|(name, kind)| format!("{name}={}", kind.text())).collect();
        let returns = returned.as_ref().map_or("nothing".to_string(), Kind::text);
        let _ = writeln!(lines, "  METHOD {place} ({owner}): {}{why}; params: {}; returns {returns}", treatment.name(), if parameters.is_empty() { "none".to_string() } else { parameters.join(NAME_LIST_SEPARATOR) });
        treatments.insert(place.clone(), treatment);
    }
    // Every enumeration met is judged, once.
    let mut enumeration_lines = String::new();
    for (name, record_key) in classifier.enumerations.borrow().iter() {
        let judgments: Vec<&crate::api::Judged> = g.apis.iter().flat_map(|api| api.judged.iter()).filter(|judged| judged.enumerations.contains(&name.as_str())).collect();
        let record = &g.read.records[record_key];
        let flags = attribute_named(&record.attributes, "Flags").is_some();
        let specials: Vec<String> = g.apis.iter().flat_map(|api| api.specials.iter()).filter(|special| special.enumeration == name).map(|special| format!("{} {:?} ({})", special.value, special.rule, special.why)).collect();
        match judgments.as_slice() {
            [judged] => {
                let _ = writeln!(enumeration_lines, "  {name} ({} values, {}): {:?}{} -- {}", record.fields.len(), if flags { "flag set" } else { "selector" }, judged.values, if specials.is_empty() { String::new() } else { format!(", {}", specials.join(NAME_LIST_SEPARATOR)) }, judged.why);
            }
            [] => classifier.fail(format!("UNJUDGED ENUMERATION: {name} ({} values, {}): no line of src/api.rs judges its values", record.fields.len(), if flags { "flag set" } else { "selector" })),
            _ => classifier.fail(format!("ENUMERATION JUDGED TWICE: {name}")),
        }
    }
    for name in classifier.unlinked.borrow().iter() {
        let judgments: Vec<&crate::api::Judged> = g.apis.iter().flat_map(|api| api.judged.iter()).filter(|judged| judged.enumerations.contains(&name.as_str())).collect();
        match judgments.as_slice() {
            [judged] if judged.values == Values::Any => {
                let _ = writeln!(enumeration_lines, "  {name} (a number the metadata links to no enumeration): Any -- {}", judged.why);
            }
            [_] => classifier.fail(format!("UNLINKED FLAGS JUDGED BY DECLARED VALUES: {name}: with no enumeration only Any (and a row) can judge it")),
            [] => classifier.fail(format!("UNJUDGED FLAGS: {name}: a number named as flags, a mask or options, which the metadata links to no enumeration; no line of src/api.rs judges its values")),
            _ => classifier.fail(format!("FLAGS JUDGED TWICE: {name}")),
        }
    }
    for judged in g.apis.iter().flat_map(|api| api.judged.iter()) {
        for name in judged.enumerations {
            if let Some((method, _)) = name.split_once(GROUP_OPEN) {
                let known = g.all_methods.iter().any(|(k, methods)| methods.iter().any(|m| names::path(&k.1, &m.name) == method)) || g.read.functions.values().any(|f| f.name == method);
                if !known {
                    classifier.fail(format!("STALE JUDGMENT: {name} names no method of the metadata read"));
                }
                continue;
            }
            if !g.read.records.iter().any(|(k, record)| k.1 == *name && record.kind == RecordKind::Enum) {
                classifier.fail(format!("STALE JUDGMENT: {name} is no enumeration of the metadata read"));
            }
        }
    }
    // Every row names a method or an export of the metadata read (a set's slice may cut it; a misspelt name is stale).
    for pin in g.apis.iter().flat_map(|api| api.pins.iter()) {
        let known = g.all_methods.iter().any(|(k, methods)| methods.iter().any(|m| names::path(&k.1, &m.name) == pin.method)) || g.read.functions.values().any(|f| f.name == pin.method);
        if !known {
            classifier.fail(format!("STALE ROW: {} names no method of the metadata read", pin.method));
        }
    }
    // Every interface and export carried has its effects judged, by its own API.
    let mut effect_lines = String::new();
    let mut judged_interfaces: BTreeMap<&str, usize> = BTreeMap::new();
    for (position, spec) in g.apis.iter().enumerate() {
        for effects in spec.effects {
            for interface in effects.interfaces {
                *judged_interfaces.entry(interface).or_default() += 1;
                let known = g.all_methods.keys().any(|k| k.1 == *interface && g.apis[position].namespaces.contains(&k.0.as_str()))
                    || g.read.functions.values().any(|function| function.name == *interface);
                if !known {
                    classifier.fail(format!("STALE EFFECTS: {} judges {interface}, which is no interface or export of its metadata", spec.folder));
                }
            }
            let _ = writeln!(effect_lines, "  {}: {} -- {}", spec.folder, effects.interfaces.join(NAME_LIST_SEPARATOR), effects.why);
        }
    }
    let mut owners: BTreeSet<&str> = BTreeSet::new();
    for (_, owner, _, _) in &places {
        owners.insert(owner);
    }
    for owner in owners {
        match judged_interfaces.get(owner) {
            Some(1) => {}
            Some(_) => classifier.fail(format!("EFFECTS JUDGED TWICE: {owner}")),
            None => classifier.fail(format!("UNJUDGED EFFECTS: {owner}: no line of src/api.rs judges what its methods can do to a fact the marks rely on")),
        }
    }
    let mut report = String::new();
    let _ = writeln!(report, "KINDS (default deny: every parameter and return of every method the calling glue carries, by its metadata type):");
    for (name, rule) in RULES {
        let _ = writeln!(report, "  RULE {name}: {rule}");
    }
    report.push_str(&lines);
    let mut counted: BTreeMap<&'static str, usize> = BTreeMap::new();
    for treatment in treatments.values() {
        *counted.entry(treatment.name()).or_default() += 1;
    }
    let _ = writeln!(report, "  TREATMENTS of {} methods: {}", treatments.len(), counted.iter().map(|(name, count)| format!("{name} {count}")).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR));
    let _ = writeln!(report, "  PARTS by kind: {}", by_kind.iter().map(|(name, count)| format!("{name} {count}")).collect::<Vec<_>>().join(NAME_LIST_SEPARATOR));
    let _ = writeln!(report, "ENUMERATIONS met, each judged:");
    report.push_str(&enumeration_lines);
    let _ = writeln!(report, "EFFECTS judged, by interface:");
    report.push_str(&effect_lines);
    let failures = classifier.failures.into_inner();
    if failures.is_empty() {
        Ok(Classified { treatments, rules, report, owed })
    } else {
        let mut unique = failures;
        unique.sort();
        unique.dedup();
        Err(format!("{report}\nthe kinds are not all classified and judged ({}):\n  {}", unique.len(), unique.join("\n  ")))
    }
}

/// Returns every Rust test file written under `out`: the harness's and every crate's `tests`.
fn test_sources(out: &Path) -> String {
    let mut text = String::new();
    let mut folders = vec![out.join(CRATES_FOLDER)];
    while let Some(folder) = folders.pop() {
        let Ok(entries) = std::fs::read_dir(&folder) else { continue };
        let mut paths: Vec<_> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if path.is_dir() {
                folders.push(path);
            } else if path.extension().is_some_and(|extension| extension == RUST_EXTENSION) && path.parent().is_some_and(|parent| parent.ends_with(TESTS_FOLDER)) {
                text.push_str(&std::fs::read_to_string(&path).unwrap_or_default());
            }
        }
    }
    text
}

/// Returns whether every function of the API's calling glue named for `method` holds no `unsafe` (no call out), and there is one.
///
/// None when no calling glue was written.
fn never_calls_out(out: &Path, folder: &str, method: &str) -> Option<bool> {
    let path = out.join(CRATES_FOLDER).join(folder).join(IMPLEMENTATIONS_FOLDER).join(DIRECT_FOLDER).join("call.rs");
    let text = std::fs::read_to_string(path).ok()?;
    let name = crate::names::snake_case(method.rsplit(PATH_SEPARATOR).next()?);
    let mut found = false;
    for (at, _) in text.match_indices(&format!("fn {name}(")) {
        let body = &text[at..];
        let body = &body[..body.find("\n    }\n").unwrap_or(body.len())];
        if body.contains("unsafe") {
            return Some(false);
        }
        found = true;
    }
    Some(found)
}

/// Checks that every hostile test the rows and special values owe is in the tests written; returns the report's section.
pub(super) fn check_tests(classified: &Classified, out: &Path, glue_written: bool) -> Result<String, String> {
    let tests = test_sources(out);
    let mut report = String::new();
    let mut failures = Vec::new();
    let mut seen = BTreeSet::new();
    let _ = writeln!(report, "TESTS OWED by the rows and special values of the methods carried:");
    for owed in &classified.owed {
        if !seen.insert((owed.what.clone(), owed.test)) {
            continue;
        }
        let state = if !glue_written {
            "owed where the glue is written".to_string()
        } else if !owed.test.is_empty() && tests.contains(&format!("fn {}(", owed.test)) {
            format!("hostile test {}", owed.test)
        } else if owed.not_called && never_calls_out(out, owed.folder, &owed.method) == Some(true) {
            "checked in the glue written: its calling form holds no call out".to_string()
        } else {
            failures.push(format!("UNTESTED: {} owes the hostile test `{}`, which no test file written holds", owed.what, owed.test));
            "TEST MISSING".to_string()
        };
        let _ = writeln!(report, "  {}: {state}", owed.what);
    }
    if failures.is_empty() {
        Ok(report)
    } else {
        Err(format!("{report}\n{}", failures.join(LINE_BREAK)))
    }
}

/// Returns the literal of `value` in the integer type `integer`, as the glue writes it.
pub(super) fn literal(value: i128, integer: &str) -> String {
    match integer {
        rust_types::I32 => format!("{}_i32", value as i32),
        rust_types::U32 => format!("{:#x}_u32", value as u32),
        rust_types::I16 => format!("{}_i16", value as i16),
        rust_types::U16 => format!("{:#x}_u16", value as u16),
        rust_types::I8 => format!("{}_i8", value as i8),
        rust_types::U8 => format!("{:#x}_u8", value as u8),
        rust_types::I64 => format!("{}_i64", value as i64),
        rust_types::U64 => format!("{:#x}_u64", value as u64),
        other => format!("{value}_{other}"),
    }
}

/// Returns the calling glue's checks of one value rule on the parameter `name` (`.0` of a newtype when `newtype`).
pub(super) fn rule_checks(rule: &ValueRule, name: &str, newtype: bool, fail: &str) -> String {
    let value = if newtype { format!("{name}.0") } else { name.to_string() };
    let integer = rule.integer;
    let mut text = String::new();
    let _ = writeln!(text, "        // {}'s judgment (src/api.rs, checked by src/kinds.rs).", rule.enumeration);
    if !rule.clear.is_empty() {
        let mask = rule.clear.iter().fold(0_i128, |mask, value| mask | value);
        if newtype {
            let _ = writeln!(text, "        let mut {name} = {name};\n        {name}.0 &= !{};", literal(mask, integer));
        } else {
            let _ = writeln!(text, "        let {name} = {name} & !{};", literal(mask, integer));
        }
    }
    for refused in &rule.refuse {
        if rule.flags {
            let _ = writeln!(text, "        if {value} & {} != 0 {{ {fail} }}", literal(*refused, integer));
        } else {
            let _ = writeln!(text, "        if {value} == {} {{ {fail} }}", literal(*refused, integer));
        }
    }
    if let Some(declared) = &rule.declared {
        if rule.flags {
            let mask = declared.iter().fold(0_i128, |mask, value| mask | value);
            let _ = writeln!(text, "        if {value} & !{} != 0 {{ {fail} }}", literal(mask, integer));
        } else {
            // Runs of consecutive values as ranges, as clippy asks.
            let sorted: BTreeSet<i128> = declared.iter().copied().collect();
            // Each run of consecutive values, as its first and last.
            let mut runs: Vec<(i128, i128)> = Vec::new();
            for value in sorted {
                match runs.last_mut() {
                    Some((_, last)) if *last + 1 == value => *last = value,
                    _ => runs.push((value, value)),
                }
            }
            let patterns: Vec<String> = runs
                .into_iter()
                .map(|(first, last)| if first == last { literal(first, integer) } else { format!("{}..={}", literal(first, integer), literal(last, integer)) })
                .collect();
            let _ = writeln!(text, "        if !matches!({value}, {}) {{ {fail} }}", patterns.join(" | "));
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::{Classified, Owed, ValueRule, check_tests, literal, rule_checks};

    #[test]
    fn literals_keep_the_bits() {
        assert_eq!(literal(0x8000_0000, crate::rust_types::I32), "-2147483648_i32");
        assert_eq!(literal(0x1, crate::rust_types::U32), "0x1_u32");
    }

    /// Checks that each integer type's literal: signed in decimal, unsigned in hexadecimal, each cut to its type's width.
    ///
    /// The value 0x1_8000_8080 has a set top bit at 8, 16 and 32 bits and a bit above 32, so each width's cut differs
    /// from every other's: Rust's `as` keeps the low bits, signed types reading the top one as the sign. A value past 64
    /// bits shows the 64-bit cuts.
    #[test]
    fn each_integer_types_literal_is_cut_to_its_width() {
        let cases = [
            (crate::rust_types::I8, "-128_i8"),
            (crate::rust_types::U8, "0x80_u8"),
            (crate::rust_types::I16, "-32640_i16"),
            (crate::rust_types::U16, "0x8080_u16"),
            (crate::rust_types::I32, "-2147450752_i32"),
            (crate::rust_types::U32, "0x80008080_u32"),
            (crate::rust_types::I64, "6442483840_i64"),
            (crate::rust_types::U64, "0x180008080_u64"),
            (crate::rust_types::USIZE, "6442483840_usize"),
        ];
        for (integer, written) in cases {
            assert_eq!(literal(0x1_8000_8080, integer), written, "{integer}");
        }
        // Past 64 bits, the 64-bit types keep the low 64: 2^64 + 0x8000_0000_0000_0001.
        let wide = 0x1_8000_0000_0000_0001;
        assert_eq!((literal(wide, crate::rust_types::I64), literal(wide, crate::rust_types::U64)), ("-9223372036854775807_i64".to_string(), "0x8000000000000001_u64".to_string()));
    }

    /// Checks that a flags rule's masks are the unions of its values.
    ///
    /// It clears the bits of its cleared values, refuses each refused bit, and refuses any bit no declared value holds;
    /// each mask is the union (`|`) of its values, which overlap here.
    #[test]
    fn a_flags_rules_checks_are_the_unions_of_its_values() {
        let rule = ValueRule {
            param: "Flags".to_string(),
            enumeration: "MADE_FLAGS".to_string(),
            integer: crate::rust_types::U32,
            flags: true,
            declared: Some(vec![0x1, 0x3, 0x8]),
            clear: vec![0x1, 0x3],
            refuse: vec![0x4],
        };
        assert_eq!(
            rule_checks(&rule, "flags", true, "return E;"),
            "        // MADE_FLAGS's judgment (src/api.rs, checked by src/kinds.rs).\n        let mut flags = flags;\n        flags.0 &= !0x3_u32;\n        if flags.0 & 0x4_u32 != 0 { return E; }\n        if flags.0 & !0xb_u32 != 0 { return E; }\n"
        );
    }

    /// Checks that an enumeration rule refuses each refused value, and any value not declared.
    ///
    /// The declared values are written as runs of consecutive values as ranges, a value alone as itself, each once.
    #[test]
    fn an_enumeration_rules_declared_values_are_ranges_and_single_values() {
        let rule = ValueRule {
            param: "Mode".to_string(),
            enumeration: "MADE_MODE".to_string(),
            integer: crate::rust_types::I32,
            flags: false,
            declared: Some(vec![3, 1, 2, 7, 2, 9, 10]),
            clear: vec![0x10],
            refuse: vec![5],
        };
        assert_eq!(
            rule_checks(&rule, "mode", false, "return E;"),
            "        // MADE_MODE's judgment (src/api.rs, checked by src/kinds.rs).\n        let mode = mode & !16_i32;\n        if mode == 5_i32 { return E; }\n        if !matches!(mode, 1_i32..=3_i32 | 7_i32 | 9_i32..=10_i32) { return E; }\n"
        );
    }

    fn owed(what: &str, folder: &'static str, method: &str, test: &'static str, not_called: bool) -> Owed {
        Owed { what: what.to_string(), folder, method: method.to_string(), test, not_called }
    }

    /// Checks that a test owed is found in a tests folder, or shown by a calling form with no call out.
    ///
    /// The test is a function of a Rust file in a `tests` folder; a never-called row is shown instead by a calling form
    /// with no `unsafe`, and only where one is written. Each owed test is reported once. An owed test with no name is never found.
    #[test]
    fn an_owed_test_is_found_in_a_tests_folder_or_shown_by_a_calling_form_with_no_call_out() {
        let out = std::env::temp_dir().join(format!("gac-owed-{}-{:?}", std::process::id(), std::thread::current().id()));
        let crates = out.join(crate::tree::CRATES_FOLDER);
        for folder in ["made/tests", "made/src", "api/implementation/direct"] {
            std::fs::create_dir_all(crates.join(folder)).expect("a made-up tree");
        }
        let files = [
            ("made/tests/hostile.rs", "fn a_test() {}\n// An unnamed test is never found, even beside the text `fn (`.\n"),
            ("made/src/lib.rs", "fn b_test() {}\n"),
            ("made/tests/notes.txt", "fn c_test() {}\n"),
            ("api/implementation/direct/call.rs", "    fn get_quiet(&self) -> u32 {\n        0\n    }\n    fn get_loud(&self) -> u32 {\n        unsafe { f() }\n    }\n"),
        ];
        for (file, text) in files {
            std::fs::write(crates.join(file), text).expect("written");
        }
        let classified = Classified {
            treatments: BTreeMap::new(),
            rules: BTreeMap::new(),
            report: String::new(),
            owed: vec![
                owed("A::Tested", "api", "A::GetLoud", "a_test", false),
                owed("A::Tested", "api", "A::GetLoud", "a_test", false),
                owed("A::InSource", "api", "A::GetLoud", "b_test", false),
                owed("A::InText", "api", "A::GetLoud", "c_test", false),
                owed("A::Quiet", "api", "A::GetQuiet", "q_test", true),
                owed("A::Loud", "api", "A::GetLoud", "l_test", true),
                owed("A::Unwritten", "api", "A::GetNone", "n_test", true),
                owed("A::NoGlue", "none", "A::GetQuiet", "g_test", true),
                owed("A::Unnamed", "api", "A::GetQuiet", "", false),
            ],
        };
        let checked = check_tests(&classified, &out, true);
        let unwritten = check_tests(&classified, &out, false);
        // One owed test missing beside one found fails alone.
        let one = Classified { treatments: BTreeMap::new(), rules: BTreeMap::new(), report: String::new(), owed: vec![owed("A::Tested", "api", "A::GetLoud", "a_test", false), owed("A::InSource", "api", "A::GetLoud", "b_test", false)] };
        let one_missing = check_tests(&one, &out, true);
        let _ = std::fs::remove_dir_all(&out);
        let missing = |what: &str, test: &str| format!("UNTESTED: {what} owes the hostile test `{test}`, which no test file written holds");
        assert_eq!(
            one_missing,
            Err(format!("TESTS OWED by the rows and special values of the methods carried:\n  A::Tested: hostile test a_test\n  A::InSource: TEST MISSING\n\n{}", missing("A::InSource", "b_test")))
        );
        let report = "TESTS OWED by the rows and special values of the methods carried:\n  A::Tested: hostile test a_test\n  A::InSource: TEST MISSING\n  A::InText: TEST MISSING\n  A::Quiet: checked in the glue written: its calling form holds no call out\n  A::Loud: TEST MISSING\n  A::Unwritten: TEST MISSING\n  A::NoGlue: TEST MISSING\n  A::Unnamed: TEST MISSING\n";
        let failures = [missing("A::InSource", "b_test"), missing("A::InText", "c_test"), missing("A::Loud", "l_test"), missing("A::Unwritten", "n_test"), missing("A::NoGlue", "g_test"), missing("A::Unnamed", "")];
        assert_eq!(checked, Err(format!("{report}\n{}", failures.join("\n"))));
        let owed_later = ["A::Tested", "A::InSource", "A::InText", "A::Quiet", "A::Loud", "A::Unwritten", "A::NoGlue", "A::Unnamed"].map(|what| format!("  {what}: owed where the glue is written\n"));
        assert_eq!(unwritten, Ok(format!("TESTS OWED by the rows and special values of the methods carried:\n{}", owed_later.concat())));
    }
}

#[cfg(test)]
mod failure_tests {
    use std::cell::RefCell;
    use std::collections::{BTreeMap, BTreeSet};

    use super::{Classifier, Generator};

    /// Checks that an enumeration a parameter names that the metadata read holds not fails the classification, naming its place.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_enumeration_not_read_fails_the_classification() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let g = Generator::over(super::super::read_of(&index, &[]), &[]).expect("a generator of no API");
        let classifier = Classifier { g: &g, structures: RefCell::new(BTreeMap::new()), enumerations: RefCell::new(BTreeMap::new()), unlinked: RefCell::new(BTreeSet::new()), failures: RefCell::new(Vec::new()) };
        let _ = classifier.enumeration("MADE_UP_FLAGS", "A::Set(flags)");
        assert_eq!(classifier.failures.into_inner(), vec!["NO KIND: A::Set(flags): the enumeration MADE_UP_FLAGS is not in the metadata read".to_string()]);
    }

    /// Checks that the kinds of pointer-width integers and of unsized pointers.
    ///
    /// A pointer-width integer is a number where the system hands it back, and trusted where it is passed in (the system
    /// may take it as an address), in an array too; a pointer of either constness with no size is trusted.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn pointer_width_integers_and_unsized_pointers_take_their_kinds() {
        use windows_metadata::Type;

        use super::Kind;
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let g = Generator::over(super::super::read_of(&index, &[]), &[]).expect("a generator of no API");
        let classifier = Classifier { g: &g, structures: RefCell::new(BTreeMap::new()), enumerations: RefCell::new(BTreeMap::new()), unlinked: RefCell::new(BTreeSet::new()), failures: RefCell::new(Vec::new()) };
        let width = Kind::Trusted("an integer of pointer width, which the system may take as an address".to_string());
        let unsized_pointer = Kind::Trusted("a raw pointer with no size, which the system reads or writes as it likes".to_string());
        let cases = [
            (Type::USize, true, Kind::Number),
            (Type::ISize, true, Kind::Number),
            (Type::USize, false, width.clone()),
            (Type::ISize, false, width.clone()),
            (Type::ArrayFixed(Box::new(Type::USize), 2), false, width),
            (Type::PtrConst(Box::new(Type::Void), 1), false, unsized_pointer.clone()),
            (Type::PtrMut(Box::new(Type::Void), 1), true, unsized_pointer),
        ];
        for (ty, out, kind) in cases {
            assert_eq!(classifier.of_value(&ty, &[], out, None, "A::Get"), kind, "{ty:?} out {out}");
        }
        assert_eq!(classifier.failures.into_inner(), Vec::<String>::new());
    }

    /// A made-up COM judging three enumerations.
    ///
    /// One is judged by any value, one by any value with a special value, one by its declared values.
    const JUDGING: crate::api::Api = crate::api::Api {
        judged: &[
            crate::api::Judged { enumerations: &["MADE_ANY", "MADE_SPECIAL"], values: crate::api::Values::Any, why: "made up" },
            crate::api::Judged { enumerations: &["MADE_DECLARED"], values: crate::api::Values::Declared, why: "made up" },
        ],
        specials: &[crate::api::SpecialValue { enumeration: "MADE_SPECIAL", value: "MADE_X", rule: crate::api::Special::Clear, why: "made up", test: "made_up" }],
        ..crate::api::COMPONENT_OBJECT_MODEL
    };

    /// Checks that a structure's refusals are its fields', each named by its label and field.
    ///
    /// A trusted part is refused always; an enumeration only in memory passed in (not a structure whose label says
    /// `out`), and only one judged by declared or special values. A structure already seen adds nothing.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_structures_refusals_are_its_fields_and_its_enumerations_only_passed_in() {
        use super::Kind;
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis: [&crate::api::Api; 1] = [&JUDGING];
        let g = Generator::over(super::super::read_of(&index, &apis), &apis).expect("a generator of the made-up API");
        let fields: Vec<(String, Kind)> = [("any", "MADE_ANY"), ("special", "MADE_SPECIAL"), ("declared", "MADE_DECLARED"), ("unjudged", "MADE_NONE")]
            .into_iter()
            .map(|(field, enumeration)| (field.to_string(), Kind::Flags(enumeration.to_string())))
            .chain([("trusted".to_string(), Kind::Trusted("t".to_string())), ("again".to_string(), Kind::Structure("S".to_string()))])
            .collect();
        let labels = ["S", "S out", "S out x"];
        let structures = labels.iter().map(|label| (label.to_string(), fields.clone())).collect();
        let classifier = Classifier { g: &g, structures: RefCell::new(structures), enumerations: RefCell::new(BTreeMap::new()), unlinked: RefCell::new(BTreeSet::new()), failures: RefCell::new(Vec::new()) };
        let refused = |label: &str, in_memory: bool, seen: &[&str]| {
            let mut found = Vec::new();
            classifier.refusals(&Kind::Structure(label.to_string()), in_memory, &mut seen.iter().map(|label| (*label).to_string()).collect(), &mut found);
            found
        };
        let checked = |name: &str| format!("the enumeration {name} in memory passed in, judged by declared or special values, which the glue checks only on a parameter by value");
        assert_eq!(
            refused("S", true, &[]),
            vec![format!("S.special: {}", checked("MADE_SPECIAL")), format!("S.declared: {}", checked("MADE_DECLARED")), format!("S.unjudged: {}", checked("MADE_NONE")), "S.trusted: t".to_string()]
        );
        assert_eq!(refused("S", false, &[]), vec!["S.trusted: t".to_string()]);
        assert_eq!(refused("S out", true, &["S"]), vec!["S out.trusted: t".to_string()]);
        assert_eq!(refused("S out x", true, &["S"]), vec!["S out x.trusted: t".to_string()]);
        assert_eq!(refused("S", true, &["S"]), Vec::<String>::new());
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn memory_lent_until_later_is_refused_unless_a_line_holds_it() {
        use super::Kind;
        let g = direct3d_11();
        let classifier = classifier(&g);
        let refused = |kind: &Kind| {
            let mut found = Vec::new();
            classifier.refusals(kind, false, &mut BTreeSet::new(), &mut found);
            found
        };
        let until = |line: bool| Kind::LentUntil { what: "until Unmap".to_string(), line };
        let lent = |what: Kind, out: bool| Kind::Lends { what: Box::new(what), out };
        assert_eq!(refused(&until(false)), ["until Unmap"]);
        assert_eq!(refused(&lent(until(false), true)), ["until Unmap"]);
        assert_eq!(refused(&lent(Kind::Trusted("t".to_string()), false)), ["t"]);
        assert!(refused(&until(true)).is_empty() && refused(&lent(Kind::Number, false)).is_empty());
    }

    /// A made-up d3dcommon with stale judgments and effects.
    ///
    /// Its judgments name a type and a method the metadata does not hold, beside a real enumeration and a real export of
    /// COM; its effects judge a blob twice, an interface that does not exist, and IUnknown, which is COM's; its rows name
    /// a real method of the blob, one the metadata does not hold, and a real export of COM.
    const STALE: crate::api::Api = crate::api::Api {
        judged: &[
            crate::api::Judged { enumerations: &["D3D_DRIVER_TYPE", "NOT_AN_ENUMERATION"], values: crate::api::Values::Any, why: "made up" },
            crate::api::Judged { enumerations: &["ID3DBlob::Nothing(x)", "CoCreateInstance(dwClsContext)"], values: crate::api::Values::Any, why: "made up" },
        ],
        effects: &[
            crate::api::Effects { interfaces: &["ID3DBlob", "ID3DDestructionNotifier"], why: "made up" },
            crate::api::Effects { interfaces: &["ID3DBlob", "ID3DNothing", "IUnknown"], why: "made up" },
        ],
        pins: &[
            crate::api::Pin { method: "ID3DBlob::GetBufferSize", relies: &[], hold: crate::api::Hold::NotCalled { why: "made up" }, test: "made_up" },
            crate::api::Pin { method: "ID3DBlob::Nothing", relies: &[], hold: crate::api::Hold::NotCalled { why: "made up" }, test: "made_up" },
            crate::api::Pin { method: "CoCreateInstance", relies: &[], hold: crate::api::Hold::NotCalled { why: "made up" }, test: "made_up" },
        ],
        ..crate::api::DIRECT3D_COMMON
    };

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn stale_judgments_and_effects_fail_the_classification() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis: [&crate::api::Api; 2] = [&crate::api::COMPONENT_OBJECT_MODEL, &STALE];
        let g = Generator::over(super::super::read_of(&index, &apis), &apis).expect("a generator of the set");
        let answer = super::classify(&g).err().and_then(|failed| failed.split_once("\nthe kinds are not all classified and judged ").map(|(_, list)| list.to_string()));
        let failures = [
            "EFFECTS JUDGED TWICE: ID3DBlob",
            "STALE EFFECTS: direct3d-common judges ID3DNothing, which is no interface or export of its metadata",
            "STALE EFFECTS: direct3d-common judges IUnknown, which is no interface or export of its metadata",
            "STALE JUDGMENT: ID3DBlob::Nothing(x) names no method of the metadata read",
            "STALE JUDGMENT: NOT_AN_ENUMERATION is no enumeration of the metadata read",
            "STALE ROW: ID3DBlob::Nothing names no method of the metadata read",
        ];
        assert_eq!(answer, Some(format!("({}):\n  {}", failures.len(), failures.join("\n  "))));
    }

    /// Returns the `direct3d-11` set's generator over the pinned metadata.
    fn direct3d_11() -> Generator<'static> {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis = crate::api::by_name("direct3d-11").expect("the set");
        Generator::over(super::super::read_of(&index, apis), apis).expect("a generator of the set")
    }

    fn classifier<'g, 'a>(g: &'g Generator<'a>) -> Classifier<'g, 'a> {
        Classifier { g, structures: RefCell::new(BTreeMap::new()), enumerations: RefCell::new(BTreeMap::new()), unlinked: RefCell::new(BTreeSet::new()), failures: RefCell::new(Vec::new()) }
    }

    /// Returns the metadata type of `record`'s field `field`.
    fn field_type(g: &Generator<'_>, record: &str, field: &str) -> windows_metadata::Type {
        let record = g.read.records.values().find(|r| r.name == record).expect("the record");
        record.fields.iter().find(|f| f.name == field).expect("the field").ty.clone()
    }

    /// Checks that an interface of the set is an object only where a kind of the set is it; else the system would call its code.
    ///
    /// Made up from the `direct3d-11` set: every kind's interfaces cleared, so that no kind is an ID3D11Device.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_interface_of_no_kind_is_trusted() {
        use super::Kind;
        let mut g = direct3d_11();
        let get_device = g.read.interfaces.values().find(|i| i.name == "ID3D11DeviceChild").and_then(|i| i.methods.iter().find(|m| m.name == "GetDevice")).expect("GetDevice");
        let device = super::pointee(&get_device.params[0].ty).expect("a pointer").0.clone();
        assert_eq!(classifier(&g).of_value(&device, &[], false, None, "A::M(p)"), Kind::Object("ID3D11Device".to_string()));
        for kind in &mut g.kinds {
            kind.ancestors.clear();
        }
        assert_eq!(
            classifier(&g).of_value(&device, &[], false, None, "A::M(p)"),
            Kind::Trusted("a COM object of no kind of the set (ID3D11Device), whose code the system would call".to_string())
        );
    }

    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointers_memory_is_written_where_out_or_neither_const_nor_in_a_structure() {
        use windows_metadata::Type;

        use super::{Kind, Override};
        let g = direct3d_11();
        let classifier = classifier(&g);
        // A pointer's parts: what it points at, its depth, and whether it is const.
        let constant = (&Type::U32, 1, true);
        let mutable = (&Type::U32, 1, false);
        let cases = [(constant, false, false, false), (constant, true, false, true), (mutable, false, false, true), (mutable, false, true, false), (constant, false, true, false)];
        for (pointer, out, in_field, written) in cases {
            assert_eq!(classifier.of_pointer(pointer, &[], out, None, "A::M(p)", &Override::None, in_field), Kind::Lends { what: Box::new(Kind::Number), out: written }, "{pointer:?} out {out} in a field {in_field}");
        }
    }

    /// Checks that a pointer to an object is the object handed out, and one of a stated length memory lent that holds objects.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointer_to_an_object_is_one_object_unless_a_length_says_a_list() {
        use super::{Kind, Override};
        let g = direct3d_11();
        let classifier = classifier(&g);
        let object = renamed(&field_type(&g, "D3D11_INPUT_ELEMENT_DESC", "SemanticName"), "Windows.Win32.Graphics.Direct3D11", "ID3D11Buffer");
        let counted = [crate::metadata::Attribute { name: crate::metadata::ARRAY.to_string(), arguments: Vec::new() }];
        let of = |attributes: &[crate::metadata::Attribute]| classifier.of_pointer((&object, 1, false), attributes, true, None, "A::M(p)", &Override::None, false);
        let one = Kind::Object("ID3D11Buffer".to_string());
        assert_eq!(of(&[]), one);
        assert_eq!(of(&counted), Kind::Lends { what: Box::new(one), out: true });
    }

    /// Checks that a pointer to a text pointer is trusted passed in, and memory lent until a later call where the system writes it.
    ///
    /// Passed in, the system follows the inner pointer.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointer_to_a_text_pointer_is_trusted_or_lent_until_later() {
        use super::{Kind, Override};
        let g = direct3d_11();
        let classifier = classifier(&g);
        let text = field_type(&g, "D3D11_INPUT_ELEMENT_DESC", "SemanticName");
        assert_eq!(classifier.of_pointer((&text, 1, true), &[], false, None, "A::M(p)", &Override::None, false), Kind::Trusted("a pointer to a text pointer, which the system follows".to_string()));
        assert_eq!(
            classifier.of_pointer((&text, 1, true), &[], true, None, "A::M(p)", &Override::None, false),
            Kind::LentUntil { what: "a text pointer the system writes, valid until a later call the metadata does not name".to_string(), line: false }
        );
    }

    /// Checks that an exception line's field takes the line's kind, and only that field: every other field keeps its own.
    ///
    /// Made up from the `direct3d-11` set's lines: D3D11_SUBRESOURCE_DATA's pSysMem (initial bytes) and
    /// D3D11_MAPPED_SUBRESOURCE's pData (lent until Unmap); their pitches are UINTs.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn only_an_exception_lines_field_takes_the_lines_kind() {
        use super::{Kind, Override};
        let g = direct3d_11();
        let classifier = classifier(&g);
        let record = |name: &str| g.read.records.values().find(|r| r.name == name).expect("the record");
        let data = classifier.structure(record("D3D11_SUBRESOURCE_DATA"), "D3D11_SUBRESOURCE_DATA", false, &Override::InitialBytes("pSysMem".to_string()), "A::M(p)");
        let mapped = classifier.structure(record("D3D11_MAPPED_SUBRESOURCE"), "D3D11_MAPPED_SUBRESOURCE", true, &Override::Lent("pData".to_string(), "Unmap".to_string()), "A::M(p)");
        let data_label = "D3D11_SUBRESOURCE_DATA (its pSysMem: read-only bytes by its exception line)";
        let mapped_label = "D3D11_MAPPED_SUBRESOURCE out (its pData: lent until Unmap by its exception line)";
        assert_eq!((data, mapped), (Kind::Structure(data_label.to_string()), Kind::Structure(mapped_label.to_string())));
        let structures = classifier.structures.borrow();
        let fields = |label: &str, first: (&str, Kind), pitches: [&str; 2]| {
            assert_eq!(structures[label], vec![(first.0.to_string(), first.1), (pitches[0].to_string(), Kind::Number), (pitches[1].to_string(), Kind::Number)], "{label}");
        };
        fields(data_label, ("pSysMem", Kind::Lends { what: Box::new(Kind::Number), out: false }), ["SysMemPitch", "SysMemSlicePitch"]);
        fields(mapped_label, ("pData", Kind::LentUntil { what: "memory the system lends until Unmap".to_string(), line: true }), ["RowPitch", "DepthPitch"]);
    }

    /// Checks that a field of pointer width is a number only where src/api.rs `UINT64_JUDGED` judges it one; any other is trusted.
    ///
    /// The system may take a trusted one as an address.
    ///
    /// Made up: D3D12_RANGE's judged Begin beside an unjudged field, D3D12_CPU_DESCRIPTOR_HANDLE's ptr (judged a descriptor
    /// address, not a number), and a structure of no line with a field named Begin.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointer_width_field_is_a_number_only_where_judged_one() {
        use windows_metadata::Type;

        use super::{Kind, Override};
        use crate::metadata::{Field, Record, RecordKind};
        let g = direct3d_11();
        let classifier = classifier(&g);
        let made = |name: &str, fields: &[&str]| Record {
            namespace: "Made".to_string(),
            name: name.to_string(),
            kind: RecordKind::Struct,
            fields: fields.iter().map(|field| Field { name: (*field).to_string(), ty: Type::USize, constant: None, attributes: Vec::new() }).collect(),
            nested: Vec::new(),
            attributes: Vec::new(),
            underlying: None,
            packing: None,
        };
        let width = Kind::Trusted("an integer of pointer width, which the system may take as an address".to_string());
        let cases = [
            (made("D3D12_RANGE", &["Begin", "Extra"]), vec![Kind::Number, width.clone()]),
            (made("D3D12_CPU_DESCRIPTOR_HANDLE", &["ptr"]), vec![width.clone()]),
            (made("MADE_RANGE", &["Begin"]), vec![width]),
        ];
        for (record, kinds) in cases {
            let _ = classifier.structure(&record, &record.name, false, &Override::None, "A::M(p)");
            let found: Vec<Kind> = classifier.structures.borrow()[&record.name].iter().map(|(_, kind)| kind.clone()).collect();
            assert_eq!(found, kinds, "{}", record.name);
        }
    }

    /// Checks that a parameter both in and out is not out: what it points at is classified as memory passed in.
    ///
    /// Made up: a `SIZE_T*` the caller passes in and the system writes, which may hold an address the system acts on.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_parameter_in_and_out_is_classified_as_passed_in() {
        use windows_metadata::Type;

        use super::Kind;
        use crate::metadata::{Method, Param};
        let g = direct3d_11();
        let param = Param { name: "p".to_string(), ty: Type::PtrMut(Box::new(Type::USize), 1), is_in: true, is_out: true, is_optional: false, attributes: Vec::new() };
        let method = Method { name: "M".to_string(), return_type: Type::Void, params: vec![param], library: None, attributes: Vec::new() };
        let width = Kind::Trusted("an integer of pointer width, which the system may take as an address".to_string());
        assert_eq!(classifier(&g).parameter("A::M", &method, 0, &BTreeSet::new()), Kind::Lends { what: Box::new(width), out: true });
    }

    /// Returns `template`, a named type, renamed `namespace`.`name`.
    fn renamed(template: &windows_metadata::Type, namespace: &str, name: &str) -> windows_metadata::Type {
        let mut ty = template.clone();
        if let windows_metadata::Type::Name(type_name) = &mut ty {
            type_name.namespace = namespace.to_string();
            type_name.name = name.to_string();
        }
        ty
    }

    /// Checks that what a pointer points at is classified with the pointer's own facts and place.
    ///
    /// Its size attribute, whether the system writes it, the structure whose nested type it names, and the place a
    /// failure names; as a value, in a structure's field, and as a parameter.
    ///
    /// Made up: a structure `S` with a nested `INNER`, pointers to bytes of a stated size, to `INNER` and to an array of
    /// `void` (no kind), a `void` field, and parameters of those types.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_pointers_facts_and_place_reach_what_it_points_at() {
        use windows_metadata::Type;

        use super::{Kind, Override};
        use crate::metadata::{Attribute, Field, Method, Param, Record, RecordKind};
        let g = direct3d_11();
        let classifier = classifier(&g);
        let text = field_type(&g, "D3D11_INPUT_ELEMENT_DESC", "SemanticName");
        let sized = vec![Attribute { name: crate::metadata::MEMORY_SIZE.to_string(), arguments: Vec::new() }];
        let bytes = Type::PtrConst(Box::new(Type::Void), 1);
        let to_inner = Type::PtrConst(Box::new(renamed(&text, "", "INNER")), 1);
        let to_no_kind = Type::PtrConst(Box::new(Type::ArrayFixed(Box::new(Type::Void), 2)), 1);
        let record = |name: &str, fields: Vec<(&str, Type, Vec<Attribute>)>, nested: Vec<Record>| Record {
            namespace: "Made".to_string(),
            name: name.to_string(),
            kind: RecordKind::Struct,
            fields: fields.into_iter().map(|(field, ty, attributes)| Field { name: field.to_string(), ty, constant: None, attributes }).collect(),
            nested,
            attributes: Vec::new(),
            underlying: None,
            packing: None,
        };
        let inner = record("INNER", vec![("a", Type::U32, Vec::new())], Vec::new());
        let s = record("S", vec![("sized", bytes.clone(), sized.clone()), ("inner", to_inner.clone(), Vec::new()), ("bad", to_no_kind.clone(), Vec::new()), (crate::cheader::ROW_NOTHING, Type::Void, Vec::new())], vec![inner]);
        let number = |out: bool| Kind::Lends { what: Box::new(Kind::Number), out };
        let no_kind = Kind::Trusted("a type of no kind".to_string());
        let inner_kind = Kind::Lends { what: Box::new(Kind::Structure("S.INNER".to_string())), out: false };
        // As a value.
        assert_eq!(classifier.of_value(&bytes, &sized, false, None, "A::V(p)"), number(false));
        assert_eq!(classifier.of_value(&Type::PtrConst(Box::new(Type::U32), 1), &[], true, None, "A::V(p)"), number(true));
        assert_eq!(classifier.of_value(&to_inner, &[], false, Some((&s, "S")), "A::V(p)"), inner_kind.clone());
        assert_eq!(classifier.of_value(&to_no_kind, &[], false, None, "A::V(p)"), Kind::Lends { what: Box::new(no_kind.clone()), out: false });
        // In a structure's fields.
        let _ = classifier.structure(&s, "S", false, &Override::None, "A::F(p)");
        let found: Vec<Kind> = classifier.structures.borrow().get("S").map(|fields| fields.iter().map(|(_, kind)| kind.clone()).collect()).unwrap_or_default();
        assert_eq!(found, vec![number(false), inner_kind, Kind::Lends { what: Box::new(no_kind.clone()), out: false }, no_kind.clone()]);
        // As parameters, of no line and of Direct3D 11's initial data line.
        let param = |name: &str, ty: &Type, attributes: &[Attribute]| Param { name: name.to_string(), ty: ty.clone(), is_in: true, is_out: false, is_optional: false, attributes: attributes.to_vec() };
        let method = |name: &str, params: Vec<Param>| Method { name: name.to_string(), return_type: Type::Void, params, library: None, attributes: Vec::new() };
        let plain = method("M", vec![param("p0", &to_no_kind, &[]), param("p1", &Type::Void, &[])]);
        assert_eq!(classifier.parameter("A::M", &plain, 0, &BTreeSet::new()), Kind::Lends { what: Box::new(no_kind.clone()), out: false });
        assert_eq!(classifier.parameter("A::M", &plain, 1, &BTreeSet::new()), no_kind);
        let sized_data = method("CreateBuffer", vec![param("pInitialData", &bytes, &sized)]);
        assert_eq!(classifier.parameter("ID3D11Device::CreateBuffer", &sized_data, 0, &BTreeSet::new()), number(false));
        let bad_data = method("CreateBuffer", vec![param("pInitialData", &to_no_kind, &[])]);
        let _ = classifier.parameter("ID3D11Device::CreateBuffer", &bad_data, 0, &BTreeSet::new());
        let failed = |place: &str| format!("NO KIND: {place}: the type Void fits no kind");
        assert_eq!(classifier.failures.into_inner(), vec![failed("A::V(p)"), failed("A::F(p)/S.bad"), failed("A::F(p)/S.nothing"), failed("A::M(p0)"), failed("A::M(p1)"), failed("ID3D11Device::CreateBuffer(pInitialData)")]);
    }

    /// Checks that the lent structure of a Lent line is classified at the parameter's place, its field by the line.
    ///
    /// A parameter pointing at another structure, or at one of the line's name the metadata read does not hold, is
    /// classified as any other.
    ///
    /// Made up: Direct3D 11's D3D11_MAPPED_SUBRESOURCE with one more field, of no kind; Map's parameter pointing at
    /// D3D11_BOX, and at a `Made.D3D11_MAPPED_SUBRESOURCE`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_lent_structures_fields_are_classified_at_the_parameters_place() {
        use windows_metadata::Type;

        use super::Kind;
        use crate::metadata::{Field, Method, Param};
        let mut g = direct3d_11();
        let mapped = g.read.records.values_mut().find(|r| r.name == "D3D11_MAPPED_SUBRESOURCE").expect("the record");
        mapped.fields.push(Field { name: "Extra".to_string(), ty: Type::Void, constant: None, attributes: Vec::new() });
        let namespace = mapped.namespace.clone();
        let mapped_type = renamed(&field_type(&g, "D3D11_INPUT_ELEMENT_DESC", "SemanticName"), &namespace, "D3D11_MAPPED_SUBRESOURCE");
        let classifier = classifier(&g);
        let map = |pointed: Type| {
            let param = Param { name: "pMappedResource".to_string(), ty: Type::PtrMut(Box::new(pointed), 1), is_in: false, is_out: true, is_optional: false, attributes: Vec::new() };
            let method = Method { name: "Map".to_string(), return_type: Type::Void, params: vec![param], library: None, attributes: Vec::new() };
            classifier.parameter("ID3D11DeviceContext::Map", &method, 0, &BTreeSet::new())
        };
        let lends = |what: Kind| Kind::Lends { what: Box::new(what), out: true };
        let label = "D3D11_MAPPED_SUBRESOURCE out (its pData: lent until ID3D11DeviceContext::Unmap by its exception line)".to_string();
        assert_eq!(map(mapped_type.clone()), lends(Kind::Structure(label)));
        assert_eq!(map(renamed(&mapped_type, &namespace, "D3D11_BOX")), lends(Kind::Structure("D3D11_BOX out".to_string())));
        assert_eq!(map(renamed(&mapped_type, "Made", "D3D11_MAPPED_SUBRESOURCE")), lends(Kind::Trusted("a type not read (D3D11_MAPPED_SUBRESOURCE)".to_string())));
        let place = "ID3D11DeviceContext::Map(pMappedResource)";
        assert_eq!(
            classifier.failures.into_inner(),
            vec![format!("NO KIND: {place}/D3D11_MAPPED_SUBRESOURCE.Extra: the type Void fits no kind"), format!("NO KIND: {place}: the type Made.D3D11_MAPPED_SUBRESOURCE is not in the metadata read")]
        );
    }

    /// Checks that an initial data line on a parameter that is no pointer fails the classification, naming its place.
    ///
    /// Made up: Direct3D 11's CreateBuffer taking its `pInitialData` as a number.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_initial_data_line_on_no_pointer_fails_the_classification() {
        use windows_metadata::Type;

        use super::Kind;
        use crate::metadata::{Method, Param};
        let g = direct3d_11();
        let classifier = classifier(&g);
        let param = Param { name: "pInitialData".to_string(), ty: Type::U32, is_in: true, is_out: false, is_optional: false, attributes: Vec::new() };
        let method = Method { name: "CreateBuffer".to_string(), return_type: Type::Void, params: vec![param], library: None, attributes: Vec::new() };
        assert_eq!(classifier.parameter("ID3D11Device::CreateBuffer", &method, 0, &BTreeSet::new()), Kind::Trusted("an initial data line's parameter that is no pointer".to_string()));
        assert_eq!(classifier.failures.into_inner(), vec!["NO KIND: ID3D11Device::CreateBuffer(pInitialData): its initial data line names no pointer".to_string()]);
    }

    /// A made-up COM reading Direct3D 11's records, judging D3D11_MAP_FLAG by any value with one special value: cleared.
    const CLEARING: crate::api::Api = crate::api::Api {
        referenced_namespaces: &["Windows.Win32.Graphics.Direct3D11"],
        judged: &[crate::api::Judged { enumerations: &["D3D11_MAP_FLAG"], values: crate::api::Values::Any, why: "made up" }],
        specials: &[crate::api::SpecialValue { enumeration: "D3D11_MAP_FLAG", value: "D3D11_MAP_FLAG_DO_NOT_WAIT", rule: crate::api::Special::Clear, why: "made up", test: "made_up" }],
        ..crate::api::COMPONENT_OBJECT_MODEL
    };

    /// The same, the special value refused.
    const REFUSING: crate::api::Api = crate::api::Api {
        specials: &[crate::api::SpecialValue { enumeration: "D3D11_MAP_FLAG", value: "D3D11_MAP_FLAG_DO_NOT_WAIT", rule: crate::api::Special::Refuse, why: "made up", test: "made_up" }],
        ..CLEARING
    };

    /// Checks that an enumeration judged by any value has a value rule where it has one special value, cleared or refused.
    ///
    /// D3D11_MAP_FLAG_DO_NOT_WAIT is 0x100000 (d3d11.h).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn one_special_value_makes_a_value_rule() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        for (api, cleared, refused) in [(&CLEARING, vec![0x10_0000], vec![]), (&REFUSING, vec![], vec![0x10_0000])] {
            let apis: [&crate::api::Api; 1] = [api];
            let g = Generator::over(super::super::read_of(&index, &apis), &apis).expect("a generator of the made-up API");
            let classifier = classifier(&g);
            let _ = classifier.enumeration("D3D11_MAP_FLAG", "A::M(f)");
            let rule = classifier.value_rule("f", crate::rust_types::U32, "D3D11_MAP_FLAG").map(|rule| (rule.declared, rule.clear, rule.refuse));
            assert_eq!(rule, Some((None, cleared, refused)));
        }
    }

    /// Returns the failures the classification of COM, d3dcommon and a DXGI changed by `change` reports.
    fn dxgi_failures(change: impl FnOnce(crate::api::Api) -> crate::api::Api) -> Vec<String> {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let dxgi: &'static crate::api::Api = Box::leak(Box::new(change(crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE)));
        let apis: [&crate::api::Api; 3] = [&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECT3D_COMMON, dxgi];
        let g = Generator::over(super::super::read_of(&index, &apis), &apis).expect("a generator of the set");
        match super::classify(&g) {
            Ok(_) => Vec::new(),
            Err(failed) => failed.split_once("\nthe kinds are not all classified and judged ").map(|(_, list)| list.lines().skip(1).map(|line| line.trim().to_string()).collect()).unwrap_or_default(),
        }
    }

    /// DXGI's judgments, the one named `name` given `values`, or dropped where none.
    fn judged_but(name: &str, values: Option<crate::api::Values>) -> &'static [crate::api::Judged] {
        let judged: Vec<crate::api::Judged> = crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE
            .judged
            .iter()
            .filter_map(|judged| if judged.enumerations == [name] { values.map(|values| crate::api::Judged { values, ..*judged }) } else { Some(*judged) })
            .collect();
        Box::leak(judged.into_boxed_slice())
    }

    /// Checks that an enumeration a parameter carried passes that no line of src/api.rs judges fails the classification, named.
    ///
    /// Made up: DXGI without its judgment of DXGI_MWA_FLAGS, IDXGIFactory::MakeWindowAssociation's flags, a flag set of
    /// four values (dxgi.h: NO_WINDOW_CHANGES, NO_ALT_ENTER, NO_PRINT_SCREEN, VALID).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn an_unjudged_enumeration_fails_the_classification() {
        let failures = dxgi_failures(|dxgi| crate::api::Api { judged: judged_but("DXGI_MWA_FLAGS", None), ..dxgi });
        assert_eq!(failures, vec!["UNJUDGED ENUMERATION: DXGI_MWA_FLAGS (4 values, flag set): no line of src/api.rs judges its values".to_string()]);
    }

    /// Checks that a number named as flags that the metadata links to no enumeration is judged only by any value.
    ///
    /// Unjudged, or judged by its declared values (it has none), it fails the classification, named.
    ///
    /// Made up: DXGI with IDXGIOutput5::DuplicateOutput1's Flags (reserved, zero) unjudged, then judged by declared values.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn unlinked_flags_are_judged_by_any_value_only() {
        let place = "IDXGIOutput5::DuplicateOutput1(Flags)";
        let unjudged = dxgi_failures(|dxgi| crate::api::Api { judged: judged_but(place, None), ..dxgi });
        let declared = dxgi_failures(|dxgi| crate::api::Api { judged: judged_but(place, Some(crate::api::Values::Declared)), ..dxgi });
        assert_eq!(unjudged, vec![format!("UNJUDGED FLAGS: {place}: a number named as flags, a mask or options, which the metadata links to no enumeration; no line of src/api.rs judges its values")]);
        assert_eq!(declared, vec![format!("UNLINKED FLAGS JUDGED BY DECLARED VALUES: {place}: with no enumeration only Any (and a row) can judge it")]);
    }

    /// Returns each number of Direct3D and DXGI linked to an enumeration, a method's by its parameter and a structure's by its field, with that enumeration.
    fn linked(read: &crate::metadata::Namespaces) -> Vec<String> {
        fn of_record(record: &crate::metadata::Record, found: &mut Vec<String>) {
            let of_fields = record.fields.iter().filter_map(|field| Some(format!("{}.{}: {}", record.name, field.name, super::associated_enum(&field.attributes)?)));
            found.extend(of_fields);
            record.nested.iter().for_each(|nested| of_record(nested, found));
        }
        let methods = read.interfaces.values().flat_map(|interface| interface.methods.iter().map(move |method| (super::super::names::path(&interface.name, &method.name), method)));
        let exports = read.functions.values().map(|export| (export.name.clone(), export));
        let of_method = |(place, method): (String, &crate::metadata::Method)| method.params.iter().filter_map(|param| Some(format!("{place}({}): {}", param.name, super::associated_enum(&param.attributes)?))).collect::<Vec<_>>();
        let mut found: Vec<String> = methods.chain(exports).flat_map(of_method).collect();
        read.records.values().for_each(|record| of_record(record, &mut found));
        found.retain(|place| ["D3D", "DXGI"].iter().any(|of_graphics| place.trim_start_matches('I').starts_with(of_graphics)));
        found.sort();
        found
    }

    /// Checks that each number linked to an enumeration is linked to the one its page names.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn each_number_is_of_the_enumeration_its_page_names() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let set = crate::api::SETS.iter().find(|set| set.name == "direct3d-glue").expect("the set");
        let stated: Vec<&str> = include_str!("../tests/documented-flags.txt").lines().filter(|line| !line.starts_with('#')).collect();
        assert_eq!(linked(&super::super::read_of(&index, set.apis)), stated);
    }

    /// Checks that a value rule checks its parameter as the parameter's own integer type, whatever its enumeration's is.
    ///
    /// Made up from COM, d3dcommon and DXGI: CreateDXGIFactory2's Flags (a DXGI_CREATE_FACTORY_FLAGS, judged by its
    /// declared values) made a USHORT linked to that enumeration (`AssociatedEnum`).
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_value_rule_checks_its_parameters_own_integer() {
        let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
        let index = windows_metadata::reader::TypeIndex::read(winmd.to_str().unwrap_or_default()).expect("the pinned metadata");
        let apis: [&crate::api::Api; 3] = [&crate::api::COMPONENT_OBJECT_MODEL, &crate::api::DIRECT3D_COMMON, &crate::api::DIRECTX_GRAPHICS_INFRASTRUCTURE];
        let mut read = super::super::read_of(&index, &apis);
        let create = read.functions.values_mut().find(|function| function.name == "CreateDXGIFactory2").expect("CreateDXGIFactory2");
        let flags = create.params.iter_mut().find(|param| param.name == "Flags").expect("Flags");
        flags.ty = windows_metadata::Type::U16;
        flags.attributes.push(crate::metadata::Attribute { name: "AssociatedEnum".to_string(), arguments: vec![(String::new(), crate::metadata::Literal::Text("DXGI_CREATE_FACTORY_FLAGS".to_string()))] });
        let g = Generator::over(read, &apis).expect("a generator of the set");
        let classified = super::classify(&g).expect("the set classified");
        let rules: Option<Vec<(String, &str)>> = classified.rules.get("CreateDXGIFactory2").map(|rules| rules.iter().map(|rule| (rule.param.clone(), rule.integer)).collect());
        let line = classified.report.lines().find(|line| line.contains("METHOD CreateDXGIFactory2 ")).unwrap_or_default().to_string();
        assert_eq!(rules, Some(vec![("Flags".to_string(), crate::rust_types::U16)]), "{line}");
    }

    /// Checks that a row clearing bits of a parameter its method does not have fails the classification, named.
    ///
    /// Made up: DXGI with one more row, clearing a bit of IDXGIFactory::MakeWindowAssociation's (WindowHandle, Flags)
    /// parameter `Nothing`.
    #[test]
    #[ignore = "needs GAC_WINMD"]
    fn a_clearing_row_of_no_parameter_fails_the_classification() {
        let failures = dxgi_failures(|dxgi| {
            let mut pins = dxgi.pins.to_vec();
            pins.push(crate::api::Pin { method: "IDXGIFactory::MakeWindowAssociation", relies: &[], hold: crate::api::Hold::Clears { param: "Nothing", mask: 0x1, why: "made up" }, test: "made_up" });
            crate::api::Api { pins: Box::leak(pins.into_boxed_slice()), ..dxgi }
        });
        assert_eq!(failures, vec!["STALE ROW: IDXGIFactory::MakeWindowAssociation has no parameter Nothing".to_string()]);
    }
}
