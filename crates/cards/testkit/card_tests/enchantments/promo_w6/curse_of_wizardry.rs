//! Tests for `Curse of Wizardry` (`e0d78210-ba85-439f-bf1f-92ef80b6030d`).
use super::*;

fn curse_of_wizardry() -> CardIndex {
    card_index("e0d78210-ba85-439f-bf1f-92ef80b6030d")
}

#[test]
fn curse_of_wizardry_drains_caster_of_chosen_color_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(609, swamp())
        .battlefield(0, &[swamp(), swamp(), swamp(), swamp(), mountain()])
        .battlefield(1, &[mountain(), forest(), forest()])
        .hand(0, &[curse_of_wizardry(), shock()])
        .hand(1, &[shock(), grizzly_bears()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    tap_all_mana_but(&mut engine, p0, Some(mountain()));
    cast_with_floating(&mut engine, p0, curse_of_wizardry());
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseColor { .. })
    });
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // P0 casting red Shock loses 1 life (to P0) and deals 2 to P1 (18).
    cast_from_hand(&mut engine, p0, shock());
    w6_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 19);
    assert_eq!(life_of(&engine, p1), 18);

    // P1 casting green Bears loses 0 life; casting red Shock loses 1 life.
    reach_their_main_phase(&mut engine, p1);
    tap_all_mana_but(&mut engine, p1, Some(mountain()));
    cast_with_floating(&mut engine, p1, grizzly_bears());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 18);

    cast_from_hand(&mut engine, p1, shock());
    w6_aim_player(&mut engine, p1, p0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 17);
    assert_eq!(life_of(&engine, p0), 17);
}
