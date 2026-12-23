//! A web page as lines of plain text: headings, list entries and the rest.
//!
//! No browser and no HTML parser: a list needs the words and which of them
//! stand in a heading or an entry. Tags, comments, scripts and styles are
//! dropped, entities decoded, white space collapsed. One pass over the page,
//! whatever it holds.

use std::fmt::Write as _;

/// One line of a page. No text is empty, starts or ends with a space, or
/// holds a control character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Line {
    /// A heading and its level, 1 to 6.
    Heading(u8, String),
    /// An entry of a list.
    Item(String),
    /// Anything else.
    Text(String),
}

impl Line {
    /// Its words.
    #[must_use]
    pub fn text(&self) -> &str {
        match self {
            Self::Heading(_, text) | Self::Item(text) | Self::Text(text) => text,
        }
    }
}

/// What the text being read belongs to.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Heading(u8),
    Item,
    Text,
}

/// Elements whose content is no text of the page.
const SILENT: [&str; 7] = [
    "script", "style", "noscript", "template", "svg", "iframe", "textarea",
];

/// Elements inside a line. Every other one begins a new line, so an element
/// nobody thought of parts two words instead of joining them.
const INLINE: [&str; 20] = [
    "a", "abbr", "b", "cite", "code", "del", "em", "font", "i", "img", "ins", "mark", "q", "s",
    "small", "span", "strong", "sub", "sup", "u",
];

/// The page's lines, in order.
#[must_use]
pub fn lines(html: &str) -> Vec<Line> {
    let mut out = Vec::new();
    let mut raw = String::new();
    let mut kind = Kind::Text;
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        raw.push_str(&rest[..at]);
        rest = &rest[at..];
        if let Some(comment) = rest.strip_prefix("<!--") {
            rest = comment.split_once("-->").map_or("", |(_, after)| after);
            continue;
        }
        let Some(tag) = Tag::read(rest) else {
            // A bare `<` is text.
            raw.push('<');
            rest = &rest[1..];
            continue;
        };
        rest = &rest[tag.length..];
        if SILENT.contains(&tag.name.as_str()) {
            if !tag.closing {
                rest = after_closing(rest, &tag.name);
            }
            continue;
        }
        if INLINE.contains(&tag.name.as_str()) {
            continue;
        }
        flush(&mut raw, kind, &mut out);
        kind = match (heading(&tag.name), tag.name.as_str(), tag.closing) {
            (Some(level), _, false) => Kind::Heading(level),
            (None, "li", false) => Kind::Item,
            (Some(_), _, true) | (None, "li" | "ul" | "ol", _) => Kind::Text,
            // A paragraph or a line break inside an entry is still the entry.
            _ => kind,
        };
    }
    raw.push_str(rest);
    flush(&mut raw, kind, &mut out);
    out
}

fn flush(raw: &mut String, kind: Kind, out: &mut Vec<Line>) {
    let text = plain(raw);
    raw.clear();
    if text.is_empty() {
        return;
    }
    out.push(match kind {
        Kind::Heading(level) => Line::Heading(level, text),
        Kind::Item => Line::Item(text),
        Kind::Text => Line::Text(text),
    });
}

fn heading(name: &str) -> Option<u8> {
    match name.as_bytes() {
        [b'h', level @ b'1'..=b'6'] => Some(level - b'0'),
        _ => None,
    }
}

struct Tag {
    name: String,
    closing: bool,
    /// How many bytes it takes, its brackets included.
    length: usize,
}

impl Tag {
    /// The tag `text` begins with. One that never ends takes the rest.
    fn read(text: &str) -> Option<Self> {
        let inner = text.strip_prefix('<')?;
        let closing = inner.starts_with('/');
        let named = inner.strip_prefix('/').unwrap_or(inner);
        if !named.starts_with(|c: char| c.is_ascii_alphabetic() || c == '!' || c == '?') {
            return None;
        }
        let name: String = named
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '-')
            .take(32)
            .collect::<String>()
            .to_ascii_lowercase();
        // A `>` inside a quoted value ends nothing.
        let mut quote = None;
        for (at, byte) in text.bytes().enumerate() {
            match (quote, byte) {
                (None, b'"' | b'\'') => quote = Some(byte),
                (None, b'>') => {
                    return Some(Self {
                        name,
                        closing,
                        length: at + 1,
                    });
                }
                (Some(open), _) if open == byte => quote = None,
                _ => {}
            }
        }
        Some(Self {
            name,
            closing,
            length: text.len(),
        })
    }
}

/// What follows the closing tag of a silent element; nothing if it has none.
fn after_closing<'a>(mut text: &'a str, name: &str) -> &'a str {
    while let Some(at) = text.find("</") {
        text = &text[at..];
        let inner = &text[2..];
        let found = inner
            .get(..name.len())
            .is_some_and(|word| word.eq_ignore_ascii_case(name));
        if found {
            return inner.split_once('>').map_or("", |(_, after)| after);
        }
        text = inner;
    }
    ""
}

/// Entities decoded, white space and control characters collapsed.
fn plain(raw: &str) -> String {
    let mut decoded = String::with_capacity(raw.len());
    let mut rest = raw;
    while let Some(at) = rest.find('&') {
        decoded.push_str(&rest[..at]);
        rest = &rest[at..];
        let end = rest.bytes().take(12).position(|byte| byte == b';');
        if let Some((end, meant)) = end.and_then(|end| Some((end, entity(&rest[1..end])?))) {
            decoded.push(meant);
            rest = &rest[end + 1..];
        } else {
            decoded.push('&');
            rest = &rest[1..];
        }
    }
    decoded.push_str(rest);
    let mut out = String::with_capacity(decoded.len());
    for word in decoded
        .split(|c: char| c.is_whitespace() || c.is_control())
        .filter(|word| !word.is_empty())
    {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(word);
    }
    out
}

fn entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return char::from_u32(code);
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => ' ',
        "lsquo" => '\u{2018}',
        "rsquo" => '\u{2019}',
        "ldquo" => '\u{201c}',
        "rdquo" => '\u{201d}',
        "ndash" => '\u{2013}',
        "mdash" => '\u{2014}',
        "hellip" => '\u{2026}',
        _ => return None,
    })
}

/// Lines as text for a reader that has no page: `## ` before a heading, `- `
/// before an entry, at most `most` bytes in whole lines.
#[must_use]
pub fn written(lines: &[Line], most: usize) -> String {
    let mut out = String::new();
    for line in lines {
        let mark = match line {
            Line::Heading(..) => "## ",
            Line::Item(_) => "- ",
            Line::Text(_) => "",
        };
        if out.len() + mark.len() + line.text().len() + 1 > most {
            break;
        }
        let _ = writeln!(out, "{mark}{}", line.text());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(text: &str) -> Line {
        Line::Item(text.into())
    }

    fn text(text: &str) -> Line {
        Line::Text(text.into())
    }

    #[test]
    fn a_page_reads_as_headings_entries_and_text() {
        let page = "<html><head><title>Rules</title><style>li { color: red }</style></head>\
            <body><h2 class='x'>Ban\n  list</h2><p>As of <b>today</b>:</p>\
            <ul><li><a href=\"/a>b\" title='1 > 0'>Giant&#8217;s Tea</a></li>\
            <li><p>Two <em>words</em></p></li></ul>after<br>all</body></html>";
        assert_eq!(
            lines(page),
            [
                text("Rules"),
                Line::Heading(2, "Ban list".into()),
                text("As of today:"),
                item("Giant\u{2019}s Tea"),
                item("Two words"),
                text("after"),
                text("all"),
            ]
        );
    }

    #[test]
    fn scripts_comments_and_styles_say_nothing() {
        let page = "<li>One<script>var a = '<li>Two</li>';</script></li>\
            <!-- <li>Three</li> --><STYLE>Four</Style><li>Five</li>";
        assert_eq!(lines(page), [item("One"), item("Five")]);
        // What never ends takes the rest of the page and no more of our time.
        assert_eq!(lines("<li>One</li><script>two"), [item("One")]);
        assert_eq!(lines("<li>One</li><!-- two"), [item("One")]);
        assert_eq!(lines("<li>One</li><li title='two"), [item("One")]);
    }

    #[test]
    fn written_markup_stays_text() {
        assert_eq!(
            lines("<li>&lt;b&gt;Bold&lt;/b&gt; &amp;amp; 1 < 2 &bogus; &#0; &#x41;</li>"),
            [item("<b>Bold</b> &amp; 1 < 2 &bogus; A")]
        );
    }

    #[test]
    fn a_page_of_nothing_but_openings_is_read_once() {
        let page = "<".repeat(200_000);
        assert_eq!(lines(&page), [text(&page)]);
        let page = "<a ".repeat(100_000);
        assert_eq!(lines(&page), []);
        let page = "<script></scrip".repeat(60_000);
        assert_eq!(lines(&page), []);
        let page = "&".repeat(200_000);
        assert_eq!(lines(&page), [text(&page)]);
    }

    #[test]
    fn lines_are_written_whole_and_within_the_limit() {
        let page = [
            Line::Heading(2, "Ban list".into()),
            item("One"),
            text("Two"),
            item("Three"),
        ];
        assert_eq!(written(&page, 1000), "## Ban list\n- One\nTwo\n- Three\n");
        assert_eq!(written(&page, 20), "## Ban list\n- One\n");
        assert_eq!(written(&page, 5), "");
    }
}
