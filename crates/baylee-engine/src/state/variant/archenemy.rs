//! A team takes one turn, but has no common life, hand, poison or mana.
use super::{EndReason, GameResult, GameState, PlayerId, SeatSet, VariantState, Victor};
use std::hash::Hash;

#[derive(Clone, Copy, Default, Hash)]
pub(crate) struct TurnStart {
    pub hand: u32,
    pub lands: u32,
    pub drew: bool,
}

#[derive(Clone)]
pub(in crate::state) struct Table {
    pub(super) boss: PlayerId,
    start: [TurnStart; 4],
    passed: SeatSet,
}

impl Table {
    pub(super) fn new(boss: PlayerId) -> Self {
        Self {
            boss,
            start: [TurnStart::default(); 4],
            passed: SeatSet::new(),
        }
    }

    pub(super) fn hash_into(&self, hash: &mut crate::hasher::Hasher) {
        hash.u16(1405);
        self.boss.hash(hash);
        self.start.hash(hash);
        self.passed.hash(hash);
    }

    /// CR 104.2c includes even a teammate who has already left.
    pub(super) fn departures(
        &mut self,
        alive: SeatSet,
        active: &mut PlayerId,
    ) -> Option<GameResult> {
        self.passed = self.passed.iter().filter(|&p| alive.contains(p)).collect();
        let ally = alive.iter().find(|&p| p != self.boss);
        if *active != self.boss
            && let Some(primary) = ally
        {
            *active = primary;
        }
        let team = match (alive.contains(self.boss), ally.is_some()) {
            (true, true) => return None,
            (false, false) => {
                return Some(GameResult {
                    winner: None,
                    reason: EndReason::Draw,
                });
            }
            (true, false) => 1,
            (false, true) => 2,
        };
        Some(GameResult {
            winner: Some(Victor::Team(team)),
            reason: EndReason::LastTeamStanding,
        })
    }
}

impl GameState {
    /// Public chair of the archenemy, even after the game ends.
    #[must_use]
    pub fn archenemy(&self) -> Option<PlayerId> {
        match &self.variant {
            Some(VariantState::Archenemy(table)) => Some(table.boss),
            _ => None,
        }
    }

    pub(crate) fn shared_turns(&self) -> bool {
        self.two_headed_giant() || self.archenemy().is_some()
    }

    pub(crate) fn shares_loss(&self, a: PlayerId, b: PlayerId) -> bool {
        a == b || self.other_head(a) == Some(b)
    }

    pub(crate) fn can_name_active(&self, player: PlayerId) -> bool {
        self.turn.active == player || (self.archenemy().is_some() && self.is_active_player(player))
    }

    /// Turn-based actions and combat use the same living group. The first
    /// surviving ally sits at the right of the allied row (CR 805.2).
    pub fn turn_members(&self, player: PlayerId) -> impl Iterator<Item = PlayerId> + use<> {
        let mut group = [None; 3];
        if let Some(boss) = self.archenemy() {
            for (slot, p) in group.iter_mut().zip(
                self.players
                    .iter()
                    .filter(|p| !p.has_lost() && (p.id == boss) == (player == boss)),
            ) {
                *slot = Some(p.id);
            }
        } else {
            group[0] = Some(player);
            group[1] = self.other_head(player);
        }
        group.into_iter().flatten()
    }

    /// The one chair that orders the team's triggers and declares combat.
    #[must_use]
    pub fn turn_primary(&self, player: PlayerId) -> PlayerId {
        if self.archenemy().is_some() {
            self.turn_members(player).next().unwrap_or(player)
        } else {
            self.other_head(player).map_or(player, |p| player.min(p))
        }
    }

    pub(crate) fn member_start(&self, player: PlayerId) -> Option<&TurnStart> {
        match &self.variant {
            Some(VariantState::Archenemy(table)) => table.start.get(usize::from(player.get())),
            _ => None,
        }
    }

    pub(crate) fn mark_draw_step(&mut self, player: PlayerId) {
        if let Some(VariantState::Archenemy(table)) = &mut self.variant {
            table.start[usize::from(player.get())].drew = true;
        }
    }

    pub(crate) fn remember_team_start(&mut self) {
        use crate::zone::ZoneLocation;
        if !matches!(self.variant, Some(VariantState::Archenemy(_))) {
            return;
        }
        let untapped: Vec<PlayerId> = self
            .battlefield_seen()
            .filter_map(|id| self.object(id))
            .filter(|object| {
                object
                    .status
                    .contains(crate::object::Status::UNTAPPED_AT_TURN_START)
                    && object
                        .characteristics()
                        .types
                        .contains(baylee_core::types::TypeSet::LAND)
            })
            .map(|object| object.controller)
            .collect();
        let Some(VariantState::Archenemy(table)) = &mut self.variant else {
            return;
        };
        table.start.fill(TurnStart::default());
        for p in &self.players {
            let start = &mut table.start[usize::from(p.id.get())];
            start.hand =
                u32::try_from(self.zones.list(ZoneLocation::Hand(p.id)).len()).unwrap_or(u32::MAX);
        }
        for controller in untapped {
            let start = &mut table.start[usize::from(controller.get())];
            start.lands = start.lands.saturating_add(1);
        }
    }

    pub(crate) fn team_passes(&self) -> SeatSet {
        match &self.variant {
            Some(VariantState::Archenemy(table)) => table.passed,
            _ => SeatSet::new(),
        }
    }

    pub(crate) fn record_team_pass(&mut self, player: PlayerId, first: bool) {
        if let Some(VariantState::Archenemy(table)) = &mut self.variant {
            if first {
                table.passed = SeatSet::new();
            }
            table.passed.insert(player);
        }
    }

    /// After an action the actor goes first. Finish that team before
    /// handing priority to the other, regardless of the boss's chair.
    pub(crate) fn next_team_priority(&self, current: PlayerId, passes: u8) -> PlayerId {
        let passed = self.team_passes();
        (1..=self.players.len())
            .map(|n| self.turn_order_player(current, n))
            .find(|&p| !self.has_left(p) && (passes == 0 || !passed.contains(p)))
            .unwrap_or(self.turn.active)
    }
}
