//! Cemetery Illuminator: a creature in exile opens the library to creatures,
//! once a turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("14fe4531-96cd-415b-aa4a-b41fd271d902")
}

/// "Once each turn, you may cast a spell from the top of your library if it
/// shares a card type with a card exiled with this creature."
#[test]
fn the_top_card_is_cast_while_it_shares_a_type() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let buried = kit::into_graveyard(&mut e, P1, index::HILL_GIANT);
    let second = kit::put_on_top(&mut e, P0, index::GRIZZLY_BEARS);
    let first = kit::put_on_top(&mut e, P0, index::LLANOWAR_ELVES);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[buried]);
    assert_eq!(kit::zone_of(&e, buried), Zone::Exile);
    kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
    assert!(
        kit::castable(&e, P0, index::LLANOWAR_ELVES),
        "a creature spell"
    );
    kit::cast_at(&mut e, P0, index::LLANOWAR_ELVES, &[], &[]);
    assert_eq!(kit::zone_of(&e, first), Zone::Battlefield);
    assert_eq!(kit::top_of(&e, P0, 1), [second]);
    assert!(
        !kit::castable(&e, P0, index::GRIZZLY_BEARS),
        "once each turn"
    );
}

/// An artifact on top shares nothing with a creature card.
#[test]
fn another_type_stays_where_it_is() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    let buried = kit::into_graveyard(&mut e, P1, index::HILL_GIANT);
    kit::put_on_top(&mut e, P0, index::SOL_RING);
    cast_with_floating(&mut e, P0, card());
    kit::resolve_with(&mut e, &[buried]);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 5)]);
    assert!(!kit::castable(&e, P0, index::SOL_RING));
}
