//! The order the rows come out in. The pile's own order is the default and is information - it is what "the top card of your graveyard" means - a name or a mana value sort is stable and breaks its ties by name and then on that same pile order, never on whatever the previous sort left behind, reversing reverses the key without reversing the tie-break, a new key starts the right way up, and no key may interleave two zones, because the tabs are the panel's first structure. Which rows exist at all is the filter's and the tabs' business; how one is drawn is the sheet's.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;

/// The graveyard's own order is the default and is information: it is
/// what "the top card of your graveyard" means, so its top stands first.
#[test]
fn the_default_order_is_the_pile_s_own_and_survives_being_reversed() {
    let view = ViewBuilder::new(2)
        .with_graveyard(
            0,
            vec![
                printed(4, 0, "Zealous Persecution", 3),
                printed(5, 0, "Ancestral Vision", 4),
                printed(6, 0, "Mox Diamond", 5),
            ],
        )
        .build();
    let mut b = Browser::new();
    assert_eq!(b.sort(), SortKey::Place);
    let names = |b: &Browser| -> Vec<String> {
        b.rows(&view, None, Names::projected())
            .into_iter()
            .map(|r| r.name)
            .collect()
    };
    assert_eq!(
        names(&b),
        [
            "Mox Diamond".to_string(),
            "Ancestral Vision".to_string(),
            "Zealous Persecution".to_string()
        ],
        "a graveyard is read from its top, the card that came last first"
    );

    b.reverse();
    assert_eq!(
        names(&b),
        [
            "Zealous Persecution".to_string(),
            "Ancestral Vision".to_string(),
            "Mox Diamond".to_string()
        ],
        "reversing the pile order did not reverse it"
    );
}

#[test]
fn sorting_by_name_and_by_cost_are_both_stable_and_reversible() {
    let mut cheap = printed(4, 0, "Zealous Persecution", 3);
    cheap.mana_value = 2;
    let mut dear = printed(5, 0, "Ancestral Vision", 4);
    dear.mana_value = 9;
    let mut also_cheap = printed(6, 0, "Mox Diamond", 5);
    also_cheap.mana_value = 2;
    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![cheap, dear, also_cheap])
        .build();
    let mut b = Browser::new();
    let names = |b: &Browser| -> Vec<String> {
        b.rows(&view, None, Names::projected())
            .into_iter()
            .map(|r| r.name)
            .collect()
    };

    b.sort_by(SortKey::Name);
    assert_eq!(
        names(&b),
        [
            "Ancestral Vision".to_string(),
            "Mox Diamond".to_string(),
            "Zealous Persecution".to_string()
        ]
    );

    b.sort_by(SortKey::ManaValue);
    assert_eq!(
        names(&b),
        [
            // Two twos, by name — never by whatever the previous sort
            // happened to leave.
            "Mox Diamond".to_string(),
            "Zealous Persecution".to_string(),
            "Ancestral Vision".to_string()
        ]
    );
    b.reverse();
    assert_eq!(
        names(&b),
        [
            "Ancestral Vision".to_string(),
            "Mox Diamond".to_string(),
            "Zealous Persecution".to_string()
        ],
        "descending reversed the tie-break as well as the key"
    );
}

/// Whatever the key, the tabs are the panel's first structure.
#[test]
fn a_sort_never_interleaves_two_zones() {
    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![printed(4, 0, "Mox Diamond", 3)])
        .with_exile(0, vec![printed(5, 0, "Ancestral Vision", 4)])
        .build();
    let mut b = Browser::new();
    b.sort_by(SortKey::Name);
    let rows = b.rows(&view, None, Names::projected());
    assert_eq!(rows.len(), 2);
    assert_eq!(
        rows[0].zone,
        BrowseZone::Graveyard(PlayerId::new(0)),
        "the exile card sorted ahead of the graveyard it is not in"
    );
    assert_eq!(rows[1].zone, BrowseZone::Exile(PlayerId::new(0)));
}

/// The cycle is one control, so a direction must not survive a key change.
#[test]
fn cycling_the_sort_key_starts_it_the_right_way_up() {
    let mut b = Browser::new();
    b.reverse();
    assert!(b.descending());
    b.cycle_sort();
    assert_eq!(b.sort(), SortKey::Name);
    assert!(!b.descending(), "descending carried into a new key");
}

/// What a card found before stands first in its next search, in the order it
/// was given, whatever the sort; the filter works on both parts, and a card
/// the question does not offer is not lifted.
#[test]
fn the_cards_found_often_stand_first() {
    let shown: Vec<_> = [(4, "Tundra"), (5, "Island"), (6, "Plains"), (7, "Mox Ruby")]
        .into_iter()
        .map(|(slot, name)| printed(slot, 0, name, 3))
        .collect();
    let options: Vec<ObjectId> = shown[..3].iter().map(|card| card.id).collect();
    let mut view = ViewBuilder::new(2).build();
    view.looking_at = shown;
    let search = Interaction::new(
        Pending::ChooseCards {
            player: me(),
            options,
            min: 0,
            max: 1,
            prompt: ChoicePrompt::SearchLibrary,
            total: None,
        },
        me(),
    );
    let mut b = Browser::new();
    b.follow(&view, Some(&search));
    let rows = |b: &Browser| -> Vec<(String, Option<u16>)> {
        b.rows(&view, Some(&search), Names::projected())
            .into_iter()
            .map(|row| (row.name, row.often))
            .collect()
    };
    let plain = rows(&b);
    b.remember(vec![(obj(7), 9), (obj(4), 3), (obj(6), 1)]);
    let first = [
        ("Tundra".to_owned(), Some(3)),
        ("Plains".to_owned(), Some(1)),
    ];
    assert_eq!(rows(&b)[..2], first, "{plain:?}");
    assert_eq!(rows(&b).len(), plain.len(), "no card is listed twice");
    b.reverse();
    assert_eq!(rows(&b)[..2], first);
    b.set_filter("pla");
    assert_eq!(rows(&b), [("Plains".to_owned(), Some(1))]);
    b.set_filter("isl");
    assert_eq!(rows(&b), [("Island".to_owned(), None)]);
}
