use super::*;
use baylee_card_testkit::card_tests::{legends_kit as lk, partials_w1b_kit as kit};
use baylee_core::generated::index;

#[test]
fn civic_guildmage_returns_a_creature_you_control_to_its_owners_library() {
    let mage_card = card_index("6e93cb9a-44c8-49fb-b6a7-bfdf7bd725fe");
    let (controller, owner) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[mage_card, mountain(), mountain(), mountain(), island()],
        &[grizzly_bears(), wild_elephant()],
        &[index::ACT_OF_TREASON],
        &[],
    );
    let mage = lk::obj(&engine, controller, mage_card);
    let bears = lk::obj(&engine, owner, grizzly_bears());
    let elephant = lk::obj(&engine, owner, wild_elephant());
    tap_all_mana_but(&mut engine, controller, Some(island()));
    lk::cast_at(
        &mut engine,
        controller,
        index::ACT_OF_TREASON,
        &[bears],
        &[],
    );
    let controller_library_size = library_size(&engine, controller);

    tap_all_mana(&mut engine, controller);
    kit::activate_object(&mut engine, controller, mage, 1);
    let offered = aim_at(&mut engine, controller, bears);
    assert!(offered.contains(&bears) && offered.contains(&mage));
    assert!(!offered.contains(&elephant));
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
    assert_eq!(library_size(&engine, controller), controller_library_size);
}
