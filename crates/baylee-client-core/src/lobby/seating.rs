//! The tables: the list and its pages, opening, joining and configuring a
//! room, the chairs, and leaving a seat.

use super::gateway_info::shown;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;
use crate::social::{Door, Key};

/// The most closed tables one list is believed. Nobody sits at more.
pub(super) const MOST_CLOSED: usize = 16;

/// The most characters of a closed table's name and of the reason that are
/// shown. The reason's is the gateway's own bound.
const CLOSED_NAME_CHARS: usize = 64;
const CLOSED_REASON_CHARS: usize = 200;

/// What a list makes of the table this player waits at
/// ([`Lobby::own_table`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum OwnTable {
    /// It is listed, or the list says nothing about it.
    Stays,
    /// It is missing for the first time, and to be asked for again.
    Missed,
    /// The host took the chair away, at the table of this name.
    Removed(String),
    /// An administrator closed it. The player was told why.
    Closed,
    /// It no longer exists, by its id.
    Gone(String),
}

impl OwnTable {
    /// Whether the player no longer waits there.
    pub(super) const fn over(&self) -> bool {
        matches!(self, Self::Removed(_) | Self::Closed | Self::Gone(_))
    }
}

impl Lobby {
    /// What the next read of the table list asks for.
    #[must_use]
    pub fn query(&self) -> GameQuery {
        GameQuery {
            q: self.awaiting.as_ref().map_or_else(
                || self.search.text().trim().to_string(),
                |h| h.game_id.clone(),
            ),
            offset: if self.awaiting.is_some() {
                0
            } else {
                self.offset
            },
            limit: PAGE,
        }
    }

    /// What the table list itself asks for when shown (including when a
    /// seated player steps away from their room to browse the lobby).
    #[must_use]
    pub fn search_query(&self) -> GameQuery {
        GameQuery {
            q: self.search.text().trim().to_string(),
            offset: self.offset,
            limit: PAGE,
        }
    }

    /// Whether a list is a part of all tables: found by a search, or one page
    /// of several.
    pub(super) fn narrowed(&self, listing: &super::GameListing) -> bool {
        !self.search.text().trim().is_empty() || listing.games.len() < listing.total
    }

    /// Asks for the current page of the table list.
    #[expect(
        clippy::unnecessary_wraps,
        reason = "every caller is an intent or an event handler answering \
                  Option<LobbyRequest>, and unwrapping this one would put a \
                  Some( at eight call sites to save it here"
    )]
    pub(super) fn list(&mut self) -> Option<LobbyRequest> {
        self.busy = true;
        self.refreshing = true;
        Some(LobbyRequest::ListGames(self.query()))
    }

    /// Asks for the ticket to a chair this player is in and holds nothing for.
    ///
    /// The authenticated seat discovery proves ownership and eligibility,
    /// excluding finished participation and unclaimed rematch reservations.
    /// It is independent of whichever public page or search is on screen.
    /// `awaiting` is a ticket we hold, `reclaimed` one we already asked for.
    ///
    /// Only from [`Screen::Table`]: the lobby is where a player is looking
    /// for their table. Somebody in the deck builder did not ask to be moved,
    /// and the sign-in screen has no account to ask with.
    ///
    /// And **never offline**, where the whole question is unaskable: a ticket
    /// that outlives the client is what this recovers, and offline the table
    /// itself dies with the process, so there is nothing on the other side to
    /// hand a chair back. The offline performer says exactly that and refuses
    /// in words — which is a red line in the corner of a lobby that has done
    /// nothing wrong, and is how this was found.
    pub(super) fn reclaim_a_seat(&mut self) -> Option<LobbyRequest> {
        if !matches!(self.screen, Screen::Table) || self.awaiting.is_some() || self.offline() {
            return None;
        }
        // A known update-restart chair wins only if the gateway still lists
        // it as resumable. Public rows cannot prove that an individual player
        // has not already conceded or lost a still-running multiplayer game.
        let eligible = |seat: &&resume::Seat| !self.reclaimed.iter().any(|id| id == &seat.game_id);
        let seat = self
            .resume_candidates
            .iter()
            .filter(eligible)
            .find(|seat| {
                self.resuming
                    .as_ref()
                    .is_some_and(|(id, _)| id == &seat.game_id)
            })
            .or_else(|| self.resume_candidates.iter().find(eligible))?;
        let game_id = seat.game_id.clone();
        self.resuming = Some((game_id.clone(), seat.playing));
        self.reclaimed.push(game_id.clone());
        self.busy = true;
        Some(LobbyRequest::TakeSeat { game_id })
    }

    /// Reads the list again for what the search box now says.
    ///
    /// From the first page: a search is a different list, and the row that
    /// was fourth in the old one is not the fourth in this one.
    pub fn search_again(&mut self) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.offset = 0;
        self.busy = true;
        self.refreshing = true;
        Some(LobbyRequest::ListGames(self.search_query()))
    }

    /// How many tables the search matched, of which [`Lobby::games`] is a page.
    #[must_use]
    pub fn total(&self) -> usize {
        self.total
    }

    /// Where the shown page starts in that list.
    #[must_use]
    pub fn offset(&self) -> usize {
        self.offset
    }

    /// Whether there is a page after this one.
    #[must_use]
    pub fn more(&self) -> bool {
        self.offset + self.games.len() < self.total
    }

    /// Steps one page forwards or back, if there is one to step onto.
    pub fn page(&mut self, forwards: bool) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let next = if forwards {
            if !self.more() {
                return None;
            }
            self.offset + PAGE
        } else {
            self.offset.checked_sub(PAGE)?
        };
        self.offset = next;
        self.list()
    }

    /// Re-reads decks and tables. Decks first: the answer chains into games.
    pub fn refresh(&mut self) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.refreshing = true;
        Some(LobbyRequest::ListDecks)
    }

    /// Whether the request in flight only re-reads the deck and table
    /// lists the screen already shows: a refresh, a search, a page, and the
    /// chain of list reads they set off (the hosted models a host's room
    /// asks for among them).
    ///
    /// The shell answers this one with a quiet mark on the list rather than
    /// the loading veil (§10 #7 of the shell design): a veil over a list the
    /// player is reading, every time it is re-read, is a flicker.
    #[must_use]
    pub fn refreshing(&self) -> bool {
        self.busy && self.refreshing
    }

    /// Opens a new table with the selected deck.
    pub fn host(&mut self, mode: GameMode) -> Option<LobbyRequest> {
        self.open_room(mode, 2, String::new())
    }

    /// Opens a table of a chosen size, under a chosen name, locked with
    /// whatever is in the room password box.
    pub fn open_room(
        &mut self,
        mode: GameMode,
        chairs: usize,
        name: String,
    ) -> Option<LobbyRequest> {
        let password = self.room_password.text().to_string();
        self.open_locked_room(mode, chairs, name, password)
    }

    /// Opens a table with an explicit password, for a caller that has one
    /// that did not come from the box.
    pub fn open_locked_room(
        &mut self,
        mode: GameMode,
        chairs: usize,
        name: String,
        password: String,
    ) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        if self.health.no_agents {
            self.refuse(Phrase::NoNewGames);
            return None;
        }
        let deck_id = self
            .selected()
            .and_then(|at| self.decks.get(at))
            .map_or_default(|d| d.id.clone());
        if mode == GameMode::Ai && deck_id.is_empty() {
            self.refuse(Phrase::PickADeckFirst);
            return None;
        }
        self.busy = true;
        self.room_password.clear();
        self.key_asked = Key::of(&password);
        self.asked_for = Some(mode);
        self.note(Phrase::OpeningTable);
        Some(LobbyRequest::CreateGame {
            deck_id,
            mode,
            chairs: chairs.clamp(MIN_CHAIRS, MAX_CHAIRS),
            name,
            password,
            clock: None,
            ai: None,
            spectators: true,
        })
    }

    /// Sits down at somebody else's table with the selected deck.
    pub fn join(&mut self, game_id: &str) -> Option<LobbyRequest> {
        self.join_seat(game_id, None)
    }

    /// Sits down in a named chair, sending whatever is in the room password
    /// box — which a room that is not locked simply ignores.
    pub fn join_seat(&mut self, game_id: &str, seat: Option<u32>) -> Option<LobbyRequest> {
        self.join_with(game_id, seat, Door::Open)
    }

    /// Sits down at a friend's table their invite named (the beta.8 social
    /// design §11.7): the selected deck, the first free chair, and what the
    /// invite brought in the place of a typed password.
    pub fn join_invited(&mut self, game_id: &str, door: Door) -> Option<LobbyRequest> {
        self.join_with(game_id, None, door)
    }

    /// The password of the table `game_id`, when this player set or typed it.
    #[must_use]
    pub fn key_of(&self, game_id: &str) -> Option<&Key> {
        self.key
            .as_ref()
            .filter(|(id, _)| id == game_id)
            .map(|(_, key)| key)
    }

    fn join_with(&mut self, game_id: &str, seat: Option<u32>, door: Door) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let deck_id = self
            .selected()
            .and_then(|at| self.decks.get(at))
            .map_or_default(|d| d.id.clone());
        // What a friend's invite brought stands in for the box, and only what was
        // typed is known here afterwards.
        self.key_asked = None;
        let (password, invite) = match door {
            Door::Invite(invite) => (String::new(), Some(invite)),
            Door::Key(key) => (key.password().to_owned(), None),
            Door::Open | Door::Ask(_) => {
                let typed = self.room_password.text().to_string();
                self.key_asked = Key::of(&typed);
                (typed, None)
            }
        };
        self.room_password.clear();
        self.busy = true;
        // A table only starts once every chair is ready and the host says go,
        // so sitting down does not begin the game — the seat screen waits
        // either way.
        self.asked_for = None;
        self.note(Phrase::SittingDown);
        Some(LobbyRequest::JoinGame {
            game_id: game_id.to_string(),
            deck_id,
            seat,
            password,
            invite,
        })
    }

    /// Asks for a chair at the next table.
    ///
    /// `game_id` is either end of the pair — the game that just ended, or the
    /// room opened from it — because the two people pressing this are looking
    /// at different screens and the gateway answers both with the same ticket.
    ///
    /// [`Lobby::asked_for`] is cleared for the reason [`Lobby::join_seat`]
    /// clears it: what comes back is a seat at a table that may not have
    /// started, and the open-table veil is a different screen from the seat
    /// one.
    pub fn rematch(&mut self, game_id: &str) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.asked_for = None;
        self.note(Phrase::PlayingAgain);
        Some(LobbyRequest::Rematch {
            game_id: game_id.to_string(),
        })
    }

    /// Remembers that the player pressed *play again* on a finished game.
    ///
    /// Nothing goes out yet; see the field of the same name.
    pub fn want_rematch(&mut self, game_id: impl Into<String>) {
        self.rematch_wanted = Some(game_id.into());
    }

    /// The game a press is still waiting to be spent on, if there is one.
    #[must_use]
    pub fn rematch_wanted(&self) -> Option<&str> {
        self.rematch_wanted.as_deref()
    }

    /// The request that press turned into, once the shell has left the table.
    pub fn take_rematch(&mut self) -> Option<LobbyRequest> {
        let game_id = self.rematch_wanted.take()?;
        self.rematch(&game_id)
    }

    /// Sends a host edit; room authority is checked again by the gateway.
    pub fn configure_room(
        &mut self,
        game_id: &str,
        update: baylee_core::preset::RoomUpdate,
    ) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::ConfigureRoom {
            game_id: game_id.to_string(),
            update,
        })
    }

    /// The host picks what the room holds a deck to; the gateway checks that
    /// it is the host's to pick.
    pub fn choose_room_list(
        &mut self,
        game_id: &str,
        list_id: Option<String>,
    ) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::ChooseRoomList {
            game_id: game_id.to_string(),
            list_id,
        })
    }

    /// Why a table's list last turned a deck away.
    #[must_use]
    pub const fn refusal(&self) -> Option<&baylee_cardtext::DeckRefusal> {
        self.refusal.as_ref()
    }

    /// Puts that away.
    pub fn close_refusal(&mut self) {
        self.refusal = None;
    }

    /// Why a table's list turned a deck away, a sentence a reason, cards by
    /// the names the pool gives them where this session holds it.
    #[must_use]
    pub fn refusal_lines(&self) -> Vec<String> {
        let Some(refusal) = &self.refusal else {
            return Vec::new();
        };
        self.problem_lines(
            &refusal.problems,
            &refusal.format,
            crate::deckcheck::format_name(&refusal.list, self.lang),
        )
    }

    /// Shared warnings and private refusals name cards in the same language.
    #[must_use]
    pub fn problem_lines(
        &self,
        problems: &[baylee_cardtext::Problem],
        format: &str,
        list: &str,
    ) -> Vec<String> {
        let name = |card: u32| {
            self.builder
                .pool()
                .iter()
                .find(|row| row.index == card)
                .map_or_else(
                    || crate::deckcheck::english_name(card),
                    |row| row.name.clone(),
                )
        };
        problems
            .iter()
            .map(|problem| {
                crate::deckcheck::problem(
                    *problem,
                    crate::deckcheck::Context {
                        format,
                        list,
                        lang: self.lang,
                    },
                    &name,
                )
            })
            .collect()
    }

    /// The list of the table this player sits at, as last read.
    #[must_use]
    pub const fn room_list(&self) -> Option<&baylee_cardtext::ListBody> {
        self.room_list.as_ref()
    }

    /// Puts it away.
    pub fn close_room_list(&mut self) {
        self.room_list = None;
    }

    /// What a table's list is called, as the caller may read it.
    #[must_use]
    pub fn table_list_name(&self, list: &TableList) -> Option<String> {
        let name = list.name.as_deref()?;
        Some(if list.builtin {
            crate::deckcheck::format_name(name, self.lang).to_string()
        } else {
            name.to_string()
        })
    }

    /// Says whether this player is ready to play.
    pub fn set_ready(&mut self, game_id: &str, ready: bool) -> Option<LobbyRequest> {
        if ready
            && self.games().iter().any(|game| {
                game.id == game_id && game.setup.modes.same_deck && game.shared_deck.is_none()
            })
        {
            self.note(Phrase::RoomSharedWait);
            return None;
        }
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.note(if ready {
            Phrase::SayingReady
        } else {
            Phrase::SayingNotReady
        });
        Some(LobbyRequest::SetReady {
            game_id: game_id.to_string(),
            ready,
        })
    }

    /// Starts the room. The host's call, and only when every chair is ready.
    ///
    /// The button is hidden for anyone else and greyed until the listing says
    /// `startable`, but nothing here is a check — the gateway refuses both
    /// cases, and this is only about not offering a player a button that does
    /// nothing.
    pub fn start_room(&mut self, game_id: &str) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        if self.health.no_agents {
            self.refuse(Phrase::NoNewGames);
            return None;
        }
        self.busy = true;
        self.note(Phrase::Starting);
        Some(LobbyRequest::StartGame {
            game_id: game_id.to_string(),
        })
    }

    /// Hands the room to another chair.
    pub fn hand_over(&mut self, game_id: &str, seat: u32) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::HandingOver);
        Some(LobbyRequest::HandOver {
            game_id: game_id.to_string(),
            seat,
        })
    }

    /// Takes the chair back from `player`, who sits on `seat`. For the host,
    /// where the gateway says it can be done ([`super::GameSeat::removable`]).
    pub fn remove_player(
        &mut self,
        game_id: &str,
        seat: u32,
        player: &str,
    ) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let chairs = &self.games.iter().find(|g| g.id == game_id)?.seats;
        let chair = chairs.iter().find(|chair| chair.seat == seat)?;
        if !chair.removable || chair.player.as_deref() != Some(player) {
            return None;
        }
        self.busy = true;
        self.note(Phrase::RemovingPlayer);
        Some(LobbyRequest::RemovePlayer {
            game_id: game_id.to_string(),
            seat,
            player: player.to_string(),
        })
    }

    /// What a list says of the waiting room this player holds a ticket for:
    /// the one verdict on it, so that only one reason is ever told. An
    /// administrator's comes first, then the host's.
    ///
    /// A gateway that restarted knows nothing of its waiting rooms, and no
    /// answer ever says so: the room is only missing. One list without it may
    /// be older than the seat, so the room counts as gone when it was listed
    /// with this player in it and is then missing twice, the second time
    /// after it was asked for again.
    pub(super) fn own_table(&mut self, listing: &super::GameListing) -> OwnTable {
        let removed = self.removed_from(&listing.games);
        let missed = std::mem::take(&mut self.room_missed);
        if self.hear_of_the_closed(&listing.closed) {
            return OwnTable::Closed;
        }
        if let Some(table) = removed {
            return OwnTable::Removed(table);
        }
        let Some(id) = self.awaiting.as_ref().map(|ticket| &ticket.game_id) else {
            return OwnTable::Stays;
        };
        if listing.games.iter().any(|g| g.id == *id) {
            return OwnTable::Stays;
        }
        let known = self.games.iter().find(|g| g.id == *id);
        let waited = known.is_some_and(|g| g.state == "waiting" && g.mine().is_some());
        if !waited || self.leaving || self.narrowed(listing) {
            return OwnTable::Stays;
        }
        if missed {
            let id = id.clone();
            self.resume_candidates.retain(|seat| seat.game_id != id);
            return OwnTable::Gone(id);
        }
        self.room_missed = true;
        OwnTable::Missed
    }

    /// Says that a table no longer exists, unless the player was told already
    /// how it ended for them: by an administrator's reason, by the host's, or
    /// by this.
    pub fn say_gone(&mut self, id: &str) {
        if self.ended.as_deref() == Some(id) || self.closed.iter().any(|c| c == id) {
            return;
        }
        self.ended = Some(id.to_owned());
        self.tell_refusal(Phrase::ReturnTableGone, &[]);
    }

    /// The seat this player waited on, where a listing says that the host
    /// took it from them. A chair that is merely gone says nothing: the list
    /// may be older than the seat, and so may the word about an earlier
    /// removal, which counts once.
    pub(super) fn removed_from(&mut self, games: &[super::GameSummary]) -> Option<String> {
        let waited = &self.awaiting.as_ref()?.game_id;
        let game = games.iter().find(|game| game.id == *waited)?;
        let number = game.removed.filter(|_| game.mine().is_none())?;
        let known = self.removal.as_ref();
        if known.is_some_and(|(at, last)| at == waited && *last >= number) {
            return None;
        }
        self.removal = Some((waited.clone(), number));
        self.ended = Some(waited.clone());
        // Asking for the chair again would only be refused.
        self.resume_candidates
            .retain(|seat| seat.game_id != *waited);
        Some(super::strips::table_name(game, self.lang()))
    }

    /// Gives up the chair at a table that a list says an administrator closed,
    /// and answers whether it had one. Each table is told of once, whether or
    /// not it is the one waited at: a draft is none, and neither is a room this
    /// client had already left.
    ///
    /// The gateway may be anybody's, so no more than the newest
    /// [`MOST_CLOSED`] are heard of, and what they say is cut as every text of
    /// a gateway's is.
    pub(super) fn hear_of_the_closed(&mut self, closed: &[super::ClosedTable]) -> bool {
        let closed = &closed[closed.len().saturating_sub(MOST_CLOSED)..];
        let before = std::mem::take(&mut self.closed);
        for table in closed.iter().filter(|table| !before.contains(&table.id)) {
            let known = self.games.iter().find(|game| game.id == table.id);
            let name = known.map_or_else(
                || table.name.clone(),
                |game| super::strips::table_name(game, self.lang()),
            );
            let name = shown(&name, CLOSED_NAME_CHARS);
            let reason = shown(&table.reason, CLOSED_REASON_CHARS);
            self.tell_refusal(Phrase::TableClosedByAdmin, &[&name, &reason]);
        }
        self.closed = closed.iter().map(|table| table.id.clone()).collect();
        self.resume_candidates
            .retain(|seat| !self.closed.contains(&seat.game_id));
        let held = self.awaiting.as_ref().map(|chair| &chair.game_id);
        held.is_some_and(|at| self.closed.contains(at))
    }

    /// Submit a participant's proposal or a decision on the displayed proposal.
    pub fn mcp_offer(&mut self, seat: u8, command: super::McpOfferAction) -> Option<LobbyRequest> {
        if self.busy || self.offline() || self.guest() || self.token().is_none() {
            return None;
        }
        let game_id = self.awaiting.as_ref()?.game_id.clone();
        let game = self
            .games
            .iter()
            .find(|g| g.id == game_id && g.state == "waiting")?;
        let chair = game.seats.iter().find(|s| s.seat == u32::from(seat))?;
        if !game.may_reply(chair, command) {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::McpOffer {
            game_id,
            seat,
            command,
        })
    }

    /// Bind consent to the displayed arrangement even when a fresh listing
    /// arrives between pointer-down and pointer-up.
    pub fn seating(
        &mut self,
        command: baylee_protocol::seating::SeatCommand,
    ) -> Option<LobbyRequest> {
        if self.busy
            || !self.has_a_performer()
            || (self.room_dirty() && command.action != baylee_protocol::seating::SeatAction::Cancel)
        {
            return None;
        }
        let game_id = self.awaiting.as_ref()?.game_id.clone();
        let game = self
            .games
            .iter()
            .find(|g| g.id == game_id && g.state == "waiting")?;
        if game.places.as_ref()?.revision != command.revision {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::Seating { game_id, command })
    }

    /// Arranges one chair of a table this account hosts.
    ///
    /// Nothing is checked here that the gateway does not check again: the
    /// client hides what a player may not do, and the gateway is what makes
    /// it true.
    pub fn set_seat(
        &mut self,
        game_id: &str,
        seat: u32,
        kind: Option<SeatKind>,
        ai: Option<String>,
    ) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::SetSeat {
            game_id: game_id.to_string(),
            seat,
            kind,
            ai,
            deck_id: None,
            team: None,
        })
    }

    /// Moves a chair onto a side. `0` puts it back on its own.
    ///
    /// The host's, not the player's: a side is the format, and one the people
    /// at the table can change is not a format. The gateway says so again.
    pub fn seat_team(&mut self, game_id: &str, seat: u32, team: u8) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::SetSeat {
            game_id: game_id.to_string(),
            seat,
            kind: None,
            ai: None,
            deck_id: None,
            team: Some(team),
        })
    }

    /// Puts the selected deck in a chair — one's own, or an AI's.
    pub fn seat_deck(&mut self, game_id: &str, seat: u32) -> Option<LobbyRequest> {
        let deck_id = self.picked_deck()?;
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::SetSeat {
            game_id: game_id.to_string(),
            seat,
            kind: None,
            ai: None,
            deck_id: Some(deck_id),
            team: None,
        })
    }

    /// Puts the deck at `index` in a chair, picking it only when the chair
    /// is the player's own (`yours`). A deck handed to an AI chair leaves
    /// the player's pick where it was: the owner found the next game opening
    /// with the deck the house had just played.
    pub fn seat_deck_at(
        &mut self,
        game_id: &str,
        seat: u32,
        index: usize,
        yours: bool,
    ) -> Option<LobbyRequest> {
        if yours {
            self.select_deck(index);
            return self.seat_deck(game_id, seat);
        }
        if self.busy || !self.has_a_performer() {
            return None;
        }
        let deck_id = self.decks.get(index)?.id.clone();
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::SetSeat {
            game_id: game_id.to_string(),
            seat,
            kind: None,
            ai: None,
            deck_id: Some(deck_id),
            team: None,
        })
    }

    /// Gets up from a table, or closes it when this account is the host.
    pub fn leave_table(&mut self, game_id: &str) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() {
            return None;
        }
        self.busy = true;
        self.asked_for = None;
        self.key = None;
        self.leaving = true;
        self.note(Phrase::LeavingTable);
        Some(LobbyRequest::LeaveGame {
            game_id: game_id.to_string(),
        })
    }

    /// Leaves the seat screen without a seat, because the shell could not
    /// connect to the table it was handed.
    pub fn unseat_because(&mut self, phrase: Phrase, args: &[&str]) {
        let why = phrase.fill(self.lang, args);
        self.unseat(why);
    }

    /// The same, in words somebody else chose — the gateway's, usually.
    pub fn unseat(&mut self, why: impl Into<String>) {
        self.leave_the_seat(why.into(), Tone::Refusal);
    }

    /// The same movement, because the game is simply **over**.
    ///
    /// [`Tone`] is the only channel that tells a refusal from a note, so the
    /// two ways out of a seat cannot share one: every finished duel used to
    /// put its own ending in the corner of the lobby in the red reserved for
    /// "nothing more will happen until you do something about it". Nothing
    /// had gone wrong; the player had won.
    pub fn stand_up(&mut self, phrase: Phrase, args: &[&str]) {
        let why = phrase.fill(self.lang, args);
        self.leave_the_seat(why, Tone::Note);
    }

    /// The same, saying how the game ended rather than that it ended.
    ///
    /// [`Self::stand_up`] writes `Phrase::GameEnded` — "das Spiel ist
    /// vorbei" — which is true of every game ever played here and says
    /// nothing about the one just finished (#155). The verdict is not
    /// missing information: the end screen has been drawing it all along
    /// from this same `GameResult`.
    ///
    /// So it is worded here through the same [`crate::interaction::verdict`]
    /// the sheet uses, rather than by a second reader of `GameResult` that
    /// could come to disagree with it about who won. The reason is appended
    /// where there is one; [`crate::interaction::ending_reason`] answers
    /// `None` for a draw, because the only thing it could say there is the
    /// verdict again.
    ///
    /// The two are joined with a full stop and not with the em dash this
    /// repository reaches for by habit, because one of the verdicts already
    /// contains one: `Phrase::YourTeamWon` is "Team {0} gewinnt \u{2014} deins",
    /// and a dash joiner would render "Team 2 gewinnt \u{2014} deins \u{2014} Nur noch
    /// ein Team im Spiel". A full stop cannot collide with any of the five.
    ///
    /// `own` is the reading seat as the last view had it, and its
    /// [`crate::interaction::loss_lines`] follow (#83): why this seat went
    /// out, and that the house answered its last decision where it did. The
    /// other seats' reasons stay on the end screen, which has a line apiece
    /// for them; this is one line of status.
    pub fn stand_up_after(
        &mut self,
        result: &GameResult,
        seat: PlayerId,
        team: Option<u8>,
        own: Option<&baylee_view::SeatView>,
    ) {
        let verdict = crate::interaction::verdict(self.lang, result, seat, team);
        let why = crate::interaction::ending_reason(self.lang, result)
            .into_iter()
            .chain(
                own.map(|own| crate::interaction::loss_lines(self.lang, own, None))
                    .into_iter()
                    .flatten(),
            )
            .fold(verdict, |said, more| format!("{said}. {more}"));
        self.leave_the_seat(why, Tone::Note);
    }

    /// The chair asked for on the way back was refused: its row goes, and with
    /// it what offered the way, until the list says what is there now.
    pub(super) fn no_way_back(&mut self) -> Option<String> {
        let id = self.returning_to.take()?;
        self.games.retain(|g| g.id != id);
        Some(id)
    }

    /// The chairs the last listing gave this player are given up, before the
    /// next one says so: a narrowed list keeps the player's own table.
    pub(super) fn forget_own_chairs(&mut self) {
        for seat in self.games.iter_mut().flat_map(|g| &mut g.seats) {
            seat.you = false;
        }
    }

    /// What both of the above do, differing only in how it should read.
    fn leave_the_seat(&mut self, why: String, tone: Tone) {
        if matches!(self.screen, Screen::Seated(_)) {
            // A duel can outlive the listing that handed over the seat.
            self.invalidate_stats();
            self.screen = Screen::Table;
        }
        self.busy = false;
        self.refreshing = false;
        self.awaiting = None;
        self.asked_for = None;
        // A game that ended has no way back to it. One whose connection failed
        // may still be played.
        if tone == Tone::Note {
            self.forget_own_chairs();
        }
        self.write(why, tone, None);
    }
}
