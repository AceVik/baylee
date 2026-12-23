//! Bitterheart Witch: dead, she finds a Curse for target player.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("67466d56-9f28-4bbe-ae54-6fd834581e77")
}

/// "When this creature dies, you may search your library for a Curse card, put
/// it onto the battlefield attached to target player, then shuffle."
#[test]
fn dying_she_curses_the_target_player() {
    let blood = index::CURSE_OF_BLOODLETTING;
    let mut e = kit::game_now(SEED, &[card()], &[], &[blood], &[]);
    let witch = kit::obj(&e, P0, card());
    let curse = kit::put_on_top(&mut e, P0, blood);
    bury(&mut e, &[witch]);
    kit::pass_once(&mut e);
    kit::aim(&mut e, &[], &[P1]);
    assert_eq!(kit::until_asked(&mut e), P0);
    kit::yes_no(&mut e, true);
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(offered, [curse]);
    kit::choose(&mut e, &[curse]);
    kit::settle(&mut e);
    let curse = e.state().object(curse).unwrap();
    assert_eq!((curse.attached_player(), curse.controller), (Some(P1), P0));
}
