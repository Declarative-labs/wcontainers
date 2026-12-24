//! Compares clang's record layouts of Mesa's headers with the fields the generator carries.
//!
//! It is the independent count of Mesa's fields (AC8, after the check of ce6790aaa): clang's own record layouts of
//! Mesa's headers (`clang -fsyntax-only -Xclang -fdump-record-layouts` over the direct crate's flat.c) compared field
//! by field with what the glue's test printed (`FIELD` and `LEFT` rows of tests/layouts.rs, made from the generator's
//! reading of the same headers). Every structure the flat forms carry must have, in clang's layout, exactly the fields
//! the generator carries or leaves out, by name, each at the offset C's offsetof gave and each bit-field of the width
//! the generator read. A field the header reader drops (as it dropped `min_lod` of `float min_lod, max_lod;`) is a
//! field clang lists and the generator does not: it fails here.
//!
//!   api-crate-generator gallium-layouts <clang record dump> <test output>

use std::collections::BTreeMap;
use std::fmt::Write as _;

use crate::cheader::{STRUCT_PREFIX, UNION_PREFIX};

/// The bar between a dump line's offset and its text.
const BAR: char = '|';
/// The mark between a bit-field's byte offset and its bits.
const BITS_START: char = ':';
/// The mark between a bit-field's first and last bit.
const BITS_RANGE: char = '-';
/// The line clang writes, alone, before each record's layout.
const RECORD_START: &str = "*** Dumping AST Record Layout";
/// The depth of a record's own line in its dump.
const TOP_DEPTH: usize = 0;
/// The start of an unnamed record's name in clang's dump (`(unnamed at p_state.h:1:1)`).
const UNNAMED_START: char = '(';
/// The end of an unnamed record's name, where no field name follows it.
const UNNAMED_END: char = ')';
/// Clang's name of an anonymous structure or union.
const ANONYMOUS: &str = "(anonymous";
/// Clang's name of a structure or union declared in place and named.
const UNNAMED: &str = "(unnamed";
/// The space before a field's name.
const NAME_SEPARATOR: char = ' ';
/// The mark between a structure's name and the name of a record declared in it (`pipe_draw_info.index`).
const NESTED_SEPARATOR: char = '.';
/// The first word of the test's row of a carried field.
const FIELD_ROW: &str = "FIELD";
/// The word before a carried field's offset in Mesa's structure.
const MESA_OFFSET: &str = "mesa_offset";
/// The word before a carried field's size in Mesa's structure.
const MESA_SIZE: &str = "mesa_size";
/// The word before a carried field's offset in the flat form.
const FLAT_OFFSET: &str = "flat_offset";
/// The word before a carried field's size in the flat form.
const FLAT_SIZE: &str = "flat_size";
/// The word before a carried field's width in bits (0 when it is no bit-field).
const WIDTH: &str = "bits";
/// The first word of the test's row of a field left out.
const LEFT_ROW: &str = "LEFT";
/// The first word of the test's row of its count of fields.
const COUNT_ROW: &str = "FIELDS";
/// The word after the first of the test's row of its count of fields.
const AGREE: &str = "AGREE";

/// One field as clang lays it out.
///
/// It holds the field's name, its byte offset from the structure holding it, and its width if it is a bit-field.
#[derive(Debug, Clone)]
struct ClangField {
    name: String,
    offset: u64,
    bits: Option<u64>,
}

/// What a line of the dump belongs to.
///
/// It is the structure (by the generator's name) its fields go to with that structure's own offset, or nothing (the
/// fields of a structure held by value, which has its own dump).
type Target = Option<(String, u64)>;

/// Splits a line of the dump into its offset, bits, depth and text.
///
/// `   8 |   float min_lod` and ` 1:0-2 |   unsigned int wrap_s` are such lines.
fn line_parts(line: &str) -> Option<(u64, Option<u64>, usize, &str)> {
    let (left, right) = line.split_once(BAR)?;
    let left = left.trim();
    if left.is_empty() {
        return None;
    }
    let (offset, bits) = match left.split_once(BITS_START) {
        Some((byte, range)) => {
            let (first, last) = range.split_once(BITS_RANGE)?;
            let width = last.parse::<u64>().ok()? + 1 - first.parse::<u64>().ok()?;
            (byte.parse().ok()?, Some(width))
        }
        None => (left.parse().ok()?, None),
    };
    let text = right.trim_start();
    let spaces = right.len() - text.len();
    // Clang writes one space after the bar and two more a level: half of an odd count is the level.
    Some((offset, bits, spaces / 2, text))
}

/// Returns every structure of the dump with its fields, by the generator's names.
///
/// `pipe_draw_info.index` names a union declared inside `pipe_draw_info` and named `index`; the fields of an anonymous
/// structure or union are the structure's around it, as the generator reads them.
fn clang_structures(dump: &str) -> BTreeMap<String, Vec<ClangField>> {
    let mut out: BTreeMap<String, Vec<ClangField>> = BTreeMap::new();
    // Each record's lines, from the line after its start to the next start; lines before the first start are none.
    let mut records: Vec<Vec<&str>> = Vec::new();
    for line in dump.lines() {
        if line == RECORD_START {
            records.push(Vec::new());
        } else if let Some(record) = records.last_mut() {
            record.push(line);
        }
    }
    for record in records {
        let mut lines = record.into_iter().filter_map(line_parts);
        // The first line is the record's own, at the top depth in every dump clang writes.
        let Some((_, _, _, first)) = lines.next() else { continue };
        let Some(top) = first.strip_prefix(STRUCT_PREFIX).or_else(|| first.strip_prefix(UNION_PREFIX)) else { continue };
        // An unnamed record's own dump: its fields are read inside the named record holding it.
        if top.contains(UNNAMED_START) || out.contains_key(top) {
            continue;
        }
        out.insert(top.to_string(), Vec::new());
        let mut stack: Vec<(usize, Target)> = vec![(TOP_DEPTH, Some((top.to_string(), u64::MIN)))];
        for (offset, bits, depth, text) in lines {
            while stack.last().is_some_and(|(at, _)| *at >= depth) {
                stack.pop();
            }
            let Some((_, target)) = stack.last().cloned() else { break };
            let Some((structure, base)) = target else {
                stack.push((depth, None));
                continue;
            };
            let unnamed = text.contains(ANONYMOUS) || text.contains(UNNAMED);
            if unnamed && text.ends_with(UNNAMED_END) {
                // An anonymous structure or union: its fields are this structure's.
                stack.push((depth, Some((structure, base))));
                continue;
            }
            let name = text.rsplit(NAME_SEPARATOR).next().unwrap_or_default().to_string();
            out.entry(structure.clone()).or_default().push(ClangField { name: name.clone(), offset: offset - base, bits });
            if unnamed {
                // A structure or union declared in place and named: the generator's `outer.name`.
                let nested = format!("{structure}{NESTED_SEPARATOR}{name}");
                out.entry(nested.clone()).or_default();
                stack.push((depth, Some((nested, offset))));
            } else {
                stack.push((depth, None));
            }
        }
    }
    out
}

/// One `FIELD` row of the test: structure, field, Mesa offset (None for a bit-field), width.
struct Printed {
    field: String,
    mesa_offset: Option<u64>,
    bits: u64,
}

/// Compares; Ok with the report when every structure agrees, Err with it otherwise.
pub fn compare(dump: &str, printed: &str) -> Result<String, String> {
    let clang = clang_structures(dump);
    let mut carried: BTreeMap<String, Vec<Printed>> = BTreeMap::new();
    let mut left: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut agreed: Option<usize> = None;
    for line in printed.lines() {
        let words: Vec<&str> = line.split_whitespace().collect();
        match words.as_slice() {
            [FIELD_ROW, structure, field, MESA_OFFSET, offset, MESA_SIZE, _, FLAT_OFFSET, _, FLAT_SIZE, _, WIDTH, bits] => {
                // A row whose width is no number is not read, so the count the test printed fails.
                if let Ok(bits) = bits.parse() {
                    carried.entry((*structure).to_string()).or_default().push(Printed { field: (*field).to_string(), mesa_offset: offset.parse().ok(), bits });
                }
            }
            [LEFT_ROW, structure, field] => left.entry((*structure).to_string()).or_default().push((*field).to_string()),
            [COUNT_ROW, AGREE, count] => agreed = count.parse().ok(),
            _ => {}
        }
    }
    let mut report = String::new();
    let mut problems = Vec::new();
    // Every row the test printed was read (a row sharing its line with other output would be missed).
    let rows: usize = carried.values().map(Vec::len).sum();
    if agreed != Some(rows) {
        problems.push(format!("the test printed {agreed:?} fields, {rows} rows read"));
    }
    let (mut fields, mut offsets, mut widths): (usize, usize, usize) = Default::default();
    for (structure, rows) in &carried {
        let Some(theirs) = clang.get(structure) else {
            problems.push(format!("{structure}: no record layout in clang's dump"));
            continue;
        };
        let left_here = left.get(structure).cloned().unwrap_or_default();
        let ours = rows.len() + left_here.len();
        let _ = writeln!(report, "  {structure}: clang {} fields, generator {ours} ({} carried, {} left out)", theirs.len(), rows.len(), left_here.len());
        if theirs.len() != ours {
            problems.push(format!("{structure}: clang counts {} fields, the generator {ours}", theirs.len()));
        }
        for field in theirs {
            let is_left = left_here.contains(&field.name);
            match rows.iter().find(|row| row.field == field.name) {
                Some(row) => {
                    fields += 1;
                    match (row.mesa_offset, field.bits) {
                        (Some(offset), None) if offset == field.offset => offsets += 1,
                        (None, Some(width)) if width == row.bits => widths += 1,
                        _ => problems.push(format!("{structure}.{}: clang offset {} width {:?}, generator offset {:?} width {}", field.name, field.offset, field.bits, row.mesa_offset, row.bits)),
                    }
                }
                None if is_left => {}
                None => problems.push(format!("{structure}.{}: in clang's layout, neither carried nor left out by the generator", field.name)),
            }
        }
        for row in rows {
            if !theirs.iter().any(|field| field.name == row.field) {
                problems.push(format!("{structure}.{}: carried by the generator, not in clang's layout", row.field));
            }
        }
    }
    let _ = writeln!(report, "FIELD LAYOUTS: {} structures, {fields} fields carried ({offsets} offsets equal, {widths} bit-field widths equal); PROBLEMS {}", carried.len(), problems.len());
    for problem in &problems {
        let _ = writeln!(report, "  {problem}");
    }
    if problems.is_empty() && fields > 0 { Ok(report) } else { Err(report) }
}

#[cfg(test)]
mod tests {
    use super::{compare, line_parts};

    /// Checks that a line of clang's dump is read as clang writes it.
    ///
    /// Its parts are its byte offset, a bit-field's bits `first-last` as a width, its depth (two spaces a level after
    /// the bar's one) and its text; a line with nothing left of the bar is none.
    #[test]
    fn a_dump_lines_parts_are_read_as_clang_writes_them() {
        assert_eq!(line_parts("     8:3-5 |   unsigned int x"), Some((8, Some(3), 1, "unsigned int x")));
        assert_eq!(line_parts("        12 |     float b"), Some((12, None, 2, "float b")));
        assert_eq!(line_parts("           | [sizeof=24, align=4]"), None);
    }

    const DUMP: &str = "
*** Dumping AST Record Layout
         0 | struct pipe_sampler_state
     0:0-2 |   unsigned int wrap_s
         4 |   float min_lod
         8 |   float max_lod
        12 |   union pipe_sampler_state::(unnamed at p_state.h:1:1) u
        12 |     unsigned int a
        12 |     float b
        16 |   union pipe_sampler_state::(anonymous at p_state.h:2:2)
        16 |     unsigned int c
        20 |   struct pipe_box box
        20 |     int x
           | [sizeof=24, align=4]
";

    /// Checks that rows missing a field the dump lists fail.
    ///
    /// The test's rows with every field agree; with the first name of `float min_lod, max_lod;` dropped, as the header
    /// reader dropped it, they fail on min_lod.
    #[test]
    fn a_dropped_field_fails() {
        let all = "FIELD pipe_sampler_state wrap_s mesa_offset bits mesa_size bits flat_offset 0 flat_size 4 bits 3
FIELD pipe_sampler_state min_lod mesa_offset 4 mesa_size 4 flat_offset 4 flat_size 4 bits 0
FIELD pipe_sampler_state max_lod mesa_offset 8 mesa_size 4 flat_offset 8 flat_size 4 bits 0
FIELD pipe_sampler_state u mesa_offset 12 mesa_size 4 flat_offset 12 flat_size 8 bits 0
FIELD pipe_sampler_state c mesa_offset 16 mesa_size 4 flat_offset 20 flat_size 4 bits 0
FIELD pipe_sampler_state box mesa_offset 20 mesa_size 4 flat_offset 24 flat_size 4 bits 0
FIELD pipe_sampler_state.u a mesa_offset 0 mesa_size 4 flat_offset 0 flat_size 4 bits 0
FIELD pipe_sampler_state.u b mesa_offset 0 mesa_size 4 flat_offset 4 flat_size 4 bits 0
FIELDS AGREE 8
";
        assert!(compare(DUMP, all).is_ok(), "{:?}", compare(DUMP, all));
        let dropped: String = all.lines().filter(|line| !line.contains(" min_lod ")).map(|line| format!("{line}\n")).collect::<String>().replace("FIELDS AGREE 8", "FIELDS AGREE 7");
        let report = compare(DUMP, &dropped).expect_err("a dropped field must fail");
        assert!(report.contains("pipe_sampler_state.min_lod: in clang's layout, neither carried nor left out"), "{report}");
        let moved = all.replace("max_lod mesa_offset 8", "max_lod mesa_offset 12");
        assert!(compare(DUMP, &moved).is_err());
        // A row the comparison could not read (sharing its line with other output) fails too.
        let hidden = all.replacen("FIELD pipe_sampler_state wrap_s", "test fields_agree ... FIELD pipe_sampler_state wrap_s", 1);
        assert!(compare(DUMP, &hidden).is_err());
        // A row whose width is no number is not read.
        let unreadable = all.replace("max_lod mesa_offset 8 mesa_size 4 flat_offset 8 flat_size 4 bits 0", "max_lod mesa_offset 8 mesa_size 4 flat_offset 8 flat_size 4 bits wide");
        let report = compare(DUMP, &unreadable).expect_err("an unread row must fail");
        assert!(report.contains("\n  the test printed Some(8) fields, 7 rows read\n"), "{report}");
    }

    /// Checks that only the first dump of each named structure is its layout.
    ///
    /// Lines before the first start line add nothing; a line that only holds the start's text, after other text or with
    /// spaces around it, is no start. An unnamed
    /// record's own dump, a second dump of a structure read already, a dump with no row and a C++ class's dump add
    /// nothing, and the dumps after them are still read; a named union's dump is read as a structure's is.
    #[test]
    fn only_the_first_dump_of_a_named_structure_counts() {
        // Lines that hold the start's text but are not exactly it: after other text, with spaces around, with spaces after.
        const NOT_STARTS: &str = "x *** Dumping AST Record Layout\n         0 | struct pipe_after_a_line_ending_in_the_start\n  *** Dumping AST Record Layout  \n         0 | struct pipe_after_a_start_with_spaces_around\n*** Dumping AST Record Layout   \n         0 | struct pipe_after_a_start_with_spaces_after";
        let again = format!(
            "*** Dumping AST Record Layout, as text inside a line
         0 | struct pipe_before_any_start
{NOT_STARTS}
{DUMP}
*** Dumping AST Record Layout
         0 | union pipe_sampler_state::(anonymous at p_state.h:2:2)
         0 |   unsigned int c
           | [sizeof=4, align=4]

*** Dumping AST Record Layout
         0 | struct pipe_sampler_state
         0 |   unsigned int other
           | [sizeof=4, align=4]

*** Dumping AST Record Layout

*** Dumping AST Record Layout
         0 | class pipe_class
         0 |   int member
           | [sizeof=4, align=4]

*** Dumping AST Record Layout
         0 | union pipe_color_union
         0 |   float f
         0 |   unsigned int ui
           | [sizeof=4, align=4]
"
        );
        let read = super::clang_structures(&again);
        let names: Vec<(&str, Vec<&str>)> = read.iter().map(|(structure, fields)| (structure.as_str(), fields.iter().map(|field| field.name.as_str()).collect())).collect();
        assert_eq!(names, [(crate::gallium_interface::COLOR_UNION, vec!["f", "ui"]), ("pipe_sampler_state", vec!["wrap_s", "min_lod", "max_lod", "u", "c", "box"]), ("pipe_sampler_state.u", vec!["a", "b"])]);
    }

    /// Checks the whole report of rows that agree with the dump.
    ///
    /// It holds each structure's counts, the fields carried, the offsets and the bit-field widths equal.
    #[test]
    fn rows_that_agree_give_the_whole_report() {
        let rows = "FIELD pipe_sampler_state wrap_s mesa_offset bits mesa_size bits flat_offset 0 flat_size 4 bits 3
FIELD pipe_sampler_state max_lod mesa_offset 8 mesa_size 4 flat_offset 8 flat_size 4 bits 0
FIELD pipe_sampler_state u mesa_offset 12 mesa_size 4 flat_offset 12 flat_size 8 bits 0
FIELD pipe_sampler_state c mesa_offset 16 mesa_size 4 flat_offset 20 flat_size 4 bits 0
FIELD pipe_sampler_state box mesa_offset 20 mesa_size 4 flat_offset 24 flat_size 4 bits 0
LEFT pipe_sampler_state min_lod
FIELD pipe_sampler_state.u a mesa_offset 0 mesa_size 4 flat_offset 0 flat_size 4 bits 0
FIELD pipe_sampler_state.u b mesa_offset 0 mesa_size 4 flat_offset 4 flat_size 4 bits 0
FIELDS AGREE 7
";
        assert_eq!(
            compare(DUMP, rows),
            Ok("  pipe_sampler_state: clang 6 fields, generator 6 (5 carried, 1 left out)
  pipe_sampler_state.u: clang 2 fields, generator 2 (2 carried, 0 left out)
FIELD LAYOUTS: 2 structures, 7 fields carried (6 offsets equal, 1 bit-field widths equal); PROBLEMS 0
"
            .to_string())
        );
        // Rows that carry nothing agree with nothing: no field compared is a failure.
        assert!(compare(DUMP, "FIELDS AGREE 0\n").is_err());
    }

    /// Checks the whole report of rows that disagree with the dump, each problem named once.
    ///
    /// The count the test printed, a structure clang has no layout of, a field count, a bit-field's width, an offset
    /// and a field clang does not have are each a problem; a field left out is not.
    #[test]
    fn rows_that_disagree_give_each_problem() {
        let rows = "FIELD pipe_sampler_state wrap_s mesa_offset bits mesa_size bits flat_offset 0 flat_size 4 bits 2
LEFT pipe_sampler_state min_lod
FIELD pipe_sampler_state max_lod mesa_offset 12 mesa_size 4 flat_offset 8 flat_size 4 bits 0
FIELD pipe_sampler_state u mesa_offset 12 mesa_size 4 flat_offset 12 flat_size 8 bits 0
FIELD pipe_sampler_state c mesa_offset 16 mesa_size 4 flat_offset 20 flat_size 4 bits 0
FIELD pipe_sampler_state box mesa_offset 20 mesa_size 4 flat_offset 24 flat_size 4 bits 0
FIELD pipe_sampler_state ghost mesa_offset 24 mesa_size 4 flat_offset 28 flat_size 4 bits 0
FIELD pipe_missing x mesa_offset 0 mesa_size 4 flat_offset 0 flat_size 4 bits 0
FIELD pipe_sampler_state.u a mesa_offset 0 mesa_size 4 flat_offset 0 flat_size 4 bits 0
FIELD pipe_sampler_state.u b mesa_offset 0 mesa_size 4 flat_offset 4 flat_size 4 bits 0
FIELDS AGREE 10
";
        assert_eq!(
            compare(DUMP, rows),
            Err("  pipe_sampler_state: clang 6 fields, generator 7 (6 carried, 1 left out)
  pipe_sampler_state.u: clang 2 fields, generator 2 (2 carried, 0 left out)
FIELD LAYOUTS: 3 structures, 7 fields carried (5 offsets equal, 0 bit-field widths equal); PROBLEMS 6
  the test printed Some(10) fields, 9 rows read
  pipe_missing: no record layout in clang's dump
  pipe_sampler_state: clang counts 6 fields, the generator 7
  pipe_sampler_state.wrap_s: clang offset 0 width Some(3), generator offset None width 2
  pipe_sampler_state.max_lod: clang offset 8 width None, generator offset Some(12) width 0
  pipe_sampler_state.ghost: carried by the generator, not in clang's layout
"
            .to_string())
        );
    }
}
