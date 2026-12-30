use super::*;
use baylee_core::{
    generated::{index, subtypes::creature},
    preset::RULES_REVISION,
};
use legends_kit::{self as lk, P0, P1};

#[test]
fn the_fish_is_still_an_artifact() {
    let card = card_index("816e13c6-79d8-431f-a04e-15c423baf7b3");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[index::ORNITHOPTER], &[card], &[]);
        let host = lk::obj(&e, P1, index::ORNITHOPTER);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3)]);
        lk::cast_at(&mut e, P0, card, &[host], &[]);
        let c = e.state().object(host).unwrap().characteristics();
        assert_eq!(pt(&e, host), (0, 1));
        assert!(c.subtypes.contains(creature::FISH));
        assert!(!c.subtypes.contains(creature::THOPTER));
        assert!(!keywords(&e, host).contains(KeywordSet::FLYING));
        assert_eq!(c.types.contains(TypeSet::ARTIFACT), revision >= 9);
    }
}
