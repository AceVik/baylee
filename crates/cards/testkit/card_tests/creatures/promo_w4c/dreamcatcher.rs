//! Dreamcatcher — {U} — Creature — Spirit (1/1)
//! "Whenever you cast a Spirit or Arcane spell, you may sacrifice this creature. If you do,
//!  draw a card."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn dreamcatcher() -> CardIndex {
    card_index("61529c3a-9b7e-4e73-9f6e-58c992ef1ffc")
}

fn reach_through_mists() -> CardIndex {
    card_index("c81ca8ff-92f3-481e-82f7-0673b6c74ea0")
}

#[test]
fn dreamcatcher_may_sacrifice_on_spirit_or_arcane_cast_to_draw_a_card() {
    let mut e = lk::game(
        15,
        &[dreamcatcher()],
        &[],
        &[savannah_lions(), reach_through_mists()],
        &[],
    );
    lk::float(
        &mut e,
        lk::P0,
        &[(ManaColor::White, 1), (ManaColor::Blue, 1)],
    );
    cast_with_floating(&mut e, lk::P0, savannah_lions());
    lk::settle(&mut e);
    assert!(on_battlefield(&e, lk::P0, dreamcatcher()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 1);

    cast_with_floating(&mut e, lk::P0, reach_through_mists());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseCards { .. })
    });
    let Pending::ChooseCards { options, .. } = e.pending().clone() else {
        unreachable!();
    };
    e.apply(
        lk::P0,
        PlayerAction::ChooseObjects {
            objects: vec![options[0]],
        },
    )
    .unwrap();
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, dreamcatcher()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 2);
}
