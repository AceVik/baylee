//! A gateway's drafts without a gateway, for the tests and the harness: the
//! real packs, the real house drafters and the real rules behind the page's
//! one seam, `http`. Only the matches are not played; the house plays them.
use super::http::Fault;
use crate::lobby::LobbyState;
use baylee_cards::draft::{
    DraftLobby, DraftMatch, DraftPhase, DraftProduct, DraftRequest, DraftRoom, DraftSource,
    DraftStanding, DraftStandings, DraftTable, MatchResult, ProductKind,
};
use baylee_draft::{Draft, draft_sets};
use std::sync::{Arc, Mutex, MutexGuard};

const ID: &str = "0194fdc2-fa2f-7cc0-81d3-ff12045b73c8";
pub(super) const OTHER: &str = "0194fdc2-fa2f-7cc0-81d3-ff12045b73c9";
/// What opens a locked pod, and a friend's invite to it.
pub(super) const PASSWORD: &str = "sesame";
pub(super) const INVITE: &str = "invite-1";

struct Table {
    room: DraftRoom,
    source: DraftSource,
    host: bool,
    draft: Option<Draft>,
    round: usize,
    rows: Vec<DraftStanding>,
}

#[derive(Default)]
struct Inner {
    table: Option<Table>,
    rooms: Vec<DraftRoom>,
    /// Answers that get lost on the way.
    lost: u32,
    /// Requests of the players' that arrived, lost ones too.
    asked: Vec<DraftRequest>,
    /// A gateway from before there were sets and standings to read.
    old: bool,
    /// A released one, which knows no drafts at all.
    none: bool,
    left: Option<u64>,
    /// The pack is with someone else.
    away: bool,
    /// Wrong passwords so far.
    wrong: u8,
}

/// One pretended gateway. Every clone speaks to the same one.
#[derive(Clone, Default)]
pub(crate) struct Pod(Arc<Mutex<Inner>>);

/// The pretended gateway this lobby speaks to, if it does.
pub(super) fn standing(state: &LobbyState) -> Option<Pod> {
    state.draft_fixture.clone()
}

impl Pod {
    fn inner(&self) -> MutexGuard<'_, Inner> {
        self.0.lock().expect("one thread at a time")
    }

    /// Takes the next `count` answers off the line.
    pub(crate) fn lose(&self, count: u32) {
        self.inner().lost = count;
    }

    pub(crate) fn older(&self) {
        self.inner().old = true;
    }

    pub(crate) fn none(&self) {
        self.inner().none = true;
    }

    pub(crate) fn seconds(&self, left: Option<u64>) {
        self.inner().left = left;
    }

    #[cfg(test)]
    pub(crate) fn asked(&self) -> Vec<DraftRequest> {
        self.inner().asked.clone()
    }

    /// The time of this step runs out: the house acts for whoever did not.
    pub(crate) fn time_out(&self) {
        let mut inner = self.inner();
        let Some(table) = &mut inner.table else {
            return;
        };
        if let Some(draft) = &mut table.draft {
            draft.timeout();
            if draft.phase() == DraftPhase::Complete {
                table.seat_all();
            }
        }
    }

    /// Another player's open pod stands on the list.
    pub(crate) fn invite(&self, name: &str) {
        self.inner().rooms = vec![DraftRoom {
            id: OTHER.into(),
            name: name.into(),
            seats: 8,
            players: vec!["Ben".into(), "Kira".into(), "Tomas".into()],
            product: None,
            locked: false,
        }];
    }

    /// It wants a password now, [`PASSWORD`].
    pub(crate) fn lock(&self) {
        for room in &mut self.inner().rooms {
            room.locked = true;
        }
    }

    pub(super) fn read(&self, path: &str) -> Option<(u16, Vec<u8>)> {
        let mut inner = self.inner();
        if inner.lost > 0 {
            inner.lost -= 1;
            return None;
        }
        if inner.old || inner.none {
            return Some((404, Vec::new()));
        }
        let body = if path.ends_with("/standings") {
            let rows = inner
                .table
                .as_ref()
                .map_or_default(|table| table.rows.clone());
            serde_json::to_vec(&DraftStandings { rows })
        } else {
            serde_json::to_vec(&draft_sets(|_| true))
        };
        body.ok().map(|bytes| (200, bytes))
    }

    pub(super) fn answer(&self, request: Option<DraftRequest>) -> Result<DraftLobby, Fault> {
        let mut inner = self.inner();
        inner.asked.extend(request.clone());
        if inner.lost > 0 {
            inner.lost -= 1;
            return Err(Fault::silent("the line is down".into()));
        }
        if inner.none {
            return Err(if request.is_none() {
                Fault::absent()
            } else {
                refused("Not Found")
            });
        }
        if let Some(request) = request {
            inner.act(request)?;
        }
        Ok(DraftLobby {
            rooms: inner.rooms.clone(),
            current: inner.table.as_ref().map(|table| {
                let mut table = table.reading(inner.left);
                if inner.away
                    && let Some(view) = &mut table.view
                {
                    view.pack.clear();
                    for seat in 0..view.seats {
                        view.ready[seat] = seat % 3 != 1;
                    }
                }
                table
            }),
            doors: !inner.old,
        })
    }
}

fn refused(why: &str) -> Fault {
    Fault::said(why.to_owned())
}

fn product(source: &DraftSource) -> DraftProduct {
    let (kind, set) = match source {
        DraftSource::Baylee { set } => (ProductKind::Baylee, set.clone()),
        DraftSource::Edition { set } => (ProductKind::Edition, Some(set.clone())),
        DraftSource::Booster { set } => (ProductKind::Booster, Some(set.clone())),
        DraftSource::Cube { .. } => (ProductKind::Cube, None),
        DraftSource::Sealed { set } => (ProductKind::Sealed, Some(set.clone())),
        DraftSource::Chaos { sets } => (
            ProductKind::Chaos,
            sets.as_ref().map(|sets| sets.join(" + ")),
        ),
    };
    DraftProduct {
        kind,
        set,
        name: None,
    }
}

impl Inner {
    fn act(&mut self, request: DraftRequest) -> Result<(), Fault> {
        match request {
            DraftRequest::Create {
                name,
                seats,
                source,
                password,
            } => {
                self.table = Some(Table {
                    room: DraftRoom {
                        id: ID.into(),
                        name,
                        seats,
                        players: vec!["Ada".into()],
                        product: Some(product(&source)),
                        locked: !password.is_empty(),
                    },
                    source,
                    host: true,
                    draft: None,
                    round: 1,
                    rows: Vec::new(),
                });
            }
            DraftRequest::Join {
                id,
                password,
                invite,
            } => {
                let room = self
                    .rooms
                    .iter()
                    .find(|room| room.id == id)
                    .cloned()
                    .ok_or_else(|| refused("The pod is full."))?;
                let opens = invite.as_deref() == Some(INVITE)
                    || (self.wrong < 8 && password.as_deref() == Some(PASSWORD));
                if room.locked && !opens {
                    self.wrong += 1;
                    return Err(Fault {
                        many: self.wrong > 8,
                        ..refused("wrong password")
                    });
                }
                self.table = Some(Table {
                    room,
                    source: DraftSource::Baylee { set: None },
                    host: false,
                    draft: None,
                    round: 1,
                    rows: Vec::new(),
                });
            }
            DraftRequest::Leave { .. } => self.table = None,
            DraftRequest::Start { .. } => {
                let table = self.table.as_mut().ok_or_else(|| refused("gone"))?;
                table.deal()?;
            }
            DraftRequest::Act { action, .. } => {
                let draft = self
                    .table
                    .as_mut()
                    .and_then(|table| table.draft.as_mut())
                    .ok_or_else(|| refused("gone"))?;
                draft.act(0, action).map_err(|why| refused(&why))?;
                if draft.phase() == DraftPhase::Complete {
                    self.table.as_mut().expect("it was there").seat_all();
                }
            }
            DraftRequest::Play { round, .. } => {
                let table = self.table.as_mut().ok_or_else(|| refused("gone"))?;
                if table.round == round {
                    table.play();
                }
            }
        }
        Ok(())
    }
}

impl Table {
    fn deal(&mut self) -> Result<(), Fault> {
        while self.room.players.len() < self.room.seats {
            self.room.players.push("AI".into());
        }
        let house = (0..self.room.seats).map(|seat| seat != 0).collect();
        let draft = Draft::new(&self.source, house, 7).map_err(|why| refused(&why))?;
        self.room.product = Some(draft.product(&self.source));
        self.draft = Some(draft);
        Ok(())
    }

    /// The chair each other chair meets in a round: a round-robin's circle.
    fn meets(&self, seat: usize, round: usize) -> usize {
        let last = self.room.seats.next_multiple_of(2) - 1;
        let spin = round - 1;
        let on = |at: usize| {
            if at == 0 {
                0
            } else {
                (at - 1 + spin) % last + 1
            }
        };
        (0..=last)
            .find(|at| on(*at) == seat)
            .map_or(0, |at| on(last - at))
    }

    fn seat_all(&mut self) {
        self.rows = (0..self.room.seats)
            .map(|seat| DraftStanding {
                seat,
                place: 1,
                wins: 0,
                losses: 0,
                draws: 0,
                matches: (1..self.room.seats.next_multiple_of(2))
                    .map(|round| DraftMatch {
                        opponent: self.meets(seat, round),
                        result: MatchResult::Open,
                        away: false,
                    })
                    .collect(),
            })
            .collect();
    }

    fn play(&mut self) {
        let at = self.round - 1;
        for row in &mut self.rows {
            let other = row.matches[at].opponent;
            if other == self.room.seats {
                row.matches[at].result = MatchResult::Skipped;
                continue;
            }
            let won = (row.seat < other) != (self.round.is_multiple_of(3));
            row.matches[at].result = if won {
                row.wins += 1;
                MatchResult::Won
            } else {
                // One player of the pretended pod never came to the second match.
                row.matches[at].away = (row.seat, self.round) == (3, 2);
                row.losses += 1;
                MatchResult::Lost
            };
        }
        self.rows
            .sort_by_key(|row| (std::cmp::Reverse(row.wins), row.seat));
        for at in 0..self.rows.len() {
            let place = match at.checked_sub(1).map(|before| &self.rows[before]) {
                Some(before) if before.wins == self.rows[at].wins => before.place,
                _ => u8::try_from(at + 1).unwrap_or(u8::MAX),
            };
            self.rows[at].place = place;
        }
        self.round += 1;
    }

    fn reading(&self, left: Option<u64>) -> DraftTable {
        let rounds = self.room.seats.next_multiple_of(2) - 1;
        let view = self.draft.as_ref().and_then(|draft| draft.view(0));
        let done = self.round > rounds;
        let paired = !done
            && view
                .as_ref()
                .is_some_and(|view| view.phase == DraftPhase::Complete);
        DraftTable {
            room: self.room.clone(),
            host: self.host,
            game_id: None,
            seconds_left: left.filter(|_| !done),
            round: self.round.min(rounds),
            rounds,
            opponent: paired
                .then(|| self.meets(0, self.round))
                .filter(|&i| i < self.room.seats),
            waiting: false,
            done,
            view,
        }
    }
}

/// Puts the page at a place of the draft (`/shell {"draft": …}`). The caller
/// has seen that no account and no gateway stand behind the lobby.
#[cfg(feature = "dev-control")]
pub(crate) fn stage(state: &mut LobbyState, scene: &str) -> bool {
    let pod = state.draft_fixture.get_or_insert_default().clone();
    let act = |request| pod.answer(Some(request)).is_ok();
    let id = || ID.to_owned();
    match scene {
        "door" => pod.invite("Dominaria"),
        "locked" => {
            pod.invite("Dominaria");
            pod.lock();
        }
        "older" => pod.older(),
        "none" => {
            pod.none();
            state.draft.interval = f32::MAX;
        }
        "lose" => pod.lose(u32::MAX),
        "found" => pod.lose(0),
        "hurry" => pod.seconds(Some(9)),
        "clock" => pod.seconds(Some(42)),
        "timeout" => pod.time_out(),
        "guest" => {
            pod.invite("Dominaria");
            return act(DraftRequest::Join {
                id: OTHER.into(),
                password: None,
                invite: None,
            });
        }
        "away" => {
            let mut inner = pod.inner();
            inner.away = !inner.away;
        }
        // The rest of this pack by the house's hand, one step at a time.
        "next_pack" | "build" => {
            for _ in 0..200 {
                let view = {
                    let inner = pod.inner();
                    inner
                        .table
                        .as_ref()
                        .and_then(|table| table.draft.as_ref())
                        .and_then(|draft| draft.view(0))
                };
                let Some(view) = view.filter(|view| view.phase == DraftPhase::Picking) else {
                    break;
                };
                act(DraftRequest::Act {
                    id: id(),
                    action: baylee_cards::draft::DraftAction::Pick {
                        round: view.round,
                        pick: view.pick,
                        index: 0,
                    },
                });
                if scene == "next_pack" && view.pack.len() == 1 {
                    break;
                }
            }
        }
        _ => return false,
    }
    true
}
