//! Cemetery Gatekeeper: a creature card in exile, and whoever casts a
//! creature pays.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("fa450433-85b0-4f95-bd4e-f141ba036bee")
}

/// "Exile a card from a graveyard": from anyone's. "If it shares a card type
/// with the exiled card, this creature deals 2 damage to that player": a
/// creature spell does with a creature card, a land and an artifact do not.
#[test]
fn a_creature_in_exile_makes_creature_spells_hurt() {
    let hand = [card(), index::GRIZZLY_BEARS, index::SOL_RING, index::FOREST];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let buried = kit::into_graveyard(&mut e, P1, index::HILL_GIANT);
    cast_with_floating(&mut e, P0, card());
    let (chooser, offered) = kit::card_choice(&mut e);
    assert_eq!((chooser, offered), (P0, vec![buried]));
    kit::choose(&mut e, &[buried]);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, buried), Zone::Exile);
    let before = kit::life(&e, P0);
    play_land(&mut e, P0, index::FOREST);
    kit::settle(&mut e);
    kit::cast_at(&mut e, P0, index::SOL_RING, &[], &[]);
    assert_eq!(kit::life(&e, P0), before, "neither is a creature");
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(kit::life(&e, P0), before - 2);
}

/// A land in exile: the land drop is what hurts.
#[test]
fn a_land_in_exile_makes_land_drops_hurt() {
    let hand = [card(), index::GRIZZLY_BEARS, index::FOREST];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    let buried = kit::into_graveyard(&mut e, P1, index::ISLAND);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[buried]);
    let before = kit::life(&e, P0);
    kit::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
    assert_eq!(kit::life(&e, P0), before);
    play_land(&mut e, P0, index::FOREST);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), before - 2);
}
