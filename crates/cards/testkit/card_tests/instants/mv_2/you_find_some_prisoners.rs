#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_caster_chooses_one_of_the_opponents_three_cards() {
    let card = index::YOU_FIND_SOME_PRISONERS;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[], &[card], &[index::GRIZZLY_BEARS]);
        let bear = lk::put_on_top(&mut e, P1, index::GRIZZLY_BEARS);
        lk::float(&mut e, P0, &[(ManaColor::Red, 4)]);
        lk::announce(&mut e, P0, card, 1, 0, &[], &[P1]);
        lk::go_on(&mut e);
        let Pending::ChooseCards {
            player,
            options,
            min,
            max,
            ..
        } = e.pending()
        else {
            panic!("expected three cards, got {:?}", e.pending())
        };
        assert_eq!(*player, if revision >= 9 { P0 } else { P1 });
        assert_eq!((*min, *max), (1, 1));
        assert_eq!(options.len(), 3);
        assert!(options.contains(&bear));
        e.apply(
            *player,
            PlayerAction::ChooseObjects {
                objects: vec![bear],
            },
        )
        .unwrap();
        lk::settle(&mut e);
        if revision >= 9 {
            e.apply(P0, PlayerAction::CastSpell { card: bear }).unwrap();
            lk::settle(&mut e);
            assert_eq!(lk::obj(&e, P0, index::GRIZZLY_BEARS), bear);
        }
    }
}
