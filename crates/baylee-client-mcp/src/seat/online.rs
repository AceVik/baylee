//! A desktop-owned delegate at a gateway room. Only the desktop owns the
//! gateway capability. The local companion uses the same Table as offline.
pub(super) mod socket;

use super::{Edit, Pairing, SetupRequest, Table};
use baylee_local_link::external::ExternalSeat;
use baylee_seat::{
    link::SeatLink,
    lobby::{Chair, ChairAnswer, Lobby, Session},
};
use std::{path::PathBuf, time::Duration};
use tokio::sync::watch;
use uuid::Uuid;

/// State the host can act on in the room and at the table.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum OnlinePhase {
    /// Creating the credential and claiming the chair.
    #[default]
    Preparing,
    /// Waiting for the companion or for the gateway to confirm readiness.
    Pairing,
    /// Both the local companion and the waiting gateway chair are ready.
    Ready,
    /// The table has started.
    Playing,
    /// Withdrawing the local grant and returning the chair.
    Retiring,
    /// The chair has been returned.
    Retired,
    /// The game ended and the companion can read its result.
    Ended,
    /// The room or its engine would not accept the pairing.
    Failed,
}

#[derive(Clone, Default)]
struct Progress {
    phase: OnlinePhase,
    table: Option<Table>,
    refusal: Option<super::ReservationFailure>,
}

/// Lifecycle of one local invitation and its corresponding gateway chair.
pub struct OnlineSeat {
    seat: u8,
    stop: watch::Sender<bool>,
    progress: watch::Receiver<Progress>,
}

impl OnlineSeat {
    /// Set up an invitation and reserve the chair off the rendering thread.
    ///
    /// # Errors
    /// The desktop could not spawn the chair worker.
    pub fn spawn(
        gateway: String,
        host: String,
        room: String,
        seat: u8,
        reports: PathBuf,
    ) -> std::io::Result<Self> {
        Self::spawn_with_agent(gateway, host, room, seat, reports, None, None)
    }

    /// Reserve one delegated chair. Offers are bound to their current approval.
    ///
    /// # Errors
    /// The desktop could not spawn the chair worker.
    pub fn spawn_with_agent(
        gateway: String,
        host: String,
        room: String,
        seat: u8,
        reports: PathBuf,
        agent: Option<super::ApiAgent>,
        offer: Option<Uuid>,
    ) -> std::io::Result<Self> {
        let (stop, cancelled) = watch::channel(false);
        let (progress, visible) = watch::channel(Progress::default());
        std::thread::Builder::new()
            .name("baylee-mcp-online".into())
            .spawn(move || {
                let phase = run(
                    &gateway,
                    host,
                    &room,
                    seat,
                    (reports, agent, offer),
                    cancelled,
                    &progress,
                );
                progress.send_modify(|current| {
                    if phase != OnlinePhase::Ended
                        && let Some(table) = current.table.take()
                    {
                        table.close();
                    }
                    current.phase = phase;
                });
            })?;
        Ok(Self {
            seat,
            stop,
            progress: visible,
        })
    }

    /// Read the host's current status.
    #[must_use]
    pub fn phase(&self) -> OnlinePhase {
        let phase = self.progress.borrow().phase;
        if *self.stop.borrow()
            && !matches!(
                phase,
                OnlinePhase::Failed | OnlinePhase::Retired | OnlinePhase::Ended
            )
        {
            OnlinePhase::Retiring
        } else {
            phase
        }
    }

    /// A sanitised gateway refusal, if the reservation failed.
    #[must_use]
    pub fn refusal(&self) -> Option<super::ReservationFailure> {
        self.progress.borrow().refusal
    }

    /// Read the public invitation and current instance request.
    #[must_use]
    pub fn pairing(&self) -> Option<Pairing> {
        self.progress.borrow().table.as_ref()?.pairing(self.seat)
    }

    /// Accept the exact local instance displayed to the host.
    pub fn approve(&self, request: Uuid) -> bool {
        !*self.stop.borrow()
            && self
                .progress
                .borrow()
                .table
                .as_ref()
                .is_some_and(|table| table.approve(self.seat, request))
    }

    /// Withdraw local access immediately, and release the gateway chair.
    pub fn retire(&self) {
        self.stop.send_replace(true);
        if let Some(table) = self.progress.borrow().table.as_ref() {
            table.close();
        }
    }
}

impl Drop for OnlineSeat {
    fn drop(&mut self) {
        self.retire();
    }
}

fn run(
    gateway: &str,
    host: String,
    room: &str,
    seat: u8,
    (reports, agent, offer): (PathBuf, Option<super::ApiAgent>, Option<Uuid>),
    mut cancelled: watch::Receiver<bool>,
    progress: &watch::Sender<Progress>,
) -> OnlinePhase {
    let result = (|| {
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .ok()?;
        let table = Table::open(Some(reports)).ok()?;
        table.pair_with_agent(seat, true, agent).ok()?;
        Some(runtime.block_on(async {
            if *cancelled.borrow() {
                return OnlinePhase::Retired;
            }
            let lobby = Lobby::new(gateway);
            let host = Session::from_token(host);
            // Finish the reservation if UI cancellation races this request.
            // Then return the chair using its bearer before exiting.
            let chair = match lobby
                .reserve_mcp(&host, room, seat, offer.map(|id| id.to_string()).as_deref())
                .await
            {
                Ok(chair) => chair,
                Err(reason) => {
                    progress.send_modify(|current| current.refusal = Some(reason));
                    return OnlinePhase::Failed;
                }
            };
            drop(host);
            progress.send_replace(Progress {
                phase: OnlinePhase::Pairing,
                table: Some(table.clone()),
                refusal: None,
            });
            let result = tokio::select! {
                biased;
                _ = cancelled.changed() => OnlinePhase::Retired,
                result = drive(&lobby, &chair, seat, &table, None, None, |phase| {
                    progress.send_modify(|current| current.phase = phase);
                }) => result,
            };
            if result != OnlinePhase::Ended {
                table.close();
                return if release_chair(&lobby, &chair).await {
                    result
                } else {
                    OnlinePhase::Failed
                };
            }
            result
        }))
    })();
    result.unwrap_or(OnlinePhase::Failed)
}

pub(super) async fn release_chair(lobby: &Lobby, chair: &Chair) -> bool {
    for _ in 0..3 {
        if lobby.leave_chair(chair).await.is_ok() {
            return true;
        }
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
    false
}

/// A chair whose operator chose its deck and says it is ready (a lab
/// table, `docs/protocol/chairs.md` §"Lab tables"): ready once an MCP
/// client has enrolled, without `seat_ready`, and played through `seat`,
/// as a ranked seat is.
pub(super) struct Operator<'a> {
    pub(super) seat: ExternalSeat,
    pub(super) enrolled: &'a (dyn Fn() -> bool + Sync),
}

pub(super) async fn drive(
    lobby: &Lobby,
    chair: &Chair,
    seat: u8,
    table: &Table,
    declared: Option<baylee_protocol::v1::SeatMind>,
    operator: Option<Operator<'_>>,
    phase: impl Fn(OnlinePhase),
) -> OnlinePhase {
    let Some(binding) = wait_for_start(lobby, chair, seat, table, operator, &phase).await else {
        return OnlinePhase::Failed;
    };
    phase(OnlinePhase::Playing);
    let mut link = SeatLink::new(lobby.clone(), chair.clone(), None);
    let mut counts = socket::PlayCounts::default();
    counts.declared = declared;
    socket::play_counted(&mut link, table, binding, &mut counts).await
}

async fn wait_for_start(
    lobby: &Lobby,
    chair: &Chair,
    seat: u8,
    table: &Table,
    operator: Option<Operator<'_>>,
    phase: &impl Fn(OnlinePhase),
) -> Option<ExternalSeat> {
    let mut binding = None;
    let mut refused = 0;
    loop {
        if let Ok(ChairAnswer::Status(mut status)) = lobby.chair(chair).await {
            refused = 0;
            if let Some(rules) = status.mcp_table.take() {
                let shared = status
                    .deck
                    .as_ref()
                    .filter(|_| rules.preset.modes.same_deck)
                    .map(|deck| {
                        baylee_core::deckrow::SharedDeck::from_rows(
                            &deck.cards,
                            &deck.sideboard,
                            &deck.commanders,
                        )
                    });
                table.publish_setup_with_lock(
                    seat,
                    rules,
                    status.deck.as_ref().map(|deck| deck.name.clone()),
                    status.mcp_deck_blocked,
                    status.mcp_deck_locked,
                    shared,
                );
            }
            match status.state.as_str() {
                "playing" => {
                    let mut deck = status.deck.take()?;
                    deck.resolve().ok()?;
                    deck.list.name.clear();
                    table.configure_seat(seat, status.rules_format?, deck.list);
                    return binding;
                }
                "waiting" => {
                    if let Some(request) = table.take_setup(seat) {
                        apply_setup(lobby, chair, table, request).await;
                        continue;
                    }
                    let mut said_ready = status.ready;
                    let by_operator = operator.as_ref().is_some_and(|o| (o.enrolled)());
                    let ready = by_operator || table.pairing(seat)?.ready;
                    if ready && binding.is_none() {
                        binding = table.external().into_iter().next().or_else(|| {
                            by_operator
                                .then(|| operator.as_ref().map(|o| o.seat))
                                .flatten()
                        });
                    }
                    let ready = ready && binding.is_some();
                    if ready != said_ready && lobby.set_chair_ready(chair, ready).await.is_ok() {
                        said_ready = ready;
                    }
                    phase(if ready && said_ready {
                        OnlinePhase::Ready
                    } else {
                        OnlinePhase::Pairing
                    });
                }
                _ => return None,
            }
        } else {
            refused += 1;
            if refused >= 45 {
                return None;
            }
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
}

async fn apply_setup(lobby: &Lobby, chair: &Chair, table: &Table, request: SetupRequest) {
    let result = if table.owns_setup(&request) {
        match &request.edit {
            Edit::Deck(deck) => lobby.set_mcp_deck(chair, deck).await,
            Edit::Profile(profile) => lobby.set_mcp_profile(chair, profile).await,
        }
        .map_err(|why| why.to_string())
    } else {
        Err("The pairing is no longer active.".into())
    };
    table.finish_setup(request, result);
}
