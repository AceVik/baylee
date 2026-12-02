//! `cards/sorceries/promo_w4/gaze_of_justice.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_core::generated::index;

// oracle_id = "07c7e4d4-6452-437b-9f17-b0ec1fd9f702"
fn gaze_of_justice() -> CardIndex {
    card_index("07c7e4d4-6452-437b-9f17-b0ec1fd9f702")
}

/// `Gaze of Justice` (`{W}`, Flashback `{5}{W}`): requires tapping three
/// untapped white creatures you control as an additional cost both when cast
/// from hand and when flashed back, exiling target creature.
#[test]
fn gaze_of_justice_taps_three_white_creatures_for_cast_and_flashback() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
                index::SAVANNAH_LIONS,
                index::SAVANNAH_LIONS,
                index::SAVANNAH_LIONS,
                index::GRIZZLY_BEARS,
            ],
        )
        .battlefield(1, &[fangren_hunter(), index::HILL_GIANT])
        .hand(0, &[gaze_of_justice()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_plains = all_on_battlefield(&engine, p0, plains());
    let lions = all_on_battlefield(&engine, p0, index::SAVANNAH_LIONS);
    let bears = on_battlefield(&engine, p0, index::GRIZZLY_BEARS).unwrap();
    let hunter = on_battlefield(&engine, p1, fangren_hunter()).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // 1. Cast from hand for {W} + tap three white creatures.
    tap_mana_where(&mut engine, p0, |id| id == p0_plains[0]);
    cast_with_floating(&mut engine, p0, gaze_of_justice());
    let mut to_tap = lions.clone().into_iter();
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseTargets { .. } => {
                let _ = aim_at(&mut engine, p0, hunter);
            }
            Pending::ChooseCards { options, .. } => {
                assert!(
                    !options.contains(&bears),
                    "nonwhite Grizzly Bears cannot pay Gaze of Justice's tap cost"
                );
                let lion = to_tap.next().expect("3 white creatures tapped");
                assert!(options.contains(&lion));
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![lion],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    assert!(to_tap.next().is_none(), "all 3 white creatures were tapped");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(hunter).unwrap().zone, Zone::Exile);
    for &lion in &lions {
        assert!(is_tapped(&engine, lion));
    }

    // With all 3 white creatures tapped, Flashback cannot be cast even with 6 Plains untapped.
    let buried_gaze = in_graveyard(&engine, p0, gaze_of_justice()).unwrap();
    tap_all_mana(&mut engine, p0);
    assert!(
        !priority_offer(&engine).castable.contains(&buried_gaze),
        "Flashback still requires tapping 3 untapped white creatures"
    );

    // 2. Next P0 turn: lands and Lions untap -> Flashback for {5}{W} + tap 3 white creatures.
    reach_their_main_phase(&mut engine, p1);
    assert!(walk_to_own_main(&mut engine, p0));
    tap_mana_where(&mut engine, p0, |id| p0_plains[..6].contains(&id));
    engine
        .apply(p0, PlayerAction::CastSpell { card: buried_gaze })
        .unwrap();

    let mut to_tap_fb = lions.clone().into_iter();
    for _ in 0..8 {
        match engine.pending().clone() {
            Pending::ChooseCastMode { .. } => {
                let fb = choose_cast_kind(&engine, CastModeKind::Flashback);
                engine.apply(p0, PlayerAction::ChooseMode(fb)).unwrap();
            }
            Pending::ChooseTargets { .. } => {
                let _ = aim_at(&mut engine, p0, giant);
            }
            Pending::ChooseCards { options, .. } => {
                let lion = to_tap_fb
                    .next()
                    .expect("3 white creatures tapped for flashback");
                assert!(options.contains(&lion));
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![lion],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    assert!(to_tap_fb.next().is_none());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(engine.state().object(giant).unwrap().zone, Zone::Exile);
    assert_eq!(
        engine.state().object(buried_gaze).unwrap().zone,
        Zone::Exile,
        "flashed-back Gaze of Justice is exiled"
    );
}
