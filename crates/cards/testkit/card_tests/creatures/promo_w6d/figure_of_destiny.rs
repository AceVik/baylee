//! Behavioral tests for Figure of Destiny.

#[allow(clippy::wildcard_imports)]
use super::*;

fn figure_of_destiny() -> CardIndex {
    card_index("cd51cc2d-0d39-4aba-b0ea-70e8118149bc")
}

#[test]
fn figure_of_destiny_progresses_in_stages_only() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                figure_of_destiny(),
                plains(),
                plains(),
                plains(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let fig = on_battlefield(&engine, p0, figure_of_destiny()).expect("figure on board");
    assert_eq!(pt(&engine, fig), (1, 1));

    // Ability 1 ({R/W}^3) before becoming a Spirit does nothing.
    let lands: Vec<ObjectId> = engine
        .state()
        .zones
        .list(ZoneLocation::Battlefield)
        .iter()
        .copied()
        .filter(|&id| id != fig)
        .collect();
    for &land in &lands[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    activate(&mut engine, p0, figure_of_destiny(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, fig), (1, 1));

    // Ability 0 ({R/W}) -> 2/2 Spirit.
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: lands[3] })
        .unwrap();
    activate(&mut engine, p0, figure_of_destiny(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, fig), (2, 2));

    // Next turn with fresh mana: Ability 2 before Warrior fails; 1 -> 4/4, then 2 -> 8/8.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
    });
    for &land in &lands[..6] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    activate(&mut engine, p0, figure_of_destiny(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, fig), (2, 2));
    assert!(!keywords(&engine, fig).contains(KeywordSet::FLYING));

    for &land in &lands[6..9] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: land })
            .unwrap();
    }
    activate(&mut engine, p0, figure_of_destiny(), 1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, fig), (4, 4));

    pass_until(&mut engine, |e| {
        e.state().turn.number >= 5
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
    });
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, figure_of_destiny(), 2);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(pt(&engine, fig), (8, 8));
    assert!(keywords(&engine, fig).contains(KeywordSet::FLYING));
    assert!(keywords(&engine, fig).contains(KeywordSet::FIRST_STRIKE));
}
