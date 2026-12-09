use super::*;
use baylee_card_testkit::card_tests::legends_kit as lk;
use baylee_core::generated::index::{JACE_BELEREN, SCATHE_ZOMBIES};
use baylee_core::mana::ManaPayment;

#[test]
fn elephant_grass_taxes_only_creatures_attacking_its_controller() {
    let grass = card_index("53cc4b93-538d-4193-8bbb-5b73d3ce9d79");
    let third_player = PlayerId::new(2);
    let mut engine = Duel::table(SEED, forest(), 3)
        .battlefield(0, &[forest(), island(), island(), island()])
        .battlefield(
            1,
            &[
                forest(),
                forest(),
                grizzly_bears(),
                gray_ogre(),
                SCATHE_ZOMBIES,
            ],
        )
        .hand(0, &[grass, JACE_BELEREN])
        .house_rules(baylee_core::preset::HouseRules {
            rules_revision: baylee_core::preset::RULES_REVISION,
            ..baylee_core::preset::HouseRules::default()
        })
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, lk::P0);
    cast_from_hand(&mut engine, lk::P0, grass);
    lk::settle(&mut engine);
    cast_with_floating(&mut engine, lk::P0, JACE_BELEREN);
    lk::settle(&mut engine);
    let jace = lk::obj(&engine, lk::P0, JACE_BELEREN);
    let bears = lk::obj(&engine, lk::P1, grizzly_bears());
    let ogre = lk::obj(&engine, lk::P1, gray_ogre());
    let zombies = lk::obj(&engine, lk::P1, SCATHE_ZOMBIES);

    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::ChooseAttackers { player, .. } if *player == lk::P1),
    );
    assert!(
        engine
            .apply(
                lk::P1,
                PlayerAction::DeclareAttackers {
                    attackers: vec![(zombies, Defender::Player(lk::P0))],
                },
            )
            .is_err(),
        "black creatures cannot attack the Grass controller even with mana"
    );
    engine
        .apply(
            lk::P1,
            PlayerAction::DeclareAttackers {
                attackers: vec![
                    (bears, Defender::Player(lk::P0)),
                    (ogre, Defender::Player(third_player)),
                    (zombies, Defender::Planeswalker(jace)),
                ],
            },
        )
        .unwrap();
    assert_eq!(
        engine.payment_window(),
        Some((lk::P1, ManaPayment::Fixed(baylee_core::mana!("{2}"))))
    );
    tap_all_mana(&mut engine, lk::P1);
    engine.apply(lk::P1, PlayerAction::PassPriority).unwrap();
    assert!(engine.payment_window().is_none());
    for attacker in [bears, ogre, zombies] {
        assert!(engine.state().combat.is_attacking(attacker));
    }
}
