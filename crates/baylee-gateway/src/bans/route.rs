//! `GET /bans`: every paper format's list and what changed, for anybody.
//!
//! The one route that answers with something of the card feed and asks for no
//! session. What it says is names, verdicts and days: facts, with their
//! source beside them and nothing else of the feed (`docs/legal/images.md`
//! §3). It is made once and kept until a list moves, and an address may ask
//! it sixty times a minute.

use super::{HIGHLANDER, council};
use crate::banlists::card_of;
use crate::{Shared, StatusCode, err};
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::{IntoResponse as _, Response};
use baylee_banlists::council::{Group, List, Ruling, SOURCE};
use baylee_cards::formats::{
    EUROPEAN_BANS_SINCE, copies_of, english_name, limits_of, restricts_leading,
};
use baylee_cardtext::{
    BanChange, BanEntry, BanSource, BansBody, DeckSize, FormatBans, ListStatus, MAX_CHANGES,
};
use baylee_catalog::{PAPER_FORMATS, PaperLists, VerdictChange};
use baylee_db::format_lists as store;
use sha2::{Digest as _, Sha256};
use std::collections::BTreeMap;
use std::net::SocketAddr;
use std::sync::Arc;
use std::time::{Duration, Instant};

/// How many times an address may ask in [`WINDOW`].
const ASKS: usize = 60;
const WINDOW: Duration = Duration::from_secs(60);
/// How long an answer stands before the store is asked whether it still does.
const FRESH: Duration = Duration::from_secs(5);
/// Where European Highlander stands among the formats: behind the ones most
/// people play and before the rest.
const BEFORE_HIGHLANDER: &str = "duel";

/// The answer, and how often an address asked for it.
pub(crate) struct Cache {
    held: tokio::sync::Mutex<Option<Arc<Held>>>,
    asks: crate::auth::RateLimiter,
}

impl Default for Cache {
    fn default() -> Self {
        Self {
            held: tokio::sync::Mutex::new(None),
            asks: crate::auth::RateLimiter::new(WINDOW, ASKS),
        }
    }
}

struct Held {
    /// What it was made of.
    of: Origin,
    /// When that was last compared.
    at: Instant,
    /// `"<version>"`.
    tag: HeaderValue,
    body: bytes::Bytes,
}

/// What an answer is made of: another of any of these makes another answer.
#[derive(Clone, PartialEq)]
struct Origin {
    catalog: Option<i64>,
    council: Option<store::Stored>,
}

/// `GET /bans`.
///
/// @route GET /bans
/// @scope public
/// @summary Every paper format's ban list and the newest changes
/// @description What each paper format bans, restricts and has on trial, with
/// the day each change was made where its source names one, else the day this
/// gateway first read it (`docs/protocol/bans.md` §"The formats' lists and
/// their changes (GET /bans)"). For anybody: no session, no cookie, the same
/// answer for all. Without a filled catalog it holds European Highlander
/// alone. Answers `304` where `If-None-Match` names the current `ETag`.
/// @tag Catalog
/// @return 200: `$BansBody`
/// @return-header 200 etag: String "The body's `version`, quoted"
/// @return 304: "The lists are the ones the caller has"
/// @return 429: `$ErrorBody` "More than sixty questions in a minute from this address (an IPv6 /64 counts as one)"
/// @return-header 429 Retry-After: u64 "Seconds to wait: 60"
/// @return 503: `$ErrorBody` "The gateway's database is unavailable"
pub(crate) async fn bans(
    State(state): State<Shared>,
    ConnectInfo(addr): ConnectInfo<SocketAddr>,
    headers: HeaderMap,
) -> Response {
    let refused = |status, wait: &'static str, why| {
        let (status, body) = err(status, why);
        (status, [(header::RETRY_AFTER, wait)], body).into_response()
    };
    let ip = crate::rate_limit_ip(&state.trusted_proxies, addr.ip(), &headers);
    if !state.bans.asks.allow(&ip) {
        return refused(StatusCode::TOO_MANY_REQUESTS, "60", "too many requests");
    }
    let held = match held(&state).await {
        Ok(held) => held,
        Err(e) => {
            tracing::warn!("the ban lists cannot be read: {e:#}");
            return refused(
                StatusCode::SERVICE_UNAVAILABLE,
                "30",
                "the ban lists cannot be read now",
            );
        }
    };
    let same = headers
        .get(header::IF_NONE_MATCH)
        .and_then(|value| value.to_str().ok())
        .is_some_and(|tags| {
            tags.split(',')
                .any(|tag| tag.trim().trim_start_matches("W/").as_bytes() == held.tag.as_bytes())
        });
    let mut response = if same {
        StatusCode::NOT_MODIFIED.into_response()
    } else {
        let json = [(header::CONTENT_TYPE, "application/json")];
        (json, held.body.clone()).into_response()
    };
    let out = response.headers_mut();
    out.insert(header::ETAG, held.tag.clone());
    out.insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=300"),
    );
    response
}

/// The answer as it stands. Whoever comes while it is made waits for it: a
/// flood reads the store once.
async fn held(state: &Shared) -> anyhow::Result<Arc<Held>> {
    let mut kept = state.bans.held.lock().await;
    if let Some(held) = kept.as_ref().filter(|held| held.at.elapsed() < FRESH) {
        return Ok(Arc::clone(held));
    }
    let of = Origin {
        catalog: match &state.catalog {
            Some(catalog) => Some(catalog.data_version().await?),
            None => None,
        },
        council: store::stored(&state.db, HIGHLANDER).await?,
    };
    let at = Instant::now();
    let held = if let Some(held) = kept.as_ref().filter(|held| held.of == of) {
        Held {
            of,
            at,
            tag: held.tag.clone(),
            body: held.body.clone(),
        }
    } else {
        let paper = match &state.catalog {
            Some(catalog) => catalog.paper_lists().await?,
            None => PaperLists::default(),
        };
        let changes = store::changes(&state.db, HIGHLANDER).await?;
        let read_on = of.council.as_ref().and_then(|stored| stored.read_on);
        let list = council(&state.db).await;
        let body = assemble(
            &paper,
            &list,
            &changes,
            read_on.map(|day| day.to_string()).as_deref(),
        );
        Held {
            of,
            at,
            tag: HeaderValue::from_str(&format!("\"{}\"", body.version))?,
            body: serde_json::to_vec(&body)?.into(),
        }
    };
    let held = Arc::new(held);
    *kept = Some(Arc::clone(&held));
    Ok(held)
}

/// The whole answer.
fn assemble(
    paper: &PaperLists,
    council: &List,
    council_changes: &[store::Change],
    council_read: Option<&str>,
) -> BansBody {
    let mut formats = Vec::new();
    let mut changes = Vec::new();
    let vintage = paper.lists.get("vintage").map_or(&[][..], Vec::as_slice);
    let highlander = |changes: &mut Vec<BanChange>| {
        let own: Vec<(String, BanChange)> = council_changes
            .iter()
            .map(|change| (change.oracle_id.to_string(), council_change(change)))
            .collect();
        let made = highlander(council, vintage, &own, council_read);
        changes.extend(own.into_iter().map(|(_, change)| change));
        made
    };
    // A catalog nobody filled knows no format, and then only the council's
    // list is said.
    for key in PAPER_FORMATS {
        if let Some(cards) = paper.lists.get(key) {
            let own: Vec<(String, BanChange)> = paper
                .changes
                .iter()
                .filter(|change| change.format == key)
                .map(|change| (change.oracle_id.clone(), feed_change(change, &paper.names)))
                .collect();
            formats.push(of_the_feed(key, cards, &own, paper));
            changes.extend(own.into_iter().map(|(_, change)| change));
        }
        if key == BEFORE_HIGHLANDER {
            formats.push(highlander(&mut changes));
        }
    }
    // Stable: what one day brought stays in the order of the formats.
    changes.sort_by(|a, b| b.seen.cmp(&a.seen));
    changes.truncate(MAX_CHANGES);
    for format in &mut formats {
        // Without the day it was read: read again it says what it said.
        let read = format.read.take();
        format.version = hash(format);
        format.read = read;
    }
    let mut body = BansBody {
        version: String::new(),
        formats,
        changes,
    };
    body.version = hash(&body);
    body
}

/// A format whose list comes with the card feed.
fn of_the_feed(
    key: &str,
    cards: &[(String, ListStatus)],
    changes: &[(String, BanChange)],
    paper: &PaperLists,
) -> FormatBans {
    let newest = newest(changes);
    let mut format = FormatBans {
        key: key.to_owned(),
        name: english_name(key).to_owned(),
        rule: rule(key, paper.standard.as_ref()),
        deck: deck_size(key),
        changed: changed(changes),
        source: BanSource {
            name: "Scryfall".into(),
            url: "https://scryfall.com/".into(),
        },
        official: official(key),
        read: paper.read.clone(),
        history_from: paper.history_from.clone(),
        ..FormatBans::default()
    };
    for (oracle_id, status) in cards {
        let change = newest.get(oracle_id.as_str());
        let entry = BanEntry {
            since: change.and_then(|change| change.since.clone()),
            seen: change.map(|change| change.seen.clone()),
            ..named(oracle_id, &paper.names)
        };
        match status {
            ListStatus::Banned => &mut format.banned,
            ListStatus::Restricted if restricts_leading(key) => &mut format.banned_as_commander,
            ListStatus::Restricted => &mut format.restricted,
            ListStatus::BannedAsCommander => &mut format.banned_as_commander,
        }
        .push(entry);
    }
    sort(&mut format);
    format
}

/// European Highlander: the council's cards, and those of the categories it
/// bans, which are the ones Vintage bans.
fn highlander(
    council: &List,
    vintage: &[(String, ListStatus)],
    changes: &[(String, BanChange)],
    read: Option<&str>,
) -> FormatBans {
    let newest = newest(changes);
    let mut format = FormatBans {
        key: HIGHLANDER.to_owned(),
        name: english_name(HIGHLANDER).to_owned(),
        rule: rule(HIGHLANDER, None),
        deck: deck_size(HIGHLANDER),
        changed: changed(changes),
        source: BanSource {
            name: "European Highlander Council".into(),
            url: SOURCE.into(),
        },
        read: read.map(str::to_owned),
        history_from: Some(EUROPEAN_BANS_SINCE.to_owned()),
        ..FormatBans::default()
    };
    let none = BTreeMap::new();
    for (oracle_id, ruling) in council.iter() {
        let change = newest.get(oracle_id);
        let entry = BanEntry {
            since: change.and_then(|change| change.since.clone()),
            seen: change.map(|change| change.seen.clone()),
            ..named(oracle_id, &none)
        };
        match ruling {
            Ruling::Banned { group } => format.banned.push(BanEntry {
                group: match group {
                    Group::Power => None,
                    Group::Dexterity => Some("dexterity".into()),
                    Group::Policy => Some("policy".into()),
                },
                ..entry
            }),
            Ruling::Trial { from, until } => format.trial.push(BanEntry {
                since: Some(from.to_string()),
                until: Some(until.to_string()),
                seen: None,
                ..entry
            }),
        }
    }
    for (oracle_id, status) in vintage {
        if *status == ListStatus::Banned && council.ruling(oracle_id).is_none() {
            format.banned.push(BanEntry {
                group: Some("category".into()),
                ..named(oracle_id, &none)
            });
        }
    }
    sort(&mut format);
    format
}

fn sort(format: &mut FormatBans) {
    for list in [
        &mut format.banned,
        &mut format.restricted,
        &mut format.banned_as_commander,
        &mut format.trial,
    ] {
        list.sort_by(|a, b| a.name.cmp(&b.name).then(a.index.cmp(&b.index)));
    }
}

/// The card's name and number here; the catalog's name for one the ledger
/// does not have yet.
fn named(oracle_id: &str, names: &BTreeMap<String, String>) -> BanEntry {
    let (index, name) = card_of(oracle_id);
    BanEntry {
        name: if name.is_empty() {
            names.get(oracle_id).cloned().unwrap_or_default()
        } else {
            name
        },
        index,
        ..BanEntry::default()
    }
}

/// Each card's newest change; `changes` hold the newest first.
fn newest(changes: &[(String, BanChange)]) -> BTreeMap<&str, &BanChange> {
    let mut newest = BTreeMap::new();
    for (oracle_id, change) in changes {
        newest.entry(oracle_id.as_str()).or_insert(change);
    }
    newest
}

/// The day of the newest change: the source's own where it names one.
fn changed(changes: &[(String, BanChange)]) -> Option<String> {
    changes
        .iter()
        .map(|(_, change)| change.since.as_ref().unwrap_or(&change.seen))
        .max()
        .cloned()
}

fn feed_change(change: &VerdictChange, names: &BTreeMap<String, String>) -> BanChange {
    let BanEntry { name, index, .. } = named(&change.oracle_id, names);
    let word = |word: &str| {
        if word == "restricted" && restricts_leading(&change.format) {
            ListStatus::BannedAsCommander.word().to_owned()
        } else {
            word.to_owned()
        }
    };
    BanChange {
        format: change.format.clone(),
        name,
        index,
        was: word(&change.was),
        now: word(&change.now),
        seen: change.seen.clone(),
        ..BanChange::default()
    }
}

fn council_change(change: &store::Change) -> BanChange {
    let BanEntry { name, index, .. } = named(&change.oracle_id.to_string(), &BTreeMap::new());
    BanChange {
        format: HIGHLANDER.to_owned(),
        name,
        index,
        was: change.was.clone(),
        now: change.now.clone(),
        since: change.since.map(|day| day.to_string()),
        until: change.until.map(|day| day.to_string()),
        seen: change.seen.to_string(),
        read_by: change.read_by.clone(),
    }
}

/// Which cards a format takes, in a sentence of our own: for a reader the
/// list is too long for.
fn rule(key: &str, standard: Option<&(String, String)>) -> String {
    let said = match key {
        "standard" => {
            return standard.map_or_else(
                || "Cards from the sets of the last three years, except the banned ones.".into(),
                |(oldest, newest)| {
                    format!("Cards from the sets {oldest} to {newest}, except the banned ones.")
                },
            );
        }
        "pioneer" => {
            "Cards from expansions and core sets since Return to Ravnica (2012), except the \
             banned ones."
        }
        "modern" => {
            "Cards from expansions and core sets since Eighth Edition (2003) and from the sets \
             made for Modern, except the banned ones."
        }
        "legacy" => "Cards from every paper set, except the banned ones.",
        "vintage" => {
            "Cards from every paper set, except the banned ones; one copy each of the \
             restricted ones."
        }
        "pauper" => "Cards that were printed as a common, except the banned ones.",
        "commander" => {
            "Cards from every paper set in the commander's colors, one copy each except basic \
             lands, except the banned ones."
        }
        "duel" => {
            "Cards from every paper set in the commander's colors, one copy each except basic \
             lands, except the banned ones; some may be in the deck but not lead it."
        }
        "premodern" => {
            "Cards from the sets Fourth Edition (1995) to Scourge (2003), except the banned ones."
        }
        "oathbreaker" => {
            "A planeswalker leads the deck with a signature spell; cards from every paper set in \
             its colors, one copy each except basic lands, except the banned ones."
        }
        "paupercommander" => {
            "Commons in the colors of an uncommon commander, one copy each except basic lands, \
             except the banned ones."
        }
        HIGHLANDER => {
            "Cards from every paper set, one copy each except basic lands, except the banned \
             ones."
        }
        _ => "",
    };
    said.to_owned()
}

/// The page of whoever keeps the format, where the list was not read there.
fn official(key: &str) -> Option<BanSource> {
    let (name, url) = match key {
        "standard" | "pioneer" | "modern" | "legacy" | "vintage" | "pauper" | "commander" => (
            "Wizards of the Coast",
            "https://magic.wizards.com/en/banned-restricted-list",
        ),
        "duel" => ("Duel Commander", "https://www.mtgdc.info/"),
        "premodern" => ("Premodern", "https://premodernmagic.com/"),
        "oathbreaker" => ("Oathbreaker", "https://oathbreakermtg.org/"),
        "paupercommander" => ("PDH Home Base", "https://pdhhomebase.com/"),
        _ => return None,
    };
    Some(BanSource {
        name: name.to_owned(),
        url: url.to_owned(),
    })
}

fn deck_size(key: &str) -> Option<DeckSize> {
    let limits = limits_of(key)?;
    let small = |n: usize| u32::try_from(n).unwrap_or(u32::MAX);
    Some(DeckSize {
        cards: small(limits.main),
        exact: limits.exact,
        copies: small(copies_of(key)?),
        sideboard: small(limits.side),
    })
}

/// The first 16 hex digits of the SHA-256 of `said`, whose own version is
/// still empty.
fn hash(said: &impl serde::Serialize) -> String {
    let bytes = serde_json::to_vec(said).unwrap_or_default();
    crate::auth::hex_lower(&Sha256::digest(&bytes)[..8])
}

#[cfg(test)]
mod tests;
