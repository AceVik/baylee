//! Ajani Steadfast, one test for each of his loyalty abilities.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("90249526-1875-450a-882d-bf6f6bfd37a6")
}
use baylee_card_testkit::card_tests::partials_w1b_kit as wk;

/// P0 with Ajani at `loyalty` beside a Hill Giant and Jace Beleren (3), P1
/// with a Hill Giant and `theirs` in hand.
fn ajani(loyalty: u16, theirs: &[CardIndex]) -> Engine<RegistryLookup> {
    let giant = index::HILL_GIANT;
    let hand = [card(), index::JACE_BELEREN];
    let mut e = kit::game_now(SEED, &[giant], &[giant], &hand, theirs);
    let mana = [(ManaColor::White, 9), (ManaColor::Blue, 9)];
    kit::float(&mut e, P0, &mana);
    kit::cast_at(&mut e, P0, card(), &[], &[]);
    kit::cast_at(&mut e, P0, index::JACE_BELEREN, &[], &[]);
    let id = kit::obj(&e, P0, card());
    kit::set_counters(&mut e, id, CounterKind::Loyalty, loyalty);
    e
}

#[test]
fn one_creature_or_none_fights_like_a_knight() {
    let mut e = ajani(4, &[]);
    let giant = kit::obj(&e, P0, index::HILL_GIANT);
    activate(&mut e, P0, card(), 0);
    let Pending::ChooseTargets { min, max, .. } = e.pending().clone() else {
        panic!("a target is chosen: {:?}", e.pending())
    };
    assert_eq!((min, max), (0, 1));
    kit::aim(&mut e, &[giant], &[]);
    kit::settle(&mut e);
    assert_eq!(pt(&e, giant), (4, 4));
    let gained = [
        KeywordSet::FIRST_STRIKE,
        KeywordSet::VIGILANCE,
        KeywordSet::LIFELINK,
    ];
    assert!(gained.into_iter().all(|k| keywords(&e, giant).contains(k)));
}

#[test]
fn everyone_but_him_grows() {
    let mut e = ajani(4, &[]);
    activate(&mut e, P0, card(), 1);
    kit::settle(&mut e);
    let giants = [P0, P1].map(|seat| pt(&e, kit::obj(&e, seat, index::HILL_GIANT)));
    assert_eq!(giants, [(4, 4), (3, 3)]);
    let [jace, ajani] = [index::JACE_BELEREN, card()].map(|c| kit::obj(&e, P0, c));
    assert_eq!([wk::loyalty(&e, jace), wk::loyalty(&e, ajani)], [4, 2]);
}

/// Each source deals one damage at most to you and to each planeswalker of
/// yours; your creatures are not spared.
#[test]
fn his_emblem_lets_one_damage_through() {
    let theirs = [
        index::LAVA_AXE,
        index::LIGHTNING_STRIKE,
        index::LIGHTNING_STRIKE,
    ];
    let mut e = ajani(7, &theirs);
    let [jace, giant] = [index::JACE_BELEREN, index::HILL_GIANT].map(|c| kit::obj(&e, P0, c));
    activate(&mut e, P0, card(), 2);
    kit::settle(&mut e);
    reach_their_main_phase(&mut e, P1);
    kit::float(&mut e, P1, &[(ManaColor::Red, 9)]);
    cast_with_floating(&mut e, P1, index::LAVA_AXE);
    match e.pending() {
        Pending::ChoosePlayer { .. } => kit::aim_player(&mut e, P0),
        _ => kit::aim(&mut e, &[], &[P0]),
    }
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P0), 19);
    kit::cast_at(&mut e, P1, index::LIGHTNING_STRIKE, &[jace], &[]);
    assert_eq!(wk::loyalty(&e, jace), 2);
    kit::cast_at(&mut e, P1, index::LIGHTNING_STRIKE, &[giant], &[]);
    assert_eq!(kit::zone_of(&e, giant), Zone::Graveyard);
}
