use super::*;

#[test]
fn a_nonmana_paid_reward_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::PlayerMayPayCostThen {
        player: PlayerRel::You,
        cost: &crate::CostPart::SacrificeSelf,
        effect: &Effect::DrawCards {
            amount: Amount::Fixed(2),
        },
    }];
    let mut seen = 0;
    let mut reward_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        reward_seen |= matches!(effect, Effect::DrawCards { .. });
    });
    assert_eq!(seen, 2);
    assert!(reward_seen);
}

#[test]
fn destruction_followup_instructions_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::DestroyAllThenForEachDestroyed {
        filter: &Filter::LAND,
        no_regen: false,
        effects: &[Effect::SacrificeSelf],
    }];
    let mut seen = 0;
    let mut consequence_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        consequence_seen |= matches!(effect, Effect::SacrificeSelf);
    });
    assert_eq!(seen, 2);
    assert!(consequence_seen);
}

#[test]
fn life_payment_outcomes_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::PlayerMayPayLifeOr {
            player: PlayerRel::ControllerOfTarget,
            life: Amount::SourcePower,
            effect: &Effect::CounterTargetSpellOrAbility,
        },
        Effect::PlayerMayPayLifeThen {
            player: PlayerRel::You,
            life: Amount::EventPower,
            effects: &[Effect::AddCounter {
                kind: CounterKind::P1P1,
                amount: Amount::EventPower,
            }],
        },
    ];
    let mut seen = 0;
    let mut counter_seen = false;
    let mut reward_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        counter_seen |= matches!(effect, Effect::CounterTargetSpellOrAbility);
        reward_seen |= matches!(effect, Effect::AddCounter { .. });
    });
    assert_eq!(seen, 4);
    assert!(counter_seen && reward_seen);
}

#[test]
fn any_player_life_payment_fallback_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::AnyPlayerMayPayLifeOr {
        life: 5,
        effects: &[Effect::DiscardRandom {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
        }],
    }];
    let mut seen = 0;
    let mut fallback_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        fallback_seen |= matches!(effect, Effect::DiscardRandom { .. });
    });
    assert_eq!(seen, 2);
    assert!(fallback_seen);
}

/// Crystal Rod's life gain sits behind the payment, and a pool walk has
/// to find it there.
#[test]
fn a_price_paid_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::PlayerMayPayThen {
        player: PlayerRel::You,
        mana: Amount::Fixed(1),
        effects: &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
    }];
    let mut seen = 0;
    let mut gain_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        gain_seen |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 2);
    assert!(gain_seen);
}

/// Phantasmal Forces' sacrifice and Farmstead's life gain sit behind a
/// coloured price, one on each answer, and a pool walk has to find both.
#[test]
fn a_coloured_price_body_is_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::PlayerMayPayManaOr {
            player: PlayerRel::You,
            cost: baylee_core::mana!("{U}"),
            effect: &Effect::SacrificeSelf,
        },
        Effect::PlayerMayPayManaThen {
            player: PlayerRel::You,
            cost: baylee_core::mana!("{W}{W}"),
            effects: &[Effect::GainLife {
                amount: Amount::Fixed(1),
            }],
        },
    ];
    let mut seen = 0;
    let (mut sacrifice_seen, mut gain_seen) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        sacrifice_seen |= matches!(effect, Effect::SacrificeSelf);
        gain_seen |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 4);
    assert!(sacrifice_seen && gain_seen);
}

/// Nissa, Resurgent Animist's reveal sits inside
/// `IfResolvedTimesThisTurn`, and a pool walk has to find it there.
#[test]
fn the_nth_resolution_branch_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::IfResolvedTimesThisTurn {
        times: 2,
        then: &[Effect::RevealUntil {
            filter: &crate::Filter::Any,
            found: SearchDest::Hand,
        }],
    }];
    let mut seen = 0;
    let mut reveal_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        reveal_seen |= matches!(effect, Effect::RevealUntil { .. });
    });
    assert_eq!(seen, 2);
    assert!(reveal_seen);
}

/// Each of the nth-resolution effects is walked.
#[test]
fn nth_resolution_effects_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::NthResolutionThisTurn {
        effects: &[Effect::gain_life(4), Effect::draw(1)],
    }];
    let mut seen = 0;
    let mut draw_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        draw_seen |= matches!(effect, Effect::DrawCards { .. });
    });
    assert_eq!(seen, 3);
    assert!(draw_seen);
}

/// "Destroy that creature at the beginning of the next end step" (Stone
/// Giant) carries the delayed trigger's effects, and the walk goes into
/// them.
#[test]
fn at_next_end_step_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::AtNextEndStep {
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::Destroy { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

/// A coin flip's two branches (the Arabian Nights coin flips) and "when
/// that creature dies this turn" (Sandals of Abdallah) carry effects, and
/// the walk goes into each.
#[test]
fn flip_coin_and_dies_this_turn_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::FlipCoin {
            won: &[Effect::draw(1)],
            lost: &[Effect::SacrificeSelf],
        },
        Effect::WhenTargetDiesThisTurn {
            effects: &[Effect::destroy(TargetSpec::ThisObject)],
        },
    ];
    let mut seen = 0;
    let (mut drew, mut sacrificed, mut destroyed) = (false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        sacrificed |= matches!(effect, Effect::SacrificeSelf);
        destroyed |= matches!(effect, Effect::Destroy { .. });
    });
    assert_eq!(seen, 5);
    assert!(drew && sacrificed && destroyed);
}

/// "If you sacrifice an Island this way, this creature deals 3 damage to
/// you" (Serendib Djinn) is a body the walk goes into.
#[test]
fn sacrifice_one_then_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::SacrificeOneThen {
        filter: &crate::Filter::LAND,
        if_it_was: &crate::Filter::LAND,
        then: &[Effect::draw(1)],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::DrawCards { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

#[test]
fn linked_counter_cleanup_body_is_visited() {
    let effects = &[Effect::ScheduleLinkedCounterCleanup {
        kind: crate::counters::MIRE,
        effects: &[Effect::CleanLinkedCounters {
            kind: crate::counters::MIRE,
        }],
    }];
    let mut seen = 0;
    let mut found = false;
    Effect::walk(effects, &mut seen, &mut |effect| {
        found |= matches!(effect, Effect::CleanLinkedCounters { .. });
    });
    assert_eq!(seen, 2);
    assert!(found);
}

/// "Destroy that creature at end of combat" (Cockatrice) carries the
/// delayed trigger's effects, and the walk goes into them.
#[test]
fn at_end_of_combat_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::AtEndOfCombat {
        about: TargetSpec::EventObject,
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::Destroy { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

/// Dragon Whelp's "if this ability has been activated four or more
/// times this turn" carries the delayed sacrifice, and the walk reaches
/// it through both carriers.
#[test]
fn activated_at_least_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::IfActivatedThisTurnAtLeast {
        n: 4,
        then: &[Effect::AtNextEndStep {
            effects: &[Effect::SacrificeObject {
                target: TargetSpec::EventObject,
            }],
        }],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::SacrificeObject { .. });
    });
    assert_eq!(seen, 3);
    assert!(body_seen);
}

/// "You may …. Do this only once each turn." carries its body the way
/// `MayDo` does, and the walk goes into it.
#[test]
fn once_each_turn_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::MayDoOnceEachTurn {
        effects: &[Effect::GraveyardToBattlefield {
            target: TargetSpec::EventObject,
            owner_control: false,
            counters: None,
        }],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::GraveyardToBattlefield { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

/// "Choose a creature you control. It …" carries what happens to the
/// chosen one the way a one-branch conditional does, and the walk goes
/// into it.
#[test]
fn chosen_permanent_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::ChooseYoursThen {
        filter: &crate::Filter::CREATURE,
        then: &[Effect::draw(1)],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::DrawCards { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

/// "… if it's [filter]" carries its effects the way the other one-branch
/// conditionals do, and the walk goes into them.
#[test]
fn if_event_object_matches_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::AtNextEndStep {
        effects: &[Effect::IfEventObjectMatches {
            filter: &crate::Filter::AttackedThisTurn,
            then: &[Effect::destroy(TargetSpec::EventObject)],
        }],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::Destroy { .. });
    });
    assert_eq!(seen, 3);
    assert!(body_seen);
}

#[test]
fn what_enters_with_counters_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::EntersWith {
        filter: &crate::Filter::CREATURE,
        kind: crate::CounterKind::P1P1,
        amount: crate::Amount::Fixed(2),
        effects: &[Effect::Exile {
            target: TargetSpec::Object(&crate::Filter::NONLAND),
        }],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::Exile { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

#[test]
fn if_target_matches_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::IfTargetMatches {
        filter: &crate::Filter::CmcAtMostColorsSpent,
        then: &[Effect::Exile {
            target: TargetSpec::Object(&crate::Filter::NONLAND),
        }],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::Exile { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

#[test]
fn poison_or_combat_damage_attacks_and_exile_graveyard_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::PlayerMayGetPoisonOr {
            player: crate::PlayerRel::EachOpponent,
            poison: crate::Amount::Fixed(1),
            effect: &Effect::draw(1),
        },
        Effect::WheneverOneOrMoreDealCombatDamageToPlayerThisTurn {
            filter: &crate::Filter::CREATURE,
            effects: &[Effect::LoseHalfLife {
                player: crate::PlayerRel::DamagedPlayer,
            }],
        },
        Effect::WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn {
            effects: &[Effect::TapEventObject],
        },
        Effect::MayExileFromYourGraveyardThen {
            count: 3,
            filter: &crate::Filter::Any,
            then: &[Effect::BecomePrepared],
        },
    ];
    let mut seen = 0;
    let (mut drew, mut halved, mut tapped, mut prepared) = (false, false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        halved |= matches!(effect, Effect::LoseHalfLife { .. });
        tapped |= matches!(effect, Effect::TapEventObject);
        prepared |= matches!(effect, Effect::BecomePrepared);
    });
    assert_eq!(seen, 8);
    assert!(drew && halved && tapped && prepared);
}

use crate::ability::Trigger;
use crate::static_ability::{Duration, Layer, Modifier};

/// Every verb is the literal it replaces.
///
/// A verb is only worth having if adopting it is free, and "free" here
/// means the same `Effect` value and not a near-enough one. There was no
/// test of this shape for `Effect::mana` either, which has 219 uses.
#[test]
fn a_verb_is_the_literal_it_replaces() {
    assert_eq!(
        Effect::draw(3),
        Effect::DrawCards {
            amount: Amount::Fixed(3)
        }
    );
    assert_eq!(
        Effect::scry(2),
        Effect::Scry {
            amount: Amount::Fixed(2)
        }
    );
    assert_eq!(
        Effect::surveil(1),
        Effect::Surveil {
            amount: Amount::Fixed(1)
        }
    );
    assert_eq!(
        Effect::gain_life(4),
        Effect::GainLife {
            amount: Amount::Fixed(4)
        }
    );

    let target = TargetSpec::Object(&Filter::CREATURE);
    assert_eq!(
        Effect::destroy(target),
        Effect::Destroy {
            target,
            no_regen: false
        }
    );
    assert_eq!(Effect::exile(target), Effect::Exile { target });
    assert_eq!(
        Effect::blink_to_owner(target),
        Effect::Blink {
            target,
            owner_control: true
        }
    );
    assert_eq!(
        Effect::blink_to_you(target),
        Effect::Blink {
            target,
            owner_control: false
        }
    );
    assert_eq!(Effect::bounce(target), Effect::ReturnToHand { target });
}

/// `Effect::continuous` derives the layer, and derives the one the
/// seventy-nine effects in the pool already state.
#[test]
fn a_continuous_effect_derives_its_own_layer() {
    assert_eq!(
        Effect::continuous(
            &Filter::This,
            Modifier::ModifyPT(1, 1),
            Duration::UntilEndOfTurn,
        ),
        Effect::CreateContinuousEffect {
            layer: Layer::PtModify,
            filter: &Filter::This,
            modifier: Modifier::ModifyPT(1, 1),
            duration: Duration::UntilEndOfTurn,
        }
    );
    let Effect::CreateContinuousEffect { layer, .. } = Effect::continuous(
        &Filter::Any,
        Modifier::AddType(baylee_core::types::TypeSet::ARTIFACT),
        Duration::WhileSourceOnBattlefield,
    ) else {
        panic!("continuous must build CreateContinuousEffect");
    };
    assert_eq!(layer, Layer::Type, "a type change is layer 4 (CR 613.1)");
}

/// `Trigger::ETB` is the enter-trigger 99 of the pool's 110 spell out.
#[test]
fn etb_is_the_trigger_the_pool_writes_a_hundred_times() {
    assert_eq!(Trigger::ETB, Trigger::EntersBattlefield(&Filter::This));
}

/// Vendilion Clique's "if you do, … then draws a card" rides on
/// `BottomCardFromHand::then`, and the walk reaches it.
#[test]
fn bottom_card_from_hand_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::BottomCardFromHand {
        player: PlayerRel::Chosen,
        filter: &Filter::NONLAND,
        then: &[Effect::DrawCardsFor {
            amount: Amount::Fixed(1),
            who: PlayerRel::Chosen,
        }],
    }];
    let mut seen = 0;
    let mut body_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::DrawCardsFor { .. });
    });
    assert_eq!(seen, 2);
    assert!(body_seen);
}

/// A coin flip's two outcomes are both branches a pool walk has to find,
/// the lost one as much as the won one (Mijae Djinn does nothing on a win).
#[test]
fn both_flip_branches_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::FlipCoin {
        won: &[Effect::GainLife {
            amount: Amount::Fixed(1),
        }],
        lost: &[Effect::CounterTargetSpellOrAbility],
    }];
    let mut seen = 0;
    let (mut won_seen, mut lost_seen) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        won_seen |= matches!(effect, Effect::GainLife { .. });
        lost_seen |= matches!(effect, Effect::CounterTargetSpellOrAbility);
    });
    assert_eq!(seen, 3);
    assert!(won_seen && lost_seen);
}

#[test]
fn inline_choice_walk_visits_every_branch_and_nested_sequence() {
    static EFFECTS: &[Effect] = &[Effect::ChooseOne {
        choices: &[Effect::Sequence(&[Effect::draw(1)]), Effect::draw(2)],
    }];
    let mut draws = Vec::new();
    let mut seen = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        if let Effect::DrawCards { amount } = effect {
            draws.push(*amount);
        }
    });
    assert_eq!(draws, vec![Amount::Fixed(1), Amount::Fixed(2)]);
    assert_eq!(seen, 4);
}

#[test]
fn retained_target_type_branch_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::IfTargetHadType {
        types: baylee_core::types::TypeSet::CREATURE,
        then: &[Effect::draw(1)],
    }];
    let mut draws = 0;
    Effect::walk(EFFECTS, &mut 0, &mut |effect| {
        if matches!(effect, Effect::DrawCards { .. }) {
            draws += 1;
        }
    });
    assert_eq!(draws, 1);
}

#[test]
fn both_target_match_branches_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::IfTargetMatchesElse {
        filter: &crate::Filter::CREATURE,
        then: &[Effect::draw(1)],
        otherwise: &[Effect::GainLife {
            amount: crate::Amount::Fixed(1),
        }],
    }];
    let mut seen = 0;
    let mut draw = false;
    let mut life = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        draw |= matches!(effect, Effect::DrawCards { .. });
        life |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 3);
    assert!(draw && life);
}

#[test]
fn at_next_upkeep_body_is_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::AtNextUpkeep {
            effects: &[Effect::destroy(TargetSpec::EventObject)],
        },
        Effect::AtNextTurnsUpkeep {
            effects: &[Effect::SacrificeSelf],
        },
    ];
    let mut seen = 0;
    let mut body_seen = false;
    let mut next_turn_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        body_seen |= matches!(effect, Effect::Destroy { .. });
        next_turn_seen |= matches!(effect, Effect::SacrificeSelf);
    });
    assert_eq!(seen, 4);
    assert!(body_seen && next_turn_seen);
}

/// Wave 1's three carriers: a repeated list, a repeated pass and a watch on
/// the source's death each hold a body every walker must read.
#[test]
fn repeated_and_source_watching_bodies_are_visited() {
    static REPEAT: &[Effect] = &[Effect::Repeat {
        times: Amount::Fixed(2),
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    static WHILE: &[Effect] = &[Effect::RepeatWhile {
        effects: &[Effect::destroy(TargetSpec::EventObject)],
        condition: crate::Condition::YourTurn,
    }];
    static WATCH: &[Effect] = &[Effect::WhenSourceDiesThisTurn {
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    static DAMAGE_WATCH: &[Effect] = &[Effect::WheneverTargetDealtDamageThisTurn {
        by: &Filter::CREATURE,
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    static THIS_TURNS_COMBAT: &[Effect] = &[Effect::AtEndOfCombatThisTurn {
        about: TargetSpec::EventObject,
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    static ATTACK_WATCH: &[Effect] = &[Effect::WheneverYouAttackThisTurn {
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    static SUBJECT_END_STEP: &[Effect] = &[Effect::AtNextEndStepAboutSubject {
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    static TOKEN_END_STEP: &[Effect] = &[Effect::AtNextEndStepForCreatedTokens {
        effects: &[Effect::destroy(TargetSpec::EventObject)],
    }];
    for list in [
        REPEAT,
        WHILE,
        WATCH,
        DAMAGE_WATCH,
        THIS_TURNS_COMBAT,
        ATTACK_WATCH,
        SUBJECT_END_STEP,
        TOKEN_END_STEP,
    ] {
        let mut seen = 0;
        let mut body_seen = false;
        Effect::walk(list, &mut seen, &mut |effect| {
            body_seen |= matches!(effect, Effect::Destroy { .. });
        });
        assert_eq!(seen, 2, "{list:?}");
        assert!(body_seen, "{list:?}");
    }
}

#[test]
fn mana_retention_preserves_restrictions_and_spend_riders() {
    assert_eq!(
        Effect::mana(ManaColor::Blue, 2)
            .mana_until_end_of_turn()
            .restricted(&Filter::CREATURE, SpendRider::Uncounterable),
        Effect::mana(ManaColor::Blue, 2)
            .restricted(&Filter::CREATURE, SpendRider::Uncounterable)
            .mana_until_end_of_turn(),
    );
    assert_eq!(
        Effect::mana(ManaColor::Blue, 2)
            .mana_until_end_of_turn()
            .when_spent(&Filter::CREATURE, SpendRider::Scry(1)),
        Effect::mana(ManaColor::Blue, 2)
            .when_spent(&Filter::CREATURE, SpendRider::Scry(1))
            .mana_until_end_of_turn(),
    );
    let effect =
        Effect::mana(ManaColor::Blue, 2).restricted(&Filter::CREATURE, SpendRider::Uncounterable);
    let Effect::AddMana {
        source,
        amount,
        distribution,
        restriction: Some(mut restriction),
    } = effect
    else {
        panic!("mana")
    };
    restriction.until_end_of_turn = true;
    assert_eq!(
        effect.mana_until_end_of_turn(),
        Effect::AddMana {
            source,
            amount,
            distribution,
            restriction: Some(restriction)
        }
    );
    let Effect::AddMana {
        restriction: Some(ordinary),
        ..
    } = Effect::mana(ManaColor::Red, 1).mana_until_end_of_turn()
    else {
        panic!("mana")
    };
    assert!(!ordinary.restricts);
    assert!(ordinary.until_end_of_turn);
    assert_eq!(ordinary.rider, SpendRider::None);
}

#[test]
fn energy_payment_fallback_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::MayPayEnergyOr {
        amount: 2,
        effect: &Effect::DiscardRandom {
            who: PlayerRel::You,
            count: Amount::Fixed(1),
        },
    }];
    let mut seen = 0;
    let mut discard_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        discard_seen |= matches!(
            effect,
            Effect::DiscardRandom {
                who: PlayerRel::You,
                count: Amount::Fixed(1)
            }
        );
    });
    assert_eq!(seen, 2);
    assert!(discard_seen);
}

#[test]
fn sacrifice_outcomes_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::PlayerMaySacrificeNOr {
            player: PlayerRel::You,
            filter: &Filter::LAND,
            count: 2,
            effect: &Effect::SacrificeSelf,
        },
        Effect::SacrificeAndIf {
            filter: &Filter::LAND,
            check: &Filter::LAND,
            effect: &Effect::GainLife {
                amount: Amount::Fixed(3),
            },
        },
    ];
    let mut seen = 0;
    let mut branches = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        if matches!(effect, Effect::SacrificeSelf | Effect::GainLife { .. }) {
            branches += 1;
        }
    });
    assert_eq!(seen, 4);
    assert_eq!(branches, 2);
}

#[test]
fn behold_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::MayBehold {
        filter: &Filter::CREATURE,
        then: &[Effect::UntapFound],
    }];
    let mut seen = 0;
    let mut untap_seen = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        untap_seen |= matches!(effect, Effect::UntapFound);
    });
    assert_eq!(seen, 2);
    assert!(untap_seen);
}

#[test]
fn taking_the_top_card_visits_its_successful_move_continuation() {
    static EFFECTS: &[Effect] = &[Effect::LookAtTopMayTake {
        filter: &Filter::CREATURE,
        rest: LookRest::Keep,
        then: &[Effect::TransformSource],
    }];
    let mut seen = 0;
    let mut transformed = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        transformed |= matches!(effect, Effect::TransformSource);
    });
    assert_eq!(seen, 2);
    assert!(transformed);
}

#[test]
fn sacrifice_self_success_body_is_visited() {
    let mut seen = 0;
    let mut nested = false;
    Effect::walk(
        &[Effect::SacrificeSelfThen {
            then: &[Effect::ReturnLinkedExile {
                to: crate::ZoneRef::Hand,
            }],
        }],
        &mut seen,
        &mut |effect| {
            nested |= matches!(effect, Effect::ReturnLinkedExile { .. });
        },
    );
    assert_eq!(seen, 2);
    assert!(nested);
}

#[test]
fn both_mana_payment_outcomes_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::PlayerMayPayThenElse {
        player: PlayerRel::You,
        mana: Amount::Fixed(1),
        paid: &[Effect::CounterEventAbility],
        unpaid: &[Effect::RemoveEventObjectFromCombat { unblock: true }],
    }];
    let mut seen = 0;
    let (mut paid, mut unpaid) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        paid |= matches!(effect, Effect::CounterEventAbility);
        unpaid |= matches!(effect, Effect::RemoveEventObjectFromCombat { .. });
    });
    assert_eq!(seen, 3);
    assert!(paid && unpaid);
}

#[test]
fn both_repeated_mana_payment_outcomes_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::PlayerMayPayManaEachThenElse {
        player: PlayerRel::You,
        each: baylee_core::mana::ManaCost::ZERO,
        times: Amount::Fixed(2),
        paid: &[Effect::CounterEventAbility],
        unpaid: &[Effect::RemoveEventObjectFromCombat { unblock: true }],
    }];
    let mut seen = 0;
    let (mut paid, mut unpaid) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        paid |= matches!(effect, Effect::CounterEventAbility);
        unpaid |= matches!(effect, Effect::RemoveEventObjectFromCombat { .. });
    });
    assert_eq!(seen, 3);
    assert!(paid && unpaid);
}

#[test]
fn transform_history_operations_are_leaf_effects() {
    static EFFECTS: &[Effect] = &[
        Effect::DiscardAnyThenDraw,
        Effect::DiscoverAmount {
            mana_value: Amount::EventManaValue,
        },
        Effect::GraveyardToBattlefieldLinked {
            target: TargetSpec::ThisObject,
        },
    ];
    let mut seen = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |_| {});
    assert_eq!(seen, 3);
    for effect in EFFECTS {
        assert_eq!(effect.branches(), (&[][..], &[][..]));
    }
}

#[test]
fn ltb_and_sacrifice_then_bodies_are_visited() {
    static INNER: Effect = Effect::SacrificeSelf;
    static EFFECTS: &[Effect] = &[
        Effect::PlayerMaySacrificeNThen {
            player: PlayerRel::You,
            filter: &Filter::LAND,
            count: 2,
            effect: &INNER,
        },
        Effect::WhenSourceLeavesBattlefieldForCreatedTokens {
            effects: &[Effect::SacrificeSelf],
        },
        Effect::WhenCreatedTokenLeavesBattlefield {
            effects: &[Effect::SacrificeSelf],
        },
        Effect::WhenTargetLeavesBattlefieldThisTurn {
            effects: &[Effect::SacrificeSelf],
        },
        Effect::WhenSourceLeavesBattlefieldThisTurn {
            effects: &[Effect::SacrificeSelf],
        },
        Effect::AnyPlayerMaySacrificeOrTakeDamageThen {
            filter: &Filter::LAND,
            count: 2,
            damage: 5,
            effects: &[Effect::SacrificeSelf],
        },
        Effect::WheneverTappedForManaThisTurn {
            by: PlayerRel::EachPlayer,
            filter: &Filter::LAND,
            effects: &[Effect::SacrificeSelf],
        },
        Effect::WhenTargetAttacksAndIsntBlockedThisTurn {
            effects: &[Effect::SacrificeSelf],
        },
        Effect::PlayerMayMillOr {
            player: PlayerRel::You,
            count: 2,
            effect: &INNER,
        },
        Effect::ForEachMatching {
            filter: &Filter::CREATURE,
            effects: &[Effect::SacrificeSelf],
        },
    ];
    let mut seen = 0;
    let mut inner_seen = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        if matches!(effect, Effect::SacrificeSelf) {
            inner_seen += 1;
        }
    });
    assert_eq!(inner_seen, 10);
    assert_eq!(seen, 20);
}

#[test]
fn reflexive_and_registered_delayed_trigger_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::ReflexiveTrigger {
            when: crate::ReflexiveWhen::Always,
            once: true,
            condition: None,
            targets: None,
            remember: crate::TriggerRemember::None,
            effects: &[Effect::SacrificeSelf],
        },
        Effect::RegisterDelayedTrigger {
            when: crate::DelayedTriggerWhen::AtStep {
                step: crate::DelayedStep::EndStep,
                whose: None,
                this_turn_only: false,
                recurring: false,
            },
            condition: None,
            targets: None,
            remember: crate::TriggerRemember::None,
            effects: &[Effect::SacrificeSelf],
        },
    ];
    let mut seen = 0;
    let mut inner_seen = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        if matches!(effect, Effect::SacrificeSelf) {
            inner_seen += 1;
        }
    });
    assert_eq!(inner_seen, 2);
    assert_eq!(seen, 4);
}

#[test]
fn multi_coin_and_die_roll_branches_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::FlipCoins {
            count: Amount::Fixed(2),
            stop_on_loss: false,
            per_win: &[Effect::draw(1)],
            if_won_all: &[Effect::TakeExtraTurn],
        },
        Effect::FlipUntilLose {
            max_flips: None,
            per_win: &[Effect::gain_life(1)],
            after: &[Effect::SacrificeSelf],
        },
        Effect::IfDieRollInRange {
            min: 1,
            max: 9,
            then: &[Effect::scry(1)],
            otherwise: &[Effect::draw(2)],
        },
    ];
    let mut seen = 0;
    let mut leaves = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        if matches!(
            effect,
            Effect::DrawCards { .. }
                | Effect::TakeExtraTurn
                | Effect::GainLife { .. }
                | Effect::SacrificeSelf
                | Effect::Scry { .. }
        ) {
            leaves += 1;
        }
    });
    assert_eq!(leaves, 6);
    assert_eq!(seen, 9);
}

#[test]
fn repeat_each_choose_card_peek_and_reveal_branches_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::RepeatEach {
            domain: crate::RepeatDomain::EachPlayer,
            effects: &[Effect::draw(1)],
        },
        Effect::ChooseCard {
            chooser: crate::PlayerRel::You,
            zone: crate::ChooseZone::Battlefield,
            filter: &crate::Filter::CREATURE,
            min: 1,
            max: Amount::Fixed(1),
            movement: crate::ChooseMove::None,
            then: &[Effect::gain_life(2)],
        },
        Effect::PeekAndReveal {
            library: crate::PlayerRel::You,
            count: Amount::Fixed(4),
            reveal_all: false,
            reveal_chosen: true,
            filter: &crate::Filter::CREATURE,
            min_pick: 0,
            max_pick: 1,
            picked: crate::PeekPickDest::Hand,
            rest: crate::PeekRestDest::BottomOfLibrary { random: true },
            if_picked: &[Effect::scry(1)],
        },
        Effect::RevealFromHand {
            who: crate::PlayerRel::You,
            filter: &crate::Filter::LAND,
            min: 0,
            max: Amount::Fixed(1),
            if_revealed: &[Effect::TakeExtraTurn],
        },
        Effect::RevealTop {
            player: crate::PlayerRel::You,
            count: Amount::Fixed(1),
            filter: &crate::Filter::CREATURE,
            if_matches: &[Effect::SacrificeSelf],
            otherwise: &[Effect::UntapSelf],
        },
    ];
    let mut seen = 0;
    let mut leaves = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        if matches!(
            effect,
            Effect::DrawCards { .. }
                | Effect::GainLife { .. }
                | Effect::Scry { .. }
                | Effect::TakeExtraTurn
                | Effect::SacrificeSelf
                | Effect::UntapSelf
        ) {
            leaves += 1;
        }
    });
    assert_eq!(leaves, 6);
    assert_eq!(seen, 11);
}

#[test]
fn clash_branches_and_additional_combat_phase_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::Clash {
            on_win: &[Effect::draw(1)],
            on_loss: &[Effect::gain_life(2)],
        },
        Effect::AdditionalCombatPhase {
            followed_by_main_phase: true,
        },
    ];
    let mut seen = 0;
    let (mut drew, mut gained, mut extra_combat) = (false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
        extra_combat |= matches!(effect, Effect::AdditionalCombatPhase { .. });
    });
    assert_eq!(seen, 4);
    assert!(drew && gained && extra_combat);
}

#[test]
fn wave10b_effects_are_leaf_instructions() {
    static EFFECTS: &[Effect] = &[
        Effect::AwakenLand { count: 3 },
        Effect::Cipher,
        Effect::CipherCastEncoded,
        Effect::Champion {
            filter: &Filter::CREATURE,
        },
        Effect::ReturnChampioned,
    ];
    let mut seen = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |_| {});
    assert_eq!(seen, 5);
}

#[test]
fn repeat_process_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::RepeatProcess {
        effects: &[Effect::draw(1), Effect::gain_life(2)],
        max_times: Some(Amount::Fixed(3)),
        pre_condition: None,
        post_condition: None,
        optional: true,
        optional_before_first: false,
        per_pass_this_way: true,
    }];
    let mut seen = 0;
    let (mut drew, mut gained) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 3);
    assert!(drew && gained);
}

#[test]
fn turn_bound_and_conditional_end_step_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::ExtraTurnWithEndStep {
            effects: &[Effect::LoseGame],
        },
        Effect::AtNextEndStepIfStillExiled {
            effects: &[Effect::ReturnDelayedExileToGraveyard],
        },
    ];
    let mut seen = 0;
    let (mut loss, mut returned) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        loss |= matches!(effect, Effect::LoseGame);
        returned |= matches!(effect, Effect::ReturnDelayedExileToGraveyard);
    });
    assert_eq!(seen, 4);
    assert!(loss && returned);
}

#[test]
fn repeat_process_for_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::RepeatProcessFor {
        decider: PlayerRel::TargetPlayerOrController,
        effects: &[Effect::draw(2), Effect::gain_life(1)],
        max_times: None,
        pre_condition: None,
        post_condition: None,
        optional_before_first: false,
        per_pass_this_way: false,
    }];
    let mut seen = 0;
    let (mut drew, mut gained) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 3);
    assert!(drew && gained);
}

#[test]
fn vote_options_and_vote_objects_fallback_are_visited() {
    static OPTIONS: &[crate::VoteOption] = &[
        crate::VoteOption {
            name: "time",
            effects: &[Effect::TakeExtraTurn],
        },
        crate::VoteOption {
            name: "knowledge",
            effects: &[Effect::draw(3)],
        },
        crate::VoteOption {
            name: "wealth",
            effects: &[Effect::gain_life(4)],
        },
    ];
    static EFFECTS: &[Effect] = &[
        Effect::Vote {
            options: OPTIONS,
            outcome: crate::VoteOutcome::MajorityOrTied { tied_option: 1 },
            secret: false,
        },
        Effect::VoteObjects {
            zone: crate::ZoneRef::Battlefield,
            filter: &Filter::CREATURE,
            optional: true,
            secret: true,
            action: crate::VoteObjectAction::Destroy { no_regen: false },
            if_no_votes: &[Effect::scry(1)],
        },
    ];
    let mut seen = 0;
    let (mut extra_turn, mut drew, mut gained, mut scried) = (false, false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        extra_turn |= matches!(effect, Effect::TakeExtraTurn);
        drew |= matches!(effect, Effect::DrawCards { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
        scried |= matches!(effect, Effect::Scry { .. });
    });
    assert_eq!(seen, 6);
    assert!(extra_turn && drew && gained && scried);
}

#[test]
fn reveal_until_then_and_repeat_each_object_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::RevealUntilThen {
            library: crate::PlayerRel::You,
            filter: &Filter::NONLAND,
            count: Amount::Fixed(1),
            max_revealed: None,
            exile_while_revealing: true,
            found: crate::RevealUntilFound::ExileLinked,
            rest: crate::RevealUntilRest::BottomRandom,
            then: &[Effect::draw(1)],
        },
        Effect::RepeatEachObject {
            zone: crate::ZoneSel::Battlefield,
            filter: &Filter::YOUR_MODIFIED_CREATURE,
            only_found: false,
            then: &[Effect::gain_life(2)],
        },
    ];
    let mut seen = 0;
    let (mut drew, mut gained) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 4);
    assert!(drew && gained);
}

#[test]
fn choose_card_ex_and_separate_into_two_piles_branches_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::ChooseCardEx {
            chooser: crate::PlayerRel::You,
            zone: crate::ChooseZone::Found,
            filter: &Filter::Any,
            min: 1,
            max: Amount::Fixed(1),
            reveal_chosen: true,
            movement: crate::ChooseMove::Hand,
            not_chosen_movement: crate::ChooseMove::BottomOfLibraryChosenOrder,
            then: &[Effect::draw(1)],
            for_unchosen: &[Effect::scry(1)],
        },
        Effect::SeparateIntoTwoPiles {
            separator: crate::PlayerRel::Opponent,
            pile_chooser: crate::PlayerRel::You,
            zone: crate::ZoneSel::Battlefield,
            filter: &Filter::ControlledBy(crate::PlayerRel::Chosen),
            only_found: false,
            chosen_pile: &[Effect::gain_life(3)],
            unchosen_pile: &[Effect::Mill {
                amount: Amount::Fixed(2),
                target: crate::PlayerRel::You,
            }],
        },
    ];
    let mut seen = 0;
    let (mut drew, mut scried, mut gained, mut milled) = (false, false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        scried |= matches!(effect, Effect::Scry { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
        milled |= matches!(effect, Effect::Mill { .. });
    });
    assert_eq!(seen, 6);
    assert!(drew && scried && gained && milled);
}

#[test]
fn with_second_and_third_target_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::WithSecondTarget(&[Effect::bounce(TargetSpec::Object(&Filter::CREATURE))]),
        Effect::WithThirdTarget(&[Effect::DealDamage {
            target: TargetSpec::AnyTarget,
            amount: Amount::Fixed(3),
        }]),
        Effect::AttachSlot {
            object: crate::TargetSlot::First,
            to: crate::TargetSlot::Second,
            optional: true,
        },
    ];
    let mut seen = 0;
    let (mut bounced, mut dealt, mut attached) = (false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        bounced |= matches!(effect, Effect::ReturnToHand { .. });
        dealt |= matches!(effect, Effect::DealDamage { .. });
        attached |= matches!(effect, Effect::AttachSlot { .. });
    });
    assert_eq!(seen, 5);
    assert!(bounced && dealt && attached);
}

#[test]
fn choose_one_restricted_branches_and_sacrifice_any_number_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::SacrificeAnyNumber {
            who: crate::PlayerRel::You,
            filter: &Filter::CREATURE,
        },
        Effect::ChooseOneRestricted {
            choices: &[Effect::draw(2), Effect::gain_life(4)],
            restriction: crate::ModalRestriction::OncePerPermanent,
        },
    ];
    let mut seen = 0;
    let (mut sac, mut drew, mut gained) = (false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        sac |= matches!(effect, Effect::SacrificeAnyNumber { .. });
        drew |= matches!(effect, Effect::DrawCards { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 4);
    assert!(sac && drew && gained);
}

#[test]
fn choose_number_ex_and_move_attachment_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::ChooseNumberEx {
            chooser: crate::PlayerRel::You,
            min: Amount::Fixed(0),
            max: Amount::Fixed(5),
            prompt: crate::NumberChoiceKind::EnergyPayment,
            pay_cost: Some(crate::VariablePayKind::Energy),
            then: &[Effect::DealDamage {
                amount: Amount::ResolutionChosenNumber,
                target: crate::TargetSpec::AnyTarget,
            }],
        },
        Effect::MoveAttachment {
            attachment: crate::TargetSpec::ThisObject,
            recipient_filter: &Filter::YOUR_CREATURE,
            must_change_recipient: false,
            optional: false,
            then_if_moved: &[Effect::UntapAll {
                filter: &Filter::YOUR_CREATURE,
            }],
        },
    ];
    let mut seen = 0;
    let (mut dealt, mut untapped) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        dealt |= matches!(effect, Effect::DealDamage { .. });
        untapped |= matches!(effect, Effect::UntapAll { .. });
    });
    assert_eq!(seen, 4);
    assert!(dealt && untapped);
}

#[test]
fn prevent_next_damage_with_then_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::PreventNextDamageWithThen {
        sources: TargetSpec::AnyTarget,
        recipients: TargetSpec::AnyTarget,
        combat_only: false,
        then: crate::DamageRider::new(&[Effect::GainLife {
            amount: Amount::ThisWay(crate::ThisWay::DamagePrevented),
        }]),
    }];
    let mut seen = 0;
    let mut gained = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        gained |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 2);
    assert!(gained);
}

#[test]
fn wave15b_choose_card_constrained_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::ChooseCardConstrained {
        chooser: crate::PlayerRel::You,
        zone: crate::ChooseZone::Hand(crate::PlayerRel::You),
        filter: &Filter::Any,
        min: 1,
        max: Amount::Fixed(2),
        at_random: true,
        distinct_names: true,
        reveal_chosen: false,
        movement: crate::ChooseMove::None,
        then: &[Effect::DiscardDefined {
            cards: crate::DefinedObjects::Found,
        }],
    }];
    let mut seen = 0;
    let mut discarded = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        discarded |= matches!(effect, Effect::DiscardDefined { .. });
    });
    assert_eq!(seen, 2);
    assert!(discarded);
}

#[test]
fn capture_affected_for_each_remembered_and_with_all_targets_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::CaptureAffected {
            first: &[Effect::SacrificeAll {
                filter: &Filter::CREATURE,
            }],
            then: &[Effect::ForEachRemembered {
                filter: &Filter::Any,
                effects: &[Effect::GainLife {
                    amount: Amount::RememberedCount,
                }],
            }],
        },
        Effect::WithAllTargets(&[Effect::UntapTarget]),
        Effect::WithRememberedObjects(&[Effect::UntapTarget]),
    ];
    let mut seen = 0;
    let (mut sac, mut gained, mut untapped) = (false, false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        sac |= matches!(effect, Effect::SacrificeAll { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
        untapped |= matches!(effect, Effect::UntapTarget);
    });
    assert_eq!(seen, 8);
    assert!(sac && gained && untapped);
}

#[test]
fn a_choice_among_card_types_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::ChooseCardType {
        types: &[
            baylee_core::types::TypeSet::CREATURE,
            baylee_core::types::TypeSet::LAND,
        ],
        choices: &[Effect::TapTarget, Effect::UntapTarget],
    }];
    let mut seen = 0;
    let (mut tapped, mut untapped) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        tapped |= matches!(effect, Effect::TapTarget);
        untapped |= matches!(effect, Effect::UntapTarget);
    });
    assert_eq!(seen, 3);
    assert!(tapped && untapped);
}

#[test]
fn learn_is_a_leaf_effect() {
    static EFFECTS: &[Effect] = &[Effect::Learn];
    let mut seen = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |_| {});
    assert_eq!(seen, 1);
    assert_eq!(Effect::Learn.branches(), (&[][..], &[][..]));
}

#[test]
fn choose_distinct_powers_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::ChooseDistinctPowersOnBattlefield {
        chooser: crate::PlayerRel::You,
        filter: &Filter::YOUR_CREATURE,
        min: 0,
        max: Amount::Fixed(5),
        then: &[Effect::draw(1)],
    }];
    let mut seen = 0;
    let mut drew = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
    });
    assert_eq!(seen, 2);
    assert!(drew);
}

#[test]
fn may_pay_energy_equal_to_target_cmc_then_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::MayPayEnergyEqualToTargetCmcThen {
        then: &[Effect::reanimate(TargetSpec::ThisObject)],
    }];
    let mut seen = 0;
    let mut returned = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        returned |= matches!(effect, Effect::GraveyardToBattlefield { .. });
    });
    assert_eq!(seen, 2);
    assert!(returned);
}

#[test]
fn prevent_next_from_chosen_source_with_then_body_is_visited() {
    static RIDER_OPS: &[Effect] = &[
        Effect::DealDamageToEventSourceOrController {
            amount: Amount::ThisWay(crate::ThisWay::DamagePrevented),
            creature_source_takes_damage: false,
        },
        Effect::DrawCardsFor {
            who: crate::PlayerRel::You,
            amount: Amount::ThisWay(crate::ThisWay::DamagePrevented),
        },
    ];
    static EFFECTS: &[Effect] = &[Effect::PreventNextFromChosenSourceWithThen {
        target: TargetSpec::Player(crate::PlayerRel::You),
        sources: &Filter::Any,
        combat_only: false,
        then: DamageRider::sequence(RIDER_OPS),
    }];
    let mut seen = 0;
    let mut dealt = false;
    let mut drew = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        dealt |= matches!(effect, Effect::DealDamageToEventSourceOrController { .. });
        drew |= matches!(effect, Effect::DrawCardsFor { .. });
    });
    assert_eq!(seen, 3);
    assert!(dealt);
    assert!(drew);
}

#[test]
fn a_shields_and_spent_manas_bodies_are_visited() {
    static LIFE: &[Effect] = &[Effect::GainLife {
        amount: Amount::ThisWay(crate::ThisWay::DamagePrevented),
    }];
    static EFFECTS: &[Effect] = &[
        Effect::PreventNextAmountWithThen {
            target: TargetSpec::AnyTarget,
            amount: Amount::Fixed(3),
            then: DamageRider::sequence(LIFE),
        },
        Effect::mana(ManaColor::Green, 1).when_spent(&Filter::CREATURE, SpendRider::Effects(LIFE)),
    ];
    let mut gains = 0;
    Effect::walk(EFFECTS, &mut 0, &mut |effect| {
        gains += u32::from(matches!(effect, Effect::GainLife { .. }));
    });
    assert_eq!(gains, 2);
}

#[test]
fn set_state_if_cant_body_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::SetState {
        subject: StateSubject::Source,
        transition: StateTransition::TurnFaceUp,
        if_cant: &[Effect::ExileSource],
    }];
    let mut seen = 0;
    let mut exiled = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        exiled |= matches!(effect, Effect::ExileSource);
    });
    assert_eq!(seen, 2);
    assert!(exiled);
}

#[test]
fn another_players_instructions_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::AsPlayer {
        who: crate::PlayerRel::ControllerOfTarget,
        effects: &[Effect::ExileSource],
    }];
    let mut seen = 0;
    let mut exiled = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        exiled |= matches!(effect, Effect::ExileSource);
    });
    assert_eq!(seen, 2);
    assert!(exiled);
}

#[test]
fn attach_chosen_then_and_relocate_attachment_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::AttachChosenThen {
            filter: &Filter::ARTIFACT,
            to: TargetSpec::Object(&Filter::CREATURE),
            max: Amount::Fixed(1),
            optional: true,
            then_if_attached: &[Effect::Unattach {
                target: TargetSpec::EventObject,
            }],
        },
        Effect::RelocateAttachment {
            attachment: crate::AttachmentSource::GrantedSource,
            chooser: crate::PlayerRel::You,
            recipient_filter: &Filter::CREATURE,
            must_change_recipient: true,
            optional: false,
            then_if_moved: &[Effect::draw(1)],
        },
    ];
    let mut seen = 0;
    let (mut unattached, mut drew) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        unattached |= matches!(effect, Effect::Unattach { .. });
        drew |= matches!(effect, Effect::DrawCards { .. });
    });
    assert_eq!(seen, 4);
    assert!(unattached && drew);
}

#[test]
fn choices_and_players_effect_bodies_are_visited() {
    static EFFECTS: &[Effect] = &[
        Effect::ChoosePlayerEx {
            chooser: crate::PlayerRel::You,
            filter: crate::PlayerFilter::OpponentWithGreatestLife,
            random: false,
            remember: true,
            if_none: &[Effect::TapSelf],
            then: &[Effect::draw(1)],
        },
        Effect::ChooseNumberAtRandom {
            min: Amount::Fixed(1),
            max: Amount::Fixed(3),
            then: &[Effect::GainLife {
                amount: Amount::ResolutionChosenNumber,
            }],
        },
        Effect::SecretChooseNumbers(crate::SecretNumberChoice {
            players: crate::PlayerRel::EachPlayer,
            min: Amount::Fixed(0),
            max: Amount::Fixed(u32::MAX),
            on_each: &[Effect::LoseLife {
                target: crate::PlayerRel::EventPlayer,
                amount: Amount::ResolutionChosenNumber,
            }],
            on_highest: &[Effect::DealDamage {
                amount: Amount::ResolutionChosenNumber,
                target: TargetSpec::Player(crate::PlayerRel::EventPlayer),
            }],
            on_lowest: &[Effect::draw(1)],
            on_not_lowest: &[Effect::draw(7)],
            on_matched: &[Effect::SacrificeSelf],
            on_unmatched: &[Effect::TapSelf],
            remember_highest: true,
        }),
        Effect::SecretNumberGuess {
            min: 1,
            max: 5,
            track_used_on_source: true,
            guesser: crate::PlayerRel::Opponent,
            on_correct: &[Effect::SacrificeSelf],
            on_wrong: &[Effect::draw(1)],
        },
        Effect::RepeatEachPlayerPayUntilNone {
            kind: crate::VariablePayKind::Life,
            max_per_player: Amount::Fixed(10),
            then_per_player: &[Effect::draw(1)],
        },
    ];
    let mut seen = 0;
    let mut visited_secret_branches = 0;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        if matches!(
            effect,
            Effect::LoseLife { .. }
                | Effect::DealDamage { .. }
                | Effect::SacrificeSelf
                | Effect::TapSelf
                | Effect::DrawCards { .. }
                | Effect::GainLife { .. }
        ) {
            visited_secret_branches += 1;
        }
    });
    assert_eq!(seen, 5 + 12);
    assert_eq!(visited_secret_branches, 12);
}

#[test]
fn face_down_and_face_up_pile_branches_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::SeparateFaceDownAndFaceUp {
        separator: crate::PlayerRel::You,
        pile_chooser: crate::PlayerRel::Opponent,
        library: crate::PlayerRel::You,
        count: Amount::Fixed(4),
        chosen_pile: &[Effect::draw(1)],
        unchosen_pile: &[Effect::gain_life(3)],
    }];
    let mut seen = 0;
    let (mut drew, mut gained) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        drew |= matches!(effect, Effect::DrawCards { .. });
        gained |= matches!(effect, Effect::GainLife { .. });
    });
    assert_eq!(seen, 3);
    assert!(drew && gained);
}

/// An effect that speaks of tokens, in its name, its fields or its description,
/// creates one or stands here with the reason why it does not.
#[test]
fn every_effect_with_a_token_says_whether_it_creates_one() {
    const CREATES_NONE: &[&str] = &[
        // About tokens that are there already.
        "AddCounterCreatedTokens",
        "AtNextEndStepForCreatedTokens",
        "ExileIfDiesThisTurn",
        "MayExileTokensCreatedWithThisForCounters",
        "PutAllCountersFromIntoFound",
        "SacrificeDelayedObjects",
        "TransformSource",
        "WhenCreatedTokenLeavesBattlefield",
        "WhenSourceLeavesBattlefieldForCreatedTokens",
        // The card two others become; a token's definition holds its values.
        "MeldPair",
        "MeldWithNamed",
        // A copy of a permanent spell becomes a token, and none is created
        // (CR 707.10f).
        "Demonstrate",
        // What it holds is asked for itself.
        "AsPlayer",
        // Tokens are what it is not about.
        "Airbend",
        "Conjure",
        "ExileSourceAndSacrificed",
        "SacrificeAmountOrLose",
    ];
    let declared = include_str!("mod.rs");
    let declared = declared
        .split_once("pub enum Effect {")
        .expect("the enum")
        .1;
    let declared = declared.split_once("\n}\n").expect("its end").0;
    let table = include_str!("verbs.rs");
    let table = table.split_once("fn creates_a_token").expect("the table").1;
    let table = table.split_once("\n    }\n").expect("its end").0;
    let creates = |name: &str| {
        table.match_indices(name).any(|(at, _)| {
            table[..at].ends_with("Effect::")
                && !table[at + name.len()..].starts_with(|c: char| c.is_alphanumeric())
        })
    };
    let (mut about, mut creating) = (Vec::new(), 0);
    // The lines before a variant's own are its description.
    let (mut name, mut speaks) = ("", false);
    let mut told = false;
    for line in declared.lines() {
        let text = line.trim_start();
        let outer = line.len() - text.len() == 4;
        let says = text.to_lowercase().contains("token");
        if outer && text.starts_with("///") {
            told |= says;
            continue;
        }
        if outer && text.starts_with(|c: char| c.is_ascii_uppercase()) {
            if speaks {
                about.push(name);
            }
            name = text.split([' ', '(', '{', ',']).next().unwrap_or(text);
            speaks = std::mem::take(&mut told);
        }
        speaks |= says && !text.starts_with("//");
    }
    if speaks {
        about.push(name);
    }
    for name in &about {
        assert_ne!(creates(name), CREATES_NONE.contains(name), "`{name}`");
        creating += usize::from(creates(name));
    }
    assert_eq!(
        creating,
        table.matches("Effect::").count(),
        "an effect in the table does not say that it creates a token: {about:?}"
    );
}

#[test]
fn what_repeated_payments_buy_is_visited() {
    const EFFECTS: &[Effect] = &[Effect::PayAnyNumberOfTimes {
        cost: baylee_core::mana!("{1}"),
        most: None,
        then: &[Effect::UntapTarget],
    }];
    let mut seen = 0;
    let mut untapped = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        untapped |= matches!(effect, Effect::UntapTarget);
    });
    assert!(untapped);
}

#[test]
fn with_event_object_body_is_visited() {
    const EFFECTS: &[Effect] = &[Effect::WithEventObject(&[Effect::UntapTarget])];
    let mut seen = 0;
    let mut untapped = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        untapped |= matches!(effect, Effect::UntapTarget);
    });
    assert!(untapped);
}

#[test]
fn what_happens_when_a_player_loses_is_visited() {
    const EFFECTS: &[Effect] = &[Effect::WhenPlayerLoses {
        who: PlayerRel::EventPlayer,
        while_counter: None,
        remember: &Filter::Any,
        effects: &[Effect::CreateCopyOfEachRemembered],
    }];
    let mut seen = 0;
    let mut copied = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        copied |= matches!(effect, Effect::CreateCopyOfEachRemembered);
    });
    assert_eq!((seen, copied), (2, true));
}

#[test]
fn a_ruled_extra_turn_is_visited() {
    const EFFECTS: &[Effect] = &[Effect::ExtraTurnWith {
        during: &[],
        end_step: &[Effect::SacrificeSelf],
    }];
    let mut seen = 0;
    let mut sacrificed = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        sacrificed |= matches!(effect, Effect::SacrificeSelf);
    });
    assert_eq!((seen, sacrificed), (2, true));
}

#[test]
fn both_optional_outcomes_are_visited() {
    static EFFECTS: &[Effect] = &[Effect::MayDoElse {
        then: &[Effect::draw(1)],
        otherwise: &[Effect::gain_life(1), Effect::SacrificeEvent],
    }];
    let mut seen = 0;
    let (mut done, mut declined) = (false, false);
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        done |= matches!(effect, Effect::DrawCards { .. });
        declined |= matches!(effect, Effect::SacrificeEvent);
    });
    assert_eq!(seen, 4);
    assert!(done && declined);
}

/// "… unless you pay its mana cost": what happens otherwise is one effect.
#[test]
fn what_an_unpaid_mana_cost_does_is_visited() {
    static EFFECTS: &[Effect] = &[Effect::PlayerMayPayItsManaCostOr {
        player: PlayerRel::You,
        effect: &Effect::SacrificeEvent,
    }];
    let mut seen = 0;
    let mut otherwise = false;
    Effect::walk(EFFECTS, &mut seen, &mut |effect| {
        otherwise |= matches!(effect, Effect::SacrificeEvent);
    });
    assert_eq!(seen, 2);
    assert!(otherwise);
}
