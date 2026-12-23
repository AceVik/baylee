//! Founding the Third Path — {1}{U} — Enchantment — Saga
//! A free small spell, four milled cards, and a spell cast once more.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("0eff910a-712d-4652-8b3b-9eddf63eb891")
}

/// Casts it and reads ahead to `chapter`.
#[track_caller]
fn founded(hand: &[CardIndex], chapter: u32) -> Engine<RegistryLookup> {
    let mut e = kit::game_now(SEED, &[], &[], hand, &[]);
    for spent in &hand[2..] {
        kit::into_graveyard(&mut e, P0, *spent);
    }
    let mana = [(ManaColor::Blue, 1), (ManaColor::Colorless, 1)];
    kit::float(&mut e, P0, &mana);
    cast_with_floating(&mut e, P0, card());
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseNumber { .. })
    });
    let Pending::ChooseNumber {
        player, min, max, ..
    } = e.pending().clone()
    else {
        unreachable!()
    };
    assert_eq!((player, min, max), (P0, 1, 3));
    e.apply(P0, PlayerAction::ChooseNumber(chapter)).unwrap();
    e
}

/// "I — You may cast an instant or sorcery spell with mana value 1 or 2 from
/// your hand without paying its mana cost."
#[test]
fn the_first_chapter_casts_a_small_spell_for_nothing() {
    let bolt = index::LIGHTNING_BOLT;
    let mut e = founded(&[card(), bolt], 1);
    let (spell, before) = (in_hand(&e, P0, bolt).unwrap(), kit::life(&e, P1));
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, offer.as_slice()), (P0, [spell].as_slice()));
    kit::choose(&mut e, &[spell]);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), before - 3);
    assert_eq!(kit::pool_total(&e, P0), 0);
}

/// "II — Target player mills four cards."
#[test]
fn the_second_chapter_mills_the_player_you_name() {
    let mut e = founded(&[card(), index::MEMNITE], 2);
    let before = [P0, P1].map(|seat| library_size(&e, seat));
    pass_until(&mut e, |e| {
        matches!(e.pending(), Pending::ChooseTargets { .. })
    });
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    let now = [P0, P1].map(|seat| library_size(&e, seat));
    assert_eq!(now, [before[0], before[1] - 4]);
}

/// "III — Exile target instant or sorcery card from your graveyard. Copy it.
/// You may cast the copy." The copy is paid for; the card stays exiled.
#[test]
fn the_third_chapter_casts_a_copy_for_its_cost() {
    let (bolt, bears) = (index::LIGHTNING_BOLT, index::GRIZZLY_BEARS);
    let mut e = founded(&[card(), index::MEMNITE, bolt, bears], 3);
    let before = kit::life(&e, P1);
    let options = pass_until_targets(&mut e, P0);
    assert_eq!(options.len(), 1, "the Bears are no spell of those types");
    let spent = options[0];
    kit::aim(&mut e, &[spent], &[]);
    kit::float(&mut e, P0, &[(ManaColor::Red, 1)]);
    let (_, offer) = kit::card_choice(&mut e);
    assert_eq!(offer.len(), 1);
    assert_ne!(offer[0], spent, "the copy, not the card");
    kit::choose(&mut e, &offer);
    kit::aim(&mut e, &[], &[P1]);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), before - 3);
    assert_eq!(kit::pool_total(&e, P0), 0);
    assert_eq!(kit::zone_of(&e, spent), Zone::Exile);
    assert_eq!(on_battlefield(&e, P0, card()), None, "the Saga is over");
}
