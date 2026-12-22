//! The reader writes Rust as text, so nothing but the compiler of a finished
//! card tells it that a name it writes is no name the DSL has. A rule only one
//! card of the corpus reaches keeps such a slip until that card is let in, so
//! every name is held against the DSL's own sources here.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

/// The DSL types whose names the reader spells out.
const TYPES: [&str; 8] = [
    "Amount",
    "Condition",
    "Effect",
    "Filter",
    "Modifier",
    "ReplacementRule",
    "TargetSpec",
    "Trigger",
];

fn rust_files(dir: &Path, skip: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).expect("source directory") {
        let path = entry.expect("directory entry").path();
        if path.is_dir() {
            if path.file_name().is_none_or(|name| name != skip) {
                files.extend(rust_files(&path, skip));
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            files.push(path);
        }
    }
    files.sort();
    files
}

fn identifier(text: &str) -> &str {
    let end = text
        .find(|c: char| !c.is_ascii_alphanumeric() && c != '_')
        .unwrap_or(text.len());
    &text[..end]
}

/// Variants, constants and constructors, by the type that has them.
fn vocabulary() -> BTreeMap<&'static str, BTreeSet<String>> {
    let dsl = Path::new(env!("CARGO_MANIFEST_DIR")).join("../baylee-cards-dsl/src");
    let mut names: BTreeMap<&'static str, BTreeSet<String>> = BTreeMap::new();
    for file in rust_files(&dsl, "tests") {
        let text = std::fs::read_to_string(&file).expect("DSL source");
        let mut within = None;
        for line in text.lines() {
            if line.starts_with('}') {
                within = None;
            }
            for (head, is_enum) in [("pub enum ", true), ("impl ", false)] {
                if let Some(rest) = line.strip_prefix(head) {
                    let name = identifier(rest);
                    within = TYPES
                        .into_iter()
                        .find(|known| *known == name && rest[name.len()..].starts_with(" {"))
                        .map(|known| (known, is_enum));
                }
            }
            let (Some((known, is_enum)), Some(item)) = (within, line.strip_prefix("    ")) else {
                continue;
            };
            let name = if is_enum {
                identifier(item)
            } else {
                identifier(
                    item.strip_prefix("pub const fn ")
                        .or_else(|| item.strip_prefix("pub const "))
                        .or_else(|| item.strip_prefix("pub fn "))
                        .unwrap_or_default(),
                )
            };
            if !name.is_empty() {
                names.entry(known).or_default().insert(name.to_owned());
            }
        }
    }
    names
}

/// A literal that is nothing but the name (or its beginning) is usually held
/// against text the reader already wrote, and may be a prefix of several
/// names. It is written when it becomes a value on the spot.
fn only_compared(before: &str, name_on: &str) -> bool {
    let rest = &name_on[identifier(name_on).len()..];
    let Some(after) = rest.strip_prefix('(').unwrap_or(rest).strip_prefix('"') else {
        return false;
    };
    before.ends_with('"')
        && !before.contains(" => ")
        && ![".to_string()", ".to_owned()", ".into()"]
            .iter()
            .any(|made| after.starts_with(made))
}

#[test]
fn every_name_the_reader_writes_exists_in_the_dsl() {
    let names = vocabulary();
    for (known, floor) in [("Effect", 300), ("Filter", 100), ("Condition", 100)] {
        let read = names[known].len();
        assert!(
            read >= floor,
            "{read} names of {known}: the walk has gone blind"
        );
    }

    let reader = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/scriptgen");
    let mut written = 0_usize;
    let mut unknown = BTreeSet::new();
    for file in rust_files(&reader, "tests") {
        let text = std::fs::read_to_string(&file).expect("reader source");
        for line in text.lines().map(str::trim_start) {
            if line.starts_with("//") {
                continue;
            }
            for known in TYPES {
                for (at, head) in line.match_indices(&format!("{known}::")) {
                    // `AltCondition::` is another type's name.
                    if line[..at].ends_with(|c: char| c.is_ascii_alphanumeric() || c == '_') {
                        continue;
                    }
                    let name = identifier(&line[at + head.len()..]);
                    if name.is_empty() || only_compared(&line[..at], &line[at + head.len()..]) {
                        continue;
                    }
                    written += 1;
                    if !names[known].contains(name) {
                        unknown.insert(format!("{known}::{name}"));
                    }
                }
            }
        }
    }
    assert!(
        written >= 2_000,
        "{written} names read: the walk has gone blind"
    );
    assert!(
        unknown.is_empty(),
        "the reader writes names the DSL does not have: {unknown:?}"
    );
}
