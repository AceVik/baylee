//! Unspent mana that is not lost, and what reads how much there is.
//!
//! `Modifier::UnspentManaStays` ("you don't lose unspent red mana as steps
//! and phases end") is about the emptying of CR 500.5 alone, and
//! `Modifier::UnspentManaBecomes` ("if you would lose unspent mana, that
//! mana becomes colorless instead") replaces any loss of it. Under two of
//! the second kind that name different types the player whose mana it is
//! chooses at every loss (CR 616.1): once turned, the mana is not lost, and
//! nothing is left for the other.

use super::GameState;
use crate::choice::{Pending, YesNoPrompt};
use baylee_cards_dsl::{Modifier, PtCount};
use baylee_core::ids::{AbilityRef, PlayerId};
use baylee_core::mana::ManaColor;
use smallvec::SmallVec;

/// What the players answered so far about one loss of unspent mana.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct ManaTurns {
    /// Whose mana becomes what.
    taken: SmallVec<[(PlayerId, ManaColor); 2]>,
    /// What a player's mana does not become.
    refused: SmallVec<[(PlayerId, ManaColor); 2]>,
}

impl ManaTurns {
    /// `player`'s answer about `color`.
    pub(crate) fn say(&mut self, player: PlayerId, color: ManaColor, yes: bool) {
        let list = if yes {
            &mut self.taken
        } else {
            &mut self.refused
        };
        list.push((player, color));
    }
}

/// How much unspent mana `player` has, of one type or of all.
pub(crate) fn in_pool(state: &GameState, player: PlayerId, color: Option<ManaColor>) -> i16 {
    state.players.get(usize::from(player.get())).map_or(0, |p| {
        i16::try_from(p.mana_pool.unspent(color)).unwrap_or(i16::MAX)
    })
}

/// Whether a power or toughness counts unspent mana.
pub(crate) fn reads_a_pool(modifier: Modifier) -> bool {
    fn count_reads(count: PtCount) -> bool {
        match count {
            PtCount::UnspentMana(_) => true,
            PtCount::Plus { base, .. }
            | PtCount::Complement { count: base, .. }
            | PtCount::Twice(base) => count_reads(*base),
            _ => false,
        }
    }
    match modifier {
        Modifier::CharacteristicPT { count, .. }
        | Modifier::SetPTToCount(count)
        | Modifier::SetPowerToCount(count)
        | Modifier::SetToughnessToCount(count)
        | Modifier::ModifyPTByCount(count)
        | Modifier::ReducePTByCount { count, .. }
        | Modifier::ModifyPTHalfCount(count) => count_reads(count),
        Modifier::CharacteristicPTSeparate { power, toughness }
        | Modifier::SetPTSeparateToCount { power, toughness } => {
            count_reads(power) || count_reads(toughness)
        }
        _ => false,
    }
}

impl GameState {
    /// What of `player`'s unspent mana is not lost as a step ends, and what
    /// the rest may become instead.
    fn unspent_mana_rules(&self, player: PlayerId) -> ([bool; 6], SmallVec<[ManaColor; 2]>) {
        let mut stays = [false; 6];
        let mut becomes = SmallVec::new();
        for fx in self.effects.iter() {
            match fx.modifier {
                Modifier::UnspentManaStays { who, color }
                    if crate::eval::players_for_source(who, self, fx.controller, fx.source)
                        .is_some_and(|players| players.contains(&player)) =>
                {
                    match color {
                        Some(color) => stays[color.index()] = true,
                        None => stays = [true; 6],
                    }
                }
                Modifier::UnspentManaBecomes(color)
                    if fx.controller == player && !becomes.contains(&color) =>
                {
                    becomes.push(color);
                }
                _ => {}
            }
        }
        (stays, becomes)
    }

    /// The types `player`'s lost mana may still become after what they `said`.
    fn mana_may_become(&self, player: PlayerId, said: &ManaTurns) -> SmallVec<[ManaColor; 2]> {
        let (_, mut becomes) = self.unspent_mana_rules(player);
        if let Some(&(_, taken)) = said.taken.iter().find(|(who, _)| *who == player) {
            return smallvec::smallvec![taken];
        }
        // One of them applies whatever they refuse (CR 616.1), and what they
        // refused is all there is when the other's source has gone since.
        if becomes
            .iter()
            .any(|c| !said.refused.contains(&(player, *c)))
        {
            becomes.retain(|c| !said.refused.contains(&(player, *c)));
        }
        becomes
    }

    /// The type `player` is asked about as they lose their unspent mana, at
    /// the end of a step or to an effect: only where effects name more than
    /// one, and only while there is mana to lose. A color comes first.
    pub(crate) fn mana_turn_in_question(
        &self,
        player: PlayerId,
        at_step_end: bool,
        said: &ManaTurns,
    ) -> Option<ManaColor> {
        // COMPAT(rules_revision 6): below it nobody was asked, and the effect
        // that began first applied, as it still does where there is no answer.
        if self.rules_revision < 6
            || !self.effects.may_change_player_or_sba_rules()
            || self.has_left(player)
        {
            return None;
        }
        let becomes = self.mana_may_become(player, said);
        if becomes.len() < 2 {
            return None;
        }
        let stays = if at_step_end {
            self.unspent_mana_rules(player).0
        } else {
            [false; 6]
        };
        // Lost on trial: whether any mana at all would turn.
        let mut pool = self.players[usize::from(player.get())].mana_pool.clone();
        if at_step_end && self.turn.step == crate::turn::Step::CombatEnd {
            pool.expire_combat_retention();
        }
        let mut lost = pool.clone();
        lost.lose_unspent(at_step_end, stays, None);
        if lost == pool {
            return None;
        }
        ManaColor::ALL
            .into_iter()
            .find(|color| becomes.contains(color))
    }

    /// The next player who chooses as the step ends, in turn order, and what
    /// they are asked about.
    pub(crate) fn step_end_mana_choice(&self, said: &ManaTurns) -> Option<(PlayerId, ManaColor)> {
        self.players
            .iter()
            .filter_map(|p| Some((p.id, self.mana_turn_in_question(p.id, true, said)?)))
            .min_by_key(|(player, _)| self.apnap_distance(*player))
    }

    /// "Does your mana become this instead of being lost?", named by the card
    /// that says so. No is the other effect.
    pub(crate) fn mana_turn_question(&self, player: PlayerId, color: ManaColor) -> Pending {
        let says = Modifier::UnspentManaBecomes(color);
        let source = self
            .effects
            .iter()
            .filter(|fx| fx.controller == player && fx.modifier == says)
            .find_map(|fx| {
                let source = fx.source?;
                self.printed_static(source, says)
                    .map(|printed| printed.card)
                    .or_else(|| self.card_it_reads(source))
            });
        Pending::YesNo {
            player,
            prompt: YesNoPrompt::MayDo,
            source: source.map(|card| AbilityRef::new(card, AbilityRef::UNSPENT_MANA)),
        }
    }

    /// Every pool empties (CR 500.5), but for what an effect keeps in it.
    /// `said` is what the players answered to
    /// [`GameState::step_end_mana_choice`].
    pub(crate) fn lose_unspent_mana_at_step_end(&mut self, said: &ManaTurns) {
        for seat in 0..self.players.len() {
            let player = PlayerId::new(u8::try_from(seat).unwrap_or(u8::MAX));
            let stays = self.unspent_mana_rules(player).0;
            let becomes = self.mana_may_become(player, said).first().copied();
            self.players[seat]
                .mana_pool
                .lose_unspent(true, stays, becomes);
        }
    }

    /// `player` loses all unspent mana (Mana Short), which an effect may
    /// make another type instead: the one they `said`, where they had a
    /// choice.
    pub(crate) fn lose_unspent_mana(&mut self, player: PlayerId, said: &ManaTurns) {
        let becomes = if self.effects.may_change_player_or_sba_rules() {
            self.mana_may_become(player, said).first().copied()
        } else {
            None
        };
        self.players[usize::from(player.get())]
            .mana_pool
            .lose_unspent(false, [false; 6], becomes);
    }

    /// Has a power that counts unspent mana worked out again after mana was
    /// made, spent or lost. Every engine step asks; a game in which nothing
    /// counts mana answers from the effect table's hint.
    pub(super) fn watch_unspent_mana(&mut self) {
        if !self.effects.may_count_unspent_mana()
            || !self.effects.iter().any(|fx| reads_a_pool(fx.modifier))
        {
            return;
        }
        let pools = self
            .players
            .iter()
            .flat_map(|p| ManaColor::ALL.map(|color| p.mana_pool.unspent(Some(color))))
            .fold(0_u64, |h, n| h.wrapping_mul(1_000_003).wrapping_add(n + 1));
        if self.projected_mana != pools {
            self.projected_mana = pools;
            self.invalidate_projections();
        }
    }
}
