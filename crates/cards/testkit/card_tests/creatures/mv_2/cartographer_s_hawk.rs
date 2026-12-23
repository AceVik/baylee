//! Cartographer's Hawk: it brings a Plains home from a player with more
//! lands.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("ac8cf699-f67b-44da-bb79-eb95cfc0026d")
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

/// "When this creature deals combat damage to a player who controls more lands
/// than you, return it to its owner's hand. If you do, you may search your
/// library for a Plains card, put it onto the battlefield tapped, then
/// shuffle."
#[test]
fn it_returns_with_a_plains_from_a_player_with_more_lands_only() {
    let plains = index::PLAINS;
    for (theirs, ahead) in [(&[plains, plains][..], true), (&[plains][..], false)] {
        let mut e = kit::game_now(SEED, &[card(), index::FOREST], theirs, &[plains], &[]);
        let hawk = kit::obj(&e, P0, card());
        let land = kit::put_on_top(&mut e, P0, plains);
        swing(&mut e, &[hawk]);
        if ahead {
            assert_eq!(kit::until_asked(&mut e), P0, "you may");
            kit::yes_no(&mut e, true);
            let (_, options) = kit::card_choice(&mut e);
            assert_eq!(options, [land], "the Forests are no Plains");
            kit::choose(&mut e, &[land]);
        }
        kit::through_combat(&mut e);
        assert_eq!(kit::life(&e, P1), 18);
        assert_eq!(on_battlefield(&e, P0, card()).is_none(), ahead, "the Hawk");
        assert_eq!(in_hand(&e, P0, card()).is_some(), ahead);
        let found = on_battlefield(&e, P0, plains);
        assert_eq!(found.is_some(), ahead, "the Plains");
        assert!(found.is_none_or(|land| kit::tapped(&e, land)));
    }
}
