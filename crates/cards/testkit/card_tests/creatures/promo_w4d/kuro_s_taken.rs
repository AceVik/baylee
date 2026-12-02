#[allow(clippy::wildcard_imports)]
use super::*;

fn kuro_s_taken() -> CardIndex {
    card_index("8b787ba5-0b87-449f-98cd-9454445e2f48")
}

#[test]
fn kuro_s_taken_has_bushido_and_regenerates() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[kuro_s_taken(), swamp(), swamp()])
        .battlefield(1, &[llanowar_elves(), mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let taken = on_battlefield(&engine, p0, kuro_s_taken()).expect("Kuro's Taken out");
    assert_eq!(pt(&engine, taken), (1, 1));

    // Buy regeneration shield (ability 1; ability 0 is Bushido trigger) and survive Lightning Bolt.
    tap_all_mana(&mut engine, p0);
    raise_a_shield(&mut engine, p0, taken, 1);

    engine.apply(p0, PlayerAction::PassPriority).unwrap();
    cast_from_hand(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![taken],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    assert!(on_battlefield(&engine, p0, kuro_s_taken()).is_some());
    assert!(is_tapped(&engine, taken));

    // Untap on next turn and verify Bushido 1 in combat kills a blocking 2/2.
    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    let bear = on_battlefield(&engine, p1, llanowar_elves()).expect("Elves out");
    let offered = attack_and_collect_blocks(&mut engine, taken, p1);
    assert!(offered.iter().any(|b| b.blocker == bear));
    engine
        .apply(
            p1,
            PlayerAction::DeclareBlockers {
                blockers: vec![(bear, taken)],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        e.state().turn.phase == Phase::SecondMain && stack_is_empty(e)
    });

    assert_eq!(pt(&engine, taken), (2, 2));
    assert!(in_graveyard(&engine, p1, llanowar_elves()).is_some());
}
