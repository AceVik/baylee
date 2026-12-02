//! Behavioral tests for Noxious Hatchling.

#[allow(clippy::wildcard_imports)]
use super::*;

fn noxious_hatchling() -> CardIndex {
    card_index("36072943-7823-434d-b898-f0a2c4e00af2")
}

#[test]
fn noxious_hatchling_enters_with_four_counters_and_sheds_on_black_or_green_spells() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[swamp(), swamp(), swamp(), swamp(), forest(), mountain()],
        )
        .hand(
            0,
            &[
                noxious_hatchling(),
                dark_ritual(),
                giant_growth(),
                lightning_bolt(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast Noxious Hatchling using 4 Swamps; preserve Forest and Mountain for spells.
    let mut paid = 0;
    for land in all_on_battlefield(&engine, p0, swamp()) {
        if paid < 4 {
            engine
                .apply(p0, PlayerAction::ActivateManaAbility { source: land })
                .unwrap();
            paid += 1;
        }
    }
    cast_with_floating(&mut engine, p0, noxious_hatchling());
    pass_until(&mut engine, stack_is_empty);

    let hatch = on_battlefield(&engine, p0, noxious_hatchling()).expect("hatchling on board");
    assert!(keywords(&engine, hatch).contains(KeywordSet::WITHER));
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 4);
    assert_eq!(pt(&engine, hatch), (2, 2));

    // Red Lightning Bolt removes no counters.
    let mtn = on_battlefield(&engine, p0, mountain()).expect("mountain on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: mtn })
        .unwrap();
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 4);

    // Green Giant Growth removes one counter (-1/-1: 4 -> 3); Dark Ritual removes one (3 -> 2).
    let fst = on_battlefield(&engine, p0, forest()).expect("forest on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: fst })
        .unwrap();
    cast_with_floating(&mut engine, p0, giant_growth());
    aim_at(&mut engine, p0, hatch);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 3);

    // Add 1 {B} left? Use Dark Ritual next turn with untapped Swamp.
    pass_until(&mut engine, |e| {
        e.state().turn.number >= 3
            && e.state().turn.phase == Phase::FirstMain
            && e.state().turn.active == p0
            && matches!(e.pending(), Pending::Priority { .. })
    });
    let swp = on_battlefield(&engine, p0, swamp()).expect("swamp on board");
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: swp })
        .unwrap();
    cast_with_floating(&mut engine, p0, dark_ritual());
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(counters_on(&engine, hatch, CounterKind::M1M1), 2);
    assert_eq!(pt(&engine, hatch), (4, 4));
}
