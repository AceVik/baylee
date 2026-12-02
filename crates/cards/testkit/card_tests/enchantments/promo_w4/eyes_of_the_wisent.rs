//! Behavioral test for `cards/enchantments/kindred/mv_2/eyes_of_the_wisent.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn eyes_of_the_wisent() -> CardIndex {
    card_index("3c59ab03-8744-4148-be06-eb1b0147f2cc")
}

#[test]
fn eyes_of_the_wisent_creates_elemental_only_on_opponent_blue_spell_during_your_turn() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[eyes_of_the_wisent(), grizzly_bears()])
        .battlefield(1, &[island(), island(), mountain()])
        .hand(1, &[unsummon(), lightning_bolt(), unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();

    // P1 casts non-blue Lightning Bolt during P0's turn -> does not trigger.
    cast_from_hand(&mut engine, p1, lightning_bolt());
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
    assert!(
        tokens_of(&engine, p0).is_empty(),
        "non-blue spell does not trigger Eyes"
    );

    // P1 casts blue Unsummon during P0's turn -> triggers 4/4 Elemental creation.
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p1),
    );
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
    pass_until(&mut engine, |e| {
        stack_is_empty(e) || matches!(e.pending(), Pending::YesNo { .. })
    });
    if matches!(engine.pending(), Pending::YesNo { .. }) {
        engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    let tokens = tokens_of(&engine, p0);
    assert_eq!(
        tokens.len(),
        1,
        "opponent casting blue spell on your turn makes 4/4 Elemental"
    );
    assert_eq!(pt(&engine, tokens[0]), (4, 4));

    // P1 casts blue Unsummon during P1's own turn -> condition YourTurn false -> no token.
    next_turn_main(&mut engine, p1);
    cast_from_hand(&mut engine, p1, unsummon());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![tokens[0]],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        tokens_of(&engine, p0).is_empty(),
        "blue spell on opponent's turn does not trigger"
    );
}
