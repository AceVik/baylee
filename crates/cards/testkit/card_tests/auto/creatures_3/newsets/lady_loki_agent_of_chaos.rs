//! Lady Loki, Agent of Chaos (MSC), played.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

fn lady_loki() -> CardIndex {
    card_index("6efae65b-5ae5-4f62-97e7-cd4d1249fa9e")
}

/// Lady Loki in play, `hand` in hand, `top` on top of the library (the last
/// one uppermost).
fn with_library(hand: &[CardIndex], top: &[CardIndex]) -> (Engine<RegistryLookup>, Vec<ObjectId>) {
    let mut e = lk::game_now(SEED, &[lady_loki()], &[], &[hand, top].concat(), &[]);
    let placed = top
        .iter()
        .map(|card| lk::put_on_top(&mut e, lk::P0, *card))
        .collect();
    (e, placed)
}

/// Casts a Bolt at player 1 and leaves it on the stack.
fn bolt(e: &mut Engine<RegistryLookup>) -> ObjectId {
    let id = in_hand(e, lk::P0, index::LIGHTNING_BOLT).expect("a Bolt in hand");
    lk::float(e, lk::P0, &[(ManaColor::Red, 1)]);
    cast_with_floating(e, lk::P0, index::LIGHTNING_BOLT);
    lk::aim(e, &[], &[lk::P1]);
    id
}

/// "Exile it, then exile cards from the top of your library until you exile a
/// nonland card. Lady Loki deals damage to each opponent equal to the
/// difference between that spell's mana value and that nonland card's mana
/// value. You may cast that card without paying its mana cost."
#[test]
fn lady_loki_trades_the_spell_for_the_next_nonland_card() {
    let (mut e, placed) = with_library(
        &[index::LIGHTNING_BOLT, index::LIGHTNING_BOLT],
        &[index::GRIZZLY_BEARS, index::HILL_GIANT, forest()],
    );
    let [bears, giant, land] = placed[..] else {
        panic!("three cards")
    };
    let first = bolt(&mut e);
    let (player, options) = lk::card_choice(&mut e);
    assert_eq!(player, lk::P0);
    assert_eq!(options, [giant]);
    assert_eq!(lk::zone_of(&e, first), Zone::Exile, "the spell is exiled");
    assert_eq!(lk::zone_of(&e, land), Zone::Exile);
    assert_eq!(lk::life(&e, lk::P1), 17, "4 less 1, and no Bolt");
    lk::choose(&mut e, &[giant]);
    lk::settle(&mut e);
    assert_eq!(on_battlefield(&e, lk::P0, index::HILL_GIANT), Some(giant));
    assert_eq!(lk::zone_of(&e, first), Zone::Exile);
    assert_eq!(lk::life(&e, lk::P1), 17);

    let second = bolt(&mut e);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, second), Zone::Graveyard, "the second one");
    assert_eq!(lk::life(&e, lk::P1), 14);
    assert_eq!(lk::zone_of(&e, bears), Zone::Library);
}

/// The difference is counted the other way round too, X counts on the stack
/// (CR 202.3e), and the card may be left where it is.
#[test]
fn lady_loki_counts_the_x_of_the_spell_and_the_cast_is_optional() {
    let (mut e, placed) = with_library(&[index::BLAZE], &[index::GRIZZLY_BEARS]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    lk::announce(&mut e, lk::P0, index::BLAZE, 0, 5, &[], &[lk::P1]);
    let (_, options) = lk::card_choice(&mut e);
    assert_eq!(options, placed);
    assert_eq!(lk::life(&e, lk::P1), 16, "6 less 2");
    lk::choose(&mut e, &[]);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, placed[0]), Zone::Exile);
    assert_eq!(lk::life(&e, lk::P1), 16);
}

/// A Villain spell counts, Lady Loki's own cast among them: a Bolt after her
/// is the second of the turn.
#[test]
fn lady_loki_herself_is_the_first_villain_spell_of_the_turn() {
    let mut e = lk::game_now(SEED, &[], &[], &[lady_loki(), index::LIGHTNING_BOLT], &[]);
    lk::float(&mut e, lk::P0, &[(ManaColor::Red, 6)]);
    lk::cast_at(&mut e, lk::P0, lady_loki(), &[], &[]);
    assert!(on_battlefield(&e, lk::P0, lady_loki()).is_some());
    let second = bolt(&mut e);
    lk::settle(&mut e);
    assert_eq!(lk::zone_of(&e, second), Zone::Graveyard);
    assert_eq!(lk::life(&e, lk::P1), 17);
}

/// A library of lands is exiled to the last card, and there is nothing to
/// compare or to cast.
#[test]
fn lady_loki_finds_no_nonland_card_in_a_library_of_lands() {
    let (mut e, _) = with_library(&[index::LIGHTNING_BOLT], &[]);
    let first = bolt(&mut e);
    lk::settle(&mut e);
    assert!(lk::top_of(&e, lk::P0, 1).is_empty());
    assert_eq!(lk::zone_of(&e, first), Zone::Exile);
    assert_eq!(lk::life(&e, lk::P1), 20);
}
