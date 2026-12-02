//! Behavioral test for `cards/enchantments/mv_3/pyromancer_s_swath.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn pyromancer_s_swath() -> CardIndex {
    card_index("9931a999-ee1b-465b-a912-9f4697a01014")
}

#[test]
fn pyromancer_s_swath_adds_two_to_instant_sorcery_damage_and_discards_each_end_step() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[pyromancer_s_swath(), mountain(), grizzly_bears()])
        .hand(0, &[shock(), plains()])
        .battlefield(1, &[island()])
        .hand(1, &[unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Shock deals 2 + 2 = 4 damage; combat damage from Bears deals only 2.
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, shock());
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
    assert_eq!(life_of(&engine, p1), 16, "Shock dealt 2 + 2 = 4 damage");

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
    next_turn_main(&mut engine, p1);
    assert_eq!(life_of(&engine, p1), 14, "creature combat damage stayed 2");
    assert_eq!(
        hand_count(&engine, p0),
        0,
        "Plains discarded at P0's end step"
    );

    // 2. P1 bounces Bears into P0's hand on P1's turn; P1's end step discards it before Turn 3 draw.
    cast_from_hand(&mut engine, p1, unsummon());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(hand_count(&engine, p0), 1);

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3 && e.state().turn.step == Step::Upkeep
    });
    assert_eq!(
        hand_count(&engine, p0),
        0,
        "P1's end step also discards P0's hand"
    );
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
}
