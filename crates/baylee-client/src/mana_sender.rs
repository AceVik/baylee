//! Sends the table's mana stream to the gateway of the game (#574,
//! `docs/protocol.md` §"Mana payments for training").
//!
//! The table writes the stream (`baylee_client_table::mana_stream`); this
//! sends it, one batch at a time, to the gateway the lobby is signed in to,
//! with the lobby's session, and hands the gateway's count back so that the
//! next batch starts where the gateway is. The owner decided (09.12.2026)
//! that it is always on: there is no switch, and a gateway without a
//! training key answers `404`, after which this game's stream is not sent
//! again. Without a session (offline, signed out) nothing is sent and the
//! table keeps a bounded number of lines; nothing is written to disk.

use std::sync::{Arc, Mutex};
use std::time::Duration;

use baylee_protocol::mana;
use bevy::prelude::*;

use crate::lobby::LobbyState;

/// How long to wait before trying again after an answer that may change
/// (the record not stored yet, a busy gateway, no answer at all).
const RETRY: Duration = Duration::from_secs(20);

/// After how many refusals in a row a game's stream is given up.
const GIVE_UP: u32 = 8;

/// What came back for one batch.
struct Answer {
    game: String,
    from: u32,
    len: usize,
    /// The HTTP status, or `None` when nothing came back.
    status: Option<u16>,
    /// The gateway's count of the stream's lines, where it said one.
    kept: Option<u32>,
}

/// The sender's state: one batch in flight at most.
#[derive(Resource, Default)]
pub(crate) struct Sender {
    /// The game whose batch is in flight.
    in_flight: Option<String>,
    /// The game this client stopped sending for (no collection there, or
    /// refused too often).
    stopped: Option<String>,
    /// Refusals in a row for the current game.
    refusals: u32,
    /// Not before then.
    wait_until: Option<web_time::Instant>,
    /// What came back, filled on the request's own thread.
    inbox: Arc<Mutex<Vec<Answer>>>,
}

/// The gateway and session the lobby is signed in with, when it is.
pub(crate) fn session(lobby: Option<&LobbyState>) -> Option<(String, String)> {
    let lobby = lobby?;
    if lobby.offline.is_some() {
        return None;
    }
    let token = lobby.lobby.token()?;
    Some((lobby.gateway.clone(), token.to_string()))
}

/// Hands the gateway's answers to the table's stream: its count for a
/// batch kept (or one past its end), a stop where nothing is collected, a
/// pause after any other refusal and a stop after many.
fn heard(sender: &mut Sender, duel: &mut baylee_client_table::Duel, game: Option<&str>) {
    let answers = std::mem::take(
        &mut *sender
            .inbox
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner),
    );
    for answer in answers {
        sender.in_flight = None;
        if game != Some(answer.game.as_str()) {
            continue;
        }
        match (answer.status, answer.kept) {
            (Some(200 | 409), Some(kept)) => {
                sender.refusals = 0;
                duel.mana_stream.answered(answer.from, answer.len, kept);
            }
            // No collection at this gateway, or a game that is not this
            // account's there (a ranked host elsewhere): not again.
            (Some(404), _) => sender.stopped = Some(answer.game),
            _ => {
                sender.refusals += 1;
                if sender.refusals >= GIVE_UP {
                    sender.stopped = Some(answer.game);
                } else {
                    sender.wait_until = Some(web_time::Instant::now() + RETRY);
                }
            }
        }
    }
}

/// Reads what came back and sends the next batch.
pub(crate) fn send(
    duel: Option<ResMut<baylee_client_table::Duel>>,
    lobby: Option<Res<LobbyState>>,
    mut sender: ResMut<Sender>,
) {
    let Some(mut duel) = duel else {
        return;
    };
    let game = duel.statics.as_ref().map(|s| s.game_id.clone());
    heard(&mut sender, &mut duel, game.as_deref());
    let Some(game) = game.filter(|g| !g.is_empty()) else {
        return;
    };
    if sender.in_flight.is_some()
        || sender.stopped.as_deref() == Some(game.as_str())
        || sender
            .wait_until
            .is_some_and(|until| web_time::Instant::now() < until)
    {
        return;
    }
    let Some((from, lines)) = duel.mana_stream.batch() else {
        return;
    };
    let Some((gateway, token)) = session(lobby.as_deref()) else {
        return;
    };
    let batch = mana::Batch {
        contract: mana::CONTRACT.to_owned(),
        seat: duel.statics.as_ref().map_or(0, |s| s.your_seat.get()),
        from,
        client: duel.mana_client(),
        lines,
    };
    if batch.client.check().is_err() {
        // What this client says of itself would be refused every time.
        sender.stopped = Some(game);
        return;
    }
    // A line the contract refuses would be refused every time: it goes, and
    // the rest is sent next frame.
    let unfit = batch.lines.iter().position(|line| match line {
        mana::Line::Payment(payment) => payment.check().is_err(),
        mana::Line::Stray(_) => false,
    });
    if let Some(at) = unfit {
        duel.mana_stream.drop_line(at);
        return;
    }
    let Ok(mut body) = serde_json::to_vec(&batch) else {
        return;
    };
    let mut len = batch.lines.len();
    // A batch over its bytes goes in fewer lines; one line over them goes.
    while body.len() > mana::MAX_BATCH_BYTES {
        if len <= 1 {
            duel.mana_stream.drop_line(0);
            return;
        }
        len /= 2;
        let half = mana::Batch {
            lines: batch.lines[..len].to_vec(),
            ..batch.clone()
        };
        let Ok(smaller) = serde_json::to_vec(&half) else {
            return;
        };
        body = smaller;
    }
    let url = format!("{}{}", gateway.trim_end_matches('/'), mana::path(&game));
    let mut request = ehttp::Request::post(&url, body);
    request.headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);
    request
        .headers
        .insert("Authorization", format!("Bearer {token}"));
    let inbox = Arc::clone(&sender.inbox);
    sender.in_flight = Some(game.clone());
    sender.wait_until = None;
    baylee_client_table::transport::fetch(request, move |result| {
        let (status, kept) = match result {
            Ok(response) => (
                Some(response.status),
                serde_json::from_slice::<serde_json::Value>(&response.bytes)
                    .ok()
                    .and_then(|v| v["kept"].as_u64())
                    .and_then(|k| u32::try_from(k).ok()),
            ),
            Err(_) => (None, None),
        };
        inbox
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .push(Answer {
                game,
                from,
                len,
                status,
                kept,
            });
    });
}

/// Sends every frame, at every table.
pub(crate) fn install(app: &mut App) {
    app.init_resource::<Sender>().add_systems(Update, send);
}
