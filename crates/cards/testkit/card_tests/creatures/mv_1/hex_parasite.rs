//! Hex Parasite: it grows by the counters it takes away, and not by X.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("c180f21b-f553-4839-80c7-a3ce2fae9b5a")
}

/// "Remove up to X counters from target permanent. For each counter removed
/// this way, this creature gets +1/+0": three of four, then the last one for
/// an X of three.
#[test]
fn it_grows_by_the_counters_really_removed() {
    let ogre = index::GRAY_OGRE;
    let mut e = kit::game_now(SEED, &[card()], &[ogre], &[], &[]);
    let (parasite, ogre) = (kit::obj(&e, P0, card()), kit::obj(&e, P1, ogre));
    kit::set_counters(&mut e, ogre, CounterKind::P1P1, 4);
    for (left, power) in [(1, 4), (0, 5)] {
        kit::float(&mut e, P0, &[(ManaColor::Black, 4)]);
        activate(&mut e, P0, card(), 0);
        for _ in 0..4 {
            match e.pending().clone() {
                Pending::ChooseNumber { player, .. } => {
                    e.apply(player, PlayerAction::ChooseNumber(3)).unwrap();
                }
                Pending::ChooseTargets { .. } => kit::aim(&mut e, &[ogre], &[]),
                Pending::ChooseCastMode {
                    player, options, ..
                } => {
                    let first = usize::try_from(options[0].index).unwrap();
                    e.apply(player, PlayerAction::ChooseMode(first)).unwrap();
                }
                _ => break,
            }
        }
        kit::resolve_with(&mut e, &[]);
        assert_eq!(counters_on(&e, ogre, CounterKind::P1P1), left);
        assert_eq!(pt(&e, parasite), (power, 1));
    }
}
