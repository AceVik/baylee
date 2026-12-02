//! Behavioral test for `cards/enchantments/mv_4/cryptwailing.rs`.

#[allow(clippy::wildcard_imports)]
use super::*;

fn cryptwailing() -> CardIndex {
    card_index("01d4c859-8b15-4567-a2c4-70a30c709999")
}

fn finish_exile_cost_and_target(
    engine: &mut Engine<RegistryLookup>,
    p0: PlayerId,
    p1: PlayerId,
    noncreature_gy: ObjectId,
) {
    for _ in 0..4 {
        match engine.pending().clone() {
            Pending::ChoosePlayer { .. } => {
                engine.apply(p0, PlayerAction::ChoosePlayer(p1)).unwrap();
            }
            Pending::ChooseTargets { .. } => {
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
            Pending::ChooseCards {
                options, prompt, ..
            } => {
                assert_eq!(prompt, ChoicePrompt::CostExile);
                assert!(
                    !options.contains(&noncreature_gy),
                    "only creature cards offered"
                );
                engine
                    .apply(
                        p0,
                        PlayerAction::ChooseObjects {
                            objects: vec![options[0]],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
}

#[test]
fn cryptwailing_exiles_two_graveyard_creatures_at_sorcery_speed_to_make_target_discard() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                cryptwailing(),
                swamp(),
                swamp(),
                mountain(),
                grizzly_bears(),
                llanowar_elves(),
                gray_ogre(),
                serra_angel(),
            ],
        )
        .hand(0, &[shock()])
        .hand(1, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mtn = on_battlefield(&engine, p0, mountain()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == mtn);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![p1],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    let elves = on_battlefield(&engine, p0, llanowar_elves()).unwrap();
    let ogre = on_battlefield(&engine, p0, gray_ogre()).unwrap();
    let angel = on_battlefield(&engine, p0, serra_angel()).unwrap();
    let noncreature_gy = in_graveyard(&engine, p0, shock()).unwrap();
    bury(&mut engine, &[bears, elves, ogre, angel]);

    let cw = on_battlefield(&engine, p0, cryptwailing()).unwrap();
    tap_all_mana(&mut engine, p0);
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: cw,
                ability_index: 0,
            },
        )
        .unwrap();
    finish_exile_cost_and_target(&mut engine, p0, p1, noncreature_gy);

    pass_until(&mut engine, |e| {
        stack_is_empty(e)
            || matches!(
                e.pending(),
                Pending::DiscardChoice { .. } | Pending::ChooseCards { .. }
            )
    });
    if matches!(
        engine.pending(),
        Pending::DiscardChoice { .. } | Pending::ChooseCards { .. }
    ) {
        let p1_card = in_hand(&engine, p1, plains()).unwrap();
        engine
            .apply(
                p1,
                PlayerAction::ChooseObjects {
                    objects: vec![p1_card],
                },
            )
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(hand_count(&engine, p1), 0, "target player discarded 1 card");

    next_turn_main(&mut engine, p1);
    pass_until(
        &mut engine,
        |e| matches!(e.pending(), Pending::Priority { player, .. } if *player == p0),
    );
    assert!(
        !ability_offered(&engine, cw, 0),
        "Cryptwailing is sorcery speed only"
    );
}
