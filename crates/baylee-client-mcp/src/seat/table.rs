use super::{Answer, Call, Read, Ready, Report, Submit, ipc};
use baylee_core::{ids::PlayerId, preset::FormatId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_local_link::external::{ExternalEvent, ExternalSeat, ExternalStatus};
use baylee_seat::{
    DeckList, GameContext, Request, WakeFilter,
    narrator::{Act, Decision, Narrator},
    wake::{Orders, Verdict},
};
use baylee_view::{GameStatic, PlayerView};
use serde_json::{Value, json};
use std::collections::{BTreeMap, VecDeque};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, oneshot, watch};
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
    /// Companion argument. The secret lives in the OS credential store.
    pub id: String,
    /// The approved instance has checked in recently.
    pub ready: bool,
    /// The host has approved a companion for this pairing.
    pub approved: bool,
    /// This instance may submit private report drafts.
    pub reports: bool,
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

/// Keeps the local listener and seat grants alive for a single offline table.
#[derive(Clone)]
pub struct Table {
    hub: Arc<Hub>,
    lifetime: Arc<Lifetime>,
}

struct Lifetime {
    stop: Mutex<Option<oneshot::Sender<()>>>,
}

impl Table {
    /// Launch the private listener. Reports, when allowed, go to this local directory.
    ///
    /// # Errors
    /// The platform listener or its worker failed to start.
    pub fn open(report_directory: Option<PathBuf>) -> Result<Self, String> {
        let hub = Arc::new(Hub {
            id: Uuid::now_v7(),
            state: Mutex::new(State::default()),
            report_directory,
        });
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

    /// Issue a new seat pairing. The UI confirms the requesting instance separately.
    ///
    /// # Errors
    /// The chair is invalid, already registered, or its credential could not be stored.
    pub fn pair(&self, seat: u8, reports: bool) -> Result<Pairing, String> {
        if !(1..8).contains(&seat) {
            return Err("Select an opponent chair to pair.".into());
        }
        let key = ipc::secret()?;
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
        let stored = id.store(&key);
        let mut state = self.hub.state();
        let still_wanted = state.pairing.get(&seat) == Some(&id.generation);
        if still_wanted {
            state.pairing.remove(&seat);
        }
        stored?;
        if !still_wanted {
            drop(state);
            id.remove();
            return Err("The host withdrew this pairing.".into());
        }
        if let Some(generation) = state.live.get(&seat).copied() {
            state.enqueue_replace(seat, generation, id.generation);
        }
        let binding = Binding::new(id, key, reports && self.hub.report_directory.is_some());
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
            if !state
                .bindings
                .get(&seat)
                .is_some_and(|binding| binding.id.to_string() == id)
            {
                return;
            }
        } else {
            state.pairing.remove(&seat);
        }
        let Some(binding) = state.bindings.remove(&seat) else {
            return;
        };
        let retired = binding.id;
        drop(binding);
        if let Some(generation) = state.live.get(&seat).copied() {
            state.generation = state.generation.saturating_add(1);
            let next_generation = state.generation;
            state.enqueue_replace(seat, generation, next_generation);
        }
        drop(state);
        delete_keys(vec![retired]);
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
            && !state
                .bindings
                .get(&seat.get())
                .is_some_and(|b| b.id.generation == *generation)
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
        state.commands.clear();
        let retired = std::mem::take(&mut state.bindings)
            .into_values()
            .map(|binding| binding.id)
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
        binding.id.remove();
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
    commands: VecDeque<Command>,
}

impl State {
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
            } => (seat.get(), *generation),
        };
        let Some(binding) = self
            .bindings
            .get_mut(&seat)
            .filter(|b| b.id.generation == generation)
        else {
            return;
        };
        match event {
            ExternalEvent::Static { statics, .. } => binding.statics = Some(statics),
            ExternalEvent::State { view, decision, .. } => binding.observe(view, decision),
            ExternalEvent::Receipt {
                request, status, ..
            } => {
                binding.received(request, status);
            }
            ExternalEvent::Terminal { result, .. } => {
                binding.offer = None;
                binding.terminal = Some(serde_json::to_value(result).unwrap_or(Value::Null));
            }
        }
        binding.changed();
    }
}

struct Receipt {
    decision: u64,
    answer: Answer,
    status: Option<ExternalStatus>,
    mana_step: bool,
    worker_request: u64,
}

struct StandingOrders {
    request: u64,
    view: PlayerView,
    teams: Vec<Option<u8>>,
    action: PlayerAction,
    orders: Orders,
}

struct ReportReceipt {
    id: Uuid,
    claim: Report,
    saved: bool,
}

struct Offer {
    request: Request,
    wake: Option<baylee_seat::narrator::Wake>,
    base: Option<u64>,
    rail_checked: bool,
}

struct Binding {
    id: ipc::Id,
    key: ipc::Key,
    pending: Option<Uuid>,
    approved: Option<Uuid>,
    last_seen: Option<Instant>,
    reports: bool,
    signal: watch::Sender<u64>,
    waiter: Arc<Semaphore>,
    statics: Option<Box<GameStatic>>,
    navigator: Option<Narrator>,
    delivered: Option<u64>,
    offer: Option<Offer>,
    terminal: Option<Value>,
    highest_request: u64,
    moves: BTreeMap<u64, Receipt>,
    sequence: u64,
    rail: Option<WakeFilter>,
    pending_orders: Option<StandingOrders>,
    automatic: Option<(u64, u64)>,
    automatic_count: u32,
    evidence: BTreeMap<u64, Request>,
    filed: BTreeMap<u64, ReportReceipt>,
}

impl Binding {
    fn new(id: ipc::Id, key: ipc::Key, reports: bool) -> Self {
        Self {
            id,
            key,
            reports,
            pending: None,
            approved: None,
            last_seen: None,
            signal: watch::channel(0).0,
            waiter: Arc::new(Semaphore::new(1)),
            statics: None,
            navigator: None,
            delivered: None,
            offer: None,
            terminal: None,
            highest_request: 0,
            moves: BTreeMap::new(),
            sequence: 0,
            rail: None,
            pending_orders: None,
            automatic: None,
            automatic_count: 0,
            evidence: BTreeMap::new(),
            filed: BTreeMap::new(),
        }
    }

    fn changed(&self) {
        self.signal
            .send_modify(|current| *current = current.wrapping_add(1));
    }

    fn recent(&self) -> bool {
        self.last_seen.is_some_and(|seen| seen.elapsed() < LIVE)
    }

    fn pairing(&self) -> Pairing {
        Pairing {
            id: self.id.to_string(),
            ready: self.approved.is_some() && self.recent(),
            approved: self.approved.is_some(),
            reports: self.reports,
            pending_request: self.pending.filter(|_| self.recent()),
        }
    }

    fn observe(&mut self, view: Box<PlayerView>, decision: Option<(u64, Box<Pending>)>) {
        let Some((question, pending)) = decision else {
            self.offer = None;
            return;
        };
        if self
            .offer
            .as_ref()
            .is_some_and(|offer| offer.request.question == question)
        {
            return;
        }
        let Some(statics) = &self.statics else {
            return;
        };
        let context = Arc::new(GameContext {
            game_id: self.id.table.to_string(),
            seat: view.seat,
            seats: u8::try_from(statics.seats.len()).unwrap_or_default(),
            teams: statics.seats.iter().map(|seat| seat.team).collect(),
            format: FormatId::Freeform,
            deck: DeckList::default(),
            decision_secs: statics.decision_secs,
        });
        let request = Request {
            context,
            question,
            view: *view,
            pending: *pending,
            log: baylee_view::LogTail::default(),
            budget: Duration::from_secs(300),
            retry: None,
            continuing: false,
            held: None,
            note: None,
        };
        self.offer = Some(Offer {
            request,
            wake: None,
            base: None,
            rail_checked: false,
        });
    }

    fn standing(&mut self) -> Option<Command> {
        let offer = self.offer.as_mut()?;
        if offer.rail_checked
            || offer.wake.is_some()
            || self.automatic.is_some()
            || offer.request.pending.asked() != Some(offer.request.view.seat)
        {
            return None;
        }
        let filter = self.rail.as_mut()?;
        offer.rail_checked = true;
        let Verdict::Standing { action, .. } = filter.judge(
            &offer.request.view,
            &offer.request.pending,
            &offer.request.context.teams,
        ) else {
            return None;
        };
        self.sequence += 1;
        self.automatic = Some((self.sequence, offer.request.question));
        Some(Command::Submit {
            seat: PlayerId::new(self.id.seat),
            generation: self.id.generation,
            decision: offer.request.question,
            request: self.sequence,
            action,
        })
    }

    fn received(&mut self, request: u64, status: ExternalStatus) {
        if let Some((id, question)) = self.automatic
            && id == request
        {
            self.automatic = None;
            if status == ExternalStatus::Accepted {
                self.automatic_count = self.automatic_count.saturating_add(1);
                if self
                    .offer
                    .as_ref()
                    .is_some_and(|offer| offer.request.question == question)
                {
                    self.offer = None;
                }
            }
            return;
        }
        if let Some(receipt) = self
            .moves
            .values_mut()
            .find(|r| r.worker_request == request)
        {
            receipt.status = Some(status);
        }
        if self
            .pending_orders
            .as_ref()
            .is_some_and(|orders| orders.request == request)
            && let Some(orders) = self.pending_orders.take()
            && status == ExternalStatus::Accepted
            && let Some(rail) = self.rail.as_mut()
        {
            rail.apply_orders(None, Some(orders.orders), 0, &orders.view, &orders.teams);
            rail.heard(&orders.view, &orders.action);
        }
    }

    fn reply(&mut self, read: &Read, after: Option<u64>) -> Option<Value> {
        if let Some(result) = &self.terminal {
            return Some(json!({ "status": "terminal", "result": result }));
        }
        let offer = self.offer.as_mut()?;
        if after == Some(offer.request.question)
            || self
                .automatic
                .is_some_and(|(_, q)| q == offer.request.question)
        {
            return None;
        }
        let narrator = self
            .navigator
            .get_or_insert_with(|| Narrator::new(&offer.request.context));
        let basis = read.last_decision_id;
        let repeat = offer.wake.is_some() && (basis == offer.base || basis == self.delivered);
        let full = read.full || basis.is_none() || (basis != self.delivered && !repeat);
        if full {
            narrator.forget_cards();
            narrator.tell_whole_board();
            offer.wake = None;
        }
        if offer.wake.is_none() {
            offer.base = basis;
        }
        let wake = offer
            .wake
            .get_or_insert_with(|| narrator.wake(&offer.request, &[], None));
        self.delivered = Some(offer.request.question);
        if self.reports {
            self.evidence
                .entry(offer.request.question)
                .or_insert_with(|| offer.request.clone());
            while self.evidence.len() > RECEIPTS {
                self.evidence.pop_first();
            }
        }
        let kind = if matches!(offer.request.pending, Pending::Priority { .. }) {
            "priority"
        } else {
            baylee_seat::scripted::kind(&offer.request.pending)
        };
        let mut reply = json!({
            "status": "decision",
            "kind": kind,
            "decision_id": offer.request.question,
            "player": offer.request.pending.asked().map(|p| format!("P{}", p.get() + 1)),
            "text": wake.text,
        });
        if self.automatic_count != 0 {
            reply["automatic_actions"] = json!(self.automatic_count);
            self.automatic_count = 0;
        }
        Some(reply)
    }

    fn prepare(&mut self, submit: &Submit) -> Result<Option<(u64, PlayerAction)>, &'static str> {
        if submit.request_id == 0 {
            return Err("invalid_request_id");
        }
        if let Some(receipt) = self.moves.get(&submit.request_id) {
            return if receipt.decision == submit.decision_id && receipt.answer == submit.answer {
                Ok(None)
            } else {
                Err("conflict")
            };
        }
        if submit.request_id <= self.highest_request {
            return Err("outcome_unknown");
        }
        let offer = self
            .offer
            .as_ref()
            .filter(|o| o.request.question == submit.decision_id)
            .ok_or("stale")?;
        let menu = &offer.wake.as_ref().ok_or("read_decision_first")?.menu;
        let Value::Object(mut answer) =
            serde_json::to_value(&submit.answer).map_err(|_| "invalid_answer")?
        else {
            return Err("unsupported_answer_field");
        };
        answer.insert("ask".into(), json!(format!("q{}", submit.decision_id)));
        let decision =
            Decision::from_json_answer(&Value::Object(answer)).map_err(|_| "invalid_answer")?;
        if (self.rail.is_none() || offer.request.pending.asked() != Some(offer.request.view.seat))
            && (decision.until.is_some() || decision.react.is_some())
        {
            return Err("priority_rail_disabled");
        }
        let resolved = menu.resolve(&decision).map_err(|_| "illegal")?;
        let mana_step = matches!(&resolved.act, Act::Taps { steps, .. } if !steps.is_empty());
        let action = resolved.act.first();
        self.sequence += 1;
        if self.rail.is_some() && offer.request.pending.asked() == Some(offer.request.view.seat) {
            self.pending_orders = Some(StandingOrders {
                request: self.sequence,
                view: offer.request.view.clone(),
                teams: offer.request.context.teams.clone(),
                action: action.clone(),
                orders: Orders {
                    until: resolved.until,
                    react: resolved.react,
                },
            });
        }
        self.highest_request = submit.request_id;
        self.moves.insert(
            submit.request_id,
            Receipt {
                decision: submit.decision_id,
                answer: submit.answer.clone(),
                status: None,
                mana_step,
                worker_request: self.sequence,
            },
        );
        while self.moves.len() > RECEIPTS {
            if self
                .moves
                .first_key_value()
                .is_some_and(|(_, receipt)| receipt.status.is_none())
            {
                break;
            }
            self.moves.pop_first();
        }
        Ok(Some((self.sequence, action)))
    }
}

pub(super) struct Hub {
    id: Uuid,
    state: Mutex<State>,
    report_directory: Option<PathBuf>,
}

impl Hub {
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
            .map(|binding| Arc::clone(&binding.key))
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
            Call::Ready(_) => status("waiting"),
        }
    }

    async fn ready(&self, id: ipc::Id, instance: Uuid, options: &Ready) -> Value {
        let mut changes = {
            let mut state = self.state();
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
                let Some(binding) = state.bindings.get_mut(&id.seat).filter(|b| b.id == id) else {
                    return status("expired");
                };
                if binding.approved == Some(instance) {
                    if options.priority_rail {
                        binding.rail.get_or_insert_with(WakeFilter::default);
                    } else {
                        binding.rail = None;
                    }
                    return json!({ "status": "ready", "seat": format!("P{}", id.seat + 1), "reports": binding.reports, "priority_rail": options.priority_rail });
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
        loop {
            let _ = changes.borrow_and_update();
            {
                let mut state = self.state();
                let Some(binding) = state.bindings.get_mut(&id.seat).filter(|b| b.id == id) else {
                    return status("expired");
                };
                if let Some(command) = binding.standing() {
                    state.commands.push_back(command);
                } else if let Some(reply) = binding.reply(&read, after) {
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
                        |b| b.reply(&read, after).unwrap_or_else(|| status("waiting")),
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
            if binding
                .moves
                .values()
                .any(|receipt| receipt.status.is_none())
                && !binding.moves.contains_key(&submit.request_id)
            {
                return status("receipt_pending");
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
        let deadline = tokio::time::Instant::now() + Duration::from_secs(3);
        let (receipt, mana_step) = loop {
            let _ = changes.borrow_and_update();
            {
                let state = self.state();
                let Some(binding) = state.bindings.get(&id.seat).filter(|b| b.id == id) else {
                    return status("expired");
                };
                if let Some(receipt) = binding.moves.get(&submit.request_id)
                    && let Some(status) = receipt.status
                {
                    break (status, receipt.mana_step);
                }
            }
            if !changed(changes, deadline).await {
                return status("receipt_pending");
            }
        };
        let accepted = receipt == ExternalStatus::Accepted;
        let next = self
            .next(
                id,
                changes,
                Read {
                    wait_ms: if accepted { submit.wait_ms } else { 0 },
                    full: false,
                    last_decision_id: Some(submit.decision_id),
                },
                accepted.then_some(submit.decision_id),
            )
            .await;
        let mut reply = json!({ "status": receipt_status(receipt), "request_id": submit.request_id, "next": next });
        if accepted && mana_step {
            reply["effect"] = json!("mana_step_only");
        }
        reply
    }

    async fn report(self: &Arc<Self>, id: ipc::Id, report: Report) -> Value {
        if report.request_id == 0
            || !valid(&report.observed, 3000)
            || !valid(&report.expected, 3000)
            || report.citation.as_ref().is_some_and(|s| !valid(s, 800))
            || report.rule.as_ref().is_some_and(|s| !valid(s, 24))
        {
            return status("invalid_report");
        }
        let Some(directory) = self.report_directory.clone() else {
            return status("reporting_disabled");
        };
        let (report_id, evidence, move_status) = {
            let mut state = self.state();
            let Some(binding) = state
                .bindings
                .get_mut(&id.seat)
                .filter(|b| b.id == id && b.reports)
            else {
                return status("reporting_disabled");
            };
            if let Some(previous) = binding.filed.get(&report.request_id) {
                return if previous.claim != report {
                    status("conflict")
                } else if previous.saved {
                    json!({ "status": "saved_locally", "report_id": previous.id })
                } else {
                    status("report_pending")
                };
            }
            if binding.filed.len() >= MAX_REPORTS {
                return status("report_limit");
            }
            let Some(evidence) = binding.evidence.get(&report.decision_id).cloned() else {
                return status("unknown_evidence");
            };
            let report_id = Uuid::now_v7();
            let move_status = binding
                .moves
                .values()
                .rev()
                .find(|receipt| receipt.decision == report.decision_id)
                .and_then(|receipt| receipt.status)
                .map(receipt_status);
            binding.filed.insert(
                report.request_id,
                ReportReceipt {
                    id: report_id,
                    claim: report.clone(),
                    saved: false,
                },
            );
            (report_id, evidence, move_status)
        };
        let hub = Arc::clone(self);
        let request_id = report.request_id;
        tokio::spawn(async move {
            let saved = tokio::task::spawn_blocking(move || {
                let mut narrator = Narrator::new(&evidence.context);
                let full = narrator.wake(&evidence, &[], None);
                let text = json!({
                    "source": "mcp-seat", "untrusted": true, "status": "unverified",
                    "id": report_id, "build": baylee_build::short(), "seat": format!("P{}", id.seat + 1),
                    "claim": report, "seat_evidence": full.text, "move_status": move_status
                });
                save_report(&directory, report_id, &text)
            }).await.is_ok_and(|result| result.is_ok());
            if let Some(binding) = hub.state().bindings.get_mut(&id.seat).filter(|b| b.id == id) {
                if saved {
                    if let Some(receipt) = binding.filed.get_mut(&request_id) { receipt.saved = true; }
                } else {
                    binding.filed.remove(&request_id);
                }
            }
            if saved { json!({ "status": "saved_locally", "report_id": report_id }) }
            else { status("report_not_saved") }
        }).await.unwrap_or_else(|_| status("report_not_saved"))
    }
}

fn save_report(directory: &std::path::Path, id: Uuid, text: &Value) -> std::io::Result<()> {
    use std::io::Write as _;
    std::fs::create_dir_all(directory)?;
    let writer = tempfile::NamedTempFile::new_in(directory)?;
    let mut writer = std::io::BufWriter::new(writer);
    serde_json::to_writer(&mut writer, text).map_err(std::io::Error::other)?;
    writer.flush()?;
    let file = writer.into_inner().map_err(|e| e.into_error())?;
    file.persist_noclobber(directory.join(format!("{id}.json")))
        .map_err(|e| e.error)?;
    Ok(())
}

async fn changed(changes: &mut watch::Receiver<u64>, until: tokio::time::Instant) -> bool {
    matches!(
        tokio::time::timeout_at(until, changes.changed()).await,
        Ok(Ok(()))
    )
}

fn valid(value: &str, max: usize) -> bool {
    !value.trim().is_empty()
        && value.len() <= max
        && !value
            .chars()
            .any(|c| c.is_control() && c != '\n' && c != '\t')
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
