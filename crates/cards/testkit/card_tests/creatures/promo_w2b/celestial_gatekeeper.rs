//! `crates/cards/sets/2003/src/lgn/celestial_gatekeeper.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn celestial_gatekeeper() -> CardIndex {
    card_index("a7726d8c-7539-43bc-9614-418fa12c0912")
}

/// Celestial Gatekeeper ({3}{W}{W} 2/2 Bird Cleric, Flying):
/// "When this creature dies, exile it, then return up to two target Bird and/or
/// Cleric permanent cards from your graveyard to the battlefield."
#[test]
fn celestial_gatekeeper_exiles_itself_on_death_and_reanimates_up_to_two_birds_or_clerics() {
    let mut e = lk::game(
        SEED,
        &[
            celestial_gatekeeper(),
            index::SUNTAIL_HAWK,
            index::MOTHER_OF_RUNES,
            index::GRIZZLY_BEARS,
        ],
        &[],
        &[index::LIGHTNING_BOLT],
        &[],
    );
    let gatekeeper = lk::obj(&e, lk::P0, celestial_gatekeeper());
    let hawk = lk::obj(&e, lk::P0, index::SUNTAIL_HAWK);
    let mother = lk::obj(&e, lk::P0, index::MOTHER_OF_RUNES);
    let bears = lk::obj(&e, lk::P0, index::GRIZZLY_BEARS);
    assert!(keywords(&e, gatekeeper).contains(KeywordSet::FLYING));
    bury(&mut e, &[hawk, mother, bears]);

    // Kill Celestial Gatekeeper -> dies trigger targets Bird and Cleric, excluding Bear.
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    lk::announce(
        &mut e,
        lk::P0,
        index::LIGHTNING_BOLT,
        0,
        0,
        &[gatekeeper],
        &[],
    );
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        options, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((min, max), (0, 2));
    assert!(options.contains(&hawk), "Bird card is a legal target");
    assert!(options.contains(&mother), "Cleric card is a legal target");
    assert!(
        !options.contains(&bears),
        "non-Bird, non-Cleric Bear is excluded"
    );

    lk::aim(&mut e, &[hawk, mother], &[]);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, celestial_gatekeeper()).is_none());
    assert!(
        e.state()
            .zones
            .list(ZoneLocation::Exile(lk::P0))
            .iter()
            .any(|&id| {
                e.state()
                    .object(id)
                    .is_some_and(|o| o.card.is_some_and(|c| c.index == celestial_gatekeeper()))
            }),
        "Celestial Gatekeeper exiles itself when its dies trigger resolves"
    );
    assert!(on_battlefield(&e, lk::P0, index::SUNTAIL_HAWK).is_some());
    assert!(on_battlefield(&e, lk::P0, index::MOTHER_OF_RUNES).is_some());
    assert!(in_graveyard(&e, lk::P0, index::GRIZZLY_BEARS).is_some());
}
