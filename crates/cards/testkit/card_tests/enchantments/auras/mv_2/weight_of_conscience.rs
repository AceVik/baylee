#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn a_pair_of_bears_can_exile_the_enchanted_creature() {
    let card = index::WEIGHT_OF_CONSCIENCE;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GRIZZLY_BEARS, index::RUNECLAW_BEAR, index::GRAY_OGRE],
            &[index::HILL_GIANT],
            &[card],
            &[],
        );
        let bears = lk::obj(&e, P0, index::GRIZZLY_BEARS);
        let other = lk::obj(&e, P0, index::RUNECLAW_BEAR);
        let giant = lk::obj(&e, P1, index::HILL_GIANT);
        lk::float(&mut e, P0, &[(ManaColor::White, 2)]);
        lk::cast_at(&mut e, P0, card, &[giant], &[]);
        let aura = lk::obj(&e, P0, card);
        let Pending::Priority { legal, .. } = e.pending() else {
            panic!("expected priority")
        };
        let slot = legal.abilities.iter().find(|(id, _)| *id == aura);
        assert_eq!(slot.is_some(), revision >= 9);
        if let Some(&(_, index)) = slot {
            activate(&mut e, P0, card, index);
            assert!(
                matches!(e.pending(),Pending::ChooseCards{options,max:1,..} if options.len()==2)
            );
            e.apply(
                P0,
                PlayerAction::ChooseObjects {
                    objects: vec![bears],
                },
            )
            .unwrap();
            assert!(matches!(e.pending(),Pending::ChooseCards{options,..} if options==&[other]));
            e.apply(
                P0,
                PlayerAction::ChooseObjects {
                    objects: vec![other],
                },
            )
            .unwrap();
            lk::settle(&mut e);
            assert_eq!(lk::zone_of(&e, giant), Zone::Exile);
        }
    }
}
