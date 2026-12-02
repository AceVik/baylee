//! `cards/creatures/promo_w2a/centaur_chieftain.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn centaur_chieftain() -> CardIndex {
    card_index("3010ff0c-8ee6-4df3-96c1-a58096586469")
}

/// Centaur Chieftain ({3}{G} 3/3 Haste Centaur):
/// "Threshold — As long as there are seven or more cards in your graveyard, this
/// creature has 'When this creature enters, creatures you control get +1/+1 and
/// gain trample until end of turn.'"
#[test]
fn centaur_chieftain_below_threshold_has_haste_but_no_etb_pump() {
    let mut e = lk::game(SEED, &[grizzly_bears()], &[], &[centaur_chieftain()], &[]);
    seed_graveyard(&mut e, lk::P0, 6);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, centaur_chieftain());
    lk::settle(&mut e);

    let chieftain = lk::obj(&e, lk::P0, centaur_chieftain());
    let bear = lk::obj(&e, lk::P0, grizzly_bears());
    assert!(keywords(&e, chieftain).contains(KeywordSet::HASTE));
    assert_eq!(pt(&e, chieftain), (3, 3));
    assert_eq!(pt(&e, bear), (2, 2));
    assert!(!keywords(&e, bear).contains(KeywordSet::TRAMPLE));
    assert!(
        lk::attackers_offered(&mut e).contains(&chieftain),
        "haste lets Centaur Chieftain attack immediately"
    );
}

#[test]
fn centaur_chieftain_at_threshold_pumps_and_grants_trample_to_your_creatures() {
    let mut e = lk::game(
        SEED,
        &[grizzly_bears()],
        &[grizzly_bears()],
        &[centaur_chieftain()],
        &[],
    );
    seed_graveyard(&mut e, lk::P0, 7);
    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 4)]);
    cast_with_floating(&mut e, lk::P0, centaur_chieftain());
    lk::settle(&mut e);

    let chieftain = lk::obj(&e, lk::P0, centaur_chieftain());
    let my_bear = lk::obj(&e, lk::P0, grizzly_bears());
    let opp_bear = lk::obj(&e, lk::P1, grizzly_bears());

    assert_eq!(pt(&e, chieftain), (4, 4));
    assert!(keywords(&e, chieftain).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, my_bear), (3, 3));
    assert!(keywords(&e, my_bear).contains(KeywordSet::TRAMPLE));
    assert_eq!(pt(&e, opp_bear), (2, 2));
    assert!(!keywords(&e, opp_bear).contains(KeywordSet::TRAMPLE));
}
