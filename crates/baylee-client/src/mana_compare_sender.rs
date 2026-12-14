//! Sends the Mana-AI's comparison data to the gateway of the game
//! (`mana_compare_v1`, `baylee_protocol::mana_compare`), a sibling of the
//! payment stream ([`crate::mana_sender`]) that shares nothing with it but
//! the transport and the session: a refusal here never stops the payment
//! stream, and the other way round.
//!
//! What is sent: the counts the engine's ledger holds (payments asked for,
//! compared, disagreements, how often the net's pick or the fallback was
//! played, why a payment was not compared) and up to eight samples of
//! situations the net and the heuristic parted in, each the opaque bytes the
//! ledger wrote (model, both picks, the scores and the net's row inputs),
//! with the model's identity, the player's switch, the game's format and
//! the seat count. Nothing identifies a player: the batch names no account,
//! and the gateway attaches the same pseudonymous key and terms version it
//! attaches to the payment stream.
//!
//! Limits: one batch in flight; at least 60 s between batches; at most 20
//! batches a game; at most 8 samples and 24 KiB of them a batch (48 KiB body
//! at most); a batch only when a payment was asked for since the last one
//! and a sample is waiting, five minutes have passed since the last batch
//! (or since the game was first seen) or the game is over. Nothing is sent
//! signed out, offline or at a table without a gateway game (a local or
//! Tower game); there the ledger is left alone. Like the payment stream it is
//! always on (owner, 09.12.2026), under the terms; a gateway without a
//! training key answers `404`, which stops this sender for the session.
//!
//! A batch that fails (no answer, `429`, `5xx`) hands its counts back to the
//! ledger so the next one carries them; its samples are dropped, never
//! queued again: bounded memory beats completeness here. `400`, `401`, `403`
//! and a full seat (`409`) stop it for the game.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use baylee_ai::mana::{Counts, Outside, Sample};
use baylee_protocol::mana_compare as wire;
use bevy::prelude::*;
use web_time::Instant;

use crate::lobby::LobbyState;
#[cfg(not(test))]
use baylee_client_table::transport::fetch;
#[cfg(test)]
use tests::fetch;

/// The least time between two batches, and the wait after a failed one.
const GAP: Duration = Duration::from_secs(60);

/// How long counts alone wait for a sample before they are sent.
const IDLE: Duration = Duration::from_mins(5);

/// The most batches of one game.
const MOST_BATCHES: u32 = 20;

/// The longest the model's name is.
const MODEL_CHARS: usize = wire::MAX_MODEL;

/// What came back for one batch.
struct Answer {
    game: String,
    /// The HTTP status, or `None` when nothing came back.
    status: Option<u16>,
    /// The counts the batch carried, to hand back on a failure.
    counts: Counts,
}

/// The sender's state.
#[derive(Resource, Default)]
pub(crate) struct Sender {
    /// A refusal to collect applies only to the current gateway session.
    gateway: String,
    /// The game this state is of.
    game: Option<String>,
    /// A batch is in flight.
    in_flight: bool,
    /// Batches sent for this game.
    batches: u32,
    /// Not sending for this game any more.
    stopped: bool,
    /// Not sending for this session any more (no collection at the gateway).
    session_stopped: bool,
    /// The last batch, or the game's first sight.
    last: Option<Instant>,
    /// Not before then.
    wait_until: Option<Instant>,
    /// What came back, filled on the request's own thread.
    inbox: Arc<Mutex<Vec<Answer>>>,
}

/// Takes in what came back: a failure gives the counts back to the ledger
/// and waits, a refusal that will repeat stops.
fn heard(sender: &mut Sender) {
    let answers = std::mem::take(
        &mut *sender
            .inbox
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    for answer in answers {
        sender.in_flight = false;
        match answer.status {
            // Collection is disabled for this gateway, across games. A
            // different session has its own inbox.
            Some(404) => sender.session_stopped = true,
            _ if sender.game.as_deref() != Some(answer.game.as_str()) => {}
            Some(200) => {}
            Some(400 | 401 | 403 | 409) => sender.stopped = true,
            _ => {
                // Failed: the counts ride in the next batch. The samples
                // are gone: bounded memory beats completeness.
                baylee_client_table::mana_ai::with(|engine| {
                    engine.ledger().put_back(&answer.counts);
                });
                sender.wait_until = Some(Instant::now() + GAP);
            }
        }
    }
}

/// The model's name as a batch says it: its identity, or why there is none.
fn model_name(shown: Result<String, String>) -> String {
    let text = match shown {
        Ok(id) => id,
        Err(why) => format!("none: {why}"),
    };
    // Printable ASCII only, bounded: what the gateway accepts.
    text.chars()
        .map(|c| if (' '..='~').contains(&c) { c } else { '?' })
        .take(MODEL_CHARS)
        .collect()
}

/// The wire's counts from the ledger's.
fn wire_counts(counts: &Counts) -> wire::Counts {
    wire::Counts {
        decisions: counts.decisions,
        compared: counts.compared,
        disagreements: counts.disagreements,
        played_net: counts.played_net,
        fallbacks: counts.fallbacks,
        samples_dropped: counts.samples_dropped,
        outside: Outside::ALL
            .iter()
            .filter(|why| counts.outside_of(**why) > 0)
            .map(|why| (why.name().to_owned(), counts.outside_of(*why)))
            .collect(),
    }
}

/// A pending request still occupies the single flight slot. Its reply must
/// never replenish the next game's ledger or change that game's retry time.
fn start_game(sender: &mut Sender, game: &str, now: Instant) {
    baylee_client_table::mana_ai::with(|engine| {
        let ledger = engine.ledger();
        let _ = ledger.take_counts();
        let _ = ledger.take_samples(usize::MAX, usize::MAX);
    });
    sender.game = Some(game.to_owned());
    sender.batches = 0;
    sender.stopped = false;
    sender.last = Some(now);
    sender.wait_until = None;
}

/// Check the exact serialized request against the gateway's limits.
fn encode_batch(
    duel: &baylee_client_table::Duel,
    counts: &Counts,
    samples: &[Sample],
    model: Result<String, String>,
) -> Option<Vec<u8>> {
    let game = duel.statics.as_ref()?;
    let batch = wire::Batch {
        contract: wire::CONTRACT.to_owned(),
        client: duel.mana_client(),
        model: model_name(model),
        mode: duel.mana_payment.name().to_owned(),
        format: duel.mana_format,
        seat: game.your_seat.get(),
        seats: u8::try_from(game.seats.len()).ok()?,
        counts: wire_counts(counts),
        samples: samples
            .iter()
            .map(Sample::bytes)
            .map(wire::encode)
            .collect(),
    };
    batch.check().ok()?;
    serde_json::to_vec(&batch)
        .ok()
        .filter(|body| body.len() <= wire::MAX_BATCH_BYTES)
}

/// Reads what came back and sends the next batch, when there is one.
pub(crate) fn send(
    duel: Option<Res<baylee_client_table::Duel>>,
    lobby: Option<Res<LobbyState>>,
    mut sender: ResMut<Sender>,
) {
    let Some((gateway, token)) = crate::mana_sender::session(lobby.as_deref()) else {
        if sender.game.is_some() {
            *sender = Sender::default();
        }
        return;
    };
    if sender.gateway != gateway {
        // Drop the previous session's inbox, including any late replies.
        *sender = Sender {
            gateway: gateway.to_owned(),
            ..default()
        };
    }
    let Some(duel) = duel else {
        return;
    };
    let Some(game) = duel
        .statics
        .as_ref()
        .map(|s| s.game_id.as_str())
        .filter(|g| !g.is_empty())
    else {
        return;
    };
    let now = Instant::now();
    if sender.game.as_deref() != Some(game) {
        start_game(&mut sender, game, now);
    }
    heard(&mut sender);
    if sender.in_flight
        || sender.stopped
        || sender.session_stopped
        || sender.batches >= MOST_BATCHES
        || sender.wait_until.is_some_and(|until| now < until)
        || sender.last.is_some_and(|last| now < last + GAP)
    {
        return;
    }
    let idle = sender.last.is_none_or(|last| now >= last + IDLE);
    let over = duel.ending().is_some();
    let taken = baylee_client_table::mana_ai::with(|engine| {
        let ledger = engine.ledger();
        if ledger.counts().decisions == 0 || !(ledger.waiting() > 0 || idle || over) {
            return None;
        }
        let counts = ledger.take_counts();
        let samples = ledger.take_samples(wire::MAX_SAMPLES, wire::MAX_SAMPLES_BYTES);
        let model = engine
            .model()
            .map(|id| id.to_string())
            .map_err(|e| e.to_string());
        Some((counts, samples, model))
    });
    let Some((counts, samples, model)) = taken else {
        return;
    };
    let Some(body) = encode_batch(&duel, &counts, &samples, model) else {
        // Refused every time it is built the same: not again this game.
        sender.stopped = true;
        return;
    };
    let url = format!("{}{}", gateway.trim_end_matches('/'), wire::path(game));
    let game = game.to_owned();
    let mut request = ehttp::Request::post(&url, body);
    request.headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);
    request
        .headers
        .insert("Authorization", format!("Bearer {token}"));
    let inbox = Arc::clone(&sender.inbox);
    sender.in_flight = true;
    sender.batches += 1;
    sender.last = Some(now);
    fetch(request, move |result| {
        let status = result.ok().map(|response| response.status);
        inbox
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(Answer {
                game,
                status,
                counts,
            });
    });
}

/// Sends every frame, at every table.
pub(crate) fn install(app: &mut App) {
    app.init_resource::<Sender>().add_systems(Update, send);
}

#[cfg(test)]
mod tests;
