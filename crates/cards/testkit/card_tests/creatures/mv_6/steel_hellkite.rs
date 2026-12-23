//! Steel Hellkite: X takes the permanents of a player it has hit.

use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

fn card() -> CardIndex {
    card_index("6e64f1e0-ddd6-4ee7-8797-086e234b02e8")
}

/// "Destroy each nonland permanent with mana value X whose controller was
/// dealt combat damage by this creature this turn": nobody before the hit, and
/// then two of theirs, not the one worth 1, and nothing of yours.
#[test]
fn it_destroys_what_the_player_it_hit_controls() {
    let (bears, elves) = (index::GRIZZLY_BEARS, index::LLANOWAR_ELVES);
    for hit in [false, true] {
        let theirs = [bears, index::WHITE_KNIGHT, elves];
        let mut e = kit::game_now(SEED, &[card(), bears], &theirs, &[], &[]);
        let (own, dragon) = (kit::obj(&e, P0, bears), kit::obj(&e, P0, card()));
        let theirs = theirs.map(|c| kit::obj(&e, P1, c));
        if hit {
            kit::attack(&mut e, &[dragon]);
            kit::block(&mut e, &[]);
            kit::through_combat(&mut e);
        }
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        activate(&mut e, P0, card(), 1);
        kit::drive(&mut e, &[], true, 2);
        kit::settle(&mut e);
        let gone = theirs.map(|id| kit::zone_of(&e, id) == Zone::Graveyard);
        assert_eq!(gone, [hit, hit, false]);
        assert_eq!(kit::zone_of(&e, own), Zone::Battlefield);
        kit::float(&mut e, P0, &[(ManaColor::Colorless, 2)]);
        assert!(!kit::offered(&e, card(), P0, 1), "only once each turn");
        assert!(kit::offered(&e, card(), P0, 0));
    }
}
