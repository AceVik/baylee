//! What a pile is counted as, and what the own library is worth.

use super::super::figures::gauges::{Wants, asked_by, have};
use super::super::figures::odds::{Chance, Library};
use super::super::figures::{Figures, Shade};
use super::*;
use crate::deckbuilder::Group as Kind;
use baylee_core::ids::CardIndex;

fn card(index: u32) -> CardIndex {
    CardIndex::new(index)
}

/// Seventeen lands of one name and forty-four other cards.
fn list() -> Vec<CardIndex> {
    let lands = std::iter::repeat_n(card(1), 17);
    lands.chain((100..144).map(card)).collect()
}

fn land(it: CardIndex) -> bool {
    it == card(1)
}

#[test]
fn chances_are_drawn_without_putting_back() {
    let library = Library::unseen(&list(), &[], &[], 61).expect("it adds up");
    assert_eq!(library.left(&land), 17);
    // 17/61; and one less than 44·43·42 / (61·60·59).
    assert_eq!(library.chance(&land, 1), Chance::Percent(28));
    assert_eq!(library.chance(&land, 3), Chance::Percent(63));
    assert_eq!(library.chance(&land, 45), Chance::Certain);
    let one = |it: CardIndex| it == card(120);
    assert_eq!(library.chance(&one, 1), Chance::Percent(2));
    assert_eq!(library.chance(&|_| false, 3), Chance::Never);
}

/// The chance is a count of the list. The library the host holds is not an
/// argument, so it cannot matter in which order it lies; what a player has
/// seen elsewhere does.
#[test]
fn chances_follow_what_was_seen_and_nothing_else() {
    let mut shuffled = list();
    shuffled.reverse();
    shuffled.swap(3, 40);
    let hand = [card(1), card(1), card(110)];
    let one = Library::unseen(&list(), &hand, &[], 58).expect("it adds up");
    let other = Library::unseen(&shuffled, &hand, &[], 58).expect("it adds up");
    assert_eq!(one, other);
    assert_eq!(one.left(&land), 15);
    assert!(!one.some_lie_elsewhere());
    // One card fewer in the library than the list leaves: it lies face down.
    let exiled = Library::unseen(&list(), &hand, &[], 57).expect("it adds up");
    assert!(exiled.some_lie_elsewhere());
    assert_eq!(exiled.counted(), 58);
}

#[test]
fn a_known_top_card_is_a_fact_and_not_a_chance() {
    let library = Library::unseen(&list(), &[], &[card(120), card(1)], 61).expect("it adds up");
    assert_eq!(library.chance(&land, 1), Chance::Never);
    assert_eq!(library.chance(&land, 2), Chance::Certain);
}

#[test]
fn a_library_with_cards_from_outside_the_list_has_no_chances() {
    assert_eq!(Library::unseen(&list(), &[], &[], 62), None);
    assert_eq!(Library::unseen(&list(), &[], &[card(999)], 61), None);
}

#[test]
fn a_card_that_names_a_gauge_gives_it_its_name() {
    let english = "Flying\nThreshold \u{2014} As long as seven or more cards are in your \
                   graveyard, this creature gets +4/+4.";
    let german = "Fliegend\nSchwelle \u{2014} Solange sieben oder mehr Karten in deinem Friedhof \
                  sind, erhält diese Kreatur +4/+4.";
    let gauges = asked_by(english, german);
    assert_eq!(gauges.len(), 1);
    assert_eq!(gauges[0].name, "Schwelle");
    assert_eq!(gauges[0].wants, Wants::Cards(7));
    // A text cut otherwise names nothing, and nothing is made up for it.
    assert!(asked_by(english, "Fliegend, Schwelle").is_empty());
    let escape = "Escape\u{2014}{3}{B}{B}, Exile four other cards from your graveyard. (You may \
                  cast this card from your graveyard for its escape cost.)";
    assert_eq!(asked_by(escape, escape)[0].wants, Wants::Others(4));
    let delve = "Delve (Each card you exile from your graveyard while casting this spell pays \
                 for {1}.)\nDraw three cards.";
    assert_eq!(asked_by(delve, delve)[0].wants, Wants::Fuel);
}

#[test]
fn a_graveyard_is_measured_as_the_rules_count_it() {
    let mut pile: Vec<PublicObject> = (1..4).map(|id| printed(id, 0, "Card", 1)).collect();
    pile[0].types = TypeSet::CREATURE.union(TypeSet::ARTIFACT);
    pile[1].types = TypeSet::INSTANT;
    pile[2].types = TypeSet::LAND;
    assert_eq!(have(Wants::Cards(7), &pile, false), 3);
    assert_eq!(have(Wants::Types(4), &pile, false), 4);
    assert_eq!(have(Wants::Permanents(4), &pile, false), 2);
    assert_eq!(have(Wants::Spells(2), &pile, false), 1);
    assert_eq!(have(Wants::Others(4), &pile, true), 2);
}

#[test]
fn a_pile_is_counted_by_kind_cost_and_colour() {
    let mut pile: Vec<PublicObject> = (1..7).map(|id| printed(id, 0, "Card", 1)).collect();
    for (at, card) in pile.iter_mut().enumerate() {
        card.mana_value = at as u32 * 2;
        card.power = Some(at as i16);
        card.toughness = Some(1);
        card.colors = baylee_core::color::ColorSet::EMPTY;
    }
    pile[5].types = TypeSet::LAND;
    pile[5].power = None;
    pile[4].colors = baylee_core::color::ColorSet::of(Color::Red);
    let view = ViewBuilder::new(2).with_graveyard(0, pile).build();
    let mut browser = Browser::new();
    browser.open_at(BrowseZone::Graveyard(me()));
    let figures = browser.counted(&view, None, Names::projected());
    assert_eq!(figures.cards, 6);
    assert_eq!(figures.kinds, [(Kind::Creature, 5), (Kind::Land, 1)]);
    assert_eq!(figures.costs, [0, 2, 4, 6, 8]);
    assert_eq!(figures.curve, Some([1, 0, 1, 0, 1, 0, 1, 1]));
    assert_eq!(
        figures.shades,
        [(Shade::One(Color::Red), 1), (Shade::Colourless, 4)]
    );
    let creatures = figures.creatures.expect("five of them have a power");
    assert_eq!((creatures.count, creatures.power), (5, 10));
    assert_eq!((creatures.largest, creatures.size), (obj(5), (4, 1)));
    assert!(!figures.is_few());
    // What is typed narrows the list and not the count.
    browser.set_filter("t:land");
    assert_eq!(browser.counted(&view, None, Names::projected()), figures);
    assert_eq!(Figures::of(&[], &view), Figures::default());
}
