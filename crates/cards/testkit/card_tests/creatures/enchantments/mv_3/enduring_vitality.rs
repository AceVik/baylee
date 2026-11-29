//! `cards/creatures/enchantments/mv_3/enduring_vitality.rs`, played.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary and helpers
use super::*;

/// `Enduring Vitality` prints `Vigilance`, `Creatures you control have "{{T}}: Add one mana of any color."`, and an enduring return-on-death trigger.
///
/// Marked `Coverage::Partial`, it carries `KeywordSet::VIGILANCE` and its static ability grants a mana ability to `Filter::YOUR_CREATURE` via `Modifier::GrantActivated`.
/// Granted mana abilities are offered with stable indexed actions. Activating
/// one asks for a color, pays the creature's tap cost, and excludes opponents.
#[test]
fn enduring_vitality_has_vigilance_and_grants_mana_ability_to_controlled_creatures() {
    let p0 = PlayerId::new(0);
    let p1 = PlayerId::new(1);
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[enduring_vitality(), young_wolf()])
        .battlefield(1, &[young_wolf()])
        .start();
    keep_mulligans(&mut engine);
    reach_main_phase(&mut engine, p0);

    let vitality =
        on_battlefield(&engine, p0, enduring_vitality()).expect("vitality on battlefield");
    let my_wolf = on_battlefield(&engine, p0, young_wolf()).expect("my wolf on battlefield");
    let their_wolf = on_battlefield(&engine, p1, young_wolf()).expect("their wolf on battlefield");

    assert_eq!(pt(&engine, vitality), (3, 3));
    assert!(keywords(&engine, vitality).contains(KeywordSet::VIGILANCE));

    let wolf_grant = baylee_engine::effects::granted_activated(engine.state(), my_wolf)
        .next()
        .unwrap()
        .id;
    let vitality_grant = baylee_engine::effects::granted_activated(engine.state(), vitality)
        .next()
        .unwrap()
        .id;
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    assert!(
        legal.abilities.contains(&(my_wolf, wolf_grant)),
        "controlled wolf receives the stable indexed granted mana action"
    );
    assert!(
        legal.abilities.contains(&(vitality, vitality_grant)),
        "vitality also receives its own granted mana ability"
    );
    assert!(
        !legal
            .abilities
            .iter()
            .any(|(source, _)| *source == their_wolf),
        "opponent's creature does not receive granted mana ability"
    );

    engine
        .apply(
            p0,
            PlayerAction::ActivateAbility {
                source: my_wolf,
                ability_index: wolf_grant,
            },
        )
        .unwrap();

    let Pending::ChooseColor { options, .. } = engine.pending().clone() else {
        panic!("expected ChooseColor prompt, got {:?}", engine.pending());
    };
    assert_eq!(options.len(), 5, "all five colors can be chosen");

    engine
        .apply(p0, PlayerAction::ChooseColor(ManaColor::Blue))
        .unwrap();

    let pool = &engine.state().players[0].mana_pool;
    assert_eq!(
        pool.available(ManaColor::Blue),
        1,
        "one blue mana produced by granted mana ability"
    );
    assert!(is_tapped(&engine, my_wolf));
}

/// Enduring Vitality: "When Enduring Vitality dies, if it was a creature,
/// return it to the battlefield under its owner's control. It's an
/// enchantment. (It's not a creature.)"
///
/// The opponent's Lightning Bolt kills it and it comes back as an
/// enchantment only: Soul Warden's "whenever another creature enters" does
/// not see a creature arrive, and the Warden keeps the granted mana ability.
/// The opponent's Maelstrom Pulse then destroys the enchantment, which was
/// not a creature as it died, so it stays in the graveyard.
#[allow(clippy::too_many_lines)] // One printed card, played end to end: the length is the card's.
#[test]
fn enduring_vitality_returns_as_an_enchantment_and_only_once() {
    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, forest())
        .battlefield(0, &[enduring_vitality(), soul_warden()])
        .battlefield(1, &[mountain(), swamp(), forest(), forest()])
        .hand(1, &[lightning_bolt(), maelstrom_pulse()])
        .start();
    keep_mulligans(&mut engine);
    let vitality = on_battlefield(&engine, p0, enduring_vitality()).expect("Vitality is seated");
    let warden = on_battlefield(&engine, p0, soul_warden()).expect("so is the Warden");

    reach_their_main_phase(&mut engine, p1);
    let life = engine.state().players[0].life;
    let mountain_id = on_battlefield(&engine, p1, mountain()).expect("p1's Mountain");
    tap_mana_where(&mut engine, p1, |id| id == mountain_id);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![vitality],
                players: vec![],
            },
        )
        .expect("the Vitality is a creature to Bolt");
    pass_until(&mut engine, stack_is_empty);

    let back = on_battlefield(&engine, p0, enduring_vitality()).expect("it came back");
    let now = types(&engine, back);
    assert!(
        now.contains(TypeSet::ENCHANTMENT) && !now.contains(TypeSet::CREATURE),
        "an enchantment and not a creature: {now:?}"
    );
    assert_eq!(
        engine.state().players[0].life,
        life,
        "Soul Warden saw no creature enter"
    );
    assert!(walk_to_own_main(&mut engine, p0), "p0's turn comes");
    let warden_grant = baylee_engine::effects::granted_activated(engine.state(), warden)
        .next()
        .unwrap()
        .id;
    let Pending::Priority { legal, .. } = engine.pending().clone() else {
        panic!("expected priority, got {:?}", engine.pending());
    };
    assert!(
        legal.abilities.contains(&(warden, warden_grant)),
        "the enchantment still grants the Warden its mana ability"
    );
    assert!(
        !legal.abilities.iter().any(|(source, _)| *source == back),
        "and no longer itself, which is no creature"
    );

    reach_their_main_phase(&mut engine, p1);
    tap_all_mana(&mut engine, p1);
    cast_with_floating(&mut engine, p1, maelstrom_pulse());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![back],
                players: vec![],
            },
        )
        .expect("a nonland permanent");
    pass_until(&mut engine, stack_is_empty);
    assert!(
        on_battlefield(&engine, p0, enduring_vitality()).is_none(),
        "it died as an enchantment, so it does not return"
    );
    assert!(in_graveyard(&engine, p0, enduring_vitality()).is_some());
}

/// C48: Enduring Vitality returned as a noncreature enchantment, then
/// sacrificed and immediately reanimated within the SAME resolution
/// (Scavenger's Talent Level 3).
///
/// Under CR 603.10a / CR 603.4, leaves-the-battlefield triggers must look back
/// to the permanent's pre-departure characteristics even after the second
/// zone change (`Graveyard -> Battlefield`) clears per-ObjectId LTB scratch
/// fields. Neither Enduring Vitality's own dies trigger, nor Blood Artist's
/// creature-dies trigger, nor Scavenger's Talent Level 1's "whenever one or
/// more creatures you control die" trigger may fire.
#[allow(clippy::too_many_lines)]
#[test]
fn noncreature_enduring_vitality_sacrificed_and_reanimated_same_resolution_does_not_trigger_dies() {
    use baylee_core::generated::index;
    use baylee_engine::event::GameEvent;

    let (p0, p1) = (PlayerId::new(0), PlayerId::new(1));
    let mut engine = Duel::new(SEED, swamp())
        .battlefield(
            0,
            &[
                enduring_vitality(),
                index::SCAVENGER_S_TALENT,
                blood_artist(),
                sol_ring(),
                sol_ring(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
                swamp(),
            ],
        )
        .battlefield(1, &[mountain()])
        .hand(1, &[lightning_bolt()])
        .start();
    keep_mulligans(&mut engine);

    let vitality = on_battlefield(&engine, p0, enduring_vitality()).expect("Vitality on BF");
    let talent =
        on_battlefield(&engine, p0, index::SCAVENGER_S_TALENT).expect("Scavenger's Talent on BF");
    let artist = on_battlefield(&engine, p0, blood_artist()).expect("Blood Artist on BF");

    // Turn 2 (p1's turn): p1 Bolts Enduring Vitality so it dies as a creature
    // and returns as a noncreature enchantment.
    reach_their_main_phase(&mut engine, p1);
    let mountain_id = on_battlefield(&engine, p1, mountain()).expect("p1's Mountain");
    tap_mana_where(&mut engine, p1, |id| id == mountain_id);
    cast_with_floating(&mut engine, p1, lightning_bolt());
    engine
        .apply(
            p1,
            PlayerAction::ChooseTargets {
                objects: vec![vitality],
                players: vec![],
            },
        )
        .expect("Bolt targets Enduring Vitality");
    // Pass through Blood Artist's trigger (choosing p1) and Enduring Vitality's return.
    loop {
        if stack_is_empty(&engine) && matches!(engine.pending(), Pending::Priority { .. }) {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseTargets { player, .. } => {
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![p1],
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected pending during initial Bolt resolution: {other:?}"),
        }
    }

    let vitality =
        on_battlefield(&engine, p0, enduring_vitality()).expect("Vitality returned to BF");
    assert!(
        types(&engine, vitality).contains(TypeSet::ENCHANTMENT)
            && !types(&engine, vitality).contains(TypeSet::CREATURE),
        "Vitality is now a noncreature enchantment: {:?}",
        types(&engine, vitality)
    );

    // Walk to p0's own main phase so Scavenger's Talent Level 1 once_per_turn is fresh.
    assert!(walk_to_own_main(&mut engine, p0), "p0's turn arrives");

    // Level Scavenger's Talent to Level 2 ({1}{B}) and Level 3 ({2}{B}).
    let swamps: Vec<ObjectId> = lands_of(&engine, p0);
    tap_mana_where(&mut engine, p0, |id| swamps[..2].contains(&id));
    activate(&mut engine, p0, index::SCAVENGER_S_TALENT, 0);
    pass_until(&mut engine, stack_is_empty);

    tap_mana_where(&mut engine, p0, |id| swamps[2..5].contains(&id));
    activate(&mut engine, p0, index::SCAVENGER_S_TALENT, 2);
    pass_until(&mut engine, stack_is_empty);

    let food_count = |e: &Engine<RegistryLookup>| {
        e.state()
            .battlefield_seen()
            .filter(|&id| {
                e.state().object(id).is_some_and(|o| {
                    o.controller == p0
                        && o.characteristics()
                            .subtypes
                            .contains(baylee_core::generated::subtypes::artifact::FOOD)
                })
            })
            .count()
    };
    let foods_before = food_count(&engine);
    let p0_life_before = engine.state().players[0].life;
    let p1_life_before = engine.state().players[1].life;
    let journal_before = engine.state().journal.len();

    let rings: Vec<ObjectId> = engine
        .state()
        .battlefield_seen()
        .filter(|&id| {
            engine.state().object(id).is_some_and(|o| {
                o.controller == p0 && o.card.is_some_and(|c| c.index == sol_ring())
            })
        })
        .collect();
    assert_eq!(rings.len(), 2, "two Sol Rings ready to sacrifice");

    // Advance to p0's End Step and resolve Scavenger's Talent Level 3:
    // sacrifice the two Sol Rings + noncreature Enduring Vitality, then
    // immediately reanimate Enduring Vitality from graveyard with a finality counter.
    let mut chose_sac = false;
    let mut chose_reanimate = false;
    let mut mill_targets = 0usize;
    for _ in 0..80 {
        if chose_reanimate
            && stack_is_empty(&engine)
            && matches!(engine.pending(), Pending::Priority { .. })
        {
            break;
        }
        match engine.pending().clone() {
            Pending::Priority { player, .. } => {
                engine.apply(player, PlayerAction::PassPriority).unwrap();
            }
            Pending::ChooseAttackers { player, .. } => {
                engine
                    .apply(player, PlayerAction::DeclareAttackers { attackers: vec![] })
                    .unwrap();
            }
            Pending::YesNo { player, .. } => {
                engine.apply(player, PlayerAction::YesNo(true)).unwrap();
            }
            Pending::ChooseCards {
                player,
                options,
                min,
                max,
                ..
            } => {
                if chose_sac {
                    assert!(!chose_reanimate, "reanimation choice should happen once");
                    assert!(
                        options.contains(&vitality),
                        "Enduring Vitality is a creature card in the graveyard: {options:?}"
                    );
                    chose_reanimate = true;
                    engine
                        .apply(
                            player,
                            PlayerAction::ChooseObjects {
                                objects: vec![vitality],
                            },
                        )
                        .unwrap();
                } else {
                    assert_eq!((min, max), (3, 3), "choose 3 other nonland permanents");
                    assert!(
                        options.contains(&vitality)
                            && options.contains(&rings[0])
                            && options.contains(&rings[1]),
                        "noncreature Vitality and both Sol Rings are offered for sacrifice"
                    );
                    chose_sac = true;
                    engine
                        .apply(
                            player,
                            PlayerAction::ChooseObjects {
                                objects: vec![rings[0], rings[1], vitality],
                            },
                        )
                        .unwrap();
                }
            }
            Pending::ChooseTargets { player, .. } => {
                // Scavenger's Talent Level 2 sacrifice mill triggers (3 sacrifices).
                mill_targets += 1;
                engine
                    .apply(
                        player,
                        PlayerAction::ChooseTargets {
                            objects: vec![],
                            players: vec![p1],
                        },
                    )
                    .unwrap();
            }
            other => panic!("unexpected pending during Scavenger's Talent Level 3: {other:?}"),
        }
    }
    assert!(chose_sac && chose_reanimate, "both choices completed");
    assert_eq!(
        mill_targets, 3,
        "Scavenger's Talent Level 2 triggered once for each of the 3 sacrificed permanents"
    );

    // Enduring Vitality is back on the battlefield as a creature with a finality counter.
    let reanimated =
        on_battlefield(&engine, p0, enduring_vitality()).expect("Vitality was reanimated");
    assert!(
        types(&engine, reanimated).contains(TypeSet::CREATURE),
        "reanimated Enduring Vitality is a creature again"
    );
    assert_eq!(
        engine
            .state()
            .object(reanimated)
            .unwrap()
            .counters
            .get(CounterKind::Finality),
        1,
        "reanimated Enduring Vitality has a finality counter"
    );

    // Neither Enduring Vitality's dies trigger nor Blood Artist nor Scavenger's
    // Talent Level 1 may have triggered from sacrificing noncreature Enduring Vitality.
    let triggered_sources: Vec<ObjectId> = engine.state().journal.entries()[journal_before..]
        .iter()
        .filter_map(|e| match e.event {
            GameEvent::AbilityTriggered { source, .. } => Some(source),
            _ => None,
        })
        .collect();
    assert!(
        !triggered_sources.contains(&vitality),
        "noncreature Enduring Vitality must NOT trigger its own dies ability (CR 603.4, 603.10a): {triggered_sources:?}"
    );
    assert!(
        !triggered_sources.contains(&artist),
        "Blood Artist must NOT trigger when a noncreature permanent dies: {triggered_sources:?}"
    );
    assert_eq!(
        food_count(&engine),
        foods_before,
        "Scavenger's Talent Level 1 must NOT create a Food when a noncreature permanent dies (talent={talent:?})"
    );
    assert_eq!(engine.state().players[0].life, p0_life_before);
    assert_eq!(engine.state().players[1].life, p1_life_before);
}
