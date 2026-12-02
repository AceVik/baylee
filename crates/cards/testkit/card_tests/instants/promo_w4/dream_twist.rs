//! `cards/instants/mv_1/dream_twist.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "d569d969-ce39-4314-b5f0-76b45f5c4c7f"
fn dream_twist() -> CardIndex {
    card_index("d569d969-ce39-4314-b5f0-76b45f5c4c7f")
}

/// Dream Twist (`{U}`, Flashback `{1}{U}`): mills three cards from target
/// player's library when cast from hand, and again via Flashback before exiling
/// itself.
#[test]
fn dream_twist_mills_three_from_hand_and_via_flashback() {
    let mut engine = lk::game(SEED, &[], &[], &[dream_twist()], &[]);
    let p1_lib = library_size(&engine, P1);
    let p0_lib = library_size(&engine, P0);

    // Cast from hand targeting P1.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut engine, P0, dream_twist());
    engine.apply(P0, PlayerAction::ChoosePlayer(P1)).unwrap();
    lk::settle(&mut engine);

    assert_eq!(library_size(&engine, P1), p1_lib - 3);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(P1)).len(),
        3
    );

    // Cast via Flashback ({1}{U}) targeting P0 -> mills 3, exiles Dream Twist.
    let gy_card = in_graveyard(&engine, P0, dream_twist()).expect("in graveyard");
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 2)]);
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
    engine.apply(P0, PlayerAction::ChoosePlayer(P0)).unwrap();
    lk::settle(&mut engine);

    assert_eq!(library_size(&engine, P0), p0_lib - 3);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Graveyard(P0)).len(),
        3
    );
    assert_eq!(lk::zone_of(&engine, gy_card), Zone::Exile);
}
