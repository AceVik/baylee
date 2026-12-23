//! Sudden Disappearance: one player's nonland permanents are gone until the
//! end step.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("dbe28518-d795-4bc5-afa6-63c696c86fca")
}

/// "Exile all nonland permanents target player controls. Return the exiled
/// cards to the battlefield under their owner's control at the beginning of
/// the next end step."
#[test]
fn one_players_nonland_permanents_are_gone_until_the_end_step() {
    let (bears, thopter, forest) = (index::GRIZZLY_BEARS, index::ORNITHOPTER, index::FOREST);
    let mut e = kit::game_now(SEED, &[bears], &[bears, thopter, forest], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    let theirs = [kit::obj(&e, P1, bears), kit::obj(&e, P1, thopter)];
    let land = kit::obj(&e, P1, forest);
    kit::float(&mut e, P0, &[(ManaColor::White, 6)]);
    kit::announce(&mut e, P0, card(), 0, 0, &[], &[P1]);
    kit::settle(&mut e);
    assert!(theirs.iter().all(|&id| kit::zone_of(&e, id) == Zone::Exile));
    assert!(
        [mine, land]
            .iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Battlefield)
    );
    pass_until(&mut e, |e| {
        e.state().turn.step == baylee_engine::turn::Step::End && stack_is_empty(e)
    });
    assert!(
        theirs
            .iter()
            .all(|&id| kit::zone_of(&e, id) == Zone::Battlefield)
    );
    assert_eq!(on_battlefield(&e, P1, bears), Some(theirs[0]));
}
