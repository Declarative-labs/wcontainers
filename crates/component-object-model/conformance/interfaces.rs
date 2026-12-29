//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! The APIs' interfaces as their own text declares them: every trait, and every type its methods take and answer.
//!
//! It shares no code with the generator, so that what the generator lists, passes, logs and compares is held to it.

use std::collections::{BTreeMap, BTreeSet};

/// The text of each API's interface and data files, by the name its code gives the crate.
const SOURCES: &[(&str, [&str; 3])] = &[
    (
        "component_object_model",
        ["", include_str!("../structures.rs"), ""],
    ),
    (
        "direct3d_common",
        [
            include_str!("../../direct3d-common/interface.rs"),
            include_str!("../../direct3d-common/structures.rs"),
            include_str!("../../direct3d-common/enumerations.rs"),
        ],
    ),
    (
        "directx_graphics_infrastructure",
        [
            include_str!("../../directx-graphics-infrastructure/interface.rs"),
            include_str!("../../directx-graphics-infrastructure/structures.rs"),
            include_str!("../../directx-graphics-infrastructure/enumerations.rs"),
        ],
    ),
    (
        "direct3d_11",
        [
            include_str!("../../direct3d-11/interface.rs"),
            include_str!("../../direct3d-11/structures.rs"),
            include_str!("../../direct3d-11/enumerations.rs"),
        ],
    ),
    (
        "direct3d_12",
        [
            include_str!("../../direct3d-12/interface.rs"),
            include_str!("../../direct3d-12/structures.rs"),
            include_str!("../../direct3d-12/enumerations.rs"),
        ],
    ),
];

/// The text of the files of each API's crate that hold constants, by the name its code gives the crate.
const CONSTANTS: &[(&str, &[&str])] = &[
    ("component_object_model", &[include_str!("../constants.rs")]),
    (
        "direct3d_common",
        &[
            include_str!("../../direct3d-common/constants.rs"),
            include_str!("../../direct3d-common/enumerations.rs"),
        ],
    ),
    (
        "directx_graphics_infrastructure",
        &[
            include_str!("../../directx-graphics-infrastructure/constants.rs"),
            include_str!("../../directx-graphics-infrastructure/enumerations.rs"),
        ],
    ),
    (
        "direct3d_11",
        &[
            include_str!("../../direct3d-11/constants.rs"),
            include_str!("../../direct3d-11/enumerations.rs"),
        ],
    ),
    (
        "direct3d_12",
        &[
            include_str!("../../direct3d-12/constants.rs"),
            include_str!("../../direct3d-12/enumerations.rs"),
        ],
    ),
];

/// What the page of a declaration gives its documented name after, and what stands before a constant's own name.
const DOCUMENTED: &str = "/// The header's `";
const DECLARED_CONSTANT: &str = "\npub const ";

/// A constant as its crate declares it: the name the headers give it, its type, and its value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Constant<'a> {
    pub(crate) documented: &'a str,
    pub(crate) ty: &'a str,
    pub(crate) value: &'a str,
}

/// The number a constant is: a whole one of any width and sign, or a float or a double.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Number {
    Whole(i128),
    Float(f32),
    Double(f64),
}

/// How a number in base 16 starts, and the base.
pub(crate) const HEXADECIMAL: &str = "0x";
pub(crate) const HEXADECIMAL_BASE: u32 = 16;
/// How the name of each type of a whole number starts, which no digit does, and the types of the others.
const STARTS_OF_A_WHOLE_TYPE: &[char] = &['u', 'i'];
const FLOATS: &[(&str, ReadNumber)] = &[
    ("f32", |digits| digits.parse().ok().map(Number::Float)),
    ("f64", |digits| digits.parse().ok().map(Number::Double)),
];
type ReadNumber = fn(&str) -> Option<Number>;
/// The type of a constant that is an array's length.
const LENGTHS: &[&str] = &["usize"];
/// The mark a text writes before itself, or before a quote in it.
pub(crate) const ESCAPE: char = '\\';

impl Constant<'_> {
    /// Returns whether it says how many elements an array has.
    pub(crate) fn is_a_length(&self) -> bool {
        LENGTHS.contains(&self.ty)
    }

    /// Returns the text it is; none of any other.
    pub(crate) fn text(&self) -> Option<String> {
        let written = self.value.strip_prefix(QUOTE)?.strip_suffix(QUOTE)?;
        let mut characters = written.chars();
        Some(
            std::iter::from_fn(|| {
                characters.next().and_then(|one| {
                    if one == ESCAPE {
                        characters.next()
                    } else {
                        Some(one)
                    }
                })
            })
            .collect(),
        )
    }

    /// Returns the parts of the id it is, in the order guiddef.h has them; none of any other.
    pub(crate) fn id(&self) -> Option<Vec<i128>> {
        let is_an_id = self.ty.ends_with(INTERFACE_ID.rsplit(PATH).next()?);
        is_an_id.then(|| {
            self.value
                .split(|character: char| !character.is_ascii_alphanumeric())
                .filter_map(whole_number)
                .collect()
        })
    }

    /// Returns the number it is, or its type holds; none of any other.
    pub(crate) fn number(&self) -> Option<Number> {
        // The number alone, or in the brackets of its type, before the name of its Rust type where that follows.
        let written = self
            .value
            .rsplit(ROUND[0])
            .next()?
            .split_whitespace()
            .next()?
            .trim_end_matches(ROUND_CLOSE);
        match FLOATS.iter().find(|(ty, _)| *ty == self.ty) {
            Some((ty, read)) => read(
                written
                    .strip_suffix(ty)
                    .unwrap_or(written)
                    .trim_end_matches(WORD_SEPARATOR),
            ),
            None => whole_number(
                written
                    .split(STARTS_OF_A_WHOLE_TYPE)
                    .next()?
                    .trim_end_matches(WORD_SEPARATOR),
            )
            .map(Number::Whole),
        }
    }
}

/// Returns the whole number `digits` is, in base 16 where it starts so.
fn whole_number(digits: &str) -> Option<i128> {
    match digits.strip_prefix(HEXADECIMAL) {
        Some(digits) => i128::from_str_radix(digits, HEXADECIMAL_BASE).ok(),
        None => digits.parse().ok(),
    }
}

/// Returns the constants the file `text` declares, in order.
pub(crate) fn constants_in(text: &str) -> impl Iterator<Item = Constant<'_>> {
    text.split(DOCUMENTED).filter_map(|page| {
        let (documented, rest) = page.split_once('`')?;
        let (_, declared) = rest.split_once(DECLARED_CONSTANT)?.1.split_once(COLON)?;
        let (ty, value) = declared.split_once('=')?;
        Some(Constant {
            documented,
            ty: ty.trim(),
            value: value.split(SEMICOLON).next()?.trim(),
        })
    })
}

/// Returns the name each API's crate is given.
pub(crate) fn every_alias() -> impl Iterator<Item = &'static str> {
    SOURCES.iter().map(|(alias, _)| *alias)
}

/// Returns the constants of the crate of the API `alias`.
pub(crate) fn constants_of(alias: &str) -> Vec<Constant<'static>> {
    CONSTANTS
        .iter()
        .filter(|(of, _)| *of == alias)
        .flat_map(|(_, texts)| texts.iter().flat_map(|text| constants_in(text)))
        .collect()
}

/// How a type of a crate is declared, and one that is a number.
const PUBLIC_TYPE: &str = "\npub struct ";
const OF_A_NUMBER: &str = "(pub ";

/// Returns the types the file `text` declares, each by the name the headers give it, with its own, and what stands after that.
fn types_in(text: &str) -> impl Iterator<Item = (&str, (&str, &str))> {
    text.split(DOCUMENTED).filter_map(|page| {
        let (documented, rest) = page.split_once('`')?;
        let declared = rest.split_once(PUBLIC_TYPE)?.1;
        Some((documented, declared.split_at(word_length(declared))))
    })
}

/// Returns the fields of the structure of the APIs `aliases` the headers name `documented`, as its crate has them; none of one that has none.
pub(crate) fn fields_of<'i>(
    interfaces: &'i Interfaces,
    aliases: &[&str],
    documented: &str,
) -> &'i [(String, Type)] {
    let of_the_apis = SOURCES.iter().filter(|(alias, _)| aliases.contains(alias));
    let own = of_the_apis
        .flat_map(|(alias, [_, structures, _])| {
            types_in(structures).map(move |(name, (own, _))| (name, [alias, own].join(PATH)))
        })
        .find(|(name, _)| *name == documented);
    match own.and_then(|(_, own)| interfaces.shapes.get(&own)) {
        Some(Shape::Fields(fields)) => fields,
        _ => &[],
    }
}

/// Returns the names the headers give the structures of the crate of the API `alias`.
pub(crate) fn structures_of(alias: &str) -> Vec<&'static str> {
    let texts = SOURCES
        .iter()
        .filter(|(of, _)| *of == alias)
        .map(|(_, [_, structures, _])| *structures);
    texts
        .flat_map(types_in)
        .filter(|(_, (_, declared))| !declared.starts_with(OF_A_NUMBER))
        .map(|(documented, _)| documented)
        .collect()
}

/// Returns the names the headers give the enumerations of the crate of the API `alias`, each with the integer it is of there.
pub(crate) fn enumerations_of(alias: &str) -> Vec<(&'static str, &'static str)> {
    let texts = SOURCES
        .iter()
        .filter(|(of, _)| *of == alias)
        .map(|(_, [.., enumerations])| *enumerations);
    texts
        .flat_map(types_in)
        .filter_map(|(documented, (_, declared))| {
            Some((
                documented,
                declared
                    .strip_prefix(OF_A_NUMBER)?
                    .split(ROUND_CLOSE)
                    .next()?,
            ))
        })
        .collect()
}

/// The start of the names an API's headers give its interfaces, before the trait's name.
const INTERFACE_PREFIXES: &[(&str, &str)] = &[
    ("direct3d_common", "ID3D"),
    ("directx_graphics_infrastructure", "IDXGI"),
    ("direct3d_11", "ID3D11"),
    ("direct3d_12", "ID3D12"),
];

/// The interfaces whose names start otherwise, as Microsoft documents them.
const INTERFACES_NAMED_OTHERWISE: &[(&str, &str)] = &[
    (
        "directx_graphics_infrastructure::GraphicsAnalysis",
        "IDXGraphicsAnalysis",
    ),
    (
        "direct3d_11::UserDefinedAnnotation",
        "ID3DUserDefinedAnnotation",
    ),
    ("direct3d_11::DeviceContextState", "ID3DDeviceContextState"),
];

/// The functions each library exports, as Microsoft documents them, by the method of its API's trait.
const EXPORTS: &[(&str, &str)] = &[
    (
        "directx_graphics_infrastructure::create_dxgi_factory",
        "CreateDXGIFactory",
    ),
    (
        "directx_graphics_infrastructure::create_dxgi_factory1",
        "CreateDXGIFactory1",
    ),
    (
        "directx_graphics_infrastructure::create_dxgi_factory2",
        "CreateDXGIFactory2",
    ),
    (
        "directx_graphics_infrastructure::dxgi_declare_adapter_removal_support",
        "DXGIDeclareAdapterRemovalSupport",
    ),
    (
        "directx_graphics_infrastructure::dxgi_disable_v_blank_virtualization",
        "DXGIDisableVBlankVirtualization",
    ),
    (
        "directx_graphics_infrastructure::dxgi_get_debug_interface1",
        "DXGIGetDebugInterface1",
    ),
    ("direct3d_11::create_device", "D3D11CreateDevice"),
    (
        "direct3d_11::create_device_and_swap_chain",
        "D3D11CreateDeviceAndSwapChain",
    ),
    ("direct3d_12::create_device", "D3D12CreateDevice"),
];

/// The marks of Rust the reader looks for.
pub(crate) const PATH: &str = "::";
const COMMENT: &str = "//";
const LIFETIME: &str = "'";
const QUOTE: &str = "\"";
pub(crate) const COMMA: &str = ",";
const COLON: &str = ":";
pub(crate) const SEMICOLON: &str = ";";
const REFERENCE: &str = "&";
const ATTRIBUTE: &str = "#";
const ROUND_CLOSE: &str = ")";
const CURLY_CLOSE: &str = "}";

/// The marks of two characters: between the parts of a path, and before what a method answers.
const LONG_MARKS: &[&str] = &[PATH, "->"];
/// The mark between two bounds of a type.
const BETWEEN_BOUNDS: &[&str] = &["+"];

/// The mark between two words of a name, and between a value and a part of it as the lists name one.
const WORD_SEPARATOR: char = '_';
pub(crate) const IN_PART: char = '.';

/// The mark that opens a group, with the one that closes it.
type Group = [&'static str; 2];
pub(crate) const ROUND: Group = ["(", ROUND_CLOSE];
pub(crate) const SQUARE: Group = ["[", "]"];
pub(crate) const CURLY: Group = ["{", CURLY_CLOSE];
const ANGLE: Group = ["<", ">"];
pub(crate) const GROUPS: &[Group] = &[ROUND, SQUARE, CURLY];

/// The words of Rust the reader looks for.
const DECLARED: [&str; 3] = ["struct", "enum", "trait"];
const TYPE: &str = "type";
const FUNCTION: &str = "fn";
const PUBLIC: &str = "pub";
const RECEIVER: &str = "self";
const AS: &str = "as";
/// The words before a type that say nothing of what it holds.
const BEFORE_A_TYPE: &[&str] = &["mut", "dyn", "impl"];

/// How the page of a C union's Rust form starts, and what stands before the name of the structure it is of.
const UNION_PAGE: &str = "/// A C union of ";
const DECLARED_STRUCTURE: &str = "\npub struct ";

/// The associated types of an interface that are no kind of object: the API its objects are of.
const NO_KIND: &[&str] = &["Api"];

/// The numbers of Rust an argument may be.
pub(crate) const NUMBERS: &[&str] = &[
    "u8", "u16", "u32", "u64", "usize", "i8", "i16", "i32", "i64", "isize", "f32", "f64",
];
pub const BOOL: &str = "bool";
/// What C passes for each integer of Rust and for a Win32 `BOOL`: as many bits, of whatever they count and whatever their sign.
const BITS: &[(&[&str], &str)] = &[
    (&["u8", "i8"], "8 bits"),
    (&["u16", "i16"], "16 bits"),
    (&["u32", "i32", BOOL], "32 bits"),
    (&["u64", "i64", "usize", "isize"], "64 bits"),
];
pub(crate) const OPTION: &str = "Option";
pub const RESULT: &str = "Result";
pub const LIST: &str = "Vec";
/// The texts of C an argument may be, borrowed and owned.
pub(crate) const TEXTS: &[&str] = &["CStr", "CString"];
/// The starts of the paths no API declares.
const STANDARD: &[&str] = &[
    OPTION,
    RESULT,
    LIST,
    BOOL,
    "std",
    "core",
    "wcontainers_volatile_bytes",
];

/// An interface's id, by the name its crate gives it.
pub(crate) const INTERFACE_ID: &str = "component_object_model::Guid";
/// The caller's bytes, a GPU address and a descriptor, by the names their crates give them.
pub(crate) const HELD_BYTES: &str = "component_object_model::HeldBytesMut";
pub(crate) const GPU_ADDRESS: &str = "direct3d_12::GpuAddress";
pub(crate) const DESCRIPTOR: &str = "direct3d_12::Descriptor";
/// The end of the name of a structure's type parameter that stands for a GPU address.
pub(crate) const ADDRESS_PARAMETER: &str = "::Address";
/// The object of no kind of these APIs a reference of several kinds may hold.
pub const FOREIGN: &str = "component_object_model::Foreign";

/// A type as an interface writes it, references and lifetimes aside.
#[derive(Clone, Debug, PartialEq)]
pub enum Type {
    /// A type by its path, `alias::Name` where an API declares it, with its generic arguments.
    Named(String, Vec<Type>),
    /// A list, by its elements' type.
    List(Box<Type>),
    /// An array of a fixed length, by its elements' type.
    Array(Box<Type>),
    /// Several values at once, and none where a method answers nothing.
    Tuple(Vec<Type>),
    /// An object of one kind (`<A as Api>::Kind`), as `alias::Kind`.
    Object(String),
}

impl Type {
    /// Returns whether a method that answers it returns a status.
    pub(crate) fn is_of_a_status(&self) -> bool {
        matches!(self, Type::Named(name, _) if name == RESULT)
    }

    /// Returns whether it is an address of the GPU's, or one that may be left out.
    pub(crate) fn is_an_address(&self) -> bool {
        matches!(self, Type::Named(name, given) if name == GPU_ADDRESS || name.ends_with(ADDRESS_PARAMETER) || name == OPTION && given.iter().any(Type::is_an_address))
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Shape {
    /// One number, by its type: an enumeration's or a handle's.
    Number(String),
    /// Every named value, all there at once.
    Fields(Vec<(String, Type)>),
    /// One of several members, by name.
    Members(Vec<(String, Type)>),
}

#[derive(Clone, Debug, PartialEq)]
pub struct Method {
    pub name: String,
    pub parameters: Vec<(String, Type)>,
    pub answer: Type,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trait {
    /// The traits it extends.
    pub bases: Vec<String>,
    /// Each kind of object it declares, by name, with the traits it answers; none for a trait that is no whole API's.
    pub kinds: Vec<(String, Vec<String>)>,
    pub methods: Vec<Method>,
}

/// Every trait and type the APIs declare, by `alias::Name`.
#[derive(Debug, Default)]
pub struct Interfaces {
    pub traits: BTreeMap<String, Trait>,
    pub shapes: BTreeMap<String, Shape>,
    /// The structures that are C unions: every field reads the same bytes.
    pub unions: BTreeSet<String>,
}

/// Returns the words and marks of Rust text, or of C's, its comments, texts and lifetimes left out.
pub(crate) fn words(text: &str) -> Vec<String> {
    let mut words: Vec<String> = Vec::new();
    for line in text.lines() {
        let mut rest = line.trim_start();
        while let Some(first) = rest.chars().next().filter(|_| !rest.starts_with(COMMENT)) {
            let mark = LONG_MARKS
                .iter()
                .find(|mark| rest.starts_with(**mark))
                .map_or(first.len_utf8(), |mark| mark.len());
            let (word, after) = rest.split_at(word_length(rest).max(mark));
            rest = match word {
                LIFETIME => &after[word_length(after)..],
                QUOTE => after.split_once(QUOTE).map_or("", |(_, after)| after),
                _ => {
                    words.push(word.to_string());
                    after
                }
            }
            .trim_start();
        }
    }
    words
}

/// Returns whether `character` is no letter, digit or `_`, so that no word of Rust holds it.
pub(crate) fn ends_a_word(character: char) -> bool {
    !character.is_alphanumeric() && character != WORD_SEPARATOR
}

/// Returns the name of the part `of` of the value at `part`: a field, a member, or a place among several values.
pub(crate) fn part_of(part: &str, of: impl std::fmt::Display) -> String {
    format!("{part}{IN_PART}{of}")
}

/// Returns the length of the word `text` starts with: none where it starts with a mark.
fn word_length(text: &str) -> usize {
    text.find(ends_a_word).unwrap_or(text.len())
}

/// A reader of one file's declarations, which passes at least one word at each step.
///
/// The files are the generator's own, so one that ends within a declaration is a defect: the reader panics.
struct Reader<'a> {
    /// The name the file's crate is given.
    alias: &'a str,
    words: std::iter::Peekable<std::vec::IntoIter<String>>,
}

impl Reader<'_> {
    fn new<'a>(alias: &'a str, text: &str) -> Reader<'a> {
        Reader {
            alias,
            words: words(text).into_iter().peekable(),
        }
    }

    fn next(&mut self) -> String {
        self.words
            .next()
            .unwrap_or_else(|| panic!("a declaration of {} never ends", self.alias))
    }

    /// Passes `word` where it comes next, and returns whether it did.
    fn passed(&mut self, word: &str) -> bool {
        self.words.next_if(|next| next == word).is_some()
    }

    /// Passes the rest of a group whose opening mark, the first of `marks`, was passed, to the second that closes it.
    fn pass_group(&mut self, [opening, closing]: Group) {
        // How many more were opened inside than closed.
        let mut inside = usize::default();
        loop {
            let word = self.next();
            if word == closing && inside == 0 {
                return;
            }
            inside += usize::from(word == opening);
            inside -= usize::from(word == closing);
        }
    }

    /// Returns the name a path has here: `alias::Name` where an API declares it, else its last name.
    fn resolved(&self, path: &[String]) -> String {
        let name = path.last().cloned().unwrap_or_default();
        let first = path.first().map(String::as_str).unwrap_or_default();
        if SOURCES.iter().any(|(alias, _)| *alias == first) {
            return [first, &name].join(PATH);
        }
        let standard = NUMBERS.contains(&first) || STANDARD.contains(&first);
        if standard {
            name
        } else {
            [self.alias, &name].join(PATH)
        }
    }

    /// Reads a path that starts with the word `first`, and returns the name it has here.
    fn read_path(&mut self, first: String) -> String {
        let mut path = vec![first];
        while self.passed(PATH) {
            path.push(self.next());
        }
        self.resolved(&path)
    }

    /// Reads types with a comma after each, the last one's too where there is one, to `end`.
    fn read_types(&mut self, end: &str) -> Vec<Type> {
        let mut types = Vec::new();
        // (The mark after a lifetime left out.)
        self.passed(COMMA);
        while !self.passed(end) {
            types.push(self.read_type());
            self.passed(COMMA);
        }
        types
    }

    fn read_type(&mut self) -> Type {
        let first = self.next();
        if first == REFERENCE || BEFORE_A_TYPE.contains(&first.as_str()) {
            return self.read_type();
        }
        if first == ROUND[0] {
            return Type::Tuple(self.read_types(ROUND_CLOSE));
        }
        if first == SQUARE[0] {
            let element = Box::new(self.read_type());
            // The closing mark, or `;` and the length.
            if self.next() == SQUARE[1] {
                return Type::List(element);
            }
            self.pass_group(SQUARE);
            return Type::Array(element);
        }
        if first == ANGLE[0] {
            // `<A as Api>::Kind`.
            self.read_type();
            self.passed(AS);
            let api = self.read_type();
            self.passed(ANGLE[1]);
            self.passed(PATH);
            let kind = self.next();
            let Type::Named(api, _) = api else {
                return Type::Object(kind);
            };
            return Type::Object(
                [api.split(PATH).next().unwrap_or_default(), kind.as_str()].join(PATH),
            );
        }
        let name = self.read_path(first);
        let arguments = if self.passed(ANGLE[0]) {
            self.read_types(ANGLE[1])
        } else {
            Vec::new()
        };
        Type::Named(name, arguments)
    }

    /// Reads the names of traits joined by `+`, their bindings (`<Api = Self>`) passed, to `end`.
    fn read_bounds(&mut self, end: &str) -> Vec<String> {
        let mut bounds = Vec::new();
        loop {
            let word = self.next();
            if word == end {
                return bounds;
            }
            if !BETWEEN_BOUNDS.contains(&word.as_str()) {
                bounds.push(self.read_path(word));
                if self.passed(ANGLE[0]) {
                    self.pass_group(ANGLE);
                }
            }
        }
    }

    /// Reads names with their types (`name: Type`, or `Name(Type)`), to `end`.
    ///
    /// They are a structure's fields, a method's parameters or an enumeration's members, their attributes passed.
    fn read_named_types(&mut self, end: &str) -> Vec<(String, Type)> {
        let mut named = Vec::new();
        loop {
            let word = self.next();
            match word.as_str() {
                word if word == end => return named,
                word if word == SQUARE[0] => self.pass_group(SQUARE),
                ATTRIBUTE | PUBLIC | COMMA | REFERENCE | RECEIVER | ROUND_CLOSE => {}
                _ => {
                    // `:` or `(`.
                    self.next();
                    named.push((word, self.read_type()));
                }
            }
        }
    }

    fn read_trait(&mut self) -> Trait {
        self.passed(COLON);
        let mut read = Trait {
            bases: self.read_bounds(CURLY[0]),
            ..Trait::default()
        };
        loop {
            match self.next().as_str() {
                CURLY_CLOSE => return read,
                TYPE => {
                    let name = self.next();
                    self.passed(COLON);
                    let bounds = self.read_bounds(SEMICOLON);
                    // An interface's own `Api` is the API its objects are of, no kind of object.
                    if !NO_KIND.contains(&name.as_str()) {
                        read.kinds.push((name, bounds));
                    }
                }
                FUNCTION => {
                    let name = self.next();
                    self.passed(ROUND[0]);
                    let parameters = self.read_named_types(ROUND_CLOSE);
                    let answer = if self.passed(LONG_MARKS[1]) {
                        self.read_type()
                    } else {
                        Type::Tuple(Vec::new())
                    };
                    read.methods.push(Method {
                        name,
                        parameters,
                        answer,
                    });
                }
                _ => {}
            }
        }
    }

    /// Reads every trait and type the file declares into `interfaces`.
    fn read_into(mut self, interfaces: &mut Interfaces) {
        let [structure, _, interface] = DECLARED;
        while let Some(what) = self.words.next() {
            if let Some(marks) = GROUPS.iter().copied().find(|[opening, _]| *opening == what) {
                self.pass_group(marks);
                continue;
            }
            if !DECLARED.contains(&what.as_str()) {
                continue;
            }
            let name = [self.alias.to_string(), self.next()].join(PATH);
            if self.passed(ANGLE[0]) {
                self.pass_group(ANGLE);
            }
            if what == interface {
                let read = self.read_trait();
                interfaces.traits.insert(name, read);
                continue;
            }
            let shape = if self.passed(ROUND[0]) {
                // `(pub i32)`.
                self.passed(PUBLIC);
                Shape::Number(self.next())
            } else {
                self.passed(CURLY[0]);
                let named = self.read_named_types(CURLY_CLOSE);
                if what == structure {
                    Shape::Fields(named)
                } else {
                    Shape::Members(named)
                }
            };
            interfaces.shapes.insert(name, shape);
        }
    }
}

impl Interfaces {
    pub fn read<'a>(sources: impl IntoIterator<Item = (&'a str, &'a str)>) -> Interfaces {
        let mut interfaces = Interfaces::default();
        for (alias, text) in sources {
            Reader::new(alias, text).read_into(&mut interfaces);
            // (The one thing a file says of a type in its page alone.)
            let unions = text.split(UNION_PAGE).skip(1).filter_map(|page| {
                page.split_once(DECLARED_STRUCTURE)
                    .map(|(_, rest)| &rest[..word_length(rest)])
            });
            interfaces
                .unions
                .extend(unions.map(|name| [alias, name].join(PATH)));
        }
        interfaces
    }

    pub(crate) fn of_every_api() -> Interfaces {
        Interfaces::read(
            SOURCES
                .iter()
                .flat_map(|(alias, texts)| texts.iter().map(move |text| (*alias, *text))),
        )
    }

    /// Returns what C passes for a value of the type `name` that is one number: an integer's bits, or the type's own name.
    ///
    /// An enumeration, a Boolean, a handle and a plain number of as many bits are one type in C, so that a glue passing one for
    /// another compiles.
    pub(crate) fn passed_as<'a>(&'a self, name: &'a str) -> &'a str {
        let number = if let Some(Shape::Number(number)) = self.shapes.get(name) {
            number
        } else {
            name
        };
        BITS.iter()
            .find(|(integers, _)| integers.contains(&number))
            .map_or(number, |(_, bits)| *bits)
    }

    /// Returns `traits` with every trait each extends, in order, each once; a name of no trait here is left out.
    pub fn extended<'a>(
        &'a self,
        traits: impl IntoIterator<Item = &'a str>,
    ) -> Vec<(&'a str, &'a Trait)> {
        let mut found: BTreeMap<&str, &Trait> = BTreeMap::new();
        let mut pending: Vec<&str> = traits.into_iter().collect();
        while let Some(name) = pending.pop() {
            if let Some((name, read)) = self.traits.get_key_value(name)
                && found.insert(name, read).is_none()
            {
                pending.extend(read.bases.iter().map(String::as_str));
            }
        }
        found.into_iter().collect()
    }

    /// Returns the trait of the library of the API `alias`, which declares its kinds of object.
    pub fn library(&self, alias: &str) -> Option<(&str, &Trait)> {
        self.traits
            .iter()
            .map(|(name, read)| (name.as_str(), read))
            .find(|(name, read)| alias_of(name) == alias && !read.kinds.is_empty())
    }
}

/// Returns the name of the crate that declares `name` (`alias::Name`).
pub(crate) fn alias_of(name: &str) -> &str {
    name.split(PATH).next().unwrap_or(name)
}

/// Returns the name the headers give the interface of the trait `name` (`alias::Trait`).
pub(crate) fn interface_of(name: &str) -> String {
    if let Some((_, interface)) = INTERFACES_NAMED_OTHERWISE
        .iter()
        .find(|(named, _)| *named == name)
    {
        return (*interface).to_string();
    }
    let (alias, short) = name.split_once(PATH).unwrap_or_default();
    let prefix = INTERFACE_PREFIXES
        .iter()
        .find(|(named, _)| *named == alias)
        .map_or("", |(_, prefix)| prefix);
    format!("{prefix}{short}")
}

/// Returns the names of the functions the library of the API `alias` exports.
pub(crate) fn exports_of(alias: &str) -> impl Iterator<Item = &'static str> {
    EXPORTS
        .iter()
        .filter(move |(method, _)| alias_of(method) == alias)
        .map(|(_, export)| *export)
}

/// Returns the name of a library's export, by the method of the trait of the API `alias`; none for one not known.
pub(crate) fn export_of(alias: &str, method: &str) -> Option<String> {
    let path = [alias, method].join(PATH);
    EXPORTS
        .iter()
        .find(|(known, _)| *known == path)
        .map(|(_, export)| (*export).to_string())
}

/// Returns the key of a library's export (`export_of`); the method's own path for one not known.
pub(crate) fn export_key(alias: &str, method: &str) -> String {
    export_of(alias, method).map_or_else(|| [alias, method].join(PATH), |export| key_of(&export))
}

/// Returns `name` with its letters and digits alone, in lower case, as a Rust name and a header's share them.
pub(crate) fn letters(name: &str) -> String {
    name.replace(WORD_SEPARATOR, "").to_lowercase()
}

/// Returns the key of a method, which its Rust name and the headers' share (`letters`).
pub fn key(interface: &str, method: &str) -> String {
    letters(&[interface, method].join(PATH))
}

/// Returns the key of the method at `place` (`Interface::Method`, or an export's name).
pub fn key_of(place: &str) -> String {
    letters(place)
}

#[cfg(test)]
#[path = "interfaces_tests.rs"]
pub mod interfaces_tests;
