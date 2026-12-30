//! An unpublished deal, then stable seats. Only a waiting pod compacts on leave.
use super::{Failure, Shown, matches::Round, standings::Results};
use crate::{StatusCode, auth, err, err_saying, lobby::Lobby};
use baylee_cards::draft::{
    DraftAction, DraftPhase, DraftProduct, DraftRoom, DraftStandings, DraftTable,
};
use baylee_draft::Draft;
use baylee_protocol::social::TableBrief;

pub(super) const PICK: u64 = 60;
pub(super) const BUILD: u64 = 600;

pub(super) struct Player {
    pub account: String,
    pub handle: String,
}

pub(super) struct Pod {
    pub id: String,
    name: String,
    /// See [`crate::door`].
    pub lock: Option<String>,
    /// Whether a guest opened it.
    pub guest: bool,
    product: DraftProduct,
    seats: usize,
    created: u64,
    pub players: Vec<Option<Player>>,
    pub draft: Draft,
    started: bool,
    deadline: Option<u64>,
    pub round: Round,
    pub results: Results,
}

impl Pod {
    pub fn new(
        host: Player,
        name: String,
        product: DraftProduct,
        seats: usize,
        draft: Draft,
        now: u64,
    ) -> Self {
        Self {
            id: auth::new_id(),
            name,
            lock: None,
            guest: false,
            product,
            seats,
            created: now,
            players: vec![Some(host)],
            draft,
            started: false,
            deadline: None,
            round: Round::new(1, seats),
            results: Results::new(seats),
        }
    }

    pub fn expired(&self, now: u64) -> bool {
        let hours = if self.started { 12 } else { 2 };
        now.saturating_sub(self.created) >= hours * 3600
    }

    pub fn open(&self) -> bool {
        !self.started && self.players.len() < self.seats
    }

    pub fn empty(&self) -> bool {
        self.players.iter().all(Option::is_none)
    }

    pub fn seat(&self, account: &str) -> Option<usize> {
        self.players
            .iter()
            .position(|p| p.as_ref().is_some_and(|p| p.account == account))
    }

    pub fn join(&mut self, player: Player) {
        self.players.push(Some(player));
    }

    pub fn leave(&mut self, seat: usize, now: u64) {
        if self.started {
            self.players[seat] = None;
            if !self.empty() {
                let step = self.draft.step();
                self.draft.replace_with_bot(seat);
                if self.draft.step() != step {
                    self.reset_clock(now);
                }
            }
        } else {
            self.players.remove(seat);
        }
    }

    pub fn start(&mut self, seat: usize, now: u64) -> Result<(), Failure> {
        if self.started || seat != 0 {
            return Err(err(
                StatusCode::CONFLICT,
                "only the waiting draft's host can deal",
            ));
        }
        self.started = true;
        for i in self.players.len()..self.seats {
            self.players.push(None);
            self.draft.replace_with_bot(i);
        }
        self.reset_clock(now);
        Ok(())
    }

    pub fn act(&mut self, seat: usize, action: DraftAction, now: u64) -> Result<(), Failure> {
        if !self.started {
            return Err(err(StatusCode::CONFLICT, "the draft has not started"));
        }
        let step = self.draft.step();
        self.draft
            .act(seat, action)
            .map_err(|why| err_saying(StatusCode::CONFLICT, why))?;
        if self.draft.step() != step {
            self.reset_clock(now);
        }
        Ok(())
    }

    /// The first observer after expiry advances the step under the same lock
    /// as a pick. If everybody disconnected, give the next pack its full time.
    pub fn tick(&mut self, now: u64) {
        if self.deadline.is_some_and(|end| now >= end) {
            self.draft.timeout();
            self.reset_clock(now);
        }
    }

    fn reset_clock(&mut self, now: u64) {
        self.deadline = match self.draft.phase() {
            DraftPhase::Picking => Some(now + PICK),
            DraftPhase::Building => Some(now + BUILD),
            DraftPhase::Complete => None,
        };
    }

    /// Empty while decks are still being made.
    pub fn standings(&self) -> DraftStandings {
        if self.draft.phase() == DraftPhase::Complete {
            self.results.table()
        } else {
            DraftStandings::default()
        }
    }

    pub fn room(&self) -> DraftRoom {
        DraftRoom {
            id: self.id.clone(),
            name: self.name.clone(),
            seats: self.seats,
            players: self
                .players
                .iter()
                .map(|p| {
                    p.as_ref()
                        .map_or_else(|| "AI".to_owned(), |p| p.handle.clone())
                })
                .collect(),
            product: Some(self.product.clone()),
            locked: self.lock.is_some(),
        }
    }

    /// The table as an administrator sees it.
    pub fn shown(&self) -> Shown {
        Shown {
            id: self.id.clone(),
            name: self.name.clone(),
            locked: self.lock.is_some(),
            started: self.started,
            created: self.created,
            opens: self.product.name.clone(),
            chairs: self.seats,
            players: self
                .players
                .iter()
                .map(|player| player.as_ref().map(|player| player.account.clone()))
                .collect(),
        }
    }

    /// The table as an invite shows it, and what it opens.
    pub fn brief(&self) -> (TableBrief, Option<String>) {
        let table = TableBrief {
            name: self.name.clone(),
            seats: self.seats as u8,
            taken: self.players.len() as u8,
            state: "waiting".to_owned(),
            locked: self.lock.is_some(),
        };
        (table, self.product.name.clone())
    }

    pub fn table(&self, seat: usize, lobby: &Lobby, now: u64) -> DraftTable {
        let rounds = Round::count(self.seats);
        let done = self.round.number > rounds;
        let paired = !done && self.draft.phase() == DraftPhase::Complete;
        let opponent = paired
            .then(|| self.round.opponent(seat))
            .filter(|&i| i < self.seats);
        let game_id = self.round.games[seat]
            .as_ref()
            .filter(|id| {
                self.players[seat].as_ref().is_some_and(|p| {
                    lobby
                        .games
                        .get(*id)
                        .is_some_and(|g| g.resumable_seat(&p.account).is_some())
                })
            })
            .cloned();
        let wait_until = opponent.and_then(|other| {
            self.players[other].as_ref()?;
            self.round.ready_until[seat].filter(|end| *end > now)
        });
        let played = self.round.games[seat].is_some();
        DraftTable {
            room: self.room(),
            host: seat == 0,
            view: self.started.then(|| self.draft.view(seat)).flatten(),
            waiting: paired
                && game_id.is_none()
                && (opponent.is_none() || played || wait_until.is_some()),
            game_id,
            seconds_left: self.deadline.or(wait_until).map(|t| t.saturating_sub(now)),
            round: self.round.number.min(rounds),
            rounds,
            opponent,
            done,
        }
    }
}
