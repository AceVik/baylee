//! Surge of Salvation: nobody reaches you, and black and red sources do no harm.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("b9a62c6b-5848-44b1-932b-8d5de2560976")
}

/// "You and permanents you control gain hexproof until end of turn."
#[test]
fn neither_you_nor_your_permanents_can_be_targeted() {
    let (bears, bolt) = (index::GRIZZLY_BEARS, index::LIGHTNING_BOLT);
    let mut e = kit::game_now(SEED, &[bears], &[bears], &[card()], &[bolt]);
    let theirs = kit::obj(&e, P1, bears);
    kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P1, bolt);
    let Pending::ChooseTargets {
        options,
        player_options,
        ..
    } = e.pending()
    else {
        panic!("a target was expected, got {:?}", e.pending())
    };
    assert_eq!(options.as_slice(), [theirs]);
    assert_eq!(player_options.as_slice(), [P1]);
}

/// "Prevent all damage that black and/or red sources would deal to creatures
/// you control this turn." The red Piker does nothing, the green Bears do.
#[test]
fn only_black_and_red_sources_are_held_off() {
    for (blocker, dealt) in [(index::GOBLIN_PIKER, 0), (index::GRIZZLY_BEARS, 2)] {
        let giant = index::HILL_GIANT;
        let mut e = kit::game_now(SEED, &[giant], &[blocker], &[card()], &[]);
        let (mine, theirs) = (kit::obj(&e, P0, giant), kit::obj(&e, P1, blocker));
        kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
        kit::cast_at(&mut e, P0, card(), &[], &[]);
        kit::attack(&mut e, &[mine]);
        kit::block(&mut e, &[(theirs, mine)]);
        kit::through_combat(&mut e);
        assert_eq!(kit::damage_on(&e, mine), dealt);
        assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    }
}
