//! An in-process delegate. Only the narrator's seat projection crosses the
//! provider boundary. The model cannot select a seat, request ID or tool.
use super::{Binding, Call, Command, Hub, Read, Submit, ipc};
use crate::seat::{Answer, Report, setup_tools::Import};
use baylee_seat::{HouseMind, WakeFilter};
use serde_json::Value;
use std::{sync::Arc, time::Instant};
use uuid::Uuid;

mod init;

/// Local-only diagnostic. No raw HTTP body or provider message is displayed.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum ApiStatus {
    /// The agent can answer.
    Active,
    /// The chosen deck was refused.
    Deck,
    /// Provider rejected the key.
    Authentication,
    /// Provider budget or rate limit.
    Quota,
    /// Provider unavailable.
    Network,
    /// Provider or model rejected the request.
    Configuration,
    /// Response did not resolve to an offered move.
    InvalidReply,
}

type Respond = Box<dyn Fn(&str) -> Result<String, ApiStatus> + Send>;

/// Per-chair worker configuration. The callback owns its credential.
pub struct ApiAgent {
    respond: Respond,
    deck: Option<String>,
}

impl ApiAgent {
    /// Use a fresh adapter for this one pairing.
    pub fn new(respond: impl Fn(&str) -> Result<String, ApiStatus> + Send + 'static) -> Self {
        Self {
            respond: Box::new(respond),
            deck: None,
        }
    }

    /// Submit the user's chosen deck through the same checks as a companion.
    #[must_use]
    pub fn with_deck(mut self, document: String) -> Self {
        self.deck = Some(document);
        self
    }

    pub(super) fn attach(self, hub: &Arc<Hub>, binding: &mut Binding) -> Result<(), String> {
        let instance = Uuid::now_v7();
        binding.approved = Some(instance);
        binding.api = Some(ApiStatus::Active);
        binding.rail = Some(WakeFilter::default());
        let id = binding.id;
        let hub = Arc::clone(hub);
        let runtime = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .map_err(|_| "Could not start API seat.")?;
        std::thread::Builder::new()
            .name("baylee-api-seat".into())
            .spawn(move || {
                runtime.block_on(self.play(&hub, id, instance));
            })
            .map_err(|_| "Could not start API seat.")?;
        Ok(())
    }

    async fn play(mut self, hub: &Arc<Hub>, id: ipc::Id, instance: Uuid) {
        let mut changes = {
            let state = hub.state();
            let Some(b) = state.bindings.get(&id.seat).filter(|b| b.id == id) else {
                return;
            };
            b.signal.subscribe()
        };
        if let Err(status) = self.initialize(hub, id).await {
            set_status(hub, id, status);
            return;
        }
        let mut sequence = 0;
        let mut fallback = false;
        let mut invalid = 0_u8;
        let house = HouseMind::default();
        loop {
            let _ = changes.borrow_and_update();
            let Some(ready) = prepare(hub, id) else {
                return;
            };
            if !ready {
                if changes.changed().await.is_err() {
                    return;
                }
                continue;
            }
            let view = hub
                .call(
                    id,
                    instance,
                    Call::Next(Read {
                        full: true,
                        wait_ms: 10_000,
                        ..Read::default()
                    }),
                )
                .await;
            if view["status"] == "waiting" {
                continue;
            }
            let Some(decision) = view["decision_id"].as_u64() else {
                return;
            };
            if !fallback {
                sequence += 1;
                let reply = (self.respond)(view["text"].as_str().unwrap_or_default())
                    .and_then(|text| parse(&text, decision, sequence));
                let error = match reply {
                    Ok((answer, report)) => {
                        let submit = Submit {
                            decision_id: decision,
                            request_id: sequence,
                            answer,
                            wait_ms: 0,
                            note: None,
                        };
                        let receipt = hub.call(id, instance, Call::Submit(submit)).await;
                        if let Some(claim) = report {
                            // Never delay submission or change move handling for a report.
                            let _ = hub.report(id, claim).await;
                        }
                        match receipt["status"].as_str() {
                            Some("accepted" | "receipt_pending" | "stale") => {
                                if invalid != 0 {
                                    set_status(hub, id, ApiStatus::Active);
                                }
                                invalid = 0;
                                continue;
                            }
                            Some("expired" | "not_approved") => return,
                            _ => ApiStatus::InvalidReply,
                        }
                    }
                    Err(error) => error,
                };
                invalid += 1;
                fallback = error != ApiStatus::InvalidReply || invalid >= 3;
                set_status(hub, id, error);
            }
            if let Some(command) = house_move(hub, id, decision, &house) {
                let mut state = hub.state();
                if state.bindings.get(&id.seat).is_some_and(|b| b.id == id) {
                    state.commands.push_back(command);
                }
            }
        }
    }
}

fn prepare(hub: &Hub, id: ipc::Id) -> Option<bool> {
    let mut state = hub.state();
    let live = state.live.contains_key(&id.seat);
    let b = state.bindings.get_mut(&id.seat).filter(|b| b.id == id)?;
    if b.terminal.is_some() {
        return None;
    }
    b.last_seen = Some(Instant::now());
    b.confirmed = (live || b.setup.published()) && b.setup.ready_problem().is_none();
    Some(b.confirmed)
}

fn set_status(hub: &Hub, id: ipc::Id, status: ApiStatus) {
    if let Some(b) = hub
        .state()
        .bindings
        .get_mut(&id.seat)
        .filter(|b| b.id == id)
    {
        b.api = Some(status);
        b.changed();
    }
}

fn house_move(hub: &Hub, id: ipc::Id, decision: u64, house: &HouseMind) -> Option<Command> {
    let request = {
        let state = hub.state();
        let b = state.bindings.get(&id.seat).filter(|b| b.id == id)?;
        let offer = b
            .offer
            .as_ref()
            .filter(|o| o.request.question == decision)?;
        offer.request.clone()
    };
    let action = house.answer(&request.context, &request.view, &request.pending);
    hub.state()
        .bindings
        .get_mut(&id.seat)
        .filter(|b| b.id == id)?
        .automatic_action(decision, action)
}

fn parse(text: &str, decision: u64, sequence: u64) -> Result<(Answer, Option<Report>), ApiStatus> {
    let mut value: Value = serde_json::from_str(text).map_err(|_| ApiStatus::InvalidReply)?;
    let report = value
        .as_object_mut()
        .and_then(|obj| obj.remove("report"))
        .and_then(|mut data| {
            let fields = data.as_object_mut()?;
            fields.insert("decision_id".into(), Value::from(decision));
            fields.insert("request_id".into(), Value::from(sequence));
            serde_json::from_value(data).ok()
        });
    if let Some(answer) = value.get_mut("answer") {
        value = answer.take();
    }
    if let Some(obj) = value.as_object_mut() {
        obj.remove("ask");
    }
    let answer = serde_json::from_value(value).map_err(|_| ApiStatus::InvalidReply)?;
    Ok((answer, report))
}
