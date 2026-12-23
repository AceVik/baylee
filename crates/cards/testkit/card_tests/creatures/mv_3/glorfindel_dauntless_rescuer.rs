//! Glorfindel, Dauntless Rescuer: a scry makes him a duel nobody may refuse, or
//! one nobody may join.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("93842030-2017-4233-a7ac-7112361c019f")
}

/// Scries with Opt and chooses the mode; Glorfindel is 4/3 either way.
#[track_caller]
fn scry_and_choose(
    mode: usize,
    mine: &[CardIndex],
    theirs: &[CardIndex],
) -> (Engine<RegistryLookup>, ObjectId) {
    let board: Vec<CardIndex> = [&[card()], mine].concat();
    let mut e = kit::game_now(SEED, &board, theirs, &[index::OPT], &[]);
    let glorfindel = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1)]);
    cast_with_floating(&mut e, P0, index::OPT);
    for _ in 0..20 {
        match e.pending().clone() {
            Pending::ChooseCastMode {
                player, options, ..
            } => {
                let chosen = usize::try_from(options[mode].index).unwrap();
                e.apply(player, PlayerAction::ChooseMode(chosen)).unwrap();
                break;
            }
            Pending::Arrange { player, cards, .. } => {
                let piles = vec![cards, vec![]];
                e.apply(player, PlayerAction::Arrange { piles }).unwrap();
            }
            _ => kit::pass_once(&mut e),
        }
    }
    kit::settle(&mut e);
    assert_eq!(pt(&e, glorfindel), (4, 3));
    (e, glorfindel)
}

/// "Glorfindel must be blocked this turn if able."
#[test]
fn he_must_be_blocked() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let (mut e, glorfindel) = scry_and_choose(0, &[bears], &[giant]);
    let (free, blocker) = (kit::obj(&e, P0, bears), kit::obj(&e, P1, giant));
    kit::must_be_blocked(&mut e, glorfindel, free, blocker);
}

/// "Glorfindel can't be blocked by more than one creature each combat this
/// turn."
#[test]
fn he_fights_one_at_a_time() {
    let (bears, giant) = (index::GRIZZLY_BEARS, index::HILL_GIANT);
    let (mut e, glorfindel) = scry_and_choose(1, &[], &[bears, giant]);
    let (first, second) = (kit::obj(&e, P1, bears), kit::obj(&e, P1, giant));
    kit::attack(&mut e, &[glorfindel]);
    let both = vec![(first, glorfindel), (second, glorfindel)];
    let gang = PlayerAction::DeclareBlockers { blockers: both };
    assert!(e.apply(P1, gang).is_err());
    kit::block(&mut e, &[(second, glorfindel)]);
}
