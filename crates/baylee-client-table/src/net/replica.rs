//! A protected socket carries only this seat's certified projection. The account
//! worker owns journal submissions and may revoke this socket between frames.
use baylee_account::{
    Error,
    ranked::{
        Assignment, Id,
        replica::{CommandBytes, ConsentState, Fence, Head, Phase, SeatRequest, SeatStatus},
    },
};
use baylee_client_core::Phrase;
use baylee_protocol::v1::{Envelope, envelope::Msg};
use prost::Message as _;
use std::{
    sync::{Arc, Mutex, MutexGuard, PoisonError},
    time::Duration,
};
use web_time::Instant;
#[cfg(test)]
mod tests;

/// The seat status journal, shared between the host and the bindings it hands out.
#[derive(Clone, Default)]
pub struct Table(Arc<Mutex<Journal>>);

#[derive(Default)]
struct Journal {
    status: Option<SeatStatus>,
    installed: Option<u64>,
    instance: u64,
    reachable: bool,
    shown: Option<Head>,
    acknowledged: u64,
    pending: Option<Proposal>,
    connected: bool,
    last_presence: Option<(Fence, bool, Instant)>,
    sampled: u64,
    /// A certified position the socket has not brought, and since when.
    behind: Option<(u64, Instant)>,
}

/// How long a certified move may take to come over the socket. Central hears
/// of it and the host sends it at the same moment.
const OVERDUE: Duration = Duration::from_secs(10);

struct Proposal {
    id: Id,
    expected: Head,
    body: CommandBytes,
    retry: Instant,
    /// The generation it was last sent in.
    sent: Option<Fence>,
    /// It was refused there. The next status says whether it can be sent again.
    refused: bool,
}

impl Table {
    fn lock(&self) -> MutexGuard<'_, Journal> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Takes a fresh status of the seat, and says whether it changed anything a reader would notice. A status of an older fence of the same match is ignored.
    pub fn observe(&self, status: SeatStatus) -> bool {
        let mut j = self.lock();
        if j.status.as_ref().is_some_and(|old| {
            old.fence.match_id != status.fence.match_id
                || old.fence.generation > status.fence.generation
        }) {
            return false;
        }
        let changed = !j.reachable
            || j.status.as_ref().is_none_or(|old| {
                old.consent != status.consent
                    || old.fence != status.fence
                    || old.phase != status.phase
                    || old.host_id != status.host_id
            });
        if j.status
            .as_ref()
            .is_none_or(|old| old.fence != status.fence || old.host_id != status.host_id)
            || status.consent != ConsentState::Ready
        {
            j.installed = None;
            j.connected = false;
        }
        j.reachable = true;
        j.sampled = j.sampled.wrapping_add(1);
        j.status = Some(status);
        j.settle_refusal();
        changed
    }

    /// Notes that the status cannot be had, which drops the installed binding.
    pub fn unavailable(&self) {
        let mut j = self.lock();
        j.reachable = false;
        j.installed = None;
        j.connected = false;
    }

    /// The status the assignment expects, if the seat is reachable, ready, and in a playable phase of the assigned match.
    pub fn expected(&self, assignment: &Assignment) -> Option<SeatStatus> {
        let j = self.lock();
        let status = j.status.as_ref()?;
        (j.reachable
            && status.consent == ConsentState::Ready
            && status.fence.match_id == assignment.match_id
            && status.host_id == assignment.host_id
            && status.origin == assignment.origin
            && matches!(
                status.phase,
                Phase::Single | Phase::Preparing | Phase::Playing | Phase::Paused
            ))
        .then(|| status.clone())
    }

    /// Whether a ready, reachable seat in a playable phase has no binding yet and so needs a socket ticket.
    pub fn needs_ticket(&self) -> bool {
        let j = self.lock();
        j.reachable
            && j.installed.is_none()
            && j.status.as_ref().is_some_and(|s| {
                s.consent == ConsentState::Ready
                    && matches!(
                        s.phase,
                        Phase::Single | Phase::Preparing | Phase::Playing | Phase::Paused
                    )
            })
    }

    /// Binds to the seat's current status, if it is still current, and replaces any earlier binding.
    pub fn attach(&self, status: &SeatStatus) -> Option<Binding> {
        let mut j = self.lock();
        if !j.reachable
            || j.status
                .as_ref()
                .is_none_or(|s| s.fence != status.fence || s.host_id != status.host_id)
        {
            return None;
        }
        j.instance = j.instance.wrapping_add(1);
        j.installed = Some(j.instance);
        j.connected = false;
        Some(Binding {
            table: self.clone(),
            fence: status.fence,
            instance: j.instance,
            has_view: false,
            clock_sample: None,
            dialled: Instant::now(),
            mirrored: status.phase != Phase::Single,
        })
    }

    /// Whether a presence report is due at `now`.
    pub fn presence_due(&self, now: Instant) -> bool {
        self.lock().presence(now).is_some()
    }

    /// Takes the presence report that is due at `now`, if any, and notes it as sent.
    pub fn take_presence(&self, now: Instant) -> Option<(Fence, bool)> {
        let mut j = self.lock();
        let (fence, connected) = j.presence(now)?;
        j.last_presence = Some((fence, connected, now));
        Some((fence, connected))
    }

    /// Whether the seat's consent is still being waited for.
    pub fn waiting_consent(&self) -> bool {
        self.lock()
            .status
            .as_ref()
            .is_some_and(|s| s.consent == ConsentState::Waiting)
    }

    /// Whether a command is waiting to be submitted at `now`.
    pub fn has_submission(&self, now: Instant) -> bool {
        let j = self.lock();
        j.reachable
            && j.status.as_ref().is_some_and(|s| {
                s.phase == Phase::Playing && s.clock.is_some() && s.consent == ConsentState::Ready
            })
            && j.pending
                .as_ref()
                .is_some_and(|p| !p.refused && now >= p.retry)
    }

    /// The pending command as a request to submit at `now`, if one is due.
    pub fn submission(&self, now: Instant) -> Option<SeatRequest> {
        let mut j = self.lock();
        let j = &mut *j;
        let status = j.status.as_ref()?;
        let proposal = j.pending.as_mut()?;
        (j.reachable
            && status.phase == Phase::Playing
            && status.clock.is_some()
            && status.consent == ConsentState::Ready
            && !proposal.refused
            && now >= proposal.retry)
            .then(|| {
                proposal.sent = Some(status.fence);
                SeatRequest::Submit {
                    fence: status.fence,
                    expected: proposal.expected,
                    command_id: proposal.id,
                    body: proposal.body.clone(),
                }
            })
    }

    /// Takes the host's answer to the command `id`: an acknowledged command is done, a busy or unavailable answer is retried in two seconds, a conflict waits for the next status, and any other answer asks for a fresh snapshot.
    pub fn answered(&self, id: Id, result: Result<u64, Error>, now: Instant) {
        let mut j = self.lock();
        let Some(proposal) = j.pending.as_mut().filter(|p| p.id == id) else {
            return;
        };
        match result {
            Ok(position) if proposal.expected.position.checked_add(1) == Some(position) => {
                j.acknowledged = j.acknowledged.max(position);
            }
            Err(Error::Unavailable | Error::Busy) => {
                proposal.retry = now + Duration::from_secs(2);
                return;
            }
            Err(Error::Conflict) => {
                proposal.refused = true;
                return;
            }
            // A stale choice is never re-authored against a later view. A
            // fresh full snapshot restores the engine's current question.
            Err(_) | Ok(_) => j.installed = None,
        }
        j.pending = None;
    }
}

impl Journal {
    /// A refused choice is sent again where only the generation was out of
    /// date: at the same head the engine asks the same question with the same
    /// answers, and the same command counts once, whichever generation took it.
    /// Otherwise it is gone, and a fresh snapshot asks what there is to ask now.
    fn settle_refusal(&mut self) {
        let (Some(status), Some(proposal)) = (&self.status, &mut self.pending) else {
            return;
        };
        if !proposal.refused {
            return;
        }
        let outdated = proposal
            .sent
            .is_some_and(|fence| fence.generation < status.fence.generation);
        if outdated && status.head == proposal.expected {
            proposal.refused = false;
        } else {
            self.pending = None;
            self.installed = None;
            self.connected = false;
        }
    }

    fn presence(&self, now: Instant) -> Option<(Fence, bool)> {
        let status = self.status.as_ref()?;
        if !self.reachable
            || status.consent != ConsentState::Ready
            || !matches!(
                status.phase,
                Phase::Preparing | Phase::Paused | Phase::Playing
            )
        {
            return None;
        }
        let fence = status.fence;
        let due = self
            .last_presence
            .map_or(self.connected, |(old, was, when)| {
                old != fence
                    || was != self.connected
                    || (self.connected && now.duration_since(when) >= Duration::from_secs(4))
            });
        due.then_some((fence, self.connected))
    }
}

impl Drop for Binding {
    fn drop(&mut self) {
        self.lost();
    }
}

/// A socket's claim on the table's seat: while it is held, the seat counts as attached, and dropping it marks the seat lost.
pub struct Binding {
    pub(super) mirrored: bool,
    table: Table,
    fence: Fence,
    instance: u64,
    has_view: bool,
    clock_sample: Option<u64>,
    dialled: Instant,
}

impl Binding {
    pub(super) fn current(&self) -> bool {
        let j = self.table.lock();
        j.installed == Some(self.instance)
            && j.status
                .as_ref()
                .is_some_and(|s| s.consent == ConsentState::Ready)
    }
    pub(super) fn single_snapshot(&mut self) {
        self.has_view = true;
        self.connection(true);
    }
    pub(super) fn clocks(&mut self, new_view: bool) -> Option<crate::host::RankedClocks> {
        let j = self.table.lock();
        if !self.mirrored
            || j.installed != Some(self.instance)
            || (!new_view && self.clock_sample == Some(j.sampled))
        {
            return None;
        }
        self.clock_sample = Some(j.sampled);
        let clock = j.status.as_ref()?.clock;
        Some(crate::host::RankedClocks {
            decisions: clock.map_or([None; 2], |c| c.decision_secs),
            reconnect: clock.map_or([None; 2], |c| c.reconnect_secs),
            running: clock.is_some_and(|c| c.running),
        })
    }
    pub(super) fn cursor(&self) -> Option<(u64, u64, [u8; 32])> {
        if !self.has_view {
            return None;
        }
        let j = self.table.lock();
        let shown = j.shown?;
        (j.installed == Some(self.instance)).then_some((
            self.fence.generation,
            shown.position,
            shown.chain,
        ))
    }
    pub(super) fn connection(&self, up: bool) {
        let mut j = self.table.lock();
        if j.installed == Some(self.instance) {
            j.connected = up && self.has_view;
        }
    }
    pub(super) fn lost(&self) {
        let mut j = self.table.lock();
        if j.installed == Some(self.instance) {
            j.installed = None;
            j.connected = false;
        }
    }

    /// Whether the socket has stopped bringing what Central certifies: it can
    /// stay open for minutes after its route is gone, and nothing else at the
    /// table would say so while the clock runs. Each certified move brings
    /// both seats a view, whoever made it.
    pub(super) fn overdue(&self, now: Instant) -> bool {
        let mut j = self.table.lock();
        let j = &mut *j;
        let certified = j
            .status
            .as_ref()
            .filter(|s| s.fence == self.fence && s.phase == Phase::Playing)
            .map_or(0, |s| s.head.position)
            .max(j.acknowledged);
        let shown = match j.shown {
            Some(head) if self.has_view && j.installed == Some(self.instance) => head.position,
            _ => certified,
        };
        if shown >= certified {
            j.behind = None;
            return false;
        }
        // Where something came since, the line works and is only slow.
        let since = match j.behind {
            Some((at, since)) if at == shown => since,
            _ => now,
        };
        j.behind = Some((shown, since));
        now.duration_since(since) >= OVERDUE
    }

    pub(super) fn hold(&self) -> Option<Phrase> {
        let mut j = self.table.lock();
        if !self.has_view
            && j.installed == Some(self.instance)
            && self.dialled.elapsed() >= Duration::from_secs(30)
        {
            j.installed = None;
            j.connected = false;
        }
        let phase = j.status.as_ref().map(|s| s.phase);
        // A previous pause may have ended while Central was unreachable.
        if !j.reachable {
            Some(Phrase::RankedHostHold)
        } else if phase == Some(Phase::Disputed) {
            Some(Phrase::RankedReviewHold)
        } else if phase == Some(Phase::Paused) {
            Some(Phrase::RankedVerifierHold)
        } else if j.installed == Some(self.instance)
            && self.has_view
            && j.status
                .as_ref()
                .is_some_and(|s| s.phase == Phase::Playing && s.clock.is_none())
        {
            Some(Phrase::RankedSeatsHold)
        } else if j.status.as_ref().is_none_or(|s| {
            s.consent != ConsentState::Ready || (self.mirrored && s.clock.is_none())
        }) || j.installed != Some(self.instance)
            || !matches!(phase, Some(Phase::Playing | Phase::Single))
            || !self.has_view
        {
            Some(Phrase::RankedHostHold)
        } else if self.mirrored
            && (j.pending.is_some() || j.shown.is_none_or(|h| h.position < j.acknowledged))
        {
            Some(Phrase::RankedCommandHold)
        } else {
            None
        }
    }

    pub(super) fn enqueue(&self, envelope: &Envelope) {
        if self.hold().is_some() {
            return;
        }
        let Ok(body) = CommandBytes::new(envelope.encode_to_vec()) else {
            self.lost();
            return;
        };
        let mut j = self.table.lock();
        if j.installed == Some(self.instance)
            && j.pending.is_none()
            && let Some(expected) = j.shown
        {
            j.pending = Some(Proposal {
                id: *uuid::Uuid::now_v7().as_bytes(),
                expected,
                body,
                retry: Instant::now(),
                sent: None,
                refused: false,
            });
        }
    }

    pub(super) fn decode(&self, envelope: Envelope) -> Option<(Envelope, Option<Head>)> {
        let Some(Msg::RankedSeatProjection(stamp)) = envelope.msg.as_ref() else {
            // Unstamped connection metadata never enters the gameplay decoder.
            return matches!(envelope.msg, Some(Msg::ClockProbe(_))).then_some((envelope, None));
        };
        let j = self.table.lock();
        let head = Head {
            position: stamp.position,
            chain: stamp.chain.as_slice().try_into().ok()?,
        };
        if stamp.generation != self.fence.generation
            || j.installed != Some(self.instance)
            || (!self.has_view && stamp.position < j.acknowledged)
            || j.shown.is_some_and(|last| {
                head.position < last.position
                    || (head.position == last.position && head.chain != last.chain)
            })
            || j.status
                .as_ref()
                .is_some_and(|s| head.position == s.head.position && head.chain != s.head.chain)
        {
            return None;
        }
        let inner = Envelope::decode(stamp.envelope.as_slice()).ok()?;
        Some((inner, Some(head)))
    }

    pub(super) fn rendered(&mut self, head: Head, message: &crate::host::HostMessage) {
        if matches!(message, crate::host::HostMessage::View(..)) {
            self.has_view = true;
            self.connection(true);
        }
        if self.has_view
            && matches!(
                message,
                crate::host::HostMessage::View(..) | crate::host::HostMessage::Choice(_, _)
            )
        {
            let mut j = self.table.lock();
            if j.installed == Some(self.instance) {
                j.shown = Some(head);
            }
        }
    }
}

/// The ranked WebSocket always terminates at the authenticated Central origin.
/// Only an explicitly local development authority may use cleartext.
pub(super) fn socket_url(origin: &str) -> Result<String, String> {
    use url::{Host, Url};
    let invalid = || "invalid ranked relay origin".to_string();
    let mut url = Url::parse(origin).map_err(|_| invalid())?;
    let host = url.host().ok_or_else(invalid)?;
    if !url.username().is_empty()
        || url.password().is_some()
        || url.path() != "/"
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(invalid());
    }
    let scheme = match (url.scheme(), host) {
        ("https", _) => "wss",
        ("http", Host::Ipv4(ip)) if ip.is_loopback() => "ws",
        ("http", Host::Ipv6(ip)) if ip.is_loopback() => "ws",
        _ => return Err(invalid()),
    };
    url.set_scheme(scheme).map_err(|()| invalid())?;
    // PLATFORM(browser): Central has a listener of its own for pages.
    url.set_path(if cfg!(target_arch = "wasm32") {
        "/v1/page/ranked/socket"
    } else {
        "/v1/ranked/socket"
    });
    Ok(url.into())
}
