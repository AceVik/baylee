//! The list as it is read: equal cards on one line, and what may be taken
//! over what may not.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::browser::{Heading, Line};
use crate::deckbuilder::Group as Kind;

fn card(slot: u32, name: &str, types: TypeSet, cost: u32) -> PublicObject {
    let mut card = printed(slot, 0, name, 1);
    card.types = types;
    card.mana_value = cost;
    card
}

fn asks(prompt: ChoicePrompt, options: Vec<ObjectId>, max: u8) -> Interaction {
    Interaction::new(
        Pending::ChooseCards {
            player: me(),
            options,
            min: 0,
            max,
            prompt,
            total: None,
        },
        me(),
    )
}

/// The headings with how many cards each has, and how many lines are drawn.
fn read(
    b: &Browser,
    view: &PlayerView,
    it: Option<&Interaction>,
) -> Vec<(Option<Heading>, usize, usize)> {
    b.groups(view, it, Names::projected())
        .iter()
        .map(|group| (group.heading, group.cards, group.lines.len()))
        .collect()
}

/// Twelve cards with four equal Bears, seven of them offered.
fn library() -> (PlayerView, Interaction) {
    let mut cards: Vec<_> = (1..=4)
        .map(|n| card(n, "Bear", TypeSet::CREATURE, 2))
        .collect();
    cards.extend((5..=7).map(|n| card(n, "Wolf", TypeSet::CREATURE, 1)));
    cards.extend((8..=14).map(|n| card(n, &format!("Land {n}"), TypeSet::LAND, 0)));
    let view = ViewBuilder::new(2).with_looking_at(cards).build();
    let offered = (1..=7).map(obj).collect();
    (view, asks(ChoicePrompt::SearchLibrary, offered, 2))
}

#[test]
fn equal_cards_share_a_line_and_what_may_be_taken_stands_first() {
    let (view, mut it) = library();
    let mut b = Browser::new();
    b.follow(&view, Some(&it));
    assert_eq!(
        read(&b, &view, Some(&it)),
        [
            (Some(Heading::Offered), 7, 2),
            (Some(Heading::Others), 7, 0)
        ],
        "three Wolves and four Bears, and seven lands folded away"
    );
    let groups = b.groups(&view, Some(&it), Names::projected());
    let lines: Vec<(&str, usize, usize)> = groups[0]
        .lines
        .iter()
        .map(|line| (line.row.name.as_str(), line.copies.len(), line.taken))
        .collect();
    assert_eq!(lines, [("Wolf", 3, 0), ("Bear", 4, 0)], "the cheaper first");

    // A press takes one more copy of the line, and the line says how many.
    let bears = b.copies(&view, Some(&it), obj(2));
    assert_eq!(bears, [obj(1), obj(2), obj(3), obj(4)]);
    it.toggle_group(&bears);
    it.toggle_group(&bears);
    let groups = b.groups(&view, Some(&it), Names::projected());
    let bear = &groups[0].lines[1];
    assert_eq!((bear.taken, bear.row.standing.selected), (2, true));

    b.show_others();
    assert_eq!(read(&b, &view, Some(&it))[1], (Some(Heading::Others), 7, 7));
    b.follow(&view, None);
    assert!(!b.others_shown(), "unfolded for that question alone");
}

#[test]
fn a_card_that_differs_stands_on_a_line_of_its_own() {
    let mut cards: Vec<_> = (1..=3)
        .map(|n| card(n, "Bear", TypeSet::CREATURE, 2))
        .collect();
    // Another printing is the same card to whoever takes it; another cost,
    // or a mark on it, is not.
    if let Some(print) = &mut cards[1].card {
        print.print = baylee_core::ids::PrintRef::new(7);
    }
    cards[2].suspended = true;
    let view = ViewBuilder::new(2).with_exile(0, cards).build();
    let mut b = Browser::new();
    b.open();
    b.sort_by(SortKey::Name);
    let lines = |b: &Browser| -> Vec<usize> {
        b.groups(&view, None, Names::projected())
            .into_iter()
            .flat_map(|group| group.lines)
            .map(|line: Line| line.copies.len())
            .collect()
    };
    // One name, so the one that came last is read first.
    assert_eq!(lines(&b), [1, 2]);
    // In the order they lie, each card has its place.
    b.sort_by(SortKey::Place);
    assert_eq!(lines(&b), [1, 1, 1]);
}

#[test]
fn a_long_offer_is_read_by_kind_and_a_look_by_pile() {
    let kinds = [
        (TypeSet::LAND, Kind::Land),
        (TypeSet::CREATURE, Kind::Creature),
        (TypeSet::INSTANT, Kind::Instant),
    ];
    let cards: Vec<_> = (0..12)
        .map(|n| card(n + 1, &format!("Card {n}"), kinds[n as usize % 3].0, n % 4))
        .collect();
    let all = cards.iter().map(|card| card.id).collect();
    let view = ViewBuilder::new(2)
        .with_looking_at(cards.clone())
        .with_graveyard(0, vec![card(30, "Old", TypeSet::SORCERY, 1)])
        .with_exile(1, vec![card(31, "Far", TypeSet::SORCERY, 1)])
        .build();
    let it = asks(ChoicePrompt::SearchLibrary, all, 1);
    let mut b = Browser::new();
    b.follow(&view, Some(&it));
    let heads: Vec<_> = read(&b, &view, Some(&it))
        .into_iter()
        .map(|it| it.0)
        .collect();
    assert_eq!(heads.len(), 3);
    assert!(
        kinds
            .iter()
            .all(|(_, kind)| heads.contains(&Some(Heading::Kind(*kind)))),
        "{heads:?}"
    );
    b.sort_by(SortKey::ManaValue);
    assert_eq!(
        read(&b, &view, Some(&it))[0],
        (Some(Heading::Cost(0)), 3, 3)
    );

    let mut look = Browser::new();
    look.open_at(BrowseZone::Graveyard(me()));
    assert_eq!(
        read(&look, &view, None),
        [(None, 1, 1)],
        "the head names one pile"
    );
    look.tick(BrowseZone::Exile(PlayerId::new(1)));
    assert_eq!(
        read(&look, &view, None),
        [
            (Some(Heading::Pile(BrowseZone::Graveyard(me()))), 1, 1),
            (
                Some(Heading::Pile(BrowseZone::Exile(PlayerId::new(1)))),
                1,
                1
            ),
        ]
    );
}

#[test]
fn where_nothing_may_be_taken_the_list_says_so() {
    let (view, _) = library();
    let it = asks(ChoicePrompt::SearchLibrary, Vec::new(), 1);
    let mut b = Browser::new();
    b.follow(&view, Some(&it));
    let read = read(&b, &view, Some(&it));
    assert_eq!(read.len(), 1);
    assert_eq!((read[0].0, read[0].1), (Some(Heading::Nothing), 14));
}

#[test]
fn a_handful_is_counted_before_anything_is_typed() {
    let (view, it) = library();
    let mut b = Browser::new();
    b.follow(&view, Some(&it));
    assert!(!b.lists_at_most(crate::browser::FEW, &view, Some(&it)));
    b.set_filter("wolf");
    assert!(!b.lists_at_most(crate::browser::FEW, &view, Some(&it)));
    let few = ViewBuilder::new(2)
        .with_looking_at(vec![
            card(1, "A", TypeSet::LAND, 0),
            card(2, "B", TypeSet::LAND, 0),
        ])
        .build();
    let it = asks(ChoicePrompt::PutIntoHand, vec![obj(1), obj(2)], 1);
    let mut b = Browser::new();
    b.follow(&few, Some(&it));
    assert!(b.lists_at_most(crate::browser::FEW, &few, Some(&it)));
    b.set_filter("zebra");
    assert!(b.lists_at_most(crate::browser::FEW, &few, Some(&it)));
}
