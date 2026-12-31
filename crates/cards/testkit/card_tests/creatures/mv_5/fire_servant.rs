#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn double_only_red_spell_damage() {
    let card = card_index("dbf64afa-ace6-44b9-b47f-750c7e52cc29");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[],
            &[index::PSIONIC_BLAST, index::LIGHTNING_BOLT],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Blue, 3), (ManaColor::Red, 1)]);
        lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P1]);
        assert_eq!(lk::life(&e, P1), 14);
        lk::cast_at(&mut e, P0, index::PSIONIC_BLAST, &[], &[P1]);
        assert_eq!(lk::life(&e, P1), if revision >= 9 { 10 } else { 6 });
    }
}
