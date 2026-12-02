//! `cards/artifacts/.../vessel_of_endless_rest.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn vessel_of_endless_rest() -> CardIndex {
    card_index("8031285b-2add-42da-aa97-03c3f2fff226")
}

/// ETB puts target card from any graveyard on the bottom of its owner's
/// library, and `{T}` adds one mana of any color.
#[test]
fn vessel_of_endless_rest_tucks_graveyard_card_and_taps_for_any_color() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[plains(), plains(), plains()])
        .hand(0, &[vessel_of_endless_rest()])
        .hand(1, &[hill_giant()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let opp_giant = hand_to_graveyard(&mut engine, p1, hill_giant());
    assert_eq!(
        engine.state().object(opp_giant).unwrap().zone,
        Zone::Graveyard
    );
    let p1_lib_before = library_size(&engine, p1);

    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, vessel_of_endless_rest());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![opp_giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        engine.state().object(opp_giant).unwrap().zone,
        Zone::Library
    );
    assert_eq!(library_size(&engine, p1), p1_lib_before + 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Library(p1))[0],
        opp_giant
    );

    // Mana ability {T}: any color.
    activate(&mut engine, p0, vessel_of_endless_rest(), 1);
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Green))
        .unwrap();
    assert_eq!(
        engine.state().players[0]
            .mana_pool
            .available(ManaColor::Green),
        1
    );
}
