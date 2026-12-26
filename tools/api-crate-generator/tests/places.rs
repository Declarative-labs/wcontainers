//! Checks every text by which the generated crates name a method, an export or a kind against the metadata's own names.
//!
//! The reference shares no code with the generator: the metadata's names, read here from Windows.Win32.winmd with
//! Microsoft's reader, and the Rust names the code itself calls. The `names` modules each hold the metadata's texts; each method a recorder or hostile implementation implements logs only its own interface's method;
//! each call of the conformance suites is labeled with the method it calls and the kind of the object it calls it on, and
//! each count it limits is a parameter of that method; each case of the hostile C caller names the table entry its C
//! calls, by the entry's place in the COM table. A Rust method `create_texture_1d` is the metadata's `CreateTexture1D`:
//! the same letters, case and underscores aside. The crates are those the generator writes. It needs `GAC_WINMD` (the pinned
//! metadata), and fails when asked for without it.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;
use std::process::{Command, Stdio};

use windows_metadata::{ParamAttributes, Type};
use windows_metadata::reader::{HasAttributes, TypeCategory, TypeIndex};

/// Each API's folder, the alias its code names its crate by, and the prefix of its interfaces' names before its traits'.
const APIS: [(&str, &str, &str); 5] = [
    ("component-object-model", "component_object_model", "I"),
    ("direct3d-common", "direct3d_common", "ID3D"),
    ("directx-graphics-infrastructure", "directx_graphics_infrastructure", "IDXGI"),
    ("direct3d-11", "direct3d_11", "ID3D11"),
    ("direct3d-12", "direct3d_12", "ID3D12"),
];

/// The namespaces of the metadata the APIs' interfaces and exports are read from, each by the start of its name.
const NAMESPACES: [&str; 3] = ["Windows.Win32.Graphics.Direct3D", "Windows.Win32.Graphics.Dxgi", "Windows.Win32.System.Com"];

/// A method as the metadata gives it: its name and its parameters' names.
type MetadataMethod = (String, Vec<String>);

/// The metadata's interfaces, each by name with its base and its own methods in table order, and its exports.
struct Metadata {
    interfaces: BTreeMap<String, (Option<String>, Vec<MetadataMethod>)>,
    exports: Vec<MetadataMethod>,
    /// The names each parameter's type holds, by the method's place and the parameter's place in it.
    held: BTreeMap<(String, usize), Vec<String>>,
    /// Each parameter that points at a pointer, by the method's place and the parameter's place in it.
    deep: BTreeSet<(String, usize)>,
    /// The parameters each method and export writes through (`Out`), by its place: bit n for parameter n.
    written: BTreeMap<String, u32>,
    /// The parameters of those that each point at one value, or one count given and written: none at an array or at bytes.
    single: BTreeMap<String, u32>,
    /// The names the type each method answers holds, by its place.
    answered: BTreeMap<String, Vec<String>>,
    /// The structures of fields of their own: none that is a C typedef of a number or a handle.
    of_fields: BTreeSet<String>,
    /// Each parameter marked as an interface pointer handed out (`ComOutPtr`), by the method's place and its name.
    handed_out: BTreeSet<(String, String)>,
    /// The names the fields of each structure hold.
    structures: BTreeMap<String, Vec<String>>,
    /// The interface each API's interface.rs documents a trait for, by the API's alias and the trait's name.
    documented: BTreeMap<(String, String), String>,
}

impl Metadata {
    fn read(winmd: &str) -> Metadata {
        let index = TypeIndex::read(winmd).expect("the pinned metadata reads");
        let mut interfaces = BTreeMap::new();
        let mut exports = Vec::new();
        let (mut held, mut deep, mut handed_out, mut structures) = (BTreeMap::new(), BTreeSet::new(), BTreeSet::new(), BTreeMap::new());
        let (mut written, mut single, mut answered, mut of_fields) = (BTreeMap::new(), BTreeMap::new(), BTreeMap::new(), BTreeSet::new());
        for def in index.types() {
            let namespace = def.namespace();
            if !NAMESPACES.iter().any(|wanted| namespace.starts_with(wanted)) {
                continue;
            }
            let methods = def
                .methods()
                .map(|method| (method.name().to_string(), method.params().filter(|param| param.sequence() > 0).map(|param| param.name().to_string()).collect()))
                .collect();
            let library = def.name() == "Apis";
            for method in def.methods() {
                let place = if library { method.name().to_string() } else { format!("{}::{}", def.name(), method.name()) };
                let signature = method.signature(&[]);
                answered.insert(place.clone(), names_in(&signature.return_type));
                let types = signature.types;
                let marked: Vec<_> = method.params().filter(|param| param.sequence() > 0 && param.flags().contains(ParamAttributes::Out)).collect();
                written.insert(place.clone(), marked.iter().map(|param| 1 << (param.sequence() - 1)).sum());
                let of_one = marked.iter().filter(|param| !["NativeArrayInfoAttribute", "MemorySizeAttribute"].iter().any(|array| param.has_attribute(array)));
                single.insert(place.clone(), of_one.map(|param| 1 << (param.sequence() - 1)).sum());
                handed_out.extend(method.params().filter(|param| param.has_attribute("ComOutPtrAttribute")).map(|param| (place.clone(), param.name().to_string())));
                deep.extend(types.iter().enumerate().filter(|(_, ty)| matches!(ty, Type::PtrMut(_, 2) | Type::PtrConst(_, 2))).map(|(at, _)| (place.clone(), at)));
                held.extend(types.iter().enumerate().map(|(at, ty)| ((place.clone(), at), names_in(ty))));
            }
            if library {
                exports.extend::<Vec<MetadataMethod>>(methods);
                continue;
            }
            if def.category() == TypeCategory::Struct && !def.has_attribute("NativeTypedefAttribute") {
                of_fields.insert(def.name().to_string());
            }
            if def.category() != TypeCategory::Interface {
                structures.insert(def.name().to_string(), def.fields().flat_map(|field| names_in(&field.ty())).collect());
                continue;
            }
            let base = def.interface_impls().next().and_then(|base| match base.interface(&[]) {
                Type::Name(name) => Some(name.name.to_string()),
                _ => None,
            });
            interfaces.entry(def.name().to_string()).or_insert((base, methods));
        }
        Metadata { interfaces, exports, held, deep, written, single, answered, of_fields, handed_out, structures, documented: BTreeMap::new() }
    }

    /// Reads the interface each API's interface.rs documents each trait for (`/// The header's `Interface`` on it).
    fn read_documented(&mut self, tree: &Path) {
        for (folder, alias, _) in APIS {
            let text = std::fs::read_to_string(tree.join("crates").join(folder).join("interface.rs")).unwrap_or_default();
            let mut header = None;
            for line in text.lines() {
                if let Some(rest) = line.strip_prefix("/// The header's `") {
                    header = rest.split('`').next().map(str::to_string);
                } else if let Some(rest) = line.strip_prefix("pub trait ") {
                    let trait_name: String = rest.chars().take_while(char::is_ascii_alphanumeric).collect();
                    if let Some(interface) = header.take() {
                        self.documented.insert((alias.to_string(), trait_name), interface);
                    }
                } else if !line.starts_with("///") && !line.starts_with("#[") && !line.starts_with("    ") && !line.starts_with(')') {
                    header = None;
                }
            }
        }
    }

    /// Returns the interface the trait `trait_name` of the API of alias `alias` stands for.
    ///
    /// It is the interface interface.rs documents the trait for, when its name ends with the trait's; else the API's prefix
    /// and the trait's name; else the one interface whose name ends with the trait's and shares the prefix's first three
    /// letters (DXGI's `GraphicsAnalysis` is the header's `IDXGraphicsAnalysis`).
    fn interface_of(&self, alias: &str, trait_name: &str) -> String {
        if let Some(documented) = self.documented.get(&(alias.to_string(), trait_name.to_string()))
            && documented.ends_with(trait_name)
        {
            return documented.clone();
        }
        let prefix = prefix_of(alias).unwrap_or_default();
        let whole = format!("{prefix}{trait_name}");
        if self.interfaces.contains_key(&whole) {
            return whole;
        }
        let start = prefix.get(..3).unwrap_or(prefix);
        let found: Vec<&String> = self.interfaces.keys().filter(|name| name.starts_with(start) && name.ends_with(trait_name) && name.len() > trait_name.len()).collect();
        match found.as_slice() {
            [one] => (*one).clone(),
            _ => whole,
        }
    }

    /// Returns the method `method` of the interface `interface` itself, not of a base.
    fn method(&self, interface: &str, method: &str) -> Option<&MetadataMethod> {
        self.interfaces.get(interface)?.1.iter().find(|(name, _)| name == method)
    }

    /// Returns the export `name`.
    fn export(&self, name: &str) -> Option<&MetadataMethod> {
        self.exports.iter().find(|(export, _)| export == name)
    }

    /// Returns whether an object of `interface` is one the parameter `at` of the method at `place` points at.
    ///
    /// It is of the interface the parameter's type names, itself or through a structure's field, or of one built on it.
    fn takes(&self, place: &str, at: usize, interface: &str) -> bool {
        let named = self.held.get(&(place.to_string(), at)).cloned().unwrap_or_default();
        let fields = named.iter().filter_map(|name| self.structures.get(name)).flatten();
        let wanted: Vec<&String> = named.iter().chain(fields).collect();
        let base = |name: &String| self.interfaces.get(name).and_then(|(base, _)| base.clone());
        std::iter::successors(Some(interface.to_string()), base).any(|name| wanted.contains(&&name))
    }

    /// Returns the parameters the C form of the method or export at `place` writes through: bit n for parameter n.
    ///
    /// A structure a method answers is written through a pointer the caller passes before every other parameter.
    fn written(&self, place: &str) -> Option<u32> {
        let written = *self.written.get(place)?;
        let by_pointer = self.answered.get(place).is_some_and(|names| names.iter().any(|name| self.of_fields.contains(name)));
        Some(if by_pointer { written << 1 | 1 } else { written })
    }

    /// Returns how many entries of a COM table the bases of `interface` take before its own methods.
    fn inherited(&self, interface: &str) -> usize {
        let mut count = 0;
        let mut base = self.interfaces.get(interface).and_then(|(base, _)| base.clone());
        while let Some(name) = base {
            let Some((next, methods)) = self.interfaces.get(&name) else { break };
            count += methods.len();
            base = next.clone();
        }
        count
    }

    /// Returns the entry of a COM table the method `method` of `interface` is at.
    fn entry(&self, interface: &str, method: &str) -> Option<usize> {
        let at = self.interfaces.get(interface)?.1.iter().position(|(name, _)| name == method)?;
        Some(self.inherited(interface) + at)
    }
}

/// Returns whether a Rust name is a metadata name: the same letters and digits, case and underscores aside.
fn same_name(rust: &str, metadata: &str) -> bool {
    rust.replace('_', "").eq_ignore_ascii_case(metadata) && rust.chars().all(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_')
}

/// The prefixes an export's name starts with that its API's top-level trait leaves out (`D3D11CreateDevice` is
/// `create_device`).
const EXPORT_PREFIXES: [&str; 4] = ["D3D11", "D3D12", "D3D10", "DXGI"];

/// Returns whether a Rust name is an export's name, as it is or less the API's prefix (`EXPORT_PREFIXES`).
fn same_export(rust: &str, export: &str) -> bool {
    same_name(rust, export) || EXPORT_PREFIXES.iter().any(|prefix| export.strip_prefix(prefix).is_some_and(|rest| same_name(rust, rest)))
}

/// Returns each API's `names` module, by alias: each constant's text by the constant's name.
fn names_of(tree: &Path) -> BTreeMap<String, BTreeMap<String, String>> {
    let mut all = BTreeMap::new();
    for (folder, alias, _) in APIS {
        let text = std::fs::read_to_string(tree.join("crates").join(folder).join("names.rs")).unwrap_or_default();
        let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
        let mut table = BTreeMap::new();
        for part in text.split("pub const ").skip(1) {
            let Some((name, rest)) = part.split_once(": &str = \"") else { continue };
            let Some((value, _)) = rest.split_once("\";") else { continue };
            table.insert(name.to_string(), value.to_string());
        }
        all.insert(alias.to_string(), table);
    }
    all
}

/// Returns each constant of a `names` module that `text` names (`...alias::names::NAME`), in order.
///
/// Each is the alias (without the `wcontainers_` of a crate's own name) and the constant's name.
fn named_in(text: &str) -> Vec<(String, String)> {
    let mut found = Vec::new();
    let mut from = 0;
    while let Some(at) = text[from..].find("::names::") {
        let at = from + at;
        let before = &text[..at];
        let alias_start = before.rfind(|character: char| !(character.is_ascii_alphanumeric() || character == '_')).map_or(0, |at| at + 1);
        let alias = before[alias_start..].trim_start_matches("wcontainers_").to_string();
        let after = &text[at + "::names::".len()..];
        let name: String = after.chars().take_while(|character| character.is_ascii_uppercase() || character.is_ascii_digit() || *character == '_').collect();
        found.push((alias, name));
        from = at + "::names::".len();
    }
    found
}

/// Returns the interface prefix of the API whose code names it `alias`.
fn prefix_of(alias: &str) -> Option<&'static str> {
    APIS.iter().find(|(_, known, _)| *known == alias).map(|(_, _, prefix)| *prefix)
}

/// Returns every call of an API trait's method `text` makes (`alias::Trait::method(`): the alias, the trait, the method.
fn trait_calls(text: &str) -> Vec<(String, String, String)> {
    let mut found = Vec::new();
    for (_, alias, _) in APIS {
        let mut rest = text;
        let opening = format!("{alias}::");
        while let Some(at) = rest.find(&opening) {
            let after = &rest[at + opening.len()..];
            rest = after;
            let preceding = text.len() - rest.len() - opening.len();
            if preceding > 0 && text[..preceding].ends_with(|character: char| character.is_ascii_alphanumeric() || character == '_') {
                continue;
            }
            let trait_name: String = after.chars().take_while(char::is_ascii_alphanumeric).collect();
            if !trait_name.starts_with(|character: char| character.is_ascii_uppercase()) {
                continue;
            }
            let Some(method_part) = after[trait_name.len()..].strip_prefix("::") else { continue };
            let method: String = method_part.chars().take_while(|character| character.is_ascii_lowercase() || character.is_ascii_digit() || *character == '_').collect();
            if !method.is_empty() && method_part[method.len()..].trim_start().starts_with('(') {
                found.push((alias.to_string(), trait_name, method));
            }
        }
    }
    found
}

/// What the test found: how many sites it held to the metadata, and each that differs.
#[derive(Default)]
struct Found {
    held: BTreeMap<&'static str, usize>,
    wrong: Vec<String>,
}

impl Found {
    fn hold(&mut self, what: &'static str, right: bool, wrong: impl FnOnce() -> String) {
        *self.held.entry(what).or_default() += 1;
        if !right {
            self.wrong.push(wrong());
        }
    }
}

/// Holds each `names` module's every text to the metadata's.
///
/// A text is a method of the interface it names, an export, or a kind of a trait of its API's interface.
fn hold_names(metadata: &Metadata, names: &BTreeMap<String, BTreeMap<String, String>>, tree: &Path, found: &mut Found) {
    for (folder, alias, _) in APIS {
        let interface = std::fs::read_to_string(tree.join("crates").join(folder).join("interface.rs")).unwrap_or_default();
        for (name, text) in &names[alias] {
            match text.split_once("::") {
                Some((kind_alias, kind)) if kind_alias.starts_with(|character: char| character.is_ascii_lowercase()) => {
                    let right = prefix_of(kind_alias).is_some() && (kind_alias != alias || interface.contains(&format!("pub trait {kind}:")) || interface.contains(&format!("pub trait {kind} ")));
                    found.hold("names: a kind", right, || format!("{alias}::names::{name} = {text}: no trait of that name"));
                }
                Some((interface_name, method)) => {
                    found.hold("names: a method", metadata.method(interface_name, method).is_some(), || format!("{alias}::names::{name} = {text}: no such method in the metadata"));
                }
                None => found.hold("names: an export", metadata.export(text).is_some(), || format!("{alias}::names::{name} = {text}: no such export in the metadata")),
            }
        }
    }
}

/// Returns each method `text` implements of a trait of an API: the trait's path, the method's name and its body.
fn implemented(text: &str) -> Vec<(String, String, String)> {
    let mut found: Vec<(String, String, String)> = Vec::new();
    let mut lines = text.lines();
    while let Some(line) = lines.next() {
        if !line.starts_with("impl") {
            continue;
        }
        // The header, to its opening brace (formatted over several lines when long).
        let mut header = line.trim().to_string();
        while !header.ends_with('{') && !header.ends_with("{}") {
            let Some(next) = lines.next() else { return found };
            header.push(' ');
            header.push_str(next.trim());
        }
        // An implementation of a trait of no methods (`{}`) holds none.
        let Some((before_for, _)) = header.split_once(" for ").filter(|_| !header.ends_with("{}")) else { continue };
        let path = before_for.split_whitespace().last().unwrap_or_default().split('<').next().unwrap_or_default();
        let known = path.split_once("::").is_some_and(|(alias, _)| prefix_of(alias).is_some());
        // Each method of the block, to the block's end.
        for line in lines.by_ref().take_while(|line| *line != "}").filter(|_| known) {
            if let Some(rest) = line.strip_prefix("    fn ") {
                let rust: String = rest.chars().take_while(|character| character.is_ascii_alphanumeric() || *character == '_').collect();
                found.push((path.to_string(), rust, String::new()));
            } else if let Some((_, _, body)) = found.last_mut() {
                body.push_str(line);
                body.push('\n');
            }
        }
    }
    found
}

/// Returns the names of the parameters of a method, from after the bracket that opens them, but `self`: each before its type.
fn parameters_named(rest: &str) -> Vec<String> {
    let (mut depth, mut named, mut parameter) = (0_i32, Vec::new(), String::new());
    for character in rest.chars() {
        let closes = ")]}>".contains(character);
        if depth == 0 && (closes || character == ',') {
            named.extend(parameter.split_once(": ").map(|(name, _)| name.trim().to_string()));
            parameter.clear();
            if closes {
                break;
            }
            continue;
        }
        depth += i32::from("([{<".contains(character)) - i32::from(closes);
        parameter.push(character);
    }
    named
}

/// Holds the parameters of each method of an interface to the metadata's, in their order: each is one of its method's, after the one before it.
///
/// (A method leaves out those that say how many a list holds, and those it answers.)
fn hold_interface(metadata: &Metadata, alias: &str, file: &Path, found: &mut Found) {
    let text = std::fs::read_to_string(file).unwrap_or_default();
    // (An export is named by its library's own prefix: `create_device` is D3D11CreateDevice in one, and D3D12CreateDevice in the other.)
    let library = prefix_of(alias).unwrap_or_default().trim_start_matches('I');
    for block in text.split("\npub trait ").skip(1) {
        let trait_name: String = block.chars().take_while(|character| character.is_ascii_alphanumeric()).collect();
        let interface = metadata.interface_of(alias, &trait_name);
        for method in block.split("\n}\n").next().unwrap_or_default().split("\n    fn ").skip(1) {
            let Some((rust, rest)) = method.split_once('(') else { continue };
            let of_the_interface = metadata.interfaces.get(&interface).and_then(|(_, methods)| methods.iter().find(|(name, _)| same_name(rust, name)));
            let Some((name, parameters)) = of_the_interface.or_else(|| metadata.exports.iter().find(|(name, _)| same_name(rust, name) || name.strip_prefix(library).is_some_and(|name| same_name(rust, name)))) else {
                found.hold("interfaces: a method", false, || format!("{interface}::{rust} is no method"));
                continue;
            };
            let mut left = parameters.iter();
            for parameter in parameters_named(rest) {
                let plain = parameter.trim_end_matches('_');
                let is_it = |name: &&String| [name.as_str(), name.trim_start_matches('p')].iter().any(|name| same_name(plain, name));
                let right = left.by_ref().any(|name| is_it(&name));
                found.hold("interfaces: a parameter in its order", right, || format!("{interface}::{name}: {parameter} is none of the parameters after the one before it, of {parameters:?}"));
            }
        }
    }
}

/// Holds each method a recorder or hostile implementation implements to naming only its own place in its body.
///
/// Its place is its own interface's method of its own name, or, for an export of an API's top-level trait, that export.
fn hold_implementation(metadata: &Metadata, names: &BTreeMap<String, BTreeMap<String, String>>, file: &Path, found: &mut Found) {
    let Ok(text) = std::fs::read_to_string(file) else { return };
    let shown = file.display().to_string();
    for (path, rust, body) in implemented(&text) {
        let (alias, trait_name) = path.split_once("::").unwrap_or_default();
        let interface = metadata.interface_of(alias, trait_name);
        let is_interface = metadata.interfaces.contains_key(&interface);
        for (used_alias, constant) in named_in(&body) {
            let Some(named) = names.get(&used_alias).and_then(|table| table.get(&constant)) else {
                found.hold("implementations: a name", false, || format!("{shown}: {path}::{rust} names {used_alias}::names::{constant}, in no names module"));
                continue;
            };
            match named.split_once("::") {
                Some((kind_alias, _)) if kind_alias.starts_with(|character: char| character.is_ascii_lowercase()) => {}
                Some((named_interface, named_method)) => {
                    found.hold("implementations: a method's place", is_interface && named_interface == interface && same_name(&rust, named_method), || format!("{shown}: {path}::{rust} (the metadata's {interface}) logs {named}"));
                }
                None => found.hold("implementations: an export's place", !is_interface && same_export(&rust, named), || format!("{shown}: {path}::{rust} logs {named}")),
            }
        }
    }
}

/// Returns the interface of the newest version of the kind `kind` of the API of alias `alias`, by its library's declaration.
fn newest_of(metadata: &Metadata, tree: &Path, alias: &str, kind: &str) -> Option<String> {
    let (folder, ..) = APIS.iter().find(|(_, known, _)| *known == alias)?;
    let text = std::fs::read_to_string(tree.join("crates").join(folder).join("interface.rs")).ok()?;
    let bound = text.split(&format!("\n    type {kind}: ")).nth(1)?;
    let trait_name: String = bound.chars().take_while(char::is_ascii_alphanumeric).collect();
    Some(metadata.interface_of(alias, &trait_name))
}

/// Holds each object the calling glue takes from the system to the version of its kind the header says is handed out.
///
/// An object handed out as an older interface is asked for the newest (`from_owned_older`): its own table may end before the
/// newest one's methods. One handed out as the newest is taken as it is (`from_owned`).
fn hold_adoptions(metadata: &Metadata, tree: &Path, own: &str, file: &Path, found: &mut Found) {
    let Ok(text) = std::fs::read_to_string(file) else { return };
    for (path, rust, body) in implemented(&text) {
        let (alias, trait_name) = path.split_once("::").unwrap_or_default();
        let interface = metadata.interface_of(alias, trait_name);
        let place = match metadata.interfaces.get(&interface) {
            Some((_, methods)) => methods.iter().find(|(method, _)| same_name(&rust, method)).map(|(method, _)| format!("{interface}::{method}")),
            None => metadata.exports.iter().find(|(export, _)| same_export(&rust, export)).map(|(export, _)| export.clone()),
        };
        let place = place.unwrap_or_default();
        let body: String = body.split_whitespace().collect();
        for (at, taken) in body.match_indices("::from_owned") {
            // `SystemBuffer::<A>::from_owned(`, or another API's `x_direct::SystemBuffer::<A>::from_owned(`.
            let of = body[..at].trim_end_matches(|character: char| character.is_ascii_alphanumeric() || "<>:".contains(character));
            let (of, before) = (&body[of.len()..at], of);
            let Some(kind) = of.split("System").nth(1).and_then(|rest| rest.split("::").next()) else { continue };
            let alias = if of.starts_with("::") { before.rsplit(|character: char| !(character.is_ascii_alphanumeric() || character == '_')).next().unwrap_or_default().trim_end_matches("_direct") } else { own };
            let Some(newest) = newest_of(metadata, tree, alias, kind) else { continue };
            let versions: Vec<String> = std::iter::successors(Some(newest.clone()), |name| metadata.interfaces.get(name).and_then(|(base, _)| base.clone())).collect();
            // The last parameter that names a version of the kind is the one the object comes through.
            let handed: Option<&String> = (0..).map_while(|parameter| metadata.held.get(&(place.clone(), parameter))).filter_map(|named| named.iter().find(|name| versions.contains(name))).last();
            let Some(handed) = handed else { continue };
            let older = body[at + taken.len()..].starts_with("_older(");
            found.hold("calling glue: an object's version", older == (*handed != newest), || format!("{place} hands out {handed} of {newest}, taken as {}", if older { "an older one" } else { "the newest" }));
        }
    }
}

/// Holds what the serving glue says the header promises of each pointer it writes one value through.
///
/// `ComOutPtr`, where it says so and only there (an entry that only refuses, which writes null, claims no more than `Out`);
/// and a pointer where the parameter is so marked, names an interface or points at a pointer, else a value.
fn hold_promises(metadata: &Metadata, file: &Path, found: &mut Found) {
    let Ok(text) = std::fs::read_to_string(file) else { return };
    let mut place = ("", "");
    for line in text.lines().map(str::trim) {
        if let Some((_, reason)) = line.split_once("reason = \"") {
            place = reason.split_once(", as the header").and_then(|(of, _)| of.split_once(": ")).unwrap_or_default();
        }
        let Some((marks, holds)) = line.strip_prefix("// SAFETY: the metadata's `").and_then(|rest| rest.split_once("` is ")).filter(|(param, _)| *param == place.1).and_then(|(_, rest)| rest.split_once(": one ")) else { continue };
        let Some((pointer, _)) = holds.split_once(" to write") else { continue };
        let (of, param) = (place.0.to_string(), place.1.to_string());
        let marked = metadata.handed_out.contains(&(of.clone(), param.clone()));
        let method = of.split_once("::").map_or_else(|| metadata.export(&of), |(interface, method)| metadata.method(interface, method));
        let at = method.and_then(|(_, params)| params.iter().position(|name| *name == param)).unwrap_or(usize::MAX);
        let object = metadata.held.get(&(of.clone(), at)).is_some_and(|names| names.iter().any(|name| metadata.interfaces.contains_key(name))) || metadata.deep.contains(&(of.clone(), at));
        found.hold("serving glue: a promise's marks", marks == if marked && pointer != "pointer" { "`Out` and `ComOutPtr`" } else { "`Out`" }, || format!("{of}: {param} is said to be {marks}"));
        found.hold("serving glue: a promise's value", pointer.ends_with("pointer") == (marked || object) && ["interface pointer", "pointer", "value of this size", "descriptor handle (a SIZE_T)", "GPU descriptor handle (a UINT64)"].contains(&pointer), || format!("{of}: {param} is said to be one {pointer}"));
    }
}

/// Holds each call of a hostile implementation's drive (`drive_where`) to the interface or export it is wanted by.
///
/// A block notes the method it calls (`// Interface::Method on Kind`, or the export) and asks `wanted` by the interface's
/// constant of the file's own (`const NAME: &str = "Interface";`) or by the export's in its `names` module; the call it
/// makes is that method's, by the trait it calls it through.
fn hold_hostile_drive(metadata: &Metadata, names: &BTreeMap<String, BTreeMap<String, String>>, file: &Path, found: &mut Found) {
    let Ok(text) = std::fs::read_to_string(file) else { return };
    let shown = file.display().to_string();
    let mut own = BTreeMap::new();
    for line in text.lines() {
        let Some(rest) = line.strip_prefix("const ") else { continue };
        let Some((name, value)) = rest.split_once(": &str = \"") else { continue };
        own.insert(name.to_string(), value.trim_end_matches("\";").to_string());
    }
    let Some(start) = text.find("pub fn drive_where(") else { return };
    let body = &text[start..start + text[start..].find("\n}\n").unwrap_or(0)];
    for block in body.split("\n    // ").skip(1) {
        let note = block.lines().next().unwrap_or_default();
        let place = note.split(" on ").next().unwrap_or_default();
        let Some(asked) = block.split("if wanted(").nth(1).and_then(|rest| rest.split(')').next()) else { continue };
        let wanted = match named_in(asked).first() {
            Some((alias, constant)) => names.get(alias).and_then(|table| table.get(constant)).cloned(),
            None => own.get(asked.trim()).cloned(),
        }
        .unwrap_or_default();
        let calls = trait_calls(block);
        match place.split_once("::") {
            Some((interface, method)) => {
                found.hold("hostile drive: a wanted interface", wanted == interface, || format!("{shown}: the call of {place} is wanted by {wanted}"));
                let right = calls.iter().any(|(alias, trait_name, rust)| metadata.interface_of(alias, trait_name) == interface && same_name(rust, method));
                found.hold("hostile drive: a call's method", right, || format!("{shown}: the call noted {place} calls {calls:?}"));
            }
            None => {
                let right = wanted == place && calls.iter().any(|(_, _, rust)| same_export(rust, place));
                found.hold("hostile drive: a wanted export", right, || format!("{shown}: the call of {place} is wanted by {wanted} and calls {calls:?}"));
            }
        }
    }
}

/// Holds each call of a conformance suite's drives to its label, and each count it limits to the method's parameters.
///
/// A label names the method a call calls (`Interface::Method`, by the trait it calls it through) and the kind of the object
/// it calls it on; each count the limit drive limits, and each in its table of limits, is a parameter of that method.
fn hold_suite(metadata: &Metadata, names: &BTreeMap<String, BTreeMap<String, String>>, file: &Path, found: &mut Found) {
    let Ok(text) = std::fs::read_to_string(file) else { return };
    let shown = file.display().to_string();
    let resolve = |(alias, constant): &(String, String)| names.get(alias).and_then(|table| table.get(constant)).cloned();
    // The kind of each object the suite holds (`kN: Held<<A as alias::Top>::Kind>`), the declaration read with its
    // spaces and line breaks taken out of the type.
    let mut kinds = BTreeMap::new();
    let declared = text.split("struct Objects<").nth(1).and_then(|rest| rest.split("\n}\n").next()).unwrap_or_default();
    let declared = declared.split_whitespace().collect::<Vec<_>>().join(" ").replace("< ", "<").replace(", >", ">").replace(" >", ">");
    for field in declared.split(" k").skip(1) {
        let Some((number, ty)) = field.split_once(": Held<<A as ") else { continue };
        let ty = ty.split(">,").next().unwrap_or_default();
        let Some((top, kind)) = ty.split_once(">::") else { continue };
        let Some((alias, _)) = top.split_once("::") else { continue };
        if number.chars().all(|character| character.is_ascii_digit()) {
            kinds.insert(format!("o.k{number}"), format!("{alias}::{kind}"));
        }
    }
    // A count limited: a parameter of the method (`count Name`, the text to a colon or the end).
    // A count or a range by the parameter's name in the metadata (`count NumBuffers`, `range NumRTVs`), a field by its path
    // from the parameter's Rust name (`field desc.vs.shader_bytecode`: `desc` is `pDesc`, its Hungarian prefix aside).
    let hold_count = |found: &mut Found, place: &str, what: &str| {
        let method = place.split_once("::").map_or_else(|| metadata.export(place), |(interface, method)| metadata.method(interface, method));
        let parameters = method.map(|(_, parameters)| parameters.clone()).unwrap_or_default();
        let right = match what.split_once(' ') {
            Some(("count" | "range", rest)) => {
                let parameter = rest.split([':', ' ']).next().unwrap_or_default();
                parameters.iter().any(|name| name == parameter)
            }
            Some(("field", rest)) => {
                let first = rest.split(['.', ':', ' ']).next().unwrap_or_default();
                parameters.iter().any(|name| same_name(first, name.trim_start_matches(|character: char| character.is_ascii_lowercase())))
            }
            _ => false,
        };
        found.hold("suites: a count limited", right, || format!("{shown}: {place} limits {what}, no parameter of the method"));
    };
    let lines: Vec<&str> = text.lines().collect();
    let mut in_drive = false;
    let mut block: Vec<&str> = Vec::new();
    let mut blocks: Vec<String> = Vec::new();
    for line in &lines {
        if line.starts_with("fn drive<") || line.starts_with("fn drive_limits<") {
            in_drive = true;
            continue;
        }
        if !in_drive {
            continue;
        }
        if *line == "}" {
            in_drive = false;
            blocks.push(block.join("\n"));
            block.clear();
            continue;
        }
        if line.starts_with("    // ") && !block.is_empty() {
            blocks.push(block.join("\n"));
            block.clear();
        }
        block.push(line);
    }
    for block in blocks.iter().filter(|block| block.starts_with("    // ")) {
        let named = named_in(block);
        let calls = trait_calls(block);
        let calls_method = |interface: &str, method: &str| calls.iter().any(|(alias, trait_name, rust)| prefix_of(alias).is_some() && metadata.interface_of(alias, trait_name) == interface && same_name(rust, method));
        let calls_export = |export: &str| calls.iter().any(|(_, _, rust)| same_export(rust, export));
        if let Some(limited) = block.find("limit_label(") {
            // A call of the limit drive: `limit_label(alias::names::PLACE, "what")`.
            let Some(place) = named_in(&block[limited..]).first().and_then(resolve) else {
                found.hold("suites: a limit's label", false, || format!("{shown}: a limit call names no place: {}", block.lines().next().unwrap_or_default()));
                continue;
            };
            let what = block[limited..].split('"').nth(1).unwrap_or_default();
            let right = place.split_once("::").map_or_else(|| calls_export(&place), |(interface, method)| calls_method(interface, method));
            found.hold("suites: a limit call's method", right, || format!("{shown}: the limit call labeled {place} calls {calls:?}"));
            hold_count(found, &place, what);
            continue;
        }
        if block.contains("\"{} on {}") {
            let (Some(place), Some(kind)) = (named.first().and_then(resolve), named.get(1).and_then(resolve)) else {
                found.hold("suites: a call's label", false, || format!("{shown}: a call's label names no place and kind: {}", block.lines().next().unwrap_or_default()));
                continue;
            };
            let right = place.split_once("::").is_some_and(|(interface, method)| calls_method(interface, method));
            found.hold("suites: a call's method", right, || format!("{shown}: the call labeled {place} calls {calls:?}"));
            let this = block.split("let Some(this) = ").nth(1).map(|rest| rest.split(".as_ref()").next().unwrap_or_default().trim());
            if let Some(this) = this {
                let held = kinds.get(this).cloned().unwrap_or_default();
                found.hold("suites: a call's kind", held == kind, || format!("{shown}: the call labeled {place} on {kind} is made on {this}, of {held}"));
            }
        } else if let Some(export) = named.first().and_then(resolve) {
            found.hold("suites: an export call", calls_export(&export), || format!("{shown}: the call labeled {export} calls {calls:?}"));
        }
    }
    // The table of limits: `(alias::names::PLACE, "what", ...)`, each row's count a parameter of its method.
    if let Some(start) = text.find("const LIMITS: ") {
        let rows = &text[start..start + text[start..].find("\n];").unwrap_or(0)];
        for row in rows.split("    (").skip(1) {
            let Some(place) = named_in(row).first().and_then(resolve) else { continue };
            let what = row.split('"').nth(1).unwrap_or_default();
            hold_count(found, &place, what);
        }
    }
}

/// Returns the names a type holds, behind its pointers and arrays.
fn names_in(ty: &Type) -> Vec<String> {
    match ty {
        Type::Name(name) => vec![name.name.to_string()],
        Type::PtrMut(inner, _) | Type::PtrConst(inner, _) => names_in(inner),
        Type::Array(inner) | Type::ArrayFixed(inner, _) => names_in(inner),
        _ => Vec::new(),
    }
}

/// Returns the interfaces of caller.c's table of interface ids, whose rows note each interface's name, in order.
fn interfaces_listed(c: &str) -> Vec<&str> {
    let ids = c.split("static const uint8_t IIDS[INTERFACES][16] = {").nth(1).and_then(|rest| rest.split("};").next()).unwrap_or_default();
    ids.lines().filter_map(|line| line.split("/* ").nth(1)?.strip_suffix(" */")).collect()
}

/// Holds the C caller to asking for each interface of each API it asks for any of, and to a case for each of its own methods.
///
/// `called` is the methods caller.c's cases note.
fn hold_reached(metadata: &Metadata, c: &str, called: &BTreeSet<&str>, shown: &str, found: &mut Found) {
    let asked = interfaces_listed(c);
    for ((alias, _), interface) in &metadata.documented {
        if !metadata.documented.iter().any(|((of, _), interface)| of == alias && asked.contains(&interface.as_str())) {
            continue;
        }
        found.hold("caller: an interface asked for", asked.contains(&interface.as_str()), || format!("{shown}: {interface} is never asked for"));
        for (method, _) in metadata.interfaces.get(interface).map(|(_, methods)| methods.as_slice()).unwrap_or_default() {
            found.hold("caller: a method's case", called.contains(format!("{interface}::{method}").as_str()), || format!("{shown}: {interface}::{method} is never called"));
        }
    }
}

/// Holds the pointers each case and export is passed null at to those the header says it writes through.
///
/// They are caller.c's masks (`CASE_OUTS`, `EXPORT_OUTS`), each of a call the glue serves (caller.rs `GLUED`), and none of any other.
fn hold_outs(metadata: &Metadata, rust: &str, c: &str, cases: &[Option<String>], shown: &str, found: &mut Found) {
    let words = |text: &str, table: &str, opened: &str, closed: char| -> Vec<String> {
        let row = text.split(table).nth(1).and_then(|rest| rest.split_once(opened)).and_then(|(_, rest)| rest.split(closed).next()).unwrap_or_default();
        row.split(',').map(|word| word.trim().to_string()).filter(|word| !word.is_empty()).collect()
    };
    let glued: Vec<bool> = words(rust, "pub const GLUED: [bool; ", "= [", ']').iter().map(|word| word == "true").collect();
    let masks: Vec<Option<u32>> = ["static const uint32_t CASE_OUTS[", "static const uint32_t EXPORT_OUTS["]
        .iter()
        .flat_map(|table| words(c, table, "= {", '}'))
        .map(|word| u32::from_str_radix(word.trim_start_matches("0x").trim_end_matches('u'), 16).ok())
        .collect();
    let exports = c.split("static void call_export(").nth(1).unwrap_or_default().lines().filter_map(|line| Some(line.trim().strip_prefix("case ")?.split_once(": { /* ")?.1.trim_end_matches(" */").to_string()));
    let places: Vec<String> = cases.iter().map(|case| case.clone().unwrap_or_default()).chain(exports).collect();
    found.hold("caller: a mask of outs for each call", places.len() == glued.len() && masks.len() == glued.len(), || format!("{shown}: {} calls, {} masks, {} glued or not", places.len(), masks.len(), glued.len()));
    // Each call that can fail is checked to leave zeros at each of those that is one value, and at no other.
    let calls = c.split("static void call_slot(").nth(1).unwrap_or_default();
    let calls: Vec<&str> = calls.split(": { /* ").skip(1).map(|call| call.split("\n    }\n").next().unwrap_or_default()).collect();
    found.hold("caller: a call's text", calls.len() == places.len(), || format!("{shown}: {} calls' texts, {} calls", calls.len(), places.len()));
    for ((place, call), glued) in places.iter().zip(&calls).zip(&glued) {
        if *glued && call.contains("int32_t st = ") {
            let checked = call.split("if (!ok && a").skip(1).filter_map(|rest| rest.split(')').next()?.parse::<u32>().ok()).map(|at| 1 << at).sum();
            found.hold("caller: the outs of a failed call", metadata.single.get(place) == Some(&checked), || format!("{shown}: {place} is checked to leave zeros at {checked:#x}, not at {:x?}", metadata.single.get(place)));
        }
    }
    // The comparing sweep keeps every byte of each out of a fixed size: as many as the call has room for, but of the memory
    // a Map lends, which is the lending's own.
    for (place, call) in places.iter().zip(&calls).filter(|(place, _)| *place != "ID3D11DeviceContext::Map") {
        let room = call.split("uint8_t *a").skip(1).filter_map(|rest| rest.split_once(" = out_bytes_fixed(s, ")).filter_map(|(at, rest)| Some((at.parse::<u32>().ok()?, rest.split(')').next()?.parse::<u64>().ok()?)));
        let kept = call.split("note_out(s, ").skip(1).filter_map(|rest| {
            let mut words = rest.split(')').next()?.split(", ");
            Some((words.next()?.parse::<u32>().ok()?, words.nth(1)?.parse::<u64>().ok()?))
        });
        let (room, kept): (BTreeSet<_>, BTreeSet<_>) = (room.collect(), kept.collect());
        found.hold("caller: the bytes compared of an out", room == kept, || format!("{shown}: {place} keeps {kept:?} (parameter, bytes) of {room:?}"));
    }
    for ((place, mask), glued) in places.iter().zip(masks).zip(glued) {
        let written = if glued { metadata.written(place) } else { Some(0) };
        found.hold("caller: a call's outs", mask.is_some() && written == mask, || format!("{shown}: {place} is passed null at {mask:x?}, and writes through {written:x?}"));
    }
}

/// Holds each object caller.c passes, or takes back, to an interface the parameter it stands at is of.
///
/// `held_kind(s, N)`, `held_kind_polite(s, N, ..)` and `adopt(s, .., N)` name an interface by its number: its place in caller.c's
/// table of interface ids, whose rows note each interface's name. Each stands in a line of the argument `aP`, parameter P.
fn hold_objects(metadata: &Metadata, c: &str, shown: &str, found: &mut Found) {
    let interfaces = interfaces_listed(c);
    let digits = |text: &str| -> Option<usize> { text[..text.find(|character: char| !character.is_ascii_digit()).unwrap_or(text.len())].parse().ok() };
    let mut place = "";
    for line in c.lines().map(str::trim) {
        if let Some((_, note)) = line.strip_prefix("case ").and_then(|rest| rest.split_once(": { /* ")) {
            place = note.trim_end_matches(" */");
        }
        let numbers = ["held_kind(s, ", "held_kind_polite(s, "].iter().flat_map(|call| line.split(call).skip(1)).filter_map(digits);
        let adopted = line.split("adopt(s, ok ? ").nth(1).and_then(|rest| digits(rest.rsplit(", ").next().unwrap_or_default()));
        let parameter = line.match_indices('a').find_map(|(at, _)| digits(&line[at + 1..]));
        let (Some(parameter), true) = (parameter, !place.is_empty()) else { continue };
        for number in numbers.chain(adopted) {
            let interface = interfaces.get(number).copied().unwrap_or_default();
            found.hold("caller: an object's interface", metadata.takes(place, parameter, interface), || format!("{shown}: {place} passes at parameter {parameter} an object of {interface}"));
        }
    }
}

/// Holds each case of the hostile C caller to the table entry caller.c's case of that number calls.
///
/// A case (`CASES`, by its place in caller.rs) names the method at that entry of the COM table of the interface it names,
/// and caller.c's own note of it. Each case `UNREACHABLE` names is a case. The interfaces, methods and outs left out are held by
/// `hold_reached` and `hold_outs`.
fn hold_caller(metadata: &Metadata, names: &BTreeMap<String, BTreeMap<String, String>>, folder: &Path, found: &mut Found) {
    let (Ok(rust), Ok(c)) = (std::fs::read_to_string(folder.join("caller.rs")), std::fs::read_to_string(folder.join("caller.c"))) else { return };
    let shown = folder.display().to_string();
    let Some(start) = rust.find("pub const CASES: ") else { return };
    let table = &rust[start..start + rust[start..].find("\n];").unwrap_or(0)];
    let cases: Vec<Option<String>> = table
        .lines()
        .skip(1)
        .map(|line| {
            let named = named_in(line);
            match named.first() {
                Some((alias, constant)) => names.get(alias).and_then(|table| table.get(constant)).cloned(),
                None => line.trim().trim_end_matches(',').strip_prefix('"').and_then(|text| text.strip_suffix('"')).map(str::to_string),
            }
        })
        .collect();
    // caller.c's table cases, by number: its note and the entry it calls (`(*(void ***)right)[ENTRY]`).
    let mut entries = BTreeMap::new();
    let lines: Vec<&str> = c.lines().collect();
    for (at, line) in lines.iter().enumerate() {
        let Some(rest) = line.trim().strip_prefix("case ") else { continue };
        let Some((number, note)) = rest.split_once(": { /* ") else { continue };
        let Ok(number) = number.parse::<usize>() else { continue };
        let note = note.trim_end_matches(" */").to_string();
        let called = lines[at + 1..].iter().take_while(|next| !next.trim().starts_with("case ")).find_map(|next| next.split("(*(void ***)right)[").nth(1).and_then(|rest| rest.split(']').next()).and_then(|entry| entry.parse::<usize>().ok()));
        if let Some(entry) = called {
            entries.insert(number, (note, entry));
        }
    }
    hold_objects(metadata, &c, &shown, found);
    let called: BTreeSet<&str> = entries.values().map(|(note, _): &(String, usize)| note.as_str()).collect();
    hold_reached(metadata, &c, &called, &shown, found);
    hold_outs(metadata, &rust, &c, &cases, &shown, found);
    for (number, (note, entry)) in &entries {
        let named = cases.get(*number).cloned().flatten().unwrap_or_default();
        found.hold("caller: a case's name", &named == note, || format!("{shown}: case {number} is named {named}, caller.c notes {note}"));
        let right = note.split_once("::").and_then(|(interface, method)| metadata.entry(interface, method)) == Some(*entry);
        found.hold("caller: a case's table entry", right, || format!("{shown}: case {number} ({note}) calls entry {entry}"));
    }
    found.hold("caller: every table case read", entries.len() == cases.iter().flatten().filter(|text| text.contains("::")).count(), || format!("{shown}: {} table cases in caller.c, {} named in CASES", entries.len(), cases.len()));
    if let Some(start) = rust.find("pub const UNREACHABLE: ") {
        let rows = &rust[start..start + rust[start..].find("\n];").unwrap_or(0)];
        for (alias, constant) in named_in(rows) {
            let text = names.get(&alias).and_then(|table| table.get(&constant)).cloned().unwrap_or_default();
            found.hold("caller: an unreachable case", cases.iter().any(|case| case.as_deref() == Some(text.as_str())), || format!("{shown}: UNREACHABLE names {text}, no case"));
        }
    }
}

#[test]
#[ignore = "needs GAC_WINMD"]
fn every_place_is_named_as_the_metadata_names_it() {
    let winmd = std::env::var_os("GAC_WINMD").expect("GAC_WINMD (the pinned metadata) must be set");
    let mut metadata = Metadata::read(&winmd.to_string_lossy());
    let out = std::env::temp_dir().join(format!("gac-places-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&out);
    let run = Command::new(env!("CARGO_BIN_EXE_api-crate-generator")).arg("generate").arg(&winmd).arg("direct3d-glue").arg(&out).stdout(Stdio::null()).stderr(Stdio::null()).status().expect("the generator runs");
    assert!(run.success(), "the generator fails: {run}");
    let tree = out.as_path();
    metadata.read_documented(tree);
    let names = names_of(tree);
    let mut found = Found::default();
    hold_names(&metadata, &names, tree, &mut found);
    for (folder, alias, _) in APIS {
        let root = tree.join("crates").join(folder);
        hold_interface(&metadata, alias, &root.join("interface.rs"), &mut found);
        hold_adoptions(&metadata, tree, alias, &root.join("implementation/direct/call.rs"), &mut found);
        hold_promises(&metadata, &root.join("implementation/direct/serve.rs"), &mut found);
        hold_implementation(&metadata, &names, &root.join("implementation/recorder/recorder.rs"), &mut found);
        hold_implementation(&metadata, &names, &root.join("implementation/hostile/hostile.rs"), &mut found);
        hold_hostile_drive(&metadata, &names, &root.join("implementation/hostile/hostile.rs"), &mut found);
        hold_suite(&metadata, &names, &root.join("conformance/suite.rs"), &mut found);
        hold_caller(&metadata, &names, &root.join("implementation/direct/tests/c_caller"), &mut found);
    }
    let _ = std::fs::remove_dir_all(&out);
    for (what, count) in &found.held {
        println!("HELD {what}: {count}");
    }
    for wrong in &found.wrong {
        println!("WRONG {wrong}");
    }
    for what in ["interfaces: a parameter in its order", "names: a method", "names: an export", "names: a kind", "implementations: a method's place", "implementations: an export's place", "suites: a call's method", "suites: a call's kind", "suites: an export call", "suites: a limit call's method", "suites: a count limited", "hostile drive: a wanted interface", "hostile drive: a call's method", "hostile drive: a wanted export", "caller: a case's name", "caller: a case's table entry", "caller: an object's interface", "caller: an interface asked for", "caller: a method's case", "caller: a mask of outs for each call", "caller: a call's outs", "caller: a call's text", "caller: the outs of a failed call", "caller: the bytes compared of an out", "calling glue: an object's version", "serving glue: a promise's marks", "serving glue: a promise's value"] {
        assert!(found.held.get(what).is_some_and(|count| *count > 0), "nothing held for {what}");
    }
    assert_eq!(found.wrong, Vec::<String>::new(), "a place is named otherwise than the metadata names it");
}
