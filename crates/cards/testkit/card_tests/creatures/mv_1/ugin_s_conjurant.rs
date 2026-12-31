use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn one_counter_prevents_the_whole_bolt() {
    let card = card_index("787055e6-5d65-458e-a56e-66ef0574d2ca");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GLORIOUS_ANTHEM],
            &[],
            &[card, index::LIGHTNING_BOLT, index::SHOCK],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Red, 3)]);
        lk::announce(&mut e, P0, card, 0, 1, &[], &[]);
        lk::settle(&mut e);
        let monk = lk::obj(&e, P0, card);
        assert_eq!(pt(&e, monk), (2, 2));
        lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[monk], &[]);
        assert_eq!(
            lk::zone_of(&e, monk),
            if revision >= 9 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if revision >= 9 {
            assert_eq!(pt(&e, monk), (1, 1));
            assert_eq!(lk::damage_on(&e, monk), 0);
            lk::cast_at(&mut e, P0, index::SHOCK, &[monk], &[]);
            assert_eq!(lk::zone_of(&e, monk), Zone::Graveyard);
        }
    }
}
