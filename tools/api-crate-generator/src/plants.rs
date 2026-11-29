//! What the generator reports of each plant list it writes (beside the crates, never in the repository): its count and
//! hash, so that the report held in reports/ (compared by tests/written.rs) holds every plant list as written.

/// The report's line of the plant list `name` holding `text`: its plants and its FNV-1a hash.
pub fn reported(name: &str, text: &str) -> String {
    let hash = text.bytes().fold(FNV_OFFSET, |hash, byte| (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME));
    format!("PLANTS {name}: {} plants, FNV-1a {hash:016x}\n", text.matches("\nplant: ").count())
}

/// A text split at its top-level commas (none inside parentheses, brackets or braces), each part trimmed; nothing for
/// an empty text.
pub fn split_top(text: &str) -> Vec<String> {
    let mut parts = Vec::new();
    let mut depth = 0_i32;
    let mut current = String::new();
    for character in text.chars() {
        match character {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            ',' if depth == 0 => {
                parts.push(std::mem::take(&mut current).trim().to_string());
                continue;
            }
            _ => {}
        }
        current.push(character);
    }
    if !current.trim().is_empty() {
        parts.push(current.trim().to_string());
    }
    parts
}

/// The first line of the shortest run of lines ending at `at` whose text occurs once in `text`, or None.
pub fn once_from(text: &str, lines: &[&str], at: usize) -> Option<usize> {
    (0..=at).rev().find(|first| text.matches(&lines[*first..=at].join("\n")).count() == 1)
}

/// Whether a C line gives memory back: a call of `free` or of a function whose name ends in `_free` or `_destroy`, as
/// a statement of its own.
fn gives_back(line: &str) -> bool {
    let statement = line.trim();
    let Some((callee, _)) = statement.split_once('(') else { return false };
    statement.ends_with(");") && !callee.contains(' ') && (callee == "free" || callee.ends_with("_free") || callee.ends_with("_destroy"))
}

/// The plants of a C file's cleanups before an early return (`path` from the repository's root): each statement giving
/// memory back that only other such statements separate from a `return` in the same block, dropped (its text with as
/// many lines before it as make it occur once).
pub fn cleanups(path: &str, text: &str) -> Result<String, String> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = String::new();
    for (at, line) in lines.iter().enumerate() {
        if !gives_back(line) {
            continue;
        }
        // (The first line from this one that gives nothing back: this one does.)
        let next = lines[at..].iter().position(|later| !gives_back(later)).map(|offset| at + offset);
        if !next.is_some_and(|next| lines[next].trim_start().starts_with("return")) {
            continue;
        }
        let first = once_from(text, &lines, at).ok_or_else(|| format!("{path}: line {}: no text before it makes it occur once", at + 1))?;
        let before = lines[first..at].join("\n");
        let _ = std::fmt::Write::write_fmt(&mut out, format_args!("\nplant: {path} line {} {} dropped\nfile: {path}\nold:\n{}\nnew:\n{before}\nend\n", at + 1, line.trim(), lines[first..=at].join("\n")));
    }
    Ok(out)
}

/// FNV-1a's 64-bit offset basis and prime.
const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

#[cfg(test)]
mod tests {
    use super::{cleanups, gives_back, once_from, reported, split_top};

    /// Parts are split at top-level commas only, and trimmed.
    #[test]
    fn split_at_top_commas() {
        assert_eq!(split_top("a, f(b, c), [d, e], {g, h} "), ["a", "f(b, c)", "[d, e]", "{g, h}"]);
        assert!(split_top(" ").is_empty());
    }

    /// The run of lines taken grows back until its text occurs once.
    #[test]
    fn once_found() {
        let lines = ["a", "x", "b", "x"];
        let text = lines.join("\n");
        assert_eq!(once_from(&text, &lines, 2), Some(2));
        assert_eq!(once_from(&text, &lines, 3), Some(2));
        assert_eq!(once_from("x\nx", &["x"], 0), None);
    }

    /// A statement freeing memory is a cleanup; a call of another name, a condition holding one, a declaration are not.
    #[test]
    fn cleanups_known() {
        assert!(gives_back("        free(c);"));
        assert!(gives_back("    wc_flat_free(out);"));
        assert!(gives_back("    _mesa_hash_table_destroy(t, NULL);"));
        assert!(!gives_back("    if (x) free(c);"));
        assert!(!gives_back("    use(c);"));
        assert!(!gives_back("    free(c)"));
    }

    /// Each cleanup before a return is dropped in a plant of its own, a run of two each alone; a cleanup that more code
    /// follows is not; the text taken with lines before it until it occurs once.
    #[test]
    fn cleanups_before_returns() {
        let text = "a()\n{\n    if (!x) {\n        free(c);\n        return NULL;\n    }\n    free(c);\n    use(c);\n}\nb()\n{\n    if (!y) {\n        free(d);\n        free(c);\n        return NULL;\n    }\n}\n";
        let planted = cleanups("f.c", text).expect("planted");
        assert_eq!(planted.matches("\nplant: ").count(), 3);
        assert!(planted.contains("\nplant: f.c line 4 free(c); dropped\nfile: f.c\nold:\n    if (!x) {\n        free(c);\nnew:\n    if (!x) {\nend\n"));
        assert!(planted.contains("\nplant: f.c line 13 free(d); dropped\nfile: f.c\nold:\n        free(d);\nnew:\n\nend\n"));
        assert!(planted.contains("\nplant: f.c line 14 free(c); dropped\nfile: f.c\nold:\n        free(d);\n        free(c);\nnew:\n        free(d);\nend\n"));
        assert!(cleanups("f.c", "    free(c);\n    return;\n    free(c);\n    return;\n").is_err(), "a cleanup that no text before makes once");
    }

    /// Each plant is counted, and the hash is FNV-1a's of the text (the empty text's is the offset basis; "a"'s is
    /// FNV-1a's published 0xaf63dc4c8601ec8c).
    #[test]
    fn counts_and_hashes() {
        assert_eq!(reported("none", ""), "PLANTS none: 0 plants, FNV-1a cbf29ce484222325\n");
        assert_eq!(reported("a", "a"), "PLANTS a: 0 plants, FNV-1a af63dc4c8601ec8c\n");
        assert!(reported("two", "head\nplant: one\nend\n\nplant: two\nend\n").starts_with("PLANTS two: 2 plants, FNV-1a "));
    }
}
