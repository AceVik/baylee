//! `cards/2000/src/pcy/brutal_suppression.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn brutal_suppression() -> CardIndex {
    card_index("b4971aa3-32d1-4bc7-8133-ed67763d2dc6")
}

fn defiant_falcon() -> CardIndex {
    card_index("dc206e6a-e447-48d4-a91a-7c746320e2b4")
}

fn lightbringer() -> CardIndex {
    card_index("8656d9c1-d890-4473-9da8-7ec339d7d546")
}

fn barbed_batterfist() -> CardIndex {
    card_index("93c2b91d-7d4e-483c-a11f-4a525f881503")
}

fn hermetic_study() -> CardIndex {
    card_index("792d7818-ee5c-4254-b969-7b50f475c629")
}

/// `Brutal Suppression` ({R}, Enchantment):
/// Activating your own nontoken Rebel's ability adds "Sacrifice a land", while
/// a non-Rebel's activated ability (`Orcish Artillery`) requires no land sacrifice.
#[test]
fn brutal_suppression_taxes_your_nontoken_rebel_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                brutal_suppression(),
                defiant_falcon(),
                orcish_artillery(),
                plains(),
                plains(),
                plains(),
                plains(),
                plains(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    // Non-Rebel Orcish Artillery activates with no land sacrifice cost.
    activate(&mut engine, p0, orcish_artillery(), 0);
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
    assert_eq!(all_on_battlefield(&engine, p0, plains()).len(), 5);

    // Nontoken Rebel Defiant Falcon asks to sacrifice a land.
    let p0_plains = all_on_battlefield(&engine, p0, plains());
    tap_mana_where(&mut engine, p0, |id| id != p0_plains[4]);
    activate(&mut engine, p0, defiant_falcon(), 0);
    let Pending::ChooseCards {
        options,
        min,
        max,
        prompt,
        ..
    } = engine.pending().clone()
    else {
        let pending = engine.pending();
        panic!("expected land sacrifice cost, got {pending:?}")
    };
    assert_eq!((min, max), (1, 1));
    assert_eq!(prompt, ChoicePrompt::CostSacrifice);
    assert!(options.contains(&p0_plains[4]));
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![p0_plains[4]],
            },
        )
        .unwrap();
    pass_until(&mut engine, |e| {
        matches!(e.pending(), Pending::ChooseCards { player, .. } if *player == p0)
            || stack_is_empty(e)
    });
    if matches!(engine.pending(), Pending::ChooseCards { .. }) {
        engine
            .apply(p0, PlayerAction::ChooseObjects { objects: vec![] })
            .unwrap();
        pass_until(&mut engine, stack_is_empty);
    }
    assert_eq!(all_on_battlefield(&engine, p0, plains()).len(), 4);
}

/// Opponents' nontoken Rebels are also taxed: unactivatable with 0 lands, then
/// sacrifices their land once one enters.
#[test]
fn brutal_suppression_taxes_opponents_nontoken_rebel() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(0, &[brutal_suppression(), festering_goblin()])
        .battlefield(1, &[lightbringer()])
        .hand(1, &[plains()])
        .start();
    keep_mulligans(&mut engine);
    reach_their_main_phase(&mut engine, p1);

    let lb = on_battlefield(&engine, p1, lightbringer()).unwrap();
    let Pending::Priority { legal, .. } = engine.pending() else {
        unreachable!()
    };
    assert!(!legal.abilities.contains(&(lb, 0)));

    let p1_plains = play_land(&mut engine, p1, plains());
    let goblin = on_battlefield(&engine, p0, festering_goblin()).unwrap();
    activate(&mut engine, p1, lightbringer(), 0);
    for _ in 0..4 {
        match engine.pending().clone() {
            Pending::ChooseTargets { .. } => {
                engine
                    .apply(
                        p1,
                        PlayerAction::ChooseTargets {
                            objects: vec![goblin],
                            players: vec![],
                        },
                    )
                    .unwrap();
            }
            Pending::ChooseCards { prompt, .. } => {
                assert_eq!(prompt, ChoicePrompt::CostSacrifice);
                engine
                    .apply(
                        p1,
                        PlayerAction::ChooseObjects {
                            objects: vec![p1_plains],
                        },
                    )
                    .unwrap();
            }
            _ => break,
        }
    }
    pass_until(&mut engine, stack_is_empty);
    assert!(on_battlefield(&engine, p1, plains()).is_none());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .contains(&goblin)
    );
}

/// Rebel tokens are excluded from `Brutal Suppression` ("nontoken Rebels").
#[test]
fn brutal_suppression_ignores_rebel_token_activated_abilities() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, plains())
        .battlefield(
            0,
            &[
                brutal_suppression(),
                mountain(),
                mountain(),
                island(),
                island(),
            ],
        )
        .hand(0, &[barbed_batterfist(), hermetic_study()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let mountains = all_on_battlefield(&engine, p0, mountain());
    let islands = all_on_battlefield(&engine, p0, island());
    tap_mana_where(&mut engine, p0, |id| mountains.contains(&id));
    cast_with_floating(&mut engine, p0, barbed_batterfist());
    pass_until(&mut engine, stack_is_empty);
    let rebel_token = tokens_of(&engine, p0)[0];

    tap_mana_where(&mut engine, p0, |id| islands.contains(&id));
    cast_with_floating(&mut engine, p0, hermetic_study());
    engine
        .apply(
            p0,
            PlayerAction::ChooseObjects {
                objects: vec![rebel_token],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);

    // Wait for summoning sickness to wear off on P0's next turn, then ping with Rebel token.
    next_own_main(&mut engine, p0);
    let granted_idx = priority_offer(&engine)
        .abilities
        .iter()
        .find_map(|&(src, idx)| (src == rebel_token).then_some(idx))
        .expect("rebel token has Hermetic Study's granted ping ability");
    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: rebel_token,
                ability_index: granted_idx,
            },
        )
        .unwrap();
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
    assert_eq!(life_of(&engine, p1), 19);
    assert_eq!(all_on_battlefield(&engine, p0, mountain()).len(), 2);
    assert_eq!(all_on_battlefield(&engine, p0, island()).len(), 2);
}
