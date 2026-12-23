//! Emrakul, the World Anew: takes a player's creatures as it is cast, is
//! protected from spells and what was cast this turn, and takes its
//! controller's creatures along.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("33300e69-29f6-41e4-92ab-82d8b018b217")
}

#[test]
fn it_takes_the_creatures_and_leaves_with_them() {
    let own = [index::GRIZZLY_BEARS];
    let theirs = [index::HILL_GIANT, index::ROYAL_ASSASSIN];
    let hand = [card(), index::UNSUMMON, index::WRATH_OF_GOD];
    let mut e = kit::game_now(SEED, &own, &theirs, &hand, &[]);
    let giant = kit::obj(&e, P1, index::HILL_GIANT);
    kit::float(&mut e, P0, &[(ManaColor::Colorless, 12)]);
    cast_with_floating(&mut e, P0, card());
    kit::aim_player(&mut e, P1);
    pass_until(&mut e, |e| {
        e.state().object(giant).unwrap().controller == P0
    });
    assert!(
        on_battlefield(&e, P0, card()).is_none(),
        "the trigger is first"
    );
    kit::settle(&mut e);
    let emrakul = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, emrakul), (12, 12));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, index::UNSUMMON);
    let Pending::ChooseTargets { options, .. } = e.pending().clone() else {
        panic!("a target is owed, got {:?}", e.pending());
    };
    assert!(!options.contains(&emrakul), "protection from spells");
    assert!(options.contains(&giant));
}
