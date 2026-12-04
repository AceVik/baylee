use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index;

#[test]
fn favorable_destiny_counts_the_enchanted_creatures_controllers_creatures() {
    let destiny = card_index("ee04afb0-184f-4a13-8d44-0fbe121b1eff");
    let (aura_controller, host_controller) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[
            grizzly_bears(),
            plains(),
            plains(),
            island(),
            island(),
            island(),
            island(),
        ],
        &[serra_angel(), gray_ogre()],
        &[destiny, index::CONTROL_MAGIC],
        &[],
    );
    let angel = lk::obj(&engine, host_controller, serra_angel());
    let ogre = lk::obj(&engine, host_controller, gray_ogre());

    tap_all_mana_but(&mut engine, aura_controller, Some(island()));
    lk::cast_at(&mut engine, aura_controller, destiny, &[angel], &[]);
    assert_eq!(pt(&engine, angel), (5, 6));
    assert!(keywords(&engine, angel).contains(KeywordSet::SHROUD));

    tap_all_mana(&mut engine, aura_controller);
    lk::cast_at(
        &mut engine,
        aura_controller,
        index::CONTROL_MAGIC,
        &[ogre],
        &[],
    );
    assert_eq!(
        on_battlefield(&engine, aura_controller, gray_ogre()),
        Some(ogre)
    );
    assert_eq!(
        on_battlefield(&engine, host_controller, serra_angel()),
        Some(angel)
    );
    assert!(!keywords(&engine, angel).contains(KeywordSet::SHROUD));
    assert_eq!(pt(&engine, angel), (5, 6));
}
