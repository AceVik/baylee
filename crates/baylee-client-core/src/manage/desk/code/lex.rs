//! Each step consumes at least one whole character. Lookahead past a token
//! examines only whitespace up to the next token.

use super::{Language, Token};

#[derive(Default)]
pub(super) struct Lexer {
    comment: usize,
    quote: Option<&'static str>,
    log_word: usize,
    value: bool,
}

impl Lexer {
    pub(super) fn line(&mut self) {
        self.log_word = 0;
        self.value = false;
    }

    pub(super) fn take(&mut self, lang: Language, s: &str) -> (Token, usize) {
        use Language::{Diff, Json, Log, Plain, Rust, Sql, Toml};
        use Token::{Comment, Key, Keyword, Number, Plain as Text, String as Literal, Symbol};
        let b = s.as_bytes()[0];
        if lang == Plain {
            return (Text, s.len());
        }
        if lang == Diff {
            let colour = if s.starts_with("@@") || s.starts_with("diff ") {
                Keyword
            } else {
                match b {
                    b'+' => Literal,
                    b'-' => Token::Alert,
                    _ => Text,
                }
            };
            return (colour, s.len());
        }
        if self.comment > 0 || (matches!(lang, Rust | Sql) && s.starts_with("/*")) {
            return (Comment, self.block_comment(s));
        }
        if let Some(end) = self.quote {
            return (Literal, self.multi(s, end, 0));
        }
        if b.is_ascii_whitespace() {
            return (Text, s.len() - s.trim_start().len());
        }
        if lang == Log && !self.value {
            return self.log(s);
        }
        if matches!((lang, b), (Toml, b'#'))
            || (lang == Rust && s.starts_with("//"))
            || (lang == Sql && s.starts_with("--"))
        {
            return (Comment, s.len());
        }
        if lang == Toml {
            for mark in ["\"\"\"", "'''"] {
                if s.starts_with(mark) {
                    return (Literal, self.multi(s, mark, 3));
                }
            }
        }
        if b == b'"' || (b == b'\'' && lang != Json && (lang != Rust || rust_character(s))) {
            let n = quoted(s, b, lang);
            self.value = false;
            let name = match lang {
                Json => s[n..].trim_start().starts_with(':'),
                Toml => s[n..].trim_start().starts_with('='),
                Sql => b == b'"',
                _ => false,
            };
            return (if name { Key } else { Literal }, n);
        }
        if lang == Log {
            self.value = false;
            let n = word(s);
            return (if b.is_ascii_digit() { Number } else { Literal }, n);
        }
        if b.is_ascii_digit() || (b == b'-' && s.as_bytes().get(1).is_some_and(u8::is_ascii_digit))
        {
            let mut n = 1;
            let bytes = s.as_bytes();
            while n < bytes.len()
                && (bytes[n].is_ascii_alphanumeric()
                    || matches!(bytes[n], b'.' | b'_')
                    || (matches!(bytes[n], b'+' | b'-') && matches!(bytes[n - 1], b'e' | b'E')))
            {
                n += 1;
            }
            return (Number, n);
        }
        let n = s
            .bytes()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == b'_' || (lang == Toml && *c == b'-'))
            .count();
        if n == 0 {
            return (Symbol, s.chars().next().map_or(1, char::len_utf8));
        }
        let name = &s[..n];
        let next = s[n..].trim_start();
        let kind = match lang {
            Toml if next.starts_with(['=', '.', ']']) => Key,
            Sql if SQL.iter().any(|key| name.eq_ignore_ascii_case(key)) => Keyword,
            Rust if RUST.contains(&name) => Keyword,
            Rust if b.is_ascii_uppercase() || next.starts_with(['!', '(']) => Key,
            _ if matches!(name, "true" | "false" | "null") => Keyword,
            _ => Text,
        };
        (kind, n)
    }

    fn log(&mut self, s: &str) -> (Token, usize) {
        // Stop at the first assignment. Even adjacent quoted fields
        // (a=""b=""...) must not scan the rest of the line each time.
        let n = s
            .find(|c: char| c == '=' || c.is_ascii_whitespace())
            .unwrap_or(s.len());
        if s.as_bytes().get(n) == Some(&b'=') {
            self.value = true;
            return (Token::Key, n + 1);
        }
        let part = &s[..n];
        let level = part.trim_matches(['[', ']']);
        let token = if self.log_word == 0 && level.starts_with(|c: char| c.is_ascii_digit()) {
            Token::Number
        } else if matches!(level, "ERROR" | "WARN" | "FATAL" | "error" | "warn") {
            Token::Alert
        } else if matches!(
            level,
            "INFO" | "DEBUG" | "TRACE" | "info" | "debug" | "trace"
        ) {
            Token::Keyword
        } else if self.log_word == 2 {
            Token::Comment
        } else {
            Token::Plain
        };
        self.log_word += 1;
        (token, n)
    }

    fn block_comment(&mut self, s: &str) -> usize {
        let mut i = 0;
        while i + 1 < s.len() {
            match &s.as_bytes()[i..i + 2] {
                b"/*" => self.comment += 1,
                b"*/" => {
                    self.comment -= 1;
                    if self.comment == 0 {
                        return i + 2;
                    }
                }
                _ => {
                    i += 1;
                    continue;
                }
            }
            i += 2;
        }
        s.len()
    }

    fn multi(&mut self, s: &str, mark: &'static str, from: usize) -> usize {
        if let Some(at) = s[from..].find(mark) {
            self.quote = None;
            from + at + mark.len()
        } else {
            self.quote = Some(mark);
            s.len()
        }
    }
}

fn word(s: &str) -> usize {
    s.find(|c: char| c.is_ascii_whitespace()).unwrap_or(s.len())
}

fn rust_character(s: &str) -> bool {
    let mut chars = s[1..].chars();
    chars.next() == Some('\\') || chars.next() == Some('\'')
}

fn quoted(s: &str, quote: u8, lang: Language) -> usize {
    let bytes = s.as_bytes();
    let mut n = 1;
    while n < bytes.len() {
        let b = bytes[n];
        n += 1;
        if b == quote {
            if lang != Language::Sql || bytes.get(n) != Some(&quote) {
                return n;
            }
            n += 1;
        } else if b == b'\\' && lang != Language::Sql && !(lang == Language::Toml && quote == b'\'')
        {
            n += 1;
        }
    }
    s.len()
}

const RUST: &[&str] = &[
    "as", "async", "await", "break", "const", "continue", "crate", "dyn", "else", "enum", "extern",
    "fn", "for", "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref",
    "return", "self", "static", "struct", "super", "trait", "type", "unsafe", "use", "where",
    "while", "yield",
];
const SQL: &[&str] = &[
    "add",
    "all",
    "alter",
    "and",
    "as",
    "asc",
    "begin",
    "between",
    "by",
    "case",
    "commit",
    "count",
    "create",
    "delete",
    "desc",
    "distinct",
    "drop",
    "else",
    "end",
    "exists",
    "false",
    "from",
    "full",
    "group",
    "having",
    "in",
    "index",
    "inner",
    "insert",
    "into",
    "is",
    "join",
    "left",
    "like",
    "limit",
    "not",
    "null",
    "offset",
    "on",
    "or",
    "order",
    "outer",
    "primary",
    "references",
    "returning",
    "right",
    "rollback",
    "select",
    "set",
    "table",
    "then",
    "true",
    "union",
    "update",
    "values",
    "when",
    "where",
    "with",
];
