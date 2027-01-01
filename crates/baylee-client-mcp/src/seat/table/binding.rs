//! The state and accepted commands of one authorized seat.
use super::{
    Command, LIVE, Pairing, RECEIPTS, ipc, narrator,
    report::{Destination, Evidence, ReportReceipt},
};
use crate::seat::{Answer, Read, StopsInput, Submit};
use baylee_core::{ids::PlayerId, preset::FormatId};
use baylee_engine::choice::{Pending, PlayerAction};
use baylee_local_link::external::ExternalStatus;
use baylee_seat::{
    DeckList, GameContext, Request, WakeFilter,
    llm::{NamedTargets, Payment},
    narrator::{Decision, Narrator},
    wake::{Orders, Verdict, stop_id, stop_row},
};
use baylee_view::{GameStatic, PlayerView};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{Semaphore, watch};
use uuid::Uuid;

pub(super) struct Receipt {
    pub(super) decision: u64,
    answer: Answer,
    pub(super) status: Option<ExternalStatus>,
    pub(super) effect: Option<&'static str>,
    // One companion request can span several separately guarded actions.
    // Between an accepted tap and the next offer both fields (status and
    // worker_request) are empty. No other answer can start in that gap.
    worker_request: Option<u64>,
    worker_decision: u64,
}

impl Receipt {
    pub(super) fn first_pending(&self) -> bool {
        self.worker_request.is_some() && self.worker_decision == self.decision
    }
}

/// Stage the small filter instead of copying the entire board for each
/// tap. Only an accepted action commits it.
fn after_action(
    rail: Option<&WakeFilter>,
    request: &Request,
    action: &PlayerAction,
    orders: Option<Orders>,
) -> Option<WakeFilter> {
    let mut rail = rail?.clone();
    if request.pending.asked() != Some(request.view.seat) {
        return None;
    }
    if orders.is_some() {
        rail.apply_orders(None, orders, 0, &request.view, &request.context.teams);
    }
    rail.heard(&request.view, action);
    Some(rail)
}

pub(super) struct Offer {
    pub(super) request: Request,
    wake: Option<baylee_seat::narrator::Wake>,
    base: Option<u64>,
    rail_checked: bool,
}

pub(super) struct Binding {
    pub(super) api: Option<super::api::ApiStatus>,
    pub(super) setup: super::setup::Setup,
    pub(super) id: ipc::Id,
    pub(super) key: Option<ipc::Key>,
    pub(super) pending: Option<Uuid>,
    pub(super) approved: Option<Uuid>,
    pub(super) confirmed: bool,
    pub(super) last_seen: Option<Instant>,
    pub(super) reports: bool,
    pub(super) signal: watch::Sender<u64>,
    pub(super) waiter: Arc<Semaphore>,
    pub(super) statics: Option<Box<GameStatic>>,
    pub(super) format: FormatId,
    pub(super) deck: DeckList,
    navigator: Option<Narrator>,
    /// What the table told this seat since it last read. The narrator
    /// counts the lines: it skips one it has heard and marks a gap.
    pub(super) untold: Vec<baylee_view::LogTail>,
    delivered: Option<u64>,
    pub(super) offer: Option<Offer>,
    pub(super) terminal: Option<Value>,
    highest_request: u64,
    pub(super) moves: BTreeMap<u64, Receipt>,
    payment: Payment,
    targets: NamedTargets,
    paused_at: Option<u64>,
    payment_note: Option<String>,
    sequence: u64,
    pub(super) rail: Option<WakeFilter>,
    pending_rail: Option<WakeFilter>,
    automatic: Option<(u64, u64)>,
    automatic_count: u32,
    pub(super) evidence: BTreeMap<u64, Evidence>,
    pub(super) filed: BTreeMap<u64, ReportReceipt>,
}

impl Binding {
    pub(super) fn new(id: ipc::Id, key: Option<ipc::Key>, reports: bool) -> Self {
        Self {
            setup: super::setup::Setup::default(),
            api: None,
            id,
            key,
            reports,
            pending: None,
            approved: None,
            confirmed: false,
            last_seen: None,
            signal: watch::channel(0).0,
            waiter: Arc::new(Semaphore::new(1)),
            statics: None,
            format: FormatId::Freeform,
            deck: DeckList::default(),
            navigator: None,
            untold: Vec::new(),
            delivered: None,
            offer: None,
            terminal: None,
            highest_request: 0,
            moves: BTreeMap::new(),
            payment: Payment::default(),
            targets: NamedTargets::default(),
            paused_at: None,
            payment_note: None,
            sequence: 0,
            rail: None,
            pending_rail: None,
            automatic: None,
            automatic_count: 0,
            evidence: BTreeMap::new(),
            filed: BTreeMap::new(),
        }
    }

    pub(super) fn changed(&self) {
        self.signal
            .send_modify(|current| *current = current.wrapping_add(1));
    }

    pub(super) fn recent(&self) -> bool {
        self.last_seen.is_some_and(|seen| seen.elapsed() < LIVE)
    }

    pub(super) fn pairing(&self) -> Pairing {
        Pairing {
            api: self.api,
            id: self.id.to_string(),
            ready: self.confirmed && self.recent() && self.setup.ready_problem().is_none(),
            approved: self.approved.is_some(),
            connected: self.recent(),
            pending_request: self.pending.filter(|_| self.recent()),
        }
    }

    pub(super) fn observe(&mut self, view: Box<PlayerView>, decision: Option<(u64, Box<Pending>)>) {
        let Some((question, pending)) = decision else {
            self.offer = None;
            return;
        };
        if self
            .offer
            .as_ref()
            .is_some_and(|offer| question <= offer.request.question)
        {
            return;
        }
        let Some(statics) = &self.statics else {
            return;
        };
        // A replay of an already accepted action cannot advance a payment.
        if self
            .moves
            .get(&self.highest_request)
            .is_some_and(|receipt| {
                question < receipt.worker_decision
                    || (question == receipt.worker_decision
                        && receipt.worker_request.is_none()
                        && receipt.status.is_none_or(|s| s == ExternalStatus::Accepted))
            })
        {
            return;
        }
        if self.paused_at.is_some_and(|id| id != question) {
            // The question that needed a choice went away without an answer.
            self.payment = Payment::default();
            self.targets = NamedTargets::default();
            self.paused_at = None;
        }
        let context = Arc::new(GameContext {
            same_deck: self.setup.same_deck(),
            sides_in_play: view.table.is_some(),
            game_id: self.id.table.to_string(),
            seat: view.seat,
            seats: u8::try_from(statics.seats.len()).unwrap_or_default(),
            teams: statics.seats.iter().map(|seat| seat.team).collect(),
            format: self.format,
            deck: self.deck.clone(),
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

    pub(super) fn has_offer(&self, decision: Option<u64>) -> bool {
        self.offer
            .as_ref()
            .is_some_and(|offer| decision.is_none_or(|id| offer.request.question == id))
    }

    pub(super) fn standing(&mut self) -> Option<Command> {
        if self.submitting() || self.payment_note.is_some() || self.payment.active() {
            return None;
        }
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
        let decision = offer.request.question;
        self.automatic_action(decision, action)
    }

    pub(super) fn automatic_action(
        &mut self,
        decision: u64,
        action: PlayerAction,
    ) -> Option<Command> {
        if self.automatic.is_some()
            || self.submitting()
            || self.offer.as_ref()?.request.question != decision
        {
            return None;
        }
        self.sequence += 1;
        self.automatic = Some((self.sequence, decision));
        Some(Command::Submit {
            seat: PlayerId::new(self.id.seat),
            generation: self.id.generation,
            decision,
            request: self.sequence,
            action,
        })
    }

    pub(super) fn received(&mut self, request: u64, status: ExternalStatus) {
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
        let Some(receipt) = self
            .moves
            .get_mut(&self.highest_request)
            .filter(|r| r.worker_request == Some(request))
        else {
            return;
        };
        receipt.worker_request = None;
        let continued = receipt.worker_decision != receipt.decision;
        if status == ExternalStatus::Accepted {
            if continued {
                self.automatic_count = self.automatic_count.saturating_add(1);
            }
            if self
                .offer
                .as_ref()
                .is_some_and(|o| o.request.question == receipt.worker_decision)
            {
                self.offer = None;
            }
            if !self.payment.active() && !self.targets.active() {
                receipt.status = Some(status);
            }
        } else {
            receipt.status = Some(status);
            self.payment = Payment::default();
            self.targets = NamedTargets::default();
            if continued {
                receipt.effect = Some("payment_interrupted");
                self.payment_note = Some("The table refused a follow-up action. Check the current mana pool and available actions before choosing again.".into());
            }
        }
        if let Some(after) = self.pending_rail.take()
            && status == ExternalStatus::Accepted
            && self.rail.is_some()
        {
            self.rail = Some(after);
        }
    }

    fn submitting(&self) -> bool {
        self.moves
            .get(&self.highest_request)
            .is_some_and(|r| r.status.is_none())
    }

    pub(super) fn finish(&mut self, result: Value) {
        self.terminal = Some(result);
        self.offer = None;
        self.pending_rail = None;
        if let Some(receipt) = self.moves.get_mut(&self.highest_request)
            && receipt.status.is_none()
        {
            if self.payment.active() || self.targets.active() {
                receipt.effect = Some("payment_interrupted");
            }
            // A receipt in this batch can still settle the matching action.
            receipt.status = Some(if receipt.worker_request.is_some() {
                ExternalStatus::OutcomeUnknown
            } else {
                ExternalStatus::Accepted
            });
        }
        self.payment = Payment::default();
        self.targets = NamedTargets::default();
    }

    /// Either frame can arrive first. Only the pair of an accepted action
    /// and a newer offer can produce the next guarded command.
    pub(super) fn continue_payment(&mut self) -> Option<Command> {
        let receipt = self.moves.get_mut(&self.highest_request)?;
        if receipt.status.is_some() || receipt.worker_request.is_some() {
            return None;
        }
        let offer = self.offer.as_ref()?;
        let next = &offer.request;
        if next.question <= receipt.worker_decision {
            return None;
        }
        let paying = self.payment.active();
        let step = if paying {
            self.payment.advance(next)
        } else {
            self.targets.advance(next).map_err(str::to_owned)
        };
        let action = match step {
            Ok(Some(action)) => action,
            Ok(None) if paying => {
                receipt.status = Some(ExternalStatus::Accepted);
                receipt.effect = Some("payment_choice");
                self.paused_at = Some(next.question);
                return None;
            }
            Ok(None) => {
                // Another choice (e.g. mode or X) precedes targeting. Hand
                // control back before using hints on a different cast.
                self.targets = NamedTargets::default();
                receipt.status = Some(ExternalStatus::Accepted);
                return None;
            }
            Err(note) => {
                self.targets = NamedTargets::default();
                self.payment_note = Some(note);
                receipt.status = Some(ExternalStatus::Accepted);
                receipt.effect = Some(if paying {
                    "payment_interrupted"
                } else {
                    "choose_targets"
                });
                return None;
            }
        };
        if let Some(narrator) = &mut self.navigator {
            narrator.note_priority(next);
        }
        self.sequence += 1;
        receipt.worker_request = Some(self.sequence);
        receipt.worker_decision = next.question;
        self.pending_rail = after_action(self.rail.as_ref(), next, &action, None);
        Some(Command::Submit {
            seat: PlayerId::new(self.id.seat),
            generation: self.id.generation,
            decision: next.question,
            request: self.sequence,
            action,
        })
    }

    pub(super) fn reply(
        &mut self,
        read: &Read,
        after: Option<u64>,
        destination: Option<&Destination>,
    ) -> Option<Value> {
        if let Some(result) = &self.terminal {
            return Some(json!({ "status": "terminal", "result": result }));
        }
        if self.submitting() || self.automatic.is_some() {
            return None;
        }
        let offer = self.offer.as_mut()?;
        if after == Some(offer.request.question) {
            return None;
        }
        let narrator = self
            .navigator
            .get_or_insert_with(|| narrator(&offer.request));
        for tail in self.untold.drain(..) {
            narrator.hear(&tail);
        }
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
        let wake = offer.wake.get_or_insert_with(|| {
            let note = self
                .payment_note
                .clone()
                .or_else(|| self.payment.paused().map(str::to_owned));
            narrator.wake(&offer.request, note.as_slice(), None)
        });
        self.delivered = Some(offer.request.question);
        if let Some(destination) = destination.filter(|_| self.reports) {
            self.evidence
                .entry(offer.request.question)
                .or_insert_with(|| destination.capture(&offer.request));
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

    pub(super) fn prepare(
        &mut self,
        submit: &Submit,
    ) -> Result<Option<(u64, PlayerAction)>, &'static str> {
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
        if self.submitting() || self.automatic.is_some() {
            return Err("receipt_pending");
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
        self.payment_note = None;
        if self.paused_at.take().is_none() {
            self.targets = NamedTargets::new(resolved.hint, &offer.request.view);
            if let Some(narrator) = &mut self.navigator {
                narrator.note_way(&offer.request.view, resolved.way);
            }
        }
        let action = self
            .payment
            .start(resolved.act, resolved.label, &offer.request.view);
        if matches!(action, PlayerAction::Concede) {
            self.targets = NamedTargets::default();
        }
        self.sequence += 1;
        self.pending_rail = after_action(
            self.rail.as_ref(),
            &offer.request,
            &action,
            Some(Orders {
                until: resolved.until,
                react: resolved.react,
            }),
        );
        self.highest_request = submit.request_id;
        self.moves.insert(
            submit.request_id,
            Receipt {
                decision: submit.decision_id,
                answer: submit.answer.clone(),
                status: None,
                effect: None,
                worker_request: Some(self.sequence),
                worker_decision: submit.decision_id,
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

impl Binding {
    /// Reads this seat's phase stops, or sets them from `input` and then
    /// reads them (`seat_stops`). Setting turns the priority rail on: stops
    /// are what the rail passes by.
    pub(super) fn stops(&mut self, input: &StopsInput) -> Value {
        let written = match input.written() {
            Ok(written) => written,
            Err(problem) => return json!({ "status": problem }),
        };
        let mut ignored: Vec<String> = Vec::new();
        if let Some(stops) = written {
            let rail = self.rail.get_or_insert_with(WakeFilter::default);
            rail.apply_stops(Some(&stops));
            if let Some(pending) = &mut self.pending_rail {
                pending.apply_stops(Some(&stops));
            }
            let now = rail.stops();
            for (mine, name) in input.names() {
                let side = if mine { &now.mine } else { &now.theirs };
                let kept =
                    stop_row(name).is_some_and(|row| side.iter().any(|id| id == stop_id(row)));
                if !kept && !ignored.contains(name) {
                    ignored.push(name.clone());
                }
            }
            self.changed();
        }
        let mut reply = json!({
            "status": "ok",
            "priority_rail": self.rail.is_some(),
            "stops": stops_value(self.rail.as_ref()),
        });
        if self.rail.is_none() {
            reply["note"] = json!(
                "The priority rail is off: every priority is delivered to you. Set stops to turn it on."
            );
        }
        if !ignored.is_empty() {
            reply["ignored"] = json!(ignored);
        }
        reply
    }
}

/// The stops `rail` keeps, as `seat_stops` writes them; `null` without a
/// rail, where every priority is delivered.
pub(super) fn stops_value(rail: Option<&WakeFilter>) -> Value {
    rail.map_or(Value::Null, |rail| {
        let stops = rail.stops();
        json!({
            "mine": stops.mine,
            "theirs": stops.theirs,
            "hard": { "mine": stops.hard_mine, "theirs": stops.hard_theirs },
        })
    })
}
