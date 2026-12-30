#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_first_discard_is_hidden_until_the_second_player_has_chosen() {
    let mut e = Duel::new(SEED, forest())
        .at_revision(RULES_REVISION)
        .battlefield(0, &[index::CREEPING_DREAD])
        .hand(0, &[island()])
        .hand(1, &[swamp()])
        .start();
    keep_mulligans(&mut e);
    let card = in_hand(&e, P0, island()).unwrap();
    let other = in_hand(&e, P1, swamp()).unwrap();
    assert_eq!(lk::card_choice(&mut e).0, P0);
    lk::choose(&mut e, &[card]);
    assert_eq!(lk::card_choice(&mut e).0, P1);
    assert_eq!(lk::zone_of(&e, card), Zone::Hand);
    lk::choose(&mut e, &[other]);
    lk::settle(&mut e);
    assert_eq!(lk::life(&e, P1), 17);
}
