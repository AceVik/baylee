#[allow(clippy::wildcard_imports)]
use super::*;

fn myr_reservoir() -> CardIndex {
    card_index("82b327c6-5cd9-4bee-bef4-860522bded9c")
}

fn gold_myr() -> CardIndex {
    card_index("bd6af7b3-b30f-4a65-a18f-8655f778e76a")
}

fn myr_propagator() -> CardIndex {
    card_index("d071e2fc-3be8-4168-afa9-ba34edad18b9")
}

fn contagion_clasp() -> CardIndex {
    card_index("43f2d81e-aa01-4fa9-9046-6a27a05dbd2d")
}

fn myr_reservoir_mana_pays_only_myr_and_ability_returns_graveyard_myr_at(revision: u16) {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(
            0,
            &[
                myr_reservoir(),
                myr_propagator(),
                forest(),
                forest(),
                forest(),
                forest(),
            ],
        )
        .hand(0, &[gold_myr(), contagion_clasp(), ornithopter()])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: revision,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let reservoir = on_battlefield(&engine, p0, myr_reservoir()).unwrap();
    let propagator = on_battlefield(&engine, p0, myr_propagator()).unwrap();
    let myr_card = in_hand(&engine, p0, gold_myr()).unwrap();
    let clasp_card = in_hand(&engine, p0, contagion_clasp()).unwrap();

    // Tap Myr Reservoir for {C}{C} restricted to Myr spells/abilities.
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: reservoir,
                ability_index: 0,
            },
        )
        .unwrap();
    assert!(
        priority_offer(&engine).castable.contains(&myr_card),
        "restricted {{C}}{{C}} casts Gold Myr"
    );
    assert!(
        !priority_offer(&engine).castable.contains(&clasp_card),
        "restricted {{C}}{{C}} cannot cast non-Myr Contagion Clasp"
    );
    assert!(!priority_offer(&engine).abilities.contains(&(propagator, 0)));

    // Add 1 Forest ({G}{C}{C}): Myr Propagator's {3}, {T} ability IS payable and resolves!
    let forests = all_on_battlefield(&engine, p0, forest());
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: forests[0] })
        .unwrap();
    assert!(priority_offer(&engine).abilities.contains(&(propagator, 0)));
    activate(&mut engine, p0, myr_propagator(), 0);
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(tokens_of(&engine, p0).len(), 1);

    // Next turn: return Myr from graveyard while excluding non-Myr artifact.
    next_own_main(&mut engine, p0);
    let gy_myr = hand_to_graveyard(&mut engine, p0, gold_myr());
    let gy_thopter = hand_to_graveyard(&mut engine, p0, ornithopter());

    let forests = all_on_battlefield(&engine, p0, forest());
    for f in &forests[..3] {
        engine
            .apply(p0, PlayerAction::ActivateManaAbility { source: *f })
            .unwrap();
    }
    activate(&mut engine, p0, myr_reservoir(), 1);
    let options = aim_at(&mut engine, p0, gy_myr);
    assert!(options.contains(&gy_myr));
    assert!(!options.contains(&gy_thopter));
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(in_hand(&engine, p0, gold_myr()), Some(gy_myr));
}

/// Played at rules revision 3, which changed the card in the regeneration
/// of 17.12.2026, and at 2, which plays its legacy copy
/// (`COMPAT(rules_revision 3)`).
#[test]
fn myr_reservoir_mana_pays_only_myr_and_ability_returns_graveyard_myr() {
    myr_reservoir_mana_pays_only_myr_and_ability_returns_graveyard_myr_at(
        // The legacy copy, below the fix of revision 3.
        2,
    );
    myr_reservoir_mana_pays_only_myr_and_ability_returns_graveyard_myr_at(
        baylee_core::preset::RULES_REVISION,
    );
}
