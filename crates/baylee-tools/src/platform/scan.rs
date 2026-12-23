//! Finds the places of one source file where the platform decides.
//!
//! By tokens and not by syntax tree: an attribute inside a macro's arguments
//! (a `spawn` of a bundle, a `vec!`) is a place like any other, and a syntax
//! tree keeps those as one unread lump.
use super::predicate::{self, Predicate};
use anyhow::{Result, anyhow};
use proc_macro2::{Delimiter, Group, TokenStream, TokenTree};

/// One `cfg`, `cfg_attr`, `cfg!` or arm of a `cfg_select!` that separates the
/// desktop from the browser or a phone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub line: usize,
    /// The last line of what the condition governs.
    pub end: usize,
    pub predicate: Predicate,
    pub kind: Kind,
    /// The item's name, or its first words.
    pub name: String,
    /// It is compiled in a test build only.
    pub test: bool,
    /// The other half of the place before it: `#[cfg(a)] { … }
    /// #[cfg(not(a))] { … }` is one decision, counted at its first half.
    pub twin: bool,
    pub marker: Option<Marker>,
}

impl Place {
    /// A line that is there because of another place and goes when that one
    /// goes: an import, a dependency, a lint silenced where the code went
    /// missing, a pair's second half, and the tests of code that stands on some platforms only.
    pub fn follows(&self) -> bool {
        self.test || self.twin || matches!(self.kind, Kind::Use | Kind::Lint | Kind::Dependency)
    }
}

/// What the condition governs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// `#![cfg(…)]`: the whole file.
    File,
    /// `use …;`
    Use,
    /// `[target.'cfg(…)'.dependencies]` in the crate's manifest.
    Dependency,
    /// `cfg_attr(…, allow(…))` and its like.
    Lint,
    /// Any other `cfg_attr`.
    Attribute,
    /// `mod name;` or `mod name { … }`.
    Module,
    Function,
    /// A struct, enum, trait, alias, constant, static, macro or `impl`.
    Item,
    /// A field's declaration or value, a variant, a match arm, an argument.
    Part,
    /// A statement, a block or an expression.
    Code,
    /// `cfg!(…)`: the platform asked as a value.
    Value,
}

impl Kind {
    pub fn word(self) -> &'static str {
        match self {
            Self::File => "file",
            Self::Use => "use",
            Self::Dependency => "dependency",
            Self::Lint => "lint",
            Self::Attribute => "attribute",
            Self::Module => "mod",
            Self::Function => "fn",
            Self::Item => "item",
            Self::Part => "part",
            Self::Code => "code",
            Self::Value => "cfg!",
        }
    }
}

/// `PLATFORM(<platform>):` or `PLATFORM-TODO(<platform>):` beside a place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    /// The platform needs its own way.
    Needed,
    /// Missing or doubled for now.
    Todo,
}

/// The words a marker may name in its parentheses, one or several.
pub const MARKED: [&str; 4] = ["browser", "android", "ios", "mobile"];

/// The tables of a manifest that hold for some platforms only.
pub fn target_tables(manifest: &str) -> Vec<Place> {
    let mut found = Vec::new();
    for (at, line) in manifest.lines().enumerate() {
        let Some((condition, table)) = line
            .trim()
            .strip_prefix("[target.'cfg(")
            .and_then(|rest| rest.split_once(")'."))
        else {
            continue;
        };
        let Ok(tokens) = condition.parse() else {
            continue;
        };
        let read = predicate::read(&tokens);
        if read.separates() {
            found.push(Place {
                line: at + 1,
                end: at + 1,
                predicate: read,
                kind: Kind::Dependency,
                name: table.trim_end_matches(']').to_owned(),
                test: false,
                twin: false,
                marker: None,
            });
        }
    }
    found
}

/// Reads one file's places.
pub fn places(source: &str) -> Result<Vec<Place>> {
    let tokens: TokenStream = source
        .parse()
        .map_err(|error| anyhow!("not Rust: {error}"))?;
    let mut found = Vec::new();
    walk(&tokens, false, &mut found);
    found.sort_by_key(|place| place.line);
    let lines: Vec<_> = source.lines().collect();
    for i in 0..found.len() {
        found[i].marker = marker(&lines, found[i].line);
        let Some(before) = i.checked_sub(1) else {
            continue;
        };
        let between = found[before].end..found[i].line.saturating_sub(1);
        let mut between = between.filter_map(|n| lines.get(n));
        if !between.clone().all(|line| aside(line)) {
            continue;
        }
        let gap = between.any(|line| line.trim().is_empty());
        let (a, b) = (&found[before], &found[i]);
        let twin = a.kind == b.kind
            && a.predicate.excludes(&b.predicate)
            && (b.kind == Kind::Code || a.name == b.name);
        // One comment serves a row of neighbours with the same condition.
        let row = !gap && a.predicate == b.predicate;
        let inherited = a.marker.filter(|_| twin || row);
        found[i].twin |= twin;
        found[i].marker = found[i].marker.or(inherited);
    }
    Ok(found)
}

/// A line that is no code of its own: empty, a comment, an attribute.
fn aside(line: &str) -> bool {
    let line = line.trim();
    line.is_empty() || line.starts_with("//") || line.starts_with("#[")
}

/// The marker on the place's own line or among the comments and attributes
/// directly above it.
fn marker(lines: &[&str], line: usize) -> Option<Marker> {
    let own = lines.get(line - 1)?;
    let above = lines[..line - 1]
        .iter()
        .rev()
        .take_while(|line| !line.trim().is_empty() && aside(line));
    std::iter::once(own)
        .chain(above)
        .find_map(|line| read_marker(line)?.ok())
}

/// The lines (from 1) whose marker names no platform of [`MARKED`] or gives
/// no reason.
pub fn malformed_markers(source: &str) -> Vec<usize> {
    source
        .lines()
        .enumerate()
        .filter(|(_, line)| matches!(read_marker(line), Some(Err(()))))
        .map(|(i, _)| i + 1)
        .collect()
}

/// A line comment that opens with `PLATFORM(` or `PLATFORM-TODO(`, read:
/// `Err` where the platform is unknown or the reason missing.
fn read_marker(line: &str) -> Option<Result<Marker, ()>> {
    let (_, comment) = line.split_once("//")?;
    let rest = comment
        .trim_start_matches(['/', '!'])
        .trim_start()
        .strip_prefix("PLATFORM")?;
    let (marker, rest) = match rest.strip_prefix("-TODO") {
        Some(rest) => (Marker::Todo, rest),
        None => (Marker::Needed, rest),
    };
    let rest = rest.strip_prefix('(')?;
    let right = rest.split_once("):").is_some_and(|(named, reason)| {
        named.split(',').all(|name| MARKED.contains(&name.trim())) && !reason.trim().is_empty()
    });
    Some(right.then_some(marker).ok_or(()))
}

fn is_punct(tokens: &[TokenTree], at: usize, wanted: char) -> bool {
    matches!(tokens.get(at), Some(TokenTree::Punct(p)) if p.as_char() == wanted)
}

fn word(tokens: &[TokenTree], at: usize) -> String {
    match tokens.get(at) {
        Some(TokenTree::Ident(word)) => word.to_string(),
        _ => String::new(),
    }
}

fn walk(tokens: &TokenStream, in_test: bool, found: &mut Vec<Place>) {
    let tokens: Vec<_> = tokens.clone().into_iter().collect();
    // Up to where the item of a `#[cfg(test)]` or `#[test]` reaches.
    let mut test_until = 0;
    let mut i = 0;
    while i < tokens.len() {
        let test = in_test || i < test_until;
        if let Some(attribute) = attribute(&tokens, i) {
            let (after, end) = if attribute.inner {
                (attribute.next, tokens.len())
            } else {
                governed(&tokens, attribute.next)
            };
            if let Some(read) = conditional(attribute.group) {
                if read.predicate.test && read.kind.is_none() {
                    test_until = test_until.max(end);
                }
                if read.predicate.separates() {
                    let (kind, name) = match read.kind {
                        Some(kind) => (kind, read.name),
                        None if attribute.inner => (Kind::File, String::new()),
                        None => describe(&tokens[after..end]),
                    };
                    found.push(Place {
                        line: attribute.group.span_open().start().line,
                        end: tokens[..end].last().map_or(0, |t| t.span().end().line),
                        test: test || read.predicate.test,
                        predicate: read.predicate,
                        kind,
                        name,
                        twin: false,
                        marker: None,
                    });
                }
            } else if attribute.group.stream().to_string() == "test" {
                test_until = test_until.max(end);
            }
            i = attribute.next;
            continue;
        }
        if is_punct(&tokens, i + 1, '!')
            && let Some(TokenTree::Group(group)) = tokens.get(i + 2)
        {
            match word(&tokens, i).as_str() {
                "cfg" => {
                    let read = predicate::read(&group.stream());
                    if read.separates() {
                        found.push(Place {
                            line: tokens[i].span().start().line,
                            end: group.span_close().end().line,
                            predicate: read,
                            kind: Kind::Value,
                            name: String::new(),
                            test,
                            twin: false,
                            marker: None,
                        });
                    }
                    i += 3;
                    continue;
                }
                "cfg_select" => {
                    select(group, test, found);
                    i += 3;
                    continue;
                }
                _ => {}
            }
        }
        if let TokenTree::Group(group) = &tokens[i] {
            walk(&group.stream(), test, found);
        }
        i += 1;
    }
}

struct Attribute<'a> {
    group: &'a Group,
    /// `#![…]`.
    inner: bool,
    /// The place after it.
    next: usize,
}

/// The attribute that starts at `i`.
fn attribute(tokens: &[TokenTree], i: usize) -> Option<Attribute<'_>> {
    if !is_punct(tokens, i, '#') {
        return None;
    }
    let inner = is_punct(tokens, i + 1, '!');
    let at = i + 1 + usize::from(inner);
    match tokens.get(at) {
        Some(TokenTree::Group(group)) if group.delimiter() == Delimiter::Bracket => {
            Some(Attribute {
                group,
                inner,
                next: at + 1,
            })
        }
        _ => None,
    }
}

struct Conditional {
    predicate: Predicate,
    /// Decided by the attribute itself (`cfg_attr`), else by what follows it.
    kind: Option<Kind>,
    name: String,
}

fn conditional(attribute: &Group) -> Option<Conditional> {
    let tokens: Vec<_> = attribute.stream().into_iter().collect();
    let [TokenTree::Ident(word), TokenTree::Group(group)] = tokens.as_slice() else {
        return None;
    };
    if word == "cfg" {
        return Some(Conditional {
            predicate: predicate::read(&group.stream()),
            kind: None,
            name: String::new(),
        });
    }
    if word != "cfg_attr" {
        return None;
    }
    let parts = predicate::arguments(&group.stream());
    let given: Vec<_> = parts.iter().skip(1).map(ToString::to_string).collect();
    let lint = given.iter().all(|attribute| {
        ["allow", "expect", "warn", "deny"]
            .iter()
            .any(|level| attribute.starts_with(level))
    });
    Some(Conditional {
        predicate: predicate::read(parts.first()?),
        kind: Some(if lint { Kind::Lint } else { Kind::Attribute }),
        name: given.join(", "),
    })
}

/// The first words of an item, `pub`, `async` and their like left out.
fn keyword(tokens: &[TokenTree], start: usize) -> usize {
    let mut at = start;
    if word(tokens, at) == "pub" {
        at += 1;
        if matches!(tokens.get(at), Some(TokenTree::Group(g)) if g.delimiter() == Delimiter::Parenthesis)
        {
            at += 1;
        }
    }
    loop {
        let literal = matches!(tokens.get(at + 1), Some(TokenTree::Literal(_)));
        let next = word(tokens, at + 1);
        match word(tokens, at).as_str() {
            "extern" if literal => at += 2,
            "async" | "unsafe" | "extern" | "const"
                if ["async", "unsafe", "extern", "fn", "impl", "trait"]
                    .contains(&next.as_str()) =>
            {
                at += 1;
            }
            _ => return at,
        }
    }
}

const ITEMS: [&str; 13] = [
    "use",
    "mod",
    "fn",
    "struct",
    "enum",
    "union",
    "trait",
    "type",
    "const",
    "static",
    "impl",
    "let",
    "macro_rules",
];

/// What an attribute that ends before `next` governs: from after the other
/// attributes to the item's end.
fn governed(tokens: &[TokenTree], next: usize) -> (usize, usize) {
    let mut start = next;
    while let Some(attribute) = attribute(tokens, start) {
        start = attribute.next;
    }
    // A comma ends a field, an arm or an argument, and never an item: there
    // it stands in `<A, B>` or a `where`.
    let item = ITEMS.contains(&word(tokens, keyword(tokens, start)).as_str());
    let mut angles = 0_usize;
    let mut end = start;
    while end < tokens.len() {
        end += 1;
        match &tokens[end - 1] {
            TokenTree::Punct(p) => match p.as_char() {
                ';' => break,
                ',' if !item && angles == 0 => break,
                // `<` opens a list of types behind `::`, behind a type's name
                // and inside another list; elsewhere it compares.
                '<' if angles > 0
                    || end.checked_sub(2).is_some_and(|before| {
                        is_punct(tokens, before, ':')
                            || word(tokens, before).starts_with(char::is_uppercase)
                    }) =>
                {
                    angles += 1;
                }
                '>' if angles > 0
                    && !end.checked_sub(2).is_some_and(|before| {
                        is_punct(tokens, before, '-') || is_punct(tokens, before, '=')
                    }) =>
                {
                    angles -= 1;
                }
                _ => {}
            },
            TokenTree::Group(group) if group.delimiter() == Delimiter::Brace => {
                // `{ … } else { … }`, `{ … }.await`, `Name { … },`
                let goes_on = match tokens.get(end) {
                    Some(TokenTree::Ident(word)) => word == "else",
                    Some(TokenTree::Punct(p)) => [',', ';', '.', '?'].contains(&p.as_char()),
                    _ => false,
                };
                if !goes_on {
                    break;
                }
            }
            _ => {}
        }
    }
    (start, end)
}

fn describe(item: &[TokenTree]) -> (Kind, String) {
    let at = keyword(item, 0);
    let first = word(item, at);
    let kind = match first.as_str() {
        "use" => return (Kind::Use, words(&item[at + 1..])),
        "mod" => return (Kind::Module, word(item, at + 1)),
        "fn" => return (Kind::Function, word(item, at + 1)),
        "" | "let" | "if" | "match" | "for" | "while" | "loop" | "return" => Kind::Code,
        "impl" => return (Kind::Item, words(&item[at..])),
        // Its value and its type may differ, and it is the same thing still.
        name if ITEMS.contains(&name) => {
            return (Kind::Item, format!("{name} {}", word(item, at + 1)));
        }
        name if is_punct(item, at + 1, ':') && !is_punct(item, at + 2, ':') => {
            return (Kind::Part, name.to_owned());
        }
        name if name.starts_with(char::is_uppercase)
            && !item
                .last()
                .is_some_and(|_| is_punct(item, item.len() - 1, ';')) =>
        {
            Kind::Part
        }
        _ => Kind::Code,
    };
    (kind, words(&item[at..]))
}

fn words(tokens: &[TokenTree]) -> String {
    let words: Vec<_> = tokens
        .iter()
        .take(9)
        .map(|token| match token {
            TokenTree::Group(group) => match group.delimiter() {
                Delimiter::Brace => "{…}".into(),
                Delimiter::Bracket => "[…]".into(),
                _ => "(…)".into(),
            },
            other => other.to_string(),
        })
        .collect();
    words.join(" ")
}

/// The arms of a `cfg_select!`: `predicate => { … }`, a comma between them
/// or none. Together they are one decision, counted at the first arm.
fn select(group: &Group, test: bool, found: &mut Vec<Place>) {
    let tokens: Vec<_> = group.stream().into_iter().collect();
    let mut from = 0;
    let mut twin = false;
    for i in 0..tokens.len() {
        if from == i && is_punct(&tokens, i, ',') {
            from = i + 1;
        } else if i > from && is_punct(&tokens, i - 1, '=') && is_punct(&tokens, i, '>') {
            let read = predicate::read(&tokens[from..i - 1].iter().cloned().collect());
            if read.separates() {
                found.push(Place {
                    line: tokens[from].span().start().line,
                    end: tokens.get(i + 1).map_or(0, |t| t.span().end().line),
                    predicate: read,
                    kind: Kind::Code,
                    name: "cfg_select!".into(),
                    test,
                    twin,
                    marker: None,
                });
                twin = true;
            }
        } else if let TokenTree::Group(body) = &tokens[i]
            && body.delimiter() == Delimiter::Brace
        {
            walk(&body.stream(), test, found);
            from = i + 1;
        }
    }
}
