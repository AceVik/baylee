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
    }
}

pub(super) fn poll(
    lobby: Res<LobbyState>,
    socket: Option<ResMut<RankedSocket>>,
    mut state: Local<Option<Read>>,
) {
    let Some(mut socket) = socket else {
        *state = None;
        return;
    };
    if state.as_ref().is_some_and(|read| {
        read.pending.is_none()
            && read.due.is_none()
            && read.key == Read::key(&socket)
            && read.owner.is_active()
    }) {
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
        *state = None;
        return;
    };
    if state
        .as_ref()
        .is_none_or(|read| read.key != Read::key(&socket) || !read.owner.same_session(&owner))
    {
        *state = Some(Read::new(owner, &socket));
    }
    let Some(read) = state.as_mut() else { return };
    let now = Instant::now();
    if let Some(pending) = &read.pending {
        let result = match pending.try_recv() {
            Ok(value) => value,
            Err(TryRecvError::Disconnected) => Err(Error::Unavailable),
            Err(TryRecvError::Empty) => return,
        };
        read.pending = None;
        match result {
            Ok(pair) => {
                read.published |= read.publishing;
                if pair
                    .iter()
                    .any(|d| d.title.is_none() || d.standing.is_none())
                {
                    read.retry(now);
                }
                let decks = pair.map(|d| (d.title.is_some() || d.standing.is_some()).then_some(d));
                if socket.decks != decks {
                    socket.decks = decks;
                }
            }
            Err(Error::Busy | Error::Unavailable) => read.retry(now),
            // Switched off at Central, or a Central older than this request.
            Err(_) => {}
        }
    }
    if read.due.is_some_and(|when| now >= when) {
        read.start(&socket, now);
    }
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
