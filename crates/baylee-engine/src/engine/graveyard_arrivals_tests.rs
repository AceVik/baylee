use super::synthetic::{self, SyntheticLookup};
use super::*;
use crate::choice::YesNoPrompt;
use baylee_cards_dsl::prelude::*;
use baylee_core::color::{Color, ColorSet};

const ME: PlayerId = PlayerId::new(0);
const THEM: PlayerId = PlayerId::new(1);
const SEAL: u32 = 4_000_141;
const CLERK: u32 = 4_000_142;
const CREATURE: u32 = 4_000_143;
const SEED: u32 = 4_000_144;
const SWEEPER: u32 = 4_000_145;
const REPLACER: u32 = 4_000_146;
const COPIER: u32 = 4_000_147;
const EMBLEM_MAKER: u32 = 4_000_148;
const ELDER: u32 = 4_000_149;

const BLACK: ColorSet = ColorSet::of(Color::Black);
static BLACK_OPPONENT_CARD: Filter = Filter::And(&[
    Filter::HasColor(BLACK),
    Filter::OwnedBy(PlayerRel::EachOpponent),
]);
const TURN_SOURCE_FACE_DOWN: Effect = Effect::SetState {
    subject: StateSubject::Source,
    transition: StateTransition::TurnFaceDown(FaceDownSpec::DEFAULT),
    if_cant: &[],
};
static SEAL_ABILITIES: &[AbilityDef] = &[
    triggered!(
        Trigger::CardPutIntoGraveyard(&Filter::Another),
        &[Effect::ExileEventFromGraveyard]
    ),
    activated!(
        cost!(""),
        &[
            Effect::Mill {
                target: PlayerRel::You,
                amount: Amount::Fixed(1)
            },
            TURN_SOURCE_FACE_DOWN,
        ]
    ),
    activated!(
        cost!("", Sacrifice(&Filter::CREATURE), SacrificeSelf),
        &[Effect::gain_life(1)]
    ),
    activated!(
        cost!(""),
        &[Effect::SacrificeNOrElse {
            filter: &Filter::LAND,
            count: 2,
            otherwise: &[TURN_SOURCE_FACE_DOWN],
        }]
    ),
];
static CLERK_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::CardPutIntoGraveyard(&BLACK_OPPONENT_CARD),
    &[Effect::gain_life(1)]
)];
static SEED_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SelfPutIntoGraveyard,
    &[
        Effect::GraveyardToTop {
            target: TargetSpec::EventObject
        },
        Effect::ShuffleLibrary {
            who: PlayerRel::OwnerOfSource
        },
    ],
    zone = TriggerZone::Graveyard
)];
static ELDER_ABILITIES: &[AbilityDef] = &[triggered!(
    Trigger::SelfPutIntoGraveyard,
    &[Effect::ShuffleIntoLibrary {
        who: PlayerRel::OwnerOfEvent,
        hand: false,
        graveyard: true,
    }],
    zone = TriggerZone::Graveyard
)];
static SWEEPS: &[AbilityDef] = &[
    activated!(cost!(""), &[Effect::destroy_all(&Filter::CREATURE)]),
    activated!(
        cost!(""),
        &[
            Effect::Mill {
                target: PlayerRel::You,
                amount: Amount::Fixed(1)
            },
            Effect::destroy_all(&Filter::CREATURE),
        ]
    ),
];
static REPLACEMENT: &[AbilityDef] = &[AbilityDef::Replacement(
    baylee_cards_dsl::ReplacementRule::ExileInsteadOfGraveyard {
        filter: &Filter::Any,
        origin: None,
        owner: None,
        controller_lki: None,
        damaged_by: baylee_cards_dsl::DamagedByScope::Any,
        link_to_source: false,
        counter: None,
    },
)];
const COPY_TARGET: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
static COPY_ABILITIES: &[AbilityDef] = &[
    activated!(
        cost!(""),
        &[Effect::CreateTokenCopy {
            target: COPY_TARGET,
            controller: PlayerRel::You,
            amount: Amount::Fixed(1),
            mods: &[],
            tapped: false,
            attacking: false,
            haste_until_eot: false,
            cleanup: CopyCleanup::None,
        }],
        target = Some(COPY_TARGET)
    ),
    activated!(
        cost!(""),
        &[Effect::BecomeCopy {
            subject: TargetSlot::This,
            subject_filter: None,
            original: COPY_TARGET,
            original_is_second_target: false,
            until_eot: true,
            mods: &[],
        }],
        target = Some(COPY_TARGET)
    ),
];
static RETURNING_EMBLEM: &[AbilityDef] = &[triggered!(
    Trigger::CardPutIntoGraveyard(&Filter::OwnedByYou),
    &[Effect::MayDo {
        effects: &[Effect::GraveyardToHand {
            target: TargetSpec::EventObject,
        }],
    }],
    zone = TriggerZone::Command
)];
const MILL_YOU: Effect = Effect::Mill {
    target: PlayerRel::You,
    amount: Amount::Fixed(1),
};
static EMBLEM_MAKER_ABILITIES: &[AbilityDef] = &[activated!(
    cost!(""),
    &[
        MILL_YOU,
        Effect::CreateEmblem {
            abilities: RETURNING_EMBLEM,
        },
        Effect::Mill {
            target: PlayerRel::EachOpponent,
            amount: Amount::Fixed(1),
        },
        MILL_YOU,
    ]
)];

fn game(mine: &[u32], theirs: &[u32]) -> Engine<SyntheticLookup> {
    let black = Box::leak(Box::new(CardDef {
        faces: Box::leak(Box::new([FaceDef {
            color_indicator: BLACK,
            ..synthetic::creature_face("Buried Scholar", 2, 2, &[])
        }])),
        ..*synthetic::creature(CREATURE, "Buried Scholar", 2, 2, &[])
    }));
    let seal = Box::leak(Box::new(CardDef {
        abilities: SEAL_ABILITIES,
        ..*synthetic::creature(SEAL, "Ossuary Seal", 2, 2, &[])
    }));
    let legendary = |index, name, abilities| {
        Box::leak(Box::new(CardDef {
            faces: Box::leak(Box::new([FaceDef {
                supertypes: SupertypeSet::LEGENDARY,
                ..synthetic::creature_face(name, 2, 2, &[])
            }])),
            abilities,
            ..*synthetic::creature(index, name, 2, 2, &[])
        })) as &'static CardDef
    };
    let lookup = SyntheticLookup::new(vec![
        black,
        seal,
        legendary(SEED, "Roaming Seed", SEED_ABILITIES),
        legendary(ELDER, "Returning Elder", ELDER_ABILITIES),
        synthetic::land(CLERK, "Ossuary Clerk", CLERK_ABILITIES),
        synthetic::land(SWEEPER, "Floodgate", SWEEPS),
        synthetic::land(REPLACER, "Final Rest", REPLACEMENT),
        synthetic::land(COPIER, "Mirror Post", COPY_ABILITIES),
        synthetic::land(EMBLEM_MAKER, "Archive Gate", EMBLEM_MAKER_ABILITIES),
    ]);
    let mut engine = Engine::new(&synthetic::preset_both(141, mine, theirs), lookup).unwrap();
    synthetic::keep_mulligans(&mut engine);
    drive(&mut engine, |engine| {
        engine.state.turn.phase == Phase::FirstMain
            && matches!(engine.pending(), Pending::Priority { player: ME, .. })
    });
    engine
}

fn drive(engine: &mut Engine<SyntheticLookup>, done: impl Fn(&Engine<SyntheticLookup>) -> bool) {
    for _ in 0..100 {
        if done(engine) {
            return;
        }
        let pending = engine.pending().clone();
        assert!(synthetic::walk_past(engine, &pending), "{pending:?}");
    }
    panic!("expected state was not reached: {:?}", engine.pending());
}

fn resolve_stack(engine: &mut Engine<SyntheticLookup>) {
    drive(engine, |engine| {
        engine.state.zones.list(ZoneLocation::Stack).is_empty()
    });
}

fn move_card(engine: &mut Engine<SyntheticLookup>, object: ObjectId, to: ZoneLocation) {
    engine
        .state
        .move_object(object, to, ZonePosition::Top, Cause::Effect)
        .unwrap();
}

fn copy_into_legend_choice(
    engine: &mut Engine<SyntheticLookup>,
    ability: u32,
    keeper: ObjectId,
) -> ObjectId {
    let copier = synthetic::permanents(engine, COPIER)[0];
    engine
        .apply(
            ME,
            PlayerAction::ActivateAbility {
                source: copier,
                ability_index: ability,
            },
        )
        .unwrap();
    engine
        .apply(
            ME,
            PlayerAction::ChooseTargets {
                objects: vec![keeper],
                players: vec![],
            },
        )
        .unwrap();
    drive(engine, |engine| {
        matches!(engine.pending(), Pending::LegendChoice { .. })
    });
    let Pending::LegendChoice { options, .. } = engine.pending() else {
        unreachable!("both legendary permanents are present");
    };
    *options.iter().find(|&&id| id != keeper).unwrap()
}

#[test]
fn graveyard_arrivals_emblem_watches_only_future_owned_cards_and_skips_a_moved_commander() {
    for send_commander_home in [None, Some(false), Some(true)] {
        let mut engine = game(&[EMBLEM_MAKER], &[]);
        let source = synthetic::permanents(&engine, EMBLEM_MAKER)[0];
        let library = engine.state.zones.list(ZoneLocation::Library(ME));
        let [.., after, before] = library.as_slice() else {
            panic!("two cards to mill");
        };
        let (after, before) = (*after, *before);
        let opponent_card = *engine
            .state
            .zones
            .list(ZoneLocation::Library(THEM))
            .last()
            .unwrap();
        if send_commander_home.is_some() {
            engine.state.commanders[0].push(crate::state::Commander {
                object: after,
                casts: 0,
                answered: 0,
            });
        }
        assert!(!engine.state.bases.watches_graveyard_arrivals);

        engine
            .apply(
                ME,
                PlayerAction::ActivateAbility {
                    source,
                    ability_index: 0,
                },
            )
            .unwrap();
        if let Some(send_home) = send_commander_home {
            drive(&mut engine, |engine| {
                matches!(engine.pending(), Pending::YesNo {
                    player: ME,
                    prompt: YesNoPrompt::CommanderZone { card },
                    ..
                } if *card == after)
            });
            engine.apply(ME, PlayerAction::YesNo(send_home)).unwrap();
        }
        drive(&mut engine, |engine| {
            engine.state.zones.list(ZoneLocation::Stack).is_empty()
                || matches!(
                    engine.pending(),
                    Pending::YesNo {
                        prompt: YesNoPrompt::MayDo,
                        ..
                    }
                )
        });
        let emblem = engine
            .state
            .zones
            .list(ZoneLocation::Command(ME))
            .iter()
            .copied()
            .find(|&id| engine.state.object(id).unwrap().kind == ObjectKind::Emblem)
            .expect("the emblem is in its owner's command zone");
        assert_eq!(
            engine.state.journal.entries().iter().filter(|entry| {
                matches!(entry.event, GameEvent::AbilityTriggered { source, .. } if source == emblem)
            }).count(),
            1,
            "one trigger for the owner's card that arrived after creation"
        );
        if send_commander_home == Some(true) {
            assert!(engine.state.zones.list(ZoneLocation::Stack).is_empty());
            assert!(
                engine
                    .state
                    .zones
                    .contains(after, ZoneLocation::Command(ME))
            );
        } else {
            assert!(matches!(
                engine.pending(),
                Pending::YesNo {
                    player: ME,
                    prompt: YesNoPrompt::MayDo,
                    ..
                }
            ));
            engine.apply(ME, PlayerAction::YesNo(true)).unwrap();
            if send_commander_home.is_some() {
                assert!(matches!(engine.pending(), Pending::YesNo {
                    player: ME,
                    prompt: YesNoPrompt::CommanderReplace { card, to_library: false },
                    ..
                } if *card == after));
                engine.apply(ME, PlayerAction::YesNo(false)).unwrap();
            }
            resolve_stack(&mut engine);
            assert!(engine.state.zones.contains(after, ZoneLocation::Hand(ME)));
        }
        assert!(
            engine
                .state
                .zones
                .contains(before, ZoneLocation::Graveyard(ME))
        );
        assert!(
            engine
                .state
                .zones
                .contains(opponent_card, ZoneLocation::Graveyard(THEM))
        );
    }
}

#[test]
fn graveyard_arrivals_self_trigger_sees_a_token_copy_after_the_legend_choice() {
    for (ability, token_copy) in [(0, true), (1, false)] {
        let mut engine = game(&[SEED, COPIER, SEAL], &[]);
        let keeper = synthetic::permanents(&engine, SEED)[0];
        let observer = synthetic::permanents(&engine, SEAL)[0];
        let returned = copy_into_legend_choice(&mut engine, ability, keeper);
        assert_eq!(
            !engine.state.object(returned).unwrap().is_card(),
            token_copy
        );
        let since = engine.state.journal.entries().len();

        engine
            .apply(
                ME,
                PlayerAction::ChooseObjects {
                    objects: vec![keeper],
                },
            )
            .unwrap();

        if token_copy {
            assert!(
                engine.state.object(returned).is_none(),
                "the token has ceased to exist"
            );
        }
        let triggered = |wanted| {
            engine.state.journal.entries()[since..].iter().any(|entry| {
            matches!(entry.event, GameEvent::AbilityTriggered { source, .. } if source == wanted)
        })
        };
        assert_eq!(
            triggered(returned),
            token_copy,
            "only the token keeps the copied ability"
        );
        assert_eq!(
            triggered(observer),
            !token_copy,
            "the outside observer watches cards"
        );
        resolve_stack(&mut engine);

        assert_eq!(
            engine.state.journal.entries()[since..]
                .iter()
                .filter(|entry| { matches!(entry.event, GameEvent::Shuffled { player: ME, .. }) })
                .count(),
            usize::from(token_copy)
        );
        assert!(
            engine
                .state
                .zones
                .contains(keeper, ZoneLocation::Battlefield)
        );
    }
}

#[test]
fn graveyard_arrivals_shuffle_the_ceased_token_owners_graveyard() {
    let mut engine = game(&[COPIER, CREATURE], &[ELDER, CREATURE]);
    let keeper = synthetic::permanents(&engine, ELDER)[0];
    crate::resolve::gain_control(&mut engine.state, &[(keeper, ME)]);
    assert_eq!(engine.state.object(keeper).unwrap().owner, THEM);

    let markers = synthetic::permanents(&engine, CREATURE);
    let [mine, theirs] = [ME, THEM].map(|owner| {
        let card = *markers
            .iter()
            .find(|&&id| engine.state.object(id).unwrap().owner == owner)
            .unwrap();
        move_card(&mut engine, card, ZoneLocation::Graveyard(owner));
        card
    });
    let token = copy_into_legend_choice(&mut engine, 0, keeper);
    assert_eq!(engine.state.object(token).unwrap().owner, ME);
    let since = engine.state.journal.entries().len();
    engine
        .apply(
            ME,
            PlayerAction::ChooseObjects {
                objects: vec![keeper],
            },
        )
        .unwrap();
    assert!(engine.state.object_or_departed(token).is_none());
    assert_eq!(engine.state.zones.list(ZoneLocation::Stack).len(), 1);

    resolve_stack(&mut engine);

    assert!(engine.state.zones.contains(mine, ZoneLocation::Library(ME)));
    assert!(
        engine
            .state
            .zones
            .contains(theirs, ZoneLocation::Graveyard(THEM))
    );
    let shuffled: Vec<_> = engine.state.journal.entries()[since..]
        .iter()
        .filter_map(|entry| match entry.event {
            GameEvent::Shuffled { player, .. } => Some(player),
            _ => None,
        })
        .collect();
    assert_eq!(shuffled, [ME]);
}

#[test]
fn graveyard_arrivals_distinguish_simultaneous_destruction_and_a_separate_mill() {
    for (ability, expected_exiles) in [(0, 0), (1, 1)] {
        let mut engine = game(&[SEAL, SWEEPER], &[CREATURE, CREATURE]);
        let source = synthetic::permanents(&engine, SWEEPER)[0];
        let top = *engine
            .state
            .zones
            .list(ZoneLocation::Library(ME))
            .last()
            .unwrap();
        engine
            .apply(
                ME,
                PlayerAction::ActivateAbility {
                    source,
                    ability_index: ability,
                },
            )
            .unwrap();
        resolve_stack(&mut engine);
        assert_eq!(
            engine.state.zones.list(ZoneLocation::Graveyard(THEM)).len(),
            2
        );
        assert_eq!(
            engine.state.zones.list(ZoneLocation::Exile(ME)).len(),
            expected_exiles
        );
        if expected_exiles == 1 {
            assert!(engine.state.zones.contains(top, ZoneLocation::Exile(ME)));
        }
    }
}

#[test]
fn graveyard_arrivals_survive_the_observer_turning_face_down_during_resolution() {
    let mut engine = game(&[SEAL], &[]);
    let source = synthetic::permanents(&engine, SEAL)[0];
    let initial_version = engine.state.object(source).unwrap().version;
    let top = *engine
        .state
        .zones
        .list(ZoneLocation::Library(ME))
        .last()
        .unwrap();
    engine
        .apply(
            ME,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 1,
            },
        )
        .unwrap();
    resolve_stack(&mut engine);
    let observer = engine.state.object(source).unwrap();
    assert!(observer.status.contains(Status::FACE_DOWN));
    assert_eq!(observer.version, initial_version);
    assert!(engine.state.zones.contains(top, ZoneLocation::Exile(ME)));
}

#[test]
fn graveyard_arrivals_preserve_sacrifice_triggers_before_an_inline_fallback() {
    let mut engine = game(&[SEAL, SWEEPER], &[]);
    let source = synthetic::permanents(&engine, SEAL)[0];
    let land = synthetic::permanents(&engine, SWEEPER)[0];
    engine
        .apply(
            ME,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 3,
            },
        )
        .unwrap();
    resolve_stack(&mut engine);
    assert!(
        engine
            .state
            .object(source)
            .unwrap()
            .status
            .contains(Status::FACE_DOWN)
    );
    assert!(engine.state.zones.contains(land, ZoneLocation::Exile(ME)));
}

#[test]
fn graveyard_arrivals_cannot_see_other_cards_from_the_cost_that_sacrifices_the_observer() {
    let mut engine = game(&[SEAL, CREATURE, CREATURE], &[]);
    let source = synthetic::permanents(&engine, SEAL)[0];
    let victim = synthetic::permanents(&engine, CREATURE)[0];
    engine
        .apply(
            ME,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 2,
            },
        )
        .unwrap();
    assert!(matches!(
        engine.pending(),
        Pending::ChooseCards { player: ME, .. }
    ));
    engine
        .apply(
            ME,
            PlayerAction::ChooseObjects {
                objects: vec![victim],
            },
        )
        .unwrap();
    resolve_stack(&mut engine);
    assert!(
        engine
            .state
            .zones
            .contains(source, ZoneLocation::Graveyard(ME))
    );
    assert!(
        engine
            .state
            .zones
            .contains(victim, ZoneLocation::Graveyard(ME))
    );
    assert!(engine.state.zones.list(ZoneLocation::Exile(ME)).is_empty());
}

#[test]
fn graveyard_arrivals_count_each_card_and_read_face_and_owner_in_the_graveyard() {
    let mut engine = game(&[CLERK, SWEEPER, CREATURE], &[CREATURE, CREATURE]);
    let source = synthetic::permanents(&engine, SWEEPER)[0];
    let opponents = engine
        .state
        .battlefield_seen()
        .filter(|&id| engine.state.object(id).unwrap().owner == THEM)
        .collect::<Vec<_>>();
    for &id in &opponents {
        // A borrowed permanent goes to its actual owner's graveyard.
        engine.state.object_mut(id).unwrap().controller = ME;
        assert!(
            engine
                .state
                .turn_permanent_face_down(id, FaceDownSpec::DEFAULT)
        );
    }
    engine
        .apply(
            ME,
            PlayerAction::ActivateAbility {
                source,
                ability_index: 0,
            },
        )
        .unwrap();
    resolve_stack(&mut engine);
    assert_eq!(engine.state.players[0].life, 22);
    assert!(opponents.iter().all(|&id| {
        engine
            .state
            .zones
            .contains(id, ZoneLocation::Graveyard(THEM))
    }));
}

#[test]
fn graveyard_arrivals_ignore_tokens_even_when_their_destination_is_graveyard() {
    let mut engine = game(&[SEAL], &[]);
    let token_name = engine.state.names.intern("Paperless Scholar");
    let token = engine.state.create_bare(
        THEM,
        ObjectKind::Permanent,
        token_name,
        ZoneLocation::Battlefield,
    );
    let since = engine.state.journal.last_seq();
    move_card(&mut engine, token, ZoneLocation::Graveyard(THEM));
    assert!(
        engine
            .state
            .zones
            .contains(token, ZoneLocation::Graveyard(THEM))
    );
    assert!(crate::trigger::collect(&engine.state, &engine.lookup, since).is_empty());
}

#[test]
fn graveyard_arrivals_ignore_replaced_events() {
    let mut engine = game(&[SEAL, SWEEPER, REPLACER], &[CREATURE]);
    let card = synthetic::permanents(&engine, CREATURE)[0];
    let since = engine.state.journal.last_seq();
    move_card(&mut engine, card, ZoneLocation::Graveyard(THEM));
    assert!(engine.state.zones.contains(card, ZoneLocation::Exile(THEM)));
    assert!(crate::trigger::collect(&engine.state, &engine.lookup, since).is_empty());
}

#[test]
fn graveyard_arrivals_self_trigger_uses_its_owner_and_leaves_a_later_incarnation_alone() {
    let mut engine = game(&[], &[SEED]);
    let seed = synthetic::permanents(&engine, SEED)[0];
    engine.state.object_mut(seed).unwrap().controller = ME;
    let since = engine.state.journal.last_seq();
    move_card(&mut engine, seed, ZoneLocation::Graveyard(THEM));
    let first = engine.state.object(seed).unwrap().version;
    let found = crate::trigger::collect(&engine.state, &engine.lookup, since);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].controller, THEM);
    assert_eq!(found[0].event_player, Some(THEM));
    assert_eq!(
        found[0].event_object_identity.map(|(version, _)| version),
        Some(first)
    );
    engine.collect_triggers();
    assert_eq!(engine.state.zones.list(ZoneLocation::Stack).len(), 1);

    move_card(&mut engine, seed, ZoneLocation::Exile(THEM));
    move_card(&mut engine, seed, ZoneLocation::Graveyard(THEM));
    // Let only the earlier trigger resolve.
    engine.trigger_scan_seq = engine.state.journal.last_seq();
    let since = engine.state.journal.last_seq();
    resolve_stack(&mut engine);
    assert!(
        engine
            .state
            .zones
            .contains(seed, ZoneLocation::Graveyard(THEM))
    );
    assert!(
        engine.state.journal.entries()[since as usize..]
            .iter()
            .any(|entry| {
                matches!(entry.event, GameEvent::Shuffled { player, .. } if player == THEM)
            })
    );
}
