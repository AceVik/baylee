//! A card's definition as its source spells it, every constant written out.
//!
//! The same reading serves a card file, what the script reader returns for a
//! card that is not in the pool yet, and a dump of the latter, so one set of
//! rules judges a card before and after it is admitted.

use proc_macro2::{Delimiter, TokenStream, TokenTree};
use std::collections::HashMap;
use std::path::Path;

/// One piece of a definition.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Node {
    Word(String),
    Number(i64),
    Text(String),
    Mark(char),
    /// What a pair of brackets holds. A blank stands for the value of a
    /// constant, which is no group in the source.
    Group(char, Vec<Node>),
}

impl Node {
    pub(crate) fn is(&self, word: &str) -> bool {
        matches!(self, Node::Word(own) if own == word)
    }

    /// Calls `see` for every word below this node, its own included.
    pub(crate) fn words(&self, see: &mut impl FnMut(&str)) {
        match self {
            Node::Word(word) => see(word),
            Node::Group(_, inner) => inner.iter().for_each(|node| node.words(see)),
            _ => {}
        }
    }

    pub(crate) fn numbers(&self, see: &mut impl FnMut(i64)) {
        match self {
            Node::Number(n) => see(*n),
            Node::Group(_, inner) => inner.iter().for_each(|node| node.numbers(see)),
            _ => {}
        }
    }
}

/// Which printed sentence an ability belongs to is told by its shape first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    /// A spell's own text or a static ability.
    Plain,
    Activated,
    Triggered,
    Loyalty,
    Chapter(Vec<u32>),
    /// A keyword, which says nothing beyond its name.
    Keyword,
}

/// One ability of a card.
#[derive(Clone, Debug)]
pub(crate) struct Unit {
    pub(crate) shape: Shape,
    pub(crate) nodes: Vec<Node>,
}

/// What a card's rules text can be answered by.
#[derive(Clone, Debug, Default)]
pub(crate) struct Definition {
    pub(crate) units: Vec<Unit>,
    /// The fields of its faces beside the abilities: costs, how it enters.
    pub(crate) rest: Vec<Node>,
}

struct Constant {
    /// What `Self` means inside it.
    of: Option<String>,
    value: TokenStream,
}

/// The constants a definition can name, and the subtypes there are.
#[derive(Default)]
pub(crate) struct Vocabulary {
    constants: HashMap<String, Constant>,
    /// A subtype's constant and the card type it belongs to.
    subtypes: HashMap<String, String>,
    /// What the card language says a construct does, by the construct's name.
    says: HashMap<String, String>,
}

/// The types whose constants say more than their name does.
const WRITTEN_OUT: &[&str] = &[
    "AbilityDef",
    "Amount",
    "Condition",
    "Cost",
    "Effect",
    "EnterModifier",
    "Filter",
    "Find",
    "Modifier",
    "SpellMode",
    "TargetReq",
    "TargetSpec",
    "TokenDef",
    "Trigger",
];

impl Vocabulary {
    /// Reads the constants of the card language, of the tokens and of the
    /// subtypes from this checkout.
    pub(crate) fn load(root: &Path) -> anyhow::Result<Self> {
        let mut out = Self::default();
        let mut dirs = vec![root.join("crates/baylee-cards-dsl/src")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir)? {
                let path = entry?.path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|ext| ext == "rs") {
                    out.add(&std::fs::read_to_string(&path)?)?;
                }
            }
        }
        for file in ["generated_tokens.rs", "tokens.rs", "filters.rs"] {
            out.add(&std::fs::read_to_string(
                root.join("crates/cards/src").join(file),
            )?)?;
        }
        let subtypes = root.join("crates/baylee-core/src/generated/subtypes.rs");
        for item in items(parsed(&std::fs::read_to_string(subtypes)?)?) {
            if let (Some(kind), "SubtypeId") = (item.of, item.ty.as_str()) {
                out.subtypes.entry(item.name).or_insert(kind);
            }
        }
        Ok(out)
    }

    #[cfg(test)]
    pub(crate) fn of(source: &str, subtypes: &[(&str, &str)]) -> Self {
        let mut out = Self::default();
        out.add(source).expect("the test's constants parse");
        out.subtypes = subtypes
            .iter()
            .map(|(name, kind)| ((*name).to_string(), (*kind).to_string()))
            .collect();
        out
    }

    /// The constant of a subtype and its card type, from a printed word.
    pub(crate) fn subtype(&self, word: &str) -> Option<(String, &str)> {
        let constant = |word: &str| {
            word.replace(['-', ' '], "_")
                .replace('\'', "_")
                .to_uppercase()
        };
        let singular = [
            word.to_string(),
            word.strip_suffix("ies")
                .map_or_else(String::new, |w| format!("{w}y")),
            word.strip_suffix("ves")
                .map_or_else(String::new, |w| format!("{w}f")),
            word.strip_suffix("es").unwrap_or_default().to_string(),
            word.strip_suffix('s').unwrap_or_default().to_string(),
            word.strip_suffix("men")
                .map_or_else(String::new, |w| format!("{w}man")),
            if word == "mice" {
                "mouse".to_string()
            } else {
                String::new()
            },
        ];
        singular
            .iter()
            .filter(|word| !word.is_empty())
            .find_map(|word| {
                let name = constant(word);
                let kind = self.subtypes.get(&name)?;
                Some((name.to_lowercase(), kind.as_str()))
            })
    }

    /// Whether the description of a construct has these words.
    pub(crate) fn described(&self, construct: &str, words: &str) -> bool {
        self.says
            .get(construct)
            .is_some_and(|says| says.contains(words))
    }

    fn add(&mut self, source: &str) -> anyhow::Result<()> {
        let source = parsed(source)?;
        descriptions(source.clone(), &mut self.says);
        for item in items(source) {
            if WRITTEN_OUT.contains(&item.ty.as_str()) {
                let name = match &item.of {
                    Some(of) => format!("{of}::{}", item.name),
                    None => item.name,
                };
                self.constants.insert(
                    name,
                    Constant {
                        of: item.of,
                        value: item.value,
                    },
                );
            }
        }
        Ok(())
    }
}

fn parsed(source: &str) -> anyhow::Result<TokenStream> {
    let shown: String = source.chars().take(200).collect();
    let parsed = source.parse();
    parsed.map_err(|error| anyhow::anyhow!("{error} in {shown}"))
}

/// What the comment on each variant says, the filters' own left out: they
/// are read for themselves.
fn descriptions(source: TokenStream, out: &mut HashMap<String, String>) {
    let trees: Vec<TokenTree> = source.into_iter().collect();
    for at in 0..trees.len() {
        let [
            TokenTree::Ident(word),
            TokenTree::Ident(name),
            TokenTree::Group(body),
        ] = &trees[at..(at + 3).min(trees.len())]
        else {
            continue;
        };
        if word != "enum" || name == "Filter" {
            continue;
        }
        let mut says = String::new();
        for tree in body.stream() {
            match tree {
                TokenTree::Group(group) if group.delimiter() == Delimiter::Bracket => {
                    for text in strings(&group.stream().into_iter().collect::<Vec<_>>()) {
                        says.push_str(&text.to_lowercase());
                    }
                }
                TokenTree::Ident(variant) => {
                    let before = out.entry(variant.to_string()).or_default();
                    before.push_str(&std::mem::take(&mut says));
                }
                _ => {}
            }
        }
    }
}

/// A constant or a static as a file spells it.
struct Item {
    /// The type or module it belongs to.
    of: Option<String>,
    name: String,
    /// The last name in its type: what a reference, list or option holds.
    ty: String,
    value: TokenStream,
}

/// Every constant of a file, those of its types and modules included.
fn items(source: TokenStream) -> Vec<Item> {
    fn collect(source: TokenStream, of: Option<&str>, out: &mut Vec<Item>) {
        let trees: Vec<TokenTree> = source.into_iter().collect();
        let ident = |at: usize| match trees.get(at) {
            Some(TokenTree::Ident(word)) => Some(word.to_string()),
            _ => None,
        };
        let mark = |at: usize, c: char| matches!(trees.get(at), Some(TokenTree::Punct(mark)) if mark.as_char() == c);
        let mut at = 0;
        while let Some(word) = trees.get(at) {
            let word = match word {
                TokenTree::Ident(word) => word.to_string(),
                _ => String::new(),
            };
            at += 1;
            match word.as_str() {
                "const" | "static" if ident(at).is_some() && mark(at + 1, ':') => {
                    let name = ident(at).unwrap_or_default();
                    let is = (at..trees.len())
                        .find(|&i| mark(i, '='))
                        .unwrap_or(trees.len());
                    let end = (is..trees.len())
                        .find(|&i| mark(i, ';'))
                        .unwrap_or(trees.len());
                    let mut ty = String::new();
                    for tree in &trees[at + 2..is] {
                        last_word(tree, &mut ty);
                    }
                    if let ("Self", Some(of)) = (ty.as_str(), of) {
                        ty = of.to_string();
                    }
                    out.push(Item {
                        of: of.map(str::to_string),
                        name,
                        ty,
                        value: trees[(is + 1).min(end)..end].iter().cloned().collect(),
                    });
                    at = end;
                }
                "impl" | "mod" => {
                    let body = (at..trees.len()).find(|&i| {
                        mark(i, ';')
                            || matches!(&trees[i], TokenTree::Group(group) if group.delimiter() == Delimiter::Brace)
                    });
                    if let Some(TokenTree::Group(inner)) = body.map(|i| &trees[i]) {
                        let mut name = String::new();
                        for tree in &trees[at..body.unwrap_or(at)] {
                            last_word(tree, &mut name);
                        }
                        if name != "tests" {
                            collect(inner.stream(), Some(&name), out);
                        }
                    }
                    at = body.map_or(at, |i| i + 1);
                }
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    collect(source, None, &mut out);
    out
}

fn last_word(tree: &TokenTree, word: &mut String) {
    match tree {
        TokenTree::Ident(own) => *word = own.to_string(),
        TokenTree::Group(group) => {
            for tree in group.stream() {
                last_word(&tree, word);
            }
        }
        _ => {}
    }
}

/// Writes a piece of source out, its constants replaced by their values.
struct Writer<'a> {
    known: &'a Vocabulary,
    own: HashMap<String, TokenStream>,
}

impl Writer<'_> {
    fn nodes(&self, source: TokenStream, of: Option<&str>, depth: usize) -> Vec<Node> {
        let mut out = Vec::new();
        let mut path: Vec<String> = Vec::new();
        let mut trees = source.into_iter().peekable();
        while let Some(tree) = trees.next() {
            match tree {
                TokenTree::Ident(word) => {
                    let word = word.to_string();
                    let word = match of {
                        Some(of) if word == "Self" => of.to_string(),
                        _ => word,
                    };
                    path.push(word.clone());
                    let goes_on = matches!(
                        trees.peek(),
                        Some(TokenTree::Punct(mark)) if mark.as_char() == ':'
                            && mark.spacing() == proc_macro2::Spacing::Joint
                    );
                    if goes_on {
                        out.push(Node::Word(word));
                        continue;
                    }
                    let value = self.value(&path, depth);
                    path.clear();
                    out.push(Node::Word(word));
                    if let Some(value) = value {
                        out.push(Node::Group(' ', value));
                    }
                }
                TokenTree::Punct(mark) => {
                    if mark.as_char() != ':' {
                        path.clear();
                    }
                    out.push(Node::Mark(mark.as_char()));
                }
                TokenTree::Literal(literal) => {
                    path.clear();
                    out.push(literal_node(&literal.to_string()));
                }
                TokenTree::Group(group) => {
                    path.clear();
                    if let [.., Node::Word(name), Node::Mark('!')] = &out[..]
                        && name == "f"
                    {
                        out.push(Node::Group('(', self.spelled(group.stream(), depth)));
                        continue;
                    }
                    let bracket = match group.delimiter() {
                        Delimiter::Parenthesis => '(',
                        Delimiter::Brace => '{',
                        Delimiter::Bracket => '[',
                        Delimiter::None => ' ',
                    };
                    out.push(Node::Group(bracket, self.nodes(group.stream(), of, depth)));
                }
            }
        }
        out
    }

    /// The words of `f!`, whose nouns are constants of `Filter`.
    fn spelled(&self, words: TokenStream, depth: usize) -> Vec<Node> {
        let mut out = self.nodes(words, None, depth);
        for at in (0..out.len()).rev() {
            let Node::Word(word) = &out[at] else { continue };
            if matches!(out.get(at + 1), Some(Node::Group(' ', _))) {
                continue;
            }
            if let Some(value) = self.value(&["Filter".to_string(), word.clone()], depth) {
                out.insert(at + 1, Node::Group(' ', value));
            }
        }
        out
    }

    fn value(&self, path: &[String], depth: usize) -> Option<Vec<Node>> {
        const DEEP: usize = 12;
        const SUBTYPES: &[&str] = &[
            "creature",
            "artifact",
            "enchantment",
            "land",
            "planeswalker",
            "spell",
            "battle",
        ];
        let last = path.last()?;
        if depth >= DEEP || !last.chars().any(|c| c.is_ascii_uppercase()) {
            return None;
        }
        if path.len() == 1
            && let Some(value) = self.own.get(last)
        {
            return Some(self.nodes(value.clone(), None, depth + 1));
        }
        // `creature::SOLDIER` is a subtype, and `SOLDIER` a token of that name.
        if path.len() > 1 && SUBTYPES.contains(&path[path.len() - 2].as_str()) {
            return None;
        }
        let of_a_type =
            path.len() > 1 && path[path.len() - 2].starts_with(|c: char| c.is_ascii_uppercase());
        let found = if of_a_type {
            self.known
                .constants
                .get(&format!("{}::{last}", path[path.len() - 2]))
        } else {
            self.known.constants.get(last)
        }?;
        Some(self.nodes(found.value.clone(), found.of.as_deref(), depth + 1))
    }

    fn source(&self, source: &str) -> anyhow::Result<Vec<Node>> {
        Ok(self.nodes(parsed(source)?, None, 0))
    }
}

fn literal_node(literal: &str) -> Node {
    if let Some(text) = literal.strip_prefix('"') {
        return Node::Text(text.strip_suffix('"').unwrap_or(text).to_string());
    }
    let digits: String = literal.chars().take_while(char::is_ascii_digit).collect();
    digits
        .parse()
        .map_or_else(|_| Node::Text(literal.to_string()), Node::Number)
}

/// The value of a constant or a borrowed list, without what is around it.
fn bare(nodes: &[Node]) -> &[Node] {
    match nodes {
        [Node::Mark('&'), rest @ ..] => bare(rest),
        [Node::Word(_), Node::Group(' ', inner)] | [Node::Group(' ', inner)] => bare(inner),
        nodes => nodes,
    }
}

/// Every word in a piece of a definition.
pub(crate) fn words_of(nodes: &[Node]) -> Vec<String> {
    let mut out = Vec::new();
    for node in nodes {
        node.words(&mut |word| out.push(word.to_string()));
    }
    out
}

/// The parts of a list between its commas.
pub(crate) fn parts(nodes: &[Node]) -> Vec<&[Node]> {
    nodes
        .split(|node| *node == Node::Mark(','))
        .filter(|part| !part.is_empty())
        .collect()
}

fn shape_of(ability: &[Node]) -> Shape {
    let mut words = Vec::new();
    for node in ability {
        match node {
            Node::Word(word) => words.push(word.as_str()),
            Node::Mark(':' | '&') => {}
            _ => break,
        }
    }
    let head = match words[..] {
        ["AbilityDef", variant, ..] => variant,
        [first, ..] => first,
        [] => "",
    };
    match head {
        "activated" | "modal_activated" | "mana_ability" | "Activated" | "ActivatedParts"
        | "ManaAbility" => Shape::Activated,
        "triggered" | "modal_triggered" | "Triggered" | "TriggeredParts" | "ModalTriggered" => {
            Shape::Triggered
        }
        "loyalty" | "Loyalty" | "LoyaltyParts" => Shape::Loyalty,
        "chapter" | "chapters" => {
            let mut numbers = Vec::new();
            if let Some(Node::Group(_, inner)) =
                ability.iter().find(|n| matches!(n, Node::Group(..)))
                && let Some(first) = parts(inner).first()
            {
                for node in *first {
                    node.numbers(&mut |n| numbers.extend(u32::try_from(n)));
                }
            }
            Shape::Chapter(numbers)
        }
        "equip" | "crew" | "saddle" | "unearth" | "encore" | "embalm" | "eternalize" => {
            Shape::Keyword
        }
        _ => Shape::Plain,
    }
}

impl Definition {
    /// Reads a card's own file.
    pub(crate) fn of_card_file(source: &str, known: &Vocabulary) -> anyhow::Result<Self> {
        let source = parsed(source)?;
        let writer = Writer {
            known,
            own: own_constants(source.clone()),
        };
        let mut trees = source.into_iter();
        let card = trees
            .find(|tree| matches!(tree, TokenTree::Ident(word) if word == "card"))
            .and_then(|_| trees.nth(1));
        let Some(TokenTree::Group(card)) = card else {
            anyhow::bail!("the file has no card! in it");
        };
        let mut out = Self::default();
        out.fields(&writer.nodes(card.stream(), None, 0));
        Ok(out)
    }

    fn fields(&mut self, fields: &[Node]) {
        // What says who the card is and not what it does.
        const IDENTITY: &[&str] = &[
            "index",
            "oracle_id",
            "scryfall_id",
            "color_identity",
            "coverage",
            "name",
            "mana_cost",
            "types",
            "supertypes",
            "subtypes",
            "power",
            "toughness",
            "loyalty",
            "defense",
            "color_indicator",
        ];
        // The front face's own abilities come before those of the back.
        let (own, faces): (Vec<_>, Vec<_>) = parts(fields)
            .into_iter()
            .partition(|field| !field[0].is("faces"));
        for field in own.into_iter().chain(faces) {
            let [Node::Word(name), Node::Mark('='), value @ ..] = field else {
                continue;
            };
            match name.as_str() {
                "abilities" => self.abilities(value),
                "faces" => {
                    if let [Node::Group('[', faces)] = bare(value) {
                        for face in parts(faces) {
                            if let Some(Node::Group(_, fields)) = face.last() {
                                self.fields(fields);
                            }
                        }
                    }
                }
                name if IDENTITY.contains(&name) => {}
                _ => self.rest.extend_from_slice(field),
            }
        }
    }

    fn abilities(&mut self, list: &[Node]) {
        if let [Node::Group('[', list)] = bare(list) {
            for ability in parts(list) {
                self.unit(bare(ability));
            }
        }
    }

    fn unit(&mut self, ability: &[Node]) {
        self.units.push(Unit {
            shape: shape_of(ability),
            nodes: ability.to_vec(),
        });
    }

    /// Reads what the script reader returns for a card, from the rendering
    /// `transcode-report --dump` writes.
    pub(crate) fn of_reader(body: &str, known: &Vocabulary) -> anyhow::Result<Self> {
        let mut out = Self::default();
        for tree in parsed(body)? {
            if let TokenTree::Group(fields) = tree {
                out.face(fields.stream(), known)?;
            }
        }
        Ok(out)
    }

    fn face(&mut self, body: TokenStream, known: &Vocabulary) -> anyhow::Result<()> {
        let trees: Vec<TokenTree> = body.into_iter().collect();
        let comma =
            |tree: &TokenTree| matches!(tree, TokenTree::Punct(mark) if mark.as_char() == ',');
        let fields: Vec<(String, &[TokenTree])> = trees
            .split(comma)
            .filter_map(|field| match field {
                [TokenTree::Ident(name), TokenTree::Punct(_), value @ ..] => {
                    Some((name.to_string(), value))
                }
                _ => None,
            })
            .collect();
        let field = |name: &str| {
            let found = fields.iter().find(|(own, _)| own == name);
            found.map_or(&[][..], |(_, value)| *value)
        };
        let mut writer = Writer {
            known,
            own: HashMap::new(),
        };
        for source in strings(field("statics")) {
            writer.own.extend(own_constants(parsed(&source)?));
        }
        for ability in strings(field("abilities")) {
            let nodes = writer.source(&ability)?;
            self.unit(bare(&nodes));
        }
        for (name, value) in &fields {
            if ["statics", "abilities", "notes", "back"].contains(&name.as_str()) {
                continue;
            }
            let written = strings(value);
            let set = matches!(value, [TokenTree::Ident(on)] if on == "true");
            if set || !written.is_empty() {
                self.rest.push(Node::Word(name.clone()));
            }
            for source in written {
                self.rest.extend(writer.source(&source)?);
            }
        }
        if let [TokenTree::Ident(_), TokenTree::Group(back)] = field("back") {
            for tree in back.stream() {
                if let TokenTree::Group(fields) = tree {
                    self.face(fields.stream(), known)?;
                }
            }
        }
        Ok(())
    }
}

/// The constants a card's own source has.
fn own_constants(source: TokenStream) -> HashMap<String, TokenStream> {
    let items = items(source).into_iter();
    let worth = items.filter(|item| WRITTEN_OUT.contains(&item.ty.as_str()));
    worth.map(|item| (item.name, item.value)).collect()
}

/// The strings in a rendered value.
fn strings(value: &[TokenTree]) -> Vec<String> {
    let mut out = Vec::new();
    for tree in value {
        match tree {
            TokenTree::Group(group) => {
                let inner: Vec<TokenTree> = group.stream().into_iter().collect();
                out.extend(strings(&inner));
            }
            TokenTree::Literal(literal) => {
                if let Ok(text) = syn::parse_str::<syn::LitStr>(&literal.to_string()) {
                    out.push(text.value());
                }
            }
            _ => {}
        }
    }
    out
}
