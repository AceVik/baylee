//! Account-authenticated seat routing. Only the two account reads below select
//! a playing origin. A host socket cannot nominate its own successor.
use super::{NetworkHost, RankedSocket, Reply, Worker, ticket};
use baylee_account::{
    Error, RankedHostDocuments, RankedPlay,
    clerk::Clerk,
    ranked::{
        Id, QueueState, Request, Response,
        bar::Bar,
        replica::{ConsentState, Fence, Phase, SeatRequest, SeatResponse, SeatStatus},
    },
};
use std::{sync::Arc, time::Duration};
use web_time::Instant;

pub(super) struct Route {
    queue: QueueState,
    authority: Option<SeatStatus>,
    documents: Option<Arc<RankedHostDocuments>>,
    hosting: Hosting,
}

/// Whether a match of two hosts goes on with one of them, as it does when the
/// other stays away (`central:docs/gateways/ranked.md` §"When one host stays away").
/// A seat's status does not say so: it is `Playing` either way. Who hosts is
/// Central's answer to `Hosts`, so that is asked when play begins or goes on
/// after a pause, and from time to time while there is one host.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Hosting {
    /// The match this is about.
    of: Option<Id>,
    alone: bool,
    /// The generation it was answered for, while its play goes on.
    said: Option<Fence>,
    /// Not asked before then.
    again: Option<Instant>,
}

/// How long an answer that may change, or none at all, stands.
const ASK_AGAIN: Duration = Duration::from_secs(30);

impl Hosting {
    /// The match that is on one host now, though two were assigned to it.
    pub(super) fn alone(&self) -> Option<Id> {
        self.of.filter(|_| self.alone)
    }

    #[cfg(test)]
    pub(super) fn of_test(id: Id, alone: bool) -> Self {
        Self {
            of: Some(id),
            alone,
            ..Self::default()
        }
    }

    /// What was said may be over: the match paused, or Central was not reached.
    pub(super) fn doubt(&mut self) {
        self.said = None;
        self.again = None;
    }

    fn seen(mut self, status: &SeatStatus) -> Self {
        if self.of != Some(status.fence.match_id) {
            self = Self {
                of: Some(status.fence.match_id),
                ..Self::default()
            };
        }
        if status.phase != Phase::Playing {
            self.doubt();
        }
        self
    }

    fn asks(&self, status: &SeatStatus, now: Instant) -> bool {
        status.phase == Phase::Playing
            && status.consent == ConsentState::Ready
            && (self.alone || self.said != Some(status.fence))
            && self.again.is_none_or(|at| at <= now)
    }

    /// `hosts` is how many Central named, if it did for this generation.
    fn heard(mut self, fence: Fence, hosts: Option<usize>, now: Instant) -> Self {
        if let Some(hosts) = hosts {
            self.alone = hosts == 1;
            self.said = Some(fence);
        }
        self.again = Some(now + ASK_AGAIN);
        self
    }

    async fn read(self, account: &mut Clerk, status: &SeatStatus) -> Self {
        let known = self.seen(status);
        if !known.asks(status, Instant::now()) {
            return known;
        }
        let asked = SeatRequest::Hosts {
            match_id: status.fence.match_id,
        };
        let hosts = match account.replica(asked).await {
            Ok(SeatResponse::Hosts { fence, hosts }) if fence == status.fence => Some(hosts.len()),
            _ => None,
        };
        known.heard(status.fence, hosts, Instant::now())
    }
}

pub(super) enum Submission {
    Receipt(u64),
    Status(SeatStatus),
}

pub(super) fn answered(
    table: &super::Table,
    id: Id,
    result: Result<Submission, Error>,
    now: Instant,
) {
    match result {
        Ok(Submission::Receipt(position)) => table.answered(id, Ok(position), now),
        Ok(Submission::Status(status)) => {
            table.observe(status);
            table.answered(id, Err(Error::Busy), now);
        }
        Err(error) => table.answered(id, Err(error), now),
    }
}

/// One account read. A join carries `ai`, whom its key was minted to accept
/// (the person's explicit choice, people only when they made none).
pub(super) async fn read(
    account: &mut Clerk,
    request: Request,
    ai: baylee_account::ranked::ai::AiOpponents,
    presence: Option<(Fence, bool)>,
    cached: Option<Arc<RankedHostDocuments>>,
    hosting: Hosting,
) -> Result<Box<Route>, Error> {
    let queue = match request {
        Request::Join { key, format, deck } => {
            match account
                .replica(SeatRequest::Join {
                    key,
                    format,
                    deck,
                    ai,
                })
                .await?
            {
                SeatResponse::Queue { state } => state,
                _ => return Err(Error::Rejected),
            }
        }
        other => match account.ranked(other).await? {
            Response::Queue { state } => state,
            _ => return Err(Error::Rejected),
        },
    };
    let authority = if let QueueState::Assigned { assignment, .. } = &queue {
        let ask = match presence {
            Some((fence, connected)) if fence.match_id == assignment.match_id => {
                SeatRequest::Presence { fence, connected }
            }
            _ => SeatRequest::Status {
                match_id: assignment.match_id,
            },
        };
        // A stale presence heartbeat is expected on a host transition. Learn
        // the current fence immediately instead of retrying a revoked one.
        let result = match account.replica(ask).await {
            Err(Error::Conflict) => {
                account
                    .replica(SeatRequest::Status {
                        match_id: assignment.match_id,
                    })
                    .await
            }
            reply => reply,
        }?;
        let SeatResponse::Status { status } = result else {
            return Err(Error::Rejected);
        };
        if status.fence.match_id != assignment.match_id
            || status.host_id != assignment.host_id
            || status.origin != assignment.origin
        {
            return Err(Error::Conflict);
        }
        Some(status)
    } else {
        None
    };
    let documents = if let Some(status) = &authority
        && status.consent == ConsentState::Needed
    {
        Some(super::host_documents::read(account, status.fence, cached).await?)
    } else {
        None
    };
    let hosting = match &authority {
        Some(status) => hosting.read(account, status).await,
        None => Hosting::default(),
    };
    Ok(Box::new(Route {
        queue,
        authority,
        documents,
        hosting,
    }))
}

/// Why Central refused a search, where that is because an administrator keeps the
/// player out of ranked matches. A Central from before that knows no such question,
/// and the refusal stands without a reason.
pub(super) async fn barred(account: &mut Clerk) -> Option<Bar> {
    match account.ranked(Request::Barred).await {
        Ok(Response::Barred { bar }) => bar,
        _ => None,
    }
}

pub(super) fn observe(worker: &mut Worker, route: Route) -> QueueState {
    worker.documents = route.documents;
    worker.hosting = route.hosting;
    if let Some(status) = route.authority {
        if !matches!(&worker.queue, QueueState::Assigned{assignment,..} if assignment.match_id == status.fence.match_id)
        {
            worker.table.unavailable();
            worker.table = super::Table::default();
        }
        if worker.table.observe(status) {
            worker.play_paused = false;
            worker.changed();
        }
    } else {
        worker.table.unavailable();
        worker.table = super::Table::default();
    }
    route.queue
}

pub(super) fn connect(
    worker: &Worker,
    play: RankedPlay,
    previous_protection: Option<bool>,
) -> Result<(NetworkHost, RankedSocket), Error> {
    let authority = worker
        .table
        .expected(&play.assignment)
        .ok_or(Error::Conflict)?;
    if play.fence != authority.fence {
        return Err(Error::Conflict);
    }
    let frozen = worker
        .frozen
        .as_ref()
        .map(|(_, frozen)| frozen)
        .filter(|frozen| frozen.digest == play.assignment.deck);
    let marker = RankedSocket {
        generation: authority.fence.generation,
        look: frozen.map(|deck| deck.look),
        match_id: authority.fence.match_id,
        game_id: *play.seat.game_id.as_bytes(),
        protected: authority.phase != Phase::Single,
        seat: play.assignment.seat,
        opponent_ai: play.assignment.opponent_ai.clone(),
        format: play.assignment.format,
        decks: [None, None],
        decks_heard: false,
        arrival_deck: frozen.map(|deck| super::ArrivalDeck {
            name: deck.summary.name.clone(),
            rating: super::preview::for_frozen(worker, deck),
            pool: deck.rating_pool.clone(),
        }),
    };
    if previous_protection.is_some_and(|was| was != marker.protected) {
        return Err(Error::Conflict);
    }
    let binding = worker.table.attach(&authority).ok_or(Error::Conflict)?;
    let host = NetworkHost::ranked(ticket(play), binding).map_err(|_| Error::Unavailable)?;
    Ok((host, marker))
}

/// Who match `match_id` is against, from Central's list of participants:
/// the other seat's published handle (a malformed one is dropped) and its AI
/// badge. This player's seat is `seat`.
pub(super) async fn opponent(
    account: &mut Clerk,
    match_id: Id,
    seat: u8,
) -> Result<super::Opponent, Error> {
    match account
        .replica(SeatRequest::Participants { match_id })
        .await?
    {
        SeatResponse::Participants {
            match_id: answered,
            seats,
            ai,
        } if answered == match_id && seat < 2 => {
            let other = usize::from(1 - seat);
            Ok(super::Opponent {
                match_id,
                name: seats[other]
                    .clone()
                    .filter(|name| crate::lobby::ranked_profile::valid_handle(name)),
                ai: ai[other].clone(),
            })
        }
        _ => Err(Error::Rejected),
    }
}

pub(super) fn queue(reply: &Reply) -> Option<&QueueState> {
    match reply {
        Reply::Authority(_, Ok(route)) => Some(&route.queue),
        Reply::Queue(_, Ok(queue)) => Some(queue),
        _ => None,
    }
}

pub(super) fn new_assignment(worker: &Worker, reply: &Reply) -> bool {
    let Some(queue) = queue(reply) else {
        return false;
    };
    matches!(queue, QueueState::Assigned{assignment,..} if
        !matches!(&worker.queue, QueueState::Assigned{assignment: old,..} if old.match_id == assignment.match_id))
}

pub(super) fn send_pending(worker: &mut Worker) -> bool {
    let Some(request @ SeatRequest::Submit { command_id, .. }) =
        worker.table.submission(Instant::now())
    else {
        return false;
    };
    worker.submit(async move |account| {
        let receipt = account
            .replica(request)
            .await
            .and_then(|reply| match reply {
                SeatResponse::Receipt {
                    command_id: acknowledged,
                    position,
                } if acknowledged == command_id => Ok(Submission::Receipt(position)),
                SeatResponse::Status { status } => Ok(Submission::Status(status)),
                _ => Err(Error::Rejected),
            });
        Reply::Submitted(command_id, receipt)
    });
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::replica::Head;

    fn status(generation: u64, phase: Phase) -> SeatStatus {
        SeatStatus {
            fence: Fence {
                match_id: [7; 16],
                generation,
            },
            host_id: [1; 16],
            origin: "https://host.invalid".into(),
            game: Some([9; 16]),
            phase,
            head: Head {
                position: 0,
                chain: [1; 32],
            },
            consent: ConsentState::Ready,
            clock: None,
        }
    }

    #[test]
    fn the_hosts_are_counted_once_per_play_and_again_while_there_is_one() {
        let start = Instant::now();
        let two = status(1, Phase::Playing);
        let known = Hosting::default().seen(&two);
        assert!(known.asks(&two, start));
        let known = known.heard(two.fence, Some(2), start);
        assert_eq!(known.alone(), None);
        assert!(!known.asks(&two, start + 100 * ASK_AGAIN), "two are two");

        // The pause may end with one of them, in the same generation too.
        let paused = status(1, Phase::Paused);
        let known = known.seen(&paused);
        assert!(!known.asks(&paused, start));
        let known = known.seen(&two);
        assert!(known.asks(&two, start));
        let known = known.heard(two.fence, Some(1), start);
        assert_eq!(known.alone(), Some([7; 16]));
        assert!(!known.asks(&two, start));
        assert!(known.asks(&two, start + ASK_AGAIN), "it may be two again");
        let known = known.heard(two.fence, Some(2), start + ASK_AGAIN);
        assert_eq!(known.alone(), None);
        assert!(known.asks(&status(2, Phase::Playing), start + 2 * ASK_AGAIN));
    }

    #[test]
    fn no_answer_changes_nothing_and_another_match_starts_anew() {
        let start = Instant::now();
        let play = status(1, Phase::Playing);
        let known = Hosting::default().seen(&play);
        let known = known.heard(play.fence, None, start);
        assert_eq!(known.alone(), None);
        assert!(!known.asks(&play, start), "not with every status");
        assert!(known.asks(&play, start + ASK_AGAIN));
        let known = known.heard(play.fence, Some(1), start);
        let known = known.heard(play.fence, None, start);
        assert_eq!(known.alone(), Some([7; 16]));
        let mut other = play;
        other.fence.match_id = [8; 16];
        assert_eq!(known.seen(&other).alone(), None);
    }
}
