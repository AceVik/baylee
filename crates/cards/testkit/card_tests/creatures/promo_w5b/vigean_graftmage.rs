//! `crates/cards/sets/2006/src/dis/vigean_graftmage.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn vigean_graftmage() -> CardIndex {
    card_index("4c209165-a159-4cd7-8e99-1e533d3a22a6")
}

/// Vigean Graftmage ({2}{U} 0/0 Vedalken Wizard Mutant):
/// "Graft 2."
/// "{1}{U}: Untap target creature with a +1/+1 counter on it."
#[test]
fn vigean_graftmage_grafts_counter_and_untaps_only_countered_creatures() {
    let mut e = lk::game(
        SEED,
        &[index::SAVANNAH_LIONS],
        &[],
        &[vigean_graftmage(), index::GRIZZLY_BEARS],
        &[],
    );
    let lions = lk::obj(&e, lk::P0, index::SAVANNAH_LIONS);

    lk::float(
        &mut e,
        lk::P0,
        &[
            (ManaColor::Blue, 1),
            (ManaColor::Green, 1),
            (ManaColor::Colorless, 3),
        ],
    );
    lk::cast_at(&mut e, lk::P0, vigean_graftmage(), &[], &[]);
    let graftmage = lk::obj(&e, lk::P0, vigean_graftmage());
    assert_eq!(counters_on(&e, graftmage, CounterKind::P1P1), 2);

    // Graft 1 counter onto entering Grizzly Bears -> Graftmage 1/1, Bears 3/3.
    cast_with_floating(&mut e, lk::P0, index::GRIZZLY_BEARS);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    assert_eq!(counters_on(&e, bears, CounterKind::P1P1), 1);

    // Next turn: attack with Bears (has counter) and Lions (no counter) to tap both.
    reach_their_main_phase(&mut e, lk::P1);
    reach_their_main_phase(&mut e, lk::P0);
    lk::attack(&mut e, &[bears, lions]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, bears) && lk::tapped(&e, lions));

    // Ability 1 untaps Bears (+1/+1 counter) and excludes Lions (0 counters).
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 1)],
    );
    activate(&mut e, lk::P0, vigean_graftmage(), 1);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert!(options.contains(&bears) && options.contains(&graftmage));
    assert!(
        !options.contains(&lions),
        "creature without +1/+1 counter excluded"
    );
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    assert!(!lk::tapped(&e, bears), "Bears untapped");
    assert!(lk::tapped(&e, lions));
}
