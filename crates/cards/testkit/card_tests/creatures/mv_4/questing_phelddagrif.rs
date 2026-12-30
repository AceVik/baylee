//! One opponent gets the Hippo.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::preset::RULES_REVISION;

#[test]
fn questing_phelddagrif_gives_only_the_target_a_hippo() {
    let hippo = card_index("97f3afdb-dcee-44da-b210-c8d20030baff");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::team_game_at(revision, SEED, &[hippo], &[]);
        let target = PlayerId::new(3);
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 1)]);
        lk::use_ability(&mut e, lk::P0, hippo, 0, &[], &[target]);
        assert_eq!(lk::token_names(&e, target).len(), 1);
        assert_eq!(
            lk::token_names(&e, PlayerId::new(2)).len(),
            usize::from(revision == 8)
        );
    }
}
