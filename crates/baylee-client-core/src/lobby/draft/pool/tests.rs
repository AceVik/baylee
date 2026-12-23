use super::{Counts, Hue, Order, Shelf, groups};
use baylee_core::{color::Color, ids::CardIndex};

fn cards(names: &[&str]) -> Vec<CardIndex> {
    names
        .iter()
        .map(|name| baylee_cards::decks::by_name(name).unwrap_or_else(|| panic!("{name}")))
        .collect()
}

const PICKS: [&str; 7] = [
    "Lightning Bolt",
    "Llanowar Elves",
    "Sol Ring",
    "Lightning Bolt",
    "Forest",
    "Lightning Helix",
    "Shivan Dragon",
];

#[test]
fn every_colour_keeps_its_place_and_nothing_is_counted_twice() {
    let picks = cards(&PICKS);
    let counts = Counts::of(&picks);
    assert_eq!(counts.hues, [0, 0, 0, 3, 1, 1, 2]);
    assert_eq!(counts.curve, [0, 4, 1, 0, 0, 0, 1]);
    assert_eq!((counts.creatures, counts.other, counts.lands), (2, 4, 1));
    assert_eq!(counts.hues.iter().sum::<usize>(), picks.len());
    assert_eq!(
        counts.curve.iter().sum::<usize>() + counts.lands,
        picks.len()
    );
    assert_eq!(Counts::of(&[]), Counts::default());
}

#[test]
fn the_list_and_the_counts_say_the_same() {
    let picks = cards(&PICKS);
    let counts = Counts::of(&picks);
    for group in groups(&picks, Order::Colour) {
        let Shelf::Hue(hue) = group.shelf else {
            panic!("{group:?}")
        };
        assert_eq!(group.cards(), counts.hues[hue.place()], "{hue:?}");
    }
    let mut lands = 0;
    for group in groups(&picks, Order::Curve) {
        match group.shelf {
            Shelf::Value(value) => assert_eq!(group.cards(), counts.curve[value]),
            Shelf::Lands => lands = group.cards(),
            _ => panic!("{group:?}"),
        }
    }
    assert_eq!(lands, counts.lands);
    for order in [Order::Colour, Order::Curve, Order::Picked] {
        let held: usize = groups(&picks, order).iter().map(super::Group::cards).sum();
        assert_eq!(held, picks.len(), "{order:?}");
        assert!(groups(&[], order).is_empty());
    }
}

#[test]
fn copies_share_a_row_and_the_newest_pick_leads_its_own_order() {
    let picks = cards(&PICKS);
    let red = &groups(&picks, Order::Colour)[0];
    assert_eq!(red.shelf, Shelf::Hue(Hue::One(Color::Red)));
    assert_eq!(red.rows[0], (picks[0], 2));
    let picked = groups(&picks, Order::Picked);
    let order: Vec<_> = picked[0].rows.iter().map(|row| row.0).collect();
    assert_eq!(order, picks.iter().rev().copied().collect::<Vec<_>>());
}
