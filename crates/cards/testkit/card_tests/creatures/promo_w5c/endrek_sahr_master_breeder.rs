//! `cards/sets/2006/src/tsp/endrek_sahr_master_breeder.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn endrek_sahr_master_breeder() -> CardIndex {
    card_index("47a0079f-3544-45bc-a32a-bd93844c8c43")
}

#[test]
fn endrek_sahr_creates_thrulls_per_creature_mv_and_sacrifices_at_seven() {
    let mut e = lk::game(
        SEED,
        &[endrek_sahr_master_breeder()],
        &[],
        &[
            index::MEMNITE,
            grizzly_bears(),
            serra_angel(),
            lightning_bolt(),
        ],
        &[],
    );
    let count_thrulls = |e: &Engine<RegistryLookup>| {
        e.state()
            .battlefield_view()
            .iter()
            .filter(|id| {
                e.state().object(**id).is_some_and(|o| {
                    o.controller == lk::P0
                        && o.token.is_some()
                        && o.characteristics()
                            .subtypes
                            .contains(baylee_core::generated::subtypes::creature::THRULL)
                })
            })
            .count()
    };

    // Noncreature spell and MV-0 creature create 0 Thrulls.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[], &[lk::P1]);
    cast_with_floating(&mut e, lk::P0, index::MEMNITE);
    lk::settle(&mut e);
    assert_eq!(count_thrulls(&e), 0);

    // Cast Grizzly Bears (MV 2) -> 2 Thrulls -> Endrek Sahr remains.
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    assert_eq!(count_thrulls(&e), 2);
    assert!(on_battlefield(&e, lk::P0, endrek_sahr_master_breeder()).is_some());

    // Cast Serra Angel (MV 5) -> +5 Thrulls = 7 -> state trigger sacrifices Endrek Sahr.
    lk::float(&mut e, lk::P0, &[(ManaColor::White, 5)]);
    cast_with_floating(&mut e, lk::P0, serra_angel());
    lk::settle(&mut e);
    assert_eq!(count_thrulls(&e), 7);
    assert!(in_graveyard(&e, lk::P0, endrek_sahr_master_breeder()).is_some());
}
