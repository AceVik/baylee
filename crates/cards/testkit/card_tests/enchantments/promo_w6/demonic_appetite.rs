//! Tests for `Demonic Appetite` (`52d34007-38c0-4858-8ec8-c622da916277`).
use super::*;

fn demonic_appetite() -> CardIndex {
    card_index("52d34007-38c0-4858-8ec8-c622da916277")
}

#[test]
fn demonic_appetite_buffs_own_creature_and_forces_upkeep_sacrifice() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(611, swamp())
        .battlefield(0, &[swamp(), grizzly_bears()])
        .battlefield(1, &[coral_commando()])
        .hand(0, &[demonic_appetite()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let opp = on_battlefield(&engine, p1, coral_commando()).unwrap();

    cast_from_hand(&mut engine, p0, demonic_appetite());
    let menu = target_menu(&engine);
    assert!(menu.contains(&bears));
    assert!(!menu.contains(&opp));
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, bears), (5, 5));

    // Turn 3 upkeep forces P0 to sacrifice a creature, sending Aura to graveyard too.
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![bears],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_some());
    assert!(in_graveyard(&engine, p0, demonic_appetite()).is_some());
}
