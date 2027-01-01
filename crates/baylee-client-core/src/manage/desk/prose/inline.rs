//! Inline markup. An unpaired delimiter remains ordinary text. A pair
//! visits only its contents and there are at most DEPTH pairs around a run.

use super::{Budget, DEPTH};
use crate::lobby::gateway_info::{address_host, web_address};

/// Only a full, checked web address can leave the viewer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address(String);

impl Address {
    fn read(raw: &str) -> Option<Self> {
        if raw.contains(['\\', '�']) || raw.trim() != raw {
            return None;
        }
        let plain = web_address(raw)?;
        address_host(&plain)?;
        let url = url::Url::parse(&plain).ok()?;
        if !url.has_host() || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        web_address(url.as_str()).map(Self)
    }

    /// The same spelling is shown and opened.
    pub fn url(&self) -> &str {
        &self.0
    }

    /// Actual host with a non-default port, always beside the label.
    pub fn host(&self) -> &str {
        address_host(&self.0).unwrap_or_default()
    }
}

/// Independent decorations on a run of text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Style(u8);

impl Style {
    /// Strong emphasis.
    pub fn bold(self) -> bool {
        self.0 & 1 != 0
    }
    /// Emphasis.
    pub fn italic(self) -> bool {
        self.0 & 2 != 0
    }
    /// Strike through.
    pub fn struck(self) -> bool {
        self.0 & 4 != 0
    }
    /// Literal inline source.
    pub fn code(self) -> bool {
        self.0 & 8 != 0
    }
}

/// An image is a link whose text is the description. There is no image
/// source here and no way to ask for one.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Run {
    /// What to read.
    pub text: String,
    /// Its decoration.
    pub style: Style,
    /// Only for a checked link.
    pub link: Option<Address>,
}

fn literal(text: &str) -> Run {
    Run {
        text: text.to_owned(),
        ..Run::default()
    }
}

// Only ever look ahead a short distance for a label and target. An
// unmatched '[' cannot make us scan the rest of the paragraph each time.
fn link(s: &str) -> Option<(Run, usize)> {
    let prefix = if s.starts_with("![") {
        2
    } else if s.starts_with('[') {
        1
    } else {
        return None;
    };
    let part = &s[prefix..s.floor_char_boundary(1024)];
    let (label, rest) = part.split_once("](")?;
    if label.contains('[') {
        return None;
    }
    let mut depth = 0;
    for (i, c) in rest.char_indices() {
        match c {
            '(' => depth += 1,
            ')' if depth == 0 => {
                let target = &rest[..i];
                let end = prefix + label.len() + 2 + i + 1;
                let Some(url) = Address::read(target) else {
                    return Some((literal(&s[..end]), end));
                };
                let mut run = literal(if label.is_empty() { url.host() } else { label });
                run.link = Some(url);
                return Some((run, end));
            }
            ')' => depth -= 1,
            _ => {}
        }
    }
    None
}

fn marker(s: &str) -> Option<(&'static str, u8)> {
    [
        ("***", 3),
        ("___", 3),
        ("**", 1),
        ("__", 1),
        ("~~", 4),
        ("*", 2),
        ("_", 2),
    ]
    .into_iter()
    .find(|(mark, _)| s.starts_with(mark))
}

fn angle(s: &str) -> Option<(Run, usize)> {
    let s = s.strip_prefix('<')?;
    let i = s[..s.floor_char_boundary(1024)].find('>')?;
    let target = &s[..i];
    let run = Address::read(target).map_or_else(
        || literal(&format!("<{target}>")),
        |url| Run {
            text: url.url().to_owned(),
            link: Some(url),
            ..Run::default()
        },
    );
    Some((run, i + 2))
}

// A bare address in a sentence. A final full stop or the closing
// parenthesis of the surrounding sentence belongs to the sentence.
fn bare(text: &str, s: &str) -> Option<(Run, usize)> {
    if !(s.starts_with("https://") || s.starts_with("http://")) {
        return None;
    }
    let before = &text[..text.len() - s.len()];
    if !before.is_empty() && !before.ends_with(|c: char| c.is_whitespace() || "([>".contains(c)) {
        return None;
    }
    let mut end = 0;
    let mut depth = 0;
    for (i, c) in s.char_indices() {
        match c {
            '<' | '>' | '`' | '"' => break,
            ')' if depth == 0 => break,
            '(' => depth += 1,
            ')' => depth -= 1,
            _ if c.is_whitespace() => break,
            _ => {}
        }
        end = i + c.len_utf8();
        if end > 1024 {
            return None;
        }
    }
    let label = s[..end].trim_end_matches(['.', ',', ':', ';', '!', '?', '*', '~']);
    let mut run = literal(label);
    run.link = Some(Address::read(label)?);
    Some((run, label.len()))
}

pub(super) fn runs(text: &str, budget: &mut Budget) -> Vec<Run> {
    let mut out = Vec::new();
    let mut stack: Vec<(&str, usize)> = Vec::new();
    let mut s = text;
    let mut plain = String::new();
    let flush = |out: &mut Vec<Run>, plain: &mut String| {
        if !plain.is_empty() {
            out.push(Run {
                text: std::mem::take(plain),
                ..Run::default()
            });
        }
    };
    while let Some(c) = s.chars().next() {
        if out.len() + 2 > budget.runs {
            budget.cut = true;
            break;
        }
        if c == '\\' && s.as_bytes().get(1).is_some_and(u8::is_ascii_punctuation) {
            plain.push(char::from(s.as_bytes()[1]));
            s = &s[2..];
            continue;
        }
        if let Some((run, used)) = link(s).or_else(|| angle(s)).or_else(|| bare(text, s)) {
            flush(&mut out, &mut plain);
            if run.link.is_some() && !budget.link() {
                break;
            }
            out.push(run);
            s = &s[used..];
            continue;
        }
        if c == '`' {
            let ticks = s.bytes().take_while(|&b| b == b'`').count();
            let rest = &s[ticks..];
            if let Some(end) = rest.find(&s[..ticks]) {
                flush(&mut out, &mut plain);
                out.push(Run {
                    style: Style(8),
                    ..literal(&rest[..end])
                });
                s = &rest[end + ticks..];
                continue;
            }
            plain.push_str(s);
            break;
        }
        if let Some((mark, bit)) = marker(s) {
            let next = &s[mark.len()..];
            let inside_word = mark.starts_with('_')
                && plain.ends_with(char::is_alphanumeric)
                && next.starts_with(char::is_alphanumeric);
            if !inside_word {
                if let Some(&(top, open)) = stack.last()
                    && top == mark
                {
                    flush(&mut out, &mut plain);
                    stack.pop();
                    if out.len() > open + 1 {
                        out[open].text.clear();
                        for run in &mut out[open + 1..] {
                            run.style.0 |= bit;
                        }
                    } else {
                        plain.push_str(mark);
                    }
                } else if stack.len() < DEPTH && !next.starts_with(char::is_whitespace) {
                    flush(&mut out, &mut plain);
                    stack.push((mark, out.len()));
                    out.push(literal(mark));
                } else {
                    plain.push_str(mark);
                }
                s = next;
                continue;
            }
        }
        plain.push(c);
        s = &s[c.len_utf8()..];
    }
    flush(&mut out, &mut plain);
    budget.runs = budget.runs.saturating_sub(out.len());
    out.retain(|r| !r.text.is_empty());
    out
}
