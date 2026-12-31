use super::*;
use baylee_core::{generated::subtypes::creature, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn activating_the_first_ability_again_removes_phyrexian() {
    let card = card_index("12367806-5924-485c-814a-5b67dd79235e");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card], &[], &[], &[]);
        let id = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Black, 7)]);
        lk::use_ability(&mut e, P0, card, 0, &[], &[]);
        lk::use_ability(&mut e, P0, card, 1, &[], &[]);
        assert_eq!(pt(&e, id), (3, 3));
        assert!(
            e.state()
                .object(id)
                .unwrap()
                .characteristics()
                .subtypes
                .contains(creature::PHYREXIAN)
        );
        lk::use_ability(&mut e, P0, card, 0, &[], &[]);
        let c = e.state().object(id).unwrap().characteristics();
        assert!(c.subtypes.contains(creature::HUMAN) && c.subtypes.contains(creature::CLERIC));
        assert!(keywords(&e, id).contains(KeywordSet::DEATHTOUCH));
        assert_eq!(c.subtypes.contains(creature::PHYREXIAN), revision < 9);
        lk::use_ability(&mut e, P0, card, 2, &[], &[]);
        assert_eq!(pt(&e, id), if revision < 9 { (3, 3) } else { (2, 2) });
    }
}
