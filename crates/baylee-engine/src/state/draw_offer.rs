//! Replacements of a card draw, offered card by card.
//!
//! A draw is an event of its own however many an instruction asks for: "If
//! a player is instructed to draw multiple cards, that player performs that
//! many individual card draws" (CR 121.2). Five things here can replace one:
//! Island Sanctuary's skip in its controller's draw step (CR 614.10), dredge
//! from the drawing player's graveyard (CR 702.52a), Chains of
//! Mephistopheles (every draw but the first of a draw step), and the next-draw
//! effects of Ring of Ma'rûf and Aladdin's Lamp. Each is applied even to a
//! player with no library (CR 121.6a, 614.11), and a replaced draw within a
//! sequence is finished before the sequence goes on (CR 614.11a).
//!
//! Sanctuary and dredge are optional and end the draw; Chains, Lamp and Ring
//! are not optional. The drawing player chooses which applies next when more
//! than one could and the order matters (CR 616.1, 616.1e): the optional ones
//! are offered first, and declining them is choosing a mandatory one or the
//! plain draw. Chains and Lamp leave a draw behind, a new opportunity for
//! every replacement not yet applied to it (CR 614.5, 616.1f, 616.2), so the
//! optional ones are asked again about that draw.
//!
//! `GameState::draw_cards` cannot ask, so a draw that could be replaced
//! waits in [`GameState::draws_to_offer`]. Two drainers ask about it: a
//! resolution, before its next instruction (`resolve::run`), and the
//! machine, for the turn-based draw and anything queued outside a
//! resolution (`Engine::offer_queued_draw`). Both build the same question
//! here and hand the answer back here; what the front draw has been through
//! so far is [`GameState::draw_front`].

#[allow(clippy::wildcard_imports)] // the parent's vocabulary
use super::*;
use crate::choice::{ChoicePrompt, Pending, YesNoPrompt};
use crate::object::Status;
use baylee_cards_dsl::{AbilityDef, Modifier, ReplacementRule};
use baylee_core::ids::EffectId;

/// The question about the waiting card draw at the front of the queue.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DrawReplacement {
    /// A permanent's optional draw-step skip (yes or no).
    Skip(ObjectId),
    /// Another player may pay life to put the revealed card in its owner's graveyard.
    Deny {
        /// Other player offered the payment in APNAP order.
        payer: PlayerId,
        /// The replacement's fixed life cost.
        life: u8,
    },
    /// One resolved Ring ability's next-draw replacement: which card from
    /// outside the game.
    Wish(EffectId),
    /// Which dredge card, if any, replaces the draw.
    Dredge,
    /// Which of several replacements applies next.
    Order,
    /// Which card this Chains of Mephistopheles has the player discard.
    Discard(ObjectId),
    /// Which of the cards an Aladdin's Lamp looked at go to the bottom: all
    /// but one.
    Bottom,
    /// Choose one of the looked-at top cards to put into hand (`ReplaceDrawLookTop`).
    LookPick {
        /// `true` to put remaining cards into graveyard; `false` for bottom of library.
        rest_to_graveyard: bool,
    },
    /// Choose the next remaining looked-at card to put on the bottom of library.
    LookBottomOrder,
    /// Search your library for a card to put into your hand (*Archmage Ascension*).
    SearchLibrary(ObjectId),
    /// Return a matching card from your graveyard to the battlefield (*Out of the Tombs*).
    ReanimateFromGraveyard(ObjectId),
    /// Choose which multi-card draw replacement applies next (*Alms Collector* /
    /// *Quantum Riddler*, CR 616.1).
    MultiOrder,
    /// Reveal the first card drawn this turn, now in this hand incarnation,
    /// for miracle (CR 702.94a; rules revision 1 on). Not a replacement: the
    /// card has been drawn, and the question comes before the instruction's
    /// next card is (`GameState::miracle_draws`).
    MiracleReveal(baylee_core::ids::DamageSourceRef),
    /// The front draw would put this commander from the top of its owner's
    /// library into their hand: the owner may put it into the command zone
    /// instead (CR 903.9b; rules revision 1 on). Yes replaces that one draw,
    /// so no card is drawn for it (CR 614.6); no draws the commander.
    Commander(baylee_core::ids::DamageSourceRef),
    // Lane "faults" (`ReplacementRule::DrawInstead`).
    /// Choose land or nonland, which the revealing then looks for.
    LandOrNonland {
        /// The permanent whose replacement it is.
        source: ObjectId,
        /// Whether the other cards go to the bottom in a random order.
        random_order: bool,
    },
    /// Return a card from the graveyard to the hand instead.
    ReturnFromGraveyard(ObjectId),
}

/// What the replacements have done so far to the draw at the front of
/// [`GameState::draws_to_offer`]; default between draws.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FrontDraw {
    /// Island Sanctuaries whose skip the player declined for this draw.
    pub declined: Vec<ObjectId>,
    /// The player declined to dredge this draw.
    pub dredge_declined: bool,
    /// Chains of Mephistopheles already applied to this draw (CR 614.5).
    pub applied: Vec<ObjectId>,
    /// The cards an Aladdin's Lamp is looking at, top first.
    pub looked: Vec<ObjectId>,
    /// The original draw instruction was replaced (CR 614.11b).
    pub replaced: bool,
    /// Revealed exact library incarnation and remaining APNAP payment offers.
    pub denial: Option<(baylee_core::ids::DamageSourceRef, u8, Vec<PlayerId>)>,
    /// Current player drawing this individual card when redirected (`Notion Thief`).
    pub active_drawer: Option<PlayerId>,
    /// Extra draws spawned by `ReplaceDrawWithDraws`, carrying already-applied sources.
    pub spawned: Vec<(PlayerId, Vec<ObjectId>)>,
    /// Multi-draw replacements (`ReplaceMultiDraw`) already applied to the front
    /// instruction (CR 614.5).
    pub multi_applied: Vec<ObjectId>,
    /// Whether the front instruction has finished multi-draw replacement checks.
    pub multi_settled: bool,
    /// Pending sibling draws produced by `MultiDrawReplacementKind::EachDrawsOne`,
    /// popped in CR 121.2c APNAP order and carrying their CR 614.5 `multi_applied` lineage.
    pub multi_pending: Vec<(PlayerId, Vec<ObjectId>)>,
}

impl std::hash::Hash for FrontDraw {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.declined.hash(state);
        self.dredge_declined.hash(state);
        self.applied.hash(state);
        self.looked.hash(state);
        self.replaced.hash(state);
        self.denial.hash(state);
        // Only emit bytes when active so idle `FrontDraw::default()` preserves
        // historical replay hashes bit-for-bit.
        if let Some(drawer) = self.active_drawer {
            252_u8.hash(state);
            drawer.hash(state);
        }
        if !self.spawned.is_empty() {
            253_u8.hash(state);
            self.spawned.hash(state);
        }
        if !self.multi_applied.is_empty() || self.multi_settled || !self.multi_pending.is_empty() {
            255_u8.hash(state);
            580_u16.hash(state);
            self.multi_settled.hash(state);
            self.multi_applied.hash(state);
            self.multi_pending.hash(state);
        }
    }
}

/// A replacement that applies to the draw whether its player likes it or
/// not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mandatory {
    /// Chains of Mephistopheles.
    Chains(ObjectId),
    RevealMatch(ObjectId, &'static baylee_cards_dsl::Filter),
    RevealDeny(ObjectId, u8),
    /// Hullbreacher: replaces an opponent's draw (except the first in each of
    /// their draw steps) with its controller creating `token`.
    Hullbreacher {
        source: ObjectId,
        controller: PlayerId,
        token: &'static baylee_cards_dsl::TokenDef,
    },
    /// Notion Thief: replaces an opponent's non-first draw-step draw with you drawing.
    NotionThief {
        source: ObjectId,
        controller: PlayerId,
    },
    /// Thought Reflection / Teferi's Ageless Insight.
    ReplaceWithDraws {
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
    },
    /// Mandatory draw skip (Omen Machine, Possessed Portal, empty-library skip).
    SkipDraw {
        source: ObjectId,
        rule: ReplacementRule,
    },
    /// Laboratory Maniac: win the game instead of drawing from an empty library.
    WinGame(ObjectId),
    /// Underrealm Lich / Tomorrow, Azami's Familiar.
    LookTop {
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
        rest_to_graveyard: bool,
    },
    /// Uba Mask: exile the top card of library instead of drawing.
    ExileTop {
        source: ObjectId,
        rule: ReplacementRule,
        face_down: bool,
        may_play_this_turn: bool,
    },
    /// An Aladdin's Lamp effect.
    Lamp {
        effect: EffectId,
        source: Option<ObjectId>,
        count: u32,
    },
    /// A Ring of Ma'rûf effect.
    Wish {
        effect: EffectId,
        source: Option<ObjectId>,
    },
    /// *Eruth, Tormented Prophet*: exile top `count` cards instead of drawing.
    ExileTopN {
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
        face_down: bool,
        may_play_this_turn: bool,
    },
    /// *Sages of the Anima*: reveal top `count`, put all matching into hand, rest bottom.
    RevealAllMatching {
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
        filter: &'static baylee_cards_dsl::Filter,
    },
    /// *Blood Scrivener*, *Reed Richards*: draw `count` cards + optional life loss.
    ReplaceWithDrawsThen {
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
        lose_life: u16,
        mark_extra: bool,
    },
    /// *Ormos, Archive Keeper*: empty-library draw puts counters on source instead.
    EmptyLibraryCounters {
        source: ObjectId,
        rule: ReplacementRule,
        controller: PlayerId,
        kind: baylee_cards_dsl::CounterKind,
        count: u16,
    },
    /// *Out of the Tombs*: empty-library draw reanimates or loses the game.
    EmptyLibraryReanimateOrLose {
        source: ObjectId,
        rule: ReplacementRule,
        filter: &'static baylee_cards_dsl::Filter,
    },
    /// One-shot next-draw replacement (*Words of Worship*, *Words of Wilding*).
    NextDrawReplace {
        effect: EffectId,
        source: Option<ObjectId>,
        replacement: baylee_cards_dsl::NextDrawReplacement,
    },
    /// `ReplacementRule::DrawInstead` without "you may".
    Instead {
        source: ObjectId,
        rule: ReplacementRule,
    },
}

impl Mandatory {
    /// The object a player names to choose it.
    const fn source(self) -> Option<ObjectId> {
        match self {
            Self::Chains(source)
            | Self::RevealMatch(source, _)
            | Self::RevealDeny(source, _)
            | Self::Hullbreacher { source, .. }
            | Self::NotionThief { source, .. }
            | Self::ReplaceWithDraws { source, .. }
            | Self::SkipDraw { source, .. }
            | Self::WinGame(source)
            | Self::LookTop { source, .. }
            | Self::ExileTop { source, .. }
            | Self::ExileTopN { source, .. }
            | Self::RevealAllMatching { source, .. }
            | Self::ReplaceWithDrawsThen { source, .. }
            | Self::EmptyLibraryCounters { source, .. }
            | Self::EmptyLibraryReanimateOrLose { source, .. }
            | Self::Instead { source, .. } => Some(source),
            Self::Lamp { source, .. }
            | Self::Wish { source, .. }
            | Self::NextDrawReplace { source, .. } => source,
        }
    }
}

impl GameState {
    fn reveal_draw_replacements(&self, player: PlayerId) -> Vec<Mandatory> {
        self.replacement_rules
            .iter()
            .filter(|r| {
                !self.draw_front.applied.contains(&r.source)
                    && self.object(r.source).is_some_and(|o| {
                        o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
                    })
            })
            .filter_map(|r| match r.rule {
                ReplacementRule::RevealDrawPutMatchingInGraveyard(filter)
                    if r.controller == player =>
                {
                    Some(Mandatory::RevealMatch(r.source, filter))
                }
                ReplacementRule::RevealDrawOthersMayPayLife(life) => {
                    Some(Mandatory::RevealDeny(r.source, life))
                }
                _ => None,
            })
            .collect()
    }

    fn reveal_draw_top(&mut self, player: PlayerId) -> Option<baylee_core::ids::DamageSourceRef> {
        let &card = self.zones.list(ZoneLocation::Library(player)).last()?;
        let version = self.object(card)?.version;
        self.journal.record(GameEvent::Revealed {
            player,
            cards: vec![card],
        });
        Some(baylee_core::ids::DamageSourceRef {
            object: card,
            version,
        })
    }

    fn deny_revealed_draw(&mut self, card: baylee_core::ids::DamageSourceRef) {
        let Some(owner) = self
            .source_object(card)
            .filter(|o| o.zone == Zone::Library)
            .map(|o| o.owner)
        else {
            return;
        };
        let _ = self.move_object(
            card.object,
            ZoneLocation::Graveyard(owner),
            ZonePosition::Top,
            Cause::Effect,
        );
    }

    fn next_draw_denial(&mut self) -> Option<DrawReplacement> {
        let (_, life, remaining) = self.draw_front.denial.as_ref()?;
        let life = *life;
        if let Some(&payer) = remaining
            .iter()
            .find(|&&p| !self.has_left(p) && self.can_pay_life(p, i32::from(life)))
        {
            return Some(DrawReplacement::Deny { payer, life });
        }
        self.draw_front.denial = None;
        self.reopen_front_draw();
        None
    }

    /// The first Island Sanctuary `player` controls that could replace a
    /// draw of theirs now and is not in `declined`: only during their own
    /// draw step (CR 504), only while they are in the game, and only from
    /// a source on the battlefield that has not phased out.
    pub(crate) fn draw_skip_source(
        &self,
        player: PlayerId,
        declined: &[ObjectId],
    ) -> Option<ObjectId> {
        if self.has_left(player) {
            return None;
        }
        let in_own_draw_step = self.in_own_draw_step(player);
        let library_empty = self.zones.list(ZoneLocation::Library(player)).is_empty();
        self.replacement_rules
            .iter()
            .filter(|r| {
                !declined.contains(&r.source)
                    && self.object(r.source).is_some_and(|o| {
                        o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
                    })
                    && match r.rule {
                        ReplacementRule::MaySkipDrawStepDraw => {
                            in_own_draw_step && r.controller == player
                        }
                        ReplacementRule::MaySkipDrawStepGainLife(_) => {
                            in_own_draw_step
                                && r.controller == player
                                && self.next_draw_is_first_in_draw_step(player)
                        }
                        ReplacementRule::SkipDrawInstead {
                            who,
                            optional: true,
                            empty_library_only,
                        } => {
                            (!empty_library_only || library_empty)
                                && crate::eval::players(who, self, r.controller)
                                    .is_some_and(|ps| ps.contains(&player))
                        }
                        ReplacementRule::ReplaceDrawMaySearchToHand { condition } => {
                            r.controller == player
                                && condition.is_none_or(|c| {
                                    crate::eval::condition_holds(self, r.controller, r.source, c)
                                })
                        }
                        ReplacementRule::DrawInstead { optional: true, .. } => {
                            r.controller == player
                        }
                        _ => false,
                    }
            })
            .map(|r| r.source)
            .next()
    }

    fn has_potential_draw_rule(&self, player: PlayerId) -> bool {
        self.replacement_rules.iter().any(|r| {
            self.object(r.source).is_some_and(|o| {
                o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
            }) && match r.rule {
                ReplacementRule::WinOnEmptyLibraryDraw
                | ReplacementRule::ReplaceDrawLookTop { .. }
                | ReplacementRule::ReplaceDrawRevealAllMatching { .. }
                | ReplacementRule::ReplaceDrawEmptyLibraryWithCounters { .. }
                | ReplacementRule::ReplaceDrawEmptyLibraryReanimateOrLose { .. }
                | ReplacementRule::ReplaceDrawMaySearchToHand { .. }
                | ReplacementRule::DrawInstead { .. } => r.controller == player,
                ReplacementRule::OpponentsExtraDrawsYouDraw => {
                    self.is_opponent(player, r.controller)
                }
                ReplacementRule::SkipDrawInstead { who, .. }
                | ReplacementRule::ReplaceDrawWithDraws { who, .. }
                | ReplacementRule::ReplaceDrawExileTop { who, .. }
                | ReplacementRule::ReplaceDrawExileTopN { who, .. }
                | ReplacementRule::ReplaceDrawWithDrawsThen { who, .. }
                | ReplacementRule::ReplaceMultiDraw { who, .. } => {
                    crate::eval::players(who, self, r.controller)
                        .is_some_and(|ps| ps.contains(&player))
                }
                _ => false,
            }
        })
    }

    /// The most cards one instruction to draw `count` can have `player` draw
    /// after everything they own has left the battlefield, taking its
    /// replacements with it.
    pub(crate) fn most_draws_once_theirs_is_gone(&self, player: PlayerId, count: usize) -> usize {
        if count == 0 {
            return 0;
        }
        let rules = || {
            self.replacement_rules.iter().filter(|r| {
                self.object(r.source).is_some_and(|o| {
                    o.zone == Zone::Battlefield
                        && !o.status.contains(Status::PHASED_OUT)
                        && o.owner != player
                })
            })
        };
        let affects = |who, controller| {
            crate::eval::players(who, self, controller).is_some_and(|ps| ps.contains(&player))
        };
        // What changes the instruction comes before what changes each draw.
        let cards = rules().fold(count, |cards, r| match r.rule {
            ReplacementRule::ReplaceMultiDraw {
                who,
                kind: baylee_cards_dsl::MultiDrawReplacementKind::AddCards(add),
                ..
            } if affects(who, r.controller) => cards.saturating_add(usize::from(add)),
            _ => cards,
        });
        rules().fold(cards, |cards, r| match r.rule {
            ReplacementRule::ReplaceDrawWithDraws { who, count, .. }
            | ReplacementRule::ReplaceDrawWithDrawsThen { who, count, .. }
                if affects(who, r.controller) =>
            {
                cards.saturating_mul(usize::from(count).max(1))
            }
            _ => cards,
        })
    }

    /// Whether some replacement could modify a draw `player` made now, so
    /// that the draw has to wait to be asked about.
    pub(crate) fn draw_may_be_replaced(&self, player: PlayerId) -> bool {
        self.draw_skip_source(player, &[]).is_some()
            || self.has_potential_draw_rule(player)
            || self.effects.iter().any(|effect| {
                effect.controller == player
                    && matches!(
                        effect.modifier,
                        Modifier::NextDrawWish
                            | Modifier::NextDrawFromTop { .. }
                            | Modifier::NextDrawReplace(_)
                    )
            })
            || !self.reveal_draw_replacements(player).is_empty()
            || !self.chains_sources().is_empty()
            || !self.hullbreacher_sources(player).is_empty()
            || !self.dredge_options(player).is_empty()
    }

    /// Whether one of the next `count` cards `player` would draw is their
    /// own commander, so that the draw goes a card at a time and the owner
    /// is asked before that card moves (CR 903.9b). From rules revision 1.
    pub(crate) fn commander_in_draw_prefix(&self, player: PlayerId, count: usize) -> bool {
        // COMPAT(rules_revision 1): below it a commander on top of its
        // owner's library is drawn into their hand unasked, as every record
        // from before the revision played it.
        if self.rules_revision < 1 {
            return false;
        }
        let Some(commanders) = self.commanders.get(usize::from(player.get())) else {
            return false;
        };
        !commanders.is_empty()
            && self
                .zones
                .list(ZoneLocation::Library(player))
                .iter()
                .rev()
                .take(count)
                .any(|&id| commanders.iter().any(|commander| commander.object == id))
    }

    /// `player`'s own commander, if it is the card their next draw would
    /// put into their hand (from rules revision 1, as
    /// [`Self::commander_in_draw_prefix`]).
    fn commander_at_draw_top(&self, player: PlayerId) -> Option<baylee_core::ids::DamageSourceRef> {
        // COMPAT(rules_revision 1): see `commander_in_draw_prefix`.
        if self.rules_revision < 1 {
            return None;
        }
        let &card = self.zones.list(ZoneLocation::Library(player)).last()?;
        if self.commander_owner(card, ZoneLocation::Hand(player)) != Some(player) {
            return None;
        }
        self.source_identity(card)
    }

    /// Every Chains of Mephistopheles on the battlefield, phased in: it
    /// reads every player's draws, whoever controls it.
    fn chains_sources(&self) -> Vec<ObjectId> {
        let mut sources = Vec::new();
        for rule in &self.replacement_rules {
            if rule.rule == ReplacementRule::DiscardInsteadOfLaterDraws
                && !sources.contains(&rule.source)
                && self.object(rule.source).is_some_and(|o| {
                    o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
                })
            {
                sources.push(rule.source);
            }
        }
        sources
    }

    /// Every Hullbreacher-style replacement on the battlefield controlled by
    /// an opponent of `player`.
    fn hullbreacher_sources(
        &self,
        player: PlayerId,
    ) -> Vec<(ObjectId, PlayerId, &'static baylee_cards_dsl::TokenDef)> {
        let mut sources = Vec::new();
        for rule in &self.replacement_rules {
            if let ReplacementRule::OpponentsExtraDrawsCreateToken(token) = rule.rule
                && self.is_opponent(player, rule.controller)
                && !sources.iter().any(|(s, _, _)| *s == rule.source)
                && self.object(rule.source).is_some_and(|o| {
                    o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
                })
            {
                sources.push((rule.source, rule.controller, token));
            }
        }
        sources
    }

    /// The N of `card`'s dredge, read off its printed rules and active graveyard grants.
    fn dredge_count(&self, card: ObjectId) -> Option<u8> {
        let obj = self.object(card)?;
        let chars = obj.characteristics();
        let printed = if chars.abilities_lost.is_none() && !chars.rules_text_lost {
            self.printed_ability_list(card).and_then(|list| {
                list.abilities.iter().find_map(|ability| match ability {
                    AbilityDef::Replacement(ReplacementRule::Dredge(n)) => Some(*n),
                    _ => None,
                })
            })
        } else {
            None
        };
        let granted = self
            .effects
            .iter()
            .filter_map(|fx| match fx.modifier {
                baylee_cards_dsl::Modifier::GrantsDredge(n)
                    if chars.abilities_lost.is_none_or(|lost| {
                        crate::object::Characteristics::lost_at(fx.timestamp) > lost
                    }) && crate::effects::applies_to(self, fx, obj) =>
                {
                    Some(n)
                }
                _ => None,
            })
            .max();
        printed.into_iter().chain(granted).max()
    }

    /// The cards in `player`'s graveyard whose dredge could replace a draw
    /// of theirs now: cards they own (a token is no card, CR 108.2b) with
    /// at least as many cards in their library as the dredge mills
    /// (CR 702.52b).
    pub(crate) fn dredge_options(&self, player: PlayerId) -> Vec<ObjectId> {
        if self.has_left(player) {
            return Vec::new();
        }
        let library = self.zones.list(ZoneLocation::Library(player)).len();
        self.zones
            .list(ZoneLocation::Graveyard(player))
            .iter()
            .copied()
            .filter(|&card| {
                self.object(card)
                    .is_some_and(|o| o.owner == player && o.is_card())
                    && self
                        .dredge_count(card)
                        .is_some_and(|n| usize::from(n) <= library)
            })
            .collect()
    }

    /// The replacements that apply to `player`'s front draw whatever they
    /// choose, in the order they were made: Chains not yet applied to it
    /// (none to the first card of their draw step), then the next-draw
    /// effects of Aladdin's Lamp and Ring of Ma'rûf.
    fn mandatory_draw_replacements(&self, player: PlayerId) -> Vec<Mandatory> {
        let mut out = self.reveal_draw_replacements(player);
        let first_in_draw_step = self.next_draw_is_first_in_draw_step(player);
        let library_empty = self.zones.list(ZoneLocation::Library(player)).is_empty();
        if !first_in_draw_step {
            out.extend(
                self.chains_sources()
                    .into_iter()
                    .filter(|source| !self.draw_front.applied.contains(source))
                    .map(Mandatory::Chains),
            );
            out.extend(
                self.hullbreacher_sources(player)
                    .into_iter()
                    .filter(|(source, _, _)| !self.draw_front.applied.contains(source))
                    .map(|(source, controller, token)| Mandatory::Hullbreacher {
                        source,
                        controller,
                        token,
                    }),
            );
        }
        for r in &self.replacement_rules {
            if self.draw_front.applied.contains(&r.source)
                || !self.object(r.source).is_some_and(|o| {
                    o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
                })
            {
                continue;
            }
            if let Some(m) = self.rule_to_mandatory(r, player, first_in_draw_step, library_empty) {
                out.push(m);
            }
        }
        for effect in self.effects.iter().filter(|e| e.controller == player) {
            match effect.modifier {
                Modifier::NextDrawFromTop { count } => out.push(Mandatory::Lamp {
                    effect: effect.id,
                    source: effect.source,
                    count,
                }),
                Modifier::NextDrawWish => out.push(Mandatory::Wish {
                    effect: effect.id,
                    source: effect.source,
                }),
                Modifier::NextDrawReplace(replacement) => out.push(Mandatory::NextDrawReplace {
                    effect: effect.id,
                    source: effect.source,
                    replacement,
                }),
                _ => {}
            }
        }
        out
    }

    #[allow(clippy::too_many_lines)]
    fn rule_to_mandatory(
        &self,
        r: &crate::state::ReplacementEntry,
        player: PlayerId,
        first_in_draw_step: bool,
        library_empty: bool,
    ) -> Option<Mandatory> {
        match r.rule {
            ReplacementRule::OpponentsExtraDrawsYouDraw
                if !first_in_draw_step && self.is_opponent(player, r.controller) =>
            {
                Some(Mandatory::NotionThief {
                    source: r.source,
                    controller: r.controller,
                })
            }
            ReplacementRule::ReplaceDrawWithDraws {
                who,
                skip_first_in_draw_step,
                condition,
                count,
            } if (!skip_first_in_draw_step || !first_in_draw_step)
                && crate::eval::players(who, self, r.controller)
                    .is_some_and(|ps| ps.contains(&player))
                && condition.is_none_or(|c| {
                    crate::eval::condition_holds(self, r.controller, r.source, c)
                }) =>
            {
                Some(Mandatory::ReplaceWithDraws {
                    source: r.source,
                    rule: r.rule,
                    count,
                })
            }
            ReplacementRule::SkipDrawInstead {
                who,
                optional: false,
                empty_library_only,
            } if (!empty_library_only || library_empty)
                && crate::eval::players(who, self, r.controller)
                    .is_some_and(|ps| ps.contains(&player)) =>
            {
                Some(Mandatory::SkipDraw {
                    source: r.source,
                    rule: r.rule,
                })
            }
            ReplacementRule::WinOnEmptyLibraryDraw if r.controller == player && library_empty => {
                Some(Mandatory::WinGame(r.source))
            }
            ReplacementRule::ReplaceDrawLookTop {
                count,
                rest_to_graveyard,
            } if r.controller == player => Some(Mandatory::LookTop {
                source: r.source,
                rule: r.rule,
                count,
                rest_to_graveyard,
            }),
            ReplacementRule::ReplaceDrawExileTop {
                who,
                face_down,
                may_play_this_turn,
            } if crate::eval::players(who, self, r.controller)
                .is_some_and(|ps| ps.contains(&player)) =>
            {
                Some(Mandatory::ExileTop {
                    source: r.source,
                    rule: r.rule,
                    face_down,
                    may_play_this_turn,
                })
            }
            ReplacementRule::ReplaceDrawExileTopN {
                who,
                count,
                face_down,
                may_play_this_turn,
            } if crate::eval::players(who, self, r.controller)
                .is_some_and(|ps| ps.contains(&player)) =>
            {
                Some(Mandatory::ExileTopN {
                    source: r.source,
                    rule: r.rule,
                    count,
                    face_down,
                    may_play_this_turn,
                })
            }
            ReplacementRule::ReplaceDrawRevealAllMatching { count, filter }
                if r.controller == player =>
            {
                Some(Mandatory::RevealAllMatching {
                    source: r.source,
                    rule: r.rule,
                    count,
                    filter,
                })
            }
            ReplacementRule::ReplaceDrawWithDrawsThen {
                who,
                skip_first_in_draw_step,
                first_extra_this_turn,
                condition,
                count,
                lose_life,
            } if (!skip_first_in_draw_step || !first_in_draw_step)
                && (!first_extra_this_turn
                    || (!first_in_draw_step && !self.per_turn.extra_draw_occurred.has(player)))
                && crate::eval::players(who, self, r.controller)
                    .is_some_and(|ps| ps.contains(&player))
                && condition.is_none_or(|c| {
                    crate::eval::condition_holds(self, r.controller, r.source, c)
                }) =>
            {
                Some(Mandatory::ReplaceWithDrawsThen {
                    source: r.source,
                    rule: r.rule,
                    count,
                    lose_life,
                    mark_extra: first_extra_this_turn || !first_in_draw_step,
                })
            }
            ReplacementRule::ReplaceDrawEmptyLibraryWithCounters { kind, count }
                if r.controller == player && library_empty =>
            {
                Some(Mandatory::EmptyLibraryCounters {
                    source: r.source,
                    rule: r.rule,
                    controller: r.controller,
                    kind,
                    count,
                })
            }
            ReplacementRule::ReplaceDrawEmptyLibraryReanimateOrLose { filter }
                if r.controller == player && library_empty =>
            {
                Some(Mandatory::EmptyLibraryReanimateOrLose {
                    source: r.source,
                    rule: r.rule,
                    filter,
                })
            }
            ReplacementRule::DrawInstead {
                optional: false, ..
            } if r.controller == player => Some(Mandatory::Instead {
                source: r.source,
                rule: r.rule,
            }),
            _ => None,
        }
    }

    /// What the player may name when asked which replacement applies next:
    /// the dredge cards still on offer, then each mandatory one's source.
    fn draw_order_options(&self, player: PlayerId) -> Vec<ObjectId> {
        let mut options = if self.draw_front.dredge_declined {
            Vec::new()
        } else {
            self.dredge_options(player)
        };
        for source in self
            .mandatory_draw_replacements(player)
            .into_iter()
            .filter_map(Mandatory::source)
        {
            if !options.contains(&source) {
                options.push(source);
            }
        }
        options
    }

    /// Makes the waiting draws nothing can replace, in order, applies the
    /// replacements nobody has to choose about, and stops at the first
    /// question: `(player, question)`. `None` once the queue is empty.
    #[doc(hidden)]
    pub fn next_draw_offer(&mut self) -> Option<(PlayerId, DrawReplacement)> {
        self.next_draw_offer_deferring(false)
    }

    /// [`Self::next_draw_offer`], first asking about a drawn miracle card
    /// waiting to be revealed (`miracle_draws`, rules revision 1 on) before
    /// the next card is drawn. With `defer_miracle` (a spell or ability
    /// being announced, CR 121.8) a reveal already said yes to waits in the
    /// queue, with its trigger, until the announcement is done; the
    /// question about a new one is still asked as the card is drawn.
    pub(crate) fn next_draw_offer_deferring(
        &mut self,
        defer_miracle: bool,
    ) -> Option<(PlayerId, DrawReplacement)> {
        loop {
            if let Some(question) = self.next_miracle_reveal(defer_miracle) {
                return Some(question);
            }
            let &(front_player, n) = self.draws_to_offer.front()?;
            if n == 0 {
                self.draws_to_offer.pop_front();
                self.draw_front = FrontDraw::default();
                continue;
            }
            let player = self.draw_front.active_drawer.unwrap_or(front_player);
            if self.has_left(player)
                || self
                    .draw_limit(player)
                    .is_some_and(|limit| self.per_turn.draws[usize::from(player.get())] >= limit)
            {
                if self.draw_front.active_drawer.is_some()
                    || !self.draw_front.spawned.is_empty()
                    || !self.draw_front.multi_pending.is_empty()
                {
                    self.take_front_draw();
                } else {
                    self.draws_to_offer.pop_front();
                    self.draw_front = FrontDraw::default();
                }
                continue;
            }
            if let Some(question) = self.front_draw_step(player, n) {
                return Some((player, question));
            }
            if self.game_end.is_some() {
                return None;
            }
        }
    }

    /// The reveal question about the first waiting miracle draw, after
    /// revealing every one said yes to that may be revealed now. A card no
    /// longer the hand incarnation it was drawn as has left the hand (CR
    /// 400.7) and is dropped unasked. Always `None` below rules revision 1,
    /// which never fills the queue.
    fn next_miracle_reveal(&mut self, defer: bool) -> Option<(PlayerId, DrawReplacement)> {
        while let Some(index) = self
            .miracle_draws
            .iter()
            .position(|draw| !draw.accepted || !defer)
        {
            let draw = self.miracle_draws[index];
            let in_hand = self.source_identity(draw.card.object) == Some(draw.card)
                && self.object(draw.card.object).is_some_and(|object| {
                    object.zone == Zone::Hand && object.zone_owner == Some(draw.player)
                });
            if in_hand && !draw.accepted {
                return Some((draw.player, DrawReplacement::MiracleReveal(draw.card)));
            }
            self.miracle_draws.remove(index);
            if in_hand {
                self.reveal_miracle(draw.player, draw.card, draw.cost);
            }
        }
        None
    }

    /// The player's answer to [`DrawReplacement::MiracleReveal`]: yes reveals
    /// the card and puts its trigger on its way to the stack, or, during an
    /// announcement, keeps it to do so once the announcement is done (CR
    /// 121.8). No leaves the card hidden in hand, never asked again.
    fn answer_miracle_reveal(
        &mut self,
        card: baylee_core::ids::DamageSourceRef,
        yes: bool,
        defer: bool,
    ) {
        let Some(index) = self
            .miracle_draws
            .iter()
            .position(|draw| draw.card == card && !draw.accepted)
        else {
            return;
        };
        if yes && defer {
            self.miracle_draws[index].accepted = true;
        } else if let Some(draw) = self.miracle_draws.remove(index)
            && yes
            && self.source_identity(card.object) == Some(card)
        {
            self.reveal_miracle(draw.player, card, draw.cost);
        }
    }

    /// Reveals `card` for miracle (CR 702.94a): it stays revealed until it
    /// leaves the hand or its trigger leaves the stack (CR 702.94b), and the
    /// trigger ("when you reveal this card this way, you may cast it by
    /// paying [cost] rather than its mana cost") waits in
    /// [`Self::reflexive`] for the next time a player would receive
    /// priority, carrying the cost the card had as it was drawn.
    fn reveal_miracle(
        &mut self,
        player: PlayerId,
        card: baylee_core::ids::DamageSourceRef,
        cost: baylee_core::mana::ManaCost,
    ) {
        static EFFECTS: &[baylee_cards_dsl::Effect] = &[baylee_cards_dsl::Effect::MiracleTrigger];
        let Some(object) = self
            .object(card.object)
            .filter(|object| object.version == card.version)
        else {
            return;
        };
        let timestamp = object.timestamp;
        let power = object.characteristics().power.unwrap_or(0);
        self.miracle_reveals.push(super::MiracleReveal {
            card,
            cost,
            original_trigger: None,
            revealed: true,
        });
        self.journal.record(GameEvent::Revealed {
            player,
            cards: vec![card.object],
        });
        self.reflexive.push(crate::trigger::PendingTrigger {
            event_counters: None,
            text: crate::text_changes::TextChangeMap::IDENTITY,
            source: card.object,
            source_version: Some(card.version),
            ability_index: baylee_core::ids::AbilityRef::SYNTHETIC,
            abilities: None,
            controller: player,
            timestamp,
            event_object: Some(card.object),
            related_objects: None,
            found_objects: None,
            grantor: None,
            event_subject: None,
            event_ability: None,
            event_object_identity: Some((card.version, power)),
            counter_source_version: None,
            event_mana: None,
            event_mana_value: None,
            event_tap_snapshot: None,
            event_departure: None,
            event_amount: None,
            event_player: Some(player),
            implicit_target: None,
            synthetic_effects: Some(EFFECTS),
            once_per_turn: false,
            synthetic_target: None,
            chosen_mode: None,
            synthetic_condition: None,
            in_chosen_order: false,
        });
    }

    /// Applicable `ReplacementRule::ReplaceMultiDraw` rules for the front
    /// multi-card draw instruction `(player, n)` (CR 121.2, CR 614.11).
    fn multi_draw_replacements(
        &self,
        player: PlayerId,
        n: u32,
    ) -> Vec<(
        ObjectId,
        PlayerId,
        ReplacementRule,
        baylee_cards_dsl::MultiDrawReplacementKind,
    )> {
        self.replacement_rules
            .iter()
            .filter(|r| {
                !self.draw_front.multi_applied.contains(&r.source)
                    && self.object(r.source).is_some_and(|o| {
                        o.zone == Zone::Battlefield && !o.status.contains(Status::PHASED_OUT)
                    })
            })
            .filter_map(|r| {
                let ReplacementRule::ReplaceMultiDraw {
                    who,
                    min_cards,
                    condition,
                    kind,
                } = r.rule
                else {
                    return None;
                };
                (n >= min_cards
                    && crate::eval::players(who, self, r.controller)
                        .is_some_and(|ps| ps.contains(&player))
                    && condition.is_none_or(|c| {
                        crate::eval::condition_holds(self, r.controller, r.source, c)
                    }))
                .then_some((r.source, r.controller, r.rule, kind))
            })
            .collect()
    }

    fn apply_multi_draw_replacement(
        &mut self,
        player: PlayerId,
        n: u32,
        source: ObjectId,
        rule_controller: PlayerId,
        rule: ReplacementRule,
        kind: baylee_cards_dsl::MultiDrawReplacementKind,
    ) {
        let _ = rule;
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(source, rule);
        self.draws_replaced = self.draws_replaced.wrapping_add(1);
        self.draw_front.replaced = true;
        self.draw_front.multi_applied.push(source);
        match kind {
            baylee_cards_dsl::MultiDrawReplacementKind::AddCards(add) => {
                if let Some(front) = self.draws_to_offer.front_mut() {
                    front.1 = n.saturating_add(u32::from(add));
                }
            }
            baylee_cards_dsl::MultiDrawReplacementKind::EachDrawsOne => {
                let inherited = self.draw_front.multi_applied.clone();
                if rule_controller == player || self.has_left(rule_controller) {
                    if let Some(front) = self.draws_to_offer.front_mut() {
                        front.1 = 1;
                    }
                } else {
                    // CR 121.2c: active player draws first, then each other player in turn order.
                    // Both modified draws inherit `multi_applied` (CR 614.5) so no already-applied
                    // replacement can re-apply to the modified draw.
                    let ctrl_dist = crate::battle::sba::apnap_distance(self, rule_controller);
                    let player_dist = crate::battle::sba::apnap_distance(self, player);
                    let (first_p, second_p) = if ctrl_dist < player_dist {
                        (rule_controller, player)
                    } else {
                        (player, rule_controller)
                    };
                    if let Some(front) = self.draws_to_offer.front_mut() {
                        *front = (first_p, 1);
                    }
                    self.draw_front.multi_pending.push((second_p, inherited));
                }
            }
        }
    }

    /// One step for the front draw: the question to ask about it, or `None`
    /// once something happened to it without one.
    fn front_draw_step(&mut self, player: PlayerId, n: u32) -> Option<DrawReplacement> {
        if !self.draw_front.multi_settled
            && self.draw_front.active_drawer.is_none()
            && self.draw_front.applied.is_empty()
            && self.draw_front.declined.is_empty()
            && !self.draw_front.dredge_declined
        {
            let multi = self.multi_draw_replacements(player, n);
            if !multi.is_empty() {
                let mut distinct_sources: Vec<ObjectId> = Vec::new();
                for &(src, _, _, _) in &multi {
                    if !distinct_sources.contains(&src) {
                        distinct_sources.push(src);
                    }
                }
                let all_additive = multi.iter().all(|(_, _, _, k)| {
                    matches!(k, baylee_cards_dsl::MultiDrawReplacementKind::AddCards(_))
                });
                if distinct_sources.len() > 1 && !all_additive {
                    return Some(DrawReplacement::MultiOrder);
                }
                let (source, ctrl, rule, kind) = multi[0];
                self.apply_multi_draw_replacement(player, n, source, ctrl, rule, kind);
                return None;
            }
            if !self.draw_front.multi_applied.is_empty() {
                self.draw_front.multi_settled = true;
            }
        }
        if let Some(offer) = self.next_draw_denial() {
            return Some(offer);
        }
        if let Some(source) = self.draw_skip_source(player, &self.draw_front.declined) {
            return Some(DrawReplacement::Skip(source));
        }
        let dredging = !self.draw_front.dredge_declined && !self.dredge_options(player).is_empty();
        let mandatory = self.mandatory_draw_replacements(player);
        if dredging {
            return Some(if mandatory.is_empty() {
                DrawReplacement::Dredge
            } else {
                DrawReplacement::Order
            });
        }
        let Some(&first) = mandatory.first() else {
            // What replaces the draw itself has had its say; the commander
            // question replaces only the move into the hand that carries the
            // surviving draw out (CR 903.9b).
            if let Some(commander) = self.commander_at_draw_top(player) {
                return Some(DrawReplacement::Commander(commander));
            }
            self.draw_plainly(player, n);
            return None;
        };
        // Replacements that do the same thing are the same in either order
        // (two Chains of one controller, two Rings, two Lamps of one X);
        // anything else in company is the player's choice (CR 616.1e). Two
        // players' Chains are not the same: the discard is the Chains'
        // controller's effect (Psychic Purge reads whose).
        let controller = |m: &Mandatory| {
            m.source()
                .and_then(|s| self.object(s))
                .map(|o| o.controller)
        };
        let interchangeable = (mandatory.iter().all(|m| matches!(m, Mandatory::Chains(_)))
            && mandatory
                .windows(2)
                .all(|pair| controller(&pair[0]) == controller(&pair[1])))
            || mandatory
                .iter()
                .all(|m| matches!(m, Mandatory::Wish { .. }))
            || mandatory.windows(2).all(|pair| {
                matches!(
                    pair,
                    [Mandatory::Lamp { count: a, .. }, Mandatory::Lamp { count: b, .. }] if a == b
                )
            });
        if !interchangeable && self.draw_order_options(player).len() > 1 {
            return Some(DrawReplacement::Order);
        }
        self.apply_mandatory_draw_replacement(player, first)
    }

    /// The front card is drawn as it is. A whole multiple draw at once
    /// unless a replacement has begun on this card or Chains could treat
    /// the cards of it differently (the first of a draw step is exempt), or
    /// the card may be a miracle to reveal before the next is drawn, or a
    /// later card of it is the drawer's commander.
    fn draw_plainly(&mut self, player: PlayerId, n: u32) {
        if self.draw_front != FrontDraw::default()
            || !self.chains_sources().is_empty()
            || !self.hullbreacher_sources(player).is_empty()
            || self.has_potential_draw_rule(player)
            || self.next_draw_may_reveal_miracle(player)
            || self.commander_in_draw_prefix(player, n as usize)
        {
            self.draw_front_card(player);
        } else {
            self.draws_to_offer.pop_front();
            self.draw_now(player, n as usize);
        }
    }

    /// The front card is drawn, without asking about it again.
    fn draw_front_card(&mut self, player: PlayerId) {
        let replaced = self.draw_front.replaced;
        let before = self.per_turn.instruction_drawn.len();
        self.take_front_draw();
        self.draw_now(player, 1);
        if replaced {
            self.per_turn.instruction_drawn.truncate(before);
        }
    }

    /// The owner's answer to [`DrawReplacement::Commander`]: yes puts the
    /// commander into the command zone in place of that one draw (CR
    /// 903.9b, 614.6), no draws it. A commander no longer on top, or a
    /// drawer who has left, settles nothing; the queue asks again.
    fn answer_commander_draw(
        &mut self,
        commander: baylee_core::ids::DamageSourceRef,
        to_command_zone: bool,
    ) {
        let Some(&(front_player, _)) = self.draws_to_offer.front() else {
            return;
        };
        let player = self.draw_front.active_drawer.unwrap_or(front_player);
        if self.has_left(player) || self.commander_at_draw_top(player) != Some(commander) {
            return;
        }
        if to_command_zone {
            if self
                .move_object(
                    commander.object,
                    ZoneLocation::Command(player),
                    ZonePosition::Top,
                    crate::event::Cause::Effect,
                )
                .is_ok()
            {
                self.draws_replaced = self.draws_replaced.wrapping_add(1);
            }
            self.take_front_draw();
        } else {
            self.draw_front_card(player);
        }
    }

    /// Applies `replacement` to `player`'s front draw: the question it asks,
    /// or `None` once it has done its part.
    fn apply_mandatory_draw_replacement(
        &mut self,
        player: PlayerId,
        replacement: Mandatory,
    ) -> Option<DrawReplacement> {
        self.draws_replaced = self.draws_replaced.wrapping_add(1);
        self.draw_front.replaced = true;
        match replacement {
            Mandatory::RevealMatch(source, filter) => {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(
                    source,
                    ReplacementRule::RevealDrawPutMatchingInGraveyard(filter),
                );
                self.draw_front.applied.push(source);
                if let Some(card) = self.reveal_draw_top(player) {
                    let matches = self
                        .object(card.object)
                        .is_some_and(|o| crate::eval::matches(filter, self, o, player, source));
                    if matches {
                        self.deny_revealed_draw(card);
                        self.take_front_draw();
                    } else {
                        self.reopen_front_draw();
                    }
                } else {
                    self.reopen_front_draw();
                }
                None
            }
            Mandatory::RevealDeny(source, life) => self.apply_draw_denial(player, source, life),
            Mandatory::Chains(source) => {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(
                    source,
                    ReplacementRule::DiscardInsteadOfLaterDraws,
                );
                self.draw_front.applied.push(source);
                let hand = self.zones.list(ZoneLocation::Hand(player)).clone();
                match hand.as_slice() {
                    [] => {
                        // "If the player doesn't discard a card this way,
                        // they mill a card", and no card is drawn at all
                        // (the card's ruling).
                        self.mill_top(player, 1);
                        self.take_front_draw();
                        None
                    }
                    [only] => {
                        self.chains_discard(player, source, *only);
                        None
                    }
                    _ => Some(DrawReplacement::Discard(source)),
                }
            }
            Mandatory::Hullbreacher {
                source,
                controller,
                token,
            } => {
                let _ = source;
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(
                    source,
                    ReplacementRule::OpponentsExtraDrawsCreateToken(token),
                );
                let _ = crate::resolve::tokens::create_tokens(self, controller, token, None, 1);
                self.take_front_draw();
                None
            }
            Mandatory::Lamp { effect, count, .. } => {
                self.effects.remove_where(|entry| entry.id == effect);
                let looked: Vec<ObjectId> = self
                    .zones
                    .list(ZoneLocation::Library(player))
                    .iter()
                    .rev()
                    .take(count as usize)
                    .copied()
                    .collect();
                if looked.len() > 1 {
                    self.draw_front.looked = looked;
                    return Some(DrawReplacement::Bottom);
                }
                // One card or none: nothing goes to the bottom, and the
                // draw it ends with is made (or replaced) next.
                self.reopen_front_draw();
                None
            }
            Mandatory::Wish { effect, .. } => {
                if self.draw_wish_options(player).is_empty() {
                    // Nothing to put into the hand: the draw is replaced
                    // by nothing (CR 614.6), and the effect is spent.
                    self.effects.remove_where(|entry| entry.id == effect);
                    self.take_front_draw();
                    return None;
                }
                Some(DrawReplacement::Wish(effect))
            }
            other => self.apply_extended_draw_replacement(player, other),
        }
    }

    #[allow(clippy::too_many_lines)]
    fn apply_extended_draw_replacement(
        &mut self,
        player: PlayerId,
        replacement: Mandatory,
    ) -> Option<DrawReplacement> {
        match replacement {
            Mandatory::NotionThief { source, controller } => {
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(
                    source,
                    ReplacementRule::OpponentsExtraDrawsYouDraw,
                );
                self.draw_front.applied.push(source);
                self.draw_front.active_drawer = Some(controller);
                self.reopen_front_draw();
                None
            }
            Mandatory::ReplaceWithDraws {
                source,
                rule,
                count,
            } => {
                let _ = rule;
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(source, rule);
                self.draw_front.applied.push(source);
                match count {
                    0 => self.take_front_draw(),
                    1 => self.reopen_front_draw(),
                    n => {
                        let carried = self.draw_front.applied.clone();
                        for _ in 1..n {
                            self.draw_front.spawned.push((player, carried.clone()));
                        }
                        self.reopen_front_draw();
                    }
                }
                None
            }
            Mandatory::SkipDraw { source, rule } => {
                let _ = (source, rule);
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(source, rule);
                self.take_front_draw();
                None
            }
            Mandatory::WinGame(source) => {
                self.apply_draw_win(player, source);
                None
            }
            Mandatory::Instead { source, rule } => self.apply_draw_instead(player, source, rule),
            Mandatory::LookTop {
                source,
                rule,
                count,
                rest_to_graveyard,
            } => self.apply_draw_look_top(player, source, rule, count, rest_to_graveyard),
            Mandatory::ExileTop {
                source,
                rule,
                face_down,
                may_play_this_turn,
            } => {
                self.apply_draw_exile_top_n(player, source, rule, 1, face_down, may_play_this_turn);
                None
            }
            Mandatory::ExileTopN {
                source,
                rule,
                count,
                face_down,
                may_play_this_turn,
            } => {
                self.apply_draw_exile_top_n(
                    player,
                    source,
                    rule,
                    count,
                    face_down,
                    may_play_this_turn,
                );
                None
            }
            Mandatory::RevealAllMatching {
                source,
                rule,
                count,
                filter,
            } => self.apply_draw_reveal_all_matching(player, source, rule, count, filter),
            Mandatory::ReplaceWithDrawsThen {
                source,
                rule,
                count,
                lose_life,
                mark_extra,
            } => {
                let _ = rule;
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(source, rule);
                self.draw_front.applied.push(source);
                if mark_extra {
                    self.per_turn.extra_draw_occurred.mark(player);
                }
                if lose_life > 0 {
                    self.change_life(player, -i32::from(lose_life), Cause::Effect);
                }
                match count {
                    0 => self.take_front_draw(),
                    1 => self.reopen_front_draw(),
                    n => {
                        let carried = self.draw_front.applied.clone();
                        for _ in 1..n {
                            self.draw_front.spawned.push((player, carried.clone()));
                        }
                        self.reopen_front_draw();
                    }
                }
                None
            }
            Mandatory::EmptyLibraryCounters {
                source,
                rule,
                controller,
                kind,
                count,
            } => {
                let _ = rule;
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(source, rule);
                if self
                    .object(source)
                    .is_some_and(|o| o.zone == Zone::Battlefield)
                {
                    crate::replacement::put_counters_by(self, controller, source, kind, count);
                }
                self.take_front_draw();
                None
            }
            Mandatory::EmptyLibraryReanimateOrLose {
                source,
                rule,
                filter,
            } => {
                let _ = rule;
                #[cfg(any(test, feature = "test-support"))]
                crate::ability_log::replaced_by(source, rule);
                let options: Vec<ObjectId> = self
                    .zones
                    .list(ZoneLocation::Graveyard(player))
                    .iter()
                    .copied()
                    .filter(|&id| {
                        self.object(id)
                            .is_some_and(|o| crate::eval::matches(filter, self, o, player, source))
                    })
                    .collect();
                if options.is_empty() {
                    let _ = crate::sba::lose_by_effect(self, player);
                    self.take_front_draw();
                    None
                } else {
                    self.draw_front.looked = options;
                    Some(DrawReplacement::ReanimateFromGraveyard(source))
                }
            }
            Mandatory::NextDrawReplace {
                effect,
                replacement,
                ..
            } => {
                self.effects.remove_where(|entry| entry.id == effect);
                match replacement {
                    baylee_cards_dsl::NextDrawReplacement::GainLife(life) => {
                        self.change_life(player, i32::from(life), Cause::Effect);
                    }
                    baylee_cards_dsl::NextDrawReplacement::CreateToken(token) => {
                        let _ = crate::resolve::tokens::create_tokens(self, player, token, None, 1);
                    }
                }
                self.take_front_draw();
                None
            }
            _ => unreachable!("handled in apply_mandatory_draw_replacement"),
        }
    }

    fn apply_draw_win(&mut self, player: PlayerId, source: ObjectId) {
        let _ = source;
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(source, ReplacementRule::WinOnEmptyLibraryDraw);
        if !self.has_left(player)
            && !crate::sba::player_cant_win(self, player)
            && self.game_end.is_none()
        {
            let winner = match self.side_of(player) {
                crate::state::Side::Team(team) => crate::win::Victor::Team(team),
                crate::state::Side::Solo(seat) => crate::win::Victor::Player(seat),
            };
            self.game_end = Some(crate::win::GameResult {
                winner: Some(winner),
                reason: crate::win::EndReason::EffectWin,
            });
        }
        self.take_front_draw();
    }

    fn apply_draw_look_top(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
        rest_to_graveyard: bool,
    ) -> Option<DrawReplacement> {
        let _ = (source, rule);
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(source, rule);
        let looked: Vec<ObjectId> = self
            .zones
            .list(ZoneLocation::Library(player))
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect();
        match looked.as_slice() {
            [] => {
                self.take_front_draw();
                None
            }
            [only] => {
                let _ = self.move_object(
                    *only,
                    ZoneLocation::Hand(player),
                    ZonePosition::Top,
                    Cause::Effect,
                );
                self.take_front_draw();
                None
            }
            _ => {
                self.draw_front.looked = looked;
                Some(DrawReplacement::LookPick { rest_to_graveyard })
            }
        }
    }

    fn apply_draw_exile_top_n(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
        face_down: bool,
        may_play_this_turn: bool,
    ) {
        let _ = (source, rule);
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(source, rule);
        for _ in 0..count {
            let Some(&top) = self.zones.list(ZoneLocation::Library(player)).last() else {
                break;
            };
            let owner = self.object(top).map_or(player, |o| o.owner);
            if self
                .move_object(
                    top,
                    ZoneLocation::Exile(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                )
                .is_ok()
            {
                if face_down {
                    if self.object(top).is_some_and(|o| o.zone == Zone::Exile) {
                        self.blank_exiled_card(top);
                        self.invalidate_projections();
                    }
                } else if may_play_this_turn
                    && let Some(version) = self.object(top).map(|o| o.version)
                {
                    self.play_permissions.push(crate::state::PlayPermission {
                        player,
                        card: top,
                        version,
                        free: false,
                        mana_any_type: false,
                        cast_only: false,
                        spell_types: None,
                        window: baylee_cards_dsl::PlayWindow::ThisTurn.into(),
                    });
                }
            }
        }
        self.take_front_draw();
    }

    fn apply_draw_reveal_all_matching(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        rule: ReplacementRule,
        count: u8,
        filter: &'static baylee_cards_dsl::Filter,
    ) -> Option<DrawReplacement> {
        let _ = rule;
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(source, rule);
        let revealed: Vec<ObjectId> = self
            .zones
            .list(ZoneLocation::Library(player))
            .iter()
            .rev()
            .take(usize::from(count))
            .copied()
            .collect();
        if revealed.is_empty() {
            self.take_front_draw();
            return None;
        }
        self.journal.record(GameEvent::Revealed {
            player,
            cards: revealed.clone(),
        });
        let mut rest = Vec::new();
        for card in revealed {
            let matches = self
                .object(card)
                .is_some_and(|o| crate::eval::matches(filter, self, o, player, source));
            if matches {
                let _ = self.move_object(
                    card,
                    ZoneLocation::Hand(player),
                    ZonePosition::Top,
                    Cause::Effect,
                );
            } else {
                rest.push(card);
            }
        }
        match rest.as_slice() {
            [] => {
                self.take_front_draw();
                None
            }
            [only] => {
                let _ = self.move_object(
                    *only,
                    ZoneLocation::Library(player),
                    ZonePosition::Bottom,
                    Cause::Effect,
                );
                self.take_front_draw();
                None
            }
            _ => {
                self.draw_front.looked = rest;
                Some(DrawReplacement::LookBottomOrder)
            }
        }
    }

    fn apply_draw_denial(
        &mut self,
        player: PlayerId,
        source: ObjectId,
        life: u8,
    ) -> Option<DrawReplacement> {
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(source, ReplacementRule::RevealDrawOthersMayPayLife(life));
        self.draw_front.applied.push(source);
        if let Some(card) = self.reveal_draw_top(player) {
            let seats = self.players.len();
            let payers = (0..seats)
                .map(|offset| self.apnap_player(offset))
                .filter(|&seat| {
                    seat != player
                        && !self.has_left(seat)
                        && self.can_pay_life(seat, i32::from(life))
                })
                .collect();
            self.draw_front.denial = Some((card, life, payers));
            self.next_draw_denial()
        } else {
            self.reopen_front_draw();
            None
        }
    }

    /// The draw a replacement left behind is a new event to the optional
    /// replacements (CR 616.1f, 616.2): asked again, Chains already applied
    /// excepted.
    fn reopen_front_draw(&mut self) {
        self.draw_front.declined.clear();
        self.draw_front.dredge_declined = false;
        self.draw_front.looked.clear();
    }

    /// Chains of Mephistopheles' discard: an effect's (CR 701.9a), the
    /// Chains' controller's; then the draw it leaves.
    fn chains_discard(&mut self, player: PlayerId, source: ObjectId, card: ObjectId) {
        let by = self.object(source).map(|o| o.controller);
        self.discard_card(card, player, crate::event::Cause::Effect, by);
        self.reopen_front_draw();
    }

    /// Dredge: `card` returns from `player`'s graveyard to their hand and
    /// they mill its count instead of drawing (CR 702.52a).
    fn dredge(&mut self, player: PlayerId, card: ObjectId) {
        let Some(n) = self.dredge_count(card) else {
            return;
        };
        #[cfg(any(test, feature = "test-support"))]
        crate::ability_log::replaced_by(card, ReplacementRule::Dredge(n));
        self.draws_replaced = self.draws_replaced.wrapping_add(1);
        self.mill_top(player, usize::from(n));
        let _ = self.move_object(
            card,
            ZoneLocation::Hand(player),
            ZonePosition::Top,
            crate::event::Cause::Effect,
        );
        self.take_front_draw();
    }

    /// `payer`'s answer to [`DrawReplacement::Deny`]: yes, with the life to
    /// pay, pays it and denies the revealed draw; otherwise `payer` is
    /// struck from the seats still to be asked.
    fn answer_draw_denial(&mut self, payer: PlayerId, life: u8, pay: bool) {
        if pay && self.can_pay_life(payer, i32::from(life)) {
            if let Some((card, _, _)) = self.draw_front.denial.take() {
                self.change_life(payer, -i32::from(life), crate::event::Cause::Cost);
                self.deny_revealed_draw(card);
                self.take_front_draw();
            }
        } else if let Some((_, _, remaining)) = &mut self.draw_front.denial
            && let Some(index) = remaining.iter().position(|seat| *seat == payer)
        {
            remaining.remove(index);
        }
    }

    /// The yes-or-no answer about the front draw, asked of its player on
    /// behalf of an Island Sanctuary. Yes skips that one card's draw and
    /// makes the restriction. No leaves the draw to whatever else may
    /// replace it: each replacement gets one opportunity at an event
    /// (CR 614.5). Then the queue goes on to its next question, if any.
    /// A miracle reveal's yes is kept, not acted on, while `defer_miracle`
    /// says a spell or ability is being announced (CR 121.8).
    pub(crate) fn draw_offer_answered(
        &mut self,
        replacement: DrawReplacement,
        skip: bool,
        defer_miracle: bool,
    ) -> Option<(PlayerId, DrawReplacement)> {
        if let DrawReplacement::MiracleReveal(card) = replacement {
            self.answer_miracle_reveal(card, skip, defer_miracle);
            return self.next_draw_offer_deferring(defer_miracle);
        }
        if let DrawReplacement::Commander(commander) = replacement {
            self.answer_commander_draw(commander, skip);
            return self.next_draw_offer_deferring(defer_miracle);
        }
        if let DrawReplacement::Deny { payer, life } = replacement {
            self.answer_draw_denial(payer, life, skip);
            return self.next_draw_offer_deferring(defer_miracle);
        }
        let DrawReplacement::Skip(source) = replacement else {
            return self.next_draw_offer_deferring(defer_miracle);
        };
        let &(front_player, _) = self.draws_to_offer.front()?;
        let player = self.draw_front.active_drawer.unwrap_or(front_player);
        if self.has_left(player) {
            self.draw_front = FrontDraw::default();
            return self.next_draw_offer_deferring(defer_miracle);
        }
        if skip {
            let skip_rule = self.replacement_rules.iter().find_map(|r| {
                if r.source != source {
                    return None;
                }
                match r.rule {
                    ReplacementRule::MaySkipDrawStepGainLife(_)
                    | ReplacementRule::MaySkipDrawStepDraw
                    | ReplacementRule::ReplaceDrawMaySearchToHand { .. }
                    | ReplacementRule::DrawInstead { optional: true, .. }
                        if r.controller == player =>
                    {
                        Some(r.rule)
                    }
                    ReplacementRule::SkipDrawInstead {
                        who,
                        optional: true,
                        ..
                    } if crate::eval::players(who, self, r.controller)
                        .is_some_and(|ps| ps.contains(&player)) =>
                    {
                        Some(r.rule)
                    }
                    _ => None,
                }
            });
            match skip_rule {
                Some(rule @ ReplacementRule::ReplaceDrawMaySearchToHand { .. }) => {
                    let _ = rule;
                    #[cfg(any(test, feature = "test-support"))]
                    crate::ability_log::replaced_by(source, rule);
                    self.draws_replaced = self.draws_replaced.wrapping_add(1);
                    self.draw_front.replaced = true;
                    let cant_search =
                        crate::resolve::search_forbidden(self, player, player, player);
                    if cant_search {
                        self.take_front_draw();
                    } else {
                        return Some((player, DrawReplacement::SearchLibrary(source)));
                    }
                }
                Some(rule @ ReplacementRule::DrawInstead { .. }) => {
                    self.draws_replaced = self.draws_replaced.wrapping_add(1);
                    if let Some(next) = self.apply_draw_instead(player, source, rule) {
                        return Some((player, next));
                    }
                }
                Some(ReplacementRule::MaySkipDrawStepGainLife(life)) => {
                    #[cfg(any(test, feature = "test-support"))]
                    crate::ability_log::replaced_by(
                        source,
                        ReplacementRule::MaySkipDrawStepGainLife(life),
                    );
                    self.draws_replaced = self.draws_replaced.wrapping_add(1);
                    self.change_life(player, i32::from(life), crate::event::Cause::Effect);
                    self.take_front_draw();
                }
                Some(rule @ ReplacementRule::SkipDrawInstead { .. }) => {
                    let _ = rule;
                    #[cfg(any(test, feature = "test-support"))]
                    crate::ability_log::replaced_by(source, rule);
                    self.draws_replaced = self.draws_replaced.wrapping_add(1);
                    self.take_front_draw();
                }
                _ => {
                    #[cfg(any(test, feature = "test-support"))]
                    crate::ability_log::replaced_by(source, ReplacementRule::MaySkipDrawStepDraw);
                    self.draws_replaced = self.draws_replaced.wrapping_add(1);
                    self.restrict_attacks_after_skipped_draw(player, source);
                    self.take_front_draw();
                }
            }
        } else {
            self.draw_front.declined.push(source);
        }
        self.next_draw_offer_deferring(defer_miracle)
    }

    /// The cards named in answer to a question about the front draw, then
    /// the next question, if any. `defer_miracle` as for
    /// [`Self::draw_offer_answered`].
    #[allow(clippy::too_many_lines)]
    pub(crate) fn draw_choice_answered(
        &mut self,
        replacement: DrawReplacement,
        chosen: &[ObjectId],
        defer_miracle: bool,
    ) -> Option<(PlayerId, DrawReplacement)> {
        let &(front_player, _) = self.draws_to_offer.front()?;
        let player = self.draw_front.active_drawer.unwrap_or(front_player);
        if self.has_left(player) {
            self.draw_front = FrontDraw::default();
            return self.next_draw_offer_deferring(defer_miracle);
        }
        match replacement {
            DrawReplacement::Skip(_)
            | DrawReplacement::Deny { .. }
            | DrawReplacement::MiracleReveal(_)
            | DrawReplacement::LandOrNonland { .. }
            | DrawReplacement::Commander(_) => {}
            DrawReplacement::ReturnFromGraveyard(_) => {
                self.return_instead_of_draw(player, chosen.first().copied());
            }
            DrawReplacement::Wish(effect) => {
                self.draw_wish_answered(player, effect, chosen.first().copied());
            }
            DrawReplacement::Dredge => match chosen.first() {
                Some(&card) if self.dredge_options(player).contains(&card) => {
                    self.dredge(player, card);
                }
                _ => self.draw_front.dredge_declined = true,
            },
            DrawReplacement::Order => {
                let named = chosen.first().copied();
                if let Some(card) = named.filter(|card| {
                    !self.draw_front.dredge_declined && self.dredge_options(player).contains(card)
                }) {
                    self.dredge(player, card);
                } else {
                    let mandatory = self.mandatory_draw_replacements(player);
                    let pick = mandatory
                        .iter()
                        .copied()
                        .find(|m| named.is_some() && m.source() == named)
                        .or_else(|| mandatory.first().copied());
                    if let Some(pick) = pick
                        && let Some(next) = self.apply_mandatory_draw_replacement(player, pick)
                    {
                        return Some((player, next));
                    }
                }
            }
            DrawReplacement::Discard(source) => {
                let hand = self.zones.list(ZoneLocation::Hand(player));
                let card = chosen
                    .first()
                    .copied()
                    .filter(|card| hand.contains(card))
                    .or_else(|| hand.first().copied());
                if let Some(card) = card {
                    self.chains_discard(player, source, card);
                }
            }
            DrawReplacement::Bottom => {
                let looked = std::mem::take(&mut self.draw_front.looked);
                let mut bottom: Vec<ObjectId> = chosen
                    .iter()
                    .copied()
                    .filter(|card| looked.contains(card))
                    .collect();
                bottom.dedup();
                if bottom.len() + 1 != looked.len() {
                    // Never reached through `apply`, which holds the
                    // answer to the question; the top card stays.
                    bottom = looked.iter().skip(1).copied().collect();
                }
                self.put_on_bottom_in_random_order(player, bottom);
                self.reopen_front_draw();
            }
            DrawReplacement::LookPick { rest_to_graveyard } => {
                if let Some(next) = self.finish_look_pick(player, chosen, rest_to_graveyard) {
                    return Some((player, next));
                }
            }
            DrawReplacement::LookBottomOrder => {
                if let Some(next) = self.finish_look_bottom_order(player, chosen) {
                    return Some((player, next));
                }
            }
            DrawReplacement::SearchLibrary(_) => {
                if let Some(&card) = chosen.first()
                    && self.zones.contains(card, ZoneLocation::Library(player))
                {
                    let _ = self.move_object(
                        card,
                        ZoneLocation::Hand(player),
                        ZonePosition::Top,
                        Cause::Effect,
                    );
                }
                self.journal.record(GameEvent::LibrarySearched { player });
                self.shuffle_library(player);
                self.take_front_draw();
            }
            DrawReplacement::ReanimateFromGraveyard(_) => {
                let looked = std::mem::take(&mut self.draw_front.looked);
                let pick = chosen
                    .first()
                    .copied()
                    .filter(|c| looked.contains(c))
                    .or_else(|| looked.first().copied());
                let mut reanimated = false;
                if let Some(card) = pick
                    && self.zones.contains(card, ZoneLocation::Graveyard(player))
                {
                    if let Some(obj) = self.object_mut(card) {
                        obj.set_controller(player);
                    }
                    self.entries
                        .begin_event(self.journal.last_seq(), Some(player));
                    let _ = self.move_object(
                        card,
                        ZoneLocation::Battlefield,
                        ZonePosition::Top,
                        Cause::Effect,
                    );
                    reanimated = self
                        .object(card)
                        .is_some_and(|o| o.zone == Zone::Battlefield)
                        || self.entries.contains(card);
                }
                if !reanimated {
                    let _ = crate::sba::lose_by_effect(self, player);
                }
                self.take_front_draw();
            }
            DrawReplacement::MultiOrder => {
                let n = self.draws_to_offer.front().map_or(0, |&(_, n)| n);
                let multi = self.multi_draw_replacements(player, n);
                let named = chosen.first().copied();
                if let Some((source, ctrl, rule, kind)) = multi
                    .iter()
                    .copied()
                    .find(|(src, _, _, _)| named == Some(*src))
                    .or_else(|| multi.first().copied())
                {
                    self.apply_multi_draw_replacement(player, n, source, ctrl, rule, kind);
                }
            }
        }
        self.next_draw_offer_deferring(defer_miracle)
    }

    /// One card of the front entry is done with, and so is what the
    /// replacements did to it.
    pub(super) fn take_front_draw(&mut self) {
        if let Some((next_drawer, next_applied)) = self.draw_front.spawned.pop() {
            let spawned = std::mem::take(&mut self.draw_front.spawned);
            let multi_applied = std::mem::take(&mut self.draw_front.multi_applied);
            let multi_settled = self.draw_front.multi_settled;
            let multi_pending = std::mem::take(&mut self.draw_front.multi_pending);
            self.draw_front = FrontDraw {
                applied: next_applied,
                replaced: true,
                active_drawer: Some(next_drawer),
                spawned,
                multi_applied,
                multi_settled,
                multi_pending,
                ..FrontDraw::default()
            };
            return;
        }
        let multi_applied = std::mem::take(&mut self.draw_front.multi_applied);
        let multi_pending = std::mem::take(&mut self.draw_front.multi_pending);
        let mut remaining_cards = 0_u32;
        if let Some(front) = self.draws_to_offer.front_mut() {
            front.1 = front.1.saturating_sub(1);
            remaining_cards = front.1;
            if remaining_cards == 0 {
                self.draws_to_offer.pop_front();
            }
        }
        if remaining_cards > 0 {
            // Remaining cards of an already-settled multi-card draw instruction (CR 121.2).
            self.draw_front = FrontDraw {
                multi_applied,
                multi_settled: true,
                multi_pending,
                ..FrontDraw::default()
            };
        } else {
            let mut pending = multi_pending;
            if let Some((next_player, next_multi_applied)) = pending.pop() {
                self.draws_to_offer.push_front((next_player, 1));
                self.draw_front = FrontDraw {
                    replaced: true,
                    multi_applied: next_multi_applied,
                    multi_pending: pending,
                    ..FrontDraw::default()
                };
            } else {
                self.draw_front = FrontDraw::default();
            }
        }
    }

    fn finish_look_pick(
        &mut self,
        player: PlayerId,
        chosen: &[ObjectId],
        rest_to_graveyard: bool,
    ) -> Option<DrawReplacement> {
        let looked = std::mem::take(&mut self.draw_front.looked);
        let picked = chosen
            .first()
            .copied()
            .filter(|card| looked.contains(card))
            .or_else(|| looked.first().copied());
        if let Some(pick) = picked {
            let _ = self.move_object(
                pick,
                ZoneLocation::Hand(player),
                ZonePosition::Top,
                Cause::Effect,
            );
        }
        let rest: Vec<ObjectId> = looked
            .into_iter()
            .filter(|card| Some(*card) != picked)
            .collect();
        if rest_to_graveyard {
            for card in rest {
                let owner = self.object(card).map_or(player, |o| o.owner);
                let _ = self.move_object(
                    card,
                    ZoneLocation::Graveyard(owner),
                    ZonePosition::Top,
                    Cause::Effect,
                );
            }
            self.take_front_draw();
            None
        } else if rest.len() <= 1 {
            for card in rest {
                let _ = self.move_object(
                    card,
                    ZoneLocation::Library(player),
                    ZonePosition::Bottom,
                    Cause::Effect,
                );
            }
            self.take_front_draw();
            None
        } else {
            self.draw_front.looked = rest;
            Some(DrawReplacement::LookBottomOrder)
        }
    }

    fn finish_look_bottom_order(
        &mut self,
        player: PlayerId,
        chosen: &[ObjectId],
    ) -> Option<DrawReplacement> {
        let mut looked = std::mem::take(&mut self.draw_front.looked);
        let pick = chosen
            .first()
            .copied()
            .filter(|card| looked.contains(card))
            .or_else(|| looked.first().copied());
        if let Some(card) = pick {
            looked.retain(|c| *c != card);
            let _ = self.move_object(
                card,
                ZoneLocation::Library(player),
                ZonePosition::Bottom,
                Cause::Effect,
            );
        }
        if looked.len() <= 1 {
            for card in looked {
                let _ = self.move_object(
                    card,
                    ZoneLocation::Library(player),
                    ZonePosition::Bottom,
                    Cause::Effect,
                );
            }
            self.take_front_draw();
            None
        } else {
            self.draw_front.looked = looked;
            Some(DrawReplacement::LookBottomOrder)
        }
    }

    /// The question about one draw.
    #[allow(clippy::too_many_lines)]
    pub(crate) fn draw_offer_question(
        &self,
        player: PlayerId,
        replacement: DrawReplacement,
    ) -> Pending {
        let choose =
            |options: Vec<ObjectId>, min: u8, max: u8, prompt: ChoicePrompt| Pending::ChooseCards {
                player,
                options,
                min,
                max,
                prompt,
                total: None,
            };
        match replacement {
            // Asked of the drawing player alone: what they drew is theirs
            // to show or keep hidden (CR 702.94a).
            DrawReplacement::MiracleReveal(card) => Pending::YesNo {
                player,
                prompt: YesNoPrompt::RevealForMiracle { card: card.object },
                source: None,
            },
            // The question every other commander move asks (CR 903.9b), of
            // the owner alone: the card is still in their library.
            DrawReplacement::Commander(commander) => {
                self.commander_replace_question(player, commander.object, false)
            }
            DrawReplacement::Deny { payer, life } => Pending::YesNo {
                player: payer,
                prompt: YesNoPrompt::PayLife {
                    amount: u32::from(life),
                    permanent: None,
                },
                source: None,
            },
            DrawReplacement::Skip(source) => self.draw_skip_question(player, source),
            DrawReplacement::Wish(_) => self.draw_wish_question(player),
            DrawReplacement::Dredge => {
                choose(self.dredge_options(player), 0, 1, ChoicePrompt::Dredge)
            }
            DrawReplacement::Order => choose(
                self.draw_order_options(player),
                1,
                1,
                ChoicePrompt::DrawReplacement,
            ),
            DrawReplacement::Discard(_) => choose(
                self.zones.list(ZoneLocation::Hand(player)).clone(),
                1,
                1,
                ChoicePrompt::Discard,
            ),
            DrawReplacement::Bottom => {
                let looked = self.draw_front.looked.clone();
                let n = u8::try_from(looked.len().saturating_sub(1)).unwrap_or(u8::MAX);
                choose(looked, n, n, ChoicePrompt::PutOnBottom)
            }
            DrawReplacement::LookPick { .. } | DrawReplacement::ReturnFromGraveyard(_) => choose(
                self.draw_front.looked.clone(),
                1,
                1,
                ChoicePrompt::PutIntoHand,
            ),
            DrawReplacement::LookBottomOrder => choose(
                self.draw_front.looked.clone(),
                1,
                1,
                ChoicePrompt::PutOnBottom,
            ),
            DrawReplacement::SearchLibrary(_) => {
                let library = self.zones.list(ZoneLocation::Library(player));
                let limit = self
                    .effects
                    .iter()
                    .filter_map(|fx| match fx.modifier {
                        Modifier::OpponentsSearchTop(k)
                            if self.is_opponent(fx.controller, player) =>
                        {
                            Some(usize::from(k))
                        }
                        _ => None,
                    })
                    .min();
                let options: Vec<ObjectId> = match limit {
                    Some(k) => library.iter().rev().take(k).copied().collect(),
                    None => library.clone(),
                };
                let required = u8::from(!options.is_empty());
                choose(options, required, required, ChoicePrompt::SearchLibrary)
            }
            DrawReplacement::ReanimateFromGraveyard(_) => choose(
                self.draw_front.looked.clone(),
                1,
                1,
                ChoicePrompt::PutOntoBattlefield,
            ),
            DrawReplacement::LandOrNonland { source, .. } => {
                Self::land_or_nonland_question(player, source)
            }
            DrawReplacement::MultiOrder => {
                let n = self.draws_to_offer.front().map_or(0, |&(_, n)| n);
                let mut options = Vec::new();
                for (src, _, _, _) in self.multi_draw_replacements(player, n) {
                    if !options.contains(&src) {
                        options.push(src);
                    }
                }
                choose(options, 1, 1, ChoicePrompt::DrawReplacement)
            }
        }
    }

    /// The Sanctuary's own optional replacement, keyed by its printed
    /// ability so a standing answer and a client label find it.
    fn draw_skip_question(&self, player: PlayerId, source: ObjectId) -> Pending {
        let ability = self.printed_ability_list(source).and_then(|list| {
            let index = list.abilities.iter().position(|a| {
                matches!(
                    a,
                    AbilityDef::Replacement(
                        ReplacementRule::MaySkipDrawStepDraw
                            | ReplacementRule::MaySkipDrawStepGainLife(_)
                            | ReplacementRule::SkipDrawInstead { optional: true, .. }
                            | ReplacementRule::ReplaceDrawMaySearchToHand { .. }
                            | ReplacementRule::DrawInstead { optional: true, .. }
                    )
                )
            })?;
            list.entry(index)?.provenance.ability_ref()
        });
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::MayDo,
            source: ability,
        }
    }

    /// "If you do, until your next turn, you can't be attacked except by
    /// creatures with flying and/or islandwalk." Created by the skip and not
    /// by the permanent, so it holds once the source has left (the card's
    /// ruling); `Duration::UntilYourNextTurn` ends it as `player`'s next
    /// turn begins. A second skip before then changes nothing a first one
    /// did not, so it makes no second effect.
    pub(crate) fn restrict_attacks_after_skipped_draw(
        &mut self,
        player: PlayerId,
        source: ObjectId,
    ) {
        static FLYING_OR_ISLANDWALK: baylee_cards_dsl::Filter = baylee_cards_dsl::Filter::Or(&[
            baylee_cards_dsl::Filter::HasKeyword(baylee_cards_dsl::KeywordSet::FLYING),
            baylee_cards_dsl::Filter::HasKeyword(baylee_cards_dsl::KeywordSet::ISLANDWALK),
        ]);
        let modifier = baylee_cards_dsl::Modifier::CantBeAttackedExceptBy {
            who: baylee_cards_dsl::PlayerRel::You,
            by: &FLYING_OR_ISLANDWALK,
        };
        let duration = baylee_cards_dsl::Duration::UntilYourNextTurn;
        if self
            .effects
            .iter()
            .any(|fx| fx.controller == player && fx.modifier == modifier && fx.duration == duration)
        {
            return;
        }
        let timestamp = self.next_timestamp();
        self.effects.register(crate::effects::ContinuousEffect {
            // `register` assigns the real one.
            id: baylee_core::ids::EffectId::new(0),
            source: Some(source),
            controller: player,
            origin: crate::effects::EffectOrigin::Resolution,
            layer: modifier.layer(),
            timestamp,
            duration,
            filter: crate::effects::EffectFilter::Dsl(&baylee_cards_dsl::Filter::Any),
            modifier,
        });
    }
}
