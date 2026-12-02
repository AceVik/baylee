//! Haru-Onna — {3}{G} — Creature — Spirit (2/1)
//! "When this creature enters, draw a card.
//!  Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn haru_onna() -> CardIndex {
    card_index("fead5048-3ce5-46d9-9c04-0a52f1554030")
}

fn reach_through_mists() -> CardIndex {
    card_index("c81ca8ff-92f3-481e-82f7-0673b6c74ea0")
}

#[test]
fn haru_onna_draws_on_etb_and_may_bounce_when_casting_spirit_or_arcane() {
    let mut e = lk::game(27, &[], &[], &[haru_onna(), reach_through_mists()], &[]);
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut e, lk::P0, haru_onna());
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, haru_onna()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 2);

    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, lk::P0, reach_through_mists());
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(on_battlefield(&e, lk::P0, haru_onna()).is_none());
    assert!(in_hand(&e, lk::P0, haru_onna()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 3);
}
