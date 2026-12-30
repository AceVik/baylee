//! The static abilities and replacement rules of what is on the battlefield, kept in step with it.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;

impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    /// Register current permanent rules through the shared state synchronizer.
    pub(crate) fn sync_static_effects(&mut self) {
        self.state.sync_board_rules(&self.lookup);
        // Not while a resolution is held: the instruction it is in goes on, and
        // what it moves next leaves together with what it has moved.
        if self.resolution.is_none() {
            self.state.close_ended_grants();
        }
    }
}

impl crate::state::GameState {
    /// Keeps the effect table in sync with the battlefield: registers
    /// static abilities of permanents, drops effects whose source left.
    ///
    /// It can run between two moves of one instruction, when the first of them
    /// put something onto the battlefield (`Self::capture_entry_history`), so it
    /// does not say that an event is over.
    #[allow(clippy::too_many_lines)] // Phasing, lapsed rules and provenance-aware registration form one sync pass.
    pub(crate) fn sync_board_rules(&mut self, lookup: &impl CardLookup) {
        use baylee_cards_dsl::Duration;
        // First of all, so that what a copy goes back to is registered below.
        if !self.lasting_copies.is_empty() {
            crate::copiable_abilities::temporary::end_tied(self);
        }
        // A phased-out permanent's statics apply to nothing (CR 702.26b):
        // set aside while it is phased out, back as they were once it has
        // phased in (CR 702.26d). First, so the departure sweep below also
        // drops what a source that left while phased out had set aside.
        // phasing: this walk is the one looking for phased-out permanents.
        let battlefield = self.zones.list(ZoneLocation::Battlefield);
        let phased_out: smallvec::SmallVec<[ObjectId; 4]> = battlefield
            .iter()
            .copied()
            .filter(|&id| {
                self.object(id)
                    .is_some_and(|o| o.status.contains(crate::object::Status::PHASED_OUT))
            })
            .collect();
        if !phased_out.is_empty() || self.effects.has_parked() {
            self.effects
                .follow_phasing(|source| phased_out.contains(&source));
        }
        // Explicit source-zone statics stop at the actual zone change, including
        // graveyard removal before the next registration sweep.
        let gone: smallvec::SmallVec<[baylee_core::ids::EffectId; 8]> = self
            .effects
            .iter()
            .filter(|fx| !crate::effects::source_is_present(self, fx))
            .map(|fx| fx.id)
            .collect();
        if !gone.is_empty() {
            self.effects.remove_where(|fx| gone.contains(&fx.id));
        }
        // A blink can leave the same arena object on the battlefield with
        // a new rules identity. Its former printed/copied static must end
        // before the replacement registration affects the projection.
        if !self.effect_text_overrides.is_empty() {
            let stale: smallvec::SmallVec<[baylee_core::ids::EffectId; 8]> = self
                .effects
                .iter()
                .filter_map(|effect| {
                    if effect.origin != crate::effects::EffectOrigin::Static
                        || !matches!(
                            effect.duration,
                            Duration::WhileSourceOnBattlefield | Duration::WhileSourceInZone(_)
                        )
                    {
                        return None;
                    }
                    let (_, origin) = self
                        .effect_text_overrides
                        .iter()
                        .find(|(id, _)| *id == effect.id)?;
                    let reference = match *origin {
                        crate::text_changes::TextOrigin::Live(source)
                        | crate::text_changes::TextOrigin::Ability { source, .. } => source,
                        crate::text_changes::TextOrigin::Frozen(_) => return None,
                    };
                    // A gained static may instead quote a different grantor: that
                    // identity cannot be compared with the recipient's incarnation.
                    (effect.source == Some(reference.object)
                        && self.source_identity(reference.object) != Some(reference))
                    .then_some(effect.id)
                })
                .collect();
            if !stale.is_empty() {
                self.effects
                    .remove_where(|effect| stale.contains(&effect.id));
            }
        }
        forget_effects_on_moved_objects(self);
        // Collect statics of permanents not yet registered (then apply,
        // so the borrow of `state` ends before mutation).
        //
        // This scan and the replacement-rule scan at the bottom of the
        // function both read `GameObject::abilities` rather than the card
        // behind the permanent. It is the third place a permanent is asked
        // what it can do — the offer and the trigger scan had both already
        // been taught the question — and it is the one nobody notices,
        // because a static ability is something the machine registers
        // rather than something a player is offered and refused.
        //
        // Two kinds of copy were failing here, and only one of them for
        // the obvious reason. A token copy has no card at all, so the
        // whole permanent was skipped. A Glasspool Mimic *has* a card and
        // it is the wrong one: `check_copy_on_enter` writes the copied
        // list into `own_abilities` (CR 707.2), and reading the printed
        // face instead registered the Mimic's own statics, of which it has
        // none.
        //
        // A Mimic reanimated or searched onto the battlefield is registered
        // on the pass after the one it arrived on, because
        // `check_copy_on_enter` runs inside `apply_enter_modifiers`, one
        // step *after* this one: the pass it arrives on scans it before it
        // is a copy of anything, and the next pass picks it up — the
        // question below being whether the effect is already registered and
        // not whether the permanent has been looked at.
        //
        // A Mimic that was *cast* no longer reaches that window at all.
        // CR 614.12a puts the choice in front of the arrival, so
        // `finalize_spell` asks while the card is still on the stack and the
        // permanent enters already a copy — there is no pass on which this
        // scan sees it as itself. That is the half of the ordering the spell
        // door stopped needing, and the reason a permanent's own printed
        // statics are composed into the copiable ability list before entry.
        //
        // For the doors that are left, nothing happens in between, which is
        // the part worth knowing and is not luck. `check_copy_on_enter`
        // asks the controller which creature to copy, so it sets a pending
        // and the machine returns on `awaiting_answer` two lines later; the
        // pass that applies the answer begins again at step 0 and reaches
        // this scan and the one at the bottom before `collect_triggers` at
        // step 3. So a Mirror that
        // entered as a Katara *does* multiply the trigger its own arrival
        // caused, and no player is ever offered priority on a board where a
        // copy is missing half its rules text.
        //
        // A token copy is asked nothing and could not be saved that way:
        // `settle_copied_rules_text` hands it its list at step 0, ahead of
        // every scan in the pass, which is why that function runs where it
        // does.
        //
        // A static with a condition on its source (a station symbol's,
        // CR 722.2a) exists only while the condition holds: its effect is
        // registered on the pass that finds it true and removed on the pass
        // that finds it false. Both move the effect generation, which is the
        // projection's cache key, so no filter has to read the source.
        //
        // A permanent that has lost all its abilities (CR 613.1f) keeps only
        // what its statics do in layers 1, 2, 4 and 5: those effects began
        // before layer 6 took the abilities away and go on applying (CR
        // 613.6). The rest — layer 6 on, and every rules effect parked in
        // layer 3 — is gone with the ability, so it lapses like a static
        // whose condition failed. A modifier spanning multiple layers
        // (AnimateNoncreatureArtifact) is registered at its first layer,
        // so its later parts survive with it (CR 613.6). Separate statics
        // remain separate effects and do not share that continuation.
        // That reads the projection, so it is made current first: the effect
        // that took the abilities may have been registered a moment ago.
        self.refresh_characteristics();
        // Not a phased-out permanent: its statics wait parked for it, and a
        // condition on it is not asked while it does not exist.
        let ids =
            self.battlefield_seen()
                .chain(
                    self.offboard_static_candidates
                        .iter()
                        .copied()
                        .filter(|id| {
                            self.object(*id).is_some_and(|object| {
                                !matches!(object.zone, Zone::Battlefield | Zone::OutsideGame)
                            })
                        }),
                );
        let mut to_register = Vec::new();
        let mut lapsed: smallvec::SmallVec<[baylee_core::ids::EffectId; 8]> =
            smallvec::SmallVec::new();
        for id in ids {
            let Some(obj) = self.object(id) else {
                continue;
            };
            let lost = obj.characteristics().abilities_lost.is_some();
            let text_lost = obj.characteristics().rules_text_lost;
            let abilities = obj.printed_abilities(lookup);
            for (index, ability) in abilities.iter().enumerate() {
                let AbilityDef::Static(sa) = ability else {
                    continue;
                };
                if !obj.zone.matches_ref(sa.source_zone) {
                    continue;
                }
                let controller = if matches!(obj.zone, Zone::Battlefield | Zone::Stack) {
                    obj.controller
                } else {
                    obj.owner
                };
                let identity = baylee_core::ids::DamageSourceRef {
                    object: id,
                    version: obj.version,
                };
                let origin = crate::text_changes::TextOrigin::Ability {
                    source: identity,
                    index: index as u32,
                    base: abilities.base_text(index),
                };
                let registered = self
                    .effects
                    .iter()
                    .find(|fx| {
                        fx.source == Some(id)
                            && fx.origin == crate::effects::EffectOrigin::Static
                            && fx.modifier == sa.modifier
                            && self
                                .effect_text_overrides
                                .iter()
                                .find(|(effect, _)| *effect == fx.id)
                                .is_none_or(|(_, text)| *text == origin)
                    })
                    .map(|fx| fx.id);
                if self.static_says_nothing(obj, index, sa, controller, origin) {
                    lapsed.extend(registered);
                    continue;
                }
                if let Some(effect) = registered {
                    // Adopt legacy registrations without an origin sidecar.
                    if !self
                        .effect_text_overrides
                        .iter()
                        .any(|(id, _)| *id == effect)
                    {
                        to_register.push((None, effect, Some(origin)));
                    }
                    continue;
                }
                to_register.push((
                    Some(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(id),
                        controller,
                        origin: crate::effects::EffectOrigin::Static,
                        layer: sa.layer,
                        timestamp: obj.timestamp,
                        duration: if obj.zone == Zone::Battlefield {
                            Duration::WhileSourceOnBattlefield
                        } else if sa.source_zone == baylee_cards_dsl::ZoneRef::BattlefieldOrCommand
                        {
                            Duration::WhileSourceInZone(baylee_cards_dsl::ZoneRef::Command)
                        } else {
                            Duration::WhileSourceInZone(sa.source_zone)
                        },
                        filter: crate::effects::EffectFilter::Dsl(&sa.filter),
                        modifier: sa.modifier,
                    }),
                    baylee_core::ids::EffectId::new(0),
                    Some(origin),
                ));
            }
            if obj.zone != Zone::Battlefield {
                continue;
            }
            for (offset, ability) in abilities.runtime_statics().iter().enumerate() {
                let layer = ability.modifier.layer();
                let origin = crate::text_changes::TextOrigin::Ability {
                    source: baylee_core::ids::DamageSourceRef {
                        object: id,
                        version: obj.version,
                    },
                    index: u32::try_from(abilities.len() + offset).expect("ability index fits u32"),
                    base: ability.base_text,
                };
                let registered = self
                    .effects
                    .iter()
                    .find(|fx| {
                        fx.source == Some(id)
                            && fx.origin == crate::effects::EffectOrigin::Static
                            && fx.modifier == ability.modifier
                            && self
                                .effect_text_overrides
                                .iter()
                                .any(|(effect, text)| *effect == fx.id && *text == origin)
                    })
                    .map(|fx| fx.id);
                if (lost && !outlives_its_ability(layer))
                    || (text_lost && !outlives_its_rules_text(layer))
                {
                    lapsed.extend(registered);
                    continue;
                }
                if registered.is_none() {
                    to_register.push((
                        Some(crate::effects::ContinuousEffect {
                            id: baylee_core::ids::EffectId::new(0),
                            source: Some(id),
                            controller: obj.controller,
                            origin: crate::effects::EffectOrigin::Static,
                            layer,
                            timestamp: obj.timestamp,
                            duration: Duration::WhileSourceOnBattlefield,
                            filter: crate::effects::EffectFilter::object(self, id),
                            modifier: ability.modifier,
                        }),
                        baylee_core::ids::EffectId::new(0),
                        Some(origin),
                    ));
                }
            }
        }
        let (emblems, lapsed_emblems) = emblem_statics(self, lookup);
        lapsed.extend(lapsed_emblems);
        if !lapsed.is_empty() {
            self.end_effects(self.last_event_before_a_lapse(), |effect| {
                lapsed.contains(&effect.id)
            });
        }
        to_register.extend(
            emblems
                .into_iter()
                .map(|effect| (Some(effect), baylee_core::ids::EffectId::new(0), None)),
        );
        for (effect, existing, origin) in to_register {
            let id = effect.map_or(existing, |effect| self.effects.register(effect));
            if let Some(origin) = origin {
                self.effect_text_overrides.push((id, origin));
            }
        }
        crate::effects::sync_granted_statics(self);
        crate::effects::sync_granted_activated(self, lookup);
        self.sync_replacement_rules(lookup);
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::note_sources(self, lookup);
    }

    /// Whether the static ability `sa`, at `index` of `obj`, says nothing now:
    /// `obj` lost it and it is not one that goes on (CR 613.6), or its condition
    /// does not hold.
    fn static_says_nothing(
        &self,
        obj: &crate::object::GameObject,
        index: usize,
        sa: &baylee_cards_dsl::StaticAbility,
        controller: PlayerId,
        origin: crate::text_changes::TextOrigin,
    ) -> bool {
        let now = obj.characteristics();
        let lost =
            now.abilities_lost.is_some() || crate::layers::ability_is_lost(self, obj, index as u32);
        (lost && !outlives_its_ability(sa.layer))
            || (now.rules_text_lost && !outlives_its_rules_text(sa.layer))
            || sa.condition.is_some_and(|condition| {
                let context = crate::text_changes::RuleContext {
                    source: obj.id,
                    text: origin.resolve(&self.text_changes),
                    resolved_name: None,
                    resolved_subtype: None,
                    reference: None,
                    event_mana_value: None,
                };
                !crate::eval::condition_holds_with_context(self, controller, context, condition)
            })
    }

    /// The effects that grant or repeat triggered abilities and that the next
    /// [`Self::sync_board_rules`] would end although their source is still
    /// there. Asked between two instructions, where it changes nothing.
    pub(crate) fn lapsed_trigger_grants(
        &self,
    ) -> smallvec::SmallVec<[baylee_core::ids::EffectId; 4]> {
        self.effects
            .iter()
            .filter(|fx| crate::trigger::ended_grants::is_about_triggering(&fx.modifier))
            .filter(|fx| self.static_has_lapsed(fx))
            .map(|fx| fx.id)
            .collect()
    }

    fn static_has_lapsed(&self, fx: &crate::effects::ContinuousEffect) -> bool {
        use crate::effects::EffectOrigin;
        let source = fx.source.and_then(|id| self.object(id));
        let Some(source) = source.filter(|object| object.zone == Zone::Battlefield) else {
            return false;
        };
        if let EffectOrigin::GrantedStatic(grant) = fx.origin {
            return !self.effects.iter().any(|by| {
                by.id == grant
                    && !self.static_has_lapsed(by)
                    && crate::effects::granted_static_for(self, by, source).is_some()
            });
        }
        let text = self
            .effect_text_overrides
            .iter()
            .find(|(id, _)| *id == fx.id);
        let Some(&(_, origin)) = text.filter(|_| fx.origin == EffectOrigin::Static) else {
            return false;
        };
        let crate::text_changes::TextOrigin::Ability {
            source: of, index, ..
        } = origin
        else {
            return false;
        };
        let index = index as usize;
        let abilities = source.printed_abilities(self.bases.as_ref());
        of.version == source.version
            && matches!(abilities.iter().nth(index), Some(AbilityDef::Static(sa))
                if self.static_says_nothing(source, index, sa, source.controller, origin))
    }

    /// Drops the replacement rules of sources that left the battlefield,
    /// phased out (CR 702.26b) or lost their abilities (CR 613.1f) and
    /// registers the new ones. A permanent that phases in is scanned again
    /// like one that arrived, so its rules come back from its abilities.
    fn sync_replacement_rules(&mut self, lookup: &impl CardLookup) {
        if !self.replacement_rules.is_empty() {
            let arena = &self.arena;
            self.replacement_rules.retain(|r| {
                arena.get(r.source).is_some_and(|o| {
                    o.zone == Zone::Battlefield
                        && !o.status.contains(crate::object::Status::PHASED_OUT)
                        && o.characteristics().abilities_lost.is_none()
                        && !o.characteristics().rules_text_lost
                })
            });
        }
        let mut rules_to_add: smallvec::SmallVec<[crate::state::ReplacementEntry; 4]> =
            smallvec::SmallVec::new();
        for id in self.battlefield_seen() {
            let Some(obj) = self.object(id) else {
                continue;
            };
            for ability in obj.abilities(lookup) {
                let AbilityDef::Replacement(rule) = ability else {
                    continue;
                };
                if self
                    .replacement_rules
                    .iter()
                    .any(|r| r.source == id && r.rule == *rule)
                {
                    continue;
                }
                rules_to_add.push(crate::state::ReplacementEntry {
                    source: id,
                    controller: obj.controller,
                    rule: *rule,
                });
            }
        }
        self.replacement_rules.extend(rules_to_add);
    }
}

/// The engine's own steps, named for the card test crates (`test-support`) and
/// their kit: the steps stay the engine's, these only call them.
#[cfg(any(test, feature = "test-support"))]
impl<L: CardLookup, D: crate::engine::LoopDetection> Engine<L, D> {
    #[doc(hidden)]
    pub fn sync_static_effects_for_tests(&mut self) {
        self.sync_static_effects();
    }
}
