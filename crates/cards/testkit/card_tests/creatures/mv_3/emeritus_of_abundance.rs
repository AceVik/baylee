//! `cards/creatures/mv_3/emeritus_of_abundance.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

#[test]
fn it_enters_prepared_and_again_as_it_attacks_with_eight_lands() {
    let card = index::EMERITUS_OF_ABUNDANCE;
    for (lands, again) in [(8, true), (7, false)] {
        let mut board = vec![index::FOREST; lands];
        board.push(index::SOL_RING);
        let mut e = kit::game_now(SEED, &board, &[], &[card, index::LIGHTNING_BOLT], &[]);
        let id = in_hand(&e, P0, card).unwrap();
        let bolt = kit::into_graveyard(&mut e, P0, index::LIGHTNING_BOLT);
        kit::float(&mut e, P0, &[(ManaColor::Green, 5)]);
        cast_with_floating(&mut e, P0, card);
        kit::settle(&mut e);
        kit::cast_prepared(&mut e, P0, id);
        kit::aim(&mut e, &[bolt], &[]);
        kit::settle(&mut e);
        assert_eq!(kit::zone_of(&e, bolt), Zone::Hand);
        assert!(!kit::is_prepared(&e, id));
        kit::next_main(&mut e, P0);
        kit::attack(&mut e, &[id]);
        assert_eq!(kit::is_prepared(&e, id), again);
    }
}
