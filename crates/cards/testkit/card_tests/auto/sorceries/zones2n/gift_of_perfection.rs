//! Gift of Perfection (TRC), played.

use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, zones2_kit as kit};
use baylee_cards_dsl::CounterKind;
use baylee_core::generated::index;
use baylee_core::generated::subtypes;

/// "Each opponent reveals cards from the top of their library until they reveal
/// a creature card. Assimilate one of the creature cards revealed this way.
/// Then each opponent puts the other cards they revealed this way on the bottom
/// of their library in a random order. (To assimilate a card, put it onto the
/// battlefield under your control with a +1/+1 counter. It's a Borg artifact
/// creature and loses all other creature types.)"
#[test]
fn the_gift_assimilates_one_creature_and_buries_the_rest() {
    let p2 = PlayerId::new(2);
    let mut e = kit::table_now(
        SEED,
        &[
            (&[], &[index::GIFT_OF_PERFECTION]),
            (&[], &[index::GRIZZLY_BEARS, index::DIVINATION]),
            (&[], &[index::SERRA_ANGEL]),
        ],
    );
    let bears = lk::put_on_top(&mut e, lk::P1, index::GRIZZLY_BEARS);
    let sorcery = lk::put_on_top(&mut e, lk::P1, index::DIVINATION);
    let angel = lk::put_on_top(&mut e, p2, index::SERRA_ANGEL);
    let below = [lk::top_of(&e, lk::P1, 3)[2], lk::top_of(&e, p2, 2)[1]];
    kit::cast_rich(&mut e, lk::P0, index::GIFT_OF_PERFECTION);
    let (asked, creatures) = lk::card_choice(&mut e);
    assert_eq!((asked, creatures), (lk::P0, vec![bears, angel]));
    lk::choose(&mut e, &[angel]);
    lk::settle(&mut e);

    let borg = e.state().object(angel).expect("object exists");
    assert_eq!((borg.zone, borg.controller), (Zone::Battlefield, lk::P0));
    let chars = borg.characteristics();
    assert!(chars.types.contains(TypeSet::ARTIFACT) && chars.types.contains(TypeSet::CREATURE));
    assert!(chars.subtypes.contains(subtypes::creature::BORG));
    assert!(!chars.subtypes.contains(subtypes::creature::ANGEL));
    assert!(chars.keywords.contains(KeywordSet::FLYING), "its own text");
    assert_eq!(pt(&e, angel), (5, 5));
    assert_eq!(counters_on(&e, angel, CounterKind::P1P1), 1);

    let mut buried = kit::library(&e, lk::P1)[..2].to_vec();
    buried.sort();
    let mut others = vec![bears, sorcery];
    others.sort();
    assert_eq!(buried, others, "at the bottom, under everything else");
    assert_eq!(lk::top_of(&e, lk::P1, 1), below[..1]);
    assert_eq!(lk::top_of(&e, p2, 1), below[1..]);
}

/// Libraries without a creature card: everything is revealed, nothing is
/// assimilated and nobody is asked.
#[test]
fn the_gift_finds_no_creature() {
    let mut e = kit::table_now(SEED, &[(&[], &[index::GIFT_OF_PERFECTION]), (&[], &[])]);
    let before = kit::library(&e, lk::P1).len();
    kit::cast_rich(&mut e, lk::P0, index::GIFT_OF_PERFECTION);
    lk::settle(&mut e);
    assert_eq!(kit::library(&e, lk::P1).len(), before);
}
