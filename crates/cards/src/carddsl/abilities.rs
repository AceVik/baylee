fn encode_target_req(req: Option<&TargetReq>) -> [f32; 8] {
    let Some(req) = req else {
        return [0.0; 8];
    };
    let min_t = unit(f32::from(req.min), 4.0);
    let max_t = if req.max == u8::MAX || req.count_is_x || req.count_is_times_kicked {
        1.0
    } else {
        unit(f32::from(req.max), 4.0)
    };
    let up_to = f32::from(u8::from(req.min == 0 && req.max > 0));
    let mut creature = 0.0_f32;
    let mut player = 0.0_f32;
    let mut stack = 0.0_f32;
    let mut permanent = 0.0_f32;
    let mut graveyard = 0.0_f32;
    match req.spec {
        TargetSpec::AnyTarget => {
            creature = 1.0;
            player = 1.0;
            permanent = 1.0;
        }
        TargetSpec::AnyPlayer
        | TargetSpec::AnyOpponent
        | TargetSpec::OpponentWithMoreThanActivePlayer(_)
        | TargetSpec::OpponentWithMoreThanPlayer(..)
        | TargetSpec::Player(_)
        | TargetSpec::PlayerWhoAttackedThisTurn
        | TargetSpec::ActiveOpponent
        | TargetSpec::AnyTeammate
        | TargetSpec::PlayerWho(_) => {
            player = 1.0;
        }
        TargetSpec::OpponentOrObject(_) | TargetSpec::PlayerOrObject(_) => {
            player = 1.0;
            permanent = 1.0;
        }
        TargetSpec::Spell(_) | TargetSpec::AbilityOnStack(_) | TargetSpec::SpellOrAbility(_) => {
            stack = 1.0;
        }
        TargetSpec::StackOrBattlefield(_) => {
            stack = 1.0;
            permanent = 1.0;
        }
        TargetSpec::ObjectOrCardInAnyGraveyard(filter) => {
            permanent = 1.0;
            graveyard = 1.0;
            if filter_mentions_creature(filter) {
                creature = 1.0;
            }
        }
        TargetSpec::CardInGraveyard(_, _)
        | TargetSpec::CardInFirstTargetsGraveyard(_)
        | TargetSpec::CardInPlayersGraveyard(_, _)
        | TargetSpec::CardInGraveyardBelowEvent(_, _)
        | TargetSpec::CardInGraveyardBelowValue(_, _, _) => {
            graveyard = 1.0;
        }
        TargetSpec::Object(filter)
        | TargetSpec::ObjectOfEachOpponent(filter)
        | TargetSpec::ObjectOfFirstTargetsPlayer(filter)
        | TargetSpec::ObjectControlledBy(filter, _)
        | TargetSpec::ObjectOfEventPlayer(filter) => {
            permanent = 1.0;
            if filter_mentions_creature(filter) {
                creature = 1.0;
            }
        }
        TargetSpec::ThisObject | TargetSpec::EventObject | TargetSpec::PermanentOrSuspended(_) => {
            permanent = 1.0;
        }
    }
    [
        min_t, max_t, up_to, creature, player, stack, permanent, graveyard,
    ]
}

fn filter_mentions_creature(filter: &Filter) -> bool {
    filter_mentions_type(filter, TypeSet::CREATURE)
}

fn filter_mentions_type(filter: &Filter, t: TypeSet) -> bool {
    match filter {
        Filter::HasType(ts) => ts.intersects(t),
        Filter::And(list) | Filter::Or(list) => list.iter().any(|f| filter_mentions_type(f, t)),
        Filter::Not(inner) => filter_mentions_type(inner, t),
        _ => false,
    }
}

/// Encodes one [`AbilityDef`] into `ABILITY_DSL_WIDTH` (`64`) floats:
/// - `[0..8]`: ability kind one-hot (`Activated`, `ManaAbility`, `Triggered`,
///   `Static`, `Spell`, `Replacement`, `KeywordParam`, `ChapterOrLevel`)
/// - `[8..22]`: activation & cost features (`sorcery_only`, `once_per_turn`,
///   `from_hand_or_gy`, `tap_self`, `untap_self`, `sac_self`, `sac_other`,
///   `pay_life`, `discard`, `exile_cost`, `remove_counter`, `loyalty_plus`,
///   `loyalty_minus`, `mana_cost_mv`)
/// - `[22..32]`: trigger features (`etb`, `dies`, `ltb`, `attacks`, `blocks`,
///   `combat_damage`, `spell_cast`, `step_upkeep_end`, `landfall_or_life`,
///   `counter_or_sac`)
/// - `[32..40]`: target requirement features (`encode_target_req`)
/// - `[40..64]`: 24 semantic effect channels (`EffectChannels::to_array`)
#[must_use]
#[allow(
    clippy::too_many_lines,
    reason = "Explicit typed ability-to-channel schema"
)]
pub fn encode_ability_def(ab: &AbilityDef) -> [f32; ABILITY_DSL_WIDTH] {
    let mut out = [0.0_f32; ABILITY_DSL_WIDTH];
    let mut ch = EffectChannels::default();
    let mut targ: Option<&TargetReq> = None;

    match ab {
        AbilityDef::Activated {
            cost,
            effects,
            targets,
            timing,
            limit,
            zone,
            ..
        }
        | AbilityDef::ActivatedConditional {
            cost,
            effects,
            targets,
            timing,
            limit,
            zone,
            ..
        } => {
            let is_mana = ab.is_mana_ability()
                || crate::dsl::simple_mana(cost, effects).is_some()
                || crate::dsl::mana_offer(cost, effects).is_some();
            let is_class_level = matches!(*effects, [Effect::SetClassLevel(_)]);
            out[0] = f32::from(u8::from(!is_mana && !is_class_level));
            out[1] = f32::from(u8::from(is_mana));
            out[7] = f32::from(u8::from(is_class_level));
            out[8] = f32::from(u8::from(matches!(timing, ActivationTiming::SorcerySpeed)));
            out[9] = f32::from(u8::from(!matches!(limit, ActivationLimit::Unlimited)));
            out[10] = f32::from(u8::from(!matches!(zone, ActivationZone::Battlefield)));
            encode_cost_into(cost, &mut out[11..22]);
            targ = targets.as_ref();
            walk_effects(effects, &mut ch);
        }
        AbilityDef::ModalActivated {
            cost,
            modes,
            timing,
            limit,
            zone,
            ..
        } => {
            let is_mana = ab.is_mana_ability();
            out[0] = f32::from(u8::from(!is_mana));
            out[1] = f32::from(u8::from(is_mana));
            out[8] = f32::from(u8::from(matches!(timing, ActivationTiming::SorcerySpeed)));
            out[9] = f32::from(u8::from(!matches!(limit, ActivationLimit::Unlimited)));
            out[10] = f32::from(u8::from(!matches!(zone, ActivationZone::Battlefield)));
            encode_cost_into(cost, &mut out[11..22]);
            for mode in *modes {
                if targ.is_none() {
                    targ = mode.targets.as_ref();
                }
                walk_effects(mode.effects, &mut ch);
            }
        }
        AbilityDef::Loyalty {
            cost: delta,
            effects,
            targets,
            ..
        } => {
            out[0] = 1.0;
            out[8] = 1.0; // sorcery speed
            out[9] = 1.0; // once per turn
            if *delta >= 0 {
                out[19] = unit(f32::from(*delta) + 1.0, 5.0);
            } else {
                // Not `-*delta`: "−X" is the least number there is.
                out[20] = unit(f32::from(*delta).abs(), 10.0);
            }
            targ = targets.as_ref();
            walk_effects(effects, &mut ch);
        }
        AbilityDef::Triggered {
            trigger,
            effects,
            targets,
            ..
        } => {
            if matches!(trigger, Trigger::Chapter(_)) {
                out[7] = 1.0;
            } else {
                out[2] = 1.0;
            }
            encode_trigger_into(trigger, &mut out[22..32]);
            targ = targets.as_ref();
            walk_effects(effects, &mut ch);
        }
        AbilityDef::ModalTriggered { trigger, modes, .. } => {
            if matches!(trigger, Trigger::Chapter(_)) {
                out[7] = 1.0;
            } else {
                out[2] = 1.0;
            }
            encode_trigger_into(trigger, &mut out[22..32]);
            for mode in *modes {
                if targ.is_none() {
                    targ = mode.targets.as_ref();
                }
                walk_effects(mode.effects, &mut ch);
            }
        }
        AbilityDef::Static(sa) => {
            out[3] = 1.0;
            encode_static_into(sa, &mut ch);
        }
        AbilityDef::Spell {
            effects, targets, ..
        } => {
            out[4] = 1.0;
            targ = targets.as_ref();
            walk_effects(effects, &mut ch);
        }
        AbilityDef::ModalSpell { modes, .. } | AbilityDef::Modal { modes, .. } => {
            out[4] = 1.0;
            for mode in *modes {
                if targ.is_none() {
                    targ = mode.targets.as_ref();
                }
                walk_effects(mode.effects, &mut ch);
            }
        }
        AbilityDef::Replacement(rule) => {
            out[5] = 1.0;
            encode_replacement_into(rule, &mut ch);
        }
        AbilityDef::Echo { cost } | AbilityDef::Suspend { cost, .. } => {
            out[6] = 1.0;
            out[21] = unit(cost.cmc() as f32, 8.0);
        }
        AbilityDef::Unearth { cost } => {
            out[0] = 1.0;
            out[8] = 1.0;
            out[10] = 1.0;
            encode_cost_into(cost, &mut out[11..22]);
            ch.reanimate += 1.0;
        }
        AbilityDef::Encore { cost } => {
            out[0] = 1.0;
            out[8] = 1.0;
            out[10] = 1.0;
            out[17] = 1.0;
            encode_cost_into(cost, &mut out[11..22]);
            ch.tokens_create += 1.0;
            ch.blink_copy_control += 1.0;
        }
        AbilityDef::Ward { mana } | AbilityDef::WardWaterbend { mana } => {
            out[6] = 1.0;
            out[21] = unit(f32::from(*mana), 6.0);
        }
        AbilityDef::Toxic { poison } => {
            out[6] = 1.0;
            ch.counters_add += f32::from(*poison);
        }
        AbilityDef::CopyOnEnter { .. }
        | AbilityDef::CopyOnEnterUntilEot { .. }
        | AbilityDef::Champion { .. } => {
            out[6] = 1.0;
            ch.blink_copy_control += 1.0;
        }
        AbilityDef::SagaChapter {
            effects, targets, ..
        } => {
            out[7] = 1.0;
            targ = targets.as_ref();
            walk_effects(effects, &mut ch);
        }
        AbilityDef::PerExtraTargetCost(cost) => {
            out[6] = 1.0;
            out[22] = unit(cost.cmc() as f32, 8.0);
        }
        AbilityDef::Splice { cost, .. } => {
            out[6] = 1.0;
            encode_cost_into(cost, &mut out[11..22]);
        }
        AbilityDef::Awaken { count, cost } => {
            out[6] = 1.0;
            encode_cost_into(cost, &mut out[11..22]);
            ch.counters_add += f32::from(*count);
        }
        AbilityDef::Prepared { .. } | AbilityDef::StartYourEngines | AbilityDef::Unimplemented => {
            out[6] = 1.0;
        }
    }

    let targ_vec = encode_target_req(targ);
    out[32..40].copy_from_slice(&targ_vec);
    let eff_vec = ch.to_array();
    for (dst, src) in out[40..64].iter_mut().zip(eff_vec) {
        *dst = (*dst + src).clamp(-1.0, 1.0);
    }
    out
}

fn encode_cost_into(cost: &Cost, dst: &mut [f32]) {
    // dst has length 11: [tap, untap, sac_self, sac_other, pay_life, discard, exile, remove_counter, loyalty_plus, loyalty_minus, mana_mv]
    if cost.mana.cmc() > 0 {
        dst[10] = (dst[10] + unit(cost.mana.cmc() as f32, 8.0)).clamp(0.0, 1.0);
    }
    for part in cost.parts {
        match part {
            CostPart::TapSelf
            | CostPart::ExertSelf
            | CostPart::TapOther(_)
            | CostPart::TapX(_)
            | CostPart::TapN { .. }
            | CostPart::Crew(_)
            | CostPart::Saddle(_)
            | CostPart::Teamwork(_) => dst[0] = 1.0,
            CostPart::UntapSelf | CostPart::UntapOther(_) => dst[1] = 1.0,
            CostPart::SacrificeSelf | CostPart::SacrificeGrantor | CostPart::ReturnSelfToHand => {
                dst[2] = 1.0;
            }
            CostPart::Sacrifice(_)
            | CostPart::SacrificeX(_)
            | CostPart::SacrificeAll(_)
            | CostPart::ReturnToHand(_)
            | CostPart::ReturnUnblockedAttacker => dst[3] = 1.0,
            CostPart::PayLife(n) | CostPart::DealDamageToYou(n) => {
                dst[4] = unit(f32::from(*n), 10.0).max(0.2);
            }
            CostPart::PayLifeX | CostPart::PayCommanderColors => dst[4] = 0.5,
            CostPart::Discard(_)
            | CostPart::DiscardX(_)
            | CostPart::DiscardHand
            | CostPart::DiscardSelf
            | CostPart::DiscardRandom
            | CostPart::DiscardLastDrawnThisTurn => dst[5] = 1.0,
            CostPart::ExileSelf
            | CostPart::PutSelfOnLibraryBottom
            | CostPart::ExileFromGraveyard(_)
            | CostPart::MoveCard(_)
            | CostPart::ExileFromGraveyardX(_)
            | CostPart::ExileFromHand(_)
            | CostPart::ExilePermanent(_)
            | CostPart::ExileFromSingleGraveyard { .. }
            | CostPart::CraftMaterials { .. }
            | CostPart::ExileTopOfLibrary(_)
            | CostPart::CollectEvidence(_)
            | CostPart::ExileForSymbols { .. }
            | CostPart::BeholdAndExile(_) => dst[6] = 1.0,
            CostPart::Behold(_)
            | CostPart::RevealFromHand(_)
            | CostPart::RevealFromHandX(_)
            | CostPart::RevealSelfFromHand
            | CostPart::RevealChosenPlayer => {}
            CostPart::Forage => {
                dst[3] = 1.0;
                dst[6] = 1.0;
            }
            CostPart::RemoveCounterSelf { .. }
            | CostPart::RemoveCounterSelfX { .. }
            | CostPart::RemoveAnyCounter { .. }
            | CostPart::RemoveAnyCounterX { .. }
            | CostPart::PutCounterSelf { .. }
            | CostPart::PutCounterOnOther { .. }
            | CostPart::PayEnergy(_)
            | CostPart::PayEnergyX => dst[7] = 1.0,
            CostPart::Do(deed) => match deed {
                CostDeed::Mill(_) => dst[6] = 1.0,
                CostDeed::UnattachSelf | CostDeed::UnattachGrantor => dst[2] = 0.5,
                CostDeed::OthersGainLife(n) => {
                    dst[4] = dst[4].max(unit(f32::from(*n), 20.0));
                }
                CostDeed::PayLife(_) => dst[4] = dst[4].max(0.5),
            },
            CostPart::Waterbend(n) => {
                dst[0] = (dst[0] + unit(f32::from(*n), 6.0)).clamp(0.0, 1.0);
                dst[1] = 1.0;
            }
            CostPart::WaterbendX => {
                dst[0] = 1.0;
                dst[1] = 1.0;
            }
            CostPart::PayAttachedManaCost => dst[10] = (dst[10] + 0.5).clamp(0.0, 1.0),
            CostPart::Either(a, b) => {
                encode_cost_into(a, dst);
                encode_cost_into(b, dst);
            }
        }
    }
}

#[allow(clippy::too_many_lines)] // flat Trigger -> channel-slot table
fn encode_trigger_into(trigger: &Trigger, dst: &mut [f32]) {
    // dst has length 10: [etb, dies, ltb, attacks, blocks, combat_damage, spell_cast, step_upkeep_end, landfall_or_life, counter_or_sac]
    match trigger {
        Trigger::AnyOf(_) | Trigger::OnlyOnce(_) => {
            for event in trigger.events() {
                encode_trigger_into(event, dst);
            }
        }
        Trigger::EntersBattlefield(_)
        | Trigger::EntersBattlefieldFromGraveyardOrCast(_)
        | Trigger::EnteredThisFrom(_)
        | Trigger::EntersBattlefieldEvoked => {
            dst[0] = 1.0;
        }
        Trigger::PhasesIn(_) => dst[0] = 0.5,
        Trigger::Dies(_) | Trigger::DiesNotSacrificed(_) | Trigger::DiesAfterDamageByThis(_) => {
            dst[1] = 1.0;
        }
        Trigger::LeavesBattlefield(_)
        | Trigger::PhasesOut(_)
        | Trigger::PhasesOutOrLeavesBattlefield(_)
        | Trigger::ExiledFromBattlefield(_)
        | Trigger::DiesOrExiled(_)
        | Trigger::LeavesBattlefieldTo { .. }
        | Trigger::LinkedCreatureLeaves => dst[2] = 1.0,
        Trigger::Attacks(_)
        | Trigger::OneOrMoreAttack(_)
        | Trigger::AttackersDeclaredAtTarget { .. }
        | Trigger::AttackWithAtLeast(_)
        | Trigger::AttackWithAtLeastMatching { .. }
        | Trigger::AttackWithExactly(_)
        | Trigger::FirstAttackWithTotalPower(_)
        | Trigger::AttackersNumber { .. }
        | Trigger::AtOnce { .. }
        | Trigger::AttacksAndIsntBlocked(_)
        | Trigger::AttacksAlone(_)
        | Trigger::Exerted(_)
        | Trigger::Enlisted(_) => dst[3] = 1.0,
        Trigger::Blocks(_)
        | Trigger::BlocksCreature(_)
        | Trigger::BecomesBlocked
        | Trigger::BecomesBlockedBy(_)
        | Trigger::BlocksOrBecomesBlockedBy(_)
        | Trigger::BlocksOrBecomesBlockedByOneOrMore(_)
        | Trigger::AttachedBlocksOrBecomesBlockedBy(_)
        | Trigger::AttachedBlocksOrBecomesBlockedByOneOrMore(_)
        | Trigger::Rampage => dst[4] = 1.0,
        Trigger::DealsCombatDamage(_)
        | Trigger::DealsCombatDamageToPlayer(_)
        | Trigger::DealsCombatDamageToPlayerWithout { .. }
        | Trigger::DealsCombatDamageToYou(_)
        | Trigger::OneOrMoreDealCombatDamageToPlayer(_)
        | Trigger::GroupDealsCombatDamageToPlayer(_)
        | Trigger::DealsCombatDamageToOpponent(_)
        | Trigger::DealsCombatDamageToPlayerOrPlaneswalker(_)
        | Trigger::DealsCombatDamageToPlayerOrBattle(_)
        | Trigger::DealsCombatDamageToCreature(_) => dst[5] = 1.0,
        Trigger::DealsDamage(_)
        | Trigger::DealsDamageOfExactly { .. }
        | Trigger::DealsExactDamageToPlayer { .. }
        | Trigger::DealsDamageToOpponent(_)
        | Trigger::DealsDamageToPlayer { .. }
        | Trigger::DealsNoncombatDamageToPlayer { .. }
        | Trigger::PlayerDealtNoncombatDamage(_)
        | Trigger::DealtDamage(_)
        | Trigger::DealtDamageFirstTimeEachTurn(_)
        | Trigger::DealtCombatDamage(_)
        | Trigger::PlayerDealtDamage(_)
        | Trigger::DamageAtOnce { .. } => dst[5] = 0.7,
        Trigger::SpellCast(_)
        | Trigger::SpellCastUsingSourceMana(_)
        | Trigger::SpellCastWithHelp(_)
        | Trigger::SpellCastOrCopied(_)
        | Trigger::SpellCopied(_)
        | Trigger::CastThisWithMana(_)
        | Trigger::NthSpellCast { .. }
        | Trigger::InstantCastAfterFirst { .. }
        | Trigger::FirstNoncreatureSpellCast(_)
        | Trigger::SpellCastTargeting { .. }
        | Trigger::SpellCastAt { .. }
        | Trigger::SpellOrAbility { .. }
        | Trigger::SpellWarped { .. }
        | Trigger::CommittedCrime { .. }
        | Trigger::Expended { .. } => {
            dst[6] = 1.0;
        }
        Trigger::StepBegin { .. } | Trigger::StepBeginChosenOpponent { .. } => dst[7] = 1.0,
        Trigger::PlaysLand(_)
        | Trigger::PlaysAnotherLand
        | Trigger::GainsLife(_)
        | Trigger::LosesLife(_)
        | Trigger::LosesExactLifeTo { .. }
        | Trigger::LifeFirstTimeEachTurn { .. }
        | Trigger::Draws(_)
        | Trigger::DrawsExceptFirst(_)
        | Trigger::NthCardDrawnInTurn { .. }
        | Trigger::DrawRevealed(_)
        | Trigger::CoinFlipped { .. }
        | Trigger::DieRolled { .. }
        | Trigger::DiceRolledOnce { .. }
        | Trigger::DieRolledInRange { .. }
        | Trigger::DieRolledHighestNatural { .. }
        | Trigger::Clashed { .. } => dst[8] = 1.0,
        Trigger::CountersPlaced { .. }
        | Trigger::CountersReach { .. }
        | Trigger::ClassLevelGained(_)
        | Trigger::LastCounterRemoved { .. }
        | Trigger::Chapter(_)
        | Trigger::Discarded { .. }
        | Trigger::OneOrMoreCardsDiscarded { .. }
        | Trigger::DiscardedThisByOpponent
        | Trigger::DiscardedThis
        | Trigger::Sacrificed { .. }
        | Trigger::Exploited { .. }
        | Trigger::ChangesZoneAll { .. }
        | Trigger::LeavesGraveyard(_)
        | Trigger::PutIntoGraveyard { .. }
        | Trigger::PlayerAttacked(_)
        | Trigger::Plotted { .. }
        | Trigger::GaveGift(_)
        | Trigger::Scried { .. }
        | Trigger::Surveilled { .. }
        | Trigger::RoomFullyUnlocked { .. }
        | Trigger::BecomesMonstrous
        | Trigger::RingTemptsYou { .. }
        | Trigger::RingBearerChosen(_)
        | Trigger::GetsPlayerCounters { .. }
        | Trigger::Firebends(_)
        | Trigger::DayNightChanges
        | Trigger::CycledThis
        | Trigger::Performs { .. }
        | Trigger::CountersPut { .. }
        | Trigger::EachCounterPut { .. }
        | Trigger::ShufflesLibrary(_)
        | Trigger::LoyaltyAbilityActivatedFor { .. }
        | Trigger::WhenYouDo
        | Trigger::Cycled { .. } => dst[9] = 1.0,
        _ => dst[8] = 0.5,
    }
}

#[allow(clippy::too_many_lines)] // Modifier-to-channel dispatch table.
fn encode_static_into(sa: &StaticAbility, ch: &mut EffectChannels) {
    match &sa.modifier {
        Modifier::ModifyPT(p, t) => {
            ch.pump_pt += f32::from(*p + *t) * 0.5;
        }
        Modifier::ModifyPTPerCount { .. }
        | Modifier::ModifyPTByCount(_)
        | Modifier::ReducePTByCount { .. }
        | Modifier::ModifyPTByAmount { .. }
        | Modifier::ModifyPTHalfCount(_)
        | Modifier::ModifyPTPerGraveyardCard { .. }
        | Modifier::SetPT(..)
        | Modifier::SetPower(_)
        | Modifier::SetToughness(_)
        | Modifier::SetPTToCount(_)
        | Modifier::SetPTSeparateToCount { .. }
        | Modifier::SetPowerToCount(_)
        | Modifier::SetToughnessToCount(_)
        | Modifier::CharacteristicPT { .. }
        | Modifier::CharacteristicPTSeparate { .. } => {
            ch.pump_pt += 2.0;
        }
        Modifier::AddKeyword(_) | Modifier::AddKeywordIfCountersAtLeast { .. } => {
            ch.pump_pt += 1.0;
        }
        Modifier::GrantActivated { mana_ability, .. } => {
            if *mana_ability {
                ch.mana_add += 1.0;
            }
        }
        Modifier::GrantActivatedDefinition(ab) => {
            let sub = encode_ability_def(ab);
            if sub[1] > 0.0 {
                ch.mana_add += 1.0;
            }
        }
        Modifier::GrantTriggered { effects, .. }
        | Modifier::GrantTriggeredUpToOne { effects, .. } => {
            walk_effects(effects, ch);
        }
        Modifier::GrantTriggeredDefinition(ab) => match ab {
            AbilityDef::Triggered { effects, .. } => walk_effects(effects, ch),
            AbilityDef::ModalTriggered { modes, .. } => {
                for m in *modes {
                    walk_effects(m.effects, ch);
                }
            }
            _ => {}
        },
        Modifier::SpellsCostLess(amount)
        | Modifier::AbilitiesCostLess { amount, .. }
        | Modifier::CyclingCostsLess(amount) => {
            ch.mana_add += (*amount as f32).max(1.0) * 0.5;
        }
        Modifier::SpellsCostLessMana { cost, .. } => {
            ch.mana_add += (cost.cmc() as f32).max(1.0) * 0.5;
        }
        Modifier::SpellsCostLessByAmount(_)
        | Modifier::SpellsCostLessManaByAmount { .. }
        | Modifier::EquipCostsLessIfTargets { .. }
        | Modifier::ForetellActionCostsLess { .. }
        | Modifier::MayForetellAnyTurn { .. }
        | Modifier::UnlockCostsLess { .. }
        | Modifier::AdjustLoyaltyCost { .. }
        | Modifier::ActivatedAbilitiesCostLess { .. }
        | Modifier::FirstSpellEachTurnCostAdjust {
            increase: false, ..
        }
        | Modifier::GainActivatedAbilitiesOf { .. } => {
            ch.mana_add += 0.5;
        }
        Modifier::SpellsCostMore(_)
        | Modifier::SpellsCostMoreMana(_)
        | Modifier::FirstSpellEachTurnCostAdjust { increase: true, .. }
        | Modifier::SpellsCostSacrificePerManaSymbol { .. }
        | Modifier::AbilitiesCostMore(_)
        | Modifier::NonManaAbilitiesCostMore { .. }
        | Modifier::LoyaltyAbilitiesCostMore { .. }
        | Modifier::RaiseCostIfTargets { .. }
        | Modifier::AbilitiesCostSacrificePerManaSymbol { .. }
        | Modifier::OpponentsCantCast(_)
        | Modifier::PlayersCantCast { .. }
        | Modifier::SpellCastLimitPerTurn { .. }
        | Modifier::MatchingSpellCastLimitPerTurn { .. }
        | Modifier::PlayersCantPlay(_)
        | Modifier::OpponentsCantActivate
        | Modifier::CantActivate
        | Modifier::ChosenNameCantActivate
        | Modifier::CantActivateArtifacts
        | Modifier::PlayersCantGainLife(_)
        | Modifier::CantBeSacrificed { .. } => {
            ch.counter_spell += 0.5;
        }
        Modifier::Goaded
        | Modifier::MustAttackPlayer(_)
        | Modifier::MustAttackDefender(_)
        | Modifier::MustAttackSeats(_)
        | Modifier::AssignCombatDamageUsingToughness
        | Modifier::AssignCombatDamageUsingToughnessIfToughnessGreater
        | Modifier::MayAssignCombatDamageAsThoughUnblocked
        | Modifier::Sneak(_) => {
            ch.tap_untap += 1.0;
        }
        Modifier::MultiplyDamageFrom { .. } | Modifier::AddDamageFrom { .. } => {
            ch.damage_any += 1.5;
        }
        Modifier::ModifyLifeGain { op, .. } => match op {
            baylee_cards_dsl::LifeGainOp::Multiply(factor) => {
                ch.life_gain += (*factor as f32).min(3.0);
            }
            baylee_cards_dsl::LifeGainOp::Add(extra) => {
                ch.life_gain += (*extra as f32).min(3.0);
            }
            baylee_cards_dsl::LifeGainOp::Lose => {
                ch.damage_any += 1.0;
            }
        },
        Modifier::PreventDamageRemovingCounters { then, .. } => {
            ch.pump_pt += 0.5;
            if let Some(rider) = then {
                walk_effects(rider.instruction(), ch);
            }
        }
        Modifier::PreventDamageToAffectedIfAtMost(_) => {
            ch.pump_pt += 0.5;
        }
        Modifier::DamageCantBePrevented => {
            ch.damage_any += 1.0;
        }
        Modifier::MayCastWithAltCost { .. } => {
            ch.mana_add += 1.0;
        }
        Modifier::GrantsFlashbackCost(_)
        | Modifier::GrantsJumpStart
        | Modifier::GrantsUnearth(_)
        | Modifier::GrantsScavengeManaCost
        | Modifier::GrantsDredge(_)
        | Modifier::MayCastFromGraveyardUsingAlt(_) => {
            ch.reanimate += 0.5;
        }
        Modifier::GrantsEncoreManaCost | Modifier::GrantsEmbalmManaCost => {
            ch.reanimate += 0.5;
            ch.tokens_create += 1.0;
        }
        Modifier::AdjustSpellCostByCast { delta_per_unit, .. } => {
            if *delta_per_unit < 0 {
                ch.mana_add += f32::from(delta_per_unit.unsigned_abs()).max(1.0) * 0.5;
            } else if *delta_per_unit > 0 {
                ch.counter_spell += 0.5;
            }
        }
        _ => {}
    }
}

fn encode_replacement_into(rule: &ReplacementRule, ch: &mut EffectChannels) {
    match rule {
        ReplacementRule::DoubleCounterPlacement { .. } => {
            ch.counters_add += 2.0;
        }
        ReplacementRule::EnterWithCountersFromSource { .. } => {
            ch.counters_add += 1.5;
        }
        ReplacementRule::ShuffleIntoLibraryInsteadOfGraveyard { .. } => {
            ch.reanimate += 0.5;
        }
        ReplacementRule::DoubleTokenCreation { .. }
        | ReplacementRule::MayCreateTokensInstead { .. }
        | ReplacementRule::MultiplyTypedTokens { .. }
        | ReplacementRule::OpponentsExtraDrawsCreateToken(_) => {
            ch.tokens_create += 2.0;
        }
        ReplacementRule::TriggerMultiplier { .. }
        | ReplacementRule::TriggerMultiplierMatching { .. } => {
            ch.draw += 1.0;
            ch.tokens_create += 1.0;
        }
        ReplacementRule::ExileSelfInsteadOfGraveyard
        | ReplacementRule::ExileOpponentsGraveyard { .. }
        | ReplacementRule::ExileInsteadOfGraveyard { .. } => {
            ch.exile_all_or_gy += 1.5;
        }
        ReplacementRule::OpeningHandOnBattlefield
        | ReplacementRule::EnterTappedIf { .. }
        | ReplacementRule::EnterUntappedIf { .. }
        | ReplacementRule::EnterTappedAttacking { .. } => {
            ch.pump_pt += 0.5;
        }
        ReplacementRule::OpeningHandRevealAtFirstUpkeep(effects) => {
            walk_effects(effects, ch);
        }
        _ => {}
    }
}
