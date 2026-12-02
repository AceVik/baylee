//! Pool enumeration, sweep execution and independently checked population bounds.

mod pins;
mod sweep;

use super::{Tally, land_faces, other_permanent_faces, prints};

/// CR 605.1: a mana ability is an activated ability that produces mana, does
/// not target, and does not use the stack — so the only place a player ever
/// reads its outcome is the pool.
#[test]
fn every_land_in_the_pool_makes_the_mana_its_own_card_promises() {
    sweep::hold("lands", land_faces, &pins::LANDS);
}

/// The same claims over every artifact, creature and enchantment face that
/// prints a mana line or carries a mana ability, each creature on a board
/// where it has been under its controller's control since their turn began
/// (CR 302.6).
#[test]
fn every_other_permanent_in_the_pool_makes_the_mana_its_card_prints() {
    let expected = pins::load_other_permanent_census();
    let (offenders, tally) = sweep::sweep(other_permanent_faces);
    sweep::report("other permanents", &tally);
    assert!(offenders.is_empty(), "{offenders:#?}");
    check_other_permanent_population(&tally, &expected);
    sweep::check("other permanents", &tally, &expected.to_bounds());
}

/// Enumerate eligibility without building any boards, separately from the
/// sweep's success counters.
///
/// Pure `Coverage::Generated -> Coverage::Implemented` promotions preserve the
/// playable totals (`eligible[0] + eligible[1]` and `readable[0] + readable[1]`)
/// with zero pin churn, while every added/removed face, route, color, promise,
/// and reader-bucket shift remains pinned exactly via `pins/baseline.tsv` +
/// `pins/deltas/*.tsv`.
fn check_other_permanent_population(tally: &Tally, expected: &pins::OtherPermanentCensus) {
    let mut eligible = [0_usize; 3];
    let mut readable = [0_usize; 3];
    for def in baylee_cards::all() {
        let tier = match def.coverage {
            baylee_cards_dsl::Coverage::Implemented => 0,
            baylee_cards_dsl::Coverage::Generated => 1,
            _ => 2,
        };
        for face in other_permanent_faces(def) {
            eligible[tier] += 1;
            if def.is_fully_read()
                && prints(def, face)
                    .expect("face has Oracle text")
                    .unparsed
                    .is_empty()
            {
                readable[tier] += 1;
            }
        }
    }
    println!(
        "other permanents census [Implemented, Generated, other]: eligible={eligible:?}, wholly readable={readable:?}"
    );
    let playable_eligible = eligible[0] + eligible[1];
    let other_eligible = eligible[2];
    assert_eq!(
        (playable_eligible, other_eligible),
        (expected.playable_eligible, expected.other_eligible),
        "the eligible population changed"
    );
    let playable_readable = readable[0] + readable[1];
    let other_readable = readable[2];
    assert_eq!(
        (playable_readable, other_readable),
        (expected.playable_readable, expected.other_readable),
        "the readable population changed"
    );
    let expected_fully_read: usize = readable.iter().sum();
    assert_eq!(
        expected_fully_read,
        expected.fully_read(),
        "the independently enumerated full-corpus population changed; review additions/removals before updating its pin"
    );
    assert_eq!(
        tally.fully_read, expected_fully_read,
        "an eligible wholly readable face was skipped by the board sweep"
    );
    // Pin successful work as well as eligibility: losing a route, color or
    // printed promise cannot be compensated by still counting its face.
    assert_eq!(
        (
            tally.colors,
            tally.routes,
            tally.promises,
            tally.opponents_lands
        ),
        (
            expected.colors,
            expected.routes,
            expected.promises,
            expected.opponents_lands
        )
    );
    assert_eq!(
        (tally.creatures, tally.creature_promises),
        (expected.creatures, expected.creature_promises)
    );
    assert_eq!(
        (tally.triggered_lines, tally.unparsed.len()),
        (expected.triggered_lines, expected.unparsed)
    );
    assert_eq!(
        (
            tally.conditional,
            tally.costly,
            tally.unreadable,
            tally.dual_typed,
            tally.self_typed
        ),
        (
            expected.conditional,
            expected.costly,
            expected.unreadable,
            expected.dual_typed,
            expected.self_typed
        ),
        "the measured skip categories changed"
    );
}

/// Verifies `pins/baseline.tsv` and every `pins/deltas/*.tsv` load without
/// unknown keys or parse errors, and that malformed/unknown rows panic.
#[test]
fn population_pins_load_cleanly_without_unknown_keys() {
    let loaded = pins::load_other_permanent_census();
    assert!(loaded.playable_readable <= loaded.playable_eligible);
    assert!(loaded.other_readable <= loaded.other_eligible);
    assert_eq!(loaded.to_bounds().fully_read, loaded.fully_read());

    let mut adjusted = loaded.clone();
    adjusted.apply_delta_str(
        "# synthetic delta\nnote\tgoldspan dragon\nplayable_eligible\t+2\nplayable_readable\t+1\toptional comment\nunparsed\t-1\n",
        "synthetic",
    );
    assert_eq!(adjusted.playable_eligible, loaded.playable_eligible + 2);
    assert_eq!(adjusted.playable_readable, loaded.playable_readable + 1);
    assert_eq!(adjusted.unparsed, loaded.unparsed - 1);

    let bad_key = std::panic::catch_unwind(|| {
        let mut c = loaded.clone();
        c.apply_delta_str("bogus_metric\t+1\n", "bad_key");
    });
    assert!(bad_key.is_err(), "unknown pin keys must panic");

    let underflow = std::panic::catch_unwind(|| {
        let mut c = loaded.clone();
        c.apply_delta_str("dual_typed\t-1\n", "underflow");
    });
    assert!(underflow.is_err(), "negative census totals must panic");
}

/// These reviewed definitions explain every change from the old pins.
/// In particular, a partial creature must not recover the free mana route
/// removed for omitting a printed cost; a held card stays in the text census.
#[test]
fn reviewed_cards_explain_the_mana_population_changes() {
    use baylee_core::generated::index;

    for (card, fully_read, expected) in [
        (index::BENTHIC_EXPLORERS, false, (0, 1, 1, 0, 0, 0, 0)),
        (index::SQUANDERED_RESOURCES, false, (0, 0, 1, 0, 0, 0, 0)),
        (index::LOTUS_BLOSSOM, true, (1, 0, 1, 0, 0, 1, 0)),
        (index::THRAN_TURBINE, true, (1, 0, 0, 1, 0, 0, 0)),
        (index::WITCH_ENGINE, true, (0, 1, 0, 0, 1, 0, 0)),
        (index::METALWORKER, false, (0, 1, 0, 0, 1, 0, 0)),
        (index::FOOD_CHAIN, true, (1, 0, 1, 0, 0, 1, 0)),
        (index::KYREN_TOY, true, (1, 0, 1, 0, 0, 1, 0)),
        (index::VRASKA_THE_SILENCER, true, (1, 1, 0, 0, 0, 0, 1)),
    ] {
        let def = baylee_cards::by_index(card).expect("reviewed card remains registered");
        assert_eq!(def.is_fully_read(), fully_read, "{}", def.name());
        assert_eq!(other_permanent_faces(def), [0], "{}", def.name());
        let (offenders, tally) = sweep::walk(&[def], other_permanent_faces);
        sweep::report(def.name(), &tally);
        assert!(offenders.is_empty(), "{offenders:#?}");
        assert_eq!(
            (
                tally.fully_read,
                tally.creatures,
                tally.costly_lines,
                tally.triggered_lines,
                tally.unparsed.len(),
                tally.costly,
                tally.granted_lines,
            ),
            expected,
            "{}: read faces, creatures, costly/triggered/unparsed/granted lines, costly abilities",
            def.name(),
        );
        assert_eq!(
            (tally.routes, tally.colors, tally.promises, tally.busy),
            (0, 0, 0, 0),
            "{} has no simple tap-only mana route to exercise or skipped board",
            def.name(),
        );
    }
}
