//! Unspent mana that is not lost, and what reads how much there is.
//!
//! `Modifier::UnspentManaStays` ("you don't lose unspent red mana as steps
//! and phases end") is about the emptying of CR 500.5 alone, and
//! `Modifier::UnspentManaBecomes` ("if you would lose unspent mana, that
//! mana becomes colorless instead") replaces any loss of it. Under two of
//! the second kind the older one applies: whichever is chosen first
//! (CR 616.1) leaves mana of its type, which the other would only turn once
//! more at the next loss.

use super::GameState;
use baylee_cards_dsl::{Modifier, PtCount};
use baylee_core::ids::PlayerId;
use baylee_core::mana::ManaColor;

/// How much unspent mana `player` has, of one type or of all.
pub(crate) fn in_pool(state: &GameState, player: PlayerId, color: Option<ManaColor>) -> i16 {
    state.players.get(usize::from(player.get())).map_or(0, |p| {
        i16::try_from(p.mana_pool.unspent(color)).unwrap_or(i16::MAX)
    })
}

/// Whether a power or toughness counts unspent mana.
fn reads_a_pool(modifier: Modifier) -> bool {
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
    /// the rest becomes instead.
    fn unspent_mana_rules(&self, player: PlayerId) -> ([bool; 6], Option<ManaColor>) {
        let mut stays = [false; 6];
        let mut becomes = None;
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
                    if becomes.is_none() && fx.controller == player =>
                {
                    becomes = Some(color);
                }
                _ => {}
            }
        }
        (stays, becomes)
    }

    /// Every pool empties (CR 500.5), but for what an effect keeps in it.
    pub(crate) fn lose_unspent_mana_at_step_end(&mut self) {
        for seat in 0..self.players.len() {
            let player = PlayerId::new(u8::try_from(seat).unwrap_or(u8::MAX));
            let (stays, becomes) = self.unspent_mana_rules(player);
            self.players[seat]
                .mana_pool
                .lose_unspent(true, stays, becomes);
        }
    }

    /// `player` loses all unspent mana (Mana Short), which an effect may
    /// make another type instead.
    pub(crate) fn lose_unspent_mana(&mut self, player: PlayerId) {
        let becomes = if self.effects.may_change_player_or_sba_rules() {
            self.unspent_mana_rules(player).1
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
        if !self.effects.may_read_board_state()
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
