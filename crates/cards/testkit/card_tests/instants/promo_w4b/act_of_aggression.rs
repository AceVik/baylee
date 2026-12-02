//! `Act of Aggression` — `{3}{R/P}{R/P}` instant.

#[allow(clippy::wildcard_imports)]
use super::*;

fn act_of_aggression() -> CardIndex {
    card_index("9d7624ea-ffff-470b-928b-bbac66ddbd1c")
}

/// Oracle: "Gain control of target creature an opponent controls until end of turn.
/// Untap that creature. It gains haste until end of turn."
#[test]
fn act_of_aggression_steals_tapped_opposing_creature_with_life_payments_untaps_and_returns_at_eot()
{
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .hand(0, &[act_of_aggression()])
        .battlefield(0, &[plains(), plains(), plains(), index::ELITE_VANGUARD])
        .battlefield(1, &[index::HILL_GIANT])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let own_vanguard = on_battlefield(&engine, p0, index::ELITE_VANGUARD).unwrap();
    let giant = on_battlefield(&engine, p1, index::HILL_GIANT).unwrap();

    // P1 attacks with Hill Giant so it becomes tapped on P1's turn.
    reach_their_main_phase(&mut engine, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(giant, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(life_of(&engine, p0), 17);
    assert!(is_tapped(&engine, giant));

    // Advance to P0's main phase. With only 3 Plains (no {R}), pay 4 life for {R/P}{R/P}.
    partials_w1b_kit::walk_to_next_own_main(&mut engine, p0);
    let mut saw_options = Vec::new();
    tap_all_mana(&mut engine, p0);
    let card_hand = in_hand(&engine, p0, act_of_aggression()).unwrap();
    engine
        .apply(p0, PlayerAction::CastSpell { card: card_hand })
        .unwrap();
    partials_w1b_kit::drive(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::YesNo {
                prompt: YesNoPrompt::PayLife { .. },
                ..
            } => Some(PlayerAction::YesNo(true)),
            Pending::ChooseTargets { options, .. } => {
                saw_options = options.clone();
                Some(PlayerAction::ChooseTargets {
                    objects: vec![giant],
                    players: vec![],
                })
            }
            _ => None,
        },
    );
    pass_until(&mut engine, stack_is_empty);

    assert!(saw_options.contains(&giant));
    assert!(
        !saw_options.contains(&own_vanguard),
        "only creatures an opponent controls are legal targets"
    );
    assert_eq!(life_of(&engine, p0), 13, "paid 4 life for two {{R/P}}");
    assert_eq!(partials_w1b_kit::controller_of(&engine, giant), p0);
    assert!(!is_tapped(&engine, giant), "stolen creature untapped");
    assert!(keywords(&engine, giant).contains(KeywordSet::HASTE));

    // Stolen Hill Giant can immediately attack P1 thanks to haste.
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
    assert_eq!(life_of(&engine, p1), 17);

    // Control returns to P1 at end of turn and haste wears off.
    reach_their_main_phase(&mut engine, p1);
    assert_eq!(partials_w1b_kit::controller_of(&engine, giant), p1);
    assert!(!keywords(&engine, giant).contains(KeywordSet::HASTE));
}
