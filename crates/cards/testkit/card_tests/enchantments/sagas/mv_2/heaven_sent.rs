//! `cards/enchantments/sagas/mv_2/heaven_sent.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// Chapter III with every opponent alive exiles the Saga and lets it be cast
/// again this turn.
#[test]
fn the_third_chapter_exiles_the_saga_to_be_cast_again_this_turn() {
    let saga = index::HEAVEN_SENT;
    let mut e = kit::game_now(SEED, &[], &[], &[saga], &[]);
    let card = in_hand(&e, P0, saga).unwrap();
    let life = kit::life(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 1)]);
    cast_with_floating(&mut e, P0, saga);
    kit::settle(&mut e);
    for _ in 0..2 {
        pass_until(&mut e, |e| e.state().turn.active == P1);
        pass_until(&mut e, |e| {
            e.state().turn.active == P0 && e.state().turn.phase == Phase::FirstMain
        });
        kit::settle(&mut e);
    }
    assert_eq!(kit::life(&e, P1), life - 1);
    assert_eq!(kit::zone_of(&e, card), Zone::Exile);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 1), (ManaColor::Red, 1)]);
    e.apply(P0, PlayerAction::CastSpell { card }).unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, card), Zone::Battlefield);
    assert_eq!(counters_on(&e, card, CounterKind::Lore), 1);
}
