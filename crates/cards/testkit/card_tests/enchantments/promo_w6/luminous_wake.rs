//! Tests for `Luminous Wake` (`950e345d-455e-4bd4-be8e-bc3381ac3050`).
use super::*;

fn luminous_wake() -> CardIndex {
    card_index("950e345d-455e-4bd4-be8e-bc3381ac3050")
}

#[test]
fn luminous_wake_gains_four_on_attack_and_block() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(629, plains())
        .battlefield(0, &[plains(), plains(), plains(), moss_kami()])
        .battlefield(1, &[grizzly_bears()])
        .hand(0, &[luminous_wake()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let kami = on_battlefield(&engine, p0, moss_kami()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();
    w6_cast_aura(&mut engine, p0, luminous_wake(), kami);

    // Gains 4 on attack.
    attack_with_all(&mut engine, &[kami], p1);
    assert_eq!(life_of(&engine, p0), 24);
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    w6_advance_to_turn_main(&mut engine, 4, p1);
    attack_with_all(&mut engine, &[opp_bears], p0);
    engine
        .apply(
            p0,
            PlayerAction::DeclareBlockers {
                blockers: vec![(kami, opp_bears)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 28);
}
