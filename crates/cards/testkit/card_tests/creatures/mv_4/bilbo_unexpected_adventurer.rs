//! Bilbo: past the strong ones, and something small back from a graveyard.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

const BILBO: CardIndex = index::BILBO_UNEXPECTED_ADVENTURER;
const BEARS: CardIndex = index::GRIZZLY_BEARS;

/// "Bilbo can't be blocked by creatures with power 3 or greater."
#[test]
fn the_strong_do_not_see_him() {
    let giant = index::HILL_GIANT;
    let mut e = kit::game_now(SEED, &[BILBO], &[BEARS, giant], &[], &[]);
    let bilbo = kit::obj(&e, P0, BILBO);
    let offer = kit::attack(&mut e, &[bilbo]);
    assert!(kit::may_block(&offer, kit::obj(&e, P1, BEARS), bilbo));
    assert!(!kit::may_block(&offer, kit::obj(&e, P1, giant), bilbo));
}

/// Attacks with Bilbo and stops at the choice of a target.
fn strikes(e: &mut Engine<RegistryLookup>) -> (Vec<ObjectId>, u32) {
    let bilbo = kit::obj(e, P0, BILBO);
    kit::attackers_offered(e);
    let attackers = vec![(bilbo, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    pass_until(e, |e| matches!(e.pending(), Pending::ChooseTargets { .. }));
    let Pending::ChooseTargets { options, min, .. } = e.pending().clone() else {
        unreachable!()
    };
    (options, min)
}

/// "Put up to one target nonland permanent card with mana value 3 or less
/// from a graveyard onto the battlefield under its owner's control."
#[test]
fn a_small_permanent_returns_to_its_owner() {
    for take in [Some(P0), Some(P1), None] {
        let cards = [BEARS, index::HILL_GIANT, index::SHOCK, index::FOREST];
        let mut e = kit::game_now(SEED, &[BILBO], &[], &cards, &cards);
        let mut bears = vec![];
        for seat in [P0, P1] {
            for card in cards {
                let id = kit::into_graveyard(&mut e, seat, card);
                if card == BEARS {
                    bears.push((seat, id));
                }
            }
        }
        let (mut options, min) = strikes(&mut e);
        options.sort_unstable();
        let mut small: Vec<_> = bears.iter().map(|(_, id)| *id).collect();
        small.sort_unstable();
        assert_eq!((options, min), (small, 0));
        let chosen = bears.iter().find(|(seat, _)| Some(*seat) == take);
        let target: Vec<_> = chosen.iter().map(|(_, id)| *id).collect();
        kit::aim(&mut e, &target, &[]);
        kit::settle(&mut e);
        for (seat, id) in &bears {
            let back = Some(*seat) == take;
            let zone = if back {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            };
            assert_eq!(kit::zone_of(&e, *id), zone);
            if back {
                assert_eq!(e.state().object(*id).unwrap().controller, *seat);
            }
        }
    }
}
