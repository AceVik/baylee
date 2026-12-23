//! Eye of Nidhogg: whoever wears it is a small black dragon.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

use baylee_core::color::{Color, ColorSet};
use baylee_core::generated::subtypes::creature;

const EYE: CardIndex = index::EYE_OF_NIDHOGG;
const WURM: CardIndex = index::CRAW_WURM;

/// "Enchanted creature is a black Dragon with base power and toughness 4/2,
/// has flying and deathtouch, and is goaded": nothing else is left of its
/// color and its creature type, and it has to attack.
#[test]
fn the_wearer_is_a_black_dragon_and_nothing_else() {
    let mut e = kit::game_now(SEED, &[], &[WURM], &[EYE], &[]);
    let wurm = kit::obj(&e, P1, WURM);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, EYE, &[wurm], &[]);
    let worn = e.state().object(wurm).unwrap().characteristics();
    assert_eq!(worn.colors, ColorSet::from_slice(&[Color::Black]));
    assert!(worn.subtypes.contains(creature::DRAGON) && !worn.subtypes.contains(creature::WURM));
    assert_eq!(pt(&e, wurm), (4, 2));
    let both = KeywordSet::FLYING.union(KeywordSet::DEATHTOUCH);
    assert!(both.difference(keywords(&e, wurm)).is_empty());
    pass_until(&mut e, |e| {
        e.state().turn.active == P1 && matches!(e.pending(), Pending::ChooseAttackers { .. })
    });
    let idle = PlayerAction::DeclareAttackers { attackers: vec![] };
    assert!(e.apply(P1, idle).is_err(), "it is goaded");
}

/// "When Eye of Nidhogg is put into a graveyard from the battlefield, return it
/// to its owner's hand."
#[test]
fn it_comes_back_to_the_hand() {
    let mut e = kit::game_now(SEED, &[], &[WURM], &[EYE], &[]);
    let wurm = kit::obj(&e, P1, WURM);
    kit::float(&mut e, P0, &[(ManaColor::Black, 3)]);
    kit::cast_at(&mut e, P0, EYE, &[wurm], &[]);
    bury(&mut e, &[wurm]);
    e.refresh_offer();
    kit::settle(&mut e);
    assert!(in_hand(&e, P0, EYE).is_some());
}
