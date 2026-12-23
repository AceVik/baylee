//! Parting Gust: exile for good with the gift, until the end step without.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("367bb252-41e1-4f98-9d22-442dd332cccf")
}

/// Casts it at your own Grizzly Bears, with or without the gift.
#[track_caller]
fn gust(gift: bool) -> (Engine<RegistryLookup>, ObjectId) {
    let bears = index::GRIZZLY_BEARS;
    let mut e = kit::game_now(SEED, &[bears], &[], &[card()], &[]);
    let mine = kit::obj(&e, P0, bears);
    kit::float(&mut e, P0, &[(ManaColor::White, 2)]);
    cast_with_floating(&mut e, P0, card());
    loop {
        match e.pending().clone() {
            Pending::YesNo { .. } => kit::yes_no(&mut e, gift),
            Pending::ChoosePlayer { player, .. } => {
                e.apply(player, PlayerAction::ChoosePlayer(P1)).unwrap();
            }
            Pending::ChooseTargets { .. } => kit::aim(&mut e, &[mine], &[]),
            _ => break,
        }
    }
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, mine), Zone::Exile);
    pass_until(&mut e, |e| e.state().turn.active == P1);
    (e, mine)
}

/// "If the gift wasn't promised, return that card to the battlefield under
/// its owner's control with a +1/+1 counter on it at the beginning of the
/// next end step."
#[test]
fn without_a_gift_the_creature_comes_back_bigger() {
    let (e, mine) = gust(false);
    assert_eq!(kit::zone_of(&e, mine), Zone::Battlefield);
    assert_eq!(pt(&e, mine), (3, 3));
    assert!(tokens_of(&e, P1).is_empty());
}

#[test]
fn with_the_gift_it_stays_away_and_they_get_a_fish() {
    let (e, mine) = gust(true);
    assert_eq!(kit::zone_of(&e, mine), Zone::Exile);
    let fish = tokens_of(&e, P1);
    assert_eq!(fish.len(), 1);
    assert_eq!(pt(&e, fish[0]), (1, 1));
}
