use super::*;

#[test]
fn a_turn_trade_is_declined_without_declining_free_optional_effects() {
    let mut vault = carded(
        permanent(obj(7), PlayerId::new(0), 0),
        "Time Vault",
        TypeSet::ARTIFACT,
    );
    vault.status = ObjectStatus::TAPPED;
    let v = view(0, &[20, 20], vec![vault]);
    for profile in [AIProfile::STEADY, AIProfile::SHARP, AIProfile::EXPERT] {
        let agent = HeuristicAgent::new(profile);
        let offer = |prompt| Pending::YesNo {
            player: v.seat,
            prompt,
            source: None,
        };
        assert_eq!(
            agent.act(&v, &offer(YesNoPrompt::SkipTurn { source: obj(7) })),
            PlayerAction::YesNo(false)
        );
        assert_eq!(
            agent.act(&v, &offer(YesNoPrompt::MayDo)),
            PlayerAction::YesNo(true)
        );
    }
}

#[test]
fn gloom_taxed_mana_is_not_counted_as_free_production() {
    let mut land = carded(
        permanent(obj(10), PlayerId::new(0), 0),
        "Plains",
        TypeSet::LAND,
    );
    land.subtypes
        .insert(baylee_core::generated::subtypes::land::PLAINS);
    let mut v = view(0, &[20, 20], vec![land]);
    v.seats[0].mana_pool.colorless = 3;
    let legal = baylee_engine::choice::LegalActions {
        mana_abilities: vec![obj(10)],
        activation_increases: vec![(obj(10), 3)],
        ..Default::default()
    };
    assert!(mana_sources(&v, &legal).is_empty());
}

#[test]
fn gloom_mana_planning_continues_past_the_printed_cost() {
    let mut lands = Vec::new();
    for id in 10..13 {
        let mut land = carded(
            permanent(obj(id), PlayerId::new(0), 0),
            "Plains",
            TypeSet::LAND,
        );
        land.subtypes
            .insert(baylee_core::generated::subtypes::land::PLAINS);
        lands.push(land);
    }
    let mut v = view(0, &[20, 20], lands);
    v.phase = baylee_view::Phase::FirstMain;
    v.hand = vec![hand_card(1, "Savannah Lions")];
    v.seats[0].mana_pool.white = 1;
    let pending = Pending::Priority {
        player: v.seat,
        legal: Box::new(baylee_engine::choice::LegalActions {
            can_pass: true,
            mana_abilities: (10..13).map(obj).collect(),
            spell_increases: vec![(obj(1), baylee_engine::choice::CastModeKind::Normal, 3)],
            payable: vec![obj(1)],
            ..Default::default()
        }),
    };
    assert!(matches!(
        agent().act(&v, &pending),
        PlayerAction::ActivateManaAbility { .. }
    ));
}

#[test]
fn removal_waits_when_only_our_permanent_matches_its_colour_restriction() {
    let mut friendly = permanent(obj(2), PlayerId::new(0), 2);
    friendly.colors = ColorSet::of(baylee_core::color::Color::White);
    let enemy = permanent(obj(3), PlayerId::new(1), 5);
    let mut v = view(0, &[20, 20], vec![friendly, enemy]);
    // In a main phase, where an instant's removal is cast at every level
    // (`timing`): this is about its target, not its moment.
    v.phase = baylee_view::Phase::FirstMain;
    v.step = baylee_view::Step::Main;
    v.hand = vec![hand_card(1, "Vanishing Verse")];
    let pending = Pending::Priority {
        player: v.seat,
        legal: Box::new(baylee_engine::choice::LegalActions {
            castable: vec![obj(1)],
            ..Default::default()
        }),
    };
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    assert_eq!(agent.act(&v, &pending), PlayerAction::PassPriority);
    v.battlefield[1].colors = ColorSet::of(baylee_core::color::Color::Blue);
    assert_eq!(
        agent.act(&v, &pending),
        PlayerAction::CastSpell { card: obj(1) }
    );
}

#[test]
fn pulse_does_not_kill_its_own_bird_when_the_enemy_board_has_hexproof() {
    let mut friendly = permanent(obj(2), PlayerId::new(0), 1);
    friendly.name = "Birds of Paradise".into();
    let mut enemy = permanent(obj(3), PlayerId::new(1), 5);
    enemy.name = "Padeem, Consul of Innovation".into();
    enemy.keywords = baylee_cards_dsl::KeywordSet::HEXPROOF.bits();
    let mut v = view(0, &[40, 40], vec![friendly, enemy]);
    v.hand = vec![hand_card(1, "Maelstrom Pulse")];
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    assert!(agent.spell_score(&v, v.hand[0].card) < 0);
    v.battlefield[1].keywords = 0;
    v.battlefield[1].name = "Opponent's creature".into();
    assert!(agent.spell_score(&v, v.hand[0].card) > 0);
}

#[test]
fn deluge_waits_for_a_profitable_exchange_before_spending_the_card() {
    let mut v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(2), PlayerId::new(0), 5),
            permanent(obj(3), PlayerId::new(1), 6),
        ],
    );
    v.hand = vec![hand_card(1, "Toxic Deluge")];
    // A sorcery is offered in its caster's main phase alone; offered in
    // combat it would read as one a grant lets in (`GRANTED_FLASH`).
    v.phase = baylee_view::Phase::FirstMain;
    v.step = baylee_view::Step::Main;
    let pending = Pending::Priority {
        player: v.seat,
        legal: Box::new(baylee_engine::choice::LegalActions {
            castable: vec![obj(1)],
            ..Default::default()
        }),
    };
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    assert_eq!(agent.act(&v, &pending), PlayerAction::PassPriority);
    v.battlefield[1].toughness = Some(4);
    assert_eq!(
        agent.act(&v, &pending),
        PlayerAction::CastSpell { card: obj(1) }
    );
    let pending = Pending::ChooseNumber {
        player: v.seat,
        min: 0,
        max: 20,
        reason: baylee_engine::choice::NumberPrompt::X,
    };
    assert_eq!(
        agent.act_with_context(
            &v,
            &pending,
            &baylee_engine::engine::DecisionContext {
                life_x: true,
                ..Default::default()
            }
        ),
        PlayerAction::ChooseNumber(4)
    );
}

#[test]
fn pulse_counts_our_same_named_permanents_before_casting_and_targeting() {
    let mut v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(2), PlayerId::new(0), 5),
            permanent(obj(3), PlayerId::new(0), 5),
            permanent(obj(4), PlayerId::new(1), 5),
        ],
    );
    v.hand = vec![hand_card(1, "Maelstrom Pulse")];
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    assert!(agent.spell_score(&v, v.hand[0].card) < 0);
    let mut other = permanent(obj(5), PlayerId::new(1), 3);
    other.name = "Other creature".into();
    v.battlefield.push(other);
    assert!(agent.spell_score(&v, v.hand[0].card) > 0);
    let def = baylee_cards::by_index(v.hand[0].card.index).unwrap();
    let effects = def
        .abilities
        .iter()
        .find_map(|a| match a {
            baylee_cards_dsl::AbilityDef::Spell { effects, .. } => Some(*effects),
            _ => None,
        })
        .unwrap();
    let pending = Pending::ChooseTargets {
        player: v.seat,
        options: v.battlefield.iter().map(|o| o.id).collect(),
        player_options: vec![],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    assert_eq!(
        agent.act_with_context(
            &v,
            &pending,
            &baylee_engine::engine::DecisionContext {
                source: Some(obj(1)),
                effects,
                ..Default::default()
            }
        ),
        PlayerAction::ChooseTargets {
            objects: vec![obj(5)],
            players: vec![]
        }
    );
}

#[test]
fn third_iteration_subtype_follows_the_cards_being_played() {
    use baylee_core::generated::subtypes::creature::{ALLY, BIRD};
    let mut v = view(0, &[20, 20], vec![]);
    v.hand = vec![hand_card(1, "Baleful Strix")];
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(
            &v,
            &Pending::ChooseSubtype {
                player: v.seat,
                options: vec![ALLY, BIRD]
            }
        ),
        PlayerAction::ChooseSubtype(BIRD)
    );
}

/// Pithing Needle names what it stops: the opponent's Karn, whose loyalty
/// abilities are locked by it, and not the Llanowar Elves beside him,
/// whose only activated ability is a mana ability the Needle spares; nor
/// the agent's own Jace, which has the most to lose.
#[test]
fn a_needle_names_the_opponents_permanent_it_would_stop() {
    let mut v = view(0, &[20, 20], vec![]);
    let karn = baylee_cards::decks::by_name("Karn, the Great Creator").unwrap();
    v.battlefield = vec![
        carded(
            permanent(obj(1), PlayerId::new(0), 0),
            "Jace, the Mind Sculptor",
            TypeSet::PLANESWALKER,
        ),
        carded(
            permanent(obj(2), PlayerId::new(1), 0),
            "Karn, the Great Creator",
            TypeSet::PLANESWALKER,
        ),
        carded(
            permanent(obj(3), PlayerId::new(1), 0),
            "Llanowar Elves",
            TypeSet::CREATURE,
        ),
    ];
    let pending = Pending::ChooseCardName {
        player: v.seat,
        types: baylee_core::types::TypeSet::EMPTY,
        excluded_types: baylee_core::types::TypeSet::EMPTY,
        excluded_supertypes: baylee_core::types::SupertypeSet::EMPTY,
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(&v, &pending),
        PlayerAction::ChooseCardName {
            card: karn,
            face: 0
        }
    );
    // With only the Elves across the table, nothing of theirs is
    // stopped, and the name is one of the pool's that is not the
    // agent's own Jace.
    v.battlefield.remove(1);
    let PlayerAction::ChooseCardName { card, .. } =
        HeuristicAgent::new(AIProfile::EXPERT).act(&v, &pending)
    else {
        panic!("a card name is answered with one");
    };
    assert!(baylee_cards::by_index(card).is_some(), "a card of the pool");
    assert_ne!(
        Some(card),
        baylee_cards::decks::by_name("Jace, the Mind Sculptor"),
        "and not the agent's own"
    );
    assert_ne!(
        Some(card),
        baylee_cards::decks::by_name("Llanowar Elves"),
        "nor the Elves, whose mana ability the Needle would spare"
    );
}

/// A restricted naming question must be answered within its own bounds,
/// rather than by the unrestricted Pithing Needle heuristic.
#[test]
fn a_nonland_name_choice_never_names_a_land() {
    let v = view(0, &[20, 20], vec![]);
    let PlayerAction::ChooseCardName { card, face } = HeuristicAgent::new(AIProfile::EXPERT).act(
        &v,
        &Pending::ChooseCardName {
            player: v.seat,
            types: TypeSet::EMPTY,
            excluded_types: TypeSet::LAND,
            excluded_supertypes: baylee_core::types::SupertypeSet::EMPTY,
        },
    ) else {
        panic!("a nonland name choice is answered with a card name");
    };
    let printed = baylee_cards::by_index(card)
        .and_then(|def| def.faces.get(usize::from(face)))
        .expect("the agent names a printed face of a pool card");
    assert!(
        !printed.types.intersects(TypeSet::LAND),
        "{} is not a land card name",
        printed.name
    );
}

#[test]
fn a_nonbasic_name_choice_never_names_a_basic_card() {
    let v = view(0, &[20, 20], vec![]);
    let PlayerAction::ChooseCardName { card, face } = HeuristicAgent::new(AIProfile::EXPERT).act(
        &v,
        &Pending::ChooseCardName {
            player: v.seat,
            types: TypeSet::EMPTY,
            excluded_types: TypeSet::EMPTY,
            excluded_supertypes: baylee_core::types::SupertypeSet::BASIC,
        },
    ) else {
        panic!("a nonbasic name choice is answered with a card name");
    };
    let printed = baylee_cards::by_index(card)
        .and_then(|def| def.faces.get(usize::from(face)))
        .expect("the agent names a printed face of a pool card");
    assert!(
        !printed
            .supertypes
            .intersects(baylee_core::types::SupertypeSet::BASIC),
        "{} is not a basic card name",
        printed.name
    );
}

#[test]
fn third_iteration_jace_bounces_a_threat_instead_of_blindly_ticking_up() {
    let jace = carded(
        permanent(obj(1), PlayerId::new(0), 0),
        "Jace, the Mind Sculptor",
        TypeSet::PLANESWALKER,
    );
    let v = view(
        0,
        &[5, 20],
        vec![jace, permanent(obj(2), PlayerId::new(1), 6)],
    );
    let legal = baylee_engine::choice::LegalActions {
        abilities: vec![(obj(1), 0), (obj(1), 1), (obj(1), 2)],
        ..Default::default()
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(
            &v,
            &Pending::Priority {
                player: v.seat,
                legal: Box::new(legal)
            }
        ),
        PlayerAction::ActivateAbility {
            source: obj(1),
            ability_index: 2
        }
    );
}

/// A price the player may decline is a price this agent pays.
///
/// "… unless you return a land you control to its owner's hand" asks
/// with `min: 0`, because naming nothing *is* the refusal — so an agent
/// answering it at `min` would sacrifice every Karoo land it played,
/// and silently, since declining is a legal answer and nothing logs it.
///
/// For `ChoicePrompt::CostReturn` and `CostTap` that is **not because
/// the prompt is handled**: they reach no arm of `policy::select_cards`
/// and fall out of its `_`, and the answer comes from the fallback's
/// `_ if max <= 2 => max`. That is a correct outcome resting on an
/// unrelated shortcut, which is exactly the kind of thing that is right
/// until somebody tidies it. Adding the two prompts to the policy was
/// tried and reverted: with every option a land of the same rank, the
/// ordering it would impose is the one already there, and a change no
/// test can see fall is not a change.
///
/// `CostSacrifice`, `CostDiscard` and `CostExile` *are* handled, by the
/// policy's own cost arm at `max(min, 1)` — and until that arm said
/// `max(min, 1)` it said `min`, and an expert seat declined every
/// "unless you sacrifice" price it was shown.
/// `a_price_that_may_be_declined_is_paid_with_the_least_valuable_card`
/// is that arm's test.
///
/// Both directions are checked, because "pay it" alone would pass on an
/// agent that pays every cost question at `max`: an activation cost
/// asks with `min: 1` and must still take one permanent, not two.
#[test]
fn a_price_that_may_be_declined_is_paid_and_an_activation_cost_is_not_overpaid() {
    use baylee_engine::choice::ChoicePrompt;
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), PlayerId::new(0), 0),
            permanent(obj(2), PlayerId::new(0), 0),
        ],
    );
    for prompt in [ChoicePrompt::CostReturn, ChoicePrompt::CostTap] {
        let action = HeuristicAgent::new(AIProfile::EXPERT).act(
            &v,
            &Pending::ChooseCards {
                player: v.seat,
                options: vec![obj(1), obj(2)],
                min: 0,
                max: 1,
                prompt,
                total: None,
            },
        );
        let PlayerAction::ChooseObjects { objects } = action else {
            panic!("expected a card choice for {prompt:?}, got {action:?}")
        };
        assert_eq!(
            objects.len(),
            1,
            "{prompt:?} is a price worth paying, and naming nothing pays none of it"
        );
    }

    let action = HeuristicAgent::new(AIProfile::EXPERT).act(
        &v,
        &Pending::ChooseCards {
            player: v.seat,
            options: vec![obj(1), obj(2)],
            min: 1,
            max: 2,
            prompt: ChoicePrompt::CostSacrifice,
            total: None,
        },
    );
    let PlayerAction::ChooseObjects { objects } = action else {
        panic!("expected a card choice, got {action:?}")
    };
    assert_eq!(
        objects.len(),
        1,
        "an activation cost takes what it asks for and not one permanent more"
    );
}

/// A card draw (K12): dredge is declined by every profile, and the order of
/// several replacements gets exactly one source back, the first on the menu
/// that is no dredge card. Neither may fall to the `max <= 2` default, which
/// named the first option for both: it dredged every draw it could, and
/// took the menu's head over a mandatory replacement.
#[test]
fn a_draw_dredge_could_replace_is_drawn_and_the_replacement_order_is_answered_once() {
    use baylee_engine::choice::ChoicePrompt;
    let me = PlayerId::new(0);
    let v = view(
        0,
        &[20, 20],
        vec![permanent(obj(1), me, 0), permanent(obj(2), me, 0)],
    );
    for profile in [AIProfile::STEADY, AIProfile::SHARP, AIProfile::EXPERT] {
        let agent = HeuristicAgent::new(profile);
        let ask = |options: Vec<ObjectId>, min, max, prompt| {
            agent.act(
                &v,
                &Pending::ChooseCards {
                    player: v.seat,
                    options,
                    min,
                    max,
                    prompt,
                    total: None,
                },
            )
        };
        assert_eq!(
            ask(vec![obj(1), obj(2)], 0, 1, ChoicePrompt::Dredge),
            PlayerAction::ChooseObjects { objects: vec![] },
            "{profile:?} dredged a draw it was free to make"
        );
        // Exactly one, the first on the menu while no card on it is dredge.
        assert_eq!(
            ask(vec![obj(2), obj(1)], 1, 1, ChoicePrompt::DrawReplacement),
            PlayerAction::ChooseObjects {
                objects: vec![obj(2)]
            },
            "{profile:?}"
        );
        assert_eq!(
            ask(vec![obj(1)], 1, 1, ChoicePrompt::DrawReplacement),
            PlayerAction::ChooseObjects {
                objects: vec![obj(1)]
            },
            "{profile:?}"
        );
        assert_eq!(
            ask(
                vec![obj(2), obj(1)],
                1,
                1,
                ChoicePrompt::LifeGainReplacement
            ),
            PlayerAction::ChooseObjects {
                objects: vec![obj(2)]
            },
            "{profile:?} did not answer the life-gain replacement deterministically"
        );
    }
}

/// What the order of replacements tells a dredge card by: its printed rules.
/// No pool card has the line yet, so the reader is tested on the rules a
/// card would print.
#[test]
fn dredge_is_read_off_a_cards_printed_rules() {
    use baylee_cards_dsl::ReplacementRule;
    assert!(policy::has_dredge(&[AbilityDef::Replacement(
        ReplacementRule::Dredge(4)
    )]));
    assert!(!policy::has_dredge(&[AbilityDef::Replacement(
        ReplacementRule::MaySkipDrawStepDraw
    )]));
    assert!(!policy::has_dredge(&[]));
}

#[test]
fn wave15e_life_gain_replacement_rank_orders_add_before_multiply_before_terminal() {
    use baylee_cards_dsl::prelude::static_ability;
    use baylee_cards_dsl::{Filter, LifeGainOp, Modifier, PlayerRel};
    let add = [static_ability!(
        Filter::Any,
        Modifier::ModifyLifeGain {
            who: PlayerRel::You,
            op: LifeGainOp::Add(1),
        }
    )];
    let mul = [static_ability!(
        Filter::Any,
        Modifier::ModifyLifeGain {
            who: PlayerRel::You,
            op: LifeGainOp::Multiply(2),
        }
    )];
    let draws = [static_ability!(
        Filter::Any,
        Modifier::LifeGainDrawsInstead {
            who: PlayerRel::You,
        }
    )];
    let none = [static_ability!(
        Filter::Any,
        Modifier::LifeGainNoLifeInstead {
            who: PlayerRel::EachPlayer,
        }
    )];
    assert!(policy::life_gain_replacement_rank(&add) < policy::life_gain_replacement_rank(&mul));
    assert!(policy::life_gain_replacement_rank(&mul) < policy::life_gain_replacement_rank(&draws));
    assert!(policy::life_gain_replacement_rank(&draws) < policy::life_gain_replacement_rank(&none));
}

#[test]
fn private_hand_discard_takes_the_best_card_instead_of_the_first() {
    let (elves, wurm) = (obj(1), obj(2));
    let me = PlayerId::new(0);
    let opponent = PlayerId::new(1);
    let mut v = view(0, &[20, 20], vec![]);
    v.looking_at = vec![
        carded(
            permanent(elves, opponent, 1),
            "Llanowar Elves",
            TypeSet::CREATURE,
        ),
        carded(
            permanent(wurm, opponent, 6),
            "Endless Wurm",
            TypeSet::CREATURE,
        ),
    ];
    let ask = |options| Pending::ChooseCards {
        player: me,
        options,
        min: 1,
        max: 1,
        prompt: baylee_engine::choice::ChoicePrompt::LookAtHand,
        total: None,
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(&v, &ask(vec![wurm, elves])),
        PlayerAction::ChooseObjects {
            objects: vec![elves]
        },
        "the ranking values the castable accelerator above the uncastable Wurm"
    );
    assert_eq!(
        HeuristicAgent::new(AIProfile::STEADY).act(&v, &ask(vec![wurm, elves])),
        PlayerAction::ChooseObjects {
            objects: vec![elves]
        },
        "a profile that does not rank cards still makes a legal deterministic choice"
    );
}

#[test]
fn balance_keeps_the_valuable_permanent_or_castable_hand_card() {
    use baylee_engine::choice::ChoicePrompt;
    let me = PlayerId::new(0);
    let (elves, wurm) = (obj(1), obj(2));
    let board = view(
        0,
        &[20, 20],
        vec![
            carded(permanent(elves, me, 1), "Llanowar Elves", TypeSet::CREATURE),
            carded(permanent(wurm, me, 6), "Endless Wurm", TypeSet::CREATURE),
        ],
    );
    let mut hand = view(0, &[20, 20], vec![]);
    hand.hand = vec![hand_card(1, "Llanowar Elves"), hand_card(2, "Endless Wurm")];
    for (view, keep, prompt) in [
        (&board, wurm, ChoicePrompt::KeepCreatures),
        (&board, wurm, ChoicePrompt::KeepPermanents),
        (&hand, elves, ChoicePrompt::Keep),
    ] {
        for (name, profile) in PROFILES {
            assert_eq!(
                HeuristicAgent::new(profile).act(
                    view,
                    &Pending::ChooseCards {
                        player: me,
                        options: vec![elves, wurm],
                        min: 1,
                        max: 1,
                        prompt,
                        total: None,
                    }
                ),
                PlayerAction::ChooseObjects {
                    objects: vec![keep]
                },
                "{name}"
            );
        }
    }
}

#[test]
fn cataclysm_choice_preserves_the_best_whole_keep_set() {
    let me = PlayerId::new(0);
    let ornithopter = obj(10);
    let small_creature = obj(11);
    let v = view(
        0,
        &[20, 20],
        vec![
            carded(
                permanent(ornithopter, me, 4),
                "Ornithopter",
                TypeSet::ARTIFACT.union(TypeSet::CREATURE),
            ),
            permanent(small_creature, me, 1),
        ],
    );
    let cataclysm = hand_card(20, "Cataclysm");
    let effects = baylee_cards::by_index(cataclysm.card.index)
        .and_then(|definition| {
            definition
                .abilities
                .iter()
                .find_map(|ability| match ability {
                    AbilityDef::Spell { effects, .. } => Some(*effects),
                    _ => None,
                })
        })
        .unwrap();
    let pending = Pending::ChooseCards {
        player: me,
        options: vec![ornithopter, small_creature],
        min: 1,
        max: 1,
        prompt: baylee_engine::choice::ChoicePrompt::KeepPermanents,
        total: None,
    };

    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(
            &v,
            &pending,
            &baylee_engine::engine::DecisionContext {
                effects,
                ..Default::default()
            },
        ),
        PlayerAction::ChooseObjects {
            objects: vec![small_creature],
        },
        "the Ornithopter covers the artifact choice, so keeping it here would sacrifice the other creature unnecessarily",
    );
}

#[test]
fn global_ruin_choice_preserves_the_dual_land_and_another_mountain() {
    use baylee_core::generated::subtypes::land;

    let me = PlayerId::new(0);
    let volcanic = obj(10);
    let mountain = obj(11);
    let other_mountain = obj(12);
    let mut dual = carded(permanent(volcanic, me, 4), "Volcanic Island", TypeSet::LAND);
    dual.subtypes.insert(land::ISLAND);
    dual.subtypes.insert(land::MOUNTAIN);
    let mut mountain_object = carded(permanent(mountain, me, 1), "Mountain", TypeSet::LAND);
    mountain_object.subtypes.insert(land::MOUNTAIN);
    let mut other_object = carded(permanent(other_mountain, me, 1), "Mountain", TypeSet::LAND);
    other_object.subtypes.insert(land::MOUNTAIN);
    let v = view(0, &[20, 20], vec![dual, mountain_object, other_object]);
    let global_ruin = hand_card(20, "Global Ruin");
    let effects = baylee_cards::by_index(global_ruin.card.index)
        .and_then(|definition| {
            definition
                .abilities
                .iter()
                .find_map(|ability| match ability {
                    AbilityDef::Spell { effects, .. } => Some(*effects),
                    _ => None,
                })
        })
        .unwrap();
    let pending = Pending::ChooseCards {
        player: me,
        options: vec![volcanic, mountain, other_mountain],
        min: 1,
        max: 1,
        prompt: baylee_engine::choice::ChoicePrompt::KeepPermanents,
        total: None,
    };

    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(
            &v,
            &pending,
            &baylee_engine::engine::DecisionContext {
                effects,
                ..Default::default()
            },
        ),
        PlayerAction::ChooseObjects {
            objects: vec![mountain],
        },
        "Volcanic Island already covers Island, so a separate Mountain must cover this choice",
    );
}

/// A price is paid, and paid with the card this seat misses least.
///
/// "Sacrifice Endless Wurm unless you sacrifice an enchantment" asks
/// with `min: 0`, because naming nothing is the refusal, and the policy
/// used to answer these prompts with `min` — so an expert seat gave up
/// every permanent that carried such a price, twelve implemented cards
/// of them, and nothing logged it. An activation asks the same question
/// with `min: 1`, so both shapes are asked here.
///
/// A card in hand or a graveyard is worth what it would be to cast:
/// with no lands on the table the Elves are worth 800 - 150 and the
/// five-drop Wurm 800 - 750, so the Wurm is what goes. A permanent on
/// the table is worth what it is there (`worth::given_up`, the number
/// the activation was priced with), and a 1/1 is worth less than a 6/6:
/// the Elves go. The menu lists the one that must *not* go first on the
/// table and the one that must go second elsewhere, so an agent that
/// paid `options[0]` without ranking fails one or the other.
#[test]
fn a_price_that_may_be_declined_is_paid_with_the_least_valuable_card() {
    use baylee_engine::choice::ChoicePrompt;
    let me = PlayerId::new(0);
    let (elves, wurm) = (obj(1), obj(2));
    let on_the_table = view(
        0,
        &[20, 20],
        vec![
            carded(permanent(elves, me, 1), "Llanowar Elves", TypeSet::CREATURE),
            carded(permanent(wurm, me, 6), "Endless Wurm", TypeSet::CREATURE),
        ],
    );
    let mut in_hand = view(0, &[20, 20], vec![]);
    in_hand.hand = vec![hand_card(1, "Llanowar Elves"), hand_card(2, "Endless Wurm")];
    let mut in_the_graveyard = view(0, &[20, 20], vec![]);
    in_the_graveyard.graveyards[0] = vec![
        carded(permanent(elves, me, 1), "Llanowar Elves", TypeSet::CREATURE),
        carded(permanent(wurm, me, 6), "Endless Wurm", TypeSet::CREATURE),
    ];

    for (prompt, view, options, goes) in [
        (
            ChoicePrompt::CostSacrifice,
            &on_the_table,
            vec![wurm, elves],
            elves,
        ),
        (ChoicePrompt::CostDiscard, &in_hand, vec![elves, wurm], wurm),
        (
            ChoicePrompt::CostExile,
            &in_the_graveyard,
            vec![elves, wurm],
            wurm,
        ),
    ] {
        for min in [0, 1] {
            let action = HeuristicAgent::new(AIProfile::EXPERT).act(
                view,
                &Pending::ChooseCards {
                    player: view.seat,
                    options: options.clone(),
                    min,
                    max: 1,
                    prompt,
                    total: None,
                },
            );
            assert_eq!(
                action,
                PlayerAction::ChooseObjects {
                    objects: vec![goes]
                },
                "{prompt:?} at min {min}: the price is paid, with the card \
                 worth least"
            );
        }
    }
}

/// Escape's "exile five other cards from your graveyard" (CR 702.138a)
/// is the same price asked with `min == max`: exactly that many go, and
/// they are the least valuable, so the Elves listed first stay.
#[test]
fn an_escape_exiles_exactly_its_count_and_the_least_valuable() {
    use baylee_engine::choice::ChoicePrompt;
    let me = PlayerId::new(0);
    let (elves, wurm, other_wurm) = (obj(1), obj(2), obj(3));
    let mut v = view(0, &[20, 20], vec![]);
    v.graveyards[0] = vec![
        carded(permanent(elves, me, 1), "Llanowar Elves", TypeSet::CREATURE),
        carded(permanent(wurm, me, 6), "Endless Wurm", TypeSet::CREATURE),
        carded(
            permanent(other_wurm, me, 6),
            "Endless Wurm",
            TypeSet::CREATURE,
        ),
    ];
    let action = HeuristicAgent::new(AIProfile::EXPERT).act(
        &v,
        &Pending::ChooseCards {
            player: v.seat,
            options: vec![elves, wurm, other_wurm],
            min: 2,
            max: 2,
            prompt: ChoicePrompt::CostExile,
            total: None,
        },
    );
    let PlayerAction::ChooseObjects { mut objects } = action else {
        panic!("expected cards, got {action:?}")
    };
    objects.sort();
    assert_eq!(objects, vec![wurm, other_wurm], "two, and not the Elves");
}

/// The same price where the cards come back as copies to cast ("Copy those
/// exiled cards. You may cast up to three of the copies"): the best ones.
#[test]
fn a_price_that_is_copied_is_paid_with_the_best_cards() {
    use baylee_cards_dsl::{Effect, Filter, PlayCostMode, PlayCount, PlaySource, PlayerRel};
    use baylee_engine::choice::ChoicePrompt;
    static COPIES: [Effect; 1] = [Effect::Play {
        source: PlaySource::ExiledForCost,
        filter: &Filter::Any,
        controller: PlayerRel::You,
        count: PlayCount::UpTo(3),
        cost: PlayCostMode::WithoutPayingManaCost,
        cast_only: true,
        copy: true,
        exile_instead_of_graveyard: false,
        optional: true,
    }];
    let me = PlayerId::new(0);
    let (elves, wurm) = (obj(1), obj(2));
    let mut v = view(0, &[20, 20], vec![]);
    v.graveyards[0] = vec![
        carded(permanent(elves, me, 1), "Llanowar Elves", TypeSet::CREATURE),
        carded(permanent(wurm, me, 6), "Endless Wurm", TypeSet::CREATURE),
    ];
    for (card, cost) in v.graveyards[0].iter_mut().zip([1, 6]) {
        card.mana_value = cost;
    }
    let chosen = |effects: &[Effect], prompt: ChoicePrompt, min: u8, max: u8| {
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(
            &v,
            &Pending::ChooseCards {
                player: v.seat,
                options: vec![elves, wurm],
                min,
                max,
                prompt,
                total: None,
            },
            &baylee_engine::engine::DecisionContext {
                effects,
                ..Default::default()
            },
        )
    };
    let one = |card| PlayerAction::ChooseObjects {
        objects: vec![card],
    };
    let price = ChoicePrompt::CostExile;
    assert_eq!(chosen(&COPIES, price, 1, 2), one(wurm));
    assert_eq!(
        chosen(&COPIES, ChoicePrompt::PlayFromExile, 0, 1),
        one(wurm)
    );
    let mut rich = v.clone();
    rich.battlefield = (10..16)
        .map(|id| carded(permanent(obj(id), me, 0), "Forest", TypeSet::LAND))
        .collect();
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let origin = crate::worth::Origin {
        id: obj(9),
        object: None,
    };
    let worth =
        |v: &PlayerView| agent.effects_worth(v, origin, &COPIES, crate::worth::Aim::Source, 0);
    assert_eq!(worth(&v), Some(140 + 60 + 140 + 360), "both, by their cost");
    assert_eq!(worth(&rich), worth(&v), "the lands do not matter");
}

/// Atraxa's "for each card type, you may put a card of that type … into
/// your hand": one of the type's cards is taken, and the best of them.
/// The Wurm is listed first on purpose, because the fallback answers
/// `options[..max]`; with no lands on the table the Elves are worth
/// 800 - 150 and the Wurm 800 - 750.
#[test]
fn a_card_of_a_revealed_type_is_taken_and_the_best_one() {
    use baylee_engine::choice::ChoicePrompt;
    let me = PlayerId::new(0);
    let (elves, wurm) = (obj(1), obj(2));
    let mut v = view(0, &[20, 20], vec![]);
    v.graveyards[0] = vec![
        carded(permanent(elves, me, 1), "Llanowar Elves", TypeSet::CREATURE),
        carded(permanent(wurm, me, 6), "Endless Wurm", TypeSet::CREATURE),
    ];
    let action = HeuristicAgent::new(AIProfile::EXPERT).act(
        &v,
        &Pending::ChooseCards {
            player: v.seat,
            options: vec![wurm, elves],
            min: 0,
            max: 1,
            prompt: ChoicePrompt::OneOfType {
                card_type: TypeSet::CREATURE,
            },
            total: None,
        },
    );
    assert_eq!(
        action,
        PlayerAction::ChooseObjects {
            objects: vec![elves]
        }
    );
}

#[test]
fn damage_clearing_preserves_competing_shield_and_regeneration_resources() {
    let v = view(0, &[20, 20], vec![]);
    let pending = Pending::YesNo {
        player: v.seat,
        source: None,
        prompt: YesNoPrompt::UseDamageClearingReplacement { permanent: obj(7) },
    };
    let armor = Pending::YesNo {
        player: v.seat,
        source: Some(baylee_core::ids::AbilityRef::new(
            baylee_core::ids::CardIndex::new(3),
            baylee_core::ids::AbilityRef::SYNTHETIC,
        )),
        prompt: YesNoPrompt::UseDamageClearingReplacement { permanent: obj(7) },
    };
    for (_, profile) in AIProfile::NAMED {
        assert_eq!(
            HeuristicAgent::new(profile).act(&v, &pending),
            PlayerAction::YesNo(true)
        );
        assert_eq!(
            HeuristicAgent::new(profile).act(&v, &armor),
            PlayerAction::YesNo(false),
            "an Aura or counters are not given up while something else saves it"
        );
    }
}

#[test]
fn standing_regeneration_is_used_without_consuming_a_one_shot_shield() {
    let v = view(0, &[20, 20], vec![]);
    let pending = Pending::YesNo {
        player: v.seat,
        source: None,
        prompt: YesNoPrompt::UseRegenerationShield { permanent: obj(7) },
    };
    for (_, profile) in AIProfile::NAMED {
        assert_eq!(
            HeuristicAgent::new(profile).act(&v, &pending),
            PlayerAction::YesNo(false)
        );
    }
}

#[test]
fn optional_exact_tap_payment_is_declined_without_a_partial_payment() {
    use baylee_engine::choice::ChoicePrompt;
    let v = view(0, &[20, 20], vec![]);
    for profile in [AIProfile::STEADY, AIProfile::SHARP, AIProfile::EXPERT] {
        for offered in [4, 5, 6] {
            let pending = Pending::ChooseCards {
                player: v.seat,
                options: (1..=offered).map(obj).collect(),
                min: 0,
                max: 5,
                prompt: ChoicePrompt::CostTapExactlyOrNone { count: 5 },
                total: None,
            };
            assert_eq!(
                HeuristicAgent::new(profile).act(&v, &pending),
                PlayerAction::ChooseObjects { objects: vec![] }
            );
        }
    }
}

/// Landwalk reads its own resolution clause and the defenders' matching lands,
/// including nonbasic types; unrelated subtype questions keep their old policy.
#[test]
fn landwalk_subtype_choice_uses_matching_snow_lands_and_allows_desert() {
    use baylee_core::generated::subtypes::{ALL_LAND_TYPES, land};
    use baylee_core::types::{SubtypeSet, SupertypeSet};

    let land = |id, subtype, snow| PublicObject {
        name: "Land".into(),
        types: TypeSet::LAND,
        supertypes: if snow {
            SupertypeSet::SNOW
        } else {
            SupertypeSet::EMPTY
        },
        subtypes: SubtypeSet::from_slice(&[subtype]),
        power: None,
        toughness: None,
        ..permanent(obj(id), PlayerId::new(1), 0)
    };
    let guides = carded(
        permanent(obj(1), PlayerId::new(0), 1),
        "Barbarian Guides",
        TypeSet::CREATURE,
    );
    let mut v = view(
        0,
        &[20, 20],
        vec![
            guides,
            land(3, land::MOUNTAIN, true),
            land(4, land::MOUNTAIN, true),
            land(5, land::FOREST, true),
        ],
    );
    let definition = baylee_cards::decks::by_name("Barbarian Guides").unwrap();
    let AbilityDef::Activated { effects, .. } =
        baylee_cards::by_index(definition).unwrap().abilities[0]
    else {
        panic!("Barbarian Guides has an activated ability")
    };
    let context = baylee_engine::engine::DecisionContext {
        source: Some(obj(1)),
        effects,
        ..Default::default()
    };
    let pending = Pending::ChooseSubtype {
        player: v.seat,
        options: ALL_LAND_TYPES.iter().collect(),
    };
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    assert_eq!(
        agent.act_with_context(&v, &pending, &context),
        PlayerAction::ChooseSubtype(land::MOUNTAIN),
        "two snow Mountains make Mountain more useful than one snow Forest"
    );

    v.battlefield
        .retain(|object| object.id == obj(1) || object.id == obj(5));
    assert_eq!(
        agent.act_with_context(&v, &pending, &context),
        PlayerAction::ChooseSubtype(land::FOREST)
    );
    v.battlefield[1].subtypes = SubtypeSet::from_slice(&[land::DESERT]);
    assert_eq!(
        agent.act_with_context(&v, &pending, &context),
        PlayerAction::ChooseSubtype(land::DESERT),
        "the card's unrestricted land-type choice includes Desert"
    );
}

/// A nonbasic land type is named for our own lands: the one most of them have,
/// whatever the other seat plays.
#[test]
fn a_nonbasic_land_type_is_named_after_our_own_lands() {
    use baylee_core::generated::subtypes::land;
    use baylee_core::types::SubtypeSet;

    let land = |id, seat, subtype| PublicObject {
        name: "Land".into(),
        types: TypeSet::LAND,
        subtypes: SubtypeSet::from_slice(&[subtype]),
        power: None,
        toughness: None,
        ..permanent(obj(id), PlayerId::new(seat), 0)
    };
    let v = view(
        0,
        &[20, 20],
        vec![
            land(1, 0, land::FOREST),
            land(2, 0, land::FOREST),
            land(3, 0, land::FOREST),
            land(4, 0, land::DESERT),
            land(5, 0, land::GATE),
            land(6, 0, land::GATE),
            land(7, 1, land::DESERT),
            land(8, 1, land::DESERT),
        ],
    );
    let pending = Pending::ChooseSubtype {
        player: v.seat,
        options: SubtypeSet::NONBASIC_LANDS.iter().collect(),
    };
    let context = baylee_engine::engine::DecisionContext {
        source: Some(obj(1)),
        effects: &[baylee_cards_dsl::Effect::ChooseNonbasicLandType],
        ..Default::default()
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &pending, &context),
        PlayerAction::ChooseSubtype(land::GATE)
    );
}

#[test]
fn a_graveyard_choice_values_the_card_for_its_recipient() {
    let owner = PlayerId::new(0);
    let cheap = carded(
        permanent(obj(1), owner, 2),
        "Grizzly Bears",
        TypeSet::CREATURE,
    );
    let valuable = carded(permanent(obj(2), owner, 0), "Forest", TypeSet::LAND);
    let mut mine = view(0, &[20, 20], vec![]);
    mine.graveyards[0] = vec![cheap.clone(), valuable.clone()];
    let mut theirs = view(1, &[20, 20], vec![]);
    theirs.graveyards[0] = vec![cheap, valuable];
    let ask = |player| Pending::ChooseCards {
        player,
        options: vec![obj(1), obj(2)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::FromGraveyard,
        total: None,
    };

    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(&mine, &ask(owner)),
        PlayerAction::ChooseObjects {
            objects: vec![obj(2)]
        },
        "retrieving your own card takes the most valuable one"
    );
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(&theirs, &ask(PlayerId::new(1))),
        PlayerAction::ChooseObjects {
            objects: vec![obj(1)]
        },
        "choosing a card for an opponent gives them the least valuable one"
    );
}

/// From [`AIProfile::HAND_DISCARDS`] a discard an effect asks as a plain
/// choice gives up the card the seat misses least: with six lands on the
/// table, the land in hand before the spell. The generation before gave the
/// first card of the offer, whatever it was.
#[test]
fn a_forced_discard_gives_up_the_land_past_the_sixth() {
    use baylee_engine::choice::ChoicePrompt;
    let me = PlayerId::new(0);
    let lands = (10..16)
        .map(|slot| carded(permanent(obj(slot), me, 0), "Mountain", TypeSet::LAND))
        .collect();
    let mut v = view(0, &[20, 20], lands);
    v.hand = vec![hand_card(1, "Lightning Bolt"), hand_card(2, "Mountain")];
    let effects: &[baylee_cards_dsl::Effect] = baylee_cards::by_index(
        baylee_cards::decks::by_name("Broadside Barrage").expect("the card is in the pool"),
    )
    .expect("the card is in the pool")
    .abilities_for_face(0)
    .iter()
    .find_map(|ability| match ability {
        baylee_cards_dsl::AbilityDef::Spell { effects, .. } => Some(*effects),
        _ => None,
    })
    .expect("an instant prints a spell");
    let context = baylee_engine::engine::DecisionContext {
        effects,
        ..Default::default()
    };
    let pending = Pending::ChooseCards {
        player: me,
        options: vec![obj(1), obj(2)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    };
    let given =
        |profile: AIProfile| HeuristicAgent::new(profile).act_with_context(&v, &pending, &context);
    assert_eq!(
        given(AIProfile::EXPERT),
        PlayerAction::ChooseObjects {
            objects: vec![obj(2)]
        }
    );
    assert_eq!(
        given(AIProfile::EXPERT.at_generation(AIProfile::LAND_COLOURS)),
        PlayerAction::ChooseObjects {
            objects: vec![obj(1)]
        }
    );
    // With two lands on the table the land is kept and the spell goes.
    v.battlefield.truncate(2);
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &pending, &context),
        PlayerAction::ChooseObjects {
            objects: vec![obj(1)]
        }
    );
}

#[test]
fn ai_evaluates_wither_horsemanship_skulk_and_enlist_helper_choice() {
    use crate::combat::{Fighter, could_block, exchange};
    use baylee_cards_dsl::KeywordSet;

    let fighter = |power: i32, toughness: i32, kw: KeywordSet| Fighter {
        power,
        toughness,
        keywords: kw.bits(),
        worth: 2,
        eats_blockers: false,
    };
    let horse = fighter(2, 2, KeywordSet::HORSEMANSHIP);
    let flier = fighter(2, 2, KeywordSet::FLYING.union(KeywordSet::REACH));
    assert!(!could_block(horse, flier));
    assert!(could_block(horse, horse));

    let skulker = fighter(2, 2, KeywordSet::SKULK);
    assert!(could_block(skulker, fighter(2, 2, KeywordSet::EMPTY)));
    assert!(!could_block(skulker, fighter(3, 3, KeywordSet::EMPTY)));

    // 2/2 First Strike + Wither shrinks 3/3 to 1/1 before normal combat damage!
    let fs_wither = fighter(2, 2, KeywordSet::FIRST_STRIKE.union(KeywordSet::WITHER));
    let brute = fighter(3, 3, KeywordSet::EMPTY);
    let ex = exchange(fs_wither, brute);
    assert!(!ex.attacker_dies && !ex.blocker_dies);

    // Enlist CostTap in DeclareAttackers picks highest-power helper and skips 0-power walls.
    let me = PlayerId::new(0);
    let mut enlister = permanent(obj(9), me, 2);
    enlister.keywords = KeywordSet::ENLIST.bits();
    let mut v = view(
        0,
        &[20, 20],
        vec![
            enlister,
            permanent(obj(1), me, 0),
            permanent(obj(2), me, 4),
            permanent(obj(3), me, 2),
        ],
    );
    v.phase = baylee_view::Phase::Combat;
    v.step = baylee_view::Step::DeclareAttackers;
    let ask = |options: Vec<ObjectId>| {
        HeuristicAgent::new(AIProfile::EXPERT).act(
            &v,
            &Pending::ChooseCards {
                player: me,
                options,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::CostTap,
                total: None,
            },
        )
    };
    assert_eq!(
        ask(vec![obj(1), obj(2), obj(3)]),
        PlayerAction::ChooseObjects {
            objects: vec![obj(2)]
        }
    );
    assert_eq!(
        ask(vec![obj(1)]),
        PlayerAction::ChooseObjects { objects: vec![] }
    );
}

#[test]
fn soulbond_picks_strongest_partner_and_modular_may_do_refuses_hostile_target() {
    use baylee_cards_dsl::{Amount, CounterKind, Effect};
    use baylee_engine::choice::ChoicePrompt;

    static SOULBOND_EFF: [Effect; 1] = [Effect::SoulbondPair {
        with_event_object: false,
    }];
    static MODULAR_EFF: [Effect; 1] = [Effect::MayDo {
        effects: &[Effect::AddCounter {
            kind: CounterKind::P1P1,
            amount: Amount::CountersOnSource(CounterKind::P1P1),
        }],
    }];

    let me = PlayerId::new(0);
    let them = PlayerId::new(1);
    let mut small = permanent(obj(1), me, 1);
    small.mana_value = 1;
    let mut big = permanent(obj(2), me, 5);
    big.mana_value = 5;
    let enemy_construct = permanent(obj(3), them, 2);
    let mut v = view(0, &[20, 20], vec![small, big, enemy_construct]);

    let sb_ctx = baylee_engine::engine::DecisionContext {
        source: Some(obj(9)),
        effects: &SOULBOND_EFF,
        ..Default::default()
    };
    let sb_pending = Pending::ChooseCards {
        player: me,
        options: vec![obj(1), obj(2)],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &sb_pending, &sb_ctx),
        PlayerAction::ChooseObjects {
            objects: vec![obj(2)]
        },
        "Soulbond self-ETB chooses the higher-worth unpaired creature"
    );

    // Modular MayDo on stack: source (obj(10)) is in graveyard, top stack item is its trigger.
    let mod_ctx = baylee_engine::engine::DecisionContext {
        source: Some(obj(10)),
        effects: &MODULAR_EFF,
        ..Default::default()
    };
    let mut stack_trig = permanent(obj(99), me, 0);
    stack_trig.stack_item = Some(baylee_view::StackItem::Ability {
        source: obj(10),
        ability: None,
        text: None,
        rules: None,
        token: None,
    });
    stack_trig.targets = vec![baylee_core::ids::TargetRef::Object(
        baylee_core::ids::DamageSourceRef {
            object: obj(3),
            version: 0,
        },
    )];
    v.stack = vec![stack_trig];
    let may_pending = Pending::YesNo {
        player: me,
        prompt: YesNoPrompt::MayDo,
        source: None,
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &may_pending, &mod_ctx),
        PlayerAction::YesNo(false),
        "Modular MayDo declines putting +1/+1 counters on an opponent's artifact creature"
    );

    v.stack[0].targets = vec![baylee_core::ids::TargetRef::Object(
        baylee_core::ids::DamageSourceRef {
            object: obj(2),
            version: 0,
        },
    )];
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &may_pending, &mod_ctx),
        PlayerAction::YesNo(true),
        "Modular MayDo accepts putting +1/+1 counters on a friendly artifact creature"
    );
}

#[test]
fn void_number_choice_picks_best_hostile_mana_value_instead_of_u32_max() {
    let me = PlayerId::new(0);
    let opp = PlayerId::new(1);
    let mut our_two_drop = permanent(obj(2), me, 3);
    our_two_drop.mana_value = 2;
    let mut their_two_drop = permanent(obj(3), opp, 2);
    their_two_drop.mana_value = 2;
    let mut their_four_drop = permanent(obj(4), opp, 5);
    their_four_drop.mana_value = 4;

    let v = view(
        0,
        &[20, 20],
        vec![our_two_drop, their_two_drop, their_four_drop],
    );
    let void_card = hand_card(20, "Void");
    let effects = baylee_cards::by_index(void_card.card.index)
        .and_then(|def| {
            def.abilities.iter().find_map(|ab| match ab {
                AbilityDef::Spell { effects, .. } => Some(*effects),
                _ => None,
            })
        })
        .unwrap();
    let pending = Pending::ChooseNumber {
        player: me,
        min: 0,
        max: u32::MAX,
        reason: baylee_engine::choice::NumberPrompt::Choice,
    };
    let ctx = baylee_engine::engine::DecisionContext {
        effects,
        ..Default::default()
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &pending, &ctx),
        PlayerAction::ChooseNumber(4),
        "Void chooses the opponent's 4-drop mana value rather than trading down at 2 or falling through to u32::MAX"
    );
}

#[test]
fn choose_first_cost_branch_reads_spell_either_cost_even_when_ability_index_is_spell() {
    let me = PlayerId::new(0);
    let mut m1 = carded(permanent(obj(1), me, 0), "Mountain", TypeSet::LAND);
    m1.subtypes
        .insert(baylee_core::generated::subtypes::land::MOUNTAIN);
    let mut m2 = carded(permanent(obj(2), me, 0), "Mountain", TypeSet::LAND);
    m2.subtypes
        .insert(baylee_core::generated::subtypes::land::MOUNTAIN);
    let mut v = view(0, &[5, 20], vec![m1, m2]);
    v.seats[0].mana_pool.red = 1;
    let redirect = hand_card(20, "Redirect Lightning");
    let pending = Pending::YesNo {
        player: me,
        prompt: baylee_engine::choice::YesNoPrompt::ChooseFirstCostBranch { index: 0 },
        source: Some(baylee_core::ids::AbilityRef::new(redirect.card.index, 0)),
    };
    let ctx = baylee_engine::engine::DecisionContext {
        actor: Some(me),
        source: Some(redirect.id),
        printed: baylee_engine::object::PrintedFace::new(redirect.card.index, 0),
        ability_index: Some(0),
        cost: Some(baylee_core::mana!("{R}")),
        ..Default::default()
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &pending, &ctx),
        PlayerAction::YesNo(false),
        "at 5 life with {{R}} floating and two untapped Mountains, house AI pays {{2}} instead of dying to PayLife(5)"
    );
}

#[test]
fn station_activates_below_threshold_stops_when_stationed_and_taps_highest_power_helper() {
    use baylee_cards_dsl::{Amount, CounterKind, Effect};
    use baylee_engine::choice::ChoicePrompt;

    static STATION_EFFECTS: &[Effect] = &[Effect::AddCounter {
        kind: CounterKind::Charge,
        amount: Amount::TappedPower,
    }];

    let me = PlayerId::new(0);
    let mut craft = carded(
        permanent(obj(1), me, 0),
        "Atmospheric Greenhouse",
        TypeSet::ARTIFACT,
    );
    craft
        .subtypes
        .insert(baylee_core::generated::subtypes::artifact::SPACECRAFT);
    let wall = permanent(obj(2), me, 0);
    let pilot = permanent(obj(3), me, 4);

    let mut v = view(0, &[20, 20], vec![craft, wall, pilot]);
    v.phase = baylee_view::Phase::SecondMain;
    let legal = baylee_engine::choice::LegalActions {
        abilities: vec![(obj(1), 0)],
        ..Default::default()
    };
    let priority = Pending::Priority {
        player: me,
        legal: Box::new(legal),
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(&v, &priority),
        PlayerAction::ActivateAbility {
            source: obj(1),
            ability_index: 0,
        },
        "unstationed Spacecraft activates Station in second main when a positive-power creature is untapped"
    );

    // Paying Station's CostTap picks the 4-power creature ahead of the 0-power Wall.
    let tap_ctx = baylee_engine::engine::DecisionContext {
        source: Some(obj(1)),
        effects: STATION_EFFECTS,
        ..Default::default()
    };
    let tap_pending = Pending::ChooseCards {
        player: me,
        options: vec![obj(2), obj(3)],
        min: 1,
        max: 1,
        prompt: ChoicePrompt::CostTap,
        total: None,
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &tap_pending, &tap_ctx),
        PlayerAction::ChooseObjects {
            objects: vec![obj(3)]
        },
        "Station CostTap selects the highest-power helper instead of a 0-power creature"
    );

    // Once at or above its 8+ threshold, Station is not activated to waste blockers.
    v.battlefield[0].counters = vec![baylee_view::CounterEntry {
        kind: baylee_view::CounterKind::Charge,
        count: 8,
    }];
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act(&v, &priority),
        PlayerAction::PassPriority,
        "fully stationed Spacecraft without unbounded charge scaling stops tapping creatures"
    );
}

#[test]
fn peek_rest_dest_hand_plot_picks_highest_mana_value_card() {
    use baylee_cards_dsl::{
        Amount, Effect, Filter, PeekPickDest, PeekRestDest, PlayerRel, TargetSpec,
    };

    static PLOT_DIG: &[Effect] = &[Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(3),
        reveal_all: false,
        reveal_chosen: false,
        filter: &Filter::NONLAND,
        min_pick: 0,
        max_pick: 1,
        picked: PeekPickDest::Exile,
        rest: PeekRestDest::Hand,
        if_picked: &[Effect::Plot {
            target: TargetSpec::EventObject,
        }],
    }];

    let me = PlayerId::new(0);
    let mut cheap = carded(
        permanent(obj(10), me, 0),
        "Lightning Bolt",
        TypeSet::INSTANT,
    );
    cheap.mana_value = 2;
    let mut pricey = carded(
        permanent(obj(11), me, 5),
        "Shivan Dragon",
        TypeSet::CREATURE,
    );
    pricey.mana_value = 7;

    let mut v = view(0, &[20, 20], vec![]);
    v.looking_at = vec![cheap, pricey];

    let ctx = baylee_engine::engine::DecisionContext {
        source: Some(obj(1)),
        effects: PLOT_DIG,
        ..Default::default()
    };
    let pending = Pending::ChooseCards {
        player: me,
        options: vec![obj(10), obj(11)],
        min: 0,
        max: 1,
        prompt: ChoicePrompt::Generic,
        total: None,
    };
    assert_eq!(
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &pending, &ctx),
        PlayerAction::ChooseObjects {
            objects: vec![obj(11)]
        },
        "Make Your Own Luck choice should plot the highest-mana-value nonland card"
    );
}

/// One of an opponent's top cards is exiled face down to be cast later: the
/// dearest card this seat can pay for is taken, or the one it can pay for
/// soonest, not a land that could never be played, and "you may" takes
/// nothing where nothing could be.
#[test]
fn a_card_exiled_to_be_cast_later_is_the_best_one_the_permission_allows() {
    use baylee_cards_dsl::{
        Amount, Effect, ExilePermission, Filter, PeekPickDest, PeekRestDest, PlayWindow, PlayerRel,
    };

    static GRANT: &[Effect] = &[Effect::GrantRememberedExilePermission {
        filter: &Filter::Any,
        permission: ExilePermission::cast(PlayWindow::WhileExiled),
    }];
    static STEAL: &[Effect] = &[
        Effect::PeekAndReveal {
            library: PlayerRel::Chosen,
            count: Amount::Fixed(3),
            reveal_all: false,
            reveal_chosen: false,
            filter: &Filter::Any,
            min_pick: 1,
            max_pick: 1,
            picked: PeekPickDest::ExileFaceDown {
                seen_by: Some(PlayerRel::You),
            },
            rest: PeekRestDest::Graveyard,
            if_picked: &[],
        },
        Effect::CaptureAffected {
            first: &[],
            then: GRANT,
        },
    ];

    let them = PlayerId::new(1);
    let mut v = view(0, &[20, 20], vec![]);
    let card = |id, name, types, value: u32| {
        let mut card = carded(permanent(obj(id), them, 0), name, types);
        card.mana_value = value;
        card
    };
    v.looking_at = vec![
        card(10, "Forest", TypeSet::LAND, 0),
        card(11, "Lightning Bolt", TypeSet::INSTANT, 1),
        card(12, "Shivan Dragon", TypeSet::CREATURE, 6),
    ];
    let ctx = baylee_engine::engine::DecisionContext {
        source: Some(obj(1)),
        effects: STEAL,
        ..Default::default()
    };
    let answer = |v: &PlayerView, options: &[u32], min| {
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(
            v,
            &Pending::ChooseCards {
                player: v.seat,
                options: options.iter().map(|&id| obj(id)).collect(),
                min,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            },
            &ctx,
        )
    };
    let takes = |ids: &[u32]| PlayerAction::ChooseObjects {
        objects: ids.iter().map(|&id| obj(id)).collect(),
    };
    assert_eq!(answer(&v, &[10, 11, 12], 1), takes(&[11]));
    let mut rich = v.clone();
    rich.battlefield.extend(
        (20..26).map(|id| carded(permanent(obj(id), v.seat, 0), "Mountain", TypeSet::LAND)),
    );
    assert_eq!(answer(&rich, &[10, 11, 12], 1), takes(&[12]));
    assert_eq!(answer(&v, &[10], 0), takes(&[]), "a land cannot be cast");
    assert_eq!(answer(&v, &[10], 1), takes(&[10]), "one has to be exiled");
}

/// "Target opponent chooses": this seat leaves the searching player the card
/// worth least where a chosen one goes to the hand, and takes the best where
/// it is put away or left behind.
#[test]
fn an_opponents_finds_are_split_against_them() {
    use baylee_cards_dsl::{Amount, ChooseMove, ChooseZone, Effect, Filter, PlayerRel};

    const fn choose(number: u8, movement: ChooseMove, rest: ChooseMove) -> Effect {
        Effect::ChooseCardEx {
            chooser: PlayerRel::Chosen,
            zone: ChooseZone::Remembered,
            filter: &Filter::Any,
            min: number,
            max: Amount::Fixed(number as u32),
            reveal_chosen: false,
            movement,
            not_chosen_movement: rest,
            then: &[],
            for_unchosen: &[],
        }
    }
    static ONE_TO_HAND: &[Effect] = &[choose(1, ChooseMove::Hand, ChooseMove::Graveyard)];
    static ONE_AWAY: &[Effect] = &[choose(1, ChooseMove::Graveyard, ChooseMove::Hand)];
    static ONE_LEFT: &[Effect] = &[choose(
        1,
        ChooseMove::None,
        ChooseMove::Battlefield { tapped: false },
    )];

    let them = PlayerId::new(1);
    let mut v = view(0, &[20, 20], vec![]);
    let card = |id, name, types, value: u32| {
        let mut card = carded(permanent(obj(id), them, 0), name, types);
        card.mana_value = value;
        card
    };
    v.looking_at = vec![
        card(10, "Shivan Dragon", TypeSet::CREATURE, 6),
        card(11, "Forest", TypeSet::LAND, 0),
    ];
    // A resolving spell names no actor: who searched is who controls it.
    v.stack = vec![permanent(obj(1), them, 0)];
    let answer_as = |profile, v: &PlayerView, effects: &'static [Effect], prompt| {
        HeuristicAgent::new(profile).act_with_context(
            v,
            &Pending::ChooseCards {
                player: v.seat,
                options: vec![obj(10), obj(11)],
                min: 1,
                max: 1,
                prompt,
                total: None,
            },
            &baylee_engine::engine::DecisionContext {
                source: Some(obj(1)),
                effects,
                ..Default::default()
            },
        )
    };
    let answer = |v: &PlayerView, effects, prompt| answer_as(AIProfile::EXPERT, v, effects, prompt);
    let takes = |id| PlayerAction::ChooseObjects {
        objects: vec![obj(id)],
    };
    // Without a land the searching player needs the Forest most.
    assert_eq!(
        answer(&v, ONE_TO_HAND, ChoicePrompt::PutIntoHand),
        takes(10)
    );
    let before = AIProfile::EXPERT.at_generation(AIProfile::SPLIT_FINDS - 1);
    assert_eq!(
        answer_as(before, &v, ONE_TO_HAND, ChoicePrompt::PutIntoHand),
        takes(11),
        "an earlier generation takes the best, as if it were for itself"
    );
    let mut rich = v.clone();
    rich.battlefield
        .extend((20..25).map(|id| carded(permanent(obj(id), them, 0), "Forest", TypeSet::LAND)));
    let answer = |effects, prompt| answer(&rich, effects, prompt);
    assert_eq!(answer(ONE_TO_HAND, ChoicePrompt::PutIntoHand), takes(11));
    assert_eq!(answer(ONE_AWAY, ChoicePrompt::PutIntoGraveyard), takes(10));
    assert_eq!(answer(ONE_LEFT, ChoicePrompt::Generic), takes(10));
}

/// "Put any number of permanent cards from your hand onto the battlefield",
/// "reveal any number of Ally cards from among them, then put them on top of
/// your library": nothing is paid for a card, so every one is named, however
/// many are offered.
#[test]
fn any_number_of_cards_for_nothing_is_every_card() {
    use baylee_cards_dsl::{Amount, Effect, Filter, PeekPickDest, PeekRestDest, PlayerRel};
    use baylee_engine::choice::ChoicePrompt;
    static LOOK: [Effect; 1] = [Effect::PeekAndReveal {
        library: PlayerRel::You,
        count: Amount::Fixed(4),
        reveal_all: false,
        reveal_chosen: true,
        filter: &Filter::CREATURE,
        min_pick: 0,
        max_pick: u8::MAX,
        picked: PeekPickDest::TopOfLibrary,
        rest: PeekRestDest::BottomOfLibrary { random: false },
        if_picked: &[],
    }];
    let cards = [obj(1), obj(2), obj(3), obj(4)];
    let mut v = view(0, &[20, 20], vec![]);
    v.hand = (1..=4)
        .map(|at| {
            hand_card(
                at,
                if at == 3 {
                    "Endless Wurm"
                } else {
                    "Llanowar Elves"
                },
            )
        })
        .collect();
    for (prompt, effects) in [
        (ChoicePrompt::PutOntoBattlefield, &[][..]),
        (ChoicePrompt::PutBackOnTop, &LOOK[..]),
    ] {
        let answer = HeuristicAgent::new(AIProfile::EXPERT).act_with_context(
            &v,
            &Pending::ChooseCards {
                player: PlayerId::new(0),
                options: cards.to_vec(),
                min: 0,
                max: u8::MAX,
                prompt,
                total: None,
            },
            &baylee_engine::engine::DecisionContext {
                effects,
                ..Default::default()
            },
        );
        let PlayerAction::ChooseObjects { mut objects } = answer else {
            panic!("{prompt:?} is answered with cards");
        };
        objects.sort_unstable();
        assert_eq!(objects, cards, "{prompt:?}");
    }
}

/// "Exile a nonland card from their hand or the chosen creature": the best an
/// opponent has of both, a permanent before the same card still in hand; and
/// nothing where the only thing offered is this side's own.
#[test]
fn a_choice_over_a_hand_and_a_target_takes_the_opponents_best() {
    use baylee_cards_dsl::{Amount, ChooseMove, ChooseZone, Effect, Filter, PlayerRel};
    const THEM: PlayerId = PlayerId::new(1);
    static ASKS: &[Effect] = &[Effect::IfCondition {
        condition: baylee_cards_dsl::Condition::SourceInZone(
            baylee_cards_dsl::ZoneRef::Battlefield,
        ),
        then: &[Effect::CaptureAffected {
            first: &[Effect::ChooseCard {
                chooser: PlayerRel::You,
                zone: ChooseZone::HandOrTargets(PlayerRel::Chosen),
                filter: &Filter::NONLAND,
                min: 0,
                max: Amount::Fixed(1),
                movement: ChooseMove::Exile,
                then: &[],
            }],
            then: &[Effect::HoldRememberedWhereFound],
        }],
        otherwise: &[],
    }];
    let context = baylee_engine::engine::DecisionContext {
        source: Some(obj(90)),
        effects: ASKS,
        ..Default::default()
    };
    // "Up to one target creature they control" is one to name: naming none
    // leaves the hand alone to choose from.
    let v = view(0, &[20, 20], vec![permanent(obj(1), THEM, 3)]);
    let named = agent().act_with_context(
        &v,
        &Pending::ChooseTargets {
            player: v.seat,
            options: vec![obj(1)],
            player_options: vec![],
            min: 0,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        },
        &baylee_engine::engine::DecisionContext {
            second_instance: true,
            ..context
        },
    );
    assert_eq!(
        named,
        PlayerAction::ChooseTargets {
            objects: vec![obj(1)],
            players: vec![],
        }
    );
    for (held, out, owner, expected) in [
        (3, 3, THEM, Some(obj(1))),
        (5, 1, THEM, Some(obj(2))),
        (0, 3, PlayerId::new(0), None),
    ] {
        let mut v = view(0, &[20, 20], vec![permanent(obj(1), owner, out)]);
        let mut options = vec![obj(1)];
        if held > 0 {
            v.looking_at = vec![permanent(obj(2), THEM, held)];
            options.push(obj(2));
        }
        assert_eq!(
            agent().select_cards(
                &v,
                &options,
                0,
                1,
                baylee_engine::choice::ChoicePrompt::Generic,
                &context
            ),
            Some(expected.into_iter().collect()),
            "{held} in hand, {out} on the table"
        );
    }
}
