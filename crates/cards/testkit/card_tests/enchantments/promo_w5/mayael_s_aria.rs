//! Tests for `Mayael's Aria` (`6cb9ca93-e0bb-4758-bf0d-c9a8fce5f11f`).
use super::*;

fn mayael_s_aria() -> CardIndex {
    card_index("6cb9ca93-e0bb-4758-bf0d-c9a8fce5f11f")
}

#[test]
fn mayael_s_aria_puts_counters_at_five_and_gains_life_at_ten() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(532, forest())
        .battlefield(
            0,
            &[
                mayael_s_aria(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
                moss_kami(),
            ],
        )
        .hand(0, &[mythic_proportions()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let kami = on_battlefield(&engine, p0, moss_kami()).unwrap();

    // First upkeep with 5/5: counters only, no 10 life gained.
    w5_advance_to_turn_main(&mut engine, 3, p0);
    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 1);
    assert_eq!(counters_on(&engine, kami, CounterKind::P1P1), 1);
    assert_eq!(life_of(&engine, p0), 20);
    assert!(engine.state().game_end.is_none());

    // Reach 14/14 with Mythic Proportions (+8/+8): gain 10 life, still not 20+.
    w5_cast_aura(&mut engine, p0, mythic_proportions(), kami);
    w5_advance_to_turn_main(&mut engine, 5, p0);
    assert_eq!(counters_on(&engine, bears, CounterKind::P1P1), 2);
    assert_eq!(counters_on(&engine, kami, CounterKind::P1P1), 2);
    assert_eq!(life_of(&engine, p0), 30);
    assert!(engine.state().game_end.is_none());
}

#[test]
fn mayael_s_aria_wins_game_with_twenty_power_creature() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(533, forest())
        .battlefield(
            0,
            &[
                mayael_s_aria(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                forest(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[colossification()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    w5_cast_aura(&mut engine, p0, colossification(), bears);
    assert_eq!(pt(&engine, bears), (22, 22));

    pass_until(&mut engine, |e| e.state().game_end.is_some());
    assert!(
        engine
            .state()
            .game_end
            .is_some_and(|r| r.winner == Some(baylee_engine::win::Victor::Player(p0)))
    );
}
