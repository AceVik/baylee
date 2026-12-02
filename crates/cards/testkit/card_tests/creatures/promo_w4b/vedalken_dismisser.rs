//! `crates/cards/sets/2005/src/psal/vedalken_dismisser.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn vedalken_dismisser() -> CardIndex {
    card_index("e6ed8820-4276-4ead-ba82-4654a92c415d")
}

/// Vedalken Dismisser ({5}{U} 2/2 Vedalken Wizard):
/// "When this creature enters, put target creature on top of its owner's
/// library."
#[test]
fn vedalken_dismisser_puts_target_creature_on_top_of_owners_library() {
    let mut e = lk::game(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[vedalken_dismisser()],
        &[],
    );
    let giant = lk::obj(&e, lk::P1, index::HILL_GIANT);
    let lib_before = library_size(&e, lk::P1);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Blue, 1), (ManaColor::Colorless, 5)],
    );
    cast_with_floating(&mut e, lk::P0, vedalken_dismisser());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[giant], &[]);
    lk::settle(&mut e);

    assert_eq!(lk::zone_of(&e, giant), Zone::Library);
    assert_eq!(library_size(&e, lk::P1), lib_before + 1);
    assert_eq!(
        e.state().zones.list(ZoneLocation::Library(lk::P1)).last(),
        Some(&giant),
        "Hill Giant is placed on top of its owner's library"
    );
}
