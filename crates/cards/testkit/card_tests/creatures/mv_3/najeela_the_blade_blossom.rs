//! Najeela, the Blade-Blossom: every attacking Warrior may bring another, for
//! its own controller.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("09619943-6aec-4080-ace5-a0c6ebb23f1c")
}

/// "Whenever a Warrior attacks, you may have its controller create a 1/1 white
/// Warrior creature token that's tapped and attacking."
#[test]
fn an_attacking_warrior_brings_another() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let najeela = kit::obj(&e, P0, card());
    kit::attackers_offered(&mut e);
    let attackers = vec![(najeela, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    let [warrior] = tokens_of(&e, P0)[..] else {
        panic!("one Warrior")
    };
    assert!(kit::tapped(&e, warrior));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 3 - 1);
}

/// "Its controller" is the opponent whose Warrior attacks, and Najeela's
/// controller is the one asked.
#[test]
fn an_opponents_warrior_brings_one_for_the_opponent() {
    let raider = index::MARDU_WOE_REAPER;
    let mut e = kit::game_now(SEED, &[raider], &[card()], &[], &[]);
    let raider = kit::obj(&e, P0, raider);
    kit::attackers_offered(&mut e);
    let attackers = vec![(raider, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    assert_eq!(kit::until_asked(&mut e), P1);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    assert_eq!((tokens_of(&e, P0).len(), tokens_of(&e, P1).len()), (1, 0));
    kit::through_combat(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 2 - 1);
}

/// "Untap all attacking creatures. They gain trample, lifelink, and haste until
/// end of turn. After this phase, there is an additional combat phase. Activate
/// only during combat."
#[test]
fn five_colours_buy_another_combat() {
    let mut e = kit::game_now(SEED, &[card()], &[], &[], &[]);
    let najeela = kit::obj(&e, P0, card());
    kit::float(&mut e, P0, &ManaColor::ALL.map(|c| (c, 1)));
    assert!(!kit::offered(&e, card(), P0, 1), "only during combat");
    kit::attackers_offered(&mut e);
    let attackers = vec![(najeela, Defender::Player(P1))];
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
    kit::until_asked(&mut e);
    kit::yes_no(&mut e, true);
    kit::settle(&mut e);
    kit::float(&mut e, P0, &ManaColor::ALL.map(|c| (c, 1)));
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    let first = tokens_of(&e, P0);
    assert!(!kit::tapped(&e, najeela) && !kit::tapped(&e, first[0]));
    let trample = baylee_cards_dsl::KeywordSet::TRAMPLE;
    assert!(keywords(&e, najeela).contains(trample) && keywords(&e, first[0]).contains(trample));
    let able = kit::attackers_offered(&mut e);
    assert_eq!(kit::life(&e, P1), 16);
    assert_eq!(kit::life(&e, P0), 24, "lifelink");
    assert!(able.contains(&najeela) && able.contains(&first[0]), "haste");
}
