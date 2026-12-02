//! `Cerulean Wisps` — `{U}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cerulean_wisps() -> CardIndex {
    card_index("a6605c50-558e-417c-8c75-6c45b06d6e13")
}

/// Oracle: "Target creature becomes blue until end of turn. Untap that creature.
/// Draw a card."
#[test]
fn cerulean_wisps_turns_target_blue_untaps_it_and_draws_until_eot() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .hand(0, &[cerulean_wisps()])
        .battlefield(0, &[island(), index::GRIZZLY_BEARS])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    // Attack with Grizzly Bears so it becomes tapped, then cast Cerulean Wisps in second main.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert!(is_tapped(&engine, bears));
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, bears),
        ColorSet::of(Color::Green)
    );
    let lib_before = library_size(&engine, p0);
    let hand_before = engine.state().zones.list(ZoneLocation::Hand(p0)).len();

    cast_from_hand(&mut engine, p0, cerulean_wisps());
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(!is_tapped(&engine, bears), "target creature was untapped");
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, bears),
        ColorSet::of(Color::Blue),
        "target became blue replacing green"
    );
    assert_eq!(library_size(&engine, p0), lib_before - 1);
    assert_eq!(
        engine.state().zones.list(ZoneLocation::Hand(p0)).len(),
        hand_before,
        "spent 1 card and drew 1 card"
    );

    reach_their_main_phase(&mut engine, p1);
    assert_eq!(
        partials_w1b_kit::colors_of(&engine, bears),
        ColorSet::of(Color::Green),
        "color change wore off at end of turn"
    );
}
