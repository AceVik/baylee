//! `crates/cards/sets/2002/src/tor/petradon.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn petradon() -> CardIndex {
    card_index("ef2e711f-7362-4eed-8f91-f3d653e7f434")
}

/// Petradon ({6}{R}{R} 5/6 Nightmare Beast):
/// ETB exiles two target lands; LTB returns both exiled lands under their
/// owners' control; "{R}: This creature gets +1/+0 until end of turn."
#[test]
fn petradon_exiles_two_lands_returns_them_on_ltb_and_firebreathes() {
    let mut e = lk::game(
        SEED,
        &[forest()],
        &[island(), swamp()],
        &[petradon(), swords_to_plowshares()],
        &[],
    );
    let my_forest = lk::obj(&e, lk::P0, forest());
    let opp_island = lk::obj(&e, lk::P1, island());

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Red, 2), (ManaColor::Colorless, 6)],
    );
    cast_with_floating(&mut e, lk::P0, petradon());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        unreachable!()
    };
    assert_eq!((min, max), (2, 2), "must exile two target lands");
    lk::aim(&mut e, &[my_forest, opp_island], &[]);
    lk::settle(&mut e);

    let p = lk::obj(&e, lk::P0, petradon());
    assert_eq!(pt(&e, p), (5, 6));
    assert!(on_battlefield(&e, lk::P0, forest()).is_none());
    assert!(on_battlefield(&e, lk::P1, island()).is_none());
    assert!(on_battlefield(&e, lk::P1, swamp()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P0)).len(), 1);
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(), 1);

    // Firebreathing: {R} gives +1/+0 until end of turn.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 2)]);
    lk::use_ability(&mut e, lk::P0, petradon(), 0, &[], &[]);
    lk::use_ability(&mut e, lk::P0, petradon(), 0, &[], &[]);
    assert_eq!(pt(&e, p), (7, 6));

    // Leaving the battlefield returns both exiled lands under their owners' control.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 1)]);
    lk::cast_at(&mut e, lk::P0, swords_to_plowshares(), &[p], &[]);

    assert!(on_battlefield(&e, lk::P0, petradon()).is_none());
    assert!(on_battlefield(&e, lk::P0, forest()).is_some());
    assert!(on_battlefield(&e, lk::P1, island()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Exile(lk::P1)).len(), 0);
    assert!(on_battlefield(&e, lk::P1, swamp()).is_some());
}
