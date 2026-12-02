//! `Cloudshift` — `{W}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cloudshift() -> CardIndex {
    card_index("6879f5ce-7a1b-4606-bad1-885779b0d456")
}

/// Oracle: "Exile target creature you control, then return that card to the
/// battlefield under your control."
#[test]
fn cloudshift_blinks_your_creature_untapped_and_keeps_stolen_creature_under_your_control() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let act_of_aggression = card_index("9d7624ea-ffff-470b-928b-bbac66ddbd1c");
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[act_of_aggression, cloudshift()])
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // Steal P1's Hill Giant until end of turn, attack to tap it, then Cloudshift it.
    // Paying {3}{R}{R} from 4 Plains + 2 Mountains leaves 1 {W} floating for Cloudshift.
    let p0_plains = all_on_battlefield(&engine, p0, plains());
    let p0_mtns = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| {
        p0_plains[..3].contains(&id) || p0_mtns.contains(&id)
    });
    cast_with_floating(&mut engine, p0, act_of_aggression);
    partials_w1b_kit::drive(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo {
                prompt: YesNoPrompt::PayLife { .. },
                ..
            } => Some(PlayerAction::YesNo(false)),
            Pending::ChooseTargets { .. } => Some(PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            }),
            _ => None,
        },
    );
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::controller_of(&engine, giant), p0);

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert!(is_tapped(&engine, giant));

    // Cast Cloudshift targeting stolen tapped Hill Giant: returns untapped as a new object under P0's control.
    cast_from_hand(&mut engine, p0, cloudshift());
    aim_at(&mut engine, p0, giant);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Battlefield);
    assert!(
        !is_tapped(&engine, giant),
        "blinked creature enters untapped"
    );
    assert_eq!(partials_w1b_kit::controller_of(&engine, giant), p0);

    // Even after cleanup and P1's turn, Cloudshift returned it under P0's control permanently.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(partials_w1b_kit::controller_of(&engine, giant), p0);
}
