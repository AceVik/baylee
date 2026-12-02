//! `cards/artifacts/.../implement_of_ferocity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn implement_of_ferocity() -> CardIndex {
    card_index("b92629c0-1619-4214-929f-4404992fabeb")
}

/// `{G}`, Sacrifice puts a `+1/+1` counter on target creature at sorcery
/// speed, and draws a card when Implement of Ferocity dies.
#[test]
fn implement_of_ferocity_adds_counter_at_sorcery_speed_and_draws_on_death() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[implement_of_ferocity(), gray_ogre(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let impl_obj =
        on_battlefield(&engine, p0, implement_of_ferocity()).expect("Implement on board");
    let ogre = on_battlefield(&engine, p0, gray_ogre()).expect("Gray Ogre on board");

    // Sorcery speed: not offered on opponent's turn.
    reach_their_main_phase(&mut engine, p1);
    engine.apply(p1, PlayerAction::PassPriority).unwrap();
    assert!(!ability_offered(&engine, impl_obj, 0));

    // Back on p0's main: activate {G}, Sacrifice -> +1/+1 counter and draw 1 card.
    assert!(walk_to_own_main(&mut engine, p0));
    let lib_before = library_size(&engine, p0);
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, implement_of_ferocity(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![ogre],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, ogre, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, ogre), (3, 3));
    assert_eq!(library_size(&engine, p0), lib_before - 1);
}
