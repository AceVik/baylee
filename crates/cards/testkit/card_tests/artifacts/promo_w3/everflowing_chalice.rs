#[allow(clippy::wildcard_imports)]
use super::*;

fn everflowing_chalice() -> CardIndex {
    card_index("0a79237e-0811-4a8a-bd4d-db3ca91bff22")
}

#[test]
fn everflowing_chalice_enters_with_multikicker_charge_counters_and_taps_for_colorless() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[forest(), forest(), forest(), forest()])
        .hand(0, &[everflowing_chalice(), everflowing_chalice()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Cast first Chalice kicked twice ({4}): enters with 2 charge counters and taps for {C}{C}.
    tap_all_mana(&mut engine, p0);
    cast_with_floating(&mut engine, p0, everflowing_chalice());
    assert!(matches!(
        engine.pending(),
        Pending::ChooseNumber { min: 0, max: 2, .. }
    ));
    engine.apply(p0, PlayerAction::ChooseNumber(2)).unwrap();
    pass_until(&mut engine, stack_is_empty);

    let kicked_chalice = on_battlefield(&engine, p0, everflowing_chalice()).unwrap();
    assert_eq!(counters_on(&engine, kicked_chalice, CounterKind::Charge), 2);
    assert_eq!(legends_kit::pool_total(&engine, p0), 0);

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: kicked_chalice,
                ability_index: 0,
            },
        )
        .unwrap();
    assert_eq!(legends_kit::pool_of(&engine, p0, ManaColor::Colorless), 2);

    // Spend floating pool first or verify a second unkicked Chalice has 0 charge counters.
    next_own_main(&mut engine, p0);
    cast_with_floating(&mut engine, p0, everflowing_chalice());
    if matches!(engine.pending(), Pending::ChooseNumber { .. }) {
        engine.apply(p0, PlayerAction::ChooseNumber(0)).unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    let chalices = all_on_battlefield(&engine, p0, everflowing_chalice());
    assert_eq!(chalices.len(), 2);
    let unkicked = chalices
        .into_iter()
        .find(|id| *id != kicked_chalice)
        .unwrap();
    assert_eq!(counters_on(&engine, unkicked, CounterKind::Charge), 0);
    if priority_offer(&engine).abilities.contains(&(unkicked, 0)) {
        engine
            .apply(
                p0,
                PlayerAction::ActivateAbility {
                    source: unkicked,
                    ability_index: 0,
                },
            )
            .unwrap();
    }
    assert_eq!(legends_kit::pool_total(&engine, p0), 0);
}
