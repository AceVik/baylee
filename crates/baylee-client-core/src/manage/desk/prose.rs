//! A bounded reader for the words of a report. HTML has no special meaning.
//! No recursion, asset lookups or interpretation of addresses as commands.

mod inline;
#[cfg(test)]
mod tests;

use super::code::Language;
pub use inline::{Address, Run, Style};

const DEPTH: usize = 8;
const BYTES: usize = 64 * 1024;
const PARTS: usize = 256;
const CELLS: usize = 512;
const COLUMNS: usize = 12;

/// Stops for links and each possible source viewer, without parsing a
/// retained block a second time.
pub fn controls(text: &str) -> usize {
    let text = &text[..text.floor_char_boundary(BYTES)];
    1 + text
        .lines()
        .filter(|line| {
            let line = line.trim_start();
            line.starts_with("```") || line.starts_with("~~~")
        })
        .take(8)
        .count()
}

/// A safe display tree with an explicit end when a limit was reached.
#[derive(Debug, Default)]
pub struct Document {
    /// Parts in reading order.
    pub parts: Vec<Part>,
    /// Something was too long or too deep.
    pub cut: bool,
}

/// A block within the text.
#[derive(Debug)]
pub enum Part {
    /// A paragraph, heading or list item, possibly in a quotation.
    Words {
        /// Heading level or zero.
        level: usize,
        /// Quotation depth.
        quote: usize,
        /// Indentation of the item.
        indent: usize,
        /// Bullet, ordinal or task box.
        marker: String,
        /// The words.
        runs: Vec<Run>,
    },
    /// A horizontal rule.
    Rule,
    /// Header, then rows of cells.
    Table(Vec<Vec<Vec<Run>>>),
    /// Literal source for the ordinary viewer.
    Code(Language, String),
}

struct Budget {
    runs: usize,
    links: usize,
    cells: usize,
    fences: usize,
    cut: bool,
}

impl Budget {
    fn link(&mut self) -> bool {
        if self.links == 0 {
            self.cut = true;
            return false;
        }
        self.links -= 1;
        true
    }
}

fn clean(c: char) -> char {
    match c {
        '\n' | '\t' => c,
        '\u{61c}'
        | '\u{200b}'..='\u{200f}'
        | '\u{2028}'..='\u{202e}'
        | '\u{2060}'..='\u{206f}'
        | '\u{feff}' => '�',
        c if c.is_control() => '�',
        _ => c,
    }
}

fn cells(s: &str) -> impl Iterator<Item = &str> {
    let line = s.trim();
    let line = line.strip_prefix('|').unwrap_or(line);
    line.strip_suffix('|')
        .unwrap_or(line)
        .split('|')
        .map(str::trim)
}

fn divider(line: &str) -> bool {
    line.contains('|')
        && cells(line).all(|s| {
            let dashes = s.trim_matches(':');
            !dashes.is_empty() && dashes.bytes().all(|c| c == b'-')
        })
}

fn table(lines: &[&str], budget: &mut Budget) -> (Part, usize) {
    let columns = cells(lines[0]).count();
    let mut rows = Vec::new();
    let mut taken = 2;
    for (n, line) in lines.iter().enumerate() {
        if n == 1 {
            continue;
        }
        if !line.contains('|') {
            break;
        }
        if columns > COLUMNS || budget.cells < columns || budget.cut {
            budget.cut = true;
            break;
        }
        let mut row: Vec<_> = cells(line)
            .take(columns)
            .map(|s| inline::runs(s, budget))
            .collect();
        row.resize_with(columns, Vec::new);
        budget.cells -= columns;
        rows.push(row);
        taken = taken.max(n + 1);
    }
    (Part::Table(rows), taken)
}

fn fence(lines: &[&str], budget: &mut Budget) -> (Part, usize) {
    let first = lines[0].trim_start();
    let mark = first.as_bytes()[0];
    let ticks = first.bytes().take_while(|&b| b == mark).count();
    let lang = Language::named(first[ticks..].split_whitespace().next().unwrap_or_default());
    if budget.fences == 0 {
        budget.cut = true;
        return (Part::Rule, 1);
    }
    budget.fences -= 1;
    let mut text = String::new();
    for (i, line) in lines.iter().enumerate().skip(1) {
        let end = line.trim();
        if end.len() >= ticks && end.bytes().all(|b| b == mark) {
            return (Part::Code(lang, text), i + 1);
        }
        text.push_str(line);
        if i + 1 < lines.len() {
            text.push('\n');
        }
    }
    (Part::Code(lang, text), lines.len())
}

fn list(s: &str) -> Option<(String, &str)> {
    let digits = s.bytes().take(9).take_while(u8::is_ascii_digit).count();
    let rest = &s[digits..];
    let mark = if digits == 0 && rest.starts_with(['-', '+', '*']) {
        "•".to_owned()
    } else if digits > 0 && rest.starts_with(['.', ')']) {
        s[..=digits].to_owned()
    } else {
        return None;
    };
    let body = rest[1..].strip_prefix([' ', '\t'])?.trim_start();
    for (prefix, symbol) in [("[ ] ", "[ ]"), ("[x] ", "[✓]"), ("[X] ", "[✓]")] {
        if let Some(after) = body.strip_prefix(prefix) {
            return Some((symbol.to_owned(), after));
        }
    }
    Some((mark, body))
}

fn rule(s: &str) -> bool {
    let mut chars = s.chars().filter(|ch| !ch.is_whitespace());
    let Some(mark @ ('-' | '*' | '_')) = chars.next() else {
        return false;
    };
    chars.next() == Some(mark) && chars.next() == Some(mark) && chars.all(|c| c == mark)
}

fn heading(s: &str) -> usize {
    let n = s.bytes().take(7).take_while(|&c| c == b'#').count();
    if n <= 6 && s[n..].starts_with(char::is_whitespace) {
        n
    } else {
        0
    }
}

fn paragraph(lines: &[&str], budget: &mut Budget) -> (Part, usize) {
    let mut s = lines[0].trim_start();
    let mut quote = 0;
    while let Some(after) = s.strip_prefix('>') {
        if quote == DEPTH {
            budget.cut = true;
            break;
        }
        quote += 1;
        s = after.trim_start();
    }
    let mut level = heading(s);
    let mut used = 1;
    let mut indent = 0;
    let mut marker = String::new();
    let mut body = String::new();
    if level > 0 {
        body.push_str(s[level..].trim());
    } else if let Some((bullet, rest)) = list(s) {
        indent = (lines[0].len() - s.len()).saturating_sub(quote * 2) / 2;
        if indent > DEPTH {
            budget.cut = true;
            indent = DEPTH;
        }
        marker = bullet;
        body.push_str(rest);
    } else {
        body.push_str(s);
        for (i, line) in lines.iter().enumerate().skip(1) {
            let next = line.trim();
            if next.is_empty() || quote > 0 {
                break;
            }
            if next.bytes().all(|c| c == b'=') || next.bytes().all(|c| c == b'-') {
                level = if next.starts_with('=') { 1 } else { 2 };
                used += 1;
                break;
            }
            if next.starts_with(['>', '#'])
                || next.starts_with("```")
                || next.starts_with("~~~")
                || list(next).is_some()
                || rule(next)
                || (next.contains('|') && lines.get(i + 1).is_some_and(|s| divider(s)))
            {
                break;
            }
            body.push(if body.ends_with("  ") { '\n' } else { ' ' });
            body.push_str(line.trim_start());
            used += 1;
        }
    }
    let runs = inline::runs(&body, budget);
    (
        Part::Words {
            level,
            quote,
            indent,
            marker,
            runs,
        },
        used,
    )
}

/// Read the text once, keeping the parser's state inside this document.
/// Inline decorations never reach the next block.
pub fn read(text: &str) -> Document {
    let end = text.floor_char_boundary(BYTES);
    let safe: String = text[..end]
        .replace("\r\n", "\n")
        .chars()
        .map(clean)
        .collect();
    let lines: Vec<_> = safe.split('\n').collect();
    let mut rest = lines.as_slice();
    let mut budget = Budget {
        runs: 2048,
        cells: CELLS,
        links: 64,
        fences: 8,
        cut: false,
    };
    let mut parts = Vec::new();
    while let Some(first) = rest.first() {
        let s = first.trim();
        if s.is_empty() {
            rest = &rest[1..];
            continue;
        }
        if budget.cut || parts.len() >= PARTS {
            budget.cut = true;
            break;
        }
        let (part, used) = if s.starts_with("```") || s.starts_with("~~~") {
            fence(rest, &mut budget)
        } else if rule(s) {
            (Part::Rule, 1)
        } else if s.contains('|') && rest.get(1).is_some_and(|s| divider(s)) {
            table(rest, &mut budget)
        } else {
            paragraph(rest, &mut budget)
        };
        parts.push(part);
        rest = &rest[used..];
    }
    Document {
        parts,
        cut: budget.cut || end < text.len(),
    }
}
