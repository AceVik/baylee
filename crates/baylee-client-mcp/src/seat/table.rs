pub(super) mod api;
mod binding;
mod report;
pub(super) mod setup;
pub(super) use report::Destination as ReportDestination;
#[cfg(feature = "hosted-http")]
pub(super) use report::Runner;

use super::{Call, Read, Ready, Submit, ipc};
use baylee_core::{
    ids::PlayerId,
    preset::{DeckEntry, FormatId, GamePreset},
};
use baylee_engine::choice::PlayerAction;
use baylee_local_link::external::{ExternalEvent, ExternalSeat, ExternalStatus};
use baylee_seat::{
    DeckCard, DeckList, Request, WakeFilter,
    narrator::{DeckText, Narrator, Style},
};
use binding::Binding;
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::{oneshot, watch};
use tokio::task::JoinSet;
use uuid::Uuid;

const WAIT: u32 = 25_000;
const LIVE: Duration = Duration::from_secs(60);
const RECEIPTS: usize = 32;
const MAX_CONNECTIONS: usize = 28;
const MAX_REPORTS: usize = 25;

/// Non-secret pairing information for the local host.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Pairing {
    /// Present only on the desktop running this built-in adapter.
    pub api: Option<api::ApiStatus>,
    /// Companion argument. The secret lives in the OS credential store.
    pub id: String,
    /// The approved instance has checked in recently.
    pub ready: bool,
    /// The host has approved a companion for this pairing.
    pub approved: bool,
    /// Recent traffic from the companion.
    pub connected: bool,
    /// The particular instance waiting for the host to approve it.
    pub pending_request: Option<Uuid>,
}

/// A command for the private game authority.
#[derive(Clone, Debug)]
pub enum Command {
    /// Apply a move with a receipt.
    Submit {
        /// Assigned seat.
        seat: PlayerId,
        /// Current binding generation.
        generation: u64,
        /// Authority's open decision.
        decision: u64,
        /// Monotonic key for this binding.
        request: u64,
        /// Typed move from the narrator's checked offer.
        action: PlayerAction,
    },
    /// Invalidate a binding at the authority.
    Replace {
        /// Assigned seat.
        seat: PlayerId,
        /// Generation being retired.
        generation: u64,
        /// New generation reserved for a later pairing.
        next_generation: u64,
    },
}

/// Keeps the local listener and seat grants alive for a table.
#[derive(Clone)]
pub struct Table {
    hub: Arc<Hub>,
    lifetime: Arc<Lifetime>,
}

struct Lifetime {
    stop: Mutex<Option<oneshot::Sender<()>>>,
}

#[cfg(feature = "hosted-http")]
#[derive(Clone, Copy)]
pub(super) struct HostedBinding {
    id: ipc::Id,
    instance: Uuid,
}

#[cfg(feature = "hosted-http")]
impl HostedBinding {
    pub(super) fn external(self) -> ExternalSeat {
        ExternalSeat {
            seat: PlayerId::new(self.id.seat),
            generation: self.id.generation,
        }
    }
}

impl Table {
    /// Launch the private listener. Reports, when allowed, go to this local directory.
    ///
    /// # Errors
    /// The platform listener or its worker failed to start.
    pub fn open(report_directory: Option<PathBuf>) -> Result<Self, String> {
        let hub = Arc::new(Hub::new(report_directory.map(ReportDestination::Draft)));
        let (stop, closed) = oneshot::channel();
        let (ready, opened) = std::sync::mpsc::sync_channel(1);
        let thread_hub = Arc::clone(&hub);
        std::thread::Builder::new()
            .name("baylee-seat-mcp".into())
            .spawn(move || {
                let Ok(runtime) = tokio::runtime::Builder::new_current_thread()
                    .enable_all()
                    .build()
                else {
                    return;
                };
                runtime.block_on(async move {
                    let listener = ipc::Listener::bind(thread_hub.id);
                    let _ = ready.send(listener.is_ok());
                    if let Ok(listener) = listener {
                        listen(listener, thread_hub, closed).await;
                    }
                });
            })
            .map_err(|_| "Could not start the local MCP listener.")?;
        if opened.recv_timeout(Duration::from_secs(2)) != Ok(true) {
            return Err("Could not open private MCP IPC.".into());
        }
        Ok(Self {
            hub,
            lifetime: Arc::new(Lifetime {
                stop: Mutex::new(Some(stop)),
            }),
        })
    }

    /// Create an already assigned binding. The worker's separate HTTP
    /// credential is the operator's approval. This table has no IPC listener
    /// and never writes an OS credential.
    #[cfg(feature = "hosted-http")]
    pub(super) fn hosted(
        seat: u8,
        report_destination: Option<ReportDestination>,
    ) -> (Self, HostedBinding) {
        let reports = report_destination.is_some();
        let hub = Arc::new(Hub::new(report_destination));
        let instance = Uuid::now_v7();
        let id = ipc::Id {
            table: hub.id,
            seat,
            generation: 1,
        };
        let mut binding = Binding::new(id, None, reports);
        binding.approved = Some(instance);
        hub.state().bindings.insert(seat, binding);
        let table = Self {
            hub,
            lifetime: Arc::new(Lifetime {
                stop: Mutex::new(None),
            }),
        };
        (table, HostedBinding { id, instance })
    }

    #[cfg(feature = "hosted-http")]
    pub(super) async fn call_hosted(&self, binding: HostedBinding, call: Call) -> Value {
        self.hub.call(binding.id, binding.instance, call).await
    }

    #[cfg(feature = "hosted-http")]
    pub(super) fn hosted_result(
        &self,
        binding: HostedBinding,
    ) -> Option<baylee_engine::win::GameResult> {
        let state = self.hub.state();
        let result = state.bindings.get(&binding.id.seat)?.terminal.as_ref()?;
        serde_json::from_value(result.clone()).ok()
    }

    /// Issue a new seat pairing. The UI confirms the requesting instance separately.
    ///
    /// # Errors
    /// The chair is invalid, already registered, or its credential could not be stored.
    pub fn pair(&self, seat: u8, reports: bool) -> Result<Pairing, String> {
        self.pair_with_agent(seat, reports, None)
    }

    /// A built-in adapter owns a private binding with no IPC credential.
    ///
    /// # Errors
    /// Invalid or occupied seat, unavailable credentials or worker startup failure.
    pub fn pair_with_agent(
        &self,
        seat: u8,
        reports: bool,
        agent: Option<api::ApiAgent>,
    ) -> Result<Pairing, String> {
        // A gateway can free seat zero after a host handover. The offline
        // room checks its own keyboard chair before issuing a local pairing.
        if seat >= 8 {
            return Err("Select an opponent chair to pair.".into());
        }
        let key = if agent.is_none() {
            Some(ipc::secret()?)
        } else {
            None
        };
        let id = {
            let mut state = self.hub.state();
            if state.closed {
                return Err("The table has closed.".into());
            }
            if state.started && !state.live.contains_key(&seat) {
                return Err("The chair was not assigned to MCP when the table opened.".into());
            }
            if state.bindings.contains_key(&seat) || state.pairing.contains_key(&seat) {
                return Err("Revoke the current pairing first.".into());
            }
            state.generation = state.generation.saturating_add(1);
            let generation = state.generation;
            state.pairing.insert(seat, generation);
            ipc::Id {
                table: self.hub.id,
                seat,
                generation,
            }
        };
        let stored = key.as_ref().map_or(Ok(()), |key| id.store(key));
        let mut state = self.hub.state();
        let still_wanted = state.pairing.get(&seat) == Some(&id.generation);
        if still_wanted {
            state.pairing.remove(&seat);
        }
        stored?;
        if !still_wanted {
            drop(state);
            if key.is_some() {
                id.remove();
            }
            return Err("The host withdrew this pairing.".into());
        }
        let mut binding = Binding::new(id, key, reports && self.hub.report_destination.is_some());
        if let Some((format, deck)) = state.context.get(&seat) {
            binding.format = *format;
            binding.deck = deck.clone();
        }
        if let Some(agent) = agent {
            agent.attach(&self.hub, &mut binding)?;
        }
        if let Some(generation) = state.live.get(&seat).copied() {
            state.enqueue_replace(seat, generation, id.generation);
        }
        let details = binding.pairing();
        state.bindings.insert(seat, binding);
        Ok(details)
    }

    /// Read the UI's public pairing details for this chair.
    #[must_use]
    pub fn pairing(&self, seat: u8) -> Option<Pairing> {
        self.hub.state().bindings.get(&seat).map(Binding::pairing)
    }

    /// Approve exactly the companion instance shown in the local UI.
    pub fn approve(&self, seat: u8, request: Uuid) -> bool {
        let mut state = self.hub.state();
        let Some(binding) = state.bindings.get_mut(&seat) else {
            return false;
        };
        if binding.pending != Some(request) || !binding.recent() {
            return false;
        }
        binding.pending = None;
        binding.approved = Some(request);
        binding.changed();
        true
    }

    /// Immediately revoke access and queue a generation change for a running game.
    pub fn revoke(&self, seat: u8) {
        self.revoke_if(seat, None);
    }

    /// Withdraw this pairing if the given invitation still owns the chair.
    pub fn revoke_pairing(&self, seat: u8, id: &str) {
        self.revoke_if(seat, Some(id));
    }

    fn revoke_if(&self, seat: u8, id: Option<&str>) {
        let mut state = self.hub.state();
        if let Some(id) = id {
            if state
                .bindings
                .get(&seat)
                .is_none_or(|binding| binding.id.to_string() != id)
            {
                return;
            }
        } else {
            state.pairing.remove(&seat);
        }
        let Some(binding) = state.bindings.remove(&seat) else {
            return;
        };
        let retired = binding.key.is_some().then_some(binding.id);
        drop(binding);
        if let Some(generation) = state.live.get(&seat).copied() {
            state.generation = state.generation.saturating_add(1);
            let next_generation = state.generation;
            state.enqueue_replace(seat, generation, next_generation);
        }
        drop(state);
        delete_keys(retired.into_iter().collect());
    }

    /// Freeze the external chairs for the game that is about to start.
    pub fn external(&self) -> Vec<ExternalSeat> {
        let mut state = self.hub.state();
        let seats: Vec<_> = state
            .bindings
            .values()
            .filter(|binding| binding.pairing().ready)
            .map(|binding| ExternalSeat {
                seat: PlayerId::new(binding.id.seat),
                generation: binding.id.generation,
            })
            .collect();
        state.started = true;
        state.live = seats
            .iter()
            .map(|seat| (seat.seat.get(), seat.generation))
            .collect();
        seats
    }

    /// Install each external chair's own deck composition and the real game format.
    /// The public agent API uses this for card and rule choices.
    pub fn configure_game(&self, preset: &GamePreset) {
        let mut state = self.hub.state();
        let seats: Vec<_> = state.live.keys().copied().collect();
        for seat in seats {
            let Some(chair) = preset.seats.get(usize::from(seat)) else {
                continue;
            };
            let deck = DeckList {
                name: String::new(),
                main: deck_cards(&chair.deck),
                sideboard: deck_cards(&chair.sideboard),
                commanders: deck_cards(&chair.commanders),
            };
            state.configure_seat(seat, preset.format, deck);
        }
    }

    pub(super) fn configure_seat(&self, seat: u8, format: FormatId, deck: DeckList) {
        self.hub.state().configure_seat(seat, format, deck);
    }

    pub(super) fn take_command(&self) -> Option<Command> {
        self.hub.state().commands.pop_front()
    }

    pub(super) fn withdraw_offer(&self, seat: u8, decision: Option<u64>) {
        let mut state = self.hub.state();
        if let Some(binding) = state.bindings.get_mut(&seat)
            && binding.has_offer(decision)
        {
            binding.offer = None;
            binding.changed();
        }
    }

    /// Take queued commands without waiting for rules or I/O.
    pub fn commands(&self) -> Vec<Command> {
        self.hub.state().commands.drain(..).collect()
    }

    /// Preserve command order when the owned worker's queue is temporarily full.
    pub fn requeue(&self, command: Command) {
        let mut state = self.hub.state();
        if let Command::Submit {
            seat, generation, ..
        } = &command
            && state
                .bindings
                .get(&seat.get())
                .is_none_or(|b| b.id.generation != *generation || b.terminal.is_some())
        {
            return;
        }
        state.commands.push_front(command);
    }

    /// Deliver only the private worker's routed seat events.
    pub fn events(&self, events: impl IntoIterator<Item = ExternalEvent>) {
        let mut state = self.hub.state();
        for event in events {
            state.event(event);
        }
    }

    /// Withdraw every grant if the local game authority exits.
    pub fn close(&self) {
        let mut state = self.hub.state();
        state.closed = true;
        state.pairing.clear();
        state.live.clear();
        state.context.clear();
        state.commands.clear();
        let retired = std::mem::take(&mut state.bindings)
            .into_values()
            .filter_map(|binding| binding.key.is_some().then_some(binding.id))
            .collect();
        drop(state);
        if let Ok(mut stop) = self.lifetime.stop.lock() {
            stop.take();
        }
        delete_keys(retired);
    }
}

fn delete_keys(retired: Vec<ipc::Id>) {
    if !retired.is_empty() {
        let _ = std::thread::Builder::new()
            .name("baylee-mcp-unpair".into())
            .spawn(move || retired.into_iter().for_each(ipc::Id::remove));
    }
}

fn deck_cards(entries: &[DeckEntry]) -> Vec<DeckCard> {
    let mut quantities = BTreeMap::new();
    for entry in entries {
        *quantities.entry(entry.card).or_insert(0) += 1;
    }
    quantities
        .into_iter()
        .map(|(card, count)| DeckCard { card, count })
        .collect()
}

fn narrator(request: &Request) -> Narrator {
    Narrator::styled(
        &request.context,
        Style {
            deck: DeckText::Names,
            ..Style::default()
        },
    )
}

async fn listen(mut listener: ipc::Listener, hub: Arc<Hub>, mut closed: oneshot::Receiver<()>) {
    let mut connections = JoinSet::new();
    loop {
        tokio::select! {
            _ = &mut closed => break,
            result = listener.accept(), if connections.len() < MAX_CONNECTIONS => {
                match result {
                    Ok(conn) => {
                        let hub = Arc::clone(&hub);
                        connections.spawn(async move { let _ = ipc::serve(conn, hub).await; });
                    }
                    Err(_) => tokio::time::sleep(Duration::from_millis(100)).await,
                }
            }
            _ = connections.join_next(), if !connections.is_empty() => {}
        }
    }
    connections.shutdown().await;
    let bindings = std::mem::take(&mut hub.state().bindings);
    for (_, binding) in bindings {
        if binding.key.is_some() {
            binding.id.remove();
        }
    }
}

#[derive(Default)]
struct State {
    generation: u64,
    started: bool,
    closed: bool,
    pairing: BTreeMap<u8, u64>,
    bindings: BTreeMap<u8, Binding>,
    live: BTreeMap<u8, u64>,
    context: BTreeMap<u8, (FormatId, DeckList)>,
    commands: VecDeque<Command>,
}

impl State {
    fn configure_seat(&mut self, seat: u8, format: FormatId, deck: DeckList) {
        if let Some(binding) = self.bindings.get_mut(&seat) {
            binding.format = format;
            binding.deck = deck.clone();
            binding.setup.started(format);
        }
        self.context.insert(seat, (format, deck));
    }

    fn enqueue_replace(&mut self, seat: u8, generation: u64, next_generation: u64) {
        self.commands.retain(|command| match command {
            Command::Submit { seat: who, .. } => who.get() != seat,
            Command::Replace { .. } => true,
        });
        self.commands.push_back(Command::Replace {
            seat: PlayerId::new(seat),
            generation,
            next_generation,
        });
        self.live.insert(seat, next_generation);
    }

    fn event(&mut self, event: ExternalEvent) {
        let (seat, generation) = match &event {
            ExternalEvent::Static {
                seat, generation, ..
            }
            | ExternalEvent::State {
                seat, generation, ..
            }
            | ExternalEvent::Receipt {
                seat, generation, ..
            }
            | ExternalEvent::Terminal {
                seat, generation, ..
            }
            | ExternalEvent::Log {
                seat, generation, ..
            } => (seat.get(), *generation),
        };
        let Some(binding) = self
            .bindings
            .get_mut(&seat)
            .filter(|b| b.id.generation == generation)
        else {
            return;
        };
        // The local worker publishes the final state before its receipt
        // in the same frame. Only that acknowledgement can still matter.
        if binding.terminal.is_some() && !matches!(event, ExternalEvent::Receipt { .. }) {
            return;
        }
        match event {
            ExternalEvent::Static { statics, .. } => binding.statics = Some(statics),
            ExternalEvent::State { view, decision, .. } => binding.observe(view, decision),
            ExternalEvent::Log { tail, .. } => binding.untold.push(tail),
            ExternalEvent::Receipt {
                request, status, ..
            } => {
                binding.received(request, status);
            }
            ExternalEvent::Terminal { result, .. } => {
                self.commands.retain(
                    |cmd| !matches!(cmd, Command::Submit { seat: who, .. } if who.get() == seat),
                );
                binding.finish(serde_json::to_value(result).unwrap_or(Value::Null));
            }
        }
        if let Some(command) = binding.continue_payment() {
            self.commands.push_back(command);
        }
        binding.changed();
    }
}

pub(super) struct Hub {
    id: Uuid,
    state: Mutex<State>,
    report_destination: Option<ReportDestination>,
}

impl Hub {
    fn new(report_destination: Option<ReportDestination>) -> Self {
        Self {
            id: Uuid::now_v7(),
            state: Mutex::new(State::default()),
            report_destination,
        }
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    pub fn key(&self, id: ipc::Id) -> Option<ipc::Key> {
        self.state()
            .bindings
            .get(&id.seat)
            .filter(|binding| binding.id == id)
            .and_then(|binding| binding.key.clone())
    }

    pub async fn call(self: &Arc<Self>, id: ipc::Id, instance: Uuid, call: Call) -> Value {
        if let Call::Ready(options) = &call {
            return self.ready(id, instance, options).await;
        }
        let (mut changes, access) = {
            let mut state = self.state();
            let Some(binding) = state
                .bindings
                .get_mut(&id.seat)
                .filter(|b| b.id == id && b.approved == Some(instance))
            else {
                return status("not_approved");
            };
            binding.last_seen = Some(Instant::now());
            (binding.signal.subscribe(), Arc::clone(&binding.waiter))
        };
        match call {
            Call::Next(read) => {
                let Ok(_permit) = access.try_acquire_owned() else {
                    return status("busy");
                };
                self.next(id, &mut changes, read, None).await
            }
            Call::Submit(submit) => {
                let Ok(_permit) = access.try_acquire_owned() else {
                    return status("busy");
                };
                self.submit(id, &mut changes, submit).await
            }
            Call::Lookup(lookup) => {
                if lookup.name.is_empty() || lookup.name.len() > 256 {
                    return status("invalid_card_name");
                }
                baylee_seat::lookup::compiled(&lookup.name).map_or_else(
                    || status("card_not_found"),
                    |text| json!({ "status": "ok", "text": text }),
                )
            }
            Call::Report(report) => self.report(id, report).await,
            Call::Setup(_) => self.setup_view(id),
            Call::Import(input) => self.import_deck(id, input).await,
            Call::SetDeck(input) => self.set_deck(id, input).await,
            Call::Select(input) => self.select_deck(id, &input.deck_id).await,
            Call::Profile(input) => self.profile(id, input.into()).await,
            Call::Stops(input) => {
                let mut state = self.state();
                state
                    .bindings
                    .get_mut(&id.seat)
                    .filter(|binding| binding.id == id)
                    .map_or_else(|| status("expired"), |binding| binding.stops(&input))
            }
            Call::Ready(_) => status("waiting"),
        }
    }

    async fn ready(&self, id: ipc::Id, instance: Uuid, options: &Ready) -> Value {
        let mut changes = {
            let mut state = self.state();
            if state.bindings.values().any(|binding| {
                binding.id != id
                    && (binding.approved == Some(instance)
                        || (binding.pending == Some(instance) && binding.recent()))
            }) {
                return status("instance_already_in_another_seat");
            }
            let Some(binding) = state.bindings.get_mut(&id.seat).filter(|b| b.id == id) else {
                return status("expired");
            };
            if binding
                .approved
                .is_some_and(|approved| approved != instance)
                || (binding.recent() && binding.pending.is_some_and(|pending| pending != instance))
            {
                return status("already_paired");
            }
            binding.last_seen = Some(Instant::now());
            if binding.approved.is_none() {
                binding.pending = Some(instance);
            }
            binding.signal.subscribe()
        };
        let deadline = tokio::time::Instant::now() + Duration::from_millis(u64::from(WAIT));
        loop {
            let _ = changes.borrow_and_update();
            {
                let mut state = self.state();
                // Replacement companions join an existing game. There is
                // no setup phase for them, even with the waiting-room prompt.
                let in_game = state.context.contains_key(&id.seat);
                let Some(binding) = state.bindings.get_mut(&id.seat).filter(|b| b.id == id) else {
                    return status("expired");
                };
                if binding.approved == Some(instance) {
                    binding.last_seen = Some(Instant::now());
                    binding.changed();
                    if options.setup_only && !in_game {
                        binding.confirmed = false;
                        return json!({
                            "status":"configuring",
                            "seat":format!("P{}", id.seat + 1),
                            "reports":binding.reports,
                        });
                    }
                    if let Some(problem) = binding.setup.ready_problem() {
                        return status(problem);
                    }
                    binding.confirmed = true;
                    binding.changed();
                    // Left out, the rail stays as it is: a seat that set its
                    // stops and then calls `seat_ready` again after an edit
                    // keeps them.
                    match options.priority_rail {
                        Some(true) => {
                            binding.rail.get_or_insert_with(WakeFilter::default);
                        }
                        Some(false) => binding.rail = None,
                        None => {}
                    }
                    return json!({
                        "status": "ready",
                        "seat": format!("P{}", id.seat + 1),
                        "reports": binding.reports,
                        "priority_rail": binding.rail.is_some(),
                        "stops": binding::stops_value(binding.rail.as_ref()),
                    });
                }
            }
            if !changed(&mut changes, deadline).await {
                return json!({ "status": "approval_required", "instance": instance });
            }
        }
    }

    async fn next(
        &self,
        id: ipc::Id,
        changes: &mut watch::Receiver<u64>,
        read: Read,
        after: Option<u64>,
    ) -> Value {
        let deadline =
            tokio::time::Instant::now() + Duration::from_millis(u64::from(read.wait_ms.min(WAIT)));
        let destination = self.report_destination.as_ref();
        loop {
            let _ = changes.borrow_and_update();
            {
                let mut state = self.state();
                let Some(binding) = state.bindings.get_mut(&id.seat).filter(|b| b.id == id) else {
                    return status("expired");
                };
                if let Some(command) = binding.standing() {
                    state.commands.push_back(command);
                } else if let Some(reply) = binding.reply(&read, after, destination) {
                    return reply;
                }
            }
            if !changed(changes, deadline).await {
                let mut state = self.state();
                return state
                    .bindings
                    .get_mut(&id.seat)
                    .filter(|b| b.id == id)
                    .map_or_else(
                        || status("expired"),
                        |b| {
                            b.reply(&read, after, destination)
                                .unwrap_or_else(|| status("waiting"))
                        },
                    );
            }
        }
    }

    async fn submit(
        &self,
        id: ipc::Id,
        changes: &mut watch::Receiver<u64>,
        submit: Submit,
    ) -> Value {
        {
            let mut state = self.state();
            let Some(binding) = state.bindings.get_mut(&id.seat).filter(|b| b.id == id) else {
                return status("expired");
            };
            #[cfg(feature = "hosted-http")]
            if let (Some(ReportDestination::Runner(runner)), Some(note), Some(offer)) =
                (&self.report_destination, &submit.note, &binding.offer)
            {
                runner.note(offer.request.view.turn, note);
            }
            match binding.prepare(&submit) {
                Ok(Some((worker_request, action))) => state.commands.push_back(Command::Submit {
                    seat: PlayerId::new(id.seat),
                    generation: id.generation,
                    decision: submit.decision_id,
                    request: worker_request,
                    action,
                }),
                Ok(None) => {}
                Err(why) => return status(why),
            }
        }
        // Share the long-poll budget with a multi-action payment. Keep the
        // whole call within the companion's 30 second IPC timeout.
        let budget = Duration::from_millis(u64::from(submit.wait_ms.min(WAIT)));
        let first = tokio::time::Instant::now() + Duration::from_secs(3);
        let deadline = first + budget;
        let (receipt, effect) = loop {
            let _ = changes.borrow_and_update();
            let until = {
                let state = self.state();
                let Some(binding) = state.bindings.get(&id.seat).filter(|b| b.id == id) else {
                    return status("expired");
                };
                let Some(receipt) = binding.moves.get(&submit.request_id) else {
                    return status("outcome_unknown");
                };
                if let Some(status) = receipt.status {
                    break (status, receipt.effect);
                }
                if receipt.first_pending() {
                    first
                } else {
                    deadline
                }
            };
            if !changed(changes, until).await {
                return status("receipt_pending");
            }
        };
        let accepted = receipt == ExternalStatus::Accepted;
        let remaining = budget.min(deadline.saturating_duration_since(tokio::time::Instant::now()));
        let next = self
            .next(
                id,
                changes,
                Read {
                    wait_ms: if accepted {
                        u32::try_from(remaining.as_millis()).unwrap_or(WAIT)
                    } else {
                        0
                    },
                    full: false,
                    last_decision_id: Some(submit.decision_id),
                },
                accepted.then_some(submit.decision_id),
            )
            .await;
        let mut reply = json!({ "status": receipt_status(receipt), "request_id": submit.request_id, "next": next });
        if let Some(effect) = effect {
            reply["effect"] = json!(effect);
        }
        reply
    }
}

async fn changed(changes: &mut watch::Receiver<u64>, until: tokio::time::Instant) -> bool {
    matches!(
        tokio::time::timeout_at(until, changes.changed()).await,
        Ok(Ok(()))
    )
}

fn status(name: &'static str) -> Value {
    json!({ "status": name })
}

fn receipt_status(receipt: ExternalStatus) -> &'static str {
    match receipt {
        ExternalStatus::Accepted => "accepted",
        ExternalStatus::Illegal => "illegal",
        ExternalStatus::Stale => "stale",
        ExternalStatus::Expired => "expired",
        ExternalStatus::Conflict => "conflict",
        ExternalStatus::OutcomeUnknown => "outcome_unknown",
    }
}

#[cfg(test)]
mod tests;
