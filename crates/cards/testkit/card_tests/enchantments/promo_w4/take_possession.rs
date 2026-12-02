//! Behavioral test for `cards/enchantments/auras/mv_7/take_possession.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn take_possession() -> CardIndex {
    card_index("112df1e4-01aa-4e01-b56f-b5ae519c87fd")
}

#[test]
fn take_possession_has_split_second_and_gains_control_of_any_permanent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, island())
        .battlefield(
            0,
            &[
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
                island(),
            ],
        )
        .hand(0, &[take_possession()])
        .battlefield(1, &[sol_ring(), island(), island(), prodigal_sorcerer()])
        .hand(1, &[counterspell()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ring = on_battlefield(&engine, p1, sol_ring()).unwrap();
    let opp_island = on_battlefield(&engine, p1, island()).unwrap();

    // Cast Take Possession targeting opponent's noncreature permanent (Sol Ring).
    cast_from_hand(&mut engine, p0, take_possession());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ring],
                players: vec![],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();

    // With Take Possession on the stack, split second stops Counterspell and Prodigal Sorcerer,
    // while leaving mana abilities legal (CR 702.61b).
    let Pending::Priority { player, legal } = engine.pending().clone() else {
        panic!("expected P1 priority with split second spell on stack");
    };
    assert_eq!(player, p1);
    assert!(
        legal.castable.is_empty(),
        "split second forbids casting Counterspell"
    );
    let sorcerer = on_battlefield(&engine, p1, prodigal_sorcerer()).unwrap();
    assert!(
        !legal.abilities.iter().any(|&(src, _)| src == sorcerer),
        "split second forbids nonmana activated abilities"
    );
    assert!(
        legal.mana_abilities.contains(&opp_island),
        "mana abilities remain legal"
    );

    pass_until(&mut engine, stack_is_empty);
    assert_eq!(aura_kit::controller_of(&engine, ring), p0);
    assert_eq!(aura_kit::owner_of(&engine, ring), p1);
}
