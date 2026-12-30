//! Emperor (CR 809). Keep the ring of living players at the start of
//! the turn separate from the neighbours a creature can attack now.
use super::{GameState, variant::VariantState};
use crate::win::{EndReason, GameResult, Victor};
use baylee_core::ids::{ObjectId, PlayerId, SeatSet};
use std::hash::Hash;

pub(super) const EMPERORS: [PlayerId; 2] = [PlayerId::new(1), PlayerId::new(4)];

#[derive(Clone, Debug)]
pub(super) struct Influence {
    limited: bool,
    at_start: SeatSet,
    reach: [SeatSet; 6],
    defender: Option<PlayerId>,
    choosing: bool,
    drawn: SeatSet,
    // Journal offset for the confirming pass. Like the watch itself it
    // cannot participate in the position signature under observation.
    action_start: usize,
}

impl Influence {
    pub(super) fn opening(limited: bool) -> Self {
        let seats = if limited {
            (0..6).map(PlayerId::new).collect()
        } else {
            SeatSet::new()
        };
        Self::new(limited, seats)
    }

    fn new(limited: bool, at_start: SeatSet) -> Self {
        let mut reach = [SeatSet::new(); 6];
        for player in at_start.iter() {
            let seats = &mut reach[usize::from(player.get())];
            seats.insert(player);
            let distance = if EMPERORS.contains(&player) { 2 } else { 1 };
            for step in [1, 5] {
                for neighbour in (1..6)
                    .map(|n| PlayerId::new((player.get() + n * step) % 6))
                    .filter(|&p| at_start.contains(p))
                    .take(distance)
                {
                    seats.insert(neighbour);
                }
            }
        }
        Self {
            limited,
            at_start,
            reach,
            defender: None,
            choosing: false,
            drawn: SeatSet::new(),
            action_start: 0,
        }
    }

    pub(super) fn hash_into(&self, hash: &mut crate::hasher::Hasher) {
        hash.u16(1402);
        hash.boolean(self.limited);
        self.at_start.hash(hash);
        self.defender.hash(hash);
        hash.boolean(self.choosing);
        self.drawn.hash(hash);
    }

    pub(super) fn result(remaining: SeatSet) -> Option<GameResult> {
        let [a, b] = EMPERORS.map(|p| remaining.contains(p));
        match (a, b) {
            (true, true) => None,
            (false, false) => Some(GameResult {
                winner: None,
                reason: EndReason::Draw,
            }),
            _ => Some(GameResult {
                winner: Some(Victor::Team(if a { 1 } else { 2 })),
                reason: EndReason::LastTeamStanding,
            }),
        }
    }
}

impl GameState {
    /// Players for whom an effect or mandatory loop drew the game.
    #[must_use]
    pub const fn emperor_drawn(&self) -> Option<SeatSet> {
        match &self.variant {
            Some(VariantState::Emperor(range)) => Some(range.drawn),
            _ => None,
        }
    }

    pub(crate) fn mark_loop_start(&mut self) {
        if let Some(VariantState::Emperor(range)) = &mut self.variant {
            range.action_start = self.journal.len();
        }
    }

    pub(crate) fn action_loop_start(&self) -> usize {
        match &self.variant {
            Some(VariantState::Emperor(range)) => range.action_start,
            _ => 0,
        }
    }

    // CR 801.15–16 and 809.5c. Every live seat can reach its own
    // emperor. With these two teams there is never another turn after
    // this event. Keep draws distinct from losses in the final view.
    pub(crate) fn emperor_draw(&mut self, controllers: SeatSet) -> GameResult {
        let mut drawn: SeatSet = self
            .players
            .iter()
            .filter(|s| !s.has_lost() && controllers.iter().any(|p| self.in_range(p, s.id)))
            .map(|s| s.id)
            .collect();
        for emperor in EMPERORS {
            if drawn.contains(emperor) {
                for seat in &self.players {
                    if !seat.has_lost() && self.side_of(seat.id) == self.side_of(emperor) {
                        drawn.insert(seat.id);
                    }
                }
            }
        }
        if let Some(VariantState::Emperor(range)) = &mut self.variant {
            range.drawn = drawn;
        }
        let remaining = self
            .players
            .iter()
            .filter(|s| !s.has_lost() && !drawn.contains(s.id))
            .map(|s| s.id)
            .collect();
        Influence::result(remaining).unwrap_or(GameResult {
            winner: None,
            reason: EndReason::Draw,
        })
    }

    /// Both formations use deployment, one defender and team losses.
    #[must_use]
    pub const fn is_emperor_game(&self) -> bool {
        matches!(&self.variant, Some(VariantState::Emperor(_)))
    }

    /// Only official range applies CR 801 to effects, choices and results.
    #[must_use]
    pub const fn limits_range(&self) -> bool {
        matches!(&self.variant, Some(VariantState::Emperor(ring)) if ring.limited)
    }

    /// CR 809.3c uses today's neighbours even when the turn began with
    /// another general between them.
    #[must_use]
    pub fn adjacent_enemies(&self, player: PlayerId) -> SeatSet {
        if !self.is_emperor_game() || self.has_left(player) {
            return SeatSet::new();
        }
        [1, 5]
            .into_iter()
            .filter_map(|step| {
                (1..6)
                    .map(|n| PlayerId::new((player.get() + n * step) % 6))
                    .find(|&p| !self.has_left(p))
            })
            .filter(|&p| self.is_opponent(p, player))
            .collect()
    }

    /// CR 801.3 can still exclude a newly exposed neighbour this turn.
    #[must_use]
    pub fn defender_candidates(&self, player: PlayerId) -> SeatSet {
        self.adjacent_enemies(player)
            .iter()
            .filter(|&p| self.in_range(player, p))
            .collect()
    }

    pub(crate) fn begin_defender_choice(&mut self) {
        if let Some(VariantState::Emperor(range)) = &mut self.variant {
            range.choosing = true;
            range.defender = None;
        }
    }

    /// Distinguish the combat choice from a spell asking for a player.
    #[must_use]
    pub const fn choosing_defender(&self) -> bool {
        matches!(&self.variant, Some(VariantState::Emperor(range)) if range.choosing)
    }

    pub(crate) fn choose_defender(&mut self, defender: Option<PlayerId>) {
        if let Some(VariantState::Emperor(range)) = &mut self.variant {
            range.defender = defender;
            range.choosing = false;
        }
    }

    /// CR 506.2a. A departure after selection never reopens the choice.
    #[must_use]
    pub fn selected_defender(&self) -> Option<PlayerId> {
        match &self.variant {
            Some(VariantState::Emperor(range)) if self.turn.phase == crate::turn::Phase::Combat => {
                range.defender.filter(|&p| !self.has_left(p))
            }
            _ => None,
        }
    }

    pub(crate) fn combat_scope(&self, player: PlayerId) -> Option<SeatSet> {
        self.is_emperor_game().then(|| {
            let adjacent = self.defender_candidates(player);
            if self.turn.phase == crate::turn::Phase::Combat && !self.choosing_defender() {
                self.selected_defender()
                    .filter(|&p| adjacent.contains(p))
                    .into_iter()
                    .collect()
            } else {
                adjacent
            }
        })
    }

    /// CR 801.2c. A skipped turn never comes through here.
    pub(crate) fn freeze_influence(&mut self) {
        if !self.limits_range() {
            return;
        }
        let Some(VariantState::Emperor(range)) = &mut self.variant else {
            return;
        };
        let alive = self
            .players
            .iter()
            .filter(|p| !p.has_lost())
            .map(|p| p.id)
            .collect();
        if range.at_start != alive {
            *range = Influence::new(range.limited, alive);
            self.invalidate_projections();
        }
    }

    /// The frozen set also answers questions about events earlier in the
    /// turn. Live choices additionally exclude players who have left.
    #[inline]
    pub(crate) fn scope(&self, player: PlayerId) -> Option<SeatSet> {
        match &self.variant {
            Some(VariantState::Emperor(range)) if self.limits_range() => Some(
                range
                    .reach
                    .get(usize::from(player.get()))
                    .copied()
                    .unwrap_or_default(),
            ),
            _ => None,
        }
    }

    /// CR 801.2. The reach of the controller is directional. Opponents,
    /// priority, turn order and the visible table are independent of it.
    #[inline]
    #[must_use]
    pub fn in_range(&self, player: PlayerId, other: PlayerId) -> bool {
        self.scope(player)
            .is_none_or(|seats| seats.contains(other) && !self.has_left(other))
    }

    /// CR 108.4a and 801.2d. A battle may be reached from either end.
    #[inline]
    #[must_use]
    pub fn object_in_range(&self, player: PlayerId, id: ObjectId) -> bool {
        !self.limits_range()
            || self.object(id).is_some_and(|object| {
                let controller = if object.zone.is_shared() {
                    object.controller
                } else {
                    object.owner
                };
                self.in_range(player, controller)
                    || crate::battle::protector(self, id).is_some_and(|p| self.in_range(player, p))
            })
    }

    /// CR 801.5a. The controller's targeting restrictions have already
    /// been applied. An independent chooser can narrow them further.
    pub(crate) fn restrict_choices(
        &self,
        chooser: PlayerId,
        objects: &mut Vec<ObjectId>,
        players: &mut Vec<PlayerId>,
    ) {
        if self.limits_range() {
            objects.retain(|&id| self.object_in_range(chooser, id));
            players.retain(|&p| self.in_range(chooser, p));
        }
    }

    /// CR 801.5c. Keep the original order where there is an appropriate
    /// chooser nearby. Otherwise use the nearest eligible seat to the left.
    pub(crate) fn restrict_choosers(&self, controller: PlayerId, eligible: &mut Vec<PlayerId>) {
        if !self.limits_range() {
            return;
        }
        eligible.retain(|&p| !self.has_left(p));
        if eligible.iter().any(|&p| self.in_range(controller, p)) {
            eligible.retain(|&p| self.in_range(controller, p));
        } else {
            eligible.sort_by_key(|p| (p.get() + 6 - controller.get()) % 6);
            eligible.truncate(1);
        }
    }
}
