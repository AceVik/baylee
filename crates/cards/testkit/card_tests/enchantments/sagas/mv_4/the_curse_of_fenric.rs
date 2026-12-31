use super::*;
use baylee_core::{
    generated::{index, subtypes::creature},
    preset::RULES_REVISION,
};
use legends_kit::{self as lk, P0, P1};

#[test]
fn chapter_two_replaces_the_prior_types() {
    let card = card_index("ef7fce1b-0d95-4f92-a8ad-09d9756fa0e4");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[], &[index::ORNITHOPTER], &[card], &[]);
        let host = lk::obj(&e, P1, index::ORNITHOPTER);
        lk::float(&mut e, P0, &[(ManaColor::White, 3), (ManaColor::Green, 1)]);
        cast_with_floating(&mut e, P0, card);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[], &[]);
        pass_until(&mut e, |e| {
            matches!(e.pending(), Pending::ChooseTargets { .. })
        });
        lk::aim(&mut e, &[host], &[]);
        lk::settle(&mut e);
        let c = e.state().object(host).unwrap().characteristics();
        assert_eq!(pt(&e, host), (6, 6));
        assert!(c.subtypes.contains(creature::HORROR));
        assert!(!keywords(&e, host).contains(KeywordSet::FLYING));
        assert_eq!(c.types.contains(TypeSet::ARTIFACT), revision < 9);
    }
}
