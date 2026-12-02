//! Tests for `Liliana's Caress` (`a4aec0d6-13fa-4709-b1a9-2f483f032744`).
use super::*;

fn liliana_s_caress() -> CardIndex {
    card_index("a4aec0d6-13fa-4709-b1a9-2f483f032744")
}

#[test]
fn liliana_s_caress_drains_opponent_two_life_per_discarded_card() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(628, swamp())
        .battlefield(0, &[liliana_s_caress(), swamp(), swamp(), swamp()])
        .hand(0, &[mind_rot()])
        .hand(1, &[forest(), island(), swamp()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, mind_rot());
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards {
        player, options, ..
    } = engine.pending().clone()
    else {
        panic!("expected Mind Rot discard choice")
    };
    assert_eq!(player, p1);
    engine
        .apply(
            p1,
            PlayerAction::ChooseObjects {
                objects: options.into_iter().take(2).collect(),
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(w6_hand_count(&engine, p1), 1);
    assert_eq!(life_of(&engine, p1), 16);
}
