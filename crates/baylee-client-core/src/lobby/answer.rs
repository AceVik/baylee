//! What each answer from the gateway does to the lobby ([`Lobby::apply`]).

use super::seating::OwnTable;
#[allow(clippy::wildcard_imports)] // the lobby's own vocabulary
use super::*;

/// The soonest and latest a bearer is renewed, in seconds, whatever the
/// gateway says: a real one says 44 to 108. Without a floor a hostile gateway
/// could set a client spinning, and each failed round costs Central a token.
const RENEW_AT_LEAST: u64 = 15;
const RENEW_AT_MOST: u64 = 120;

impl Lobby {
    /// Feeds back the outcome of a request, and returns the next one the
    /// lobby wants made. Ending a request always clears [`Lobby::busy`] —
    /// chaining sets it again in the same breath.
    pub fn apply(&mut self, event: LobbyEvent) -> Option<LobbyRequest> {
        let next = self.answer(event);
        // A refresh stays one while its answers chain into further list
        // reads, and ends with the first answer that asks for anything else.
        if !matches!(
            next,
            Some(
                LobbyRequest::ListGames(_) | LobbyRequest::ListDecks | LobbyRequest::HostedProfiles
            )
        ) {
            self.refreshing = false;
        }
        next
    }

    /// [`Lobby::apply`] without the refresh bookkeeping.
    #[expect(
        clippy::too_many_lines,
        reason = "one arm per event, read top to bottom: splitting it would \
                  hide which events chain into another request"
    )]
    fn answer(&mut self, event: LobbyEvent) -> Option<LobbyRequest> {
        // On a timer of its own, beside whatever is in flight: it answers no
        // request, and one that got no answer says nothing of the gateway.
        let event = match event {
            LobbyEvent::BearerRenewed { token, renew_in } => {
                // A late answer for a session that has gone changes nothing.
                if let Performer::Gateway(held) = &mut self.performer {
                    *held = token;
                    // The gateway's number, so kept to what a gateway says:
                    // every renewal that fails asks Central for a token.
                    self.renew_in = Some(renew_in.clamp(RENEW_AT_LEAST, RENEW_AT_MOST) as f32);
                }
                return None;
            }
            event => event,
        };
        self.busy = false;
        // Any answer from the gateway, a refusal included, is the gateway
        // answering. Said first, so the event's own sentence can follow it.
        if self.health.unreachable && !matches!(event, LobbyEvent::GatewayLost) {
            self.health.unreachable = false;
            self.note(Phrase::GatewayBack);
        }
        if matches!(
            event,
            LobbyEvent::Left
                | LobbyEvent::Failed(_)
                | LobbyEvent::GatewayLost
                | LobbyEvent::Seated(_)
        ) {
            self.leaving = false;
        }
        let event = self.choice_answered(event)?;
        match event {
            LobbyEvent::GatewayLost => {
                self.invalidate_stats();
                self.room_saving = false;
                self.health.unreachable = true;
                self.returning_to = None;
                self.refuse(Phrase::GatewayUnreachable);
                None
            }
            LobbyEvent::Library(reply) => self.library_reply(reply),
            // Sign-up hands back no token, so the credentials that are still
            // in the form go straight into a log-in.
            LobbyEvent::Registered => {
                self.note(Phrase::AccountCreated);
                self.busy = true;
                Some(LobbyRequest::LogIn {
                    username: self.username.text().trim().to_string(),
                    password: self.password.text().to_string(),
                })
            }
            LobbyEvent::BearerRenewed { .. } | LobbyEvent::LoggedOut => None,
            LobbyEvent::LoggedIn { token, username } => {
                self.vanished = None;
                // Whoever signed in, the shell says again whether it was
                // through Central (`set_central_bound`), after this event.
                self.central_bound = false;
                self.session_serial += 1;
                self.invalidate_stats();
                self.forget_chair_decks();
                self.observations.clear();
                self.renew_in = None;
                self.performer = Performer::Gateway(token);
                self.discover_seats = true;
                self.reclaimed.clear();
                self.resume_candidates.clear();
                self.password_change = None;
                self.password.clear();
                self.password_again.clear();
                self.screen = Screen::Table;
                // Signed in with an address, the player is told the name the
                // account was given, once (#269): the address stops working
                // at the end of 2026. The field takes the name either way, so
                // the name is what this device remembers.
                let by_address = self.username.text().contains('@');
                match username {
                    Some(name) if by_address => {
                        self.write(
                            Phrase::YourUsernameIs.fill(self.lang, &[&name]),
                            Tone::Note,
                            Some((Phrase::YourUsernameIs, vec![name.clone()])),
                        );
                        self.set_field(Field::Username, &name);
                    }
                    Some(name) => {
                        self.note(Phrase::SignedIn);
                        self.set_field(Field::Username, &name);
                    }
                    None => self.note(Phrase::SignedIn),
                }
                self.busy = true;
                Some(LobbyRequest::ListDecks)
            }
            LobbyEvent::GuestIn(kept) => {
                self.enter_as_guest(kept);
                self.busy = true;
                Some(LobbyRequest::ListDecks)
            }
            LobbyEvent::HostedProfiles(profiles) => {
                self.hosted_listed_now(profiles);
                None
            }
            LobbyEvent::Decks(decks) => {
                // The selection follows its deck, not its place: the list is
                // ordered newest save first, so a save moves a deck.
                let chosen = self
                    .deck
                    .and_then(|i| self.decks.get(i))
                    .map(|d| d.id.clone());
                self.decks = decks;
                let at = |id: &str| self.decks.iter().position(|d| d.id == id);
                self.deck = self
                    .use_once_listed
                    .take()
                    .and_then(|id| at(&id))
                    .or_else(|| chosen.and_then(|id| at(&id)))
                    .or_else(|| (!self.decks.is_empty()).then_some(0));
                if self
                    .staged_delete
                    .as_ref()
                    .is_some_and(|id| !self.decks.iter().any(|d| &d.id == id))
                {
                    self.staged_delete = None;
                }
                if let Some(deck_id) = self.copied_deck.take() {
                    self.busy = true;
                    return Some(LobbyRequest::LoadDeck { deck_id });
                }
                if std::mem::take(&mut self.discover_seats) {
                    self.busy = true;
                    return Some(LobbyRequest::ListSeats);
                }
                self.list()
            }
            LobbyEvent::Seats(listing) => {
                self.resume_candidates = listing.seats;
                self.reclaim_a_seat().or_else(|| self.list())
            }
            LobbyEvent::Pool {
                cards,
                has_text,
                keeps_waiting,
            } => {
                self.builder.set_pool(cards, has_text);
                self.builder.set_refuses_waiting(!keeps_waiting);
                self.clear_status();
                None
            }
            LobbyEvent::BlockedCards(blocked) => {
                self.builder.set_blocked(blocked);
                None
            }
            LobbyEvent::PoolFacts(facts) => {
                self.builder.set_pool_facts(facts);
                None
            }
            LobbyEvent::PoolFactsUnavailable => {
                self.builder.pool_facts_unavailable();
                None
            }
            LobbyEvent::Printings {
                card,
                printings,
                from_catalog,
            } => {
                self.builder.set_printings(card, printings, from_catalog);
                None
            }
            LobbyEvent::Banlists(lists) => {
                self.builder.set_lists(lists, self.lang);
                None
            }
            LobbyEvent::Banlist(body, ListFor::Deck) => {
                self.builder.hold_to(&body);
                None
            }
            LobbyEvent::Banlist(body, ListFor::Editor) => {
                self.builder.open_list(&body);
                self.busy = true;
                Some(LobbyRequest::ListBanlists)
            }
            LobbyEvent::BanlistDeleted(id) => {
                self.builder.list_gone(&id);
                self.busy = true;
                Some(LobbyRequest::ListBanlists)
            }
            LobbyEvent::Bans(body) => {
                self.bans.read(body);
                None
            }
            LobbyEvent::RoomList(body) => {
                self.room_list = body;
                None
            }
            LobbyEvent::ChairDecks(reading) => {
                self.chair_decks_read(reading);
                None
            }
            LobbyEvent::DeckRefused(refusal) => {
                self.room_saving = false;
                self.returning_to = None;
                self.write(
                    Phrase::RefusedNote.fill(self.lang, &[&refusal.list]),
                    Tone::Refusal,
                    Some((Phrase::RefusedNote, vec![refusal.list.clone()])),
                );
                self.refusal = Some(refusal);
                None
            }
            LobbyEvent::DeckLoaded {
                id,
                name,
                cards,
                sideboard,
                commanders,
                format,
            } => {
                if self.own_list.takes(&id, &cards, &commanders) {
                    return None;
                }
                self.opening_deck = false;
                self.builder
                    .load(&id, &name, &cards, &sideboard, &commanders);
                self.builder.keep_format(&format);
                self.clear_status();
                // The pool may not have arrived yet — the rows are held by
                // name until it does, which is why loading is safe either way.
                self.needs_pool()
            }
            LobbyEvent::DeckSaved { deck_id } => {
                self.note(Phrase::DeckSaved);
                if let Some(ref id) = deck_id {
                    self.use_once_listed = Some(id.clone());
                }
                self.builder.saved(deck_id.as_deref());
                self.busy = true;
                Some(LobbyRequest::ListDecks)
            }
            LobbyEvent::DeckDeleted => {
                self.note(Phrase::DeckDeleted);
                self.busy = true;
                Some(LobbyRequest::ListDecks)
            }
            LobbyEvent::Left => {
                self.key = None;
                // The seat we were holding at that table is gone with it, so
                // nothing is being waited for any more.
                self.awaiting = None;
                self.forget_own_chairs();
                self.clear_status();
                self.list()
            }
            LobbyEvent::Moved => {
                if self.room_saving {
                    if let Some(edit) = self.room_edit.take()
                        && let Some(password) = edit.update.password
                    {
                        self.key = crate::social::Key::of(&password).map(|key| (edit.id, key));
                    }
                    self.room_saving = false;
                }
                self.list()
            }
            LobbyEvent::Games(mut listing) => {
                self.hear(
                    std::mem::take(&mut listing.announcements),
                    std::mem::take(&mut listing.lines),
                );
                let own = self.own_table(&listing);
                if own.over() {
                    self.awaiting = None;
                    self.room_edit = None;
                    self.room_saving = false;
                }
                self.keep_local_team_names(&mut listing.games);
                if let Some(edit) = &self.room_edit
                    && let Some(hand) = &self.awaiting
                    && let Some(game) = listing.games.iter().find(|g| g.id == hand.game_id)
                    && game.setup != edit.update.setup
                    && !self.room_dirty()
                {
                    self.room_edit = None;
                }
                self.health.no_agents = !listing.agents_available;
                if let Some(stats) = listing.stats {
                    self.set_stats(stats);
                }
                // A search or one page of several leaves the player's own table out,
                // and with it every way back to it. It is kept as it was last
                // listed; a table that is over goes with the next whole list,
                // or when its chair is asked for in vain.
                let kept = !own.over() && (self.narrowed(&listing) || own == OwnTable::Missed);
                let awaited = self.awaiting.as_ref().map(|h| h.game_id.as_str());
                let kept_own = self
                    .games
                    .iter()
                    .filter(|_| kept)
                    .find(|g| {
                        g.state != "over" && (Some(g.id.as_str()) == awaited || g.mine().is_some())
                    })
                    .filter(|own| !listing.games.iter().any(|g| g.id == own.id))
                    .filter(|own| !self.closed.contains(&own.id))
                    .cloned();
                let vanished = self
                    .vanished
                    .take()
                    .filter(|id| !listing.games.iter().any(|g| g.id == *id));
                self.games = listing.games;
                if let Some(own) = kept_own {
                    self.games.insert(0, own);
                }
                self.total = listing.total;
                // Only the authenticated listing can move our existing
                // grant. A skipped waiting frame may already say playing.
                if let Some(ticket) = &mut self.awaiting
                    && let Some(game) = self.games.iter().find(|g| g.id == ticket.game_id)
                    && let Some(seat) = game.my_seat()
                    && seat < 8
                {
                    ticket.seat = seat;
                }
                self.sync_room_edit();
                self.offset = listing.offset;
                // A seat becomes usable when its table starts playing, which
                // is a different moment from being given the seat — see
                // [`LobbyEvent::Seated`] below. This is the one place that
                // knows the difference, because the listing is what carries
                // the table's state.
                let started = self.awaiting.as_ref().is_some_and(|h| {
                    self.games
                        .iter()
                        .any(|g| g.id == h.game_id && g.state == "playing")
                });
                if started && let Some(handover) = self.awaiting.take() {
                    self.note(Phrase::TakingTheSeat);
                    self.screen = Screen::Seated(handover);
                }
                // The list so far was the one table's.
                if let Some(id) = vanished {
                    self.say_gone(&id);
                }
                match own {
                    OwnTable::Stays => {}
                    OwnTable::Missed | OwnTable::Closed => return self.list(),
                    OwnTable::Removed(table) => {
                        self.tell_refusal(Phrase::RemovedFromTable, &[&table]);
                        return self.list();
                    }
                    OwnTable::Gone(id) => {
                        self.say_gone(&id);
                        return self.list();
                    }
                }
                // Tables close while somebody is reading page three of them.
                // A page past the end of the list is an empty screen with a
                // Back button, which is a worse answer than the first page.
                if self.offset > 0 && self.offset >= self.total {
                    self.offset = 0;
                    return self.list();
                }
                // If discovery found multiple chairs, another may be tried
                // after a stale one was refused. Public ownership alone is
                // insufficient: an eliminated player still owns that chair.
                // A host's room offers the gateway's models from the start
                // (D5): the list is asked as the room opens, behind what a
                // seat needs first.
                self.reclaim_a_seat()
                    .or_else(|| self.awaiting.is_some().then(|| self.needs_pool()).flatten())
                    .or_else(|| self.hosted_for_room())
            }
            LobbyEvent::ChallengeSeated { seat, .. } | LobbyEvent::TowerSeated { seat, .. } => {
                self.enter_challenge(seat);
                None
            }
            LobbyEvent::Seated(handover) => {
                self.returning_to = None;
                self.ended = None;
                match self.key_asked.take() {
                    Some(key) => self.key = Some((handover.game_id.clone(), key)),
                    None => self.key = self.key.take().filter(|(id, _)| *id == handover.game_id),
                }
                // **A seat is not a game**, and this used to ask only whether
                // the seat was one we had *opened*: `!= Some(Open)` put a
                // table against the house and a room somebody else is
                // hosting in the same branch and sent both straight to the
                // duel. For the house that is right — `mode: "ai"` orders an
                // engine before it answers. For a room it is not: a room
                // starts on two statements by two people (this seat's own
                // `ready`, then the host's `start`), so a player who sat down
                // at one was shown a duel with no game behind it — the sky,
                // two seat mats and nothing else — and no way back to the
                // lobby to give the `ready` it was waiting for. The owner
                // found it by sitting down at a table I was hosting.
                //
                // `join_seat` has said the right thing in a comment the whole
                // time ("sitting down does not begin the game — the seat
                // screen waits either way") and then cleared `asked_for`,
                // which is what put it in the branch that does not wait.
                match self.asked_for.take() {
                    // The house is already at the table.
                    Some(GameMode::Ai) => {
                        self.note(Phrase::TakingTheSeat);
                        self.screen = Screen::Seated(handover);
                        None
                    }
                    // Ours, and empty. Offline nobody is coming — every other
                    // chair is the house already — so what the table waits
                    // for is the player arranging it, and saying "waiting for
                    // an opponent" there would be a sentence about a person
                    // who does not exist.
                    Some(GameMode::Open) => {
                        self.note(if self.offline() {
                            Phrase::TableOpenHouse
                        } else {
                            Phrase::TableOpen
                        });
                        self.awaiting = Some(handover);
                        self.list()
                    }
                    // Somebody else's room, a rematch, or a chair handed back
                    // to a client that restarted. The first two are seats at
                    // a table that has not started, and the player's next
                    // move is in the lobby rather than at the table.
                    //
                    // The third is not: a ticket for a game that is **already
                    // playing** has a game behind it right now, so there is
                    // nothing to wait for and telling that player to go and
                    // press Bereit would be advice about a button that is no
                    // longer there. The listing we are holding is what knows
                    // the difference, and it is fresh — asking for the ticket
                    // is what it answered.
                    None => {
                        // A restart knows which it left: a table or a room.
                        let resumed = self
                            .resuming
                            .take_if(|(id, _)| *id == handover.game_id)
                            .map(|(_, playing)| playing);
                        let live = resumed.unwrap_or_else(|| {
                            self.games
                                .iter()
                                .any(|g| g.id == handover.game_id && g.state == "playing")
                        });
                        if live {
                            self.note(Phrase::TakingTheSeat);
                            self.screen = Screen::Seated(handover);
                            None
                        } else {
                            self.note(Phrase::YouAreSeated);
                            self.awaiting = Some(handover);
                            self.list()
                        }
                    }
                }
            }
            LobbyEvent::AccountDeleted => {
                if self.guest() {
                    self.kept_guest = None;
                }
                self.forget_the_session();
                self.note(Phrase::AccountDeleted);
                None
            }
            LobbyEvent::PasswordChangeNeeded => {
                // The admin's password proved the account; it is kept to
                // send beside the player's own, and the boxes are for that.
                self.password_change = Some(self.password.text().to_string());
                self.password.clear();
                self.password_again.clear();
                self.guest_face = false;
                self.screen = Screen::SignIn { registering: false };
                // The face says why itself (`Phrase::PasswordWasReset`).
                self.clear_status();
                self.focus_on(Field::Password);
                None
            }
            LobbyEvent::Banned { reason, until } => {
                let said = ban_sentence(self.lang, &reason, until.as_deref());
                self.password_change = None;
                // Signed out, but a guest kept here stays kept: its session
                // is the guest, and it is good again when the ban ends.
                if matches!(self.performer, Performer::Gateway(_) | Performer::Guest(_)) {
                    self.forget_the_session();
                } else {
                    self.password.clear();
                    self.password_again.clear();
                }
                self.write(said, Tone::Refusal, None);
                None
            }
            LobbyEvent::TableGone => {
                self.asked_for = None;
                if let Some(id) = self.no_way_back() {
                    self.vanished = Some(id);
                    return self.list();
                }
                self.refuse(Phrase::ReturnTableGone);
                None
            }
            LobbyEvent::Failed(why) => {
                self.own_list.gives_up();
                self.room_saving = false;
                // Nothing opened, so the next seat is not that table's, and
                // the next room this client hosts keeps its own rules.
                if self.asked_for.take().is_some() {
                    self.pending_setup = None;
                    self.pending_rules = None;
                    self.pending_sides.clear();
                }
                let returned = self.no_way_back();
                // A refused deletion leaves the session good: the refusal is
                // the confirmation's, and the typed password goes with it.
                if let Some(deletion) = self.deleting.as_mut().filter(|d| d.sent) {
                    deletion.sent = false;
                    deletion.refusal = Some(why.clone());
                    self.account_password.clear();
                }
                self.write(why, Tone::Refusal, None);
                // A deck that could not be fetched is not being edited: the
                // list it was opened from is where the player stands.
                if std::mem::take(&mut self.opening_deck) {
                    self.screen = Screen::Table;
                }
                // A failed fetch may have been the pool's; letting it be asked
                // for again costs one request and un-wedges the builder.
                self.pool_requested = self.builder.loaded();
                returned.and_then(|_| self.list())
            }
        }
    }
}
