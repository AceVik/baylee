//! Bind a frozen deck's look and local cache key only to our ordinary seat.
use crate::{
    DuelPhase,
    lobby::{Expect, LobbyState, Reply, advent_table::HomeSeat, central, http},
};
use baylee_account::advent::{self, Equipment, table};
use baylee_client_core::lobby::{LobbyEvent, LobbyRequest, Screen, SeatHandover, SeatKind};
use bevy::prelude::*;
use sha2::{Digest, Sha256};
use std::{
    sync::{Arc, Mutex, mpsc},
    time::Duration,
};
use uuid::Uuid;
use web_time::Instant;

#[derive(Clone)]
enum Destination {
    Create,
    Join(String, Option<u32>),
    Change(String, u32),
}

impl Destination {
    fn accepts(&self, seat: &SeatHandover) -> bool {
        match self {
            Self::Create => true,
            Self::Join(game, chair) => {
                seat.game_id == *game && chair.is_none_or(|n| n == seat.seat)
            }
            Self::Change(game, chair) => seat.game_id == *game && seat.seat == *chair,
        }
    }
}

/// A gateway bearer can renew in place. A new login, even with the same
/// Central worker and destination, must not inherit an older reply.
#[derive(Clone)]
pub(super) struct Session {
    account: central::Handle,
    origin: String,
    epoch: u64,
    login: u64,
}

impl Session {
    pub(super) fn new(state: &LobbyState, account: central::Handle) -> Self {
        Self {
            account,
            origin: state.gateway.clone(),
            epoch: state.gateway_epoch,
            login: state.lobby.session_serial(),
        }
    }

    pub(super) fn current(&self, state: &LobbyState) -> bool {
        self.epoch == state.gateway_epoch
            && self.origin == state.gateway
            && self.login == state.lobby.session_serial()
            && state.lobby.token().is_some()
            && state.has_central_account()
            && self.account.is_active()
            && state
                .central
                .as_ref()
                .and_then(|c| c.handle.as_ref())
                .is_some_and(|current| current.same_session(&self.account))
    }
}

#[derive(Clone)]
pub(super) struct Target {
    session: Session,
    dest: Destination,
    // SetSeat only answers "moved". Remember whether it was our own chair
    // when clicked, without retaining a second copy of the bearer.
    own_ticket: Option<[u8; 32]>,
}

fn ticket(h: &SeatHandover) -> [u8; 32] {
    Sha256::digest(h.seat_token.as_bytes()).into()
}

impl Target {
    pub(super) fn new(
        state: &LobbyState,
        account: central::Handle,
        request: &LobbyRequest,
    ) -> Option<Self> {
        let dest = match request {
            LobbyRequest::CreateGame { .. } => Destination::Create,
            LobbyRequest::JoinGame { game_id, seat, .. } => {
                Destination::Join(game_id.clone(), *seat)
            }
            LobbyRequest::SetSeat { game_id, seat, .. } => {
                Destination::Change(game_id.clone(), *seat)
            }
            _ => return None,
        };
        let own_ticket = match &dest {
            Destination::Change(..) => state.lobby.table().filter(|h| dest.accepts(h)).map(ticket),
            Destination::Create | Destination::Join(..) => None,
        };
        Some(Self {
            session: Session::new(state, account),
            dest,
            own_ticket,
        })
    }

    pub(super) fn current(&self, state: &LobbyState) -> bool {
        self.session.current(state)
    }

    pub(super) fn submitted(self, key: (Uuid, u64), look: Equipment) -> Selection {
        Selection {
            target: self,
            submitted: Some(Submitted { key, look }),
        }
    }
}

#[derive(Clone, Copy)]
struct Submitted {
    key: (Uuid, u64),
    look: Equipment,
}

#[derive(Clone)]
pub(in crate::lobby) struct Selection {
    target: Target,
    // None is an authenticated reclaim, never a deck edit.
    submitted: Option<Submitted>,
}

impl Selection {
    pub(in crate::lobby::http) fn recover(
        state: &LobbyState,
        request: &LobbyRequest,
    ) -> Option<Self> {
        let LobbyRequest::TakeSeat { game_id } = request else {
            return None;
        };
        (state.has_central_account() && state.lobby.token().is_some()).then_some(())?;
        Some(Self {
            target: Target {
                session: Session::new(state, state.central_handle()?),
                dest: Destination::Join(game_id.clone(), None),
                own_ticket: None,
            },
            submitted: None,
        })
    }

    pub(in crate::lobby) fn expects(&self) -> Expect {
        match self.target.dest {
            Destination::Change(..) => Expect::Moved,
            _ => Expect::Seat,
        }
    }

    pub(in crate::lobby) fn admit(self, state: &mut LobbyState, reply: &Reply) -> bool {
        if !self.target.current(state) {
            return false;
        }
        let seat = match (&self.target.dest, reply) {
            (Destination::Change(..), Reply::Event(LobbyEvent::Moved)) => state
                .lobby
                .table()
                .filter(|h| self.target.own_ticket == Some(ticket(h))),
            (Destination::Join(..) | Destination::Create, Reply::Event(LobbyEvent::Seated(h))) => {
                Some(h)
            }
            _ => None,
        };
        if let Some(h) = seat.filter(|h| self.target.dest.accepts(h))
            && let Some((game, chair)) = ordinary(h)
        {
            // A room may hand the same ticket back while its first start is pending.
            // Keep that locally frozen revision until it has actually been presented.
            if self.submitted.is_none()
                && let Some(old) = &state.casual_worn
                && old.game == game
                && old.chair == chair
                && old.session.current(state)
            {
                // A reissued ticket proves the seat, never which private deck
                // was played. Preserve the running look renewal's Arc identity.
                if let Ok(mut key) = old.private.lock() {
                    *key = None;
                }
                return true;
            }
            state.casual_worn = Some(Arc::new(Binding {
                session: self.target.session,
                game,
                game_text: h.game_id.clone(),
                chair,
                look: self.submitted.map(|deck| deck.look),
                private: Mutex::new(self.submitted.map(|deck| Confirmed {
                    key: deck.key,
                    ticket: ticket(h),
                })),
            }));
        }
        true
    }
}

fn ordinary(h: &SeatHandover) -> Option<(Uuid, u8)> {
    let game = Uuid::try_parse(&h.game_id).ok()?;
    let chair = u8::try_from(h.seat).ok()?;
    (!h.local
        && chair < 8
        && game.get_version_num() == 7
        && game.get_variant() == uuid::Variant::RFC4122
        && http::is_bearer(&h.seat_token))
    .then_some((game, chair))
}

pub(in crate::lobby) struct Binding {
    session: Session,
    game: Uuid,
    game_text: String,
    chair: u8,
    look: Option<Equipment>,
    private: Mutex<Option<Confirmed>>,
}

/// Lobby-thread cache lookup only. Neither the wire requests nor the
/// equipment proof contain the deck ID, revision or ticket fingerprint.
#[derive(Clone, Copy)]
struct Confirmed {
    key: (Uuid, u64),
    ticket: [u8; 32],
}

/// The immutable private deck key for the accepted selection at this exact
/// seat. A fresh roster, seat handover or player name alone is not evidence.
pub(in crate::lobby) fn confirmed_deck(state: &LobbyState) -> Option<(Uuid, u64)> {
    let binding = state.casual_worn.as_ref()?;
    let seat = binding.held(state)?;
    let confirmed = (*binding.private.try_lock().ok()?)?;
    if confirmed.ticket != ticket(seat) {
        return None;
    }
    // A duel can outlive its lobby snapshot. While waiting, only display
    // the local result once the authenticated roster confirms our seat.
    let playing = matches!(state.lobby.screen(), Screen::Seated(_));
    let roster = state
        .lobby
        .games()
        .iter()
        .find(|g| g.id == binding.game_text);
    if let Some(game) = roster.filter(|g| !g.seats.is_empty()) {
        let mut matching = game.seats.iter().filter(|s| s.you || s.seat == seat.seat);
        let mine = matching.next()?;
        if mine.seat != seat.seat
            || !mine.you
            || matching.next().is_some()
            || !mine.taken
            || mine.guest
            || mine.kind != SeatKind::Human
            || mine.deck.is_empty()
            || mine.delegated_by.is_some()
            || mine.hosted.is_some()
        {
            return None;
        }
    } else if !playing {
        return None;
    }
    Some(confirmed.key)
}

enum Step {
    Suspended,
    Ready(Instant),
    Grant {
        receive: mpsc::Receiver<Result<Option<table::Proof>, baylee_account::Error>>,
        // A queued Central operation observes its cancellation when the seat is dropped.
        _lifetime: Arc<()>,
    },
    Confirm {
        receive: mpsc::Receiver<bool>,
        wearing: bool,
    },
    Done,
}

#[derive(Default)]
pub(in crate::lobby) struct Renewal(Option<Registration>);

struct Registration {
    binding: Arc<Binding>,
    step: Step,
    confirmed: bool,
}

const RETRY: Duration = Duration::from_secs(30);
const RENEW: Duration = Duration::from_secs(300);

impl Binding {
    fn held<'a>(&self, state: &'a LobbyState) -> Option<&'a SeatHandover> {
        state.lobby.table().filter(|h| {
            !h.local
                && h.game_id == self.game_text
                && h.seat == u32::from(self.chair)
                && self.session.current(state)
        })
    }

    fn request(&self, confirmed: bool) -> table::Request {
        let origin = self.session.origin.trim_end_matches('/').to_owned();
        let game = *self.game.as_bytes();
        let seat = self.chair;
        match self.look.filter(|_| !confirmed) {
            Some(look) => table::Request::Begin {
                origin,
                game,
                seat,
                look,
            },
            None => table::Request::Resume { origin, game, seat },
        }
    }

    fn begin(&self, now: Instant, confirmed: bool) -> Step {
        let request = self.request(confirmed);
        let (send, receive) = mpsc::sync_channel(1);
        let lifetime = Arc::new(());
        let still_seated = Arc::downgrade(&lifetime);
        let session = self.session.account.clone();
        if self.session.account.submit(async move |account| {
            if still_seated.upgrade().is_none() || !session.is_active() {
                return;
            }
            let proof = match account.advent(advent::Request::Table { request }).await {
                Ok(advent::Response::Table {
                    response: table::Response::Grant { proof },
                }) => Ok(Some(proof)),
                Ok(advent::Response::Table {
                    response: table::Response::NoLook,
                }) => Ok(None),
                Err(error) => Err(error),
                _ => Err(baylee_account::Error::Rejected),
            };
            let _ = send.send(proof);
        }) {
            Step::Grant {
                receive,
                _lifetime: lifetime,
            }
        } else {
            Step::Ready(now + RETRY)
        }
    }

    fn confirm(&self, token: &str, proof: Option<table::Proof>) -> Step {
        let wearing = proof.is_some();
        let url = format!(
            "{}/games/{}/event-look",
            self.session.origin.trim_end_matches('/'),
            self.game
        );
        let request = http::bearer(
            http::json_post(&url, &serde_json::json!({"proof":proof})),
            Some(token),
        );
        let (send, receive) = mpsc::sync_channel(1);
        crate::transport::fetch_limited(request, 4096, move |response| {
            let _ = send.send(response.is_ok_and(|r| r.ok));
        });
        Step::Confirm { receive, wearing }
    }
}

/// Runs during the duel as well as in the lobby. A stale Central result is
/// dropped before a proof can be sent to a different gateway or seat.
pub(in crate::lobby) fn renew(
    mut state: ResMut<LobbyState>,
    phase: Res<State<DuelPhase>>,
    home: Option<Res<HomeSeat>>,
    mut renewal: Local<Renewal>,
) {
    let Some(binding) = state.casual_worn.as_ref() else {
        renewal.0 = None;
        return;
    };
    let Some(seat) = binding.held(&state) else {
        state.bypass_change_detection().casual_worn = None;
        renewal.0 = None;
        return;
    };
    if !matches!(phase.get(), DuelPhase::Opening | DuelPhase::Playing)
        || !home.is_some_and(|h| {
            h.matches(
                &binding.session.origin,
                binding.session.epoch,
                binding.game,
                &seat.seat_token,
            )
        })
    {
        if let Some(r) = &mut renewal.0 {
            // Forget any outstanding proof. A fresh chair must ask again. Keep the
            // knowledge that a confirmed look now belongs to Central across a reconnect.
            r.step = Step::Suspended;
        }
        return;
    }
    let now = Instant::now();
    if renewal
        .0
        .as_ref()
        .is_none_or(|r| !Arc::ptr_eq(&r.binding, binding))
    {
        renewal.0 = Some(Registration {
            binding: binding.clone(),
            step: Step::Ready(now),
            confirmed: false,
        });
    }
    let Some(r) = &mut renewal.0 else {
        return;
    };
    r.step = match &r.step {
        Step::Suspended => binding.begin(now, r.confirmed),
        Step::Ready(next) if now >= *next => binding.begin(now, r.confirmed),
        Step::Grant { receive, .. } => match receive.try_recv() {
            Ok(Ok(proof)) => binding.confirm(&seat.seat_token, proof),
            Err(mpsc::TryRecvError::Empty) => return,
            _ => Step::Ready(now + RETRY),
        },
        Step::Confirm { receive, wearing } => match receive.try_recv() {
            Ok(true) if *wearing => {
                r.confirmed = true;
                Step::Ready(now + RENEW)
            }
            Ok(true) => Step::Done,
            Err(mpsc::TryRecvError::Empty) => return,
            _ => Step::Ready(now + RETRY),
        },
        Step::Ready(_) | Step::Done => return,
    };
}

#[cfg(test)]
pub(in crate::lobby) fn bind_for_test(state: &mut LobbyState, id: Uuid, revision: u64) {
    let seat = state.lobby.table().expect("authenticated seat").seat;
    let chosen = tests::change(state, seat, (id, revision));
    assert!(chosen.admit(state, &Reply::Event(LobbyEvent::Moved)));
}

#[cfg(test)]
mod tests;
