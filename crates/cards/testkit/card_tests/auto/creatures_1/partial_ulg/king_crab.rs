use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn king_crab_puts_a_green_creature_on_top_of_its_owners_library() {
    let crab_card = card_index("24982bfe-5276-44a8-99a5-43b497ebf51f");
    let (controller, owner) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[
            crab_card,
            island(),
            island(),
            mountain(),
            mountain(),
            mountain(),
        ],
        &[grizzly_bears(), llanowar_elves(), gray_ogre(), forest()],
        &[index::ACT_OF_TREASON],
        &[],
    );
    let crab = lk::obj(&engine, controller, crab_card);
    let bears = lk::obj(&engine, owner, grizzly_bears());
    let elves = lk::obj(&engine, owner, llanowar_elves());
    tap_all_mana_but(&mut engine, controller, Some(island()));
    lk::cast_at(
        &mut engine,
        controller,
        index::ACT_OF_TREASON,
        &[bears],
        &[],
    );
    let stolen = engine.state().object(bears).unwrap();
    assert_eq!((stolen.controller, stolen.owner), (controller, owner));

    let controller_library_size = library_size(&engine, controller);
    tap_all_mana(&mut engine, controller);
    kit::activate_object(&mut engine, controller, crab, 0);
    let Pending::ChooseTargets {
        options,
        min: 1,
        max: 1,
        ..
    } = engine.pending()
    else {
        panic!("expected exactly one target creature");
    };
    assert_eq!(options.len(), 2);
    assert!(options.contains(&bears) && options.contains(&elves));
    aim_at(&mut engine, controller, bears);
    assert!(is_tapped(&engine, crab));
    assert_eq!(lk::pool_total(&engine, controller), 0);
    kit::resolve_the_stack(&mut engine, |_, _| None);

    assert_eq!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Library(owner))
            .last(),
        Some(&bears)
    );
    assert_eq!(library_size(&engine, controller), controller_library_size);
    assert_eq!(
        on_battlefield(&engine, owner, llanowar_elves()),
        Some(elves)
    );
}
