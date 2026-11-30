//! Resolve private opponent names only on the participant's Central worker.
//! A detached worker can finish into its own mailbox but never a new match.
//!
//! An AI opponent wears its badge from the table's first frame: the
//! assignment already said it, so the reader seeds it at once
//! ([`seeded`]), and Central's list of participants confirms it.
use super::{LobbyState, native::RankedSocket};
use crate::{
    Duel, DuelPhase, InstalledHost,
    lobby::{central::Handle, ranked_profile::valid_handle},
    participant_names::{Badges, Roster},
};
use baylee_account::{
    Error,
    ranked::{
        Id,
        replica::{SeatRequest, SeatResponse},
    },
};
use bevy::prelude::*;
use std::{
    sync::mpsc::{self, Receiver, TryRecvError},
    time::{Duration, Instant},
};

type Seats = [Option<String>; 2];

#[derive(Default)]
pub(super) struct Reader {
    context: Option<(Handle, Id, Id)>,
    pending: Option<Receiver<Result<(Seats, Badges), Error>>>,
    next: Option<Instant>,
}

/// The badges a socket's assignment named before Central's list answers:
/// the opponent's, at the seat that is not this player's.
fn seeded(socket: &RankedSocket) -> Badges {
    let mut ai: Badges = [None, None];
    if let Some(badge) = &socket.opponent_ai
        && socket.seat < 2
    {
        ai[usize::from(1 - socket.seat)] = Some(badge.clone());
    }
    ai
}

/// What Central's list says, with nothing on this player's own seat: a
/// person reading their own table is never drawn as an AI.
fn own_seat_cleared(mut ai: Badges, seat: u8) -> Badges {
    if let Some(own) = ai.get_mut(usize::from(seat)) {
        *own = None;
    }
    ai
}

impl Reader {
    fn owns_finished(&self, lobby: &LobbyState, duel: &Duel) -> bool {
        self.context.as_ref().is_some_and(|(previous, _, game)| {
            !duel.watching
                && duel.replay.is_none()
                && duel.statics.as_ref().is_some_and(|raw| {
                    uuid::Uuid::parse_str(&raw.game_id).is_ok_and(|id| id.as_bytes() == game)
                })
                && lobby
                    .central_handle()
                    .is_some_and(|current| current.is_active() && current.same_session(previous))
        })
    }

    fn bind(&mut self, handle: &Handle, socket: &RankedSocket) -> bool {
        if self.context.as_ref().is_some_and(|(owner, matched, game)| {
            owner.same_session(handle) && *matched == socket.match_id && *game == socket.game_id
        }) {
            return false;
        }
        self.context = Some((handle.clone(), socket.match_id, socket.game_id));
        self.pending = None;
        self.next = Some(Instant::now());
        true
    }

    fn start(&mut self, handle: &Handle, id: Id) {
        let (send, recv) = mpsc::sync_channel(1);
        if handle.submit(move |account| {
            let result = account
                .replica(SeatRequest::Participants { match_id: id })
                .and_then(|answer| match answer {
                    SeatResponse::Participants {
                        match_id,
                        seats,
                        ai,
                    } if match_id == id
                        && seats.iter().flatten().all(|name| valid_handle(name)) =>
                    {
                        Ok((seats, ai))
                    }
                    _ => Err(Error::Rejected),
                });
            let _ = send.send(result);
        }) {
            self.pending = Some(recv);
            self.next = None;
        } else {
            self.next = Some(Instant::now() + Duration::from_secs(5));
        }
    }
}

pub(super) fn poll(
    mut reader: Local<Reader>,
    lobby: Res<LobbyState>,
    socket: Option<Res<RankedSocket>>,
    host: Option<Res<InstalledHost>>,
    phase: Option<Res<State<DuelPhase>>>,
    mut duel: Option<ResMut<Duel>>,
) {
    let Some(duel) = duel.as_mut() else {
        return;
    };
    let target = socket
        .as_deref()
        .filter(|s| {
            !duel.watching
                && duel.replay.is_none()
                && host
                    .as_ref()
                    .is_some_and(|h| !h.0.watching() && h.0.replay().is_none())
                && duel.statics.as_ref().is_some_and(|raw| {
                    uuid::Uuid::parse_str(&raw.game_id).is_ok_and(|id| id.as_bytes() == &s.game_id)
                })
        })
        .and_then(|s| {
            lobby
                .central_handle()
                .filter(Handle::is_active)
                .map(|h| (s, h))
        });
    let Some((socket, owner)) = target else {
        // The result screen releases the transport as soon as the duel ends.
        // Keep an already resolved roster for that player's own result screen.
        if socket.is_none()
            && phase.is_some_and(|phase| *phase.get() == DuelPhase::Finished)
            && reader.owns_finished(&lobby, duel)
        {
            return;
        }
        if reader.context.is_some() {
            *reader = Reader::default();
            duel.participant_labels(None);
        }
        return;
    };
    let game = uuid::Uuid::from_bytes(socket.game_id).to_string();
    if reader.bind(&owner, socket) {
        let ai = seeded(socket);
        duel.participant_labels(ai.iter().any(Option::is_some).then(|| Roster {
            game: game.clone(),
            handles: [None, None],
            ai,
        }));
    }
    if let Some(pending) = &reader.pending {
        let result = match pending.try_recv() {
            Ok(result) => result,
            Err(TryRecvError::Empty) => return,
            Err(TryRecvError::Disconnected) => Err(Error::Unavailable),
        };
        reader.pending = None;
        match result {
            Ok((seats, ai))
                if seats.iter().any(Option::is_some) || ai.iter().any(Option::is_some) =>
            {
                duel.participant_labels(Some(Roster {
                    game,
                    handles: seats,
                    ai: own_seat_cleared(ai, socket.seat),
                }));
            }
            Err(Error::Busy | Error::Unavailable) => {
                reader.next = Some(Instant::now() + Duration::from_secs(10));
            }
            _ => {}
        }
    }
    if reader.next.is_some_and(|due| due <= Instant::now()) {
        reader.start(&owner, socket.match_id);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::ai::{AiBadge, AiKind};

    fn socket(seat: u8, opponent_ai: Option<AiBadge>) -> RankedSocket {
        RankedSocket {
            generation: 1,
            look: None,
            match_id: *uuid::Uuid::now_v7().as_bytes(),
            game_id: *uuid::Uuid::now_v7().as_bytes(),
            protected: true,
            seat,
            opponent_ai,
            format: baylee_account::ranked::Format::Standard,
            arrival_deck: None,
        }
    }

    #[test]
    fn a_late_private_name_reply_cannot_cross_account_or_ranked_game() {
        let (first, _jobs_a) = Handle::queued_for_test();
        let (second, _jobs_b) = Handle::queued_for_test();
        let mut socket = socket(0, None);
        let mut reader = Reader::default();
        assert!(reader.bind(&first, &socket));
        let (send, recv) = mpsc::sync_channel(1);
        reader.pending = Some(recv);
        assert!(!reader.bind(&first, &socket));
        assert!(reader.bind(&second, &socket));
        assert!(send.send(Ok(([None, None], [None, None]))).is_err());
        let (send, recv) = mpsc::sync_channel(1);
        reader.pending = Some(recv);
        socket.match_id = *uuid::Uuid::now_v7().as_bytes();
        assert!(reader.bind(&second, &socket));
        assert!(send.send(Ok(([None, None], [None, None]))).is_err());
    }

    #[test]
    fn the_assignment_seeds_the_opponents_badge_and_never_the_readers_own() {
        let house = AiBadge {
            kind: AiKind::House,
            label: "Haus-KI · Expert".into(),
        };
        assert_eq!(
            seeded(&socket(0, Some(house.clone()))),
            [None, Some(house.clone())]
        );
        assert_eq!(
            seeded(&socket(1, Some(house.clone()))),
            [Some(house.clone()), None]
        );
        assert_eq!(seeded(&socket(0, None)), [None, None]);
        assert_eq!(seeded(&socket(7, Some(house.clone()))), [None, None]);
        // A list that named this player an AI is not believed for them.
        assert_eq!(
            own_seat_cleared([Some(house.clone()), Some(house.clone())], 0),
            [None, Some(house)]
        );
    }
}
