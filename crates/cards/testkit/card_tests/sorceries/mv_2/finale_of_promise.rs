//! Finale of Promise: an instant and a sorcery from the graveyard, and twice
//! more at ten.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("d6fafb50-9531-4fbf-bb1e-ebb4dd39281c")
}

/// A Lightning Bolt and a Lava Axe in the graveyard, and the Finale on the
/// stack for this X with both as its targets where they are cheap enough.
fn promised(x: u32) -> (Engine<RegistryLookup>, [ObjectId; 2]) {
    let (bolt, axe) = (index::LIGHTNING_BOLT, index::LAVA_AXE);
    let mut e = kit::game_now(SEED, &[], &[], &[card(), bolt, axe], &[]);
    let ids = [bolt, axe].map(|c| kit::into_graveyard(&mut e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Red, x + 2)]);
    cast_with_floating(&mut e, P0, card());
    for _ in 0..4 {
        match e.pending().clone() {
            Pending::ChooseNumber { player, .. } => {
                e.apply(player, PlayerAction::ChooseNumber(x)).unwrap();
            }
            Pending::ChooseTargets { options, .. } => {
                let asked = ids.iter().copied().find(|id| options.contains(id));
                kit::aim(&mut e, asked.as_slice(), &[]);
            }
            _ => break,
        }
    }
    (e, ids)
}

/// Casts this one out of the offer at player 1.
#[track_caller]
fn cast_free(e: &mut Engine<RegistryLookup>, id: ObjectId) {
    let (player, offered) = kit::card_choice(e);
    assert!(player == P0 && offered.contains(&id), "{offered:?}");
    kit::choose(e, &[id]);
    match e.pending() {
        Pending::ChoosePlayer { .. } => kit::aim_player(e, P1),
        _ => kit::aim(e, &[], &[P1]),
    }
}

/// "You may cast up to one target instant card and/or up to one target sorcery
/// card from your graveyard each with mana value X or less without paying their
/// mana costs. If a spell cast this way would be put into your graveyard, exile
/// it instead." The axe costs five: too much for X = 4.
#[test]
fn both_are_cast_for_nothing_in_the_order_you_like_and_exiled() {
    let (mut e, [bolt, axe]) = promised(5);
    cast_free(&mut e, axe);
    cast_free(&mut e, bolt);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 3 - 5);
    assert_eq!([bolt, axe].map(|c| kit::zone_of(&e, c)), [Zone::Exile; 2]);

    let (mut e, [bolt, axe]) = promised(4);
    cast_free(&mut e, bolt);
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 17);
    assert_eq!(kit::zone_of(&e, axe), Zone::Graveyard);
}

/// "If X is 10 or more, copy each of those spells twice. You may choose new
/// targets for the copies." Only what was cast is copied.
#[test]
fn at_ten_each_spell_cast_is_copied_twice() {
    let (mut e, [bolt, axe]) = promised(10);
    cast_free(&mut e, bolt);
    let (_, offered) = kit::card_choice(&mut e);
    assert_eq!(offered, [axe]);
    kit::choose(&mut e, &[]);
    for _ in 0..12 {
        match e.pending().clone() {
            // The copies keep the target they have.
            Pending::YesNo { player, .. } => {
                e.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[], &[P1]),
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(kit::life(&e, P1), 20 - 3 * 3);
    assert_eq!(kit::zone_of(&e, axe), Zone::Graveyard);
}
