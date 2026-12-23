//! Silent-Blade Oni: combat damage lets you cast a spell from the damaged
//! player's hand for nothing.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("4f515250-0f1f-4fb7-aa75-b703b81ccd4a")
}

/// Player 0 attacks player 1 with exactly these; nothing has blocked yet.
#[track_caller]
fn swing(e: &mut Engine<RegistryLookup>, attackers: &[ObjectId]) {
    let able = kit::attackers_offered(e);
    assert!(
        attackers.iter().all(|a| able.contains(a)),
        "they may attack"
    );
    let at = |a: &ObjectId| (*a, Defender::Player(P1));
    let attackers = attackers.iter().map(at).collect();
    e.apply(P0, PlayerAction::DeclareAttackers { attackers })
        .unwrap();
}

/// "Whenever this creature deals combat damage to a player, look at that
/// player's hand. You may cast a spell from among those cards without paying
/// its mana cost."
#[test]
fn it_casts_one_spell_out_of_the_damaged_players_hand() {
    let (bears, divination) = (index::GRIZZLY_BEARS, index::DIVINATION);
    let theirs = [bears, divination, index::FOREST];
    let mut e = kit::game_now(SEED, &[card()], &[], &[bears], &theirs);
    let oni = kit::obj(&e, P0, card());
    let spells = [
        in_hand(&e, P1, bears).unwrap(),
        in_hand(&e, P1, divination).unwrap(),
    ];
    swing(&mut e, &[oni]);
    let (asked, hand) = kit::card_choice(&mut e);
    assert_eq!((asked, hand.len()), (P0, 3), "you look at the whole hand");
    kit::choose(&mut e, &[]);
    let (asked, mut options) = kit::card_choice(&mut e);
    options.sort_unstable();
    let mut offered = spells.to_vec();
    offered.sort_unstable();
    assert_eq!((asked, options), (P0, offered), "a spell, so no land");
    kit::choose(&mut e, &[spells[0]]);
    kit::settle(&mut e);
    assert_eq!(
        on_battlefield(&e, P0, bears),
        Some(spells[0]),
        "you cast it"
    );
    assert_eq!(kit::zone_of(&e, spells[1]), Zone::Hand, "one spell");
    assert_eq!(kit::life(&e, P1), 14);
}
