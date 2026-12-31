use super::{SEED, card_index, legends_kit};
use baylee_core::preset::RULES_REVISION;

#[test]
fn the_equipped_creature_deals_the_damage() {
    let card = card_index("4f5f0988-0b1f-4f4b-bcee-cc76fa484d9e");
    for revision in [8, RULES_REVISION] {
        assert_eq!(
            legends_kit::life_from_becoming_blocked(revision, SEED, card, 0),
            i32::from(revision >= 9)
        );
    }
}
