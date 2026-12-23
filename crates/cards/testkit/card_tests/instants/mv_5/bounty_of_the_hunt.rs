//! Bounty of the Hunt, played: a green card for three counters, gone with the turn.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("77a43c24-398f-42c6-a0d3-b28b33a0ce12")
}

#[test]
fn the_counters_last_until_the_cleanup_step() {
    let mut e = kit::game_now(
        SEED,
        &[gray_ogre(), llanowar_elves()],
        &[],
        &[card(), grizzly_bears()],
        &[],
    );
    let [ogre, elves] = [gray_ogre(), llanowar_elves()].map(|c| kit::obj(&e, P0, c));
    let bears = in_hand(&e, P0, grizzly_bears()).unwrap();
    let p1p1 = baylee_cards_dsl::CounterKind::P1P1;
    let id = in_hand(&e, P0, card()).unwrap();
    e.apply(P0, PlayerAction::CastSpell { card: id }).unwrap();
    for _ in 0..8 {
        match e.pending().clone() {
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[ogre, elves], &[]),
            Pending::ChooseNumber { player, .. } => {
                e.apply(player, PlayerAction::ChooseNumber(1)).unwrap();
            }
            Pending::ChooseCards { .. } => kit::choose(&mut e, &[bears]),
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let mode = usize::try_from(options[0].index).unwrap();
                e.apply(player, PlayerAction::ChooseMode(mode)).unwrap();
            }
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, bears), Zone::Exile);
    let put = [ogre, elves].map(|id| counters_on(&e, id, p1p1));
    assert_eq!(put.iter().sum::<u32>(), 3);
    assert!(put.iter().all(|n| *n >= 1), "at least one each: {put:?}");
    kit::set_counters(&mut e, ogre, p1p1, put[0] + 1);
    pass_until(&mut e, |e| e.state().turn.step == Step::End);
    assert_eq!(counters_on(&e, elves, p1p1), put[1], "not yet");
    pass_until(&mut e, |e| e.state().turn.active == P1);
    assert_eq!(
        [ogre, elves].map(|id| counters_on(&e, id, p1p1)),
        [1, 0],
        "only as many as it put there"
    );
}
