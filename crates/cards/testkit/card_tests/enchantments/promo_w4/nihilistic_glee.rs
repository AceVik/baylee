//! Behavioral test for `cards/enchantments/mv_4/nihilistic_glee.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn nihilistic_glee() -> CardIndex {
    card_index("a7243fd7-e30f-4b7a-a1e8-ca16366b6c49")
}

#[test]
fn nihilistic_glee_drains_on_discard_and_draws_for_life_when_hellbent() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(0, &[nihilistic_glee(), swamp(), swamp(), swamp(), swamp()])
        .hand(0, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let glee = on_battlefield(&engine, p0, nihilistic_glee()).unwrap();
    // 1. Not hellbent (1 card in hand): Hellbent ability (1) is not offered.
    assert!(!ability_offered(&engine, glee, 1));

    // Activate ability 0 ({2}{B}, Discard a card): targets opponent only, drains 1.
    let card_in_hand = in_hand(&engine, p0, plains()).unwrap();
    tap_mana_where(&mut engine, p0, |o| !is_tapped(&engine, o.id));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: glee,
                ability_index: 0,
            },
        )
        .unwrap();
    for _ in 0..3 {
        match engine.pending().clone() {
            Pending::ChooseTargets { player_options, .. } => {
                assert_eq!(player_options, vec![p1], "AnyOpponent only");
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![p1],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCards { prompt, .. } => {
                assert_eq!(prompt, ChoicePrompt::CostDiscard);
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![card_in_hand],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p1), 19);
    assert_eq!(life_of(&engine, p0), 21);
    assert_eq!(hand_count(&engine, p0), 0, "now hellbent");

    // 2. While hellbent, activate ability 1 ({1}, Pay 2 life: Draw a card).
    assert!(ability_offered(&engine, glee, 1));
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: glee,
                ability_index: 1,
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 19, "paid 2 life");
    assert_eq!(hand_count(&engine, p0), 1, "drew 1 card");
}
