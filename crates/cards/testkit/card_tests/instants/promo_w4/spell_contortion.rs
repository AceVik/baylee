//! `cards/instants/mv_3/spell_contortion.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "01003192-8927-4e55-8dd9-e9e088a3fbe4"
fn spell_contortion() -> CardIndex {
    card_index("01003192-8927-4e55-8dd9-e9e088a3fbe4")
}

/// Spell Contortion (`{2}{U}`, Multikicker `{1}{U}`): counters target spell if
/// its controller declines `{2}` and draws cards equal to times kicked.
#[test]
fn spell_contortion_kicked_twice_counters_unpaid_spell_and_draws_two() {
    let mut engine = lk::game(SEED, &[], &[], &[spell_contortion()], &[index::SHOCK]);
    reach_their_main_phase(&mut engine, P1);
    let p0_lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    // Base {2}{U} + 2 × {1}{U} = 7 Blue mana.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 7)]);
    cast_with_floating(&mut engine, P0, spell_contortion());
    let Pending::ChooseNumber { player, max, .. } = engine.pending().clone() else {
        panic!("expected multikicker prompt, got {:?}", engine.pending());
    };
    assert_eq!(player, P0);
    assert!(max >= 2);
    engine.apply(P0, PlayerAction::ChooseNumber(2)).unwrap();
    lk::aim(&mut engine, &[shock_id], &[]);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { mana: 2 },
                ..
            }
        )
    });
    lk::yes_no(&mut engine, false);
    lk::settle(&mut engine);

    assert_eq!(lk::zone_of(&engine, shock_id), Zone::Graveyard);
    assert_eq!(lk::life(&engine, P0), 20, "countered Shock dealt no damage");
    assert_eq!(
        library_size(&engine, P0),
        p0_lib_before - 2,
        "drew 2 cards for multikicking twice"
    );
}

/// Spell Contortion (`{2}{U}`, Multikicker `{1}{U}`): if target spell's
/// controller pays `{2}`, the spell resolves, while Spell Contortion still
/// draws for each kick.
#[test]
fn spell_contortion_paid_tax_lets_spell_resolve_and_still_draws_for_kick() {
    let mut engine = lk::game(SEED, &[], &[], &[spell_contortion()], &[index::SHOCK]);
    reach_their_main_phase(&mut engine, P1);
    let p0_lib_before = library_size(&engine, P0);

    // P1 floats 3 Red: 1 pays Shock, 2 remain to pay Spell Contortion's tax.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 3)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    // Base {2}{U} + 1 × {1}{U} = 5 Blue mana.
    lk::float(&mut engine, P0, &[(ManaColor::Blue, 5)]);
    cast_with_floating(&mut engine, P0, spell_contortion());
    engine.apply(P0, PlayerAction::ChooseNumber(1)).unwrap();
    lk::aim(&mut engine, &[shock_id], &[]);

    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { mana: 2 },
                ..
            }
        )
    });
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert_eq!(lk::pool_total(&engine, P1), 0, "P1 paid the {{2}} tax");
    assert_eq!(
        lk::life(&engine, P0),
        18,
        "paid Shock resolved for 2 damage"
    );
    assert_eq!(
        library_size(&engine, P0),
        p0_lib_before - 1,
        "still drew 1 card for kicking once"
    );
}
