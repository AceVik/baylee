//! The deal stays in the engine. Opponents, truce and shared life read
//! only the face-up cards. Victory reads the entire deal.
use super::{EndReason, GameResult, GameState, PlayerId, SeatSet, VariantState, Victor};
use baylee_core::preset::{Role, TraitorSettings, TraitorTable};

#[derive(Clone, Copy, PartialEq, Eq)]
enum Reveal {
    Voluntary,
    Forced,
}

#[derive(Clone)]
pub(in crate::state) struct Deal {
    pub(super) table: TraitorTable,
    traitor: PlayerId,
    first: PlayerId,
    forced: bool,
    action_due: bool,
    /// The driver recorded its draw in `game_end` only to show the deal.
    /// A draw from a card or a departure already stood there.
    driver_draw: bool,
}

impl Deal {
    pub(super) fn new(seed: u64, seats: u8, first: PlayerId, truce: u16) -> Self {
        // Stream 0 belongs to play and 1 through 8 to mulligans.
        let mut rng = crate::rng::GameRng::stream(seed, 9);
        let mut cards: Vec<_> = (0..seats).map(PlayerId::new).collect();
        rng.shuffle(&mut cards);
        Self {
            table: TraitorTable {
                baron: cards[0],
                truce,
                revealed: None,
                shared: false,
            },
            traitor: cards[1],
            first,
            forced: false,
            action_due: false,
            driver_draw: false,
        }
    }

    pub(super) fn hash_into(&self, h: &mut crate::hasher::Hasher) {
        h.u16(1401);
        h.u8(self.table.baron.get());
        h.u8(self.traitor.get());
        h.u8(self.first.get());
        h.u16(self.table.truce);
        h.boolean(self.table.revealed.is_some());
        h.boolean(self.table.shared);
        h.boolean(self.forced);
        h.boolean(self.action_due);
    }

    pub(super) fn partner(&self, seat: PlayerId) -> Option<PlayerId> {
        if !self.table.shared {
            return None;
        }
        if seat == self.table.baron {
            Some(self.traitor)
        } else if seat == self.traitor {
            Some(self.table.baron)
        } else {
            None
        }
    }

    fn reveal(&mut self, how: Reveal) {
        self.table.revealed = Some(self.traitor);
        self.forced = how == Reveal::Forced;
        self.table.shared = !self.forced;
        self.action_due = true;
    }

    fn loyal(&self, seat: PlayerId) -> bool {
        seat != self.traitor && seat != self.table.baron
    }

    fn victor(&self, peasants: bool, all: SeatSet) -> Victor {
        if self.forced && !peasants {
            return Victor::Player(self.traitor);
        }
        Victor::Seats(all.iter().filter(|&p| self.loyal(p) == peasants).collect())
    }

    pub(super) fn result(&mut self, remaining: SeatSet, all: SeatSet) -> Option<GameResult> {
        let baron = remaining.contains(self.table.baron);
        let traitor = remaining.contains(self.traitor);
        if !baron && self.table.revealed.is_none() {
            self.reveal(Reveal::Forced);
        }
        // After a voluntary reveal it is the Baron's life that sustains
        // the pair. A loss other than life can still remove the Traitor.
        self.table.shared &= baron && traitor;
        let people = remaining.iter().any(|p| self.loyal(p));
        let crown = baron || (self.forced && traitor);
        match (people, crown) {
            (true, true) => None,
            (false, false) => Some(GameResult {
                winner: None,
                reason: EndReason::Draw,
            }),
            _ => Some(GameResult {
                winner: Some(self.victor(people, all)),
                reason: EndReason::LastTeamStanding,
            }),
        }
    }
}

impl GameState {
    /// Swap two face-down cards before the first question, for comparing
    /// projections with every other bit of the deal fixed.
    ///
    /// # Panics
    /// If the chosen seat is not a Peasant or the Traitor is already public.
    #[cfg(feature = "test-support")]
    pub fn swap_traitor_for_tests(&mut self, seat: PlayerId) {
        assert_eq!(self.own_role(seat), Some(Role::Peasant));
        if let Some(VariantState::Traitor(deal)) = &mut self.variant {
            assert!(deal.table.revealed.is_none());
            deal.traitor = seat;
        }
    }

    fn deal(&self) -> Option<&Deal> {
        match &self.variant {
            Some(VariantState::Traitor(deal)) => Some(deal),
            _ => None,
        }
    }

    /// Face-up cards and public counters. No reference to the deal escapes.
    #[must_use]
    pub fn traitor_table(&self) -> Option<TraitorTable> {
        self.deal().map(|d| d.table)
    }

    /// A loop or agreement ends the game without an effect or departure.
    /// Let the last view show the deal in those cases too.
    pub(crate) fn announce_traitor_draw(&mut self, result: GameResult) {
        if self.game_end.is_none()
            && let Some(VariantState::Traitor(deal)) = &mut self.variant
        {
            deal.driver_draw = true;
            self.game_end = Some(result);
        }
    }

    pub(in crate::state) fn driver_draw(&self) -> bool {
        self.deal().is_some_and(|deal| deal.driver_draw)
    }

    /// Once the game ends everyone sees the deal, even on a draw.
    #[must_use]
    pub fn final_traitor(&self) -> Option<PlayerId> {
        self.game_end?;
        Some(self.deal()?.traitor)
    }

    /// The one card to project for the authenticated seat itself or an administrator.
    #[must_use]
    pub fn own_role(&self, seat: PlayerId) -> Option<Role> {
        let deal = self.deal()?;
        self.players.get(usize::from(seat.get()))?;
        Some(if seat == deal.traitor {
            Role::Traitor
        } else if seat == deal.table.baron {
            Role::Baron
        } else {
            Role::Peasant
        })
    }

    pub(in crate::state) fn set_traitor_life(&mut self, settings: &TraitorSettings, default: i32) {
        let Some(table) = self.traitor_table() else {
            return;
        };
        for player in &mut self.players {
            player.life = if player.id == table.baron {
                settings.baron_life.unwrap_or(default * 2)
            } else {
                settings.starting_life.unwrap_or(default)
            };
            player.starting_life = player.life;
        }
    }

    pub(crate) fn traitor_victor(&self, player: PlayerId) -> Option<Victor> {
        let deal = self.deal()?;
        Some(deal.victor(
            deal.loyal(player),
            self.players.iter().map(|p| p.id).collect(),
        ))
    }

    /// Priority stops must not tell another seat who can turn a card up.
    pub(crate) fn undisclosed_role(&self, player: PlayerId) -> bool {
        self.traitor_table()
            .is_some_and(|t| t.role(player).is_none())
    }

    pub(crate) fn truce(&self, a: PlayerId, b: PlayerId) -> bool {
        self.traitor_table()
            .is_some_and(|t| t.truce > 0 && t.barons_side(a) != t.barons_side(b))
    }

    /// Cross the original starting position in normal turn order, even
    /// when that chair has left. An extra turn does not advance the round.
    pub(crate) fn advance_truce(&mut self, after: PlayerId, next: PlayerId) {
        let Some(VariantState::Traitor(deal)) = &mut self.variant else {
            return;
        };
        let crossed = if after < next {
            after < deal.first && deal.first <= next
        } else {
            after < deal.first || deal.first <= next
        };
        if crossed {
            deal.table.truce = deal.table.truce.saturating_sub(1);
        }
    }

    pub(crate) fn defends_partner(&self, seat: PlayerId, attacked: PlayerId) -> bool {
        self.deal().and_then(|d| d.partner(attacked)) == Some(seat)
    }

    pub(in crate::state) fn shared_baron(&self, seat: PlayerId) -> Option<PlayerId> {
        let deal = self.deal()?;
        (seat == deal.traitor && deal.table.shared).then_some(deal.table.baron)
    }

    pub(crate) fn has_reveal_action(&self, seat: PlayerId) -> bool {
        self.deal().is_some_and(|deal| {
            deal.traitor == seat && (deal.table.revealed.is_none() || deal.action_due)
        })
    }

    pub(crate) fn pass_reveal_action(&mut self, seat: PlayerId) {
        if let Some(VariantState::Traitor(deal)) = &mut self.variant
            && deal.traitor == seat
        {
            deal.action_due = false;
        }
    }

    pub(crate) fn turn_up(&mut self, seat: PlayerId) -> bool {
        let Some(VariantState::Traitor(deal)) = &mut self.variant else {
            return false;
        };
        if deal.traitor != seat {
            return false;
        }
        if deal.table.revealed.is_some() {
            return std::mem::take(&mut deal.action_due);
        }
        deal.reveal(Reveal::Voluntary);
        let action = std::mem::take(&mut deal.action_due);
        // Joining a life total is neither gaining nor losing life.
        self.players[usize::from(seat.get())].life =
            self.players[usize::from(deal.table.baron.get())].life;
        self.invalidate_projections();
        action
    }
}
