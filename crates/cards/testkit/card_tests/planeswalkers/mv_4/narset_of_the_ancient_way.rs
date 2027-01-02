//! `narset_of_the_ancient_way.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;
use baylee_card_testkit::card_tests::legends_kit::{self as lk, P0, P1};
use baylee_core::generated::index;

fn narset() -> CardIndex {
    card_index("b7ac6e89-941f-4ad9-a437-38ec38ec5263")
}

/// −2: the discarded card's mana value is the damage, chosen after the
/// discard; a land does nothing.
#[test]
fn a_discarded_nonland_card_is_the_damage() {
    for spell in [true, false] {
        let mut e = lk::game_now(
            SEED,
            &[narset()],
            &[index::SHIVAN_DRAGON],
            &[index::GLORIOUS_ANTHEM, basic_forest()],
            &[],
        );
        let anthem = in_hand(&e, P0, index::GLORIOUS_ANTHEM).unwrap();
        let forest = in_hand(&e, P0, basic_forest()).unwrap();
        let dragon = lk::obj(&e, P1, index::SHIVAN_DRAGON);
        let walker = lk::obj(&e, P0, narset());
        lk::set_counters(&mut e, walker, CounterKind::Loyalty, 4);
        activate(&mut e, P0, narset(), 1);
        lk::go_on(&mut e);
        e.apply(P0, PlayerAction::YesNo(true)).unwrap();
        lk::choose(&mut e, &[if spell { anthem } else { forest }]);
        lk::go_on(&mut e);
        if spell {
            lk::aim(&mut e, &[dragon], &[]);
            lk::settle(&mut e);
        }
        assert!(stack_is_empty(&e));
        assert_eq!(lk::damage_on(&e, dragon), if spell { 3 } else { 0 });
    }
}

/// +1: the mana pays for a noncreature spell and not for a creature.
#[test]
fn the_mana_is_for_noncreature_spells() {
    let mut e = lk::game_now(
        SEED,
        &[narset()],
        &[],
        &[
            index::LIGHTNING_BOLT,
            index::ELVISH_MYSTIC,
            index::GOBLIN_GUIDE,
        ],
        &[],
    );
    let walker = lk::obj(&e, P0, narset());
    lk::set_counters(&mut e, walker, CounterKind::Loyalty, 4);
    let life = lk::life(&e, P0);
    activate(&mut e, P0, narset(), 0);
    for _ in 0..6 {
        match e.pending().clone() {
            Pending::Priority { .. } if stack_is_empty(&e) => break,
            Pending::Priority { .. } => lk::pass_once(&mut e),
            Pending::ChooseColor { player, .. } => {
                e.apply(player, PlayerAction::ChooseColor(ManaColor::Red))
                    .unwrap();
            }
            other => panic!("unexpected {other:?}"),
        }
    }
    assert_eq!(lk::life(&e, P0), life + 2);
    assert!(lk::castable(&e, P0, index::LIGHTNING_BOLT));
    assert!(!lk::castable(&e, P0, index::GOBLIN_GUIDE));
}
