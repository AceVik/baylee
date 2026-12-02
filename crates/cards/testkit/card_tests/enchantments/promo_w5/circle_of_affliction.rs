//! Tests for `Circle of Affliction` (`69658c2c-2c46-4d62-945e-1a5176869b05`).
use super::*;

fn circle_of_affliction() -> CardIndex {
    card_index("69658c2c-2c46-4d62-945e-1a5176869b05")
}

#[test]
fn circle_of_affliction_drains_on_chosen_color_damage_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(511, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), prodigal_sorcerer()])
        .battlefield(1, &[mountain()])
        .hand(0, &[circle_of_affliction()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let swamp_tap = all_on_battlefield(&engine, p0, swamp());
    for id in &swamp_tap[..2] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *id })
            .unwrap();
    }
    cast_with_floating(&mut engine, p0, circle_of_affliction());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Blue noncombat damage to P0 does not trigger Circle of Affliction.
    activate(&mut engine, p0, prodigal_sorcerer(), 0);
    w5_aim_player(&mut engine, p0, p0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 19);

    // Float {B} for the optional {1} trigger payment, then let P1 Shock P0.
    engine
        .apply(
            p0,
            PlayerAction::ActivateManaAbility {
                source: swamp_tap[2],
            },
        )
        .unwrap();
    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, shock());
    w5_aim_player(&mut engine, p1, p0);

    w5_aim_player(&mut engine, p0, p1);
    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 18);
    assert_eq!(life_of(&engine, p1), 19);
}
