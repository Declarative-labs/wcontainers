//! Written by tools/api-crate-generator from the Win32 metadata, version 63.0.31, and never by hand.
//!
//! What the Windows headers declare, read from their own text, and what of it no list here has.
//!
//! C says what each name it is given is (facts.h), and nothing of one it is not given. The reader shares no code with the generator.

use std::collections::{BTreeMap, BTreeSet};
use std::iter::Peekable;
use std::vec::IntoIter;

use super::documented::{Entry, Layout, RETURNED};
use super::interfaces::{
    COMMA, CURLY, GROUPS, IN_PART, Interfaces, PATH, ROUND, SEMICOLON, SQUARE, Type, alias_of,
    constants_of, ends_a_word, enumerations_of, every_alias, exports_of, fields_of, interface_of,
    key, letters, part_of, structures_of, words,
};
use super::said::Said;
use super::whole::Found;

/// How a line of the preprocessor starts, one that gives a name a value, and one that takes it back.
const DIRECTIVE: char = '#';
const DEFINE: &str = "#define ";
const UNDEFINE: &str = "#undef ";
/// The words before a declaration's type that say nothing of it.
const OF_NO_TYPE: &[&str] = &[
    "const",
    "volatile",
    "static",
    "extern",
    "inline",
    "__inline",
    "__extension__",
    "__restrict",
    "_Noreturn",
];
/// What a C compiler is told of a name, in brackets of its own.
const TOLD_THE_COMPILER: &[&str] = &["__attribute__", "__asm__"];
/// The words that C's own types are made of, and those of what is no value and of a number without a sign.
const BASIC: &[&str] = &[
    NOTHING, "char", "short", "int", "long", "signed", UNSIGNED, "float", "double",
];
const NOTHING: &str = "void";
const UNSIGNED: &str = "unsigned";
/// The types C has two names of its own for, each with the shorter.
const OF_TWO_NAMES: &[(&str, &str)] = &[("signed int", "int")];
/// The word that gives a type a name, and those a type of its own body starts with, the last of an enumeration.
const NAMES_A_TYPE: &[&str] = &["typedef"];
const TAGGED: &[&str] = &["struct", "union", "enum"];
const POINTER: &str = "*";
const OF_BITS: &str = ":";
const VALUE: &str = "=";
/// What stands between two words, and what a tag may start with.
const SPACE: &str = " ";
const BEFORE_A_TAG: char = '_';
/// How the name made up here for a type without one starts, which no name of C's does.
const UNNAMED: &str = "unnamed ";
/// The type of an id, and what the name of an interface's id starts with.
pub(crate) const ID: &str = "GUID";
pub(crate) const ID_OF: &str = "IID_";
/// What the name of a structure ends with that is an interface's table of entries, and one that only stands behind a handle.
const OF_NO_VALUES: &[&str] = &["Vtbl", "__"];
const TABLE: &str = OF_NO_VALUES[0];
/// The headers' name of an address of the GPU's, which is a number to C.
const ADDRESS_TO_THE_HEADERS: &str = "D3D12_GPU_VIRTUAL_ADDRESS";
/// The entries every table starts with, which are COM's.
const OF_EVERY_TABLE: &[&str] = &["QueryInterface", "AddRef", "Release"];

/// A member of a structure or a parameter of a function, and what a function returns, which has no name.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Member {
    pub(crate) name: String,
    /// Its type's name, a `*` for each pointer, and `[n]` for an array of `n` elements in all its dimensions; what is constant is not said.
    pub(crate) ty: String,
    /// How many dimensions it has as an array.
    pub(crate) dimensions: usize,
    /// Whether it is some bits of an integer, which have no place of their own.
    pub(crate) is_bits: bool,
}

/// What one declaration gives a name, and what it takes where that is a function or a pointer to one.
type Given = (Member, Option<Vec<Member>>);

/// Every name the headers declare, by what it is of.
#[derive(Debug, Default)]
pub(crate) struct Declared {
    /// The members of each structure and union by its tag; those of a member without a name are its own.
    pub(crate) structures: BTreeMap<String, Vec<Member>>,
    /// The names of the values of each enumeration, by its tag.
    pub(crate) enumerations: BTreeMap<String, Vec<String>>,
    /// What each function returns, then takes: an export by its name, an entry by its table's, `::` and its own.
    pub(crate) functions: BTreeMap<String, Vec<Member>>,
    /// Each name that is another type's.
    pub(crate) names: BTreeMap<String, String>,
    pub(crate) constants: BTreeSet<String>,
    pub(crate) ids: BTreeSet<String>,
}

/// The words and marks of a text, the next of which is looked at before it is passed.
type Words = Peekable<IntoIter<String>>;

/// A reader of C's declarations, which passes at least one word at each step.
struct Reader {
    words: Words,
    declared: Declared,
    /// How many types without a name were met.
    unnamed: usize,
}

/// Returns whether `word` is a name, and no mark or number.
fn is_a_name(word: &str) -> bool {
    !word.starts_with(|first: char| ends_a_word(first) || first.is_ascii_digit())
}

/// Returns `base` with `rest`, the marks of its pointers and its array.
fn type_with(base: &str, rest: &str) -> String {
    [base, rest]
        .into_iter()
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join(SPACE)
}

/// Returns the name `ty` starts with, and the marks after it.
fn split(ty: &str) -> (&str, String) {
    let end = [POINTER, SQUARE[0]]
        .iter()
        .filter_map(|mark| ty.find(mark))
        .min();
    let (base, rest) = ty.split_at(end.unwrap_or(ty.len()));
    (base.trim(), rest.replace(SPACE, ""))
}

impl Reader {
    fn next_is(&mut self, word: &str) -> bool {
        self.words.next_if(|next| next == word).is_some()
    }

    fn next_name(&mut self) -> Option<String> {
        self.words.next_if(|next| is_a_name(next))
    }

    /// Passes the group of words just opened, whose end is `end`, and returns them.
    fn read_group(&mut self, end: &str) -> Vec<String> {
        let mut within = Vec::new();
        while let Some(word) = self.words.next().filter(|word| word != end) {
            if let Some([_, end]) = GROUPS.iter().find(|[start, _]| *start == word) {
                within.extend(self.read_group(end));
            }
            within.push(word);
        }
        within
    }

    /// Returns whether what is next says nothing of a type, and passes it where it does.
    fn is_of_no_type(&mut self) -> bool {
        if self
            .words
            .next_if(|word| OF_NO_TYPE.contains(&word.as_str()))
            .is_some()
        {
            return true;
        }
        let is_told = self
            .words
            .next_if(|word| TOLD_THE_COMPILER.contains(&word.as_str()))
            .is_some();
        if is_told && self.next_is(ROUND[0]) {
            self.read_group(ROUND[1]);
        }
        is_told
    }

    /// Reads the type a declaration starts with, and whether it gives a type a name.
    fn base(&mut self) -> (String, bool) {
        let (mut base, mut is_a_name_of_it): (Vec<String>, bool) = (Vec::new(), false);
        loop {
            if self.is_of_no_type() {
                continue;
            }
            if self
                .words
                .next_if(|word| NAMES_A_TYPE.contains(&word.as_str()))
                .is_some()
            {
                is_a_name_of_it = true;
            } else if let Some(kind) = self.words.next_if(|word| TAGGED.contains(&word.as_str())) {
                base.push(self.tagged(&kind));
            } else if let Some(word) = self.words.next_if(|word| {
                BASIC.contains(&word.as_str()) || base.is_empty() && is_a_name(word)
            }) {
                base.push(word);
            } else {
                let base = base.join(SPACE);
                return (
                    OF_TWO_NAMES
                        .iter()
                        .find(|(name, _)| *name == base)
                        .map_or(base, |(_, name)| (*name).to_string()),
                    is_a_name_of_it,
                );
            }
        }
    }

    /// Reads a structure, a union or an enumeration (`kind`) after that word, with its body where it has one, and returns its tag.
    fn tagged(&mut self, kind: &str) -> String {
        while self.is_of_no_type() {}
        let tag = self.next_name().unwrap_or_else(|| {
            self.unnamed += 1;
            format!("{UNNAMED}{}", self.unnamed)
        });
        if self.next_is(CURLY[0]) {
            if TAGGED.last() == Some(&kind) {
                let values = self.values();
                self.declared.enumerations.insert(tag.clone(), values);
            } else {
                let members = self.members(&tag);
                self.declared.structures.insert(tag.clone(), members);
            }
        }
        tag
    }

    /// Reads the names of an enumeration's values to the end of its body.
    fn values(&mut self) -> Vec<String> {
        let mut values = Vec::new();
        while let Some(value) = self.next_name() {
            values.push(value);
            self.pass_to(&[COMMA, CURLY[1]]);
            self.next_is(COMMA);
        }
        self.next_is(CURLY[1]);
        values
    }

    /// Reads the members of the structure `tag` to the end of its body.
    fn members(&mut self, tag: &str) -> Vec<Member> {
        let mut members = Vec::new();
        while self.words.peek().is_some() && !self.next_is(CURLY[1]) {
            let (base, _, given) = self.declaration();
            if given.is_empty() {
                members.extend(
                    self.declared
                        .structures
                        .get(&base)
                        .cloned()
                        .unwrap_or_default(),
                );
            }
            for (member, takes) in given {
                self.keep([tag, &member.name].join(PATH), &member, takes);
                members.push(member);
            }
        }
        members
    }

    /// Keeps the function `name`, which returns what `of` is of, by what it `takes`; what takes nothing is none.
    fn keep(&mut self, name: String, of: &Member, takes: Option<Vec<Member>>) {
        if let Some(takes) = takes {
            let returned = Member {
                name: String::new(),
                ..of.clone()
            };
            self.declared
                .functions
                .insert(name, [vec![returned], takes].concat());
        }
    }

    /// Reads one declaration to its end: the type it starts with, whether it gives that a name, and each name it declares.
    fn declaration(&mut self) -> (String, bool, Vec<Given>) {
        let (base, is_a_name_of_it) = self.base();
        let mut given = Vec::new();
        loop {
            // (A structure declared alone gives no name.)
            given
                .extend(Some(self.declarator(&base)).filter(|(member, _)| !member.name.is_empty()));
            if self.next_is(VALUE) {
                self.pass_to(&[COMMA, SEMICOLON]);
            }
            if self.next_is(COMMA) {
                continue;
            }
            // (A function's body ends its declaration.)
            self.pass();
            return (base, is_a_name_of_it, given);
        }
    }

    /// Passes every word before the first of `ends` that stands in no group.
    fn pass_to(&mut self, ends: &[&str]) {
        while self
            .words
            .peek()
            .is_some_and(|word| !ends.contains(&word.as_str()))
        {
            self.pass();
        }
    }

    /// Passes one word, or the group it opens.
    fn pass(&mut self) {
        let opened = self
            .words
            .next()
            .and_then(|word| GROUPS.iter().find(|[start, _]| *start == word));
        if let Some([_, end]) = opened {
            self.read_group(end);
        }
    }

    /// Reads one name of a declaration of type `base`, which may be left out, with its pointers, its array and what it takes.
    fn declarator(&mut self, base: &str) -> Given {
        let mut rest = String::new();
        while self.is_of_no_type() || self.words.peek().is_some_and(|word| word == POINTER) {
            if self.next_is(POINTER) {
                rest.push_str(POINTER);
            }
        }
        // (A pointer to a function has its name in brackets of its own.)
        let is_in_brackets = self.next_is(ROUND[0]);
        while is_in_brackets && self.next_is(POINTER) {}
        let name = self.next_name().unwrap_or_default();
        if is_in_brackets {
            self.read_group(ROUND[1]);
        }
        let mut lengths = Vec::new();
        while self.next_is(SQUARE[0]) {
            lengths.push(
                self.read_group(SQUARE[1])
                    .iter()
                    .find_map(|word| {
                        word.trim_end_matches(char::is_alphabetic)
                            .parse::<usize>()
                            .ok()
                    })
                    .unwrap_or_default(),
            );
        }
        if !lengths.is_empty() {
            rest += &[
                SQUARE[0],
                &lengths.iter().product::<usize>().to_string(),
                SQUARE[1],
            ]
            .concat();
        }
        let is_bits = self.next_is(OF_BITS);
        if is_bits {
            self.words.next();
        }
        let takes = self.next_is(ROUND[0]).then(|| self.parameters());
        while self.is_of_no_type() {}
        (
            Member {
                name,
                ty: type_with(base, &rest),
                dimensions: lengths.len(),
                is_bits,
            },
            takes,
        )
    }

    /// Reads what a function takes, to the end of its brackets.
    fn parameters(&mut self) -> Vec<Member> {
        let mut parameters = Vec::new();
        while self.words.peek().is_some() && !self.next_is(ROUND[1]) {
            let (base, _) = self.base();
            let (member, _) = self.declarator(&base);
            // (An array is passed as a pointer to its elements.)
            let ty = member
                .ty
                .split_once(SQUARE[0])
                .map(|(element, _)| [element, POINTER].concat());
            if member.ty != NOTHING {
                parameters.push(Member {
                    name: member.name,
                    ty: ty.unwrap_or(member.ty),
                    ..Member::default()
                });
            }
            self.next_is(COMMA);
        }
        parameters
    }
}

/// How the headers' names of each API start; none of one that is not here.
const STARTS: &[(&str, Option<&str>)] = &[
    ("D3D10", None),
    ("D3D11", Some("direct3d_11")),
    ("D3D12", Some("direct3d_12")),
    ("D3D", Some("direct3d_common")),
    ("DX", Some("directx_graphics_infrastructure")),
];
/// What stands before that in the name of a tag, an interface, an id and a function.
const BEFORE_A_START: &[&str] = &["", "_", "I", "IID_I", "CLSID_", "WKPDID_", "Create"];

/// Returns the API whose headers' `name` it is, whatever it is of (`IID_ID3D11Device`, `CreateDXGIFactory`).
fn api_of(name: &str) -> Option<&'static str> {
    let started = BEFORE_A_START
        .iter()
        .filter_map(|before| name.strip_prefix(before));
    started
        .flat_map(|name| {
            STARTS
                .iter()
                .filter(move |(start, _)| name.starts_with(start))
        })
        .next()
        .and_then(|(_, alias)| *alias)
}

/// What the crates of an API and of those it builds on have of the headers, but for the API's own text.
pub(crate) struct Here<'a> {
    /// The APIs, the one tested last.
    pub(crate) aliases: &'a [&'a str],
    /// The places of the tables' entries, by their documented names.
    pub(crate) entries: &'a [&'a [Entry<'a>]],
    pub(crate) layouts: &'a [&'a [Layout<'a>]],
}

/// A list: what it is of, each name the headers declare that belongs in it, and each it has.
type List = (ListOf, Vec<String>, BTreeSet<String>);

/// What a list is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListOf {
    Interface,
    Entry,
    Layout,
    Field,
    Export,
    Structure,
    Constant,
    Id,
    Length,
}

/// Each, with the word a name left out of the list is told with.
const LISTS: &[(ListOf, &str)] = &[
    (ListOf::Interface, "interface"),
    (ListOf::Entry, "entry"),
    (ListOf::Layout, "layout"),
    (ListOf::Field, "field"),
    (ListOf::Export, "export"),
    (ListOf::Structure, "structure"),
    (ListOf::Constant, "constant"),
    (ListOf::Id, "id"),
    (ListOf::Length, "length"),
];

impl ListOf {
    /// Returns the word a name left out of the list is told with.
    pub(crate) fn word(self) -> &'static str {
        LISTS
            .iter()
            .find(|(list, _)| *list == self)
            .map_or("", |(_, word)| word)
    }
}

impl Here<'_> {
    fn has(&self, alias: Option<&str>) -> bool {
        alias.is_some_and(|alias| self.aliases.contains(&alias))
    }

    fn tables(&self) -> BTreeSet<&str> {
        self.entries
            .iter()
            .copied()
            .flatten()
            .map(|(table, ..)| *table)
            .collect()
    }
}

impl Declared {
    /// Reads the headers' `text`, as the C preprocessor leaves it with its directives.
    pub(crate) fn read(text: &str) -> Declared {
        let (directives, declarations): (Vec<&str>, Vec<&str>) =
            text.lines().partition(|line| line.starts_with(DIRECTIVE));
        let mut reader = Reader {
            words: declarations
                .into_iter()
                .flat_map(words)
                .collect::<Vec<String>>()
                .into_iter()
                .peekable(),
            declared: Declared::default(),
            unnamed: usize::MIN,
        };
        while reader.words.peek().is_some() {
            let (base, is_a_name_of_it, given) = reader.declaration();
            for (member, takes) in given {
                if is_a_name_of_it {
                    if takes.is_none() && member.ty != member.name {
                        reader.declared.names.insert(member.name, member.ty);
                    }
                } else if takes.is_some() {
                    reader.keep(member.name.clone(), &member, takes);
                } else if base == ID {
                    reader.declared.ids.insert(member.name);
                }
            }
        }
        let mut declared = reader.declared;
        for line in directives {
            if let Some(name) = line.strip_prefix(UNDEFINE) {
                declared.names.remove(name);
                declared.constants.remove(name);
            }
            let Some((name, value)) = line
                .strip_prefix(DEFINE)
                .and_then(|line| line.split_once(SPACE))
            else {
                continue;
            };
            // (A name with brackets of its own takes arguments, and one without a value says only that it is there.)
            let value = value.trim();
            if name.contains(ROUND[0]) || value.is_empty() || value == name {
                continue;
            }
            let is_a_type = declared.names.contains_key(value)
                || declared.structures.contains_key(value)
                || declared.ids.contains(value);
            if is_a_type {
                declared.names.insert(name.to_string(), value.to_string());
            } else {
                declared.constants.insert(name.to_string());
            }
        }
        declared
    }

    /// Returns `ty` by the name of its type that is no other's.
    pub(crate) fn resolved(&self, ty: &str) -> String {
        let (base, marks) = split(ty);
        match self.names.get(base) {
            Some(of) => {
                let (of, before) = split(of);
                self.resolved(&type_with(of, &[before, marks].concat()))
            }
            None => type_with(base, &marks),
        }
    }

    /// Returns the members of the structure `name` that have a place, each by its path: those of a member whose type has no name are its own.
    pub(crate) fn members_of(&self, name: &str) -> Vec<Member> {
        let of = self
            .structures
            .get(split(&self.resolved(name)).0)
            .into_iter()
            .flatten()
            .filter(|member| !member.is_bits);
        of.flat_map(|member| {
            if !member.ty.starts_with(UNNAMED) {
                return vec![member.clone()];
            }
            self.members_of(&member.ty)
                .into_iter()
                .map(|inner| Member {
                    name: part_of(&member.name, &inner.name),
                    ..inner
                })
                .collect()
        })
        .collect()
    }

    /// Returns each entry of the table of the interface `name` after COM's own, with the function it is of.
    pub(crate) fn entries_of(&self, name: &str) -> Vec<(String, &[Member])> {
        let table = self.resolved(&[name, TABLE].concat());
        let members = self.structures.get(&table).into_iter().flatten();
        let entry = |member: &Member| match self
            .functions
            .get(&[table.as_str(), &member.name].join(PATH))
        {
            // (The entries of the interface it extends may be one member.)
            None => self.entries_of(member.ty.trim_end_matches(TABLE)),
            Some(function) => vec![(member.name.clone(), function.as_slice())],
        };
        members
            .flat_map(entry)
            .filter(|(entry, _)| !OF_EVERY_TABLE.contains(&entry.as_str()))
            .collect()
    }

    /// Returns whether the structure `tag` is one of values: no table or object of an interface, and nothing that only stands behind a handle.
    fn is_of_values(&self, tag: &str) -> bool {
        !OF_NO_VALUES.iter().any(|end| tag.ends_with(end))
            && !self.structures.contains_key(&[tag, TABLE].concat())
    }

    /// Returns every structure C passes to or from the functions of `here`, or that lies in one, by its tag.
    fn passed(&self, here: &Here<'_>) -> Vec<String> {
        let entries = here
            .tables()
            .into_iter()
            .flat_map(|table| self.entries_of(table))
            .flat_map(|(_, function)| function);
        let exports = here
            .aliases
            .iter()
            .flat_map(|alias| exports_of(alias))
            .filter_map(|export| self.functions.get(export))
            .flatten();
        let mut pending: Vec<String> = entries
            .chain(exports)
            .map(|member| member.ty.clone())
            .collect();
        let (mut met, mut passed) = (BTreeSet::new(), Vec::new());
        while let Some(ty) = pending.pop() {
            let tag = split(&self.resolved(&ty)).0.to_string();
            if let Some(members) = self
                .structures
                .get(&tag)
                .filter(|_| self.is_of_values(&tag))
                && met.insert(tag.clone())
            {
                pending.extend(members.iter().map(|member| member.ty.clone()));
                passed.extend(Some(tag).filter(|tag| !tag.starts_with(UNNAMED)));
            }
        }
        passed
    }

    /// Returns the names among `names` that are of the APIs `here`.
    fn of_these<'n>(here: &Here<'_>, names: impl IntoIterator<Item = &'n String>) -> Vec<String> {
        names
            .into_iter()
            .filter(|name| here.has(api_of(name)))
            .cloned()
            .collect()
    }

    /// Returns the tag of each structure of `names`.
    fn tags<'n>(&self, names: impl IntoIterator<Item = &'n str>) -> BTreeSet<String> {
        names
            .into_iter()
            .map(|name| split(&self.resolved(name)).0.to_string())
            .collect()
    }

    /// Returns each name the headers declare of the APIs `here` that no list has, by the list; `LEFT_OUT` (exceptions.rs) says which are meant to be.
    pub(crate) fn left_out(&self, here: &Here<'_>) -> Found {
        let mut found = Found::default();
        for (list, declared, had) in self
            .of_the_glues(here)
            .into_iter()
            .chain(self.of_the_crates(here))
        {
            let is_left_out = declared.iter().filter(|name| !had.contains(*name));
            is_left_out.for_each(|name| {
                found.say(
                    name.trim_start_matches(BEFORE_A_TAG),
                    list.word(),
                    Said::LeftOut,
                )
            });
        }
        found
    }

    /// Returns what the headers declare of the tables, structures and exports the glues of `here` have, and what those have, by the list.
    fn of_the_glues(&self, here: &Here<'_>) -> Vec<List> {
        let tables = here.tables();
        let is_a_table = |tag: &&String| tag.ends_with(TABLE);
        let rows = here.entries.iter().copied().flatten();
        let laid_out = || here.layouts.iter().copied().flatten();
        let members = |name: &str| {
            self.structures
                .get(split(&self.resolved(name)).0)
                .into_iter()
                .flatten()
                .filter(|member| !member.is_bits)
        };
        let exports = here
            .aliases
            .iter()
            .flat_map(|alias| exports_of(alias))
            .map(str::to_string)
            .collect();
        vec![
            (
                ListOf::Interface,
                Self::of_these(here, self.structures.keys().filter(is_a_table))
                    .iter()
                    .map(|tag| tag.trim_end_matches(TABLE).to_string())
                    .collect(),
                tables.iter().map(ToString::to_string).collect(),
            ),
            (
                ListOf::Entry,
                tables
                    .iter()
                    .flat_map(|table| {
                        self.entries_of(table)
                            .into_iter()
                            .map(move |(entry, _)| [*table, &entry].join(PATH))
                    })
                    .collect(),
                rows.filter_map(|(table, method, _)| {
                    Some([*table, method.rsplit(PATH).next()?].join(PATH))
                })
                .collect(),
            ),
            (
                ListOf::Layout,
                self.passed(here),
                self.tags(laid_out().map(|(name, ..)| *name)),
            ),
            (
                ListOf::Field,
                laid_out()
                    .flat_map(|(name, ..)| {
                        members(name).map(move |member| part_of(name, &member.name))
                    })
                    .collect(),
                laid_out()
                    .flat_map(|(name, _, fields)| {
                        fields.iter().map(move |(field, _)| part_of(name, field))
                    })
                    .collect(),
            ),
            (
                ListOf::Export,
                Self::of_these(
                    here,
                    self.functions.keys().filter(|name| !name.contains(PATH)),
                ),
                exports,
            ),
        ]
    }

    /// Returns what the headers declare of the structures and constants of `here`, and what the crates have of those, by the list.
    ///
    /// What one API's header declares may be in the crate of another.
    fn of_the_crates(&self, here: &Here<'_>) -> Vec<List> {
        let tables = here.tables();
        // (An id and a length are constants too, each under a documented name no other constant has: each list is held by all their names.)
        let documented: BTreeSet<String> = every_alias()
            .flat_map(constants_of)
            .map(|constant| constant.documented.to_string())
            .collect();
        let enumerated = self.enumerations.iter().flat_map(|(tag, values)| {
            values
                .iter()
                .filter(move |value| here.has(api_of(tag).or(api_of(value))))
        });
        // (An interface left out is so with its id.)
        let is_of_an_interface_left_out = |id: &&String| {
            id.strip_prefix(ID_OF).is_some_and(|of| {
                !tables.contains(of) && self.structures.contains_key(&[of, TABLE].concat())
            })
        };
        let last = |path: &str, mark: &str| path.rsplit(mark).next().unwrap_or(path).to_string();
        let arrays = here
            .aliases
            .iter()
            .flat_map(|alias| structures_of(alias))
            .flat_map(|structure| {
                self.members_of(structure)
                    .into_iter()
                    .filter(|member| member.dimensions > 0)
                    .map(move |member| (structure, member.name))
            });
        vec![
            (
                ListOf::Structure,
                Self::of_these(
                    here,
                    self.structures.keys().filter(|tag| self.is_of_values(tag)),
                ),
                self.tags(every_alias().flat_map(structures_of)),
            ),
            (
                ListOf::Constant,
                enumerated
                    .cloned()
                    .chain(Self::of_these(here, &self.constants))
                    .collect(),
                documented.clone(),
            ),
            (
                ListOf::Id,
                Self::of_these(
                    here,
                    self.ids
                        .iter()
                        .filter(|id| !is_of_an_interface_left_out(id)),
                ),
                documented.clone(),
            ),
            // (The length of an array in a member without a name has the metadata's name for that between the two.)
            (
                ListOf::Length,
                arrays
                    .map(|(structure, member)| {
                        [structure, &last(&member, &IN_PART.to_string())].join(PATH)
                    })
                    .collect(),
                documented
                    .iter()
                    .filter_map(|name| name.split_once(PATH))
                    .map(|(of, field)| [of, &last(field, PATH)].join(PATH))
                    .collect(),
            ),
        ]
    }

    /// Returns each place where the headers have an address of the GPU's and the crates of `here` a number, or the other way round.
    ///
    /// C says nothing of it, to which both are one type. A place is a field, or a method, by how many addresses it takes.
    pub(crate) fn addresses_differing(&self, here: &Here<'_>) -> Found {
        let interfaces = Interfaces::of_every_api();
        let entries: BTreeMap<String, &[Member]> = here
            .tables()
            .into_iter()
            .flat_map(|table| {
                self.entries_of(table)
                    .into_iter()
                    .map(move |(entry, function)| (key(table, &entry), function))
            })
            .collect();
        let methods = interfaces
            .traits
            .iter()
            .flat_map(|(name, read)| {
                read.methods
                    .iter()
                    .map(move |method| (key(&interface_of(name), &method.name), method))
            })
            .filter_map(|(place, method)| {
                let theirs = entries
                    .get(&place)?
                    .iter()
                    .skip(1)
                    .filter(|member| member.ty == ADDRESS_TO_THE_HEADERS)
                    .count();
                Some((
                    place,
                    method
                        .parameters
                        .iter()
                        .filter(|(_, ty)| ty.is_an_address())
                        .count(),
                    theirs,
                ))
            });
        let fields = here
            .layouts
            .iter()
            .copied()
            .flatten()
            .flat_map(|(name, ..)| {
                let ours = fields_of(&interfaces, name);
                self.members_of(name).into_iter().filter_map(move |member| {
                    let (_, ty) = ours
                        .iter()
                        .find(|(field, _)| letters(field) == letters(&member.name))?;
                    Some((
                        part_of(name, &member.name),
                        usize::from(ty.is_an_address()),
                        usize::from(member.ty == ADDRESS_TO_THE_HEADERS),
                    ))
                })
            });
        let mut found = Found::default();
        methods
            .chain(fields)
            .filter(|(_, ours, theirs)| ours != theirs)
            .for_each(|(place, ours, theirs)| {
                found.say(
                    &place,
                    &format!("{ours} and {theirs}"),
                    Said::AddressOtherwise,
                )
            });
        found
    }

    /// Returns each structure of the crates of `here` whose fields stand in another order than the header declares them in.
    ///
    /// The fields both have are compared, by their names: which there are is held by the lists, and where each lies by the layouts.
    pub(crate) fn orders_differing(&self, here: &Here<'_>) -> Found {
        let interfaces = Interfaces::of_every_api();
        let mut found = Found::default();
        for structure in here.aliases.iter().flat_map(|alias| structures_of(alias)) {
            let ours: Vec<String> = fields_of(&interfaces, structure)
                .iter()
                .map(|(field, _)| letters(field))
                .collect();
            let declared = self
                .structures
                .get(split(&self.resolved(structure)).0)
                .into_iter()
                .flatten();
            let theirs: Vec<String> = declared
                .map(|member| letters(&member.name))
                .filter(|member| ours.contains(member))
                .collect();
            if ours
                .iter()
                .filter(|field| theirs.contains(field))
                .ne(theirs.iter())
            {
                found.say(structure, "", Said::InAnotherOrder);
            }
        }
        found
    }

    /// Returns what is wrong of the types that `given` says the functions and fields of `here` have, each by its documented path.
    pub(crate) fn types_differing(
        &self,
        here: &Here<'_>,
        given: &BTreeMap<String, String>,
    ) -> Found {
        let enumerations: BTreeMap<&str, &str> = here
            .aliases
            .iter()
            .flat_map(|alias| enumerations_of(alias))
            .collect();
        // (A set of flags is an enumeration here, whatever number the headers have for it.)
        let ours = |ty: &str| {
            let resolved = self.resolved(ty);
            if enumerations.contains_key(split(ty).0)
                && !self.enumerations.contains_key(split(&resolved).0)
            {
                ty.to_string()
            } else {
                resolved
            }
        };
        let mut found = Found::default();
        let mut unsigned: BTreeSet<&str> = BTreeSet::new();
        let mut hold = |place: &str, ty: &str, header: &Member| {
            let (ty, theirs) = (
                type_with(split(ty).0, &split(ty).1),
                self.resolved(&header.ty),
            );
            if ty != header.ty && ours(&ty) != theirs {
                found.say(
                    place,
                    &format!("{ty} and {}", header.ty),
                    Said::TypeOtherwise,
                );
            }
            if theirs.starts_with(UNSIGNED) {
                unsigned.extend(
                    enumerations
                        .get_key_value(split(&ty).0)
                        .map(|(name, _)| *name),
                );
            }
        };
        let entries = here.tables().into_iter().flat_map(|table| {
            self.entries_of(table)
                .into_iter()
                .map(move |(entry, function)| ([table, &entry].join(PATH), function, true))
        });
        let exports = here
            .aliases
            .iter()
            .flat_map(|alias| exports_of(alias))
            .filter_map(|export| {
                Some((
                    export.to_string(),
                    self.functions.get(export)?.as_slice(),
                    false,
                ))
            });
        for (place, function, is_a_method) in entries.chain(exports) {
            let Some(types) = given.get(&place) else {
                continue;
            };
            // (The object it is called on is the first thing a method takes, after what it returns.)
            let theirs = function
                .iter()
                .enumerate()
                .filter(|(at, _)| !is_a_method || *at != 1);
            for (ty, (at, member)) in types.split(COMMA).zip(theirs) {
                // (What has no name is told by its place, and what is returned as that.)
                let name = if at == 0 {
                    RETURNED.to_string()
                } else if member.name.is_empty() {
                    at.to_string()
                } else {
                    member.name.clone()
                };
                hold(&part_of(&place, name), ty, member);
            }
        }
        for structure in here.aliases.iter().flat_map(|alias| structures_of(alias)) {
            for member in self.members_of(structure) {
                let place = part_of(structure, &member.name);
                match given.get(&place) {
                    Some(ty) => hold(&place, ty, &member),
                    None => hold(&place, "", &member),
                }
            }
        }
        // An enumeration is an `int` to the compiler Windows has, and a set of flags the unsigned number the headers pass it as.
        for (enumeration, integer) in &enumerations {
            if (*integer == std::any::type_name::<u32>()) != unsigned.contains(enumeration) {
                found.say(enumeration, integer, Said::OfAnotherInteger);
            }
        }
        found
    }
}

#[cfg(test)]
#[path = "declared_tests.rs"]
mod declared_tests;
