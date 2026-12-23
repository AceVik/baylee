//! Syr Konrad, the Grim: three ways a creature hurts each opponent, and the
//! mill that starts them.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("14c3ff84-1e82-4606-a433-869fc52cc382")
}

/// "Whenever another creature dies": anyone's, a token's too, and not his
/// own death. The card he dies as was on the battlefield, so the second event
/// does not see it either.
#[test]
fn another_creature_dying_deals_one_damage() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card(), bears], &[bears], &[], &[]);
    let (konrad, mine) = (kit::obj(&e, P0, card()), kit::obj(&e, P0, bears));
    let theirs = kit::obj(&e, P1, bears);
    kill(&mut e, theirs);
    assert_eq!(kit::life(&e, P1), 19);
    kill(&mut e, mine);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (20, 18));
    kill(&mut e, konrad);
    assert_eq!(kit::life(&e, P1), 18, "not another creature");
}

/// "{1}{B}: Each player mills a card" and "a creature card is put into a
/// graveyard from anywhere other than the battlefield": either library's
/// creature card counts, a land card does not.
#[test]
fn a_milled_creature_card_deals_one_damage() {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears], &[bears]);
    let mine = kit::put_on_top(&mut e, P0, bears);
    let theirs = kit::put_on_top(&mut e, P1, bears);
    let mana = [(ManaColor::Black, 1), (ManaColor::Red, 1)];
    for (life, why) in [(18, "two creature cards"), (18, "two Forests")] {
        kit::float(&mut e, P0, &mana);
        kit::use_ability(&mut e, P0, card(), 3, &[], &[]);
        assert_eq!(kit::life(&e, P1), life, "{why}");
    }
    assert_eq!(kit::zone_of(&e, mine), Zone::Graveyard);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), 20);
}

/// "Or a creature card leaves your graveyard": yours, not an opponent's, and
/// no other card.
#[test]
fn a_creature_card_leaving_your_graveyard_deals_one_damage() {
    let (bears, dead) = (index::GRIZZLY_BEARS, index::RAISE_DEAD);
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears, dead], &[bears, dead]);
    let mine = kit::into_graveyard(&mut e, P0, bears);
    let theirs = kit::into_graveyard(&mut e, P1, bears);
    kit::pass_once(&mut e);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 18, "both came from a hand");
    kit::float(&mut e, P0, &[(ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P0, dead, &[mine], &[]);
    assert_eq!(kit::zone_of(&e, mine), Zone::Hand);
    assert_eq!(kit::life(&e, P1), 17);
    reach_their_main_phase(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Black, 1)]);
    kit::cast_at(&mut e, P1, dead, &[theirs], &[]);
    assert_eq!(kit::zone_of(&e, theirs), Zone::Hand);
    assert_eq!(kit::life(&e, P1), 17, "not your graveyard");
}
