#[allow(clippy::wildcard_imports)]
use super::*;

fn pentad_prism() -> CardIndex {
    card_index("72e8d67a-41e6-4074-bcbd-b54ead995237")
}

#[test]
fn pentad_prism_sunbursts_and_spends_charge_counters_for_any_color() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[plains(), island()])
        .hand(0, &[pentad_prism()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    cast_from_hand(&mut engine, p0, pentad_prism());
    pass_until(&mut engine, stack_is_empty);

    let prism = on_battlefield(&engine, p0, pentad_prism()).unwrap();
    assert_eq!(counters_on(&engine, prism, CounterKind::Charge), 2);

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: prism })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();
    assert_eq!(counters_on(&engine, prism, CounterKind::Charge), 1);
    assert_eq!(legends_kit::pool_of(&engine, p0, ManaColor::Red), 1);

    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: prism })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Black))
        .unwrap();
    assert_eq!(counters_on(&engine, prism, CounterKind::Charge), 0);
    assert_eq!(legends_kit::pool_of(&engine, p0, ManaColor::Black), 1);

    assert!(
        !priority_offer(&engine).mana_abilities.contains(&prism),
        "cannot produce mana with zero charge counters remaining"
    );
}
