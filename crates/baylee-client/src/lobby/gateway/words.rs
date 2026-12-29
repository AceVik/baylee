//! A gateway in words and colours.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;

/// Where a gateway row's words come from, and what colour each is.
pub(in crate::lobby) struct RowWords {
    /// The operator's name, or the address when there is none.
    pub(in crate::lobby) title: String,
    /// The address, under a name; nothing when the title already is it.
    pub(in crate::lobby) address: Option<String>,
    /// Short status note when the gateway is offline or being checked.
    pub(in crate::lobby) detail: String,
    /// Protocol and view version line shown inside the version tag (`P3 · V40`).
    pub(in crate::lobby) protocol_tag: Option<String>,
    /// Live `(players_online, rooms_waiting, games_running)` counts shown behind the URL.
    pub(in crate::lobby) stats: Option<(Option<u32>, u32, u32)>,
    /// The version as a row has room for, `v0.1.1-beta.3b`, or what stands in for
    /// one.
    pub(in crate::lobby) version: String,
    /// What the version says in full, for the hint over it.
    pub(in crate::lobby) version_in_full: String,
    /// The version's ink: what it means for this client.
    pub(in crate::lobby) ink: Color,
    /// Whether the gateway answered, as the dot's colour.
    pub(in crate::lobby) reach: Color,
    /// What the dot says, pointed at.
    pub(in crate::lobby) reach_said: String,
    /// What is wrong with it for this client, which is the warning mark.
    /// Only a version can be: a gateway that is not answering says so with
    /// its dot, and a mark as well would be one fact said twice.
    pub(in crate::lobby) warning: Option<Warning>,
}

pub(in crate::lobby) fn row_words(
    look: &crate::shellkit::look::Look,
    url: &str,
    probe: Option<&Probe>,
    lang: Lang,
) -> RowWords {
    let warning = probe
        .and_then(|p| p.warning(baylee_protocol::PROTOCOL_VERSION, baylee_view::VIEW_VERSION))
        .filter(|w| *w != Warning::Silent);
    let ink = match warning {
        None if matches!(probe, Some(Probe::Known(_))) => look.ready,
        None => look.muted,
        Some(w) if w.refuses_games() => palette::DANGER,
        Some(_) => palette::ACTIVE,
    };
    let (reach, reach_said) = match probe {
        Some(Probe::Known(_) | Probe::Older) => (look.ready, Phrase::GatewayAnswering),
        Some(Probe::Silent) => (palette::DANGER, Phrase::GatewayNotAnswering),
        Some(Probe::Asking) | None => (look.muted, Phrase::GatewayCheckingShort),
    };
    let (name, version, version_in_full, detail, protocol_tag, stats) = match probe {
        Some(Probe::Known(info)) => {
            let proto = format!("P{} · V{}", info.protocol_version, info.view_version);
            let live_stats = match (info.games_running, info.rooms_waiting) {
                (Some(running), Some(waiting)) => Some((info.players_online, waiting, running)),
                _ => None,
            };
            (
                info.name.clone(),
                info.short_version(),
                info.version.clone(),
                String::new(),
                Some(proto),
                live_stats,
            )
        }
        Some(Probe::Older) => (
            None,
            "v?".to_string(),
            Phrase::GatewayVersionUnknown.text(lang).to_string(),
            Phrase::GatewayVersionUnknown.text(lang).to_string(),
            None,
            None,
        ),
        Some(Probe::Silent) => (
            None,
            "—".to_string(),
            Phrase::GatewayNotAnswering.text(lang).to_string(),
            Phrase::GatewayNotAnswering.text(lang).to_string(),
            None,
            None,
        ),
        Some(Probe::Asking) | None => (
            None,
            "…".to_string(),
            Phrase::GatewayCheckingShort.text(lang).to_string(),
            Phrase::GatewayCheckingShort.text(lang).to_string(),
            None,
            None,
        ),
    };
    let name = name
        .or_else(|| gateway_list::is_pinned(url).then(|| gateway_list::PINNED_NAME.to_string()));
    let (title, address) = match name {
        Some(name) => (name, Some(url.to_string())),
        None => (url.to_string(), None),
    };
    RowWords {
        title,
        address,
        detail,
        protocol_tag,
        stats,
        version,
        version_in_full,
        ink,
        reach,
        reach_said: reach_said.text(lang).to_string(),
        warning,
    }
}

/// A saved gateway's name, or its address when it has none.
pub(in crate::lobby) fn title_of(state: &LobbyState, url: &str) -> String {
    let look = &crate::shellkit::look::TAVERN;
    row_words(look, url, state.probes.get(url), state.lobby.lang()).title
}
