//! Tests for `Prismatic Omen` (`d90882ae-6572-4214-8d9c-0bdfb75f9be2`).
use super::*;
use baylee_core::generated::subtypes;

fn prismatic_omen() -> CardIndex {
    card_index("d90882ae-6572-4214-8d9c-0bdfb75f9be2")
}

#[test]
fn prismatic_omen_grants_all_basic_land_types_to_your_lands_only() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(541, forest())
        .battlefield(0, &[prismatic_omen(), forest()])
        .battlefield(1, &[mountain(), grizzly_bears()])
        .hand(0, &[unsummon()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    let opp_mountain = on_battlefield(&engine, p1, mountain()).unwrap();
    let opp_bears = on_battlefield(&engine, p1, grizzly_bears()).unwrap();

    let my_subtypes = engine
        .state()
        .object(my_forest)
        .unwrap()
        .characteristics()
        .subtypes;
    for basic in [
        subtypes::land::PLAINS,
        subtypes::land::ISLAND,
        subtypes::land::SWAMP,
        subtypes::land::MOUNTAIN,
        subtypes::land::FOREST,
    ] {
        assert!(my_subtypes.contains(basic));
    }

    let opp_subtypes = engine
        .state()
        .object(opp_mountain)
        .unwrap()
        .characteristics()
        .subtypes;
    assert!(!opp_subtypes.contains(subtypes::land::ISLAND));

    // A Forest you control now has Island's {U} mana ability to cast Unsummon.
    cast_from_hand(&mut engine, p0, unsummon());
    aim_at(&mut engine, p0, opp_bears);
    pass_until(&mut engine, stack_is_empty);
    assert!(in_hand(&engine, p1, grizzly_bears()).is_some());
}
