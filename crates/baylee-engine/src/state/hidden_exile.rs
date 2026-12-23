//! Face-down exile and permanent, private inspection rights (CR 406.3, 702.75a).

use super::{GameState, NAMELESS};
use crate::object::{Rider, Status};
use crate::zone::{Zone, ZoneLocation};
use baylee_core::ids::{DamageSourceRef, ObjectId, PlayerId, SeatSet};
use std::sync::Arc;

impl GameState {
    #[doc(hidden)]
    pub fn hide_exiled_card(
        &mut self,
        card: ObjectId,
        source: DamageSourceRef,
        acquisition: u64,
        seen: SeatSet,
        follow_source: bool,
    ) {
        if !self.object(card).is_some_and(|o| o.zone == Zone::Exile) {
            return;
        }
        let blank = self.bare_base(NAMELESS);
        let object = self.object_mut(card).expect("exiled card exists");
        object.original_base = Some(Arc::clone(&object.base));
        object.base = blank;
        object.cache.clear();
        object.status.insert(Status::FACE_DOWN);
        object.riders.push(Rider::LinkedExile {
            source,
            acquisition,
        });
        object.riders.push(Rider::ExileVisibility {
            seen,
            follow_source,
        });
        if follow_source
            && let Some(host) = self
                .object_mut(source.object)
                .filter(|o| o.zone == Zone::Battlefield && o.version == source.version)
        {
            host.riders.retain(|r| !matches!(r, Rider::HideawayHost(_)));
            host.riders.push(Rider::HideawayHost(source.version));
        }
        self.learn_hideaway_cards(source.object);
        self.invalidate_projections();
    }

    /// Turns an exiled card face down that no permanent keeps a link to, with
    /// `seen` as the only players who know it (CR 406.3).
    pub(crate) fn hide_unlinked_exiled_card(&mut self, card: ObjectId, seen: SeatSet) {
        self.conceal_exiled_card(card);
        if let Some(object) = self
            .object_mut(card)
            .filter(|o| o.zone == Zone::Exile && o.status.contains(Status::FACE_DOWN))
        {
            object.riders.push(Rider::ExileVisibility {
                seen,
                follow_source: false,
            });
        }
    }

    /// Reveal immediately before announcing a cast or land play (CR 406.3a).
    /// Lets `player` look at a card that lies face down in exile, and only
    /// them; false if it does not lie there (CR 406.3).
    pub(crate) fn look_at_exiled_card(&mut self, card: ObjectId, player: PlayerId) -> bool {
        let Some(object) = self
            .object_mut(card)
            .filter(|o| o.zone == Zone::Exile && o.status.contains(Status::FACE_DOWN))
        else {
            return false;
        };
        let known = object
            .riders
            .iter()
            .any(|r| matches!(r, Rider::ExileVisibility { seen, .. } if seen.contains(player)));
        if !known {
            let mut seen = SeatSet::new();
            seen.insert(player);
            object.riders.push(Rider::ExileVisibility {
                seen,
                follow_source: false,
            });
            self.invalidate_projections();
        }
        true
    }

    pub(crate) fn reveal_exiled_card(&mut self, card: ObjectId) -> bool {
        let Some(object) = self.object_mut(card).filter(|o| o.zone == Zone::Exile) else {
            return false;
        };
        if !object.status.contains(Status::FACE_DOWN) {
            return false;
        }
        if let Some(base) = object.original_base.take() {
            object.base = base;
        }
        object.status.remove(Status::FACE_DOWN);
        object.cache.clear();
        self.invalidate_projections();
        self.refresh_characteristics();
        true
    }

    /// A play that could not legally be completed leaves the original card hidden.
    pub(crate) fn conceal_exiled_card(&mut self, card: ObjectId) {
        let Some(object) = self
            .object(card)
            .filter(|o| o.zone == Zone::Exile && !o.status.contains(Status::FACE_DOWN))
        else {
            return;
        };
        let original = Arc::clone(&object.base);
        let blank = self.bare_base(NAMELESS);
        let object = self.object_mut(card).expect("exiled card exists");
        object.original_base = Some(original);
        object.base = blank;
        object.face_index = 0;
        object.status.insert(Status::FACE_DOWN);
        object.cache.clear();
        self.invalidate_projections();
    }

    /// Mark this exact exiled incarnation as foretold and privately visible
    /// to its owner. No counters or linked host are involved (CR 702.143a).
    pub(crate) fn foretell_exiled_card(&mut self, card: ObjectId, owner: PlayerId, turn: u32) {
        self.conceal_exiled_card(card);
        let object = self.object_mut(card).expect("foretold card exists");
        object.riders.push(Rider::Foretold { turn });
        object.riders.push(Rider::ExileVisibility {
            seen: std::iter::once(owner).collect(),
            follow_source: false,
        });
    }

    /// Exile `card` face up (if not already in exile) and mark it as plotted by
    /// `player` on the current turn (`CR 702.170a`, `CR 702.170c`).
    ///
    /// Per `CR 702.170c`, only cards can become plotted: tokens or copies of
    /// spells/abilities exiled this way cease to exist without becoming plotted.
    pub(crate) fn plot_card_into_exile(&mut self, player: PlayerId, card: ObjectId) -> bool {
        let Some((owner, zone)) = self.object(card).map(|o| (o.owner, o.zone)) else {
            return false;
        };
        if zone != Zone::Exile {
            let _ = self.move_object(
                card,
                ZoneLocation::Exile(owner),
                crate::zone::ZonePosition::Top,
                crate::event::Cause::Effect,
            );
        }
        let _ = self.reveal_exiled_card(card);
        let turn = self.turn.number;
        let Some(object) = self.object_mut(card) else {
            return false;
        };
        if object.zone != Zone::Exile
            || !object.is_card()
            || object.riders.contains(&Rider::SpellCopy)
            || object.riders.contains(&Rider::AbilityCopy)
        {
            return false;
        }
        object
            .riders
            .retain(|r| !matches!(r, Rider::Plotted | Rider::PlottedOnTurn(_)));
        object.riders.push(Rider::Plotted);
        object.riders.push(Rider::PlottedOnTurn(turn));
        self.journal.record(crate::event::GameEvent::CardPlotted {
            object: card,
            player,
        });
        true
    }

    /// Called when control actually changes, and when a hideaway host phases in.
    /// Only exile is visited; ordinary projection passes do not scan for rights.
    pub(crate) fn learn_hideaway_cards(&mut self, host: ObjectId) {
        let Some(object) = self.object(host).filter(|o| {
            o.zone == Zone::Battlefield
                && !o.status.contains(Status::PHASED_OUT)
                && o.riders.contains(&Rider::HideawayHost(o.version))
        }) else {
            return;
        };
        let source = DamageSourceRef {
            object: host,
            version: object.version,
        };
        let controller = object.controller;
        let cards: Vec<_> = (0..self.players.len())
            .flat_map(|i| self.zones.list(ZoneLocation::Exile(PlayerId::new(u8::try_from(i).expect("seat fits")))))
            .copied()
            .filter(|&id| self.object(id).is_some_and(|o| {
                o.riders.iter().any(|r| matches!(r, Rider::LinkedExile { source: s, .. } if *s == source))
                    && o.riders.iter().any(|r| matches!(r, Rider::ExileVisibility { seen, follow_source: true } if !seen.contains(controller)))
            }))
            .collect();
        for card in cards {
            let object = self.object_mut(card).expect("exiled card exists");
            for rider in &mut object.riders {
                if let Rider::ExileVisibility {
                    seen,
                    follow_source: true,
                } = rider
                {
                    seen.insert(controller);
                }
            }
        }
    }

    /// Records [`crate::event::GameEvent::PlayerScried`] when an active
    /// ability, granted trigger, off-battlefield trigger, or delayed trigger
    /// watches [`baylee_cards_dsl::Trigger::Scried`].
    ///
    /// Skipping unobserved scry events preserves `trigger_scan_seq` (and
    /// therefore `snapshot_hash` and simulation RNG seeds) on existing games
    /// that scry with no scry observer in play.
    pub(crate) fn record_player_scried(&mut self, player: PlayerId, count: u8) {
        self.record_scry(player, count, count);
    }

    /// Records a scry of `asked` cards that found an empty library: it still
    /// happened (CR 701.22d), and no card was looked at.
    pub(crate) fn record_scry_of_nothing(&mut self, player: PlayerId, asked: u8) {
        // COMPAT(rules_revision 6): below it the event carried `asked`.
        let count = if self.rules_revision < 6 { asked } else { 0 };
        self.record_scry(player, asked, count);
    }

    fn record_scry(&mut self, player: PlayerId, asked: u8, count: u8) {
        if asked == 0
            || !self.has_trigger_observer(|t| matches!(t, baylee_cards_dsl::Trigger::Scried { .. }))
        {
            return;
        }
        self.journal
            .record(crate::event::GameEvent::PlayerScried { player, count });
    }

    /// Records [`crate::event::GameEvent::PlayerSurveilled`] (`CR 701.25a–d`)
    /// when `count >= 1` and an active observer watches [`baylee_cards_dsl::Trigger::Surveilled`],
    /// while updating per-turn first-surveil seat history when tracked.
    pub(crate) fn record_player_surveilled(&mut self, player: PlayerId, count: u8) {
        if count == 0 {
            return;
        }
        let first_this_turn = if self.per_turn.surveilled_seats.tracked {
            if self.per_turn.surveilled_seats.items.contains(&player) {
                false
            } else {
                self.per_turn.surveilled_seats.items.push(player);
                true
            }
        } else {
            true
        };
        if !self.has_trigger_observer(|t| matches!(t, baylee_cards_dsl::Trigger::Surveilled { .. }))
        {
            return;
        }
        self.journal
            .record(crate::event::GameEvent::PlayerSurveilled {
                player,
                count,
                first_this_turn,
            });
    }

    /// Records [`crate::event::GameEvent::RoomFullyUnlocked`] (`CR 709.5i`)
    /// when an active observer watches [`baylee_cards_dsl::Trigger::RoomFullyUnlocked`].
    pub(crate) fn record_room_fully_unlocked(&mut self, object: ObjectId, player: PlayerId) {
        if !self.has_trigger_observer(|t| {
            matches!(t, baylee_cards_dsl::Trigger::RoomFullyUnlocked { .. })
        }) {
            return;
        }
        self.journal
            .record(crate::event::GameEvent::RoomFullyUnlocked { object, player });
    }

    fn has_trigger_observer(&self, pred: impl Fn(&baylee_cards_dsl::Trigger) -> bool) -> bool {
        let modifier_watches = |m: &baylee_cards_dsl::Modifier| {
            matches!(
                m,
                baylee_cards_dsl::Modifier::GrantTriggered { trigger, .. }
                | baylee_cards_dsl::Modifier::GrantTriggeredDefinition(
                    baylee_cards_dsl::AbilityDef::Triggered { trigger, .. }
                    | baylee_cards_dsl::AbilityDef::ModalTriggered { trigger, .. },
                ) if pred(trigger)
            )
        };
        let ability_watches = |ab: &baylee_cards_dsl::AbilityDef| match ab {
            baylee_cards_dsl::AbilityDef::Triggered { trigger, .. }
            | baylee_cards_dsl::AbilityDef::ModalTriggered { trigger, .. } => pred(trigger),
            baylee_cards_dsl::AbilityDef::Static(sa) => modifier_watches(&sa.modifier),
            _ => false,
        };
        if self.effects.iter().any(|fx| modifier_watches(&fx.modifier))
            || self.delayed.iter().any(|d| match &d.when {
                crate::state::DelayedWhen::OnEvent { trigger, .. } => pred(trigger),
                _ => false,
            })
        {
            return true;
        }
        if self.battlefield_seen().any(|id| {
            self.object(id)
                .is_some_and(|o| o.abilities(&*self.bases).iter().any(ability_watches))
        }) {
            return true;
        }
        (0..self.players.len()).any(|seat| {
            let p = PlayerId::new(u8::try_from(seat).expect("seat fits"));
            [
                ZoneLocation::Command(p),
                ZoneLocation::Graveyard(p),
                ZoneLocation::Exile(p),
            ]
            .into_iter()
            .flat_map(|loc| self.zones.list(loc).iter().copied())
            .any(|id| {
                self.object(id)
                    .is_some_and(|o| o.abilities(&*self.bases).iter().any(ability_watches))
            })
        })
    }
}
