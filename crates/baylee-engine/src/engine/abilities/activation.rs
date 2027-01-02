//! Announcing, choosing and paying for ordinary activated abilities.
#[allow(clippy::wildcard_imports)] // shared ability vocabulary
use super::*;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Capture a granted ability's effects independently of its grantor. Cost
    /// choices, payment and paid-source identities use the ordinary activation path.
    pub(super) fn push_granted_ability(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        targets: SmallVec<[ObjectId; 2]>,
        granted: &crate::effects::GrantedAbility,
        grantor: Option<baylee_core::ids::DamageSourceRef>,
    ) -> ObjectId {
        let captured = self
            .activating_abilities
            .take()
            .filter(|(id, _)| *id == source);
        let object = self.state.object(source);
        let acquisition = granted.acquisition.unwrap_or_else(|| {
            captured.as_ref().map_or_else(
                || object.map_or(0, GameObject::rules_acquisition),
                |(_, list)| list.acquisition,
            )
        });
        let version = object.map(|object| object.version);
        let name = object.map_or(NameRef::new(0), |o| o.base.name);
        let card = object.and_then(|o| o.card).map(|c| c.index);
        let base = self.state.bare_base(name);
        let id = self.state.arena.insert_with(|id| {
            GameObject::new_ability_on_stack(
                id,
                player,
                AbilityLoc {
                    card,
                    index: granted.id,
                    source,
                },
                targets,
                base,
            )
        });
        if let Some(identity) = self.state.source_identity(id) {
            self.state.text_changes.set(identity, granted.text);
        }
        if let Some(object) = self.state.object_mut(id) {
            object.riders.push(crate::object::Rider::GrantedActivated);
            if matches!(granted.definition, AbilityDef::Encore { .. }) {
                object.riders.push(crate::object::Rider::EncoreAbility);
            }
            if matches!(granted.definition, AbilityDef::Unearth { .. }) {
                object.riders.push(crate::object::Rider::UnearthAbility);
            }
            if let Some(grantor) = grantor {
                object
                    .riders
                    .push(crate::object::Rider::GrantedSource(grantor));
            }
            if acquisition != 0 {
                object
                    .riders
                    .push(crate::object::Rider::RulesAcquisition(acquisition));
            }
            if let Some(version) = version {
                object
                    .riders
                    .push(crate::object::Rider::AbilitySourceVersion(version));
            }
            object.set_target_req(match granted.definition {
                AbilityDef::Activated { targets, .. }
                | AbilityDef::ActivatedConditional { targets, .. }
                | AbilityDef::Loyalty { targets, .. } => targets,
                _ => None,
            });
        }
        self.synthetic_fx.insert(id, granted.effects);
        self.state
            .zones
            .insert(id, ZoneLocation::Stack, ZonePosition::Top, false);
        self.state.capture_linked_references(id, granted.effects);
        self.state.journal.record(GameEvent::AbilityTriggered {
            object: id,
            source,
            ability_index: granted.id,
            controller: player,
        });
        id
    }

    pub(crate) fn start_activation(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        ability_index: u32,
        targets: SmallVec<[ObjectId; 2]>,
    ) -> Result<(), EngineError> {
        self.start_activation_with_price(player, source, ability_index, targets, None)
    }

    /// The first commander this activation's cost would put into its owner's
    /// hand or library whose owner has not said yet whether it goes to the
    /// command zone instead (CR 903.9b, from rules revision 1:
    /// `GameState::commander_to_ask_home`), with that owner and whether it is
    /// the library.
    pub(super) fn cost_commander_to_ask(
        &self,
        source: ObjectId,
        parts: &[CostPart],
    ) -> Option<(PlayerId, ObjectId, bool)> {
        use baylee_cards_dsl::{CostTo, MoveCost};
        let mut returned: SmallVec<[(ObjectId, bool); 2]> = parts
            .iter()
            .filter_map(|part| match part {
                CostPart::ReturnSelfToHand => Some((source, false)),
                CostPart::PutSelfOnLibraryBottom => Some((source, true)),
                _ => None,
            })
            .take(1)
            .collect();
        for (part, answer) in
            cost_wizard::asking_parts(parts).zip(self.activation_cost_choices.iter())
        {
            let to_library = match part {
                CostPart::ReturnToHand(_) | CostPart::ReturnUnblockedAttacker => false,
                CostPart::MoveCard(MoveCost {
                    to: CostTo::LibraryTop | CostTo::LibraryBottom,
                    ..
                }) => true,
                _ => continue,
            };
            returned.extend(answer.iter().map(|id| (*id, to_library)));
        }
        let (owner, card) = self
            .state
            .commander_to_ask_home(returned.iter().map(|(id, _)| *id))?;
        let to_library = returned
            .iter()
            .find(|(id, _)| self.state.merged_components(*id).contains(&card))
            .is_some_and(|(_, to_library)| *to_library);
        Some((owner, card, to_library))
    }

    #[allow(clippy::too_many_lines)] // activation is a staged checklist; extraction would obscure it
    pub(crate) fn start_activation_with_price(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        ability_index: u32,
        targets: SmallVec<[ObjectId; 2]>,
        locked_price: Option<(ActivationPrice, baylee_core::mana::ManaCost, u32)>,
    ) -> Result<(), EngineError> {
        // The player half of a choice this activation has already answered,
        // put here by `apply`. Read out before anything at all can return,
        // so that an activation refused further down cannot leave it
        // standing for the next one to inherit.
        let chosen_players = std::mem::take(&mut self.activation_target_players);
        // Turning a permanent face up and unlocking a door are special
        // actions (CR 116.2b, 116.2m), and a prepared cast is a cast: none
        // of the three is an activation, so none names an activator below.
        // Named before them, the activator outlived each (nothing here lets
        // go of it), and the snapshot hash and the fork read it as an
        // activation in progress.
        //
        // Prepared cast (`choice::PREPARED_CAST`): pay the linked
        // spell's cost, put a copy on the stack, unprepare the source.
        #[cfg(test)] // the engine as it was, for `activation_choice_tests`
        if super::KEEP_STALE_TARGET_CHOICE.with(std::cell::Cell::get) {
            self.activation_target_choice.controller = Some(player);
        }
        if ability_index == crate::choice::TURN_FACE_UP {
            let (mana, parts, _) = self
                .turn_face_up_spec(source)
                .ok_or(EngineError::IllegalAction("no disguise cost"))?;
            if parts.is_empty() && !mana.has_variable() {
                return self.turn_face_up(player, source);
            }
        }
        if let Some(half) = crate::choice::door_to_unlock(ability_index) {
            return self.unlock_door(player, source, half);
        }
        if ability_index == crate::choice::PLOT_CARD {
            return self.plot_card(player, source);
        }
        if ability_index == crate::choice::PREPARED_CAST {
            return self.start_prepared_cast(player, source);
        }
        // Who is activating, for a target question someone else may answer
        // (`activation_target_chooser`) and for its answer; let go of where
        // the ability reaches the stack or the activation is reversed.
        self.activation_target_choice.controller = Some(player);
        // Karn's lock, ahead of every route below it. It used to sit inside
        // the printed-ability branch, which the granted and loyalty branches
        // return before reaching — so a locked artifact's *granted* ability
        // passed under it. Structural rather than observed: the offer guard
        // above refuses first, and no test gets this far.
        if ability_index != crate::choice::TURN_FACE_UP
            && self.state.activations_locked(player, source)
        {
            return Err(EngineError::IllegalAction(
                "this player can't activate abilities of this permanent",
            ));
        }
        // A granted ability follows the same announcements, cost choices and
        // payment as a printed one (CR 602.2b). Its effects are captured below
        // before paying can remove either the recipient or the grantor.
        let granted = if crate::choice::granted_slot(ability_index).is_some() {
            let granted = self
                .granted_definition(source, ability_index)
                .ok_or(EngineError::IllegalAction("no granted ability"))?;
            self.activating_grant = Some((source, ability_index, granted));
            Some(granted)
        } else {
            None
        };
        let granted_definition = granted.map(|grant| grant.definition);
        // Loyalty abilities route to their own activation path first.
        if let Some(cost) = self.loyalty_cost(source, ability_index) {
            let res = self.start_loyalty_activation(player, source, ability_index, targets, cost);
            if res.is_err() {
                self.activating_grant = None;
            }
            return res;
        }
        if self.announce_activation_mode(player, source, ability_index)? {
            return Ok(());
        }
        let (cost, effects, (first, second, third), mana_ability, zone, limit, cost_reduction) = {
            let _obj = self
                .state
                .object(source)
                .ok_or(EngineError::IllegalAction("no such permanent"))?;
            // Deliberately no `obj.card` here. The list this ability was
            // offered from is the object's *own* (`GameObject::abilities`),
            // which answers for a Treasure out of its definition and for a
            // token copy out of the rules text it copied — so demanding a
            // card refused an ability the engine had just offered, which is
            // the failure mode this engine treats as worse than either half
            // of it alone. The card index it used to read was never used
            // for anything: it was discarded again further down.
            //
            // The object's own list, which is what `legal_actions` indexed
            // when it offered this. Reading the card's instead was the
            // "two probes must agree" bug once more: a Glasspool Mimic
            // copying Werefox Bodyguard was offered the sacrifice ability
            // at index 1 and refused it with "no such ability", because
            // Glasspool Mimic's printed list is one entry long.
            let ability = granted_definition
                .or_else(|| self.activation_definition(source, ability_index))
                .ok_or(EngineError::IllegalAction("no such ability"))?;
            if ability.is_intrinsic_mana_ability()
                && casting::intrinsic_mana_colors(&self.state, source).is_empty()
            {
                return Err(EngineError::IllegalAction("no basic land mana ability"));
            }
            let selected = match &ability {
                AbilityDef::ModalActivated { modes, .. } => {
                    let mode = self
                        .activation_mode_index(source, ability_index)
                        .ok_or(EngineError::IllegalAction("activation mode not chosen"))?;
                    super::modes::selected_definition(&ability, &modes[usize::from(mode)])
                }
                _ => ability,
            };
            match &selected {
                AbilityDef::Unearth { cost } | AbilityDef::Encore { cost } => (
                    *cost,
                    &[][..],
                    (None, None, None),
                    false,
                    ActivationZone::Graveyard,
                    ActivationLimit::Unlimited,
                    None,
                ),
                AbilityDef::Activated {
                    cost,
                    effects,
                    targets: first,
                    second_targets,
                    third_targets,
                    mana_ability,
                    zone,
                    limit,
                    cost_reduction,
                    ..
                } => (
                    *cost,
                    *effects,
                    (*first, *second_targets, *third_targets),
                    *mana_ability
                        && baylee_cards_dsl::mana_rule::activated_mana_ability(
                            cost,
                            effects,
                            first.is_some() || second_targets.is_some() || third_targets.is_some(),
                        ),
                    *zone,
                    *limit,
                    *cost_reduction,
                ),
                AbilityDef::ActivatedConditional {
                    cost,
                    effects,
                    targets: first,
                    second_targets,
                    third_targets,
                    mana_ability,
                    zone,
                    condition,
                    limit,
                    cost_reduction,
                    ..
                } => {
                    if !crate::eval::condition_holds_with_context(
                        &self.state,
                        player,
                        self.ability_rule_context(source, ability_index),
                        *condition,
                    ) {
                        return Err(EngineError::IllegalAction("activation condition not met"));
                    }
                    (
                        *cost,
                        *effects,
                        (*first, *second_targets, *third_targets),
                        *mana_ability
                            && baylee_cards_dsl::mana_rule::activated_mana_ability(
                                cost,
                                effects,
                                first.is_some()
                                    || second_targets.is_some()
                                    || third_targets.is_some(),
                            ),
                        *zone,
                        *limit,
                        *cost_reduction,
                    )
                }
                _ => return Err(EngineError::IllegalAction("not an activated ability")),
            }
        };
        let second = second.map(|req| {
            let players = chosen_players.iter().copied();
            crate::engine::that_player::bind_requirement(&self.state, req, players, &targets)
        });
        // Classification belongs to the whole ability, including when the chosen
        // mode itself does not add mana.
        let mana_ability = if self.activation_mode.is_some() {
            self.activation_definition(source, ability_index)
                .is_some_and(|a| a.is_mana_ability())
        } else {
            mana_ability
        };
        if !mana_ability
            && ability_index != crate::choice::TURN_FACE_UP
            && (self.non_mana_activations_are_locked(source)
                || self.player_non_mana_activations_locked(player))
        {
            return Err(EngineError::IllegalAction(
                "non-mana activated abilities can't be activated",
            ));
        }
        // The price, determined once and before anything is paid (CR 601.2f
        // through CR 602.2b): Boseiju's channel discards the very card whose
        // count of legendary creatures lowers it, and a total cost is locked
        // in once determined. The offer asked the same helper, so the ability
        // is charged what it was offered at.

        // Read before the cost moves the card (CR 702.29c needs to know,
        // after the discard, that it paid a cycling ability's cost).
        // COMPAT(rules_revision 6): below it only a cycling ability the card
        // itself has was one, and "whenever you cycle a card" missed a card
        // that was given cycling.
        let cycling = if self.state.rules_revision >= 6 {
            self.activation_definition(source, ability_index)
                .is_some_and(|ability| ability.is_cycling())
        } else {
            self.state.object(source).is_some_and(|o| {
                o.abilities(&self.lookup)
                    .get(ability_index as usize)
                    .is_some_and(AbilityDef::is_cycling)
            })
        };
        // Read before any cost is paid, because a cost may move the source
        // and a moved copy is no longer one — see `Engine::activating_abilities`.
        self.activating_abilities = self.state.object(source).map(|o| {
            (
                source,
                o.ability_list(&self.lookup)
                    .with_base_text(self.state.text_changes.get(
                        baylee_core::ids::DamageSourceRef {
                            object: source,
                            version: o.version,
                        },
                    )),
            )
        });
        // Zone validation (battlefield abilities vs. hand abilities).
        let in_right_zone = match zone {
            ActivationZone::Battlefield => self
                .state
                .object(source)
                .is_some_and(|o| o.zone == Zone::Battlefield && o.controller == player),
            ActivationZone::BattlefieldOrCommand => self.state.object(source).is_some_and(|o| {
                (o.zone == Zone::Battlefield && o.controller == player)
                    || (o.zone == Zone::Command && o.owner == player && !o.is_merged_component())
            }),
            ActivationZone::BattlefieldOwner => self
                .state
                .object(source)
                .is_some_and(|o| o.zone == Zone::Battlefield && o.owner == player),
            ActivationZone::BattlefieldAnyPlayer => self
                .state
                .object(source)
                .is_some_and(|o| o.zone == Zone::Battlefield),
            ActivationZone::BattlefieldOpponent => self.state.object(source).is_some_and(|o| {
                o.zone == Zone::Battlefield && self.state.is_opponent(player, o.controller)
            }),
            ActivationZone::BattlefieldAttachedController => {
                self.state
                    .object(source)
                    .is_some_and(|o| o.zone == Zone::Battlefield)
                    && crate::eval::controller_of_attached(&self.state, source) == Some(player)
            }
            ActivationZone::Command => self.state.object(source).is_some_and(|o| {
                o.zone == Zone::Command && o.owner == player && !o.is_merged_component()
            }),
            ActivationZone::Hand => self
                .state
                .object(source)
                .is_some_and(|o| o.zone == Zone::Hand && o.zone_owner == Some(player)),
            ActivationZone::HandOrCommand => self.state.object(source).is_some_and(|o| {
                (o.zone == Zone::Hand && o.zone_owner == Some(player))
                    || (o.zone == Zone::Command && o.owner == player && !o.is_merged_component())
            }),
            ActivationZone::Graveyard => self
                .state
                .object(source)
                .is_some_and(|o| o.zone == Zone::Graveyard && o.zone_owner == Some(player)),
            ActivationZone::Exile => self.works_from_exile(player, source),
            ActivationZone::GraveyardOrExile => {
                self.works_from_exile(player, source)
                    || self
                        .state
                        .object(source)
                        .is_some_and(|o| o.zone == Zone::Graveyard && o.zone_owner == Some(player))
            }
        };
        if !in_right_zone {
            return Err(EngineError::IllegalAction(
                "ability not usable from this zone",
            ));
        }
        let _ = zone;
        let printed_cost = cost;
        // COMPAT(rules_revision 9): the old activation did not bind
        // the discard's mana value to its target.
        // The target and discard share X. The free choice of a payable
        // target fixes it before the cost is asked (CR 602.2b).
        let discard_to_match = self.state.rules_revision >= 9
            && cost_wizard::discard_for_x(printed_cost.parts)
            && first.is_some_and(|req| {
                matches!(
                    req.spec,
                    baylee_cards_dsl::TargetSpec::Spell(baylee_cards_dsl::Filter::CmcExactlyX)
                )
            });
        if discard_to_match && self.activation_targets_answered {
            let spell = targets
                .first()
                .and_then(|id| self.state.object(*id))
                .filter(|o| o.zone == Zone::Stack)
                .ok_or(EngineError::IllegalAction(
                    "the targeted spell has left the stack",
                ))?;
            self.activation_x = Some(spell.characteristics().mana_value());
        }
        let resource_price =
            self.activation_price(player, source, ability_index, &printed_cost, cost_reduction);
        if self.announce_activation_x(player, source, ability_index, &resource_price)? {
            return Ok(());
        }
        // Another cost paid instead has no X, which is then 0 (CR 107.3b).
        let variable_mana = resource_price.mana.has_variable();
        let targets_resolved = (first.is_none() || self.activation_targets_answered)
            && (second.is_none() || self.activation_second_targets.is_some())
            && (third.is_none() || self.activation_target_choice.third_targets.is_some());
        let chosen_so_far: SmallVec<[ObjectId; 4]> = targets
            .iter()
            .copied()
            .chain(
                self.activation_second_targets
                    .iter()
                    .flat_map(|second_ts| second_ts.iter().copied()),
            )
            .chain(
                self.activation_target_choice
                    .third_targets
                    .iter()
                    .flat_map(|third_ts| third_ts.iter().copied()),
            )
            .collect();
        let initial_target_pricing = if targets_resolved {
            super::costs::ActivationTargetPricing::Chosen(&chosen_so_far)
        } else {
            super::costs::ActivationTargetPricing::Preview
        };
        let had_locked_price = locked_price.is_some();
        let (mut cost, mut fixed_mana_cost, additional_life) = locked_price.unwrap_or_else(|| {
            let price = |x| {
                self.activation_price_for_targets_x(
                    player,
                    source,
                    ability_index,
                    &Cost {
                        mana: printed_cost.mana.with_x(x),
                        parts: printed_cost.parts,
                    },
                    Some(x),
                    cost_reduction,
                    initial_target_pricing,
                )
            };
            let selected = price(self.activation_x.unwrap_or(0));
            (
                selected,
                price(0).mana,
                if mana_ability {
                    crate::mana_rules::life_price(&self.state, source)
                } else {
                    0
                },
            )
        });
        let settled_x = self.activation_x.unwrap_or(0);
        let splice_either = |price: &mut ActivationPrice,
                             fixed: &mut baylee_core::mana::ManaCost,
                             at: usize,
                             chosen: &Cost| {
            let wb = super::costs::waterbend_mana(chosen.parts, settled_x);
            let wb0 = super::costs::waterbend_mana(chosen.parts, 0);
            price.mana = price
                .mana
                .combine(&chosen.mana.with_x(settled_x).with_more_generic(wb));
            *fixed = fixed.combine(&chosen.mana.with_x(0).with_more_generic(wb0));
            price.parts = price.parts[..at]
                .iter()
                .chain(chosen.parts)
                .chain(&price.parts[at + 1..])
                .copied()
                .collect();
        };
        let mut applied_eithers = 0_usize;
        while applied_eithers < self.activation_either_branches.len() {
            let Some((at, CostPart::Either(a, b))) = cost
                .parts
                .iter()
                .enumerate()
                .find(|(_, p)| matches!(p, CostPart::Either(_, _)))
            else {
                break;
            };
            let chosen = if self.activation_either_branches[applied_eithers] {
                *a
            } else {
                *b
            };
            splice_either(&mut cost, &mut fixed_mana_cost, at, chosen);
            applied_eithers += 1;
        }
        while let Some((at, CostPart::Either(a, b))) = cost
            .parts
            .iter()
            .enumerate()
            .find(|(_, p)| matches!(p, CostPart::Either(_, _)))
        {
            let (first_cost, second_cost) = (*a, *b);
            let branch_ok = |sub: &Cost| {
                let mut probe = cost.clone();
                let mut probe_fixed = fixed_mana_cost;
                splice_either(&mut probe, &mut probe_fixed, at, sub);
                self.activation_affordable(player, source, &probe, &[], additional_life)
                    || ((variable_mana || sub.mana.has_variable())
                        && self.can_make_more_mana(player, source, ability_index)
                        && self.activation_affordable(
                            player,
                            source,
                            &probe.with_mana(baylee_core::mana::ManaCost::ZERO),
                            &[],
                            additional_life,
                        ))
            };
            let first_ok = branch_ok(first_cost);
            let second_ok = branch_ok(second_cost);
            let branch_idx = u8::try_from(self.activation_either_branches.len()).unwrap_or(u8::MAX);
            match (first_ok, second_ok) {
                (true, true) => {
                    self.activation_target_players = chosen_players;
                    self.pending_plan = Some(PlanKind::ChooseActivationCostBranch {
                        source,
                        ability_index,
                    });
                    self.pending = Pending::YesNo {
                        player,
                        prompt: crate::choice::YesNoPrompt::ChooseFirstCostBranch {
                            index: branch_idx,
                        },
                        source: self
                            .state
                            .printed_ability_list(source)
                            .and_then(|list| list.entry(ability_index as usize))
                            .and_then(|entry| entry.provenance.ability_ref())
                            .or_else(|| {
                                self.state.object(source).and_then(|o| o.card).map(|card| {
                                    baylee_core::ids::AbilityRef::new(card.index, ability_index)
                                })
                            }),
                    };
                    self.awaiting_answer = true;
                    return Ok(());
                }
                (true, false) => {
                    self.activation_either_branches.push(true);
                    splice_either(&mut cost, &mut fixed_mana_cost, at, first_cost);
                }
                (false, true) => {
                    self.activation_either_branches.push(false);
                    splice_either(&mut cost, &mut fixed_mana_cost, at, second_cost);
                }
                (false, false) => {
                    self.activation_either_branches.clear();
                    self.activation_phyrexian.clear();
                    self.activation_counter_removals.clear();
                    self.activation_pending_counter_object = None;
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("cannot pay the cost"));
                }
            }
        }
        // Each Phyrexian symbol: 2 life or its mana, announced beside the X
        // (CR 601.2b through CR 602.2b; CR 118.13a). Asked only where both
        // answers still leave a way to pay; where one does, it is taken
        // without asking, and where neither does the activation is refused.
        let symbols = cost.mana.phyrexian_count();
        while u32::try_from(self.activation_phyrexian.len()).unwrap_or(u32::MAX) < symbols {
            let mut with_life = self.activation_phyrexian.clone();
            with_life.push(true);
            let mut with_mana = self.activation_phyrexian.clone();
            with_mana.push(false);
            let life_ok =
                self.activation_affordable(player, source, &cost, &with_life, additional_life);
            let mana_ok =
                self.activation_affordable(player, source, &cost, &with_mana, additional_life);
            match (life_ok, mana_ok) {
                (true, true) => {
                    self.pending_plan = Some(PlanKind::ChoosePhyrexianLife {
                        source,
                        ability_index,
                    });
                    self.pending = Pending::YesNo {
                        player,
                        prompt: crate::choice::YesNoPrompt::PayLife {
                            amount: 2,
                            permanent: None,
                        },
                        // The ability being activated, which is what the
                        // question is about.
                        source: self
                            .state
                            .printed_ability_list(source)
                            .and_then(|list| list.entry(ability_index as usize))
                            .and_then(|entry| entry.provenance.ability_ref())
                            .or_else(|| {
                                self.state.object(source).and_then(|o| o.card).map(|card| {
                                    baylee_core::ids::AbilityRef::new(card.index, ability_index)
                                })
                            }),
                    };
                    self.awaiting_answer = true;
                    return Ok(());
                }
                (true, false) => self.activation_phyrexian.push(true),
                (false, true) => self.activation_phyrexian.push(false),
                (false, false) => {
                    self.activation_either_branches.clear();
                    self.activation_phyrexian.clear();
                    self.activation_counter_removals.clear();
                    self.activation_pending_counter_object = None;
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("cannot pay the cost"));
                }
            }
        }
        let by_life = self
            .activation_phyrexian
            .iter()
            .enumerate()
            .fold(0u32, |mask, (i, life)| mask | (u32::from(*life) << i));
        let phyrexian_life = 2 * i32::try_from(by_life.count_ones()).unwrap_or(i32::MAX);
        let activation_life = i32::try_from(additional_life)
            .ok()
            .and_then(|life| life.checked_add(phyrexian_life))
            .ok_or(EngineError::IllegalAction(
                "activation life cost exceeds available life",
            ))?;
        let mut cost = cost.with_mana(cost.mana.with_phyrexian_settled(by_life));
        // Targets, unless this activation has already answered them. That is
        // a flag and not a look at the lists, because an empty list is an
        // answer too: "up to one" answered with nothing re-enters here with
        // no objects and no players (CR 115.6). Reading the lists asked the
        // same question again forever. Before that it sent an ability whose
        // targets are all players back to the same question, because only
        // the objects were read.
        //
        // This used to be written twice — once here and once after the cost
        // was paid, identically — and the second copy was unreachable:
        // nothing between them touches `targets` or `target`. What it left
        // behind is a comment claiming the engine chooses targets after
        // paying, which is neither what it does nor what the rules say
        // (CR 601.2c chooses targets, CR 601.2h pays; an activation follows
        // the same order by CR 602.2b).
        let wall_only = eval::target_domain::walls3(first, second, third);
        let base_context = self.ability_rule_context(source, ability_index);
        // How many, where that is a count. Every question below is asked
        // before the cost, which may remove what is counted; the passes after
        // it find the questions answered and read no bound.
        let [first, second, third] = [first, second, third].map(|req| {
            req.map(|req| self.settle_activation_count(player, source, ability_index, req))
        });
        if !self.activation_targets_answered
            && let Some(req) = first
        {
            // The count is read, and is no longer assumed to be one: "tap
            // two target lands" is two, and "up to one" is none or one
            // (CR 601.2c, by CR 602.2b). X is answered by now (CR 601.2b
            // comes first), so an X count is a number here.
            let (min, mut max) = req.bounds(self.activation_x.unwrap_or(0));
            if let Some((_, total)) = crate::engine::division::effects_divided_spec(
                effects,
                &self.state,
                player,
                base_context,
                self.state.object(source).map(|o| o.version),
                self.activation_x.unwrap_or(0),
            ) {
                max = max.min(total);
            }
            if min > max {
                self.activation_x = None;
                return Err(EngineError::IllegalAction("no legal targets"));
            }
            let mut options = eval::target_options_in_domain(
                &req.spec,
                &self.state,
                player,
                base_context,
                self.activation_x,
                wall_only,
            );
            if discard_to_match {
                cost_wizard::retain_matching_values(
                    &self.state,
                    &mut options,
                    ZoneLocation::Hand(player),
                );
            }
            if eval::asks_player_by_player(&self.state, &req) {
                if !eval::one_per_player_satisfied(
                    &self.state,
                    &req.spec,
                    player,
                    &options,
                    req.min,
                ) {
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("no legal targets"));
                }
                if max == 0 {
                    self.activation_targets_answered = true;
                } else {
                    let plan = PlanKind::ActivateAbility {
                        source,
                        ability_index,
                    };
                    let Some(chooser) =
                        self.activation_target_chooser(req, player, plan.clone())?
                    else {
                        return Ok(());
                    };
                    let seats = eval::one_per_player_seats(&self.state, &req.spec, player);
                    let asking = super::super::PerOpponent::one_per_player(
                        req.spec, seats, req.min, chooser,
                    );
                    if let Some(done) = self.ask_next_activation_per_player(
                        player,
                        base_context,
                        self.activation_x,
                        wall_only,
                        asking,
                        plan,
                    ) {
                        self.activation_target_references.first =
                            self.state.capture_target_group(&done.gathered);
                        self.activation_target_choice.first_groups = done.groups;
                        self.activation_targets_answered = true;
                        return self.start_activation(player, source, ability_index, done.gathered);
                    }
                    return Ok(());
                }
            } else {
                eval::related::retain(&self.state, req, min, &mut options);
                // "Target cards from a single graveyard" (Unlicensed Hearse) and
                // `TargetConstraint::SameController` ("target creatures controlled
                // by the same player"): when multiple controller/graveyard groups
                // satisfy `min`, ask which group first and narrow `options` to it.
                if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController)
                    || matches!(
                        req.spec,
                        baylee_cards_dsl::TargetSpec::CardInGraveyard(
                            _,
                            baylee_cards_dsl::PlayerRel::Chosen
                        )
                    )
                {
                    if let Some(chosen) = self.activation_graveyard.take() {
                        options.retain(|id| {
                            eval::same_controller_group(&self.state, *id) == Some(chosen)
                        });
                    } else {
                        let groups =
                            eval::eligible_same_controller_groups(&self.state, &options, min);
                        match groups.as_slice() {
                            [] => options.clear(),
                            [only] => {
                                options.retain(|id| {
                                    eval::same_controller_group(&self.state, *id) == Some(*only)
                                });
                            }
                            _ => {
                                let plan = PlanKind::ChooseActivationGraveyard {
                                    source,
                                    ability_index,
                                };
                                let Some(chooser) =
                                    self.activation_target_chooser(req, player, plan.clone())?
                                else {
                                    return Ok(());
                                };
                                self.pending_plan = Some(plan);
                                self.pending = Pending::ChoosePlayer {
                                    player: chooser,
                                    options: groups,
                                };
                                self.awaiting_answer = true;
                                return Ok(());
                            }
                        }
                    }
                }
                let mut player_options =
                    eval::target_player_options_from(&self.state, &req.spec, player, base_context);
                crate::engine::that_player::retain_with_enough(
                    &self.state,
                    second,
                    &mut options,
                    &mut player_options,
                    |spec| {
                        eval::target_options_in_domain(
                            spec,
                            &self.state,
                            player,
                            base_context,
                            self.activation_x,
                            wall_only,
                        )
                        .len()
                    },
                );
                let later_pools: Vec<eval::DistinctGroupPool> = [second, third]
                    .into_iter()
                    .flatten()
                    .map(|r| {
                        self.ability_clause_distinct_pool(
                            player,
                            base_context,
                            r,
                            self.activation_x,
                            wall_only,
                        )
                    })
                    .collect();
                eval::retain_distinct_group_options(
                    req,
                    &mut options,
                    &mut player_options,
                    &[],
                    baylee_core::ids::SeatSet::new(),
                    &later_pools,
                );
                let total =
                    self.limit_total(req, self.activation_x.unwrap_or(0), None, max, &mut options);
                if options.len() + player_options.len() < min as usize {
                    // The number was answered before this question was asked, so
                    // an activation that dies here has one to throw away.
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("no legal targets"));
                }
                if max == 0 || (options.is_empty() && player_options.is_empty()) {
                    // The only answer is none at all, which is a legal one
                    // (CR 115.6), so nobody is asked for it. The cast wizard
                    // skips the same question the same way.
                    self.activation_targets_answered = true;
                } else {
                    let plan = PlanKind::ActivateAbility {
                        source,
                        ability_index,
                    };
                    let Some(chooser) =
                        self.activation_object_chooser(req, player, plan.clone(), &mut options)?
                    else {
                        return Ok(());
                    };
                    self.state
                        .restrict_choices(chooser, &mut options, &mut player_options);
                    self.pending_plan = Some(plan);
                    let max = max.min(
                        u32::try_from(options.len() + player_options.len()).unwrap_or(u32::MAX),
                    );
                    self.pending = Pending::ChooseTargets {
                        player: chooser,
                        options,
                        player_options,
                        min,
                        max,
                        reason: TargetPrompt::Targets,
                    };
                    self.awaiting_answer = true;
                    self.relate_targets(req);
                    self.begin_total(total);
                    return Ok(());
                }
            }
        }
        // The second instance of the word "target" (Contested Cliffs), asked
        // once the first has its answer and before anything is paid — both
        // are CR 601.2c, and the cost is CR 601.2h.
        if let Some(req) = second
            && self.activation_second_targets.is_none()
        {
            // A requirement naming the first target (Gauntlets of Chaos:
            // "that shares one of those types with it") reads it here.
            let mut context = base_context;
            context.reference = targets.first().copied();
            let (min, max) = req.bounds(self.activation_x.unwrap_or(0));
            let mut options = eval::target_options_in_domain(
                &req.spec,
                &self.state,
                player,
                context,
                self.activation_x,
                wall_only,
            );
            if eval::asks_player_by_player(&self.state, &req) {
                if !eval::one_per_player_satisfied(
                    &self.state,
                    &req.spec,
                    player,
                    &options,
                    req.min,
                ) {
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("no legal targets"));
                }
                if max == 0 {
                    self.activation_second_targets = Some(SmallVec::new());
                } else {
                    let plan = PlanKind::ActivateAbilitySecondTargets {
                        source,
                        ability_index,
                        targets: targets.clone(),
                        target_players: chosen_players.clone(),
                    };
                    let Some(chooser) =
                        self.activation_target_chooser(req, player, plan.clone())?
                    else {
                        return Ok(());
                    };
                    let seats = eval::one_per_player_seats(&self.state, &req.spec, player);
                    let asking = super::super::PerOpponent::one_per_player(
                        req.spec, seats, req.min, chooser,
                    );
                    if let Some(done) = self.ask_next_activation_per_player(
                        player,
                        context,
                        self.activation_x,
                        wall_only,
                        asking,
                        plan,
                    ) {
                        self.activation_target_references.second =
                            self.state.capture_target_group(&done.gathered);
                        self.activation_target_choice.second_groups = done.groups;
                        self.activation_second_targets = Some(done.gathered.into_iter().collect());
                    } else {
                        return Ok(());
                    }
                }
            } else {
                eval::related::retain(&self.state, req, min, &mut options);
                if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController)
                    || matches!(
                        req.spec,
                        baylee_cards_dsl::TargetSpec::CardInGraveyard(
                            _,
                            baylee_cards_dsl::PlayerRel::Chosen
                        )
                    )
                {
                    if let Some(chosen) = self.activation_graveyard.take() {
                        options.retain(|id| {
                            eval::same_controller_group(&self.state, *id) == Some(chosen)
                        });
                    } else {
                        let groups =
                            eval::eligible_same_controller_groups(&self.state, &options, min);
                        match groups.as_slice() {
                            [] => options.clear(),
                            [only] => {
                                options.retain(|id| {
                                    eval::same_controller_group(&self.state, *id) == Some(*only)
                                });
                            }
                            _ => {
                                let plan = PlanKind::ChooseActivationSecondGroup {
                                    source,
                                    ability_index,
                                    targets,
                                    target_players: chosen_players,
                                };
                                let Some(chooser) =
                                    self.activation_target_chooser(req, player, plan.clone())?
                                else {
                                    return Ok(());
                                };
                                self.pending_plan = Some(plan);
                                self.pending = Pending::ChoosePlayer {
                                    player: chooser,
                                    options: groups,
                                };
                                self.awaiting_answer = true;
                                return Ok(());
                            }
                        }
                    }
                }
                let mut player_options =
                    eval::target_player_options_from(&self.state, &req.spec, player, base_context);
                let prior_players: baylee_core::ids::SeatSet =
                    chosen_players.iter().copied().collect();
                let later_pools: Vec<eval::DistinctGroupPool> = third
                    .into_iter()
                    .map(|r3| {
                        self.ability_clause_distinct_pool(
                            player,
                            base_context,
                            r3,
                            self.activation_x,
                            wall_only,
                        )
                    })
                    .collect();
                eval::retain_distinct_group_options(
                    req,
                    &mut options,
                    &mut player_options,
                    &targets,
                    prior_players,
                    &later_pools,
                );
                let total =
                    self.limit_total(req, self.activation_x.unwrap_or(0), None, max, &mut options);
                if options.len() + player_options.len() < min as usize {
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("no legal targets"));
                }
                if (options.is_empty() && player_options.is_empty()) || max == 0 {
                    self.activation_second_targets = Some(SmallVec::new());
                } else {
                    let plan = PlanKind::ActivateAbilitySecondTargets {
                        source,
                        ability_index,
                        targets: targets.clone(),
                        target_players: chosen_players.clone(),
                    };
                    let Some(chooser) =
                        self.activation_object_chooser(req, player, plan.clone(), &mut options)?
                    else {
                        return Ok(());
                    };
                    self.state
                        .restrict_choices(chooser, &mut options, &mut player_options);
                    self.pending_plan = Some(plan);
                    let max = max.min(
                        u32::try_from(options.len() + player_options.len()).unwrap_or(u32::MAX),
                    );
                    self.pending = Pending::ChooseTargets {
                        player: chooser,
                        options,
                        player_options,
                        min,
                        max,
                        reason: TargetPrompt::Targets,
                    };
                    self.awaiting_answer = true;
                    self.relate_targets(req);
                    self.begin_total(total);
                    return Ok(());
                }
            }
        }
        if let Some(req) = third
            && self.activation_target_choice.third_targets.is_none()
        {
            let mut context = base_context;
            context.reference = self
                .activation_second_targets
                .as_ref()
                .and_then(|s| s.first().copied())
                .or_else(|| targets.first().copied());
            let (min, max) = req.bounds(self.activation_x.unwrap_or(0));
            let mut options = eval::target_options_in_domain(
                &req.spec,
                &self.state,
                player,
                context,
                self.activation_x,
                wall_only,
            );
            if eval::asks_player_by_player(&self.state, &req) {
                if !eval::one_per_player_satisfied(
                    &self.state,
                    &req.spec,
                    player,
                    &options,
                    req.min,
                ) {
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("no legal targets"));
                }
                if max == 0 {
                    self.activation_target_choice.third_targets = Some(SmallVec::new());
                } else {
                    let plan = PlanKind::ActivateAbilityThirdTargets {
                        source,
                        ability_index,
                        targets: targets.clone(),
                        target_players: chosen_players.clone(),
                    };
                    let Some(chooser) =
                        self.activation_target_chooser(req, player, plan.clone())?
                    else {
                        return Ok(());
                    };
                    let seats = eval::one_per_player_seats(&self.state, &req.spec, player);
                    let asking = super::super::PerOpponent::one_per_player(
                        req.spec, seats, req.min, chooser,
                    );
                    if let Some(done) = self.ask_next_activation_per_player(
                        player,
                        context,
                        self.activation_x,
                        wall_only,
                        asking,
                        plan,
                    ) {
                        self.activation_target_references.extra =
                            vec![self.state.capture_target_group(&done.gathered)];
                        self.activation_target_choice.third_groups = done.groups;
                        self.activation_target_choice.third_targets = Some(done.gathered);
                    } else {
                        return Ok(());
                    }
                }
            } else {
                eval::related::retain(&self.state, req, min, &mut options);
                if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController)
                    || matches!(
                        req.spec,
                        baylee_cards_dsl::TargetSpec::CardInGraveyard(
                            _,
                            baylee_cards_dsl::PlayerRel::Chosen
                        )
                    )
                {
                    if let Some(chosen) = self.activation_graveyard.take() {
                        options.retain(|id| {
                            eval::same_controller_group(&self.state, *id) == Some(chosen)
                        });
                    } else {
                        let groups =
                            eval::eligible_same_controller_groups(&self.state, &options, min);
                        match groups.as_slice() {
                            [] => options.clear(),
                            [only] => {
                                options.retain(|id| {
                                    eval::same_controller_group(&self.state, *id) == Some(*only)
                                });
                            }
                            _ => {
                                let plan = PlanKind::ChooseActivationThirdGroup {
                                    source,
                                    ability_index,
                                    targets,
                                    target_players: chosen_players,
                                };
                                let Some(chooser) =
                                    self.activation_target_chooser(req, player, plan.clone())?
                                else {
                                    return Ok(());
                                };
                                self.pending_plan = Some(plan);
                                self.pending = Pending::ChoosePlayer {
                                    player: chooser,
                                    options: groups,
                                };
                                self.awaiting_answer = true;
                                return Ok(());
                            }
                        }
                    }
                }
                let mut player_options =
                    eval::target_player_options_from(&self.state, &req.spec, player, base_context);
                let mut prior_objs: Vec<ObjectId> = targets.iter().copied().collect();
                if let Some(sec) = &self.activation_second_targets {
                    for &id in sec {
                        if !prior_objs.contains(&id) {
                            prior_objs.push(id);
                        }
                    }
                }
                let mut prior_players: baylee_core::ids::SeatSet =
                    chosen_players.iter().copied().collect();
                for p in self.activation_target_choice.second_players.iter() {
                    prior_players.insert(p);
                }
                eval::retain_distinct_group_options(
                    req,
                    &mut options,
                    &mut player_options,
                    &prior_objs,
                    prior_players,
                    &[],
                );
                let total =
                    self.limit_total(req, self.activation_x.unwrap_or(0), None, max, &mut options);
                if options.len() + player_options.len() < min as usize {
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("no legal targets"));
                }
                if (options.is_empty() && player_options.is_empty()) || max == 0 {
                    self.activation_target_choice.third_targets = Some(SmallVec::new());
                } else {
                    let plan = PlanKind::ActivateAbilityThirdTargets {
                        source,
                        ability_index,
                        targets: targets.clone(),
                        target_players: chosen_players.clone(),
                    };
                    let Some(chooser) =
                        self.activation_object_chooser(req, player, plan.clone(), &mut options)?
                    else {
                        return Ok(());
                    };
                    self.state
                        .restrict_choices(chooser, &mut options, &mut player_options);
                    self.pending_plan = Some(plan);
                    let max = max.min(
                        u32::try_from(options.len() + player_options.len()).unwrap_or(u32::MAX),
                    );
                    self.pending = Pending::ChooseTargets {
                        player: chooser,
                        options,
                        player_options,
                        min,
                        max,
                        reason: TargetPrompt::Targets,
                    };
                    self.awaiting_answer = true;
                    self.relate_targets(req);
                    self.begin_total(total);
                    return Ok(());
                }
            }
        }
        if self.ask_activation_division(
            player,
            source,
            ability_index,
            effects,
            targets.clone(),
            chosen_players.clone(),
        ) {
            return Ok(());
        }
        // If targets were auto-resolved on this pass (e.g. `max == 0` or empty
        // options), finalize target-dependent cost reductions against the actual
        // chosen targets instead of keeping the pre-target optimistic preview.
        let has_target_reduction = self.has_target_conditional_ability_reduction(player, source);
        if !had_locked_price && !targets_resolved && has_target_reduction {
            let final_targets: SmallVec<[ObjectId; 4]> = targets
                .iter()
                .copied()
                .chain(
                    self.activation_second_targets
                        .iter()
                        .flat_map(|second_ts| second_ts.iter().copied()),
                )
                .chain(
                    self.activation_target_choice
                        .third_targets
                        .iter()
                        .flat_map(|third_ts| third_ts.iter().copied()),
                )
                .collect();
            let final_pricing = super::costs::ActivationTargetPricing::Chosen(&final_targets);
            let mut repriced = self.activation_price_for_targets_x(
                player,
                source,
                ability_index,
                &Cost {
                    mana: printed_cost.mana.with_x(settled_x),
                    parts: printed_cost.parts,
                },
                Some(settled_x),
                cost_reduction,
                final_pricing,
            );
            let mut repriced_fixed = self
                .activation_price_for_targets_x(
                    player,
                    source,
                    ability_index,
                    &Cost {
                        mana: printed_cost.mana.with_x(0),
                        parts: printed_cost.parts,
                    },
                    Some(0),
                    cost_reduction,
                    final_pricing,
                )
                .mana;
            for &take_first in &self.activation_either_branches {
                let Some((at, CostPart::Either(a, b))) = repriced
                    .parts
                    .iter()
                    .enumerate()
                    .find(|(_, p)| matches!(p, CostPart::Either(_, _)))
                else {
                    break;
                };
                let chosen = if take_first { *a } else { *b };
                splice_either(&mut repriced, &mut repriced_fixed, at, chosen);
            }
            cost = repriced.with_mana(repriced.mana.with_phyrexian_settled(by_life));
            fixed_mana_cost = repriced_fixed;
        }
        // The mana is the payment window's question when this seat can still
        // make some (CR 601.2g, by 602.2b): only the rest is asked here, and
        // the window below is opened for the mana the pool does not cover.
        let deferred = (variable_mana || has_target_reduction)
            && !self.can_pay_activation_price(
                player,
                source,
                &cost.with_mana(cost.mana.with_x(self.activation_x.unwrap_or(0))),
            )
            && self.can_make_more_mana(player, source, ability_index);
        let planned = if deferred {
            cost.with_mana(baylee_core::mana::ManaCost::ZERO)
        } else {
            cost.clone()
        };
        if !self.can_plan_activation(player, source, &planned, activation_life)
            || !self.state.can_pay_life(player, activation_life)
        {
            self.activation_cost_choices.clear();
            self.activation_counter_removals.clear();
            self.activation_pending_counter_object = None;
            self.activation_x = None;
            self.activation_phyrexian.clear();
            self.activation_either_branches.clear();
            return Err(EngineError::IllegalAction("cannot pay the cost"));
        }
        // CR 601.2h, and the one step of it the player has to take: a cost
        // that says "sacrifice a creature" names no creature. Asked after
        // `can_afford` and never before it, so nobody is made to choose what
        // to give up for an activation that cannot happen — and asked one
        // part at a time, because a cost with two asking parts is two
        // questions and answering them together would lose which answer
        // belongs to which.
        let priced_cost = cost.parts.as_slice();
        let wanted = cost_wizard::answers_wanted(priced_cost);
        // An answer short of the symbols its part counts: the rest is asked.
        let short = cost_wizard::symbols::take_short(
            &self.state,
            priced_cost,
            &mut self.activation_cost_choices,
        );
        // X = 0 still supplies one (empty) answer for its cost part.
        while self.activation_cost_choices.len() < wanted
            && match cost_wizard::asking_parts(priced_cost).nth(self.activation_cost_choices.len())
            {
                Some(
                    CostPart::SacrificeX(_)
                    | CostPart::TapX(_)
                    | CostPart::DiscardX(_)
                    | CostPart::RevealFromHandX(_)
                    | CostPart::ExileFromGraveyardX(_),
                ) => self.activation_x == Some(0),
                Some(CostPart::CraftMaterials { min, max, .. }) => {
                    *max == 0
                        || (*min == 0
                            && self
                                .cost_menu(
                                    player,
                                    source,
                                    priced_cost,
                                    cost_wizard::asking_parts(priced_cost)
                                        .nth(self.activation_cost_choices.len())
                                        .expect("checked"),
                                )
                                .is_empty())
                }
                Some(CostPart::CollectEvidence(0)) => true,
                Some(part @ (CostPart::Waterbend(_) | CostPart::WaterbendX)) => {
                    let wb_amount = match part {
                        CostPart::Waterbend(n) => u32::from(*n),
                        CostPart::WaterbendX => settled_x,
                        _ => 0,
                    };
                    wb_amount == 0
                        || cost.mana.generic_total() == 0
                        || self
                            .cost_menu(player, source, priced_cost, part)
                            .iter()
                            .all(|id| {
                                self.activation_cost_choices
                                    .iter()
                                    .any(|answer| answer.contains(id))
                            })
                }
                _ => false,
            }
        {
            self.activation_cost_choices.push(Vec::new());
        }
        if self.activation_cost_choices.len() < wanted {
            let asked = self.activation_cost_choices.len();
            let part = cost_wizard::asking_parts(priced_cost)
                .nth(asked)
                .expect("fewer answers in hand than the cost has asking parts");
            let mut options = self.cost_menu(player, source, priced_cost, part);
            if discard_to_match {
                options.retain(|id| {
                    self.state
                        .object(*id)
                        .is_some_and(|card| card.characteristics().mana_value() == settled_x)
                });
            }
            // Nothing is paid until every question has an answer (CR 601.2h
            // pays the whole cost at once), so the board the second question
            // is asked of still holds the object the first one named. Taking
            // the answers so far off the menu is what stops a cost with two
            // sacrifice parts from eating one permanent twice. No card in
            // the pool prints such a cost today; this is one line and is
            // right for the one that does.
            options.retain(|id| {
                !self
                    .activation_cost_choices
                    .iter()
                    .any(|answer| answer.contains(id))
                    && !short.contains(id)
            });
            let fewest = cost_wizard::symbols::fewest(&self.state, part, &short, &options)
                .and_then(|n| u8::try_from(n).ok());
            if fewest.is_none() {
                self.activation_cost_choices.clear();
                self.activation_x = None;
                return Err(EngineError::IllegalAction("nothing can pay this cost"));
            }
            if matches!(part, CostPart::Forage) {
                cost_wizard::prune_incomplete_forage_graveyard(&self.state, &mut options);
            }
            let prompt = cost_wizard::prompt(part);
            // `can_afford` asked the same question of the same function a
            // moment ago, so an empty list here is not a board this engine
            // can be in. Refusing rather than asserting all the same: this
            // is a rules path, and one process per game is the panic
            // boundary.
            if options.is_empty()
                && !matches!(
                    part,
                    CostPart::Crew(0)
                        | CostPart::Saddle(0)
                        | CostPart::Teamwork(0)
                        | CostPart::CollectEvidence(0)
                )
            {
                self.activation_cost_choices.clear();
                self.activation_x = None;
                return Err(EngineError::IllegalAction("nothing can pay this cost"));
            }
            self.pending_plan = Some(PlanKind::PayActivationCost {
                source,
                ability_index,
                targets,
                target_players: chosen_players,
                remaining: match part {
                    CostPart::TapN { count, .. } => Some(*count),
                    CostPart::ExileFromSingleGraveyard { count, .. } => Some(u32::from(*count)),
                    CostPart::SacrificeX(_)
                    | CostPart::TapX(_)
                    | CostPart::DiscardX(_)
                    | CostPart::RevealFromHandX(_)
                    | CostPart::ExileFromGraveyardX(_) => Some(self.activation_x.unwrap_or(0)),
                    CostPart::Forage => Some(3),
                    _ => None,
                },
                chosen: short,
            });
            // One object per question, except crew's, whose one question
            // is answered with any number of creatures with total power N or
            // greater (CR 702.122a). The total is stated with each
            // creature's power beside it, so an answer short of it is
            // refused for a reason the question gives, and the offer above
            // (`can_afford`) asked the same sum of the same menu.
            let (max, total) = if let CostPart::Crew(power)
            | CostPart::Saddle(power)
            | CostPart::Teamwork(power) = part
            {
                let payment = cost_wizard::PowerPayment::new(&self.state, source, part);
                let weights = options.iter().map(|id| payment.weight(*id)).collect();
                (
                    u8::try_from(options.len()).unwrap_or(u8::MAX),
                    Some(crate::choice::CardTotal {
                        of: crate::choice::Measure::Power,
                        weights,
                        at_least: Some(i32::from(*power)),
                        at_most: None,
                    }),
                )
            } else if let CostPart::CollectEvidence(mv) = part {
                let weights = options
                    .iter()
                    .map(|&id| {
                        self.state.object(id).map_or(0, |o| {
                            i32::try_from(o.characteristics().mana_value()).unwrap_or(i32::MAX)
                        })
                    })
                    .collect();
                (
                    u8::try_from(options.len()).unwrap_or(u8::MAX),
                    Some(crate::choice::CardTotal {
                        of: crate::choice::Measure::ManaValue,
                        weights,
                        at_least: Some(i32::from(*mv)),
                        at_most: None,
                    }),
                )
            } else if cost_wizard::taps_a_pair(part) {
                (1, None)
            } else if let CostPart::TapN { count, .. } = part {
                (u8::try_from(*count).unwrap_or(u8::MAX), None)
            } else if let CostPart::ExileFromSingleGraveyard { count, .. } = part {
                // A batch cannot state "all from one graveyard" when several
                // graveyards are offered. The first card chooses the graveyard;
                // PayActivationCost then narrows the remaining card menu to it.
                // Keep the existing batch when only one graveyard can pay.
                let first_owner = options
                    .first()
                    .and_then(|id| self.state.object(*id))
                    .and_then(|object| object.zone_owner);
                let several_graveyards = options.iter().any(|id| {
                    self.state.object(*id).and_then(|object| object.zone_owner) != first_owner
                });
                (
                    if several_graveyards {
                        (*count).min(1)
                    } else {
                        *count
                    },
                    None,
                )
            } else if matches!(
                part,
                CostPart::SacrificeX(_)
                    | CostPart::TapX(_)
                    | CostPart::DiscardX(_)
                    | CostPart::RevealFromHandX(_)
                    | CostPart::ExileFromGraveyardX(_)
            ) {
                (
                    u8::try_from(self.activation_x.unwrap_or(0)).unwrap_or(u8::MAX),
                    None,
                )
            } else if let CostPart::CraftMaterials { max, .. } = part {
                (*max, None)
            } else if matches!(part, CostPart::ExileForSymbols { .. }) {
                (u8::try_from(options.len()).unwrap_or(u8::MAX), None)
            } else if matches!(part, CostPart::Waterbend(_) | CostPart::WaterbendX) {
                let wb_amount = match part {
                    CostPart::Waterbend(n) => u32::from(*n),
                    CostPart::WaterbendX => settled_x,
                    _ => 0,
                };
                let room = wb_amount.min(cost.mana.generic_total());
                (
                    u8::try_from(
                        options
                            .len()
                            .min(usize::try_from(room).unwrap_or(usize::MAX)),
                    )
                    .unwrap_or(u8::MAX),
                    None,
                )
            } else {
                (1, None)
            };
            self.pending = Pending::ChooseCards {
                player,
                options,
                min: if let CostPart::CraftMaterials { min, .. } = part {
                    *min
                } else if let (CostPart::ExileForSymbols { .. }, Some(fewest)) = (part, fewest) {
                    fewest
                } else if matches!(
                    part,
                    CostPart::SacrificeX(_)
                        | CostPart::TapX(_)
                        | CostPart::DiscardX(_)
                        | CostPart::RevealFromHandX(_)
                        | CostPart::ExileFromGraveyardX(_)
                        | CostPart::TapN { .. }
                        | CostPart::ExileFromSingleGraveyard { .. }
                ) {
                    max
                } else {
                    u8::from(!matches!(
                        part,
                        CostPart::Crew(0)
                            | CostPart::Saddle(0)
                            | CostPart::Teamwork(0)
                            | CostPart::CollectEvidence(0)
                            | CostPart::Waterbend(_)
                            | CostPart::WaterbendX
                    ))
                },
                max,
                prompt,
                total,
            };
            self.awaiting_answer = true;
            return Ok(());
        }
        let excluded_for_counters: SmallVec<[ObjectId; 4]> = cost_wizard::asking_parts(priced_cost)
            .zip(self.activation_cost_choices.iter())
            .filter(|(part, _)| {
                matches!(
                    part,
                    CostPart::Sacrifice(_)
                        | CostPart::SacrificeX(_)
                        | CostPart::ExilePermanent(_)
                        | CostPart::ReturnToHand(_)
                        | CostPart::ReturnUnblockedAttacker
                        | CostPart::Forage
                        | CostPart::CraftMaterials { .. }
                )
            })
            .flat_map(|(_, ans)| ans.iter().copied())
            .filter(|&id| {
                self.state
                    .object(id)
                    .is_some_and(|o| o.zone == crate::zone::Zone::Battlefield)
            })
            .collect();
        let counter_ctx = self.ability_rule_context(source, ability_index);
        loop {
            if let Some(chosen_obj) = self.activation_pending_counter_object {
                let kinds = cost_wizard::counter_remove::valid_kinds_for_chosen_object(
                    &self.state,
                    player,
                    counter_ctx,
                    (priced_cost, settled_x),
                    &excluded_for_counters,
                    &self.activation_counter_removals,
                    chosen_obj,
                );
                match kinds.as_slice() {
                    [] => {
                        self.activation_cost_choices.clear();
                        self.activation_counter_removals.clear();
                        self.activation_pending_counter_object = None;
                        self.activation_x = None;
                        return Err(EngineError::IllegalAction("nothing can pay this cost"));
                    }
                    [only] => {
                        self.activation_pending_counter_object = None;
                        self.activation_counter_removals.push((chosen_obj, *only));
                        continue;
                    }
                    _ => {
                        self.pending_plan = Some(PlanKind::PayActivationCounterKind {
                            source,
                            ability_index,
                            targets,
                            target_players: chosen_players,
                        });
                        self.pending = Pending::ChooseCastMode {
                            player,
                            object: chosen_obj,
                            options: kinds
                                .into_iter()
                                .enumerate()
                                .map(|(index, ck)| crate::choice::CastModeDesc {
                                    index: u32::try_from(index).unwrap_or(u32::MAX),
                                    kind: crate::choice::CastModeKind::Counter(ck),
                                    cost: baylee_core::mana::ManaCost::ZERO,
                                })
                                .collect(),
                        };
                        self.awaiting_answer = true;
                        return Ok(());
                    }
                }
            }
            match cost_wizard::counter_remove::next_counter_step(
                &self.state,
                player,
                counter_ctx,
                priced_cost,
                settled_x,
                &excluded_for_counters,
                &self.activation_counter_removals,
            ) {
                cost_wizard::counter_remove::CounterStep::Complete => break,
                cost_wizard::counter_remove::CounterStep::Impossible => {
                    self.activation_cost_choices.clear();
                    self.activation_counter_removals.clear();
                    self.activation_pending_counter_object = None;
                    self.activation_x = None;
                    return Err(EngineError::IllegalAction("nothing can pay this cost"));
                }
                cost_wizard::counter_remove::CounterStep::AutoPick(obj, ck) => {
                    self.activation_counter_removals.push((obj, ck));
                }
                cost_wizard::counter_remove::CounterStep::AskKind { object, .. } => {
                    self.activation_pending_counter_object = Some(object);
                }
                cost_wizard::counter_remove::CounterStep::AskObject { options } => {
                    self.pending_plan = Some(PlanKind::PayActivationCounterObject {
                        source,
                        ability_index,
                        targets,
                        target_players: chosen_players,
                    });
                    self.pending = Pending::ChooseCards {
                        player,
                        options,
                        min: 1,
                        max: 1,
                        prompt: crate::choice::ChoicePrompt::CostRemoveCounter,
                        total: None,
                    };
                    self.awaiting_answer = true;
                    return Ok(());
                }
            }
        }
        if !had_locked_price {
            let wb_tapped: u32 = cost_wizard::asking_parts(cost.parts.as_slice())
                .zip(self.activation_cost_choices.iter())
                .filter(|(p, _)| matches!(p, CostPart::Waterbend(_) | CostPart::WaterbendX))
                .map(|(_, chosen)| u32::try_from(chosen.len()).unwrap_or(u32::MAX))
                .fold(0_u32, u32::saturating_add);
            if wb_tapped > 0 {
                cost.mana = cost.mana.with_less_generic(wb_tapped);
            }
        }
        if !self.can_pay_activation_price(
            player,
            source,
            &cost.with_mana(cost.mana.with_x(self.activation_x.unwrap_or(0))),
        ) {
            self.activation_target_players = chosen_players;
            return self.open_activation_payment(
                player,
                source,
                ability_index,
                targets,
                (
                    cost.with_mana(cost.mana.with_x(self.activation_x.unwrap_or(0))),
                    fixed_mana_cost,
                    additional_life,
                ),
            );
        }
        // A commander the cost would return to its owner's hand: the owner
        // says, before anything is paid, whether it goes to the command
        // zone instead (CR 903.9b), one commander at a time, and the answer
        // waits in `commander_redirect` for the payment's move to spend.
        // Asked here, once the price is known to be payable, so nothing
        // stands in `commander_redirect` across a mana window.
        if let Some((owner, card, to_library)) =
            self.cost_commander_to_ask(source, cost.parts.as_slice())
        {
            self.pending = self
                .state
                .commander_replace_question(owner, card, to_library);
            self.pending_plan = Some(PlanKind::ActivationCommander {
                activator: player,
                source,
                ability_index,
                targets,
                target_players: chosen_players,
                locked_price: had_locked_price
                    .then(|| (cost.clone(), fixed_mana_cost, additional_life)),
                card,
            });
            self.awaiting_answer = true;
            return Ok(());
        }
        let answers = std::mem::take(&mut self.activation_cost_choices);
        let counter_removals = std::mem::take(&mut self.activation_counter_removals);
        let division = std::mem::take(&mut self.activation_division);
        self.activation_pending_counter_object = None;
        // Taken rather than read, for `activation_cost_choices`' reason one
        // line up: the number belongs to this activation and to no other.
        let x = self.activation_x.take().unwrap_or(0);
        self.activation_targets_answered = false;
        self.activation_phyrexian.clear();
        self.activation_either_branches.clear();
        let activated_source_version = self.state.object(source).map(|o| o.version);
        let activated_text = granted.map_or_else(
            || {
                self.activating_abilities.as_ref().map_or(
                    self.state.ability_text(source, ability_index),
                    |(_, list)| list.base_text(ability_index as usize),
                )
            },
            |grant| grant.text,
        );
        let circled_colors = if granted.is_some() {
            // An ability-only grant does not copy the donor's deck-building choices.
            baylee_core::color::ColorSet::EMPTY
        } else {
            self.activating_abilities.as_ref().map_or_else(
                || {
                    self.state
                        .printed_ability_list(source)
                        .map_or(baylee_core::color::ColorSet::EMPTY, |list| {
                            list.circled_colors(ability_index as usize)
                        })
                },
                |(_, list)| list.circled_colors(ability_index as usize),
            )
        };
        let acquisition = granted
            .and_then(|grant| grant.acquisition)
            .unwrap_or_else(|| {
                self.activating_abilities.as_ref().map_or_else(
                    || {
                        self.state
                            .object(source)
                            .map_or(0, GameObject::rules_acquisition)
                    },
                    |(_, list)| list.acquisition,
                )
            });
        // What the source is attached to as it is activated: a cost that
        // sacrifices it (Thrull Retainer) moves it before the ability is on
        // the stack to remember it (CR 113.7a, CR 608.2h).
        let activated_source_attachment = self
            .state
            .object(source)
            .filter(|o| o.zone == crate::zone::Zone::Battlefield)
            .and_then(|o| o.attached_to)
            .and_then(|host| self.state.object(host).map(|h| (host, h.version)));
        let completion = super::payment::ActivationCompletion {
            player,
            source,
            ability_index,
            targets,
            chosen_players,
            division,
            cost: cost.clone(),
            x,
            fixed_mana_cost,
            activation_life,
            activated_source_version,
            activated_source_attachment,
            activated_text,
            circled_colors,
            acquisition,
            cycling,
            limit,
            effects,
            mana_ability,
            granted,
            third,
            second,
            first,
            mode_index: self.activation_mode.take().map(|mode| mode.mode),
        };
        let mut work = super::payment::CostPayment::new(
            &self.state,
            player,
            source,
            cost,
            answers,
            counter_removals,
            x,
        );
        if !self.begin_cost_payment(&mut work)? {
            self.activation_payment = Some(super::payment::ActivationPayment::new(
                super::payment::ActivationPaymentKind::Ordinary(Box::new(
                    super::payment::OrdinaryPayment { work, completion },
                )),
            ));
            self.offer_counter_order();
            return Ok(());
        }
        self.complete_paid_activation(completion, work.paid);
        Ok(())
    }

    /// Lets go of what an activation captured for its push: the source's
    /// ability list ([`Engine::activating_abilities`]) and a granted
    /// ability's definition (`activating_grant`).
    ///
    /// The push takes them; this is for the two other ways an activation
    /// ends. A mana ability goes on no stack and resolves at once
    /// (CR 605.3b), and an activation refused after an answer is reversed
    /// (`reverse_activation`). Left standing, the capture outlived its
    /// activation: the settled priority after it was refused a fork as an
    /// activation in progress, and the next reads of the same source (a
    /// trigger's push, the offer's words and walls for its activated
    /// abilities) took the list as it was then rather than as it is.
    ///
    /// [`Engine::activating_abilities`]: crate::engine::Engine
    pub(in crate::engine) fn release_activation_capture(&mut self) {
        #[cfg(test)]
        if super::KEEP_STALE_CAPTURE.with(std::cell::Cell::get) {
            return;
        }
        self.activating_abilities = None;
        self.activating_grant = None;
    }

    /// Lets go of the activator and the seats its target question named
    /// (`activation_target_choice`), once a loyalty ability is on the stack.
    ///
    /// `complete_paid_activation` does the same at its end for every other
    /// activation. The loyalty path finishes in its own function, which
    /// pushed the ability and kept the activator: the field is in the
    /// snapshot hash, so every hash after a planeswalker's ability carried
    /// it until the next activation was pressed, and the fork refused every
    /// position in between as an activation in progress.
    pub(in crate::engine) fn release_target_choice(&mut self) {
        #[cfg(test)]
        if super::KEEP_STALE_TARGET_CHOICE.with(std::cell::Cell::get) {
            return;
        }
        self.activation_target_choice = super::super::targeting::ActivationTargetChoice::default();
    }

    pub(super) fn record_activated_ability_this_turn(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        version: u32,
        ability: Option<ObjectId>,
    ) {
        if !self.state.per_turn.activated_abilities_this_turn.tracked {
            return;
        }
        let Some(src_obj) = self.state.object(source) else {
            return;
        };
        let mut snap = src_obj.clone();
        snap.base = std::sync::Arc::new(src_obj.characteristics().clone());
        snap.cache.clear();
        let target_ids: Vec<ObjectId> = ability
            .and_then(|id| self.state.object(id))
            .map_or_default(|o| {
                o.targets
                    .iter()
                    .chain(o.second_targets().iter())
                    .chain(o.third_targets().iter())
                    .copied()
                    .collect()
            });
        let target_snapshots = target_ids
            .into_iter()
            .filter_map(|tid| {
                let t_obj = self.state.object(tid)?;
                let mut t_snap = t_obj.clone();
                t_snap.base = std::sync::Arc::new(t_obj.characteristics().clone());
                t_snap.cache.clear();
                Some(std::sync::Arc::new(t_snap))
            })
            .collect();
        let rec = crate::state::per_turn::ActivatedAbilityRecord {
            activator: player,
            source: baylee_core::ids::DamageSourceRef {
                object: source,
                version,
            },
            snapshot: std::sync::Arc::new(snap),
            target_snapshots,
        };
        self.state
            .per_turn
            .activated_abilities_this_turn
            .items
            .push(rec);
    }

    /// Remembers that `player` activated an ability of its keyword, for a game
    /// with a card that asks for the first of them in a turn. Read off the list
    /// captured before the cost was paid, since paying it may have moved the
    /// source.
    pub(super) fn note_keyword_activation(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        ability_index: u32,
        granted: Option<&crate::effects::GrantedAbility>,
    ) {
        use baylee_cards_dsl::ActivatedAbilityKind as Kind;
        if !self.state.per_turn.keyword_activations.tracked {
            return;
        }
        let ability = match granted {
            Some(granted) => Some(granted.definition),
            None => self
                .activating_abilities
                .as_ref()
                .filter(|(id, _)| *id == source)
                .and_then(|(_, list)| list.abilities.get(ability_index as usize).copied()),
        };
        let kinds = [Kind::Equip, Kind::Crew, Kind::Cycling, Kind::PowerUp];
        let Some(kind) = ability.and_then(|a| kinds.into_iter().find(|kind| kind.names(&a))) else {
            return;
        };
        if !self.state.per_turn.keyword_activated(player, kind) {
            self.state
                .per_turn
                .keyword_activations
                .items
                .push(crate::state::per_turn::KeywordActivated { player, kind });
        }
    }

    pub(super) fn record_activation(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        version: Option<u32>,
        cost: &ActivationPrice,
        ability: Option<ObjectId>,
    ) {
        let ver = version.expect("activated source identity");
        self.record_activated_ability_this_turn(player, source, ver, ability);
        self.state.journal.record(GameEvent::AbilityActivated {
            source: baylee_core::ids::DamageSourceRef {
                object: source,
                version: version.expect("activated source identity"),
            },
            ability: ability.and_then(|id| self.state.source_identity(id)),
            player,
            tap_cost: cost.parts.contains(&baylee_cards_dsl::CostPart::TapSelf),
            mana_ability: ability.is_none(),
            loyalty: false,
        });
        // Capture before an immediate mana instruction changes its observers.
        self.capture_cost_triggers();
    }
}
