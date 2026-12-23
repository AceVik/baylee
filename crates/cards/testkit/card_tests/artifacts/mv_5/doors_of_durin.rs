//! Doors of Durin: whoever stands behind the top card joins the attack.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d82c77a1-2b81-415d-9f18-47e059c15e01")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// The Doors, Grizzly Bears and `friends`, with `top` on top of my library.
/// The Bears attack; I keep both cards where they are and reveal the top one.
fn knock(friends: &[CardIndex], top: CardIndex) -> (Engine<RegistryLookup>, ObjectId) {
    let mut board = vec![card(), index::GRIZZLY_BEARS];
    board.extend(friends);
    let mut e = kit::game_now(SEED, &board, &[], &[top], &[]);
    let top = kit::put_on_top(&mut e, P0, top);
    kit::attackers_offered(&mut e);
    let bears = kit::obj(&e, P0, index::GRIZZLY_BEARS);
    let attackers = vec![(bears, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    let mut looked_at = 0;
    wk::drive(
        &mut e,
        |e| stack_is_empty(e) && matches!(e.pending(), Pending::Priority { .. }),
        |_, pending| match pending {
            Pending::Arrange { cards, .. } => {
                looked_at = cards.len();
                Some(look_answer(cards, &[]))
            }
            Pending::YesNo { .. } => Some(PlayerAction::YesNo(true)),
            _ => None,
        },
    );
    assert_eq!(looked_at, 2, "scry 2");
    (e, top)
}

fn gained(e: &Engine<RegistryLookup>, id: ObjectId) -> [bool; 2] {
    [KeywordSet::TRAMPLE, KeywordSet::HEXPROOF].map(|k| keywords_of(e, id).contains(k))
}

/// "If a creature card is revealed this way, put it onto the battlefield
/// tapped and attacking. Until your next turn, it gains trample if you control
/// a Dwarf and hexproof if you control an Elf."
#[test]
fn the_wurm_joins_the_attack_with_a_dwarfs_and_an_elfs_gift() {
    let friends = [index::DWARVEN_TRADER, index::LLANOWAR_ELVES];
    let (mut e, wurm) = knock(&friends, index::CRAW_WURM);
    assert_eq!(kit::zone_of(&e, wurm), Zone::Battlefield);
    assert!(kit::tapped(&e, wurm));
    assert_eq!(gained(&e, wurm), [true, true]);
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 2 - 6);
    reach_their_main_phase(&mut e, P1);
    assert_eq!(gained(&e, wurm), [true, true], "their turn is not mine");
    reach_their_main_phase(&mut e, P0);
    assert_eq!(gained(&e, wurm), [false, false]);
}

/// Only the friend who is there gives.
#[test]
fn an_elf_alone_gives_hexproof_alone() {
    let (e, wurm) = knock(&[index::LLANOWAR_ELVES], index::CRAW_WURM);
    assert_eq!(gained(&e, wurm), [false, true]);
}

#[test]
fn a_card_that_is_no_creature_stays_on_top() {
    let (e, ring) = knock(&[], index::SOL_RING);
    assert_eq!(kit::top_of(&e, P0, 1), [ring]);
}
