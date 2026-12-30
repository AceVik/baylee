use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn four_damage_against_three_counters_leaves_no_damage() {
    let card = card_index("649e7237-b38b-43e9-83f4-763751fb1bea");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[index::GLORIOUS_ANTHEM],
            &[],
            &[card, index::LIGHTNING_BOLT, index::FLAME_SLASH],
            &[],
        );
        lk::float(&mut e, P0, &[(ManaColor::Green, 3), (ManaColor::Black, 1)]);
        lk::cast_at(&mut e, P0, card, &[], &[]);
        let hydra = lk::obj(&e, P0, card);
        assert_eq!(pt(&e, hydra), (7, 7));
        lk::float(&mut e, P0, &[(ManaColor::Red, 2)]);
        lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[hydra], &[]);
        assert_eq!(pt(&e, hydra), (4, 4));
        lk::cast_at(&mut e, P0, index::FLAME_SLASH, &[hydra], &[]);
        assert_eq!(
            lk::zone_of(&e, hydra),
            if revision >= 9 {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        if revision >= 9 {
            assert_eq!(pt(&e, hydra), (1, 1));
            assert_eq!(lk::damage_on(&e, hydra), 0);
        }
    }
}
