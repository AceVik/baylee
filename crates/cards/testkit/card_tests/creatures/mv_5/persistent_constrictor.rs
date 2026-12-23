//! Persistent Constrictor: a life and a counter in each opponent's upkeep,
//! and persist.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("bf0ee9da-6071-440c-9149-d441f730fcfb")
}

/// "At the beginning of each opponent's upkeep, they lose 1 life and you put
/// a -1/-1 counter on up to one target creature they control."
#[test]
fn their_upkeep_shrinks_a_creature_of_theirs() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[bears], &[], &[]);
    let (mine, theirs) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, bears));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    let Pending::ChooseTargets {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, e.state().turn.active), (P0, P1));
    assert!(options.contains(&theirs) && !options.contains(&mine));
    kit::aim(&mut e, &[theirs], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, theirs), (1, 1));
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 19));
}

/// Persist.
#[test]
fn it_comes_back_once() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bolt, bolt], &[]);
    let snake = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[snake], &[]);
    let back = kit::obj(&e, P0, card());
    assert_eq!(pt(&e, back), (4, 2));
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    kit::cast_at(&mut e, P0, bolt, &[back], &[]);
    assert!(on_battlefield(&e, P0, card()).is_none());
}
