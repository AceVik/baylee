use super::{SEED, card_index, legends_kit};
use baylee_core::preset::RULES_REVISION;

#[test]
fn the_reconfigured_creature_deals_the_damage() {
    let card = card_index("e49c4d9a-6413-440f-ba5b-396fea6c03d9");
    for revision in [8, RULES_REVISION] {
        assert_eq!(
            legends_kit::life_from_becoming_blocked(revision, SEED, card, 1),
            i32::from(revision >= 9)
        );
    }
}
