//! What a gateway says about itself (`GET /info`,
//! `docs/protocol/connecting.md` §"Which gateway is this? (`GET /info`)"), and
//! what this client makes of it.
//!
//! Asked before an address is saved, so that a mistyped address is caught
//! while the player is still looking at it, and asked again of every saved
//! address, so that a gateway upgraded past this client says so in the list
//! and not at the first frame of a game.
//!
//! Everything in an answer is untrusted. The name is whatever the operator
//! typed, and a server that is not one of ours can put anything in any field.
//! So nothing is kept as it came ([`GatewayInfo::read`] cleans it on the way
//! in), and nothing here decides more than a colour and a warning: whether a
//! game opens is still decided by the view check on its first frame.

use crate::i18n::{Lang, Phrase};
use crate::updating::Updating;
use baylee_core::preset::{GameType, TableMode, TableModes};
use serde::Deserialize;

/// The most characters of a gateway's name this client draws.
///
/// The gateway refuses to start with a longer one (`MAX_NAME_CHARS` in
/// `baylee-gateway`), so an honest name is never cut. This is the cap for a
/// server that does not check.
pub const MAX_NAME_CHARS: usize = 64;

/// The most characters of a gateway's version line this client draws.
///
/// The real one (`baylee_build::short()`, with a commit and `-dirty`) is
/// about half of this.
pub const MAX_VERSION_CHARS: usize = 48;

/// The longest source address this client keeps.
///
/// The gateway refuses to start with a longer one (`MAX_SOURCE_CHARS` in
/// `baylee-gateway`). A longer one from a server that does not check is
/// dropped rather than cut, because a cut address leads somewhere else.
pub const MAX_SOURCE_CHARS: usize = 200;

/// A gateway's answer to `GET /info`, cleaned for drawing.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GatewayInfo {
    /// The operator's name for it, if it has one that survives cleaning.
    pub name: Option<String>,
    /// Its build, the way a person reads it.
    pub version: String,
    /// The envelope its seat sockets speak.
    pub protocol_version: u32,
    /// The view shape its build draws.
    pub view_version: u32,
    /// Where its source can be had: the AGPL's §13 offer (#270), for the
    /// sign-in screen to show. Only a plain `http://` or `https://` address
    /// is kept.
    pub source: Option<String>,
    /// The version of the terms of use a player accepts here (WG-1), or
    /// `None` on a gateway without terms or from before them. At most 64
    /// characters, as the gateway allows; a longer one is dropped.
    pub terms: Option<String>,
    /// Its operator's legal notice (Impressum, `BAYLEE_IMPRESSUM_URL`), or
    /// `None` when it names none. Only a plain `https://` address with a
    /// host is kept ([`legal_address`]); the client draws it as a link
    /// with that host in sight ([`address_host`]).
    pub impressum: Option<String>,
    /// Distinct players currently online on this gateway, when reported.
    pub players_online: Option<u32>,
    /// Games currently running on this gateway, when reported.
    pub games_running: Option<u32>,
    /// Rooms waiting for players on this gateway, when reported.
    pub rooms_waiting: Option<u32>,
    /// Whether it lets Baylee Central's accounts in (`auth_mode` `central` or
    /// `mixed`), which is what ranked play goes by: a player with such an
    /// account plays ranked from here. `false` on a gateway for guests only
    /// and on one from before it said so.
    pub ranked: bool,
    /// What tables it opens.
    pub hosts: Hosts,
}

/// What tables a gateway opens: the game types and the modes it names in
/// `GET /info`. What it does not name is not offered there.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Hosts {
    /// `None` on a gateway from before a type had a name on the wire, which
    /// opens the ordinary games alone.
    types: Option<Vec<GameType>>,
    /// Boxed, because every answer about a gateway carries it.
    modes: Box<TableModes>,
}

impl Hosts {
    /// What this build opens at a table of its own.
    #[must_use]
    pub fn here() -> Self {
        Self {
            types: Some(GameType::ALL.to_vec()),
            modes: Box::new(TableModes::supported()),
        }
    }

    /// A gateway that plays `modes` with the types this build knows.
    #[must_use]
    pub fn with_modes(modes: TableModes) -> Self {
        Self {
            modes: Box::new(modes),
            ..Self::here()
        }
    }

    fn read(types: Option<serde_json::Value>, modes: Option<serde_json::Value>) -> Self {
        let named = |name| serde_json::from_value(name).ok();
        Self {
            types: types.map(|types| match types {
                serde_json::Value::Array(names) => names.into_iter().filter_map(named).collect(),
                _ => Vec::new(),
            }),
            modes: modes
                .and_then(|modes| serde_json::from_value(modes).ok())
                .unwrap_or_default(),
        }
    }

    /// Whether it opens a table of this type, and this build can sit at it.
    #[must_use]
    pub fn opens(&self, kind: GameType) -> bool {
        let ordinary = matches!(
            kind,
            GameType::Duel | GameType::FreeForAll | GameType::Teams | GameType::TwoHeadedGiant
        );
        kind.hosted()
            && self
                .types
                .as_ref()
                .map_or(ordinary, |types| types.contains(&kind))
    }

    /// Whether it plays `mode`, set as a new table has it.
    #[must_use]
    pub fn adds(&self, mode: TableMode) -> bool {
        let mut modes = TableModes::default();
        modes.switch(mode, true);
        self.modes.supports(&modes)
    }
}

/// Live lobby game counts from `GET /info` or `GET /health`.
#[derive(Deserialize)]
struct WireGames {
    #[serde(default)]
    players_online: Option<u32>,
    running: u32,
    waiting: u32,
}

/// `GET /health`'s game counts.
#[derive(Deserialize)]
struct WireHealth {
    games: WireGames,
}

/// `GET /info` as it arrives.
///
/// The two versions are required: an answer without them is not the route
/// this module reads, whatever else it says, and the address is then treated
/// as one that did not answer.
#[derive(Deserialize)]
struct Wire {
    #[serde(default)]
    name: Option<String>,
    #[serde(default)]
    version: String,
    protocol_version: u32,
    view_version: u32,
    #[serde(default)]
    source: Option<String>,
    #[serde(default)]
    terms: Option<String>,
    #[serde(default)]
    impressum: Option<String>,
    #[serde(default)]
    games: Option<WireGames>,
    #[serde(default)]
    auth_mode: Option<String>,
    #[serde(default)]
    game_types: Option<serde_json::Value>,
    #[serde(default)]
    table_modes: Option<serde_json::Value>,
}

impl GatewayInfo {
    /// The answer in a response body, or `None` when the body is not one.
    #[must_use]
    pub fn read(body: &[u8]) -> Option<Self> {
        let wire: Wire = serde_json::from_slice(body).ok()?;
        let (players_online, games_running, rooms_waiting) = match wire.games {
            Some(games) => (
                Some(games.players_online.unwrap_or(0)),
                Some(games.running),
                Some(games.waiting),
            ),
            None => (None, None, None),
        };
        Some(Self {
            name: wire
                .name
                .map(|name| shown(&name, MAX_NAME_CHARS))
                .filter(|name| !name.is_empty()),
            version: shown(&wire.version, MAX_VERSION_CHARS),
            protocol_version: wire.protocol_version,
            view_version: wire.view_version,
            source: wire.source.as_deref().and_then(web_address),
            terms: wire.terms.filter(|t| {
                !t.is_empty() && t.chars().count() <= 64 && !t.chars().any(char::is_control)
            }),
            impressum: wire.impressum.as_deref().and_then(legal_address),
            players_online,
            games_running,
            rooms_waiting,
            ranked: matches!(wire.auth_mode.as_deref(), Some("central" | "mixed")),
            hosts: Hosts::read(wire.game_types, wire.table_modes),
        })
    }

    /// Enriches this info with live game and room counts from `GET /health`.
    #[must_use]
    pub fn with_health(&self, body: &[u8]) -> Option<Self> {
        let health: WireHealth = serde_json::from_slice(body).ok()?;
        let mut out = self.clone();
        out.players_online = Some(health.games.players_online.unwrap_or(0));
        out.games_running = Some(health.games.running);
        out.rooms_waiting = Some(health.games.waiting);
        Some(out)
    }

    /// The version as a row has room for: the release alone, `v0.1.0`, with
    /// the build, the commit and whether it was dirty left to the hint.
    ///
    /// The release is what a player compares and the rest is what a bug
    /// report needs, so the short form cuts at the first `+` or space, which
    /// is where `baylee_build::short()` starts saying the rest. A version
    /// that is nothing but the rest, or nothing, is `v?`.
    #[must_use]
    pub fn short_version(&self) -> String {
        let release = self
            .version
            .split(|c: char| c == '+' || c.is_whitespace())
            .next()
            .unwrap_or("");
        let release = release
            .strip_prefix('v')
            .or_else(|| release.strip_prefix('V'))
            .unwrap_or(release);
        if release.is_empty() {
            return "v?".to_string();
        }
        shown(&format!("v{release}"), SHORT_VERSION_CHARS)
    }
}

/// The most characters of a short version a row draws.
pub const SHORT_VERSION_CHARS: usize = 24;

/// A string a gateway sent, as this client draws it.
///
/// Control characters would break the line, and the Unicode bidi controls
/// would reorder it into something other than what was sent, so both are
/// dropped. A string still longer than `max` characters keeps `max - 1` of
/// them and an ellipsis, so the cut is visible.
#[must_use]
pub fn shown(raw: &str, max: usize) -> String {
    let clean: String = raw
        .chars()
        .filter(|&c| !c.is_control() && !is_bidi_control(c))
        .collect();
    let clean = clean.trim();
    if clean.chars().count() <= max {
        return clean.to_string();
    }
    let mut cut: String = clean.chars().take(max.saturating_sub(1)).collect();
    cut.truncate(cut.trim_end().len());
    cut.push('…');
    cut
}

/// A source address as this client keeps it, or `None` for anything that
/// is not plainly one.
///
/// Stricter than [`shown`]: a name with a character dropped is still the
/// name, but an address with one dropped, or cut short, leads somewhere
/// else. So an address that is not `http://` or `https://`, is longer than
/// [`MAX_SOURCE_CHARS`], or holds whitespace, a control or a bidi character
/// is not kept at all.
///
/// The client's one check on a web address, which the front door asks again
/// before it opens one or draws it as a code (#299).
#[must_use]
pub fn web_address(raw: &str) -> Option<String> {
    let url = raw.trim();
    let plain = (url.starts_with("https://") || url.starts_with("http://"))
        && url.chars().count() <= MAX_SOURCE_CHARS
        && !url
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || is_bidi_control(c));
    plain.then(|| url.to_string())
}

/// A legal notice's address as this client keeps it, or `None`: a
/// [`web_address`] that is `https://` and names a host (no user before it),
/// as the gateway requires of `BAYLEE_IMPRESSUM_URL`. A gateway may be
/// hostile, so this is checked on the way in and again before it opens.
#[must_use]
pub fn legal_address(raw: &str) -> Option<String> {
    let url = web_address(raw)?;
    address_host(&url)?;
    url.starts_with("https://").then_some(url)
}

/// The host an `http(s)://` address leads to, as the player is shown it
/// beside a link so they see where it goes: `example.org` for
/// `https://example.org/impressum`. `None` for an address with no host, or
/// with a user before it (`https://bank.example@evil.example/`, which
/// would show one host and open another).
#[must_use]
pub fn address_host(url: &str) -> Option<&str> {
    let rest = url
        .strip_prefix("https://")
        .or_else(|| url.strip_prefix("http://"))?;
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    (!host.is_empty() && !host.contains('@')).then_some(host)
}

/// The link a gateway's legal notice is drawn as: its checked address and
/// the host to show beside it, or `None` when the gateway names none (or
/// one that does not pass [`legal_address`]).
#[must_use]
pub fn impressum_link(info: &GatewayInfo) -> Option<(String, String)> {
    let url = legal_address(info.impressum.as_deref()?)?;
    let host = address_host(&url)?.to_string();
    Some((url, host))
}

/// Unicode's embeddings, overrides and isolates: characters that are not
/// drawn and reorder the ones around them.
///
/// The set the gateway refuses in its own name.
fn is_bidi_control(c: char) -> bool {
    baylee_core::decklimits::reorders(c)
}

/// What asking an address about itself came to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Probe {
    /// Asked, and no answer yet.
    Asking,
    /// It answered `GET /info`.
    Known(GatewayInfo),
    /// A gateway from before `GET /info`: it answers `GET /auth/config` and
    /// says nothing about its versions.
    Older,
    /// Nothing at the address answered as a gateway. It is down, or it is
    /// some other server.
    Silent,
}

impl Probe {
    /// Whether a gateway answered, which is what saving an address needs.
    ///
    /// An incompatible gateway is still a gateway. It is saved and drawn
    /// with its warning: the player may be about to update this client, and
    /// refusing the address would only make them type it again.
    #[must_use]
    pub fn is_gateway(&self) -> bool {
        matches!(self, Self::Known(_) | Self::Older)
    }

    /// What is wrong, for a client speaking `protocol` and drawing `view`.
    #[must_use]
    pub fn warning(&self, protocol: u32, view: u32) -> Option<Warning> {
        match self {
            Self::Known(info) if info.protocol_version != protocol => Some(Warning::Protocol {
                theirs: info.protocol_version,
                ours: protocol,
            }),
            Self::Known(info) if info.view_version != view => Some(Warning::View {
                theirs: info.view_version,
                ours: view,
            }),
            Self::Known(_) | Self::Asking => None,
            Self::Older => Some(Warning::Older),
            Self::Silent => Some(Warning::Silent),
        }
    }
}

/// How many bars a connection has at most.
pub const BARS: u8 = 4;

/// The bars of a gateway whose last answer took `millis`: from [`BARS`] for a
/// quick one down to one.
///
/// What is timed is a whole question over a connection that may be new, so
/// a name looked up and a handshake are in it. That is three or four times
/// the way there and back, and the steps are set for it: a gateway in the
/// same country keeps all its bars.
#[must_use]
pub const fn strength(millis: u32) -> u8 {
    match millis {
        0..=200 => BARS,
        201..=450 => 3,
        451..=900 => 2,
        _ => 1,
    }
}

/// Why a saved gateway is drawn with a warning.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// Its seat sockets speak another envelope.
    Protocol {
        /// The gateway's.
        theirs: u32,
        /// This client's.
        ours: u32,
    },
    /// Its games send another view shape, which this client refuses at a
    /// game's first frame.
    View {
        /// The gateway's.
        theirs: u32,
        /// This client's.
        ours: u32,
    },
    /// It is too old to say.
    Older,
    /// It is not answering.
    Silent,
}

impl Warning {
    /// Whether its games are known not to open here, as against not known
    /// to open.
    #[must_use]
    pub fn refuses_games(self) -> bool {
        self.behind().is_some()
    }

    /// Which side's update opens the gateway's games here, for a warning
    /// that refuses them; `None` for one that does not.
    ///
    /// A mismatch never has equal numbers, so the smaller one is the side
    /// behind. The protocol is compared before the view ([`Probe::warning`]),
    /// and its direction is the one that counts.
    #[must_use]
    pub fn behind(self) -> Option<Behind> {
        match self {
            Self::Protocol { theirs, ours } | Self::View { theirs, ours } => {
                Some(if theirs < ours {
                    Behind::Gateway
                } else {
                    Behind::Client
                })
            }
            Self::Older | Self::Silent => None,
        }
    }

    /// The sentence the warning mark explains itself with.
    #[must_use]
    pub fn explain(self, lang: Lang) -> String {
        match self {
            Self::Protocol { theirs, ours } => Phrase::GatewayProtocolMismatch
                .fill(lang, &[&theirs.to_string(), &ours.to_string()]),
            Self::View { theirs, ours } => {
                Phrase::GatewayViewMismatch.fill(lang, &[&theirs.to_string(), &ours.to_string()])
            }
            Self::Older => Phrase::GatewayOlder.text(lang).to_string(),
            Self::Silent => Phrase::GatewaySilent.text(lang).to_string(),
        }
    }
}

/// Which side of a version mismatch has to be updated.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Behind {
    /// This client: the gateway was upgraded under it, and updating it is
    /// what the player can do.
    Client,
    /// The gateway: this client is the newer one, and only the operator's
    /// update opens its games here. Never "update required" (04.12.2026).
    Gateway,
}

impl Behind {
    /// The strip under the header while the chosen gateway refuses this
    /// client's games, whose own update stands at `updating`.
    #[must_use]
    pub fn strip(self, updating: Updating) -> Phrase {
        match self {
            Self::Client => updating.strip(),
            Self::Gateway => Phrase::ShellGatewayBehind,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known(protocol: u32, view: u32) -> Probe {
        Probe::Known(GatewayInfo {
            name: None,
            version: String::new(),
            protocol_version: protocol,
            view_version: view,
            source: None,
            terms: None,
            impressum: None,
            players_online: None,
            games_running: None,
            rooms_waiting: None,
            ranked: false,
            hosts: Hosts::default(),
        })
    }

    #[test]
    fn an_answer_is_read_with_its_versions_and_refused_without_them() {
        let info = GatewayInfo::read(
            br#"{"name":"Baylee Hall","version":"0.1.0+build.7 (abc)","commit":"abc",
                "build":"7","built_at":"now","dirty":false,
                "protocol_version":3,"view_version":40}"#,
        )
        .expect("a full answer");
        assert_eq!(info.name.as_deref(), Some("Baylee Hall"));
        assert_eq!(info.version, "0.1.0+build.7 (abc)");
        assert_eq!((info.protocol_version, info.view_version), (3, 40));

        let unnamed = GatewayInfo::read(br#"{"protocol_version":1,"view_version":2}"#)
            .expect("the name and the version are optional");
        assert_eq!(unnamed.name, None);

        for not_info in [
            &br#"{"name":"x","view_version":2}"#[..],
            br#"{"protocol_version":"1","view_version":2}"#,
            b"<html>404</html>",
            b"",
        ] {
            assert_eq!(GatewayInfo::read(not_info), None);
        }
    }

    #[test]
    fn a_name_is_drawn_without_what_would_break_or_reorder_it_and_capped() {
        let read = |name: &str| {
            let body = serde_json::json!({
                "name": name, "protocol_version": 1, "view_version": 1,
            });
            GatewayInfo::read(body.to_string().as_bytes())
                .expect("an answer")
                .name
        };
        assert_eq!(
            read("  Hall\u{202E}evil\u{2066}\n  ").as_deref(),
            Some("Hallevil")
        );
        assert_eq!(read("\u{202E}\u{0007} "), None, "nothing left is no name");

        let exact = "é".repeat(MAX_NAME_CHARS);
        assert_eq!(read(&exact).as_deref(), Some(exact.as_str()));
        let long = read(&"é".repeat(MAX_NAME_CHARS + 1)).expect("a name");
        assert_eq!(long.chars().count(), MAX_NAME_CHARS);
        assert!(long.ends_with('…'));
        assert_eq!(shown("ab cd", 4), "ab…", "no space before the ellipsis");
    }

    /// #270, AGPL §13: the gateway's source address is kept when it is
    /// plainly a web address, and not at all otherwise: an address with a
    /// character dropped or cut short leads somewhere else.
    #[test]
    fn a_source_address_is_kept_only_when_it_is_plainly_one() {
        let read = |source: &str| {
            let body = serde_json::json!({
                "source": source, "protocol_version": 1, "view_version": 1,
            });
            GatewayInfo::read(body.to_string().as_bytes())
                .expect("an answer")
                .source
        };
        assert_eq!(
            read(" https://github.com/AceVik/baylee ").as_deref(),
            Some("https://github.com/AceVik/baylee")
        );
        assert!(read("http://10.0.0.2/baylee.tar.gz").is_some());
        let longest = format!("https://{}", "a".repeat(MAX_SOURCE_CHARS - 8));
        assert_eq!(read(&longest).as_deref(), Some(longest.as_str()));
        for dropped in [
            format!("{longest}a"),
            "github.com/AceVik/baylee".to_string(),
            "javascript:alert(1)".to_string(),
            // What the front door would otherwise hand the system to open
            // (#299): a file, an app's intent, a page made of the address.
            "file:///etc/passwd".to_string(),
            "intent://scan/#Intent;scheme=zxing;end".to_string(),
            "data:text/html,<script>alert(1)</script>".to_string(),
            "https://git.example/a b".to_string(),
            "https://git.example/\u{202E}krof".to_string(),
            "https://git.example/\nfork".to_string(),
        ] {
            assert_eq!(read(&dropped), None, "{dropped:?}");
        }
        let older = GatewayInfo::read(br#"{"protocol_version":1,"view_version":1}"#)
            .expect("a gateway from before #270");
        assert_eq!(older.source, None, "says nothing, so nothing is drawn");
    }

    /// A gateway's legal notice (Impressum) is kept only as a plain
    /// `https://` address with a host and nobody before it: anything else
    /// would show one place and open another, and is not kept at all.
    #[test]
    fn an_impressum_address_is_kept_only_as_a_plain_https_address_with_a_host() {
        let read = |impressum: &str| {
            let body = serde_json::json!({
                "impressum": impressum, "protocol_version": 1, "view_version": 1,
            });
            GatewayInfo::read(body.to_string().as_bytes())
                .expect("an answer")
                .impressum
        };
        assert_eq!(
            read(" https://example.org/impressum ").as_deref(),
            Some("https://example.org/impressum"),
            "the ends are trimmed"
        );
        assert_eq!(
            read("https://example.org:8443/legal?lang=de#top").as_deref(),
            Some("https://example.org:8443/legal?lang=de#top")
        );
        let longest = format!("https://{}", "a".repeat(MAX_SOURCE_CHARS - 8));
        assert_eq!(read(&longest).as_deref(), Some(longest.as_str()));
        for dropped in [
            format!("{longest}a"),
            "http://example.org/impressum".to_string(),
            "example.org/impressum".to_string(),
            "javascript:alert(1)".to_string(),
            "file:///etc/passwd".to_string(),
            "https://".to_string(),
            "https:///impressum".to_string(),
            "https://?x=1".to_string(),
            // Shows `bank.example`, opens `evil.example`.
            "https://bank.example@evil.example/x".to_string(),
            "https://example.org/a b".to_string(),
            "https://example.org/\nimpressum".to_string(),
            "https://example.org/\u{202E}mussertpmi".to_string(),
            String::new(),
        ] {
            assert_eq!(read(&dropped), None, "{dropped:?}");
        }
        let null =
            GatewayInfo::read(br#"{"impressum":null,"protocol_version":1,"view_version":1}"#)
                .expect("an answer");
        assert_eq!(null.impressum, None, "a gateway with none says null");
        let older = GatewayInfo::read(br#"{"protocol_version":1,"view_version":1}"#)
            .expect("a gateway from before the Impressum");
        assert_eq!(older.impressum, None, "says nothing, so nothing is drawn");
    }

    #[test]
    fn the_host_beside_a_link_is_the_one_it_opens() {
        for (url, host) in [
            ("https://example.org/impressum", "example.org"),
            ("https://example.org", "example.org"),
            ("http://example.org/x", "example.org"),
            ("https://example.org:8443/x", "example.org:8443"),
            ("https://example.org?lang=de", "example.org"),
            ("https://example.org#top", "example.org"),
            ("https://[::1]/legal", "[::1]"),
        ] {
            assert_eq!(address_host(url), Some(host), "{url}");
        }
        for none in [
            "https://",
            "https:///impressum",
            "https://?x=1",
            "https://#top",
            "https://bank.example@evil.example/",
            "https://user:pass@example.org/",
            "ftp://example.org/",
            "example.org",
            "",
        ] {
            assert_eq!(address_host(none), None, "{none:?}");
        }
    }

    #[test]
    fn a_legal_address_is_https_with_a_host() {
        assert_eq!(
            legal_address(" https://example.org/impressum "),
            Some("https://example.org/impressum".to_string())
        );
        for refused in [
            "http://example.org/impressum",
            "https://",
            "https://user@example.org/",
            "https://example.org/a b",
            "javascript:alert(1)",
        ] {
            assert_eq!(legal_address(refused), None, "{refused:?}");
        }
    }

    #[test]
    fn the_link_is_the_checked_address_and_its_host() {
        let with = |impressum: Option<&str>| GatewayInfo {
            impressum: impressum.map(str::to_string),
            ..GatewayInfo::default()
        };
        assert_eq!(
            impressum_link(&with(Some("https://example.org/impressum"))),
            Some((
                "https://example.org/impressum".to_string(),
                "example.org".to_string()
            ))
        );
        assert_eq!(impressum_link(&with(None)), None);
        // Whatever got into the struct without `read` (a settings file, a
        // test, a later change) is checked again here.
        for planted in [
            "http://example.org/impressum",
            "https://bank.example@evil.example/",
            "https://example.org/\u{202E}x",
            "https://",
        ] {
            assert_eq!(impressum_link(&with(Some(planted))), None, "{planted:?}");
        }
    }

    #[test]
    fn a_short_version_is_the_release_alone() {
        let short = |version: &str| {
            GatewayInfo {
                version: version.to_string(),
                ..GatewayInfo::default()
            }
            .short_version()
        };
        assert_eq!(short("0.1.0+build.1492 (a6e3cd527c-dirty)"), "v0.1.0");
        assert_eq!(
            short("0.1.1-beta.3b+build.1492 (a6e3cd527c)"),
            "v0.1.1-beta.3b"
        );
        assert_eq!(short("0.2.0 (abc)"), "v0.2.0");
        assert_eq!(short("v1.4.2"), "v1.4.2", "no second v");
        assert_eq!(short("V1.4.2+x"), "v1.4.2");
        assert_eq!(short(""), "v?");
        assert_eq!(short("+build.7"), "v?");
        let long = short("123456789012345678901234567890");
        assert_eq!(long.chars().count(), SHORT_VERSION_CHARS);
        assert!(long.ends_with('…'));
    }

    #[test]
    fn a_warning_names_the_first_version_that_differs() {
        assert_eq!(known(1, 30).warning(1, 30), None);
        assert_eq!(
            known(2, 31).warning(1, 30),
            Some(Warning::Protocol { theirs: 2, ours: 1 }),
            "a socket that cannot be read is said before a view that cannot"
        );
        assert_eq!(
            known(1, 31).warning(1, 30),
            Some(Warning::View {
                theirs: 31,
                ours: 30
            })
        );
        assert_eq!(Probe::Asking.warning(1, 30), None);
        assert_eq!(Probe::Older.warning(1, 30), Some(Warning::Older));
        assert_eq!(Probe::Silent.warning(1, 30), Some(Warning::Silent));
    }

    #[test]
    fn only_a_gateway_that_answered_is_saved_and_only_a_mismatch_refuses_games() {
        assert!(known(9, 9).is_gateway());
        assert!(Probe::Older.is_gateway());
        assert!(!Probe::Silent.is_gateway());
        assert!(!Probe::Asking.is_gateway());

        let refusing = [
            Warning::Protocol { theirs: 2, ours: 1 },
            Warning::View { theirs: 2, ours: 1 },
        ];
        assert!(refusing.iter().all(|w| w.refuses_games()));
        assert!(!Warning::Older.refuses_games());
        assert!(!Warning::Silent.refuses_games());
    }

    /// 04.12.2026: client 0.3.2 (view 115) at a gateway still on 0.3.1
    /// (view 114) was told to update itself. The newer side is never told
    /// to update.
    #[test]
    fn only_the_side_behind_is_told_to_update() {
        let newer_client = known(70, 114).warning(70, 115).expect("a mismatch");
        assert_eq!(newer_client.behind(), Some(Behind::Gateway));
        assert_eq!(
            Behind::Gateway.strip(Updating::Arriving),
            Phrase::ShellGatewayBehind,
            "a newer client is not asked to update"
        );
        let newer_gateway = known(70, 116).warning(70, 115).expect("a mismatch");
        assert_eq!(newer_gateway.behind(), Some(Behind::Client));
        assert_eq!(
            Behind::Client.strip(Updating::ByHand),
            Phrase::ShellUpdateRequired
        );

        assert_eq!(
            known(69, 116).warning(70, 115).and_then(Warning::behind),
            Some(Behind::Gateway),
            "the protocol's direction counts before the view's"
        );
        assert_eq!(
            known(71, 114).warning(70, 115).and_then(Warning::behind),
            Some(Behind::Client)
        );
        assert_eq!(Warning::Older.behind(), None);
        assert_eq!(Warning::Silent.behind(), None);
        for lang in Lang::ALL {
            assert_ne!(
                Behind::Gateway.strip(Updating::ByHand).text(lang),
                Behind::Client.strip(Updating::ByHand).text(lang)
            );
        }
    }

    #[test]
    fn a_mismatch_says_both_numbers_in_every_language() {
        for lang in Lang::ALL {
            let said = Warning::View {
                theirs: 31,
                ours: 30,
            }
            .explain(lang);
            assert!(said.contains("31") && said.contains("30"), "{said}");
            let said = Warning::Protocol { theirs: 2, ours: 1 }.explain(lang);
            assert!(said.contains('2') && said.contains('1'), "{said}");
        }
    }
}
