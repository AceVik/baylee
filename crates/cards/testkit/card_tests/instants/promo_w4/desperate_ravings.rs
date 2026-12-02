//! `cards/instants/mv_2/desperate_ravings.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

const P0: PlayerId = PlayerId::new(0);

// oracle_id = "8b96c334-82c7-4511-805e-f04c27514d7c"
fn desperate_ravings() -> CardIndex {
    card_index("8b96c334-82c7-4511-805e-f04c27514d7c")
}

/// Desperate Ravings (`{1}{R}`, Flashback `{2}{U}`): draws two cards and
/// discards a card at random; can then be flashed back from the graveyard for
/// `{2}{U}` and exiled on resolution.
#[test]
fn desperate_ravings_draws_two_discards_random_and_flashes_back() {
    let mut engine = lk::game(SEED, &[], &[], &[desperate_ravings()], &[]);
    let lib_before = library_size(&engine, P0);

    // Cast from hand: -1 spell +2 drawn -1 discarded randomly = hand size 1, gy size 2.
    lk::float(&mut engine, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut engine, P0, desperate_ravings());
    lk::settle(&mut engine);

    assert_eq!(library_size(&engine, P0), lib_before - 2);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(P0)).len(), 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(P0)).len(),
        2,
        "Ravings plus 1 randomly discarded card in graveyard"
    );

    // Flashback from graveyard for {2}{U}: draws 2, discards 1 at random, exiles Ravings.
    let gy_card = in_graveyard(&engine, P0, desperate_ravings()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    engine
        .apply(P0, PlayerAction::CastSpell { card: gy_card })
        .expect("cast via Flashback");
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let fb = options
            .iter()
            .find(|o| o.kind == CastModeKind::Flashback)
            .expect("Flashback offered");
        engine
            .apply(
                P0,
                PlayerAction::ChooseMode(usize::try_from(fb.index).unwrap()),
            )
            .unwrap();
    }
    lk::settle(&mut engine);

    assert_eq!(library_size(&engine, P0), lib_before - 4);
    assert_eq!(engine.state().zones.list(ZoneLocation::Hand(P0)).len(), 2);
    assert_eq!(
        lk::zone_of(&engine, gy_card),
        Zone::Exile,
        "Flashback exiles Desperate Ravings on resolution"
    );
}
