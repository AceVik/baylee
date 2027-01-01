//! Source on an administration page. All offsets are UTF-8 byte boundaries.
//! Keep one copy of the source and build the index just once per block.

mod lex;
#[cfg(test)]
mod tests;
mod view;

pub use view::{Book, Piece, Row};

/// The syntax of a source block.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Language {
    /// JSON.
    Json,
    /// TOML.
    Toml,
    /// Time, level, part, message and fields.
    Log,
    /// SQL.
    Sql,
    /// Rust.
    Rust,
    /// Unified diff.
    Diff,
    /// No colour changes.
    #[default]
    Plain,
}

impl Language {
    /// A fenced block's first word.
    pub fn named(name: &str) -> Self {
        match name.to_ascii_lowercase().as_str() {
            "json" => Self::Json,
            "toml" => Self::Toml,
            "log" | "logs" => Self::Log,
            "sql" => Self::Sql,
            "rust" | "rs" => Self::Rust,
            "patch" | "diff" => Self::Diff,
            _ => Self::Plain,
        }
    }
}

/// The eight inks. A log level always retains its spelling.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Token {
    /// Ordinary words.
    Plain,
    /// Names, object keys.
    Key,
    /// Reserved words, information.
    Keyword,
    /// Quoted text, additions.
    String,
    /// Numbers and times.
    Number,
    /// Brackets, operators.
    Symbol,
    /// Comments or a logger's name.
    Comment,
    /// Warnings, errors, deletions.
    Alert,
}

/// One run, starting at the previous end or at zero.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Span {
    /// First byte after this run.
    pub end: usize,
    /// What it says.
    pub token: Token,
}

/// The portion indexed and the complete partition, including any excess.
pub struct Source {
    /// Runs of the original text. Any overflow is a single plain tail.
    pub spans: Vec<Span>,
    /// First byte beyond the display limits.
    pub end: usize,
    lines: Vec<Line>,
}

struct Line {
    start: usize,
    end: usize,
    fold: Option<usize>,
    closed: bool,
}

const BYTES: usize = 1 << 20;
const LINES: usize = 20_000;
const LETTERS: usize = 4_000;

/// Colour the bounded prefix. Do not even scan an arbitrarily long tail
/// to find a line break. Newlines and a final partial line survive copies.
pub fn highlight(lang: Language, text: &str) -> Source {
    let source = &text[..text.floor_char_boundary(BYTES)];
    let mut result = Source {
        spans: Vec::new(),
        end: 0,
        lines: Vec::new(),
    };
    let mut stack = Vec::new();
    let mut lexer = lex::Lexer::default();
    for (number, raw) in source.split_inclusive('\n').take(LINES).enumerate() {
        let line = raw.strip_suffix('\n').unwrap_or(raw);
        let line = line.strip_suffix('\r').unwrap_or(line);
        let cut = line.char_indices().nth(LETTERS).map(|(i, _)| i);
        let mut rest = &line[..cut.unwrap_or(line.len())];
        let start = result.end;
        result.lines.push(Line {
            start,
            end: start + rest.len(),
            fold: None,
            closed: false,
        });
        lexer.line();
        while !rest.is_empty() {
            let (token, n) = lexer.take(lang, rest);
            if lang == Language::Json && token == Token::Symbol {
                match rest.as_bytes()[0] {
                    b'{' => stack.push((b'}', number)),
                    b'[' => stack.push((b']', number)),
                    close @ (b'}' | b']') => {
                        if let Some((expected, open)) = stack.pop()
                            && expected == close
                            && open < number
                        {
                            result.lines[open].fold = Some(number);
                        }
                    }
                    _ => {}
                }
            }
            result.end += n;
            result.spans.push(Span {
                token,
                end: result.end,
            });
            rest = &rest[n..];
        }
        if cut.is_some() {
            break;
        }
        if raw.len() > line.len() {
            result.end = start + raw.len();
            result.spans.push(Span {
                token: Token::Plain,
                end: result.end,
            });
        }
    }
    if result.end < text.len() {
        result.spans.push(Span {
            token: Token::Plain,
            end: text.len(),
        });
    }
    result
}
