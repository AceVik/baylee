//! `crates/cards/sets/2007/src/lrw/ceaseless_searblades.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn ceaseless_searblades() -> CardIndex {
    card_index("bbed284c-987a-4765-b3a8-4f18a228ad0e")
}

fn incandescent_soulstoke() -> CardIndex {
    card_index("934bd9f9-937b-4c6b-a849-012ae6bd3321")
}

#[test]
fn ceaseless_searblades_pumps_when_elemental_ability_is_activated() {
    let (mut e, p0, p1) = cr_start(
        Duel::new(SEED, mountain())
            .battlefield(0, &[ceaseless_searblades(), incandescent_soulstoke()]),
    );
    let blades = on_battlefield(&e, p0, ceaseless_searblades()).expect("Searblades");
    assert_eq!(pt(&e, blades), (3, 5));

    float_all_mana(&mut e, p0, 2);
    activate(&mut e, p0, incandescent_soulstoke(), 1);
    pass_until(&mut e, stack_is_empty);
    assert_eq!(pt(&e, blades), (4, 5));

    cross_turn(&mut e, p0, p1);
    assert_eq!(pt(&e, blades), (3, 5));
}
