//! Resolving the top of the stack, and finishing a resolution.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::choice::SpellEnding;

/// What CR 608.2b's re-check found about the object on top of the stack.
///
/// Three answers and not two, because "no legal target left" and "this was
/// never a targeted spell" have to be told apart: the first removes the
/// spell from the stack and the second is most of the stack.
pub(super) enum TargetLegality {
    /// Nothing to ask. The object specifies no targets, or the targets it
    /// specifies are not ones a player chose.
    NotAsked,
    /// At least one chosen target is still legal, and these are the ones
    /// that are. CR 608.2b: the spell resolves, and "the spell or ability
    /// won't do anything to an illegal target".
    Kept {
        /// The chosen objects that are still legal targets.
        objects: SmallVec<[ObjectId; 2]>,
        /// The chosen players that still are.
        players: SeatSet,
        /// The objects chosen for the second instance of the word that
        /// still are — a list of its own, narrowed by its own requirement.
        second: SmallVec<[ObjectId; 1]>,
        second_players: SeatSet,
        /// Narrowed targets for third and subsequent target instances.
        extra: Vec<(SmallVec<[ObjectId; 2]>, SeatSet)>,
    },
    /// Every chosen target is now illegal: it does not resolve.
    AllIllegal,
}

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// What the object on top of the stack is allowed to target.
    ///
    /// One arm list for a question that is asked twice — CR 608.2b's
    /// re-check below, and `Resolution::targeted`, which is what tells
    /// `Filter::This` apart from itself. It was written out once before and
    /// the second copy would have been the third: `AbilityDef::Activated`
    /// and `AbilityDef::ActivatedConditional` are twins that six readers
    /// across this workspace have already matched one of and not the other.
    ///
    /// A spell carries its requirement on the object instead of in the card:
    /// the cast wizard writes `target_req` there so a copy can be retargeted
    /// without a lookup (CR 707.10c), and this is a second reader with the
    /// same reason — by resolution the mode, the face and the copy status
    /// have all been settled and the object is where they were settled.
    pub(super) fn stack_target_req(&self, on_stack: ObjectId) -> Option<TargetReq> {
        let obj = self.state.object(on_stack)?;
        if obj.target_req().is_some() || obj.kind != ObjectKind::AbilityOnStack {
            return obj.target_req();
        }
        let loc = obj.ability?;
        if loc.index == AbilityRef::SYNTHETIC || crate::choice::granted_slot(loc.index).is_some() {
            // A synthetic trigger prints nothing to read a requirement off,
            // so it carries one on its object when it has one: a granted
            // triggered ability's target, or a reflexive one's. Prowess and
            // ward carry none and answer `None`, as before. Answering `None`
            // for all of them meant CR 608.2b never re-checked a synthetic
            // target. Eden's reflexive ability returned a card that had been
            // exiled in response, from exile to hand.
            return obj.target_req();
        }
        let abilities = obj.own_abilities.as_ref().map_or_else(
            || {
                self.state
                    .object(loc.source)
                    .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                        o.printed_abilities(&self.lookup)
                    })
            },
            crate::copiable_abilities::AbilityDefs::from,
        );
        crate::object::ability_target_req(abilities, loc.index, obj.announced_modes())
    }

    /// Whether the triggered ability `on_stack` prints "this ability still
    /// resolves if its target becomes illegal" (Gilded Drake), read off the
    /// list it was put on the stack with, as its requirement is.
    fn resolves_if_targets_illegal(&self, on_stack: ObjectId) -> bool {
        let Some(obj) = self.state.object(on_stack) else {
            return false;
        };
        let Some(loc) = obj.ability else {
            return false;
        };
        if obj.kind != ObjectKind::AbilityOnStack || loc.index == AbilityRef::SYNTHETIC {
            return false;
        }
        let abilities = obj.own_abilities.as_ref().map_or_else(
            || {
                self.state
                    .object(loc.source)
                    .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                        o.printed_abilities(&self.lookup)
                    })
            },
            crate::copiable_abilities::AbilityDefs::from,
        );
        matches!(
            abilities.get(loc.index as usize),
            Some(baylee_cards_dsl::AbilityDef::Triggered {
                resolves_if_targets_illegal: true,
                ..
            })
        )
    }

    /// The damage or counters a triggered ability on the stack divides as its
    /// controller chooses (`CR 601.2d`), read off the list it was put on the
    /// stack with. A reflexive or delayed trigger has that list beside it.
    pub(in crate::engine) fn stack_divided_spec(
        &self,
        on_stack: ObjectId,
    ) -> Option<crate::engine::division::StackDivision> {
        let obj = self.state.object(on_stack)?;
        let loc = obj.ability?;
        if obj.kind != ObjectKind::AbilityOnStack {
            return None;
        }
        let abilities = obj.own_abilities.as_ref().map_or_else(
            || {
                self.state
                    .object(loc.source)
                    .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                        o.printed_abilities(&self.lookup)
                    })
            },
            crate::copiable_abilities::AbilityDefs::from,
        );
        let runtime = loc.index == AbilityRef::SYNTHETIC;
        let effects = if runtime {
            *self.synthetic_fx.get(&on_stack)?
        } else {
            let AbilityDef::Triggered { effects, .. } = abilities.get(loc.index as usize)? else {
                return None;
            };
            *effects
        };
        let source_version = obj.riders.iter().find_map(|r| match *r {
            crate::object::Rider::AbilitySourceVersion(v) => Some(v),
            _ => None,
        });
        let context = crate::text_changes::RuleContext {
            source: loc.source,
            text: if obj.own_abilities.is_some() && !runtime {
                abilities.base_text(loc.index as usize)
            } else {
                crate::text_changes::TextChangeMap::IDENTITY
            },
            resolved_name: None,
            resolved_subtype: None,
            reference: obj.event_object,
            event_mana_value: obj.riders.iter().find_map(|r| match *r {
                crate::object::Rider::EventManaValue(value) => Some(value),
                _ => None,
            }),
            event_amount: None,
        };
        crate::engine::division::StackDivision::of(
            effects,
            &self.state,
            obj.controller,
            context,
            source_version,
            obj.x_value,
        )
    }

    pub(in crate::engine) fn stack_divided_amount(&self, on_stack: ObjectId) -> Option<u32> {
        self.stack_divided_spec(on_stack)
            .map(|division| division.total)
    }

    /// What the top of the stack may target with its **second** instance of
    /// the word "target", read from the same places [`Self::stack_target_req`]
    /// reads the first: the spell's own object, or the ability's definition.
    ///
    /// Two arms and not the whole list, because only two shapes can say it —
    /// [`AbilityDef::Spell`] through the object and the activated twins here.
    /// Both twins, for the reason `stack_target_req` gives.
    pub(in crate::engine) fn stack_second_target_req(
        &self,
        on_stack: ObjectId,
    ) -> Option<TargetReq> {
        let obj = self.state.object(on_stack)?;
        // A requirement written on the object wins: the cast wizard writes a
        // spell's, and a trigger's is written bound to the player its first
        // instance named (`Engine::ask_trigger_second_target`), which is the
        // question its re-check has to ask again.
        if obj.kind != ObjectKind::AbilityOnStack || obj.second_target_req().is_some() {
            return obj.second_target_req();
        }
        let loc = obj.ability?;
        if loc.index == AbilityRef::SYNTHETIC || crate::choice::granted_slot(loc.index).is_some() {
            return None;
        }
        let abilities = obj.own_abilities.as_ref().map_or_else(
            || {
                self.state
                    .object(loc.source)
                    .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                        o.printed_abilities(&self.lookup)
                    })
            },
            crate::copiable_abilities::AbilityDefs::from,
        );
        crate::object::ability_second_target_req(abilities, loc.index, obj.announced_modes())
    }

    pub(in crate::engine) fn stack_third_target_req(
        &self,
        on_stack: ObjectId,
    ) -> Option<TargetReq> {
        let obj = self.state.object(on_stack)?;
        if obj.kind != ObjectKind::AbilityOnStack || obj.third_target_req().is_some() {
            return obj.third_target_req();
        }
        let loc = obj.ability?;
        if loc.index == AbilityRef::SYNTHETIC || crate::choice::granted_slot(loc.index).is_some() {
            return None;
        }
        let abilities = obj.own_abilities.as_ref().map_or_else(
            || {
                self.state
                    .object(loc.source)
                    .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                        o.printed_abilities(&self.lookup)
                    })
            },
            crate::copiable_abilities::AbilityDefs::from,
        );
        crate::object::ability_third_target_req(abilities, loc.index, obj.announced_modes())
    }

    /// CR 608.2b, asked of the top of the stack as it begins to resolve.
    ///
    /// > If the spell or ability specifies targets, it checks whether the
    /// > targets are still legal. […] If all its targets, for every instance
    /// > of the word "target," are now illegal, the spell or ability doesn't
    /// > resolve.
    ///
    /// Each instance is re-checked by [`Self::instance_legality`], which
    /// says how; this is where the instances are put back together.
    ///
    /// CR 400.7: each announced slot names an incarnation, not the arena
    /// handle of a card which may since have left and returned.
    #[allow(clippy::type_complexity)]
    fn check_extra_target_legality(
        &self,
        obj: &crate::object::GameObject,
        modal_clauses: Option<&[(usize, bool, TargetReq)]>,
    ) -> Vec<Option<(SmallVec<[ObjectId; 2]>, SeatSet)>> {
        obj.extra_target_instances()
            .iter()
            .enumerate()
            .map(|(group_idx, inst)| {
                let prev_ref = match modal_clauses {
                    Some(c) => c
                        .get(2 + group_idx)
                        .is_some_and(|&(_, is_sec, _)| is_sec)
                        .then(|| {
                            if group_idx == 0 {
                                self.state.recorded_target_reference(obj.id, true, 0)
                            } else {
                                self.state.recorded_extra_target_reference(
                                    obj.id,
                                    u32::try_from(group_idx - 1).expect("extra target group"),
                                    0,
                                )
                            }
                        })
                        .flatten(),
                    None => self
                        .state
                        .recorded_target_reference(obj.id, true, 0)
                        .or_else(|| self.state.recorded_target_reference(obj.id, false, 0)),
                };
                self.extra_instance_legality(obj, group_idx, inst, prev_ref)
            })
            .collect()
    }

    fn target_legality(&self, on_stack: ObjectId) -> TargetLegality {
        let Some(obj) = self.state.object(on_stack) else {
            return TargetLegality::NotAsked;
        };
        let modal_clauses = self.extended_stack_clauses(obj).or_else(|| {
            if let Some(packed) = obj.repeated_modes() {
                obj.card.and_then(|c| self.lookup.card(c.index)).map(|def| {
                    crate::casting::repeated_modal_target_clauses(
                        def.abilities_for_face(obj.face_index as usize),
                        packed,
                    )
                    .into_vec()
                })
            } else if obj.modes != 0 {
                obj.card.and_then(|c| self.lookup.card(c.index)).map(|def| {
                    crate::casting::modal_target_clauses(
                        def.abilities_for_face(obj.face_index as usize),
                        obj.modes,
                    )
                    .into_vec()
                })
            } else {
                None
            }
        });
        let first_ref = match &modal_clauses {
            Some(clauses) => clauses
                .get(1)
                .is_some_and(|&(_, is_sec, _)| is_sec)
                .then(|| self.state.recorded_target_reference(obj.id, true, 0))
                .flatten(),
            None => self.state.recorded_target_reference(obj.id, true, 0),
        };
        let first = self
            .stack_target_req(on_stack)
            .and_then(|req| self.instance_legality(obj, req, &obj.targets, true, first_ref));
        let second_ref = match &modal_clauses {
            Some(clauses) => clauses
                .get(1)
                .is_some_and(|&(_, is_sec, _)| is_sec)
                .then(|| self.state.recorded_target_reference(obj.id, false, 0))
                .flatten(),
            None => self.state.recorded_target_reference(obj.id, false, 0),
        };
        let second = self.stack_second_target_req(on_stack).and_then(|req| {
            self.instance_legality(obj, req, obj.second_targets(), false, second_ref)
        });
        let extra_checked = self.check_extra_target_legality(obj, modal_clauses.as_deref());
        if first.is_none() && second.is_none() && extra_checked.iter().all(Option::is_none) {
            return TargetLegality::NotAsked;
        }
        let lost = |kept: &Option<(SmallVec<[ObjectId; 2]>, SeatSet)>| {
            kept.as_ref()
                .is_none_or(|(objects, players)| objects.is_empty() && players.is_empty())
        };
        if lost(&first) && lost(&second) && extra_checked.iter().all(lost) {
            // Gilded Drake prints its own exception to CR 608.2b: it
            // resolves with nothing to aim at, and its effects do what
            // they do with no target.
            if self.resolves_if_targets_illegal(on_stack) {
                return TargetLegality::Kept {
                    objects: SmallVec::new(),
                    players: SeatSet::new(),
                    second: SmallVec::new(),
                    second_players: SeatSet::new(),
                    extra: obj
                        .extra_target_instances()
                        .iter()
                        .map(|_| (SmallVec::new(), SeatSet::new()))
                        .collect(),
                };
            }
            return TargetLegality::AllIllegal;
        }
        // An instance that was not asked keeps what it holds.
        let (objects, players) = first.unwrap_or_else(|| (obj.targets.clone(), obj.target_players));
        let (second, second_players) = second.map_or_else(
            || {
                (
                    SmallVec::from_slice(obj.second_targets()),
                    obj.second_target_players(),
                )
            },
            |(objects, players)| (objects.into_iter().collect(), players),
        );
        let extra = extra_checked
            .into_iter()
            .enumerate()
            .map(|(i, opt)| {
                opt.unwrap_or_else(|| {
                    let inst = &obj.extra_target_instances()[i];
                    (inst.targets.clone(), inst.players)
                })
            })
            .collect();
        TargetLegality::Kept {
            objects,
            players,
            second,
            second_players,
            extra,
        }
    }

    /// One instance of the word "target", re-checked: what it chose that is
    /// still legal, or `None` when there is nothing of it to ask.
    fn instance_legality(
        &self,
        obj: &crate::object::GameObject,
        req: TargetReq,
        chosen: &[ObjectId],
        players: bool,
        reference: Option<baylee_core::ids::DamageSourceRef>,
    ) -> Option<(SmallVec<[ObjectId; 2]>, SeatSet)> {
        // Event objects and context-player relations are implicit. An explicit
        // self-target requirement chooses a player and must be rechecked;
        // untargeted self-effects carry no requirement through this path.
        if matches!(req.spec, TargetSpec::EventObject)
            || matches!(req.spec, TargetSpec::Player(rel) if rel != baylee_cards_dsl::PlayerRel::You)
        {
            return None;
        }
        // Only player-target specs read the chosen-player fields.
        let chosen_players = if players {
            eval::targeted_players(obj, &req.spec)
        } else {
            obj.second_target_players()
        };
        if chosen.is_empty() && chosen_players.is_empty() {
            return None;
        }
        let (legal_objects, legal_players) =
            eval::stack_target_options_relative(&self.state, obj, &req.spec, reference);
        let group_u8 = u8::from(!players);
        let one_per_player = req.constraint()
            == Some(baylee_cards_dsl::TargetConstraint::OnePerPlayer)
            || self
                .state
                .recorded_one_per_player_group(obj.id, group_u8, 0)
                .is_some();
        let mut seen_groups: SmallVec<[PlayerId; 4]> = SmallVec::new();
        let mut objects: SmallVec<[ObjectId; 2]> = chosen
            .iter()
            .enumerate()
            .filter_map(|(index, &id)| {
                let slot = u32::try_from(index).expect("target slot");
                let announced = self.state.recorded_target_reference(obj.id, !players, slot);
                let ok = legal_objects.contains(&id)
                    && announced.is_some()
                    && announced == self.state.source_identity(id);
                if !ok {
                    return None;
                }
                if one_per_player {
                    let current_group = eval::same_controller_group(&self.state, id)?;
                    if let Some(expected) = self
                        .state
                        .recorded_one_per_player_group(obj.id, group_u8, slot)
                        && current_group != expected
                    {
                        return None;
                    }
                    if seen_groups.contains(&current_group) {
                        return None;
                    }
                    seen_groups.push(current_group);
                }
                Some(id)
            })
            .collect();
        if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController)
            && objects.len() > 1
        {
            let anchor = eval::same_controller_group(&self.state, objects[0]);
            objects.retain(|id| eval::same_controller_group(&self.state, *id) == anchor);
        }
        if !eval::target_total::kept(&self.state, obj, req, &objects) {
            objects.clear();
        }
        if let Some(relation) = eval::related::relation(req) {
            let announced: SmallVec<[_; 4]> = (0..chosen.len())
                .filter_map(|slot| {
                    let slot = u32::try_from(slot).expect("target slot");
                    self.state.recorded_target_reference(obj.id, !players, slot)
                })
                .collect();
            eval::related::keep(&self.state, relation, &announced, &mut objects);
        }
        let distinct_prior = !players
            && req.constraint()
                == Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups);
        let first_players = if distinct_prior {
            eval::first_target_players(obj)
        } else {
            SeatSet::new()
        };
        let mut kept = SeatSet::new();
        for player in chosen_players.iter() {
            if legal_players.contains(&player) && !first_players.contains(player) {
                kept.insert(player);
            }
        }
        if distinct_prior {
            objects.retain(|id| {
                let cur = self.state.source_identity(*id);
                !(0..obj.targets.len()).any(|i| {
                    let slot = u32::try_from(i).expect("target slot");
                    self.state.recorded_target_reference(obj.id, false, slot) == cur
                })
            });
        }
        Some((objects, kept))
    }

    #[allow(clippy::too_many_lines)]
    fn extra_instance_legality(
        &self,
        obj: &crate::object::GameObject,
        group_idx: usize,
        inst: &crate::object::ExtraTargetInstance,
        reference: Option<baylee_core::ids::DamageSourceRef>,
    ) -> Option<(SmallVec<[ObjectId; 2]>, SeatSet)> {
        let req = inst.req.or_else(|| {
            (group_idx == 0)
                .then(|| self.stack_third_target_req(obj.id))
                .flatten()
        })?;
        if matches!(req.spec, TargetSpec::EventObject)
            || matches!(req.spec, TargetSpec::Player(rel) if rel != baylee_cards_dsl::PlayerRel::You)
        {
            return None;
        }
        if inst.targets.is_empty() && inst.players.is_empty() {
            return None;
        }
        let group = u32::try_from(group_idx).expect("extra target group");
        let group_u8 = u8::try_from(2 + group_idx).expect("extra target group");
        let one_per_player = req.constraint()
            == Some(baylee_cards_dsl::TargetConstraint::OnePerPlayer)
            || self
                .state
                .recorded_one_per_player_group(obj.id, group_u8, 0)
                .is_some();
        let (legal_objects, legal_players) =
            eval::stack_target_options_relative(&self.state, obj, &req.spec, reference);
        let mut seen_groups: SmallVec<[PlayerId; 4]> = SmallVec::new();
        let mut objects: SmallVec<[ObjectId; 2]> = inst
            .targets
            .iter()
            .enumerate()
            .filter_map(|(index, &id)| {
                let slot = u32::try_from(index).expect("target slot");
                let announced = self
                    .state
                    .recorded_extra_target_reference(obj.id, group, slot);
                let ok = legal_objects.contains(&id)
                    && announced.is_some()
                    && announced == self.state.source_identity(id);
                if !ok {
                    return None;
                }
                if one_per_player {
                    let current_group = eval::same_controller_group(&self.state, id)?;
                    if let Some(expected) = self
                        .state
                        .recorded_one_per_player_group(obj.id, group_u8, slot)
                        && current_group != expected
                    {
                        return None;
                    }
                    if seen_groups.contains(&current_group) {
                        return None;
                    }
                    seen_groups.push(current_group);
                }
                Some(id)
            })
            .collect();
        if req.constraint() == Some(baylee_cards_dsl::TargetConstraint::SameController)
            && objects.len() > 1
        {
            let anchor = eval::same_controller_group(&self.state, objects[0]);
            objects.retain(|id| eval::same_controller_group(&self.state, *id) == anchor);
        }
        if !eval::target_total::kept(&self.state, obj, req, &objects) {
            objects.clear();
        }
        if let Some(relation) = eval::related::relation(req) {
            let announced: SmallVec<[_; 4]> = (0..inst.targets.len())
                .filter_map(|slot| {
                    let slot = u32::try_from(slot).expect("target slot");
                    self.state
                        .recorded_extra_target_reference(obj.id, group, slot)
                })
                .collect();
            eval::related::keep(&self.state, relation, &announced, &mut objects);
        }
        let distinct_prior = req.constraint()
            == Some(baylee_cards_dsl::TargetConstraint::DistinctFromPriorTargetGroups);
        let prior_players = if distinct_prior {
            let mut prior = eval::first_target_players(obj);
            for p in obj.second_target_players().iter() {
                prior.insert(p);
            }
            for earlier in obj.extra_target_instances().iter().take(group_idx) {
                for p in earlier.players.iter() {
                    prior.insert(p);
                }
            }
            prior
        } else {
            SeatSet::new()
        };
        let mut kept = SeatSet::new();
        for player in inst.players.iter() {
            if legal_players.contains(&player) && !prior_players.contains(player) {
                kept.insert(player);
            }
        }
        if distinct_prior {
            objects.retain(|id| {
                let cur = self.state.source_identity(*id);
                let in_first = (0..obj.targets.len()).any(|i| {
                    self.state.recorded_target_reference(
                        obj.id,
                        false,
                        u32::try_from(i).expect("slot"),
                    ) == cur
                });
                let in_second = (0..obj.second_targets().len()).any(|i| {
                    self.state.recorded_target_reference(
                        obj.id,
                        true,
                        u32::try_from(i).expect("slot"),
                    ) == cur
                });
                let in_extra = (0..group_idx).any(|g| {
                    let g_u32 = u32::try_from(g).expect("group");
                    (0..obj.extra_target_instances()[g].targets.len()).any(|i| {
                        self.state.recorded_extra_target_reference(
                            obj.id,
                            g_u32,
                            u32::try_from(i).expect("slot"),
                        ) == cur
                    })
                });
                !in_first && !in_second && !in_extra
            });
        }
        Some((objects, kept))
    }

    /// CR 608.2b's removal: off the stack, without having resolved.
    ///
    /// **Not [`Self::finalize_spell`]**, which is the path a spell that *did*
    /// resolve takes and owes two riders this one does not. Rebound exiles a
    /// spell "as it resolves" (CR 702.88) and an Adventure likewise
    /// (CR 716.3d); a spell that never resolved has done neither, and
    /// borrowing that function would have given a fizzled Ephemerate its
    /// rebound. Flashback is the rider that *does* apply, because CR 702.34a
    /// exiles the card "any time it would leave the stack" rather than on
    /// resolution.
    fn leave_stack_without_resolving(&mut self, top: ObjectId) {
        let Some(obj) = self.state.object(top) else {
            return;
        };
        if obj.kind == ObjectKind::AbilityOnStack {
            // An ability ceases to exist rather than going anywhere
            // (CR 608.2n) — the same removal CR 603.4's arm above makes.
            self.state.miracle_trigger_leaves(top);
            self.state.zones.remove(top, ZoneLocation::Stack);
            self.state.remember_damage_source(top);
            let _ = self.state.arena.remove(top);
            return;
        }
        let owner = obj.owner;
        let flashback = obj.riders.contains(&crate::object::Rider::Flashback);
        if let Some(obj) = self.state.object_mut(top) {
            obj.kind = ObjectKind::Card;
        }
        let destination = if flashback {
            ZoneLocation::Exile(owner)
        } else {
            ZoneLocation::Graveyard(owner)
        };
        // `Cause::Spell` and not `Cause::Effect`: nothing's effect moved this
        // card. It is the same clause's other half — CR 608.2n puts a
        // resolved spell in its owner's graveyard and `finalize_spell` calls
        // that `Cause::Spell` — arriving by the door one sentence earlier.
        let _ = self
            .state
            .move_object(top, destination, ZonePosition::Top, Cause::Spell);
    }

    /// Removes an optional trigger whose empty target answer makes the whole
    /// ability a no-op. The answer is proved, not inferred from effect names:
    /// the same resolution runs on a clone, and only a completed resolution
    /// with an unchanged state hash and no journal entry permits the real
    /// stack object to go.
    /// A follow-up choice or any untargeted effect keeps the ability.
    #[allow(clippy::too_many_lines)] // the probe mirrors the ordinary resolution context
    pub(crate) fn discard_empty_trigger_without_effect(&mut self, top: ObjectId) -> bool {
        if !self.house_rules.auto_discard_empty_optional_triggers {
            return false;
        }
        let Some(obj) = self.state.object(top).cloned() else {
            return false;
        };
        if obj.kind != ObjectKind::AbilityOnStack
            || !obj.targets.is_empty()
            || !obj.target_players.is_empty()
            || !obj.second_targets().is_empty()
            || !obj.second_target_players().is_empty()
            || !obj.third_targets().is_empty()
            || !obj.third_target_players().is_empty()
        {
            return false;
        }
        let Some(req) = self.stack_target_req(top) else {
            return false;
        };
        if req.min != 0
            || self.stack_second_target_req(top).is_some()
            || self.stack_third_target_req(top).is_some()
            || self.stack_divided_amount(top).is_some()
        {
            return false;
        }
        let Some(loc) = obj.ability else {
            return false;
        };
        let runtime_body = loc.index == baylee_core::ids::AbilityRef::SYNTHETIC
            || crate::choice::granted_slot(loc.index).is_some();
        let effects = if runtime_body {
            let Some(effects) = self.synthetic_fx.get(&top).copied().or_else(|| {
                crate::effects::granted_definition(&self.state, loc.index)
                    .map(|granted| granted.effects)
            }) else {
                return false;
            };
            effects
        } else {
            let abilities = obj.own_abilities.as_ref().map_or_else(
                || {
                    self.state
                        .object(loc.source)
                        .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                            o.printed_abilities(&self.lookup)
                        })
                },
                crate::copiable_abilities::AbilityDefs::from,
            );
            match abilities.get(loc.index as usize) {
                Some(
                    AbilityDef::Triggered { effects, .. } | AbilityDef::SagaChapter { effects, .. },
                ) => *effects,
                Some(AbilityDef::ModalTriggered { modes, .. }) => {
                    let Some(mode) = obj.mode_index else {
                        return false;
                    };
                    let Some(mode) = modes.get(mode as usize) else {
                        return false;
                    };
                    mode.effects
                }
                _ => return false,
            }
        };
        let mut res = Resolution {
            source: loc.source,
            on_stack: top,
            controller: obj.controller,
            effects: resolve::program(&self.state, effects),
            pc: 0,
            targets: obj.targets.clone(),
            second_targets: SmallVec::from_slice(obj.second_targets()),
            x: Some(obj.x_value),
            chosen_player: obj.chosen_player,
            target_players: obj.target_players,
            event_object: obj.event_object,
            targeted: true,
            awaiting: None,
            mana_ability: false,
            countered_source: None,
            target_lki: None,
            subject: crate::resolve::SubjectContext::default()
                .with_second_players(obj.second_target_players())
                .with_third_targets(SmallVec::from_slice(obj.third_targets()))
                .with_third_players(obj.third_target_players())
                .with_found(
                    obj.riders
                        .iter()
                        .filter_map(|r| match *r {
                            crate::object::Rider::EventFoundObject(reference) => Some(reference),
                            _ => None,
                        })
                        .collect(),
                ),
            text: crate::text_changes::TextChangeMap::IDENTITY,
            event_mana: None,
            retarget_left: None,
            loot: None,
            draw_watch: None,
            this_way_from: None,
            coin_stake: None,
        };
        let mut probe = self.state.clone();
        let flow = resolve::run(&mut probe, &mut res);
        if !matches!(flow, resolve::Flow::Complete) {
            return false;
        }
        // The snapshot hash leaves the journal out, and some effects are
        // nothing but an entry there: a revealed hand changes no field.
        // Any entry the probe wrote is an effect.
        if probe.journal.len() != self.state.journal.len() {
            return false;
        }
        // Allocation of the next damage-batch id is resolver bookkeeping,
        // not an effect. Compare every other field, then adopt that
        // bookkeeping here too. A new event, a changed zone, or any other
        // changed field keeps the real ability instead.
        let mut before = self.state.clone();
        before.next_damage_batch = probe.next_damage_batch;
        if probe.snapshot_hash() != before.snapshot_hash() {
            return false;
        }

        self.state = probe;
        self.state
            .journal
            .record(GameEvent::StackObjectDidNotResolve { object: top });
        self.state.miracle_trigger_leaves(top);
        self.state.zones.remove(top, ZoneLocation::Stack);
        self.state.remember_damage_source(top);
        self.synthetic_fx.remove(&top);
        let _ = self.state.arena.remove(top);
        self.cleanup_check_acted();
        true
    }

    #[allow(clippy::too_many_lines)] // resolution dispatch is a flat router; extraction would obscure it
    pub(crate) fn resolve_stack_top(&mut self) {
        let Some(&top) = self.state.zones.list(ZoneLocation::Stack).last() else {
            return;
        };
        // CR 603.4, asked before anything records that this resolved: an
        // ability whose intervening-`if` clause is no longer true "is removed
        // from the stack and does nothing". Not a counter and not a
        // resolution — a journal that said `StackObjectResolved` here and
        // then took the ability away would be describing a different rule to
        // everything that reads it.
        if self.intervening_if_failed(top) {
            self.state
                .journal
                .record(GameEvent::StackObjectDidNotResolve { object: top });
            // As when an ability is countered: an ability on the stack
            // ceases to exist rather than going anywhere (CR 608.2n).
            self.state.miracle_trigger_leaves(top);
            self.state.zones.remove(top, ZoneLocation::Stack);
            self.state.remember_damage_source(top);
            let _ = self.state.arena.remove(top);
            return;
        }
        // CR 608.2b, asked in the same place and for the same reason: a
        // spell or ability all of whose targets have become illegal does not
        // resolve. Before the spell/ability split below, because an Aura is
        // a targeted *permanent* spell and a check inside either branch
        // would miss one of them.
        let mut resolution_object = self.state.object(top).expect("stack object exists").clone();
        match self.target_legality(top) {
            TargetLegality::AllIllegal => {
                if resolution_object
                    .riders
                    .contains(&crate::object::Rider::Mutating)
                {
                    // CR 702.140b: if a mutating creature spell's target is
                    // illegal as it begins to resolve, it ceases to be a
                    // mutating creature spell and continues to resolve as a
                    // normal creature spell.
                    resolution_object
                        .riders
                        .retain(|r| *r != crate::object::Rider::Mutating);
                    resolution_object.targets.clear();
                    resolution_object.set_target_req(None);
                    if let Some(obj) = self.state.object_mut(top) {
                        obj.riders.retain(|r| *r != crate::object::Rider::Mutating);
                        obj.targets.clear();
                        obj.set_target_req(None);
                    }
                } else if resolution_object
                    .riders
                    .contains(&crate::object::Rider::Bestowed)
                {
                    // CR 702.103e: if an Aura spell with bestow is countered or
                    // otherwise ceases to be bestowed because its target is
                    // illegal as it begins to resolve, it ceases to be bestowed
                    // and continues to resolve as a creature spell.
                    resolution_object
                        .riders
                        .retain(|r| *r != crate::object::Rider::Bestowed);
                    resolution_object.targets.clear();
                    resolution_object.set_target_req(None);
                    if let Some(obj) = self.state.object_mut(top) {
                        obj.riders.retain(|r| *r != crate::object::Rider::Bestowed);
                        obj.targets.clear();
                        obj.set_target_req(None);
                        obj.cache.clear();
                    }
                    self.state.invalidate_projections();
                } else {
                    self.state
                        .journal
                        .record(GameEvent::StackObjectDidNotResolve { object: top });
                    self.leave_stack_without_resolving(top);
                    return;
                }
            }
            // "…won't do anything to an illegal target" (CR 608.2b): the
            // rest of it still happens. Narrow a local resolution image,
            // preserving the original announcement for copies and history.
            // Every resolution constructor below reads this same image.
            //
            // Safe to narrow because a `TargetReq` carries **one** spec: the
            // positions in `targets` are a set and not a tuple, and nothing
            // in this crate reads one by index. A second instance of the
            // word "target" is the one place that would not hold, which is
            // why it is a list of its own and is narrowed on its own line:
            // a fight whose first creature became illegal must not find its
            // second creature standing in the first one's place.
            TargetLegality::Kept {
                objects,
                players,
                second,
                second_players,
                extra,
            } => {
                let obj = &mut resolution_object;
                if obj.targets.len() != objects.len() {
                    obj.targets = objects;
                }
                if obj.second_targets().len() != second.len() {
                    let req = obj.second_target_req();
                    obj.set_second(second, req);
                }
                obj.set_second_players(second_players);
                if !extra.is_empty() {
                    let narrowed = obj
                        .extra_target_instances()
                        .iter()
                        .zip(extra)
                        .map(
                            |(inst, (targets, players))| crate::object::ExtraTargetInstance {
                                targets,
                                players,
                                req: inst.req,
                            },
                        )
                        .collect();
                    obj.set_extra_targets(narrowed);
                }
                let had_player_target = self
                    .stack_target_req(top)
                    .is_some_and(|req| !eval::targeted_players(obj, &req.spec).is_empty());
                if obj.target_players != players || had_player_target {
                    obj.target_players = players;
                    obj.chosen_player = obj.chosen_player.filter(|p| players.contains(*p));
                }
            }
            TargetLegality::NotAsked => {}
        }
        self.begin_controlled_resolution(top);
        self.state
            .journal
            .record(GameEvent::StackObjectResolved { object: top });
        let kind = self.state.object(top).map(|o| o.kind);
        if kind == Some(ObjectKind::AbilityOnStack) {
            // "The second time this ability has resolved this turn": counted
            // here, as it begins to resolve, so the resolution asking is one
            // of those it counts. A synthetic keyword trigger has no index of
            // its own to count under.
            if let Some(loc) = self.state.object(top).and_then(|o| o.ability)
                && loc.index != baylee_core::ids::AbilityRef::SYNTHETIC
            {
                let version = self.state.object(loc.source).map_or(0, |o| o.version);
                self.state
                    .per_turn
                    .note_resolution(loc.source, version, loc.index);
            }
            let obj = &resolution_object;
            let loc = obj.ability.expect("ability object has a location");
            // The list `loc.index` points into, captured when the ability was
            // put on the stack — a card face, an emblem's stored list, a
            // token's definition or a copy's, all the same case by then. It
            // is read from the ability object rather than from the source
            // because the two have been separate objects since it was put
            // there (CR 113.7a): the source may have died, changed face, or
            // stopped being a copy in the meantime.
            let abilities = obj.own_abilities.as_ref().map_or_else(
                || {
                    self.state
                        .object(loc.source)
                        .map_or(crate::copiable_abilities::AbilityDefs::EMPTY, |o| {
                            o.printed_abilities(&self.lookup)
                        })
                },
                crate::copiable_abilities::AbilityDefs::from,
            );
            let runtime_body = loc.index == baylee_core::ids::AbilityRef::SYNTHETIC
                || crate::choice::granted_slot(loc.index).is_some();
            let mut several = self.several_modes_program(obj);
            let body = if runtime_body {
                // Synthetic keyword trigger (prowess, ward): effects live
                // in the side map, resolved below.
                Vec::new()
            } else if let Some(several) = &mut several {
                std::mem::take(&mut several.program)
            } else {
                match abilities.get(loc.index as usize) {
                    // COMPAT(rules_revision 9): the condition used to gate
                    // the trigger itself. Now it gates only the draw.
                    Some(ability @ AbilityDef::Triggered { .. })
                        if self.state.rules_revision >= 9
                            && crate::trigger::printed_conditions::draw_if(ability)
                                .is_some_and(|check| {
                                    !crate::eval::condition_holds(
                                        &self.state,
                                        obj.controller,
                                        loc.source,
                                        check,
                                    )
                                }) =>
                    {
                        Vec::new()
                    }
                    // `ActivatedConditional` belongs here beside `Activated`:
                    // the condition is a restriction on *activating* it —
                    // CR 602.5, "a player can't begin to activate an ability
                    // that's prohibited from being activated" — checked once
                    // in `start_activation` and spent there. What reaches the
                    // stack is an ordinary ability,
                    // and leaving it out of this arm meant every conditional
                    // ability that uses the stack panicked the engine as it
                    // resolved — Wizard Class could be levelled and not
                    // survive it. The `targeted` match just below had it all
                    // along, which is why nothing else noticed.
                    Some(
                        AbilityDef::Activated { effects, .. }
                        | AbilityDef::ActivatedConditional { effects, .. }
                        | AbilityDef::Triggered { effects, .. }
                        | AbilityDef::Loyalty { effects, .. }
                        | AbilityDef::SagaChapter { effects, .. },
                    ) => resolve::program(&self.state, effects),
                    // A keyword with a printed cost and no effect list:
                    // what it does is written out as it resolves.
                    Some(AbilityDef::Echo { cost }) => {
                        vec![self.demand_echo(obj.controller, loc.source, *cost)]
                    }
                    Some(AbilityDef::Unearth { .. } | AbilityDef::Encore { .. }) => Vec::new(),
                    Some(
                        AbilityDef::ModalTriggered { modes, .. }
                        | AbilityDef::ModalActivated { modes, .. },
                    ) => {
                        // `expect` and not "mode 0 if nobody said": the mode
                        // is announced as the ability is put on the stack
                        // (CR 603.3c), so an ability that reached resolution
                        // without one came off a push site that forgot to
                        // carry it — and falling back to the first mode is
                        // how a card resolves the wrong half of itself in
                        // silence, which is the fault entry 34 is about.
                        let idx = obj
                            .mode_index
                            .expect("a modal trigger on the stack has its mode")
                            as usize;
                        resolve::program(
                            &self.state,
                            modes
                                .get(idx)
                                .map(|m| m.effects)
                                .expect("modal trigger mode exists"),
                        )
                    }
                    Some(AbilityDef::Champion { filter }) => {
                        vec![Effect::Champion { filter }]
                    }
                    _ => panic!(
                        "ability object references non-resolvable ability: source {:?} index {}",
                        loc.source, loc.index
                    ),
                }
            };
            // Whether this ability said "target" at all, which is what tells
            // `Filter::This` apart from itself — see `Resolution::targeted`.
            //
            // The arm list this used to spell out is `stack_target_req`,
            // which CR 608.2b's check above already needs: two copies of a
            // match over `Activated` and `ActivatedConditional` is two
            // chances to add a variant to one of them, and this workspace
            // has found six readers matching one twin and not the other.
            let targeted = self.stack_target_req(top).is_some();
            if runtime_body {
                // Synthetic keyword trigger (prowess & co.): effects live in
                // the side map instead of the card definition.
                let synthetic = self
                    .synthetic_fx
                    .remove(&top)
                    .or_else(|| {
                        crate::effects::granted_definition(&self.state, loc.index)
                            .map(|granted| granted.effects)
                    })
                    .expect("synthetic trigger has effects");
                let synthetic = if matches!(synthetic, [Effect::MiracleTrigger])
                    && !self.miracle_targets_available(obj.controller, loc.source)
                {
                    &[][..]
                } else {
                    synthetic
                };
                let mut res = Resolution {
                    source: loc.source,
                    on_stack: top,
                    controller: obj.controller,
                    effects: resolve::program(&self.state, synthetic),
                    pc: 0,
                    targets: obj.targets.clone(),
                    second_targets: SmallVec::from_slice(obj.second_targets()),
                    // Granted activated abilities announce and pay X too.
                    x: Some(obj.x_value),
                    chosen_player: obj.chosen_player,
                    target_players: obj.target_players,
                    event_object: obj.event_object,
                    // Whether it said "target", which a synthetic trigger
                    // with a requirement did: see `stack_target_req`.
                    targeted,
                    awaiting: None,
                    mana_ability: false,
                    countered_source: None,
                    target_lki: None,
                    subject: crate::resolve::SubjectContext::default()
                        .with_second_players(obj.second_target_players())
                        .with_third_targets(SmallVec::from_slice(obj.third_targets()))
                        .with_third_players(obj.third_target_players())
                        .with_found(
                            obj.riders
                                .iter()
                                .filter_map(|r| match *r {
                                    crate::object::Rider::EventFoundObject(reference) => {
                                        Some(reference)
                                    }
                                    _ => None,
                                })
                                .collect(),
                        ),
                    text: crate::text_changes::TextChangeMap::IDENTITY,
                    event_mana: None,
                    retarget_left: None,
                    loot: None,
                    draw_watch: None,
                    this_way_from: None,
                    coin_stake: None,
                };
                if obj.riders.contains(&crate::object::Rider::EncoreAbility) {
                    self.resolve_encore(obj.controller, loc.source);
                    self.finish_resolution(&res);
                    return;
                }
                if obj.riders.contains(&crate::object::Rider::UnearthAbility) {
                    let expected_version = obj.riders.iter().find_map(|r| match r {
                        crate::object::Rider::AbilitySourceVersion(v) => Some(*v),
                        _ => None,
                    });
                    self.resolve_unearth(obj.controller, loc.source, expected_version);
                    self.finish_resolution(&res);
                    return;
                }
                match resolve::run(&mut self.state, &mut res) {
                    resolve::Flow::Complete => self.finish_resolution(&res),
                    resolve::Flow::Enter => {
                        self.resolution = Some(res);
                        self.awaiting_answer = false;
                    }
                    resolve::Flow::Wait(pending) => {
                        self.resolution = Some(res);
                        self.pending = pending;
                        self.awaiting_answer = true;
                    }
                }
                return;
            }
            let mut res = Resolution {
                source: loc.source,
                on_stack: top,
                controller: obj.controller,
                effects: body,
                pc: 0,
                targets: obj.targets.clone(),
                second_targets: SmallVec::from_slice(obj.second_targets()),
                // Zero on every ability the pool prints today, and read
                // rather than assumed because an activation with a counter-X
                // cost writes one here (`push_ability_to_stack`). `Some(0)`
                // and `None` are the same number to `eval::amount`.
                x: Some(obj.x_value),
                chosen_player: obj.chosen_player,
                target_players: obj.target_players,
                event_object: obj.event_object,
                targeted,
                awaiting: None,
                mana_ability: false,
                countered_source: None,
                target_lki: None,
                subject: crate::resolve::SubjectContext::default()
                    .with_second_players(obj.second_target_players())
                    .with_third_targets(SmallVec::from_slice(obj.third_targets()))
                    .with_third_players(obj.third_target_players())
                    .with_found(
                        obj.riders
                            .iter()
                            .filter_map(|r| match *r {
                                crate::object::Rider::EventFoundObject(reference) => {
                                    Some(reference)
                                }
                                _ => None,
                            })
                            .collect(),
                    ),
                text: crate::text_changes::TextChangeMap::IDENTITY,
                event_mana: None,
                retarget_left: None,
                loot: None,
                draw_watch: None,
                this_way_from: None,
                coin_stake: None,
            };
            if let Some(several) = several {
                several.bind(&mut res, self.state.journal.len());
            }
            #[cfg(any(test, feature = "test-support"))]
            crate::ability_log::resolving(&self.state, &self.lookup, top);
            match abilities.get(loc.index as usize) {
                Some(AbilityDef::Unearth { .. }) => {
                    let expected_version = obj.riders.iter().find_map(|r| match r {
                        crate::object::Rider::AbilitySourceVersion(v) => Some(*v),
                        _ => None,
                    });
                    self.resolve_unearth(obj.controller, loc.source, expected_version);
                    self.finish_resolution(&res);
                    return;
                }
                Some(AbilityDef::Encore { .. }) => {
                    self.resolve_encore(obj.controller, loc.source);
                    self.finish_resolution(&res);
                    return;
                }
                _ if obj.riders.contains(&crate::object::Rider::EncoreAbility) => {
                    self.resolve_encore(obj.controller, loc.source);
                    self.finish_resolution(&res);
                    return;
                }
                _ if obj.riders.contains(&crate::object::Rider::UnearthAbility) => {
                    let expected_version = obj.riders.iter().find_map(|r| match r {
                        crate::object::Rider::AbilitySourceVersion(v) => Some(*v),
                        _ => None,
                    });
                    self.resolve_unearth(obj.controller, loc.source, expected_version);
                    self.finish_resolution(&res);
                    return;
                }
                _ => {}
            }
            match resolve::run(&mut self.state, &mut res) {
                resolve::Flow::Complete => self.finish_resolution(&res),
                resolve::Flow::Enter => {
                    self.resolution = Some(res);
                    self.awaiting_answer = false;
                }
                resolve::Flow::Wait(pending) => {
                    self.resolution = Some(res);
                    self.pending = pending;
                    self.awaiting_answer = true;
                }
            }
            return;
        }
        // A spell resolves (plain spells, fused split spells, and modal spells
        // alike — the chosen mode or fused rider is stored on the spell object).
        let mut modal_initial: Option<crate::resolve::ModalTargetStep> = None;
        let mut modal_steps: Vec<crate::resolve::ModalTargetStep> = Vec::new();
        let mut spell_fx = self
            .extended_stack_program(&resolution_object)
            .map(|(program, targeted, retarget_left, initial, steps)| {
                modal_initial = initial;
                modal_steps = steps;
                (program, targeted, retarget_left)
            })
            .or_else(|| self.fused_program(&resolution_object))
            .or_else(|| {
                self.state
                    .object(top)
                    .and_then(|o| {
                        let face = o.face_index as usize;
                        o.card
                            .and_then(|c| self.lookup.card(c.index))
                            .map(|def| def.abilities_for_face(face))
                    })
                    .and_then(|abilities| {
                        abilities.iter().find_map(|a| match a {
                            AbilityDef::Spell {
                                effects, targets, ..
                            } if !effects.is_empty() => Some((
                                resolve::program(&self.state, effects),
                                targets.is_some(),
                                None,
                            )),
                            _ => None,
                        })
                    })
            })
            .or_else(|| {
                let (program, targeted, retarget_left, initial, steps) =
                    self.modal_program(&resolution_object)?;
                modal_initial = initial;
                modal_steps = steps;
                Some((program, targeted, retarget_left))
            })
            .or_else(|| {
                resolution_object
                    .riders
                    .contains(&crate::object::Rider::Mutating)
                    .then(|| (vec![Effect::MergeMutatingSpell], true, None))
            })
            .or_else(|| {
                resolution_object
                    .riders
                    .contains(&crate::object::Rider::Bestowed)
                    .then(|| {
                        (
                            vec![Effect::AttachSelf {
                                target: TargetSpec::Object(&baylee_cards_dsl::Filter::CREATURE),
                            }],
                            true,
                            None,
                        )
                    })
            });
        if resolution_object.kind == ObjectKind::Spell
            && !resolution_object.characteristics().types.is_permanent()
            && resolution_object
                .riders
                .iter()
                .any(|r| matches!(r, crate::object::Rider::GiftPromisedTo(_)))
            && let Some(kind) = resolution_object
                .printed_face()
                .and_then(|f| {
                    self.lookup
                        .card(f.card())
                        .and_then(|def| def.faces.get(usize::from(f.face())))
                })
                .and_then(|face| face.gift)
        {
            match &mut spell_fx {
                Some((program, _, _)) => {
                    if !program.iter().any(|e| matches!(e, Effect::DeliverGift(_))) {
                        program.insert(0, Effect::DeliverGift(kind));
                    }
                }
                None => {
                    spell_fx = Some((vec![Effect::DeliverGift(kind)], false, None));
                }
            }
        }
        if resolution_object.kind == ObjectKind::Spell
            && !resolution_object.characteristics().types.is_permanent()
            && resolution_object
                .characteristics()
                .keywords
                .contains(baylee_cards_dsl::KeywordSet::CIPHER)
        {
            match &mut spell_fx {
                Some((program, _, _)) => {
                    if !program.contains(&Effect::Cipher) {
                        program.push(Effect::Cipher);
                    }
                }
                None => {
                    spell_fx = Some((vec![Effect::Cipher], false, None));
                }
            }
        }
        if let Some((program, targeted, retarget_left)) = spell_fx {
            let obj = &resolution_object;
            let mut res = Resolution {
                source: top,
                on_stack: top,
                controller: obj.controller,
                effects: program,
                pc: 0,
                targets: obj.targets.clone(),
                second_targets: SmallVec::from_slice(obj.second_targets()),
                x: Some(obj.x_value),
                chosen_player: obj.chosen_player,
                target_players: obj.target_players,
                event_object: None,
                targeted,
                awaiting: None,
                mana_ability: false,
                countered_source: None,
                target_lki: None,
                subject: crate::resolve::SubjectContext::default()
                    .with_second_players(obj.second_target_players())
                    .with_third_targets(SmallVec::from_slice(obj.third_targets()))
                    .with_third_players(obj.third_target_players())
                    .with_modal_steps(modal_steps),
                text: crate::text_changes::TextChangeMap::IDENTITY,
                retarget_left,
                loot: None,
                draw_watch: None,
                event_mana: None,
                this_way_from: None,
                coin_stake: None,
            };
            if let Some(step) = modal_initial {
                res.begin_mode(step, self.state.journal.len());
            }
            #[cfg(any(test, feature = "test-support"))]
            crate::ability_log::resolving(&self.state, &self.lookup, top);
            match resolve::run(&mut self.state, &mut res) {
                resolve::Flow::Complete => self.finish_resolution(&res),
                resolve::Flow::Enter => {
                    self.resolution = Some(res);
                    self.awaiting_answer = false;
                }
                resolve::Flow::Wait(pending) => {
                    self.resolution = Some(res);
                    self.pending = pending;
                    self.awaiting_answer = true;
                }
            }
        } else {
            #[cfg(any(test, feature = "test-support"))]
            crate::ability_log::resolved(&self.state, &self.lookup, top);
            if !self.ask_spell_ending(top) {
                self.finalize_spell(top, None);
            }
        }
    }

    /// What a modal spell on the stack does: its chosen mode's effects, or,
    /// for a spell cast with several (`GameObject::modes`), every chosen
    /// mode's, in the order they are printed and not the order they were
    /// picked in (CR 608.2c).
    ///
    /// Beside the program, whether it targets, and where the second of its
    /// modes that says "target" begins: that mode's targets were chosen as
    /// the spell's second instance of the word, and from there on they are
    /// the ones "target" means (`Resolution::retarget_left`).
    ///
    /// Where `apart`, every mode has its step, one without a target too: it
    /// sees no other mode's targets, and "this" is its source.
    #[allow(clippy::type_complexity)]
    pub(in crate::engine) fn build_multi_modal_steps<'a>(
        state: &crate::state::GameState,
        obj: &GameObject,
        apart: bool,
        chosen: impl Iterator<Item = (usize, &'a baylee_cards_dsl::SpellMode)>,
    ) -> (
        Vec<Effect>,
        bool,
        Option<usize>,
        Option<crate::resolve::ModalTargetStep>,
        Vec<crate::resolve::ModalTargetStep>,
    ) {
        let first_players = eval::first_target_players(obj);
        let mut clause_stream: Vec<(SmallVec<[ObjectId; 2]>, SeatSet, Option<TargetReq>)> =
            Vec::with_capacity(2 + obj.extra_target_instances().len());
        clause_stream.push((obj.targets.clone(), first_players, obj.target_req()));
        clause_stream.push((
            SmallVec::from_slice(obj.second_targets()),
            obj.second_target_players(),
            obj.second_target_req(),
        ));
        for inst in obj.extra_target_instances() {
            clause_stream.push((inst.targets.clone(), inst.players, inst.req));
        }
        let mut cursor = 0_usize;
        let mut take_clause = || {
            let item = clause_stream
                .get(cursor)
                .cloned()
                .unwrap_or_else(|| (SmallVec::new(), SeatSet::new(), None));
            cursor += 1;
            item
        };
        let mut program = Vec::new();
        let mut initial = None;
        let mut staged = Vec::new();
        let mut targeted = false;
        let mut clauses_before = 0;
        for (index, mode) in chosen {
            let clauses =
                usize::from(mode.targets.is_some()) + usize::from(mode.second_targets.is_some());
            targeted |= clauses > 0;
            if clauses > 0 || apart {
                let says = Self::mode_says(state, obj, clauses, clauses_before);
                clauses_before += clauses;
                let (targets, target_players, asked_first) = if mode.targets.is_some() {
                    take_clause()
                } else {
                    (SmallVec::new(), SeatSet::new(), None)
                };
                let (second_objs, second_players, asked_second) = if mode.second_targets.is_some() {
                    take_clause()
                } else {
                    (SmallVec::new(), SeatSet::new(), None)
                };
                let step = crate::resolve::ModalTargetStep {
                    mode: apart.then(|| (u8::try_from(index).unwrap_or(u8::MAX), says)),
                    left_from_end: program.len(),
                    targets,
                    target_players,
                    second_targets: second_objs.into_iter().collect(),
                    second_players,
                    third_targets: SmallVec::new(),
                    third_players: SeatSet::new(),
                    asked: crate::resolve::Asked([asked_first, asked_second, None]),
                };
                if initial.is_none() {
                    initial = Some(step);
                } else {
                    staged.push(step);
                }
            }
            program.extend(resolve::program(state, mode.effects));
        }
        let total_len = program.len();
        for step in &mut staged {
            step.left_from_end = total_len - step.left_from_end;
        }
        (program, targeted, None, initial, staged)
    }

    /// What a mode with `clauses` target clauses, the first of them the
    /// `first`th of `obj`, was announced to target. Read off the stack and
    /// not off `obj`, whose illegal targets are gone (CR 608.2b).
    fn mode_says(
        state: &crate::state::GameState,
        obj: &GameObject,
        clauses: usize,
        first: usize,
    ) -> resolve::ModeTargets {
        if clauses == 0 {
            return resolve::ModeTargets::Nothing;
        }
        let announced = state.object(obj.id).unwrap_or(obj);
        let (objects, players) = match first {
            0 => (
                !announced.targets.is_empty(),
                eval::first_target_players(announced),
            ),
            1 => (
                !announced.second_targets().is_empty(),
                announced.second_target_players(),
            ),
            _ => announced
                .extra_target_instances()
                .get(first - 2)
                .map_or((false, SeatSet::new()), |clause| {
                    (!clause.targets.is_empty(), clause.players)
                }),
        };
        if objects || players.is_empty() {
            resolve::ModeTargets::Objects
        } else {
            resolve::ModeTargets::Players
        }
    }

    #[allow(clippy::type_complexity)]
    fn modal_program(
        &self,
        obj: &GameObject,
    ) -> Option<(
        Vec<Effect>,
        bool,
        Option<usize>,
        Option<crate::resolve::ModalTargetStep>,
        Vec<crate::resolve::ModalTargetStep>,
    )> {
        let def = obj.card.and_then(|c| self.lookup.card(c.index))?;
        let modes = def
            .abilities_for_face(obj.face_index as usize)
            .iter()
            .find_map(|a| a.modal_spell().map(|(modes, ..)| modes))?;
        // COMPAT(rules_revision 6): below it a mode without a target saw the
        // targets of another chosen mode.
        let apart = self.state.rules_revision >= 6;
        if let Some(packed) = obj.repeated_modes() {
            return Some(Self::build_multi_modal_steps(
                &self.state,
                obj,
                apart,
                crate::casting::chosen_repeated_modes(modes, packed),
            ));
        }
        if obj.modes != 0 {
            let any_second = crate::casting::chosen_modes(modes, obj.modes)
                .any(|(_, mode)| mode.second_targets.is_some());
            if !apart && !any_second && obj.extra_target_instances().is_empty() {
                let mut program = Vec::new();
                let mut targeting = 0_usize;
                let mut second = None;
                for (_, mode) in crate::casting::chosen_modes(modes, obj.modes) {
                    if mode.targets.is_some() {
                        if targeting == 1 {
                            second = Some(program.len());
                        }
                        targeting += 1;
                    }
                    program.extend(resolve::program(&self.state, mode.effects));
                }
                let left = second.map(|at| program.len() - at);
                return Some((program, targeting > 0, left, None, Vec::new()));
            }
            return Some(Self::build_multi_modal_steps(
                &self.state,
                obj,
                apart,
                crate::casting::chosen_modes(modes, obj.modes),
            ));
        }
        let Some(only) = obj.mode_index else {
            // "Choose up to two", and none was: it resolves and does nothing.
            return crate::casting::may_choose_no_mode(
                def.abilities_for_face(obj.face_index as usize),
            )
            .then(|| (Vec::new(), false, None, None, Vec::new()));
        };
        let mode = modes.get(usize::from(only))?;
        Some((
            resolve::program(&self.state, mode.effects),
            mode.targets.is_some(),
            None,
            None,
            Vec::new(),
        ))
    }

    /// What a fused split spell on the stack does (CR 702.102d): follow the
    /// instructions of the left half, then follow the instructions of the
    /// right half.
    fn fused_program(&self, obj: &GameObject) -> Option<(Vec<Effect>, bool, Option<usize>)> {
        if !obj.riders.contains(&crate::object::Rider::Fused) {
            return None;
        }
        let def = obj.card.and_then(|c| self.lookup.card(c.index))?;
        if def.faces.len() < 2 {
            return None;
        }
        let spell_of = |face: usize| {
            def.abilities_for_face(face).iter().find_map(|a| match a {
                AbilityDef::Spell {
                    effects,
                    targets,
                    second_targets,
                    ..
                } => Some((*effects, *targets, *second_targets)),
                _ => None,
            })
        };
        let (left_fx, left_t1, left_t2) = spell_of(0).unwrap_or((&[], None, None));
        let (right_fx, right_t1, right_t2) = spell_of(1).unwrap_or((&[], None, None));
        let mut program = resolve::program(&self.state, left_fx);
        let split_at =
            (left_t1.is_some() && left_t2.is_none() && right_t1.is_some()).then_some(program.len());
        program.extend(resolve::program(&self.state, right_fx));
        if program.is_empty() {
            return None;
        }
        let targeted =
            left_t1.is_some() || left_t2.is_some() || right_t1.is_some() || right_t2.is_some();
        let retarget_left = split_at.map(|at| program.len() - at);
        Some((program, targeted, retarget_left))
    }

    /// Applies a face switch queued by a resolution effect (transforms).
    pub(crate) fn apply_pending_face_changes(&mut self) {
        let pending: Vec<(ObjectId, u8)> = self
            .state
            .arena
            .iter()
            .filter_map(|(id, o)| o.pending_face_change.map(|f| (id, f)))
            .collect();
        for (id, face) in pending {
            if let Some(obj) = self.state.object_mut(id) {
                obj.pending_face_change = None;
            }
            if let Some(def) = self
                .state
                .object(id)
                .and_then(|o| o.card)
                .and_then(|c| self.lookup.card(c.index))
            {
                self.state.transform(id, def, face as usize);
            } else {
                self.state.transform_token(id, face);
            }
        }
    }

    /// Hands every token copy the printed rules text it was created owing
    /// (CR 707.2), from [`GameState::pending_copied_faces`].
    ///
    /// The same division of labour as [`Self::day_night_statics`] below, for
    /// the same reason: a face's abilities are behind the card registry,
    /// `resolve` has no lookup for it and cannot be given one — the rules
    /// kernel does not depend on `baylee-cards` — so the copy is created
    /// naming the face it copied and is finished here, at the nearest place
    /// that holds a lookup.
    ///
    /// It runs first in the pass rather than beside the daybound checks
    /// because what follows in the same pass is what asks a permanent what
    /// it can do: [`Self::sync_static_effects`] on the very next line, then
    /// the trigger scan and the offer, all three reading
    /// [`GameObject::abilities`], and a copy still answering an empty list
    /// would have its text a whole priority window late.
    ///
    /// `own_abilities` wins where both are set: a copy of a copy was handed
    /// the list it is copying, and that list is the copiable one — the card
    /// underneath it is not what it is a copy of.
    pub(super) fn settle_copied_rules_text(&mut self) {
        if self.state.pending_copied_faces.is_empty() {
            return;
        }
        for (id, card, face) in std::mem::take(&mut self.state.pending_copied_faces) {
            let printed = self
                .lookup
                .card(card)
                .map(|def| crate::object::AbilityList {
                    acquisition: 0,
                    token: None,
                    abilities: def.abilities_for_face(face as usize).into(),
                    printed: crate::object::PrintedFace::new(card, face),
                });
            if let Some(obj) = self.state.object_mut(id)
                && obj.own_abilities.is_none()
                && let Some(printed) = printed
            {
                obj.take_abilities(printed);
            }
        }
    }

    /// Daybound and nightbound's continuous checks (CR 702.145c–g).
    ///
    /// They are not state-based actions — CR 702.145c and f say so in as
    /// many words — so they do not belong in [`sba::run`], and they need
    /// the card definition behind a permanent to know how many faces it
    /// has, which `sba::run` has no lookup for. They run as their own step
    /// of the machine's fixpoint, after the state-based actions have
    /// settled and before triggers are collected, so that a permanent that
    /// turns over does so before anything asks what triggered.
    ///
    /// Returns whether anything changed, which sends the fixpoint round
    /// again.
    ///
    /// The order inside is the order the rules fall in: the two that hand
    /// a game with *neither* designation one (d, then g) come before the
    /// two that read the designation (c and f). Otherwise a lone daybound
    /// creature entering a fresh game would wait a whole iteration for the
    /// day it is about to cause.
    pub(super) fn day_night_statics(&mut self) -> bool {
        use baylee_cards_dsl::KeywordSet as K;
        // The common case by a wide margin: no daybound card at the table,
        // so the whole step is one scan of the battlefield and out. A
        // phased-out permanent is not at the table (CR 702.26b).
        let mut any_daybound = false;
        let mut any_nightbound = false;
        for id in self.state.battlefield_seen() {
            let Some(kw) = self.state.object(id).map(|o| o.characteristics().keywords) else {
                continue;
            };
            any_daybound |= kw.contains(K::DAYBOUND);
            any_nightbound |= kw.contains(K::NIGHTBOUND);
        }
        if !any_daybound && !any_nightbound {
            return false;
        }
        // CR 702.145d, then g. The nightbound clause is the conditional
        // one: it makes it night only when no daybound permanent is on the
        // battlefield at all, which is why both flags are collected before
        // either is acted on.
        if self.state.day_night.is_none() {
            if any_daybound {
                self.state.become_day();
                return true;
            }
            self.state.become_night();
            return true;
        }
        // CR 702.145c and f: front face up with daybound at night, or back
        // face up with nightbound by day, turns over. "Immediately", and by
        // its controller — but the transform is the whole of it, so there
        // is nobody to ask.
        let night = self.state.day_night == Some(DayNight::Night);
        let turning: Vec<ObjectId> = self
            .state
            .battlefield_seen()
            .filter(|&id| {
                let Some(obj) = self.state.object(id) else {
                    return false;
                };
                let kw = obj.characteristics().keywords;
                (night && obj.face_index == 0 && kw.contains(K::DAYBOUND))
                    || (!night && obj.face_index == 1 && kw.contains(K::NIGHTBOUND))
            })
            .collect();
        let mut changed = false;
        for id in turning {
            // CR 701.27d: only a permanent represented by a transforming
            // double-faced card can transform. A token has no card, and a
            // clone of a werewolf carries the copied keyword over a card
            // with one face — turning either one over would rebuild its
            // base from a face that is not there and wipe the copy. Both
            // are skipped *without* reporting a change, or the fixpoint
            // would find work to do forever.
            let Some(def) = self
                .state
                .object(id)
                .and_then(|o| o.card)
                .and_then(|c| self.lookup.card(c.index))
            else {
                continue;
            };
            if def.faces.len() < 2 {
                continue;
            }
            changed |= self.state.transform(id, def, usize::from(night));
        }
        changed
    }

    pub(crate) fn finish_resolution(&mut self, res: &Resolution) {
        // An answer to CR 903.9b's question belongs to the move it was asked
        // about, and every path that asks spends it before the resolution
        // ends. One left over (a payment refused after its answer) would
        // send that commander home unasked the next time it went to a hand
        // or a library, so none outlives the resolution. A mana ability's
        // is left alone: it can resolve in the middle of an activation's
        // payment, whose answers wait for it.
        // COMPAT(rules_revision 1): below it nothing is taken back here, as
        // every record from before the revision played it.
        if self.state.rules_revision >= 1 && !res.mana_ability {
            self.state.commander_redirect.clear();
        }
        if !res.mana_ability {
            self.state.linked_returns.clear();
        }
        #[cfg(any(test, feature = "test-support"))]
        if res.mana_ability {
            crate::ability_log::mana_finished(&self.lookup, res.source);
        } else {
            crate::ability_log::resolved(&self.state, &self.lookup, res.on_stack);
        }
        // The turn or the combat phase ends with this resolution (CR 725):
        // nothing it left behind is put anywhere in the ordinary way.
        if !res.mana_ability && self.state.ending.is_some() {
            self.exile_the_stack(res.on_stack);
            return;
        }
        // The reflexive triggers this resolution created (CR 603.12) join
        // the queue as it ends, and from there take the ordinary path.
        // `queue_new_triggers` sorts them with that pass's other triggers
        // (CR 603.3b), and `collect_triggers` stacks them, asking for a
        // target or dropping one with none (CR 603.3d). It happens here,
        // the first thing every completed stack resolution passes, and
        // not in `queue_new_triggers`. Step 0b of `run_machine` can publish
        // a question (an as-enters choice) before that runs, and the list
        // must be empty whenever a question is out.
        self.trigger_queue.extend(self.state.reflexive.drain(..));
        // What this resolution left for the engine to do as it ends
        // (cascade's cast, CR 702.85a), ahead of everything already queued.
        let mut i = self.state.delayed.len();
        while i > 0 {
            i -= 1;
            if matches!(
                self.state.delayed[i].when,
                crate::state::DelayedWhen::AsResolutionEnds
            ) {
                let trigger = self.state.delayed.remove(i);
                self.delayed_queue
                    .push_front((trigger.controller, trigger.action));
            }
        }
        // A card this resolution discovered is offered once it is over
        // (CR 701.57a), through the queue step 3b of `run_machine` drains
        // before anybody receives priority. CR 608.2g casts it *during* the
        // resolution; the difference is only in what the resolution's own
        // triggers see, which step 3 stacks first.
        for (player, card, version) in self.state.discovered.drain(..) {
            self.delayed_queue.push_back((
                player,
                crate::state::DelayedAction::CastDiscovered { card, version },
            ));
        }
        // A copy of a synthetic ability (CR 707.10) takes the original's
        // effects, which live here and not on the object the resolver made.
        for (original, copy) in std::mem::take(&mut self.state.synthetic_copies) {
            if let Some(&effects) = self.synthetic_fx.get(&original) {
                self.synthetic_fx.insert(copy, effects);
            }
        }
        // A mana ability never went on the stack (CR 605.3b), and its
        // `on_stack` is the source permanent itself. Falling through here
        // treated that permanent as a resolving spell: `finalize_spell`
        // untapped the land and "moved" it to the battlefield it was
        // already on, so every colour-choice source — Badlands, City of
        // Brass, Command Tower, Harabaz Druid — untapped itself and made
        // unbounded mana. Nothing to finalize; the activating player keeps
        // priority (CR 605.3a).
        if res.mana_ability {
            // A triggered mana ability may belong to another player (Mana
            // Flare). Its choice returns to the original mana activator.
            self.after_action(res.event_mana.map_or(res.controller, |event| event.player));
            return;
        }
        if self
            .state
            .object(res.on_stack)
            .is_some_and(|o| o.kind == ObjectKind::AbilityOnStack)
        {
            // Abilities on the stack simply cease to exist (CR 608.2n).
            //
            // CR 715.4's sacrifice used to be spelled out here, on the way
            // past: a resolving chapter carried its own Saga to the
            // graveyard. It is a state-based action and now runs as one, in
            // [`Self::finished_sagas`] — which is what a chapter ability
            // that *never resolves* needs. Countering the last chapter left
            // the Saga on the battlefield for the rest of the game.
            self.state.miracle_trigger_leaves(res.on_stack);
            self.state.zones.remove(res.on_stack, ZoneLocation::Stack);
            self.state.remember_damage_source(res.on_stack);
            let _ = self.state.arena.remove(res.on_stack);
        } else {
            if self.ask_spell_ending(res.on_stack) {
                return;
            }
            self.finalize_spell(res.on_stack, None);
        }
        self.apply_pending_face_changes();
        self.end_controlled_resolution(res.on_stack);
    }

    /// The "instead"s that each want the move CR 608.2n makes as `spell`
    /// finishes resolving, in the order they are offered. Fewer than two is
    /// no choice at all.
    ///
    /// All of them replace that one event and none is a self-replacement
    /// effect of the kinds CR 616.1a–d put first, so any of them may be chosen
    /// (CR 616.1e), and once one has been applied the card is not going to the
    /// graveyard and nothing is left for the others (CR 616.1f).
    ///
    /// Flashback is not among them, and neither is anything beside it: it
    /// exiles the card "instead of putting it anywhere else" (CR 702.34a), so
    /// the hand a buyback chose would be exiled too and every order ends the
    /// same. A copy has no card for any of them to move (CR 707.10), and a
    /// permanent spell has another door.
    pub(crate) fn spell_endings(&self, spell: ObjectId) -> SmallVec<[SpellEnding; 4]> {
        let mut endings = SmallVec::new();
        let Some(obj) = self
            .state
            .object(spell)
            .filter(|o| o.zone == crate::zone::Zone::Stack && o.is_card())
        else {
            return endings;
        };
        let characteristics = obj.characteristics();
        if characteristics.types.is_permanent()
            || obj.riders.contains(&crate::object::Rider::Flashback)
        {
            return endings;
        }
        if obj.riders.contains(&crate::object::Rider::Buyback) {
            endings.push(SpellEnding::Hand);
        }
        // Ojer Pakpatiq's grant is how most spells come to have this beside
        // one of the others.
        if obj.cast_history.was_from_hand()
            && characteristics
                .keywords
                .contains(baylee_cards_dsl::KeywordSet::REBOUND)
        {
            endings.push(SpellEnding::Rebound);
        }
        if self.adventure_def(spell).is_some() {
            endings.push(SpellEnding::Adventure);
        }
        if self.omen_def(spell).is_some() {
            endings.push(SpellEnding::Omen);
        }
        // A replacement alone needs no name: the card goes to the graveyard,
        // and the move itself finds it. What an ability said of this one spell
        // (Feather, the Redeemed) is never found there.
        let graveyard = ZoneLocation::Graveyard(obj.owner);
        if super::exiled_spell::said_of(obj).is_some()
            || !endings.is_empty()
                && crate::replacement::graveyard_destination(&self.state, spell, graveyard)
                    .destination
                    != graveyard
        {
            endings.push(SpellEnding::Exile);
        }
        endings
    }

    /// Puts the choice of `spell`'s ending to its controller, the player
    /// CR 616.1 names as the affected object's. A controlled player's goes to
    /// the player controlling them, as every choice of theirs does
    /// (CR 724.5). Says whether it asked; the answer finishes the spell
    /// ([`Self::finish_spell`]).
    pub(crate) fn ask_spell_ending(&mut self, spell: ObjectId) -> bool {
        let endings = self.spell_endings(spell);
        if endings.len() < 2 {
            return false;
        }
        let Some(player) = self.state.object(spell).map(|o| o.controller) else {
            return false;
        };
        self.pending_plan = Some(PlanKind::SpellEnding { spell });
        self.pending = Pending::ChooseCastMode {
            player,
            object: spell,
            options: endings
                .iter()
                .enumerate()
                .map(|(index, ending)| crate::choice::CastModeDesc {
                    index: u32::try_from(index).expect("four endings at most"),
                    kind: crate::choice::CastModeKind::SpellEnding(*ending),
                    cost: baylee_core::mana::ManaCost::ZERO,
                })
                .collect(),
        };
        self.awaiting_answer = true;
        true
    }

    /// What is left of a resolution once `spell`'s ending is decided.
    pub(crate) fn finish_spell(&mut self, spell: ObjectId, ending: Option<SpellEnding>) {
        self.finalize_spell(spell, ending);
        self.apply_pending_face_changes();
        self.end_controlled_resolution(spell);
    }

    /// The definition of an Adventure spell on the stack.
    fn adventure_def(&self, spell: ObjectId) -> Option<&'static baylee_cards_dsl::CardDef> {
        let obj = self.state.object(spell)?;
        let def = obj.card.and_then(|c| self.lookup.card(c.index))?;
        def.faces
            .get(obj.face_index as usize)
            .is_some_and(|face| face.adventure)
            .then_some(def)
    }

    /// The definition of an Omen card spell on the stack (copies cease to
    /// exist rather than shuffling into a library, CR 707.10a / CR 720.3d).
    fn omen_def(&self, spell: ObjectId) -> Option<&'static baylee_cards_dsl::CardDef> {
        let obj = self.state.object(spell).filter(|o| o.is_card())?;
        let def = obj.card.and_then(|c| self.lookup.card(c.index))?;
        def.faces
            .get(obj.face_index as usize)
            .is_some_and(|face| face.omen)
            .then_some(def)
    }

    /// CR 707.10: a copy of a permanent spell stops being a copy of a spell
    /// and becomes a **token** permanent as it resolves — which is what
    /// Storm of Saruman's own reminder text says.
    ///
    /// Being a token is exactly "carries no card" here (`Filter::IsToken`),
    /// so the card has to go, and the rules text it would have answered with
    /// moves into `own_abilities` first: that is the slot a card-less object
    /// keeps its abilities in, and the one `move_object` leaves alone for an
    /// object with no card.
    ///
    /// The `SpellCopy` rider goes with it. It said "cease to exist off the
    /// stack" (CR 704.5e); from here CR 704.5d says the same thing about the
    /// token, and leaving both on would have the cleanup pass answer for one
    /// object twice.
    fn a_copy_becomes_a_token(&mut self, spell: ObjectId) {
        let is_copy = self
            .state
            .object(spell)
            .is_some_and(|o| o.riders.contains(&crate::object::Rider::SpellCopy));
        if !is_copy {
            return;
        }
        let printed = self
            .state
            .object(spell)
            .map(|o| o.printed_ability_list(&self.lookup));
        if let Some(obj) = self.state.object_mut(spell) {
            if obj.own_abilities.is_none()
                && let Some(printed) = printed
            {
                obj.take_abilities(printed);
            }
            obj.card = None;
            obj.riders
                .retain(|r| !matches!(r, crate::object::Rider::SpellCopy));
        }
    }

    // Adventure, the permanent door with the copy question in front of it,
    // rebound, flashback and the graveyard — five endings for one spell, and
    // each carries the rule that picks it. `chosen` is its controller's answer
    // where more than one wanted it (`Self::spell_endings`).
    #[allow(clippy::too_many_lines)]
    pub(crate) fn finalize_spell(&mut self, spell: ObjectId, chosen: Option<SpellEnding>) {
        let (is_permanent, owner) = {
            let Some(obj) = self.state.object(spell) else {
                return;
            };
            // CR 608.2m lets a spell that leaves the stack part-way through
            // finish resolving; CR 608.2n then puts *the spell* into its
            // owner's graveyard — and a card its own effect has already
            // moved is not one. This asked neither question and moved
            // whatever id it was handed, so `Effect::ExileSource` exiled the
            // card and the finalisation fetched it straight back out:
            // Teferi's Protection, Temporal Mastery and Spirit Water Revival
            // all had the one clause the DSL can express undone one step
            // later. A permanent spell is unaffected — it is still on the
            // stack when this runs, which is the whole reason this line can
            // be a single zone test rather than a per-effect flag.
            if obj.zone != crate::zone::Zone::Stack {
                return;
            }
            (obj.characteristics().types.is_permanent(), obj.owner)
        };
        let ending = chosen.or_else(|| self.spell_endings(spell).first().copied());
        // Another "instead" was chosen over the adventure: the card still
        // leaves the stack, and the Adventure's characteristics stay there
        // (CR 716.4). It takes that ending below as any instant does.
        if !matches!(ending, None | Some(SpellEnding::Adventure))
            && let Some(def) = self.adventure_def(spell)
        {
            self.state.switch_face(spell, def, 0);
        }
        // Adventure (CR 716): an Adventure spell resolves to exile; the
        // front face may then be cast from exile.
        if let Some(def) = self.adventure_def(spell) {
            // The card is exiled *on an adventure*, and an adventurer card
            // has its normal characteristics in every zone but the stack: it
            // is the creature that sits in exile, not the instant that just
            // resolved. The face was left where the cast put it, so the
            // exiled card kept Swift Spiral's name, its instant type and its
            // `{1}{W}`. Everything downstream reads the object: `can_cast`
            // probed `{1}{W}` and asked the timing of an *instant*, and the
            // wizard's back-face loop priced the same face, so the adventure
            // was castable out of its own exile for two white mana, at
            // instant speed, every turn, for as long as the card sat there.
            self.state.switch_face(spell, def, 0);
            if let Some(obj) = self.state.object_mut(spell) {
                obj.kind = ObjectKind::Card;
                obj.riders
                    .push(crate::object::Rider::Adventure(obj.controller));
            }
            let _ = self.state.move_object(
                spell,
                ZoneLocation::Exile(owner),
                ZonePosition::Top,
                Cause::Effect,
            );
            return;
        }
        // Flashback exiles instead of putting the card anywhere else when it
        // leaves the stack (CR 702.34a), and another chosen SpellEnding (such
        // as Rebound, Buyback, or Rest in Peace) takes precedence over Omen.
        let has_flashback = self
            .state
            .object(spell)
            .is_some_and(|o| o.riders.contains(&crate::object::Rider::Flashback));
        if (has_flashback || !matches!(ending, None | Some(SpellEnding::Omen)))
            && let Some(def) = self.omen_def(spell)
        {
            self.state.switch_face(spell, def, 0);
        }
        // Omen (CR 720.3d): an Omen spell resolves by shuffling the card into
        // its owner's library instead of putting it into the graveyard.
        if let Some(def) = self.omen_def(spell) {
            self.state.switch_face(spell, def, 0);
            if let Some(obj) = self.state.object_mut(spell) {
                obj.kind = ObjectKind::Card;
            }
            let _ = self.state.move_object(
                spell,
                ZoneLocation::Library(owner),
                ZonePosition::Top,
                Cause::Effect,
            );
            self.state.shuffle_library(owner);
            return;
        }
        if is_permanent {
            let finality = self
                .state
                .object(spell)
                .is_some_and(|object| object.riders.contains(&crate::object::Rider::EntryFinality));
            self.state.entries.begin_event(
                self.state.journal.last_seq(),
                self.state.object(spell).map(|o| o.controller),
            );
            self.state.begin_permanent_resolution(spell);
            // Dash (CR 702.109a): "return the permanent this spell becomes to
            // its owner's hand at the beginning of the next end step" — a
            // delayed triggered ability that uses the stack (CR 603.7), and
            // asks as it resolves whether it is still that permanent.
            if let Some(obj) = self.state.object(spell)
                && obj.riders.contains(&crate::object::Rider::Dashed)
            {
                let controller = obj.controller;
                self.state
                    .delay_for_resolved_permanent(spell, controller, &DASH_RETURN);
            }
            let blitzed = self
                .state
                .object(spell)
                .is_some_and(|obj| obj.riders.contains(&crate::object::Rider::Blitzed));
            if blitzed && let Some(obj) = self.state.object(spell) {
                let controller = obj.controller;
                self.state
                    .delay_for_resolved_permanent(spell, controller, &super::BLITZ_SACRIFICE);
            }
            let warped = self
                .state
                .object(spell)
                .is_some_and(|obj| obj.riders.contains(&crate::object::Rider::WarpedSpell));
            if warped && let Some(obj) = self.state.object(spell) {
                let controller = obj.controller;
                self.state
                    .delay_for_resolved_permanent(spell, controller, &super::WARP_EXILE);
            }
            let suspend_haste_caster = self.state.object(spell).and_then(|obj| {
                obj.riders
                    .iter()
                    .find_map(|r| match r {
                        crate::object::Rider::SuspendHaste(caster) => Some(*caster),
                        _ => None,
                    })
                    .filter(|&caster| obj.controller == caster)
            });
            let sneaked = self
                .state
                .object(spell)
                .is_some_and(|obj| obj.riders.contains(&crate::object::Rider::Sneaked));
            self.a_copy_becomes_a_token(spell);
            if let Some(obj) = self.state.object_mut(spell) {
                obj.kind = ObjectKind::Permanent;
            }
            self.state.set_tapped(spell, sneaked);
            // The common entry queue asks copy and other replacement choices before the move.
            let _ = self.state.move_object(
                spell,
                ZoneLocation::Battlefield,
                ZonePosition::Top,
                Cause::Spell,
            );
            if sneaked && !self.state.entries.contains(spell) {
                crate::resolve::finish_sneak_enter_attacking(&mut self.state, spell);
            }
            if let Some(object) = self.state.object_mut(spell) {
                object
                    .riders
                    .retain(|rider| !matches!(rider, crate::object::Rider::SuspendHaste(_)));
            }
            if let Some(caster) = suspend_haste_caster
                && self.state.object(spell).is_some_and(|o| {
                    o.zone == crate::zone::Zone::Battlefield && o.controller == caster
                })
            {
                let ts = self.state.next_timestamp();
                let filter = crate::effects::EffectFilter::object(&self.state, spell);
                self.state
                    .effects
                    .register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(spell),
                        controller: caster,
                        layer: baylee_cards_dsl::Layer::Ability,
                        filter,
                        modifier: baylee_cards_dsl::Modifier::AddKeyword(
                            baylee_cards_dsl::KeywordSet::HASTE,
                        ),
                        timestamp: ts,
                        duration: baylee_cards_dsl::Duration::WhileYouControlSource,
                        origin: crate::effects::EffectOrigin::Resolution,
                    });
                self.state.invalidate_projections();
            }
            if blitzed
                && let Some(controller) = self
                    .state
                    .object(spell)
                    .filter(|o| o.zone == crate::zone::Zone::Battlefield)
                    .map(|o| o.controller)
            {
                let filter = crate::effects::EffectFilter::object(&self.state, spell);
                self.state
                    .effects
                    .register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(spell),
                        controller,
                        layer: baylee_cards_dsl::Layer::Ability,
                        filter,
                        modifier: baylee_cards_dsl::Modifier::AddKeyword(
                            baylee_cards_dsl::KeywordSet::HASTE,
                        ),
                        timestamp: 0,
                        duration: baylee_cards_dsl::Duration::Indefinitely,
                        origin: crate::effects::EffectOrigin::Resolution,
                    });
                self.state.invalidate_projections();
            }
            if finality {
                crate::entry::put_entry_counters(
                    &mut self.state,
                    spell,
                    baylee_cards_dsl::CounterKind::Finality,
                    1,
                );
                if let Some(object) = self.state.object_mut(spell) {
                    object
                        .riders
                        .retain(|rider| *rider != crate::object::Rider::EntryFinality);
                }
            }
        } else {
            // Rebound (CR 702.88): cast from hand → exile with a rebound
            // rider and a delayed re-cast at the next upkeep.
            if ending == Some(SpellEnding::Rebound) {
                if let Some(obj) = self.state.object_mut(spell) {
                    obj.kind = ObjectKind::Card;
                    obj.riders.push(crate::object::Rider::Rebound);
                }
                let _ = self.state.move_object(
                    spell,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                );
                self.state.delayed.push(crate::state::DelayedTrigger {
                    controller: owner,
                    when: crate::state::DelayedWhen::NextUpkeep,
                    action: crate::state::DelayedAction::CastFromExileWithoutPaying {
                        card: spell,
                        version: self.state.object(spell).map_or(0, |o| o.version),
                    },
                });
                return;
            }
            // Flashback (CR 702.34): exile instead of the graveyard, and
            // instead of "anywhere else" it would go, which is why a flashed
            // back spell whose buyback was paid is exiled all the same, and
            // why nobody is asked (`Self::spell_endings`).
            let flashback = self
                .state
                .object(spell)
                .is_some_and(|o| o.riders.contains(&crate::object::Rider::Flashback));
            if flashback {
                if let Some(obj) = self.state.object_mut(spell) {
                    obj.kind = ObjectKind::Card;
                }
                let _ = self.state.move_object(
                    spell,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                );
                return;
            }
            if let Some(obj) = self.state.object_mut(spell) {
                obj.kind = ObjectKind::Card;
            }
            if ending == Some(SpellEnding::Exile)
                && super::exiled_spell::exile(&mut self.state, spell)
            {
                return;
            }
            // Buyback (CR 702.27a) replaces the graveyard of CR 608.2n with
            // its owner's hand, here and nowhere else: a spell that is
            // countered (CR 701.6a) or that loses every target (CR 608.2b)
            // does not resolve and never comes through this door. A copy paid
            // nothing, but it carries the decision (CR 707.10); it has no
            // card to send, and takes the ending every copy takes (CR 704.5e).
            //
            // `SpellEnding::Exile` lands on the graveyard too: the move is
            // what finds the replacement that was chosen, and counts its
            // counters (`replacement::graveyard_destination`).
            let destination = if ending == Some(SpellEnding::Hand) {
                ZoneLocation::Hand(owner)
            } else {
                ZoneLocation::Graveyard(owner)
            };
            let _ = self
                .state
                .move_object(spell, destination, ZonePosition::Top, Cause::Spell);
        }
    }
}
