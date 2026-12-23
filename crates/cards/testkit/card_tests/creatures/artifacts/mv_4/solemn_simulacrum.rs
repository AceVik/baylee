//! `cards/creatures/artifacts/mv_4/solemn_simulacrum.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;
use baylee_engine::event::GameEvent;

/// Solemn Simulacrum: "When this creature enters, you may search your
/// library for a basic land card, put that card onto the battlefield tapped,
/// then shuffle. When this creature dies, you may draw a card."
#[test]
fn solemn_simulacrum_fetches_a_tapped_basic_and_draws_when_it_dies() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(4501, forest())
        .battlefield(0, &[island(), island(), island(), island(), mountain()])
        .hand(0, &[solemn_simulacrum(), lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let lib_before = library_size(&engine, p0);

    // Four Islands pay {4}; the Mountain is held back for the Bolt.
    tap_all_mana_but(&mut engine, p0, Some(mountain()));
    cast_with_floating(&mut engine, p0, solemn_simulacrum());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = engine.pending().clone() else {
        unreachable!("the search asks for its land")
    };
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![options[0]],
            },
        )
        .expect("the land came from the search");
    pass_until(&mut engine, stack_is_empty);
    let fetched = all_on_battlefield(&engine, p0, forest());
    assert_eq!(fetched.len(), 1, "a basic land arrived");
    assert!(
        is_tapped(&engine, fetched[0]),
        "\"put that card onto the battlefield tapped\""
    );
    assert_eq!(
        library_size(&engine, p0),
        lib_before - 1,
        "taken from the library"
    );

    // Now the Bolt, aimed at the Simulacrum: "when this creature dies".
    let golem = on_battlefield(&engine, p0, solemn_simulacrum()).expect("the Golem");
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();
    let lib_before = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![golem],
            },
        )
        .expect("the Bolt aims at the Golem");
    pass_until(&mut engine, stack_is_empty);
    assert!(
        in_graveyard(&engine, p0, solemn_simulacrum()).is_some(),
        "it died"
    );
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before - 1 + 1,
        "the Bolt left the hand and the death drew one card"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}

/// Solemn Simulacrum's enters trigger, resolving at the rules of `revision`
/// up to its first question.
fn entering(revision: u16) -> Engine<RegistryLookup> {
    let hand = [solemn_simulacrum(), lightning_bolt()];
    let mut e = lk::game_at(revision, SEED, &[], &[], &hand, &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Colorless, 4)]);
    cast_with_floating(&mut e, lk::P0, solemn_simulacrum());
    pass_until(&mut e, |e| !matches!(e.pending(), Pending::Priority { .. }));
    e
}

/// Bolts the Simulacrum and resolves its death trigger up to a question or
/// its end.
fn bolted(e: &mut Engine<RegistryLookup>) {
    let golem = lk::obj(e, lk::P0, solemn_simulacrum());
    lk::float(e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, lk::P0, lightning_bolt());
    lk::aim(e, &[golem], &[]);
    pass_until(e, |e| {
        !matches!(e.pending(), Pending::Priority { .. }) || stack_is_empty(e)
    });
}

/// Whether player 0 has searched a library so far.
fn searched(e: &Engine<RegistryLookup>) -> bool {
    e.state()
        .journal
        .entries()
        .iter()
        .any(|entry| matches!(entry.event, GameEvent::LibrarySearched { player: lk::P0 }))
}

/// "You may search": who declines has not searched the library, so no card of
/// it was seen and it is not shuffled. "You may draw a card": who declines
/// that draws nothing.
#[test]
fn solemn_simulacrum_asks_before_it_searches_and_before_it_draws() {
    for (yes, drawn) in [(false, 0), (true, 1)] {
        let mut e = entering(RULES_REVISION);
        let order = e.state().zones.list(ZoneLocation::Library(lk::P0)).to_vec();
        lk::yes_no(&mut e, false);
        lk::settle(&mut e);
        assert!(!searched(&e));
        assert_eq!(*e.state().zones.list(ZoneLocation::Library(lk::P0)), order);

        bolted(&mut e);
        let hand = lk::cards_in_hand(&e, lk::P0);
        lk::yes_no(&mut e, yes);
        lk::settle(&mut e);
        assert_eq!(lk::cards_in_hand(&e, lk::P0), hand + drawn);
    }
}

/// Below rules revision 6 neither was asked: the library was searched and
/// shuffled whatever its owner wanted, and the card was drawn.
#[test]
fn solemn_simulacrum_searched_and_drew_unasked_below_revision_6() {
    let mut e = entering(5);
    assert!(matches!(
        e.pending(),
        Pending::ChooseCards { min: 0, max: 1, .. }
    ));
    let order = e.state().zones.list(ZoneLocation::Library(lk::P0)).to_vec();
    e.apply(lk::P0, PlayerAction::ChooseObjects { objects: vec![] })
        .unwrap();
    lk::settle(&mut e);
    assert!(searched(&e));
    assert_ne!(*e.state().zones.list(ZoneLocation::Library(lk::P0)), order);

    let hand = lk::cards_in_hand(&e, lk::P0);
    bolted(&mut e);
    assert!(stack_is_empty(&e), "nothing was asked: {:?}", e.pending());
    assert_eq!(lk::cards_in_hand(&e, lk::P0), hand, "one cast, one drawn");
}
