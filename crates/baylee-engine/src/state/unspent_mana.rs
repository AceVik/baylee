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
use baylee_cards_dsl::{Modifier, PtCount};
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaColor;
use smallvec::SmallVec;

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

    /// What `player` chooses their unspent mana to become as they lose it, at
    /// the end of a step or to an effect: more than one type, and only while
    /// there is mana to lose.
    pub(crate) fn unspent_mana_choice(
        &self,
        player: PlayerId,
        at_step_end: bool,
    ) -> Option<Vec<ManaColor>> {
        if !self.effects.may_change_player_or_sba_rules() || self.has_left(player) {
            return None;
        }
        let (stays, becomes) = self.unspent_mana_rules(player);
        if becomes.len() < 2 {
            return None;
        }
        let stays = if at_step_end { stays } else { [false; 6] };
        // Lost on trial: whether any mana at all would turn.
        let mut pool = self.players[usize::from(player.get())].mana_pool.clone();
        if at_step_end && self.turn.step == crate::turn::Step::CombatEnd {
            pool.expire_combat_retention();
        }
        let mut lost = pool.clone();
        lost.lose_unspent(at_step_end, stays, None);
        (lost != pool).then(|| {
            ManaColor::ALL
                .into_iter()
                .filter(|color| becomes.contains(color))
                .collect()
        })
    }

    /// The next player who chooses as the step ends, in turn order, among
    /// those `chosen` does not name.
    pub(crate) fn step_end_mana_choice(
        &self,
        chosen: &[(PlayerId, ManaColor)],
    ) -> Option<(PlayerId, Vec<ManaColor>)> {
        let mut asked: Vec<_> = self
            .players
            .iter()
            .filter(|player| !chosen.iter().any(|(done, _)| *done == player.id))
            .filter_map(|player| Some((player.id, self.unspent_mana_choice(player.id, true)?)))
            .collect();
        asked.sort_by_key(|(player, _)| self.apnap_distance(*player));
        asked.into_iter().next()
    }

    /// Every pool empties (CR 500.5), but for what an effect keeps in it.
    /// `chosen` is what [`GameState::step_end_mana_choice`] asked.
    pub(crate) fn lose_unspent_mana_at_step_end(&mut self, chosen: &[(PlayerId, ManaColor)]) {
        for seat in 0..self.players.len() {
            let player = PlayerId::new(u8::try_from(seat).unwrap_or(u8::MAX));
            let (stays, becomes) = self.unspent_mana_rules(player);
            let becomes = chosen
                .iter()
                .find(|(chooser, _)| *chooser == player)
                .map(|(_, color)| *color)
                .or_else(|| becomes.first().copied());
            self.players[seat]
                .mana_pool
                .lose_unspent(true, stays, becomes);
        }
    }

    /// `player` loses all unspent mana (Mana Short), which an effect may
    /// make another type instead: `chosen`, where they had a choice.
    pub(crate) fn lose_unspent_mana(&mut self, player: PlayerId, chosen: Option<ManaColor>) {
        let becomes = if chosen.is_none() && self.effects.may_change_player_or_sba_rules() {
            self.unspent_mana_rules(player).1.first().copied()
        } else {
            chosen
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
