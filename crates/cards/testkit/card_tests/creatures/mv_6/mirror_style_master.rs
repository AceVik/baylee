use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn copy_the_modified_attackers_together_then_exile_at_end_of_combat() {
    let card = card_index("6a871d70-a46d-4357-8c7d-876f7a004eb7");
    for (revision, food) in [(8, 2), (RULES_REVISION, 1)] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[
                card,
                index::PEREGRIN_TOOK,
                index::GRIZZLY_BEARS,
                index::GRAY_OGRE,
            ],
            &[],
            &[],
            &[],
        );
        let master = lk::obj(&e, P0, card);
        let bear = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let ogre = lk::obj(&e, P0, index::GRAY_OGRE);
        for id in [bear, ogre] {
            lk::set_counters(&mut e, id, CounterKind::P1P1, 1);
        }
        lk::attack(&mut e, &[master, bear, ogre]);
        assert_eq!(lk::foods(&e, P0), food);
        assert_eq!(tokens_of(&e, P0).len(), 2 + food);
        if revision >= 9 {
            assert_eq!(e.state().combat.attackers().len(), 5);
            for id in tokens_of(&e, P0) {
                assert_eq!(
                    e.state()
                        .combat
                        .attackers()
                        .iter()
                        .any(|a| a.creature == id),
                    types(&e, id).contains(TypeSet::CREATURE)
                );
                assert!(lk::tapped(&e, id));
            }
        }
        lk::through_combat(&mut e);
        assert!(tokens_of(&e, P0).is_empty());
    }
}
