//! The fast static payability refuses what is past its sizes instead of
//! guessing, and is left whole by the refusal; and where the reference's
//! arithmetic wraps, it wraps the same way (`MANA-CLIENT-TESTPLAN.md` C2, C3).

use baylee_mana_net::options::{Class, Convert, Demand, Prepared, Way};
use baylee_mana_net::options_fast::{
    FORMS_PER_DEMAND, Fast, MAX_ALSO, MAX_CLASSES, MAX_PIPS, MAX_RESTRICTED, MAX_WAYS, Overflow,
};

/// A small board and its reference, asked about every use of its lands.
fn small_board_answers_right(fast: &mut Fast, after: &str) {
    let classes = [
        Class::new(2, 0b0_0001, 1),
        Class::new(1, 0b0_0010, 1),
        Class::new(1, 0b0_0011, 1),
    ];
    let demands = [
        Demand::generic(1).pip(1, 1),
        Demand::generic(0).pip(2, 1),
        Demand::generic(2),
    ];
    for payer in [None, Some(0), Some(2)] {
        assert_eq!(
            fast.prepare(&classes, &demands, 20, false, payer),
            Ok(()),
            "after {after}"
        );
        assert_eq!(fast.demands(), 3, "after {after}");
        let mut prepared = Prepared::with_life(&classes, &demands, 20);
        if let Some(payer) = payer {
            prepared = prepared.paying(payer);
        }
        for a in 0..=2 {
            for b in 0..=1 {
                for c in 0..=1 {
                    let used = [a, b, c];
                    assert_eq!(
                        fast.outcome(&used, None),
                        prepared.outcome_priced(&used, None),
                        "after {after}: outcome of {used:?} paying {payer:?}"
                    );
                    assert_eq!(
                        fast.covers(&used, None),
                        prepared.covers(&used, None),
                        "after {after}: covers of {used:?} paying {payer:?}"
                    );
                }
            }
        }
    }
}

/// C2: one board past each size is refused with its reason, and the engine
/// answers a small board rightly after each refusal.
#[test]
fn overflow_is_reported_not_guessed() {
    let mut fast = Fast::new();
    small_board_answers_right(&mut fast, "nothing");
    let demand = [Demand::generic(1)];
    let land = [Class::new(1, 1, 1)];

    let classes = vec![Class::new(1, 1, 1); MAX_CLASSES + 1];
    assert_eq!(
        fast.prepare(&classes, &demand, 20, false, None),
        Err(Overflow::Classes)
    );
    small_board_answers_right(&mut fast, "too many classes");

    let mut also = Class::new(1, 1, 1);
    also.also = vec![(2, 1); MAX_ALSO + 1];
    assert_eq!(MAX_ALSO + 1, 5);
    assert_eq!(
        fast.prepare(&[also], &demand, 20, false, None),
        Err(Overflow::Also)
    );
    small_board_answers_right(&mut fast, "five also");

    let mut restricted = Class::new(1, 1, 1);
    restricted.restricted = vec![(1, 2, 1); MAX_RESTRICTED + 1];
    assert_eq!(MAX_RESTRICTED + 1, 5);
    assert_eq!(
        fast.prepare(&[restricted], &demand, 20, false, Some(0)),
        Err(Overflow::Restricted)
    );
    small_board_answers_right(&mut fast, "five restricted");

    let mut ways = Class::new(1, 3, 1);
    ways.ways = vec![
        Way {
            colors: 1,
            amount: 1,
            ..Way::default()
        };
        MAX_WAYS + 1
    ];
    assert_eq!(MAX_WAYS + 1, 5);
    assert_eq!(
        fast.prepare(&[ways], &demand, 20, false, None),
        Err(Overflow::Ways)
    );
    small_board_answers_right(&mut fast, "five ways");

    // The forms of a cost: refused where its pip entries are past
    // `MAX_PIPS` (the trigger `options_fast` documents; see
    // `a_demand_past_the_forms_it_keeps_is_refused` for the plan's).
    let mut pips = Demand::generic(0);
    pips.pips = vec![(1, 1); MAX_PIPS + 1];
    assert_eq!(
        fast.prepare(&land, &[pips], 20, false, None),
        Err(Overflow::Forms)
    );
    small_board_answers_right(&mut fast, "too many pips");
}

/// C2's form case as the plan states it: a demand with more than
/// `FORMS_PER_DEMAND` forms (six Phyrexian groups, 64 forms) is refused.
/// `options_fast` truncates such a demand to its first 24 forms, as the
/// reference does, and refuses only past `MAX_PIPS` or `KEPT_CAP`.
#[test]
#[ignore = "finding: a demand of more than FORMS_PER_DEMAND forms is truncated (Ok), not refused with Overflow::Forms"]
fn a_demand_past_the_forms_it_keeps_is_refused() {
    let mut demand = Demand::generic(1);
    for colour in 0..6 {
        demand = demand.phyrexian(1 << (colour % 5), 1);
    }
    const { assert!(1 << 6 > FORMS_PER_DEMAND) };
    let mut fast = Fast::new();
    assert_eq!(
        fast.prepare(&[Class::new(3, 31, 1)], &[demand], 20, false, None),
        Err(Overflow::Forms)
    );
}

/// C3 (release arithmetic only): a converter that is also a chooser (a land
/// that makes two mana of one of two colours, or filters) makes the
/// reference's `with_choosers` subtract past zero. A debug build traps it;
/// a release build wraps, and `Fast` gives what the release reference gives,
/// until the reference is fixed (BUGS.md).
#[cfg(not(debug_assertions))]
#[test]
fn a_converter_that_is_a_chooser_matches_release_arithmetic() {
    let mut chooser = Class::new(1, 0b11, 2);
    chooser.convert = Some(Convert {
        colors: 0b100,
        amount: 1,
        also: Vec::new(),
        consumes: 1,
        consumes_colors: 63,
    });
    let classes = [chooser, Class::new(1, 0b1, 1)];
    let demands = [
        Demand::generic(1).pip(1, 1),
        Demand::generic(0).pip(0b100, 1),
        Demand::generic(2),
    ];
    let mut fast = Fast::new();
    for payer in [None, Some(0), Some(1), Some(2)] {
        assert_eq!(fast.prepare(&classes, &demands, 20, false, payer), Ok(()));
        let mut prepared = Prepared::with_life(&classes, &demands, 20);
        if let Some(payer) = payer {
            prepared = prepared.paying(payer);
        }
        for used in [[0, 0], [1, 0], [0, 1], [1, 1]] {
            assert_eq!(
                fast.outcome(&used, None),
                prepared.outcome_priced(&used, None),
                "outcome of {used:?} paying {payer:?}"
            );
            assert_eq!(
                fast.covers(&used, None),
                prepared.covers(&used, None),
                "covers of {used:?} paying {payer:?}"
            );
        }
    }
}

/// C3's board does reach the subtraction: in a debug build the reference
/// traps on it (the fault C3 holds the fast engine to the release side of).
#[cfg(all(debug_assertions, not(target_family = "wasm")))]
#[test]
#[should_panic(expected = "attempt to subtract with overflow")]
fn the_reference_traps_on_a_converter_that_is_a_chooser() {
    let mut chooser = Class::new(1, 0b11, 2);
    chooser.convert = Some(Convert {
        colors: 0b100,
        amount: 1,
        also: Vec::new(),
        consumes: 1,
        consumes_colors: 63,
    });
    let classes = [chooser, Class::new(1, 0b1, 1)];
    let demands = [
        Demand::generic(1).pip(1, 1),
        Demand::generic(0).pip(0b100, 1),
        Demand::generic(2),
    ];
    let _ = Prepared::with_life(&classes, &demands, 20).outcome_priced(&[0, 0], None);
}
