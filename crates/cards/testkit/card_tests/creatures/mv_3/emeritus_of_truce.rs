//! `cards/creatures/mv_3/emeritus_of_truce.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit as kit;
use baylee_core::generated::index;
use kit::{P0, P1};

/// The Inkling goes to the target player before the creatures are counted.
#[test]
fn it_is_prepared_when_an_opponent_has_more_creatures() {
    for (theirs, prepared) in [
        (
            vec![
                index::HILL_GIANT,
                index::GRIZZLY_BEARS,
                index::SHIVAN_DRAGON,
            ],
            true,
        ),
        (vec![index::HILL_GIANT, index::GRIZZLY_BEARS], false),
    ] {
        let card = index::EMERITUS_OF_TRUCE;
        let mut e = kit::game_now(SEED, &[], &theirs, &[card], &[]);
        let id = in_hand(&e, P0, card).unwrap();
        kit::float(&mut e, P0, &[(ManaColor::White, 3)]);
        cast_with_floating(&mut e, P0, card);
        kit::resolve_with(&mut e, &[]);
        assert_eq!(tokens_of(&e, P0).len(), 1);
        assert_eq!(kit::is_prepared(&e, id), prepared);
        if prepared {
            let giant = kit::obj(&e, P1, index::HILL_GIANT);
            let life = kit::life(&e, P1);
            kit::float(&mut e, P0, &[(ManaColor::White, 1)]);
            kit::cast_prepared(&mut e, P0, id);
            kit::aim(&mut e, &[giant], &[]);
            kit::settle(&mut e);
            assert_eq!(kit::zone_of(&e, giant), Zone::Exile);
            assert_eq!(kit::life(&e, P1), life + 3);
            assert!(!kit::is_prepared(&e, id));
        }
    }
}
