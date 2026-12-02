//! `Arrow Volley Trap` — `{3}{W}{W}` instant — Trap.

#[allow(clippy::wildcard_imports)]
use super::*;

fn arrow_volley_trap() -> CardIndex {
    card_index("131dc114-cd48-43d9-93b3-88df85640e09")
}

/// Oracle: "If four or more creatures are attacking, you may pay {1}{W} rather than
/// pay this spell's mana cost. Arrow Volley Trap deals 5 damage divided as you choose
/// among any number of target attacking creatures."
#[test]
fn arrow_volley_trap_discounts_to_1w_at_four_attackers_and_divides_five_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[arrow_volley_trap()])
        .battlefield(0, &[plains(), plains(), plains(), plains()])
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
                index::CRAW_WURM,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Move to P1's combat. Before 4 creatures attack, Trap cost {1}{W} is unavailable.
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1
            && matches!(e.pending(), Pending::Priority { player, .. } if *player == p0)
    });
    let trap = in_hand(&engine, p0, arrow_volley_trap()).unwrap();
    let p0_plains = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| {
        id == p0_plains[0] || id == p0_plains[1]
    });
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority");
    };
    assert!(
        !legal.castable.contains(&trap),
        "only 2 mana available and fewer than 4 attackers"
    );

    // P1 attacks with all 4 creatures.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let attackers_p1: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p1 && o.characteristics().types.contains(TypeSet::CREATURE)
            })
        })
        .collect();
    assert_eq!(attackers_p1.len(), 4);
    let bears: Vec<ObjectId> = attackers_p1
        .iter()
        .copied()
        .filter(|&id| pt(&engine, id) == (2, 2))
        .collect();
    let giant = attackers_p1
        .iter()
        .copied()
        .find(|&id| pt(&engine, id) == (3, 3))
        .unwrap();
    let wurm = attackers_p1
        .iter()
        .copied()
        .find(|&id| pt(&engine, id) == (6, 4))
        .unwrap();

    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: attackers_p1
                    .iter()
                    .map(|&id| (id, Defender::Player(p0)))
                    .collect(),
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    tap_all_mana(&mut engine, p0);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority after attackers");
    };
    assert!(
        legal.castable.contains(&trap),
        "with 4 attacking creatures, Trap cost {{1}}{{W}} makes it castable off 2 Plains"
    );

    engine
        .apply(p0, PlayerAction::CastSpell { card: trap })
        .unwrap();
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let alt = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Alternative(0)))
            .expect("Trap alternative cost offered");
        engine.apply(p0, PlayerAction::ChooseMode(alt)).unwrap();
    }

    // Divide 5 damage: 2 to bear[0], 2 to bear[1], 1 to Hill Giant (leaving Craw Wurm at 0).
    let chosen_targets = vec![bears[0], bears[1], giant];
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: chosen_targets,
                players: vec![],
            },
        )
        .unwrap();
    for share in [2_u32, 2] {
        assert!(matches!(
            engine.pending(),
            Pending::ChooseNumber {
                reason: baylee_engine::choice::NumberPrompt::DivideDamage { .. },
                ..
            }
        ));
        engine.apply(p0, PlayerAction::ChooseNumber(share)).unwrap();
    }

    pass_until(&mut engine, stack_is_empty);

    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears[0]),
        Zone::Graveyard
    );
    assert_eq!(
        partials_w1b_kit::zone_of(&engine, bears[1]),
        Zone::Graveyard
    );
    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Battlefield);
    assert_eq!(partials_w1b_kit::damage_on(&engine, giant), 1);
    assert_eq!(partials_w1b_kit::damage_on(&engine, wurm), 0);
}

/// With only 3 attackers, Trap discount is NOT unlocked: 2 mana cannot cast it,
/// while full {3}{W}{W} works normally.
#[test]
fn arrow_volley_trap_requires_four_attackers_for_discount() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .hand(0, &[arrow_volley_trap()])
        .battlefield(0, &[plains(), plains(), plains(), plains(), plains()])
        .battlefield(
            1,
            &[
                index::GRIZZLY_BEARS,
                index::GRIZZLY_BEARS,
                index::HILL_GIANT,
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    let attackers_p1: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p1 && o.characteristics().types.contains(TypeSet::CREATURE)
            })
        })
        .collect();
    let giant = attackers_p1
        .iter()
        .copied()
        .find(|&id| pt(&engine, id) == (3, 3))
        .unwrap();
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: attackers_p1
                    .iter()
                    .map(|&id| (id, Defender::Player(p0)))
                    .collect(),
            },
        )
        .unwrap();

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    // Float two Plains first: with only {W}{W} floating and 3 attackers, Trap is NOT castable.
    let trap = in_hand(&engine, p0, arrow_volley_trap()).unwrap();
    for _ in 0..2 {
        crate::card_tests::instants::float_one_mana(&mut engine, p0);
    }
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p0 priority");
    };
    assert!(
        !legal.castable.contains(&trap),
        "with only 3 attackers, Trap cost {{1}}{{W}} is locked"
    );

    // Tap remaining 3 Plains to pay full {3}{W}{W} and verify Alternative(0) is not offered.
    tap_all_mana(&mut engine, p0);
    let spell_mode_has_alt = {
        engine
            .apply(p0, PlayerAction::CastSpell { card: trap })
            .unwrap();
        match engine.pending().clone() {
            Pending::ChooseCastMode { options, .. } => options
                .iter()
                .any(|o| matches!(o.kind, CastModeKind::Alternative(0))),
            _ => false,
        }
    };
    assert!(
        !spell_mode_has_alt,
        "Trap alternative cost must NOT be offered when only 3 creatures attack"
    );
    // Assign all 5 damage to single target Hill Giant, killing it.
    if let Pending::ChooseCastMode { options, .. } = engine.pending().clone() {
        let normal = options
            .iter()
            .position(|o| matches!(o.kind, CastModeKind::Normal))
            .unwrap();
        engine.apply(p0, PlayerAction::ChooseMode(normal)).unwrap();
    }
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![giant],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(partials_w1b_kit::zone_of(&engine, giant), Zone::Graveyard);
}
