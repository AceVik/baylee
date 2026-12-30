//! The socket changes transport, not authorization, ordering or mutation receipts.
use super::{
    Failure, Players,
    limits::{Held, caller},
    live::{Change, Changes},
};
use axum::{
    extract::{
        OriginalUri, State, WebSocketUpgrade,
        ws::{Message, WebSocket},
    },
    http::{HeaderMap, header},
    response::{IntoResponse, Response},
};
use baylee_tower_api::{
    self as api, Request,
    socket::{Refusal, Server},
};
use central_api::{Token, tower_access::Identity};
use sha2::{Digest as _, Sha256};
use std::{
    net::IpAddr,
    sync::Arc,
    time::{Duration, Instant},
};
use tokio::sync::{OwnedSemaphorePermit, Semaphore};
use uuid::Uuid;

const HEARTBEAT: Duration = Duration::from_secs(15);
const FLUSH: Duration = Duration::from_millis(300);
/// How much is read from the network at once. What one read brings is taken in
/// before the pace can hold it back, so it is little.
const READ_BUFFER: usize = 8 << 10;
/// How long a page may take to show its ticket.
const TICKET_TIME: Duration = Duration::from_secs(2);

#[cfg(test)]
mod tests;

pub(super) async fn upgrade(
    State(players): State<Arc<Players>>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Response {
    let admission = admit(&players, &headers, uri.query().is_some()).await;
    let (token, identity, lease) = match admission {
        Ok(admission) => admission,
        Err(error) => return crate::http::reply(Err(error)),
    };
    bounded(upgrade)
        .on_upgrade(move |socket| serve(socket, players, token, identity, lease))
        .into_response()
}

/// As [`upgrade`], for Baylee's own page (`api::socket::PAGE_PATH`). Whose it is
/// comes with the first message; until then it is one of the few unproven.
pub(super) async fn page(
    State(players): State<Arc<Players>>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
    upgrade: WebSocketUpgrade,
) -> Response {
    let waited = match from_the_page(&players, &headers, uri.query().is_some()) {
        Ok(waited) => waited,
        Err(error) => return crate::http::reply(Err(error)),
    };
    bounded(upgrade)
        .on_upgrade(async move |mut socket| {
            if let Ok((token, identity, lease)) = open(&players, &mut socket, waited).await {
                serve(socket, players, token, identity, lease).await;
            } else {
                let last = socket.send(Message::Close(None));
                let _ = tokio::time::timeout(Duration::from_secs(1), last).await;
            }
        })
        .into_response()
}

fn bounded(upgrade: WebSocketUpgrade) -> WebSocketUpgrade {
    upgrade
        .max_message_size(api::socket::MAX_CLIENT_BYTES)
        .max_frame_size(api::socket::MAX_CLIENT_BYTES)
        .read_buffer_size(READ_BUFFER)
        .write_buffer_size(0)
        .max_write_buffer_size(api::socket::MAX_SERVER_BYTES + 1024)
}

struct Lease {
    players: Arc<Players>,
    account: Uuid,
    /// Whose requests its own count with.
    from: Option<IpAddr>,
    _slot: OwnedSemaphorePermit,
}
impl Lease {
    /// One of the two sockets an account may have.
    fn take(
        players: &Arc<Players>,
        identity: &Identity,
        from: Option<IpAddr>,
        slot: OwnedSemaphorePermit,
    ) -> Result<Self, Failure> {
        let account = Uuid::from_bytes(identity.account);
        let mut connections = players
            .connections
            .lock()
            .map_err(|_| Failure::Unavailable)?;
        let count = connections.entry(account).or_default();
        if *count >= 2 {
            return Err(Failure::Busy);
        }
        *count += 1;
        drop(connections);
        Ok(Self {
            players: Arc::clone(players),
            account,
            from,
            _slot: slot,
        })
    }
}

impl Drop for Lease {
    fn drop(&mut self) {
        if let Ok(mut connections) = self.players.connections.lock()
            && let Some(count) = connections.get_mut(&self.account)
        {
            *count -= 1;
            if *count == 0 {
                connections.remove(&self.account);
            }
        }
    }
}

async fn admit(
    players: &Arc<Players>,
    headers: &HeaderMap,
    query: bool,
) -> Result<(Token, Identity, Lease), Failure> {
    if query
        || headers.contains_key(header::ORIGIN)
        || headers.contains_key(header::COOKIE)
        || headers.contains_key(header::CONTENT_ENCODING)
    {
        return Err(Failure::Invalid);
    }
    let from = caller(headers)?;
    let _place = players.asking.take(from)?;
    let _operation = players.slots.try_acquire().map_err(|_| Failure::Busy)?;
    let slot = place(players, from, &players.sockets)?;
    let token = Token::from_bearer(
        crate::http::one(headers, "authorization").ok_or(Failure::Unauthorized)?,
    )
    .map_err(|_| Failure::Unauthorized)?;
    let identity = players.central.authenticate(&token).await?;
    let lease = Lease::take(players, &identity, from, slot)?;
    Ok((token, identity, lease))
}

/// One of the sockets there may be `of` a kind.
fn place(
    players: &Players,
    from: Option<IpAddr>,
    of: &Arc<Semaphore>,
) -> Result<OwnedSemaphorePermit, Failure> {
    if !players
        .limits
        .lock()
        .map_err(|_| Failure::Unavailable)?
        .request(from, Instant::now())
    {
        return Err(Failure::Busy);
    }
    Arc::clone(of)
        .try_acquire_owned()
        .map_err(|_| Failure::Busy)
}

/// A place among the sockets that have not shown a ticket, of all of them and of the
/// few one address has.
struct Waited {
    _slot: OwnedSemaphorePermit,
    _place: Held,
    from: Option<IpAddr>,
}

/// Whether the configured page asks: its `Origin` once, byte for byte. A browser
/// adds the cookies it has for this host to every socket, and the page has no say
/// in it: they are not read and decide nothing.
fn from_the_page(players: &Players, headers: &HeaderMap, query: bool) -> Result<Waited, Failure> {
    let page = players.page.as_deref().ok_or(Failure::Invalid)?;
    if query
        || crate::http::one(headers, "origin") != Some(page)
        || headers.contains_key(header::AUTHORIZATION)
        || headers.contains_key(header::CONTENT_ENCODING)
    {
        return Err(Failure::Invalid);
    }
    let from = caller(headers)?;
    let held = players.waiting.take(from)?;
    Ok(Waited {
        _slot: place(players, from, &players.unproven)?,
        _place: held,
        from,
    })
}

/// Waits for a page's ticket and asks Central what it opens.
async fn open(
    players: &Arc<Players>,
    socket: &mut WebSocket,
    waited: Waited,
) -> Result<(Token, Identity, Lease), Failure> {
    let first = tokio::time::timeout(TICKET_TIME, socket.recv()).await;
    let Ok(Some(Ok(Message::Text(shown)))) = first else {
        return Err(Failure::Unauthorized);
    };
    if shown.len() != api::socket::TICKET_HEX {
        return Err(Failure::Unauthorized);
    }
    let ticket = Token::from_hex(&shown).map_err(|_| Failure::Unauthorized)?;
    let _operation = players.slots.try_acquire().map_err(|_| Failure::Busy)?;
    let (token, identity) = players.central.page(&ticket).await?;
    let slot = Arc::clone(&players.sockets)
        .try_acquire_owned()
        .map_err(|_| Failure::Busy)?;
    let from = waited.from;
    drop(waited);
    let lease = Lease::take(players, &identity, from, slot)?;
    Ok((token, identity, lease))
}

/// Only read selectors and a 32-byte equality digest are retained per subscription.
struct Watch {
    request: Request,
    digest: [u8; 32],
    dirty: bool,
}

fn digest(response: &api::Response) -> Result<[u8; 32], Failure> {
    let bytes = serde_json::to_vec(response).map_err(|_| Failure::Unavailable)?;
    if bytes.len() > api::MAX_RESPONSE_BYTES {
        return Err(Failure::Unavailable);
    }
    Ok(Sha256::digest(&bytes).into())
}

fn watch(
    watches: &mut Vec<Watch>,
    request: &Request,
    response: &api::Response,
) -> Result<(), Failure> {
    let selector = match response {
        api::Response::Run { run } => Request::Run { run: run.id },
        api::Response::Ranking { board } => Request::Ranking {
            cohort: board.cohort,
            lane: board.lane,
        },
        api::Response::Hosts { run, .. } => Request::Hosts {
            run: *run,
            before: None,
        },
        api::Response::Cohorts { .. } => request.clone(),
        _ => return Ok(()),
    };
    let hash = digest(response)?;
    let class = std::mem::discriminant(&selector);
    if let Some(old) = watches
        .iter_mut()
        .find(|w| std::mem::discriminant(&w.request) == class)
    {
        *old = Watch {
            request: selector,
            digest: hash,
            dirty: false,
        };
    } else if watches.len() < 4 {
        watches.push(Watch {
            request: selector,
            digest: hash,
            dirty: false,
        });
    }
    Ok(())
}

fn dirty(watches: &mut [Watch], change: Change, account: Uuid) {
    for watch in watches {
        watch.dirty |= match (&watch.request, change) {
            (Request::Run { run }, Change::Run(changed)) => *run == changed,
            (Request::Cohorts { .. }, Change::Draft(changed)) => account == changed,
            (_, Change::Resync)
            | (Request::Ranking { .. }, Change::Ranking)
            | (Request::Cohorts { .. }, Change::Catalog) => true,
            _ => false,
        };
    }
}

async fn authorized(players: &Players, token: &Token, account: Uuid) -> Result<Identity, Failure> {
    let identity = players.central.authenticate(token).await?;
    if identity.account != *account.as_bytes() {
        return Err(Failure::Unauthorized);
    }
    Ok(identity)
}

fn name(identity: &Identity) -> Option<api::ranking::Name> {
    identity
        .display_name
        .clone()
        .zip(identity.tag)
        .map(|(display, tag)| api::ranking::Name { display, tag })
}

async fn send(socket: &mut WebSocket, frame: &Server) -> Result<(), Failure> {
    let bytes = serde_json::to_vec(frame).map_err(|_| Failure::Unavailable)?;
    if bytes.len() > api::socket::MAX_SERVER_BYTES {
        return Err(Failure::Unavailable);
    }
    tokio::time::timeout(
        Duration::from_secs(5),
        socket.send(Message::Binary(bytes.into())),
    )
    .await
    .map_err(|_| Failure::Unavailable)?
    .map_err(|_| Failure::Unavailable)
}

async fn serve(
    mut socket: WebSocket,
    players: Arc<Players>,
    token: Token,
    identity: Identity,
    lease: Lease,
) {
    let mut changes = players
        .live
        .get_or_init(|| Changes::start(players.store.clone()))
        .subscribe();
    let account = Uuid::from_bytes(identity.account);
    if send(
        &mut socket,
        &Server::Ready {
            version: api::VERSION.into(),
        },
    )
    .await
    .is_err()
    {
        return;
    }
    let mut watches: Vec<Watch> = Vec::with_capacity(4);
    let mut heartbeat = tokio::time::interval(HEARTBEAT);
    let mut flush = tokio::time::interval(FLUSH);
    heartbeat.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    flush.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    heartbeat.tick().await;
    let mut last_seen = Instant::now();
    loop {
        let result: Result<(), Failure> = tokio::select! {
            message = socket.recv() => {
                match message {
                    Some(Ok(Message::Binary(bytes))) => {
                        last_seen = Instant::now();
                        exchange(&mut socket, &players, &token, &lease, &bytes, &mut watches).await
                    }
                    Some(Ok(Message::Text(text))) => {
                        last_seen = Instant::now();
                        exchange(&mut socket, &players, &token, &lease, text.as_bytes(), &mut watches).await
                    }
                    Some(Ok(Message::Ping(_) | Message::Pong(_))) => { last_seen = Instant::now(); Ok(()) }
                    _ => break,
                }
            }
            change = changes.recv() => {
                dirty(&mut watches, change.unwrap_or(Change::Resync), account);
                Ok(())
            }
            _ = flush.tick(), if watches.iter().any(|w| w.dirty) => {
                refresh(&mut socket, &players, &token, account, &mut watches).await
            }
            _ = heartbeat.tick() => {
                if last_seen.elapsed() > HEARTBEAT * 3 { break; }
                // Renew scope checks even on an idle connection. Availability is
                // time-sensitive, so re-read only that small list, never the shop.
                for watch in &mut watches {
                    watch.dirty |= matches!(watch.request, Request::Hosts { .. });
                }
                match players.slots.try_acquire() {
                    Ok(_slot) => match authorized(&players, &token, account).await {
                        Ok(_) => tokio::time::timeout(Duration::from_secs(5), socket.send(Message::Ping(Vec::new().into())))
                            .await.map_err(|_| Failure::Unavailable).and_then(|r| r.map_err(|_| Failure::Unavailable)),
                        Err(error) => Err(error),
                    },
                    Err(_) => Ok(()),
                }
            }
        };
        if result.is_err() {
            break;
        }
    }
    let _ = tokio::time::timeout(Duration::from_secs(1), socket.send(Message::Close(None))).await;
}

async fn exchange(
    socket: &mut WebSocket,
    players: &Players,
    token: &Token,
    lease: &Lease,
    bytes: &[u8],
    watches: &mut Vec<Watch>,
) -> Result<(), Failure> {
    let frame = api::socket::decode(bytes).map_err(|_| Failure::Invalid)?;
    let result = execute(players, token, lease, &frame.request).await;
    if let Ok(response) = &result {
        watch(watches, &frame.request, response)?;
    }
    let terminal = matches!(result, Err(Failure::Unauthorized | Failure::Terms));
    send(
        socket,
        &Server::Reply {
            serial: frame.serial,
            result: result.map_err(refusal),
        },
    )
    .await?;
    if terminal {
        return Err(Failure::Unauthorized);
    }
    Ok(())
}

async fn execute(
    players: &Players,
    token: &Token,
    lease: &Lease,
    request: &Request,
) -> Result<api::Response, Failure> {
    let account = lease.account;
    let _place = players.asking.take(lease.from)?;
    let _slot = players.slots.try_acquire().map_err(|_| Failure::Busy)?;
    {
        let mut limits = players.limits.lock().map_err(|_| Failure::Unavailable)?;
        let now = Instant::now();
        if !limits.request(lease.from, now) || !limits.account(account, now) {
            return Err(Failure::Busy);
        }
    }
    let identity = authorized(players, token, account).await?;
    // Dispatch is awaited to completion even when the peer has gone: the durable
    // receipt resolves a lost ACK, never a timeout pretending the purchase failed.
    players
        .dispatch(account, request.clone(), name(&identity).as_ref())
        .await
}

async fn refresh(
    socket: &mut WebSocket,
    players: &Players,
    token: &Token,
    account: Uuid,
    watches: &mut [Watch],
) -> Result<(), Failure> {
    let Ok(_slot) = players.slots.try_acquire() else {
        return Ok(());
    };
    let identity = authorized(players, token, account).await?;
    let name = name(&identity);
    for watch in watches.iter_mut().filter(|w| w.dirty) {
        let response = players
            .dispatch(account, watch.request.clone(), name.as_ref())
            .await?;
        let hash = digest(&response)?;
        if hash != watch.digest {
            send(socket, &Server::Changed { response }).await?;
            watch.digest = hash;
        }
        watch.dirty = false;
    }
    Ok(())
}

fn refusal(failure: Failure) -> Refusal {
    match failure {
        Failure::Invalid | Failure::Version | Failure::Oversized => Refusal::Invalid,
        Failure::Unauthorized => Refusal::Unauthorized,
        Failure::Terms => Refusal::Terms,
        Failure::Missing => Refusal::Missing,
        Failure::Conflict => Refusal::Conflict,
        Failure::Busy => Refusal::Busy,
        Failure::Unavailable => Refusal::Unavailable,
    }
}
