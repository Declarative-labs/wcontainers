//! Reads a Khronos registry (gl.xml, egl.xml).
//!
//! It reads the commands with their parameters' C types and attributes, the enumerants with the groups they belong to,
//! the features and the extensions.

use std::collections::{BTreeMap, BTreeSet};

use crate::cheader::{POINTER, RETURN};

/// What an element or an attribute of a registry holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tag {
    /// The parameter that counts a pointer's elements.
    Length,
    /// A parameter's registry type.
    PointedType,
    /// A name, and what a require block or an extension names.
    Name,
    /// What a feature or an extension requires.
    Require,
    /// The one API an element is for.
    Api,
    /// One command, inside a require block and inside the commands.
    Command,
    /// One enumerant, inside a require block and inside the enumerants.
    Enumerant,
    /// Every command.
    Commands,
    /// A command's return type and name.
    Prototype,
    /// One parameter of a command.
    Param,
    /// A block of enumerants.
    Enumerants,
    /// An enumerant's value.
    Value,
    /// Whether an enumerant's value is unsigned or 64-bit.
    Type,
    /// The groups an enumerant belongs to.
    Group,
    /// One version of an API.
    Feature,
    /// A feature's version.
    Number,
    /// Every extension.
    Extensions,
    /// One extension.
    Extension,
    /// The APIs an extension is defined for.
    Supported,
}

/// Each element's and attribute's name in the registry (the Khronos registry's schema, `registry.rnc`).
const TAGS: [(Tag, &str); 19] = [
    (Tag::Length, "len"),
    (Tag::PointedType, "ptype"),
    (Tag::Name, "name"),
    (Tag::Require, "require"),
    (Tag::Api, "api"),
    (Tag::Command, "command"),
    (Tag::Enumerant, "enum"),
    (Tag::Commands, "commands"),
    (Tag::Prototype, "proto"),
    (Tag::Param, "param"),
    (Tag::Enumerants, "enums"),
    (Tag::Value, "value"),
    (Tag::Type, "type"),
    (Tag::Group, "group"),
    (Tag::Feature, "feature"),
    (Tag::Number, "number"),
    (Tag::Extensions, "extensions"),
    (Tag::Extension, "extension"),
    (Tag::Supported, "supported"),
];

/// Returns what the element `node` holds; none for a text and for an element this reader does not read.
fn tag_of(node: roxmltree::Node<'_, '_>) -> Option<Tag> {
    TAGS.iter().find(|(_, name)| node.has_tag_name(*name)).map(|(tag, _)| *tag)
}

/// Returns the attribute of `node` that holds `tag`; none where the registry gives none.
fn attribute<'a>(node: roxmltree::Node<'a, '_>, tag: Tag) -> Option<&'a str> {
    TAGS.iter().find(|(of, _)| *of == tag).and_then(|(_, name)| node.attribute(*name))
}

/// The C qualifier of a value that is only read (C11 6.7.3).
const CONST_QUALIFIER: &str = "const";
/// The mark between two groups of an enumerant.
const GROUP_SEPARATOR: char = ',';
/// The mark between two APIs an extension is defined for.
const API_SEPARATOR: char = '|';
/// The mark between a version's major and minor numbers.
const VERSION_SEPARATOR: char = '.';

/// One parameter, or a command's return (named `return`).
#[derive(Clone, Debug, Default)]
pub struct Param {
    pub name: String,
    /// The registry's `<ptype>`, or the C type written in the text when there is none (`void`, `char`).
    pub ptype: String,
    /// Stars after the type: 0 a value, 1 a pointer, 2 a pointer to pointers.
    pub pointers: usize,
    /// `const` before the type.
    pub is_const: bool,
    /// `const` between the stars (`const GLchar *const*`).
    pub inner_const: bool,
    pub len: Option<String>,
}

#[derive(Clone, Debug, Default)]
pub struct Command {
    pub name: String,
    pub ret: Param,
    pub params: Vec<Param>,
}

#[derive(Clone, Debug)]
pub struct Enumerant {
    /// The value as written (`0x8B31`, `EGL_CAST(EGLint,-1)`).
    pub value: String,
    /// `u` or `ull` when the registry marks the value unsigned or 64-bit.
    pub suffix: Option<String>,
    /// The API the value is for, when the registry gives one value per API.
    pub api: Option<String>,
}

/// What a feature or an extension requires.
#[derive(Clone, Debug, Default)]
pub struct Requires {
    pub commands: BTreeSet<String>,
    pub enums: BTreeSet<String>,
}

#[derive(Clone, Debug)]
pub struct Feature {
    pub api: String,
    pub number: String,
    pub requires: Requires,
}

#[derive(Clone, Debug)]
pub struct Extension {
    pub name: String,
    /// The APIs it is defined for (`gles2|gl`).
    pub supported: BTreeSet<String>,
    pub requires: Requires,
}

#[derive(Debug, Default)]
pub struct Registry {
    pub commands: BTreeMap<String, Command>,
    pub enumerants: BTreeMap<String, Vec<Enumerant>>,
    /// Group name to the enumerants that name it in their `group` attribute.
    pub groups: BTreeMap<String, BTreeSet<String>>,
    pub features: Vec<Feature>,
    pub extensions: Vec<Extension>,
}

fn param_of(node: roxmltree::Node<'_, '_>) -> Param {
    let mut param = Param {
        len: attribute(node, Tag::Length).map(str::to_string),
        ..Param::default()
    };
    let mut before_type = String::new();
    let mut after_type = String::new();
    let mut seen_type = false;
    for child in node.children() {
        match tag_of(child) {
            Some(Tag::PointedType) => {
                param.ptype = child.text().unwrap_or_default().to_string();
                seen_type = true;
            }
            Some(Tag::Name) => param.name = child.text().unwrap_or_default().to_string(),
            None if child.is_text() => {
                let text = child.text().unwrap_or_default();
                if seen_type || !param.name.is_empty() {
                    after_type.push_str(text);
                } else {
                    before_type.push_str(text);
                }
            }
            _ => {}
        }
    }
    // The declaration but its name (C11 6.7.6.1): before its first `*` the type and the pointee's qualifiers, after it each
    // pointer's. With no `<ptype>` (`const void *pixels`, `const char *procname`), the C type is in the text.
    let text = if seen_type { format!("{before_type} {} {after_type}", param.ptype) } else { before_type };
    let (pointee, pointers) = text.split_once(POINTER).unwrap_or((text.as_str(), ""));
    let pointee_words = words(pointee);
    if !seen_type {
        param.ptype = pointee_words.iter().rev().find(|w| **w != CONST_QUALIFIER).map(|w| w.to_string()).unwrap_or_default();
    }
    param.is_const = pointee_words.contains(&CONST_QUALIFIER);
    param.inner_const = words(pointers).contains(&CONST_QUALIFIER);
    param.pointers = text.matches(POINTER).count();
    param
}

/// Returns the words of a declaration's `text`, split at spaces and stars.
fn words(text: &str) -> Vec<&str> {
    text.split(|c: char| c.is_whitespace() || c == POINTER).filter(|w| !w.is_empty()).collect()
}

fn requires_of(node: roxmltree::Node<'_, '_>, api: &str) -> Requires {
    let mut requires = Requires::default();
    for require in node.children().filter(|c| tag_of(*c) == Some(Tag::Require)) {
        // A require block for one API only applies to that API.
        if attribute(require, Tag::Api).is_some_and(|a| a != api) {
            continue;
        }
        for item in require.children() {
            let Some(name) = attribute(item, Tag::Name) else { continue };
            match tag_of(item) {
                Some(Tag::Command) => {
                    requires.commands.insert(name.to_string());
                }
                Some(Tag::Enumerant) => {
                    requires.enums.insert(name.to_string());
                }
                _ => {}
            }
        }
    }
    requires
}

/// Reads a registry file; `api` is the API whose per-API requires and values are taken (`gles2`, `egl`).
pub fn read(text: &str, api: &str) -> Result<Registry, String> {
    let document = roxmltree::Document::parse(text).map_err(|error| error.to_string())?;
    let mut registry = Registry::default();
    for top in document.root_element().children() {
        match tag_of(top) {
            Some(Tag::Commands) => {
                for command in top.children().filter(|c| tag_of(*c) == Some(Tag::Command)) {
                    let Some(proto) = command.children().find(|c| tag_of(*c) == Some(Tag::Prototype)) else { continue };
                    let mut ret = param_of(proto);
                    let name = std::mem::replace(&mut ret.name, RETURN.to_string());
                    let params = command.children().filter(|c| tag_of(*c) == Some(Tag::Param)).map(param_of).collect();
                    registry.commands.insert(name.clone(), Command { name, ret, params });
                }
            }
            Some(Tag::Enumerants) => {
                for item in top.children().filter(|c| tag_of(*c) == Some(Tag::Enumerant)) {
                    let (Some(name), Some(value)) = (attribute(item, Tag::Name), attribute(item, Tag::Value)) else { continue };
                    registry.enumerants.entry(name.to_string()).or_default().push(Enumerant {
                        value: value.to_string(),
                        suffix: attribute(item, Tag::Type).map(str::to_string),
                        api: attribute(item, Tag::Api).map(str::to_string),
                    });
                    for group in attribute(item, Tag::Group).unwrap_or_default().split(GROUP_SEPARATOR).filter(|g| !g.is_empty()) {
                        registry.groups.entry(group.to_string()).or_default().insert(name.to_string());
                    }
                }
            }
            Some(Tag::Feature) => {
                let feature_api = attribute(top, Tag::Api).unwrap_or_default().to_string();
                registry.features.push(Feature {
                    requires: requires_of(top, &feature_api),
                    api: feature_api,
                    number: attribute(top, Tag::Number).unwrap_or_default().to_string(),
                });
            }
            Some(Tag::Extensions) => {
                for extension in top.children().filter(|c| tag_of(*c) == Some(Tag::Extension)) {
                    let supported: BTreeSet<String> =
                        attribute(extension, Tag::Supported).unwrap_or_default().split(API_SEPARATOR).map(str::to_string).collect();
                    registry.extensions.push(Extension {
                        name: attribute(extension, Tag::Name).unwrap_or_default().to_string(),
                        requires: requires_of(extension, api),
                        supported,
                    });
                }
            }
            _ => {}
        }
    }
    Ok(registry)
}

impl Registry {
    /// Adds another registry's commands, values, groups and extensions (ANGLE's own extensions beside gl.xml).
    ///
    /// A command or value both name fails.
    pub fn merge(&mut self, other: Registry) -> Result<(), String> {
        for (name, command) in other.commands {
            if self.commands.insert(name.clone(), command).is_some() {
                return Err(format!("{name} is in both registries"));
            }
        }
        for (name, values) in other.enumerants {
            if self.enumerants.contains_key(&name) {
                return Err(format!("{name} is in both registries"));
            }
            self.enumerants.insert(name, values);
        }
        for (group, members) in other.groups {
            self.groups.entry(group).or_default().extend(members);
        }
        self.extensions.extend(other.extensions);
        Ok(())
    }

    /// Returns the value of an enumerant for this API: the one marked for it, else the one marked for none.
    pub fn value(&self, name: &str, api: &str) -> Option<&Enumerant> {
        let all = self.enumerants.get(name)?;
        all.iter().find(|e| e.api.as_deref() == Some(api)).or_else(|| all.iter().find(|e| e.api.is_none()))
    }

    /// Returns the extensions of this API that require a command, by name.
    pub fn extensions_of(&self, command: &str, api: &str) -> Vec<String> {
        self.extensions
            .iter()
            .filter(|e| e.supported.contains(api) && e.requires.commands.contains(command))
            .map(|e| e.name.clone())
            .collect()
    }

    /// Says whether a feature of this API up to a version requires a command.
    pub fn in_core(&self, command: &str, api: &str, up_to: &str) -> bool {
        self.features.iter().any(|f| f.api == api && version_at_most(&f.number, up_to) && f.requires.commands.contains(command))
    }
}

/// Says whether the version `number` is at most `up_to`, as `3.0` is at most `3.2`.
pub fn version_at_most(number: &str, up_to: &str) -> bool {
    // The major and minor numbers, any part after them dropped; a missing or unreadable one counts as the lowest.
    let parse = |text: &str| -> (u32, u32) {
        let (major, rest) = text.split_once(VERSION_SEPARATOR).unwrap_or((text, ""));
        let minor = rest.split_once(VERSION_SEPARATOR).map_or(rest, |(minor, _)| minor);
        (major.parse().unwrap_or(u32::MIN), minor.parse().unwrap_or(u32::MIN))
    };
    parse(number) <= parse(up_to)
}

#[cfg(test)]
mod made_up_registries {
    use super::{read, version_at_most};

    /// Checks that an enumerant's groups are its `group` attribute split at commas, and none gives no group.
    #[test]
    fn an_enumerants_groups_are_its_comma_separated_names() {
        let text = "<registry><enums><enum name=\"GL_A\" value=\"1\" group=\"First,Second\"/><enum name=\"GL_B\" value=\"2\"/></enums></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        let groups: Vec<(&str, Vec<&str>)> = registry.groups.iter().map(|(group, names)| (group.as_str(), names.iter().map(String::as_str).collect())).collect();
        assert_eq!(groups, vec![("First", vec!["GL_A"]), ("Second", vec!["GL_A"])]);
    }

    /// Checks that a parameter's declaration is its own text and its type's: a comment or another element adds nothing.
    #[test]
    fn a_parameters_declaration_is_its_text_and_its_type() {
        let text = "<registry><commands><command><proto>void <name>glMade</name></proto><param>const <ptype>GLint</ptype> *<!-- ** --><other>**</other><name>values</name></param></command></commands></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        let param = &registry.commands["glMade"].params[0];
        assert_eq!((param.name.as_str(), param.ptype.as_str(), param.pointers, param.is_const), ("values", "GLint", 1, true));
    }

    /// Checks that a value is the one of the API asked for, else the one marked for none.
    #[test]
    fn a_value_is_the_one_of_its_api() {
        let text = "<registry><enums><enum name=\"GL_A\" value=\"1\" api=\"gl\"/><enum name=\"GL_A\" value=\"2\" api=\"gles2\"/><enum name=\"GL_B\" value=\"3\" api=\"gl\"/><enum name=\"GL_B\" value=\"4\"/></enums></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        assert_eq!(registry.value("GL_A", "gles2").map(|value| value.value.as_str()), Some("2"));
        assert_eq!(registry.value("GL_A", "gl").map(|value| value.value.as_str()), Some("1"));
        assert_eq!(registry.value("GL_B", "gles2").map(|value| value.value.as_str()), Some("4"));
    }

    /// Checks that a require block marked for one API counts only for that API.
    ///
    /// An extension's blocks count for the API the registry is read for; a feature's for the feature's own API.
    #[test]
    fn a_require_block_of_one_api_counts_only_for_that_api() {
        let text = "<registry><feature api=\"gl\" number=\"1.0\"><require api=\"gl\"><command name=\"glFeatureGl\"/></require><require api=\"gles2\"><command name=\"glFeatureEs\"/></require><require><command name=\"glFeatureAll\"/></require></feature><extensions><extension name=\"GL_X_made\" supported=\"gl|gles2\"><require><command name=\"glBoth\"/></require><require api=\"gl\"><command name=\"glOnlyGl\"/><enum name=\"GL_ONLY_GL\"/></require><require api=\"gles2\"><command name=\"glOnlyEs\"/><enum name=\"GL_ONLY_ES\"/></require></extension></extensions></registry>";
        let made = ["GL_X_made".to_string()];
        for (api, other) in [("gles2", "gl"), ("gl", "gles2")] {
            let registry = read(text, api).expect("the made-up registry reads");
            assert_eq!(registry.extensions_of("glBoth", api), made, "{api}");
            assert_eq!(registry.extensions_of(if api == "gl" { "glOnlyGl" } else { "glOnlyEs" }, api), made, "{api}");
            assert_eq!(registry.extensions_of(if other == "gl" { "glOnlyGl" } else { "glOnlyEs" }, api), Vec::<String>::new(), "{api}");
            let enums: Vec<&str> = registry.extensions[0].requires.enums.iter().map(String::as_str).collect();
            assert_eq!(enums, [if api == "gl" { "GL_ONLY_GL" } else { "GL_ONLY_ES" }], "{api}");
            // The feature is OpenGL's whatever API is read: its blocks for OpenGL and for every API count.
            assert!(registry.in_core("glFeatureGl", "gl", "1.0"), "{api}");
            assert!(registry.in_core("glFeatureAll", "gl", "1.0"), "{api}");
            assert!(!registry.in_core("glFeatureEs", "gl", "1.0"), "{api}");
            assert!(!registry.in_core("glFeatureEs", "gles2", "1.0"), "{api}");
        }
    }

    /// Checks that a parameter is const by the word before its type, also after white space, and the return's name.
    #[test]
    fn a_parameter_is_const_by_the_word_before_its_type() {
        let text = "<registry><commands><command><proto>void <name>glMade</name></proto><param>\n  const <ptype>GLuint</ptype> *<name>read</name></param><param><ptype>GLuint</ptype> *<name>written</name></param></command></commands></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        let params: Vec<(&str, bool, usize)> = registry.commands["glMade"].params.iter().map(|param| (param.name.as_str(), param.is_const, param.pointers)).collect();
        assert_eq!(params, [("read", true, 1), ("written", false, 1)]);
        // The prototype gives the command its name, and its return is named `return`.
        let made = &registry.commands["glMade"];
        assert_eq!((made.name.as_str(), made.ret.name.as_str(), made.ret.ptype.as_str()), ("glMade", crate::cheader::RETURN, crate::c_types::VOID));
        // With no `<ptype>`, the type is the last word of the text that is no `const`, wherever the `const` stands.
        let text = "<registry><commands><command><proto>void <name>eglMade</name></proto><param>const char *const <name>names</name></param></command></commands></registry>";
        let registry = read(text, "egl").expect("the made-up registry reads");
        let names = &registry.commands["eglMade"].params[0];
        assert_eq!((names.ptype.as_str(), names.is_const, names.pointers), (crate::c_types::CHAR, true, 1));
        // With no `<ptype>`, only a first word `const` makes the pointee const, every `*` is a level of pointer, and the
        // type is the last word that is no `const`.
        let text = "<registry><commands><command><proto>void <name>eglOther</name></proto><param>char *const <name>a</name></param><param>const void **<name>b</name></param><param>struct wl_display *<name>c</name></param></command></commands></registry>";
        let registry = read(text, "egl").expect("the made-up registry reads");
        let params: Vec<(&str, &str, bool, usize)> = registry.commands["eglOther"].params.iter().map(|param| (param.name.as_str(), param.ptype.as_str(), param.is_const, param.pointers)).collect();
        assert_eq!(params, [("a", crate::c_types::CHAR, false, 1), ("b", crate::c_types::VOID, true, 2), ("c", "wl_display", false, 1)]);
    }

    /// Checks that with a `<ptype>`, the stars after the type count the pointer levels.
    ///
    /// A `const` among them is an inner const, while the pointee is const only by a `const` before the type.
    #[test]
    fn a_typed_parameters_stars_and_inner_const_are_read_after_its_type() {
        let text = "<registry><commands><command><proto>void <name>glMade</name></proto><param><ptype>GLuint</ptype> *const *<name>a</name></param><param>const <ptype>GLuint</ptype> **<name>b</name></param></command></commands></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        let params: Vec<(&str, bool, usize, bool)> = registry.commands["glMade"].params.iter().map(|param| (param.name.as_str(), param.is_const, param.pointers, param.inner_const)).collect();
        assert_eq!(params, [("a", false, 2, true), ("b", true, 2, false)]);
    }

    /// Checks that a `const` before the first `*` makes the pointee const and one after it a pointer.
    ///
    /// The `const` may stand before or after the type, with or without a `<ptype>`; a longer word holding `const` is none.
    #[test]
    fn a_const_before_the_first_star_is_the_pointee_s_and_after_it_a_pointer_s() {
        let text = "<registry><commands><command><proto>void <name>glMade</name></proto><param>volatile const <ptype>GLuint</ptype> *<name>a</name></param><param><ptype>GLuint</ptype> const *<name>b</name></param><param>char const *<name>c</name></param><param>const void *const*<name>d</name></param><param>struct constants *<name>e</name></param><param>const <ptype>GLuint</ptype> <name>f</name></param></command></commands></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        let params: Vec<(&str, &str, bool, usize, bool)> = registry.commands["glMade"].params.iter().map(|param| (param.name.as_str(), param.ptype.as_str(), param.is_const, param.pointers, param.inner_const)).collect();
        assert_eq!(params, [("a", "GLuint", true, 1, false), ("b", "GLuint", true, 1, false), ("c", crate::c_types::CHAR, true, 1, false), ("d", crate::c_types::VOID, true, 2, true), ("e", "constants", false, 1, false), ("f", "GLuint", true, 0, false)]);
    }

    /// Checks that what follows a parameter's name is no part of its type, where the type is plain text.
    #[test]
    fn a_length_after_the_name_is_no_part_of_the_type() {
        let text = "<registry><commands><command><proto>void <name>glMade</name></proto><param>const char <name>a</name>[4]</param></command></commands></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        let [param] = registry.commands["glMade"].params.as_slice() else { panic!("one parameter") };
        assert_eq!((param.name.as_str(), param.ptype.as_str(), param.is_const, param.pointers), ("a", crate::c_types::CHAR, true, 0));
    }

    /// Checks that versions are compared by major number, then minor number.
    #[test]
    fn a_version_is_compared_major_then_minor() {
        assert!(version_at_most("3.0", "3.0"));
        assert!(version_at_most("2.0", "3.0"));
        assert!(version_at_most("3.0", "3.2"));
        assert!(!version_at_most("3.1", "3.0"));
        assert!(!version_at_most("4.0", "3.2"));
        // A version with no minor number is its major one's first; a part after the minor number is dropped.
        assert!(version_at_most("3", "3.0"));
        assert!(!version_at_most("3.1", "3"));
        assert!(!version_at_most("3.2.0", "3.1"));
        assert!(version_at_most("3.1.9", "3.1"));
        assert!(!version_at_most("12.0", "3.0"));
        // A version of one number is that major version, and an unreadable number counts as the lowest.
        assert!(!version_at_most("2", "1.5"));
        assert!(version_at_most("x.5", "0.9"));
        let text = "<registry><feature api=\"gles2\" number=\"3.1\"><require><command name=\"glLater\"/></require></feature></registry>";
        let registry = read(text, "gles2").expect("the made-up registry reads");
        assert!(!registry.in_core("glLater", "gles2", "3.0"));
        // A version of two digits is later than one of one, by its number, not its text.
        let tenth = read(&text.replace("3.1", "10.0"), "gles2").expect("the made-up registry reads");
        assert!(!tenth.in_core("glLater", "gles2", "3.2"));
        assert!(tenth.in_core("glLater", "gles2", "10.0"));
        assert!(registry.in_core("glLater", "gles2", "3.1"));
    }
}
