//! `cards/creatures/mv_3/tuvasa_the_sunlit.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn tuvasa() -> CardIndex {
    card_index("6a83d976-8087-48d7-b6f5-63efb8329e99")
}

/// `seat` casts `card` and everything resolves. Returns how many cards I
/// drew off it.
fn cast(e: &mut Engine<RegistryLookup>, seat: PlayerId, card: CardIndex) -> usize {
    let before = library_size(e, P0);
    let mana = [ManaColor::White, ManaColor::Blue, ManaColor::Green];
    kit::float(e, seat, &mana.map(|color| (color, 3)));
    kit::cast_at(e, seat, card, &[], &[]);
    before - library_size(e, P0)
}

fn my_next_main(e: &mut Engine<RegistryLookup>) {
    pass_until(e, |e| {
        e.state().turn.active == P0
            && e.state().turn.phase == Phase::FirstMain
            && matches!(e.pending(), Pending::Priority { .. })
    });
}

#[test]
fn the_first_enchantment_spell_of_each_turn_draws_and_each_enchantment_grows_her() {
    let prison = index::GHOSTLY_PRISON;
    let mut e = kit::game_now(
        SEED,
        &[tuvasa()],
        &[],
        &[index::GRIZZLY_BEARS, prison, prison, prison],
        &[prison],
    );
    let her = kit::obj(&e, P0, tuvasa());
    assert_eq!(pt(&e, her), (1, 1));
    assert_eq!(cast(&mut e, P0, index::GRIZZLY_BEARS), 0, "no enchantment");
    assert_eq!(cast(&mut e, P0, prison), 1, "a creature took no go");
    assert_eq!(cast(&mut e, P0, prison), 0, "the second");
    assert_eq!(pt(&e, her), (3, 3));

    reach_their_main_phase(&mut e, P1);
    assert_eq!(cast(&mut e, P1, prison), 0, "not my spell");
    assert_eq!(pt(&e, her), (3, 3), "nor my enchantment");

    my_next_main(&mut e);
    assert_eq!(cast(&mut e, P0, prison), 1, "a new turn");
    assert_eq!(pt(&e, her), (4, 4));
}

#[test]
fn a_countered_first_spell_draws_and_was_still_the_first() {
    let prison = index::GHOSTLY_PRISON;
    let mut e = kit::game_now(
        SEED,
        &[tuvasa()],
        &[],
        &[prison, prison],
        &[index::COUNTERSPELL],
    );
    let before = library_size(&e, P0);
    kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
    cast_with_floating(&mut e, P0, prison);
    let spell = on_stack(&e, prison).expect("the Prison is on the stack");
    kit::pass_once(&mut e);
    kit::float(&mut e, P1, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P1, index::COUNTERSPELL, &[spell], &[]);
    assert_eq!(kit::zone_of(&e, spell), Zone::Graveyard);
    assert_eq!(before - library_size(&e, P0), 1);
    assert_eq!(cast(&mut e, P0, prison), 0);
}

#[test]
fn an_enchantment_cast_before_she_arrived_was_the_first() {
    let prison = index::GHOSTLY_PRISON;
    let hand = [prison, tuvasa(), prison];
    let mut e = kit::game_now(SEED, &[], &[], &hand, &[]);
    assert_eq!(hand.map(|card| cast(&mut e, P0, card)), [0, 0, 0]);
    assert_eq!(pt(&e, kit::obj(&e, P0, tuvasa())), (3, 3));
}
