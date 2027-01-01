//! A gateway in words and colours.

#[allow(clippy::wildcard_imports)] // the lobby widget vocabulary
use super::*;

/// Font Awesome's triangle-exclamation.
pub(in crate::lobby) const WARNING_GLYPH: char = '\u{f071}';

/// The chosen gateway in the words and colours of the sign-in and the header.
/// The cards of the choice have their own ([`card::Card`]).
pub(in crate::lobby) struct GatewayWords {
    /// The operator's name, or the address when there is none.
    pub(in crate::lobby) title: String,
    /// The address, under a name; nothing when the title already is it.
    pub(in crate::lobby) address: Option<String>,
    /// The version as a row has room for, `v0.1.1-beta.3b`, or what stands in for
    /// one.
    pub(in crate::lobby) version: String,
    /// What the version says in full, for the hint over it.
    pub(in crate::lobby) version_in_full: String,
    /// The version's ink: what it means for this client.
    pub(in crate::lobby) ink: Color,
    /// Whether the gateway answered, as the dot's colour.
    pub(in crate::lobby) reach: Color,
    /// What is wrong with it for this client, which is the warning mark.
    /// Only a version can be: a gateway that is not answering says so with
    /// its dot, and a mark as well would be one fact said twice.
    pub(in crate::lobby) warning: Option<Warning>,
}

pub(in crate::lobby) fn words_of(
    look: &crate::shellkit::look::Look,
    url: &str,
    probe: Option<&Probe>,
    lang: Lang,
) -> GatewayWords {
    let warning = probe
        .and_then(|p| p.warning(baylee_protocol::PROTOCOL_VERSION, baylee_view::VIEW_VERSION))
        .filter(|w| *w != Warning::Silent);
    let ink = match warning {
        None if matches!(probe, Some(Probe::Known(_))) => look.ready,
        None => look.muted,
        Some(w) if w.refuses_games() => palette::DANGER,
        Some(_) => palette::ACTIVE,
    };
    let reach = match probe {
        Some(Probe::Known(_) | Probe::Older) => look.ready,
        Some(Probe::Silent) => palette::DANGER,
        Some(Probe::Asking) | None => look.muted,
    };
    let (version, version_in_full) = match probe {
        Some(Probe::Known(info)) => (info.short_version(), info.version.clone()),
        Some(Probe::Older) => ("v?".into(), Phrase::GatewayVersionUnknown.text(lang).into()),
        Some(Probe::Silent) => ("—".into(), Phrase::GatewayNotAnswering.text(lang).into()),
        Some(Probe::Asking) | None => ("…".into(), Phrase::GatewayCheckingShort.text(lang).into()),
    };
    let title = named(url, probe);
    let address = (title != url).then(|| url.to_string());
    GatewayWords {
        title,
        address,
        version,
        version_in_full,
        ink,
        reach,
        warning,
    }
}

/// A gateway's name, or its whole address when it has none: these places
/// have no other line that says where it is.
fn named(url: &str, probe: Option<&Probe>) -> String {
    match probe {
        Some(Probe::Known(info)) if info.name.is_some() => info.name.clone(),
        _ => gateway_list::is_pinned(url).then(|| gateway_list::Official::here().name.to_string()),
    }
    .unwrap_or_else(|| url.to_string())
}

/// A saved gateway's name, or its address when it has none.
pub(in crate::lobby) fn title_of(state: &LobbyState, url: &str) -> String {
    named(url, state.probes.get(url))
}
