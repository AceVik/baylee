//! Behavioral tests for Boldwyr Heavyweights.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;
use baylee_core::preset::RULES_REVISION;

fn boldwyr_heavyweights() -> CardIndex {
    card_index("6fb45c80-0b6a-4283-a8e6-185b8e4bc756")
}

#[test]
fn boldwyr_heavyweights_lets_opponent_search_creature_to_battlefield() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[boldwyr_heavyweights()])
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ogre_in_lib = hand_to_library_top(&mut engine, p1, gray_ogre());
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, boldwyr_heavyweights());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });

    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!(
            "expected opponent library search, got {:?}",
            engine.pending()
        );
    };
    assert_eq!(player, p1);
    assert_eq!(min, 0);
    assert_eq!(max, 1);
    assert!(options.contains(&ogre_in_lib));

    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: vec![ogre_in_lib],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let heavies = on_battlefield(&engine, p0, boldwyr_heavyweights()).expect("8/8 on board");
    assert_eq!(pt(&engine, heavies), (8, 8));
    assert!(keywords(&engine, heavies).contains(KeywordSet::TRAMPLE));
    assert!(on_battlefield(&engine, p1, gray_ogre()).is_some());
    assert_eq!(library_size(&engine, p1), lib_before - 1);
}

#[test]
fn boldwyr_heavyweights_opponent_may_fail_to_find() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[mountain(), mountain(), mountain(), mountain()])
        .hand(0, &[boldwyr_heavyweights()])
        .hand(1, &[gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    hand_to_library_top(&mut engine, p1, gray_ogre());
    let lib_before = library_size(&engine, p1);

    cast_from_hand(&mut engine, p0, boldwyr_heavyweights());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(p1, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p1, gray_ogre()).is_none());
    assert_eq!(library_size(&engine, p1), lib_before);
}

/// The Heavyweights resolve against an Archivist of Oghma ("Whenever an
/// opponent searches their library, you gain 1 life and draw a card") at the
/// rules of `revision`; the opponent's search is the next question.
fn beside_an_archivist(revision: u16) -> Engine<RegistryLookup> {
    let hand = [boldwyr_heavyweights()];
    let board = [index::ARCHIVIST_OF_OGHMA];
    let mut e = lk::game_at(revision, SEED, &board, &[], &hand, &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut e, lk::P0, boldwyr_heavyweights());
    pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    e
}

/// "Each opponent **may search** their library": who declines has not searched,
/// so nothing that waits for a search triggers and the library is not
/// shuffled.
#[test]
fn boldwyr_heavyweights_opponent_who_declines_has_not_searched() {
    let mut e = beside_an_archivist(RULES_REVISION);
    let library = ZoneLocation::Library(lk::P1);
    let order = e.state().zones.list(library).clone();
    assert_eq!(lk::until_asked(&mut e), lk::P1);
    lk::yes_no(&mut e, false);
    lk::settle(&mut e);
    assert_eq!(e.state().players[0].life, 20);
    assert_eq!(*e.state().zones.list(library), order);

    let mut e = beside_an_archivist(RULES_REVISION);
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(
        e.state().players[0].life,
        21,
        "a search that finds nothing is one"
    );
}

/// Below rules revision 6 the opponent was not asked and always searched.
#[test]
fn boldwyr_heavyweights_opponent_always_searched_below_revision_6() {
    let mut e = beside_an_archivist(5);
    assert!(matches!(
        e.pending(),
        Pending::ChooseCards {
            player: lk::P1,
            min: 0,
            ..
        }
    ));
    e.apply(lk::P1, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);
    assert_eq!(e.state().players[0].life, 21);
}
