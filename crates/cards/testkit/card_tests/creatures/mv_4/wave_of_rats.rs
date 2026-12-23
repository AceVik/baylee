//! Wave of Rats: back from the graveyard on the turn it got through.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ccb0f59b-7947-4563-9e16-5d23246f4232")
}

/// "When this creature dies, if it dealt combat damage to a player this
/// turn": a hit brings it back once, as a new object that has hit nobody.
#[test]
fn it_comes_back_on_the_turn_it_hit() {
    for blocked in [false, true] {
        let walls: &[CardIndex] = if blocked {
            &[index::WALL_OF_STONE]
        } else {
            &[]
        };
        let mut e = kit::game_now(SEED, &[card()], walls, &[], &[]);
        let rats = kit::obj(&e, P0, card());
        kit::attack(&mut e, &[rats]);
        if blocked {
            let wall = kit::obj(&e, P1, index::WALL_OF_STONE);
            kit::block(&mut e, &[(wall, rats)]);
        } else {
            kit::block(&mut e, &[]);
        }
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), if blocked { 20 } else { 16 });
        kill(&mut e, rats);
        assert_eq!(on_battlefield(&e, P0, card()).is_some(), !blocked);
        if let Some(back) = on_battlefield(&e, P0, card()) {
            kill(&mut e, back);
            assert!(on_battlefield(&e, P0, card()).is_none(), "a new object");
        }
    }
}

/// Blitz: haste, a card when it dies, gone at the next end step.
#[test]
fn blitzed_it_has_haste_and_goes_at_the_end_step() {
    let mut e = kit::game_now(SEED, &[], &[], &[card()], &[]);
    cast_with_floating(&mut e, P0, card());
    let blitz = choose_cast_kind(&mut e, CastModeKind::Blitz);
    e.apply(P0, PlayerAction::ChooseMode(blitz)).unwrap();
    kit::settle(&mut e);
    let rats = kit::obj(&e, P0, card());
    assert!(keywords(&e, rats).contains(KeywordSet::HASTE));
    let held = kit::cards_in_hand(&e, P0);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(kit::cards_in_hand(&e, P0), held + 1, "it was sacrificed");
}
