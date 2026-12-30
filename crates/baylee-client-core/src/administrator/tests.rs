use super::*;
use baylee_core::color::ColorSet;
use baylee_core::ids::CardIndex;
use baylee_core::types::TypeSet;
use baylee_view::{AskedSeat, CardIdentity, HiddenSeat};

fn hidden(slot: u32, name: &str, print: u16) -> HiddenCard {
    HiddenCard {
        id: ObjectId::new(slot, 0),
        card: Some(CardIdentity {
            index: CardIndex::new(1),
            print: PrintRef::new(print),
            face: 0,
        }),
        token: None,
        name: name.into(),
        mana_value: 1,
        colors: ColorSet::default(),
        types: TypeSet::INSTANT,
        commander: false,
    }
}

fn told(prints: bool) -> Told {
    let view = AdministratorView {
        seq: 4,
        seats: vec![HiddenSeat {
            role: None,
            player: PlayerId::new(0),
            hand: vec![hidden(1, "Opt", 3)],
            library: vec![hidden(2, "Shock", 5)],
            sideboard: Vec::new(),
        }],
        face_down: vec![hidden(9, "Exalted Angel", 6)],
        asked: vec![AskedSeat {
            player: PlayerId::new(0),
            waited_ms: 4_600,
        }],
    };
    Told::Cards {
        view: Arc::new(view),
        prints: prints.then(|| {
            [3, 5, 6]
                .map(|print| {
                    let entry = PrintEntry {
                        scryfall_id: format!("print-{print}"),
                        lang: "EN".into(),
                        finish: baylee_view::Finish::Normal,
                    };
                    (PrintRef::new(print), entry)
                })
                .into_iter()
                .collect()
        }),
    }
}

/// The switch leaves nothing to draw, and gives everything back.
#[test]
fn the_switch_hides_every_hidden_card() {
    let mut administrator = Administrator::default();
    administrator.hear(told(true), 10.0);
    let (hand, blank) = (ObjectId::new(1, 0), ObjectId::new(9, 0));
    let named = |administrator: &Administrator| {
        (
            administrator.card(hand).map(|c| c.name.to_string()),
            administrator.face_down(blank).map(|c| c.name.to_string()),
        )
    };
    assert_eq!(
        named(&administrator),
        (Some("Opt".into()), Some("Exalted Angel".into()))
    );
    assert!(administrator.face_down(hand).is_none());
    administrator.switch();
    assert_eq!(named(&administrator), (None, None));
    assert!(administrator.shown().is_none());
    assert!(administrator.asked_for(PlayerId::new(0), 10.0).is_none());
    administrator.switch();
    assert!(administrator.card(hand).is_some());
}

/// A socket that is over takes its cards along, and a game that sends none
/// says so until one that does.
#[test]
fn what_the_socket_brought_goes_with_it() {
    let mut administrator = Administrator::default();
    administrator.hear(told(true), 0.0);
    administrator.hear(Told::Over, 1.0);
    assert!(administrator.shown().is_none() && administrator.unavailable().is_none());
    assert!(!administrator.lent(PrintRef::new(5)));
    for why in [Withheld::SwitchedOff, Withheld::OtherVersion] {
        administrator.hear(Told::Unavailable(why), 2.0);
        assert_eq!(administrator.unavailable(), Some(why));
        assert!(administrator.shown().is_none());
        administrator.hear(told(true), 3.0);
        assert!(administrator.unavailable().is_none() && administrator.shown().is_some());
    }
}

#[test]
fn the_wait_goes_on_between_two_frames() {
    let mut administrator = Administrator::default();
    administrator.hear(told(true), 10.0);
    let asked = |now| administrator.asked_for(PlayerId::new(0), now);
    assert_eq!(asked(10.0), Some(4));
    assert_eq!(asked(70.5), Some(65));
    assert_eq!(asked(2.0), Some(4), "a clock set back does not count down");
    assert!(administrator.asked_for(PlayerId::new(1), 70.0).is_none());
    assert_eq!(
        (clock(4), clock(65), clock(750)),
        ("0:04".into(), "1:05".into(), "12:30".into())
    );
}

/// Only holes are filled: what the table showed in public stays as it came.
#[test]
fn the_printings_fill_the_holes_and_nothing_else() {
    let mut administrator = Administrator::default();
    administrator.hear(told(true), 0.0);
    administrator.hear(told(false), 1.0);
    let mut statics = crate::test_support::statics(2);
    let public = PrintEntry {
        scryfall_id: "public".into(),
        lang: "DE".into(),
        finish: baylee_view::Finish::Normal,
    };
    statics.prints = vec![None, None, None, Some(public.clone())];
    assert!(administrator.lend_prints(&mut statics));
    assert_eq!(statics.print(PrintRef::new(3)), Some(&public));
    assert_eq!(
        statics
            .print(PrintRef::new(6))
            .map(|p| p.scryfall_id.as_str()),
        Some("print-6")
    );
    assert!(statics.print(PrintRef::new(4)).is_none());
    assert!(
        !administrator.lend_prints(&mut statics),
        "nothing is left to fill"
    );
}

/// Nothing this module prints names a card.
#[test]
fn no_debug_line_names_a_card() {
    let mut administrator = Administrator::default();
    administrator.hear(told(true), 0.0);
    let said = format!("{administrator:?} {:?}", told(true));
    for name in ["Opt", "Shock", "Angel", "print-"] {
        assert!(!said.contains(name), "{said}");
    }
}

/// Every table from two seats to eight, on a phone lying down and on a large
/// window: no hand leaves its place, none overlaps another, and enough of
/// each card is in sight to be pointed at.
#[test]
fn every_table_has_room_for_its_hands() {
    for (width, height) in [
        (828.0, 153.0),
        (1264.0, 153.0),
        (1712.0, 153.0),
        (2544.0, 153.0),
    ] {
        for seats in 2..=8 {
            for longest in [0, 7, 12, 30] {
                let dock = Dock::plan(seats, longest, (width, height), 24.0).expect("a dock");
                let said = format!("{seats} seats, {longest} cards, {width}: {dock:?}");
                assert!(dock.across * dock.rows >= seats, "{said}");
                for at in 0..seats {
                    let cell = dock.cell(at);
                    assert!(cell.left + cell.width <= width + 0.01, "{said}");
                    assert!(cell.top + cell.height <= height + 0.01, "{said}");
                    assert!(24.0 + dock.card_h <= cell.height + 0.01, "{said}");
                    if at % dock.across > 0 {
                        let left = dock.cell(at - 1);
                        assert!(left.left + left.width < cell.left, "{said}");
                    }
                }
                let cards = longest.max(1);
                let end = dock.step(cards) * (cards - 1) as f32 + dock.card_w;
                assert!(end <= dock.width + 0.01, "{said}");
                if longest <= 12 {
                    let least = if longest <= 7 { 19.0 } else { 12.0 };
                    assert!(dock.step(cards) >= least, "{said}");
                    assert!(dock.step(cards) >= 0.29 * dock.card_w, "{said}");
                }
            }
        }
    }
}

/// A few seats have large cards in one row; eight on a phone take two.
#[test]
fn two_rows_only_where_one_would_hide_the_cards() {
    let rows = |seats, width| {
        Dock::plan(seats, 7, (width, 153.0), 24.0)
            .expect("a dock")
            .rows
    };
    assert_eq!(rows(2, 828.0), 1);
    assert_eq!(rows(4, 1264.0), 1);
    assert_eq!(rows(8, 828.0), 2);
    assert_eq!(rows(8, 1264.0), 2);
    assert!(Dock::plan(0, 7, (828.0, 153.0), 24.0).is_none());
    assert!(Dock::plan(2, 7, (828.0, 20.0), 24.0).is_none());
}
