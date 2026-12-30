//! Team cards never enter a zone. Only their owners' public affiliations
//! enter the rules. Even the owner has no access to the private deal.
use super::{EndReason, GameResult, GameState, PlayerId, SeatSet, VariantState, Victor};
use crate::hasher::Hasher;
use crate::rng::GameRng;
use crate::zone::{Zone, ZoneLocation};
use baylee_core::ids::ObjectId;
use baylee_core::preset::HiddenTeamsSettings;

#[derive(Clone, Default)]
struct Window {
    /// Handles still in the library from the last binding. A card put
    /// back later is a new object and does not restore a spent place.
    cards: Vec<Option<ObjectId>>,
    bound: Option<ObjectId>,
    draws_left: u16,
    /// Some searches shuffle first, then move the chosen cards.
    /// Bind only after both parts of the instruction.
    placing: bool,
    shuffled: bool,
}

impl Window {
    fn remaining(&self) -> usize {
        self.cards.iter().filter(|place| place.is_some()).count()
    }

    fn bind(&mut self, library: &[ObjectId], count: usize, rng: &mut GameRng) {
        // Every pass over the window, including hashing it, visits the
        // original number of places. Never shorten it on a hidden move.
        let mut top = library.iter().rev().copied();
        for (i, place) in self.cards.iter_mut().enumerate() {
            *place = top.next().filter(|_| i < count);
        }
        self.bound = None;
        self.keep_or_choose(rng);
    }

    fn keep_or_choose(&mut self, rng: &mut GameRng) {
        // Use the same stream step whether the old binding survived or
        // not. With no places left, None means the next top card.
        let count = u64::try_from(self.remaining()).expect("library length");
        let index = rng.below(count.max(1));
        let mut seen = 0;
        let mut chosen = None;
        for &place in &self.cards {
            if seen == index {
                chosen = place;
            }
            seen += u64::from(place.is_some());
        }
        self.bound = self.bound.or(chosen);
    }

    fn remove(&mut self, card: ObjectId) {
        for place in &mut self.cards {
            *place = place.filter(|&id| id != card);
        }
        self.bound = self.bound.filter(|&id| id != card);
    }

    fn hash_into(&self, h: &mut Hasher) {
        h.u16(self.draws_left);
        h.boolean(self.placing);
        h.boolean(self.shuffled);
        h.u16(u16::try_from(self.cards.len()).expect("at most X cards"));
        for &place in &self.cards {
            h.boolean(place.is_some());
            let id = place.unwrap_or(ObjectId::new(0, 0));
            h.u32(id.slot());
            h.u8(id.generation());
            h.boolean(self.bound == place);
        }
    }
}

#[derive(Clone)]
pub(in crate::state) struct Division {
    settings: HiddenTeamsSettings,
    teams: Vec<u8>,
    shown: SeatSet,
    windows: Vec<Window>,
    rng: GameRng,
}

impl Division {
    pub(super) fn deal(seed: u64, settings: &HiddenTeamsSettings) -> Self {
        let mut teams: Vec<_> = (1_u8..)
            .zip(&settings.sizes)
            .flat_map(|(team, &size)| std::iter::repeat_n(team, usize::from(size)))
            .collect();
        GameRng::stream(seed, 10).shuffle(&mut teams);
        Self {
            settings: settings.clone(),
            teams,
            shown: SeatSet::new(),
            windows: Vec::new(),
            rng: GameRng::stream(seed, 11),
        }
    }

    pub(super) fn hash_into(&self, h: &mut Hasher) {
        h.u16(1404);
        h.u16(self.settings.top_cards);
        for &size in &self.settings.sizes {
            h.u8(size);
        }
        h.u8(0);
        for (seat, &team) in (0..).map(PlayerId::new).zip(&self.teams) {
            h.u8(team);
            h.boolean(self.shown.contains(seat));
        }
        h.u64(self.rng.calls());
        h.boolean(!self.windows.is_empty());
        for window in &self.windows {
            window.hash_into(h);
        }
    }

    fn team(&self, seat: PlayerId) -> Option<u8> {
        self.teams.get(usize::from(seat.get())).copied()
    }

    pub(super) fn allies(&self, a: PlayerId, b: PlayerId) -> bool {
        self.shown.contains(a) && self.shown.contains(b) && self.team(a) == self.team(b)
    }

    fn winners(&self, team: u8) -> Victor {
        Victor::Seats(
            (0..)
                .map(PlayerId::new)
                .zip(&self.teams)
                .filter_map(|(seat, &side)| (side == team).then_some(seat))
                .collect(),
        )
    }

    pub(super) fn result(&self, remaining: SeatSet) -> Option<GameResult> {
        let Some(first) = remaining.iter().next() else {
            return Some(GameResult {
                winner: None,
                reason: EndReason::Draw,
            });
        };
        let team = self.team(first)?;
        // Until victory even the amount of work is independent of which
        // players happen to be together.
        let different = remaining
            .iter()
            .fold(false, |any, p| any | (self.team(p) != Some(team)));
        if different {
            return None;
        }
        Some(GameResult {
            winner: Some(self.winners(team)),
            reason: EndReason::LastTeamStanding,
        })
    }
}

impl GameState {
    fn division(&self) -> Option<&Division> {
        match &self.variant {
            Some(VariantState::Hidden(d)) => Some(d),
            _ => None,
        }
    }

    /// The public partition and initial window, without the deal.
    #[must_use]
    pub fn hidden_teams(&self) -> Option<&HiddenTeamsSettings> {
        Some(&self.division()?.settings)
    }

    /// A face-up team only. The final frame discloses every team.
    #[must_use]
    pub fn revealed_team(&self, seat: PlayerId) -> Option<u8> {
        let d = self.division()?;
        if self.game_end.is_some() || d.shown.contains(seat) {
            d.team(seat)
        } else {
            None
        }
    }

    pub(crate) fn hidden_team_victor(&self, player: PlayerId) -> Option<Victor> {
        let d = self.division()?;
        Some(d.winners(d.team(player)?))
    }

    pub(crate) fn bind_team_cards(&mut self) {
        let Some(VariantState::Hidden(d)) = &mut self.variant else {
            return;
        };
        if !d.windows.is_empty() {
            return;
        }
        for player in &self.players {
            let mut window = Window {
                draws_left: d.settings.top_cards,
                ..Window::default()
            };
            if !player.has_lost() {
                let library = self.zones.list(ZoneLocation::Library(player.id));
                let count = usize::from(d.settings.top_cards).min(library.len());
                window.cards.resize(count, None);
                window.bind(library, count, &mut d.rng);
            }
            d.windows.push(window);
        }
    }

    pub(in crate::state) fn shuffled_team_card(&mut self, player: PlayerId) {
        let Some(VariantState::Hidden(d)) = &mut self.variant else {
            return;
        };
        let Some(window) = d.windows.get_mut(usize::from(player.get())) else {
            return;
        };
        if d.shown.contains(player) {
            return;
        }
        if window.placing {
            window.shuffled = true;
        } else {
            let library = self.zones.list(ZoneLocation::Library(player));
            window.bind(library, window.remaining(), &mut d.rng);
        }
    }

    /// No chosen card can expose a team, even when it goes to a public
    /// zone. Count the other places before moving any of the finds.
    pub(crate) fn begin_team_search(&mut self, player: PlayerId) {
        if let Some(VariantState::Hidden(d)) = &mut self.variant
            && let Some(window) = d.windows.get_mut(usize::from(player.get()))
        {
            window.placing = true;
        }
    }

    pub(crate) fn finish_team_search(&mut self, player: PlayerId) {
        if let Some(VariantState::Hidden(d)) = &mut self.variant
            && let Some(window) = d.windows.get_mut(usize::from(player.get()))
        {
            window.placing = false;
            if std::mem::take(&mut window.shuffled) {
                self.shuffled_team_card(player);
            } else if !d.shown.contains(player) {
                window.keep_or_choose(&mut d.rng);
            }
        }
    }

    /// Called only on a real library departure, after replacements have
    /// settled and before the library loses its old top.
    pub(in crate::state) fn leaving_library(
        &mut self,
        player: PlayerId,
        card: ObjectId,
        to: Zone,
        drawn: bool,
    ) {
        let Some(VariantState::Hidden(d)) = &mut self.variant else {
            return;
        };
        let at = usize::from(player.get());
        let Some(window) = d.windows.get_mut(at) else {
            return;
        };
        if self.players[at].has_lost() || d.shown.contains(player) {
            return;
        }
        let top = self
            .zones
            .list(ZoneLocation::Library(player))
            .last()
            .copied();
        let bound = window.bound.or(top) == Some(card);
        if drawn {
            window.draws_left = window.draws_left.saturating_sub(1);
        }
        window.remove(card);
        if window.placing {
            return;
        }
        if (bound && (drawn || matches!(to, Zone::Graveyard | Zone::Exile)))
            || (drawn && window.draws_left == 0)
        {
            d.shown.insert(player);
            *window = Window::default();
            self.invalidate_projections();
        } else {
            window.keep_or_choose(&mut d.rng);
        }
    }

    /// Change only two face-down assignments for paired privacy tests.
    ///
    /// # Panics
    /// Both seats must be unrevealed members of the table.
    #[cfg(feature = "test-support")]
    pub fn swap_hidden_teams_for_tests(&mut self, a: PlayerId, b: PlayerId) {
        let Some(VariantState::Hidden(d)) = &mut self.variant else {
            panic!("no division")
        };
        assert!(!d.shown.contains(a) && !d.shown.contains(b));
        d.teams.swap(usize::from(a.get()), usize::from(b.get()));
    }

    /// Change the binding and remaining count alone for projection tests.
    ///
    /// # Panics
    /// The player must have kept a hand at a hidden teams table.
    #[cfg(feature = "test-support")]
    pub fn rebind_for_tests(&mut self, player: PlayerId, count: usize) {
        let Some(VariantState::Hidden(d)) = &mut self.variant else {
            panic!("no division")
        };
        let library = self.zones.list(ZoneLocation::Library(player));
        d.windows[usize::from(player.get())].bind(library, count, &mut d.rng);
    }
}
