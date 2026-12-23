//! What the filters of a definition ask for, as sets of features.

use super::definition::{Node, parts, words_of};
use std::collections::BTreeSet;

/// Everything one alternative of a filter asks for. A feature is a kind and
/// a value: `type:creature`, `sub:goblin`, `is:tapped`, `not:type:land`.
pub(crate) type Asked = BTreeSet<String>;

/// A filter and where it stands.
#[derive(Clone, Debug)]
pub(crate) struct Found {
    /// Its alternatives: an object fits when it fits one of them.
    pub(crate) alternatives: Vec<Asked>,
    /// The words around it, nearest first: the effect or condition that has
    /// it, and what stands beside it there.
    pub(crate) around: Vec<String>,
}

enum Filter {
    Is(Asked),
    All(Vec<Filter>),
    Any(Vec<Filter>),
    Not(Box<Filter>),
}

/// More alternatives than a printed phrase has; a filter that comes to more
/// is left as it is.
const MANY: usize = 64;

impl Filter {
    fn alternatives(&self, on: bool) -> Vec<Asked> {
        match (self, on) {
            (Self::Is(features), true) => vec![features.clone()],
            (Self::Is(features), false) => features
                .iter()
                .map(|feature| Asked::from([opposite(feature)]))
                .collect(),
            (Self::Not(inner), _) => inner.alternatives(!on),
            (Self::All(inner), true) | (Self::Any(inner), false) => {
                let mut out = vec![Asked::new()];
                for filter in inner {
                    let next = filter.alternatives(on);
                    if out.len() * next.len() > MANY {
                        continue;
                    }
                    out = out
                        .iter()
                        .flat_map(|one| next.iter().map(move |two| one | two))
                        .collect();
                }
                out
            }
            (Self::Any(inner), true) | (Self::All(inner), false) => inner
                .iter()
                .flat_map(|filter| filter.alternatives(on))
                .collect(),
        }
    }
}

pub(crate) fn opposite(feature: &str) -> String {
    match feature.strip_prefix("not:") {
        Some(feature) => feature.to_string(),
        None => format!("not:{feature}"),
    }
}

/// Every filter in a piece of a definition, and the words that stand in none.
pub(crate) fn filters(nodes: &[Node]) -> (Vec<Found>, Vec<String>) {
    let mut out = Vec::new();
    let mut outside = Vec::new();
    look(nodes, &mut out, &mut outside);
    (out, outside)
}

fn look(nodes: &[Node], out: &mut Vec<Found>, outside: &mut Vec<String>) {
    let mut at = 0;
    let mut head = String::new();
    while at < nodes.len() {
        if let Some((filter, end)) = read(nodes, at) {
            let mut around = beside(nodes);
            around.push(head.clone());
            within(&nodes[at..end], out, outside);
            let mut alternatives = filter.alternatives(true);
            alternatives.iter_mut().for_each(imply);
            out.push(Found {
                alternatives,
                around,
            });
            at = end;
            continue;
        }
        match &nodes[at] {
            Node::Word(word) => {
                head.clone_from(word);
                outside.push(word.clone());
            }
            Node::Group(_, inner) => {
                let mut outer = vec![head.clone()];
                outer.extend(beside(nodes));
                let from = out.len();
                look(inner, out, outside);
                for found in &mut out[from..] {
                    found.around.extend(outer.iter().cloned());
                }
            }
            _ => {}
        }
        at += 1;
    }
}

/// The filters inside one: "power less than the number of lands you control".
fn within(filter: &[Node], out: &mut Vec<Found>, outside: &mut Vec<String>) {
    let mut variant = String::new();
    for node in filter {
        match node {
            Node::Word(word) => variant.clone_from(word),
            Node::Group(_, inner) if ["And", "Or", "Not", "Filter"].contains(&variant.as_str()) => {
                within(inner, out, outside);
            }
            Node::Group(' ' | '[', inner) => within(inner, out, outside),
            Node::Group(_, inner) => {
                let words = words_of(inner);
                if words.iter().any(|word| word == "Filter") {
                    let from = out.len();
                    look(inner, out, outside);
                    for found in &mut out[from..] {
                        found.around.push(variant.clone());
                    }
                }
            }
            _ => {}
        }
    }
}

/// Adds what follows from the features there are.
fn imply(asked: &mut Asked) {
    let follows: &[(&str, &str)] = &[
        ("is:attacking", "type:creature"),
        ("is:blocking", "type:creature"),
        ("is:blocked", "type:creature"),
        ("is:unblocked", "type:creature"),
        ("not:is:unblocked", "is:blocked"),
        ("is:modified", "type:creature"),
        ("is:ringbearer", "type:creature"),
        ("is:saddled", "type:creature"),
        ("not:is:monocolored", "is:multicolored"),
        ("is:attackingyou", "is:attacking"),
        ("is:attackingyouoryourplaneswalker", "is:attacking"),
        ("is:blockingsource", "is:blocking"),
        ("not:this", "another"),
        ("not:is:attachedtobysource", "another"),
        ("not:is:reference", "another"),
        ("not:is:remembered", "another"),
        ("is:notremembered", "another"),
    ];
    for (one, other) in follows {
        if asked.contains(*one) {
            asked.insert((*other).to_string());
        }
    }
}

/// The words of a list that stand in none of its own brackets but those of
/// one value: `controlled_by: Some(PlayerRel::You)`.
fn beside(nodes: &[Node]) -> Vec<String> {
    const FEW: usize = 6;
    let mut out = Vec::new();
    for part in parts(nodes) {
        // `controlled_by: None` says nothing.
        if let [_, Node::Mark(':' | '='), value] = part
            && (value.is("None") || value.is("false"))
        {
            continue;
        }
        let words = words_of(part);
        if words.len() <= FEW {
            out.extend(words);
        }
    }
    out
}

/// The filter that begins here, and where it ends.
fn read(nodes: &[Node], at: usize) -> Option<(Filter, usize)> {
    let value = |at: usize| match nodes.get(at) {
        Some(Node::Group(' ', inner)) => read_whole(inner).map(|filter| (filter, at + 1)),
        _ => None,
    };
    match nodes.get(at)? {
        // `MoveCounterSource::Filter(..)` holds one, and is none.
        Node::Word(word) if word == "Filter" && nodes.get(at + 1) == Some(&Node::Mark(':')) => {
            let Node::Word(variant) = nodes.get(at + 3)? else {
                return None;
            };
            if let Some(found) = value(at + 4) {
                return Some(found);
            }
            let (arguments, end) = match nodes.get(at + 4) {
                Some(Node::Group('(' | '{', inner)) => (inner.as_slice(), at + 5),
                _ => (&[][..], at + 4),
            };
            Some((variant_of(variant, arguments), end))
        }
        Node::Word(word) if word == "f" && nodes.get(at + 1) == Some(&Node::Mark('!')) => {
            let Node::Group(_, inner) = nodes.get(at + 2)? else {
                return None;
            };
            Some((spelled(inner), at + 3))
        }
        // The name of a constant and its value.
        Node::Word(_) => value(at + 1),
        _ => None,
    }
}

fn read_whole(nodes: &[Node]) -> Option<Filter> {
    match nodes {
        [Node::Mark('&'), rest @ ..] => read_whole(rest),
        [Node::Group(' ', inner)] => read_whole(inner),
        nodes => {
            let (filter, end) = read(nodes, 0)?;
            (end == nodes.len()).then_some(filter)
        }
    }
}

/// `f!(your nontoken CREATURE)`: adjectives, then a constant of `Filter`.
fn spelled(words: &[Node]) -> Filter {
    let mut all = Vec::new();
    for (at, node) in words.iter().enumerate() {
        let Node::Word(word) = node else {
            all.extend(read_whole(std::slice::from_ref(node)));
            continue;
        };
        if word == "Filter"
            && let Some((filter, _)) = read(words, at)
        {
            all.push(filter);
            break;
        }
        // The noun: its value stands behind it.
        if matches!(words.get(at + 1), Some(Node::Group(' ', _))) {
            continue;
        }
        let feature = match word.as_str() {
            "your" => "ctrl:you",
            "not_yours" => "not:ctrl:you",
            "opponents" => "ctrl:opponent",
            "owned" => "owner:you",
            "another" => "another",
            "token" => "is:token",
            "nontoken" => "not:is:token",
            "colorless" => "color:none",
            word => {
                all.push(Filter::Is(asked(&[&format!("is:{word}")])));
                continue;
            }
        };
        all.push(Filter::Is(asked(&[feature])));
    }
    Filter::All(all)
}

fn asked(features: &[&str]) -> Asked {
    features
        .iter()
        .map(|feature| (*feature).to_string())
        .collect()
}

fn constants_of(kind: &str, nodes: &[Node]) -> Asked {
    let mut out = Asked::new();
    for word in words_of(nodes) {
        let shouted = word
            .chars()
            .all(|c| c.is_ascii_uppercase() || c == '_' || c.is_ascii_digit());
        if shouted && word.len() > 1 {
            out.insert(format!("{kind}:{}", word.to_lowercase()));
        }
    }
    out
}

fn variant_of(variant: &str, arguments: &[Node]) -> Filter {
    let inner = || -> Vec<Filter> {
        let list = match arguments {
            [Node::Mark('&'), Node::Group('[', list)] | [Node::Group('[', list)] => list.as_slice(),
            _ => return Vec::new(),
        };
        parts(list).into_iter().filter_map(read_whole).collect()
    };
    let is = |feature: &str| Filter::Is(asked(&[feature]));
    match variant {
        "And" => Filter::All(inner()),
        "Or" => Filter::Any(inner()),
        "Not" => match read_whole(arguments) {
            Some(filter) => Filter::Not(Box::new(filter)),
            None => Filter::Is(Asked::new()),
        },
        "Any" => Filter::Is(Asked::new()),
        "HasType" => Filter::Is(constants_of("type", arguments)),
        "LacksType" => Filter::All(
            constants_of("type", arguments)
                .iter()
                .map(|feature| is(&opposite(feature)))
                .collect(),
        ),
        "HasSupertype" => Filter::Is(constants_of("super", arguments)),
        "HasKeyword" => Filter::Is(constants_of("kw", arguments)),
        "HasSubtype" => {
            const TYPED: &[&str] = &["land", "artifact", "enchantment", "planeswalker"];
            let mut features = constants_of("sub", arguments);
            let words = words_of(arguments);
            let kind = words.iter().find(|word| TYPED.contains(&word.as_str()));
            features.extend(kind.map(|kind| format!("type:{kind}")));
            Filter::Is(features)
        }
        "HasColor" => {
            const COLORS: &[&str] = &["White", "Blue", "Black", "Red", "Green"];
            let mut features = constants_of("color", arguments);
            let words = words_of(arguments);
            let colors = words.iter().filter(|word| COLORS.contains(&word.as_str()));
            features.extend(colors.map(|word| format!("color:{}", word.to_lowercase())));
            Filter::Is(features)
        }
        "IsColorless" => is("color:none"),
        "Monocolored" => is("is:monocolored"),
        "ControlledByYou" | "ControlledByYourTeam" => is("ctrl:you"),
        "ControlledByOpponent" => is("ctrl:opponent"),
        "OwnedByYou" => is("owner:you"),
        "Another" => is("another"),
        "This" => is("this"),
        variant => {
            let mut features = asked(&[&format!(
                "is:{}",
                variant.trim_start_matches("Is").to_lowercase()
            )]);
            for node in arguments {
                node.words(&mut |word| {
                    features.insert(format!("of:{}", word.to_lowercase()));
                });
                node.numbers(&mut |n| {
                    features.insert(format!("of:{n}"));
                });
            }
            Filter::Is(features)
        }
    }
}
