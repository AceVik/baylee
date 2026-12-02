//! Tests for `Beastmaster Ascension` (`11b5308d-5bc0-4782-875f-a28be36e665d`).
use super::*;

fn beastmaster_ascension() -> CardIndex {
    card_index("11b5308d-5bc0-4782-875f-a28be36e665d")
}

#[test]
fn beastmaster_ascension_activates_plus_five_at_seven_quest_counters() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(603, forest())
        .battlefield(
            0,
            &[
                beastmaster_ascension(),
                llanowar_elves(),
                llanowar_elves(),
                llanowar_elves(),
                llanowar_elves(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let ascension = on_battlefield(&engine, p0, beastmaster_ascension()).unwrap();
    let elves = all_on_battlefield(&engine, p0, llanowar_elves());

    // First combat with 4 attackers: reaches 4 quest counters, still 1/1.
    attack_with_all(&mut engine, &elves, p1);
    assert_eq!(counters_on(&engine, ascension, CounterKind::Quest), 4);
    assert_eq!(pt(&engine, elves[0]), (1, 1));
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();

    // Second combat with 4 attackers: passes 7 counters -> 6/6 before damage!
    w6_advance_to_turn_main(&mut engine, 3, p0);
    attack_with_all(&mut engine, &elves, p1);
    assert_eq!(counters_on(&engine, ascension, CounterKind::Quest), 8);
    for &elf in &elves {
        assert_eq!(pt(&engine, elf), (6, 6));
    }
    engine
        .apply(p1, PlayerAction::DeclareBlockers { blockers: vec![] })
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), -4);
}
