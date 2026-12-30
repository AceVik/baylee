//! Single-game round robin. Each pair starts independently, once, and only
//! from registered decks. A late human can skip a round but never be seated
//! without accepting that pairing.

use super::{Failure, pod::Pod};
use crate::{
    LobbyGame, LobbyState, Shared, StatusCode, auth,
    blocks::Blocks,
    clock, engine, err, err_saying,
    lobby::{Lobby, LobbySeat, SeatKind},
    routes,
};
use baylee_cards::draft::DraftPhase;
use baylee_core::preset::{HouseRules, SeatController};
use baylee_protocol::v1;

const READY: u64 = 120;
/// How long a match waits when nobody is at its table.
pub(super) const AWAY: u64 = 600;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Opponent {
    Human,
    House,
}

pub(super) struct Round {
    pub number: usize,
    pub games: Vec<Option<String>>,
    pub ready_until: Vec<Option<u64>>,
    /// Pairs whose game started, in that game's seating order.
    pub pairs: Vec<[usize; 2]>,
    first_game: Option<u64>,
}

impl Round {
    /// An odd pod rotates around one empty chair. Each player sits out once.
    pub fn count(seats: usize) -> usize {
        seats.next_multiple_of(2) - 1
    }

    pub fn new(number: usize, seats: usize) -> Self {
        Self {
            number,
            games: vec![None; seats],
            ready_until: vec![None; seats],
            pairs: Vec::new(),
            first_game: None,
        }
    }

    /// Keep chair zero fixed, rotating the remaining odd ring each round.
    /// The chair opposite zero is the axis of reflection for the rest.
    pub fn opponent(&self, seat: usize) -> usize {
        let ring = Self::count(self.games.len());
        if seat == 0 {
            self.number
        } else if seat == self.number {
            0
        } else {
            (2 * (self.number - 1) + ring - (seat - 1)) % ring + 1
        }
    }

    fn finished(&self, pod: &Pod, lobby: &Lobby, now: u64) -> bool {
        let Some(first) = self.first_game else {
            return self.number <= Self::count(self.games.len())
                && pod.draft.phase() == DraftPhase::Complete
                && pod.players.iter().enumerate().all(|(seat, player)| {
                    player.is_none() || self.opponent(seat) == self.games.len()
                });
        };
        self.games.iter().enumerate().all(|(seat, id)| match id {
            Some(id) => lobby
                .games
                .get(id)
                .is_none_or(|g| g.state == LobbyState::Over),
            // Give an absent opponent two minutes, then another two to
            // claim a game against the house. Never skip a running duel.
            None => {
                self.opponent(seat) == self.games.len()
                    || pod.players[seat].is_none()
                    || now >= first + 2 * READY
            }
        })
    }

    pub fn record(&mut self, seat: usize, id: String, now: u64) {
        let other = self.opponent(seat);
        self.games[seat] = Some(id.clone());
        self.games[other] = Some(id);
        self.ready_until[seat] = None;
        self.ready_until[other] = None;
        self.pairs.push([seat, other]);
        self.first_game.get_or_insert(now);
    }
}

impl Pod {
    pub fn advance(&mut self, lobby: &Lobby, now: u64) {
        self.abandon(lobby, now);
        while self.round.finished(self, lobby, now) {
            self.results.close(self.round.number);
            self.round = Round::new(self.round.number + 1, self.players.len());
        }
    }

    /// The match is lost for everybody who has been away from it for
    /// [`AWAY`], once nobody else is there. While a player is, the house sits
    /// in for a missing one and the game goes on to its end. With nobody at
    /// the table the engine would keep the game for a day and the round with
    /// it, so it is told that they left, which ends it.
    fn abandon(&mut self, lobby: &Lobby, now: u64) {
        for &pair in &self.round.pairs {
            let game = self.round.games[pair[0]]
                .as_ref()
                .and_then(|id| lobby.games.get(id))
                .filter(|game| game.state == LobbyState::Playing);
            let Some((game, link)) = game.and_then(|game| Some((game, game.engine.as_ref()?)))
            else {
                continue;
            };
            let person = [0, 1].map(|at| game.seats[at].kind == SeatKind::Human);
            let people = || {
                game.seats
                    .iter()
                    .filter(|chair| chair.kind == SeatKind::Human)
            };
            let gone = people().all(|chair| {
                chair
                    .away_since(game.created_at)
                    .is_some_and(|since| now >= since + AWAY)
            });
            if gone && self.results.abandoned(self.round.number, pair, person) {
                for chair in people() {
                    let left = v1::envelope::Msg::SeatDetached(v1::SeatDetached {
                        seat: chair.seat as u32,
                        left: true,
                    });
                    routes::to_engine(link, left);
                }
            }
        }
    }

    /// Note that `seat`, who asked for it, plays game `id` of this round.
    pub fn launched(&mut self, seat: usize, id: String, now: u64) {
        self.round.record(seat, id, now);
        let pair = [seat, self.round.opponent(seat)];
        self.results.started(self.round.number, pair);
    }

    /// The engine named the winners of `game`. False when it is not ours.
    pub fn ended(&mut self, game: &str, winners: &[u32]) -> bool {
        let pair = self
            .round
            .pairs
            .iter()
            .copied()
            .find(|&[first, _]| self.round.games[first].as_deref() == Some(game));
        if let Some(pair) = pair {
            self.results.ended(self.round.number, pair, winners);
        }
        pair.is_some()
    }

    pub fn confirm(
        &mut self,
        seat: usize,
        round: usize,
        now: u64,
    ) -> Result<Option<Opponent>, Failure> {
        if self.draft.phase() != DraftPhase::Complete
            || round != self.round.number
            || round > Round::count(self.players.len())
            || self.round.opponent(seat) >= self.players.len()
            || self.round.games[seat].is_some()
        {
            return Err(err(
                StatusCode::CONFLICT,
                "that draft pairing is unavailable",
            ));
        }
        let other = self.round.opponent(seat);
        if self.players[other].is_none() {
            return Ok(Some(Opponent::House));
        }
        if self.round.ready_until[other].is_some_and(|until| now < until) {
            return Ok(Some(Opponent::Human));
        }
        let until = self.round.ready_until[seat].get_or_insert(now + READY);
        Ok((now >= *until).then_some(Opponent::House))
    }

    pub fn play(
        &mut self,
        state: &Shared,
        seat: usize,
        round: usize,
        now: u64,
    ) -> Result<(), Failure> {
        let account = self.players[seat]
            .as_ref()
            .ok_or_else(super::missing)?
            .account
            .clone();
        routes::participation::account(&state.lobby.lock(), &account, None)?;
        let Some(opponent) = self.confirm(seat, round, now)? else {
            return Ok(());
        };
        routes::rooms::may_make_a_game(state, &account)?;
        let rules = clock::resolve(None, None, None, state.settings.reconnect_secs())
            .map_err(|why| err_saying(StatusCode::BAD_REQUEST, why))?;
        let game = self.game(&state.blocks, seat, opponent, rules, now)?;
        let id = game.id.clone();
        let prints = game.preset.as_ref().map_or_default(routes::table_prints);
        {
            let mut lobby = state.lobby.lock();
            for player in game.seats.iter().filter_map(|s| s.account_id.as_deref()) {
                routes::participation::account(&lobby, player, None)?;
            }
            lobby.games.insert(id.clone(), game);
        }
        if let Err(reason) = engine::start_draft_match(state, &id) {
            state.lobby.lock().games.remove(&id);
            return Err(err(
                StatusCode::SERVICE_UNAVAILABLE,
                routes::unavailable(reason),
            ));
        }
        self.launched(seat, id, now);
        state.art.warm(prints);
        state.lobby_moved();
        Ok(())
    }

    pub fn game(
        &self,
        blocks: &Blocks,
        seat: usize,
        opponent: Opponent,
        rules: HouseRules,
        now: u64,
    ) -> Result<LobbyGame, Failure> {
        let decks = self
            .draft
            .decks()
            .ok_or_else(|| err(StatusCode::CONFLICT, "draft decks incomplete"))?;
        let other = self.round.opponent(seat);
        let at = time::OffsetDateTime::now_utc();
        for index in [seat, other] {
            // Even the reason must not identify an opponent's private card.
            blocks.check_loaded(&decks[index], at).map_err(|_| {
                err(
                    StatusCode::CONFLICT,
                    "a card in this pairing is now blocked",
                )
            })?;
        }
        let mut preset =
            baylee_cards::decks::preset_for(auth::new_game_seed(), &decks[seat], &decks[other]);
        preset.house_rules = rules.clone();
        let mut seats = Vec::with_capacity(2);
        for (i, index) in [seat, other].into_iter().enumerate() {
            let mut chair = LobbySeat::open(i);
            "Draft".clone_into(&mut chair.deck_name);
            if i == 0 || opponent == Opponent::Human {
                let player = self.players[index].as_ref().ok_or_else(super::missing)?;
                chair.account_id = Some(player.account.clone());
                // Never send this capability. The account claims its own
                // fresh, session-bound token through the usual /seat route.
                chair.seat_token_hash = Some(auth::token_hash(&auth::new_token()));
                preset.seats[i].controller = SeatController::Open;
            } else {
                chair.kind = SeatKind::Ai;
                chair.ai = Some("steady".to_owned());
            }
            seats.push(chair);
        }
        preset
            .validate()
            .map_err(|_| err(StatusCode::CONFLICT, "invalid draft pairing"))?;
        let mut game = LobbyGame::playing(auth::new_id(), seats, preset, now);
        game.name = format!("Draft · {}", self.round.number);
        game.house_rules = rules;
        game.allow_spectators = false;
        let everybody = self.players.iter().flatten();
        game.pod = everybody.map(|player| player.account.clone()).collect();
        Ok(game)
    }
}
