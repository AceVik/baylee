//! `cards/2000/src/inv/collective_restraint.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn collective_restraint() -> CardIndex {
    card_index("51f561db-ca7f-4661-bc04-99b8af02b8c9")
}

/// `Collective Restraint` ({3}{U}, Enchantment):
/// Domain — Creatures can't attack you unless their controller pays {X} per
/// attacker, where X is the number of basic land types among lands you control.
#[test]
fn collective_restraint_taxes_attackers_by_basic_land_type_count() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[collective_restraint(), plains(), island(), island(), forest()],
        )
        .battlefield(
            1,
            &[
                grizzly_bears(),
                gray_ogre(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1)
    });

    // Domain = 3 (Plains, Island, Forest): two attackers require {6}, out of reach of 4 Mountains.
    assert!(
        engine
            .apply(
                p1,
                PlayerAction::DeclareAttackers {
                    attackers: vec![
                        (bears, Defender::Player(p0)),
                        (ogre, Defender::Player(p0)),
                    ],
                },
            )
            .is_err()
    );

    // One attacker costs {3}: accepted and asks P1 to pay in the attack-tax mana window.
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p0))],
            },
        )
        .unwrap();
    assert!(engine.payment_window().is_some());
    tap_all_mana(&mut engine, p1);
    if engine.payment_window().is_some() {
        engine.apply(p1, PlayerAction::PassPriority).unwrap();
    }
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p0), 18);
}

/// With zero basic land types among lands you control (e.g., `Darksteel Citadel`),
/// the attack tax is {0} and opponents can attack freely with zero mana.
#[test]
fn collective_restraint_with_zero_basic_land_types_imposes_no_tax() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[collective_restraint(), darksteel_citadel()])
        .battlefield(1, &[grizzly_bears(), gray_ogre()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);
    reach_their_main_phase(&mut engine, p1);

    let bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    let ogre = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1)
    });
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (bears, Defender::Player(p0)),
                    (ogre, Defender::Player(p0)),
                ],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseBlockers { .. })
    });
    engine
        .apply(p0, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });
    assert_eq!(life_of(&engine, p0), 16);
}
