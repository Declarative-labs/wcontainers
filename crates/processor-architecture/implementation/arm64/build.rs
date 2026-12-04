//! Turns the A64 instruction list in `list/a64-instructions.tsv` into the `Instruction` type and its records.
//!
//! The list has one row per encoding of Arm's machine-readable release (BSD-3-Clause, `list/LICENSE-AARCHMRS.txt`),
//! with the operand meanings of LLVM's AArch64 records (Apache-2.0 WITH LLVM-exception, `list/LICENSE-LLVM.txt`);
//! `list/from_arm_release.py` makes it and writes every difference between the two to `list/arm-llvm-differences.tsv`.

use std::fmt::Write;
use std::path::PathBuf;

const LIST: &str = "list/a64-instructions.tsv";
const GENERATED: &str = "instruction_list.rs";
const COMMENT: char = '#';
const COLUMN_SEPARATOR: char = '\t';
const FIELD_SEPARATOR: &str = "; ";
const RUN_SEPARATOR: char = ',';
/// What separates the names of the rows a row takes precedence over.
const NAME_SEPARATOR: char = ' ';
/// What separates the reserved patterns of a row, and the mask from the value of one.
const PATTERN_SEPARATOR: char = ' ';
const MASK_VALUE_SEPARATOR: char = '/';
/// What a row holds where it has no reserved pattern or no example word.
const NONE: &str = "-";
const INSTRUCTION_KIND: &str = "instruction";
const SYNTAX_OPERAND: char = '$';
const GROUP_JOINER: &str = "_and_";
/// What ends the LLVM name of a 64-bit register class or of an operand of 64-bit registers.
const SIXTY_FOUR_BITS: &str = "64";
/// What ends the LLVM name of a register class whose number 31 is the stack pointer.
const STACK_POINTER_SUFFIX: &str = "sp";
/// What starts the LLVM name of a shifted register operand of a logical instruction, which may rotate.
const LOGICAL_PREFIX: &str = "logical";
/// What this script calls a field that selects one of an instruction's spellings, such as BTI's target.
const SELECTOR: &str = "selector";
/// What the list calls a field LLVM leaves undecoded.
const IGNORED_FIELD: &str = "ignored";
/// The field of the base register of a load or store.
const BASE_REGISTER: &str = "Rn";
/// What the syntax of a load or store puts before its base register.
const ADDRESS_BASE: &str = "[$Rn";
/// What follows the address of a load or store that writes its address back before the access.
const PRE_INDEX: &str = "]!";
/// What follows the address of a load or store that writes its address back after the access.
const POST_INDEX: &str = "], ";
/// The names of the fields of a register offset: the register, option<2> with S, and option<0>.
const REGISTER_OFFSET_FIELDS: [&str; 3] = ["Rm", "extend", "arrangement"];
/// What starts the name of an LLVM record of a register offset load or store, after its access.
const REGISTER_OFFSET_RECORD: &str = "ro";
/// ADRP's offset counts 4 KiB pages, as a left shift of its bytes.
const PAGE_SCALE: u32 = 12;
/// A branch's offset counts instructions of 4 bytes, as a left shift of its bytes.
const INSTRUCTION_SCALE: u32 = 2;
/// The variant of `Instruction` that every level has but the list does not hold.
const UNLISTED_VARIANT: &str = "MrsCtrEl0";

/// List names this tree spells otherwise, because the list kept an LLVM record name or a bare digit run.
const RENAMES: [(&str, &str); 24] = [
    ("ExtrWrri32", "Extr32"),
    ("ExtrXrri64", "Extr64"),
    ("Rev32", "RevRegister32"),
    ("Rev16_32", "Rev16Register32"),
    ("Rev16_64", "Rev16Register64"),
    ("Rev32_64", "Rev32Register64"),
    ("LdrWroW32", "LdrRegister32"),
    ("LdrXroW64", "LdrRegister64"),
    ("LdrbBroWExtendedRegister32", "LdrbExtendedRegister32"),
    ("LdrbBroXShiftedRegister32", "LdrbShiftedRegister32"),
    ("LdrhHroW32", "LdrhRegister32"),
    ("LdrsbXroWExtendedRegister64", "LdrsbExtendedRegister64"),
    ("LdrsbXroXShiftedRegister64", "LdrsbShiftedRegister64"),
    ("LdrsbWroWExtendedRegister32", "LdrsbExtendedRegister32"),
    ("LdrsbWroXShiftedRegister32", "LdrsbShiftedRegister32"),
    ("LdrshXroW64", "LdrshRegister64"),
    ("LdrshWroW32", "LdrshRegister32"),
    ("LdrswRoW64", "LdrswRegister64"),
    ("StrWroW32", "StrRegister32"),
    ("StrXroW64", "StrRegister64"),
    ("StrbBroWExtendedRegister32", "StrbExtendedRegister32"),
    ("StrbBroXShiftedRegister32", "StrbShiftedRegister32"),
    ("StrhHroW32", "StrhRegister32"),
    ("PrfmRoW64", "PrfmRegister"),
];

/// LLVM names a few register operands after the record's own operand names.
const SYNTAX_SYNONYMS: [(&str, &str); 3] = [("dst", "Rd"), ("src1", "Rn"), ("src2", "Rm")];

/// The LLVM records whose `imm` field is the 12-bit immediate and its shift of an add or subtract.
const ARITHMETIC_IMMEDIATE_RECORDS: [&str; 8] = [
    "ADDWri", "ADDXri", "ADDSWri", "ADDSXri", "SUBWri", "SUBXri", "SUBSWri", "SUBSXri",
];

/// The columns of the list, in its order.
#[derive(Clone, Copy)]
enum Column {
    Kind,
    Name,
    Mnemonic,
    Class,
    Feature,
    Privilege,
    Mask,
    Value,
    ShouldBeMask,
    ShouldBeValue,
    Reserved,
    Example,
    Fields,
    PrecedenceOver,
}

struct Run {
    high: u32,
    low: u32,
}

impl Run {
    fn render(&self) -> String {
        format!("Field::new({}, {})", self.low, self.high - self.low + 1)
    }
}

#[derive(PartialEq)]
enum Access {
    Read,
    Written,
}

struct ListField {
    name: String,
    runs: Vec<Run>,
    access: Option<Access>,
    /// The LLVM operand type, or for an encoding field the LLVM record it belongs to.
    llvm_type: String,
    /// The part of a grouped LLVM operand this field is, such as the `shift` of a shifted register.
    part: Option<String>,
}

fn main() {
    println!("cargo::rerun-if-changed={LIST}");
    println!("cargo::rerun-if-changed=build.rs");
    let text = std::fs::read_to_string(LIST).expect("the list is readable");
    let preceding = read_preceding(&text);
    let mut variants = Vec::new();
    let mut fixed_bits = Vec::new();
    let mut encodings = Vec::new();
    let mut records = String::new();
    for line in text.lines().filter(|line| !line.starts_with(COMMENT)) {
        let columns: Vec<&str> = line.split(COLUMN_SEPARATOR).collect();
        if columns[Column::Kind as usize] != INSTRUCTION_KIND {
            continue;
        }
        let listed = columns[Column::Name as usize];
        let name = RENAMES
            .iter()
            .find(|(from, _)| *from == listed)
            .map_or(listed, |(_, to)| to);
        let syntax = columns.last().expect("a row ends in its syntax");
        let fields = read_fields(columns[Column::Fields as usize]);
        let operands = render_operands(&fields, syntax);
        let reserved: Vec<String> = columns[Column::Reserved as usize]
            .split(PATTERN_SEPARATOR)
            .filter(|pattern| *pattern != NONE)
            .map(|pattern| {
                let (mask, value) = pattern
                    .split_once(MASK_VALUE_SEPARATOR)
                    .expect("a pattern is mask/value");
                format!("FixedBits {{ mask: {mask}, value: {value} }}")
            })
            .collect();
        let fixed = format!(
            "FixedBits {{ mask: {}, value: {} }}",
            columns[Column::Mask as usize],
            columns[Column::Value as usize]
        );
        let example = match columns[Column::Example as usize] {
            NONE => "None".to_owned(),
            word => format!("Some({word})"),
        };
        writeln!(
            records,
            "    InstructionRecord {{ mnemonic: {:?}, fixed_bits: {fixed}, \
             should_be: FixedBits {{ mask: {}, value: {} }}, reserved: &[{}], example: {example}, operands: &[{}], \
             class: InstructionClass::{}, feature: {:?}, privilege: PrivilegeBehavior::{} }},",
            columns[Column::Mnemonic as usize],
            columns[Column::ShouldBeMask as usize],
            columns[Column::ShouldBeValue as usize],
            reserved.join(", "),
            operands.join(", "),
            columns[Column::Class as usize],
            columns[Column::Feature as usize],
            columns[Column::Privilege as usize],
        )
        .expect("writing to a string succeeds");
        let preceding = preceding
            .iter()
            .find(|(inner, _)| inner == listed)
            .map_or_else(Vec::new, |(_, fixed)| fixed.clone());
        variants.push(name.to_owned());
        fixed_bits.push(fixed);
        encodings.push((reserved, operands, preceding));
    }
    let mut out = String::from("vstd::prelude::verus! {\n\n");
    writeln!(
        out,
        "/// An A64 [instruction variant](https://developer.arm.com/documentation/ddi0487/mc/-Part-C-The-AArch64-Instruction-Set/-Chapter-C1-The-A64-Instruction-Set/-C1-1-About-the-A64-instruction-set#:~:text=each%20syntax%20is%20an%20instruction%20variant), \
         as `list/a64-instructions.tsv` lists it.\n\
         #[derive(Copy, Eq, Debug)]\npub enum Instruction<LevelSpecific> {{"
    )
    .expect("writing to a string succeeds");
    for name in &variants {
        writeln!(out, "    {name},").expect("writing to a string succeeds");
    }
    out.push_str(
        "    /// MRS of CTR_EL0.\n    ///\n    /// TODO: temporary placeholder until `Mrs` is modeled with every system register it reads.\n    \
         MrsCtrEl0,\n    LevelSpecific(LevelSpecific),\n}\n\n",
    );
    write_instruction_equality(&mut out, &variants);
    write_listed_specifications(&mut out, &variants, &fixed_bits);
    write_listed_encodings(&mut out, &variants, &fixed_bits, &encodings);
    out.push_str("} // verus!\n\n");
    let count = variants.len();
    writeln!(
        out,
        "impl<LevelSpecific> Instruction<LevelSpecific> {{\n    \
         /// Every variant of the list, in its order.\n    pub const LISTED: [Self; {count}] = ["
    )
    .expect("writing to a string succeeds");
    for name in &variants {
        writeln!(out, "        Self::{name},").expect("writing to a string succeeds");
    }
    writeln!(
        out,
        "    ];\n}}\n\n/// Every variant of the list, in its order.\n\
         pub const LISTED_INSTRUCTIONS: [Instruction<Infallible>; {count}] = Instruction::LISTED;\n\n\
         static RECORDS: [InstructionRecord; {count}] = [\n{records}];\n"
    )
    .expect("writing to a string succeeds");
    out.push_str(
        "impl<LevelSpecific> Instruction<LevelSpecific> {\n    \
         /// The variant's place in the list, none for those the list does not hold.\n    \
         const fn to_list_index(&self) -> Option<usize> {\n        Some(match self {\n",
    );
    for (index, name) in variants.iter().enumerate() {
        writeln!(out, "            Self::{name} => {index},")
            .expect("writing to a string succeeds");
    }
    out.push_str("            Self::MrsCtrEl0 | Self::LevelSpecific(_) => return None,\n        })\n    }\n}\n");
    // Written for the levels that add no instruction, since `Infallible` has no `Bake` for a derive to ask of it.
    out.push_str(
        "\n#[cfg(feature = \"bake\")]\nimpl databake::Bake for Instruction<Infallible> {\n    \
         fn bake(&self, env: &databake::CrateEnv) -> databake::TokenStream {\n        \
         env.insert(env!(\"CARGO_CRATE_NAME\"));\n        match *self {\n",
    );
    for name in variants
        .iter()
        .map(String::as_str)
        .chain([UNLISTED_VARIANT])
    {
        writeln!(
            out,
            "            Self::{name} => {{\n                \
             databake::quote!(wcontainers_processor_architecture_arm64::Instruction::{name})\n            }}"
        )
        .expect("writing to a string succeeds");
    }
    out.push_str(
        "            Self::LevelSpecific(never) => match never {},\n        }\n    }\n}\n",
    );
    let path =
        PathBuf::from(std::env::var_os("OUT_DIR").expect("cargo sets OUT_DIR")).join(GENERATED);
    std::fs::write(path, out).expect("the generated list is writable");
}

/// How many parts `holds_of_every_listed` is split into, each of which a proof has Verus's interpreter evaluate alone: the
/// interpreter gives each evaluation the same time, too little for every listed variant at once.
const LISTED_PARTS: usize = 8;

/// How many variants one function of `==` on `Instruction` compares: Verus's check of a single match over every variant
/// overflows its stack and exceeds its resource limit.
const EQUALITY_GROUP: usize = 64;

/// Writes `Clone` and `==` on `Instruction` with their specifications: a clone is the same value; `==` holds for the same
/// variant, and for a level's own instructions, where theirs `==` does.
fn write_instruction_equality(out: &mut String, variants: &[String]) {
    out.push_str(
        "// VERUS: no specification of a derived `Clone` of a generic enum, so `Clone` copies, as every level's own\n\
         // instructions are `Copy`.\n\
         impl<LevelSpecific: Copy> Clone for Instruction<LevelSpecific> {\n    \
         fn clone(&self) -> (cloned: Self)\n        ensures\n            cloned == *self,\n    {\n        *self\n    }\n}\n\n\
         #[cfg(verus_keep_ghost)]\n\
         impl<LevelSpecific: PartialEq> vstd::std_specs::cmp::PartialEqSpecImpl for Instruction<LevelSpecific> {\n    \
         open spec fn obeys_eq_spec() -> bool {\n        \
         <LevelSpecific as vstd::std_specs::cmp::PartialEqSpec>::obeys_eq_spec()\n    }\n\n    \
         /// The same variant, and for a level's own instructions, their `==`.\n    \
         open spec fn eq_spec(&self, other: &Self) -> bool {\n        \
         match (self, other) {\n            \
         (Self::LevelSpecific(first), Self::LevelSpecific(second)) =>\n                \
         <LevelSpecific as vstd::std_specs::cmp::PartialEqSpec>::eq_spec(first, second),\n            \
         _ => *self == *other,\n        }\n    }\n}\n\n\
         // VERUS: no specification of a derived `PartialEq` of a generic enum, so the variants are compared in groups,\n\
         // each in a function of its own.\n\
         impl<LevelSpecific: PartialEq> PartialEq for Instruction<LevelSpecific> {\n    \
         fn eq(&self, other: &Self) -> bool {\n        match self {\n",
    );
    let all: Vec<&str> = variants
        .iter()
        .map(String::as_str)
        .chain([UNLISTED_VARIANT])
        .collect();
    let groups: Vec<&[&str]> = all.chunks(EQUALITY_GROUP).collect();
    for (index, group) in groups.iter().enumerate() {
        let pattern: Vec<String> = group.iter().map(|name| format!("Self::{name}")).collect();
        writeln!(
            out,
            "            {} => self.is_same_in_group_{index}(other),",
            pattern.join(" | ")
        )
        .expect("writing to a string succeeds");
    }
    out.push_str(
        "            Self::LevelSpecific(first) => match other {\n                \
         Self::LevelSpecific(second) => first == second,\n                \
         _ => false,\n            },\n        }\n    }\n}\n\n\
         impl<LevelSpecific> Instruction<LevelSpecific> {\n",
    );
    for (index, group) in groups.iter().enumerate() {
        let tests: Vec<String> = group.iter().map(|name| format!("self is {name}")).collect();
        writeln!(
            out,
            "    /// Whether the other instruction is the same variant as this one, which is in group {index}.\n    \
             fn is_same_in_group_{index}(&self, other: &Self) -> (same: bool)\n        requires\n            {},\n        \
             ensures\n            same == (*self == *other),\n    {{\n        match self {{",
            tests.join(" || ")
        )
        .expect("writing to a string succeeds");
        for name in group.iter() {
            writeln!(
                out,
                "            Self::{name} => matches!(other, Self::{name}),"
            )
            .expect("writing to a string succeeds");
        }
        out.push_str("            _ => false,\n        }\n    }\n\n");
    }
    out.push_str("}\n\n");
}

/// Writes, for the proofs, each listed variant's fixed bits, whether a property holds of every listed variant with its
/// fixed bits, written out one variant after another for Verus's interpreter to evaluate, and the lemma that it then holds
/// of each listed variant: a case split over the variants in groups of `EQUALITY_GROUP`, as one over every variant at once
/// exceeds Verus's limits.
fn write_listed_specifications(out: &mut String, variants: &[String], fixed_bits: &[String]) {
    let groups: Vec<&[String]> = variants.chunks(EQUALITY_GROUP).collect();
    let pattern = |group: &[String]| {
        let names: Vec<String> = group
            .iter()
            .map(|name| format!("Instruction::{name}"))
            .collect();
        names.join(" | ")
    };
    let tests = |group: &[String]| {
        let names: Vec<String> = group
            .iter()
            .map(|name| format!("instruction is {name}"))
            .collect();
        names.join(" || ")
    };
    out.push_str(
        "/// The bits every encoding of a listed variant shares, as the list gives them; nothing is stated of the others.\n\
         pub open spec fn listed_fixed_bits<L>(instruction: Instruction<L>) -> FixedBits {\n    match instruction {\n",
    );
    for (index, group) in groups.iter().enumerate() {
        writeln!(
            out,
            "        {} => listed_fixed_bits_{index}(instruction),",
            pattern(group)
        )
        .expect("writing to a string succeeds");
    }
    // VERUS: no instruction reaches a group's arm but its own, so every other arm is `arbitrary()`, which states nothing.
    out.push_str("        _ => vstd::pervasive::arbitrary(),\n    }\n}\n\n");
    for (index, group) in groups.iter().enumerate() {
        writeln!(
            out,
            "/// The fixed bits of the listed variants of group {index}.\n\
             pub open spec fn listed_fixed_bits_{index}<L>(instruction: Instruction<L>) -> FixedBits {{\n    match instruction {{"
        )
        .expect("writing to a string succeeds");
        for (offset, name) in group.iter().enumerate() {
            let fixed = &fixed_bits[index * EQUALITY_GROUP + offset];
            writeln!(out, "        Instruction::{name} => {fixed},")
                .expect("writing to a string succeeds");
        }
        out.push_str("        _ => vstd::pervasive::arbitrary(),\n    }\n}\n\n");
    }
    out.push_str(
        "/// Whether the property holds of every listed variant with its fixed bits.\n\
         pub open spec fn holds_of_every_listed<L>(property: spec_fn(Instruction<L>, FixedBits) -> bool) -> bool {\n    ",
    );
    let parts: Vec<String> = (0..LISTED_PARTS)
        .map(|part| format!("holds_of_listed_part_{part}(property)"))
        .collect();
    out.push_str(&parts.join("\n        && "));
    out.push_str("\n}\n\n");
    let per_part = groups.len().div_ceil(LISTED_PARTS);
    for part in 0..LISTED_PARTS {
        writeln!(
            out,
            "/// Whether the property holds of each listed variant of part {part} with its fixed bits.\n\
             #[verifier::opaque]\n\
             pub open spec fn holds_of_listed_part_{part}<L>(property: spec_fn(Instruction<L>, FixedBits) -> bool) -> bool {{\n    "
        )
        .expect("writing to a string succeeds");
        let calls: Vec<String> = (0..groups.len())
            .filter(|index| index / per_part == part)
            .map(|index| format!("holds_of_listed_{index}(property)"))
            .collect();
        out.push_str(&calls.join("\n        && "));
        out.push_str("\n}\n\n");
    }
    for (index, group) in groups.iter().enumerate() {
        writeln!(
            out,
            "/// Whether the property holds of each listed variant of group {index} with its fixed bits.\n\
             pub open spec fn holds_of_listed_{index}<L>(property: spec_fn(Instruction<L>, FixedBits) -> bool) -> bool {{\n    "
        )
        .expect("writing to a string succeeds");
        let applications: Vec<String> = group
            .iter()
            .enumerate()
            .map(|(offset, name)| {
                format!(
                    "property(Instruction::{name}, {})",
                    fixed_bits[index * EQUALITY_GROUP + offset]
                )
            })
            .collect();
        out.push_str(&applications.join("\n        && "));
        out.push_str("\n}\n\n");
    }
    out.push_str(
        "/// A property that holds of every listed variant with its fixed bits holds of each.\n\
         pub proof fn lemma_every_listed<L>(property: spec_fn(Instruction<L>, FixedBits) -> bool, instruction: Instruction<L>)\n    \
         requires\n        holds_of_every_listed(property),\n        \
         !(instruction is MrsCtrEl0),\n        !(instruction is LevelSpecific),\n    \
         ensures\n        property(instruction, listed_fixed_bits(instruction)),\n{\n    match instruction {\n",
    );
    // VERUS: each group's lemma speaks of that group's fixed bits; this match takes the groups in the order
    // `listed_fixed_bits` does, so each arm's path condition is the condition under which it gives that group's.
    for (index, group) in groups.iter().enumerate() {
        writeln!(
            out,
            "        {} => lemma_every_listed_{index}(property, instruction),",
            pattern(group)
        )
        .expect("writing to a string succeeds");
    }
    out.push_str("        _ => {},\n    }\n}\n\n");
    for (index, group) in groups.iter().enumerate() {
        writeln!(
            out,
            "/// A property that holds of each listed variant of group {index} with its fixed bits holds of each.\n\
             proof fn lemma_every_listed_{index}<L>(property: spec_fn(Instruction<L>, FixedBits) -> bool, instruction: Instruction<L>)\n    \
             requires\n        holds_of_listed_part_{}(property),\n        {},\n    \
             ensures\n        property(instruction, listed_fixed_bits_{index}(instruction)),\n{{\n    \
             // VERUS: the parts are opaque, so that no proof unfolds every variant's case; this reveals only its own.\n    \
             reveal(holds_of_listed_part_{});\n    match instruction {{",
            index / per_part,
            tests(group),
            index / per_part
        )
        .expect("writing to a string succeeds");
        for name in group.iter() {
            writeln!(out, "        Instruction::{name} => {{}},")
                .expect("writing to a string succeeds");
        }
        out.push_str("        _ => {},\n    }\n}\n\n");
    }
}

/// Writes, for executable code that the proofs read, what the list says of each listed variant's encoding beyond its
/// fixed bits: the patterns of its operand values that are unallocated and its operands, each as a specification and as
/// a value whose function states it is that specification's; in groups of `EQUALITY_GROUP`, as `listed_fixed_bits` is.
/// For each row that another row takes precedence over (Arm's encoding of the other lies inside its own), its listed
/// name and the fixed bits of every such other row, in the list's order.
fn read_preceding(text: &str) -> Vec<(String, Vec<String>)> {
    let rows: Vec<Vec<&str>> = text
        .lines()
        .filter(|line| !line.starts_with(COMMENT))
        .map(|line| line.split(COLUMN_SEPARATOR).collect::<Vec<&str>>())
        .filter(|columns| columns[Column::Kind as usize] == INSTRUCTION_KIND)
        .collect();
    let mut preceding: Vec<(String, Vec<String>)> = Vec::new();
    for row in &rows {
        for outer in row[Column::PrecedenceOver as usize]
            .split(NAME_SEPARATOR)
            .filter(|name| !name.is_empty() && *name != NONE)
        {
            let fixed = format!(
                "FixedBits {{ mask: {}, value: {} }}",
                row[Column::Mask as usize],
                row[Column::Value as usize]
            );
            match preceding.iter_mut().find(|(name, _)| name == outer) {
                Some((_, fixed_bits)) => fixed_bits.push(fixed),
                None => preceding.push((outer.to_owned(), vec![fixed])),
            }
        }
    }
    preceding
}

/// A row's reserved patterns, its operands, and the fixed bits of the rows that take precedence over it.
type Encoding = (Vec<String>, Vec<String>, Vec<String>);

fn write_listed_encodings(
    out: &mut String,
    variants: &[String],
    fixed_bits: &[String],
    encodings: &[Encoding],
) {
    let groups: Vec<&[String]> = variants.chunks(EQUALITY_GROUP).collect();
    let pattern = |group: &[String]| {
        let names: Vec<String> = group
            .iter()
            .map(|name| format!("Instruction::{name}"))
            .collect();
        names.join(" | ")
    };
    let tests = |group: &[String]| {
        let names: Vec<String> = group
            .iter()
            .map(|name| format!("instruction is {name}"))
            .collect();
        names.join(" || ")
    };
    for (what, kind, doc) in [
        (
            "reserved",
            "FixedBits",
            "The patterns of a listed variant's operand values that are unallocated, as the list gives them",
        ),
        (
            "operands",
            "Operand",
            "A listed variant's operands, as the list gives them",
        ),
        (
            "preceding",
            "FixedBits",
            "The fixed bits of the listed variants that take precedence over a listed variant, as the list gives them: \
             each one's encoding lies inside the variant's, so a word of both is the other's",
        ),
    ] {
        writeln!(
            out,
            "/// {doc}; nothing is stated of the others.\n\
             pub open spec fn listed_{what}<L>(instruction: Instruction<L>) -> Seq<{kind}> {{\n    match instruction {{"
        )
        .expect("writing to a string succeeds");
        for (index, group) in groups.iter().enumerate() {
            writeln!(
                out,
                "        {} => listed_{what}_{index}(instruction),",
                pattern(group)
            )
            .expect("writing to a string succeeds");
        }
        out.push_str("        _ => vstd::pervasive::arbitrary(),\n    }\n}\n\n");
        for (index, group) in groups.iter().enumerate() {
            writeln!(
                out,
                "/// listed_{what} of the listed variants of group {index}.\n\
                 pub open spec fn listed_{what}_{index}<L>(instruction: Instruction<L>) -> Seq<{kind}> {{\n    match instruction {{"
            )
            .expect("writing to a string succeeds");
            for (offset, name) in group.iter().enumerate() {
                let (reserved, operands, preceding) = &encodings[index * EQUALITY_GROUP + offset];
                let values = match what {
                    "reserved" => reserved,
                    "operands" => operands,
                    _ => preceding,
                };
                let values: Vec<String> =
                    values.iter().map(|value| to_specification(value)).collect();
                writeln!(
                    out,
                    "        Instruction::{name} => seq![{}],",
                    values.join(", ")
                )
                .expect("writing to a string succeeds");
            }
            out.push_str("        _ => vstd::pervasive::arbitrary(),\n    }\n}\n\n");
        }
    }
    out.push_str(
        "/// What the list says of a listed variant's encoding; none for MRS of CTR_EL0, which the list does not hold.\n\
         pub fn to_listed_encoding(instruction: Instruction<Infallible>) -> (encoding: Option<ListedEncoding>)\n    \
         ensures\n        \
         match encoding {\n            \
         Some(encoding) => !(instruction is MrsCtrEl0) && !(instruction is LevelSpecific)\n                \
         && encoding.fixed_bits == fixed_bits(instruction) && encoding.reserved@ == listed_reserved(instruction)\n                \
         && encoding.operands@ == listed_operands(instruction) && encoding.preceding@ == listed_preceding(instruction),\n            \
         None => instruction is MrsCtrEl0 || instruction is LevelSpecific,\n        },\n{\n    match instruction {\n",
    );
    for (index, group) in groups.iter().enumerate() {
        writeln!(
            out,
            "        {} => Some(to_listed_encoding_{index}(instruction)),",
            pattern(group)
        )
        .expect("writing to a string succeeds");
    }
    out.push_str(
        "        Instruction::MrsCtrEl0 | Instruction::LevelSpecific(_) => None,\n    }\n}\n\n",
    );
    for (index, group) in groups.iter().enumerate() {
        writeln!(
            out,
            "/// What the list says of the encoding of a listed variant of group {index}.\n\
             fn to_listed_encoding_{index}(instruction: Instruction<Infallible>) -> (encoding: ListedEncoding)\n    \
             requires\n        {},\n    \
             ensures\n        encoding.fixed_bits == listed_fixed_bits_{index}(instruction),\n        \
             encoding.reserved@ == listed_reserved_{index}(instruction),\n        \
             encoding.operands@ == listed_operands_{index}(instruction),\n        \
             encoding.preceding@ == listed_preceding_{index}(instruction),\n{{\n    match instruction {{",
            tests(group)
        )
        .expect("writing to a string succeeds");
        for (offset, name) in group.iter().enumerate() {
            let (reserved, operands, preceding) = &encodings[index * EQUALITY_GROUP + offset];
            let operands: Vec<String> = operands
                .iter()
                .map(|operand| to_literal_fields(operand))
                .collect();
            // VERUS: the view of a slice inside an operand is not linked to its literal, so each is asserted.
            let mut slices = String::new();
            for (position, operand) in operands.iter().enumerate() {
                if let Some(start) = operand.find("&[") {
                    let inside = &operand[start + 2..];
                    let end = inside.find(']').expect("a slice closes");
                    write!(
                        slices,
                        "\n                assert(operand_fields(encoding.operands@[{position}]) =~= seq![{}]);",
                        &inside[..end]
                    )
                    .expect("writing to a string succeeds");
                }
            }
            writeln!(
                out,
                "        Instruction::{name} => {{\n            \
                 let encoding = ListedEncoding {{ fixed_bits: {}, reserved: &[{}], operands: &[{}], preceding: &[{}] }};\n            \
                 proof {{{slices}\n                \
                 lemma_canonical_operands(encoding.operands@);\n                \
                 assert(encoding.reserved@ =~= listed_reserved_{index}(instruction));\n                \
                 assert(encoding.operands@ =~= listed_operands_{index}(instruction));\n                \
                 assert(encoding.preceding@ =~= listed_preceding_{index}(instruction));\n            \
                 }}\n            encoding\n        }},",
                fixed_bits[index * EQUALITY_GROUP + offset],
                reserved.join(", "),
                operands.join(", "),
                preceding.join(", ")
            )
            .expect("writing to a string succeeds");
        }
        out.push_str("        _ => vstd::pervasive::unreached(),\n    }\n}\n\n");
    }
}

/// The operand's text with each `Field::new(low, width)` written as the struct, whose value a proof sees.
fn to_literal_fields(text: &str) -> String {
    const CONSTRUCTOR: &str = "Field::new(";
    let mut written = String::new();
    let mut rest = text;
    while let Some(start) = rest.find(CONSTRUCTOR) {
        written.push_str(&rest[..start]);
        let after = &rest[start + CONSTRUCTOR.len()..];
        let end = after.find(')').expect("a field's constructor closes");
        let (low, width) = after[..end]
            .split_once(", ")
            .expect("a field is its lowest bit and width");
        write!(written, "Field {{ lowest_bit: {low}, width: {width} }}")
            .expect("writing to a string succeeds");
        rest = &after[end + 1..];
    }
    written.push_str(rest);
    written
}

/// The operand's text as a specification: its fields as structs, and each slice `&[...]` the one whose view is them.
fn to_specification(text: &str) -> String {
    const SLICE: &str = "&[";
    let literal = to_literal_fields(text);
    let mut written = String::new();
    let mut rest = literal.as_str();
    while let Some(start) = rest.find(SLICE) {
        written.push_str(&rest[..start]);
        let after = &rest[start + SLICE.len()..];
        let end = after.find(']').expect("a slice closes");
        write!(written, "slice_of(seq![{}])", &after[..end]).expect("writing to a string succeeds");
        rest = &after[end + 1..];
    }
    written.push_str(rest);
    written
}

/// Reads `name@high:low[,high:low]=meaning; ...`, leaving out the bits the manual says should hold a value.
fn read_fields(column: &str) -> Vec<ListField> {
    column
        .split(FIELD_SEPARATOR)
        .filter(|field| !field.is_empty())
        .filter_map(|field| {
            let (name, rest) = field.split_once('@').expect("a field names its bits");
            let (runs, meaning) = rest.split_once('=').expect("a field has a meaning");
            let runs = runs
                .split(RUN_SEPARATOR)
                .map(|run| {
                    let (high, low) = run.split_once(':').expect("a run is high:low");
                    Run {
                        high: high.parse().expect("a bit number"),
                        low: low.parse().expect("a bit number"),
                    }
                })
                .collect();
            let words: Vec<&str> = meaning.split(' ').collect();
            let (access, part, llvm_type) = match words.as_slice() {
                ["read", "operand", llvm_type] => (Some(Access::Read), None, *llvm_type),
                ["written", "operand", llvm_type] => (Some(Access::Written), None, *llvm_type),
                ["read", part, "of", "operand", llvm_type] => {
                    (Some(Access::Read), Some((*part).to_owned()), *llvm_type)
                }
                ["encoding", "field", _, "of", record] => (None, None, *record),
                ["should", "be", ..] => return None,
                ["selects", "the", "operand" | "arrangement", ..] => {
                    (Some(Access::Read), None, SELECTOR)
                }
                _ => (None, None, ""),
            };
            Some(ListField {
                name: name.to_owned(),
                runs,
                access,
                llvm_type: llvm_type.to_owned(),
                part,
            })
        })
        .collect()
}

/// Renders the operands in the order of the assembler syntax, then the fields the syntax does not name.
fn render_operands(fields: &[ListField], syntax: &str) -> Vec<String> {
    let mut used = vec![false; fields.len()];
    let mut operands = Vec::new();
    for token in syntax.split(SYNTAX_OPERAND).skip(1) {
        let token: String = token
            .chars()
            .take_while(|character| character.is_ascii_alphanumeric() || *character == '_')
            .collect();
        let token = SYNTAX_SYNONYMS
            .iter()
            .find(|(synonym, _)| {
                *synonym == token && !fields.iter().any(|field| field.name == token)
            })
            .map_or(token.as_str(), |(_, name)| name);
        let find = |name: &str| {
            (0..fields.len()).find(|&index| !used[index] && fields[index].name == name)
        };
        if token == REGISTER_OFFSET_FIELDS[0]
            && let Some(extend) = find(REGISTER_OFFSET_FIELDS[1])
            && fields[extend].access.is_none()
            && fields[extend].llvm_type.contains(REGISTER_OFFSET_RECORD)
            && let Some(register) = find(REGISTER_OFFSET_FIELDS[0])
        {
            let doubleword = find(REGISTER_OFFSET_FIELDS[2]);
            for index in [Some(register), Some(extend), doubleword]
                .into_iter()
                .flatten()
            {
                used[index] = true;
            }
            operands.push(render_register_offset(
                &fields[register],
                &fields[extend],
                doubleword.map(|index| &fields[index]),
            ));
            // A quadword's selector covers the whole option: option<1>, which neither the extension nor option<0>
            // holds, is an immediate of its own, unallocated at zero.
            if let Some(index) = doubleword
                && let [run] = fields[index].runs.as_slice()
            {
                let covered: Vec<u32> = fields[extend].runs.iter().map(|run| run.low).collect();
                for bit in (run.low + 1..=run.high).filter(|bit| !covered.contains(bit)) {
                    operands.push(format!(
                        "Operand::UnsignedImmediate({})",
                        Run {
                            high: bit,
                            low: bit
                        }
                        .render()
                    ));
                }
            }
            continue;
        }
        if token == BASE_REGISTER
            && syntax.contains(ADDRESS_BASE)
            && let Some(base) = find(BASE_REGISTER)
            && let [run] = fields[base].runs.as_slice()
        {
            used[base] = true;
            let indexing = if syntax.contains(PRE_INDEX) {
                "Indexing::PreIndex"
            } else if syntax.contains(POST_INDEX) {
                "Indexing::PostIndex"
            } else {
                "Indexing::Offset"
            };
            operands.push(format!(
                "Operand::AddressBase {{ number: {}, indexing: {indexing} }}",
                run.render()
            ));
            continue;
        }
        let parts: Vec<&str> = token.split(GROUP_JOINER).collect();
        let members: Vec<usize> = parts
            .iter()
            .filter_map(|part| {
                (0..fields.len()).find(|&index| !used[index] && fields[index].name == *part)
            })
            .collect();
        if members.len() != parts.len() {
            continue;
        }
        for &index in &members {
            used[index] = true;
        }
        let members: Vec<&ListField> = members.iter().map(|&index| &fields[index]).collect();
        operands.push(render_operand(&members));
    }
    for (field, _) in fields.iter().zip(&used).filter(|(_, used)| !**used) {
        operands.push(render_operand(&[field]));
    }
    operands
}

/// A register offset from its register, the field of option<2> and S, and the field of option<0> where it varies.
fn render_register_offset(
    register: &ListField,
    extend: &ListField,
    doubleword: Option<&ListField>,
) -> String {
    let ([number], runs) = (register.runs.as_slice(), extend.runs.as_slice()) else {
        return "Operand::Unmodeled".to_owned();
    };
    let (signed, shift) = match runs {
        [signed, shift] => (format!("Some({})", signed.render()), shift.render()),
        [shift] => ("None".to_owned(), shift.render()),
        _ => return "Operand::Unmodeled".to_owned(),
    };
    // A quadword's selector covers the whole option, whose lowest bit is option<0>.
    let doubleword = match doubleword.map(|field| field.runs.as_slice()) {
        Some([run]) => format!(
            "Some({})",
            Run {
                high: run.low,
                low: run.low
            }
            .render()
        ),
        _ => "None".to_owned(),
    };
    format!(
        "Operand::RegisterOffset {{ number: {}, signed: {signed}, doubleword: {doubleword}, shift: {shift} }}",
        number.render()
    )
}

fn render_operand(members: &[&ListField]) -> String {
    let unmodeled = "Operand::Unmodeled".to_owned();
    let first = members[0];
    let single_run = |field: &ListField| match field.runs.as_slice() {
        [run] => Some(run.render()),
        _ => None,
    };
    let find_part = |part: &str| {
        members
            .iter()
            .find(|member| member.part.as_deref() == Some(part))
    };
    let width = |llvm_type: &str| {
        if llvm_type.contains(SIXTY_FOUR_BITS) {
            "RegisterWidth::Bits64"
        } else {
            "RegisterWidth::Bits32"
        }
    };
    if first.name == IGNORED_FIELD
        && let Some(field) = single_run(first)
    {
        return format!("Operand::Ignored({field})");
    }
    match (members.len(), first.llvm_type.as_str()) {
        (1, "FPR16" | "FPR32" | "FPR64") => {
            let Some(number) = single_run(first) else {
                return unmodeled;
            };
            let precision = match first.llvm_type.as_str() {
                "FPR16" => "Precision::Half",
                "FPR32" => "Precision::Single",
                _ => "Precision::Double",
            };
            let access = if first.access == Some(Access::Written) {
                "OperandAccess::Written"
            } else {
                "OperandAccess::Read"
            };
            format!(
                "Operand::FloatingPointRegister {{ number: {number}, precision: {precision}, access: {access} }}"
            )
        }
        // The data register of a load or store of SIMD and floating-point registers.
        (
            1,
            "FPR8" | "FPR8Op" | "FPR16Op" | "FPR32Op" | "FPR64Op" | "FPR128" | "FPR128Op" | "V64"
            | "V128",
        ) => {
            let Some(number) = single_run(first) else {
                return unmodeled;
            };
            let access = if first.access == Some(Access::Written) {
                "OperandAccess::Written"
            } else {
                "OperandAccess::Read"
            };
            format!("Operand::VectorRegister {{ number: {number}, access: {access} }}")
        }
        (1, record) if record.starts_with("fpimm") || record.starts_with("fixedpoint_") => {
            match single_run(first) {
                Some(field) => format!("Operand::UnsignedImmediate({field})"),
                None => unmodeled,
            }
        }
        (1, "GPR32" | "GPR64" | "GPR32sp" | "GPR64sp" | "GPR32z" | "GPR64z" | "GPR64sp0") => {
            let Some(number) = single_run(first) else {
                return unmodeled;
            };
            let thirty_one = if first
                .llvm_type
                .trim_end_matches('0')
                .ends_with(STACK_POINTER_SUFFIX)
            {
                "RegisterThirtyOne::StackPointer"
            } else {
                "RegisterThirtyOne::ZeroRegister"
            };
            let access = if first.access == Some(Access::Written) {
                "OperandAccess::Written"
            } else {
                "OperandAccess::Read"
            };
            format!(
                "Operand::GeneralPurposeRegister {{ number: {number}, width: {}, thirty_one: {thirty_one}, access: {access} }}",
                width(&first.llvm_type)
            )
        }
        (
            2,
            "arith_shifted_reg32"
            | "arith_shifted_reg64"
            | "logical_shifted_reg32"
            | "logical_shifted_reg64",
        ) => {
            let (Some(register), Some(shift)) = (find_part("Rm"), find_part("shift")) else {
                return unmodeled;
            };
            let ([number], [shift_type, amount]) =
                (register.runs.as_slice(), shift.runs.as_slice())
            else {
                return unmodeled;
            };
            let rotation = if first.llvm_type.starts_with(LOGICAL_PREFIX) {
                "Rotation::Allowed"
            } else {
                "Rotation::Reserved"
            };
            format!(
                "Operand::ShiftedRegister {{ number: {}, shift_type: {}, amount: {}, width: {}, rotation: {rotation} }}",
                number.render(),
                shift_type.render(),
                amount.render(),
                width(&first.llvm_type)
            )
        }
        (
            2,
            "arith_extended_reg32_i32"
            | "arith_extended_reg32to64_i64"
            | "arith_extended_reg32_i64",
        ) => {
            let (Some(register), Some(extend)) = (find_part("Rm"), find_part("extend")) else {
                return unmodeled;
            };
            let ([number], [extend]) = (register.runs.as_slice(), extend.runs.as_slice()) else {
                return unmodeled;
            };
            // The extend field is the extend type above a three-bit left shift.
            const AMOUNT_BITS: u32 = 3;
            let amount = Run {
                high: extend.low + AMOUNT_BITS - 1,
                low: extend.low,
            };
            let extend_type = Run {
                high: extend.high,
                low: extend.low + AMOUNT_BITS,
            };
            format!(
                "Operand::ExtendedRegister {{ number: {}, extend_type: {}, amount: {}, width: {} }}",
                number.render(),
                extend_type.render(),
                amount.render(),
                width(&first.llvm_type)
            )
        }
        (1, record) if ARITHMETIC_IMMEDIATE_RECORDS.contains(&record) => {
            let [run] = first.runs.as_slice() else {
                return unmodeled;
            };
            let value = Run {
                high: run.high - 1,
                low: run.low,
            };
            let shift = Run {
                high: run.high,
                low: run.high,
            };
            format!(
                "Operand::ArithmeticImmediate {{ value: {}, shift: {} }}",
                value.render(),
                shift.render()
            )
        }
        (1, "logical_imm32" | "logical_imm64") => match single_run(first) {
            Some(field) => format!(
                "Operand::BitmaskImmediate {{ field: {field}, width: {} }}",
                width(&first.llvm_type)
            ),
            None => unmodeled,
        },
        (1, "movimm32_shift" | "movimm64_shift") => match single_run(first) {
            Some(field) => format!(
                "Operand::WideImmediateShift {{ field: {field}, width: {} }}",
                width(&first.llvm_type)
            ),
            None => unmodeled,
        },
        (
            1,
            "movimm32_imm" | "imm0_15" | "imm0_31" | "imm0_63" | "imm32_0_15" | "imm32_0_31"
            | "uimm6" | "uimm6s16" | "uimm8_32b" | "uimm8_64b" | "timm32_0_65535" | "uimm16"
            | "barrier_op" | SELECTOR | "tbz_imm0_31_diag" | "tbz_imm32_63" | "imm0_127",
        ) => match single_run(first) {
            Some(field) => format!("Operand::UnsignedImmediate({field})"),
            // An arrangement split over Q and size.
            None if first.llvm_type == SELECTOR => {
                let fields: Vec<String> = first.runs.iter().map(Run::render).collect();
                format!("Operand::SplitImmediate(&[{}])", fields.join(", "))
            }
            None => unmodeled,
        },
        (
            1,
            "simm9" | "simm9s16" | "uimm12s1" | "uimm12s2" | "uimm12s4" | "uimm12s8" | "uimm12s16"
            | "simm7s4" | "simm7s8" | "simm7s16",
        ) => {
            let Some(field) = single_run(first) else {
                return unmodeled;
            };
            let signedness = if first.llvm_type.starts_with('s') {
                "Signedness::Signed"
            } else {
                "Signedness::Unsigned"
            };
            // The units of the offset follow the `s` that ends the type's bit count, in bytes.
            let units: u32 = first
                .llvm_type
                .rsplit_once('s')
                .and_then(|(_, units)| units.parse().ok())
                .unwrap_or(1);
            format!(
                "Operand::AddressOffset {{ field: {field}, signedness: {signedness}, scale: {} }}",
                units.trailing_zeros()
            )
        }
        (1, "WSeqPairClassOperand" | "XSeqPairClassOperand") => match single_run(first) {
            Some(number) => format!(
                "Operand::GeneralPurposeRegisterPair {{ number: {number}, width: {} }}",
                if first.llvm_type.starts_with('X') {
                    "RegisterWidth::Bits64"
                } else {
                    "RegisterWidth::Bits32"
                }
            ),
            None => unmodeled,
        },
        // TBZ's bit number, b5:b40, as Arm's one encoding has it for both register widths.
        (1, "rprfop" | "tbz_imm0_63") => {
            let fields: Vec<String> = first.runs.iter().map(Run::render).collect();
            format!("Operand::SplitImmediate(&[{}])", fields.join(", "))
        }
        (1, "prfop") => match single_run(first) {
            Some(field) => format!("Operand::UnsignedImmediate({field})"),
            None => unmodeled,
        },
        // LDRAA's offset, S:imm9 in doublewords.
        (1, "simm10Scaled") => {
            let fields: Vec<String> = first.runs.iter().map(Run::render).collect();
            format!(
                "Operand::SplitAddressOffset {{ fields: &[{}], scale: {} }}",
                fields.join(", "),
                u64::BITS.trailing_zeros() - u8::BITS.trailing_zeros()
            )
        }
        (1, "simm8_32b" | "simm8_64b") => match single_run(first) {
            Some(field) => format!("Operand::SignedImmediate({field})"),
            None => unmodeled,
        },
        (1, "ccode") => match single_run(first) {
            Some(field) => format!("Operand::Condition({field})"),
            None => unmodeled,
        },
        (
            1,
            "adrlabel" | "adrplabel" | "am_b_target" | "am_bl_target" | "am_brcond" | "am_tbrcond"
            | "am_ldrlit",
        ) => {
            // The units of the offset, as a left shift of its bytes.
            let scale = match first.llvm_type.as_str() {
                "adrlabel" => 0,
                "adrplabel" => PAGE_SCALE,
                _ => INSTRUCTION_SCALE,
            };
            let fields: Vec<String> = first.runs.iter().map(Run::render).collect();
            format!(
                "Operand::ProgramCounterOffset {{ fields: &[{}], scale: {scale} }}",
                fields.join(", ")
            )
        }
        _ => unmodeled,
    }
}
