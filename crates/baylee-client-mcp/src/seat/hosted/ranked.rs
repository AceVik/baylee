//! A single approved Ranked seat. The supervising runner owns its native session.
use super::{
    Access, SeatTools, TERMINAL_WINDOW, lifetime, read_document, shutdown_signal, start_http,
};
use crate::seat::{
    OnlinePhase, Table,
    online::socket::{PlayCounts, play_counted},
    table::{ReportDestination, Runner},
};
use baylee_client_core::reconnect::Window;
use baylee_mcp::http::BearerDigest;
use baylee_seat::{
    link::{Reporter, Socket, Table as Transport},
    ranked::{
        mcp::{Bootstrap, Declared, Event, Failure, ModelHandoff},
        open_ranked_socket, socket_url,
    },
};
use std::{
    io::Write as _,
    sync::Arc,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tokio::{
    net::TcpListener,
    sync::{mpsc, oneshot, watch},
    time::Instant,
};

const DIAL: Duration = Duration::from_secs(3);
const REFRESH: Duration = Duration::from_secs(45);

/// Serve the approved Ranked seat from a private runner pipe. The first
/// frame is a bootstrap and later frames refresh the exact same fence.
///
/// # Errors
/// An invalid bootstrap, broken supervision, or unusable upstream seat.
pub async fn run_ranked() -> Result<(), &'static str> {
    let input: Bootstrap = read_document(true)?.ok_or("The Ranked seat needs its handoff.")?;
    socket_url(&input.central_origin)
        .map_err(|_| "The Ranked seat needs a valid Central origin.")?;
    if !input.bind.ip().is_loopback() || !valid(&input.handoff) {
        return Err("The Ranked seat needs a loopback listener and a single-host handoff.");
    }
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|_| "The clock is unavailable.")?;
    let since = Instant::now();
    let until = since + lifetime(input.expires_unix, now)?;
    let enrollment = BearerDigest::from_hex(&input.enrollment_sha256)
        .filter(|digest| !digest.matches(input.handoff.ticket.expose()))
        .ok_or("The Ranked seat needs a separate enrollment digest.")?;
    let listener = TcpListener::bind(input.bind)
        .await
        .map_err(|_| "Could not open the Ranked seat listener.")?;
    let port = listener
        .local_addr()
        .map_err(|_| "Could not read the Ranked seat port.")?
        .port();
    let (tickets, mut closed) = refresh_pipe(&input.handoff, || read_document(true))?;
    let (table, binding) = Table::hosted(
        input.handoff.seat,
        Some(ReportDestination::Runner(Runner::new(signal))),
    );
    let mut link = RankedTransport {
        origin: input.central_origin,
        initial: Some(input.handoff),
        tickets,
        window: Window::Unknown,
        dials: 0,
    };
    let mut counts = PlayCounts::default();
    counts.declared = input.declared.as_ref().map(Declared::mind);
    counts.answer = input.answer_secs.map(Duration::from_secs);
    let (_authority, authorized) = watch::channel(true);
    let access = Arc::new(Access::new(enrollment, since, until, authorized));
    let mut server = start_http(
        listener,
        input.bind.ip(),
        SeatTools::new(table.clone(), binding, true, true),
        access.clone(),
    );
    signal(&Event::Ready { port });
    let shutdown = shutdown_signal();
    tokio::pin!(shutdown);
    let outcome = tokio::select! {
        biased;
        _ = &mut closed => None,
        () = &mut shutdown => None,
        () = tokio::time::sleep_until(until) => None,
        () = access.enrollment_lapsed() => None,
        phase = play_counted(&mut link, &table, binding.external(), &mut counts) => Some(phase),
        _ = &mut server => {
            table.close();
            return Err(failure(Failure::Listener));
        }
    };
    let result = table
        .hosted_result(binding)
        .filter(|_| outcome == Some(OnlinePhase::Ended));
    if let Some(result) = result {
        signal(&Event::Ended {
            result,
            dials: link.dials,
            counts: counts.counts,
        });
        tokio::select! {
            () = &mut shutdown => {}
            _ = &mut closed => {}
            () = access.enrollment_lapsed() => {}
            () = tokio::time::sleep_until(until.min(Instant::now() + TERMINAL_WINDOW)) => {}
        }
    }
    table.close();
    server.abort();
    let _ = server.await;
    match outcome {
        Some(OnlinePhase::Failed) => Err(failure(counts.failure.unwrap_or(Failure::Relay))),
        Some(OnlinePhase::Ended) if result.is_some() => Ok(()),
        Some(OnlinePhase::Ended) => Err(failure(Failure::Result)),
        _ => Err(failure(Failure::Supervision)),
    }
}

fn failure(reason: Failure) -> &'static str {
    signal(&Event::Failed { reason });
    reason.message()
}

fn valid(handoff: &ModelHandoff) -> bool {
    handoff.seat <= 1
        && handoff.fence.generation == 0
        && uuid::Uuid::from_bytes(handoff.game).get_version_num() == 7
        && uuid::Uuid::from_bytes(handoff.fence.match_id).get_version_num() == 7
        && handoff.ticket.is_capability()
}

fn refresh_pipe(
    handoff: &ModelHandoff,
    mut next: impl FnMut() -> Result<Option<ModelHandoff>, &'static str> + Send + 'static,
) -> Result<(mpsc::Receiver<ModelHandoff>, oneshot::Receiver<()>), &'static str> {
    let (send, receive) = mpsc::channel(1);
    let (close, closed) = oneshot::channel();
    let scope = (handoff.fence, handoff.game, handoff.seat);
    std::thread::Builder::new()
        .name("mcp-ranked-control".into())
        .spawn(move || {
            while let Ok(Some(refresh)) = next() {
                if !valid(&refresh)
                    || (refresh.fence, refresh.game, refresh.seat) != scope
                    || // The pilot sends a ticket only when requested. A second queued
                    // ticket must never block this reader from observing supervisor EOF.
                    send.try_send(refresh).is_err()
                {
                    break;
                }
            }
            let _ = close.send(());
        })
        .map_err(|_| "Could not watch the Ranked worker supervisor.")?;
    Ok((receive, closed))
}

fn signal(event: &Event) {
    if let Ok(line) = serde_json::to_string(event) {
        let _ = writeln!(std::io::stderr().lock(), "{line}");
    }
}

struct RankedTransport {
    origin: String,
    initial: Option<ModelHandoff>,
    tickets: mpsc::Receiver<ModelHandoff>,
    window: Window,
    dials: u32,
}

#[cfg(test)]
mod tests;

impl Transport for RankedTransport {
    fn hold_for(&mut self, window: Window) {
        self.window = window;
    }

    async fn connect(&mut self) -> anyhow::Result<Option<Socket>> {
        let wait = match self.window {
            Window::Secs(seconds) => REFRESH.min(Duration::from_secs(u64::from(seconds.get()))),
            Window::Unknown | Window::Forever => REFRESH,
        };
        let deadline = Instant::now() + wait;
        loop {
            let ticket = if let Some(first) = self.initial.take() {
                first
            } else {
                signal(&Event::TicketNeeded);
                let Some(next) = tokio::time::timeout_at(deadline, self.tickets.recv())
                    .await
                    .ok()
                    .flatten()
                else {
                    return Ok(None);
                };
                next
            };
            if let Ok(Ok(socket)) = tokio::time::timeout(
                DIAL,
                open_ranked_socket(&self.origin, ticket.ticket.expose()),
            )
            .await
            {
                self.dials = self.dials.saturating_add(1);
                return Ok(Some(socket));
            }
            if Instant::now() >= deadline {
                return Ok(None);
            }
            tokio::time::sleep(Duration::from_millis(250)).await;
        }
    }

    fn room_closed(&mut self) -> impl Future<Output = bool> + Send {
        std::future::ready(self.tickets.is_closed())
    }

    fn selected_deck(
        &self,
    ) -> impl Future<Output = anyhow::Result<Option<baylee_seat::DeckList>>> + Send {
        std::future::ready(Ok(None))
    }

    fn reporter(&self) -> Option<Reporter<'_>> {
        None
    }
    fn seat_secret(&self) -> &'static str {
        ""
    }
    fn dials(&self) -> u32 {
        self.dials
    }
}
