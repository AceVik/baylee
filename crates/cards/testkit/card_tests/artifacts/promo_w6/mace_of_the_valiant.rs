//! Mace of the Valiant behavioral tests.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mace_of_the_valiant() -> CardIndex {
    card_index("881c3dd4-49df-48c3-b514-509990332e25")
}

fn benalish_hero() -> CardIndex {
    card_index("4c81cfb7-8765-4e28-ae33-4287fa9a86cc")
}

#[test]
fn mace_of_the_valiant_gains_charge_counters_on_etb_and_scales_equipped() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                mace_of_the_valiant(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .hand(0, &[benalish_hero(), ornithopter(), ornithopter()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mace = on_battlefield(&engine, p0, mace_of_the_valiant()).expect("Mace on board");
    assert_eq!(counters_on(&engine, mace, CounterKind::Charge), 0);

    let first_plains = on_battlefield(&engine, p0, plains()).expect("a Plains");
    tap_mana_where(&mut engine, p0, |id| id == first_plains);
    cast_with_floating(&mut engine, p0, benalish_hero());
    pass_until(&mut engine, stack_is_empty);

    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, mace, CounterKind::Charge), 2);

    let hero = on_battlefield(&engine, p0, benalish_hero()).expect("Hero on board");
    tap_all_mana(&mut engine, p0);
    activate(&mut engine, p0, mace_of_the_valiant(), 0);
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![hero],
                players: Vec::new(),
            },
        )
        .expect("equip Hero");
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(pt(&engine, hero), (3, 3));
    assert!(keywords(&engine, hero).contains(KeywordSet::VIGILANCE));

    // Another creature entering adds a 3rd charge counter and immediately boosts equipped creature.
    cast_with_floating(&mut engine, p0, ornithopter());
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(counters_on(&engine, mace, CounterKind::Charge), 3);
    assert_eq!(pt(&engine, hero), (4, 4));
}
