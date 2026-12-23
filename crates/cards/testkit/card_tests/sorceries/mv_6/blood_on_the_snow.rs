//! Blood on the Snow, played: everything dies, and the snow mana says what may come back.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("45f386ba-ad62-4c0e-b6ad-ae02ca8f2bec")
}

#[test]
fn the_snow_mana_spent_bounds_what_returns() {
    let mut board = vec![index::SNOW_COVERED_SWAMP; 3];
    board.extend_from_slice(&[swamp(), swamp(), swamp(), gray_ogre(), serra_angel()]);
    let mut e = kit::game_now(SEED, &board, &[index::HILL_GIANT], &[card()], &[]);
    let ogre = kit::obj(&e, P0, gray_ogre());
    let angel = kit::obj(&e, P0, serra_angel());
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    tap_all_mana(&mut e, P0);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[]);
    let (player, offered) = kit::card_choice(&mut e);
    assert_eq!(player, P0);
    assert_eq!(offered, vec![ogre], "three snow mana: the Angel costs five");
    kit::choose(&mut e, &[ogre]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, ogre), Zone::Battlefield);
    assert_eq!(kit::zone_of(&e, angel), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
}

#[test]
fn the_other_mode_spares_creatures() {
    let board = [index::SNOW_COVERED_SWAMP; 6];
    let mut e = kit::game_now(SEED, &board, &[gray_ogre()], &[card(), serra_angel()], &[]);
    let angel = kit::into_graveyard(&mut e, P0, serra_angel());
    tap_all_mana(&mut e, P0);
    kit::announce(&mut e, P0, card(), 1, 0, &[], &[]);
    kit::resolve_with(&mut e, &[angel]);
    assert!(on_battlefield(&e, P1, gray_ogre()).is_some());
    assert_eq!(
        kit::zone_of(&e, angel),
        Zone::Battlefield,
        "six snow mana are enough"
    );
}
