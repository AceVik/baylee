use super::*;
use crate::ranked::tests::facts;

fn deck(id: &str, kind: &str, format: &str, cards: &[&str]) -> SharedDeck {
    SharedDeck {
        id: id.into(),
        kind: kind.into(),
        version: 1,
        name: "The greenest of all the green decks that anybody ever put into a box".into(),
        format: format.into(),
        cards: cards.iter().map(ToString::to_string).collect(),
        sideboard: Vec::new(),
        commanders: Vec::new(),
    }
}

/// Only a deck a host would seat is named, for the format it is seated in,
/// within Central's bounds.
#[test]
fn only_decks_a_host_seats_are_named() {
    let named = checked(
        &[
            deck("0190-A", "house", "standard", &["60 Forest (M11) 246"]),
            deck("0190-b", "preconstructed", "freeform", &["60 Forest"]),
            deck("0190-c", "preconstructed", "freeform", &["40 Forest"]),
            deck("0190-d", "preconstructed", "commander", &["60 Forest"]),
        ],
        &facts("l", Vec::new()),
    );
    let told: Vec<_> = named
        .iter()
        .map(|t| (t.source, t.key.as_str(), t.format))
        .collect();
    assert_eq!(
        told,
        [
            (TemplateSource::House, "0190-a", Format::Standard),
            (TemplateSource::Template, "0190-b", Format::Standard),
        ]
    );
    assert!(named.iter().all(Template::valid));
    assert_eq!(named[0].cards.len(), 1);
}
