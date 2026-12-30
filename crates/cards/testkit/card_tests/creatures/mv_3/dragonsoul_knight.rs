use super::*;
use baylee_core::{generated::subtypes::creature, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn dragon_replaces_both_creature_types_until_cleanup() {
    let card = card_index("f8fb5a40-4e32-4817-bf56-484add976475");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let id = lk::obj(&e, P0, card);
        lk::float(
            &mut e,
            P0,
            &[
                (ManaColor::White, 1),
                (ManaColor::Blue, 1),
                (ManaColor::Black, 1),
                (ManaColor::Red, 1),
                (ManaColor::Green, 1),
            ],
        );
        lk::use_ability(&mut e, P0, card, 0, &[], &[]);
        let c = e.state().object(id).unwrap().characteristics();
        assert_eq!(pt(&e, id), (7, 5));
        assert!(c.subtypes.contains(creature::DRAGON));
        assert_eq!(c.subtypes.contains(creature::KNIGHT), revision < 9);
        assert_eq!(c.subtypes.contains(creature::HUMAN), revision < 9);
        assert!(
            c.keywords.contains(
                KeywordSet::FLYING
                    .union(KeywordSet::TRAMPLE)
                    .union(KeywordSet::FIRST_STRIKE)
            )
        );
        lk::next_main(&mut e, P0);
        assert_eq!(pt(&e, id), (2, 2));
        assert!(
            !e.state()
                .object(id)
                .unwrap()
                .characteristics()
                .subtypes
                .contains(creature::DRAGON)
        );
    }
}
