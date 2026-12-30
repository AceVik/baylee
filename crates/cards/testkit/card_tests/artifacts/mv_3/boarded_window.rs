#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_core::{generated::index, preset::RULES_REVISION};
use legends_kit::{self as lk, P0};

#[test]
fn paying_four_life_is_not_taking_damage() {
    let card = index::BOARDED_WINDOW;
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(revision, SEED, &[card, index::GREED], &[], &[], &[]);
        let window = lk::obj(&e, P0, card);
        lk::float(&mut e, P0, &[(ManaColor::Black, 2)]);
        for _ in 0..2 {
            lk::use_ability(&mut e, P0, index::GREED, 0, &[], &[]);
        }
        assert_eq!(lk::life(&e, P0), 16);
        lk::to_step(&mut e, P0, baylee_engine::turn::Step::End);
        lk::settle(&mut e);
        assert_eq!(
            lk::zone_of(&e, window),
            if revision >= 9 {
                Zone::Battlefield
            } else {
                Zone::Exile
            }
        );
    }
}
