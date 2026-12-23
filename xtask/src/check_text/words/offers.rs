//! What a card lets a player decide, and what it brings in tapped.

use super::super::OFFERS_A_CHOICE;
use super::clauses::Clause;
use super::definition::{Node, Vocabulary, words_of};

/// Fields of a face that are an offer by being filled in.
const OFFERED_COSTS: &[&str] = &[
    "alternative_costs",
    "additional_costs",
    "optional_cost",
    "enter_modifiers",
    "miracle",
    "dash",
    "blitz",
    "buyback",
    "replicate",
    "multikicker",
    "entwine",
    "bestow",
    "madness",
    "flashback",
    "escape",
    "impending",
    "gift",
    "casualty",
    "convoke",
    "behold_or_pay",
];

pub(super) fn judge(
    clause: &Clause,
    nodes: &[Node],
    has: &[String],
    // Whether these are the clause's own ability and no other's.
    own: bool,
    known: &Vocabulary,
    report: &mut impl FnMut(&'static str, String, String),
) {
    let says = |text: &str| super::super::mentions_word(&clause.says, text);
    let described = |text: &str| has.iter().any(|word| known.described(word, text));
    let named = |part: &str| has.iter().any(|word| word.contains(part));

    let offers = OFFERS_A_CHOICE.iter().any(|entry| stands(nodes, entry))
        || named("May")
        || named("opening_hand")
        || OFFERED_COSTS.iter().any(|name| filled(nodes, name))
        || described(" may ")
        || described("up to")
        || described("optional");
    let few = named("up_to") || named("UpTo") || stands(nodes, "min: 0");
    // Leave to activate asks for nothing: "may activate them as though".
    let leave = clause.says.contains("may activate");
    if says("may") && !offers && !few && !leave {
        report("may", "may".into(), String::new());
    }
    let upto = few || declines(nodes) || offers || described("up to") || described("any number");
    if says("up to") && !upto {
        report("up to", "up to".into(), String::new());
    }
    // A search that may find nothing still looks and shuffles.
    let asked = [
        "MayDo",
        "MaySearch",
        "PlayerMay",
        "OptionalBasicLandSearchFor",
    ];
    if says("may search") && named("Search") && !asked.iter().any(|name| named(name)) {
        report("may", "may search, and here must".into(), String::new());
    }
    if says("may cast") && !says("play") && !says("plays") && allows_play(nodes) {
        report("may", "cast, and here play".into(), String::new());
    }
    if own {
        let leaves = [
            "may",
            "up to",
            "any number",
            "unless",
            "choose",
            "chooses",
            "one or two",
            "one, two",
            "for each",
        ];
        let leaves = leaves.iter().any(|text| says(text));
        // A search for one kind of card may always find none.
        let asks = named("MayDo") || flag(nodes, "optional") && !named("SearchLibrary");
        if asks && !leaves {
            report(
                "may",
                "a choice the text does not give".into(),
                String::new(),
            );
        }
        let few = named("up_to") || named("UpTo");
        if few && !leaves && says("target") {
            let extra = "fewer targets than the text asks for";
            report("up to", extra.into(), String::new());
        }
    }
    if comes_tapped(&clause.says) {
        let tapped = named("Tapped")
            || described("tapped")
            || any_field(nodes, &|name, value| {
                name.contains("tapped") && value.is_some_and(|value| !value.is("false"))
            });
        if !tapped {
            report("tapped", "tapped".into(), String::new());
        }
    }
}

/// Whether one of the modes does nothing: "choose up to one".
fn declines(nodes: &[Node]) -> bool {
    let empty = |list: &[Node]| matches!(list, [Node::Mark('&'), Node::Group('[', effects)] if effects.is_empty());
    let mode = nodes.windows(3).any(|call| {
        call[0].is("mode") && matches!(&call[2], Node::Group(_, inner) if empty(inner))
    });
    let inside = |node: &Node| matches!(node, Node::Group(_, inner) if declines(inner));
    mode || nodes.iter().any(inside)
}

/// Whether a permission is for lands too: `ExilePermission::play(..)`.
fn allows_play(nodes: &[Node]) -> bool {
    let path = nodes.windows(4).any(|path| {
        path[0].is("ExilePermission") && path[1] == Node::Mark(':') && path[3].is("play")
    });
    let inside = |node: &Node| matches!(node, Node::Group(_, inner) if allows_play(inner));
    path || nodes.iter().any(inside)
}

/// "Enters tapped", "onto the battlefield tapped", "create a tapped token".
fn comes_tapped(says: &str) -> bool {
    let sentences = says.split(['.', '"', ';']);
    sentences.into_iter().any(|sentence| {
        let words: Vec<&str> = sentence
            .split(|c: char| !c.is_alphanumeric() && c != '\'')
            .filter(|word| !word.is_empty())
            .collect();
        words.iter().enumerate().any(|(at, word)| {
            *word == "tapped"
                && at > 0
                && (["battlefield", "enters", "enter"].contains(&words[at - 1])
                    || words[..at].iter().any(|word| word.starts_with("create"))
                        && words[at..].iter().any(|word| word.starts_with("token")))
        })
    })
}

/// Whether an entry of the list of offers stands in a definition: a
/// construct by its name, `optional: true` by the field and its value.
fn stands(nodes: &[Node], entry: &str) -> bool {
    let Some((name, value)) = entry.split_once(": ") else {
        let name = entry.trim_end_matches('(');
        return words_of(nodes).iter().any(|word| word.contains(name));
    };
    let value = value.trim_end_matches('(');
    any_field(nodes, &|own, is| {
        own == name
            && is.is_some_and(|is| match is {
                Node::Number(n) => value.parse() == Ok(*n),
                is => is.is(value),
            })
    })
}

/// Whether a field of this name is set to `true`.
pub(super) fn flag(nodes: &[Node], name: &str) -> bool {
    stands(nodes, &format!("{name}: true"))
}

/// Whether a field of this name holds anything. The script reader's rendering
/// has only those that do, and there no value follows the name.
fn filled(nodes: &[Node], name: &str) -> bool {
    nodes.iter().enumerate().any(|(at, node)| match node {
        Node::Word(own) if own == name => {
            if !matches!(nodes.get(at + 1), Some(Node::Mark(':' | '='))) {
                return true;
            }
            let mut value = nodes[at + 2..].iter();
            match value.find(|node| **node != Node::Mark('&')) {
                Some(Node::Group(_, inner)) => !inner.is_empty(),
                Some(value) => !value.is("None") && !value.is("false"),
                None => false,
            }
        }
        Node::Group(_, inner) => filled(inner, name),
        _ => false,
    })
}

/// Whether any field answers, given its name and where its value begins.
fn any_field(nodes: &[Node], answers: &dyn Fn(&str, Option<&Node>) -> bool) -> bool {
    nodes.iter().enumerate().any(|(at, node)| match node {
        Node::Word(name) if matches!(nodes.get(at + 1), Some(Node::Mark(':' | '='))) => {
            let mut value = nodes[at + 2..].iter();
            let value = value.find(|node| **node != Node::Mark('&'));
            // `path::Name` is no field.
            value != Some(&Node::Mark(':')) && answers(name, value)
        }
        Node::Group(_, inner) => any_field(inner, answers),
        _ => false,
    })
}
