//! Ark of Hunger — {2}{R}{W} — Artifact
//! Milling feeds it, and taking the card back out makes it bite.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("2c654772-c786-4966-a46e-9556bbf31d7c")
}

/// "{T}: Mill a card. You may play that card this turn." and "Whenever one or
/// more cards leave your graveyard, this artifact deals 1 damage to each
/// opponent and you gain 1 life." The card going in does nothing.
#[test]
fn playing_the_milled_land_bites_once() {
    let swamp = index::SWAMP;
    let mut e = kit::game_now(SEED, &[card()], &[], &[swamp], &[]);
    let milled = kit::put_on_top(&mut e, P0, swamp);
    let (mine, theirs) = (kit::life(&e, P0), kit::life(&e, P1));
    kit::use_ability(&mut e, P0, card(), 1, &[], &[]);
    assert_eq!(kit::zone_of(&e, milled), Zone::Graveyard);
    assert_eq!((kit::life(&e, P0), kit::life(&e, P1)), (mine, theirs));
    e.apply(P0, PlayerAction::PlayLand { card: milled })
        .unwrap();
    kit::settle(&mut e);
    assert_eq!(kit::zone_of(&e, milled), Zone::Battlefield);
    assert_eq!(
        (kit::life(&e, P0), kit::life(&e, P1)),
        (mine + 1, theirs - 1)
    );
}
