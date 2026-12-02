//! `cards/creatures/promo_w3/iron_barb_hellion.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn iron_barb_hellion() -> CardIndex {
    card_index("6ec9f9a9-9e66-4d81-ae22-dc0de596acd5")
}

/// Iron-Barb Hellion ({5}{R} 5/4 Haste Hellion Beast):
/// "This creature can't block."
#[test]
fn iron_barb_hellion_attacks_the_turn_it_enters_with_haste() {
    let mut e = lk::game(SEED, &[], &[], &[iron_barb_hellion()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Colorless, 5), (ManaColor::Red, 1)],
    );
    cast_with_floating(&mut e, lk::P0, iron_barb_hellion());
    lk::settle(&mut e);

    let hellion = lk::obj(&e, lk::P0, iron_barb_hellion());
    assert_eq!(pt(&e, hellion), (5, 4));
    assert!(keywords(&e, hellion).contains(KeywordSet::HASTE));
    assert!(keywords(&e, hellion).contains(KeywordSet::CANT_BLOCK));

    let _offer = lk::attack(&mut e, &[hellion]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert_eq!(lk::life(&e, lk::P1), 15);
}

#[test]
fn iron_barb_hellion_cannot_block() {
    let mut e = lk::game(SEED, &[iron_barb_hellion()], &[grizzly_bears()], &[], &[]);
    let hellion = lk::obj(&e, lk::P0, iron_barb_hellion());
    let bear = lk::obj(&e, lk::P1, grizzly_bears());

    reach_their_main_phase(&mut e, lk::P1);
    let offer = lk::attack(&mut e, &[bear]);
    assert!(
        !lk::may_block(&offer, hellion, bear),
        "Iron-Barb Hellion cannot block even while untapped"
    );
}
