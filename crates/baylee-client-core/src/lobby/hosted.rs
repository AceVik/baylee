//! A hosted model in a room's chair (`docs/protocol/seats.md` §"Hosted
//! language-model seats"): a language model the gateway's operator runs on
//! a seat agent, which a registered host orders for an open chair from any
//! platform. This module decides what the room offers and says; the shell
//! draws it and sends the requests.
//!
//! The gateway lists every profile this account may seat, the unavailable
//! ones too, so a player knows the model exists and when to come back; a
//! profile not open to the account is not listed at all
//! (`docs/protocol/seats.md` §"Who may seat which model"), and a guest is
//! listed none. So the room offers a guest nothing, and a registered host
//! the hosted entry only once the gateway's list for it holds a profile
//! ([`Lobby::offers_hosted`]).
//!
//! That list is asked as a registered host's room opens
//! ([`Lobby::hosted_for_room`]), so the entry is there from the start: a
//! hosted model runs beside the gateway, and never waits on this machine's
//! own seat bridge or its "Language model" sheet. The entry's own sheet
//! asks afresh when it opens, as the local sheet does.

use super::{Lobby, LobbyRequest};
use crate::i18n::{Lang, Phrase};
use serde::{Deserialize, Serialize};

/// One row of `GET /lobby/llm-profiles`.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct HostedProfile {
    /// The profile's id, which an order names.
    pub id: String,
    /// What players see.
    pub label: String,
    /// Who the game data goes to.
    pub vendor: String,
    /// `api`: the gateway hosts no other kind.
    #[serde(default)]
    pub kind: String,
    /// The model.
    #[serde(default)]
    pub model: String,
    /// `available`, `busy`, `exhausted`, … (the gateway's word).
    #[serde(default)]
    pub state: String,
    /// When an unavailable profile is expected back, Unix seconds.
    #[serde(default)]
    pub until_unix: Option<i64>,
    /// Whether it can be ordered now.
    #[serde(default)]
    pub available: bool,
}

/// What a room's listing says of a chair's hosted model.
#[derive(Clone, Debug, Default, PartialEq, Eq, Deserialize, Serialize)]
pub struct HostedChair {
    /// The profile's id.
    pub profile: String,
    /// What players see.
    pub label: String,
    /// Who the game data goes to.
    pub vendor: String,
    /// The model.
    #[serde(default)]
    pub model: String,
    /// `starting`, `ready` or `failed`.
    pub state: String,
    /// Why it failed, for a chair it left open.
    #[serde(default)]
    pub note: Option<String>,
}

impl HostedChair {
    /// Whether the order still stands: the chair is the model's.
    #[must_use]
    pub fn standing(&self) -> bool {
        self.state != "failed"
    }

    /// Its state in words.
    #[must_use]
    pub fn said(&self, lang: Lang) -> String {
        match self.state.as_str() {
            "ready" => Phrase::HostedReady.text(lang).to_string(),
            "failed" => Phrase::HostedFailed.fill(
                lang,
                &[self
                    .note
                    .as_deref()
                    .unwrap_or(Phrase::HostedNoReason.text(lang))],
            ),
            _ => Phrase::HostedStarting.text(lang).to_string(),
        }
    }

    /// Where the game's data goes, said before and while it plays.
    #[must_use]
    pub fn data_goes(&self, lang: Lang) -> String {
        Phrase::HostedDataGoesTo.fill(lang, &[&self.vendor])
    }

    /// Human-readable model caption (`Claude Opus 5.5 · claude-opus-5-5`),
    /// if the chair names a model.
    #[must_use]
    pub fn model_caption(&self) -> Option<String> {
        format_hosted_model(&self.model)
    }
}

fn format_hosted_model(model: &str) -> Option<String> {
    let trimmed = model.trim();
    if trimmed.is_empty() {
        return None;
    }
    let pretty = crate::llmseat::models::pretty_model_label(trimmed);
    if pretty == trimmed {
        Some(trimmed.to_string())
    } else {
        Some(format!("{pretty} \u{b7} {trimmed}"))
    }
}

/// One line of the hosted-model sheet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OfferRow {
    /// The profile's id.
    pub id: String,
    /// `label · vendor`, or the one word both are.
    pub words: String,
    /// Resolved human-readable model caption (`Claude Opus 5.5 · claude-opus-5-5`).
    pub model_caption: Option<String>,
    /// `"API"`, if known.
    pub kind: Option<String>,
    /// Whether a press orders it.
    pub available: bool,
    /// Under an unavailable row: when it is back, or that it is not now.
    pub why: Option<String>,
}

/// "hh:mm" of `unix` at `offset` seconds east of UTC.
#[must_use]
pub fn clock(unix: i64, offset: i32) -> String {
    let day = (unix.rem_euclid(86_400) + i64::from(offset)).rem_euclid(86_400);
    format!("{:02}:{:02}", day / 3600, day % 3600 / 60)
}

impl HostedProfile {
    fn reason(&self, lang: Lang, offset: i32) -> String {
        let reason = match self.state.as_str() {
            "busy" => Phrase::HostedBusy,
            "exhausted" => Phrase::HostedLimit,
            "probing" => Phrase::HostedChecking,
            "disabled" => Phrase::HostedOff,
            "needs_login" => Phrase::HostedAuth,
            "failing" => Phrase::HostedCheckFailed,
            _ => Phrase::HostedNotNow,
        }
        .text(lang);
        match self.until_unix {
            Some(until) => format!(
                "{reason} · {}",
                Phrase::HostedBackAt.fill(lang, &[&clock(until, offset)])
            ),
            None => reason.to_owned(),
        }
    }
}

impl Lobby {
    /// Whether this session may order a hosted model: a registered
    /// account's, at a gateway.
    #[must_use]
    pub fn may_order_hosted(&self) -> bool {
        !self.guest() && !self.offline() && self.has_a_performer()
    }

    /// Whether a chair's menu offers a hosted model: a registered host at a
    /// gateway whose latest list for this account holds at least one
    /// profile. Hidden until that list has come, and while it is empty.
    #[must_use]
    pub fn offers_hosted(&self) -> bool {
        self.may_order_hosted() && self.hosted_listed && !self.hosted_profiles.is_empty()
    }

    /// The profiles the gateway last listed.
    #[must_use]
    pub fn hosted_profiles(&self) -> &[HostedProfile] {
        &self.hosted_profiles
    }

    /// Whether the gateway has answered the list since it was asked.
    #[must_use]
    pub fn hosted_listed(&self) -> bool {
        self.hosted_listed
    }

    /// The sheet's rows: available first, then the rest greyed, each group
    /// by label; an unavailable row says when it is back, if known, at
    /// `offset` seconds east of UTC.
    #[must_use]
    pub fn hosted_offer(&self, offset: i32) -> Vec<OfferRow> {
        let lang = self.lang();
        let mut rows: Vec<&HostedProfile> = self.hosted_profiles.iter().collect();
        rows.sort_by(|a, b| {
            b.available
                .cmp(&a.available)
                .then_with(|| a.label.to_lowercase().cmp(&b.label.to_lowercase()))
                .then_with(|| a.id.cmp(&b.id))
        });
        rows.into_iter()
            .map(|p| OfferRow {
                id: p.id.clone(),
                words: if p.label.trim().eq_ignore_ascii_case(p.vendor.trim()) {
                    p.label.trim().to_owned()
                } else {
                    format!("{} · {}", p.label, p.vendor)
                },
                model_caption: format_hosted_model(&p.model),
                kind: match p.kind.trim().to_ascii_lowercase().as_str() {
                    "api" => Some("API".to_string()),
                    _ => None,
                },
                available: p.available,
                why: (!p.available).then(|| p.reason(lang, offset)),
            })
            .collect()
    }

    /// Asks the gateway which profiles it offers (`GET /lobby/llm-profiles`).
    pub fn list_hosted(&mut self) -> Option<LobbyRequest> {
        if self.busy || !self.may_order_hosted() {
            return None;
        }
        self.busy = true;
        self.refreshing = true;
        self.hosted_listed = false;
        Some(LobbyRequest::HostedProfiles)
    }

    /// The list for the room this registered host has open, asked once as
    /// the room opens (chained from the listing that shows it): `None`
    /// where the session may order none, the table is not this host's own,
    /// or this room was asked for already. A room left forgets it.
    pub(super) fn hosted_for_room(&mut self) -> Option<LobbyRequest> {
        let Some(room) = self.awaiting.as_ref().map(|seat| seat.game_id.clone()) else {
            self.hosted_asked_room = None;
            return None;
        };
        if self.hosted_asked_room.as_ref() == Some(&room)
            || !self.games.iter().any(|g| g.id == room && g.yours)
        {
            return None;
        }
        let request = self.list_hosted()?;
        self.hosted_asked_room = Some(room);
        Some(request)
    }

    /// The host orders `profile` for chair `seat`. Refused here for a
    /// guest, and for a profile the list does not offer now.
    pub fn order_hosted(
        &mut self,
        game_id: &str,
        seat: u32,
        profile: &str,
    ) -> Option<LobbyRequest> {
        if self.busy || !self.offers_hosted() {
            return None;
        }
        if !self
            .hosted_profiles
            .iter()
            .any(|p| p.id == profile && p.available)
        {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::OrderHosted {
            game_id: game_id.to_string(),
            seat,
            profile: profile.to_string(),
        })
    }

    /// The host takes a hosted chair back before the game.
    pub fn cancel_hosted(&mut self, game_id: &str, seat: u32) -> Option<LobbyRequest> {
        if self.busy || !self.has_a_performer() || self.offline() {
            return None;
        }
        self.busy = true;
        self.note(Phrase::ArrangingTable);
        Some(LobbyRequest::CancelHosted {
            game_id: game_id.to_string(),
            seat,
        })
    }

    pub(super) fn hosted_listed_now(&mut self, profiles: Vec<HostedProfile>) {
        self.hosted_profiles = profiles;
        self.hosted_listed = true;
    }
}
