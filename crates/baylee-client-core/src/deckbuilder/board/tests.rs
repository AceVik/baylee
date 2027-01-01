use super::{Area, Batch, Card, DeckBuilder, Direction, Heading, History, Order, Selection};
use crate::deckbuilder::{BuildField, Coverage, PoolCard, Zone};
use baylee_core::preset::Finish;

fn deck(n: u16) -> DeckBuilder {
    let mut deck = DeckBuilder::new();
    deck.set_pool(
        (0..n)
            .map(|i| {
                let name = format!("Test {i:03}");
                let land = i % 3 == 2;
                PoolCard {
                    name: name.clone(),
                    english_name: name,
                    index: u32::from(i),
                    cmc: if land { 0 } else { u32::from(i % 8) },
                    kinds: vec![if land { "Land" } else { "Creature" }.to_owned()],
                    commander: i == 0,
                    colors: "U".into(),
                    coverage: Coverage::Implemented,
                    ..PoolCard::default()
                }
            })
            .collect(),
        true,
    );
    for slot in 0..usize::from(n) {
        assert!(deck.add(slot, Zone::Main));
    }
    deck
}

fn table() -> Area {
    Area {
        width: 1512.,
        height: 640.,
        bar: 22.,
        size: None,
    }
}

#[test]
fn the_hundred_show_their_names_and_each_stack_ends_in_a_whole_card() {
    let mut deck = deck(100);
    assert!(deck.set_commander(0));
    for order in [
        Order::Mana,
        Order::Type,
        Order::Colour,
        Order::Rarity,
        Order::Grid,
    ] {
        let columns = deck.board_columns(order);
        assert_eq!(columns[0].heading, Heading::Leaders);
        assert_eq!(columns.iter().map(|c| c.count).sum::<u32>(), 100);
        if order != Order::Grid {
            assert_eq!(columns.last().unwrap().heading, Heading::Lands);
        }
        for col in &columns {
            assert!(
                col.cards
                    .iter()
                    .map(|c| {
                        let card = deck.card(c.slot).unwrap();
                        (card.cmc, &card.name)
                    })
                    .is_sorted()
            );
        }
        let layout = table().layout(&columns);
        assert_eq!(layout.places.len(), 100);
        assert!(
            layout.height <= table().height,
            "{order:?} {}",
            layout.height
        );
        for p in &layout.places {
            assert!(p.exposed >= table().bar);
            assert!(p.rect.x + p.rect.width <= table().width);
            assert!(p.rect.y + p.rect.height <= table().height);
        }
        let last = layout.places.last().unwrap();
        assert_eq!(last.exposed.to_bits(), last.rect.height.to_bits());
    }
}

#[test]
fn small_windows_scroll_and_the_box_only_takes_exposed_names() {
    let columns = deck(250).board_columns(Order::Type);
    for width in [780., 855., 1200.] {
        let area = Area {
            width,
            height: 210.,
            bar: 44.,
            size: Some(140.),
        };
        let layout = area.layout(&columns);
        assert!(layout.height > area.height);
        assert!(layout.places.iter().all(|p| p.exposed >= 44.));
        let p = layout.places[3];
        let mut selection = Selection::default();
        selection.enclose(
            &layout,
            [p.rect.x, p.rect.y],
            [p.rect.x + 40., p.rect.y + 30.],
        );
        assert_eq!(selection.cards, [p.card]);
        assert_eq!(
            layout.neighbour(p.card, Direction::Up),
            Some(layout.places[2].card)
        );
    }
}

#[test]
fn deck_query_and_selection_leave_the_pool_alone() {
    let mut deck = deck(9);
    deck.set_text("Test 001");
    let before = deck.results().to_vec();
    deck.focus_on(BuildField::DeckSearch);
    deck.set_focused("t:land");
    let hits = deck.board_hits(&deck.board_columns(Order::Mana));
    assert_eq!(hits.len(), 3);
    assert_eq!(deck.results(), before);
    let mut selection = Selection::default();
    for &card in hits.iter().cycle().take(7) {
        assert_eq!(selection.advance(&hits), Some(card));
    }
    selection.press(&hits, hits[2], false, true);
    assert_eq!(selection.cards, hits);
    selection.press(&hits, hits[1], true, false);
    assert_eq!(selection.cards, [hits[0], hits[2]]);
}

#[test]
fn saves_do_not_cut_history_or_change_the_id_on_undo() {
    let mut deck = deck(1);
    let mut history = History::default();
    history.observe(&deck);
    for i in 0..64 {
        if i % 2 == 0 {
            deck.add(0, Zone::Main);
        } else {
            deck.remove(0, Zone::Main);
        }
        history.observe(&deck);
    }
    let visit = deck.visit();
    deck.saved(Some("saved"));
    for _ in 0..64 {
        assert!(history.step(&mut deck, false));
    }
    assert!(!history.step(&mut deck, false));
    assert_eq!(deck.editing(), Some("saved"));
    assert_eq!(deck.visit(), visit);
    assert!(history.step(&mut deck, true));
    assert_eq!(deck.count_of(0, Zone::Main), 2);
    deck.remove(0, Zone::Main);
    assert!(!history.step(&mut deck, true));
    deck.start_new();
    assert!(!history.step(&mut deck, false));
}

#[test]
fn leaders_and_extra_copies_have_different_places() {
    let mut deck = deck(3);
    for (format, seat) in [
        ("commander", true),
        ("paupercommander", true),
        ("predh", true),
        ("vintage", false),
    ] {
        deck.format = format.into();
        let columns = deck.board_columns(Order::Mana);
        assert_eq!(columns[0].heading == Heading::Leaders, seat);
    }
    assert!(deck.add(0, Zone::Main));
    assert!(deck.set_commander(0));
    let columns = deck.board_columns(Order::Mana);
    let leader = columns[0].cards[0];
    assert_eq!(leader.copies(&deck), 1);
    let others = columns
        .iter()
        .flat_map(|col| col.cards.iter())
        .find(|c| c.slot == leader.slot && !c.leader)
        .unwrap();
    assert_eq!(others.copies(&deck), 1);
    assert!(deck.batch(&[leader], Batch::Move(Zone::Side)));
    assert_eq!(deck.count_of(0, Zone::Main), 1);
    assert_eq!(deck.count_of(0, Zone::Side), 1);
    assert!(deck.commanders().is_empty());
}

#[test]
fn moving_a_stack_needs_room_for_every_copy() {
    let mut deck = deck(1);
    for _ in 0..2 {
        assert!(deck.add(0, Zone::Side));
        assert!(deck.add(0, Zone::Main));
    }
    let card = deck
        .board_columns(Order::Grid)
        .into_iter()
        .flat_map(|c| c.cards)
        .next()
        .unwrap();
    assert!(!deck.batch(&[card], Batch::Move(Zone::Side)));
    assert_eq!(deck.count_of(0, Zone::Main), 3);
    assert_eq!(deck.count_of(0, Zone::Side), 2);
}

#[test]
fn a_batch_is_one_edit_and_an_invalid_row_moves_nothing() {
    let mut deck = deck(5);
    let mut history = History::default();
    history.observe(&deck);
    let cards: Vec<Card> = deck
        .board_columns(Order::Grid)
        .into_iter()
        .flat_map(|c| c.cards)
        .collect();
    let mut stale = cards.clone();
    stale[3].slot = 99;
    assert!(!deck.batch(&stale, Batch::Move(Zone::Side)));
    assert_eq!(deck.counts().main, 5);
    assert!(deck.batch(&cards, Batch::Finish(Finish::Foil)));
    assert!(
        deck.main
            .iter()
            .all(|e| e.print.finish == Some(Finish::Foil))
    );
    history.observe(&deck);
    assert!(deck.batch(&cards, Batch::Move(Zone::Side)));
    assert_eq!(deck.counts().side, 5);
    assert!(history.step(&mut deck, false));
    assert_eq!(deck.counts().main, 5);
    assert!(deck.batch(&cards, Batch::Remove));
    assert!(deck.main.is_empty());
}

#[test]
fn a_sideboard_fans_into_one_row_and_wraps_only_when_it_must() {
    let mut deck = deck(60);
    for slot in 0..15 {
        assert!(deck.add(slot, Zone::Side));
    }
    let side = |deck: &DeckBuilder| {
        let mut columns = deck.board_columns(Order::Mana);
        columns.retain(|c| c.heading == Heading::Side);
        columns
    };
    let area = Area {
        width: 1500.,
        height: 180.,
        bar: 22.,
        size: Some(128.),
    };
    let row = area.layout(&side(&deck));
    assert_eq!(row.places.len(), 15);
    assert!(row.places.iter().all(|p| p.rect.y == 0.));
    for pair in row.places.windows(2) {
        assert!(pair[0].reach < pair[0].rect.width);
        assert!(pair[0].rect.x + pair[0].reach <= pair[1].rect.x);
    }
    let last = row.places.last().unwrap();
    assert!(last.rect.x + last.rect.width <= area.width);
    assert_eq!(last.reach.to_bits(), last.rect.width.to_bits());
    // A press near a fanned card's hidden half belongs to its neighbour.
    let mut selection = Selection::default();
    let at = row.places[1].rect.x + 4.;
    selection.enclose(&row, [at, 20.], [at + 1., 21.]);
    assert_eq!(selection.cards, [row.places[1].card]);
    for slot in 15..50 {
        assert!(deck.add(slot, Zone::Side));
    }
    let rows = area.layout(&side(&deck));
    assert!(rows.height > row.height);
}
