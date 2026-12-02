//! Behavioral test for `cards/enchantments/auras/mv_2/spirit_loop.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn spirit_loop() -> CardIndex {
    card_index("6edf5767-10d3-40b0-bfce-daa8633888f6")
}

#[test]
fn spirit_loop_enchants_only_yours_gains_life_on_damage_and_recurs_to_hand() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                plains(),
                plains(),
                plains(),
                plains(),
                mountain(),
                prodigal_sorcerer(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[spirit_loop(), spirit_loop(), lightning_bolt()])
        .battlefield(1, &[serra_angel()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let sorcerer = on_battlefield(&engine, p0, prodigal_sorcerer()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let opp_angel = on_battlefield(&engine, p1, serra_angel()).unwrap();

    for land in &all_on_battlefield(&engine, p0, plains())[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *land })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, spirit_loop());
    let Pending::ChooseTargets { options, .. } = engine.pending().clone() else {
        panic!("expected Spirit Loop target prompt");
    };
    assert!(
        !options.contains(&opp_angel),
        "cannot enchant opponent's creature"
    );
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![sorcerer],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let ping = granted_ability_on(&engine, sorcerer).unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: sorcerer,
                ability_index: ping,
            },
        )
        .unwrap();
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 21);

    let p0_plains = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| p0_plains[2..4].contains(&id));
    cast_with_floating(&mut engine, p0, spirit_loop());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == p0),
    );
    engine
        .apply(
            p0,
            PlayerAction::DeclareAttackers {
                attackers: vec![(bears, Defender::Player(p1))],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| e.state().turn.phase == Phase::SecondMain);
    assert_eq!(life_of(&engine, p0), 23);

    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![sorcerer],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p0, spirit_loop()).is_some());
}
