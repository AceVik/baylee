//! Pristine Angel — {4}{W}{W} — Creature — Angel (4/4)
//! "Flying; As long as this creature is untapped, it has protection from artifacts and
//!  from each color. Whenever you cast a spell, you may untap this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn pristine_angel() -> CardIndex {
    card_index("275f70e9-a5b8-4eeb-935d-8f4cffc3293b")
}

fn reach_through_mists() -> CardIndex {
    card_index("c81ca8ff-92f3-481e-82f7-0673b6c74ea0")
}

#[test]
fn pristine_angel_has_protection_while_untapped_and_untaps_when_you_cast_a_spell() {
    let mut e = lk::game(
        30,
        &[pristine_angel(), grizzly_bears()],
        &[],
        &[reach_through_mists()],
        &[lightning_bolt(), lightning_bolt()],
    );
    let angel = lk::obj(&e, lk::P0, pristine_angel());
    let bears = lk::obj(&e, lk::P0, grizzly_bears());
    assert!(keywords(&e, angel).contains(KeywordSet::FLYING));
    assert!(!lk::tapped(&e, angel));

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("expected Bolt target choice, got {:?}", e.pending());
    };
    assert!(!options.contains(&angel));
    assert!(options.contains(&bears));
    lk::aim(&mut e, &[bears], &[]);
    lk::settle(&mut e);

    let _ = lk::attack(&mut e, &[angel]);
    lk::block(&mut e, &[]);
    lk::through_combat(&mut e);
    assert!(lk::tapped(&e, angel));
    assert_eq!(lk::life(&e, lk::P1), 16);

    lk::pass_once(&mut e);
    lk::float(&mut e, lk::P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P1, lightning_bolt());
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!(
            "expected tapped Angel to be targetable, got {:?}",
            e.pending()
        );
    };
    assert!(options.contains(&angel));
    lk::aim(&mut e, &[angel], &[]);

    if matches!(e.pending(), Pending::Priority { player, .. } if *player == lk::P1) {
        lk::pass_once(&mut e);
    }
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, reach_through_mists());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(!lk::tapped(&e, angel));
    assert!(on_battlefield(&e, lk::P0, pristine_angel()).is_some());
    assert_eq!(lk::damage_on(&e, angel), 0);
}
