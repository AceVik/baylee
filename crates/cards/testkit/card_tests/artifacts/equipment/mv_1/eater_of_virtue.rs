//! Eater of Virtue: the equipped creature that dies is exiled with it, and
//! its keywords, protection and "hexproof from" go to the next one.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b6f8cc3b-b8f1-4b1a-8768-eddcb0631d80")
}

/// Whether it has each of these keywords.
fn has(e: &Engine<RegistryLookup>, id: ObjectId, keywords: KeywordSet) -> bool {
    let now = e.state().object(id).unwrap().characteristics().keywords;
    now.contains(keywords)
}

const EQUIP: u32 = 15;

/// Player 0 equips `first`, kills it and equips Hill Giant.
fn eaten(first: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let own = [card(), first, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &own, &[], &[index::MURDER], &[]);
    let first = kit::obj(&e, P0, first);
    kit::float(
        &mut e,
        P0,
        &[(ManaColor::Colorless, 2), (ManaColor::Black, 3)],
    );
    kit::use_ability(&mut e, P0, card(), EQUIP, &[first], &[]);
    kit::cast_at(&mut e, P0, index::MURDER, &[first], &[]);
    assert_eq!(kit::zone_of(&e, first), Zone::Exile, "exiled as it died");
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    assert_eq!(pt(&e, giant), (3, 3), "not equipped yet");
    assert!(!has(&e, giant, KeywordSet::FLYING));
    kit::use_ability(&mut e, P0, card(), EQUIP, &[giant], &[]);
    assert_eq!(pt(&e, giant), (5, 3));
    (e, giant)
}

#[test]
fn the_next_bearer_has_what_the_eaten_one_had() {
    let (e, giant) = eaten(index::SERRA_ANGEL);
    assert!(has(
        &e,
        giant,
        KeywordSet::FLYING.union(KeywordSet::VIGILANCE)
    ));
    assert!(
        !has(&e, giant, KeywordSet::FIRST_STRIKE),
        "the Angel had none"
    );
}

/// White Knight has first strike and protection from black, so the Giant that
/// takes over is no target for Terror.
#[test]
fn protection_is_taken_over_too() {
    let own = [card(), index::WHITE_KNIGHT, index::HILL_GIANT];
    let mut e = kit::game_now(SEED, &own, &[], &[index::SHOCK, index::TERROR], &[]);
    let knight = kit::obj(&e, P0, index::WHITE_KNIGHT);
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Colorless, 3),
            (ManaColor::Red, 1),
            (ManaColor::Black, 1),
        ],
    );
    assert!(kit::castable(&e, P0, index::TERROR), "at the Giant");
    kit::use_ability(&mut e, P0, card(), EQUIP, &[knight], &[]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[knight], &[]);
    kit::use_ability(&mut e, P0, card(), EQUIP, &[giant], &[]);
    assert!(has(&e, giant, KeywordSet::FIRST_STRIKE));
    assert!(
        !kit::castable(&e, P0, index::TERROR),
        "protection from black"
    );
}

/// Knight of Grace: first strike and hexproof from black. Its controller may
/// still aim at the next bearer with a black spell, an opponent may not.
#[test]
fn hexproof_from_a_color_is_taken_over() {
    let own = [card(), index::KNIGHT_OF_GRACE, index::HILL_GIANT];
    let mut e = kit::game_now(
        SEED,
        &own,
        &[],
        &[index::SHOCK, index::TERROR],
        &[index::TERROR],
    );
    let knight = kit::obj(&e, P0, index::KNIGHT_OF_GRACE);
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    kit::float(
        &mut e,
        P0,
        &[
            (ManaColor::Colorless, 3),
            (ManaColor::Red, 1),
            (ManaColor::Black, 1),
        ],
    );
    kit::use_ability(&mut e, P0, card(), EQUIP, &[knight], &[]);
    kit::cast_at(&mut e, P0, index::SHOCK, &[knight], &[]);
    kit::use_ability(&mut e, P0, card(), EQUIP, &[giant], &[]);
    assert!(has(&e, giant, KeywordSet::FIRST_STRIKE));
    assert!(kit::castable(&e, P0, index::TERROR), "its controller may");
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Black, 2)]);
    assert!(!kit::castable(&e, P1, index::TERROR), "an opponent may not");
}
