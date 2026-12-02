#[allow(clippy::wildcard_imports)]
use super::*;

fn lion_s_eye_diamond() -> CardIndex {
    card_index("ee6099b0-fb1f-42f1-b862-7708c6e36d05")
}

#[test]
fn lion_s_eye_diamond_discards_hand_sacrifices_and_adds_three_colored_mana() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[lion_s_eye_diamond()])
        .hand(0, &[gray_ogre(), forest()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // PriorityOnly prevents paying for a spell in hand with LED.
    let ogre = in_hand(&engine, p0, gray_ogre()).unwrap();
    assert!(!priority_offer(&engine).castable.contains(&ogre));

    let led = on_battlefield(&engine, p0, lion_s_eye_diamond()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: led })
        .unwrap();
    assert!(matches!(engine.pending(), Pending::ChooseColor { .. }));
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Red))
        .unwrap();

    assert!(engine.state().zones.list(ZoneLocation::Hand(p0)).is_empty());
    assert!(in_graveyard(&engine, p0, lion_s_eye_diamond()).is_some());
    assert!(in_graveyard(&engine, p0, gray_ogre()).is_some());
    assert!(in_graveyard(&engine, p0, forest()).is_some());
    assert_eq!(legends_kit::pool_of(&engine, p0, ManaColor::Red), 3);
}

#[test]
fn lion_s_eye_diamond_can_activate_with_empty_hand() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[lion_s_eye_diamond()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let led = on_battlefield(&engine, p0, lion_s_eye_diamond()).unwrap();
    engine
        .apply(p0, PlayerAction::ActivateManaAbility { source: led })
        .unwrap();
    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();

    assert!(in_graveyard(&engine, p0, lion_s_eye_diamond()).is_some());
    assert_eq!(legends_kit::pool_of(&engine, p0, ManaColor::Blue), 3);
}
