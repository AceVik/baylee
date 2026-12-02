//! `cards/2004/src/5dn/rite_of_passage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn rite_of_passage() -> CardIndex {
    card_index("4b8d7d30-a97f-4169-a860-02783ca622ea")
}

/// `Rite of Passage` ({2}{G}, Enchantment):
/// Whenever a creature you control is dealt non-lethal damage, puts a `+1/+1`
/// counter on it; ignores opponent creatures, and lethal damage kills the
/// creature before counters apply.
#[test]
fn rite_of_passage_adds_counter_to_surviving_own_creature_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, mountain())
        .battlefield(
            0,
            &[
                rite_of_passage(),
                earth_elemental(),
                llanowar_elves(),
                mountain(),
                mountain(),
                mountain(),
            ],
        )
        .battlefield(1, &[earth_elemental()])
        .hand(0, &[shock(), shock(), shock()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let p0_elem = on_battlefield(&engine, p0, earth_elemental()).unwrap();
    let p0_elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let p1_elem = on_battlefield(&engine, p1, earth_elemental()).unwrap();
    let mtns = all_on_battlefield(&engine, p0, mountain());

    // Shock P0's 4/5 Earth Elemental -> survives -> gains a +1/+1 counter (becomes 5/6).
    tap_mana_where(&mut engine, p0, |id| id == mtns[0]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p0_elem],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, p0_elem, CounterKind::P1P1), 1);
    assert_eq!(pt(&engine, p0_elem), (5, 6));

    // Shock opponent's Earth Elemental -> no +1/+1 counter.
    tap_mana_where(&mut engine, p0, |id| id == mtns[1]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p1_elem],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, p1_elem, CounterKind::P1P1), 0);

    // Lethal Shock on 1/1 Llanowar Elves kills it without leaving a counter.
    tap_mana_where(&mut engine, p0, |id| id == mtns[2]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![p0_elves],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, llanowar_elves()).is_some());
}
