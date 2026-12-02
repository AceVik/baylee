//! `cards/creatures/promo_w1a/revenant.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn revenant() -> CardIndex {
    card_index("05fc62d3-9b3c-409a-a623-9f81f395a5a0")
}

/// Revenant ({4}{B} */* Spirit, Flying):
/// "Revenant's power and toughness are each equal to the number of creature
/// cards in your graveyard."
#[test]
fn revenant_counts_only_creature_cards_in_your_graveyard_and_updates_dynamically() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears(), llanowar_elves(), forest()],
        &[gray_ogre()],
        &[revenant(), lightning_bolt()],
        &[],
    );
    let my_bears = lk::obj(&e, lk::P0, grizzly_bears());
    let my_elf = lk::obj(&e, lk::P0, llanowar_elves());
    let my_forest = lk::obj(&e, lk::P0, forest());
    let their_ogre = lk::obj(&e, lk::P1, gray_ogre());
    bury(&mut e, &[my_bears, my_forest, their_ogre]);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Black, 5), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut e, lk::P0, revenant());
    lk::settle(&mut e);

    let rev = lk::obj(&e, lk::P0, revenant());
    assert!(keywords(&e, rev).contains(KeywordSet::FLYING));
    assert_eq!(
        pt(&e, rev),
        (1, 1),
        "only P0's Grizzly Bears counts (ignores P0's Forest and P1's Gray Ogre)"
    );

    // Putting another creature into P0's graveyard grows Revenant to 2/2.
    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[my_elf], &[]);
    assert!(in_graveyard(&e, lk::P0, llanowar_elves()).is_some());
    assert_eq!(pt(&e, rev), (2, 2));
}
