use super::*;
use baylee_core::{
    color::Color,
    generated::{index, subtypes::creature},
    preset::RULES_REVISION,
};
use legends_kit::{self as lk, P0};

#[test]
fn a_blue_land_becomes_green_and_stays_a_land() {
    let card = card_index("cdc0621a-5a88-46a0-90fa-87ba1e7e1eb2");
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[card, index::FAERIE_CONCLAVE],
            &[],
            &[],
            &[],
        );
        let land = lk::obj(&e, P0, index::FAERIE_CONCLAVE);
        lk::float(&mut e, P0, &[(ManaColor::Blue, 2), (ManaColor::Green, 1)]);
        lk::use_ability(&mut e, P0, index::FAERIE_CONCLAVE, 1, &[], &[]);
        assert!(
            e.state()
                .object(land)
                .unwrap()
                .characteristics()
                .colors
                .contains(Color::Blue)
        );
        lk::use_ability(&mut e, P0, card, 0, &[land], &[]);
        let c = e.state().object(land).unwrap().characteristics();
        assert_eq!(pt(&e, land), (2, 2));
        assert!(c.types.contains(TypeSet::LAND.union(TypeSet::CREATURE)));
        assert!(c.subtypes.contains(creature::FAERIE));
        assert!(c.colors.contains(Color::Green));
        assert_eq!(c.colors.contains(Color::Blue), revision < 9);
        lk::next_main(&mut e, P0);
        assert_eq!(pt(&e, land), (2, 2));
    }
}
