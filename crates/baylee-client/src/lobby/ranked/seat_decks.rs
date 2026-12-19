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
    time::{Duration, Instant},
};

type Pair = [SeatDeck; 2];

/// One mailbox per authenticated session and match. On reconnect even the
/// same account can acquire a different socket generation.
pub(super) struct Read {
    owner: Handle,
    key: (api::Id, api::Id, u64, u8, Format),
    pending: Option<Receiver<Result<Pair, Error>>>,
    due: Option<Instant>,
    attempts: u8,
    /// The read in flight carries the title, and one that did was answered.
    publishing: bool,
    published: bool,
}

fn answer((format, decks): RankedTableDecks, expected: Format) -> Result<Pair, Error> {
    // The SDK validates the match, the titles, the exact deck track and the
    // record arithmetic. This consumer additionally knows which format the
    // socket is playing.
    if format == expected {
        Ok(decks)
    } else {
        Err(Error::Rejected)
    }
}

impl Read {
    fn new(owner: Handle, socket: &RankedSocket) -> Self {
        Self {
            owner,
            key: Self::key(socket),
            pending: None,
            due: Some(Instant::now()),
            attempts: 0,
            publishing: false,
            published: false,
        }
    }

    fn key(s: &RankedSocket) -> (api::Id, api::Id, u64, u8, Format) {
        (s.match_id, s.game_id, s.generation, s.seat, s.format)
    }

    fn retry(&mut self, now: Instant) {
        // The two clients may attach seconds apart. A new deck can also
        // legitimately have no record, so never poll throughout the game.
        self.due = match self.attempts {
            1 => Some(now + Duration::from_secs(1)),
            2 => Some(now + Duration::from_secs(4)),
            3 => Some(now + Duration::from_secs(12)),
            _ => None,
        };
    }

    fn start(&mut self, socket: &RankedSocket, now: Instant) {
        let id = socket.match_id;
        let format = socket.format;
        let title = socket
            .arrival_deck
            .as_ref()
            .map(|deck| deck.name.trim())
            .filter(|name| !self.published && valid_table_title(name))
            .map(str::to_owned);
        let publishes = title.is_some();
        let (send, receive) = mpsc::sync_channel(1);
        self.attempts += 1;
        self.due = None;
        if self.owner.submit(move |account| {
            let result = account
                .ranked_table_decks(id, title)
                .and_then(|reply| answer(reply, format));
            let _ = send.send(result);
        }) {
            self.pending = Some(receive);
            self.publishing = publishes;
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
                Ok(pair) => {
                    self.refused = None;
                    read.published |= read.publishing;
                    if pair
                        .iter()
                        .any(|d| d.title.is_none() || d.standing.is_none())
                    {
                        read.retry(now);
                    }
                    let decks =
                        pair.map(|d| (d.title.is_some() || d.standing.is_some()).then_some(d));
                    if socket.decks != decks {
                        socket.decks = decks;
                    }
                }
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
        let mine = SeatDeck {
            title: Some("Fjord".into()),
            standing: None,
        };
        assert!(table.hear(&mut reader, Ok([mine, SeatDeck::default()])));
        assert!(!reader.settled(table.world.resource()), "asked again later");
        // Central can be heard, so its next match is worth the wait.
        assert!(!Table::new(&owner).advance(&mut reader));
    }

    #[test]
    fn captions_never_cross_a_format_boundary() {
        let reply = || {
            let decks = ["Fjord", "Ridge"].map(|name| SeatDeck {
                title: Some(name.into()),
                standing: None,
            });
            (Format::Standard, decks)
        };
        assert!(answer(reply(), Format::Commander).is_err());
        let decks = answer(reply(), Format::Standard).unwrap();
        assert_eq!(decks[1].title.as_deref(), Some("Ridge"));
        assert!(decks[1].standing.is_none());
    }
}
