//! Tests for `Life and Limb` (`d0d7250b-70d2-43f9-ae15-837227061ccb`).
use super::*;
use baylee_core::generated::subtypes;

fn life_and_limb() -> CardIndex {
    card_index("d0d7250b-70d2-43f9-ae15-837227061ccb")
}

#[test]
fn life_and_limb_turns_forests_and_saprolings_into_1_1_green_forest_saprolings() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(531, forest())
        .battlefield(0, &[life_and_limb(), forest()])
        .battlefield(1, &[forest(), llanowar_elves()])
        .hand(0, &[sprout()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let my_forest = on_battlefield(&engine, p0, forest()).unwrap();
    let opp_forest = on_battlefield(&engine, p1, forest()).unwrap();
    let opp_elves = on_battlefield(&engine, p1, llanowar_elves()).unwrap();

    for id in [my_forest, opp_forest] {
        assert_eq!(pt(&engine, id), (1, 1));
        let obj = engine.state().object(id).unwrap();
        let chars = obj.characteristics();
        assert!(chars.types.contains(TypeSet::LAND.union(TypeSet::CREATURE)));
        assert!(chars.subtypes.contains(subtypes::land::FOREST));
        assert!(chars.subtypes.contains(subtypes::creature::SAPROLING));
        assert_eq!(chars.colors, ColorSet::of(Color::Green));
    }

    let elves_chars = engine.state().object(opp_elves).unwrap().characteristics();
    assert!(!elves_chars.subtypes.contains(subtypes::land::FOREST));

    cast_from_hand(&mut engine, p0, sprout());
    pass_until(&mut engine, stack_is_empty);

    let saprolings = w5_tokens(&engine, p0, subtypes::creature::SAPROLING);
    assert_eq!(saprolings.len(), 1);
    let tok_chars = engine
        .state()
        .object(saprolings[0])
        .unwrap()
        .characteristics();
    assert!(
        tok_chars
            .types
            .contains(TypeSet::LAND.union(TypeSet::CREATURE))
    );
    assert!(tok_chars.subtypes.contains(subtypes::land::FOREST));
    assert_eq!(pt(&engine, saprolings[0]), (1, 1));
}
