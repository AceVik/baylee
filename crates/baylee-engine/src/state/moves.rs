//! Objects changing zones, and what is remembered of them as they go.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::object::Status;

mod revealed_draws;
mod sacrifice;

impl GameState {
    /// Transfer this casting's delve links to the permanent it actually becomes.
    /// A card that left exile and came back in response has a different version.
    fn finish_delve_links(&mut self, host: ObjectId, to: Zone) {
        use crate::object::Rider;
        let Some(spell) = self.object_mut(host) else {
            return;
        };
        let mut exiles = smallvec::SmallVec::<[_; 4]>::new();
        spell.riders.retain(|rider| {
            if let Rider::DelvedCard(card) = rider {
                if to == Zone::Battlefield {
                    exiles.push(*card);
                }
                false
            } else {
                true
            }
        });
        let version = Rider::version_of(spell);
        for exile in exiles {
            if let Some(card) = self
                .object_mut(exile.object)
                .filter(|o| o.version == exile.version && o.zone == Zone::Exile)
            {
                let link = Rider::ExiledWith { host, version };
                if !card.riders.contains(&link) {
                    card.riders.push(link);
                }
            }
        }
    }

    /// Returns every exiled card whose link `ends` says has ended to the
    /// battlefield, under its owner's control, and forgets the link.
    ///
    /// The one way back for a card exiled with a link, whatever ended it:
    /// an effect of the host (`Effect::ReturnLinkedToBattlefield`), a new
    /// monarch ([`Self::set_monarch`]), or the host leaving the battlefield
    /// ([`Self::return_what_departed_hosts_held`]). `ends` is asked with the
    /// host and the link's `until`.
    ///
    /// Under its owner's control because every sentence that reaches here
    /// says so or says nothing (CR 610.3c), and written where it arrives: the
    /// default the card last had on the battlefield is whoever put it there,
    /// which after a reanimation or a blink "under your control" may not be
    /// its owner.
    pub(crate) fn return_linked(
        &mut self,
        ends: impl Fn(&Self, ObjectId, Option<crate::object::LinkUntil>) -> bool,
    ) {
        let mut returning = Vec::new();
        for seat in 0..self.players.len() {
            let p = PlayerId::new(seat as u8);
            for &card in self.zones.list(ZoneLocation::Exile(p)) {
                let ended = self.object(card).and_then(|o| {
                    o.riders.iter().find_map(|r| match *r {
                        crate::object::Rider::Linked { host, until } if ends(self, host, until) => {
                            Some((host, until))
                        }
                        _ => None,
                    })
                });
                if let Some((host, until)) = ended {
                    returning.push((card, host, until));
                }
            }
        }
        for (card, host, until) in returning {
            let owner = self.object(card).map(|card| card.owner);
            let to = match (until, owner) {
                (Some(crate::object::LinkUntil::HostLeavesToHand), Some(owner)) => {
                    ZoneLocation::Hand(owner)
                }
                (Some(crate::object::LinkUntil::HostLeavesToGraveyard), Some(owner)) => {
                    ZoneLocation::Graveyard(owner)
                }
                _ => ZoneLocation::Battlefield,
            };
            if let Some(obj) = self.object_mut(card) {
                if to == ZoneLocation::Battlefield {
                    obj.kind = crate::object::ObjectKind::Permanent;
                }
                obj.riders.retain(
                    |r| !matches!(r, crate::object::Rider::Linked { host: h, .. } if *h == host),
                );
                obj.set_controller(obj.owner);
            }
            let since = self.journal.last_seq();
            let _ = self.move_object(card, to, ZonePosition::Top, Cause::Effect);
            // COMPAT(rules_revision 6): below it a card that came back while
            // an effect resolved counted as moved by that effect.
            if self.rules_revision >= 6 && self.active_exiler.is_some() {
                let moved = self.journal.entries().iter().filter(|entry| {
                    entry.seq > since
                        && matches!(entry.event, GameEvent::ZoneChanged { object, .. } if object == card)
                });
                let moved: Vec<u64> = moved.map(|entry| entry.seq).collect();
                self.linked_returns.extend(moved);
            }
        }
    }

    /// Returns what was exiled "until this creature leaves the battlefield"
    /// by a host that is no longer on it (CR 610.3).
    ///
    /// The return is the second one-shot effect CR 610.3 creates
    /// "immediately after the specified event", and not a triggered ability,
    /// so it is done at the event itself: [`Self::move_object`] calls this
    /// as a permanent leaves the battlefield, before anything else can
    /// happen (a state-based action, a trigger, the rest of the resolution
    /// that moved it), and `sba::eliminate_player` calls it once what the
    /// departed player owned has left the game with them (CR 800.4a). Those
    /// are the only two ways off the battlefield, which is what makes asking
    /// "is the host still there" enough: a host that was blinked is asked
    /// in the moment it is in exile, before it comes back as a new object.
    pub(crate) fn return_what_departed_hosts_held(&mut self) {
        let before = self.journal.len();
        self.return_linked(|state, host, until| {
            matches!(
                until,
                Some(
                    crate::object::LinkUntil::HostLeaves
                        | crate::object::LinkUntil::HostLeavesToHand
                        | crate::object::LinkUntil::HostLeavesToGraveyard
                )
            ) && state
                .object(host)
                .is_none_or(|h| h.zone != Zone::Battlefield)
        });
        // COMPAT(rules_revision 6): below it what came back counted as moved
        // by the instruction that made the host leave.
        if self.rules_revision >= 6 {
            self.journal.set_aside(before);
        }
        // phasing: returning held permanents must find the phased-out objects themselves.
        let phased: Vec<(ObjectId, bool)> = self
            .zones
            .list(ZoneLocation::Battlefield)
            .iter()
            .copied()
            .filter_map(|id| {
                let obj = self.object(id)?;
                if !obj.status.contains(crate::object::Status::PHASED_OUT) {
                    return None;
                }
                obj.riders.iter().find_map(|rider| match *rider {
                    crate::object::Rider::PhasedOutUntilHostLeaves {
                        host,
                        tap_on_phase_in,
                    } if self
                        .object(host)
                        .is_none_or(|h| h.zone != Zone::Battlefield) =>
                    {
                        Some((id, tap_on_phase_in))
                    }
                    _ => None,
                })
            })
            .collect();
        for (card, tap_on_phase_in) in phased {
            self.phase_in(card);
            let is_back = self
                .object(card)
                .is_some_and(|o| !o.status.contains(crate::object::Status::PHASED_OUT));
            if tap_on_phase_in && is_back && self.set_tapped(card, true) {
                self.record_tap_event(card, true, Cause::Effect);
            }
        }
    }

    fn flashback_destination(&self, id: ObjectId, from: Zone, to: ZoneLocation) -> ZoneLocation {
        if from == Zone::Stack
            && to.zone() != Zone::Stack
            && let Some(obj) = self.object(id)
            && obj.riders.contains(&crate::object::Rider::Flashback)
        {
            ZoneLocation::Exile(obj.owner)
        } else {
            to
        }
    }

    /// Keep the source's last attachment on waiting abilities before it
    /// leaves or phases out (CR 113.7a, 608.2h). Later appearances of either
    /// handle cannot substitute for the captured incarnations.
    pub(crate) fn remember_source_attachment(&mut self, id: ObjectId) {
        let Some(source) = self.object(id) else {
            return;
        };
        let source_version = source.version;
        let player_attachment = source
            .attached_player()
            .map(crate::object::Rider::SourceAttachmentPlayerLki);
        let attachment = source.attached_to.and_then(|host| {
            self.object(host).map(|object| {
                let version = if object.zone == Zone::Battlefield {
                    object.version
                } else {
                    self.ltb_versions
                        .iter()
                        .find(|(id, _)| *id == host)
                        .map_or(object.version, |(_, version)| *version)
                };
                [
                    crate::object::Rider::SourceAttachmentLki(host),
                    crate::object::Rider::SourceAttachmentVersion(version),
                ]
            })
        });
        let stack_len = self.zones.list(ZoneLocation::Stack).len();
        for idx in 0..stack_len {
            let waiting = self.zones.list(ZoneLocation::Stack)[idx];
            if self.object(waiting).is_some_and(|ability| {
                ability.ability.is_some_and(|loc| loc.source == id)
                    && ability
                        .riders
                        .contains(&crate::object::Rider::AbilitySourceVersion(source_version))
            }) && let Some(ability) = self.object_mut(waiting)
            {
                ability.riders.retain(|rider| {
                    !matches!(
                        rider,
                        crate::object::Rider::SourceAttachmentLki(_)
                            | crate::object::Rider::SourceAttachmentVersion(_)
                            | crate::object::Rider::SourceAttachmentPlayerLki(_)
                    )
                });
                ability.riders.extend(attachment.into_iter().flatten());
                if let Some(player_rider) = player_attachment {
                    ability.riders.push(player_rider);
                }
            }
        }
    }

    /// Capture source information on its waiting abilities before this incarnation leaves.
    fn remember_ability_source(&mut self, id: ObjectId) {
        self.remember_source_attachment(id);
        let power = self
            .object(id)
            .and_then(|o| o.characteristics().power)
            .unwrap_or(0);
        let stack_len = self.zones.list(ZoneLocation::Stack).len();
        for idx in 0..stack_len {
            let waiting = self.zones.list(ZoneLocation::Stack)[idx];
            if self.object(waiting).is_some_and(|obj| {
                obj.ability.is_some_and(|loc| loc.source == id) && obj.source_power_lki.is_none()
            }) && let Some(obj) = self.object_mut(waiting)
            {
                obj.source_power_lki = Some(power);
            }
        }
    }

    /// Writes down what `id` was, one statement before the move erases it.
    ///
    /// The three look-back stores are one job and are done in one place
    /// because they share the moment: a leaves-the-battlefield or dies
    /// trigger fires from the zone the permanent has *arrived* in, and the
    /// game looks back at what was true "immediately prior to the event"
    /// (CR 603.10a). That is here — before the block at the bottom of
    /// [`move_object`] gives the copy back, empties `counters` and clears
    /// every other field only a permanent can have, and before the
    /// state-based actions that would unattach the Equipment.
    ///
    /// Each store is cleared for this object on **every** move and written
    /// again only on a departure from the battlefield, so each describes the
    /// last such departure and no earlier one.
    /// Who `id` was in combat with as it left the battlefield (Abu Ja'far:
    /// "destroy all creatures blocking or blocked by it", read as it last
    /// existed, CR 608.2h): [`GameState::ltb_combat`].
    fn record_combat_partners(&mut self, id: ObjectId, from_zone: Zone) {
        self.ltb_combat.retain(|(other, _)| *other != id);
        if from_zone != Zone::Battlefield {
            return;
        }
        let partners: Vec<(baylee_core::ids::DamageSourceRef, bool)> = self
            .combat
            .blockers
            .iter()
            .filter_map(|b| {
                let (partner, blocks_it) = if b.attacker == id {
                    (b.blocker, true)
                } else if b.blocker == id {
                    (b.attacker, false)
                } else {
                    return None;
                };
                self.source_identity(partner).map(|r| (r, blocks_it))
            })
            .collect();
        if !partners.is_empty() {
            self.ltb_combat.push((id, partners));
        }
    }

    fn record_last_known(&mut self, id: ObjectId, from_zone: Zone) {
        self.ltb_mana_values.retain(|(other, _)| *other != id);
        self.ltb_controllers.retain(|(other, _)| *other != id);
        self.ltb_powers.retain(|(other, _)| *other != id);
        if from_zone == Zone::Battlefield
            && let Some(object) = self.object(id)
        {
            let controller = object.controller;
            let characteristics = object.characteristics();
            let (mana_value, power) = (characteristics.mana_value(), characteristics.power);
            self.ltb_mana_values.push((id, mana_value));
            if let Some(power) = power {
                self.ltb_powers.push((id, power));
            }
            self.ltb_controllers.push((id, controller));
        }
        if from_zone == Zone::Battlefield {
            self.remember_ability_source(id);
        }
        if from_zone == Zone::Battlefield
            && let Some(source) = self.object(id)
        {
            let (version, power) = (source.version, source.characteristics().power.unwrap_or(0));
            let stack_len = self.zones.list(ZoneLocation::Stack).len();
            for idx in 0..stack_len {
                let waiting = self.zones.list(ZoneLocation::Stack)[idx];
                if self
                    .object(waiting)
                    .is_some_and(|ability| ability.event_object == Some(id))
                    && let Some(ability) = self.object_mut(waiting)
                {
                    for rider in &mut ability.riders {
                        if let crate::object::Rider::EventObjectIdentity(v, p) = rider
                            && *v == version
                        {
                            *p = power;
                        }
                    }
                }
            }
        }
        // What the object could *do*.
        let departing = self.object(id).and_then(|o| {
            o.own_abilities
                .as_ref()
                .map(|abilities| crate::object::AbilityList {
                    acquisition: o.rules_acquisition(),
                    abilities: abilities.into(),
                    printed: o.own_origin.and_then(crate::object::AbilityOrigin::printed),
                    token: o.own_origin.and_then(crate::object::AbilityOrigin::token),
                })
        });
        if from_zone == Zone::Battlefield {
            self.ltb_versions.retain(|(other, _)| *other != id);
            if let Some(o) = self.object(id) {
                self.ltb_versions.push((id, o.version));
            }
        }
        self.ltb_abilities.retain(|(other, _)| *other != id);
        if from_zone == Zone::Battlefield
            && let Some(abilities) = departing
        {
            self.ltb_abilities.push((id, abilities));
        }
        // What it wore. Undying and persist ask this of a creature that is
        // already in the graveyard, where the answer no longer exists.
        let departing_counters = self.object(id).map(|o| o.counters.clone());
        self.ltb_counters.retain(|(other, _)| *other != id);
        if from_zone == Zone::Battlefield
            && let Some(counters) = departing_counters
            && !counters.is_empty()
        {
            self.ltb_counters.push((id, counters));
        }
        self.record_combat_partners(id, from_zone);
        // What it was.
        self.ltb_characteristics.retain(|(other, _)| *other != id);
        if from_zone == Zone::Battlefield
            && let Some(was) = self.object(id).map(|o| o.characteristics().clone())
        {
            self.ltb_characteristics.push((id, was));
        }
        // What was attached to it.
        self.ltb_attachments.retain(|(other, _)| *other != id);
        if from_zone == Zone::Battlefield {
            // A phased-out Aura was attached to nothing the rules can
            // see (CR 702.26b), so nothing looks back at it.
            let worn: Vec<ObjectId> = self
                .battlefield_seen()
                .filter(|other| {
                    self.object(*other)
                        .is_some_and(|o| o.attached_to == Some(id))
                })
                .collect();
            if !worn.is_empty() {
                self.ltb_attachments.push((id, worn));
            }
        }
    }

    /// Who controlled `id`, the way CR 608.2h reads an object an effect
    /// needs information from: the controller it had as it last existed on
    /// the battlefield if that is where it last left, and its controller now
    /// otherwise. `None` for an object that is gone and left no record.
    ///
    /// "Exile target creature. Its controller creates …" (Crib Swap) and
    /// "Exile target creature. Its controller gains life …" (Swords to
    /// Plowshares) read the second sentence after the first has moved the
    /// creature, and the field on the exiled card is no answer: nothing
    /// controls a card in exile, the field holds whatever the last refresh
    /// left there, and a refresh that reaches every zone (any effect whose
    /// filter names another zone) settles it to the card's default. After a
    /// steal that is the player it was stolen from.
    ///
    /// [`Self::ltb_controllers`] is cleared at every move and written only
    /// by a departure from the battlefield, so an entry is always the last
    /// word: a creature still on the battlefield, or a spell on the stack,
    /// has none and answers with the controller it has now.
    #[must_use]
    pub fn last_known_controller(&self, id: ObjectId) -> Option<PlayerId> {
        self.ltb_controllers
            .iter()
            .find(|(object, _)| *object == id)
            .map(|(_, seat)| *seat)
            .or_else(|| self.object(id).map(|o| o.controller))
    }

    /// Whether a static permission makes this player's library top public.
    #[must_use]
    pub fn library_top_revealed(&self, player: PlayerId) -> bool {
        self.effects.may_reveal_or_change_hand_size()
            && self.effects.iter().any(|fx| {
                (matches!(
                    fx.modifier,
                    baylee_cards_dsl::Modifier::RevealAllLibraryTops
                ) || (fx.controller == player
                    && matches!(fx.modifier, baylee_cards_dsl::Modifier::RevealLibraryTop)))
                    && fx.source.is_none_or(|source| {
                        self.object(source).is_some_and(|o| {
                            (o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT))
                                || (o.zone == Zone::Command
                                    && o.characteristics()
                                        .types
                                        .contains(baylee_core::types::TypeSet::PLANE))
                        })
                    })
            })
    }

    /// Whether continuous rules reveal this player's entire hand publicly.
    #[must_use]
    pub fn hand_revealed(&self, player: PlayerId) -> bool {
        !self.has_left(player)
            && (self.hands_revealed()
                || (self.effects.may_reveal_or_change_hand_size()
                    && self.effects.iter().any(|fx| {
                        let applies = match fx.modifier {
                            baylee_cards_dsl::Modifier::RevealYourHand => fx.controller == player,
                            baylee_cards_dsl::Modifier::RevealOpponentsHands => {
                                self.is_opponent(player, fx.controller)
                            }
                            _ => false,
                        };
                        applies
                            && fx.source.is_none_or(|source| {
                                self.object(source).is_some_and(|o| {
                                    o.zone == Zone::Battlefield
                                        && !o.status.contains(Status::PHASED_OUT)
                                })
                            })
                    })))
    }

    /// Runs `f` with `active_exiler` transiently scoped to `exiler` so any
    /// exile moves performed inside stamp `Rider::ExiledBy(exiler)` when tracked.
    pub(crate) fn with_exiler<R>(&mut self, exiler: PlayerId, f: impl FnOnce(&mut Self) -> R) -> R {
        let prev = self.active_exiler.replace(exiler);
        let out = f(self);
        self.active_exiler = prev;
        out
    }

    /// Whether an individual card in a hand is revealed by an effect on it
    /// (e.g. Firestorm Phoenix), by a miracle reveal (CR 702.94b) or by a
    /// whole-hand reveal.
    #[must_use]
    pub fn hand_card_revealed(&self, card: ObjectId) -> bool {
        self.object(card).is_some_and(|o| {
            o.zone == Zone::Hand
                && (o
                    .riders
                    .contains(&crate::object::Rider::RevealedInHandCantPlayUntilTurn)
                    || o.riders
                        .contains(&crate::object::Rider::RevealedFromOpeningHand)
                    || self.miracle_reveals.iter().any(|reveal| {
                        reveal.revealed
                            && reveal.card.object == card
                            && reveal.card.version == o.version
                    })
                    || o.zone_owner.is_some_and(|owner| self.hand_revealed(owner)))
        })
    }

    /// The miracle trigger `ability` has gone on the stack for the reveal of
    /// `card`: the reveal now lasts as long as that trigger is there.
    pub(crate) fn bind_miracle_trigger(
        &mut self,
        card: baylee_core::ids::DamageSourceRef,
        ability: ObjectId,
    ) {
        if let Some(reveal) = self
            .miracle_reveals
            .iter_mut()
            .find(|reveal| reveal.card == card && reveal.original_trigger.is_none())
        {
            reveal.original_trigger = Some(ability);
            if let Some(object) = self.object_mut(ability) {
                object.riders.push(crate::object::Rider::MiracleTrigger);
            }
        }
    }

    /// `ability` leaves the stack, resolved, countered or removed. The
    /// original miracle trigger takes its reveal with it (CR 702.94b); a
    /// copy of it may still resolve on the cost it captured, but keeps the
    /// card revealed no longer.
    pub(crate) fn miracle_trigger_leaves(&mut self, ability: ObjectId) {
        if self.miracle_reveals.is_empty() {
            return;
        }
        for reveal in &mut self.miracle_reveals {
            if reveal.original_trigger == Some(ability) {
                reveal.revealed = false;
            }
        }
        self.prune_miracle_reveals(Some(ability));
    }

    /// Drops the reveals nothing holds any more: those no longer revealed
    /// with no miracle trigger of theirs (or copy) on the stack but
    /// `leaving`, and those for a card no longer in a hand as the
    /// incarnation that was revealed (cast, or a hand that left the game
    /// with its player).
    fn prune_miracle_reveals(&mut self, leaving: Option<ObjectId>) {
        let remaining: Vec<_> = self
            .zones
            .list(ZoneLocation::Stack)
            .iter()
            .copied()
            .filter(|id| Some(*id) != leaving)
            .filter_map(|id| {
                let object = self.object(id)?;
                if !object
                    .riders
                    .contains(&crate::object::Rider::MiracleTrigger)
                {
                    return None;
                }
                let source = object.ability?.source;
                let version = object.riders.iter().find_map(|rider| match rider {
                    crate::object::Rider::AbilitySourceVersion(version) => Some(*version),
                    _ => None,
                })?;
                Some(baylee_core::ids::DamageSourceRef {
                    object: source,
                    version,
                })
            })
            .collect();
        let keep: Vec<bool> = self
            .miracle_reveals
            .iter()
            .map(|reveal| {
                let in_hand = self.object(reveal.card.object).is_some_and(|object| {
                    object.zone == Zone::Hand && object.version == reveal.card.version
                });
                in_hand && (reveal.revealed || remaining.contains(&reveal.card))
            })
            .collect();
        let mut keep = keep.into_iter();
        self.miracle_reveals
            .retain(|_| keep.next().unwrap_or(false));
    }

    /// Whether a continuous rule makes every player's hand public.
    #[must_use]
    pub fn hands_revealed(&self) -> bool {
        self.effects.may_reveal_or_change_hand_size()
            && self.effects.iter().any(|fx| {
                matches!(fx.modifier, baylee_cards_dsl::Modifier::RevealAllHands)
                    && fx.source.is_none_or(|source| {
                        self.object(source).is_some_and(|o| {
                            o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
                        })
                    })
            })
    }

    /// Battlefield information before a simultaneous destruction starts.
    #[doc(hidden)]
    pub fn departure_snapshot(
        &self,
        id: ObjectId,
    ) -> Option<crate::damage_history::BattlefieldDeparture> {
        let object = self.object(id).filter(|o| o.zone == Zone::Battlefield)?;
        Some(crate::damage_history::BattlefieldDeparture {
            subtypes: object.characteristics().subtypes,
            damage: self.damage_death_snapshot(id),
            event: crate::event::Departure {
                sacrificed: false,
                was_attacking: self.combat.is_attacking(id),
                // COMPAT(rules_revision 6): below it a blocker that died was
                // no longer asked whether it had been blocking.
                was_blocking: self.rules_revision >= 6
                    && self.combat.blockers.iter().any(|b| b.blocker == id),
                return_keywords: crate::trigger::return_keyword_counts(self, object),
                modular_instances: crate::layers::keyword_instances(
                    self,
                    object,
                    baylee_cards_dsl::KeywordSet::MODULAR,
                ),
                version: object.version,
                power: object.characteristics().power.unwrap_or(0),
                controller: object.controller,
                toughness: object.characteristics().toughness.unwrap_or(0),
                attachments: self
                    .battlefield_seen()
                    .filter(|other| {
                        self.object(*other)
                            .is_some_and(|o| o.attached_to == Some(id))
                    })
                    .collect(),
                was_ring_bearer_of: self
                    .players
                    .iter()
                    .find_map(|p| (p.ring_bearer == Some(id)).then_some(p.id)),
            },
        })
    }

    /// Moves an object between zones (CR 400.7: `version` bumps — it
    /// becomes a new object for rules that track identity).
    ///
    /// # Errors
    /// [`StateError::NoSuchObject`] for stale or unknown handles.
    ///
    /// # Panics
    /// Internal invariant violations (existence is checked above).
    #[allow(clippy::too_many_lines)] // one reset per field CR 400.7 clears
    pub fn move_object(
        &mut self,
        id: ObjectId,
        to: ZoneLocation,
        pos: ZonePosition,
        cause: Cause,
    ) -> Result<ObjectId, StateError> {
        self.move_object_with_departure(id, to, pos, cause, None)
    }

    /// A batch move supplies the battlefield information captured before any
    /// member of the simultaneous event left.
    #[allow(clippy::too_many_lines)] // one reset per field CR 400.7 clears
    #[doc(hidden)]
    pub fn move_object_with_departure(
        &mut self,
        id: ObjectId,
        to: ZoneLocation,
        pos: ZonePosition,
        cause: Cause,
        departure: Option<crate::damage_history::BattlefieldDeparture>,
    ) -> Result<ObjectId, StateError> {
        self.move_card(id, to, pos, cause, departure, false)
    }

    #[allow(clippy::too_many_lines)] // one reset per field CR 400.7 clears
    fn move_card(
        &mut self,
        id: ObjectId,
        to: ZoneLocation,
        pos: ZonePosition,
        cause: Cause,
        departure: Option<crate::damage_history::BattlefieldDeparture>,
        drawn: bool,
    ) -> Result<ObjectId, StateError> {
        let (from_zone, from_player) = {
            let obj = self.object(id).ok_or(StateError::NoSuchObject(id))?;
            (obj.zone, obj.zone_owner.unwrap_or(obj.owner))
        };
        if from_zone == Zone::Battlefield {
            self.capture_entry_history();
        }
        let committing_cohort = self.entries.committing_simultaneous(id);
        // A staged entry was permitted before any cohort member moved.
        // Static abilities of earlier commits cannot change that same event.
        let blocked_entry = !committing_cohort
            && from_zone != Zone::Battlefield
            && to == ZoneLocation::Battlefield
            && self.effects.may_change_cast_timing_or_lock()
            && self.object(id).is_some_and(|o| {
                self.effects.iter().any(|fx| match fx.modifier {
                    baylee_cards_dsl::Modifier::CantEnterBattlefield(filter) => {
                        crate::eval::matches(
                            filter,
                            self,
                            o,
                            fx.controller,
                            fx.source.unwrap_or(id),
                        )
                    }
                    _ => false,
                })
            });
        if blocked_entry && from_zone != Zone::Stack {
            if let Some(o) = self.object_mut(id) {
                o.kind = ObjectKind::Card;
            }
            return Ok(id);
        }
        if !blocked_entry
            && from_zone != Zone::Battlefield
            && to == ZoneLocation::Battlefield
            && crate::entry::defer(self, id, pos, cause)
        {
            return Ok(id);
        }
        // CR 303.4i / CR 608.3e: an Aura forbidden from enchanting its intended
        // host or a permanent forbidden from entering the battlefield does not
        // enter at all. A spell goes to its owner's graveyard; an object coming
        // from another zone stays where it was.
        let blocked_aura = !committing_cohort
            && !blocked_entry
            && from_zone != Zone::Battlefield
            && to == ZoneLocation::Battlefield
            && self.object(id).is_some_and(|o| {
                o.characteristics()
                    .subtypes
                    .contains(baylee_core::generated::subtypes::enchantment::AURA)
                    && (o.attached_to.is_some_and(|host| {
                        !crate::eval::permits_enchantment(self, host, id)
                            || !crate::permanent_guards::permits_new_enchantment(self, host, id)
                    }) || o.attached_player().is_some_and(|player| {
                        self.has_left(player)
                            || crate::eval::player_protected_from(self, player, id)
                    }))
            });
        let to = if blocked_entry || blocked_aura {
            if let Some(o) = self.object_mut(id) {
                o.attached_to = None;
                o.set_attached_player(None);
                o.kind = ObjectKind::Card;
            }
            if from_zone != Zone::Stack {
                return Ok(id);
            }
            ZoneLocation::Graveyard(self.object(id).expect("checked above").owner)
        } else {
            to
        };
        // CR 903.9b, applied here because here is the only place it can be
        // applied: the card must never reach the hand or the library it was
        // headed for. The answer was taken before the effect ran; all that
        // is left is to spend it.
        let to = self.flashback_destination(id, from_zone, to);
        let to = crate::replacement::departure::destination(self, id, to);
        let requested = to;
        let to = self.take_commander_redirect(id, to);
        let commander_redirected = to != requested;
        let replacement = crate::replacement::graveyard_destination(self, id, to);
        let to = replacement.destination;
        let exile_counter = replacement.exile_counter;
        let revealed_in_hand = replacement.revealed_in_hand;
        let shuffle_into_library = replacement.shuffle_into_library;
        let reveal_on_shuffle = replacement.reveal_on_shuffle;
        let exile_link_source = replacement.link_source;
        let insert_pos = replacement.position.unwrap_or(pos);
        let replacement_reveal = replacement.reveal;
        let exile_rider = replacement.exile_rider;
        let component_destination = if commander_redirected { requested } else { to };
        let from_loc = ZoneLocation::of(from_zone, from_player);
        // CR 400.7, CR 614.6: a card already in its owner's library whose move
        // to the graveyard is replaced with shuffling into that library never
        // changes zones; reveal it (when printed) and shuffle the library.
        if shuffle_into_library && from_loc == to {
            if let ZoneLocation::Library(owner) = to {
                if reveal_on_shuffle
                    || (self.library_top_revealed(from_player)
                        && self.zones.list(from_loc).last() == Some(&id))
                {
                    self.journal.record(GameEvent::Revealed {
                        player: owner,
                        cards: vec![id],
                    });
                }
                self.shuffle_library(owner);
            }
            return Ok(id);
        }
        // A creature dies when it is put into a graveyard from the
        // battlefield (CR 700.4), and whether it was a creature is what it
        // was there: a land an effect animated dies as a creature, and the
        // card in the graveyard is a land. Asked before the move clears its
        // projection.
        let departing_lki_power = if from_zone == Zone::Battlefield {
            self.object(id).and_then(|o| o.characteristics().power)
        } else {
            None
        };
        let dies_as_a_creature = from_zone == Zone::Battlefield
            && to.zone() == Zone::Graveyard
            && self.object(id).is_some_and(|o| {
                o.characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::CREATURE)
            });
        // Record each exposed card before it leaves, including each draw of
        // a multi-card draw. Only the top was public, never the whole library.
        if from_zone == Zone::Library
            && self.library_top_revealed(from_player)
            && self.zones.list(from_loc).last() == Some(&id)
        {
            self.journal.record(GameEvent::Revealed {
                player: from_player,
                cards: vec![id],
            });
        }
        if from_zone == Zone::Battlefield {
            self.before_departure();
        }
        let departure = departure.or_else(|| self.departure_snapshot(id));
        if from_zone == Zone::Battlefield
            && to.zone() != Zone::Battlefield
            && let Some(snapshot) = departure
                .as_ref()
                .filter(|snapshot| snapshot.event.sacrificed)
        {
            for subtype in snapshot.subtypes.iter() {
                let count = self
                    .per_turn
                    .sacrificed_subtypes
                    .entry((snapshot.event.controller, subtype))
                    .or_default();
                *count = count.saturating_add(1);
            }
            if let Some(object) = self.object(id) {
                let mut frozen = object.clone();
                let mut chars = object.characteristics().clone();
                chars.subtypes = snapshot.subtypes;
                frozen.base = std::sync::Arc::new(chars);
                frozen.cache.clear();
                frozen.controller = snapshot.event.controller;
                let source = baylee_core::ids::DamageSourceRef {
                    object: id,
                    version: snapshot.event.version,
                };
                self.per_turn.sacrificed_permanents.items.push(
                    crate::state::SacrificedPermanentRecord {
                        source,
                        controller: snapshot.event.controller,
                        snapshot: std::sync::Arc::new(frozen),
                    },
                );
            }
        }
        let departed = if from_zone == Zone::Battlefield && to.zone() != Zone::Battlefield {
            self.object(id)
                .map(|object| super::entry_history::freeze_departure(object, departure.as_ref()))
        } else if from_zone != to.zone()
            && to.zone() != Zone::Battlefield
            && matches!(
                from_zone,
                Zone::Graveyard | Zone::Stack | Zone::Command | Zone::Exile
            )
        {
            self.object(id)
                .filter(|object| !object.status.contains(crate::object::Status::FACE_DOWN))
                .map(|object| {
                    let seat = if from_zone == Zone::Stack {
                        object.controller
                    } else {
                        object.owner
                    };
                    (super::entry_history::freeze_object(object), seat)
                })
        } else {
            None
        };
        if from_zone == Zone::Battlefield
            && to.zone() != Zone::Battlefield
            && let Some(object) = self.object(id)
        {
            let controller = object.controller;
            self.per_turn.revolt[usize::from(controller.get())] = true;
        }
        self.remember_damage_source(id);
        let previous_source = self.source_identity(id);
        if from_zone == Zone::Battlefield && to.zone() != Zone::Battlefield {
            crate::artifact_animation::retain_departing_song(self, id);
        }
        if from_zone == Zone::Library && from_loc != to {
            self.leaving_library(from_player, id, to.zone(), drawn);
        }
        self.zones.remove(id, from_loc);
        self.timestamp += 1;
        let ts = self.timestamp;
        self.record_last_known(id, from_zone);
        if from_zone == Zone::Battlefield && to.zone() != Zone::Battlefield {
            for p in &mut self.players {
                if p.ring_bearer == Some(id) {
                    p.ring_bearer = None;
                }
            }
            let _ = self.unpair_creature(id);
            // CR 400.7: a returning permanent is a new object even though
            // its arena handle is stable. Detach now, after departure
            // snapshots, so a blink cannot restore the old relationship
            // before the next SBA.
            // Do not affect a phased-out attachment before it phases in;
            // remember that it must phase in unattached if its original host
            // left (CR 702.26i), even if that handle has since returned.
            // phasing: inspect phased-out attachments on the battlefield too.
            let bf_len = self.zones.list(ZoneLocation::Battlefield).len();
            let bf_loc = ZoneLocation::Battlefield;
            for idx in 0..bf_len {
                let worn = self.zones.list(bf_loc)[idx];
                if self
                    .object(worn)
                    .is_some_and(|attachment| attachment.attached_to == Some(id))
                    && let Some(attachment) = self.object_mut(worn)
                {
                    if attachment
                        .status
                        .contains(crate::object::Status::PHASED_OUT)
                    {
                        let marker = crate::object::Rider::AttachmentHostLeft;
                        if !attachment.riders.contains(&marker) {
                            attachment.riders.push(marker);
                        }
                    } else {
                        attachment.attached_to = None;
                    }
                }
            }
        }
        // Historical tallies remain available to that incarnation's pending
        // abilities. New incarnations have distinct keys (CR 400.7).
        let spell_version = self.object(id).map(|o| o.version);
        if from_zone == Zone::Battlefield
            && let Some(version) = spell_version
        {
            self.combat
                .remove_defender_from_combat(baylee_core::ids::DamageSourceRef {
                    object: id,
                    version,
                });
        }
        let mut merged_components = smallvec::SmallVec::<[ObjectId; 2]>::new();
        let track_mana_types = self.per_turn.track_mana_types_spent.0;
        let track_exilers = self.per_turn.track_exilers.0;
        let active_exiler = self.active_exiler;
        let treasure_spent = if from_zone == Zone::Stack && to.zone() == Zone::Battlefield {
            self.arena
                .get(id)
                .and_then(|o| o.paid.as_ref())
                .map_or(0, |p| {
                    crate::mana_provenance::paid_treasure_mana_count(self, p)
                })
        } else {
            0
        };
        {
            let obj = self.object_mut(id).expect("checked above");
            if !(from_zone == Zone::Stack && to.zone() == Zone::Battlefield) {
                obj.cast_history.set_caster(None);
            }
            obj.zone = to.zone();
            obj.zone_owner = to.player();
            obj.timestamp = ts;
            obj.controlled_since = ts;
            obj.version = obj.version.wrapping_add(1);
            obj.riders
                .retain(|rider| !matches!(rider, crate::object::Rider::BattleProtector(_)));
            if from_zone == Zone::Hand && to.zone() != Zone::Hand {
                obj.riders.retain(|rider| {
                    *rider != crate::object::Rider::RevealedInHandCantPlayUntilTurn
                });
            }
            if revealed_in_hand && to.zone() == Zone::Hand {
                obj.kind = ObjectKind::Card;
                if !obj
                    .riders
                    .contains(&crate::object::Rider::RevealedInHandCantPlayUntilTurn)
                {
                    obj.riders
                        .push(crate::object::Rider::RevealedInHandCantPlayUntilTurn);
                }
            }
            if shuffle_into_library && to.zone() == Zone::Library && obj.is_card() {
                obj.kind = ObjectKind::Card;
            }
            // CR 400.7: it becomes a new object. The old projection must
            // not survive the move — the refresh pass only revisits the
            // battlefield and the stack, so a creature that died under an
            // anthem would otherwise sit in the graveyard still pumped,
            // and every filter reading its power would agree.
            obj.cache.clear();
            // Buyback's "instead" is a static ability of the spell (CR
            // 702.27a), and the card that leaves the stack is not that spell.
            if from_zone == Zone::Stack {
                obj.riders.retain(|r| *r != crate::object::Rider::Buyback);
            }
            // And the rest of what the old object remembered, for the half
            // of it that only a *permanent* can have. Nothing cleared this,
            // so a permanent that left the battlefield carried its tapped
            // bit, its marked damage, its counters and what it was attached
            // to into the next zone and back out again: Ephemerate on a
            // tapped land returned it tapped, and a creature blinked with
            // three +1/+1 counters came back with them.
            //
            // `from_zone` and not "entering the battlefield", because these
            // fields are written *before* the arrival in more than one
            // place — `SearchDest::Battlefield` taps the land it fetched
            // and then moves it, so a reset on the way in would undo the
            // half of "put it onto the battlefield tapped" that does the
            // work.
            //
            // What stays: `riders` (a card exiled from the battlefield is
            // linked to whatever exiled it, which is the exception this
            // rule is written around, until it leaves exile: below, with
            // everything else it was in exile), and the spell-shaped fields
            // (`x_value`, `kicked`, `targets`), which a permanent resolving
            // off the stack still needs and which no permanent writes.
            if from_zone == Zone::Battlefield {
                obj.status = crate::object::Status::NONE;
                obj.damage = 0;
                obj.deathtouched = false;
                obj.regeneration_shields = 0;
                obj.attached_to = None;
                obj.chosen_color = None;
                for rider in &obj.riders {
                    if let crate::object::Rider::MergedComponent(comp) = *rider {
                        merged_components.push(comp);
                    }
                }
                obj.riders.retain(|rider| {
                    !matches!(
                        rider,
                        crate::object::Rider::AttachmentHostLeft
                            | crate::object::Rider::PhasedOutUntilHostLeaves { .. }
                            | crate::object::Rider::CreatedBy(_)
                            | crate::object::Rider::LinkedPermanent(_)
                            | crate::object::Rider::Prepared
                            | crate::object::Rider::Saddled
                            | crate::object::Rider::Renowned
                            | crate::object::Rider::Monstrous
                            | crate::object::Rider::ClassLevel(_)
                            | crate::object::Rider::Suspected
                            | crate::object::Rider::Solved
                            | crate::object::Rider::Harnessed
                            | crate::object::Rider::RiotHaste
                            | crate::object::Rider::ExhaustedAbility(_)
                            | crate::object::Rider::OncePerPermanentUsedMask { .. }
                            | crate::object::Rider::EntrySacrifices(_)
                            | crate::object::Rider::SecondChosenSubtype(_)
                            | crate::object::Rider::ChosenCardType(_)
                            | crate::object::Rider::ChosenNumber { .. }
                            | crate::object::Rider::ChosenName { .. }
                            | crate::object::Rider::ActivationManaNote { .. }
                            | crate::object::Rider::EntryTappingApplied
                            | crate::object::Rider::EntryCopyApplied
                            | crate::object::Rider::BattleProtector(_)
                            | crate::object::Rider::MergedComponent(_)
                            | crate::object::Rider::MergedTop(_)
                            | crate::object::Rider::MergedToken(_)
                            | crate::object::Rider::MustAttackPlayerThisTurn(_)
                            | crate::object::Rider::MustAttackPlayerThisCombat(_)
                            | crate::object::Rider::AttachedToPlayer(_)
                            | crate::object::Rider::PairedWith(..)
                            | crate::object::Rider::TributePaid
                            | crate::object::Rider::TurnedFaceDown
                    )
                });
                // A name chosen as it entered belongs to that permanent
                // (CR 400.7): a Pithing Needle bounced and cast again names
                // again, and nothing in between names anything.
                obj.chosen_name = None;
                obj.set_chosen_opponent(None);
                obj.set_second_chosen_player(None);
                obj.riders.retain(|r| {
                    !matches!(
                        r,
                        crate::object::Rider::SecretChosenNumber { .. }
                            | crate::object::Rider::UsedChosenNumbers(_)
                    )
                });
                // A Room's designations are the permanent's (CR 709.5c), and
                // its face was the half they left showing. The card that
                // arrives is the card, left half first, and `original_base`
                // below brings its printed characteristics back.
                if obj.doors.is_room() {
                    obj.face_index = 0;
                }
                obj.doors = crate::object::Doors::NONE;
            }
            if matches!(from_zone, Zone::Battlefield | Zone::Exile) {
                obj.counters = crate::object::Counters::default();
            }
            // How a spell was cast belongs to the spell and to the permanent
            // it becomes, and to no later object (CR 400.7): a dashed
            // creature blinked or bounced and put back has had no dash cost
            // paid for it, and one that escaped and was blinked did not
            // escape. The cast writes the rider before the card moves to the
            // stack, so that move keeps it too.
            if to.zone() != Zone::Stack
                && !(from_zone == Zone::Stack && to.zone() == Zone::Battlefield)
            {
                // Evoke belongs to this casting too. Reanimating a card
                // that was evoked earlier must not sacrifice it again.
                obj.alt_cast = false;
                obj.riders.retain(|r| {
                    !matches!(
                        r,
                        crate::object::Rider::EntryP1P1(_)
                            | crate::object::Rider::EntryCounters(..)
                            | crate::object::Rider::ExiledAsItResolves { .. }
                            | crate::object::Rider::EntryFinality
                            | crate::object::Rider::Dashed
                            | crate::object::Rider::Blitzed
                            | crate::object::Rider::Bargained
                            | crate::object::Rider::SquadPaid(_)
                            | crate::object::Rider::OffspringPaid
                            | crate::object::Rider::CasualtyPaid
                            | crate::object::Rider::ImpendingPaid
                            | crate::object::Rider::GiftPromisedTo(_)
                            | crate::object::Rider::Fused
                            | crate::object::Rider::SuspendHaste(_)
                            | crate::object::Rider::Mutating
                            | crate::object::Rider::Bestowed
                            | crate::object::Rider::Escaped
                            | crate::object::Rider::Masked
                            | crate::object::Rider::KickedMask(_)
                            | crate::object::Rider::WarpedSpell
                            | crate::object::Rider::RevealedFromOpeningHand
                            | crate::object::Rider::SnowManaSpent(_)
                            | crate::object::Rider::TreasureManaSpent(_)
                            | crate::object::Rider::ManaTypesSpent(_)
                            | crate::object::Rider::ConvokedCount(_)
                            | crate::object::Rider::Sneaked
                            | crate::object::Rider::NinjutsuDefender(_, _)
                            | crate::object::Rider::Spliced { .. }
                            | crate::object::Rider::Awakened(_)
                            | crate::object::Rider::ConspirePaid(_)
                            | crate::object::Rider::RepeatedModes(_)
                            | crate::object::Rider::OptionalCostPaid
                            | crate::object::Rider::CastUsingTeamwork
                            | crate::object::Rider::SpellCostExile(_)
                            | crate::object::Rider::ControlledSubtypeOnCast(_)
                            | crate::object::Rider::BeheldCostPower(_, _, _)
                            | crate::object::Rider::EncoreAbility
                            | crate::object::Rider::CastOriginZone(_)
                            | crate::object::Rider::MayhemPaid
                            | crate::object::Rider::Emerged
                            | crate::object::Rider::HasDealtDamage
                            | crate::object::Rider::UnearthAbility
                            | crate::object::Rider::EvokedGrant
                            | crate::object::Rider::GrantDeathExileAndGainLife(_)
                            | crate::object::Rider::GrantLeaveExileReplacement
                    )
                });
            }
            obj.riders.retain(|rider| match rider {
                crate::object::Rider::Uncounterable => to.zone() == Zone::Stack,
                crate::object::Rider::Manifested => to.zone() == Zone::Battlefield,
                crate::object::Rider::OncePerPermanentUsedMask { .. } => false,
                // Foretell lasts for as long as the card remains exiled
                // (CR 702.143a); a move from exile to exile does not end
                // that. Every other move makes a new object (CR 400.7): the
                // cast puts "was foretold" back on the spell itself after its
                // move, and a spell exiled from the stack is not foretold.
                crate::object::Rider::Foretold { .. }
                | crate::object::Rider::Plotted
                | crate::object::Rider::PlottedOnTurn(_)
                | crate::object::Rider::WarpedInExile(_)
                | crate::object::Rider::GrantedForetellReduce(_)
                | crate::object::Rider::GrantedMadness => {
                    from_zone == Zone::Exile && to.zone() == Zone::Exile
                }
                _ => true,
            });
            // What the card was in exile lasts only as long as the exile. A
            // card that leaves exile any other way than the return its host
            // makes (cast, put into a hand, shuffled away) is a new object
            // with no relation to the exile it left: not "exiled with" its
            // host, not on an adventure, not suspended, not castable from
            // exile by anybody (`Rider::ends_as_it_leaves_exile`). The link
            // was kept, so a card cast out of Safe Haven's exile and later
            // hit by Swords to Plowshares came back when Safe Haven was
            // sacrificed. Not on a move from exile to exile, which is the one
            // move that is no leaving; `ExileLinked` and the other writers
            // put the rider on before they move the card.
            if from_zone == Zone::Exile && to.zone() != Zone::Exile {
                obj.riders.retain(|r| !r.ends_as_it_leaves_exile());
            }
            if track_exilers
                && to.zone() == Zone::Exile
                && from_zone != Zone::Exile
                && let Some(exiler) = active_exiler
            {
                obj.riders
                    .retain(|r| !matches!(r, crate::object::Rider::ExiledBy(_)));
                obj.riders.push(crate::object::Rider::ExiledBy(exiler));
            }
            if from_zone == Zone::Stack
                && to.zone() == Zone::Battlefield
                && let Some(paid) = obj.paid.as_ref()
            {
                let snow = paid.snow_mana_spent();
                if snow > 0 {
                    obj.riders.push(crate::object::Rider::SnowManaSpent(snow));
                }
                if treasure_spent > 0 {
                    obj.riders
                        .push(crate::object::Rider::TreasureManaSpent(treasure_spent));
                }
                if track_mana_types && paid.mana_types_spent.iter().any(|&n| n > 0) {
                    let types = paid
                        .mana_types_spent
                        .map(|n| u16::try_from(n).unwrap_or(u16::MAX));
                    obj.riders.push(crate::object::Rider::ManaTypesSpent(types));
                }
            }
            // What was paid is the spell's and no later object's (a flashback
            // is a new payment); snow mana spent is carried on a rider above
            // when nonzero (`CR 107.4h`, `CR 400.7d`).
            obj.paid = None;
            // The same rule for the other thing a copy replaced. Copiable
            // values are fixed while the copy exists (CR 707.2a) and the
            // new object has none of them: the card in the graveyard is
            // the card that was printed. Both halves go back together,
            // because a copy took both — `base` for the characteristics
            // and `own_abilities` for the rules text. A Glasspool Mimic
            // that copied a Wizard and then died is the case: left as a
            // copy it would be recast as one, and the enters-as-a-copy
            // ability it needs to be anything at all would be gone.
            //
            // Only for a card-backed object, because for every other kind
            // `own_abilities` *is* the object — an emblem (CR 114.2) and a
            // triggered ability on the stack (CR 113.7a, which is why it
            // captured its list) have no card to fall back to.
            if obj.card.is_some()
                && !(to.zone() == Zone::Battlefield
                    && (obj.riders.contains(&crate::object::Rider::EntryCopyApplied)
                        || obj.riders.contains(&crate::object::Rider::Manifested)))
                && !((obj.prototyped || obj.status.contains(crate::object::Status::FACE_DOWN))
                    && from_zone == Zone::Stack
                    && to.zone() == Zone::Battlefield)
            {
                obj.prototyped = false;
                obj.status.remove(crate::object::Status::FACE_DOWN);
                if let Some(original) = obj.original_base.take() {
                    obj.base = original;
                    obj.token = None;
                }
                obj.drop_own_abilities();
                // And the flag that says when the field it just cleared was
                // due back, because it describes that copy and the copy ends
                // here. A Cursed Mirror that bounced and was recast without
                // copying anything would otherwise be swept at the next
                // cleanup as though it were still one — harmless for a turn
                // and a lie in the meantime.
                obj.own_abilities_until_eot = false;
            }
        }
        if let Some(version) = self.object(id).map(|object| object.version) {
            self.effects
                .follow_perpetual(id, version.wrapping_sub(1), version);
        }
        if to.zone() != Zone::Battlefield
            && let Some(obj) = self.object_mut(id)
        {
            obj.riders.retain(|r| {
                !matches!(
                    r,
                    crate::object::Rider::EntryCopyApplied
                        | crate::object::Rider::EntryTappingApplied
                )
            });
        }
        if from_zone == Zone::Battlefield && !self.face_down_copied_bases.is_empty() {
            self.face_down_copied_bases.retain(|(r, _)| r.object != id);
        }
        if from_zone == Zone::Battlefield && !self.play_permissions.is_empty() {
            self.play_permissions
                .retain(|p| !p.window.depends_on_departed_source(id));
        }
        if from_zone == Zone::Battlefield && !self.endable_effect_groups.is_empty() {
            let mut removed_actions =
                smallvec::SmallVec::<[baylee_core::ids::GrantedActionId; 2]>::new();
            self.endable_effect_groups.retain(|group| {
                if group.target.object == id {
                    removed_actions.push(group.action);
                    false
                } else {
                    true
                }
            });
            if !removed_actions.is_empty() {
                self.granted_actions
                    .retain(|grant| !removed_actions.contains(&grant.offer.id));
            }
        }
        // Off the stack and the battlefield a card is its front face again,
        // and a split card both of its halves (CR 709.4): Fire // Ice cast as
        // Fire was Fire alone on the stack (CR 709.3b) at face 0, so the
        // move from the stack is asked as well as the face.
        if !matches!(to.zone(), Zone::Battlefield | Zone::Stack)
            && let Some(object) = self.object(id).filter(|o| o.is_card())
            && let Some(def) = object.card.and_then(|card| self.bases.card(card.index))
            && (object.face_index != 0
                || crate::object::reads_both_halves(def)
                    && matches!(from_zone, Zone::Stack | Zone::Battlefield))
        {
            self.rest_as_card(id, def);
        }
        if from_zone == Zone::Stack {
            self.finish_delve_links(id, to.zone());
        }
        // CR 400.7a, the exception to the new object above: what a spell or
        // ability did to a permanent spell, it goes on doing to the
        // permanent (`EffectTable::follow_into_permanent`).
        if from_zone == Zone::Stack
            && to.zone() == Zone::Battlefield
            && let (Some(spell), Some(permanent)) =
                (spell_version, self.object(id).map(|o| o.version))
        {
            self.effects.follow_into_permanent(id, spell, permanent);
            let cost_exiles: Vec<baylee_core::ids::DamageSourceRef> =
                self.object(id).map_or_else(Vec::new, |o| {
                    o.riders
                        .iter()
                        .filter_map(|r| match r {
                            crate::object::Rider::SpellCostExile(ex) => Some(*ex),
                            _ => None,
                        })
                        .collect()
                });
            if !cost_exiles.is_empty() {
                let host_ref = baylee_core::ids::DamageSourceRef {
                    object: id,
                    version: permanent,
                };
                let host_ver = u16::try_from(permanent).unwrap_or(u16::MAX);
                for ex in cost_exiles {
                    let still_exiled = self.object(ex.object).is_some_and(|o| {
                        o.zone == Zone::Exile && o.version == ex.version && o.is_card()
                    });
                    if still_exiled {
                        if let Some(ex_obj) = self.object_mut(ex.object) {
                            let with = crate::object::Rider::ExiledWith {
                                host: id,
                                version: host_ver,
                            };
                            if !ex_obj.riders.contains(&with) {
                                ex_obj.riders.push(with);
                            }
                            let linked_exile = crate::object::Rider::LinkedExile {
                                source: host_ref,
                                acquisition: 0,
                            };
                            if !ex_obj.riders.contains(&linked_exile) {
                                ex_obj.riders.push(linked_exile);
                            }
                            let linked = crate::object::Rider::Linked {
                                host: id,
                                until: None,
                            };
                            if !ex_obj.riders.contains(&linked) {
                                ex_obj.riders.push(linked);
                            }
                        }
                        self.remember_link(ex.object, host_ref);
                    }
                }
            }
        }
        let projectable = self
            .object(id)
            .is_none_or(|o| o.kind != ObjectKind::AbilityOnStack);
        self.zones.insert(id, to, insert_pos, projectable);
        let library_parts =
            if component_destination.zone() == Zone::Library && !merged_components.is_empty() {
                Some(
                    std::iter::once(id)
                        .chain(merged_components.iter().copied())
                        .collect::<Vec<_>>(),
                )
            } else {
                None
            };
        if to.zone() != Zone::Battlefield {
            for &comp in &merged_components {
                if let Some(comp_owner) = self.object(comp).map(|o| o.owner) {
                    if let Some(comp_obj) = self.object_mut(comp) {
                        comp_obj.kind = ObjectKind::Card;
                        comp_obj
                            .riders
                            .retain(|r| !matches!(r, crate::object::Rider::MergedInto(_)));
                    }
                    let comp_to = ZoneLocation::of(component_destination.zone(), comp_owner);
                    let _ = self.move_object(comp, comp_to, pos, cause);
                }
            }
        }
        if let Some(parts) = library_parts {
            crate::graveyard_order::merged_library(
                self,
                component_destination.player().expect("library owner"),
                &parts,
                insert_pos == ZonePosition::Bottom,
            );
        }
        // A card-less object that lands anywhere but the battlefield or the
        // stack is a cleanup candidate (CR 704.5d), and so is a copy of a
        // spell, which carries a card and would otherwise be invisible here
        // (CR 704.5e). The stack is excluded because a copy of a spell
        // legitimately lives there and must be allowed to resolve — the bug
        // this rule already caused once, recorded in `sba::run`.
        if !matches!(to.zone(), Zone::Battlefield | Zone::Stack)
            && self.object(id).is_some_and(|o| !o.is_card())
        {
            self.watch_token_cleanup(id);
        }
        // CR 506.4: a permanent that leaves the battlefield is removed from
        // combat, and this is the one place every departure passes through —
        // a death, a bounce, an exile, and the exile-and-return that is a
        // blink. The id is no help on its own: it is an arena handle and the
        // same one comes back, so a creature that was blinked mid-combat was
        // still declared as an attacker, still counted as blocked, and still
        // traded damage with a blocker it had never met.
        if from_zone == crate::zone::Zone::Battlefield {
            self.combat.remove_from_combat(id);
        }
        // Creature deaths this turn (Emeritus of Woe's re-prepare, Scavenging
        // Ghoul's corpse counters).
        if dies_as_a_creature {
            self.per_turn.creatures_died = self.per_turn.creatures_died.saturating_add(1);
            if let Some(victim) = previous_source {
                self.record_damaged_creature_death(victim);
            }
        }
        // The projected set just changed, and the generation compare that
        // guards a refresh counts *effects* — so nothing would have
        // recomputed this object, or the ones that count it.
        //
        // Both directions, and both zones. An arrival keeps its cleared
        // cache, which reads as the printed card: a creature cast into a
        // board that already had an anthem on it stood there at its printed
        // power, and — the way this was found — a creature cast after a
        // Toxic Deluge resolved was the one creature on the battlefield the
        // Deluge did not shrink. A departure is the other half, because a
        // projection may count the board: `Modifier::ModifyPTPerCount` is
        // "+1/+1 for each artifact you control", so a permanent leaving
        // changes what a permanent that stayed projects to.
        //
        // The battlefield and the stack, which is exactly what the refresh
        // pass revisits. And the graveyards, because a permanent's
        // projection may count them: Pyrogoyf is as big as the card types
        // among cards in all graveyards (`PtCount::CardTypesInAllGraveyards`),
        // so a card milled or discarded grows a permanent that never moved.
        // And exile, for the same reason one zone over: Unlicensed Hearse is
        // as big as the cards exiled with it (`PtCount::ExiledWithThis`), and
        // one of them leaving exile shrinks it. And hands, because Empyrial
        // Plate and Maro count cards in hand (`Amount::HandSize`), so drawing
        // or putting a card back on top of a library changes P/T on the board.
        //
        // And every zone at all while a cross-zone effect is registered
        // (Maskwood Nexus: "Creatures you control are every creature type.
        // The same is true for creature spells you control and creature
        // cards you own that aren't on the battlefield."). The pass that
        // honours one projects every object, but it runs only when the
        // generation moved, and a card drawn, tutored, wished for or put
        // back moves none: the move above cleared its cache, so a creature
        // card drawn under a Nexus read as its printed self in hand until
        // something else moved. `projected_cross_zone` says whether the last
        // pass was such a pass.
        if matches!(
            from_zone,
            Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Hand
        ) || matches!(
            to.zone(),
            Zone::Battlefield | Zone::Stack | Zone::Graveyard | Zone::Exile | Zone::Hand
        ) || self.projected_cross_zone
            || self.effects.may_grant_from_linked_exile()
        {
            self.invalidate_projections();
        }
        // A card that defines its own power and toughness or has a static
        // ability that functions off the battlefield is projected outside the
        // battlefield too (CR 604.3, CR 113.6b-c), and the move just cleared
        // its cache: a drawn Ashaya or Grist would read its printed self until
        // something else moved.
        if self.printed_pt_cda.iter().any(|(card, _)| *card == id)
            || self.offboard_static_candidates.contains(&id)
        {
            self.invalidate_projections();
        }
        // When a card with an off-battlefield static ability (such as Grist's
        // `ZoneRef::NotBattlefield` self-characteristic effect) moves between
        // two zones that both satisfy its `WhileSourceInZone(zone)` duration,
        // the ability remains continuously active in the new zone (CR 113.6b-c)
        // even before the next `sync_board_rules` pass runs (e.g. between
        // `Effect::Mill` and `Condition::LastMilledMatches`, or between
        // `Effect::ExileTargetsWithSource` and `ReflexiveEvent::Exiled`).
        // Carry the new object version onto those effects' text origins so
        // `source_is_present` continues to recognize them during
        // `refresh_characteristics`.
        if from_zone != to.zone()
            && self.offboard_static_candidates.contains(&id)
            && let Some(new_identity) = self.source_identity(id)
        {
            let continued: smallvec::SmallVec<[baylee_core::ids::EffectId; 4]> = self
                .effects
                .iter()
                .filter_map(|fx| {
                    let baylee_cards_dsl::Duration::WhileSourceInZone(zone) = fx.duration else {
                        return None;
                    };
                    (fx.source == Some(id)
                        && from_zone.matches_ref(zone)
                        && to.zone().matches_ref(zone))
                    .then_some(fx.id)
                })
                .collect();
            if !continued.is_empty() {
                for (effect_id, origin) in &mut self.effect_text_overrides {
                    if !continued.contains(effect_id) {
                        continue;
                    }
                    match origin {
                        crate::text_changes::TextOrigin::Live(source)
                        | crate::text_changes::TextOrigin::Ability { source, .. }
                            if source.object == id =>
                        {
                            *source = new_identity;
                        }
                        _ => {}
                    }
                }
            } else if to
                .zone()
                .matches_ref(baylee_cards_dsl::ZoneRef::NotBattlefield)
                && let Some((owner, timestamp, abilities)) = self.object(id).map(|obj| {
                    let controller = if matches!(obj.zone, Zone::Battlefield | Zone::Stack) {
                        obj.controller
                    } else {
                        obj.owner
                    };
                    (
                        controller,
                        obj.timestamp,
                        obj.printed_abilities(self.bases.as_ref()),
                    )
                })
            {
                for (index, ability) in abilities.iter().enumerate() {
                    let baylee_cards_dsl::AbilityDef::Static(sa) = ability else {
                        continue;
                    };
                    if sa.source_zone != baylee_cards_dsl::ZoneRef::NotBattlefield
                        || sa.condition.is_some()
                    {
                        continue;
                    }
                    let effect_id = self.effects.register(crate::effects::ContinuousEffect {
                        id: baylee_core::ids::EffectId::new(0),
                        source: Some(id),
                        controller: owner,
                        origin: crate::effects::EffectOrigin::Static,
                        layer: sa.layer,
                        timestamp,
                        duration: baylee_cards_dsl::Duration::WhileSourceInZone(sa.source_zone),
                        filter: crate::effects::EffectFilter::Dsl(&sa.filter),
                        modifier: sa.modifier,
                    });
                    self.effect_text_overrides.push((
                        effect_id,
                        crate::text_changes::TextOrigin::Ability {
                            source: new_identity,
                            index: index as u32,
                            base: abilities.base_text(index),
                        },
                    ));
                }
            }
        }
        if to.zone() == Zone::Battlefield {
            self.per_turn.entered_battlefield.push(id);
            if let Some(object) = self.object(id).filter(|o| o.card.is_some()) {
                let putter = self.entries.putter().unwrap_or(object.controller);
                let seat = usize::from(putter.get());
                if let Some(flag) = self.per_turn.put_nontoken_permanent.get_mut(seat) {
                    *flag = true;
                }
            }
            if from_zone != Zone::Battlefield {
                self.note_entry_history(id, (from_zone != Zone::OutsideGame).then_some(from_zone));
            }
        }
        // "For as long as you control [this]" ends as its source leaves
        // (CR 611.2b), here rather than at the next pass over the effect
        // table: a blink is back before any pass runs, and what returns is a
        // new object (CR 400.7) that the effect never named.
        if from_zone == Zone::Battlefield {
            self.keep_grants_of_leaving_source(id);
            self.effects.remove_where(|fx| {
                (matches!(
                    fx.duration,
                    baylee_cards_dsl::Duration::WhileYouControlSource
                        | baylee_cards_dsl::Duration::WhileSourceTapped { .. }
                ) || (fx.duration == baylee_cards_dsl::Duration::WhileSourceOnBattlefield
                    && fx.origin == crate::effects::EffectOrigin::Resolution))
                    && fx.source == Some(id)
            });
        }
        if from_zone == Zone::Exile && to.zone() != Zone::Stack {
            self.effects.outlive_exile(id);
        }
        if to.zone() == Zone::Graveyard {
            self.per_turn.entered_graveyard.push(id);
            if let Some(object) = self
                .object(id)
                .filter(|object| object.is_card() && object.characteristics().types.is_permanent())
            {
                let owner = usize::from(object.owner.get());
                self.per_turn.descended[owner] = true;
            }
        }
        if to.zone() != Zone::Battlefield {
            self.note_zone_change(id, from_zone, departed);
        }
        // Read off `to` after the redirects above, so a commander that went
        // to the command zone instead names no place in a library.
        let place = match to {
            ZoneLocation::Library(_) => Some(library_place(insert_pos, self.zones.list(to).len())),
            _ => None,
        };
        let departure = departure.map(|snapshot| {
            if to.zone() == Zone::Graveyard
                && let Some(mut death) = snapshot.damage
            {
                death.seq = self.journal.last_seq() + 1;
                self.damage_deaths.push(death);
            }
            snapshot.event
        });
        if shuffle_into_library
            && reveal_on_shuffle
            && !(from_zone == Zone::Library && self.library_top_revealed(from_player))
            && let ZoneLocation::Library(owner) = to
        {
            self.journal.record(GameEvent::Revealed {
                player: owner,
                cards: vec![id],
            });
        }
        self.journal.record_departure(
            GameEvent::ZoneChanged {
                object: id,
                from: from_zone,
                to: to.zone(),
                cause,
                place,
            },
            departure,
        );
        if from_zone == Zone::Library
            && to.zone() == Zone::Exile
            && self.per_turn.library_exiles.0.tracked
            && let Some(exiler) = active_exiler
            && let Some(card) = self.source_identity(id)
        {
            let seq = self.journal.last_seq();
            let exiles = &mut self.per_turn.library_exiles.0;
            exiles.items.push((seq, exiler, card));
        }
        if from_zone != Zone::Battlefield {
            self.record_attachment(id);
        }
        if to.zone() == Zone::Exile
            && let Some((host, host_version, host_acquisition)) = exile_link_source
        {
            let source_ref = baylee_core::ids::DamageSourceRef {
                object: host,
                version: host_version,
            };
            let link = crate::object::Rider::Linked { host, until: None };
            let with = crate::object::Rider::ExiledWith {
                host,
                version: u16::try_from(host_version).unwrap_or(u16::MAX),
            };
            let linked_exile = crate::object::Rider::LinkedExile {
                source: source_ref,
                acquisition: host_acquisition,
            };
            for exiled in std::iter::once(id).chain(merged_components.iter().copied()) {
                if self
                    .object(exiled)
                    .is_some_and(|o| o.zone == Zone::Exile && o.is_card())
                {
                    if let Some(obj) = self.object_mut(exiled) {
                        obj.kind = ObjectKind::Card;
                        for rider in [link, with, linked_exile] {
                            if !obj.riders.contains(&rider) {
                                obj.riders.push(rider);
                            }
                        }
                    }
                    self.remember_link(exiled, source_ref);
                }
            }
        }
        if let Some(kind) = exile_counter {
            crate::replacement::put_counters(self, id, kind, 1);
            for &comp in &merged_components {
                if self.object(comp).is_some_and(|o| o.zone == Zone::Exile) {
                    crate::replacement::put_counters(self, comp, kind, 1);
                }
            }
        }
        if to.zone() == Zone::Exile
            && let Some((r_ctrl, r_src, r_src_ver, rider)) = exile_rider
        {
            match rider {
                baylee_cards_dsl::GraveyardExileRider::CountersOnExiled { kind, count } => {
                    if count > 0 {
                        crate::replacement::put_counters(self, id, kind, count);
                        for &comp in &merged_components {
                            if self.object(comp).is_some_and(|o| o.zone == Zone::Exile) {
                                crate::replacement::put_counters(self, comp, kind, count);
                            }
                        }
                    }
                }
                baylee_cards_dsl::GraveyardExileRider::CreateToken { token, count } => {
                    if count > 0 && !self.has_left(r_ctrl) {
                        crate::resolve::token_offer::create_or_owe(
                            self,
                            r_ctrl,
                            token,
                            u32::from(count),
                        );
                    }
                }
                baylee_cards_dsl::GraveyardExileRider::WhenExiled(effects) => {
                    if !self.has_left(r_ctrl) {
                        let mut trigger = crate::trigger::PendingTrigger::reflexive(
                            r_src,
                            r_ctrl,
                            ts,
                            crate::text_changes::TextChangeMap::IDENTITY,
                            effects,
                            None,
                        );
                        trigger.source_version = r_src_ver;
                        self.reflexive.push(trigger);
                    }
                }
                baylee_cards_dsl::GraveyardExileRider::GainLife(amount) => {
                    if amount > 0 && !self.has_left(r_ctrl) {
                        self.change_life(r_ctrl, i32::from(amount), Cause::Effect);
                    }
                }
                baylee_cards_dsl::GraveyardExileRider::PowerCountersOnSource(kind) => {
                    if let Some(power) = departing_lki_power
                        && power > 0
                        && let Some(ver) = r_src_ver
                        && self
                            .object(r_src)
                            .is_some_and(|o| o.zone == Zone::Battlefield && o.version == ver)
                    {
                        crate::replacement::put_counters_by(
                            self,
                            r_ctrl,
                            r_src,
                            kind,
                            u16::try_from(power).unwrap_or(u16::MAX),
                        );
                    }
                }
                baylee_cards_dsl::GraveyardExileRider::ExtraTurn => {
                    if !self.has_left(r_ctrl) {
                        self.extra_turns.push_front(r_ctrl);
                    }
                }
                baylee_cards_dsl::GraveyardExileRider::ReturnAtNextEndStep => {
                    if let Some(exiled_obj) = self
                        .object(id)
                        .filter(|o| o.zone == Zone::Exile && o.is_card())
                    {
                        let version = exiled_obj.version;
                        self.delayed.push(crate::state::DelayedTrigger {
                            controller: r_ctrl,
                            when: crate::state::DelayedWhen::NextEndStep,
                            action: crate::state::DelayedAction::ReturnToBattlefield {
                                card: id,
                                version,
                            },
                        });
                    }
                }
            }
        }
        if revealed_in_hand && let ZoneLocation::Hand(owner) = to {
            self.journal.record(GameEvent::Revealed {
                player: owner,
                cards: vec![id],
            });
        } else if replacement_reveal && !(shuffle_into_library && reveal_on_shuffle) {
            self.journal.record(GameEvent::Revealed {
                player: to.player().unwrap_or(from_player),
                cards: vec![id],
            });
        }
        if shuffle_into_library && let ZoneLocation::Library(owner) = to {
            self.shuffle_library(owner);
        }
        // What this permanent held "until it leaves the battlefield" comes
        // back now, immediately after the event and before anything else
        // (CR 610.3).
        if from_zone == Zone::Battlefield {
            self.return_what_departed_hosts_held();
        }
        if let Some(previous) = previous_source {
            self.source_moved(previous);
        }
        // A miracle card that leaves the hand is revealed no longer
        // (CR 702.94b), and a later trigger of its finds nothing to cast.
        if from_zone == Zone::Hand && !self.miracle_reveals.is_empty() {
            self.miracle_reveals
                .retain(|reveal| reveal.card.object != id);
        }
        Ok(id)
    }

    /// Whether CR 903.9b has anything to say about this move: is the object
    /// somebody's commander, and is it on its way to a hand or a library?
    ///
    /// Being a commander is [`Commander::object`], not a characteristic: the
    /// id survives the zone changes that make the card a new object
    /// (CR 400.7), which is the whole reason the marker is an id.
    #[must_use]
    pub fn commander_owner(&self, id: ObjectId, to: ZoneLocation) -> Option<PlayerId> {
        if !matches!(to, ZoneLocation::Hand(_) | ZoneLocation::Library(_)) {
            return None;
        }
        // CR 903.9b replaces entering a different zone. A selected card
        // put back on top is still in its library (CR 400.7).
        let object = self.object(id)?;
        if ZoneLocation::of(object.zone, object.zone_owner.unwrap_or(object.owner)) == to {
            return None;
        }
        self.commanders
            .iter()
            .enumerate()
            .find(|(_, list)| list.iter().any(|c| c.object == id))
            .and_then(|(seat, _)| u8::try_from(seat).ok())
            .map(PlayerId::new)
    }

    /// The question to `player`, the owner, whether their commander goes to
    /// the command zone instead of their hand or library (CR 903.9b), asked
    /// before the move.
    pub(crate) fn commander_replace_question(
        &self,
        player: PlayerId,
        card: ObjectId,
        to_library: bool,
    ) -> crate::choice::Pending {
        crate::choice::Pending::YesNo {
            player,
            prompt: crate::choice::YesNoPrompt::CommanderReplace { card, to_library },
            // A card-scoped handle, so "always send Katara home" is an answer
            // a seat can keep — and its own reserved index, because agreeing
            // to that for a graveyard is not agreeing to it for a bounce.
            source: self.object(card).and_then(|o| o.card).map(|c| {
                baylee_core::ids::AbilityRef::new(
                    c.index,
                    baylee_core::ids::AbilityRef::COMMANDER_REPLACE,
                )
            }),
        }
    }

    /// Among `returned`, the objects a cost is about to return to their
    /// owners' hands (each with the cards merged into it), the first
    /// commander whose owner has not said yet whether it goes to the command
    /// zone instead (CR 903.9b), with that owner. The answer goes into
    /// [`Self::commander_redirect`], where the cost's move spends it.
    ///
    /// A cost is paid outside a resolution, so its question is asked by the
    /// activation, the cast or the attack declaration that pays it, before
    /// anything is paid (`PlanKind::ActivationCommander`,
    /// `WizardStage::CommanderCost`, the attack's own question).
    ///
    /// From rules revision 4, two rules shape the question:
    ///
    /// - Owners asked about one payment answer in APNAP order (CR 101.4,
    ///   616.1): the active player first, then the rest in turn order.
    ///   Within one owner the order is the order of `returned`.
    /// - No question is asked for a permanent that an exile replacement
    ///   sends to exile ([`Self::exile_replaces_departure`]).
    ///
    /// `COMPAT(rules_revision 1)`: below it a cost returned a commander to
    /// its owner's hand unasked, as every record from before the revision
    /// played it, so nothing is asked.
    pub(crate) fn commander_to_ask_home(
        &self,
        returned: impl IntoIterator<Item = ObjectId>,
    ) -> Option<(PlayerId, ObjectId)> {
        if self.rules_revision < 1 {
            return None;
        }
        let revision_4 = self.rules_revision >= 4;
        let mut asks = returned
            .into_iter()
            .filter(|&root| {
                !revision_4
                    || !self.object(root).is_some_and(|object| {
                        self.exile_replaces_departure(root, ZoneLocation::Hand(object.owner))
                    })
            })
            .flat_map(|id| self.merged_components(id))
            .filter_map(|id| {
                if self
                    .commander_redirect
                    .iter()
                    .any(|(asked, _)| *asked == id)
                {
                    return None;
                }
                let object = self.object(id)?;
                // What pays from the hand goes to the library; to the hand it
                // would go nowhere.
                let to = if object.zone == Zone::Hand {
                    ZoneLocation::Library(object.owner)
                } else {
                    ZoneLocation::Hand(object.owner)
                };
                self.commander_owner(id, to).map(|owner| (owner, id))
            });
        if !revision_4 {
            // COMPAT(rules_revision 3): below revision 4 the owners were
            // asked in the order the permanents were chosen.
            return asks.next();
        }
        // `min_by_key` keeps the first of equals: one owner's commanders
        // stay in the order they were chosen.
        asks.min_by_key(|(owner, _)| crate::battle::sba::apnap_distance(self, *owner))
    }

    /// Whether an exile replacement sends the permanent `id` to exile
    /// instead of `to` (`replacement::departure::destination`). From rules
    /// revision 4 such a commander's owner is not asked CR 903.9b's question.
    /// The replacement wins in either order. Applied first, the move no
    /// longer goes to a hand or library, so CR 903.9b does not apply. Applied
    /// after CR 903.9b, it still replaces the move from the battlefield
    /// (CR 616.1f, 614.5). The commander is exiled, and its owner gets
    /// CR 903.9a's state-based question.
    pub(crate) fn exile_replaces_departure(&self, id: ObjectId, to: ZoneLocation) -> bool {
        crate::replacement::departure::destination(self, id, to) != to
    }

    /// Consumes the answer recorded for `id` and says where it really goes.
    ///
    /// A missing entry means nobody was asked — every non-commander move,
    /// and the sites listed in `docs/engine-internals.md` that this rule
    /// does not reach yet — so the destination stands unchanged.
    fn take_commander_redirect(&mut self, id: ObjectId, to: ZoneLocation) -> ZoneLocation {
        let Some(at) = self.commander_redirect.iter().position(|(o, _)| *o == id) else {
            return to;
        };
        let (_, home) = self.commander_redirect.remove(at);
        if !home {
            return to;
        }
        // The *owner's* command zone, for CR 903.9a's reason: a commander
        // stolen and then bounced goes home to whoever brought it.
        let Some(obj) = self.object_mut(id) else {
            return to;
        };
        let owner = obj.owner;
        // It stops being a permanent on the way, exactly as it would have
        // stopped being one on the way to a hand.
        obj.kind = ObjectKind::Card;
        ZoneLocation::Command(owner)
    }

    /// Shuffles a player's library (journaled).
    pub fn shuffle_library(&mut self, player: PlayerId) {
        let loc = ZoneLocation::Library(player);
        let rng = &mut self.rng;
        rng.shuffle(self.zones.list_mut(loc).as_mut_slice());
        self.shuffled_team_card(player);
        if self.effects.may_grant_from_linked_exile() {
            self.invalidate_projections();
        }
        self.journal.record(GameEvent::Shuffled {
            player,
            zone: Zone::Library,
        });
    }

    /// Shuffles a player's library except for the `keep` cards on top of it:
    /// "shuffle and put those cards on top", said of cards already there.
    pub(crate) fn shuffle_library_below(&mut self, player: PlayerId, keep: usize) {
        let rng = &mut self.rng;
        let cards = self.zones.list_mut(ZoneLocation::Library(player));
        let below = cards.len().saturating_sub(keep);
        rng.shuffle(&mut cards.as_mut_slice()[..below]);
        self.shuffled_team_card(player);
        if self.effects.may_grant_from_linked_exile() {
            self.invalidate_projections();
        }
        self.journal.record(GameEvent::Shuffled {
            player,
            zone: Zone::Library,
        });
    }

    /// Shuffles a player's library with a stream other than the table's: a
    /// mulligan's, which is the seat's own ([`GameRng::for_seat`]).
    pub fn shuffle_library_with(&mut self, player: PlayerId, rng: &mut GameRng) {
        rng.shuffle(
            self.zones
                .list_mut(ZoneLocation::Library(player))
                .as_mut_slice(),
        );
        self.shuffled_team_card(player);
        if self.effects.may_grant_from_linked_exile() {
            self.invalidate_projections();
        }
        self.journal.record(GameEvent::Shuffled {
            player,
            zone: Zone::Library,
        });
    }

    /// Whether `player`'s next card drawn could be revealed for miracle as
    /// it is drawn (CR 702.94a): their first draw this turn (the opening
    /// hand is drawn before any turn, CR 103.5), with a card on top that
    /// prints miracle or a miracle-granting effect around. Such a draw is
    /// made card by card, so the reveal is asked before the next card is
    /// drawn. Rules revision 1 on.
    pub(crate) fn next_draw_may_reveal_miracle(&self, player: PlayerId) -> bool {
        // COMPAT(rules_revision 1): always `false` below revision 1, where
        // the draw is made at once and the miracle offered later
        // (`pending_miracle`), as every record from before it played.
        if self.rules_revision < 1
            || !self.players.iter().any(|p| p.turns_started > 0)
            || self.per_turn.draws.get(usize::from(player.get())).copied() != Some(0)
        {
            return false;
        }
        let Some(card) = self
            .zones
            .list(ZoneLocation::Library(player))
            .last()
            .and_then(|id| self.object(*id))
        else {
            return false;
        };
        let printed = card
            .card
            .and_then(|card| self.bases.card(card.index))
            .and_then(|def| def.faces.get(usize::from(card.face_index)))
            .is_some_and(|face| face.miracle.is_some());
        printed
            || self.effects.iter().any(|effect| {
                matches!(effect.modifier, baylee_cards_dsl::Modifier::GrantMiracle(_))
            })
    }

    /// The miracle cost `card` has in `player`'s hand now: printed or
    /// granted, the cheapest (`casting::effective_miracle_cost`).
    fn miracle_cost_in_hand(
        &self,
        player: PlayerId,
        card: ObjectId,
    ) -> Option<baylee_core::mana::ManaCost> {
        let object = self
            .object(card)
            .filter(|object| object.zone == Zone::Hand && object.zone_owner == Some(player))?;
        let def = self.bases.card(object.card?.index)?;
        let face = def.faces.get(usize::from(object.face_index))?;
        crate::casting::effective_miracle_cost(self, object, face)
    }

    /// `player` draws `n` cards: the one door every draw goes through.
    ///
    /// A draw a replacement could modify (`GameState::draw_may_be_replaced`:
    /// Island Sanctuary, dredge, Chains of Mephistopheles, a Ring of Ma'rûf's
    /// or an Aladdin's Lamp's effect) is not made here: it waits in
    /// [`GameState::draws_to_offer`] to be asked about, one card at a time,
    /// and so does every draw behind one already waiting, so that the order
    /// the instructions gave holds (CR 121.2c). From rules revision 1 so does
    /// a draw whose next card may be a miracle to reveal as it is drawn
    /// ([`Self::next_draw_may_reveal_miracle`]), and a draw that would put
    /// the drawer's own commander into their hand, which its owner may send
    /// to the command zone instead (CR 903.9b,
    /// [`Self::commander_in_draw_prefix`]). Nothing is returned for a draw
    /// that waits.
    pub fn draw_cards(&mut self, player: PlayerId, n: usize) -> Vec<ObjectId> {
        if n > 0
            && (!self.draws_to_offer.is_empty()
                || self.draw_may_be_replaced(player)
                || self.next_draw_may_reveal_miracle(player)
                || self.commander_in_draw_prefix(player, n))
        {
            self.draws_to_offer
                .push_back((player, u32::try_from(n).unwrap_or(u32::MAX)));
            return Vec::new();
        }
        self.draw_now(player, n)
    }

    /// Moves the top `n` cards of a player's library to their hand.
    /// Drawing from an empty library flags [`Player::tried_empty_draw`] —
    /// the loss is a state-based action (CR 704.5b).
    pub(crate) fn draw_now(&mut self, player: PlayerId, n: usize) -> Vec<ObjectId> {
        let mut drawn = Vec::with_capacity(n);
        let already = self
            .per_turn
            .draws
            .get(player.get() as usize)
            .copied()
            .unwrap_or(0);
        // The opening hands are drawn before the first turn begins
        // (CR 103.5), so no card of theirs is the first drawn "this turn"
        // (CR 702.94a): a miracle card in an opening hand was offered at the
        // first upkeep.
        let in_a_turn = self.players.iter().any(|p| p.turns_started > 0);
        let first_of_turn = in_a_turn && already == 0;
        let limit = self.draw_limit(player);
        for _ in 0..n {
            // CR 121.2b, and the loop is where it belongs: the effect
            // "applies to individual card draws", so "draw three cards"
            // under a limit of one is partially carried out rather than
            // refused. `already` is read once because `per_turn.draws` is
            // not written until the loop is over.
            if limit.is_some_and(|cap| already + drawn.len() as u32 >= cap) {
                break;
            }
            let Some(&top) = self.zones.list(ZoneLocation::Library(player)).last() else {
                if let Some(p) = self.players.get_mut(player.get() as usize) {
                    p.tried_empty_draw = true;
                }
                break;
            };
            if self
                .move_card(
                    top,
                    ZoneLocation::Hand(player),
                    ZonePosition::Top,
                    Cause::Effect,
                    None,
                    true,
                )
                .is_ok()
            {
                drawn.push(top);
                revealed_draws::reveal(self, player, top);
                if let Some(version) = self.object(top).map(|o| o.version) {
                    self.per_turn.drawn.push((top, version));
                    self.per_turn.instruction_drawn.push((top, version));
                }
            }
        }
        // Miracle (CR 702.94a): the first card drawn this turn may be
        // revealed as it is drawn. From rules revision 1 its player is asked
        // before anything else happens (`next_draw_offer`), with the cost
        // the card has now, which its trigger keeps.
        if first_of_turn && let Some(&card) = drawn.first() {
            if self.rules_revision >= 1 {
                if let Some(cost) = self.miracle_cost_in_hand(player, card)
                    && let Some(reference) = self.source_identity(card)
                {
                    self.miracle_draws.push_back(super::MiracleDraw {
                        player,
                        card: reference,
                        cost,
                        accepted: false,
                    });
                }
            } else {
                // COMPAT(rules_revision 1): every first draw of a turn waits
                // for `Engine::offer_miracle`, which offers the reveal and the
                // cast at once at the next priority round to end on an empty
                // stack, as every record from before the revision played it.
                self.pending_miracle.push_back((player, card));
            }
        }
        if !drawn.is_empty() {
            let drawn_this_turn_after = already.saturating_add(drawn.len() as u32);
            if let Some(v) = self.per_turn.draws.get_mut(player.get() as usize) {
                *v = drawn_this_turn_after;
            }
            // "The first one they draw in each of their draw steps" is a
            // fact about this draw, so it is written down now. The turn's
            // count cannot stand in for it: a card drawn in the upkeep
            // would make the draw step's first card the turn's second.
            let first_in_draw_step = self.next_draw_is_first_in_draw_step(player);
            if first_in_draw_step {
                self.mark_draw_step(player);
                if self.turn.active == player {
                    self.per_turn.drew_in_draw_step = true;
                } else {
                    self.per_turn.other_head.drew_in_draw_step = true;
                }
            }
            if !first_in_draw_step || drawn.len() > 1 {
                self.per_turn.extra_draw_occurred.mark(player);
            }
            self.journal.record(crate::event::GameEvent::CardsDrawn {
                player,
                count: drawn.len() as u16,
                first_in_draw_step,
                drawn_this_turn_after,
            });
            if first_of_turn {
                self.reveal_first_draw(player, drawn[0]);
            }
        }
        drawn
    }

    /// "Reveal the first card you draw on each of your turns"
    /// (`Modifier::RevealsFirstDrawOnOwnTurns`), or "each turn"
    /// (`Modifier::RevealsFirstDrawEachTurn`): each source with it shows
    /// the card to every player (CR 701.20a) as it is drawn, and triggers on
    /// its own reveal.
    fn reveal_first_draw(&mut self, player: PlayerId, card: ObjectId) {
        let own_turn = self.is_active_player(player);
        let sources: smallvec::SmallVec<[ObjectId; 2]> = self
            .effects
            .iter()
            .filter(|fx| {
                fx.controller == player
                    && match fx.modifier {
                        baylee_cards_dsl::Modifier::RevealsFirstDrawEachTurn => true,
                        baylee_cards_dsl::Modifier::RevealsFirstDrawOnOwnTurns => own_turn,
                        _ => false,
                    }
            })
            .filter_map(|fx| fx.source)
            .collect();
        for source in sources {
            self.journal.record(crate::event::GameEvent::Revealed {
                player,
                cards: vec![card],
            });
            self.journal.record(crate::event::GameEvent::DrawRevealed {
                source,
                player,
                object: card,
            });
        }
    }

    /// Whether it is `player`'s own draw step.
    pub(super) fn in_own_draw_step(&self, player: PlayerId) -> bool {
        self.is_active_player(player) && self.turn.step == crate::turn::Step::Draw
    }

    /// Whether a card `player` drew now would be the first one they draw in
    /// this draw step of theirs: the card `Trigger::DrawsExceptFirst` and
    /// Chains of Mephistopheles leave alone. A draw replaced so that no card
    /// was drawn leaves the next one the first.
    pub(crate) fn next_draw_is_first_in_draw_step(&self, player: PlayerId) -> bool {
        self.in_own_draw_step(player)
            && if let Some(start) = self.member_start(player) {
                !start.drew
            } else if self.turn.active == player {
                !self.per_turn.drew_in_draw_step
            } else {
                !self.per_turn.other_head.drew_in_draw_step
            }
    }

    /// `player` mills `count` cards (CR 701.17a), as many as their library
    /// holds (701.17b): the top ones, chosen before any of them moves, each
    /// through the ordinary zone door. The cards moved.
    pub(crate) fn mill_top(&mut self, player: PlayerId, count: usize) -> Vec<ObjectId> {
        let top: Vec<_> = self
            .zones
            .list(ZoneLocation::Library(player))
            .iter()
            .rev()
            .take(count)
            .copied()
            .collect();
        let mut shuffled = smallvec::SmallVec::<[ObjectId; 2]>::new();
        for &card in &top {
            if crate::replacement::graveyard_destination(
                self,
                card,
                ZoneLocation::Graveyard(player),
            )
            .shuffle_into_library
            {
                shuffled.push(card);
            } else {
                let _ = self.move_object(
                    card,
                    ZoneLocation::Graveyard(player),
                    ZonePosition::Top,
                    Cause::Effect,
                );
            }
        }
        for card in shuffled {
            let _ = self.move_object(
                card,
                ZoneLocation::Graveyard(player),
                ZonePosition::Top,
                Cause::Effect,
            );
        }
        self.note_milled(player, &top);
        top
    }

    /// Puts `cards` on the bottom of `player`'s library in a random order.
    /// A card already in that library is reordered, which is no zone change
    /// (CR 400.7); one from elsewhere moves there.
    pub(crate) fn put_on_bottom_in_random_order(
        &mut self,
        player: PlayerId,
        mut cards: Vec<ObjectId>,
    ) {
        self.rng.shuffle(&mut cards);
        let library = ZoneLocation::Library(player);
        for card in cards {
            if self.zones.remove(card, library) {
                self.zones.insert(card, library, ZonePosition::Bottom, true);
            } else {
                let _ = self.move_object(card, library, ZonePosition::Bottom, Cause::Effect);
            }
        }
    }
}
