//! `cards/creatures/promo_w2a/boneshard_slasher.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn boneshard_slasher() -> CardIndex {
    card_index("1098ff82-8cad-4283-8493-5492f12ea200")
}

/// Boneshard Slasher ({1}{B} 1/1 Flying Horror):
/// "Threshold — As long as there are seven or more cards in your graveyard, this
/// creature gets +2/+2 and has 'When this creature becomes the target of a spell
/// or ability, sacrifice it.'"
#[test]
fn boneshard_slasher_below_threshold_stays_1_1_and_survives_targeting() {
    let mut e = lk::game(SEED, &[], &[], &[boneshard_slasher(), giant_growth()], &[]);
    seed_graveyard(&mut e, lk::P0, 5);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P0, boneshard_slasher());
    lk::settle(&mut e);

    let slasher = lk::obj(&e, lk::P0, boneshard_slasher());
    assert!(keywords(&e, slasher).contains(KeywordSet::FLYING));
    assert_eq!(
        pt(&e, slasher),
        (1, 1),
        "five cards is below threshold (six after Giant Growth resolves)"
    );

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[slasher], &[]);
    assert_eq!(lk::zone_of(&e, slasher), Zone::Battlefield);
    assert_eq!(pt(&e, slasher), (4, 4), "no sacrifice trigger below seven");
}

#[test]
fn boneshard_slasher_at_threshold_is_3_3_and_sacrifices_when_targeted() {
    let mut e = lk::game(SEED, &[], &[], &[boneshard_slasher(), giant_growth()], &[]);
    seed_graveyard(&mut e, lk::P0, 7);
    lk::float(&mut e, lk::P0, &[(ManaColor::Black, 2)]);
    cast_with_floating(&mut e, lk::P0, boneshard_slasher());
    lk::settle(&mut e);

    let slasher = lk::obj(&e, lk::P0, boneshard_slasher());
    assert_eq!(pt(&e, slasher), (3, 3), "threshold grants +2/+2");

    lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
    lk::cast_at(&mut e, lk::P0, giant_growth(), &[slasher], &[]);
    assert_eq!(
        lk::zone_of(&e, slasher),
        Zone::Graveyard,
        "threshold BecomesTarget trigger sacrifices Boneshard Slasher"
    );
}
