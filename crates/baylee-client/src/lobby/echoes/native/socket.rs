//! Nonblocking Tower socket. Network clocks and heartbeat state never touch `LobbyState`.
use super::{Connection, Finished, Work, central, seating::Seating};
use baylee_account::{Error, TowerSocket};
use baylee_client_core::echoes::api::{
    self,
    socket::{Client, Refusal, Server},
};
use ewebsock::{WsEvent, WsMessage};
use std::{
    sync::{Arc, Mutex},
    time::Duration,
};
use web_time::Instant;
use zeroize::Zeroizing;

type Dial = Arc<Mutex<Option<Result<TowerSocket, Error>>>>;

/// How long one answer is waited for.
const PATIENCE: Duration = Duration::from_secs(45);

#[derive(Default)]
pub(super) struct Live {
    link: Option<Link>,
    dial: Option<Dial>,
    pending: Option<Work>,
    /// The page's way to a seat, for the pending work.
    seating: Option<Seating>,
    sent: bool,
    deadline: Option<Instant>,
    retry_at: Option<Instant>,
    ever_ready: bool,
    resync: bool,
}

struct Link {
    sender: crate::transport::WsSender,
    receiver: crate::transport::WsReceiver,
    access: TowerSocket,
    /// What a page's socket is told first, once it is open.
    greeting: Option<Zeroizing<String>>,
    ready: bool,
    renew: Instant,
}

#[derive(Default)]
pub(super) struct Updates {
    pub(super) finished: Option<Finished>,
    pub(super) pushed: Vec<api::Response>,
    pub(super) resync: bool,
}

impl Live {
    pub(super) fn enqueue(
        &mut self,
        work: Work,
        handle: Option<&central::Handle>,
        connection: &Connection,
    ) -> Result<(), Error> {
        if self.pending.is_some() {
            return Err(Error::Busy);
        }
        if self.link.is_none() && self.dial.is_none() {
            self.dial(handle, connection)?;
        }
        self.pending = Some(work);
        self.sent = false;
        self.deadline = Some(Instant::now() + PATIENCE);
        Ok(())
    }

    /// Takes the seat `done` leads to, over this socket: a page's way.
    pub(super) fn seat(
        &mut self,
        done: Finished,
        run: uuid::Uuid,
        handle: Option<&central::Handle>,
        connection: &Connection,
    ) -> Result<(), Box<Finished>> {
        match self.enqueue(done.work.clone(), handle, connection) {
            Ok(()) => {
                self.seating = Some(Seating::new(done, run));
                Ok(())
            }
            Err(error) => Err(Box::new(Finished {
                failure: Some(error),
                ..done
            })),
        }
    }

    fn dial(
        &mut self,
        handle: Option<&central::Handle>,
        connection: &Connection,
    ) -> Result<(), Error> {
        let handle = handle.ok_or(Error::Rejected)?;
        let dial: Dial = Arc::default();
        let output = Arc::clone(&dial);
        let connection = Arc::clone(connection);
        if !handle.submit(async move |account| {
            let result = if crate::transport::CARRIES_HEADERS {
                account.tower().await.and_then(|http| {
                    let access = http.websocket();
                    *connection.lock().map_err(|_| Error::Unavailable)? = Some(Arc::new(http));
                    Ok(access)
                })
            } else {
                account.tower_socket().await
            };
            if let Ok(mut slot) = output.lock() {
                *slot = Some(result);
            }
        }) {
            return Err(Error::Busy);
        }
        self.dial = Some(dial);
        self.deadline = Some(Instant::now() + PATIENCE);
        Ok(())
    }

    pub(super) fn poll(
        &mut self,
        showing: bool,
        handle: Option<&central::Handle>,
        connection: &Connection,
    ) -> Updates {
        let mut updates = Updates::default();
        if !showing && self.pending.is_none() {
            self.link = None;
            self.dial = None;
            self.deadline = None;
            return updates;
        }
        if self
            .link
            .as_ref()
            .is_some_and(|link| Instant::now() >= link.renew)
            && self.pending.is_none()
        {
            self.link = None;
        }
        if self.link.is_none()
            && self.dial.is_none()
            && self.retry_at.is_none_or(|at| Instant::now() >= at)
            && let Err(error) = self.dial(handle, connection)
        {
            self.failed(error, &mut updates);
        }
        let opened = self
            .dial
            .as_ref()
            .and_then(|mailbox| mailbox.lock().ok()?.take());
        if let Some(opened) = opened {
            self.dial = None;
            match opened.and_then(open) {
                Ok(link) => self.link = Some(link),
                Err(error) => self.failed(error, &mut updates),
            }
        }
        let events = self
            .link
            .as_ref()
            .map_or_default(|link| crate::transport::drain_socket(&link.receiver));
        for event in events {
            let result = match event {
                WsEvent::Opened => {
                    if let Some(link) = &mut self.link
                        && let Some(mut ticket) = link.greeting.take()
                    {
                        let ticket = std::mem::take(&mut *ticket);
                        link.sender.send(WsMessage::Text(ticket));
                    }
                    Ok(())
                }
                WsEvent::Message(WsMessage::Binary(bytes)) => {
                    self.frame(&bytes, handle, &mut updates)
                }
                WsEvent::Message(WsMessage::Text(text)) => {
                    self.frame(text.as_bytes(), handle, &mut updates)
                }
                WsEvent::Closed | WsEvent::Error(_) => Err(Error::Unavailable),
                WsEvent::Message(_) => Ok(()),
            };
            if let Err(error) = result {
                self.failed(error, &mut updates);
                break;
            }
        }
        if self
            .deadline
            .is_some_and(|deadline| Instant::now() >= deadline)
        {
            self.failed(Error::Unavailable, &mut updates);
        }
        match self.seating.as_mut().map_or(Ok(false), Seating::given) {
            Ok(false) => {}
            Ok(true) => {
                self.sent = false;
                self.deadline = Some(Instant::now() + PATIENCE);
            }
            Err(error) => self.finish(None, Some(error), &mut updates),
        }
        let question = self.question();
        if let Some(link) = self.link.as_mut().filter(|link| link.ready)
            && !self.sent
            && let Some(frame) = question
        {
            if let Some(bytes) = serde_json::to_vec(&frame)
                .ok()
                .filter(|bytes| bytes.len() <= api::socket::MAX_CLIENT_BYTES)
            {
                link.sender.send(WsMessage::Binary(bytes));
                self.sent = true;
            } else {
                self.failed(Error::Rejected, &mut updates);
            }
        }
        if self.resync && self.pending.is_none() && updates.finished.is_none() {
            updates.resync = true;
            self.resync = false;
        }
        updates
    }

    /// What the Tower is to be asked for the pending work.
    fn question(&self) -> Option<Client> {
        let work = self.pending.as_ref()?;
        let request = match &self.seating {
            Some(seating) => seating.question()?,
            None => work.request()?.clone(),
        };
        let serial = work.id();
        Some(Client { serial, request })
    }

    /// Ends the pending work with what came of it.
    fn finish(
        &mut self,
        response: Option<api::Response>,
        failure: Option<Error>,
        updates: &mut Updates,
    ) {
        self.deadline = None;
        self.sent = false;
        let Some(work) = self.pending.take() else {
            return;
        };
        updates.finished = Some(match self.seating.take() {
            Some(seating) => Finished {
                failure,
                ..seating.done
            },
            None => Finished {
                work,
                response,
                failure,
                seat: None,
            },
        });
    }

    fn frame(
        &mut self,
        bytes: &[u8],
        handle: Option<&central::Handle>,
        updates: &mut Updates,
    ) -> Result<(), Error> {
        if bytes.len() > api::socket::MAX_SERVER_BYTES {
            return Err(Error::Rejected);
        }
        let frame: Server = serde_json::from_slice(bytes).map_err(|_| Error::Rejected)?;
        let question = self.question();
        let link = self.link.as_mut().ok_or(Error::Unavailable)?;
        match frame {
            Server::Ready { version } if version == api::VERSION && !link.ready => {
                link.ready = true;
                self.resync = self.ever_ready;
                self.ever_ready = true;
                if self.pending.is_none() {
                    self.deadline = None;
                }
            }
            Server::Reply { serial, result } if link.ready => {
                let asked = question
                    .filter(|asked| asked.serial == serial && self.sent)
                    .ok_or(Error::Rejected)?;
                let response = match result {
                    Ok(response) => {
                        link.access.validate(&asked.request, &response)?;
                        response
                    }
                    Err(error) => {
                        self.finish(None, Some(refusal(error)), updates);
                        return Ok(());
                    }
                };
                match (&mut self.seating, response) {
                    (Some(seating), api::Response::Location { location }) => {
                        match seating.heard(&location, handle) {
                            Ok(false) => self.deadline = Some(Instant::now() + PATIENCE),
                            Ok(true) => self.finish(None, None, updates),
                            Err(error) => self.finish(None, Some(error), updates),
                        }
                    }
                    (Some(_), _) => return Err(Error::Rejected),
                    (None, response) => self.finish(Some(response), None, updates),
                }
            }
            Server::Changed { response } if link.ready => {
                let selector = match &response {
                    api::Response::Run { run } => api::Request::Run { run: run.id },
                    api::Response::Ranking { board } => api::Request::Ranking {
                        cohort: board.cohort,
                        lane: board.lane,
                    },
                    api::Response::Hosts { run, .. } => api::Request::Hosts {
                        run: *run,
                        before: None,
                    },
                    api::Response::Cohorts { .. } => api::Request::Cohorts { before: None },
                    _ => return Err(Error::Rejected),
                };
                link.access.validate(&selector, &response)?;
                // At most one latest snapshot per supported response class per frame.
                if let Some(old) = updates
                    .pushed
                    .iter_mut()
                    .find(|old| std::mem::discriminant(*old) == std::mem::discriminant(&response))
                {
                    *old = response;
                } else if updates.pushed.len() < 4 {
                    updates.pushed.push(response);
                }
            }
            _ => return Err(Error::Rejected),
        }
        Ok(())
    }

    fn failed(&mut self, error: Error, updates: &mut Updates) {
        self.link = None;
        self.dial = None;
        self.retry_at = Some(Instant::now() + Duration::from_secs(4));
        self.finish(None, Some(error), updates);
    }
}

fn open(mut access: TowerSocket) -> Result<Link, Error> {
    let seconds = access
        .expires_at
        .saturating_sub(time::OffsetDateTime::now_utc().unix_timestamp());
    if seconds <= 60 {
        return Err(Error::Rejected);
    }
    let options = ewebsock::Options {
        max_incoming_frame_size: api::socket::MAX_SERVER_BYTES,
        ..Default::default()
    };
    let shown = std::mem::take(&mut access.shown);
    let (dialled, greeting) = if access.first {
        let dialled = crate::transport::ws_connect(&access.url, options);
        (dialled, Some(shown))
    } else {
        let dialled = crate::transport::ws_connect_with_bearer(&access.url, shown, options);
        (dialled, None)
    };
    let (sender, receiver) = dialled.map_err(|_| Error::Unavailable)?;
    Ok(Link {
        sender,
        receiver,
        access,
        greeting,
        ready: false,
        renew: Instant::now() + Duration::from_secs(u64::try_from(seconds - 60).unwrap_or(0)),
    })
}

fn refusal(error: Refusal) -> Error {
    match error {
        Refusal::Terms => Error::TermsRequired,
        Refusal::Busy => Error::Busy,
        Refusal::Conflict => Error::Conflict,
        Refusal::Unavailable => Error::Unavailable,
        Refusal::Invalid | Refusal::Unauthorized | Refusal::Missing => Error::Rejected,
    }
}
