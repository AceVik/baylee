//! Realmbreaker, the Invasion Tree: steals lands for good, and ends in a
//! gathering of Praetors.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("77398866-eebb-4091-b566-7726f8194a59")
}

/// "Target opponent mills three cards. Put a land card from their graveyard
/// onto the battlefield tapped under your control. It gains 'If this land
/// would leave the battlefield, exile it instead of putting it anywhere
/// else.'"
#[test]
fn a_milled_land_is_yours_until_it_is_exiled() {
    let boomerang = index::BOOMERANG;
    let mut e = kit::game_now(SEED, &[card()], &[], &[boomerang], &[]);
    let library = library_size(&e, P1);
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    activate(&mut e, P0, card(), 0);
    kit::aim(&mut e, &[], &[P1]);
    let (player, offer) = kit::card_choice(&mut e);
    assert_eq!((player, offer.len()), (P0, 3));
    assert_eq!(library_size(&e, P1), library - 3);
    let land = offer[0];
    kit::choose(&mut e, &[land]);
    kit::settle(&mut e);
    assert_eq!(e.state().object(land).unwrap().controller, P0);
    assert!(kit::tapped(&e, land));
    kit::float(&mut e, P0, &[(ManaColor::Blue, 2)]);
    kit::cast_at(&mut e, P0, boomerang, &[land], &[]);
    assert_eq!(kit::zone_of(&e, land), Zone::Exile);
}

/// "{10}, {T}, Sacrifice Realmbreaker: Search your library for any number of
/// Praetor cards, put them onto the battlefield, then shuffle."
#[test]
fn it_calls_every_praetor() {
    let praetors = [index::URABRASK_THE_HIDDEN, index::ELESH_NORN_GRAND_CENOBITE];
    let hand = [praetors[0], praetors[1], index::SERRA_ANGEL];
    let mut e = kit::game_now(SEED, &[card()], &[], &hand, &[]);
    let tree = kit::obj(&e, P0, card());
    let [first, second, _] = hand.map(|c| kit::put_on_top(&mut e, P0, c));
    kit::float(&mut e, P0, &[(ManaColor::Green, 10)]);
    activate(&mut e, P0, card(), 1);
    assert_eq!(kit::zone_of(&e, tree), Zone::Graveyard);
    let (_, offer) = kit::card_choice(&mut e);
    assert_eq!(offer.len(), 2);
    kit::choose(&mut e, &[first, second]);
    kit::settle(&mut e);
    let called = [first, second].map(|id| kit::zone_of(&e, id));
    assert_eq!(called, [Zone::Battlefield; 2]);
}
