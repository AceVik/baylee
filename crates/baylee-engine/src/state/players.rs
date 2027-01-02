//! Players: hand size, sides, what a life total may do, damage to a player, leaving the game, day and night, the monarch, draw limits.

use super::{GameState, Side};
use crate::event::{Cause, GameEvent};
use crate::turn::DayNight;
use baylee_core::ids::{ObjectId, PlayerId};

impl GameState {
    /// Which active player a step ability refers to. Reading a singular
    /// player must never change the turn or simultaneous-choice order.
    pub(crate) fn active_subject(&self) -> PlayerId {
        self.per_turn
            .other_head
            .step_subject
            .unwrap_or(self.turn.active)
    }

    /// Simultaneous choices follow turn order (CR 101.4). Two-Headed Giant
    /// uses both active seats first, then both opponents, in seat order
    /// within each team (CR 805.6). Departed seats keep their positions.
    pub(crate) fn apnap_player(&self, distance: usize) -> PlayerId {
        self.turn_order_player(self.turn.active, distance)
    }

    /// The same sequence for instructions that start with a particular
    /// player, for example "starting with you, each player votes".
    pub(crate) fn turn_order_player(&self, first: PlayerId, distance: usize) -> PlayerId {
        if let Some(boss) = self.archenemy() {
            return std::iter::once(first)
                .chain(
                    self.players
                        .iter()
                        .map(|p| p.id)
                        .filter(|&p| p != first && p != boss),
                )
                .chain((first != boss).then_some(boss))
                .nth(distance % self.players.len())
                .expect("one place per chair");
        }
        if let Some(partner) = self.other_head(first) {
            return match distance {
                0 => first,
                1 => partner,
                _ => {
                    self.players
                        .iter()
                        .filter(|p| p.id != first && p.id != partner)
                        .nth(distance - 2)
                        .expect("distance within table")
                        .id
                }
            };
        }
        self.players[(usize::from(first.get()) + distance) % self.players.len()].id
    }

    /// Inverse of [`Self::apnap_player`] for stable sorts.
    pub(crate) fn apnap_distance(&self, player: PlayerId) -> usize {
        let active = self.turn.active;
        if self.archenemy().is_some() {
            return (0..self.players.len())
                .find(|&n| self.apnap_player(n) == player)
                .unwrap_or(self.players.len());
        }
        if let Some(partner) = self.other_head(active) {
            if player == active {
                return 0;
            }
            if player == partner {
                return 1;
            }
            // Moving the two active players to the front shifts a player
            // back one place per active seat originally behind them.
            return usize::from(player.get())
                + usize::from(active > player)
                + usize::from(partner > player);
        }
        let seats = self.players.len();
        (usize::from(player.get()) + seats - usize::from(active.get()) % seats) % seats
    }

    /// Both heads' triggers share one ordering decision (CR 805.7).
    pub(crate) fn trigger_order_group(&self, controller: PlayerId) -> usize {
        if self.shared_turns() {
            usize::from(!self.is_active_player(controller))
        } else {
            self.apnap_distance(controller)
        }
    }

    /// The maximum hand size of `player`: the normal seven, changed by every
    /// effect about it in timestamp order (CR 402.2, 613.11). `None` is no
    /// maximum, which a number added later does not end and a later setting
    /// does.
    #[must_use]
    pub fn maximum_hand_size(&self, player: PlayerId) -> Option<usize> {
        use baylee_cards_dsl::{HandSizeChange, Modifier};
        let normal = 7i32 + i32::from(self.players[player.get() as usize].hand_modifier);
        let mut limit = Some(normal);
        if self.effects.may_reveal_or_change_hand_size() {
            let mut changes: smallvec::SmallVec<[_; 4]> = self
                .effects
                .iter()
                .filter_map(|fx| {
                    let change = match fx.modifier {
                        Modifier::NoMaxHandSize if fx.controller == player => {
                            HandSizeChange::Unlimited
                        }
                        Modifier::ChosenPlayerMaxHandSize(size)
                            if fx
                                .source
                                .and_then(|id| self.object(id))
                                .and_then(crate::object::GameObject::chosen_opponent_for_rules)
                                == Some(player) =>
                        {
                            HandSizeChange::Set(baylee_cards_dsl::PtCount::Fixed(u16::from(size)))
                        }
                        Modifier::MaxHandSize { who, change }
                            if crate::casting::player_locks::affects_player(
                                self, fx, who, player,
                            ) =>
                        {
                            change
                        }
                        _ => return None,
                    };
                    Some((fx.timestamp, fx.id, fx, change))
                })
                .collect();
            changes.sort_by_key(|(timestamp, id, ..)| (*timestamp, *id));
            for (_, _, fx, change) in changes {
                limit = match change {
                    HandSizeChange::Unlimited => None,
                    HandSizeChange::Set(count) => Some(self.hand_size_count(fx, count)),
                    HandSizeChange::Plus(n) => limit.map(|now| now + i32::from(n)),
                    HandSizeChange::Minus(n) => limit.map(|now| now - i32::from(n)),
                };
            }
        }
        limit.map(|limit| usize::try_from(limit).unwrap_or(0))
    }

    /// The number a hand size is set to, counted for the effect's source and
    /// controller.
    fn hand_size_count(
        &self,
        fx: &crate::effects::ContinuousEffect,
        count: baylee_cards_dsl::PtCount,
    ) -> i32 {
        if let baylee_cards_dsl::PtCount::Fixed(n) = count {
            return i32::from(n);
        }
        fx.source
            .and_then(|source| self.object(source))
            .map_or(0, |source| {
                i32::from(crate::layers::counts::live_pt_count(
                    self,
                    source,
                    fx.controller,
                    count,
                ))
                .max(0)
            })
    }

    /// Whether the currently applicable setting removes this player's limit.
    #[must_use]
    pub fn no_max_hand_size(&self, player: PlayerId) -> bool {
        self.maximum_hand_size(player).is_none()
    }

    /// The side a seat plays for (CR 102.3).
    #[must_use]
    pub fn side_of(&self, player: PlayerId) -> Side {
        if let Some(team) = self.revealed_team(player) {
            return Side::Team(team);
        }
        if let Some(table) = self.traitor_table() {
            return Side::Team(if table.barons_side(player) { 1 } else { 2 });
        }
        self.players
            .get(player.get() as usize)
            .and_then(|p| p.team)
            .map_or(Side::Solo(player), Side::Team)
    }

    /// Whether `other` is an opponent of `player`. In Star a neighbor
    /// belongs to another side but is neutral.
    ///
    /// Every rule that says "opponent" goes through here. The ones that say
    /// "each other player" (a draw offer, a symmetrical effect) deliberately
    /// do not: a teammate is not an opponent, but they are another player.
    #[must_use]
    pub fn is_opponent(&self, other: PlayerId, player: PlayerId) -> bool {
        if let Some(variant) = &self.variant {
            return variant.is_opponent(other, player);
        }
        other != player && self.side_of(other) != self.side_of(player)
    }

    /// Whether `player` may pay `amount` life (CR 119.4).
    ///
    /// The rule is "greater than or **equal** to the amount of the payment",
    /// so a player on exactly two life may pay two and lose the game to
    /// CR 704.5a a moment later. That is their call and not the engine's:
    /// this was written three times as `life <= amount → no`, which quietly
    /// took the last point of life off the table — a shockland entered
    /// tapped without asking, and a fetchland was never offered. The margin
    /// that keeps the house AI from killing itself is the AI's own
    /// (`activate::life_ok`, `life > amount + 5`), which is where a policy
    /// belongs; a rule that refuses a legal action is not a policy.
    ///
    /// Zero is always payable whatever the life total, including a negative
    /// one, which is CR 119.4b said exactly.
    ///
    /// In Two-Headed Giant each seat reads the same total, updated with
    /// each payment (CR 119.4a).
    ///
    /// A player who can't lose life can't pay any (CR 119.8), which
    /// [`Self::life_payable`] answers for this and for the pay-X-life cap.
    #[must_use]
    pub fn can_pay_life(&self, player: PlayerId, amount: i32) -> bool {
        amount <= 0 || self.life_payable(player) >= amount
    }

    /// How much life `player` has to pay with: their total, or none while
    /// they can't lose life (CR 119.8: "a cost that involves having that
    /// player pay life can't be paid").
    ///
    /// [`Self::can_pay_life`] and Toxic Deluge's cap on X both read this, so
    /// the two can't disagree about what a player may pay.
    #[must_use]
    pub fn life_payable(&self, player: PlayerId) -> i32 {
        if self.cant_lose_life(player) || self.life_total_cant_change(player) {
            return 0;
        }
        self.players
            .get(player.get() as usize)
            .map_or(0, |p| p.life)
    }

    /// A prohibition on gaining or losing life, or winning or losing the
    /// game, reaches both heads in Two-Headed Giant (CR 810.8a, 810.9g–h).
    /// Replacements of individual events still check the actual recipient.
    pub(crate) fn affected_head(&self, player: PlayerId, players: &[PlayerId]) -> bool {
        players.contains(&player)
            || self
                .other_head(player)
                .is_some_and(|other| players.contains(&other))
    }

    /// Whether a continuous rule forbids any change to this player's life total.
    #[must_use]
    pub fn life_total_cant_change(&self, player: PlayerId) -> bool {
        self.life_total_cant_change_by(player, |_| true)
    }

    /// [`Self::life_total_cant_change`] as only the effects `counts` accepts
    /// say it.
    fn life_total_cant_change_by(
        &self,
        player: PlayerId,
        counts: impl Fn(&crate::effects::ContinuousEffect) -> bool,
    ) -> bool {
        self.effects.may_change_player_or_sba_rules()
            && self.effects.iter().any(|effect| {
                let baylee_cards_dsl::Modifier::LifeTotalCantChange { who } = effect.modifier
                else {
                    return false;
                };
                if !counts(effect) {
                    return false;
                }
                crate::eval::players_for_source(who, self, effect.controller, effect.source)
                    .is_some_and(|players| {
                        self.affected_head(player, &players)
                            || self
                                .shared_baron(player)
                                .is_some_and(|baron| players.contains(&baron))
                    })
            })
    }

    /// Whether an effect says `player` can't lose life (Everybody Lives!).
    ///
    /// Each effect's `who` is read from that effect's own controller, the
    /// way [`Self::draw_limit`] reads its own. A relation only a resolution
    /// can answer (`Chosen`, `ControllerOfTarget`) names nobody here, and
    /// `lints::a_continuous_player_relation_is_one_the_state_can_answer` keeps
    /// the pool from printing one.
    #[must_use]
    pub fn cant_lose_life(&self, player: PlayerId) -> bool {
        self.effects.may_change_player_or_sba_rules()
            && self.effects.iter().any(|fx| {
                let baylee_cards_dsl::Modifier::CantLoseLife { who } = fx.modifier else {
                    return false;
                };
                crate::eval::players_for_source(who, self, fx.controller, fx.source)
                    .is_some_and(|p| self.affected_head(player, &p))
            })
    }

    /// Whether an effect says `player` can't gain life
    /// (`Modifier::PlayersCantGainLife`, CR 119.7, CR 614.17c).
    #[must_use]
    pub fn cant_gain_life(&self, player: PlayerId) -> bool {
        self.cant_gain_life_by(player, |_| true)
    }

    /// Whether `player`'s life total can't rise even once everything they own
    /// has gone back into their library, taking its rules with it.
    pub(crate) fn rise_is_locked_once_theirs_is_gone(&self, player: PlayerId) -> bool {
        let stays = |fx: &crate::effects::ContinuousEffect| {
            crate::effects::outlasts_starting_over(self, fx, player)
        };
        self.life_total_cant_change_by(player, stays) || self.cant_gain_life_by(player, stays)
    }

    /// [`Self::cant_gain_life`] as only the effects `counts` accepts say it.
    fn cant_gain_life_by(
        &self,
        player: PlayerId,
        counts: impl Fn(&crate::effects::ContinuousEffect) -> bool,
    ) -> bool {
        self.effects.may_change_player_or_sba_rules()
            && self.effects.iter().any(|fx| {
                let baylee_cards_dsl::Modifier::PlayersCantGainLife(who) = fx.modifier else {
                    return false;
                };
                if !counts(fx) || !crate::effects::source_is_present(self, fx) {
                    return false;
                }
                if let Some(seats) = fx.filter.seats() {
                    return !self.has_left(player)
                        && self.heads(player).any(|head| seats.contains(head));
                }
                crate::eval::players_for_source(who, self, fx.controller, fx.source)
                    .is_some_and(|p| self.affected_head(player, &p))
            })
    }

    /// Whether permanent `id` may be sacrificed (`Modifier::CantBeSacrificed`,
    /// CR 701.21). `cause_controller` is `Some(controller)` when a spell,
    /// ability, or delayed trigger causes the sacrifice, or `None` for costs,
    /// state-based actions, and turn-based actions.
    #[must_use]
    pub fn can_be_sacrificed(&self, id: ObjectId, cause_controller: Option<PlayerId>) -> bool {
        if !self.effects.may_change_player_or_sba_rules() {
            return true;
        }
        let Some(obj) = self.object(id) else {
            return false;
        };
        !self.effects.iter().any(|fx| {
            let baylee_cards_dsl::Modifier::CantBeSacrificed { opponents_only } = fx.modifier
            else {
                return false;
            };
            if !crate::effects::applies_to(self, fx, obj) {
                return false;
            }
            match (opponents_only, cause_controller) {
                (false, _) => true,
                (true, Some(actor)) => self.is_opponent(actor, obj.controller),
                (true, None) => false,
            }
        })
    }

    /// All ability locks, including intrinsic mana abilities (CR 605.1).
    pub(crate) fn activations_locked(&self, actor: PlayerId, id: ObjectId) -> bool {
        self.effects.may_change_or_forbid_abilities()
            && self.activations_locked_by(actor, id, self.effects.iter())
    }

    /// The offer path preselects the relevant effects once per board.
    pub(crate) fn activations_locked_by<'a>(
        &self,
        actor: PlayerId,
        id: ObjectId,
        mut effects: impl Iterator<Item = &'a crate::effects::ContinuousEffect>,
    ) -> bool {
        self.object(id).is_some_and(|obj| {
            effects.any(|fx| match fx.modifier {
                baylee_cards_dsl::Modifier::CantActivateArtifacts => {
                    obj.characteristics()
                        .types
                        .contains(baylee_core::types::TypeSet::ARTIFACT)
                        && self.is_opponent(obj.controller, fx.controller)
                }
                baylee_cards_dsl::Modifier::CantActivate => {
                    crate::effects::applies_to(self, fx, obj)
                }
                // CR 602.2. The activating player need not control the permanent.
                baylee_cards_dsl::Modifier::OpponentsCantActivate => {
                    self.is_opponent(actor, fx.controller)
                        && crate::effects::applies_to(self, fx, obj)
                }
                _ => false,
            })
        })
    }

    /// Whether a stack spell or ability `id` can currently be countered
    /// (CR 701.6a), checking both object-local uncounterability
    /// ([`GameObject::can_be_countered`]) and standing or temporary
    /// [`baylee_cards_dsl::Modifier::SpellsCantBeCountered`] effects
    /// (*Veil of Summer*, *Determined*, *Prowling Serpopard*, *Destiny Spinner*).
    ///
    /// `SpellsCantBeCountered` protects only spells (`ObjectKind::Spell`),
    /// never activated or triggered abilities (`ObjectKind::AbilityOnStack`).
    #[must_use]
    pub fn spell_can_be_countered(&self, id: ObjectId) -> bool {
        let Some(obj) = self.object(id) else {
            return true;
        };
        if !obj.can_be_countered() {
            return false;
        }
        if obj.kind != crate::object::ObjectKind::Spell
            || !self.effects.may_make_spells_uncounterable()
        {
            return true;
        }
        !self.effects.iter().any(|fx| {
            let baylee_cards_dsl::Modifier::SpellsCantBeCountered { who, filter } = fx.modifier
            else {
                return false;
            };
            crate::casting::player_locks::affects_player(self, fx, who, obj.controller)
                && crate::eval::matches_with_context(
                    filter,
                    self,
                    obj,
                    fx.controller,
                    crate::text_changes::RuleContext {
                        source: fx.source.unwrap_or(obj.id),
                        text: self.effect_text(fx),
                        resolved_name: None,
                        resolved_subtype: fx.filter.chosen_subtype(),
                        reference: None,
                        event_mana_value: None,
                        event_amount: None,
                    },
                )
        })
    }

    /// Whether an effect says `player` doesn't lose the game for having 0 or
    /// less life (`Modifier::NoLossForZeroLife`, Lich). Each effect's `who`
    /// is read from its own controller, so a Lich that changes hands takes
    /// the exception with it.
    #[must_use]
    pub fn no_loss_for_zero_life(&self, player: PlayerId) -> bool {
        self.effects.may_change_player_or_sba_rules()
            && self.effects.iter().any(|fx| {
                let baylee_cards_dsl::Modifier::NoLossForZeroLife { who } = fx.modifier else {
                    return false;
                };
                crate::eval::players_for_source(who, self, fx.controller, fx.source)
                    .is_some_and(|p| self.affected_head(player, &p))
            })
    }

    /// Whether `player`'s life gains are replaced by draws
    /// (`Modifier::LifeGainDrawsInstead`, Lich), read as
    /// [`Self::cant_lose_life`] reads its own.
    #[must_use]
    pub fn life_gain_draws_instead(&self, player: PlayerId) -> bool {
        self.effects.may_change_player_or_sba_rules()
            && self.effects.iter().any(|fx| {
                let baylee_cards_dsl::Modifier::LifeGainDrawsInstead { who } = fx.modifier else {
                    return false;
                };
                crate::eval::players_for_source(who, self, fx.controller, fx.source)
                    .is_some_and(|p| p.contains(&player))
            })
    }

    /// Whether a continuous effect skips this player's whole draw step.
    #[must_use]
    pub fn skips_draw_step(&self, player: PlayerId) -> bool {
        self.effects.may_change_player_or_sba_rules()
            && self.effects.iter().any(|fx| {
                let baylee_cards_dsl::Modifier::SkipDrawStep { who } = fx.modifier else {
                    return false;
                };
                crate::eval::players_for_source(who, self, fx.controller, fx.source)
                    .is_some_and(|p| p.contains(&player))
            })
    }

    /// Whether an effect has `player` skip their untap steps
    /// (`Modifier::SkipUntapStep`, Stasis). Each effect's `who` is read from
    /// its own controller, as [`Self::cant_lose_life`] reads its own.
    #[must_use]
    pub fn skips_untap_step(&self, player: PlayerId) -> bool {
        self.effects.may_change_player_or_sba_rules()
            && self.effects.iter().any(|fx| {
                let baylee_cards_dsl::Modifier::SkipUntapStep { who } = fx.modifier else {
                    return false;
                };
                crate::eval::players_for_source(who, self, fx.controller, fx.source)
                    .is_some_and(|p| p.contains(&player))
            })
    }

    /// Damage dealt to a player, after prevention: the life it costs
    /// (CR 120.3a), the turn's tally and the [`GameEvent::DamageDealt`]
    /// record. **The** door for damage to a player, as
    /// [`Self::change_life`] is for life: combat damage
    /// (`combat::deal_damage_to_player`) and an effect's
    /// (`resolve::life::deal_to_player`) both come through here, so "the
    /// damage dealt to you this turn" (Simulacrum) reads one tally that
    /// neither of them can forget to write.
    ///
    /// The tally counts damage dealt, not life lost, so it is not kept in
    /// `change_life`: a payment loses life and is no damage, and a player
    /// whose life can't change is still dealt the damage (`change_life`
    /// refuses the loss, this records the damage). Nothing is dealt below
    /// one point; the caller has already prevented what it prevents.
    pub fn damage_player(
        &mut self,
        source: ObjectId,
        player: PlayerId,
        amount: u32,
        is_combat: bool,
        cause: Cause,
    ) {
        if amount == 0 {
            return;
        }
        let loss = self.life_lost_instead(player, i32::try_from(amount).unwrap_or(i32::MAX));
        self.change_life_by_exactly(player, -loss, cause);
        self.record_player_damage_result(source, None, player, amount, is_combat);
    }

    /// Records damage independently of its life-loss or poison result.
    pub(crate) fn record_player_damage_result(
        &mut self,
        source: ObjectId,
        source_version: Option<u32>,
        player: PlayerId,
        amount: u32,
        is_combat: bool,
    ) {
        if amount == 0 {
            return;
        }
        if let Some(tally) = self.per_turn.damage_dealt_to.get_mut(player.get() as usize) {
            *tally = tally.saturating_add(amount);
        }
        if amount > 0
            && self
                .object(source)
                .is_some_and(|o| o.zone == crate::zone::Zone::Stack)
        {
            self.remember_damage_source(source);
        }
        let resolved_version = source_version.or_else(|| self.object(source).map(|o| o.version));
        self.log_damage(
            source,
            resolved_version,
            crate::event::DamageTarget::Player(player),
            None,
            amount,
            is_combat,
        );
        self.journal.record_damage(
            GameEvent::DamageDealt {
                source: Some(source),
                target: crate::event::DamageTarget::Player(player),
                amount,
                is_combat,
            },
            resolved_version,
        );
    }

    /// Whether `player` has left the game (CR 800.4a). Nothing is created
    /// for them any more, and nothing they control triggers (CR 800.4d).
    #[must_use]
    pub fn has_left(&self, player: PlayerId) -> bool {
        self.players[usize::from(player.get())].has_lost()
            || (self.game_end.is_some() && self.emperor_drawn().is_some_and(|s| s.contains(player)))
    }

    /// The game becomes day, or day becomes night's opposite (CR 732.1).
    ///
    /// Every route to the designation goes through this door and
    /// [`Self::become_night`], so that "it becomes day" is journalled once
    /// and in one place — CR 732.1a's "night becomes day" is the same
    /// event, the game losing one designation and gaining the other, and a
    /// card that triggers on it has one entry to read. Setting the field
    /// directly would record nothing.
    pub fn become_day(&mut self) {
        self.set_designation(DayNight::Day);
    }

    /// The game becomes night (CR 732.1). See [`Self::become_day`].
    pub fn become_night(&mut self) {
        self.set_designation(DayNight::Night);
    }

    fn set_designation(&mut self, now: DayNight) {
        let previous = self.day_night;
        if previous == Some(now) {
            return;
        }
        self.day_night = Some(now);
        self.journal
            .record(GameEvent::DayNightChanged { previous, now });
    }

    /// Sets the monarch (CR 726.3), and ends every exile that lasted "until
    /// an opponent becomes the monarch" (Palace Jailer) for which the new
    /// monarch is such an opponent.
    ///
    /// "An opponent" of the player who controlled the exiling ability, which
    /// the exile wrote down: not of whoever controls the Jailer now, and not
    /// of anybody at all when the Jailer is gone. Every other linked exile
    /// is left alone. Skyclave Apparition's has no end, and Safe Haven's
    /// ends when Safe Haven says so.
    pub fn set_monarch(&mut self, player: PlayerId) {
        let previous = self.monarch;
        self.monarch = Some(player);
        if previous == Some(player) {
            return;
        }
        self.journal.record(GameEvent::BecameMonarch { player });
        self.return_linked(|state, _, until| {
            matches!(
                until,
                Some(crate::object::LinkUntil::OpponentBecomesMonarch { of })
                    if state.is_opponent(player, of)
            )
        });
    }

    /// `player` has left the game (CR 800.4a) and, if they were the monarch,
    /// the designation passes on at the same time (CR 726.4): to the active
    /// player, or, when the active player is the one leaving, to the next
    /// player in turn order still in the game. With nobody left the game goes
    /// on with no monarch.
    ///
    /// `sba::eliminate_player` calls this once `player` is marked as having
    /// left, so the leaver is never the heir, and neither is anybody in
    /// `leaving`, the players leaving at the same time who have yet to be
    /// marked: players who lose in one state-based check leave together, and
    /// the crown passed through one of them on its way to the heir, ending a
    /// Palace Jailer's exile on the way. Through [`Self::set_monarch`],
    /// so an exile that waited for an opponent to become the monarch (Palace
    /// Jailer) ends if the heir is such an opponent. The rule's "if there is
    /// no active player" never arises here, because the engine always has one
    /// (`TurnInfo::active`), and nothing in the engine keeps a player still
    /// in the game from becoming the monarch.
    pub(crate) fn monarch_leaves(&mut self, player: PlayerId, leaving: &[PlayerId]) {
        if self.monarch != Some(player) {
            return;
        }
        let seats = self.players.len();
        let heir = (0..seats)
            .map(|offset| self.apnap_player(offset))
            .find(|&p| !self.has_left(p) && !leaving.contains(&p));
        match heir {
            Some(heir) => self.set_monarch(heir),
            None => self.monarch = None,
        }
    }

    /// `player` takes the initiative (CR 725.1–725.3).
    ///
    /// Unlike [`Self::set_monarch`], a player can take the initiative even if
    /// they already have it (CR 725.3), so [`GameEvent::TookInitiative`] is
    /// recorded whenever a player still in the game takes the initiative —
    /// firing "Whenever you take the initiative, venture into Undercity"
    /// (CR 725.2).
    pub fn take_initiative(&mut self, player: PlayerId) {
        if self.has_left(player) {
            return;
        }
        self.initiative = Some(player);
        self.journal.record(GameEvent::TookInitiative { player });
    }

    /// `player` has left the game (CR 800.4a) and, if they had the initiative,
    /// the designation passes on at the same time (CR 725.4): to the active
    /// player, or, when the active player is also leaving, to the next player
    /// in turn order still in the game. Passing through
    /// [`Self::take_initiative`] triggers "Whenever you take the initiative,
    /// venture into Undercity" for the heir (CR 725.2, CR 725.4).
    pub(crate) fn initiative_leaves(&mut self, player: PlayerId, leaving: &[PlayerId]) {
        if self.initiative != Some(player) {
            return;
        }
        let seats = self.players.len();
        let heir = (0..seats)
            .map(|offset| self.apnap_player(offset))
            .find(|&p| !self.has_left(p) && !leaving.contains(&p));
        match heir {
            Some(heir) => self.take_initiative(heir),
            None => self.initiative = None,
        }
    }

    /// How many cards `player` may draw this turn, or `None` for no limit.
    ///
    /// The **lowest** limit wins rather than the newest or the sum, because
    /// "can't" is not a number being modified: two Spirits of the Labyrinth
    /// are one limit of one, and a limit of one beside a limit of two is a
    /// limit of one (CR 101.2).
    ///
    /// The relation is read from each effect's own controller, so one
    /// Leovold limits that seat's opponents and says nothing about its
    /// controller, while one Spirit limits the table including whoever
    /// played it.
    #[must_use]
    pub fn draw_limit(&self, player: PlayerId) -> Option<u32> {
        if !self.effects.may_change_player_or_sba_rules() {
            return None;
        }
        self.effects
            .iter()
            .filter_map(|fx| {
                let baylee_cards_dsl::Modifier::DrawLimitPerTurn { who, limit } = fx.modifier
                else {
                    return None;
                };
                crate::eval::players_for_source(who, self, fx.controller, fx.source)?
                    .contains(&player)
                    .then_some(u32::from(limit))
            })
            .min()
    }
}
