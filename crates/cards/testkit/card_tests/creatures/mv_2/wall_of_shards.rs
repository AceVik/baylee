//! Wall of Shards: an opponent gains one life more each upkeep.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_cards_dsl::counters::AGE;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("8fab68ad-169d-46d3-93c4-5bdee4eea2ce")
}

/// Walks to the question of player 0's next upkeep and pays, or does not.
#[track_caller]
fn pay_or_not(e: &mut Engine<RegistryLookup>, pay: bool) {
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseCastMode { .. }));
    let Pending::ChooseCastMode {
        player, options, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, e.state().turn.active), (P0, P0));
    assert_eq!(options.len(), 2, "{options:?}");
    e.apply(P0, PlayerAction::ChooseMode(usize::from(!pay)))
        .unwrap();
}

/// "Cumulative upkeep—An opponent gains 1 life."
#[test]
fn the_opponent_gains_one_life_and_then_two() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let wall = kit::obj(&e, P0, card());
    for life in [21, 23] {
        pay_or_not(&mut e, true);
        while !stack_is_empty(&e) {
            if matches!(e.pending(), Pending::ChoosePlayer { .. }) {
                kit::aim_player(&mut e, P1);
            } else {
                kit::pass_once(&mut e);
            }
        }
        assert_eq!((kit::life(&e, P1), kit::life(&e, P0)), (life, 20));
        assert_eq!(kit::zone_of(&e, wall), Zone::Battlefield);
    }
    pay_or_not(&mut e, false);
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, wall), Zone::Graveyard);
    assert_eq!(kit::life(&e, P1), 23);
}
