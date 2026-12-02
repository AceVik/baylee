//! Behavioral test for `cards/enchantments/kindred/mv_3/faerie_tauntings.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn faerie_tauntings() -> CardIndex {
    card_index("5c5d1a62-3b83-4812-82bb-d95b39b990b4")
}

#[test]
fn faerie_tauntings_drains_opponents_only_when_you_cast_on_their_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(0, &[faerie_tauntings(), mountain(), mountain()])
        .hand(0, &[shock(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // 1. Casting Shock on P0's own turn does not trigger Faerie Tauntings.
    let first_mtn = all_on_battlefield(&engine, p0, mountain())[0];
    tap_mana_where(&mut engine, p0, |id| id == first_mtn);
    cast_with_floating(&mut engine, p0, shock());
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
    assert_eq!(
        life_of(&engine, p1),
        18,
        "your turn cast: only Shock's 2 damage"
    );

    // 2. Casting Shock on P1's turn triggers Faerie Tauntings -> P1 loses 1 more life.
    next_turn_main(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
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
    pass_until(&mut engine, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
    });
    if matches!(engine.pending(), Pending::YesNo { .. }) {
        engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(
        life_of(&engine, p1),
        15,
        "Shock 2 + Faerie Tauntings 1 = 3 total"
    );
}
