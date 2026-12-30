//! The other player's copy does not make the penalty larger.
use super::{ManaColor, card_index, power_of};
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn compound_fracture_counts_only_your_graveyard() {
    let spell = card_index("1722d6d0-b435-4d4a-af33-21aab2199f6c");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            1214,
            &[],
            &[index::SERRA_ANGEL],
            &[spell, spell],
            &[spell],
        );
        let angel = lk::obj(&e, lk::P1, index::SERRA_ANGEL);
        lk::into_graveyard(&mut e, lk::P0, spell);
        lk::into_graveyard(&mut e, lk::P1, spell);
        lk::float(&mut e, lk::P0, &[(ManaColor::Black, 1)]);
        lk::cast_at(&mut e, lk::P0, spell, &[angel], &[]);
        assert_eq!(power_of(&e, angel), Some(if revision == 8 { 1 } else { 2 }));
    }
}
