//! Fiddlehead Kami — {4}{G} — Creature — Spirit (3/3)
//! "Whenever you cast a Spirit or Arcane spell, regenerate this creature."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn fiddlehead_kami() -> CardIndex {
    card_index("7392c58b-1ba9-4cf3-8449-aa5de3c42130")
}

fn reach_through_mists() -> CardIndex {
    card_index("c81ca8ff-92f3-481e-82f7-0673b6c74ea0")
}

#[test]
fn fiddlehead_kami_regenerates_when_you_cast_a_spirit_or_arcane_spell() {
    let mut e = lk::game(
        18,
        &[fiddlehead_kami()],
        &[],
        &[reach_through_mists(), lightning_bolt()],
        &[],
    );
    let kami = lk::obj(&e, lk::P0, fiddlehead_kami());
    lk::float(&mut e, lk::P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, reach_through_mists());
    lk::settle(&mut e);

    lk::cast_at(&mut e, lk::P0, lightning_bolt(), &[kami], &[]);
    assert!(on_battlefield(&e, lk::P0, fiddlehead_kami()).is_some());
    assert!(lk::tapped(&e, kami));
    assert_eq!(lk::damage_on(&e, kami), 0);
}
