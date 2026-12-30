#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn a_kindred_golem_has_first_strike_even_before_it_animates() {
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::FIRDOCH_CORE],
            &[],
            &[index::BLADE_SPLICER],
            &[],
        );
        let core = lk::obj(&e, P0, index::FIRDOCH_CORE);
        lk::float(&mut e, P0, &[(ManaColor::White, 3)]);
        lk::cast_at(&mut e, P0, index::BLADE_SPLICER, &[], &[]);
        assert!(!types(&e, core).intersects(TypeSet::CREATURE));
        assert_eq!(
            keywords(&e, core).contains(KeywordSet::FIRST_STRIKE),
            revision >= 9
        );
        assert!(keywords(&e, tokens_of(&e, P0)[0]).contains(KeywordSet::FIRST_STRIKE));
    }
}
