//! The effects carried out at once, without asking.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::state::CardLookup;

/// Operations that complete immediately. This is only the dispatcher:
/// effect families live in their own modules (life/damage, zones, mana,
/// counters/P-T, tokens); control, draw, conditions, and the misc tail
/// stay below.
#[allow(clippy::too_many_lines)] // dispatch table + misc tail
pub(super) fn exec_immediate(
    state: &mut GameState,
    res: &mut Resolution,
    op: Effect,
) -> Option<Pending> {
    let you = res.controller;
    match op {
        Effect::MiracleTrigger => {
            let card = res.event_object?;
            let version = source_version(state, res)?;
            if !state.object(card).is_some_and(|object| {
                object.zone == crate::zone::Zone::Hand && object.version == version
            }) || !state
                .miracle_reveals
                .iter()
                .any(|reveal| reveal.card.object == card && reveal.card.version == version)
            {
                return None;
            }
            let source = state
                .object(card)
                .and_then(|object| object.card)
                .map(|card| {
                    baylee_core::ids::AbilityRef::new(
                        card.index,
                        baylee_core::ids::AbilityRef::MIRACLE,
                    )
                });
            res.awaiting = Some(AwaitingOp::Miracle { card, version });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::Miracle { card },
                source,
            })
        }
        // The card that triggered, as the same object (CR 400.7), while it is
        // suspended (CR 702.62b).
        Effect::SuspendCountdown => {
            let version = source_version(state, res)?;
            if state
                .object(res.source)
                .is_some_and(|card| card.version == version && state.is_suspended(card))
            {
                crate::replacement::remove_counters_by(
                    state,
                    res.source,
                    baylee_cards_dsl::CounterKind::Time,
                    1,
                    Some(you),
                );
            }
            None
        }
        // Asked and cast as this resolution ends, before anybody receives
        // priority, as a discovered card is.
        Effect::CastSuspended | Effect::CastRebounding => {
            let version = source_version(state, res)?;
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::AsResolutionEnds,
                action: crate::state::DelayedAction::CastFromExileWithoutPaying {
                    card: res.source,
                    version,
                },
            });
            None
        }
        Effect::Madness => {
            let card = res.event_object?;
            let version = source_version(state, res)?;
            if crate::engine::cast_wizard::madness_options(
                state,
                state.bases.as_ref(),
                you,
                card,
                version,
            )
            .is_none()
            {
                state.madness_to_graveyard(card, version);
                return None;
            }
            res.awaiting = Some(AwaitingOp::Madness { card, version });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::Madness { card },
                source: resolving_ability(state, res),
            })
        }
        Effect::ExileMostVotedNotControlledByYou { filter } => vote::start(state, res, filter),
        Effect::Vote {
            options,
            outcome,
            secret,
        } => vote::start_options(state, res, options, outcome, secret, op),
        Effect::VoteObjects { .. } => vote::start_objects(state, res, &op),
        Effect::Play { .. } => play_cards::start(state, res, &op),
        Effect::ExileAttackingForThenMaySearchBasicLands { player } => {
            settle::start(state, res, player)
        }
        Effect::ChooseSourceColor => {
            let (source, pending) = source_color::choice(state, res)?;
            res.awaiting = Some(AwaitingOp::SourceColor { source });
            Some(pending)
        }
        Effect::ChooseColor => {
            res.awaiting = Some(AwaitingOp::ChooseColor);
            Some(Pending::ChooseColor {
                player: you,
                options: ManaColor::ALL[..5].to_vec(),
            })
        }
        Effect::ChooseNumberAtRandom { min, max, then } => {
            super::player_number_choices::choose_number_at_random(state, res, min, max, then)
        }
        Effect::AccumulateChosenNumber => {
            if let Some(n) = res.subject.chosen_number {
                res.subject.accumulated_number = res.subject.accumulated_number.saturating_add(n);
            }
            None
        }
        Effect::PlayerMayPayManaAndLifeEachThenElse {
            player,
            mana,
            life,
            times,
            paid,
            unpaid,
        } => mana_life_payment::offer(state, res, player, mana, life, times, paid, unpaid),
        Effect::AnyPlayerMayPayManaOr { cost, effects } => {
            any_player_payment::offer(state, res, cost, 0, effects, 0)
        }
        Effect::AnyPlayerMayPayLifeOr { life, effects } => any_player_payment::offer(
            state,
            res,
            baylee_core::mana::ManaCost::ZERO,
            life,
            effects,
            0,
        ),
        Effect::ForEachCreatureDamagedBySourceThatDiedThisTurn { effects } => {
            super::damage_returns::for_each(state, res, effects, op);
            None
        }
        Effect::GrantTriggeredIfAbsent {
            target,
            trigger,
            effects,
            duration,
        } => {
            super::conditional_grants::grant(state, res, target, trigger, effects, duration);
            None
        }
        Effect::PlayerMayGainControl {
            player,
            filter,
            duration,
        } => super::control_choice::start(state, res, player, filter, duration),
        Effect::SacrificeNOrElse {
            filter,
            count,
            otherwise,
        } => super::control_choice::sacrifice_n_or_else(state, res, filter, count, otherwise),
        Effect::DrawThenDiscardDrawn { draw, discard } => {
            loot::drawn_only(state, res, draw, discard)
        }
        Effect::ExileTopFaceDownUntilYourNextEndStep => {
            super::hidden_exile::exile_top_until_own_end(state, res);
            None
        }
        Effect::ExileDiscardedCardFromYourGraveyard => {
            super::hidden_exile::exile_discarded(state, res);
            None
        }

        Effect::ExchangeBlockersOfTargetAttackers => {
            if let Some((&first, &second)) = res
                .targets
                .first()
                .zip(res.targets.get(1).or_else(|| res.second_targets.first()))
            {
                crate::combat::exchange_blockers(state, first, second);
            }
            None
        }
        Effect::CreateDelayedObserver {
            watch,
            when,
            about,
            effects,
        } => {
            super::control_observers::register(state, res, watch, when, about, effects);
            None
        }
        Effect::RegisterDelayedTrigger {
            when,
            condition,
            targets,
            remember,
            effects,
        } => {
            super::delayed_general::register(
                state, res, when, condition, targets, remember, effects,
            );
            None
        }
        Effect::TapAndPayEnergyForCounters { who, filter, kind } => {
            super::tap_energy::start(state, res, who, filter, kind)
        }
        Effect::Radiation => {
            super::milling::radiation(state, res);
            None
        }
        Effect::Proliferate => super::proliferate::start(state, res),
        Effect::AnotherCounterOfEachKind { target } => {
            super::proliferate::targets(state, res, target)
        }
        Effect::TimeTravel => super::time_travel::start(state, res),
        Effect::MoveRemembered(to) => super::move_remembered::start(state, res, to, op),
        Effect::GrantAboutRemembered { target, ability } => {
            super::grant_about::grant(state, res, target, ability);
            None
        }
        Effect::LinkPermanent { target } => {
            super::linked_permanents::link(state, res, target);
            None
        }
        Effect::EarthbendAmount(amount) => {
            let n = u16::try_from(super::amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
            exec_immediate(state, res, Effect::Earthbend(n))
        }
        Effect::Conjure(what) => {
            super::lane_effects::conjure(state, res, what);
            None
        }
        Effect::BecomeDayOrNight(what) => {
            super::lane_effects::become_day_or_night(state, what);
            None
        }
        Effect::ChooseCardType { types, choices } => {
            super::lane_effects::choose_card_type(res, types, choices)
        }
        Effect::Hideaway(count) => super::hidden_exile::hideaway(state, res, count),
        Effect::LookAtTopExileFaceDown { count, cast_types } => {
            super::hidden_exile::look_at_top(state, res, count, cast_types)
        }
        Effect::ExileTopFaceDownLinked => {
            super::hidden_exile::exile_top(state, res);
            None
        }
        Effect::MayPlayLinkedExile => super::hidden_exile::offer_play(state, res),
        Effect::MayCopyCastLinkedExile => super::hidden_exile::offer_copy(state, res),
        Effect::Paradigm => {
            super::paradigm::begin(state, res, you);
            None
        }
        Effect::CastParadigmCopy => super::paradigm::offer(state, res),
        Effect::ReturnLinkedExile { to } => super::hidden_exile::return_cards(state, res, to),
        Effect::SacrificeSelfThen { then } => {
            if super::zones::can_sacrifice_self(state, res) {
                let before = state.object(res.source).map(|o| o.version);
                super::zones::exec(state, res, Effect::SacrificeSelf);
                if state.object(res.source).map(|o| o.version) != before {
                    return run_nested(state, res, then);
                }
            }
            None
        }

        Effect::Sequence(parts) => damage_together::sentence(state, res, parts),
        Effect::TakklemaggotDeath => takklemaggot_death(state, res),
        op @ (Effect::MeldWithNamed { .. } | Effect::MeldPair { .. }) => {
            let spec = super::meld::MeldSpec::from_effect(op).expect("meld effect");
            super::meld::meld(state, res, spec)
        }
        Effect::SetState {
            subject,
            transition,
            if_cant,
        } => super::set_state::exec(state, res, subject, transition, if_cant),
        Effect::DungeonSacrificeThree => super::dungeon::sacrifice_three(state, res),
        Effect::DungeonDrawThree => super::dungeon::draw_three(state, res),
        Effect::DungeonExileTwo => super::dungeon::exile_two(state, res),
        Effect::DungeonTax { discard } => super::dungeon::tax(state, res, discard),
        Effect::MergeMutatingSpell => Some(super::mutate::start(res)),
        Effect::VentureIntoTheDungeon => super::dungeon::venture_into_the_dungeon(state, res),
        Effect::VentureIntoUndercity => super::dungeon::venture_into_undercity(state, res),
        Effect::DungeonThroneOfTheDeadThree => super::dungeon::throne_of_the_dead_three(state, res),
        Effect::DestroyEventThenMayReattach { to } => {
            crate::aura_bindings::destroy_event_and_offer(state, res, to)
        }
        Effect::SacrificeEvent => {
            crate::aura_bindings::sacrifice_event(state, res);
            None
        }
        Effect::SacrificeAmountOrLose { filter, amount } => {
            sacrifice_amount_or_lose(state, res, filter, &amount)
        }
        Effect::Poison { who, amount }
        | Effect::Energy { who, amount }
        | Effect::Rad { who, amount }
        | Effect::PlayerCounters { who, amount, .. } => {
            let amount = amount2(&amount, state, you, res);
            let kind = match op {
                Effect::Poison { .. } => baylee_cards_dsl::CounterKind::Poison,
                Effect::Energy { .. } => baylee_cards_dsl::CounterKind::Energy,
                Effect::Rad { .. } => baylee_cards_dsl::CounterKind::Rad,
                Effect::PlayerCounters { kind, .. } => kind,
                _ => unreachable!("matched player counter effect"),
            };
            for player in players_of(who, state, you, res) {
                state.put_player_counters_by(res.controller, player, kind, amount);
            }
            None
        }
        Effect::LoseGame => {
            let _ = sba::lose_by_effect(state, you);
            None
        }
        // CR 104.2b: the controller wins, and with them their team; the
        // game ends at once (CR 104.1), which the engine reads before
        // anything else (`Engine::game_result`). The first ending stands.
        Effect::WinGame => {
            state.win_by_effect(you);
            None
        }
        // CR 104.4c.
        Effect::DrawGame => {
            if state.game_end.is_none() && state.limits_range() {
                state.game_end = Some(state.emperor_draw([you].into_iter().collect()));
            } else if state.game_end.is_none() {
                state.game_end = Some(crate::win::GameResult {
                    winner: None,
                    reason: crate::win::EndReason::Draw,
                });
            }
            None
        }
        Effect::ReanimateEnchanted | Effect::ReanimateEnchantedTapped => {
            if let Some(finish) = crate::aura_bindings::begin_reanimation(
                state,
                res,
                false,
                matches!(op, Effect::ReanimateEnchantedTapped),
            ) {
                state.reanimation_finishes.push(finish);
            }
            None
        }
        Effect::BecomeCopyOfTarget { mods, until_eot } => {
            let source = subjects::source(state, res)?;
            if !subjects::is_current(state, source) {
                return None;
            }
            let target = *res.targets.first()?;
            let loc = state.object(res.on_stack).and_then(|object| object.ability);
            let resolving = loc.and_then(|loc| {
                state
                    .printed_ability_list(res.on_stack)?
                    .entry(loc.index as usize)
            });
            crate::copiable_abilities::apply_copy(
                state,
                crate::copiable_abilities::CopyApplication {
                    source: source.object,
                    target,
                    mods,
                    copy_index: loc.map_or(0, |loc| loc.index),
                    lasts: crate::copiable_abilities::CopyLasts::until_eot(until_eot),
                    resolving,
                    text: res.text,
                },
            );
            None
        }
        Effect::BecomeCopy {
            subject,
            subject_filter,
            original,
            original_is_second_target,
            until_eot,
            mods,
        } => {
            super::copying::become_copy(
                state,
                res,
                super::copying::BecomeCopySpec {
                    subject,
                    subject_filter,
                    original,
                    original_is_second_target,
                    lasts: crate::copiable_abilities::CopyLasts::until_eot(until_eot),
                    mods,
                },
            );
            None
        }
        Effect::BecomeCopyUntilYourNextTurn {
            subject,
            original,
            original_is_second_target,
            mods,
        } => {
            super::copying::become_copy(
                state,
                res,
                super::copying::BecomeCopySpec {
                    subject,
                    subject_filter: None,
                    original,
                    original_is_second_target,
                    lasts: crate::copiable_abilities::CopyLasts::UntilNextTurnOf(res.controller),
                    mods,
                },
            );
            None
        }
        Effect::BecomeCopyWhile {
            subject,
            original,
            original_is_second_target,
            tie,
            mods,
        } => {
            super::copying::become_copy_while(
                state,
                res,
                tie,
                super::copying::BecomeCopySpec {
                    subject,
                    subject_filter: None,
                    original,
                    original_is_second_target,
                    lasts: crate::copiable_abilities::CopyLasts::Indefinitely,
                    mods,
                },
            );
            None
        }
        Effect::CopySpellOrAbility {
            target,
            controller,
            amount,
            mods,
            may_choose_new_targets,
        } => super::copying::copy_spell_or_ability(
            state,
            res,
            target,
            controller,
            amount,
            mods,
            may_choose_new_targets,
        ),
        Effect::ControlPlayerPlayCard { player } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let options = state.zones.list(ZoneLocation::Hand(player)).clone();
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::ControlledCard { player });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 1,
                max: 1,
                prompt: crate::choice::ChoicePrompt::CommandCard,
                total: None,
            })
        }
        Effect::CastFaceDownUsingSpentX => {
            let options = state
                .zones
                .list(ZoneLocation::Hand(you))
                .iter()
                .copied()
                .filter(|&card| {
                    let Some(object) = state.object(card) else {
                        return false;
                    };
                    if !object
                        .characteristics()
                        .types
                        .contains(baylee_core::types::TypeSet::CREATURE)
                    {
                        return false;
                    }
                    let Some(paid) = state
                        .object(res.on_stack)
                        .and_then(|object| object.paid.as_ref())
                    else {
                        return object.characteristics().mana_cost.with_x(0)
                            == baylee_core::mana::ManaCost::ZERO;
                    };
                    crate::mana_pay::paid_subset_can_pay(
                        &paid.mana_paid,
                        &object.characteristics().mana_cost.with_x(0),
                        res.x.unwrap_or(0),
                        &paid.fixed_mana_cost,
                        paid.mana_spending,
                    )
                })
                .collect();
            res.awaiting = Some(AwaitingOp::MaskedCast);
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 0,
                max: 1,
                prompt: crate::choice::ChoicePrompt::CastFaceDown {
                    x: res.x.unwrap_or(0),
                    paid: state
                        .object(res.on_stack)
                        .and_then(|object| object.paid.as_ref())
                        .map_or([0; 6], |paid| paid.mana_types_spent),
                    fixed_cost: state
                        .object(res.on_stack)
                        .and_then(|object| object.paid.as_ref())
                        .map_or(baylee_core::mana::ManaCost::ZERO, |paid| {
                            paid.fixed_mana_cost
                        }),
                },
                total: None,
            })
        }
        Effect::ActivateLandsAndTakeMana { player } => {
            let player = players_of(player, state, you, res).first().copied()?;
            res.awaiting = Some(AwaitingOp::LandMana {
                player,
                beneficiary: you,
            });
            Some(Pending::ChooseManaAbility {
                player,
                choice: crate::choice::ManaChoiceId {
                    source: state.source_identity(res.on_stack)?,
                    step: 0,
                },
                options: Vec::new(),
            })
        }
        Effect::ChangeTextWord { kind } | Effect::ChangeTextWordThisTurn { kind } => {
            let this_turn = matches!(op, Effect::ChangeTextWordThisTurn { .. });
            let object = state.object(*res.targets.first()?)?;
            res.awaiting = Some(AwaitingOp::TextReplacement {
                target: baylee_core::ids::DamageSourceRef {
                    object: object.id,
                    version: object.version,
                },
                kind,
                this_turn,
            });
            Some(Pending::ChooseNumber {
                player: you,
                min: 0,
                max: 19,
                reason: crate::choice::NumberPrompt::TextReplacement {
                    kind,
                    target: baylee_core::ids::DamageSourceRef {
                        object: object.id,
                        version: object.version,
                    },
                },
            })
        }

        Effect::GainLife { .. }
        | Effect::SacrificeEventDealDamageToEachBlocker { .. }
        | Effect::GainLifeFor { .. }
        | Effect::SetLifeTotal { .. }
        | Effect::RaiseLifeTotalTo { .. }
        | Effect::GainLifeDoubleX
        | Effect::PlayersWhoCastRevealedNameThisTurnLoseLife { .. }
        | Effect::LoseLife { .. }
        | Effect::DealDamageToBothTargetInstances { .. }
        | Effect::DamagePermanentAndController { .. }
        | Effect::DealDamageToAttackedBy { .. }
        | Effect::DealDamageExcessToController { .. }
        | Effect::DealDamage { .. }
        | Effect::GrantorDealsDamage { .. }
        | Effect::DealDamageWithoutPreventionOrRedirection { .. }
        | Effect::DealDamageWithoutPrevention { .. }
        | Effect::PreventNextDamageToAttached { .. }
        | Effect::DealDamageToMatchingTargets { .. }
        | Effect::DealDamageWithCappedLifeGain { .. }
        | Effect::DealDamageWithLimitedLifeGain { .. }
        | Effect::DealDamageEvenly { .. }
        | Effect::Fight { .. }
        | Effect::DamageEqualToPower { .. }
        | Effect::EventObjectDealsDamageEqualToPower { .. }
        | Effect::EventObjectDealsDamage { .. }
        | Effect::EventObjectDealsDamageEach { .. }
        | Effect::DealDamageEvenlyToFilter { .. }
        | Effect::TargetDealsDamageToController { .. }
        | Effect::DealDamageToTargetController { .. }
        | Effect::DealDamageToAttached { .. }
        | Effect::DealDamageDivided { .. }
        | Effect::PreventDamageDivided { .. }
        | Effect::DealDamageEach { .. }
        | Effect::GrantSpecialActionUntilEndOfTurn { .. }
        | Effect::RedirectNextDamage { .. }
        | Effect::LoseHalfLife { .. }
        | Effect::PreventNextDamage { .. }
        | Effect::PreventNextAmountWithThen { .. }
        | Effect::PreventNextDamageFromTarget { .. }
        | Effect::PreventAllCombatDamageThisTurn
        | Effect::ChooseDamageSourcePreventAllThisTurn
        | Effect::ChooseDamageSourcePreventAllThisTurnMatching(_)
        | Effect::PreventNextFromChosenSource { .. }
        | Effect::PreventFromChosenSource { .. }
        | Effect::PreventFromChosenSourceWithLifeCondition { .. }
        | Effect::PreventNextFromMatchingSources { .. }
        | Effect::PreventAllDamageFromMatchingThisTurn { .. }
        | Effect::RedirectNextFromChosenSource { .. }
        | Effect::DealDamageToEachOpponentAndPlaneswalkerDamagedThisGame { .. }
        | Effect::DealDamageToEventSourceOrController { .. }
        | Effect::RedirectNextDamageTo { .. }
        | Effect::PreventNextFromChosenSourceWithThen { .. } => life::exec(state, res, op),
        Effect::AddCounterDamagedObject { kind, amount } => {
            let n = super::amount2(&amount, state, you, res);
            if n > 0
                && let Some(target) = res.subject.damaged_object
                && state
                    .object(target)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
            {
                crate::replacement::put_counters_by(
                    state,
                    you,
                    target,
                    kind,
                    u16::try_from(n).unwrap_or(u16::MAX),
                );
            }
            None
        }
        Effect::ShuffleDamagedObjectIntoLibrary => {
            if let Some(target) = res.subject.damaged_object
                && let Some(owner) = state
                    .object(target)
                    .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                    .map(|o| o.owner)
            {
                let _ = state.move_object(
                    target,
                    ZoneLocation::Library(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                );
                state.shuffle_library(owner);
            }
            None
        }
        Effect::ExileEventFromGraveyardWithCounters { .. }
        | Effect::ExileEventCardFromGraveyard
        | Effect::ExileTargetsWithCounters { .. }
        | Effect::CountersInExile { .. }
        | Effect::GainSuspend { .. }
        | Effect::RemoveCountersFromChosenExile { .. } => exile_counters::exec(state, res, op),
        Effect::PutInLibrary {
            card,
            departed,
            place,
        } => library_place::exec(state, res, card, departed, place),
        Effect::NameOf { card } => {
            by_name::name_of(state, res, card);
            None
        }
        Effect::ExileNamed {
            whose,
            most,
            all,
            from_hand,
        } => by_name::search(state, res, whose, most, all, from_hand),
        Effect::RevealTwoFromOutside { filter } => outside::ask_for_two(state, res, filter, None),
        Effect::LinkRemembered => {
            exiled_with::link_remembered(state, res);
            None
        }
        Effect::HoldRemembered(from) => {
            exiled_with::hold_remembered(state, res, from);
            None
        }
        Effect::HoldRememberedWhereFound => {
            exiled_with::hold_remembered_where_found(state, res);
            None
        }
        Effect::WishFromOutside {
            filter,
            may,
            reveal,
        } => outside::ask(state, res, filter, may, reveal),
        Effect::InsteadOfGraveyard { spell, to } => {
            spell_detour::exec(state, res, spell, to);
            None
        }
        Effect::Exile { .. }
        | Effect::Blink { .. }
        | Effect::ReturnToHand { .. }
        | Effect::ReturnAllToHand { .. }
        | Effect::PutAllInLibrary { .. }
        | Effect::ReturnAllOwnedToHand { .. }
        | Effect::DestroyAllWithManaValue { .. }
        | Effect::DestroyAll { .. }
        | Effect::DestroyLandsWithoutCreatureRegeneration
        | Effect::DestroyAllOf { .. }
        | Effect::ExileAll { .. }
        | Effect::ChooseYoursThen { .. }
        | Effect::DestroyOthersNamedLike { .. }
        | Effect::ExileGraveyard { .. }
        | Effect::GraveyardToHand { .. }
        | Effect::GraveyardAllToHand { .. }
        | Effect::GraveyardToTop { .. }
        | Effect::ReturnSourceFromGraveyard { .. }
        | Effect::GraveyardToBattlefieldLinked { .. }
        | Effect::GraveyardToBattlefield { .. }
        | Effect::GraveyardToBattlefieldModified { .. }
        | Effect::MoveAndModify { .. }
        | Effect::Assimilate { .. }
        | Effect::PutSourceOnTopOfLibrary
        | Effect::BottomCardFromHand { .. }
        | Effect::GraveyardToLibraryBottom { .. }
        | Effect::PutSelfOntoBattlefield
        | Effect::PutSourceFromHandOntoBattlefield
        | Effect::ShuffleTargetsIntoOwnersLibraries
        | Effect::ShuffleSourceAndTargetsIntoOwnersLibraries
        | Effect::ShuffleTargetsIntoYourLibrary
        | Effect::ShuffleGraveyardIntoLibrary
        | Effect::ShuffleGraveyardMatchingIntoLibrary { .. }
        | Effect::PhaseOut { .. }
        | Effect::PhaseOutUntilSourceLeaves { .. }
        | Effect::PhaseOutFilter(_)
        | Effect::ExileLinked { .. }
        | Effect::ExileTargetsWithSource
        | Effect::ExileChosenFromHandWithSource(_)
        | Effect::ExileChosenFromHandWithSourceAndCast(_)
        | Effect::RevealLibrarySearch { .. }
        | Effect::SacrificeSelf
        | Effect::SacrificeGrantor
        | Effect::SacrificeAll { .. }
        | Effect::SacrificeObject { .. }
        | Effect::SacrificeDelayedObjects
        | Effect::PutTargetOnTopOfLibrary
        | Effect::PutTargetOnBottomOfLibrary
        | Effect::RollDiePutTargetIntoLibraryBeneathTop { .. }
        | Effect::PutTargetIntoLibraryBeneathTop { .. }
        | Effect::PutOnBottomOfLibraryFromGraveyard { .. }
        | Effect::ExileSource
        | Effect::ExileSourceHaunting
        | Effect::ExileWarped
        | Effect::ExileAndReturnAtEndStep
        | Effect::ExileAndReturnTappedAtEndStep
        | Effect::ReturnExiledGroupToOwners { .. }
        | Effect::ExileLibraryAndShuffleHand { .. }
        | Effect::Mill { .. }
        | Effect::Destroy { .. }
        | Effect::Regenerate { .. }
        | Effect::RegenerateAll { .. }
        | Effect::DestroyChosenForPlayers { .. }
        | Effect::EqualizePermanents { .. }
        | Effect::KeepOneOfEachAndSacrificeRest { .. }
        | Effect::KeepOneOfEachAndSacrificeRestMatching { .. }
        | Effect::EqualizeHands
        | Effect::DiscardForPlayers { .. }
        | Effect::DiscardAmountForPlayers { .. }
        | Effect::SacrificeAmountForPlayers { .. }
        | Effect::DiscardEachOrDraw { .. }
        | Effect::DiscardRandom { .. }
        | Effect::RandomGraveyardToHand { .. }
        | Effect::DiscardHand { .. }
        | Effect::ShuffleIntoLibrary { .. }
        | Effect::ShuffleLibrary { .. }
        | Effect::ShuffleSearched
        | Effect::RevealHand { .. }
        | Effect::RevealHandDiscard { .. }
        | Effect::DiscardMatching { .. }
        | Effect::DiscardRandomMatching { .. }
        | Effect::LookAtChosenHand
        | Effect::LookAtRandomFromHand { .. }
        | Effect::LookHandDiscard { .. }
        | Effect::SacrificeFilter { .. }
        | Effect::SacrificeAnyNumber { .. }
        | Effect::SacrificeOneThen { .. }
        | Effect::ReturnChosenToHand { .. }
        | Effect::UntapChosen { .. }
        | Effect::AllGraveyardCreaturesToBattlefield
        | Effect::EachPlayerGraveyardToBattlefield { .. }
        | Effect::YourGraveyardToBattlefield { .. }
        | Effect::ReturnToBattlefieldTapped { .. }
        | Effect::TransformSource
        | Effect::TransformSourceAtNextUpkeep
        | Effect::ExileSelfReturnAsFace { .. }
        | Effect::ExileSourceWithCounters { .. }
        | Effect::MoveSourceToOwnerGraveyard
        | Effect::TawnossCoffinExile
        | Effect::ReturnTawnossCoffinExile
        | Effect::ReturnLinkedToBattlefield
        | Effect::ExileTargetsCreateTokens { .. }
        | Effect::CounterTargetAbility
        | Effect::CounterTargetSpellOrAbility
        | Effect::CounterTargetSpellToExile
        | Effect::CounterTargetSpell => zones::exec(state, res, op),
        Effect::BecomeChosenBasicLandType { target, duration } => {
            super::wave18c::become_chosen_land(state, res, target, duration);
            None
        }
        Effect::CounterEventSpellOrAbility => {
            super::wave18c::counter_event_spell_or_ability(state, res);
            None
        }
        Effect::CounterTargetSpellTo(dest) => {
            super::wave18c::counter_target_spell_to(state, res, dest)
        }
        Effect::CounterAll { scope, filter } => {
            super::wave18c::counter_all(state, res, scope, filter);
            None
        }
        Effect::ExileAllSpells(filter) => {
            super::wave18c::exile_all_spells(state, res, filter);
            None
        }
        Effect::SacrificeAndReturnTogether => {
            super::sacrifice_and_return::run(state, res);
            None
        }
        Effect::PutSourceOnBottomOfLibrary => {
            super::wave18c::put_source_on_bottom_of_library(state, res)
        }
        Effect::DestroyTargetAndSameName { filter } => {
            super::wave18c::destroy_target_and_same_name(state, res, filter);
            None
        }
        Effect::DestroyAllAttachedToTarget {
            filter,
            destroy_target,
        } => {
            super::wave18c::destroy_all_attached_to_target(state, res, filter, destroy_target);
            None
        }
        Effect::GainControlLtbAttached { filter, duration } => {
            super::wave18c::gain_control_ltb_attached(state, res, filter, duration);
            None
        }
        Effect::BecomesBlocked(target) => {
            super::wave18c::becomes_blocked(state, res, target);
            None
        }
        Effect::DelayedManaAnyColorAtNextMain => {
            super::wave18c::delayed_mana_any_color_at_next_main(state, res);
            None
        }
        Effect::DelayedManaAtNextMain { .. }
        | Effect::NoteActivationMana
        | Effect::AddManaFor { .. }
        | Effect::AddManaAmountFor { .. }
        | Effect::AddManaChoiceFor { .. }
        | Effect::ManaForColorsAmong(_)
        | Effect::AddManaLikeEvent { .. } => mana::exec(state, res, op),
        Effect::ModifySource { .. }
        | Effect::SetSourcePTFromTarget { .. }
        | Effect::SetSourceToughness { .. }
        | Effect::MoveCounter { .. }
        | Effect::MoveCounterToEvent { .. }
        | Effect::AddCounterSource { .. }
        | Effect::AddCounter { .. }
        | Effect::PutEachCounterKindFromSource { .. }
        | Effect::PutAllCountersFrom { .. }
        | Effect::PutAllCountersFromIntoFound { .. }
        | Effect::AddCountersUpTo { .. }
        | Effect::RemoveCounterSelf { .. }
        | Effect::RemoveAllCountersSelf { .. }
        | Effect::RemoveAllCountersFilter { .. }
        | Effect::RemoveAllCountersTarget
        | Effect::RemoveUpToCountersTarget { .. }
        | Effect::ChangeAttachedCounters { .. }
        | Effect::ModifyAttached { .. }
        | Effect::AddCounterFilter { .. }
        | Effect::AddCounterCreatedTokens { .. }
        | Effect::DoubleCountersFilter { .. }
        | Effect::MultiplyCounters { .. }
        | Effect::MoveCounters { .. }
        | Effect::RemoveCounters { .. }
        | Effect::DrainAllCountersIntoSelf
        | Effect::SetPTFilter { .. }
        | Effect::SetPTByCountFilter { .. }
        | Effect::ModifyFilter { .. }
        | Effect::PumpFilter { .. }
        | Effect::PumpFilterPerKeyword { .. }
        | Effect::PumpTarget { .. }
        | Effect::PumpEventObject { .. }
        | Effect::PumpTargetSlot { .. }
        | Effect::DoublePT { .. }
        | Effect::PutCountersOnChosenControlled { .. }
        | Effect::PutCountersDivided { .. } => counters::exec(state, res, op),
        Effect::MarkLandWithCounter { .. }
        | Effect::ScheduleLinkedCounterCleanup { .. }
        | Effect::CleanLinkedCounters { .. } => linked_counters::exec(state, res, op),
        Effect::CreateTokenForTargetController { .. }
        | Effect::Amass { .. }
        | Effect::CreateTokenCopyOf { .. }
        | Effect::Populate
        | Effect::CreateTokenCopyOfFirstToken
        | Effect::CreateTokenCopyOfEquipped { .. }
        | Effect::CreateTokenCopyOfTarget { .. }
        | Effect::CreateTokenCopiesOfGraveyard { .. }
        | Effect::CreateTokenCopyOfSource { .. }
        | Effect::CreateTokensFor { .. }
        | Effect::CreateTokenN { .. }
        | Effect::CreateTokenModified { .. }
        | Effect::CreateTokenAttacking { .. }
        | Effect::Mobilize(_)
        | Effect::CreateTokenThenCounters { .. }
        | Effect::Fabricate { .. }
        | Effect::Endure(_)
        | Effect::CreateTokenThenAttachSelf { .. }
        | Effect::CreateTokenPtPerCount { .. }
        | Effect::CreateToken { .. }
        | Effect::Incubate { .. }
        | Effect::CreateTokenCopy { .. }
        | Effect::CreateTokenCopyOfDeparted { .. }
        | Effect::ChooseAndCreateTokenCopy { .. }
        | Effect::CreateTokenFromLinked { .. }
        | Effect::CreateTokenSized { .. } => tokens::exec(state, res, op),
        // --- Control ---------------------------------------------------
        Effect::ExchangeControlOrSacrifice => {
            let source = subjects::source(state, res)
                .filter(|source| subjects::on_battlefield(state, *source));
            let exchanged = source
                .zip(res.targets.first().copied())
                .is_some_and(|(source, target)| control::exchange(state, source.object, target));
            if !exchanged && let Some(source) = source {
                let _ = super::sacrifice_in_resolution(state, res, &[source.object], Some(you));
            }
            None
        }
        Effect::ExchangeControl => {
            // Both legs use the same pre-exchange board; neither is applied on failure.
            // "Two target …" in a relation is one group of two.
            let second = res.second_targets.first().or_else(|| res.targets.get(1));
            if let (Some(&a), Some(&b)) = (res.targets.first(), second) {
                control::exchange(state, a, b);
            }
            None
        }
        Effect::WhenNextSpellCastThisTurn { filter, effects } => {
            bird_entry::register(state, res, filter, effects);
            None
        }
        Effect::EventSpellEntersWithP1P1 { n } => {
            bird_entry::grant(state, res, n);
            None
        }
        Effect::AddCombatMana { color, amount } => {
            mana::add_combat_mana(state, res, color, amount);
            None
        }
        Effect::ChangeController { new_controller } => control::change(state, res, new_controller),
        Effect::ControlPlayerNextTurn { player } => {
            control::next_turn(state, res, player);
            None
        }
        Effect::ControlRotation => control::ask(state, res),
        Effect::AllCreaturesToOwner => {
            let creatures: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        o.characteristics()
                            .types
                            .contains(baylee_core::types::TypeSet::CREATURE)
                    })
                })
                .collect();
            let changes: Vec<(ObjectId, PlayerId)> = creatures
                .into_iter()
                .filter_map(|id| state.object(id).map(|o| (id, o.owner)))
                .collect();
            gain_control(state, &changes);
            None
        }
        // --- Cards drawn -------------------------------------------------
        Effect::PutHandOnTop { player } => hand_transfer::all_to_top(state, res, player),
        Effect::SearchLibraryFor {
            library,
            receiver,
            count,
            filter,
            find,
            optional,
        } => directed_search::start(state, res, library, receiver, count, filter, find, optional),
        Effect::RechooseGraveyardCard {
            owner,
            chooser,
            cost,
        } => repeated_graveyard_choice::start(state, res, owner, chooser, cost),
        Effect::DrawCards { amount } => {
            let n = amount2(&amount, state, you, res) as usize;
            state.draw_cards(you, n);
            None
        }
        Effect::LookAtTopPickThenReorder { count, pick } => {
            private_library::pick_top(state, res, count, pick)
        }
        Effect::LookAtTopExileRandom { count, exile } => {
            private_library::exile_random_top(state, res, count, exile)
        }
        Effect::PutFromHandOnTopFor { player, count } => {
            private_library::hand_on_top(state, res, player, count)
        }
        Effect::ExileTop { who, count } => names::exile_top(state, res, who, count),
        Effect::ExileAllButBottom {
            who,
            keep,
            face_down,
        } => {
            super::lane_mixed2::exile_all_but_bottom(state, res, who, keep, face_down);
            None
        }
        Effect::RevealUntilNamed {
            player,
            matched,
            otherwise,
        } => names::reveal_until_named(state, res, player, matched, otherwise),
        Effect::RevealUntilMatching {
            player,
            filter,
            matched,
            otherwise,
        } => {
            if let Some(player) = players_of(player, state, you, res).first().copied() {
                search::reveal_until_matching(
                    state,
                    player,
                    res.rule_context(),
                    filter,
                    matched,
                    otherwise,
                );
            }
            None
        }
        Effect::RevealTopByNameThen {
            player,
            matched,
            otherwise,
            otherwise_effects,
        } => names::reveal_top_then(state, res, player, matched, otherwise, otherwise_effects),
        Effect::DrawRevealDiscardUnless { keep } => {
            let card = if let Some((drawn_before, replaced_before)) = res.draw_watch.take() {
                // The draw waited for its replacements and is settled now.
                // A card a replacement brought is not "it" (CR 614.11b).
                if state.draws_replaced != replaced_before {
                    return None;
                }
                state
                    .per_turn
                    .drawn
                    .get(drawn_before)
                    .map(|&(card, _)| card)
                    .filter(|&card| {
                        state
                            .object(card)
                            .is_some_and(|o| o.owner == you && o.zone == crate::zone::Zone::Hand)
                    })?
            } else {
                let watch = (state.per_turn.drawn.len(), state.draws_replaced);
                let drawn = state.draw_cards(you, 1);
                if drawn.is_empty() && !state.draws_to_offer.is_empty() {
                    // Run again, with the answer, once the draw is settled.
                    res.draw_watch = Some(watch);
                    return None;
                }
                *drawn.first()?
            };
            state.journal.record(GameEvent::Revealed {
                player: you,
                cards: vec![card],
            });
            let fits = state.object(card).is_some_and(|o| {
                eval::matches_with_context(keep, state, o, you, res.rule_context())
            });
            if fits {
                return None;
            }
            super::discard::discard_or_ask(state, res, &[(card, you)])
        }
        Effect::Connive { amount } => loot::start(state, res, amount, None),
        // Lane "effects".
        Effect::ConniveObject { target, amount } => loot::start_named(state, res, amount, target),
        Effect::BecomeUnprepared { target } => {
            super::lane_effects::unprepare(state, res, target);
            None
        }
        Effect::AsPlayer { who, effects } => {
            super::lane_effects::as_player(state, res, who, effects, op);
            None
        }
        Effect::EndTheTurn => {
            state.ending = Some(crate::state::Ending::Turn);
            None
        }
        Effect::EndCombatPhase => {
            super::lane_effects::end_combat_phase(state);
            None
        }
        Effect::PermanentsToOwners { filter } => {
            super::lane_effects::to_owners(state, res, filter);
            None
        }
        Effect::ReselectAttacked {
            creatures,
            players_only,
        } => super::reselect_attacked::start(state, res, creatures, players_only),
        Effect::Airbend { what } => {
            super::airbend::airbend(state, res, what);
            None
        }
        Effect::GainControlOfSpell { target } => {
            super::lane_effects::gain_control_of_spell(state, res, target);
            None
        }
        Effect::ExchangeLifeWithSource { player, toughness } => {
            super::lane_effects::exchange_life_with_source(state, res, player, toughness);
            None
        }
        Effect::Recruit { token } => loot::start(state, res, Amount::Fixed(1), Some(token)),
        Effect::DrawCardsFor { amount, who } => {
            // Every count is read before anybody draws: a draw is a later
            // event than the instruction's own numbers (CR 608.2c).
            let mut players = players_of(who, state, you, res);
            super::chosen::order_apnap(state, &mut players);
            let draws: Vec<(PlayerId, usize)> = players
                .into_iter()
                .map(|player| {
                    let n = super::amount_for_player(&amount, state, you, res, player);
                    (player, n as usize)
                })
                .collect();
            for (player, n) in draws {
                state.draw_cards(player, n);
            }
            None
        }
        // --- Conditional branches ---------------------------------------
        Effect::IfCastFromGraveyard { effects } => {
            if super::copying::was_cast_from_graveyard(state, res) {
                run_nested(state, res, effects)
            } else {
                None
            }
        }
        Effect::CopyResolvingSpell { controller } => {
            super::copying::copy_resolving(state, res, controller)
        }
        Effect::ExileSourceThenCastTransformed { cast } => {
            super::battle_defeat::start(state, res, cast)
        }
        Effect::PreventNextDamageFromSource { .. }
        | Effect::RedirectCombatDamageToYouThisTurn { .. } => {
            life::ice_combat::exec(state, res, op)
        }
        Effect::RedirectTargetSourceDamageThisTurn { .. }
        | Effect::RedirectNextChosenSourceDamageToTarget { .. }
        | Effect::ReflectNextChosenSourceDamage
        | Effect::PreventDamageFromTargetingCausesThisTurn { .. } => {
            life::batch57::exec(state, res, op)
        }
        Effect::SuspendCard { target, counters } => {
            library_finds::suspend(state, res, target, counters);
            None
        }
        Effect::ExileUntilManaValue { library, at_least } => {
            library_finds::exile_until_mana_value(state, res, library, at_least);
            None
        }
        Effect::IfKicked { then, otherwise } => {
            let kicked = state
                .object(res.on_stack)
                .is_some_and(crate::object::GameObject::kicked);
            let branch = if kicked { then } else { otherwise };
            run_nested(state, res, branch)
        }
        // The first target as it is now; a target that is gone was dropped
        // by CR 608.2b before anything here ran.
        Effect::IfTargetHadType { types, then } => {
            if res.targets.first().is_some_and(|first| {
                res.target_lki.as_ref().is_some_and(|targets| {
                    targets
                        .iter()
                        .any(|t| t.id == *first && t.chars.types.contains(types))
                })
            }) {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfTargetMatchesElse {
            filter,
            then,
            otherwise,
        } => {
            let holds = this_to_affect(state, res)
                .and_then(|id| state.object(id))
                .is_some_and(|object| {
                    eval::matches_with_context(filter, state, object, you, res.rule_context())
                });
            run_nested(state, res, if holds { then } else { otherwise })
        }
        Effect::IfTargetMatches { filter, then } => {
            let holds = res
                .targets
                .first()
                .and_then(|&t| state.object(t))
                .is_some_and(|o| {
                    eval::matches_with_context(filter, state, o, you, res.rule_context())
                });
            if holds {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfEventObjectMatches { filter, then } => {
            // CR 608.2h. A spell may have been countered or resolved
            // while its cast trigger was waiting.
            // COMPAT(rules_revision 9): only the current face was examined.
            let spell = (state.rules_revision >= 9)
                .then(|| super::event_object_as_seen(state, res))
                .flatten()
                .filter(|o| o.zone == crate::zone::Zone::Stack);
            let holds = spell.or_else(|| res.event_object.and_then(|t| state.object(t))).is_some_and(|o| {
                    eval::matches_with_context(filter, state, o, you, res.rule_context())
                });
            if holds {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfCreaturesDiedAtLeast { n, then } => {
            if state.per_turn.creatures_died >= n {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfResolvedTimesThisTurn { times, then } => {
            // The ability resolving is the stack object's; its count was
            // taken as it began to resolve (`resolve_stack_top`).
            let resolved = state
                .object(res.on_stack)
                .and_then(|o| o.ability)
                .map_or(0, |loc| {
                    let version = state.object(loc.source).map_or(0, |o| o.version);
                    state.per_turn.resolutions(loc.source, version, loc.index)
                });
            if resolved == times {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfActivatedThisTurnAtLeast { n, then } => {
            // Counted as the ability was activated (CR 602.2, the
            // activation in `engine/abilities.rs`), this one included, in
            // the turn's tally of that ability of that object — which a
            // source retains even after leaving (CR 608.2h–i).
            let version = source_version(state, res)
                .or_else(|| state.object(res.source).map(|o| o.version))
                .unwrap_or(0);
            let activated = state
                .object(res.on_stack)
                .and_then(|o| o.ability)
                .and_then(|loc| {
                    state
                        .ability_fires
                        .get(&(
                            baylee_core::ids::DamageSourceRef {
                                object: loc.source,
                                version: source_version(state, res).unwrap_or_else(|| {
                                    state.object(loc.source).expect("ability source").version
                                }),
                            },
                            loc.index,
                        ))
                        .copied()
                })
                .or_else(|| {
                    (res.on_stack == res.source).then(|| {
                        state
                            .ability_fires
                            .iter()
                            .filter_map(|((src, _), &count)| {
                                (src.object == res.source && src.version == version)
                                    .then_some(count)
                            })
                            .max()
                            .unwrap_or(0)
                    })
                })
                .unwrap_or(0);
            if activated >= u32::from(n) {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfNotLostLifeThisTurn { then } => {
            // Set by `GameState::change_life` for every loss, whether it
            // came from damage, an effect or a payment, and cleared at every
            // turn start.
            if !state.per_turn.life_lost[you.get() as usize] {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfControlGreatestCmc { filter, then } => {
            // Greatest cmc among filter-matching permanents; condition
            // holds when you control one of them (Padeem).
            let mut greatest = 0u32;
            let mut holds = false;
            for id in state.battlefield_seen() {
                let Some(obj) = state.object(id) else {
                    continue;
                };
                if !eval::matches_with_context(filter, state, obj, you, res.rule_context()) {
                    continue;
                }
                let cmc = obj.characteristics().mana_value();
                if cmc > greatest {
                    greatest = cmc;
                    holds = obj.controller == you;
                } else if cmc == greatest && obj.controller == you {
                    holds = true;
                }
            }
            if holds {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::IfNoCountersOnSelf { kind, then } => {
            // `is_some_and` and not `map_or(true, …)`: a source that is no
            // longer on the battlefield or in exile has not run out of
            // counters, it has stopped being a thing the sentence is about.
            if subjects::source(state, res).is_some_and(|r| subjects::is_current(state, r))
                && state
                    .object(res.source)
                    .is_some_and(|o| o.counters.get(kind) == 0)
            {
                return run_nested(state, res, then);
            }
            None
        }
        Effect::ExileIfDiesThisTurn { target } => {
            for id in zones::spec_objects(state, res, target) {
                if let Some(obj) = state.object(id)
                    && obj.zone == crate::zone::Zone::Battlefield
                {
                    let named = (id, obj.version);
                    if !state.per_turn.exile_if_dies.contains(&named) {
                        state.per_turn.exile_if_dies.push(named);
                    }
                }
            }
            None
        }
        // The delayed trigger retains the exact subject of this resolution.
        // An ability that never said "target" is about its source
        // ("sacrifice this creature", Dragon Whelp); one that targeted
        // and has no object target left is about nothing.
        Effect::WhenTargetDiesThisTurn { effects } => {
            let &card = res.targets.first()?;
            let version = state
                .object(card)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)?
                .version;
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::DiesThisTurn {
                    card,
                    version,
                    after,
                },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::ChooseColors {
            subject,
            max,
            duration,
        } => colors::choose(state, res, subject, max, duration),
        Effect::ChooseSourceLandwalk { duration } => Some(landwalk::choose(
            state,
            res,
            TargetSpec::ThisObject,
            true,
            &baylee_cards_dsl::Filter::Any,
            duration,
        )),
        Effect::ChooseLandwalk {
            target,
            basic_only,
            lands,
            duration,
        } => Some(landwalk::choose(
            state, res, target, basic_only, lands, duration,
        )),
        Effect::BecomeChosenCreatureType {
            filter,
            additive,
            duration,
        } => {
            super::creature_type::become_chosen(state, res, filter, additive, duration);
            None
        }
        Effect::AtNextUpkeep { effects } => {
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::NextUpkeep,
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::AtNextTurnsUpkeep { effects } => {
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::NextUpkeepOfAnyone,
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::ReturnSelfDuringNextUntap => {
            super::delayed_returns::schedule_untap(state, res);
            None
        }
        Effect::AtNextEndStepForCreatedTokens { effects } => {
            let source_version = source_version(state, res)
                .or_else(|| state.object(res.source).map(|object| object.version))
                .unwrap_or(0);
            for token in super::this_way::created_tokens(state, res) {
                if let Some(version) = state
                    .object(token)
                    .filter(|object| object.zone == crate::zone::Zone::Battlefield)
                    .map(|object| object.version)
                {
                    state.delayed.push(crate::state::DelayedTrigger {
                        controller: you,
                        when: crate::state::DelayedWhen::NextEndStep,
                        action: crate::state::DelayedAction::TriggerAbout {
                            source: res.source,
                            source_version,
                            effects,
                            text: res.text,
                            object: token,
                            version,
                            subject: None,
                        },
                    });
                }
            }
            None
        }
        Effect::AtNextEndStepAboutSubject { effects } => {
            if let Some(subject) = subjects::event_subject(state, res) {
                state.delayed.push(crate::state::DelayedTrigger {
                    controller: you,
                    when: crate::state::DelayedWhen::NextEndStep,
                    action: crate::state::DelayedAction::TriggerAbout {
                        source: res.source,
                        source_version: source_version(state, res)
                            .or_else(|| state.object(res.source).map(|o| o.version))
                            .unwrap_or(0),
                        effects,
                        text: res.text,
                        object: subject.object,
                        version: subject.version,
                        subject: None,
                    },
                });
            }
            None
        }
        Effect::AtNextEndStep { effects } | Effect::AtNextCleanup { effects } => {
            if state.archenemy().is_some() && matches!(op, Effect::AtNextEndStep { .. })
                && super::active::remember(state, res, effects) {
                return None;
            }
            // A source's own departure trigger may find its exact public-zone
            // successor (CR 400.7e). Remember that incarnation for the delayed
            // action (CR 603.7c), not the former battlefield incarnation.
            // Explicit targets retain their own identity rules.
            let about_ref = if res.targets.is_empty() && !res.targeted {
                subjects::moving_source(state, res).or_else(|| subjects::source(state, res))
            } else {
                subjects::this(state, res)
            };
            let action = match about_ref.map(|r| (r.object, r.version)) {
                Some((object, version)) => crate::state::DelayedAction::TriggerAbout {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                    object,
                    version,
                    subject: subjects::event_subject(state, res),
                },
                None => crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            };
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: if matches!(op, Effect::AtNextCleanup { .. }) {
                    crate::state::DelayedWhen::NextCleanup
                } else {
                    crate::state::DelayedWhen::NextEndStep
                },
                action,
            });
            None
        }
        // The delayed trigger is about the object `about` names as this
        // resolves, as the object it is now (CR 603.7c); naming nothing, it
        // is about nothing.
        Effect::AtEndOfCombat { about, effects }
        | Effect::AtEndOfCombatThisTurn { about, effects } => {
            let when = if matches!(op, Effect::AtEndOfCombatThisTurn { .. }) {
                crate::state::DelayedWhen::EndOfCombatThisTurn
            } else {
                crate::state::DelayedWhen::EndOfCombat
            };
            let action = match zones::spec_object(state, res, about)
                .and_then(|t| state.object(t).map(|o| (t, o.version)))
            {
                Some((object, version)) => crate::state::DelayedAction::TriggerAbout {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                    object,
                    version,
                    subject: subjects::event_subject(state, res),
                },
                None => crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            };
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when,
                action,
            });
            None
        }
        Effect::DamagedThisWayCantBeRegenerated => {
            super::regeneration::prevent_for_damaged(state, res);
            None
        }
        Effect::CantBeRegeneratedThisTurn { target } => {
            super::regeneration::prevent_for_targets(state, res, target);
            None
        }
        Effect::Discover { mana_value } => discover(state, res, u32::from(mana_value)),
        Effect::DiscoverAmount { mana_value } => {
            discover(state, res, amount2(&mana_value, state, you, res))
        }
        Effect::DiscardAnyThenDraw => super::discard_any::offer(state, res),
        Effect::ReturnFromGraveyardOf { whose, filter } => {
            let owner = players_of(whose, state, you, res).first().copied()?;
            let options: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Graveyard(owner))
                .iter()
                .copied()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .collect();
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::ReturnFromGraveyardOf);
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::FromGraveyard,
                total: None,
            })
        }
        // The top of the pile is the end of the list (CR 404.2), and the card
        // joins the resolution's targets and what is remembered of them, which
        // is what lets the next instruction return it and the one after follow
        // it. `res.targeted` stays false: nothing was targeted (CR 115.1).
        Effect::TopOfYourGraveyard { filter } => {
            let card = state
                .zones
                .list(ZoneLocation::Graveyard(you))
                .iter()
                .rev()
                .filter_map(|id| state.object(*id))
                .find(|o| eval::matches_with_context(filter, state, o, you, res.rule_context()))?;
            let lki = TargetLki {
                id: card.id,
                version: card.version,
                controller: card.controller,
                chars: card.characteristics().clone(),
            };
            res.targets.push(lki.id);
            res.target_lki.get_or_insert_default().push(lki);
            None
        }
        // As `WhenTargetDiesThisTurn`, about the source.
        Effect::WhenSourceDiesThisTurn { effects } => {
            let source = subjects::source(state, res)
                .filter(|source| subjects::on_battlefield(state, *source))?;
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::DiesThisTurn {
                    card: source.object,
                    version: source.version,
                    after,
                },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source.version,
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::DestroyTargetSlots { targets, no_regen } => {
            super::target_groups::destroy(state, res, targets, no_regen);
            None
        }
        Effect::DestroyRandom { filter } => {
            let options: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .collect();
            if options.is_empty() {
                return None;
            }
            let picked = options[state.rng.below(options.len() as u64) as usize];
            sba::destroy(state, picked);
            None
        }
        Effect::RevealTopPutOntoBattlefield { count, picks } => {
            let n = amount2(&count, state, you, res);
            super::reveal_put::start(state, res, n, picks)
        }
        Effect::PickEach { from, picks, rest } => {
            super::pick_each::start(state, res, from, picks, rest, op)
        }
        Effect::CantAttackPlayer {
            who,
            player,
            permanents,
            duration,
        } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let attackers = players_of(who, state, you, res);
            crate::combat::attack_bans::impose(
                state, res.source, &attackers, player, permanents, duration,
            );
            None
        }
        Effect::CantAttackYouNextTurn { players } => {
            super::lane_effects2::cant_attack_you_next_turn(state, res, players);
            None
        }
        Effect::AskPlayers { players, needs } => {
            super::ask_players::start(state, res, players, needs)
        }
        Effect::PlayersSearch {
            players,
            filter,
            count,
            find,
            shuffle,
        } => {
            let count = u8::try_from(amount2(&count, state, you, res)).unwrap_or(u8::MAX);
            let players = players_of(players, state, you, res);
            super::search_group::begin_for(state, res, players, filter, count, find, shuffle)
        }
        Effect::PlayRemembered {
            filter,
            grant,
            duration,
            limit,
        } => {
            super::play_remembered::exec(state, res, filter, grant, duration, limit);
            None
        }
        Effect::PlayerScries { player, amount } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let n = amount2(&amount, state, you, res);
            super::ask_players::scry(state, res, player, n)
        }
        // Sword of the Ages: "then exile this artifact and those creature
        // cards", each from where its cost put it and only while it is still
        // that card there (CR 400.7).
        Effect::ExileSourceAndSacrificed => {
            let paid = state.object(res.on_stack).and_then(|o| o.paid.clone());
            let mut cards: Vec<(ObjectId, u32)> = paid
                .as_ref()
                .and_then(|p| p.source_after_cost)
                .map(|r| (r.object, r.version))
                .into_iter()
                .collect();
            if let Some(paid) = &paid {
                cards.extend(
                    paid.sacrificed_many
                        .iter()
                        .map(|(id, version, _)| (*id, *version)),
                );
            }
            for (id, version) in cards {
                let Some(owner) = state
                    .object(id)
                    .filter(|o| o.version == version && o.zone == crate::zone::Zone::Graveyard)
                    .map(|o| o.owner)
                else {
                    continue;
                };
                let _ = state.move_object(
                    id,
                    ZoneLocation::Exile(owner),
                    crate::zone::ZonePosition::Top,
                    Cause::Effect,
                );
            }
            None
        }
        Effect::NextDrawLooksAtTop { count } => {
            // X is read as the ability resolves and kept with the effect,
            // which waits for the controller's next draw this turn.
            let count = amount2(&count, state, you, res);
            let timestamp = state.next_timestamp();
            let modifier = baylee_cards_dsl::Modifier::NextDrawFromTop { count };
            state.effects.register(crate::effects::ContinuousEffect {
                id: baylee_core::ids::EffectId::new(0),
                source: subjects::source(state, res).map(|source| source.object),
                controller: you,
                origin: crate::effects::EffectOrigin::Resolution,
                layer: modifier.layer(),
                timestamp,
                duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
                filter: crate::effects::EffectFilter::Dsl(&baylee_cards_dsl::Filter::Any),
                modifier,
            });
            None
        }
        Effect::NextSpellThisTurnHasImprovise => {
            if let Some(flag) = state
                .per_turn
                .improvise_next_spell
                .get_mut(usize::from(you.get()))
            {
                *flag = true;
            }
            None
        }
        Effect::NextSpellThisTurnCostsLess(amount) => {
            let amount = amount2(&amount, state, you, res);
            if let Some(reduction) = state
                .per_turn
                .next_spell_cost_reduction
                .get_mut(usize::from(you.get()))
            {
                *reduction = reduction.saturating_add(amount);
            }
            None
        }
        Effect::ReduceNextSpellCost {
            who,
            filter,
            generic,
            mana,
            colored_only,
            next_only,
            duration,
        } => {
            let generic_amt = amount2(&generic, state, you, res);
            let mut seats = baylee_core::ids::SeatSet::new();
            for p in players_of(who, state, you, res) {
                if !state.has_left(p) {
                    seats.insert(p);
                }
            }
            if seats.is_empty() {
                return None;
            }
            let origin = if next_only {
                crate::effects::EffectOrigin::NextMatchingSpell
            } else {
                crate::effects::EffectOrigin::Resolution
            };
            let fx_filter = crate::effects::EffectFilter::DslControlledBy(filter, seats);
            let source = (res.source != ObjectId::NO_SOURCE).then_some(res.source);
            if generic_amt > 0 {
                let ts = state.next_timestamp();
                let id = state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source,
                    controller: you,
                    origin,
                    layer: baylee_cards_dsl::Layer::Text,
                    timestamp: ts,
                    duration,
                    filter: fx_filter,
                    modifier: baylee_cards_dsl::Modifier::SpellsCostLess(generic_amt),
                });
                state
                    .effect_text_overrides
                    .push((id, crate::text_changes::TextOrigin::Frozen(res.text)));
            }
            if mana != baylee_core::mana::ManaCost::ZERO {
                let ts = state.next_timestamp();
                let id = state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source,
                    controller: you,
                    origin,
                    layer: baylee_cards_dsl::Layer::Text,
                    timestamp: ts,
                    duration,
                    filter: fx_filter,
                    modifier: baylee_cards_dsl::Modifier::SpellsCostLessMana {
                        cost: mana,
                        colored_only,
                    },
                });
                state
                    .effect_text_overrides
                    .push((id, crate::text_changes::TextOrigin::Frozen(res.text)));
            }
            None
        }
        Effect::WheneverYouAttackThisTurn { effects } => {
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::YouAttackThisTurn { after },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::WheneverTappedForManaThisTurn {
            by,
            filter,
            effects,
        } => {
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::TappedForManaThisTurn { by, filter, after },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::WhenTargetAttacksAndIsntBlockedThisTurn { effects } => {
            let &card = res.targets.first()?;
            let version = state
                .object(card)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)?
                .version;
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::AttacksAndIsntBlockedThisTurn {
                    card,
                    version,
                    after,
                },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::DestroyAllThenForEachDestroyed {
            filter,
            no_regen,
            effects,
        } => {
            super::destruction_receipts::execute(state, res, filter, no_regen, effects, op);
            None
        }
        Effect::WheneverCombatEventThisTurn { .. } => {
            combat_watches::start(state, res, op);
            None
        }
        Effect::ForEachMatching { effects, .. } | Effect::ForEachTarget { effects } => {
            super::for_each::step(state, res, effects, op)
        }
        Effect::WheneverOneOrMoreDealCombatDamageToPlayerThisTurn { filter, effects } => {
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::OneOrMoreDealCombatDamageToPlayerThisTurn {
                    filter,
                    after,
                },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::WheneverCreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn { effects } => {
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when:
                    crate::state::DelayedWhen::CreatureAttacksYouOrYourPlaneswalkerUntilYourNextTurn {
                        after,
                    },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::WheneverTargetDealtDamageThisTurn { by, effects } => {
            let &card = res.targets.first()?;
            let version = state
                .object(card)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)?
                .version;
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::DealtDamageThisTurn {
                    card,
                    version,
                    by,
                    after,
                },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::DealHalfOfSpellDamage { spell } => super::half_damage::start(state, res, spell),
        Effect::ReturnPerBlockedDeath { filter } => {
            super::blocked_returns::start(state, res, filter)
        }
        Effect::MoveTargetAuraToAnother { types } => {
            let &aura = res.targets.first()?;
            let host = state.object(aura).and_then(|o| o.attached_to)?;
            let host_types = state
                .object(host)
                .map_or_default(|o| o.characteristics().types.intersection(types));
            if host_types.is_empty() {
                return None;
            }
            let options: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|&id| {
                    id != host
                        && id != aura
                        && state
                            .object(id)
                            .is_some_and(|o| o.characteristics().types.intersects(host_types))
                        && crate::aura_bindings::can_attach(state, aura, id)
                })
                .collect();
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::MoveAura { aura });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::Generic,
                total: None,
            })
        }
        // CR 701.12c, all or nothing (701.12a): each side's change must be
        // one its player's life can make.
        Effect::ExchangeLifeTotals { with } => {
            let other = players_of(with, state, you, res).first().copied()?;
            super::several_players::exchange_life_totals(state, you, other);
            None
        }
        Effect::TargetPlayersExchangeLifeTotals => {
            if let [one, other] = super::several_players::targeted(state, res)[..] {
                super::several_players::exchange_life_totals(state, one, other);
            }
            None
        }
        Effect::GainControlAll { filter, to } => {
            let player = players_of(to, state, you, res).first().copied()?;
            let changes: Vec<(ObjectId, PlayerId)> =
                if matches!(filter, baylee_cards_dsl::Filter::This) {
                    subjects::source(state, res)
                        .filter(|s| subjects::on_battlefield(state, *s))
                        .map(|s| (s.object, player))
                        .into_iter()
                        .collect()
                } else {
                    state
                        .battlefield_seen()
                        .filter(|id| {
                            state.object(*id).is_some_and(|o| {
                                eval::matches_with_context(
                                    filter,
                                    state,
                                    o,
                                    you,
                                    res.rule_context(),
                                )
                            })
                        })
                        .map(|id| (id, player))
                        .collect()
                };
            super::gain_control(state, &changes);
            None
        }
        Effect::DestroyAurasOnTargets => {
            let hosts: Vec<ObjectId> = res
                .targets
                .iter()
                .chain(res.second_targets.iter())
                .copied()
                .collect();
            let auras: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        o.attached_to.is_some_and(|h| hosts.contains(&h))
                            && o.characteristics()
                                .subtypes
                                .contains(baylee_core::generated::subtypes::enchantment::AURA)
                    })
                })
                .collect();
            sba::destroy_all(state, &auras, false);
            None
        }
        Effect::ChoosePlayerFrom { among } => {
            let options = players_of(among, state, you, res);
            match options.as_slice() {
                [] => {
                    res.chosen_player = None;
                    None
                }
                [only] => {
                    res.chosen_player = Some(*only);
                    res.subject.note_captured_players(&[*only]);
                    None
                }
                _ => {
                    res.awaiting = Some(AwaitingOp::ChoosePlayerFrom);
                    Some(Pending::ChoosePlayer {
                        player: you,
                        options,
                    })
                }
            }
        }
        Effect::ChoosePlayerAtRandom { among } => {
            let options = players_of(among, state, you, res);
            res.chosen_player = match options.as_slice() {
                [] => None,
                [only] => Some(*only),
                many => {
                    let idx = state.rng.below(many.len() as u64) as usize;
                    Some(many[idx])
                }
            };
            if let Some(p) = res.chosen_player {
                res.subject.note_captured_players(&[p]);
            }
            None
        }
        // The player as this resolves; each target, until end of turn.
        Effect::CantBeBlockedByPlayerThisTurn { by } => {
            let player = players_of(by, state, you, res).first().copied()?;
            let modifier = baylee_cards_dsl::Modifier::CantBeBlockedByPlayer(player);
            let timestamp = state.next_timestamp();
            for target in res.targets.clone() {
                let Some(obj) = state.object(target) else {
                    continue;
                };
                if obj.zone != crate::zone::Zone::Battlefield {
                    continue;
                }
                let filter = crate::effects::EffectFilter::object(state, target);
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: modifier.layer(),
                    timestamp,
                    duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
                    filter,
                    modifier,
                });
            }
            None
        }
        Effect::PlayerMayPayItsManaCostOr { player, effect } => {
            super::own_mana_cost::offer(state, res, player, effect)
        }
        Effect::DestroyAllExceptChosen { filter, keep } => {
            let options: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .collect();
            if options.is_empty() {
                return None;
            }
            let max = u8::try_from(options.len()).unwrap_or(u8::MAX).min(keep);
            res.awaiting = Some(AwaitingOp::DestroyAllExcept { filter });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 0,
                max,
                prompt: ChoicePrompt::Keep,
                total: None,
            })
        }
        Effect::DiscardCount { who, count } => {
            let n = u8::try_from(amount2(&count, state, you, res)).unwrap_or(u8::MAX);
            super::discard::start_chain(state, res, who, n, false)
        }
        Effect::Repeat { times, effects } => {
            // Read once, as the instruction begins (CR 608.2c). Bounded so a
            // nonsense count is a number and not an allocation.
            let n = amount2(&times, state, you, res).min(REPEAT_CAP);
            let once = program(state, effects);
            let mut program = Vec::with_capacity(once.len() * n as usize);
            for _ in 0..n {
                program.extend_from_slice(&once);
            }
            if program.is_empty() {
                return None;
            }
            let targets = res.targets.clone();
            super::run_nested_with(state, res, program, targets)
        }
        // One pass, then the same op again as its check: the pass is spliced
        // into this program (so a question inside it suspends and resumes
        // like any other), and `this_way_from` marks where it began, which
        // is how the op tells a check from a first entry.
        Effect::RepeatWhile { effects, condition } => {
            let again = match res.this_way_from {
                None => true,
                Some(_) => resolution_condition(state, res, condition),
            };
            if again {
                res.this_way_from = Some(state.journal.len());
                let mut pass = program(state, effects);
                pass.push(op);
                let next = res.pc + 1;
                res.effects.splice(next..next, pass);
            } else {
                res.this_way_from = None;
            }
            None
        }
        Effect::PutAnyFromHandOnBottom => {
            let hand = state.zones.list(ZoneLocation::Hand(you)).clone();
            if hand.is_empty() || state.has_left(you) {
                return None;
            }
            let max = u8::try_from(hand.len()).unwrap_or(u8::MAX);
            res.awaiting = Some(AwaitingOp::HandToBottom);
            Some(Pending::ChooseCards {
                player: you,
                options: hand,
                min: 0,
                max,
                prompt: ChoicePrompt::PutOnBottom,
                total: None,
            })
        }
        Effect::ExileDamagedThisWayIfDies => {
            for id in super::this_way::damaged_permanents(state, res) {
                if let Some(obj) = state.object(id)
                    && obj.zone == crate::zone::Zone::Battlefield
                {
                    let named = (id, obj.version);
                    if !state.per_turn.exile_if_dies.contains(&named) {
                        state.per_turn.exile_if_dies.push(named);
                    }
                }
            }
            None
        }
        Effect::NthResolutionThisTurn { effects } => {
            // This resolution is the ability's nth this turn, counted in the
            // turn's per-ability tally. A spell has no ability to count.
            let key = state
                .object(res.on_stack)
                .and_then(|o| o.ability)
                .map(|loc| {
                    (
                        baylee_core::ids::DamageSourceRef {
                            object: loc.source,
                            version: source_version(state, res).unwrap_or_else(|| {
                                state.object(loc.source).expect("ability source").version
                            }),
                        },
                        loc.index,
                    )
                })?;
            let nth = state.ability_fires.get(&key).copied().unwrap_or(0) + 1;
            state.ability_fires.insert(key, nth);
            let index = usize::try_from(nth - 1).ok()?;
            let this_time = effects.get(index..=index)?;
            run_nested(state, res, this_time)
        }
        // The seat is the ability's controller and the source is its
        // object, which is the same pair `condition_holds` is handed at an
        // activation gate and at an intervening `if` — one reader, so a
        // card cannot mean two different things by one sentence depending
        // on where it printed it.
        Effect::IfCondition {
            condition,
            then,
            otherwise,
        } => {
            let holds = resolution_condition(state, res, condition)
                && !super::asks_for_a_source_that_left(state, res, condition);
            run_nested(state, res, if holds { then } else { otherwise })
        }
        // CR 705.1, 705.2: one flip, from the seeded stream, won or lost
        // by the player who flipped; the journal says which, so the log
        // and a replay agree on it.
        Effect::FlipCoinLifeExchangeRepeat {
            opponent,
            initial,
            multiplier,
        } => super::coin_stakes::start(state, res, opponent, initial, multiplier),
        Effect::FlipCoin { won, lost } => {
            match super::coin::flip(
                state,
                res,
                you,
                super::CoinContinuation::FlipBranches { won, lost },
            ) {
                super::coin::Flip::Outcome(heads) => {
                    if heads {
                        res.subject.coins_won = res.subject.coins_won.saturating_add(1);
                    }
                    run_nested(state, res, if heads { won } else { lost })
                }
                super::coin::Flip::Wait(pending) => Some(*pending),
            }
        }
        Effect::FlipCoins {
            count,
            stop_on_loss,
            per_win,
            if_won_all,
        } => super::coin::flip_coins(state, res, count, stop_on_loss, per_win, if_won_all),
        Effect::FlipUntilLose {
            max_flips,
            per_win,
            after,
        } => super::coin::flip_until_lose(state, res, max_flips, per_win, after),
        Effect::RollDice {
            count,
            sides,
            modifier,
        } => {
            let dice = amount2(&count, state, you, res);
            let result = super::dice::roll_dice(state, you, dice, sides, modifier);
            res.subject.last_die_roll = Some(result);
            None
        }
        Effect::RollDiceEx {
            count,
            sides,
            add_modifier,
            sub_modifier,
            mode,
        } => {
            let dice = amount2(&count, state, you, res);
            let add_mod = amount2(&add_modifier, state, you, res);
            let sub_mod = amount2(&sub_modifier, state, you, res);
            let outcome =
                super::dice::roll_dice_ex(state, you, dice, sides, add_mod, sub_mod, mode);
            res.subject.last_die_roll = Some(outcome.value);
            res.subject.last_dice_stats = Some([
                outcome.even,
                outcome.odd,
                outcome.max_face,
                outcome.distinct,
            ]);
            None
        }
        Effect::IfDieRollInRange {
            min,
            max,
            then,
            otherwise,
        } => {
            let roll = res.subject.last_die_roll.unwrap_or(0);
            let branch = if roll >= u32::from(min) && roll <= u32::from(max) {
                then
            } else {
                otherwise
            };
            run_nested(state, res, branch)
        }
        Effect::GrantProtectionFromChosenColorUntilEot { filter } => {
            super::wave3_ops::grant_protection_from_chosen_color(state, res, filter);
            None
        }
        Effect::RepeatEach { domain, effects } => {
            super::wave3_ops::repeat_each(state, res, domain, effects, op)
        }
        Effect::RepeatEachObject {
            zone,
            filter,
            only_found,
            then,
        } => super::wave12a::repeat_each_object(state, res, zone, filter, only_found, then, op),
        Effect::RevealUntilThen {
            library,
            filter,
            count,
            max_revealed,
            exile_while_revealing,
            found,
            rest,
            then,
        } => super::wave12a::reveal_until_then(
            state,
            res,
            library,
            filter,
            count,
            max_revealed,
            exile_while_revealing,
            found,
            rest,
            then,
        ),
        Effect::RepeatProcess {
            effects,
            max_times,
            pre_condition,
            post_condition,
            optional,
            optional_before_first,
            per_pass_this_way,
        } => repeat_process(
            state,
            res,
            op,
            PlayerRel::You,
            effects,
            max_times,
            pre_condition,
            post_condition,
            optional,
            optional_before_first,
            per_pass_this_way,
        ),
        Effect::RepeatProcessFor {
            decider,
            effects,
            max_times,
            pre_condition,
            post_condition,
            optional_before_first,
            per_pass_this_way,
        } => repeat_process(
            state,
            res,
            op,
            decider,
            effects,
            max_times,
            pre_condition,
            post_condition,
            true,
            optional_before_first,
            per_pass_this_way,
        ),
        Effect::ChooseCard {
            chooser,
            zone,
            filter,
            min,
            max,
            movement,
            then,
        } => super::wave3_ops::choose_card_start(
            state, res, chooser, zone, filter, min, max, movement, then,
        ),
        Effect::ChooseCardEx {
            chooser,
            zone,
            filter,
            min,
            max,
            reveal_chosen,
            movement,
            not_chosen_movement,
            then,
            for_unchosen,
        } => super::wave13a::choose_card_ex(
            state,
            res,
            chooser,
            zone,
            filter,
            min,
            max,
            reveal_chosen,
            movement,
            not_chosen_movement,
            then,
            for_unchosen,
            op,
        ),
        Effect::SeparateIntoTwoPiles {
            separator,
            pile_chooser,
            zone,
            filter,
            only_found,
            chosen_pile,
            unchosen_pile,
        } => super::wave13a::separate_into_two_piles(
            state,
            res,
            separator,
            pile_chooser,
            zone,
            filter,
            only_found,
            chosen_pile,
            unchosen_pile,
            op,
        ),
        Effect::SeparateFaceDownAndFaceUp {
            separator,
            pile_chooser,
            library,
            count,
            chosen_pile,
            unchosen_pile,
        } => super::wave13a::separate_face_down_and_face_up(
            state,
            res,
            separator,
            pile_chooser,
            library,
            count,
            chosen_pile,
            unchosen_pile,
            op,
        ),
        Effect::PeekAndReveal {
            library,
            count,
            reveal_all,
            reveal_chosen,
            filter,
            min_pick,
            max_pick,
            picked,
            rest,
            if_picked,
        } => super::wave3_ops::peek_and_reveal_start(
            state,
            res,
            library,
            count,
            reveal_all,
            reveal_chosen,
            filter,
            min_pick,
            max_pick,
            picked,
            rest,
            if_picked,
        ),
        Effect::RevealFromHand {
            who,
            filter,
            min,
            max,
            if_revealed,
        } => {
            super::wave3_ops::reveal_from_hand_start(state, res, who, filter, min, max, if_revealed)
        }
        Effect::RevealTop {
            player,
            count,
            filter,
            if_matches,
            otherwise,
        } => super::wave3_ops::reveal_top(state, res, player, count, filter, if_matches, otherwise),
        Effect::IfEventPowerAtLeast { n, then, otherwise } => {
            let power = res
                .event_object
                .and_then(|id| state.object(id))
                .and_then(|o| o.characteristics().power)
                .unwrap_or(0);
            let branch = if power >= n { then } else { otherwise };
            let targets: SmallVec<[ObjectId; 2]> = res.event_object.into_iter().collect();
            let ops = program(state, branch);
            run_nested_with(state, res, ops, targets)
        }
        // --- Effects, emblems, and the misc tail -------------------------
        // A departed player's resolution goes on without them (CR 608.2m),
        // but it creates nothing for them and gives them control of nothing.
        // An emblem is owned by the player who gets it (CR 114.2), and a
        // copy of a spell by the player it is put on the stack under
        // (CR 707.10), so neither is created (CR 800.4d); nothing changes to
        // their control (CR 800.4b).
        Effect::CreateEmblem { .. }
        | Effect::CopyTargetSpell { .. }
        | Effect::CopyTargetAbility
        | Effect::CopyEventSpellOrAbility
        | Effect::TargetsCopyEventSpellUntilEndOfTurn
        | Effect::CopyThisSpell { .. }
        | Effect::CreateContinuousEffect {
            modifier: baylee_cards_dsl::Modifier::GainControl,
            ..
        } if state.has_left(you) => None,
        // CR 611.2b: a "for as long as you control" that is already over
        // does nothing.
        Effect::CreateContinuousEffect {
            duration: baylee_cards_dsl::Duration::WhileYouControlSource,
            ..
        } if !source_still_yours(state, res, you) => None,
        // … and so does a "for as long as this remains tapped".
        Effect::CreateContinuousEffect {
            duration: baylee_cards_dsl::Duration::WhileSourceTapped { .. },
            ..
        } if !source_still_tapped(state, res) => None,
        Effect::AttackWithoutTappingWhileSourceUntappedThisCombat => {
            if let Some(source) = subjects::source(state, res)
                && subjects::on_battlefield(state, source)
            {
                let timestamp = state.next_timestamp();
                let modifier =
                    baylee_cards_dsl::Modifier::AttackWithoutTappingWhileSourceUntapped {
                        source_version: source.version,
                    };
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(source.object),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: modifier.layer(),
                    timestamp,
                    duration: baylee_cards_dsl::Duration::UntilEndOfCombat,
                    filter: crate::effects::EffectFilter::Dsl(
                        &baylee_cards_dsl::Filter::YOUR_CREATURE,
                    ),
                    modifier,
                });
            }
            None
        }
        Effect::CreateContinuousEffect {
            layer,
            filter,
            modifier,
            duration,
        } => {
            if !super::continuous_subjects::source_duration_starts(state, res, duration) {
                return None;
            }
            if matches!(
                duration,
                baylee_cards_dsl::Duration::WhileSourceTapped { .. }
            ) && !subjects::source(state, res)
                .is_some_and(|source| subjects::on_battlefield(state, source))
            {
                return None;
            }
            let bound_seats = super::active::controller(state, res, filter)
                .or_else(|| resolution_bound_seats(state, res, you, &modifier));
            if matches!(bound_seats.as_deref(), Some([])) {
                return None;
            }
            let filters = if matches!(filter, baylee_cards_dsl::Filter::This) {
                // Nothing to become anything: the ability said "target" and
                // was activated with none, or its object is gone, so this
                // half of its sentence has no subject and registers nothing.
                let this = this_to_affect(state, res)?;
                smallvec::smallvec![crate::effects::EffectFilter::object(state, this)]
            } else {
                bound_now_with_context(
                    state,
                    filter,
                    &modifier,
                    you,
                    res.rule_context(),
                    bound_seats.as_deref(),
                )
            };
            let timestamp = state.next_timestamp();
            for filter in filters {
                if !crate::permanent_guards::permits_resolution_effect(state, filter, modifier, you)
                    || !state.source_duration_holds(duration, res.source, you, filter)
                {
                    continue;
                }
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer,
                    timestamp,
                    duration,
                    filter,
                    modifier,
                });
            }
            if matches!(modifier, baylee_cards_dsl::Modifier::GrantStatic { .. }) {
                state.refresh_characteristics();
                crate::effects::sync_granted_statics(state);
            }
            None
        }
        Effect::AddTempModifier {
            target,
            modifier,
            duration,
        } => super::wave14d::exec_add_temp_modifier(state, res, target, modifier, duration),
        Effect::AddGlobalTempModifier {
            filter,
            modifier,
            duration,
        } => super::wave14d::exec_add_global_temp_modifier(state, res, filter, modifier, duration),
        Effect::PreventNextDamageWithThen {
            sources,
            recipients,
            combat_only,
            then,
        } => super::wave14d::exec_prevent_next_damage_with_then(
            state,
            res,
            sources,
            recipients,
            combat_only,
            then,
        ),
        Effect::GainControlEx {
            target,
            to,
            duration,
            untap,
            haste_until_eot,
        } => super::wave14d::exec_gain_control_ex(
            state,
            res,
            target,
            to,
            duration,
            untap,
            haste_until_eot,
        ),
        Effect::GainControlAllEx {
            filter,
            to,
            duration,
            untap,
            haste_until_eot,
        } => super::wave14d::exec_gain_control_all_ex(
            state,
            res,
            filter,
            to,
            duration,
            untap,
            haste_until_eot,
        ),
        Effect::EmpowerJace { token, amount } => super::empower::start(state, res, token, amount),
        Effect::Empower { token, amount } => {
            let Ok(n) = u16::try_from(super::amount2(&amount, state, res.controller, res)) else {
                state.numeric_failure = Some("empower counter instruction exceeds u16");
                return None;
            };
            super::empower::start(state, res, token, n)
        }
        Effect::ModifyEvent { modifier, duration } => {
            if !super::continuous_subjects::source_duration_starts(state, res, duration) {
                return None;
            }
            let subject =
                subjects::event(state, res).filter(|r| subjects::is_current(state, *r))?;
            let filter = crate::effects::EffectFilter::ObjectIs(subject.object, subject.version);
            if !crate::permanent_guards::permits_resolution_effect(state, filter, modifier, you)
                || !state.source_duration_holds(duration, res.source, you, filter)
            {
                return None;
            }
            let timestamp = state.next_timestamp();
            state.effects.register(crate::effects::ContinuousEffect {
                id: baylee_core::ids::EffectId::new(0),
                source: Some(res.source),
                controller: you,
                origin: crate::effects::EffectOrigin::Resolution,
                layer: modifier.layer(),
                timestamp,
                duration,
                filter,
                modifier,
            });
            if matches!(modifier, baylee_cards_dsl::Modifier::GrantStatic { .. }) {
                state.refresh_characteristics();
                crate::effects::sync_granted_statics(state);
            }
            None
        }
        Effect::ModifyTargets { modifier, duration } => {
            // A card that is not in exile is never cast from there.
            let duration = if duration == baylee_cards_dsl::Duration::UntilCastFromExile
                && !subjects::source(state, res)
                    .filter(|source| subjects::is_current(state, *source))
                    .and_then(|source| state.object(source.object))
                    .is_some_and(|source| source.zone == crate::zone::Zone::Exile)
            {
                baylee_cards_dsl::Duration::Indefinitely
            } else {
                duration
            };
            if !super::continuous_subjects::source_duration_starts(state, res, duration) {
                return None;
            }
            if (matches!(modifier, baylee_cards_dsl::Modifier::GainControl) && state.has_left(you))
                || (matches!(duration, baylee_cards_dsl::Duration::WhileYouControlSource)
                    && !source_still_yours(state, res, you))
            {
                return None;
            }
            if matches!(
                duration,
                baylee_cards_dsl::Duration::WhileSourceTapped { .. }
            ) && !subjects::source(state, res)
                .is_some_and(|source| subjects::on_battlefield(state, source))
            {
                return None;
            }
            let timestamp = state.next_timestamp();
            for &target in &res.targets {
                let Some(reference) = super::continuous_subjects::target_said(state, res, target, modifier) else {
                    continue;
                };
                let filter =
                    crate::effects::EffectFilter::ObjectIs(reference.object, reference.version);
                if !crate::permanent_guards::permits_resolution_effect(state, filter, modifier, you)
                    || !state.source_duration_holds(duration, res.source, you, filter)
                {
                    continue;
                }
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: modifier.layer(),
                    timestamp,
                    duration,
                    filter,
                    modifier,
                });
            }
            if matches!(modifier, baylee_cards_dsl::Modifier::GrantStatic { .. }) {
                state.refresh_characteristics();
                crate::effects::sync_granted_statics(state);
            }
            None
        }
        Effect::Earthbend(n) => {
            // CR 701.66a, in the order the rule says it. The land is the
            // first target, still on the battlefield — a target that became
            // illegal left the list at CR 608.2b.
            let land = res.targets.first().copied().filter(|t| {
                state
                    .object(*t)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
            })?;
            let timestamp = state.next_timestamp();
            for modifier in EARTHBEND_ANIMATION {
                // Bound to the object, version and all: the land that comes
                // back is a new object and none of this applies to it
                // (CR 400.7), so it returns a land and not a 0/0 that dies
                // again.
                let filter = crate::effects::EffectFilter::object(state, land);
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: modifier.layer(),
                    timestamp,
                    duration: baylee_cards_dsl::Duration::Indefinitely,
                    filter,
                    modifier,
                });
            }
            crate::replacement::put_counters_by(
                state,
                res.controller,
                land,
                baylee_cards_dsl::CounterKind::P1P1,
                n,
            );
            // The delayed trigger, controlled by whoever controlled this
            // ability and sourced where it is (CR 603.7d, 603.7e). Created
            // after the counters, so nothing that happened before it can
            // set it off (CR 603.7a).
            if let Some(version) = state.object(land).map(|o| o.version) {
                let after = state.journal.last_seq();
                state.delayed.push(crate::state::DelayedTrigger {
                    controller: you,
                    when: crate::state::DelayedWhen::DiesOrIsExiled {
                        card: land,
                        version,
                        after,
                    },
                    action: crate::state::DelayedAction::Trigger {
                        source: res.source,
                        source_version: source_version(state, res)
                            .or_else(|| state.object(res.source).map(|o| o.version))
                            .unwrap_or(0),
                        effects: EARTHBEND_RETURN,
                        text: crate::text_changes::TextChangeMap::IDENTITY,
                    },
                });
            }
            None
        }
        Effect::IncreaseSpeed => {
            if let Some(player) = state.players.get_mut(usize::from(you.get()))
                && (1..4).contains(&player.speed)
            {
                player.speed += 1;
                state.board_state_changed();
            }
            None
        }
        Effect::BecomeMonarch(rel) => {
            // One monarch at a time (CR 726.3), so one player at most.
            if let Some(&player) = players_of(rel, state, you, res).first() {
                state.set_monarch(player);
            }
            None
        }
        Effect::TakeInitiative(rel) => {
            // One player holds the initiative at a time (CR 725.3); taking it
            // when already holding it still triggers venture into Undercity.
            if let Some(&player) = players_of(rel, state, you, res).first() {
                state.take_initiative(player);
            }
            None
        }
        Effect::Reflexive {
            when,
            effects,
            target,
        } => {
            reflexive::arm(state, res, when, effects, target);
            None
        }
        Effect::ReflexiveAbility {
            when,
            once,
            remember,
        } => {
            reflexive::arm_ability(state, res, when, once, remember);
            None
        }
        Effect::ReflexiveTrigger {
            when,
            once,
            condition,
            targets,
            remember,
            effects,
        } => {
            reflexive::arm_general(
                state, res, when, once, condition, targets, remember, effects,
            );
            None
        }
        Effect::BecomeSaddled => {
            if let Some(source) = subjects::source(state, res)
                .filter(|source| subjects::on_battlefield(state, *source))
                && let Some(object) = state.object_mut(source.object)
                && !object.riders.contains(&crate::object::Rider::Saddled)
            {
                object.riders.push(crate::object::Rider::Saddled);
                state.invalidate_projections();
            }
            None
        }
        Effect::ReturnExiledGroupLandsTapped => {
            super::delayed_returns::return_exiled(state, res, |card| {
                card.characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::LAND)
            });
            None
        }
        Effect::JoinBlock {
            creatures,
            attacker,
        } => {
            super::put_blocking::join(state, res, creatures, attacker);
            None
        }
        Effect::ExileFaceDown { cards, seen_by } => {
            super::hidden_exile::exile_face_down(state, res, cards, seen_by);
            None
        }
        Effect::PutOnTopInAnyOrder { cards } => {
            super::graveyard_top::any_order(state, res, cards)
        }
        Effect::ShuffleBelowTop { keep } => {
            state.shuffle_library_below(you, usize::from(keep));
            None
        }
        Effect::PermitDeadCard(permission) => {
            super::permissions::permit_dead_card(state, res, permission);
            None
        }
        Effect::JoinAttack(who) => {
            let creatures = super::wave15b::resolve_defined_objects(state, res, who)
                .into_iter()
                .map(|creature| creature.object)
                .collect();
            super::attacking_tokens::start_for_active(state, res, creatures)
        }
        Effect::AttacksWhom {
            whom,
            or_planeswalker,
        } => {
            let player = players_of(whom, state, you, res).first().copied();
            res.subject.attacks_whom = Some((player, or_planeswalker));
            None
        }
        Effect::BecomePrepared | Effect::BecomeTargetPrepared => {
            // COMPAT(rules_revision 1): below it whatever object held the
            // id was prepared, a new incarnation or one off the battlefield.
            if state.rules_revision < 1 {
                let target = if matches!(op, Effect::BecomeTargetPrepared) {
                    res.targets.first().copied()?
                } else {
                    res.source
                };
                state.prepare(target);
                return None;
            }
            // Only the live incarnation on the battlefield becomes prepared
            // (CR 400.7).
            let subject = if matches!(op, Effect::BecomeTargetPrepared) {
                subjects::target(state, res, *res.targets.first()?)
            } else {
                subjects::source(state, res)
            }
            .filter(|reference| subjects::on_battlefield(state, *reference))?;
            state.prepare(subject.object);
            None
        }
        Effect::ProtectionFromChosenColor { duration } => {
            let candidate = if res.targeted {
                res.targets.first().copied()
            } else {
                // CR 400.7: returning with the same arena id does not make
                // the new permanent this ability's captured source.
                subjects::source(state, res)
                    .filter(|source| subjects::on_battlefield(state, *source))
                    .map(|source| source.object)
            };
            let target = candidate.filter(|t| {
                state
                    .object(*t)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
            })?;
            res.awaiting = Some(AwaitingOp::ProtectionColor { target, duration });
            Some(Pending::ChooseColor {
                player: you,
                options: vec![
                    ManaColor::White,
                    ManaColor::Blue,
                    ManaColor::Black,
                    ManaColor::Red,
                    ManaColor::Green,
                ],
            })
        }
        Effect::AtNextUpkeepPrinted { ability } => {
            let object = state.object(res.source)?;
            let printed = object.printed_face()?;
            let version = source_version(state, res).unwrap_or(object.version);
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::NextUpkeep,
                action: crate::state::DelayedAction::PrintedTrigger {
                    source: baylee_core::ids::DamageSourceRef {
                        object: res.source,
                        version,
                    },
                    printed,
                    ability,
                },
            });
            None
        }
        Effect::RevealTopAndSort {
            filter,
            matched,
            otherwise,
        } => {
            let top = state
                .zones
                .list(ZoneLocation::Library(you))
                .last()
                .copied()?;
            // Shown from the library to every player, before it goes
            // anywhere (CR 701.20a), and asked about as the card it is
            // there.
            state.journal.record(GameEvent::Revealed {
                player: you,
                cards: vec![top],
            });
            let fits = state.object(top).is_some_and(|o| {
                eval::matches_with_context(filter, state, o, you, res.rule_context())
            });
            put_found(state, you, top, if fits { matched } else { otherwise });
            None
        }
        Effect::RevealTopAllMatching {
            count,
            filter,
            found,
        } => {
            let top: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(usize::from(count))
                .copied()
                .collect();
            if top.is_empty() {
                return None;
            }
            state.journal.record(GameEvent::Revealed {
                player: you,
                cards: top.clone(),
            });
            let chosen: Vec<ObjectId> = top
                .iter()
                .copied()
                .filter(|&card| {
                    state.object(card).is_some_and(|object| {
                        eval::matches_with_context(filter, state, object, you, res.rule_context())
                    })
                })
                .collect();
            super::dig::finish(state, res, found, top, false, false, &chosen)
        }
        Effect::RevealAndSeparate { count } => {
            let cards: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(count as usize)
                .copied()
                .collect();
            if cards.is_empty() {
                return None;
            }
            state.journal.record(GameEvent::Revealed {
                player: you,
                cards: cards.clone(),
            });
            // "An opponent separates": the controller names which at a
            // table with several, as CR 700.2e has the controller decide
            // which other player chooses a mode. With none left, nobody
            // separates and nothing moves.
            let opponents = eval::players(PlayerRel::Opponent, state, you).unwrap_or_default();
            match opponents.as_slice() {
                [] => None,
                [only] => Some(ask_separator(res, *only, cards)),
                _ => {
                    res.awaiting = Some(AwaitingOp::PickSeparator { cards });
                    Some(Pending::ChoosePlayer {
                        player: you,
                        options: opponents,
                    })
                }
            }
        }
        Effect::MillMayTakeOne { amount, filter } => {
            // Read a dynamic amount once, before moving any cards: combat's
            // captured damage must not turn into a later power calculation.
            let amount = amount2(&amount, state, you, res);
            let top: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(amount as usize)
                .copied()
                .collect();
            for &card in &top {
                let _ = state.move_object(
                    card,
                    ZoneLocation::Graveyard(you),
                    ZonePosition::Top,
                    Cause::Effect,
                );
            }
            // "From among the milled cards", found where they went if that
            // zone is public (CR 701.17c), and of them the ones the filter
            // names.
            let milled: Vec<ObjectId> = top
                .into_iter()
                .filter(|&card| {
                    state.object(card).is_some_and(|o| {
                        matches!(
                            o.zone,
                            crate::zone::Zone::Graveyard | crate::zone::Zone::Exile
                        ) && eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .collect();
            if milled.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::TakeMilled);
            Some(Pending::ChooseCards {
                player: you,
                options: milled,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::PutIntoHand,
                total: None,
            })
        }
        Effect::Cascade => {
            // "This spell's mana value", X included while it is on the
            // stack (CR 202.3e); once it has left, the card's own.
            let bound = state.object(res.source).map_or(0, |o| {
                let cost = o.characteristics().mana_cost;
                if o.zone == crate::zone::Zone::Stack {
                    cost.with_x(o.x_value).cmc()
                } else {
                    cost.cmc()
                }
            });
            let library: Vec<ObjectId> = state.zones.list(ZoneLocation::Library(you)).clone();
            let mut rest = Vec::new();
            let mut hit = None;
            for &card in library.iter().rev() {
                let _ = state.move_object(
                    card,
                    ZoneLocation::Exile(you),
                    ZonePosition::Top,
                    Cause::Effect,
                );
                let chars = state.object(card).map(|o| o.characteristics().clone());
                if chars.is_some_and(|c| {
                    !c.types.contains(baylee_core::types::TypeSet::LAND)
                        && c.mana_cost.cmc() < bound
                }) {
                    hit = Some(card);
                    break;
                }
                rest.push(card);
            }
            let Some(hit) = hit else {
                bottom_in_random_order(state, you, rest);
                return None;
            };
            res.awaiting = Some(AwaitingOp::CascadeCast { hit, rest });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::CastWithoutPaying { card: hit },
                source: resolving_ability(state, res),
            })
        }
        Effect::RevealUntil { filter, found } => {
            reveal_until(state, you, res.rule_context(), filter, found);
            None
        }
        // "You may cast that card": the first target, still where it was
        // targeted (CR 608.2b has dropped it otherwise).
        Effect::MayCastTarget { .. } | Effect::MayCastTargetAnyMana => {
            let (then_no_more_spells, any_mana) = match op {
                Effect::MayCastTarget {
                    then_no_more_spells,
                } => (then_no_more_spells, false),
                Effect::MayCastTargetAnyMana => (false, true),
                _ => unreachable!("matched MayCastTarget"),
            };
            let card = res.targets.first().copied()?;
            let version = state.object(card).map(|o| o.version)?;
            res.awaiting = Some(AwaitingOp::CastTarget {
                card,
                version,
                then_no_more_spells,
                any_mana,
            });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::CastPaying { card },
                source: resolving_ability(state, res),
            })
        }
        Effect::ChooseFromYourGraveyard {
            filter,
            destination,
            tapped,
            optional,
        } => graveyard_choice::start(state, res, filter, destination, tapped, optional),
        Effect::SearchLibraryAndGraveyard { filter, find } => {
            search::begin_mixed_search(state, res, filter, find, true)
        }
        Effect::SearchLibraryOrGraveyard { filter, find } => {
            search::begin_optional_mixed_search(state, res, filter, find)
        }
        Effect::DiscardUpToThenDraw { count } => {
            let hand: Vec<ObjectId> = state.zones.list(ZoneLocation::Hand(you)).clone();
            let most = u8::try_from(hand.len()).unwrap_or(u8::MAX).min(count);
            if most == 0 {
                return None;
            }
            res.awaiting = Some(AwaitingOp::DiscardThenDraw);
            Some(Pending::ChooseCards {
                player: you,
                options: hand,
                min: 0,
                max: most,
                prompt: ChoicePrompt::Discard,
                total: None,
            })
        }
        Effect::LookAtTopMayPut {
            filter,
            matched,
            otherwise,
        } => {
            let top = state
                .zones
                .list(ZoneLocation::Library(you))
                .last()
                .copied()?;
            let fits = state.object(top).is_some_and(|o| {
                eval::matches_with_context(filter, state, o, you, res.rule_context())
            });
            if !fits {
                put_found(state, you, top, otherwise);
                return None;
            }
            // "You may": the card itself is the question, so the one asked
            // is shown it (an object the engine asks about is one the seat
            // may see) and nobody else is. Naming nothing declines.
            res.awaiting = Some(AwaitingOp::MayPutTop {
                card: top,
                matched,
                otherwise,
            });
            Some(Pending::ChooseCards {
                player: you,
                options: vec![top],
                min: 0,
                max: 1,
                prompt: match matched.dest {
                    SearchDest::Battlefield => ChoicePrompt::PutOntoBattlefield,
                    SearchDest::Graveyard => ChoicePrompt::PutIntoGraveyard,
                    SearchDest::Exile | SearchDest::ExileFaceDown => ChoicePrompt::Generic,
                    SearchDest::Hand => ChoicePrompt::PutIntoHand,
                    SearchDest::TopOfLibrary => ChoicePrompt::PutBackOnTop,
                },
                total: None,
            })
        }
        Effect::RevealTopOnePerType { count } => {
            let top: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(usize::from(count))
                .copied()
                .collect();
            if top.is_empty() {
                return None;
            }
            // Shown to every player where they are (CR 701.20a), before any
            // of them moves.
            state.journal.record(GameEvent::Revealed {
                player: you,
                cards: top.clone(),
            });
            one_per_type(state, res, top, 0)
        }
        Effect::RevealTopByName {
            player,
            matched,
            otherwise,
        } => names::reveal_top(state, res, player, matched, otherwise),
        Effect::RevealTopAllNamed {
            player,
            count,
            matched,
            otherwise,
        } => names::reveal_top_all_named(state, res, player, count, matched, otherwise),
        Effect::RevealRandomDiscardNamed { player, count } => {
            names::random_discard(state, res, player, count)
        }
        Effect::LookAtTopOf { player, count } => {
            super::top_card::inspect(state, res, player, count)
        }
        Effect::RevealTopIf { filter, find } => {
            super::top_card::reveal_if(state, res, filter, find);
            None
        }
        Effect::LookAtTopMayTake { filter, rest, then } => {
            super::top_card::start(state, res, filter, rest, then)
        }
        Effect::CommanderToHand => super::top_card::commander(state, res),
        Effect::LookAtTopFind {
            found,
            count,
            filter,
            random,
        } => super::dig::start(
            state,
            res,
            count,
            filter,
            found,
            false,
            super::dig::RestDestination::Bottom { random },
        ),
        Effect::RevealTopFind {
            found,
            count,
            filter,
            otherwise,
        } => super::dig::start(
            state,
            res,
            count,
            filter,
            found,
            true,
            super::dig::RestDestination::Move(otherwise),
        ),
        Effect::LookAtTopPick {
            count,
            pick,
            random,
        } => {
            let count = amount2(&count, state, you, res);
            let top: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(count as usize)
                .copied()
                .collect();
            if top.is_empty() {
                return None;
            }
            // "Put two of them into your hand" over a library of one puts
            // the one: an effect that attempts the impossible does only as
            // much as possible (CR 609.3), and a player can't choose what is
            // impossible (CR 608.2d). Asking for `pick` regardless was a
            // question with no answer — Dig Through Time late in a game
            // asked for two cards out of one, and the table stopped (r002
            // games 368 and 2675).
            let pick = pick.min(u8::try_from(top.len()).unwrap_or(u8::MAX));
            res.awaiting = Some(AwaitingOp::DigRest {
                rest: top.clone(),
                reveal: false,
                destination: super::dig::RestDestination::Bottom { random },
                found: baylee_cards_dsl::Find::HAND,
            });
            Some(Pending::ChooseCards {
                player: you,
                options: top,
                min: pick,
                max: pick,
                prompt: ChoicePrompt::PutIntoHand,
                total: None,
            })
        }
        Effect::LookAtTopKeepBottomPlay { count } => {
            let looked: Vec<ObjectId> = state
                .zones
                .list(ZoneLocation::Library(you))
                .iter()
                .rev()
                .take(count as usize)
                .copied()
                .collect();
            if looked.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::KeepThenBottom {
                looked: looked.clone(),
            });
            Some(Pending::ChooseCards {
                player: you,
                options: looked,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::PutIntoHand,
                total: None,
            })
        }
        Effect::PayLifeOrPutBackDrawn { count, life } => {
            // The drawn cards that are still the objects they were drawn as,
            // and still in this hand.
            let drawn: Vec<ObjectId> = state
                .per_turn
                .drawn
                .iter()
                .filter(|(id, version)| {
                    state.object(*id).is_some_and(|o| {
                        o.version == *version
                            && o.zone == crate::zone::Zone::Hand
                            && o.zone_owner == Some(you)
                    })
                })
                .map(|(id, _)| *id)
                .collect();
            if drawn.len() > usize::from(count) {
                res.awaiting = Some(AwaitingOp::ChooseDrawn { life });
                return Some(Pending::ChooseCards {
                    player: you,
                    options: drawn,
                    min: count,
                    max: count,
                    prompt: ChoicePrompt::Generic,
                    total: None,
                });
            }
            put_back_question(state, res, drawn, life)
        }
        Effect::ChooseExiledToPlay {
            owner,
            counter,
            free,
        } => {
            // Every exile, because a card lies in its owner's and the
            // owner here is somebody else. Seat order, then each pile's own.
            let mut options: Vec<ObjectId> = Vec::new();
            for seat in 0..state.players.len() {
                let pile = ZoneLocation::Exile(PlayerId::new(seat as u8));
                options.extend(state.zones.list(pile).iter().copied().filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        o.card.is_some()
                            && owner_is(state, owner, o.owner, you)
                            && counter.is_none_or(|kind| o.counters.get(kind) > 0)
                    })
                }));
            }
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::GrantPlay { free });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::PlayFromExile,
                total: None,
            })
        }
        Effect::WishToHand { filter } => {
            // Karn's choice explicitly includes face-up cards in exile.
            // Commander disallows only its outside-game branch (CR 903.11).
            let mut options: Vec<ObjectId> = Vec::new();
            for loc in [ZoneLocation::OutsideGame(you), ZoneLocation::Exile(you)] {
                if matches!(loc, ZoneLocation::OutsideGame(_))
                    && state.format == baylee_core::preset::FormatId::Commander
                {
                    continue;
                }
                options.extend(state.zones.list(loc).iter().copied().filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        o.owner == you
                            && o.is_card()
                            && !o.status.contains(crate::object::Status::FACE_DOWN)
                            && eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                }));
            }
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::WishToHand);
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::Wish,
                total: None,
            })
        }
        Effect::Learn => {
            // CR 701.46a–b & CR 903.11: first offer revealing a Lesson card owned
            // outside the game (outside Commander); if none exist (or declined in
            // resume), offer discarding a card to draw a card.
            let lessons: Vec<ObjectId> = if state.format == baylee_core::preset::FormatId::Commander
            {
                Vec::new()
            } else {
                state
                    .zones
                    .list(ZoneLocation::OutsideGame(you))
                    .iter()
                    .copied()
                    .filter(|id| {
                        state.object(*id).is_some_and(|o| {
                            o.owner == you
                                && o.is_card()
                                && !o.status.contains(crate::object::Status::FACE_DOWN)
                                && o.characteristics()
                                    .subtypes
                                    .contains(baylee_core::generated::subtypes::spell::LESSON)
                        })
                    })
                    .collect()
            };
            if !lessons.is_empty() {
                res.awaiting = Some(AwaitingOp::LearnWish);
                return Some(Pending::ChooseCards {
                    player: you,
                    options: lessons,
                    min: 0,
                    max: 1,
                    prompt: ChoicePrompt::Wish,
                    total: None,
                });
            }
            let hand: Vec<ObjectId> = state.zones.list(ZoneLocation::Hand(you)).clone();
            if hand.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::DiscardThenDraw);
            Some(Pending::ChooseCards {
                player: you,
                options: hand,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::Discard,
                total: None,
            })
        }
        // The new targets are chosen at resolution (CR 115.7).
        Effect::ChangeTarget { to } => retarget::start(state, res, Some(to)),
        Effect::ChooseNewTargets => retarget::start(state, res, None),
        Effect::ChangeOneTarget { from, to, sole } => {
            retarget::start_one(state, res, from, to, sole)
        }
        Effect::ChooseNewTargetsOfEvent => retarget::start_event(state, res),
        // Added directly after this turn, ahead of any already queued:
        // "The most recently created turn will be taken first" (CR 500.7).
        Effect::LoseLifeAtNextDrawUnlessPaidBefore {
            player,
            amount,
            cost,
        } => {
            super::draw_debts::schedule(state, res, player, amount, cost);
            None
        }
        Effect::CantAttackDuringNextControllerTurn { target } => {
            super::future_attacks::schedule(state, res, target);
            None
        }
        Effect::SkipNextCombatPhase { player } => {
            // A single instruction naming both heads skips one combat
            // for their team, not two consecutive combats (CR 805.8).
            let mut covered = baylee_core::ids::SeatSet::new();
            for player in players_of(player, state, you, res) {
                if covered.contains(player) {
                    continue;
                }
                for member in state.turn_members(player) { covered.insert(member); }
                let skips = &mut state.players[usize::from(player.get())].combats_to_skip;
                if let Some(next) = skips.checked_add(1) {
                    *skips = next;
                } else {
                    state.numeric_failure = Some("combat skip obligations exceed u32");
                }
            }
            None
        }
        Effect::SkipNext { player, part } => {
            // As above: one instruction, one skip for a team.
            let mut covered = baylee_core::ids::SeatSet::new();
            for player in players_of(player, state, you, res) {
                if covered.contains(player) {
                    continue;
                }
                for member in state.turn_members(player) { covered.insert(member); }
                state.pending_skips.push((player, part));
            }
            None
        }
        Effect::Ascend => {
            state.ascend(you);
            None
        }
        Effect::SkipNextTurn => {
            let skips = &mut state.players[usize::from(you.get())].turns_to_skip;
            if let Some(next) = skips.checked_add(1) {
                *skips = next;
            } else {
                state.numeric_failure = Some("turn skip obligations exceed u32");
            }
            None
        }
        Effect::ExtraTurnWithEndStep { effects } => {
            super::extra_turns::take(state, res, &[], effects);
            None
        }
        Effect::ExtraTurnWith { during, end_step } => {
            super::extra_turns::take(state, res, during, end_step);
            None
        }
        Effect::WhenPlayerLoses {
            who,
            while_counter,
            remember,
            effects,
        } => {
            super::player_loses::register(state, res, who, while_counter, remember, effects);
            None
        }
        Effect::CreateCopyOfEachRemembered => {
            super::tokens::copy_each_remembered(state, res);
            None
        }
        Effect::EventXBecomes { value } => {
            let value = amount2(&value, state, you, res);
            if let Some(id) = super::wave18c::event_on_stack(state, res)
                && let Some(object) = state.object_mut(id)
            {
                object.x_value = value;
                follow_own_x(state, id, value);
            }
            None
        }
        Effect::TakeExtraTurn => {
            let beneficiary = res
                .chosen_player
                .or_else(|| res.target_players.iter().next())
                .unwrap_or(you);
            if !state.has_left(beneficiary) {
                state.extra_turns.push_front(beneficiary);
            }
            None
        }
        Effect::AdditionalCombatPhase {
            followed_by_main_phase,
        } => {
            resolve_additional_combat_phase(state, followed_by_main_phase);
            None
        }
        Effect::AwakenLand { count } => {
            super::wave10b::resolve_awaken_land(state, res, count);
            None
        }
        Effect::Cipher => super::wave10b::resolve_cipher(state, res),
        Effect::CipherCastEncoded => super::wave10b::resolve_cipher_cast_encoded(state, res),
        Effect::Champion { filter } => super::wave10b::resolve_champion(state, res, filter),
        Effect::ReturnChampioned => {
            super::wave10b::resolve_return_championed(state, res);
            None
        }
        Effect::CreateEmblem { abilities } => {
            let name = match state.object(res.source) {
                Some(o) => o.base.name,
                None => state.names.intern("emblem"),
            };
            let id = state.create_bare(you, ObjectKind::Emblem, name, ZoneLocation::Command(you));
            // COMPAT(rules_revision 9): older emblems lost the type chosen
            // by the ability creating them. The emblem owns the choice.
            let chosen = (state.rules_revision >= 9)
                .then_some(res.subject.chosen_subtype)
                .flatten();
            if let Some(obj) = state.object_mut(id) {
                obj.chosen_subtype = chosen;
                // No card prints an emblem's list.
                obj.take_abilities(crate::object::AbilityList {
                    acquisition: 0,
                    token: None,
                    abilities: abilities.into(),
                    printed: None,
                });
            }
            None
        }
        Effect::GrantFlashback => {
            if let Some(&target) = res.targets.first() {
                let ts = state.next_timestamp();
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: you,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: baylee_cards_dsl::Layer::Text,
                    timestamp: ts,
                    duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
                    filter: crate::effects::EffectFilter::object(state, target),
                    modifier: baylee_cards_dsl::Modifier::GrantsFlashback,
                });
            }
            None
        }
        Effect::TapEventObject => {
            if let Some(reference) = subjects::event(state, res)
                && subjects::on_battlefield(state, reference)
            {
                tap(state, reference.object);
            }
            None
        }
        Effect::SuppressUntap { target, steps } => {
            super::untap_suppression::apply(state, res, target, steps);
            None
        }
        Effect::TapTarget => {
            for &target in &res.targets.clone() {
                tap(state, target);
            }
            None
        }
        Effect::TapTargetSlot(slot) => {
            let targets: SmallVec<[ObjectId; 2]> = match slot {
                baylee_cards_dsl::TargetSlot::This => subjects::source(state, res)
                    .filter(|s| subjects::on_battlefield(state, *s))
                    .map(|s| s.object)
                    .into_iter()
                    .collect(),
                baylee_cards_dsl::TargetSlot::Attached
                | baylee_cards_dsl::TargetSlot::EventObject => subjects::slot(state, res, slot)
                    .filter(|r| subjects::on_battlefield(state, *r))
                    .map(|r| r.object)
                    .into_iter()
                    .collect(),
                other => res.slot_targets(other).iter().copied().collect(),
            };
            for target in targets {
                tap(state, target);
            }
            None
        }
        Effect::UntapTargetSlot(slot) => {
            let targets: SmallVec<[ObjectId; 2]> = match slot {
                baylee_cards_dsl::TargetSlot::This => subjects::source(state, res)
                    .filter(|s| subjects::on_battlefield(state, *s))
                    .map(|s| s.object)
                    .into_iter()
                    .collect(),
                baylee_cards_dsl::TargetSlot::Attached
                | baylee_cards_dsl::TargetSlot::EventObject => subjects::slot(state, res, slot)
                    .filter(|r| subjects::on_battlefield(state, *r))
                    .map(|r| r.object)
                    .into_iter()
                    .collect(),
                other => res.slot_targets(other).iter().copied().collect(),
            };
            for target in targets {
                untap(state, target);
            }
            None
        }
        Effect::LeftRightPilesRestrictBlocks => super::river::begin(state, res),
        Effect::BlockInPilesAtRandomThisTurn => {
            state.per_turn.camouflage = true;
            None
        }
        Effect::CounterEventAbility => {
            super::event_actions::counter(state, res);
            None
        }
        // CR 506.4: "an effect specifically removes it from combat".
        Effect::RemoveEventObjectFromCombat { unblock } => {
            if let Some(reference) = subjects::event(state, res)
                && subjects::on_battlefield(state, reference)
            {
                super::event_actions::remove_from_combat(state, reference.object, unblock);
            }
            None
        }
        Effect::RemoveTargetFromCombat { unblock } => {
            let removed: SmallVec<[ObjectId; 2]> = if res.targets.is_empty() && !res.targeted {
                this_to_affect(state, res).into_iter().collect()
            } else {
                res.targets.iter().copied().collect()
            };
            for target in removed {
                super::event_actions::remove_from_combat(state, target, unblock);
            }
            None
        }
        Effect::TargetMayBlockAttackerOfChoice => {
            let blocker = *res.targets.first()?;
            let controller = state
                .object(blocker)
                .filter(|o| {
                    o.zone == crate::zone::Zone::Battlefield
                        && o.characteristics()
                            .types
                            .contains(baylee_core::types::TypeSet::CREATURE)
                })?
                .controller;
            // Only an attacker it could be blocking: one attacking its
            // controller or a planeswalker they control (CR 506.3e, 802.4a).
            let options: Vec<ObjectId> = state
                .combat
                .attackers()
                .iter()
                .filter(|a| {
                    crate::combat::historical_defending_player(state, a.creature)
                        == Some(controller)
                })
                .map(|a| a.creature)
                .collect();
            if options.is_empty() {
                return None;
            }
            res.awaiting = Some(AwaitingOp::BlockAttacker { blocker });
            Some(Pending::ChooseCards {
                player: you,
                options,
                min: 0,
                max: 1,
                prompt: ChoicePrompt::BlockWith { blocker },
                total: None,
            })
        }
        Effect::TapSelf => {
            if let Some(id) = subjects::source_to_affect(state, res)
                && state
                    .object(id)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
            {
                tap(state, id);
            }
            None
        }
        Effect::ToggleTapTarget => {
            for &target in &res.targets.clone() {
                let tapped = state
                    .object(target)
                    .is_some_and(|o| o.status.contains(crate::object::Status::TAPPED));
                if tapped {
                    untap(state, target);
                } else {
                    tap(state, target);
                }
            }
            None
        }
        // Cryptic Command's third mode. Nothing is targeted, and a
        // phased-out permanent is treated as though it doesn't exist (CR
        // 702.26b), which `battlefield_seen` is.
        // Ragavan's impulse: the top card of each named library goes to its
        // owner's exile face up, and the controller may cast it this turn.
        // A permission for that object and no later one (`PlayPermission`),
        // so a card that moves again is not cast under it (CR 400.7).
        Effect::ExileAndCastCopies { graveyard } => {
            super::card_copies::exile_and_cast(state, res, graveyard)
        }
        Effect::ExileTopToPlay { who, play } => {
            permissions::exile_top_to_play(state, res, who, play)
        }
        Effect::ExileTopMayCast { who, nonland_only } => {
            permissions::exile_top_may_cast(state, res, who, nonland_only)
        }
        Effect::ExileTopWithPermission {
            who,
            ref count,
            permission,
        } => permissions::exile_top_with_permission(state, res, who, count, permission, false),
        Effect::ExileTopFaceDown {
            who,
            ref count,
            permission,
        } => permissions::exile_top_with_permission(state, res, who, count, permission, true),
        Effect::ExileWithPermission {
            target,
            until,
            permission,
        } => permissions::exile_with_permission(state, res, target, until, permission),
        Effect::GrantLinkedExilePermission { permission } => {
            permissions::grant_linked_exile_permission(state, res, permission)
        }
        Effect::ManifestTop { who, count } => {
            // CR 701.40a, CR 701.40e: manifest the top N cards of each affected
            // player's library one at a time.
            let counts: Vec<(PlayerId, usize)> = players_of(who, state, you, res)
                .into_iter()
                .map(|player| {
                    let n = super::amount_for_player(&count, state, you, res, player);
                    (player, n as usize)
                })
                .collect();
            for (player, n) in counts {
                let library = ZoneLocation::Library(player);
                for _ in 0..n {
                    let Some(&top) = state.zones.list(library).last() else {
                        break;
                    };
                    if !state.manifest_card(player, top) {
                        break;
                    }
                    res.subject.note_captured_ids(&[top]);
                }
            }
            None
        }
        Effect::ManifestDread => {
            // CR 701.62a: look at the top two cards of your library, manifest
            // one of them, then put the cards you looked at that were not
            // manifested this way into your graveyard.
            let library = ZoneLocation::Library(you);
            let looked: Vec<ObjectId> = state
                .zones
                .list(library)
                .iter()
                .rev()
                .take(2)
                .copied()
                .collect();
            match looked.as_slice() {
                [] => None,
                [only] => {
                    if state.manifest_card(you, *only) {
                        res.subject.note_captured_ids(&[*only]);
                    } else {
                        remembered::note_captured_empty(res);
                        if state.zones.contains(*only, library) {
                            let owner = state.object(*only).map_or(you, |o| o.owner);
                            let _ = state.move_object(
                                *only,
                                ZoneLocation::Graveyard(owner),
                                ZonePosition::Top,
                                Cause::Effect,
                            );
                        }
                    }
                    None
                }
                _ => {
                    res.awaiting = Some(AwaitingOp::ManifestDread {
                        looked: looked.clone(),
                    });
                    Some(Pending::ChooseCards {
                        player: you,
                        options: looked,
                        min: 1,
                        max: 1,
                        prompt: ChoicePrompt::ManifestDread,
                        total: None,
                    })
                }
            }
        }
        Effect::TurnFaceUp { target } => {
            for target_id in zones::moving_objects(state, res, target) {
                if state
                    .object(target_id)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Exile)
                {
                    state.reveal_exiled_card(target_id);
                } else {
                    state.turn_permanent_face_up(target_id);
                }
            }
            None
        }
        Effect::Plot { target } => {
            for target_id in zones::moving_objects(state, res, target) {
                state.plot_card_into_exile(you, target_id);
            }
            None
        }
        Effect::PlotTop { who, count } => {
            let counts: Vec<(PlayerId, u32)> = players_of(who, state, you, res)
                .into_iter()
                .map(|player| {
                    let n = super::amount_for_player(&count, state, you, res, player);
                    (player, n)
                })
                .collect();
            for (player, n) in counts {
                for _ in 0..n {
                    let Some(&top) = state.zones.list(ZoneLocation::Library(player)).last() else {
                        break;
                    };
                    if !state.plot_card_into_exile(player, top) {
                        break;
                    }
                }
            }
            None
        }
        Effect::Backup {
            count,
            keywords,
            grant_abilities,
        } => {
            let targets = res.targets.clone();
            for target_id in targets {
                if !state
                    .object(target_id)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
                {
                    continue;
                }
                if count > 0 {
                    crate::replacement::put_counters_by(
                        state,
                        you,
                        target_id,
                        baylee_cards_dsl::CounterKind::P1P1,
                        u16::from(count),
                    );
                }
                let Some(target_version) = state
                    .object(target_id)
                    .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                    .map(|o| o.version)
                else {
                    continue;
                };
                let same_source = subjects::source(state, res)
                    .map_or(target_id == res.source, |src| {
                        src.object == target_id && src.version == target_version
                    });
                if same_source {
                    continue;
                }
                let filter = crate::effects::EffectFilter::ObjectIs(target_id, target_version);
                let mut granted_any = false;
                if !keywords.is_empty() {
                    let timestamp = state.next_timestamp();
                    state.effects.register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(res.source),
                        controller: you,
                        origin: crate::effects::EffectOrigin::Resolution,
                        layer: baylee_cards_dsl::Layer::Ability,
                        timestamp,
                        duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
                        filter,
                        modifier: baylee_cards_dsl::Modifier::AddKeyword(keywords),
                    });
                    granted_any = true;
                }
                for ability in grant_abilities {
                    let (layer, modifier) = match ability {
                        baylee_cards_dsl::AbilityDef::Activated { .. }
                        | baylee_cards_dsl::AbilityDef::ActivatedConditional { .. }
                        | baylee_cards_dsl::AbilityDef::Loyalty { .. }
                        | baylee_cards_dsl::AbilityDef::ModalActivated { .. } => (
                            baylee_cards_dsl::Layer::Ability,
                            baylee_cards_dsl::Modifier::GrantActivatedDefinition(ability),
                        ),
                        baylee_cards_dsl::AbilityDef::Triggered { .. }
                        | baylee_cards_dsl::AbilityDef::ModalTriggered { .. } => (
                            baylee_cards_dsl::Layer::Ability,
                            baylee_cards_dsl::Modifier::GrantTriggeredDefinition(ability),
                        ),
                        baylee_cards_dsl::AbilityDef::Static(s) => {
                            if s.filter == baylee_cards_dsl::Filter::This {
                                (s.modifier.layer(), s.modifier)
                            } else {
                                (
                                    baylee_cards_dsl::Layer::Ability,
                                    baylee_cards_dsl::Modifier::GrantStatic {
                                        filter: &s.filter,
                                        modifier: &s.modifier,
                                    },
                                )
                            }
                        }
                        _ => continue,
                    };
                    let timestamp = state.next_timestamp();
                    state.effects.register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(res.source),
                        controller: you,
                        origin: crate::effects::EffectOrigin::Resolution,
                        layer,
                        timestamp,
                        duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
                        filter,
                        modifier,
                    });
                    granted_any = true;
                }
                if granted_any {
                    state.invalidate_projections();
                }
            }
            None
        }
        Effect::DeliverGift(kind) => {
            tokens::deliver_gift(state, res, kind);
            None
        }
        Effect::Monstrosity(amount) => {
            super::wave4_combat::become_monstrous(state, res, amount);
            None
        }
        Effect::SetClassLevel(level) => {
            super::class::set_level(state, res, level);
            None
        }
        Effect::Suspect { target } => {
            super::wave4_combat::resolve_suspect(state, res, target, true);
            None
        }
        Effect::Unsuspect { target } => {
            super::wave4_combat::resolve_suspect(state, res, target, false);
            None
        }
        Effect::RingTemptsYou => super::wave4_combat::resolve_ring_tempts_you(state, res),
        Effect::Firebend(amount) => {
            let n = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
            if n > 0 && !state.has_left(you) {
                mana::add_combat_mana(state, res, baylee_core::mana::ManaColor::Red, n);
                state
                    .journal
                    .record(crate::event::GameEvent::PlayerFirebent {
                        player: you,
                        source: res.source,
                        amount: n,
                    });
            }
            None
        }
        Effect::TapAll { filter } => {
            let you = res.controller;
            let all: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        super::matches_in_resolution(filter, state, o, you, res, None)
                    })
                })
                .collect();
            for id in all {
                tap(state, id);
            }
            None
        }
        Effect::ToggleTapAll { filter } => {
            let you = res.controller;
            let all: Vec<(ObjectId, bool)> = state
                .battlefield_seen()
                .filter_map(|id| {
                    state.object(id).and_then(|o| {
                        super::matches_in_resolution(filter, state, o, you, res, None)
                            .then_some((id, o.status.contains(crate::object::Status::TAPPED)))
                    })
                })
                .collect();
            for (id, was_tapped) in all {
                if was_tapped {
                    untap(state, id);
                } else {
                    tap(state, id);
                }
            }
            None
        }
        // Mana Short's "tap all lands target player controls": the seats
        // are the resolution's (a targeted player is `Chosen`), and the
        // permanents are whatever they control as this resolves.
        Effect::TapAllOf { who, filter } => {
            let seats = players_of(who, state, you, res);
            let all: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        seats.contains(&o.controller)
                            && eval::matches_with_context(filter, state, o, you, res.rule_context())
                    })
                })
                .collect();
            for id in all {
                tap(state, id);
            }
            None
        }
        // CR 106.4: losing mana is the pool emptying. All of it, because the
        // effect empties it and not a step ending (`ManaFlags::NO_EMPTY`
        // answers only CR 500.5).
        Effect::LoseUnspentMana { who } => {
            let players = players_of(who, state, you, res);
            super::unspent::lose(state, res, players, crate::state::ManaTurns::default())
        }
        Effect::UntapAll { filter } => {
            let you = res.controller;
            let all: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|id| {
                    state.object(*id).is_some_and(|o| {
                        super::matches_in_resolution(filter, state, o, you, res, None)
                    })
                })
                .collect();
            for id in all {
                untap(state, id);
            }
            None
        }
        Effect::UntapTarget => {
            for &target in &res.targets {
                untap(state, target);
            }
            None
        }
        Effect::MustBlockSourceIfAbleThisCombat => {
            if let Some(attacker) =
                subjects::source(state, res).filter(|r| subjects::on_battlefield(state, *r))
            {
                for &target in &res.targets {
                    if let Some(blocker) = subjects::target(state, res, target)
                        .filter(|r| subjects::on_battlefield(state, *r))
                        && blocker != attacker
                    {
                        state.per_turn.must_block_pairs.0.push(
                            crate::state::MustBlockRequirement {
                                blocker,
                                attacker,
                                this_combat_only: true,
                            },
                        );
                    }
                }
            }
            None
        }
        Effect::MustBlockIfAble {
            blocker,
            attacker,
            this_combat_only,
        } => {
            let resolve_group =
                |spec: TargetSpec, use_second: bool| -> Vec<baylee_core::ids::DamageSourceRef> {
                    match spec {
                        TargetSpec::ThisObject => subjects::source(state, res)
                            .filter(|r| subjects::on_battlefield(state, *r))
                            .into_iter()
                            .collect(),
                        TargetSpec::EventObject => subjects::event(state, res)
                            .filter(|r| subjects::on_battlefield(state, *r))
                            .into_iter()
                            .collect(),
                        _ if use_second => res
                            .second_targets
                            .iter()
                            .filter_map(|&id| state.source_identity(id))
                            .filter(|r| subjects::on_battlefield(state, *r))
                            .collect(),
                        _ => res
                            .targets
                            .iter()
                            .filter_map(|&id| subjects::target(state, res, id))
                            .filter(|r| subjects::on_battlefield(state, *r))
                            .collect(),
                    }
                };
            let attacker_is_second = !res.second_targets.is_empty()
                && !matches!(attacker, TargetSpec::ThisObject | TargetSpec::EventObject)
                && !matches!(blocker, TargetSpec::ThisObject | TargetSpec::EventObject);
            let blockers = resolve_group(blocker, false);
            let attackers = resolve_group(attacker, attacker_is_second);
            for b in &blockers {
                for a in &attackers {
                    if b != a {
                        state.per_turn.must_block_pairs.0.push(
                            crate::state::MustBlockRequirement {
                                blocker: *b,
                                attacker: *a,
                                this_combat_only,
                            },
                        );
                    }
                }
            }
            None
        }
        // "Untap this artifact." The source and not a target, so nothing is
        // chosen and nothing can be made an illegal choice; a source that has
        // left the battlefield untaps nothing, which `untap` answers by
        // finding no object rather than by a check here.
        Effect::UntapSelf => {
            if let Some(source) =
                subjects::source(state, res).filter(|r| subjects::on_battlefield(state, *r))
            {
                untap(state, source.object);
            }
            None
        }
        Effect::UntapFound => {
            for &found in &res.subject.found {
                if subjects::on_battlefield(state, found) {
                    untap(state, found.object);
                }
            }
            None
        }
        Effect::TargetSourceLosesAbilities { source_filter } => {
            // The permanent an earlier effect of this same resolution took
            // an ability off. Reading `res.targets` here instead is what
            // made the whole rider dead code: the ability it names has been
            // removed from the arena by then.
            if let Some(src) = res.countered_source {
                let applies = state.object(src.object).is_some_and(|o| {
                    subjects::on_battlefield(state, src)
                        && eval::matches_with_context(
                            source_filter,
                            state,
                            o,
                            you,
                            res.rule_context(),
                        )
                });
                if applies {
                    let ts = state.next_timestamp();
                    state.effects.register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(res.source),
                        controller: you,
                        origin: crate::effects::EffectOrigin::Resolution,
                        layer: baylee_cards_dsl::Layer::Ability,
                        timestamp: ts,
                        duration: baylee_cards_dsl::Duration::WhileSourceOnBattlefield,
                        filter: crate::effects::EffectFilter::object(state, src.object),
                        modifier: baylee_cards_dsl::Modifier::LoseAllAbilities,
                    });
                }
            }
            None
        }
        Effect::DestroyCounteredAbilitySource | Effect::DestroyTargetedAbilitySource => {
            // A successful counter removed the ability. Otherwise only
            // "and destroy" reads the source still recorded on the stack.
            let source = res.countered_source.or_else(|| {
                if matches!(op, Effect::DestroyTargetedAbilitySource) {
                    let target = *res.targets.first()?;
                    state.recorded_ability_source(target)
                } else {
                    None
                }
            });
            if let Some(src) = source
                && subjects::on_battlefield(state, src)
            {
                crate::sba::destroy(state, src.object);
            }
            None
        }
        Effect::CopyTargetSpell { mods } => {
            let &original = res.targets.first()?;
            super::deeds_instead::copies_again(state, res, you);
            let copy = copy_spell(state, state.source_identity(original)?, you, mods, res.text)?;
            retarget::start_copy(state, res, copy)
        }
        Effect::CopyTargetAbility => copy_target_ability(state, res, you),
        Effect::CopyEventSpellOrAbility => super::copying::copy_event(state, res),
        Effect::TargetsCopyEventSpellUntilEndOfTurn => {
            super::copying::targets_copy_event(state, res);
            None
        }
        Effect::CopyThisSpell { amount } => {
            let mut count = amount2(&amount, state, you, res);
            let settled = super::deeds_instead::settled(res);
            if settled || count == 0 {
                res.subject.settled_deeds = u32::from(count > 1);
            } else {
                let more = super::deeds_instead::more_copies(state, you);
                count = count.saturating_add(more);
                res.subject.settled_deeds = u32::from(more > 0);
            }
            // Decrement before a target choice can suspend. The next program
            // advance repeats this slot only while copies remain.
            res.effects[res.pc] = Effect::CopyThisSpell {
                amount: Amount::Fixed(count.saturating_sub(1)),
            };
            if count == 0 {
                return None;
            }
            // The trigger refers to its source spell, not whichever incarnation
            // its implicit target happens to have when it reaches the stack.
            let original = subjects::source(state, res);
            let Some(copy) =
                original.and_then(|original| copy_spell(state, original, you, &[], res.text))
            else {
                res.effects[res.pc] = Effect::CopyThisSpell {
                    amount: Amount::Fixed(0),
                };
                res.subject.settled_deeds = 0;
                return None;
            };
            retarget::start_copy(state, res, copy)
        }
        Effect::DetachSource => {
            let source = subjects::source(state, res)?;
            if subjects::on_battlefield(state, source) {
                if let Some(object) = state.object_mut(source.object) {
                    object.attached_to = None;
                }
                state.invalidate_projections();
            }
            None
        }
        Effect::ReconfigureAttach => {
            super::attachments::attach(
                state,
                res,
                TargetSpec::Object(&baylee_cards_dsl::Filter::Any),
                true,
            );
            None
        }
        Effect::AttachSelf { target } => {
            super::lane_effects2::attach_self(state, res, target);
            None
        }
        Effect::ChangeTargetToPlayerIfTargetsYou => {
            retarget::start_player_if_targets_you(state, res)
        }
        Effect::WhenTargetLeavesBattlefieldThisTurn { effects } => {
            let &card = res.targets.first()?;
            let version = state
                .object(card)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)?
                .version;
            let after = state.journal.last_seq();
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::LeavesBattlefieldThisTurn {
                    card,
                    version,
                    after,
                },
                action: crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source_version(state, res)
                        .or_else(|| state.object(res.source).map(|o| o.version))
                        .unwrap_or(0),
                    effects,
                    text: res.text,
                },
            });
            None
        }
        Effect::WhenSourceLeavesBattlefieldThisTurn { effects } => {
            let source = subjects::source(state, res)
                .filter(|source| subjects::on_battlefield(state, *source))?;
            let after = state.journal.last_seq();
            let action = match res
                .targets
                .first()
                .and_then(|&t| state.object(t).map(|o| (t, o.version)))
            {
                Some((object, version)) => crate::state::DelayedAction::TriggerAbout {
                    source: res.source,
                    source_version: source.version,
                    effects,
                    text: res.text,
                    object,
                    version,
                    subject: None,
                },
                None => crate::state::DelayedAction::Trigger {
                    source: res.source,
                    source_version: source.version,
                    effects,
                    text: res.text,
                },
            };
            state.delayed.push(crate::state::DelayedTrigger {
                controller: you,
                when: crate::state::DelayedWhen::LeavesBattlefieldThisTurn {
                    card: source.object,
                    version: source.version,
                    after,
                },
                action,
            });
            None
        }
        Effect::WhenSourceLeavesBattlefieldForCreatedTokens { effects } => {
            if let Some(source) =
                subjects::source(state, res).filter(|s| subjects::on_battlefield(state, *s))
            {
                let after = state.journal.last_seq();
                for token in super::this_way::created_tokens(state, res) {
                    if let Some(tv) = state
                        .object(token)
                        .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                        .map(|o| o.version)
                    {
                        state.delayed.push(crate::state::DelayedTrigger {
                            controller: you,
                            when: crate::state::DelayedWhen::LeavesBattlefield {
                                card: source.object,
                                version: source.version,
                                after,
                            },
                            action: crate::state::DelayedAction::TriggerAbout {
                                source: res.source,
                                source_version: source.version,
                                effects,
                                text: res.text,
                                object: token,
                                version: tv,
                                subject: None,
                            },
                        });
                    }
                }
            }
            None
        }
        Effect::WhenCreatedTokenLeavesBattlefield { effects } => {
            let source_ver = source_version(state, res)
                .or_else(|| state.object(res.source).map(|o| o.version))
                .unwrap_or(0);
            let after = state.journal.last_seq();
            for token in super::this_way::created_tokens(state, res) {
                if let Some(tv) = state
                    .object(token)
                    .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                    .map(|o| o.version)
                {
                    state.delayed.push(crate::state::DelayedTrigger {
                        controller: you,
                        when: crate::state::DelayedWhen::LeavesBattlefield {
                            card: token,
                            version: tv,
                            after,
                        },
                        action: crate::state::DelayedAction::Trigger {
                            source: res.source,
                            source_version: source_ver,
                            effects,
                            text: res.text,
                        },
                    });
                }
            }
            None
        }
        Effect::TargetDamagedCreaturesCantRegenerateThisTurn => {
            let &target = res.targets.first()?;
            if let Some(obj_ver) = state
                .object(target)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                .map(|o| o.version)
            {
                let pair = (target, obj_ver);
                if !state
                    .per_turn
                    .damage_cant_regenerate_sources
                    .contains(&pair)
                {
                    state.per_turn.damage_cant_regenerate_sources.push(pair);
                }
                let damaged: Vec<_> = state
                    .per_turn
                    .damage_log
                    .iter()
                    .filter_map(|entry| {
                        if entry.source.object == target
                            && entry.source.version == obj_ver
                            && let crate::event::DamageTarget::Object(rec) = entry.to
                            && let Some(rec_ver) = entry.to_version
                            && state.object(rec).is_some_and(|o| {
                                o.zone == crate::zone::Zone::Battlefield
                                    && o.version == rec_ver
                                    && o.characteristics()
                                        .types
                                        .contains(baylee_core::types::TypeSet::CREATURE)
                            })
                        {
                            Some((rec, rec_ver))
                        } else {
                            None
                        }
                    })
                    .collect();
                for pair in damaged {
                    if !state.per_turn.cant_regenerate.contains(&pair) {
                        state.per_turn.cant_regenerate.push(pair);
                    }
                }
            }
            None
        }
        Effect::ExileCreaturesDamagedByTargetIfTheyDieThisTurn => {
            let &target = res.targets.first()?;
            if let Some(obj_ver) = state
                .object(target)
                .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                .map(|o| o.version)
            {
                let pair = (target, obj_ver);
                if !state.per_turn.damage_exile_if_dies_sources.contains(&pair) {
                    state.per_turn.damage_exile_if_dies_sources.push(pair);
                }
                let damaged: Vec<_> = state
                    .per_turn
                    .damage_log
                    .iter()
                    .filter_map(|entry| {
                        if entry.source.object == target
                            && entry.source.version == obj_ver
                            && let crate::event::DamageTarget::Object(rec) = entry.to
                            && let Some(rec_ver) = entry.to_version
                            && state.object(rec).is_some_and(|o| {
                                o.zone == crate::zone::Zone::Battlefield
                                    && o.version == rec_ver
                                    && o.characteristics()
                                        .types
                                        .contains(baylee_core::types::TypeSet::CREATURE)
                            })
                        {
                            Some((rec, rec_ver))
                        } else {
                            None
                        }
                    })
                    .collect();
                for pair in damaged {
                    if !state.per_turn.exile_if_dies.contains(&pair) {
                        state.per_turn.exile_if_dies.push(pair);
                    }
                }
            }
            None
        }
        Effect::FlipCoinsDamageTailsRepeatUntilBothHeads { damage } => {
            super::coin::damage_contest(state, res, damage, None, None)
        }
        Effect::RevealRandomFromHand { who, count } => {
            let n = amount2(&count, state, you, res) as usize;
            if n == 0 {
                return None;
            }
            for player in players_of(who, state, you, res) {
                let mut pool = state.zones.list(ZoneLocation::Hand(player)).clone();
                if pool.is_empty() {
                    continue;
                }
                let take = n.min(pool.len());
                let mut cards = Vec::with_capacity(take);
                for _ in 0..take {
                    let idx = state.rng.below(pool.len() as u64) as usize;
                    cards.push(pool.remove(idx));
                }
                if let Some(&first) = cards.first() {
                    super::wave3_ops::bind_remembered_object(state, res, first);
                }
                state.journal.record(GameEvent::Revealed { player, cards });
            }
            None
        }
        Effect::DiscardRevealedThisWay => {
            let pairs = super::this_way::revealed_hand_cards(state, res);
            super::discard_or_ask(state, res, &pairs)
        }
        Effect::DestroyEachUnlessAnyPlayerPaysLife { filter, life } => {
            let context = res.rule_context();
            let permanents: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|&id| {
                    state
                        .object(id)
                        .is_some_and(|o| eval::matches_with_context(filter, state, o, you, context))
                })
                .collect();
            let remaining_players =
                eval::players(PlayerRel::EachPlayer, state, state.turn.active).unwrap_or_default();
            cleansing_advance(
                state,
                res,
                permanents,
                0,
                remaining_players,
                Vec::new(),
                life,
            )
        }
        Effect::DiscardUpToForPlayers { who, max } => {
            let remaining = players_of(who, state, you, res);
            discard_up_to_advance(state, res, remaining, Vec::new(), max)
        }
        Effect::SwapBlockers => {
            let &b1 = res.targets.first()?;
            let b2 = res
                .targets
                .get(1)
                .or_else(|| res.second_targets.first())
                .copied()?;
            if b1 == b2 {
                return None;
            }
            let (Some(o1), Some(o2)) = (
                state
                    .object(b1)
                    .filter(|o| o.zone == crate::zone::Zone::Battlefield),
                state
                    .object(b2)
                    .filter(|o| o.zone == crate::zone::Zone::Battlefield),
            ) else {
                return None;
            };
            let defending = o1.controller;
            if o2.controller != defending {
                return None;
            }
            let a1 = state.combat.blocked_by(b1);
            let a2 = state.combat.blocked_by(b2);
            if a1.is_empty() || a2.is_empty() {
                return None;
            }
            if !a2
                .iter()
                .all(|&a| crate::combat::can_block(state, defending, b1, a))
                || !a1
                    .iter()
                    .all(|&a| crate::combat::can_block(state, defending, b2, a))
            {
                return None;
            }
            state
                .combat
                .blockers
                .retain(|b| b.blocker != b1 && b.blocker != b2);
            for a in a2 {
                state.declare_block(b1, a);
            }
            for a in a1 {
                state.declare_block(b2, a);
            }
            None
        }
        Effect::AnyPlayerMaySacrificeOrTakeDamageThen {
            filter,
            count,
            damage,
            effects,
        } => {
            let remaining =
                eval::players(PlayerRel::EachPlayer, state, state.turn.active).unwrap_or_default();
            any_player_sac_or_damage_advance(state, res, remaining, filter, count, damage, effects)
        }
        Effect::GrantSubtype { .. } // M2 (continuous effects)
        // Asked as the ability was activated.
        | Effect::ActivateOnlyIf { .. } => None,
        Effect::SearchLibrary { .. }
        | Effect::SearchLibraryBeforeShuffle { .. }
        | Effect::SearchAndReveal { .. }
        | Effect::SearchLibraryEach { .. }
        | Effect::SearchSharedLandType
        | Effect::SearchWithManaDifference { .. }
        | Effect::TargetedGraveyardToTop
        | Effect::EachPlayerSearchBeforeShuffle { .. }
        | Effect::Scry { .. }
        | Effect::Surveil { .. }
        | Effect::Explore { .. }
        | Effect::ScryFor { .. }
        | Effect::PutFromHandOnTop { .. }
        | Effect::PutFromHandOntoBattlefield { .. }
        | Effect::MayPutFromHandOntoBattlefieldAttachIfEquipment { .. }
        | Effect::OptionalBasicLandSearchFor { .. }
        | Effect::SearchLibraryOf { .. }
        | Effect::SearchLibraryUpTo { .. }
        | Effect::SearchLibraryDistinctNames { .. }
        | Effect::SearchOpponentSplits { .. }
        | Effect::PlayerMayPayOr { .. }
        | Effect::PlayerMayWaterbendOr { .. }
        | Effect::PlayerMayPayThen { .. }
        | Effect::PlayerMayPayThenElse { .. }
        | Effect::PlayerMayPayManaEachThenElse { .. }
        | Effect::UntapChosenPayingEach { .. }
        | Effect::PlayerMayPayManaOr { .. }
        | Effect::PlayerMayPayManaThen { .. }
        | Effect::PayAnyNumberOfTimes { .. }
        | Effect::PayManaOrLose { .. }
        | Effect::PlayerMayPayLifeOr { .. }
        | Effect::PlayerMayPayLifeThen { .. }
        | Effect::PlayerMayGetPoisonOr { .. }
        | Effect::MayExileFromYourGraveyardThen { .. }
        | Effect::ReturnChosenLinkedToBattlefield { .. }
        | Effect::MayPayEnergyOr { .. }
        | Effect::ChooseOne { .. }
        | Effect::ChooseOneRestricted { .. }
        | Effect::PlayerMayPayOneOfCostsOr { .. }
        | Effect::PlayerMayPayTogether(_)
        | Effect::PlayersChooseMode(_)
        | Effect::CreepingDread { .. }
        | Effect::PhyrexianGrimoire { .. }
        | Effect::TaintedPact
        | Effect::SearchLibraryAttachedToEvent { .. }
        | Effect::MayBehold { .. }
        | Effect::ChooseCardName { .. }
        | Effect::ChooseCreatureType { .. }
        | Effect::PutCounterChoice { .. }
        | Effect::GuessChosenNameInHand { .. }
        | Effect::RevealHandForGuess
        | Effect::DrawIfGuessWrong
        | Effect::ChooseNumber { .. }
        | Effect::ChooseNumberEx { .. }
        | Effect::ChoosePlayerEx { .. }
        | Effect::SecretChooseNumbers(_)
        | Effect::SecretNumberGuess { .. }
        | Effect::RepeatEachPlayerPayUntilNone { .. }
        | Effect::MoveAttachment { .. }
        | Effect::AttachChosen { .. }
        | Effect::MoveAllAttachments { .. }
        | Effect::AttachChosenThen { .. }
        | Effect::RelocateAttachment { .. }
        | Effect::DestroyWeakest { .. }
        | Effect::ExchangeGreatestManaValue { .. }
        | Effect::PlayerMayPayCostThen { .. }
        | Effect::PlayerMaySacrificeNOr { .. }
        | Effect::PlayerMaySacrificeNThen { .. }
        | Effect::SacrificeAndIf { .. }
        | Effect::PlayerMayPayCostOr { .. }
        | Effect::PayManaToPreventDamage { .. }
        | Effect::SacrificeChosenByOpponent { .. }
        | Effect::ReorderTopLibrary { .. }
        | Effect::TopToBottomInAnyOrder { .. }
        | Effect::ChaosOfRevealedPlanes { .. }
        | Effect::ReorderTopLibraryOf { .. }
        | Effect::AddManaUnlessAnyPlayerPays { .. }
        | Effect::AddMana { .. }
        | Effect::MayDo { .. }
        | Effect::MayDoFor { .. }
        | Effect::MayDoOnceEachTurn { .. }
        | Effect::MayDoElse { .. }
        | Effect::OwnerPutsOnTopOrBottom { .. }
        | Effect::OwnerPutsSecondFromTopOrBottom { .. }
        | Effect::MayRemoveCountersSelfCreateTokens { .. }
        | Effect::MayExileTokensCreatedWithThisForCounters { .. }
        | Effect::EachPlayerMayPutFromHandOntoBattlefieldRepeatUntilNone { .. }
        | Effect::PlayerMayMillOr { .. }
        | Effect::RaidingParty
        | Effect::ChoosePhaseToSkipThisTurn
        | Effect::SoulbondPair { .. }
        | Effect::Clash { .. }
        | Effect::ChooseBasicLandType
        | Effect::ChooseNonbasicLandType
        | Effect::AnyPlayerMayPayManaAmount { .. }
        | Effect::AnyPlayerMayPayCost { .. }
        | Effect::PayLifeOrEnterTapped { .. } => {
            unreachable!("choice ops dispatch to exec_choice")
        }
        Effect::Planeswalk => {
            crate::planar::planeswalk(state);
            None
        }
        Effect::TargetPlayersCreaturesDontUntapNextUntap
        | Effect::CreaturesDontUntapDuringTargetPlayersNextUntap => {
            let filter = if matches!(op, Effect::TargetPlayersCreaturesDontUntapNextUntap) {
                &baylee_cards_dsl::Filter::YOUR_CREATURE
            } else {
                &baylee_cards_dsl::Filter::CREATURE
            };
            for player in players_of(PlayerRel::TargetPlayerOrController, state, you, res) {
                let timestamp = state.next_timestamp();
                state.effects.register(crate::effects::ContinuousEffect {
                    id: baylee_core::ids::EffectId::new(0),
                    source: Some(res.source),
                    controller: player,
                    origin: crate::effects::EffectOrigin::Resolution,
                    layer: baylee_cards_dsl::Modifier::DoesNotUntap.layer(),
                    timestamp,
                    duration: baylee_cards_dsl::Duration::UntilYourNextUntapStep,
                    filter: crate::effects::EffectFilter::Dsl(filter),
                    modifier: baylee_cards_dsl::Modifier::DoesNotUntap,
                });
            }
            None
        }
        Effect::ExchangeControlOfEventAndTarget => {
            let event = subjects::event(state, res)
                .filter(|r| subjects::on_battlefield(state, *r))
                .map(|r| r.object);
            let target = res
                .targets
                .first()
                .copied()
                .and_then(|id| subjects::target(state, res, id))
                .filter(|r| subjects::on_battlefield(state, *r))
                .map(|r| r.object);
            if let (Some(a), Some(b)) = (event, target) {
                control::exchange(state, a, b);
            }
            None
        }
        Effect::ExchangeControlOfSourceAndTarget => {
            let source = subjects::source(state, res)
                .filter(|r| subjects::on_battlefield(state, *r))
                .map(|r| r.object);
            let target = res
                .targets
                .first()
                .copied()
                .and_then(|id| subjects::target(state, res, id))
                .filter(|r| subjects::on_battlefield(state, *r))
                .map(|r| r.object);
            if let (Some(a), Some(b)) = (source, target) {
                control::exchange(state, a, b);
            }
            None
        }
        Effect::UnattachAllEquipmentFromTarget => {
            let &host = res.targets.first()?;
            if !state
                .object(host)
                .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
            {
                return None;
            }
            let equipped: Vec<ObjectId> = state
                .battlefield_seen()
                .filter(|&id| {
                    state.object(id).is_some_and(|o| {
                        o.attached_to == Some(host)
                            && o.characteristics()
                                .subtypes
                                .contains(baylee_core::generated::subtypes::artifact::EQUIPMENT)
                    })
                })
                .collect();
            if !equipped.is_empty() {
                for id in equipped {
                    if let Some(obj) = state.object_mut(id) {
                        obj.attached_to = None;
                    }
                }
                state.invalidate_projections();
            }
            None
        }
        Effect::FlipCoinsUntilLossOrStopCumulative => {
            match super::coin::flip(
                state,
                res,
                you,
                super::CoinContinuation::UntilLossOrStop { wins: 1 },
            ) {
                super::coin::Flip::Outcome(won) => {
                    if !won {
                        return None;
                    }
                    res.awaiting = Some(AwaitingOp::FlipCoinsUntilLossOrStopCumulative { wins: 1 });
                    Some(Pending::YesNo {
                        player: you,
                        prompt: YesNoPrompt::MayDo,
                        source: resolving_ability(state, res),
                    })
                }
                super::coin::Flip::Wait(pending) => Some(*pending),
            }
        }
        Effect::AttachedGainControlBy { new_controller } => {
            let host = crate::eval::attached_for_ability(
                state,
                res.source,
                source_version(state, res),
                source_attachment_lki(state, res.on_stack),
            )
            .map(|o| o.id)?;
            if let Some(&player) = players_of(new_controller, state, you, res).first() {
                gain_control(state, &[(host, player)]);
            }
            None
        }
        Effect::RevealTopPlayerMayPutOntoBattlefield { player, filter } => {
            let player = players_of(player, state, you, res).first().copied()?;
            let card = *state.zones.list(ZoneLocation::Library(player)).last()?;
            state.journal.record(GameEvent::Revealed {
                player,
                cards: vec![card],
            });
            let matches = state.object(card).is_some_and(|o| {
                eval::matches_with_context(filter, state, o, player, res.rule_context())
            });
            if !matches {
                return None;
            }
            res.awaiting = Some(AwaitingOp::RevealTopPlayerMayPut { player, card });
            Some(Pending::YesNo {
                player,
                prompt: YesNoPrompt::MayDo,
                source: resolving_ability(state, res),
            })
        }
        Effect::RevealUntilLandDealDamage { target } => life::reveal_until_land(state, res, target),
        Effect::Goad { target } => crate::combat::goad::resolve_target(state, res, target),
        Effect::GoadAll {
            filter,
            controlled_by,
        } => {
            let seats = controlled_by.map(|rel| players_of(rel, state, you, res));
            crate::combat::goad::resolve_all(state, res, filter, seats.as_deref())
        }
        Effect::PutNinjutsuOntoBattlefield => {
            wave4_combat::put_ninjutsu_onto_battlefield(state, res)
        }
        Effect::Myriad => wave4_combat::start_myriad(state, res),
        Effect::ExertSource => {
            wave4_combat::exert_source(state, res);
            None
        }
        Effect::Bolster(amount) => wave4_combat::start_bolster(state, res, amount),
        Effect::Exploit => wave4_combat::start_exploit(state, res),
        Effect::ReturnCraftedTransformed => reanimation::exec(state, res, op),
        Effect::BecomeRenowned(count) => {
            wave4_combat::become_renowned(state, res, count);
            None
        }
        Effect::HarnessSource => {
            super::lane_effects2::harness_source(state, res);
            None
        }
        Effect::PrepareAll(filter) => {
            super::lane_effects2::prepare_all(state, res, filter);
            None
        }
        Effect::SolveSource => {
            let expected_version = source_version(state, res);
            let can_solve = state.object(res.source).is_some_and(|o| {
                o.zone == crate::zone::Zone::Battlefield
                    && !o.status.contains(crate::object::Status::PHASED_OUT)
                    && expected_version.is_none_or(|v| o.version == v)
                    && !o.riders.contains(&crate::object::Rider::Solved)
            });
            if can_solve && let Some(obj) = state.object_mut(res.source) {
                obj.riders.push(crate::object::Rider::Solved);
            }
            None
        }
        Effect::Detain { target } => {
            wave4_combat::detain_target(state, res, target);
            None
        }
        Effect::DetainFilter { filter } => {
            wave4_combat::detain_filter(state, res, filter);
            None
        }
        Effect::WithSecondTarget(effects) => {
            with_target_group(
                state,
                res,
                op,
                effects,
                super::subjects::ActiveTargetGroup::Second,
            );
            None
        }
        Effect::WithThirdTarget(effects) => {
            with_target_group(
                state,
                res,
                op,
                effects,
                super::subjects::ActiveTargetGroup::Third,
            );
            None
        }
        Effect::WithAllTargets(effects) => {
            with_target_group(
                state,
                res,
                op,
                effects,
                super::subjects::ActiveTargetGroup::All,
            );
            None
        }
        Effect::WithRememberedObjects(effects) => {
            with_target_group(
                state,
                res,
                op,
                effects,
                super::subjects::ActiveTargetGroup::Remembered,
            );
            None
        }
        Effect::WithEventObject(effects) => {
            with_target_group(
                state,
                res,
                op,
                effects,
                super::subjects::ActiveTargetGroup::Event,
            );
            None
        }
        Effect::CaptureAffected { first, then } => {
            super::remembered::exec_capture_affected(state, res, first, then, op)
        }
        // The same instruction with nothing left to carry out closes it.
        Effect::EntersWith { effects: &[], .. } => {
            state.entries.close_counters(res.on_stack);
            None
        }
        Effect::EntersWith {
            filter,
            kind,
            amount,
            effects,
        } => {
            let count = u16::try_from(amount2(&amount, state, you, res)).unwrap_or(u16::MAX);
            let mut body = flatten(effects);
            if count > 0 {
                state
                    .entries
                    .open_counters(crate::entry::scoped::EntersWith {
                        on_stack: res.on_stack,
                        controller: you,
                        filter,
                        kind,
                        count,
                    });
                body.push(Effect::EntersWith {
                    filter,
                    kind,
                    amount,
                    effects: &[],
                });
            }
            let next = res.pc + 1;
            res.effects.splice(next..next, body);
            None
        }
        Effect::ForEachRemembered { filter, effects } => {
            super::remembered::exec_for_each_remembered(state, res, filter, effects, op)
        }
        Effect::ForEachPlayer { players, effects } => {
            super::wave3_ops::exec_for_each_player(state, res, players, effects, op)
        }
        Effect::CaptureMatching { filter, then } => {
            super::remembered::exec_capture_matching(state, res, filter, then, op)
        }
        Effect::RememberTargetsThen { then } => {
            super::remembered::exec_remember_targets_then(state, res, then, op)
        }
        Effect::ExileHand { who } => {
            for player in players_of(who, state, you, res) {
                let hand: Vec<ObjectId> = state.zones.list(ZoneLocation::Hand(player)).clone();
                for card in hand {
                    let owner = state.object(card).map_or(player, |o| o.owner);
                    let _ = state.move_object(
                        card,
                        ZoneLocation::Exile(owner),
                        ZonePosition::Top,
                        Cause::Effect,
                    );
                }
            }
            None
        }
        Effect::GrantRememberedExilePermission { filter, permission } => {
            super::permissions::grant_remembered_exile_permission(state, res, filter, permission)
        }
        Effect::Flickerform => super::wave18b::exec_flickerform(state, res),
        Effect::FlickerformReturnFromRelated => super::wave18b::exec_flickerform_return(state, res),
        Effect::BecomeAura {
            target,
            enchant,
            lose_this_ability,
            revert_cost,
        } => {
            super::animate::become_aura(
                state,
                res,
                target,
                enchant,
                lose_this_ability,
                revert_cost,
            );
            None
        }
        Effect::SetDynamicPT {
            subject,
            power,
            toughness,
            power_offset,
            toughness_offset,
            duration,
        } => {
            super::animate::set_dynamic_pt(
                state,
                res,
                subject,
                power,
                toughness,
                power_offset,
                toughness_offset,
                duration,
            );
            None
        }
        Effect::Unattach { target } => {
            super::attachments::unattach(state, res, target);
            None
        }
        Effect::AttachObject {
            object,
            to,
            optional,
        } => super::attachments::attach_object(state, res, object, to, optional),
        Effect::AttachLtbAttachments {
            of,
            filter,
            to,
            optional,
        } => super::attachments::attach_ltb_attachments(state, res, of, filter, to, optional),
        Effect::AttachSlot {
            object,
            to,
            optional,
        } => attachments::attach_slot(state, res, object, to, optional),
        Effect::PutOntoBattlefieldAttached {
            subject,
            host,
            owner_control,
            tapped,
        } => super::wave15b::put_onto_battlefield_attached(
            state,
            res,
            subject,
            host,
            owner_control,
            tapped,
        ),
        Effect::CreateTokenAttached {
            token,
            amount,
            host,
        } => super::wave15b::create_token_attached(state, res, token, amount, host),
        Effect::PutOntoBattlefieldAttacking {
            subject,
            owner_control,
            tapped,
        } => super::wave15b::put_onto_battlefield_attacking(
            state,
            res,
            subject,
            owner_control,
            tapped,
        ),
        Effect::ChooseCardConstrained {
            chooser,
            zone,
            filter,
            min,
            max,
            at_random,
            distinct_names,
            reveal_chosen,
            movement,
            then,
        } => super::wave15b::choose_card_constrained(
            state,
            res,
            chooser,
            zone,
            filter,
            min,
            max,
            at_random,
            distinct_names,
            reveal_chosen,
            movement,
            then,
            op,
        ),
        Effect::ChooseDistinctPowersOnBattlefield {
            chooser,
            filter,
            min,
            max,
            then,
        } => super::wave15b::choose_distinct_powers_on_battlefield(
            state, res, chooser, filter, min, max, then, op,
        ),
        Effect::DiscardDefined { cards } => super::wave15b::discard_defined(state, res, cards),
        Effect::Demonstrate => demonstrate_start(state, res),
        Effect::Ripple(n) => ripple_start(state, res, n),
        Effect::MayPayEnergyEqualToTargetCmcThen { then } => {
            let &target = res.targets.first()?;
            let cmc = target_chars_of(res, state, target)
                .map_or(0, crate::object::Characteristics::mana_value);
            let amount = u16::try_from(cmc).unwrap_or(u16::MAX);
            if u32::from(state.players[usize::from(you.get())].energy) < cmc {
                return None;
            }
            res.awaiting = Some(AwaitingOp::MayPayEnergyThen { amount, then });
            Some(Pending::YesNo {
                player: you,
                prompt: YesNoPrompt::PayEnergy { amount },
                source: resolving_ability(state, res),
            })
        }
        Effect::GrantFoundExilePermission(permission) => {
            super::lane_effects2::grant_found_permission(state, res, permission);
            None
        }
        Effect::GrantExiledThisWayPermission(permission) => {
            for card in super::delayed_general::still_exiled(state, res) {
                super::permissions::grant_exile_permission(state, res, card.object, permission);
            }
            None
        }
        Effect::AtNextEndStepIfStillExiled { effects } => {
            let related_objects = super::delayed_general::still_exiled(state, res);
            if !related_objects.is_empty() {
                state.delayed.push(crate::state::DelayedTrigger {
                    controller: you,
                    when: crate::state::DelayedWhen::NextEndStep,
                    action: crate::state::DelayedAction::GeneralTrigger(Box::new(
                        crate::state::DelayedTriggerSpec {
                            source: res.source,
                            source_version: source_version(state, res).unwrap_or(0),
                            effects,
                            text: res.text,
                            condition: Some(&baylee_cards_dsl::Condition::RelatedCardStillExiled),
                            targets: None,
                            remembered: None,
                            related_objects,
                        },
                    )),
                });
            }
            None
        }
        Effect::ReturnDelayedObjectsToBattlefield { .. }
        | Effect::ReturnDelayedExileToGraveyard => {
            let objects: Vec<_> = state
                .object(res.on_stack)
                .into_iter()
                .flat_map(|o| o.riders.iter())
                .filter_map(|r| match *r {
                    crate::object::Rider::DelayedReturnObject(reference) => Some(reference),
                    _ => None,
                })
                .collect();
            for reference in objects {
                let Effect::ReturnDelayedObjectsToBattlefield { owner_control } = op else {
                    if let Some(card) = state.object(reference.object).filter(|o| {
                        o.version == reference.version && o.zone == crate::zone::Zone::Exile
                    }) {
                        let _ = state.move_object(
                            reference.object,
                            crate::zone::ZoneLocation::Graveyard(card.owner),
                            crate::zone::ZonePosition::Top,
                            crate::event::Cause::Effect,
                        );
                    }
                    continue;
                };
                if state.object(reference.object).is_some_and(|o| {
                    o.zone == crate::zone::Zone::Graveyard && o.version == reference.version
                }) {
                    super::reanimation::return_card(
                        state,
                        reference.object,
                        you,
                        owner_control,
                        None,
                    );
                }
            }
            None
        }
        Effect::GrantActivatedAbilitiesWhenTargetCast { duration } => {
            static TRIGGER_SPEC: baylee_cards_dsl::Trigger =
                baylee_cards_dsl::Trigger::SpellCast(&baylee_cards_dsl::Filter::ControlledByYou);
            static APPLY_EOT: &[Effect] = &[Effect::GrantActivatedAbilitiesWhenTargetCast {
                duration: baylee_cards_dsl::Duration::UntilEndOfTurn,
            }];
            static APPLY_PERM: &[Effect] = &[Effect::GrantActivatedAbilitiesWhenTargetCast {
                duration: baylee_cards_dsl::Duration::Indefinitely,
            }];
            if let Some(&target) = res.targets.first() {
                let target_ref = super::continuous_subjects::target(state, res, target)?;
                let lich = subjects::source(state, res)?;
                let effects = match duration {
                    baylee_cards_dsl::Duration::Indefinitely => APPLY_PERM,
                    _ => APPLY_EOT,
                };
                let after = state.journal.last_seq();
                state.delayed.push(crate::state::DelayedTrigger {
                    controller: you,
                    when: crate::state::DelayedWhen::OnEvent {
                        trigger: &TRIGGER_SPEC,
                        watch: Some(target_ref),
                        watch_battlefield: false,
                        duration: baylee_cards_dsl::DelayedDuration::OneShotThisTurn,
                        context: res.rule_context(),
                        after,
                    },
                    action: crate::state::DelayedAction::GeneralTrigger(Box::new(
                        crate::state::DelayedTriggerSpec {
                            source: lich.object,
                            source_version: lich.version,
                            effects,
                            text: res.text,
                            condition: None,
                            targets: None,
                            remembered: None,
                            related_objects: Vec::new(),
                        },
                    )),
                });
            } else if let Some(card_id) = res.event_object {
                let lich = subjects::source(state, res)
                    .filter(|source| subjects::on_battlefield(state, *source))?;
                let card_obj = state.object(card_id)?;
                let face_idx = usize::from(card_obj.face_index);
                let def = card_obj.card.and_then(|c| state.bases.card(c.index))?;
                let timestamp = state.next_timestamp();
                let filter = crate::effects::EffectFilter::ObjectIs(lich.object, lich.version);
                for ability_def in def.abilities_for_face(face_idx) {
                    if ability_def.is_intrinsic_mana_ability() {
                        continue;
                    }
                    let is_activated = matches!(
                        ability_def,
                        baylee_cards_dsl::AbilityDef::Activated { .. }
                            | baylee_cards_dsl::AbilityDef::ActivatedConditional { .. }
                            | baylee_cards_dsl::AbilityDef::Loyalty { .. }
                            | baylee_cards_dsl::AbilityDef::ModalActivated { .. }
                            | baylee_cards_dsl::AbilityDef::Encore { .. }
                            | baylee_cards_dsl::AbilityDef::Unearth { .. }
                    );
                    if !is_activated {
                        continue;
                    }
                    state.effects.register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(res.source),
                        controller: you,
                        origin: crate::effects::EffectOrigin::Resolution,
                        layer: baylee_cards_dsl::Layer::Ability,
                        timestamp,
                        duration,
                        filter,
                        modifier: baylee_cards_dsl::Modifier::GrantActivatedDefinition(ability_def),
                    });
                }
            }
            None
        }
    }
}

fn demonstrate_start(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let you = res.controller;
    if let Some((original, opp)) = res.subject.demonstrate_opp.take() {
        super::deeds_instead::copies_again(state, res, opp);
        if res.subject.settled_deeds > 0 {
            res.subject.demonstrate_opp = Some((original, opp));
        }
        let copy = copy_spell(state, original, opp, &[], res.text)?;
        return retarget::start_copy(state, res, copy);
    }
    res.awaiting = Some(AwaitingOp::DemonstrateConfirm);
    Some(Pending::YesNo {
        player: you,
        prompt: YesNoPrompt::MayDo,
        source: resolving_ability(state, res),
    })
}

pub(super) fn resume_demonstrate_confirm(state: &mut GameState, res: &mut Resolution) -> Flow {
    let you = res.controller;
    let opponents = eval::players(PlayerRel::Opponent, state, you).unwrap_or_default();
    if opponents.len() > 1 {
        res.awaiting = Some(AwaitingOp::DemonstrateOpponent);
        return Flow::Wait(Pending::ChoosePlayer {
            player: you,
            options: opponents,
        });
    }
    demonstrate_begin_copies(state, res, opponents.first().copied())
}

pub(super) fn resume_demonstrate_opponent(
    state: &mut GameState,
    res: &mut Resolution,
    opp: PlayerId,
) -> Flow {
    demonstrate_begin_copies(state, res, Some(opp))
}

fn demonstrate_begin_copies(
    state: &mut GameState,
    res: &mut Resolution,
    opp: Option<PlayerId>,
) -> Flow {
    let you = res.controller;
    let Some(original) = subjects::source(state, res) else {
        res.pc += 1;
        return run(state, res);
    };
    let Some(your_copy) = copy_spell(state, original, you, &[], res.text) else {
        res.pc += 1;
        return run(state, res);
    };
    if let Some(opp) = opp {
        res.subject.demonstrate_opp = Some((original, opp));
        res.effects.insert(res.pc + 1, Effect::Demonstrate);
    }
    let more = super::deeds_instead::more_copies(state, you);
    if more > 0 {
        res.effects.insert(
            res.pc + 1,
            Effect::CopyThisSpell {
                amount: Amount::Fixed(more),
            },
        );
        res.subject.settled_deeds = 1;
    }
    if let Some(pending) = retarget::start_copy(state, res, your_copy) {
        return Flow::Wait(pending);
    }
    res.pc += 1;
    run(state, res)
}

fn ripple_start(state: &mut GameState, res: &mut Resolution, n: u8) -> Option<Pending> {
    let you = res.controller;
    if n == 0 {
        let rest: Vec<ObjectId> = std::mem::take(&mut res.subject.found)
            .into_iter()
            .filter_map(|r| {
                state
                    .object(r.object)
                    .filter(|o| o.zone == crate::zone::Zone::Library && o.version == r.version)
                    .map(|_| r.object)
            })
            .collect();
        if rest.len() > 1 {
            res.awaiting = Some(AwaitingOp::RippleBottom { rest: rest.clone() });
            return Some(Pending::ChooseCards {
                player: you,
                options: rest,
                min: 1,
                max: 1,
                prompt: ChoicePrompt::PutOnBottom,
                total: None,
            });
        }
        for card in rest {
            let _ = state.move_object(
                card,
                ZoneLocation::Library(you),
                ZonePosition::Bottom,
                Cause::Effect,
            );
        }
        return None;
    }
    if state.zones.list(ZoneLocation::Library(you)).is_empty() {
        return None;
    }
    res.awaiting = Some(AwaitingOp::RippleReveal { n });
    Some(Pending::YesNo {
        player: you,
        prompt: YesNoPrompt::MayDo,
        source: resolving_ability(state, res),
    })
}

pub(super) fn resume_ripple_reveal(state: &mut GameState, res: &mut Resolution, n: u8) -> Flow {
    let you = res.controller;
    let spell_name = subjects::source(state, res)
        .and_then(|r| state.source_object(r))
        .map(|o| o.characteristics().name);
    let top_ids: Vec<ObjectId> = state
        .zones
        .list(ZoneLocation::Library(you))
        .iter()
        .rev()
        .take(usize::from(n))
        .copied()
        .collect();
    let mut revealed = Vec::with_capacity(top_ids.len());
    let mut matches = Vec::new();
    for id in top_ids {
        if let Some(obj) = state.object(id) {
            let r = baylee_core::ids::DamageSourceRef {
                object: id,
                version: obj.version,
            };
            revealed.push(r);
            if spell_name.is_some_and(|name| obj.characteristics().name == name)
                && !obj
                    .characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::LAND)
            {
                matches.push(r);
            }
        }
    }
    res.subject.found = revealed;
    res.effects.insert(res.pc + 1, Effect::Ripple(0));
    if !matches.is_empty() {
        let offer = super::play_cards::PlayOffer {
            player: you,
            cards: matches,
            remaining_plays: None,
            cost: baylee_cards_dsl::PlayCostMode::WithoutPayingManaCost,
            flags: super::play_cards::PlayFlags {
                cast_only: true,
                copy: false,
                exile_instead_of_graveyard: false,
            },
            optional: true,
        };
        if let Some(pending) = super::play_cards::continue_play(state, res, offer) {
            return Flow::Wait(pending);
        }
    }
    res.pc += 1;
    run(state, res)
}

fn with_target_group(
    state: &GameState,
    res: &mut Resolution,
    op: Effect,
    effects: &'static [Effect],
    group: super::subjects::ActiveTargetGroup,
) {
    let after_len = res.instructions_left();
    if let Some(frame) = res
        .subject
        .target_restore_frames
        .pop_if(|frame| frame.tail_from_end == after_len && frame.active_group == group)
    {
        res.targets = frame.saved_targets;
        res.target_players = frame.saved_target_players;
        res.chosen_player = frame.saved_chosen_player;
        res.targeted = frame.saved_targeted;
        return;
    }
    if effects.is_empty() {
        return;
    }
    let (new_targets, new_players): (SmallVec<[ObjectId; 2]>, baylee_core::ids::SeatSet) =
        match group {
            super::subjects::ActiveTargetGroup::Second => (
                SmallVec::from_slice(&res.second_targets),
                res.subject.second_players(),
            ),
            super::subjects::ActiveTargetGroup::Third => (
                SmallVec::from_slice(res.subject.third_targets()),
                res.subject.third_players(),
            ),
            super::subjects::ActiveTargetGroup::All => {
                let mut all_targets: SmallVec<[ObjectId; 2]> = SmallVec::new();
                for &id in res
                    .subject
                    .first_slot_targets(&res.targets)
                    .iter()
                    .chain(res.second_targets.iter())
                    .chain(res.subject.third_targets().iter())
                {
                    if !all_targets.contains(&id) {
                        all_targets.push(id);
                    }
                }
                let mut all_players = res
                    .subject
                    .target_restore_frames
                    .first()
                    .map_or(res.target_players, |frame| frame.saved_target_players);
                for p in res
                    .subject
                    .second_players()
                    .iter()
                    .chain(res.subject.third_players().iter())
                {
                    all_players.insert(p);
                }
                (all_targets, all_players)
            }
            super::subjects::ActiveTargetGroup::Remembered => (
                super::lane_effects::remembered_together(state, res),
                baylee_core::ids::SeatSet::new(),
            ),
            super::subjects::ActiveTargetGroup::Event => (
                super::subjects::event(state, res)
                    .filter(|&reference| super::subjects::is_current(state, reference))
                    .map(|reference| reference.object)
                    .into_iter()
                    .collect(),
                baylee_core::ids::SeatSet::new(),
            ),
        };
    res.subject
        .target_restore_frames
        .push(super::subjects::TargetRestoreFrame {
            tail_from_end: after_len,
            active_group: group,
            saved_targets: std::mem::replace(&mut res.targets, new_targets),
            saved_target_players: std::mem::replace(&mut res.target_players, new_players),
            saved_chosen_player: res.chosen_player,
            saved_targeted: std::mem::replace(&mut res.targeted, true),
        });
    res.chosen_player = (new_players.len() == 1)
        .then(|| new_players.iter().next())
        .flatten();
    let mut body = program(state, effects);
    body.push(op);
    let next = res.pc + 1;
    res.effects.splice(next..next, body);
}

pub(super) fn cleansing_advance(
    state: &mut GameState,
    res: &mut Resolution,
    permanents: Vec<ObjectId>,
    mut current_idx: usize,
    mut remaining_players: Vec<PlayerId>,
    mut to_destroy: Vec<ObjectId>,
    life: u16,
) -> Option<Pending> {
    while current_idx < permanents.len() {
        let perm = permanents[current_idx];
        if !state
            .object(perm)
            .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
        {
            current_idx += 1;
            remaining_players =
                eval::players(PlayerRel::EachPlayer, state, state.turn.active).unwrap_or_default();
            continue;
        }
        while !remaining_players.is_empty() {
            let asked = remaining_players.remove(0);
            if state.can_pay_life(asked, i32::from(life)) {
                res.awaiting = Some(AwaitingOp::Cleansing {
                    asked,
                    permanents,
                    current_idx,
                    remaining_players,
                    to_destroy,
                    life,
                });
                // The land the payment keeps, named: a seat that paid for
                // ten lands was told "Pay 1 life?" ten times and could not
                // tell its own from its opponent's (Carbon b8, segment 3,
                // attempt 27, q163-q173; CR 608.2d).
                return Some(Pending::YesNo {
                    player: asked,
                    prompt: crate::choice::YesNoPrompt::PayLife {
                        amount: u32::from(life),
                        permanent: Some(perm),
                    },
                    source: resolving_ability(state, res),
                });
            }
        }
        to_destroy.push(perm);
        current_idx += 1;
        remaining_players =
            eval::players(PlayerRel::EachPlayer, state, state.turn.active).unwrap_or_default();
    }
    if !to_destroy.is_empty() {
        sba::destroy_all(state, &to_destroy, false);
    }
    None
}

pub(super) fn discard_up_to_advance(
    state: &mut GameState,
    res: &mut Resolution,
    mut remaining: Vec<PlayerId>,
    discards: Vec<(ObjectId, PlayerId)>,
    max_cards: u8,
) -> Option<Pending> {
    while !remaining.is_empty() {
        let asked = remaining.remove(0);
        if state.has_left(asked) {
            continue;
        }
        let options = state.zones.list(ZoneLocation::Hand(asked)).clone();
        if options.is_empty() || max_cards == 0 {
            continue;
        }
        let max = u8::try_from(options.len().min(usize::from(max_cards))).unwrap_or(max_cards);
        res.awaiting = Some(AwaitingOp::DiscardUpToForPlayers {
            asked,
            remaining,
            discards,
            max: max_cards,
        });
        return Some(Pending::ChooseCards {
            player: asked,
            options,
            min: 0,
            max,
            prompt: ChoicePrompt::Discard,
            total: None,
        });
    }
    super::discard_or_ask(state, res, &discards)
}

pub(super) fn any_player_sac_or_damage_advance(
    state: &mut GameState,
    res: &mut Resolution,
    mut remaining: Vec<PlayerId>,
    filter: &'static baylee_cards_dsl::Filter,
    count: u8,
    damage: u16,
    effects: &'static [Effect],
) -> Option<Pending> {
    while !remaining.is_empty() {
        let asked = remaining.remove(0);
        if state.has_left(asked) {
            continue;
        }
        let matches = chosen::options(state, asked, filter, asked, res.source);
        if matches.len() >= usize::from(count) {
            res.awaiting = Some(AwaitingOp::AnyPlayerSacrificeOrDamage {
                asked,
                remaining,
                step: 0,
                filter,
                count,
                damage,
                effects,
            });
            return Some(Pending::YesNo {
                player: asked,
                prompt: crate::choice::YesNoPrompt::SacrificeToEnter { count },
                source: resolving_ability(state, res),
            });
        }
        res.awaiting = Some(AwaitingOp::AnyPlayerSacrificeOrDamage {
            asked,
            remaining,
            step: 2,
            filter,
            count,
            damage,
            effects,
        });
        return Some(Pending::YesNo {
            player: asked,
            prompt: crate::choice::YesNoPrompt::Generic,
            source: resolving_ability(state, res),
        });
    }
    None
}

/// The X a "when you cast this spell" on the stack says is that spell's, so it
/// changes with it (CR 107.3i).
fn follow_own_x(state: &mut GameState, spell: ObjectId, value: u32) {
    let Some(version) = state.object(spell).map(|object| object.version) else {
        return;
    };
    for id in state.zones.list(crate::zone::ZoneLocation::Stack).clone() {
        let Some(object) = state.object_mut(id) else {
            continue;
        };
        if object.ability.is_some_and(|ability| {
            ability.source == spell
                && object
                    .riders
                    .contains(&crate::object::Rider::AbilitySourceVersion(version))
                && object
                    .own_abilities
                    .as_ref()
                    .and_then(|list| list.get(ability.index as usize))
                    .is_some_and(crate::state::reads::own_cast_says_x)
        }) {
            object.x_value = value;
        }
    }
}

// Resolution-only source-power tests use CR 608.2h's retained value after
// the source leaves. Activation restrictions still inspect the live source.
/// The most times an [`Effect::Repeat`] runs its list: a bound on the
/// program it builds, far above any count a card reaches.
pub(crate) const REPEAT_CAP: u32 = 4096;

#[allow(clippy::too_many_lines)]
pub(super) fn resolution_condition(
    state: &GameState,
    res: &Resolution,
    condition: baylee_cards_dsl::Condition,
) -> bool {
    use baylee_cards_dsl::{Condition, Filter};
    match condition {
        Condition::ChosenColorIs(color) => res
            .subject
            .chosen_color
            .or_else(|| state.object(res.source).and_then(|o| o.chosen_color))
            .and_then(eval::color_of_mana)
            .is_some_and(|chosen| chosen == color),
        Condition::DiscardedForCost(filter) => eval::discarded_for_cost(
            state,
            res.on_stack,
            res.controller,
            res.rule_context(),
            filter,
        ),
        Condition::ReturnedForCost(filter) => eval::returned_for_cost(
            state,
            res.on_stack,
            res.controller,
            res.rule_context(),
            filter,
        ),
        Condition::SacrificedForCost(filter) => eval::sacrificed_for_cost(
            state,
            res.on_stack,
            res.controller,
            res.rule_context(),
            filter,
        ),
        // COMPAT(rules_revision 9): a bestowed Aura that left in
        // response used to forget which form its ability came from.
        Condition::SourceMatches(filter)
            if state.rules_revision >= 9 && eval::permanent_property(filter) =>
        {
            eval::condition_with_event(
                state,
                res.controller,
                res.rule_context(),
                condition,
                source_version(state, res),
                None,
            )
        }
        Condition::SourceMatches(Filter::PowerAtLeast(n)) => {
            state
                .object(res.on_stack)
                .and_then(|o| o.source_power_lki)
                .or_else(|| {
                    state
                        .object(res.source)
                        .and_then(|o| o.characteristics().power)
                })
                .unwrap_or(0)
                >= *n
        }
        // Read through the resolution's own amount reader, which knows the
        // stack object and what this resolution has done (`ThisWay`).
        Condition::AmountIsEven(amount) => {
            amount2(&amount, state, res.controller, res).is_multiple_of(2)
        }
        Condition::CreatureDamagedBySourceDiedThisTurn => source_version(state, res)
            .or_else(|| state.object(res.source).map(|object| object.version))
            .is_some_and(|version| {
                state.source_damage_caused_death(baylee_core::ids::DamageSourceRef {
                    object: res.source,
                    version,
                })
            }),
        Condition::AmountAtLeast(amount, minimum) => {
            amount2(&amount, state, res.controller, res) >= minimum
        }
        Condition::AmountCompare { left, op, right } => op.holds(
            amount2(left, state, res.controller, res),
            amount2(right, state, res.controller, res),
        ),
        Condition::ObjectMatches { what, filter } => {
            resolution_object_matches(state, res, *what, filter)
        }
        Condition::All(parts) => parts.iter().all(|c| resolution_condition(state, res, *c)),
        Condition::Any(parts) => parts.iter().any(|c| resolution_condition(state, res, *c)),
        Condition::Not(inner) => !resolution_condition(state, res, *inner),
        Condition::TriggerOnly(inner) => resolution_condition(state, res, *inner),
        Condition::TargetSpellWouldDestroy(filter) => {
            super::would_destroy::target_spell_would_destroy(state, res, filter)
        }
        Condition::KickedWith(index) => state
            .object(res.on_stack)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .or_else(|| state.damage_source(res.source, source_version(state, res)))
            .or_else(|| state.object(res.on_stack))
            .is_some_and(|object| object.kicked_with(index)),
        Condition::OptionalCostPaid => state
            .object(res.on_stack)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .or_else(|| state.damage_source(res.source, source_version(state, res)))
            .or_else(|| state.object(res.on_stack))
            .is_some_and(|object| {
                object
                    .riders
                    .contains(&crate::object::Rider::OptionalCostPaid)
            }),
        Condition::ControlledSubtypeOnCast(sub) => state
            .object(res.on_stack)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .or_else(|| state.damage_source(res.source, source_version(state, res)))
            .or_else(|| state.object(res.on_stack))
            .is_some_and(|object| {
                object
                    .riders
                    .contains(&crate::object::Rider::ControlledSubtypeOnCast(sub))
            }),
        Condition::SourceWasCastByYou => state
            .object(res.on_stack)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .or_else(|| state.damage_source(res.source, source_version(state, res)))
            .is_some_and(|object| object.cast_history.caster() == Some(res.controller)),
        Condition::SourceWasCast => state
            .object(res.on_stack)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .or_else(|| state.damage_source(res.source, source_version(state, res)))
            .is_some_and(|object| object.cast_history.caster().is_some()),
        Condition::CastFromOtherThanHand => state
            .object(res.on_stack)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .or_else(|| state.damage_source(res.source, source_version(state, res)))
            .is_some_and(|object| {
                object.cast_history.caster().is_some() && !object.cast_history.was_from_hand()
            }),
        Condition::SourceCastFromZone(zone) => state
            .object(res.on_stack)
            .filter(|object| object.kind == crate::object::ObjectKind::Spell)
            .or_else(|| state.damage_source(res.source, source_version(state, res)))
            .is_some_and(|object| eval::object_was_cast_from_zone(object, zone)),
        Condition::IsRenowned => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| object.riders.contains(&crate::object::Rider::Renowned)),
        Condition::IsMonstrous => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| object.riders.contains(&crate::object::Rider::Monstrous)),
        Condition::ClassLevelExactly(_) | Condition::ClassLevelAtLeast(_) => {
            eval::condition_with_event(
                state,
                res.controller,
                res.rule_context(),
                condition,
                source_version(state, res),
                None,
            )
        }
        Condition::IsSuspected => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| object.riders.contains(&crate::object::Rider::Suspected)),
        Condition::IsSolved => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| object.riders.contains(&crate::object::Rider::Solved)),
        Condition::IsHarnessed => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| object.riders.contains(&crate::object::Rider::Harnessed)),
        Condition::ChosenMode(mode) => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| {
                object
                    .riders
                    .contains(&crate::object::Rider::ChosenMode(mode))
            }),
        Condition::CountersOnSelf(kind, min) => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| object.counters.get(kind) >= u16::from(min)),
        Condition::CountersOnSelfExactly(kind, count) => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| object.counters.get(kind) == u16::from(count)),
        Condition::CountersOnSelfBetween(kind, min, max) => state
            .damage_source(res.source, source_version(state, res))
            .is_some_and(|object| {
                (u16::from(min)..=u16::from(max)).contains(&object.counters.get(kind))
            }),
        Condition::GiftWasPromised => super::gift_recipient_of_resolution(state, res).is_some(),
        Condition::HasInitiative(who) => players_of(who, state, res.controller, res)
            .into_iter()
            .any(|p| state.initiative == Some(p)),
        Condition::IsMonarch(who) => players_of(who, state, res.controller, res)
            .into_iter()
            .any(|p| state.monarch == Some(p)),
        Condition::CompletedADungeon(who) => players_of(who, state, res.controller, res)
            .into_iter()
            .any(|p| {
                state
                    .players
                    .get(usize::from(p.get()))
                    .is_some_and(|pl| pl.dungeons_completed > 0)
            }),
        Condition::CountersPlacedOnSourceThisTurn { kind, by_you } => {
            eval::counters_placed_on_source_this_turn(
                state,
                res.controller,
                res.source,
                source_version(state, res),
                kind,
                by_you,
            )
        }
        Condition::CountersPlacedThisTurn { .. } => eval::condition_with_event(
            state,
            res.controller,
            res.rule_context(),
            condition,
            source_version(state, res),
            None,
        ),
        Condition::WasForetold => state
            .object(res.on_stack)
            .filter(|o| o.kind == crate::object::ObjectKind::Spell)
            .map_or_else(
                || eval::object_was_foretold(state, res.source, source_version(state, res)),
                |o| {
                    o.riders
                        .iter()
                        .any(|r| matches!(r, crate::object::Rider::Foretold { .. }))
                },
            ),
        Condition::WasSneaked => state
            .object(res.on_stack)
            .filter(|o| o.kind == crate::object::ObjectKind::Spell)
            .map_or_else(
                || eval::object_was_sneaked(state, res.source, source_version(state, res)),
                |o| o.riders.contains(&crate::object::Rider::Sneaked),
            ),
        Condition::TreasureManaWasSpent => state
            .object(res.on_stack)
            .and_then(|o| o.paid.as_ref())
            .map_or_else(
                || eval::object_spent_treasure_mana(state, res.source, source_version(state, res)),
                |paid| crate::mana_provenance::paid_spent_treasure_mana(state, paid),
            ),
        Condition::RememberedMatches(filter) => res.subject.remembered().is_some_and(|list| {
            list.iter()
                .any(|rem| remembered::remembered_item_matches_filter(filter, state, res, rem))
        }),
        Condition::PlayerAttackedYouThisTurn(who) => players_of(who, state, res.controller, res)
            .into_iter()
            .any(|seat| {
                state
                    .per_turn
                    .attacked_players
                    .items
                    .contains(&(seat, res.controller))
            }),
        Condition::YouAreRememberedPlayer => {
            res.subject.remembered_players.contains(&res.controller)
        }
        _ => {
            eval::condition_holds_with_context(state, res.controller, res.rule_context(), condition)
        }
    }
}

fn discover(state: &mut GameState, res: &Resolution, mana_value: u32) -> Option<Pending> {
    // CR 701.57a, the part that is done as the ability resolves: the
    // exiling, and the cards passed over put on the bottom in a
    // random order. The cast is the engine's to offer once this
    // resolution is over (`GameState::discovered`); the cards already
    // under the library are the same cards in the same random order
    // either way.
    let you = res.controller;
    let mut passed = Vec::new();
    let mut found = None;
    while let Some(&top) = state.zones.list(ZoneLocation::Library(you)).last() {
        let _ = state.move_object(
            top,
            ZoneLocation::Exile(you),
            ZonePosition::Top,
            Cause::Effect,
        );
        let Some(obj) = state.object(top) else {
            break;
        };
        // A card that did not leave the library would be exiled
        // again and again: stop where the effect stops being able to
        // do what it says.
        if obj.zone != crate::zone::Zone::Exile {
            break;
        }
        let c = obj.characteristics();
        if !c.types.contains(baylee_core::types::TypeSet::LAND) && c.mana_value() <= mana_value {
            found = Some((top, obj.version));
            break;
        }
        passed.push(top);
    }
    state.rng.shuffle(&mut passed);
    for card in passed {
        let _ = state.move_object(
            card,
            ZoneLocation::Library(you),
            ZonePosition::Bottom,
            Cause::Effect,
        );
    }
    if let Some((card, version)) = found {
        state.discovered.push((you, card, version));
    }
    None
}

static TAKKLEMAGGOT_PING: &[baylee_cards_dsl::AbilityDef] = &[baylee_cards_dsl::triggered!(
    baylee_cards_dsl::Trigger::StepBeginChosenOpponent {
        step: baylee_cards_dsl::StepKind::Upkeep,
    },
    &[Effect::DealDamage {
        amount: baylee_cards_dsl::Amount::Fixed(1),
        target: TargetSpec::Player(PlayerRel::ActivePlayer),
    }]
)];

fn takklemaggot_death(state: &mut GameState, res: &mut Resolution) -> Option<Pending> {
    let you = res.controller;
    let chooser = *players_of(PlayerRel::ControllerOfEvent, state, you, res).first()?;
    let aura = subjects::moving_source(state, res)?;
    if !state
        .object(aura.object)
        .is_some_and(|o| o.zone == crate::zone::Zone::Graveyard && o.is_card())
    {
        return None;
    }
    let options: Vec<ObjectId> = state
        .battlefield_seen()
        .filter(|&host| crate::aura_bindings::can_attach(state, aura.object, host))
        .collect();
    if !options.is_empty() {
        res.awaiting = Some(AwaitingOp::TakklemaggotAttach { aura });
        return Some(Pending::ChooseCards {
            player: chooser,
            options,
            min: 1,
            max: 1,
            prompt: crate::choice::ChoicePrompt::NewHost { aura: aura.object },
            total: None,
        });
    }
    let printed = state.object(aura.object).and_then(GameObject::printed_face);
    let abilities = crate::object::AbilityList::from_static(TAKKLEMAGGOT_PING, printed, None);
    if let Some(obj) = state.object_mut(aura.object) {
        let owner = obj.owner;
        obj.kind = ObjectKind::Permanent;
        obj.set_controller(owner);
        obj.original_base = Some(std::sync::Arc::clone(&obj.base));
        obj.base_mut()
            .subtypes
            .remove(baylee_core::generated::subtypes::enchantment::AURA);
        obj.cache.clear();
        obj.set_chosen_opponent(Some(chooser));
        obj.take_abilities(abilities);
        obj.riders.push(crate::object::Rider::EntryCopyApplied);
    }
    state.set_tapped(aura.object, false);
    let _ = state.move_object(
        aura.object,
        ZoneLocation::Battlefield,
        ZonePosition::Top,
        Cause::Effect,
    );
    None
}

fn resolution_object_matches(
    state: &GameState,
    res: &Resolution,
    what: TargetSpec,
    filter: &'static baylee_cards_dsl::Filter,
) -> bool {
    let reference = match what {
        TargetSpec::ThisObject => subjects::source(state, res),
        TargetSpec::EventObject => subjects::event(state, res),
        _ => res
            .targets
            .first()
            .and_then(|&id| subjects::target(state, res, id)),
    };
    let Some(r) = reference else {
        return false;
    };
    let Some(object) = state.source_object(r) else {
        return false;
    };
    let context = res.rule_context();
    // A card that was chosen where it lay is asked about itself. The permanent
    // it had been before is another object (CR 400.7).
    // COMPAT(rules_revision 6): below it the permanent was asked.
    let chosen_as_a_card = state.rules_revision >= 6
        && !matches!(what, TargetSpec::ThisObject | TargetSpec::EventObject)
        && res.target_lki.as_ref().is_some_and(|targets| {
            targets
                .iter()
                .any(|target| target.id == r.object && target.version == r.version)
        });
    if object.zone != crate::zone::Zone::Battlefield
        && let Some(&(_, ltb_ver)) = state.ltb_versions.iter().find(|&&(id, ver)| {
            id == r.object
                && (ver == r.version || !chosen_as_a_card && ver.wrapping_add(1) == r.version)
        })
    {
        // InZone reads the successor's location, while combat history is
        // keyed by the incarnation that left the battlefield.
        let mut as_it_was = object.clone();
        as_it_was.version = ltb_ver;
        if !state
            .damage_source(r.object, Some(ltb_ver))
            .is_some_and(|pre| pre.status.contains(crate::object::Status::FACE_DOWN))
            && let Some(was) = state.last_known_characteristics(r.object)
        {
            as_it_was.counters = state
                .ltb_counters
                .iter()
                .find(|(id, _)| *id == r.object)
                .map_or_default(|(_, counters)| counters.clone());
            return eval::matches_projected_with_context(
                filter,
                state,
                &as_it_was,
                was,
                res.controller,
                context,
            );
        }
        return eval::matches_with_context(filter, state, &as_it_was, res.controller, context);
    }
    eval::matches_with_context(filter, state, object, res.controller, context)
}

pub(super) fn resolution_bound_seats(
    state: &GameState,
    res: &Resolution,
    you: PlayerId,
    modifier: &baylee_cards_dsl::Modifier,
) -> Option<Vec<PlayerId>> {
    use baylee_cards_dsl::{DamageRecipients, Modifier};
    let named_by_rule = match modifier {
        Modifier::Rule(rule) => rule.players(),
        _ => None,
    };
    if let Some(who) = named_by_rule {
        return crate::eval::players_for_source(who, state, you, Some(res.source))
            .is_none()
            .then(|| players_of(who, state, you, res));
    }
    let (Modifier::PlayersCantCast { who, .. }
    | Modifier::PlayerCantCast { who, .. }
    | Modifier::PlayerCantActivateNonMana { who }
    | Modifier::SpellsCantBeCountered { who, .. }
    | Modifier::SpellCastLimitPerTurn { who, .. }
    | Modifier::MatchingSpellCastLimitPerTurn { who, .. }
    | Modifier::PlayerHexproof { who }
    | Modifier::PlayerShroud { who }
    | Modifier::MaxHandSize { who, .. }
    | Modifier::PlayerProtectionFrom { who, .. }
    | Modifier::PlayerProtectionFromEverything { who }
    | Modifier::PlayerProtectionFromOpponents { who }
    | Modifier::PlayersCantGainLife(who)
    | Modifier::ModifyLifeGain { who, .. }
    | Modifier::PreventNoncombatDamageToPlayers { who, .. }
    | Modifier::MultiplyDamageFrom {
        recipients: DamageRecipients::Players(who) | DamageRecipients::PlayersOrTheirPermanents(who),
        ..
    }
    | Modifier::AddDamageFrom {
        recipients: DamageRecipients::Players(who) | DamageRecipients::PlayersOrTheirPermanents(who),
        ..
    }
    | Modifier::ReplaceDamage {
        recipients: DamageRecipients::Players(who) | DamageRecipients::PlayersOrTheirPermanents(who),
        ..
    }
    | Modifier::ReplaceOrPreventDamageWithThen {
        recipients: DamageRecipients::Players(who) | DamageRecipients::PlayersOrTheirPermanents(who),
        ..
    }
    | Modifier::FirstSpellEachTurnCostAdjust { who, .. }
    | Modifier::MustAttackPlayer(who)) = *modifier
    else {
        return None;
    };
    if crate::eval::players_for_source(who, state, you, Some(res.source)).is_some() {
        return None;
    }
    Some(players_of(who, state, you, res))
}

fn resolve_additional_combat_phase(state: &mut GameState, followed_by_main_phase: bool) {
    use crate::turn::Phase;
    const MAX_EXTRA_COMBAT_PHASES_PER_TURN: u32 = 16;
    if state.turn.phase == Phase::Ending
        || state.per_turn.extra_phases_created.0 >= MAX_EXTRA_COMBAT_PHASES_PER_TURN
    {
        return;
    }
    if !state.per_turn.phase_stack_active.0 {
        state.per_turn.phase_stack_active.0 = true;
        match state.turn.phase {
            Phase::Beginning => {
                state.per_turn.extra_phases.0.push(Phase::SecondMain);
                state.per_turn.extra_phases.0.push(Phase::Combat);
                state.per_turn.extra_phases.0.push(Phase::FirstMain);
            }
            Phase::FirstMain => {
                state.per_turn.extra_phases.0.push(Phase::SecondMain);
                state.per_turn.extra_phases.0.push(Phase::Combat);
            }
            Phase::Combat => {
                state.per_turn.extra_phases.0.push(Phase::SecondMain);
            }
            Phase::SecondMain | Phase::Ending => {}
        }
    }
    state.per_turn.extra_phases_created.0 = state.per_turn.extra_phases_created.0.saturating_add(1);
    if followed_by_main_phase {
        state.per_turn.extra_phases.0.push(Phase::SecondMain);
    }
    state.per_turn.extra_phases.0.push(Phase::Combat);
}

#[allow(clippy::too_many_arguments)] // Direct unpack of Effect::RepeatProcess / RepeatProcessFor fields.
fn repeat_process(
    state: &mut GameState,
    res: &mut Resolution,
    op: Effect,
    decider: PlayerRel,
    effects: &'static [Effect],
    max_times: Option<Amount>,
    pre_condition: Option<baylee_cards_dsl::Condition>,
    post_condition: Option<baylee_cards_dsl::Condition>,
    optional: bool,
    optional_before_first: bool,
    per_pass_this_way: bool,
) -> Option<Pending> {
    let after_len = res.instructions_left();
    let resuming = res
        .subject
        .repeat_processes
        .last()
        .is_some_and(|frame| frame.tail_from_end == after_len);
    if !resuming {
        if effects.is_empty() {
            return None;
        }
        let limit = max_times.map_or(REPEAT_CAP, |amt| {
            amount2(&amt, state, res.controller, res).min(REPEAT_CAP)
        });
        if limit == 0 {
            return None;
        }
        res.subject
            .repeat_processes
            .push(super::subjects::RepeatProcessFrame {
                tail_from_end: after_len,
                completed: 0,
                limit,
                saved_this_way_from: res.this_way_from,
            });
    }
    let frame = *res
        .subject
        .repeat_processes
        .last()
        .expect("repeat process frame pushed");
    if frame.completed > 0 && post_condition.is_some_and(|c| !resolution_condition(state, res, c)) {
        finish_repeat_process(res);
        return None;
    }
    if frame.completed >= frame.limit
        || pre_condition.is_some_and(|c| !resolution_condition(state, res, c))
    {
        finish_repeat_process(res);
        return None;
    }
    if optional && (frame.completed > 0 || optional_before_first) {
        let Some(decider_id) = players_of(decider, state, res.controller, res)
            .first()
            .copied()
        else {
            finish_repeat_process(res);
            return None;
        };
        if state.has_left(decider_id) {
            finish_repeat_process(res);
            return None;
        }
        res.awaiting = Some(AwaitingOp::RepeatProcess {
            decider: decider_id,
            completed: frame.completed,
            max_times: max_times.map(|_| frame.limit),
        });
        return Some(Pending::YesNo {
            player: decider_id,
            prompt: YesNoPrompt::MayDo,
            source: super::resolving_ability(state, res),
        });
    }
    start_repeat_process_pass(state, res, effects, per_pass_this_way, op);
    None
}

pub(super) fn finish_repeat_process(res: &mut Resolution) {
    if let Some(frame) = res.subject.repeat_processes.pop() {
        res.this_way_from = frame.saved_this_way_from;
    }
}

pub(super) fn start_repeat_process_pass(
    state: &GameState,
    res: &mut Resolution,
    effects: &'static [Effect],
    per_pass_this_way: bool,
    op: Effect,
) {
    if let Some(frame) = res.subject.repeat_processes.last_mut() {
        frame.completed = frame.completed.saturating_add(1);
    }
    if per_pass_this_way {
        res.this_way_from = Some(state.journal.len());
    }
    let mut pass = program(state, effects);
    pass.push(op);
    let next = res.pc + 1;
    res.effects.splice(next..next, pass);
}
