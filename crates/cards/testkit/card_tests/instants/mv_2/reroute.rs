//! `cards/instants/mv_2/reroute.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn an_activated_ability_gets_a_new_target() {
    let spell = index::REROUTE;
    let mut e = kit::game_now(
        SEED,
        &[index::PRODIGAL_SORCERER],
        &[index::LLANOWAR_ELVES],
        &[spell],
        &[],
    );
    let elves = kit::obj(&e, P1, index::LLANOWAR_ELVES);
    let life = kit::life(&e, P0);
    activate(&mut e, P0, index::PRODIGAL_SORCERER, 0);
    kit::aim(&mut e, &[], &[P0]);
    let ability = e.state().zones.list(ZoneLocation::Stack)[0];
    kit::float(&mut e, P0, &[(ManaColor::Red, 2)]);
    cast_with_floating(&mut e, P0, spell);
    kit::aim(&mut e, &[ability], &[]);
    kit::resolve_with(&mut e, &[elves]);
    assert_eq!(kit::zone_of(&e, elves), Zone::Graveyard);
    assert_eq!(kit::life(&e, P0), life);
    assert_eq!(e.state().zones.list(ZoneLocation::Hand(P0)).len(), 1);
}
