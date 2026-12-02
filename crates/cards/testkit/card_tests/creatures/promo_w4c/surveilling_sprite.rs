//! Surveilling Sprite — {1}{U} — Creature — Faerie Rogue (1/1)
//! "Flying; When this creature dies, you may draw a card."

#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;

fn surveilling_sprite() -> CardIndex {
    card_index("449142ff-7190-471b-99a5-f77095a827dd")
}

#[test]
fn surveilling_sprite_has_flying_and_may_draw_a_card_on_death() {
    let mut e = lk::game(
        45,
        &[surveilling_sprite()],
        &[],
        &[lightning_bolt()],
        &[],
    );
    let sprite = lk::obj(&e, lk::P0, surveilling_sprite());
    assert!(keywords(&e, sprite).contains(KeywordSet::FLYING));

    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, lk::P0, lightning_bolt());
    lk::aim(&mut e, &[sprite], &[]);
    pass_until(&mut e, |e| matches!(e.pending(), Pending::YesNo { .. }));
    lk::yes_no(&mut e, true);
    lk::settle(&mut e);

    assert!(in_graveyard(&e, lk::P0, surveilling_sprite()).is_some());
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(lk::P0)).len(), 1);
}
