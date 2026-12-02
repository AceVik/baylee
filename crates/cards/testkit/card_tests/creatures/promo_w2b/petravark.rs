//! `crates/cards/sets/2002/src/tor/petravark.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn petravark() -> CardIndex {
    card_index("aedf022c-6065-42cb-85bb-225ae1650a5c")
}

/// Petravark ({3}{R} 2/2 Nightmare Beast):
/// ETB exiles target land; LTB returns the exiled card to the battlefield under
/// its owner's control.
#[test]
fn petravark_exiles_target_land_and_returns_it_under_owners_control_on_ltb() {
    let mut e = lk::game(
        SEED,
        &[],
        &[island()],
        &[petravark(), index::LIGHTNING_BOLT],
        &[],
    );
    let opp_island = lk::obj(&e, lk::P1, island());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, petravark());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    lk::aim(&mut e, &[opp_island], &[]);
    lk::settle(&mut e);

    let vark = lk::obj(&e, lk::P0, petravark());
    assert_eq!(pt(&e, vark), (2, 2));
    assert!(on_battlefield(&e, lk::P1, island()).is_none());
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(), 1);

    // Kill Petravark -> Island returns to battlefield under P1's (its owner's) control.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, index::LIGHTNING_BOLT, &[vark], &[]);

    assert!(in_graveyard(&e, lk::P0, petravark()).is_some());
    assert!(on_battlefield(&e, lk::P1, island()).is_some());
    assert!(on_battlefield(&e, lk::P0, island()).is_none());
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(), 0);
}
