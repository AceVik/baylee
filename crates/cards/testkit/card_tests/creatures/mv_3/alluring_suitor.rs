//! Alluring Suitor: two attackers, no more and no fewer, make a dancer.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("e98e8129-3e0e-45cc-b00c-1387cc592023")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// The Suitor, Grizzly Bears, Hill Giant and Gray Ogre; the first `n` attack,
/// not counting the Suitor, who stays at home.
fn ball(n: usize) -> (Engine<RegistryLookup>, ObjectId, ObjectId) {
    let guests = [index::GRIZZLY_BEARS, index::HILL_GIANT, index::GRAY_OGRE];
    let mut board = vec![card()];
    board.extend(guests);
    let mut e = kit::game_now(SEED, &board, &[], &[], &[]);
    kit::attackers_offered(&mut e);
    let suitor = kit::obj(&e, P0, card());
    let guests = guests.map(|guest| kit::obj(&e, P0, guest));
    let attackers = guests[..n]
        .iter()
        .map(|&guest| (guest, Defender::Player(P1)))
        .collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::settle(&mut e);
    (e, suitor, guests[0])
}

/// "When you attack with exactly two creatures, transform this creature."
#[test]
fn one_or_three_attackers_do_not_turn_a_head() {
    for (n, face) in [(1, 0), (2, 1), (3, 0)] {
        let (e, suitor, _) = ball(n);
        assert_eq!(wk::face_of(&e, suitor), face, "{n} attackers");
    }
}

/// "Add {R}{R}. Until end of turn, you don't lose this mana as steps and
/// phases end." It is still there after combat and buys "this creature and
/// another target creature each get +1/+0 until end of turn".
#[test]
fn the_dancer_brings_mana_that_lasts_and_leads() {
    let (mut e, dancer, bears) = ball(2);
    assert_eq!(pt(&e, dancer), (3, 3));
    assert!(keywords_of(&e, dancer).contains(KeywordSet::TRAMPLE));
    kit::through_combat(&mut e);
    assert_eq!(kit::pool_of(&e, P0, ManaColor::Red), 2);
    let [dance] = wk::offered(&e, dancer)[..] else {
        panic!("one ability")
    };
    wk::activate_object(&mut e, P0, dancer, dance);
    let offered = aim_at(&mut e, P0, bears);
    assert!(!offered.contains(&dancer), "another creature");
    kit::settle(&mut e);
    assert_eq!((pt(&e, dancer), pt(&e, bears)), ((4, 3), (3, 2)));
    assert_eq!(kit::pool_total(&e, P0), 0);
    reach_their_main_phase(&mut e, P1);
    assert_eq!((pt(&e, dancer), pt(&e, bears)), ((3, 3), (2, 2)));
}
