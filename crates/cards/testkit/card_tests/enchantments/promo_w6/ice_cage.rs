//! Tests for `Ice Cage` (`e37416cc-f343-44cd-8676-4ce4d4068e85`).
use super::*;

fn ice_cage() -> CardIndex {
    card_index("e37416cc-f343-44cd-8676-4ce4d4068e85")
}

#[test]
fn ice_cage_locks_creature_until_targeted() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(621, island())
        .battlefield(0, &[island(), island(), forest(), grizzly_bears()])
        .battlefield(1, &[prodigal_sorcerer()])
        .hand(0, &[ice_cage(), giant_growth()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let tim = on_battlefield(&engine, p1, prodigal_sorcerer()).unwrap();
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    tap_all_mana_but(&mut engine, p0, Some(forest()));
    cast_with_floating(&mut engine, p0, ice_cage());
    aim_at(&mut engine, p0, tim);
    pass_until(&mut engine, stack_is_empty);

    let blockers = attack_and_collect_blocks(&mut engine, bears, p1);
    assert!(!blockers.iter().any(|b| b.blocker == tim));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // P1 cannot activate or attack with Ice-Caged Prodigal Sorcerer.
    reach_their_main_phase(&mut engine, p1);
    let Pending::Priority { legal, .. } = engine.pending() else {
        panic!("expected p1 priority")
    };
    assert!(!legal.abilities.iter().any(|(id, _)| *id == tim));
    engine.apply(p1, PlayerAction::PassPriority).unwrap();

    // Targeting Prodigal Sorcerer with Giant Growth triggers Ice Cage's self-destruct.
    cast_from_hand(&mut engine, p0, giant_growth());
    aim_at(&mut engine, p0, tim);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p0, ice_cage()).is_some());
    assert!(on_battlefield(&engine, p1, prodigal_sorcerer()).is_some());
}
