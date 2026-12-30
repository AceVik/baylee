//! The extra +2/+2 counts just the caster's copy.
use super::{ManaColor, card_index, power_of};
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::{generated::index, preset::RULES_REVISION};

#[test]
fn growth_cycle_counts_only_your_graveyard() {
    let spell = card_index("ec714e79-10ec-43ea-a0ff-f8c9083fe015");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            1215,
            &[index::SERRA_ANGEL],
            &[],
            &[spell, spell],
            &[spell],
        );
        let angel = lk::obj(&e, lk::P0, index::SERRA_ANGEL);
        lk::into_graveyard(&mut e, lk::P0, spell);
        lk::into_graveyard(&mut e, lk::P1, spell);
        lk::float(&mut e, lk::P0, &[(ManaColor::Green, 2)]);
        lk::cast_at(&mut e, lk::P0, spell, &[angel], &[]);
        assert_eq!(
            power_of(&e, angel),
            Some(if revision == 8 { 11 } else { 9 })
        );
    }
}
