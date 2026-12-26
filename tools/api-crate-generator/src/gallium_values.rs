//! Reads Gallium's declared values from Mesa's headers and writes them as Rust types and constants.
//!
//! These are the declared values of AC8 (the implementations track's "values"): every enumeration of the headers read
//! whose name starts with `pipe_` (and `mesa_shader_stage`, `mesa_prim`), each a type of its own holding its
//! enumerators as associated constants under their C names; the enumerators of the anonymous enumerations and the
//! `PIPE_*` defines with a number for a value, as constants of their own. Each value is the generator's reading of the
//! header's expression; the direct crate's test compares every one with C's own (flat.c's `wc_value`).
//!
//! A field or a parameter that C declares with one of these enumerations takes its type in the trait.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::cheader::{GALLIUM_VALUE_PREFIX, Header};
use crate::gallium::SHADER_STAGE;
use crate::names::WORD_SEPARATOR;
use crate::rust_types;
use crate::undo::FAILURE_SEPARATOR;

/// Enumerations kept besides those named `pipe_*`.
const ALSO: &[&str] = &[SHADER_STAGE, "mesa_prim"];
/// The first word of the name of every enumeration kept, which the Rust type drops.
const KEPT_WORD: &str = "pipe";
/// The start of the name the header reader gives an anonymous enumeration.
const ANONYMOUS_PREFIX: &str = "anonymous ";
/// The path of the trait's values module, before a type's name.
const VALUES_PATH: &str = "values::";
/// The token opening a group (C11 6.5.1).
const GROUP_OPEN: &str = "(";
/// The token closing a group.
const GROUP_CLOSE: &str = ")";
/// The unary minus, and the binary one (C11 6.5.3.3, 6.5.6).
const MINUS: &str = "-";
/// The bitwise complement (C11 6.5.3.3).
const COMPLEMENT: &str = "~";
/// The suffixes of an integer constant: unsigned and long, in either case (C11 6.4.4.1).
const INTEGER_SUFFIXES: [char; 4] = ['u', 'U', 'l', 'L'];
/// The prefixes of a hexadecimal constant (C11 6.4.4.1).
const HEX_PREFIXES: [&str; 2] = ["0x", "0X"];
/// The radix of a hexadecimal constant.
const HEX_RADIX: u32 = 16;
/// The bitwise or (C11 6.5.12).
const OR: &str = "|";
/// The bitwise exclusive or (C11 6.5.11).
const EXCLUSIVE_OR: &str = "^";
/// The bitwise and (C11 6.5.10).
const AND: &str = "&";
/// The left shift (C11 6.5.7).
const SHIFT_LEFT: &str = "<<";
/// The right shift (C11 6.5.7).
const SHIFT_RIGHT: &str = ">>";
/// The addition (C11 6.5.6).
const PLUS: &str = "+";
/// The multiplication (C11 6.5.5).
const TIMES: &str = "*";
/// The binary operators by precedence, loosest first (C11 6.5.5 to 6.5.12).
const LEVELS: [&[&str]; 6] = [&[OR], &[EXCLUSIVE_OR], &[AND], &[SHIFT_LEFT, SHIFT_RIGHT], &[PLUS, MINUS], &[TIMES]];
/// The characters that, doubled, make a shift.
const SHIFT_CHARACTERS: [char; 2] = ['<', '>'];
/// The summary of the values module.
const VALUES_SUMMARY: &str = "//! Gallium's declared values, under their C names: each enumeration of Mesa's headers a type holding its\n//! enumerators, and the anonymous enumerations' enumerators and the `PIPE_*` defines as constants.\n\n";
/// The text before and after a wide loose value's path in the list of values.
const WIDE_CONVERSION: (&str, &str) = ("i64::try_from(wcontainers_gallium::values::", ").unwrap_or(i64::MAX)");
/// The text before and after a narrow loose value's path in the list of values.
const NARROW_CONVERSION: (&str, &str) = ("i64::from(wcontainers_gallium::values::", ")");

/// One enumeration: its C name, its Rust type, the Rust number its values fit, and its enumerators with their values.
pub struct Enumeration {
    pub c: String,
    pub rust: String,
    pub number: &'static str,
    pub values: Vec<(String, i64)>,
}

/// Every value written: the enumerations, and the loose constants (anonymous enumerations' enumerators and defines).
pub struct Values {
    pub enumerations: Vec<Enumeration>,
    pub loose: Vec<(String, i64)>,
    /// Every enumerator and define evaluated, whatever its name (for array lengths).
    pub known: BTreeMap<String, i64>,
}

impl Values {
    /// Returns the type of each field whose comment names its values' prefix (`Header::field_families`).
    ///
    /// The type is the one enumeration every enumerator of which has that prefix; a prefix no enumeration or several
    /// have types nothing.
    pub fn field_types(&self, families: &[(String, String, String)]) -> std::collections::BTreeMap<(String, String), (String, &'static str)> {
        let mut out = std::collections::BTreeMap::new();
        for (structure, field, prefix) in families {
            let matching: Vec<&Enumeration> = self.enumerations.iter().filter(|enumeration| !enumeration.values.is_empty() && enumeration.values.iter().all(|(name, _)| name.starts_with(prefix.as_str()))).collect();
            if let [enumeration] = matching.as_slice() {
                out.insert((structure.clone(), field.clone()), (format!("{VALUES_PATH}{}", enumeration.rust), enumeration.number));
            }
        }
        out
    }

    /// Returns each enumeration's C name with its type in the trait and its number, for `Header::value_types`.
    pub fn types(&self) -> std::collections::BTreeMap<String, (String, &'static str)> {
        self.enumerations.iter().map(|enumeration| (enumeration.c.clone(), (format!("{VALUES_PATH}{}", enumeration.rust), enumeration.number))).collect()
    }
}

/// Reads a C integer expression of the subset the headers use.
///
/// The subset is numbers (decimal, hex, with u, l suffixes), names of enumerators and defines, parentheses, unary `-`
/// and `~`, and `* + - << >> & ^ |`.
struct Expression<'a> {
    tokens: Vec<String>,
    at: usize,
    names: &'a dyn Fn(&str) -> Option<i64>,
}

impl Expression<'_> {
    fn peek(&self) -> Option<&str> {
        self.tokens.get(self.at).map(String::as_str)
    }

    fn next(&mut self) -> Option<String> {
        let token = self.tokens.get(self.at).cloned();
        self.at += 1;
        token
    }

    /// Takes the next token where `wanted` holds for it, else leaves it.
    fn next_if(&mut self, wanted: impl Fn(&str) -> bool) -> Option<String> {
        if self.peek().is_some_and(wanted) { self.next() } else { None }
    }

    fn primary(&mut self) -> Option<i64> {
        let token = self.next()?;
        match token.as_str() {
            GROUP_OPEN => {
                let value = self.or()?;
                (self.next()? == GROUP_CLOSE).then_some(value)
            }
            MINUS => self.primary().map(|value| -value),
            COMPLEMENT => self.primary().map(|value| !value),
            _ if token.starts_with(|c: char| c.is_ascii_digit()) => {
                let digits = token.trim_end_matches(INTEGER_SUFFIXES);
                match HEX_PREFIXES.iter().find_map(|prefix| digits.strip_prefix(prefix)) {
                    Some(hex) => i64::from_str_radix(hex, HEX_RADIX).ok(),
                    None => digits.parse().ok(),
                }
            }
            _ => (self.names)(&token),
        }
    }

    fn binary(&mut self, level: usize) -> Option<i64> {
        if level == LEVELS.len() {
            return self.primary();
        }
        let mut value = self.binary(level + 1)?;
        while let Some(operator) = self.next_if(|token| LEVELS[level].contains(&token)) {
            let right = self.binary(level + 1)?;
            value = match operator.as_str() {
                OR => value | right,
                EXCLUSIVE_OR => value ^ right,
                AND => value & right,
                SHIFT_LEFT => value.checked_shl(u32::try_from(right).ok()?)?,
                SHIFT_RIGHT => value.checked_shr(u32::try_from(right).ok()?)?,
                PLUS => value.checked_add(right)?,
                MINUS => value.checked_sub(right)?,
                _ => value.checked_mul(right)?,
            };
        }
        Some(value)
    }

    fn or(&mut self) -> Option<i64> {
        self.binary(usize::MIN)
    }
}

/// Splits an expression into its tokens: names and numbers, `<<` and `>>`, and every other character but white space.
fn tokens(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut characters = text.chars().peekable();
    while let Some(c) = characters.next() {
        if c.is_whitespace() {
            continue;
        }
        if c.is_ascii_alphanumeric() || c == WORD_SEPARATOR {
            let mut word = c.to_string();
            while let Some(next) = characters.next_if(|next| next.is_ascii_alphanumeric() || *next == WORD_SEPARATOR) {
                word.push(next);
            }
            out.push(word);
        } else if SHIFT_CHARACTERS.contains(&c) && characters.next_if_eq(&c).is_some() {
            out.push(format!("{c}{c}"));
        } else {
            out.push(c.to_string());
        }
    }
    out
}

/// Evaluates `text` with `names` for the names it uses; None where any part is outside the subset.
fn evaluate(text: &str, names: &dyn Fn(&str) -> Option<i64>) -> Option<i64> {
    let mut expression = Expression { tokens: tokens(text), at: usize::MIN, names };
    let value = expression.or()?;
    (expression.at == expression.tokens.len()).then_some(value)
}

/// Returns the Rust name of a C enumeration: `pipe_compare_func` gives `CompareFunc`, the first word `pipe` dropped.
fn rust_name(c: &str) -> String {
    c.split_once(WORD_SEPARATOR)
        .filter(|(first, _)| *first == KEPT_WORD)
        .map_or(c, |(_, rest)| rest)
        .split(WORD_SEPARATOR)
        .filter(|word| !word.is_empty())
        .map(|word| {
            let mut letters = word.chars();
            letters.next().map(|first| first.to_ascii_uppercase().to_string() + letters.as_str()).unwrap_or_default()
        })
        .collect()
}

/// Evaluates every value of the headers; the names whose expression is outside the subset are listed in the error.
pub fn collect(header: &Header) -> Result<Values, String> {
    // Every enumerator's value first (each may name an earlier one or a define), then the defines on demand.
    let mut known: BTreeMap<String, i64> = BTreeMap::new();
    let mut failures = Vec::new();
    let define = |name: &str, known: &BTreeMap<String, i64>| -> Option<i64> {
        // `within`: the defines being evaluated around this one; a define naming one of them is a loop, of no value.
        fn resolve(name: &str, header: &Header, known: &BTreeMap<String, i64>, within: &[&str]) -> Option<i64> {
            if let Some(value) = known.get(name) {
                return Some(*value);
            }
            let text = header.define_texts.get(name)?;
            if within.contains(&name) {
                return None;
            }
            let within: Vec<&str> = within.iter().copied().chain([name]).collect();
            evaluate(text, &|inner| resolve(inner, header, known, &within))
        }
        resolve(name, header, known, &[])
    };
    let mut enumerations = Vec::new();
    let mut loose = Vec::new();
    for (name, enumerators) in &header.enumerators {
        let kept = name.split_once(WORD_SEPARATOR).is_some_and(|(first, _)| first == KEPT_WORD) || ALSO.contains(&name.as_str());
        let anonymous = name.starts_with(ANONYMOUS_PREFIX);
        let mut values = Vec::new();
        let mut last: Option<i64> = None;
        for (enumerator, expression) in enumerators {
            let value = match expression {
                Some(text) => evaluate(text, &|inner| define(inner, &known)),
                // An enumerator with no value is one past the one before it, and the first is zero (C11 6.7.2.2).
                None => Some(last.map_or(i64::default(), |last| last + 1)),
            };
            let Some(value) = value else {
                if kept || (anonymous && enumerator.starts_with(GALLIUM_VALUE_PREFIX)) {
                    failures.push(format!("{name}.{enumerator} = {expression:?}"));
                }
                break;
            };
            known.insert(enumerator.clone(), value);
            last = Some(value);
            values.push((enumerator.clone(), value));
        }
        if kept {
            let number = if values.iter().any(|(_, value)| *value < 0) { rust_types::I32 } else { rust_types::U32 };
            enumerations.push(Enumeration { c: name.clone(), rust: rust_name(name), number, values });
        } else if anonymous {
            loose.extend(values.into_iter().filter(|(enumerator, _)| enumerator.starts_with(GALLIUM_VALUE_PREFIX)));
        }
    }
    for name in header.define_texts.keys().filter(|name| name.starts_with(GALLIUM_VALUE_PREFIX)) {
        if let Some(value) = define(name, &known) {
            loose.push((name.clone(), value));
        }
    }
    // A name both an anonymous enumerator and a define, or defined twice, is written once; Rust's name of each is
    // its C name in upper case (`PIPE_FORMAT_ASTC_4x4` is `PIPE_FORMAT_ASTC_4X4`), which must name one value.
    let mut seen = std::collections::BTreeSet::new();
    loose.retain(|(name, _)| seen.insert(name.clone()));
    for enumeration in &enumerations {
        let mut upper = std::collections::BTreeSet::new();
        for (name, _) in &enumeration.values {
            if !upper.insert(name.to_uppercase()) {
                failures.push(format!("{}.{name}: another enumerator has its name in upper case", enumeration.c));
            }
        }
    }
    for name in header.define_texts.keys() {
        if let Some(value) = define(name, &known) {
            known.insert(name.clone(), value);
        }
    }
    if failures.is_empty() { Ok(Values { enumerations, loose, known }) } else { Err(format!("GALLIUM VALUES FAILED {}:{FAILURE_SEPARATOR}{}", failures.len(), failures.join(FAILURE_SEPARATOR))) }
}

/// Writes the text of `crates/gallium/values.rs`.
pub fn rust(values: &Values, header_line: &str) -> String {
    let mut text = String::from(header_line);
    text.push_str(VALUES_SUMMARY);
    for enumeration in &values.enumerations {
        let _ = writeln!(text, "/// Mesa's `{}`.\n#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]\npub struct {}(pub {});\n", enumeration.c, enumeration.rust, enumeration.number);
        if enumeration.values.is_empty() {
            continue;
        }
        let _ = writeln!(text, "impl {} {{", enumeration.rust);
        for (name, value) in &enumeration.values {
            let _ = writeln!(text, "    /// `{name}`.\n    pub const {}: {} = {}({value});", name.to_uppercase(), enumeration.rust, enumeration.rust);
        }
        let _ = writeln!(text, "}}\n");
    }
    for (name, value) in &values.loose {
        let number = if *value < 0 { rust_types::I64 } else if *value > i64::from(u32::MAX) { rust_types::U64 } else { rust_types::U32 };
        let _ = writeln!(text, "/// `{name}`.\npub const {}: {number} = {value};", name.to_uppercase());
    }
    text
}

/// Writes flat.c's `wc_value`: each value as C computes it, in the order of `rust_list`.
pub fn c_cases(values: &Values) -> String {
    let mut text = String::new();
    let names = values.enumerations.iter().flat_map(|enumeration| enumeration.values.iter().map(|(name, _)| name)).chain(values.loose.iter().map(|(name, _)| name));
    for (at, name) in names.enumerate() {
        let _ = writeln!(text, "        case {at}: return (int64_t){name};");
    }
    text
}

/// Writes flat.rs's `values()`: each value as the trait gives it, with its name.
pub fn rust_list(values: &Values) -> String {
    let mut text = String::new();
    for enumeration in &values.enumerations {
        for (name, _) in &enumeration.values {
            let _ = writeln!(text, "        (\"{name}\", i64::from(wcontainers_gallium::values::{}::{}.0)),", enumeration.rust, name.to_uppercase());
        }
    }
    for (name, value) in &values.loose {
        let rust = name.to_uppercase();
        let conversion = if *value > i64::from(u32::MAX) { format!("{}{rust}{}", WIDE_CONVERSION.0, WIDE_CONVERSION.1) } else { format!("{}{rust}{}", NARROW_CONVERSION.0, NARROW_CONVERSION.1) };
        let _ = writeln!(text, "        (\"{name}\", {conversion}),");
    }
    text
}

#[cfg(test)]
mod tests {
    use super::{Enumeration, Values, collect, evaluate, rust, rust_list, tokens};
    use crate::cheader::read;

    #[test]
    fn expressions_of_the_headers() {
        let names = |name: &str| match name {
            "PIPE_FACE_FRONT" => Some(1),
            "PIPE_FACE_BACK" => Some(2),
            _ => None,
        };
        assert_eq!(evaluate("(PIPE_FACE_FRONT | PIPE_FACE_BACK)", &names), Some(3));
        assert_eq!(evaluate("(1 << 4)", &names), Some(16));
        assert_eq!(evaluate("0x10u", &names), Some(16));
        assert_eq!(evaluate("-1", &names), Some(-1));
        assert_eq!(evaluate("~0 & 0xff", &names), Some(255));
        assert_eq!(evaluate("1 + 2 * 3", &names), Some(7));
        // `&` binds tighter than `^`, and `^` tighter than `|` (C11 6.5.10 to 6.5.12).
        assert_eq!(evaluate("1 | 2 & 0", &names), Some(1));
        assert_eq!(evaluate("1 | 3 ^ 3", &names), Some(1));
        assert_eq!(evaluate("2 ^ 3 & 1", &names), Some(3));
        assert_eq!(evaluate("sizeof(int)", &names), None);
    }

    /// Checks every pair of adjacent precedence levels in both orders, and each level's operators grouping from the left.
    ///
    /// The values are C11 6.5's: each operand pair is chosen so that the other grouping gives another value.
    #[test]
    fn each_level_binds_tighter_than_the_one_before() {
        let names = |_: &str| None;
        let found = [
            "1 ^ 1 | 1", "1 | 1 ^ 1", "1 & 3 ^ 2", "2 ^ 3 & 1", "1 & 1 << 1", "1 << 2 & 3", "3 & 4 >> 1", "4 >> 1 & 1", "1 << 2 + 1", "3 + 1 << 1",
            "8 >> 1 + 1", "2 - 1 << 2", "1 + 2 * 3", "2 * 3 + 1", "1 - 2 * 3", "2 * 3 - 1", "4 >> 1 << 1", "1 << 2 >> 1", "1 << 3 >> 1", "8 >> 2 << 1", "8 - 2 + 1",
        ]
        .map(|text| evaluate(text, &names));
        let expected = [1, 1, 3, 3, 0, 0, 2, 0, 8, 8, 2, 4, 7, 7, -5, 5, 4, 2, 4, 4, 7].map(Some);
        assert_eq!(found, expected);
    }

    /// Checks each operator on operands that tell it from the others, and that `-` groups from the left.
    #[test]
    fn each_operator_is_its_own() {
        let names = |_: &str| None;
        let found = ["5 | 3", "6 ^ 3", "6 & 3", "256 >> 4", "1 << 4", "7 - 2", "7 + 2", "7 * 2", "10 - 3 - 2"].map(|text| evaluate(text, &names));
        assert_eq!(found, [Some(7), Some(5), Some(2), Some(16), Some(16), Some(5), Some(9), Some(14), Some(5)]);
    }

    /// Seconds reading a few short expressions may take before it counts as never ending.
    const READ_SECONDS: u64 = 10;

    /// Checks that reading an expression ends, with its tokens and its value.
    ///
    /// It is read on a thread of its own, so that a reading that never ends fails the test by the time limit.
    #[test]
    fn reading_an_expression_ends() {
        let (sender, receiver) = std::sync::mpsc::channel();
        std::thread::spawn(move || sender.send(["1 + 2", "a_b<<2"].map(|text| (tokens(text), evaluate(text, &|_| Some(1))))));
        let read = receiver.recv_timeout(std::time::Duration::from_secs(READ_SECONDS));
        let expected = [(vec!["1", "+", "2"], Some(3)), (vec!["a_b", "<<", "2"], Some(4))].map(|(tokens, value)| (tokens.into_iter().map(str::to_string).collect::<Vec<_>>(), value));
        assert_eq!(read, Ok(expected));
    }

    /// Checks that each value is told in C and in Rust at one number, and each loose value is of the least type that holds it.
    #[test]
    fn a_value_is_told_at_one_number_in_both_languages() {
        let enumeration = Enumeration { c: "pipe_a".to_string(), rust: "A".to_string(), number: crate::rust_types::U32, values: vec![("PIPE_A_X".to_string(), 0), ("PIPE_A_Y".to_string(), 1)] };
        let loose = [("PIPE_ZERO", 0), ("PIPE_LESS", -1), ("PIPE_MOST", i64::from(u32::MAX)), ("PIPE_WIDE", i64::from(u32::MAX) + 1)].map(|(name, value)| (name.to_string(), value)).to_vec();
        let values = Values { enumerations: vec![enumeration], loose, known: std::collections::BTreeMap::new() };
        let names = ["PIPE_A_X", "PIPE_A_Y", "PIPE_ZERO", "PIPE_LESS", "PIPE_MOST", "PIPE_WIDE"];
        assert_eq!(super::c_cases(&values), names.iter().enumerate().map(|(at, name)| format!("        case {at}: return (int64_t){name};\n")).collect::<String>());
        let listed: Vec<String> = rust_list(&values).lines().filter_map(|line| line.trim().strip_prefix("(\"")?.split('"').next().map(str::to_string)).collect();
        assert_eq!(listed, names);
        let constants: Vec<String> = rust(&values, "").lines().filter(|line| line.starts_with("pub const ")).map(str::to_string).collect();
        assert_eq!(constants, ["pub const PIPE_ZERO: u32 = 0;", "pub const PIPE_LESS: i64 = -1;", "pub const PIPE_MOST: u32 = 4294967295;", "pub const PIPE_WIDE: u64 = 4294967296;"]);
    }

    /// Checks that a field is of the one enumeration all of whose enumerators have its comment's prefix, and of none otherwise.
    ///
    /// `PIPE_A_` names one enumeration, `PIPE_B_` two, `PIPE_C_` one that holds another prefix too; one of no enumerator is no match.
    #[test]
    fn a_field_is_of_the_one_enumeration_of_its_prefix() {
        let enumeration = |rust: &str, names: &[&str]| Enumeration { c: String::new(), rust: rust.to_string(), number: crate::rust_types::U32, values: names.iter().map(|name| (name.to_string(), 0)).collect() };
        let enumerations = vec![enumeration("A", &["PIPE_A_X", "PIPE_A_Y"]), enumeration("B1", &["PIPE_B_X"]), enumeration("B2", &["PIPE_B_Y"]), enumeration("C", &["PIPE_C_X", "PIPE_D_X"]), enumeration(crate::rust_types::NONE_TEXT, &[])];
        let values = Values { enumerations, loose: Vec::new(), known: std::collections::BTreeMap::new() };
        let families = ["a", "b", "c"].map(|field| ("pipe_made".to_string(), field.to_string(), format!("PIPE_{}_", field.to_ascii_uppercase())));
        let found: Vec<_> = values.field_types(&families).into_iter().collect();
        assert_eq!(found, [(("pipe_made".to_string(), "a".to_string()), ("values::A".to_string(), crate::rust_types::U32))]);
    }

    #[test]
    fn a_lone_angle_is_its_own_token() {
        assert_eq!(tokens("1<2>>3"), ["1", "<", "2", ">>", "3"]);
        assert_eq!(tokens(" _lead + x_1 "), ["_lead", "+", "x_1"]);
    }

    /// Checks that a define is evaluated through others, and a loop of defines has no value.
    ///
    /// A define naming the loop has none either. It runs in a process of its own, so that an evaluation that never
    /// ends fails this test.
    #[test]
    fn defines_are_followed_and_a_loop_has_no_value() {
        crate::own_process::run(module_path!(), "defines_are_followed_and_a_loop_has_no_value", || {
            let mut text: String = (1..20).map(|at| format!("#define PIPE_CHAIN_{at} (PIPE_CHAIN_{} + 1)\n", at + 1)).collect();
            text.push_str("#define PIPE_CHAIN_20 0\n#define PIPE_LOOP_A (PIPE_LOOP_B)\n#define PIPE_LOOP_B (PIPE_LOOP_A)\n#define PIPE_X (PIPE_LOOP_A + 1)\n#define PIPE_Y 7\n");
            let values = collect(&read(&[text])).expect("every value of a chain");
            let loose: Vec<(&str, i64)> =
                values.loose.iter().filter(|(name, _)| ["PIPE_CHAIN_1", "PIPE_LOOP_A", "PIPE_X", "PIPE_Y"].contains(&name.as_str())).map(|(name, value)| (name.as_str(), *value)).collect();
            assert_eq!(loose, [("PIPE_CHAIN_1", 19), ("PIPE_Y", 7)]);
        });
    }

    /// Checks that an enumerator outside the subset fails a kept enumeration and a `PIPE_` one of an anonymous one.
    ///
    /// In any other it is passed over.
    #[test]
    fn a_value_outside_the_subset_fails_only_where_it_is_kept() {
        let failed = |text: &str| collect(&read(&[text.to_string()])).err();
        assert_eq!(failed("enum pipe_kept { PIPE_KEPT_A = sizeof(int) };\n").as_deref(), Some("GALLIUM VALUES FAILED 1:\n  pipe_kept.PIPE_KEPT_A = Some(\"sizeof(int)\")"));
        assert_eq!(failed("enum { PIPE_LOOSE_A = sizeof(int) };\n").as_deref(), Some("GALLIUM VALUES FAILED 1:\n  anonymous 0.PIPE_LOOSE_A = Some(\"sizeof(int)\")"));
        assert_eq!(failed("enum { OTHER_A = sizeof(int) };\nenum other { OTHER_B = sizeof(int) };\n"), None);
    }

    #[test]
    fn every_failure_is_listed_on_its_own_line() {
        let failed = collect(&read(&["enum pipe_two { PIPE_TWO_A = sizeof(int) };\nenum pipe_more { PIPE_MORE_A = sizeof(long) };\n".to_string()])).err();
        assert_eq!(failed.as_deref(), Some("GALLIUM VALUES FAILED 2:\n  pipe_two.PIPE_TWO_A = Some(\"sizeof(int)\")\n  pipe_more.PIPE_MORE_A = Some(\"sizeof(long)\")"));
    }

    /// Checks that only names whose first word is `pipe` or `PIPE` are kept, and the first `pipe` alone is dropped.
    ///
    /// An enumeration named `pipeline_*`, an anonymous enumerator `PIPEX_*` and a define `PIPELINE_*` are not Gallium's.
    #[test]
    fn only_names_of_the_first_word_pipe_are_kept() {
        let text = "enum pipeline_stage { PIPELINE_A };\nenum pipe_pipe_twice { PIPE_TWICE_A };\nenum { PIPEX_A = 1, PIPE_LOOSE_B = 2 };\n#define PIPELINE_DEPTH 3\n#define PIPE_LOOSE_C 4\n";
        let values = collect(&read(&[text.to_string()])).expect("every value reads");
        let kept: Vec<(&str, &str)> = values.enumerations.iter().map(|enumeration| (enumeration.c.as_str(), enumeration.rust.as_str())).collect();
        assert_eq!(kept, [("pipe_pipe_twice", "PipeTwice")]);
        let loose: Vec<(&str, i64)> = values.loose.iter().map(|(name, value)| (name.as_str(), *value)).collect();
        assert_eq!(loose, [("PIPE_LOOSE_B", 2), ("PIPE_LOOSE_C", 4)]);
    }

    #[test]
    fn two_names_of_one_upper_case_fail() {
        let failed = collect(&read(&["enum pipe_case { PIPE_ASTC_4x4, PIPE_ASTC_4X4, PIPE_OTHER };\n".to_string()])).err();
        assert_eq!(failed.as_deref(), Some("GALLIUM VALUES FAILED 1:\n  pipe_case.PIPE_ASTC_4X4: another enumerator has its name in upper case"));
    }

    /// Checks every form of integer constant C11 6.4.4.1 gives the headers: both hex prefixes and each suffix.
    #[test]
    fn each_form_of_integer_constant_is_read() {
        let names = |_: &str| None;
        let found = ["0x1f", "0X1F", "31u", "31U", "31l", "31L", "0x1FuL", "31UL"].map(|text| evaluate(text, &names));
        assert_eq!(found, [Some(31); 8]);
    }

    /// Checks an enumeration's type, number and values, and the loose values' types, as written.
    ///
    /// The first enumerator with no value is zero and each next one more (C11 6.7.2.2); an enumeration with a negative
    /// value is `i32`, any other `u32`; a negative loose value is `i64`.
    #[test]
    fn enumerations_and_loose_values_are_written_with_their_types() {
        let text = "enum pipe_tex_filter { PIPE_TEX_FILTER_NEAREST, PIPE_TEX_FILTER_LINEAR };\nenum pipe_signed { PIPE_SIGNED_LOW = -1, PIPE_SIGNED_NEXT };\nenum { PIPE_LOOSE_NEGATIVE = -2, OTHER_LOOSE = 3 };\n";
        let values = collect(&read(&[text.to_string()])).expect("every value reads");
        let enumerations: Vec<String> = values.enumerations.iter().map(|enumeration| format!("{} {} {} {:?}", enumeration.c, enumeration.rust, enumeration.number, enumeration.values)).collect();
        assert_eq!(enumerations, [
            "pipe_tex_filter TexFilter u32 [(\"PIPE_TEX_FILTER_NEAREST\", 0), (\"PIPE_TEX_FILTER_LINEAR\", 1)]",
            "pipe_signed Signed i32 [(\"PIPE_SIGNED_LOW\", -1), (\"PIPE_SIGNED_NEXT\", 0)]",
        ]);
        assert_eq!(values.types().get("pipe_signed"), Some(&("values::Signed".to_string(), crate::rust_types::I32)));
        let written = rust(&values, "");
        assert!(written.starts_with("//! Gallium's declared values, under their C names: each enumeration of Mesa's headers a type holding its\n//! enumerators, and the anonymous enumerations' enumerators and the `PIPE_*` defines as constants.\n\n"), "{written}");
        assert!(written.ends_with("/// `PIPE_LOOSE_NEGATIVE`.\npub const PIPE_LOOSE_NEGATIVE: i64 = -2;\n"), "{written}");
    }

    /// Checks that a loose value up to u32's largest is a `u32` and one past it a `u64`, in the values and in the list.
    #[test]
    fn a_loose_value_past_u32_is_a_u64() {
        let largest = i64::from(u32::MAX);
        let values = Values {
            enumerations: Vec::<Enumeration>::new(),
            loose: vec![("PIPE_FITS".to_string(), largest), ("PIPE_PAST".to_string(), largest + 1)],
            known: std::collections::BTreeMap::new(),
        };
        let written = rust(&values, "");
        assert!(written.contains("pub const PIPE_FITS: u32 = 4294967295;") && written.contains("pub const PIPE_PAST: u64 = 4294967296;"), "{written}");
        assert_eq!(
            rust_list(&values),
            "        (\"PIPE_FITS\", i64::from(wcontainers_gallium::values::PIPE_FITS)),\n        (\"PIPE_PAST\", i64::try_from(wcontainers_gallium::values::PIPE_PAST).unwrap_or(i64::MAX)),\n"
        );
    }
}

#[cfg(test)]
mod operators_and_limits {
    use super::{Enumeration, Values, collect, evaluate, rust, rust_list};
    use crate::cheader::read;

    fn none(_: &str) -> Option<i64> {
        None
    }

    /// Each operator of the subset, left to right at its level; a lone `<` is outside it.
    #[test]
    fn each_operator() {
        assert_eq!(evaluate("10 - 3 - 2", &none), Some(5));
        assert_eq!(evaluate("64 >> 2 >> 1", &none), Some(8));
        assert_eq!(evaluate("6 ^ 3", &none), Some(5));
        assert_eq!(evaluate("3 | 1", &none), Some(3));
        assert_eq!(evaluate("6 & 3", &none), Some(2));
        assert_eq!(evaluate("1 < 2", &none), None);
    }

    /// A define naming a define is followed however long the chain, and one naming itself, through another too, has no value.
    #[test]
    fn defines_followed_and_cycles_ended() {
        let chain = |length: usize| (0..length).map(|at| if at + 1 == length { format!("#define D{at} 5\n") } else { format!("#define D{at} (D{})\n", at + 1) }).collect::<String>();
        let known = |text: String| collect(&read(&[text])).expect("collected").known;
        assert_eq!([2, 17, 40].map(|length| known(chain(length)).get("D0").copied()), [Some(5); 3]);
        let cycle = known("#define CYCLE_A (CYCLE_B)\n#define CYCLE_B (CYCLE_A)\n".to_string());
        assert_eq!(cycle.get("CYCLE_A"), None);
    }

    /// An enumerator outside the subset fails a kept enumeration (`pipe_*`) and an anonymous one's `PIPE_*`, and is
    /// passed over in any other.
    #[test]
    fn failures_only_where_kept() {
        let fails = |text: &str| collect(&read(&[text.to_string()])).is_err();
        assert!(fails("enum pipe_x { PIPE_X_A = sizeof(int) };"));
        assert!(fails("enum { PIPE_Y = sizeof(int) };"));
        assert!(!fails("enum other { OTHER_A = sizeof(int) };"));
        assert!(!fails("enum { Z = sizeof(int) };"));
    }

    /// A loose value past u32 is a u64, u32::MAX itself a u32; its conversion in flat.rs follows.
    #[test]
    fn widths_of_loose_values() {
        let values = Values { enumerations: Vec::<Enumeration>::new(), loose: vec![("PIPE_MOST".to_string(), i64::from(u32::MAX)), ("PIPE_PAST".to_string(), i64::from(u32::MAX) + 1)], known: Default::default() };
        let text = rust(&values, "");
        assert!(text.contains("pub const PIPE_MOST: u32 = 4294967295;"), "{text}");
        assert!(text.contains("pub const PIPE_PAST: u64 = 4294967296;"), "{text}");
        let list = rust_list(&values);
        assert!(list.contains("(\"PIPE_MOST\", i64::from(wcontainers_gallium::values::PIPE_MOST)),"), "{list}");
        assert!(list.contains("(\"PIPE_PAST\", i64::try_from(wcontainers_gallium::values::PIPE_PAST).unwrap_or(i64::MAX)),"), "{list}");
    }
}
