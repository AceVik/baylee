//! Tests for `Blowfly Infestation` (`3859873f-2a0f-463b-8ed9-7f2ab5ed393a`).
use super::*;

fn blowfly_infestation() -> CardIndex {
    card_index("3859873f-2a0f-463b-8ed9-7f2ab5ed393a")
}

fn biting_tether() -> CardIndex {
    card_index("1ea20ecb-1919-4be7-b0bb-d79d2dec98fd")
}

#[test]
fn blowfly_infestation_triggers_only_when_victim_had_minus_one_counter() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(509, swamp())
        .battlefield(
            0,
            &[
                blowfly_infestation(),
                grizzly_bears(),
                island(),
                island(),
                island(),
                island(),
                island(),
                swamp(),
                forest(),
            ],
        )
        .battlefield(1, &[llanowar_elves(), coral_commando()])
        .hand(0, &[biting_tether(), putrefy()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elf = on_battlefield(&engine, p1, llanowar_elves()).unwrap();
    let commando = on_battlefield(&engine, p1, coral_commando()).unwrap();

    // Kill Coral Commando cleanly first: no -1/-1 counter means no trigger.
    cast_from_hand(&mut engine, p0, putrefy());
    aim_at(&mut engine, p0, commando);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, bears, CounterKind::M1M1), 0);

    // Put -1/-1 counter on Llanowar Elves on upkeep, killing it and triggering Blowfly.
    w5_cast_aura(&mut engine, p0, biting_tether(), elf);
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    aim_at(&mut engine, p0, bears);
    pass_until(&mut engine, stack_is_empty);

    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
    assert_eq!(counters_on(&engine, bears, CounterKind::M1M1), 1);
    assert_eq!(pt(&engine, bears), (1, 1));
}
