//! Tests for `Mark of Asylum` (`d4327e06-ee89-459c-a43a-dc064e198fef`).
use super::*;

fn mark_of_asylum() -> CardIndex {
    card_index("d4327e06-ee89-459c-a43a-dc064e198fef")
}

#[test]
fn mark_of_asylum_prevents_noncombat_damage_to_yours_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(632, plains())
        .battlefield(0, &[mark_of_asylum(), llanowar_elves(), mountain()])
        .battlefield(1, &[coral_commando(), llanowar_elves(), mountain()])
        .hand(0, &[shock()])
        .hand(1, &[shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_elf = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let opp_elf = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let blocker = on_battlefield(&engine, p1, coral_commando()).unwrap();

    // Opponent's Elf is not protected from noncombat damage.
    cast_from_hand(&mut engine, p0, shock());
    aim_at(&mut engine, p0, opp_elf);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());

    // Combat damage still kills your Elf.
    reach_their_main_phase(&mut engine, p1);
    cast_from_hand(&mut engine, p1, shock());
    aim_at(&mut engine, p1, my_elf);
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p0, llanowar_elves()).is_some());
    assert_eq!(engine.state().object(my_elf).unwrap().damage, 0);

    w6_advance_to_turn_main(&mut engine, 3, p0);
    attack_with_all(&mut engine, &[my_elf], p1);
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(blocker, my_elf)],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, llanowar_elves()).is_some());
}
