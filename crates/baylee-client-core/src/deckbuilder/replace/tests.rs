//! A missing card's replacement, on the cards of this build.

use super::*;
use crate::deckbuilder::BuildField;
use crate::deckbuilder::board::History;

/// A builder over every real card, with these rows in its main deck.
fn deck(format: &str, rows: &[(&str, u16)]) -> DeckBuilder {
    let mut b = DeckBuilder::new();
    b.set_pool(
        baylee_cards::pool::every_row()
            .iter()
            .map(PoolCard::from_registry)
            .collect(),
        true,
    );
    b.set_format(format);
    for (name, copies) in rows {
        let slot = b.slot_of(name).expect("a real card");
        for _ in 0..*copies {
            assert!(b.add(slot, Zone::Main), "{name}");
        }
    }
    b
}

fn names(b: &DeckBuilder) -> Vec<String> {
    b.replacing()
        .expect("open")
        .offers()
        .iter()
        .map(|offer| b.card(offer.slot).unwrap().english_name.clone())
        .collect()
}

/// Chaos Orb is thrown onto the table and never comes, so it stays missing
/// whatever card is written next.
#[test]
fn the_closest_cards_are_playable_and_fit_the_deck() {
    let mut b = deck(
        "freeform",
        &[("Chaos Orb", 2), ("Lightning Bolt", 4), ("Mountain", 20)],
    );
    let orb = b.slot_of("Chaos Orb").unwrap();
    assert!(b.replace_open(orb));
    let open = b.replacing().unwrap();
    assert!(!open.offers().is_empty() && open.offers().len() <= OFFERED);
    for offer in open.offers() {
        let card = b.card(offer.slot).unwrap();
        assert!(card.plays(), "{} is offered", card.name);
        assert!(
            card.identity.chars().all(|c| c == 'R'),
            "{} is none of the deck's colours",
            card.name
        );
        assert!(!card.is("Land"), "{} is a land", card.name);
        assert!(!offer.why.is_empty(), "{} says no reason", card.name);
    }
    let first = b.card(open.offers()[0].slot).unwrap();
    assert!(first.is("Artifact"), "{} comes first", first.name);
    assert!(first.cmc.abs_diff(2) <= 1, "{} comes first", first.name);
}

/// The words of the rules text tell a removal spell from a creature.
#[test]
fn a_card_with_the_same_words_stands_before_one_that_only_costs_the_same() {
    let likeness = |one: &str, other: &str| {
        let (one, other) = (Words::of(one, "A"), Words::of(other, "B"));
        one.terms
            .iter()
            .filter(|term| other.terms.binary_search(term).is_ok())
            .count()
    };
    let kill = "Destroy target creature. It can't be regenerated.";
    assert!(
        likeness(kill, "Destroy target nonblack creature.")
            > likeness(kill, "Flying\nWhen B enters, draw a card.")
    );
    assert_eq!(roles(&kill.to_lowercase()), [Goal::Answers]);
    assert_eq!(roles("{t}: add {g}."), [Goal::Ramp]);
    assert_eq!(
        Words::of("Cycling {2} ({2}, Discard this card: Draw a card.)", "B").terms,
        Words::of("Cycling {2}", "B").terms,
        "a reminder explains and does not count"
    );
}

/// Typed words find every playable card, those the deck may not hold last
/// and without a reason.
#[test]
fn a_search_finds_what_does_not_fit_as_well() {
    let mut b = deck("freeform", &[("Chaos Orb", 1), ("Mountain", 20)]);
    let orb = b.slot_of("Chaos Orb").unwrap();
    assert!(b.replace_open(orb));
    b.edit_buffer(BuildField::ReplaceSearch, |buffer| {
        buffer.insert("counterspell");
    });
    let at = names(&b)
        .iter()
        .position(|name| name == "Counterspell")
        .expect("found by its name");
    assert!(b.replacing().unwrap().offers()[at].why.is_empty());
    b.edit_buffer(BuildField::ReplaceSearch, |buffer| {
        buffer.clear();
        buffer.insert("falling star");
    });
    assert!(
        !names(&b).contains(&"Falling Star".to_string()),
        "it is no better than the one it is for"
    );
}

/// One press trades every copy, in both lists, and goes on to the next
/// missing card; one undo brings them back.
#[test]
fn every_copy_is_traded_in_one_edit() {
    let mut b = deck(
        "freeform",
        &[("Chaos Orb", 3), ("Falling Star", 1), ("Mountain", 20)],
    );
    let slot = |b: &DeckBuilder, name: &str| b.slot_of(name).unwrap();
    let (orb, star) = (slot(&b, "Chaos Orb"), slot(&b, "Falling Star"));
    let (stone, bolt) = (slot(&b, "Mind Stone"), slot(&b, "Lightning Bolt"));
    assert!(b.add(orb, Zone::Side));
    assert!(b.add(stone, Zone::Side));
    let mut history = History::default();
    history.observe(&b);
    let before = b.changes();

    assert!(b.replace_open(orb));
    assert_eq!(b.replace_with(stone), None, "that makes five of one card");
    assert_eq!(b.replace_with(star), None, "no game takes that one either");
    let signet = slot(&b, "Fellwar Stone");
    assert_eq!(b.replace_with(signet), Some(4));
    assert_eq!(b.changes(), before + 1, "one edit");
    history.observe(&b);
    assert_eq!(b.count_of(signet, Zone::Main), 3);
    assert_eq!(b.count_of(signet, Zone::Side), 1);
    assert_eq!(b.copies_everywhere(orb), 0);
    assert_eq!(b.replacing().map(Replacing::slot), Some(star));

    assert_eq!(b.replace_with(bolt), Some(1));
    assert!(b.replacing().is_none(), "nothing is missing any more");
    assert_eq!(b.counts().waiting, 0);
    history.observe(&b);

    assert!(history.step(&mut b, false));
    assert!(history.step(&mut b, false));
    assert_eq!(b.count_of(orb, Zone::Main), 3);
    assert_eq!(b.count_of(orb, Zone::Side), 1);
    assert_eq!(b.copies_everywhere(signet), 0);
}

/// A replaced commander hands on the command zone, and only to a card that
/// may lead the rest of the deck.
#[test]
fn a_missing_commander_is_replaced_by_one_that_can_lead() {
    let missing = baylee_cards::pool::every_row()
        .iter()
        .find(|card| !card.plays() && card.commander && card.identity == "G")
        .map(|card| card.english_name.clone());
    let Some(missing) = missing else {
        return;
    };
    let mut b = deck("commander", &[("Forest", 99), ("Llanowar Elves", 1)]);
    let old = b.slot_of(&missing).unwrap();
    assert!(b.set_commander(old));
    assert!(b.replace_open(old));
    let first = b.replacing().unwrap().offers()[0].slot;
    for offer in b.replacing().unwrap().offers() {
        let card = b.card(offer.slot).unwrap();
        assert!(
            card.commander && card.identity.contains('G'),
            "{}",
            card.name
        );
    }
    assert_eq!(b.replace_with(first), Some(1));
    assert_eq!(b.commanders(), [first]);
    assert_eq!(b.count_of(first, Zone::Main), 1);
}
