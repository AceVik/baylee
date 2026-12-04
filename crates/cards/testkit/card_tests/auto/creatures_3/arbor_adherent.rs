use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{GRIZZLY_BEARS, TOWER_DEFENSE, WALL_OF_STONE};

#[test]
fn arbor_adherent_makes_one_color_from_the_greatest_toughness_of_other_own_creatures() {
    let adherent = card_index("9640225a-8f31-495f-b9de-53ed348ff24b");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(
        SEED,
        &[adherent, GRIZZLY_BEARS],
        &[WALL_OF_STONE],
        &[TOWER_DEFENSE],
        &[],
    );
    let druid = lk::obj(&engine, p0, adherent);
    let bears = lk::obj(&engine, p0, GRIZZLY_BEARS);
    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 1)],
    );
    cast_with_floating(&mut engine, p0, TOWER_DEFENSE);
    lk::settle(&mut engine);
    assert_eq!(pt(&engine, bears), (2, 7));
    assert_eq!(pt(&engine, druid), (2, 9));
    assert_eq!(pt(&engine, lk::obj(&engine, p1, WALL_OF_STONE)), (0, 8));

    activate(&mut engine, p0, adherent, 1);
    let Pending::ChooseColor { player, options } = engine.pending() else {
        panic!("one color is chosen for the whole amount");
    };
    assert_eq!(*player, p0);
    assert_eq!(options.len(), 5);
    assert!(!options.contains(&ManaColor::Colorless));
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();
    assert!(at_rest(&engine, p0));
    assert!(lk::tapped(&engine, druid));
    assert_eq!(lk::pool_of(&engine, p0, ManaColor::Blue), 7);
    assert_eq!(lk::pool_total(&engine, p0), 7);
}

#[test]
fn arbor_adherent_has_a_one_mana_ability_even_when_there_are_no_other_creatures() {
    let adherent = card_index("9640225a-8f31-495f-b9de-53ed348ff24b");
    let p0 = lk::P0;
    for (ability, expected) in [(0, 1), (1, 0)] {
        let mut engine = lk::game(SEED, &[adherent], &[WALL_OF_STONE], &[], &[]);
        let source = lk::obj(&engine, p0, adherent);
        activate(&mut engine, p0, adherent, ability);
        if matches!(engine.pending(), Pending::ChooseColor { .. }) {
            engine
                .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
                .unwrap();
        }
        assert!(at_rest(&engine, p0));
        assert!(lk::tapped(&engine, source));
        assert_eq!(lk::pool_of(&engine, p0, ManaColor::Red), expected);
        assert_eq!(lk::pool_total(&engine, p0), u64::from(expected));
    }
}

#[test]
fn arbor_adherents_mana_abilities_wait_for_a_turn_of_control() {
    let adherent = card_index("9640225a-8f31-495f-b9de-53ed348ff24b");
    let (p0, p1) = (lk::P0, lk::P1);
    let mut engine = lk::game(SEED, &[GRIZZLY_BEARS], &[], &[adherent], &[]);
    lk::float(
        &mut engine,
        p0,
        &[(ManaColor::Green, 1), (ManaColor::Colorless, 3)],
    );
    cast_with_floating(&mut engine, p0, adherent);
    lk::settle(&mut engine);
    let source = lk::obj(&engine, p0, adherent);
    assert!(!ability_offered(&engine, source, 0));
    assert!(!ability_offered(&engine, source, 1));

    reach_their_main_phase(&mut engine, p1);
    reach_their_main_phase(&mut engine, p0);
    assert!(ability_offered(&engine, source, 0));
    assert!(ability_offered(&engine, source, 1));
}
