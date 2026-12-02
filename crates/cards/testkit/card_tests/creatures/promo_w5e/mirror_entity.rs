//! `crates/cards/sets/2007/src/lrw/mirror_entity.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn mirror_entity() -> CardIndex {
    card_index("17e905ca-c0bd-473d-95a7-e180ba5fea43")
}

#[test]
fn mirror_entity_sets_pt_to_x_and_grants_all_creature_types() {
    let (mut e, p0, p1) =
        cr_start(Duel::new(SEED, plains()).battlefield(0, &[mirror_entity(), llanowar_elves()]));
    let entity = on_battlefield(&e, p0, mirror_entity()).expect("Mirror Entity");
    let elf = on_battlefield(&e, p0, llanowar_elves()).expect("Elf");

    float_all_mana(&mut e, p0, 4);
    activate(&mut e, p0, mirror_entity(), 0);
    e.apply(p0, PlayerAction::ChooseNumber(4)).unwrap();
    pass_until(&mut e, stack_is_empty);

    assert_eq!(pt(&e, entity), (4, 4));
    assert_eq!(pt(&e, elf), (4, 4));
    assert!(
        e.state()
            .object(elf)
            .expect("Elf")
            .characteristics()
            .subtypes
            .contains(baylee_core::generated::subtypes::creature::DRAGON)
    );

    cross_turn(&mut e, p0, p1);
    assert_eq!(pt(&e, elf), (1, 1));
}
