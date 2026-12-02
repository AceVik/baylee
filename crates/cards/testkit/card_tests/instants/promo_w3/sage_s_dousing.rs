//! `cards/instants/mv_3/sage_s_dousing.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

const P0: PlayerId = PlayerId::new(0);
const P1: PlayerId = PlayerId::new(1);

// oracle_id = "374f550a-a761-4994-a4aa-b05a2ec415de"
fn sage_s_dousing() -> CardIndex {
    card_index("374f550a-a761-4994-a4aa-b05a2ec415de")
}

/// Sage's Dousing (`{2}{U}`): counters target spell when its controller does
/// not pay `{3}`, and draws no card without a Wizard.
#[test]
fn sage_s_dousing_counters_when_unpaid_and_does_not_draw_without_wizard() {
    let mut engine = lk::game(SEED, &[], &[], &[sage_s_dousing()], &[index::SHOCK]);
    reach_their_main_phase(&mut engine, P1);
    let p0_lib_before = library_size(&engine, P0);

    lk::float(&mut engine, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, sage_s_dousing());
    lk::aim(&mut engine, &[shock_id], &[]);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { mana: 3 },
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
        p0_lib_before,
        "no card drawn without a Wizard"
    );
}

/// Sage's Dousing (`{2}{U}`): if target spell's controller pays `{3}`, the
/// spell resolves, and controlling a Wizard still draws a card.
#[test]
fn sage_s_dousing_lets_paid_spell_resolve_and_draws_with_wizard() {
    let mut engine = lk::game(
        SEED,
        &[index::PRODIGAL_SORCERER],
        &[],
        &[sage_s_dousing()],
        &[index::SHOCK],
    );
    reach_their_main_phase(&mut engine, P1);
    let p0_lib_before = library_size(&engine, P0);

    // P1 floats 4 Red: 1 pays Shock, 3 remain to pay Sage's Dousing's tax.
    lk::float(&mut engine, P1, &[(ManaColor::Red, 4)]);
    cast_with_floating(&mut engine, P1, index::SHOCK);
    lk::aim(&mut engine, &[], &[P0]);
    let shock_id = on_stack(&engine, index::SHOCK).expect("Shock on stack");
    lk::pass_once(&mut engine);

    lk::float(&mut engine, P0, &[(ManaColor::Blue, 3)]);
    cast_with_floating(&mut engine, P0, sage_s_dousing());
    lk::aim(&mut engine, &[shock_id], &[]);
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                prompt: YesNoPrompt::PayTax { mana: 3 },
                ..
            }
        )
    });
    lk::yes_no(&mut engine, true);
    lk::settle(&mut engine);

    assert_eq!(lk::pool_total(&engine, P1), 0, "P1 paid the {{3}} tax");
    assert_eq!(
        lk::life(&engine, P0),
        18,
        "paid Shock resolved for 2 damage"
    );
    assert_eq!(
        library_size(&engine, P0),
        p0_lib_before - 1,
        "controlling Prodigal Sorcerer (Wizard) drew 1 card"
    );
}
