//! Tests for `Cloven Casting` (`2b08e5f7-c771-4e03-8560-15de6a8bec71`).
use super::*;

fn cloven_casting() -> CardIndex {
    card_index("2b08e5f7-c771-4e03-8560-15de6a8bec71")
}

#[test]
fn cloven_casting_copies_multicolored_instant_when_paid() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(519, mountain())
        .battlefield(0, &[cloven_casting(), mountain(), plains(), forest()])
        .battlefield(1, &[coral_commando()])
        .hand(0, &[lightning_helix()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, lightning_helix());
    w5_aim_player(&mut engine, p0, p1);

    w5_answer_may(&mut engine, p0, true);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![commando],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, coral_commando()).is_some());
    assert_eq!(life_of(&engine, p1), 17);
    assert_eq!(life_of(&engine, p0), 26);
}

#[test]
fn cloven_casting_ignores_monocolored_spells() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(520, mountain())
        .battlefield(0, &[cloven_casting(), mountain(), mountain()])
        .hand(0, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, shock());
    w5_aim_player(&mut engine, p0, p1);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p1), 18);
}
