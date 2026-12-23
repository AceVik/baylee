use super::*;

/// A share of damage this seat divides (CR 601.2d): what finishes an
/// opponent's creature, its toughness less the damage already marked,
/// or a planeswalker's loyalty, within the question's bounds; the least
/// to one of its own, which leaves the most for the targets to come.
#[test]
fn a_divided_share_is_what_finishes_the_target() {
    use baylee_engine::choice::NumberPrompt;
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut hurt = permanent(obj(1), them, 3);
    hurt.damage = 1;
    let v = view(
        0,
        &[20, 20],
        vec![
            hurt,
            permanent(obj(2), them, 5),
            walker(obj(3), them, 2),
            permanent(obj(4), me, 1),
        ],
    );
    for (target, expected, why) in [
        (obj(1), 2, "a 3/3 with 1 marked"),
        (obj(2), 3, "a 5/5 takes all the question allows"),
        (obj(3), 2, "a planeswalker with 2 loyalty"),
        (obj(4), 1, "the seat's own creature"),
    ] {
        let action = HeuristicAgent::new(AIProfile::EXPERT).act(
            &v,
            &Pending::ChooseNumber {
                player: v.seat,
                min: 1,
                max: 3,
                reason: NumberPrompt::DivideDamage {
                    target: baylee_core::ids::TargetRef::Object(
                        baylee_core::ids::DamageSourceRef {
                            object: target,
                            version: 0,
                        },
                    ),
                    index: 0,
                    of: 2,
                    left: 4,
                },
            },
        );
        assert_eq!(action, PlayerAction::ChooseNumber(expected), "{why}");
    }
}

/// An attacker's combat damage divided among its blockers (CR 510.1c):
/// what finishes each blocker in turn, the engine giving the last the
/// rest; from a deathtouch source one is lethal (CR 702.2c).
#[test]
fn a_combat_share_finishes_each_blocker_in_turn() {
    use baylee_engine::choice::NumberPrompt;
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut toucher = permanent(obj(8), me, 5);
    toucher.keywords |= baylee_cards_dsl::KeywordSet::DEATHTOUCH.bits();
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), them, 2),
            permanent(obj(2), them, 3),
            permanent(obj(9), me, 5),
            toucher,
        ],
    );
    for (source, expected, why) in [
        (obj(9), 2, "a 2/2 takes two, and three are left for the 3/3"),
        (obj(8), 1, "deathtouch: one is lethal"),
    ] {
        let action = HeuristicAgent::new(AIProfile::EXPERT).act(
            &v,
            &Pending::ChooseNumber {
                player: v.seat,
                min: 0,
                max: 5,
                reason: NumberPrompt::CombatDamage {
                    source,
                    recipient: obj(1),
                    index: 0,
                    of: 2,
                    left: 5,
                    lethal: None,
                },
            },
        );
        assert_eq!(action, PlayerAction::ChooseNumber(expected), "{why}");
    }
}

/// A trampler's damage divided among its blockers (CR 702.19b): what the
/// question calls lethal, within its bounds, so the rest goes past them. The
/// board would say otherwise here: this 5-toughness blocker is owed the 1 that
/// is left of its marked damage, and the last one's `min` holds.
#[test]
fn a_tramplers_share_is_what_the_question_calls_lethal() {
    use baylee_engine::choice::NumberPrompt;
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let v = view(
        0,
        &[20, 20],
        vec![permanent(obj(1), them, 5), permanent(obj(9), me, 8)],
    );
    for (min, max, lethal, expected, why) in [
        (0, 8, 1, 1, "lethal and no more, with the rest to send on"),
        (3, 5, 3, 3, "the last blocker's lethal, and 2 trample over"),
        (0, 2, 3, 2, "all there is, short of lethal"),
    ] {
        let action = HeuristicAgent::new(AIProfile::EXPERT).act(
            &v,
            &Pending::ChooseNumber {
                player: v.seat,
                min,
                max,
                reason: NumberPrompt::CombatDamage {
                    source: obj(9),
                    recipient: obj(1),
                    index: 0,
                    of: 2,
                    left: max,
                    lethal: Some(lethal),
                },
            },
        );
        assert_eq!(action, PlayerAction::ChooseNumber(expected), "{why}");
    }
}

/// Fury's targets: the opponent's creatures its 4 damage can finish,
/// the most valuable first, and not the 5/5 it cannot, which would
/// only take damage from one it can. With nothing it can finish, the
/// best of the opponent's takes it all; its own are never named.
#[test]
fn divided_damage_is_aimed_at_what_it_can_finish() {
    use baylee_cards_dsl::Effect;
    use baylee_engine::engine::DecisionContext;
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let effects = [Effect::DealDamageDivided {
        amount: baylee_cards_dsl::DivisionAmount::Fixed(4),
    }];
    let context = DecisionContext {
        effects: &effects,
        ..Default::default()
    };
    let aim = |battlefield: Vec<PublicObject>| {
        let v = view(0, &[20, 20], battlefield);
        let options = v.battlefield.iter().map(|o| o.id).collect();
        HeuristicAgent::new(AIProfile::EXPERT).act_with_context(
            &v,
            &Pending::ChooseTargets {
                player: v.seat,
                options,
                player_options: vec![],
                min: 0,
                max: 4,
                reason: baylee_engine::choice::TargetPrompt::Targets,
            },
            &context,
        )
    };
    let chosen = |objects| PlayerAction::ChooseTargets {
        objects,
        players: vec![],
    };
    assert_eq!(
        aim(vec![
            permanent(obj(4), me, 1),
            permanent(obj(1), them, 5),
            permanent(obj(2), them, 3),
            permanent(obj(3), them, 1),
        ]),
        chosen(vec![obj(2), obj(3)])
    );
    assert_eq!(
        aim(vec![permanent(obj(4), me, 1), permanent(obj(1), them, 5)]),
        chosen(vec![obj(1)])
    );
}

/// "Up to four targets" with nothing in the context to rank them by,
/// over eleven enemy creatures and one of this seat's. The fallback
/// takes every enemy it was offered, and it named all eleven where the
/// question allows four: the engine refused the answer as too many
/// (the trained AI's fuzzer on main 50050ff3, seeds 486 and 1931, with
/// Flying Men, Meloku and its Illusions across the table). Four
/// enemies, and never the seat's own creature.
#[test]
fn an_open_count_of_targets_is_held_to_its_maximum() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut battlefield: Vec<PublicObject> =
        (1..=11).map(|slot| permanent(obj(slot), them, 1)).collect();
    battlefield.push(permanent(obj(12), me, 2));
    let v = view(0, &[20, 20], battlefield);
    let pending = Pending::ChooseTargets {
        player: v.seat,
        options: v.battlefield.iter().map(|o| o.id).collect(),
        player_options: vec![],
        min: 0,
        max: 4,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let action = agent.act(&v, &pending);
    assert_eq!(pending.answer_fault(&action), None, "{action:?}");
    assert_eq!(
        agent.fallbacks(),
        0,
        "the picker's own answer, and not one refitted after it"
    );
    let PlayerAction::ChooseTargets { objects, players } = action else {
        panic!("a target question answered with targets")
    };
    assert_eq!(objects.len(), 4, "as many as the question allows");
    assert!(players.is_empty(), "no player was offered");
    assert!(!objects.contains(&obj(12)), "and none of the seat's own");
}

/// An answer that breaks its question is refitted to the nearest one
/// inside it, and counted. Each proposal below is one a picker could
/// build and the engine refuses (`Pending::answer_fault`); the refit
/// keeps the proposal's own choices in its own order and makes up a
/// shortfall from what the question offers, an opponent's first. The
/// count is shared with a clone, which is how a host that answers
/// through a copy of its seat's agent reads it.
#[test]
fn an_answer_that_breaks_its_question_is_refitted_and_counted() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), them, 1),
            permanent(obj(2), me, 1),
            permanent(obj(3), them, 1),
            permanent(obj(4), them, 1),
        ],
    );
    let targets = |min, max| Pending::ChooseTargets {
        player: v.seat,
        options: vec![obj(1), obj(2), obj(3), obj(4)],
        player_options: vec![me, them],
        min,
        max,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    let chosen = |objects: Vec<ObjectId>, players: Vec<PlayerId>| PlayerAction::ChooseTargets {
        objects,
        players,
    };
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let seated = agent.clone();
    let cases = [
        (
            targets(0, 2),
            chosen(vec![obj(4), obj(1), obj(3)], vec![them]),
            chosen(vec![obj(4), obj(1)], vec![]),
            "too many: the first two it ranked",
        ),
        (
            targets(3, 3),
            chosen(vec![obj(9), obj(3), obj(3)], vec![]),
            chosen(vec![obj(3), obj(1), obj(4)], vec![]),
            "one not offered, one named twice, and made up with the opponent's",
        ),
        (
            targets(4, 4),
            chosen(vec![], vec![]),
            chosen(vec![obj(1), obj(3), obj(4), obj(2)], vec![]),
            "the seat's own only once the opponent's are all named",
        ),
        (
            Pending::ChooseNumber {
                player: v.seat,
                min: 1,
                max: 3,
                reason: baylee_engine::choice::NumberPrompt::X,
            },
            PlayerAction::ChooseNumber(7),
            PlayerAction::ChooseNumber(3),
            "a number held to its range",
        ),
        (
            targets(1, 1),
            PlayerAction::YesNo(true),
            chosen(vec![obj(1)], vec![]),
            "an answer of the wrong kind: the least the question offers",
        ),
    ];
    for (at, (pending, proposal, expected, why)) in cases.into_iter().enumerate() {
        assert!(pending.answer_fault(&proposal).is_some(), "{why}: a fault");
        let answer = seated.held_to(&v, &pending, proposal);
        assert_eq!(answer, expected, "{why}");
        assert_eq!(pending.answer_fault(&answer), None, "{why}: taken");
        assert_eq!(agent.fallbacks(), at + 1, "{why}: counted, and shared");
    }
    let fine = chosen(vec![obj(3)], vec![]);
    assert_eq!(seated.held_to(&v, &targets(1, 1), fine.clone()), fine);
    assert_eq!(agent.fallbacks(), 5, "an answer inside its question is not");
}

/// A number below its range is raised to the minimum, and a zero-width
/// range answers its one value.
#[test]
fn a_number_under_its_range_is_raised_to_the_minimum() {
    let v = view(0, &[20, 20], vec![]);
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    for (min, max, said, expect) in [(2, 5, 0, 2), (3, 3, 9, 3), (0, 4, 4, 4)] {
        let pending = Pending::ChooseNumber {
            player: v.seat,
            min,
            max,
            reason: baylee_engine::choice::NumberPrompt::X,
        };
        let answer = agent.held_to(&v, &pending, PlayerAction::ChooseNumber(said));
        assert_eq!(answer, PlayerAction::ChooseNumber(expect), "{min}..{max}");
    }
}

/// A wrong-kind answer to "choose a player" falls to an opponent, never
/// the answering seat itself.
#[test]
fn a_wrong_kind_answer_to_choose_player_falls_to_an_opponent() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let v = view(0, &[20, 20], vec![]);
    let pending = Pending::ChoosePlayer {
        player: me,
        options: vec![me, them],
    };
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    let answer = agent.held_to(&v, &pending, PlayerAction::YesNo(true));
    assert_eq!(pending.answer_fault(&answer), None);
    assert_eq!(answer, PlayerAction::ChoosePlayer(them));
    assert_eq!(agent.fallbacks(), 1);
}

/// Every refit is counted, including one that lands on a no-op.
#[test]
fn each_refit_is_counted_once_and_an_answer_inside_its_question_is_not() {
    let v = view(0, &[20, 20], vec![]);
    let pending = Pending::ChooseNumber {
        player: v.seat,
        min: 1,
        max: 2,
        reason: baylee_engine::choice::NumberPrompt::X,
    };
    let agent = HeuristicAgent::new(AIProfile::EXPERT);
    agent.held_to(&v, &pending, PlayerAction::ChooseNumber(1));
    assert_eq!(agent.fallbacks(), 0);
    agent.held_to(&v, &pending, PlayerAction::ChooseNumber(9));
    agent.held_to(&v, &pending, PlayerAction::ChooseNumber(0));
    assert_eq!(agent.fallbacks(), 2);
}

#[test]
fn third_iteration_counter_sign_decides_which_team_to_target() {
    use baylee_cards_dsl::{Amount, CounterKind as Counter, Effect};
    use baylee_engine::engine::DecisionContext;
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), PlayerId::new(1), 6),
            permanent(obj(2), PlayerId::new(0), 4),
        ],
    );
    let pending = Pending::ChooseTargets {
        player: v.seat,
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    for (kind, expected) in [(Counter::P1P1, obj(2)), (Counter::M1M1, obj(1))] {
        let effects = [Effect::AddCounter {
            kind,
            amount: Amount::Fixed(1),
        }];
        let context = DecisionContext {
            effects: &effects,
            ..Default::default()
        };
        assert_eq!(
            HeuristicAgent::new(AIProfile::EXPERT).act_with_context(&v, &pending, &context),
            PlayerAction::ChooseTargets {
                objects: vec![expected],
                players: vec![]
            }
        );
    }
}

/// A Roaming Throne with ward {2} beside a plain 2/2, and one Plains.
///
/// The Throne is the better card to kill and the agent used to say so
/// and nothing else: material ranked it first, the ward countered the
/// removal, and the 2/2 that could have been exiled for free was still
/// there afterwards. Targets are chosen before mana is paid (CR 601.2),
/// so the seat has to cover the spell and the tax out of the same
/// untapped lands — with a third Plains it can, and then the bigger
/// threat is worth the toll again.
#[test]
fn removal_goes_around_a_ward_it_cannot_pay_and_through_one_it_can() {
    use baylee_cards_dsl::{Effect, Filter, TargetSpec};
    use baylee_engine::engine::DecisionContext;
    let throne = carded(
        permanent(obj(1), PlayerId::new(1), 4),
        "Roaming Throne",
        TypeSet::ARTIFACT.union(TypeSet::CREATURE),
    );
    let bear = permanent(obj(2), PlayerId::new(1), 2);
    let plains = |id| {
        let mut land = carded(permanent(id, PlayerId::new(0), 0), "Plains", TypeSet::LAND);
        land.subtypes
            .insert(baylee_core::generated::subtypes::land::PLAINS);
        land.power = None;
        land.toughness = None;
        land
    };
    let pending = Pending::ChooseTargets {
        player: PlayerId::new(0),
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    let effects = [Effect::Exile {
        target: TargetSpec::Object(&Filter::CREATURE),
    }];
    let swords = DecisionContext {
        effects: &effects,
        cost: Some(baylee_core::mana::ManaCost::parse("{W}")),
        ..Default::default()
    };

    let one = view(
        0,
        &[20, 20],
        vec![throne.clone(), bear.clone(), plains(obj(3))],
    );
    assert_eq!(
        agent().act_with_context(&one, &pending, &swords),
        PlayerAction::ChooseTargets {
            objects: vec![obj(2)],
            players: vec![]
        },
        "one Plains pays for the spell and not for ward {{2}}, so the \
         Throne is a card thrown away and the bear is a creature exiled"
    );

    // #214: ward is an ability, so it is the copied card's (CR 707.2) —
    // an Elf that became the Throne has it, and the Throne's own card
    // that became an Elf does not.
    let elf = carded(
        permanent(obj(1), PlayerId::new(1), 4),
        "Llanowar Elves",
        TypeSet::CREATURE,
    );
    for (copy, bear_it_is) in [
        (copying(elf, "Roaming Throne"), true),
        (copying(throne.clone(), "Llanowar Elves"), false),
    ] {
        let v = view(0, &[20, 20], vec![copy, bear.clone(), plains(obj(3))]);
        assert_eq!(
            agent().act_with_context(&v, &pending, &swords),
            PlayerAction::ChooseTargets {
                objects: vec![if bear_it_is { obj(2) } else { obj(1) }],
                players: vec![]
            },
            "ward was read off the card underneath the copy"
        );
    }

    let three = view(
        0,
        &[20, 20],
        vec![throne, bear, plains(obj(3)), plains(obj(4)), plains(obj(5))],
    );
    assert_eq!(
        agent().act_with_context(&three, &pending, &swords),
        PlayerAction::ChooseTargets {
            objects: vec![obj(1)],
            players: vec![]
        },
        "with the tax covered the bigger threat is worth {{2}} again"
    );
}

#[test]
fn life_ward_preserves_the_house_agents_life_reserve() {
    let pending = Pending::YesNo {
        player: PlayerId::new(0),
        prompt: YesNoPrompt::PayLife {
            amount: 7,
            permanent: None,
        },
        source: None,
    };
    for (life, pay) in [(20, true), (12, false), (7, false), (6, false)] {
        assert_eq!(
            agent().act(&view(0, &[life, 20], vec![]), &pending),
            PlayerAction::YesNo(pay)
        );
    }
}

/// Ward's question arrives at the caster as `YesNoPrompt::PayTax`, and
/// the agent used to answer it in the same arm as a kicker and an
/// offered draw: no, always. Declining a kicker costs nothing and
/// declining this counters the agent's own spell — with two untapped
/// lands sitting on the table.
///
/// What separates the two is not the prompt but what refusing it does,
/// which the resolving effect says out loud: ward's alternative counters
/// the spell, a Rhystic tax's gives an opponent a card. The second is
/// still declined here, because spare mana and needed mana look alike to
/// a stateless policy and a card is the cheaper of the two to give up.
#[test]
fn a_warded_spell_is_paid_for_instead_of_being_countered() {
    use baylee_cards_dsl::{Amount, Effect, PlayerRel};
    use baylee_engine::engine::DecisionContext;
    let mut forest = carded(
        permanent(obj(1), PlayerId::new(0), 0),
        "Forest",
        TypeSet::LAND,
    );
    forest
        .subtypes
        .insert(baylee_core::generated::subtypes::land::FOREST);
    let mut island = carded(
        permanent(obj(2), PlayerId::new(0), 0),
        "Island",
        TypeSet::LAND,
    );
    island
        .subtypes
        .insert(baylee_core::generated::subtypes::land::ISLAND);
    let pending = Pending::YesNo {
        player: PlayerId::new(0),
        prompt: YesNoPrompt::PayTax { mana: 2 },
        source: None,
    };
    let ward = [Effect::PlayerMayPayOr {
        player: PlayerRel::ControllerOfTarget,
        mana: Amount::Fixed(2),
        effect: &Effect::CounterTargetSpellOrAbility,
    }];
    let ward = DecisionContext {
        effects: &ward,
        ..Default::default()
    };

    let v = view(0, &[20, 20], vec![forest, island]);
    assert_eq!(
        agent().act_with_context(&v, &pending, &ward),
        PlayerAction::YesNo(true),
        "two untapped lands and the spell dies if the tax goes unpaid"
    );

    let bare = view(0, &[20, 20], vec![]);
    assert_eq!(
        agent().act_with_context(&bare, &pending, &ward),
        PlayerAction::YesNo(false),
        "nothing to tap, so promising the mana only spends the window"
    );

    let rhystic = [Effect::PlayerMayPayOr {
        player: PlayerRel::ControllerOfTarget,
        mana: Amount::Fixed(2),
        effect: &Effect::DrawCards {
            amount: Amount::Fixed(1),
        },
    }];
    let rhystic = DecisionContext {
        effects: &rhystic,
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(&v, &pending, &rhystic),
        PlayerAction::YesNo(false),
        "a tax that only draws them a card is not worth mana this policy \
         cannot tell it has to spare"
    );

    // Mystic Remora's cumulative upkeep: unpaid, the seat's own
    // enchantment is sacrificed, which is ward's trade from the other
    // side of the table.
    let upkeep = [Effect::PlayerMayPayOr {
        player: PlayerRel::You,
        mana: Amount::Fixed(2),
        effect: &Effect::SacrificeSelf,
    }];
    let upkeep = DecisionContext {
        effects: &upkeep,
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(&v, &pending, &upkeep),
        PlayerAction::YesNo(true),
        "the upkeep is paid while the lands cover it"
    );
    assert_eq!(
        agent().act_with_context(&bare, &pending, &upkeep),
        PlayerAction::YesNo(false),
        "and let go when they do not"
    );

    let mut with_spell = v.clone();
    with_spell.hand = vec![hand_card(10, "Llanowar Elves")];
    assert_eq!(
        agent().act_with_context(&with_spell, &pending, &upkeep),
        PlayerAction::YesNo(false),
        "upkeep that would consume all mana needed for a castable spell in hand is declined"
    );
}

#[test]
fn divided_damage_can_target_a_player_on_an_empty_battlefield() {
    use baylee_cards_dsl::{DivisionAmount, Effect};
    use baylee_engine::{choice::NumberPrompt, engine::DecisionContext};
    let v = view(0, &[20, 20], vec![]);
    let opponent = PlayerId::new(1);
    let ai = HeuristicAgent::new(AIProfile::EXPERT);
    let effects = [Effect::DealDamageDivided {
        amount: DivisionAmount::Fixed(4),
    }];
    let action = ai.act_with_context(
        &v,
        &Pending::ChooseTargets {
            player: v.seat,
            options: vec![],
            player_options: vec![v.seat, opponent],
            min: 0,
            max: 2,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        },
        &DecisionContext {
            effects: &effects,
            ..Default::default()
        },
    );
    assert_eq!(
        action,
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![opponent]
        }
    );
    for (target, expected) in [(opponent, 3), (v.seat, 1)] {
        assert_eq!(
            ai.act(
                &v,
                &Pending::ChooseNumber {
                    player: v.seat,
                    min: 1,
                    max: 3,
                    reason: NumberPrompt::DivideDamage {
                        target: baylee_core::ids::TargetRef::Player(target),
                        index: 0,
                        of: 2,
                        left: 4
                    },
                }
            ),
            PlayerAction::ChooseNumber(expected)
        );
    }
}

#[test]
fn large_life_payment_preserves_exact_price_and_reserve_without_overflow() {
    for (amount, life, pay) in [
        (65_536, 65_541, false),
        (65_536, 65_542, true),
        (2_147_483_647, i32::MAX, false),
        (u32::MAX, i32::MAX, false),
    ] {
        let pending = Pending::YesNo {
            player: PlayerId::new(0),
            prompt: YesNoPrompt::PayLife {
                amount,
                permanent: None,
            },
            source: None,
        };
        assert_eq!(
            agent().act(&view(0, &[life, 20], vec![]), &pending),
            PlayerAction::YesNo(pay)
        );
    }
}

#[test]
fn removal_and_fights_prefer_keyworded_threats_and_respect_indestructible() {
    use baylee_cards_dsl::{Effect, Filter, KeywordSet, TargetSlot, TargetSpec};
    use baylee_engine::engine::DecisionContext;

    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let vanilla = permanent(obj(1), them, 2);
    let mut threat = permanent(obj(2), them, 2);
    threat.keywords = KeywordSet::FLYING.union(KeywordSet::LIFELINK).bits();
    let v = view(0, &[20, 20], vec![vanilla, threat]);
    let exile = [Effect::Exile {
        target: TargetSpec::Object(&Filter::CREATURE),
    }];
    let pending = Pending::ChooseTargets {
        player: me,
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    assert_eq!(
        agent().act_with_context(
            &v,
            &pending,
            &DecisionContext {
                effects: &exile,
                ..Default::default()
            }
        ),
        PlayerAction::ChooseTargets {
            objects: vec![obj(2)],
            players: vec![],
        },
        "the flying lifelinker outranks the vanilla 2/2 with a lower ObjectId"
    );

    // Fight: an indestructible foe does not die to fight damage, so our 4/4
    // fights the mortal 3/3 instead of the indestructible 3/3.
    let fighter = permanent(obj(10), me, 4);
    let mut indest_foe = permanent(obj(1), them, 3);
    indest_foe.keywords = KeywordSet::INDESTRUCTIBLE.bits();
    let mortal_foe = permanent(obj(2), them, 3);
    let v = view(0, &[20, 20], vec![fighter, indest_foe, mortal_foe]);
    let fight_effects = [Effect::Fight {
        fighter: TargetSlot::First,
        foe: TargetSlot::Second,
    }];
    let first = [obj(10)];
    let foe_context = DecisionContext {
        effects: &fight_effects,
        first_targets: &first,
        second_instance: true,
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(&v, &pending, &foe_context),
        PlayerAction::ChooseTargets {
            objects: vec![obj(2)],
            players: vec![],
        },
        "a fight targets the mortal 3/3 rather than the indestructible 3/3"
    );
}

#[test]
fn with_second_and_third_target_chains_aim_each_slot_by_its_own_effect() {
    use baylee_cards_dsl::{Amount, Effect, KeywordSet, TargetSlot, TargetSpec};
    use baylee_engine::choice::TargetPrompt;
    use baylee_engine::engine::DecisionContext;
    static HELIX: &[Effect] = &[
        Effect::ReturnToHand {
            target: TargetSpec::Object(&baylee_cards_dsl::Filter::CREATURE),
        },
        Effect::WithSecondTarget(&[Effect::PumpTarget {
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(2),
            keywords: KeywordSet::EMPTY,
            duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
        }]),
    ];
    static ATTACH: &[Effect] = &[Effect::AttachSlot {
        object: TargetSlot::First,
        to: TargetSlot::Second,
        optional: false,
    }];

    let me = PlayerId::new(0);
    let them = PlayerId::new(1);
    let mine = permanent(obj(1), me, 2);
    let theirs = permanent(obj(2), them, 2);
    let v = view(0, &[20, 20], vec![mine, theirs]);
    let pending = Pending::ChooseTargets {
        player: me,
        options: vec![obj(1), obj(2)],
        player_options: vec![],
        min: 1,
        max: 1,
        reason: TargetPrompt::Targets,
    };
    // Aether Helix shape: bounce first target (-1), pump/help second target (+1).
    let first_ctx = DecisionContext {
        effects: HELIX,
        second_instance: false,
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(&v, &pending, &first_ctx),
        PlayerAction::ChooseTargets {
            objects: vec![obj(2)],
            players: vec![],
        },
        "first slot bounces the opponent's creature without second-slot pump polluting it"
    );
    let second_ctx = DecisionContext {
        effects: HELIX,
        second_instance: true,
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(&v, &pending, &second_ctx),
        PlayerAction::ChooseTargets {
            objects: vec![obj(1)],
            players: vec![],
        },
        "second slot unwraps WithSecondTarget and pumps our own creature"
    );

    // AttachSlot targeting our creature in the second slot aims at our creature.
    let attach_ctx = DecisionContext {
        effects: ATTACH,
        second_instance: true,
        ..Default::default()
    };
    assert_eq!(
        agent().act_with_context(&v, &pending, &attach_ctx),
        PlayerAction::ChooseTargets {
            objects: vec![obj(1)],
            players: vec![],
        },
        "AttachSlot destination aims at our own creature"
    );
}

/// "Any number of target players": everybody the effect is good for, and
/// everybody it is bad for, but never the other side as well. A number the
/// card fixes is filled up from the table.
#[test]
fn several_target_players_are_named_by_side() {
    use baylee_cards_dsl::{Amount, Effect, Filter, PlayerRel, ZoneSel, effect::Find};
    let seats = |ids: &[u8]| -> Vec<PlayerId> { ids.iter().map(|id| PlayerId::new(*id)).collect() };
    let v = view(0, &[20, 20, 20, 20], vec![]);
    let harm: &[Effect] = &[
        Effect::DiscardForPlayers {
            who: PlayerRel::Chosen,
            count: 3,
        },
        Effect::LoseLife {
            amount: Amount::Fixed(3),
            target: PlayerRel::Chosen,
        },
    ];
    let good: &[Effect] = &[Effect::GainLifeFor {
        amount: Amount::Fixed(6),
        who: PlayerRel::Chosen,
    }];
    let find: &[Effect] = &[Effect::ForEachPlayer {
        players: PlayerRel::Chosen,
        effects: &[Effect::SearchLibraryOf {
            library: PlayerRel::EventPlayer,
            owner_searches: true,
            filter: &Filter::Any,
            mana_value: None,
            finds: &[Find::HAND],
            optional: false,
        }],
    }];
    let named = |effects: &'static [Effect], offered: &[u8], min, max| {
        let pending = Pending::ChooseTargets {
            player: v.seat,
            options: vec![],
            player_options: seats(offered),
            min,
            max,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects,
            ..Default::default()
        };
        let answer = agent().act_with_context(&v, &pending, &context);
        assert_eq!(pending.answer_fault(&answer), None, "{answer:?} is taken");
        let PlayerAction::ChooseTargets { objects, players } = answer else {
            panic!("a target answer, not {answer:?}");
        };
        assert_eq!(objects, vec![]);
        players
    };
    // "Where X is the number of creatures those opponents control": every
    // one of them counts for this seat.
    let counted: &[Effect] = &[Effect::GainLife {
        amount: Amount::CountOf {
            filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]),
            zone: ZoneSel::Battlefield,
        },
    }];
    assert_eq!(named(counted, &[1, 2, 3], 0, 3), seats(&[1, 2, 3]));
    assert_eq!(named(harm, &[1, 2, 3], 0, 3), seats(&[1, 2, 3]));
    assert_eq!(named(harm, &[0, 1, 2, 3], 0, 4), seats(&[1, 2, 3]));
    assert_eq!(named(good, &[0, 1, 2, 3], 0, 4), seats(&[0]));
    let two = named(good, &[0, 1, 2, 3], 2, 2);
    assert_eq!((two.len(), two[0]), (2, PlayerId::new(0)));
    assert_eq!(named(find, &[0, 1, 2, 3], 2, 2).len(), 2);
}

/// A divided total that is counted: the seat reads it off the view, and
/// names what so much damage finishes.
#[test]
fn a_counted_division_finishes_what_its_total_reaches() {
    use baylee_cards_dsl::{Amount, DivisionAmount, Effect, Filter, TypeSet};
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut source = permanent(obj(9), me, 5);
    source.counters = vec![CounterEntry {
        kind: CounterKind::Charge,
        count: 3,
    }];
    let v = view(
        0,
        &[20, 20],
        vec![
            source,
            permanent(obj(1), them, 2),
            permanent(obj(2), them, 3),
            permanent(obj(3), them, 9),
        ],
    );
    let power: &[Effect] = &[Effect::DealDamageDivided {
        amount: DivisionAmount::Counted(&Amount::GreatestPowerAmong(&Filter::And(&[
            Filter::HasType(TypeSet::CREATURE),
            Filter::ControlledByYou,
        ]))),
    }];
    let charges: &[Effect] = &[Effect::DealDamageDivided {
        amount: DivisionAmount::Counted(&Amount::CountersOnSource(
            baylee_cards_dsl::CounterKind::Charge,
        )),
    }];
    let named = |effects: &'static [Effect], max| {
        let pending = Pending::ChooseTargets {
            player: v.seat,
            options: vec![obj(1), obj(2), obj(3), obj(9)],
            player_options: vec![],
            min: 0,
            max,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects,
            source: Some(obj(9)),
            ..Default::default()
        };
        let answer = agent().act_with_context(&v, &pending, &context);
        assert_eq!(pending.answer_fault(&answer), None, "{answer:?} is taken");
        match answer {
            PlayerAction::ChooseTargets {
                mut objects,
                players,
            } if players.is_empty() => {
                objects.sort_unstable();
                objects
            }
            other => panic!("creatures alone are offered, not {other:?}"),
        }
    };
    assert_eq!(
        named(power, 4),
        vec![obj(1), obj(2)],
        "5 finish the 2 and the 3"
    );
    assert_eq!(
        named(charges, 3),
        vec![obj(2)],
        "3 finish the best they can"
    );
}

/// "Put a counter on each creature target player controls": a +1/+1 counter
/// is for this seat's team, a -1/-1 counter for the opponent's.
#[test]
fn counters_on_a_players_creatures_choose_the_player_by_their_sign() {
    use baylee_cards_dsl::{Amount, CounterKind, Effect, Filter, PlayerRel};
    const fn on_theirs(kind: CounterKind) -> [Effect; 1] {
        [Effect::AddCounterFilter {
            filter: &Filter::And(&[Filter::CREATURE, Filter::ControlledBy(PlayerRel::Chosen)]),
            kind,
            amount: Amount::Fixed(1),
        }]
    }
    static GROW: &[Effect] = &on_theirs(CounterKind::P1P1);
    static SHRINK: &[Effect] = &on_theirs(CounterKind::M1M1);
    let v = view(0, &[20, 20], vec![]);
    for (effects, player) in [(GROW, 0), (SHRINK, 1)] {
        let pending = Pending::ChooseTargets {
            player: v.seat,
            options: vec![],
            player_options: vec![PlayerId::new(0), PlayerId::new(1)],
            min: 1,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects,
            ..Default::default()
        };
        assert_eq!(
            agent().act_with_context(&v, &pending, &context),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: vec![PlayerId::new(player)],
            }
        );
    }
}

/// "Counter up to two target spells": the opponents' spells, as many as there
/// are up to the two, and never this seat's own.
#[test]
fn a_counter_of_several_spells_names_the_other_side() {
    use baylee_cards_dsl::Effect;
    static COUNTER: &[Effect] = &[Effect::CounterTargetSpell];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    for (theirs, named) in [(vec![2, 3], vec![2, 3]), (vec![2], vec![2])] {
        let mut v = view(0, &[20, 20], vec![]);
        let spell = |id: u32, controller| {
            let mut spell = permanent(obj(id), controller, 4);
            spell.stack_item = Some(baylee_view::StackItem::Spell);
            spell
        };
        v.stack = std::iter::once(spell(1, me))
            .chain(theirs.iter().map(|&id| spell(id, them)))
            .collect();
        let pending = Pending::ChooseTargets {
            player: v.seat,
            options: v.stack.iter().map(|o| o.id).collect(),
            player_options: vec![],
            min: 0,
            max: 2,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects: COUNTER,
            ..Default::default()
        };
        let PlayerAction::ChooseTargets {
            mut objects,
            players,
        } = agent().act_with_context(&v, &pending, &context)
        else {
            panic!("a target answer")
        };
        objects.sort_unstable();
        assert_eq!(objects, named.iter().map(|&id| obj(id)).collect::<Vec<_>>());
        assert_eq!(players, vec![]);
    }
}

/// "Two target players exchange life totals": this seat for the best total
/// across the table where that is a gain, two others where it would lose, and
/// the measure an activation is taken by says the same.
#[test]
fn an_exchange_of_life_totals_is_made_where_it_gains() {
    use baylee_cards_dsl::Effect;
    static EXCHANGE: &[Effect] = &[Effect::TargetPlayersExchangeLifeTotals];
    for (lives, named, gains) in [
        ([4, 11, 30], [0, 2], true),
        ([30, 11, 4], [1, 2], false),
        ([4, 30, 11], [0, 1], true),
    ] {
        let v = view(0, &lives, vec![]);
        let players: Vec<PlayerId> = (0..3).map(PlayerId::new).collect();
        let pending = Pending::ChooseTargets {
            player: v.seat,
            options: vec![],
            player_options: players,
            min: 2,
            max: 2,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects: EXCHANGE,
            source: Some(obj(9)),
            ..Default::default()
        };
        assert_eq!(
            agent().act_with_context(&v, &pending, &context),
            PlayerAction::ChooseTargets {
                objects: vec![],
                players: named.map(PlayerId::new).to_vec(),
            },
            "{lives:?}"
        );
        let worth = agent().effects_worth(
            &v,
            crate::worth::Origin::of(&v, obj(9)),
            EXCHANGE,
            crate::worth::Aim::Player(PlayerId::new(0)),
            0,
        );
        assert_eq!(worth.map(|worth| worth > 0), Some(gains), "{lives:?}");
    }
}

/// "Exchange control of two target permanents that share a card type", named
/// one at a time (CR 601.2c): the best of theirs for the least of this seat's
/// own that can go for it, whichever of the two is asked for first, and
/// never two of one player, which exchanges nothing (CR 701.12b).
#[test]
fn an_exchange_of_control_names_the_best_pair() {
    use baylee_cards_dsl::Effect;
    static EXCHANGE: &[Effect] = &[Effect::ExchangeControl];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut relic = permanent(obj(6), me, 0);
    relic.types = TypeSet::ARTIFACT;
    relic.power = None;
    relic.toughness = None;
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), me, 1),
            permanent(obj(2), me, 6),
            permanent(obj(3), them, 2),
            permanent(obj(4), them, 5),
            relic,
        ],
    );
    let asked = |options: &[u32], first: &[ObjectId]| {
        let pending = Pending::ChooseTargets {
            player: v.seat,
            options: options.iter().map(|&id| obj(id)).collect(),
            player_options: vec![],
            min: 1,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects: EXCHANGE,
            source: Some(obj(9)),
            first_targets: first,
            ..Default::default()
        };
        let action = agent().act_with_context(&v, &pending, &context);
        let PlayerAction::ChooseTargets { objects, players } = action else {
            panic!("a target answer")
        };
        assert!(players.is_empty());
        objects
    };
    let first = asked(&[1, 2, 3, 4, 6], &[]);
    assert!(
        first == [obj(1)] || first == [obj(4)],
        "one side of the best exchange: {first:?}"
    );
    assert_eq!(asked(&[2, 3, 4], &[obj(1)]), [obj(4)]);
    assert_eq!(asked(&[1, 2, 3], &[obj(4)]), [obj(1)]);
}

/// "Return two target creatures controlled by different players": theirs by
/// choice, and the cheapest of its own where the second has to be one. A
/// second target that does not have to be named is not.
#[test]
fn a_second_related_target_costs_the_least() {
    use baylee_cards_dsl::{Effect, Filter, TargetSpec};
    static BOUNCE: &[Effect] = &[Effect::ReturnToHand {
        target: TargetSpec::Object(&Filter::CREATURE),
    }];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), me, 6),
            permanent(obj(2), me, 1),
            permanent(obj(3), them, 5),
        ],
    );
    for (options, first, min, named) in [
        (&[1, 2, 3][..], &[][..], 1, &[3][..]),
        (&[1, 2], &[obj(3)], 1, &[2]),
        (&[1, 2], &[obj(3)], 0, &[]),
    ] {
        let pending = Pending::ChooseTargets {
            player: v.seat,
            options: options.iter().map(|&id| obj(id)).collect(),
            player_options: vec![],
            min,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects: BOUNCE,
            source: Some(obj(9)),
            first_targets: first,
            ..Default::default()
        };
        assert_eq!(
            agent().act_with_context(&v, &pending, &context),
            PlayerAction::ChooseTargets {
                objects: named.iter().map(|&id| obj(id)).collect(),
                players: vec![],
            },
            "{options:?} after {first:?}, at least {min}"
        );
    }
}

/// "You may exchange control of …", asked as it resolves: taken where what
/// comes over is worth what goes, whichever of the two was named first.
#[test]
fn an_optional_exchange_is_taken_where_it_pays() {
    use baylee_cards_dsl::Effect;
    use baylee_core::ids::{DamageSourceRef, TargetRef};
    static EXCHANGE: &[Effect] = &[Effect::MayDo {
        effects: &[Effect::ExchangeControl],
    }];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    for (mine, theirs, taken) in [(1, 5, true), (5, 1, false)] {
        for mine_first in [true, false] {
            let mut item = permanent(obj(8), me, 0);
            item.stack_item = Some(baylee_view::StackItem::Spell);
            let mut named = [obj(1), obj(2)];
            if !mine_first {
                named.reverse();
            }
            item.targets = named
                .map(|object| TargetRef::Object(DamageSourceRef { object, version: 0 }))
                .to_vec();
            let mut v = view(
                0,
                &[20, 20],
                vec![permanent(obj(1), me, mine), permanent(obj(2), them, theirs)],
            );
            v.stack = vec![item];
            let context = baylee_engine::engine::DecisionContext {
                effects: EXCHANGE,
                source: Some(obj(8)),
                ..Default::default()
            };
            assert_eq!(
                agent().may_do(&v, None, &context),
                taken,
                "{mine} for {theirs}, mine first: {mine_first}"
            );
        }
    }
}

/// "Prevent the next 5 damage … divided as you choose": the creature a share
/// saves in combat gets that share, this seat's life the damage still coming,
/// and nobody across the table anything. With nothing in danger the shield is
/// this seat's own and worth nothing.
#[test]
fn a_divided_prevention_goes_where_it_saves() {
    use baylee_cards_dsl::{DivisionAmount, Effect};
    use baylee_core::ids::TargetRef;
    use baylee_engine::choice::NumberPrompt;
    static PREVENTS: &[Effect] = &[Effect::PreventDamageDivided {
        amount: DivisionAmount::Fixed(5),
    }];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let mut v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), me, 3),
            permanent(obj(2), me, 6),
            permanent(obj(3), them, 4),
            permanent(obj(4), them, 2),
        ],
    );
    let context = baylee_engine::engine::DecisionContext {
        effects: PREVENTS,
        source: Some(obj(9)),
        ..Default::default()
    };
    let targets = Pending::ChooseTargets {
        player: v.seat,
        options: [1, 2, 3, 4].map(obj).to_vec(),
        player_options: vec![me, them],
        min: 0,
        max: 5,
        reason: baylee_engine::choice::TargetPrompt::Targets,
    };
    assert_eq!(
        agent().act_with_context(&v, &targets, &context),
        PlayerAction::ChooseTargets {
            objects: vec![],
            players: vec![me]
        },
        "nothing is in danger"
    );
    assert_eq!(agent().divided_prevention_worth(&v, 5), 0);

    // The 4/4 is blocked by the 3/3, and the 2/2 comes through.
    v.step = baylee_view::Step::DeclareBlockers;
    v.combat.attackers = [(3, true), (4, false)]
        .map(|(id, blocked)| baylee_view::AttackerView {
            creature: obj(id),
            defending: Defender::Player(me),
            blocked,
        })
        .to_vec();
    v.combat.blockers.push(baylee_view::BlockerView {
        blocker: obj(1),
        attacker: obj(3),
    });
    assert_eq!(
        agent().act_with_context(&v, &targets, &context),
        PlayerAction::ChooseTargets {
            objects: vec![obj(1)],
            players: vec![me]
        }
    );
    assert!(agent().divided_prevention_worth(&v, 5) > 0);
    let creature = TargetRef::Object(baylee_core::ids::DamageSourceRef {
        object: obj(1),
        version: 0,
    });
    for (target, share, why) in [
        (creature, 2, "4 damage to a toughness of 3"),
        (TargetRef::Player(me), 2, "the attacker nobody blocks"),
    ] {
        let asked = Pending::ChooseNumber {
            player: v.seat,
            min: 1,
            max: 4,
            reason: NumberPrompt::DivideDamage {
                target,
                index: 0,
                of: 2,
                left: 5,
            },
        };
        assert_eq!(
            agent().act_with_context(&v, &asked, &context),
            PlayerAction::ChooseNumber(share),
            "{why}"
        );
    }
}

/// A creature of its own that an opponent's ability takes is the least it
/// has ("target creature of an opponent's choice they control"), and the one
/// sent into a bout against a creature already named is the one it goes best
/// for.
#[test]
fn a_target_named_for_an_opponent_is_the_least_they_can_take() {
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), me, 5),
            permanent(obj(2), me, 1),
            permanent(obj(3), me, 3),
            permanent(obj(4), them, 2),
        ],
    );
    let asked = |name: &str, first: &[ObjectId]| {
        let card = baylee_cards::decks::by_name(name).expect("the card is in the pool");
        let (index, effects) = baylee_cards::by_index(card)
            .expect("a card")
            .abilities_for_face(0)
            .iter()
            .enumerate()
            .find_map(|(index, ability)| match ability {
                AbilityDef::Activated { effects, .. } => Some((index, *effects)),
                _ => None,
            })
            .expect("an activated ability");
        let pending = Pending::ChooseTargets {
            player: me,
            options: vec![obj(1), obj(2), obj(3)],
            player_options: vec![],
            min: 1,
            max: 1,
            reason: baylee_engine::choice::TargetPrompt::Targets,
        };
        let context = baylee_engine::engine::DecisionContext {
            effects,
            source: Some(obj(9)),
            actor: Some(them),
            printed: baylee_engine::object::PrintedFace::new(card, 0),
            ability_index: Some(u32::try_from(index).expect("a small index")),
            second_instance: !first.is_empty(),
            first_targets: first,
            ..Default::default()
        };
        let PlayerAction::ChooseTargets { objects, .. } =
            agent().act_with_context(&v, &pending, &context)
        else {
            panic!("a target answer")
        };
        objects
    };
    assert_eq!(asked("Preacher", &[]), [obj(2)], "the 1/1 is given up");
    assert_eq!(
        asked("Arena", &[obj(4)]),
        [obj(1)],
        "the 5/5 kills the 2/2 and lives"
    );
}

/// An ability whose target an opponent offers is worth the least of what the
/// best opponent has.
#[test]
fn a_target_this_seat_does_not_name_is_not_worth_its_best() {
    use baylee_cards_dsl::{Effect, Filter, TargetReq, TargetSpec};
    const CREATURES: TargetSpec = TargetSpec::Object(&Filter::CREATURE);
    static DESTROY: &[Effect] = &[Effect::destroy(CREATURES)];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    let v = view(
        0,
        &[20, 20],
        vec![
            permanent(obj(1), me, 3),
            permanent(obj(2), them, 5),
            permanent(obj(3), them, 1),
        ],
    );
    let origin = crate::worth::Origin {
        id: obj(9),
        object: None,
    };
    let worth = |req: TargetReq| {
        agent()
            .aimed_by_another(&v, origin, DESTROY, &req, 0)
            .map(|aimed| aimed.expect("a readable effect").0)
    };
    let alone = |id: u32| {
        agent()
            .effects_worth(&v, origin, DESTROY, crate::worth::Aim::Object(obj(id)), 0)
            .expect("a readable effect")
    };
    assert_eq!(worth(TargetReq::one(CREATURES)), None);
    let (big, small) = (alone(2), alone(3));
    assert!(small > 0 && big > small, "{big} {small}");
    let theirs = TargetSpec::ObjectOfEventPlayer(&Filter::CREATURE);
    assert_eq!(
        worth(TargetReq::one(theirs).chosen_by_opponent()),
        Some(small)
    );
}

/// Which of its two creatures an opponent's spell harms is the one it can
/// spare; its own spell harms the better of an opponent's two.
#[test]
fn one_of_two_targets_is_named_for_what_happens_to_each() {
    use baylee_cards_dsl::{ChooseMove, ChooseZone, Effect, Filter, PlayerRel, TargetSpec};
    static ONE_DIES: &[Effect] = &[Effect::RememberTargetsThen {
        then: &[Effect::ChooseCardEx {
            chooser: PlayerRel::ControllerOfTarget,
            zone: ChooseZone::Remembered,
            filter: &Filter::Any,
            min: 1,
            max: Amount::Fixed(1),
            reveal_chosen: false,
            movement: ChooseMove::None,
            not_chosen_movement: ChooseMove::None,
            then: &[Effect::DealDamage {
                target: TargetSpec::EventObject,
                amount: Amount::Fixed(5),
            }],
            for_unchosen: &[],
        }],
    }];
    let (me, them) = (PlayerId::new(0), PlayerId::new(1));
    for (whose, expected) in [(me, obj(2)), (them, obj(1))] {
        let v = view(
            0,
            &[20, 20],
            vec![permanent(obj(1), whose, 5), permanent(obj(2), whose, 1)],
        );
        let context = baylee_engine::engine::DecisionContext {
            effects: ONE_DIES,
            source: Some(obj(9)),
            ..Default::default()
        };
        let asked = Pending::ChooseCards {
            player: me,
            options: vec![obj(1), obj(2)],
            min: 1,
            max: 1,
            prompt: baylee_engine::choice::ChoicePrompt::Generic,
            total: None,
        };
        assert_eq!(
            agent().act_with_context(&v, &asked, &context),
            PlayerAction::ChooseObjects {
                objects: vec![expected]
            }
        );
    }
}
