//! Behavioral test for `cards/enchantments/snow/mv_3/cover_of_winter.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cover_of_winter() -> CardIndex {
    card_index("f85a157f-d7ec-4e61-97df-2ca851b6c666")
}

#[test]
fn cover_of_winter_prevents_combat_damage_per_age_counter_but_not_noncombat_damage() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, snow_covered_plains())
        .battlefield(0, &[cover_of_winter(), snow_covered_plains()])
        .battlefield(1, &[earth_elemental(), prodigal_sorcerer(), mountain()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let cover = on_battlefield(&engine, p0, cover_of_winter()).unwrap();
    tap_mana_where(&mut engine, p0, |_| true);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: cover,
                ability_index: 2,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(age_counters(&engine, cover), 1);

    let elemental = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p1),
    );
    engine
        .apply(
            p1,
            PlayerAction::DeclareAttackers {
                attackers: vec![(elemental, Defender::Player(p0))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.active == p1 && e.state().turn.phase == Phase::PostCombatMain
    });
    assert_eq!(
        life_of(&engine, p0),
        17,
        "4 combat damage minus 1 prevented = 3"
    );

    let sorcerer = on_battlefield(&engine, p1, prodigal_sorcerer()).unwrap();
    let ping = granted_ability_on(&engine, sorcerer).unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ActivateAbility {
                source: sorcerer,
                ability_index: ping,
            },
        )
        .unwrap();
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    cast_from_hand(&mut engine, p1, shock());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p0],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(
        life_of(&engine, p0),
        14,
        "noncombat creature and spell damage are not prevented"
    );
}

#[test]
fn cover_of_winter_enforces_cumulative_upkeep_snow() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, snow_covered_plains())
        .battlefield(
            0,
            &[
                cover_of_winter(),
                snow_covered_plains(),
                snow_covered_plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    let cover = on_battlefield(&engine, p0, cover_of_winter()).unwrap();

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(age_counters(&engine, cover), 1);
    assert!(on_battlefield(&engine, p0, cover_of_winter()).is_some());

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5 && matches!(e.pending(), Pending::YesNo { .. })
    });
    answer_may_pay(&mut engine, p0, false);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, cover_of_winter()).is_some());
}
