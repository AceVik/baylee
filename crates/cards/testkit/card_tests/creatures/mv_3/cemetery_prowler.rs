#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_choice_includes_each_graveyard() {
    let card = card_index("fa53cc50-f06f-44b0-850f-cfa6e0caa4c5");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[],
            &[],
            &[card, forest(), index::GRIZZLY_BEARS],
            &[index::GRIZZLY_BEARS],
        );
        let mine = lk::into_graveyard(&mut e, P0, forest());
        let theirs = lk::into_graveyard(&mut e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Green, 3)]);
        lk::cast_until_asked(&mut e, P0, card);
        let (_, options) = lk::card_choice(&mut e);
        assert!(options.contains(&mine));
        assert_eq!(options.contains(&theirs), revision >= 9);
        let chosen = if revision >= 9 { theirs } else { mine };
        lk::choose(&mut e, &[chosen]);
        lk::settle(&mut e);
        assert_eq!(lk::zone_of(&e, chosen), Zone::Exile);
        lk::float(&mut e, P0, &[(ManaColor::Green, 1)]);
        assert_eq!(lk::castable(&e, P0, index::GRIZZLY_BEARS), revision >= 9);
        if revision >= 9 {
            lk::cast_at(&mut e, P0, index::GRIZZLY_BEARS, &[], &[]);
            assert_eq!(lk::pool_total(&e, P0), 0);
        }
    }
}
