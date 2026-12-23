//! Emrakul's Evangel: a horror for itself and for each creature given with it.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("99eb572b-85b1-4d78-aea8-4400a5b7e508")
}

/// Sacrifices the Evangel with `also`; the creatures on offer and the horrors
/// that came.
fn preach(e: &mut Engine<RegistryLookup>, also: &[ObjectId]) -> (Vec<ObjectId>, usize) {
    activate(e, P0, card(), 0);
    let mut offer = vec![];
    loop {
        match e.pending().clone() {
            Pending::ChooseNumber { player, .. } => {
                let n = u32::try_from(also.len()).unwrap();
                e.apply(player, PlayerAction::ChooseNumber(n)).unwrap();
            }
            Pending::ChooseCards { options, max, .. } => {
                let still = also.iter().filter(|id| options.contains(id)).copied();
                let pick: Vec<_> = still.take(usize::from(max)).collect();
                offer = options;
                kit::choose(e, &pick);
            }
            Pending::Priority { .. } => break,
            other => panic!("the activation does not ask {other:?}"),
        }
    }
    kit::settle(e);
    let horrors = tokens_of(e, P0);
    assert!(horrors.iter().all(|id| pt(e, *id) == (3, 2)));
    (offer, horrors.len())
}

#[test]
fn each_creature_given_counts_and_so_does_itself() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let board = [card(), bears, giant, index::ELDRAZI_DEVASTATOR];
    let mut e = kit::game_now(SEED, &board, &[bears], &[], &[]);
    let mine = [kit::obj(&e, P0, bears), kit::obj(&e, P0, giant)];
    let eldrazi = kit::obj(&e, P0, index::ELDRAZI_DEVASTATOR);
    let (offer, horrors) = preach(&mut e, &mine);
    assert!(!offer.contains(&eldrazi), "non-Eldrazi only: {offer:?}");
    assert_eq!(horrors, 3);
    assert!(on_battlefield(&e, P0, card()).is_none());
    assert_eq!(kit::zone_of(&e, mine[1]), Zone::Graveyard);
}

#[test]
fn alone_it_is_worth_one() {
    let mut e = kit::game_now(SEED, &[card(), index::GRIZZLY_BEARS], &[], &[], &[]);
    let (_, horrors) = preach(&mut e, &[]);
    assert_eq!(horrors, 1);
    assert!(on_battlefield(&e, P0, index::GRIZZLY_BEARS).is_some());
}
