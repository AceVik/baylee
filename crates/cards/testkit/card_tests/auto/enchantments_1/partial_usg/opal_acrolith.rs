use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::subtypes;

#[test]
fn opal_acrolith_can_revert_for_free_and_animate_again() {
    let acrolith_card = card_index("d08b8dd6-3a44-4e86-8ce8-2d0a014a9aa8");
    let (controller, opponent) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[acrolith_card],
        &[forest(); 4],
        &[],
        &[grizzly_bears(); 2],
    );
    let acrolith = lk::obj(&engine, controller, acrolith_card);
    let assert_soldier = |e: &Engine<RegistryLookup>| {
        let chars = e.state().object(acrolith).unwrap().characteristics();
        assert_eq!(chars.types, TypeSet::CREATURE);
        assert!(chars.subtypes.contains(subtypes::creature::SOLDIER));
        assert_eq!(pt(e, acrolith), (2, 4));
    };

    reach_their_main_phase(&mut engine, opponent);
    cast_from_hand(&mut engine, opponent, grizzly_bears());
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_soldier(&engine);

    engine.apply(opponent, PlayerAction::PassPriority).unwrap();
    assert_eq!(lk::pool_total(&engine, controller), 0);
    let offered = kit::offered(&engine, acrolith);
    let [revert] = offered.as_slice() else {
        panic!("expected exactly one activation for the Acrolith");
    };
    kit::activate_object(&mut engine, controller, acrolith, *revert);
    kit::resolve_the_stack(&mut engine, |_, _| None);
    let chars = engine.state().object(acrolith).unwrap().characteristics();
    assert_eq!(chars.types, TypeSet::ENCHANTMENT);
    assert!(!chars.subtypes.contains(subtypes::creature::SOLDIER));

    cast_with_floating(&mut engine, opponent, grizzly_bears());
    kit::resolve_the_stack(&mut engine, |_, _| None);
    assert_soldier(&engine);
}
