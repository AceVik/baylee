//! A match-scoped caption and exact deck record, independent of admission,
//! the player's shelf and the best-deck entry on their public profile.
//! The account asks Central without a title before it ever sends one
//! (`Account::ranked_table_decks`); a Central that has this switched off, or
//! is too old for it, leaves the captions empty and nothing is said of it.
use super::{Format, LobbyState, SeatDeck, api, native::RankedSocket};
use crate::lobby::central::Handle;
use api::replica::valid_table_title;
use baylee_account::{Error, RankedTableDecks};
use bevy::prelude::*;
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    time::Duration,
};
use web_time::Instant;

type Pair = [SeatDeck; 2];

/// The waits between two reads of one match. Central shows the other seat's
/// deck once the game has started, which follows within seconds or, when
/// that player is slow to arrive, later. A new deck can also legitimately
/// have no record, so the asking ends and never runs throughout the game.
const RETRIES: [u64; 6] = [1, 4, 12, 20, 40, 80];

/// One mailbox per authenticated session and match. On reconnect even the
/// same account can acquire a different socket generation.
pub(super) struct Read {
    owner: Handle,
    key: (api::Id, api::Id, u64, u8, Format),
    pending: Option<Receiver<Result<RankedTableDecks, Error>>>,
    due: Option<Instant>,
    attempts: u8,
    /// Central has taken or refused the title: it is sent no more.
    published: bool,
}

/// A later reply can know more, and never less, than an earlier one.
fn known(pair: Pair, before: &[Option<SeatDeck>; 2]) -> [Option<SeatDeck>; 2] {
    let mut before = before.iter();
    pair.map(|deck| {
        let old = before.next().cloned().flatten().unwrap_or_default();
        let deck = SeatDeck {
            title: deck.title.or(old.title),
            standing: deck.standing.or(old.standing),
        };
        (deck != SeatDeck::default()).then_some(deck)
    })
}

impl Read {
    fn new(owner: Handle, socket: &RankedSocket) -> Self {
        Self {
            owner,
            key: Self::key(socket),
            pending: None,
            due: Some(Instant::now()),
            attempts: 0,
            published: false,
        }
    }

    fn key(s: &RankedSocket) -> (api::Id, api::Id, u64, u8, Format) {
        (s.match_id, s.game_id, s.generation, s.seat, s.format)
    }

    fn retry(&mut self, now: Instant) {
        self.due = RETRIES
            .get(usize::from(self.attempts).wrapping_sub(1))
            .map(|&wait| now + Duration::from_secs(wait));
    }

    fn start(&mut self, socket: &RankedSocket, now: Instant) {
        let id = socket.match_id;
        let title = socket
            .arrival_deck
            .as_ref()
            .map(|deck| deck.name.trim())
            .filter(|name| !self.published && valid_table_title(name))
            .map(str::to_owned);
        let (send, receive) = mpsc::sync_channel(1);
        self.attempts += 1;
        self.due = None;
        if self.owner.submit(async move |account| {
            let _ = send.send(account.ranked_table_decks(id, title).await);
        }) {
            self.pending = Some(receive);
        } else {
            self.retry(now);
        }
    }
}

/// A new seat ticket can replace the socket without changing the generation.
/// The corresponding read may already have completed all its retries.
pub(super) fn restore(new: &mut RankedSocket, previous: &RankedSocket) {
    if Read::key(previous) == Read::key(new) {
        new.decks.clone_from(&previous.decks);
        new.decks_heard = previous.decks_heard;
    }
}

/// The reads of one match, and what this session learnt at the last one.
#[derive(Default)]
pub(super) struct Reader {
    read: Option<Read>,
    /// The session whose Central refused the question. The next match still
    /// asks it once, only nobody waits for the answer.
    refused: Option<Handle>,
}

impl Reader {
    fn settled(&self, socket: &RankedSocket) -> bool {
        self.read.as_ref().is_some_and(|read| {
            read.pending.is_none()
                && read.due.is_none()
                && read.key == Read::key(socket)
                && read.owner.is_active()
        })
    }

    fn advance(&mut self, owner: Handle, mut socket: Mut<RankedSocket>, now: Instant) {
        if self
            .read
            .as_ref()
            .is_none_or(|read| read.key != Read::key(&socket) || !read.owner.same_session(&owner))
        {
            let refused = self.refused.as_ref();
            if !socket.decks_heard && refused.is_some_and(|by| by.same_session(&owner)) {
                socket.decks_heard = true;
            }
            self.read = Some(Read::new(owner, &socket));
        }
        let Some(read) = self.read.as_mut() else {
            return;
        };
        if let Some(pending) = &read.pending {
            let result = match pending.try_recv() {
                Ok(value) => value,
                Err(TryRecvError::Disconnected) => Err(Error::Unavailable),
                Err(TryRecvError::Empty) => return,
            };
            read.pending = None;
            if !socket.decks_heard {
                socket.decks_heard = true;
            }
            match result {
                // The SDK validates the match, the titles, the exact deck
                // track and the record arithmetic. This consumer
                // additionally knows which format the socket is playing.
                Ok(reply) if reply.format == socket.format => {
                    self.refused = None;
                    read.published |= reply.title_settled;
                    let decks = known(reply.decks, &socket.decks);
                    let whole = |deck: &Option<SeatDeck>| {
                        deck.as_ref()
                            .is_some_and(|d| d.title.is_some() && d.standing.is_some())
                    };
                    if !decks.iter().all(whole) {
                        read.retry(now);
                    }
                    if socket.decks != decks {
                        socket.decks = decks;
                    }
                }
                Ok(_) => {}
                Err(Error::Busy | Error::Unavailable) => read.retry(now),
                // Switched off at Central, or a Central older than this request.
                Err(_) => self.refused = Some(read.owner.clone()),
            }
        }
        if read.due.is_some_and(|when| now >= when) {
            read.start(&socket, now);
        }
    }
}

pub(super) fn poll(
    lobby: Res<LobbyState>,
    socket: Option<ResMut<RankedSocket>>,
    mut reader: Local<Reader>,
) {
    let Some(mut socket) = socket else {
        reader.read = None;
        return;
    };
    if reader.settled(&socket) {
        return;
    }
    let worker = &lobby.ranked_net;
    let Some(owner) = lobby.central_handle().filter(|h| {
        h.is_active()
            && worker.belongs_to(h)
            && worker.played == Some(socket.match_id)
            && matches!(&worker.queue, api::QueueState::Assigned {assignment, ..}
                if assignment.match_id == socket.match_id
                && assignment.format == socket.format
                && assignment.seat == socket.seat
                && Some(assignment.account) == h.public_id)
    }) else {
        reader.read = None;
        return;
    };
    reader.advance(owner, socket.reborrow(), Instant::now());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reticket_retains_both_titles_only_for_the_identical_binding() {
        let mut previous = RankedSocket::for_test();
        previous.decks = ["Fjord", "Ridge"].map(|name| {
            Some(SeatDeck {
                title: Some(name.into()),
                standing: None,
            })
        });
        let mut next = RankedSocket::for_test();
        next.match_id = previous.match_id;
        restore(&mut next, &previous);
        assert_eq!(next.decks, [None, None]);
        next.game_id = previous.game_id;
        next.seat = 1;
        restore(&mut next, &previous);
        assert_eq!(next.decks, [None, None]);
        next.seat = previous.seat;
        restore(&mut next, &previous);
        assert_eq!(next.decks, previous.decks);
    }

    fn reply(format: Format, decks: Pair) -> RankedTableDecks {
        RankedTableDecks {
            format,
            decks,
            title_settled: true,
        }
    }

    fn titled(title: &str) -> SeatDeck {
        SeatDeck {
            title: Some(title.into()),
            standing: None,
        }
    }

    /// One match of `owner`'s at a table of its own.
    struct Table {
        world: World,
        owner: Handle,
        now: Instant,
    }

    impl Table {
        fn new(owner: &Handle) -> Self {
            let mut world = World::new();
            world.insert_resource(RankedSocket::for_test());
            Self {
                world,
                owner: owner.clone(),
                now: Instant::now() + Duration::from_mins(1),
            }
        }

        fn advance(&mut self, reader: &mut Reader) -> bool {
            let socket = self.world.resource_mut::<RankedSocket>();
            reader.advance(self.owner.clone(), socket, self.now);
            self.world.resource::<RankedSocket>().decks_heard
        }

        /// Central's word on the read in flight.
        fn hear(&mut self, reader: &mut Reader, result: Result<Pair, Error>) -> bool {
            let result = result.map(|decks| reply(Format::Standard, decks));
            let (send, receive) = mpsc::sync_channel(1);
            reader.read.as_mut().unwrap().pending = Some(receive);
            send.send(result).unwrap();
            self.advance(reader)
        }
    }

    #[test]
    fn a_refusal_ends_the_asking_for_a_match_and_spares_the_next_one_the_wait() {
        let (owner, jobs) = Handle::queued_for_test();
        let mut reader = Reader::default();
        let mut table = Table::new(&owner);
        assert!(!table.advance(&mut reader), "nothing is known yet");
        assert!(jobs.try_recv().is_ok());
        assert!(table.hear(&mut reader, Err(Error::Rejected)));
        assert!(reader.settled(table.world.resource()));
        assert_eq!(table.world.resource::<RankedSocket>().decks, [None, None]);
        assert!(jobs.try_recv().is_err());
        // The same session's next match asks once more and waits for nothing.
        let mut table = Table::new(&owner);
        assert!(table.advance(&mut reader));
        assert!(jobs.try_recv().is_ok());
        // Another account may be signed in to another Central.
        let (other, _other_jobs) = Handle::queued_for_test();
        assert!(!Table::new(&other).advance(&mut reader));
    }

    #[test]
    fn the_other_seats_missing_title_ends_the_wait_but_not_the_asking() {
        let (owner, _jobs) = Handle::queued_for_test();
        let mut reader = Reader::default();
        let mut table = Table::new(&owner);
        table.advance(&mut reader);
        let early = [titled("Fjord"), SeatDeck::default()];
        assert!(table.hear(&mut reader, Ok(early)));
        assert!(!reader.settled(table.world.resource()), "asked again later");
        let shown = |table: &Table| table.world.resource::<RankedSocket>().decks.clone();
        assert_eq!(shown(&table), [Some(titled("Fjord")), None]);
        // The other title comes with the start of the game. What is already
        // on the cover stays there, whatever a later reply leaves out.
        assert!(table.hear(&mut reader, Ok([SeatDeck::default(), titled("Ridge")])));
        let both = [Some(titled("Fjord")), Some(titled("Ridge"))];
        assert_eq!(shown(&table), both);
        assert!(table.hear(&mut reader, Err(Error::Unavailable)));
        assert_eq!(shown(&table), both);
        // Central can be heard, so its next match is worth the wait.
        assert!(!Table::new(&owner).advance(&mut reader));
    }

    #[test]
    fn the_asking_for_a_start_that_never_comes_ends() {
        let (owner, _jobs) = Handle::queued_for_test();
        let mut reader = Reader::default();
        let mut table = Table::new(&owner);
        table.advance(&mut reader);
        let nothing = || Ok([SeatDeck::default(), SeatDeck::default()]);
        for wait in RETRIES {
            assert!(table.hear(&mut reader, nothing()));
            let due = reader.read.as_ref().unwrap().due;
            assert_eq!(due, Some(table.now + Duration::from_secs(wait)));
            table.now += Duration::from_secs(wait);
            table.advance(&mut reader);
        }
        assert!(table.hear(&mut reader, nothing()));
        assert!(reader.settled(table.world.resource()));
    }

    #[test]
    fn captions_never_cross_a_format_boundary() {
        let (owner, _jobs) = Handle::queued_for_test();
        let mut reader = Reader::default();
        let mut table = Table::new(&owner);
        table.advance(&mut reader);
        let (send, receive) = mpsc::sync_channel(1);
        reader.read.as_mut().unwrap().pending = Some(receive);
        let decks = [titled("Fjord"), titled("Ridge")];
        send.send(Ok(reply(Format::Commander, decks))).unwrap();
        table.advance(&mut reader);
        assert_eq!(table.world.resource::<RankedSocket>().decks, [None, None]);
        assert!(reader.settled(table.world.resource()));
    }
}
