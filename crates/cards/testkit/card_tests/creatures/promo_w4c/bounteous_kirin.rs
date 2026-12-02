//! Bounteous Kirin — {5}{G}{G} — Legendary Creature — Kirin Spirit (4/4)
//! "Flying; Whenever you cast a Spirit or Arcane spell, you may gain life equal to that
//!  spell's mana value."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn bounteous_kirin() -> CardIndex {
    card_index("31d572b8-2c5e-4819-b2a6-e7ef90872d9e")
}

fn venerable_kumo() -> CardIndex {
    card_index("3910a155-89dc-45fe-98ec-762e8e42f052")
}

fn reach_through_mists() -> CardIndex {
    card_index("c81ca8ff-92f3-481e-82f7-0673b6c74ea0")
}

#[test]
fn bounteous_kirin_gains_life_equal_to_cast_spirit_or_arcane_mana_value() {
    let mut e = lk::game(
        9,
        &[bounteous_kirin()],
        &[],
        &[grizzly_bears(), venerable_kumo(), reach_through_mists()],
        &[],
    );
    let kirin = lk::obj(&e, lk::P0, bounteous_kirin());
    assert!(keywords(&e, kirin).contains(KeywordSet::FLYING));

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut e, lk::P0, grizzly_bears());
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 20);

    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 4)],
    );
    cast_with_floating(&mut e, lk::P0, venerable_kumo());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 25);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, reach_through_mists());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, lk::P0), 26);
}
