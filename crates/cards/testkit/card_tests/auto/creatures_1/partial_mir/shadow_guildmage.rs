use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn shadow_guildmage_puts_a_stolen_creature_on_top_of_its_owners_library() {
    let mage_card = card_index("cdda63d7-e3ea-455c-b7d4-c6cfdda2703c");
    let (controller, owner) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[mage_card, mountain(), mountain(), mountain(), island()],
        &[grizzly_bears(), llanowar_elves()],
        &[index::ACT_OF_TREASON],
        &[],
    );
    let mage = lk::obj(&engine, controller, mage_card);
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

    tap_all_mana(&mut engine, controller);
    kit::activate_object(&mut engine, controller, mage, 0);
    let offered = aim_at(&mut engine, controller, bears);
    assert!(offered.contains(&bears) && offered.contains(&mage));
    assert!(!offered.contains(&elves));
    assert!(is_tapped(&engine, mage));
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
    assert_eq!(
        on_battlefield(&engine, owner, llanowar_elves()),
        Some(elves)
    );
}
