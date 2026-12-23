//! A card's printed text as the clauses its abilities are held against.

use super::definition::Shape;
use super::strip_reminders;

/// One printed ability.
#[derive(Clone, Debug)]
pub(crate) struct Clause {
    pub(crate) shape: Shape,
    /// The paragraph as printed, for the report.
    pub(crate) printed: String,
    /// What it says: lower case, without reminder text, the card's own name
    /// written `~`, its cost and its chapter numbers taken off.
    pub(crate) says: String,
}

/// The clauses of a printed text. Bulleted modes belong to the paragraph
/// that asks for the choice.
pub(crate) fn clauses(printed: &str, names: &[String]) -> Vec<Clause> {
    let mut out: Vec<Clause> = Vec::new();
    for line in printed.lines() {
        let line = line.trim();
        let mut says = strip_reminders(line);
        for name in names {
            says = without_name(&says, name);
        }
        let says = says.trim().to_lowercase().replace('\u{2019}', "'");
        if says.is_empty() {
            continue;
        }
        if says.starts_with('\u{2022}')
            && let Some(last) = out.last_mut()
        {
            last.printed.push(' ');
            last.printed.push_str(line);
            last.says.push(' ');
            last.says
                .push_str(says.trim_start_matches('\u{2022}').trim());
            continue;
        }
        let (shape, says) = shaped(&says);
        out.push(Clause {
            shape,
            printed: line.to_string(),
            says,
        });
    }
    out
}

/// The names a card calls itself by: in full, and what stands before the
/// comma or the first "of" of a legend's.
pub(crate) fn names(full: &str) -> Vec<String> {
    let mut out = Vec::new();
    for face in full.split(" // ") {
        out.push(face.to_string());
        for short in [
            face.split(',').next(),
            face.split(" of ").next(),
            face.split(" the ").next(),
        ] {
            let short = short.unwrap_or_default().trim();
            // One common word is no name: "Fire" of "Fire // Ice" is.
            if short.len() > 3 && short != face {
                out.push(short.to_string());
            }
        }
    }
    out.sort_by_key(|name| std::cmp::Reverse(name.len()));
    out.dedup();
    out
}

fn without_name(text: &str, name: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find(name) {
        let end = at + name.len();
        let apart = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
        let whole = apart(rest[..at].chars().next_back()) && apart(rest[end..].chars().next());
        out.push_str(&rest[..at]);
        out.push_str(if whole { "~" } else { name });
        rest = &rest[end..];
    }
    out.push_str(rest);
    out
}

fn shaped(says: &str) -> (Shape, String) {
    if let Some((chapters, text)) = says.split_once(" \u{2014} ") {
        let numbers: Option<Vec<u32>> = chapters.split(", ").map(roman).collect();
        if let Some(numbers) = numbers {
            return (Shape::Chapter(numbers), text.to_string());
        }
    }
    let loyal = says.trim_start_matches('[');
    if loyal.starts_with(['+', '\u{2212}', '0'])
        && let Some((cost, text)) = loyal.split_once(':')
        && cost.chars().all(|c| "+\u{2212}0123456789x]".contains(c))
    {
        return (Shape::Loyalty, text.trim().to_string());
    }
    // An ability word or a keyword's name stands before the dash.
    let said = match says.split_once(" \u{2014} ") {
        Some((word, text)) if word.split(' ').count() <= 4 && !word.contains(['.', ':', ',']) => {
            text
        }
        _ => says,
    };
    if let Some(at) = own_colon(said) {
        return (Shape::Activated, said[at + 1..].trim().to_string());
    }
    if [
        "when ",
        "whenever ",
        "at the beginning ",
        "at end ",
        "at the end ",
    ]
    .iter()
    .any(|start| said.starts_with(start))
    {
        return (Shape::Triggered, said.to_string());
    }
    let sentence = said.trim_end_matches('"').ends_with(['.', '!']) || said.starts_with("enchant ");
    let shape = if sentence {
        Shape::Plain
    } else {
        Shape::Keyword
    };
    (shape, said.to_string())
}

/// Where a cost ends, outside quotation marks and before the first full stop.
fn own_colon(says: &str) -> Option<usize> {
    let mut quoted = false;
    for (at, c) in says.char_indices() {
        match c {
            '"' => quoted = !quoted,
            '.' if !quoted => return None,
            ':' if !quoted => return Some(at),
            _ => {}
        }
    }
    None
}

fn roman(numeral: &str) -> Option<u32> {
    const NUMERALS: &[&str] = &["i", "ii", "iii", "iv", "v", "vi", "vii", "viii", "ix", "x"];
    let at = NUMERALS.iter().position(|own| *own == numeral.trim())?;
    u32::try_from(at + 1).ok()
}
