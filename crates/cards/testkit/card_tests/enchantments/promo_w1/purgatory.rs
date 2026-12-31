//! `cards/1997/src/mir/purgatory.rs`, played.

#[allow(clippy::wildcard_imports)]
use super::*;

fn purgatory() -> CardIndex {
    card_index("2fb8e100-58a1-4dc6-bc38-ad7f115e3e46")
}

#[test]
fn a_new_controller_returns_the_exiled_creature_under_their_control() {
    use baylee_core::{generated::index, preset::RULES_REVISION};
    use legends_kit::{self as lk, P0, P1};
    for revision in [8, RULES_REVISION] {
        let mut e = lk::game_at(
            revision,
            SEED,
            &[island(); 4],
            &[purgatory(), index::GRIZZLY_BEARS],
            &[index::STEAL_ENCHANTMENT, index::LIGHTNING_BOLT],
            &[],
        );
        let bear = lk::obj(&e, P1, index::GRIZZLY_BEARS);
        let enchantment = lk::obj(&e, P1, purgatory());
        lk::float(&mut e, P0, &[(ManaColor::Red, 1), (ManaColor::Blue, 2)]);
        lk::cast_at(&mut e, P0, index::LIGHTNING_BOLT, &[bear], &[]);
        assert_eq!(lk::zone_of(&e, bear), Zone::Exile);
        lk::cast_at(&mut e, P0, index::STEAL_ENCHANTMENT, &[enchantment], &[]);
        assert_eq!(lk::obj(&e, P0, purgatory()), enchantment);
        pass_until(
            &mut e,
            |e| matches!(e.pending(),Pending::YesNo{player,..} if *player==P0),
        );
        e.apply(P0, PlayerAction::YesNo(true)).unwrap();
        if e.payment_window().is_some() {
            tap_all_mana(&mut e, P0);
            if e.payment_window().is_some() {
                lk::pass_once(&mut e);
            }
        }
        if matches!(e.pending(), Pending::ChooseCards { .. }) {
            lk::choose(&mut e, &[bear]);
        }
        lk::settle(&mut e);
        assert_eq!(lk::life(&e, P0), 18);
        assert_eq!(lk::zone_of(&e, bear), Zone::Battlefield);
        assert_eq!(
            e.state().object(bear).unwrap().controller,
            if revision >= 9 { P0 } else { P1 }
        );
    }
}

fn barbed_batterfist() -> CardIndex {
    card_index("93c2b91d-7d4e-483c-a11f-4a525f881503")
}

fn reach_main_declining_purgatory(engine: &mut Engine<RegistryLookup>, seat: PlayerId) {
    for _ in 0..80 {
        if matches!(engine.state().turn.phase, Phase::FirstMain)
            && engine.state().turn.active == seat
            && matches!(engine.pending(), Pending::Priority { player, .. } if *player == seat)
        {
            return;
        }
        match engine.pending().clone() {
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(false)).unwrap();
            }
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::ChooseBlockers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareBlockers { blockers: vec![] })
                    .unwrap();
            }
            other => panic!("unexpected pending reaching main with Purgatory: {other:?}"),
        }
    }
    panic!("never reached main with Purgatory");
}

/// `Purgatory` ({2}{W}{B}, Enchantment):
/// Exiles your dying nontoken creatures, while ignoring your dying tokens
/// and your opponent's dying creatures.
#[test]
fn purgatory_exiles_your_dying_nontoken_creatures_only() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                purgatory(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                grizzly_bears(),
            ],
        )
        .battlefield(1, &[gray_ogre()])
        .hand(
            0,
            &[
                barbed_batterfist(),
                shock(),
                lightning_bolt(),
                lightning_bolt(),
            ],
        )
        .start();
    keep_mulligans(&mut engine);
    reach_main_declining_purgatory(&mut engine, p0);

    let mountains = all_on_battlefield(&engine, p0, mountain());
    tap_mana_where(&mut engine, p0, |id| {
        id == mountains[0] || id == mountains[1]
    });
    cast_with_floating(&mut engine, p0, barbed_batterfist());
    pass_until(&mut engine, stack_is_empty);
    let rebel_token = tokens_of(&engine, p0)[0];

    // Kill the Rebel token -> tokens are ignored by Purgatory.
    tap_mana_where(&mut engine, p0, |id| id == mountains[2]);
    cast_with_floating(&mut engine, p0, shock());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![rebel_token],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );

    // Kill opponent's Festering Goblin -> stays in P1's graveyard.
    let goblin = on_battlefield(&engine, p1, gray_ogre()).unwrap();
    tap_mana_where(&mut engine, p0, |id| id == mountains[3]);
    cast_with_floating(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![goblin],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p1, gray_ogre()).is_some());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );

    // Kill P0's nontoken Grizzly Bears -> exiled by Purgatory.
    reach_their_main_phase(&mut engine, p1);
    reach_main_declining_purgatory(&mut engine, p0);
    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert!(in_graveyard(&engine, p0, grizzly_bears()).is_none());
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)), &[bears]);
}

/// At the beginning of your upkeep, you may pay {4} and 2 life; declining
/// leaves the exiled card in exile, and paying returns it to the battlefield.
#[test]
fn purgatory_upkeep_pays_four_and_two_life_to_return_exiled_card() {
    let p0 = PlayerId::new(0);
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                purgatory(),
                mountain(),
                mountain(),
                mountain(),
                mountain(),
                grizzly_bears(),
            ],
        )
        .hand(0, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_declining_purgatory(&mut engine, p0);

    let bears = on_battlefield(&engine, p0, grizzly_bears()).unwrap();
    cast_from_hand(&mut engine, p0, lightning_bolt());
    engine
        .apply(
            p0,
            PlayerAction::ChooseTargets {
                objects: vec![bears],
                players: vec![],
            },
        )
        .unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)), &[bears]);

    // First upkeep: decline {4} and 2 life.
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayManaAndLife { life: 2, .. },
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(false)).unwrap();
    pass_until(&mut engine, stack_is_empty);
    assert_eq!(life_of(&engine, p0), 20);
    assert_eq!(engine.state().zones.list(ZoneLocation::Exile(p0)), &[bears]);

    // Next upkeep: accept {4} and 2 life -> Bears returns to the battlefield.
    pass_until(&mut engine, |e| {
        matches!(
            e.pending(),
            Pending::YesNo {
                player,
                prompt: YesNoPrompt::PayManaAndLife { life: 2, .. },
                ..
            } if *player == p0
        )
    });
    engine.apply(p0, PlayerAction::YesNo(true)).unwrap();
    if engine.payment_window().is_some() {
        tap_all_mana(&mut engine, p0);
        if engine.payment_window().is_some() {
            engine.apply(p0, PlayerAction::PassPriority).unwrap();
        }
    }
    if let Pending::ChooseCards { options, .. } = engine.pending().clone() {
        engine
            .apply(
                p0,
                PlayerAction::ChooseObjects {
                    objects: vec![options[0]],
                },
            )
            .unwrap();
    }
    pass_until(&mut engine, stack_is_empty);

    assert_eq!(life_of(&engine, p0), 18);
    assert!(on_battlefield(&engine, p0, grizzly_bears()).is_some());
    assert!(
        engine
            .state()
            .zones
            .list(ZoneLocation::Exile(p0))
            .is_empty()
    );
}
