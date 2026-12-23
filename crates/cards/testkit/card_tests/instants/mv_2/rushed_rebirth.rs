//! Rushed Rebirth, played: when the chosen creature dies, a cheaper one takes its place.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8ee64f9d-54c4-4a75-a8ac-6bb0a060b960")
}

#[test]
fn its_death_fetches_a_creature_with_lesser_mana_value() {
    let mut e = kit::game_now(
        SEED,
        &[],
        &[index::HILL_GIANT],
        &[card(), gray_ogre(), index::HILL_GIANT],
        &[],
    );
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    let cheaper = hand_to_library_top(&mut e, P0, gray_ogre());
    let equal = hand_to_library_top(&mut e, P0, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, card(), &[giant], &[]);
    kill(&mut e, giant);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert!(
        offered.contains(&cheaper) && !offered.contains(&equal),
        "lesser, not equal"
    );
    kit::choose(&mut e, &[cheaper]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, cheaper), Zone::Battlefield);
    assert!(kit::tapped(&e, cheaper));
}

#[test]
fn below_zero_there_is_nothing() {
    let mut e = kit::game_now(SEED, &[ornithopter()], &[], &[card(), ornithopter()], &[]);
    let thopter = kit::obj(&e, P0, ornithopter());
    let other = hand_to_library_top(&mut e, P0, ornithopter());
    kit::float(&mut e, P0, &[(ManaColor::Black, 1), (ManaColor::Green, 1)]);
    kit::cast_at(&mut e, P0, card(), &[thopter], &[]);
    kill(&mut e, thopter);
    kit::resolve_with(&mut e, &[other]);
    assert_eq!(kit::zone_of(&e, other), Zone::Library);
}
