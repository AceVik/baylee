//! Sends the payments a player confirmed at the table to the gateway the
//! lobby is signed in to, as samples for a better auto-tap
//! (`baylee_protocol::payments`, `docs/protocol.md` §"Payment samples").
//!
//! The table fills `Duel::payment_samples` as payments leave it; this empties
//! it every frame. With no account signed in to a gateway (offline, signed
//! out, a guest) the samples are dropped unsent. The answer is not read: a
//! gateway from before the route answers `404`, a busy one `429`, and either
//! loses the sample and nothing else. Nothing is retried and nothing is
//! written to disk.

use baylee_protocol::payments;
use bevy::prelude::*;

use crate::lobby::LobbyState;

/// Empties the table's samples into requests to the signed-in gateway.
pub(crate) fn send(duel: Option<ResMut<crate::Duel>>, lobby: Option<Res<LobbyState>>) {
    let Some(mut duel) = duel else {
        return;
    };
    if duel.payment_samples.is_empty() {
        return;
    }
    let samples = std::mem::take(&mut duel.payment_samples);
    let Some((gateway, token)) = crate::report::session(lobby.as_deref())
        .filter(|_| !lobby.as_deref().is_some_and(|l| l.lobby.guest()))
    else {
        return;
    };
    let url = format!("{}{}", gateway.trim_end_matches('/'), payments::PATH);
    for sample in samples {
        let Ok(body) = serde_json::to_vec(&sample) else {
            continue;
        };
        if body.len() > payments::MAX_BYTES || sample.check().is_err() {
            continue;
        }
        let mut request = ehttp::Request::post(&url, body);
        request.headers = ehttp::Headers::new(&[("Content-Type", "application/json")]);
        request
            .headers
            .insert("Authorization", format!("Bearer {token}"));
        crate::transport::fetch(request, |_| {});
    }
}

/// Sends every frame, over the lobby and every table.
pub(crate) fn install(app: &mut App) {
    app.add_systems(Update, send);
}
