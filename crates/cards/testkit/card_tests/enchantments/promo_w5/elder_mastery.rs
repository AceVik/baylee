//! Tests for `Elder Mastery` (`f99f44b4-a88f-403b-bbc8-bf1a45557124`).
use super::*;

fn elder_mastery() -> CardIndex {
    card_index("f99f44b4-a88f-403b-bbc8-bf1a45557124")
}

#[test]
fn elder_mastery_buffs_grants_flying_and_forces_discard_two_on_damage() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(522, island())
        .battlefield(
            0,
            &[
                island(),
                swamp(),
                mountain(),
                mountain(),
                sol_ring(),
                prodigal_sorcerer(),
            ],
        )
        .hand(0, &[elder_mastery()])
        .hand(1, &[forest(), island(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p0, prodigal_sorcerer()).unwrap();
    w5_cast_aura(&mut engine, p0, elder_mastery(), tim);
    assert_eq!(pt(&engine, tim), (4, 4));
    assert!(keywords(&engine, tim).contains(KeywordSet::FLYING));

    activate(&mut engine, p0, prodigal_sorcerer(), 0);
    w5_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player,
        options,
        min,
        max,
        ..
    } = engine.pending().clone()
    else {
        panic!("expected discard ChooseCards prompt")
    };
    assert_eq!(player, p1);
    assert_eq!((min, max), (2, 2));
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: options.into_iter().take(2).collect(),
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 19);
    assert_eq!(hand_count(&engine, p1), 1);
}
