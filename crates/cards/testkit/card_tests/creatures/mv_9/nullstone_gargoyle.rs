use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0, P1};

#[test]
fn a_second_spell_in_response_does_not_save_the_first() {
    let card = card_index("7b175a33-a05c-49fa-802a-36f7013c892a");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card],
            &[],
            &[index::LIGHTNING_BOLT; 2],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        lk::announce(&mut e, P0, index::LIGHTNING_BOLT, 0, 0, &[], &[P1]);
        lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[], &[P1]);
        assert_eq!(lk::life(&e, P1), if revision >= 9 { 17 } else { 14 });
    }
}
