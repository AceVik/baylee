//! `cards/creatures/mv_6/rhox.rs`, played.
//!
//! The first test plays the card as rules revision 0 plays it, its Partial
//! body (`COMPAT(rules_revision 1)`); the second plays revision 1, where it
//! may assign its combat damage as though it weren't blocked.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::ids::Defender;
use baylee_engine::choice::YesNoPrompt;

#[test]
fn rhox_regenerates_for_two_and_a_green() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .at_revision(0)
        .battlefield(
            0,
            &[
                card_index("f6f4c684-2915-4a58-9c4b-487387f7cf73"),
                forest(),
                forest(),
                forest(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let rhox = on_battlefield(
        &engine,
        p0,
        card_index("f6f4c684-2915-4a58-9c4b-487387f7cf73"),
    )
    .expect("Rhox");
    assert_eq!(pt(&engine, rhox), (5, 5));

    tap_all_mana(&mut engine, p0);
    raise_a_shield(&mut engine, p0, rhox, 0);
    kill(&mut engine, rhox);

    assert!(
        on_battlefield(
            &engine,
            p0,
            card_index("f6f4c684-2915-4a58-9c4b-487387f7cf73")
        )
        .is_some(),
        "Rhox survives destruction via regeneration shield"
    );
    assert!(
        engine
            .state()
            .object(rhox)
            .unwrap()
            .status
            .contains(Status::TAPPED),
        "regenerated Rhox is tapped"
    );
}

#[test]
fn rhox_can_assign_all_its_damage_to_the_defending_player_when_blocked() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let rhox = card_index("f6f4c684-2915-4a58-9c4b-487387f7cf73");
    let mut engine = Duel::new(SEED, forest())
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .battlefield(0, &[rhox])
        .battlefield(1, &[grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    let attacker = on_battlefield(&engine, p0, rhox).unwrap();
    let blocker = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(attacker, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(blocker, attacker)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::YesNo { .. })
    });
    assert!(matches!(
        engine.pending(),
        Pending::YesNo { player, prompt: YesNoPrompt::AssignDamageAsThoughUnblocked { attacker: offered }, .. }
            if *player == p0 && *offered == attacker
    ));
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    pass_until(&mut engine, |e| e.state().players[1].life == 15);
    assert_eq!(engine.state().object(blocker).unwrap().damage, 0);
    assert_eq!(engine.state().object(attacker).unwrap().damage, 2);
}
