//! `ReplacementRule::DrawInstead`: what one draw becomes.
//!
//! Its question and its order among the other replacements of a draw are
//! [`super::draw_offer`]'s.

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::choice::{CastModeDesc, CastModeKind, Pending};
use baylee_cards_dsl::{DrawInstead, ReplacementRule};

impl GameState {
    /// Replaces the front draw; a question, where the instruction asks one.
    pub(super) fn apply_draw_instead(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        rule: ReplacementRule,
    ) -> Option<DrawReplacement> {
        let ReplacementRule::DrawInstead { instead, .. } = rule else {
            return None;
        };
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(source, rule);
        self.draw_front.replaced = true;
        match instead {
            DrawInstead::Counter(kind) => {
                crate::replacement::put_counters_by(self, player, source, kind, 1);
            }
            DrawInstead::RevealUntilKind { random_order } => {
                return Some(DrawReplacement::LandOrNonland {
                    source,
                    random_order,
                });
            }
            DrawInstead::ReturnFromGraveyardOrLose => {
                let graveyard = self.zones.list(ZoneLocation::Graveyard(player)).clone();
                if !graveyard.is_empty() {
                    self.draw_front.looked = graveyard;
                    return Some(DrawReplacement::ReturnFromGraveyard(source));
                }
                let _ = crate::sba::lose_by_effect(self, player);
            }
            DrawInstead::ExileTopFaceDown => self.exile_top_with(player, source),
        }
        self.take_front_draw();
        None
    }

    /// The top card of `player`'s library, face down among the cards exiled
    /// with `source`.
    fn exile_top_with(&mut self, player: PlayerId, source: ObjectId) {
        let Some(&card) = self.zones.list(ZoneLocation::Library(player)).last() else {
            return;
        };
        let Some(host) = self.source_identity(source) else {
            return;
        };
        let owner = self.object(card).map_or(player, |o| o.owner);
        let acquisition = self
            .object(source)
            .map_or(0, crate::object::GameObject::rules_acquisition);
        let _ = self.move_object(
            card,
            ZoneLocation::Exile(owner),
            ZonePosition::Top,
            Cause::Effect,
        );
        if let Some(object) = self
            .object_mut(card)
            .filter(|object| object.zone == Zone::Exile)
        {
            for rider in [
                Rider::Linked {
                    host: host.object,
                    until: None,
                },
                Rider::ExiledWith {
                    host: host.object,
                    version: u16::try_from(host.version).unwrap_or(u16::MAX),
                },
                Rider::LinkedExile {
                    source: host,
                    acquisition,
                },
            ] {
                object.riders.push(rider);
            }
            self.remember_link(card, host);
            self.blank_exiled_card(card);
            self.invalidate_projections();
        }
    }

    /// "Choose land or nonland": the two halves of one printed sentence.
    pub(super) fn land_or_nonland_question(player: PlayerId, source: ObjectId) -> Pending {
        Pending::ChooseCastMode {
            player,
            object: source,
            options: (0..2)
                .map(|index| CastModeDesc {
                    index,
                    kind: CastModeKind::Mode(index as usize),
                    cost: baylee_core::mana::ManaCost::default(),
                })
                .collect(),
        }
    }

    /// The kind chosen for `replacement`, then the next question, if any.
    pub(crate) fn draw_mode_answered(
        &mut self,
        replacement: DrawReplacement,
        mode: usize,
        defer_miracle: bool,
    ) -> Option<(PlayerId, DrawReplacement)> {
        if let DrawReplacement::LandOrNonland { random_order, .. } = replacement {
            let &(front, _) = self.draws_to_offer.front()?;
            let player = self.draw_front.active_drawer.unwrap_or(front);
            if self.has_left(player) {
                self.draw_front = FrontDraw::default();
            } else if let Some(next) = self.reveal_until_kind(player, mode == 0, random_order) {
                return Some((player, next));
            }
        }
        self.next_draw_offer_deferring(defer_miracle)
    }

    fn reveal_until_kind(
        &mut self,
        player: PlayerId,
        land: bool,
        random_order: bool,
    ) -> Option<DrawReplacement> {
        let is_land = |id: &ObjectId| {
            self.object(*id).is_some_and(|card| {
                card.characteristics()
                    .types
                    .contains(baylee_core::types::TypeSet::LAND)
            })
        };
        let library = self.zones.list(ZoneLocation::Library(player));
        let found = library.iter().rposition(|id| is_land(id) == land);
        let mut revealed: Vec<ObjectId> = library[found.unwrap_or(0)..].to_vec();
        revealed.reverse();
        if !revealed.is_empty() {
            self.journal.record(GameEvent::Revealed {
                player,
                cards: revealed.clone(),
            });
        }
        if found.is_some()
            && let Some(card) = revealed.pop()
        {
            let _ = self.move_object(
                card,
                ZoneLocation::Hand(player),
                ZonePosition::Top,
                Cause::Effect,
            );
        }
        if revealed.len() > 1 && !random_order {
            self.draw_front.looked = revealed;
            return Some(DrawReplacement::LookBottomOrder);
        }
        self.put_on_bottom_in_random_order(player, revealed);
        self.take_front_draw();
        None
    }

    /// "Return a card from your graveyard to your hand."
    pub(super) fn return_instead_of_draw(&mut self, player: PlayerId, chosen: Option<ObjectId>) {
        let graveyard = std::mem::take(&mut self.draw_front.looked);
        if let Some(card) = chosen.filter(|card| graveyard.contains(card)) {
            let _ = self.move_object(
                card,
                ZoneLocation::Hand(player),
                ZonePosition::Top,
                Cause::Effect,
            );
        }
        self.take_front_draw();
    }
}
