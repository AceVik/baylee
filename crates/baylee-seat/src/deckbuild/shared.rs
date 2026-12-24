//! The decks a host offers to everybody (`GET /decks/shared`: the house
//! decks and the preconstructed decks), kept beside an AI's own
//! (`<dir>/shared.json`). The runner holds them to the host's check and
//! names the ones that pass to Central, where an administrator can choose
//! them for an AI (`docs/llm-seat.md` §"The setup at Central").

use super::check::Rows;
use super::facts;
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

/// The file's name in an AI's deck directory.
pub const FILE: &str = "shared.json";

/// The most decks one reading fetches; the next one goes on from there.
const MOST: usize = 600;

/// What a host offers to everybody.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Shared {
    /// The gateway's origin they came from.
    pub gateway: String,
    /// The decks, as the host listed them.
    pub decks: Vec<SharedDeck>,
}

/// One of them.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedDeck {
    /// Its ID at the host, which a new version keeps.
    pub id: String,
    /// `house` or `preconstructed`.
    pub kind: String,
    /// The version these cards are.
    pub version: i32,
    /// Its name.
    pub name: String,
    /// What it plays (`commander`, `freeform`, …).
    pub format: String,
    /// Its main rows, a commander among them.
    pub cards: Vec<String>,
    /// Its sideboard rows.
    pub sideboard: Vec<String>,
    /// Its commanders.
    pub commanders: Vec<String>,
}

impl SharedDeck {
    /// The deck as the check reads it: the commanders named once, apart
    /// from the main rows.
    #[must_use]
    pub fn rows(&self) -> Option<Rows> {
        let mut leaders = self.commanders.clone();
        let mut main = Vec::with_capacity(self.cards.len());
        for line in &self.cards {
            let mut row = baylee_core::deckrow::parse(line).ok()?;
            if let Some(at) = leaders.iter().position(|name| *name == row.name) {
                leaders.remove(at);
                row.count = row.count.saturating_sub(1);
            }
            if row.count > 0 {
                main.push(baylee_core::deckrow::Row::plain(row.count, row.name).to_string());
            }
        }
        let mut sideboard = Vec::with_capacity(self.sideboard.len());
        for line in &self.sideboard {
            let row = baylee_core::deckrow::parse(line).ok()?;
            sideboard.push(baylee_core::deckrow::Row::plain(row.count, row.name).to_string());
        }
        Some(Rows {
            name: self.name.clone(),
            main,
            sideboard,
            commanders: self.commanders.clone(),
        })
    }
}

/// Where the decks of the directory `dir` lie.
#[must_use]
pub fn path_in(dir: &Path) -> PathBuf {
    dir.join(FILE)
}

/// The decks at `path`, or none.
#[must_use]
pub fn load(path: &Path) -> Option<Shared> {
    serde_json::from_slice(&std::fs::read(path).ok()?).ok()
}

/// Writes `shared` to `path`, whole.
///
/// # Errors
/// When the directory cannot be made or the file written.
pub fn save(path: &Path, shared: &Shared) -> std::io::Result<()> {
    let text = serde_json::to_vec(shared).map_err(std::io::Error::other)?;
    facts::write_whole(path, &text)
}

/// Reads the shared decks of the host at `origin` as a guest, each deck's
/// cards only where `have` does not hold that version.
///
/// # Errors
/// An origin that is none, a host that takes no guests or does not answer.
pub async fn fetch(origin: &str, have: Option<Shared>) -> anyhow::Result<Shared> {
    let origin = origin.trim().trim_end_matches('/').to_string();
    if let Some(why) = baylee_client_core::llmseat::address_fault(&origin, "the gateway") {
        anyhow::bail!(why);
    }
    let have = have
        .filter(|shared| shared.gateway == origin)
        .map_or_default(|shared| shared.decks);
    tokio::task::spawn_blocking(move || {
        facts::as_guest(&origin, |http, token| {
            read(have, |path| http.send("GET", path, Some(token), None))
        })
        .map(|decks| Shared {
            gateway: origin.clone(),
            decks,
        })
    })
    .await
    .map_err(|e| anyhow::anyhow!("fetching the shared decks: {e}"))?
}

/// The host's list, and each deck in it.
fn read(
    have: Vec<SharedDeck>,
    get: impl Fn(&str) -> anyhow::Result<(u16, Vec<u8>)>,
) -> anyhow::Result<Vec<SharedDeck>> {
    #[derive(Deserialize)]
    struct Line {
        id: String,
        kind: String,
        version: i32,
        unplayable: u32,
    }
    #[derive(Deserialize)]
    struct Whole {
        name: String,
        format: String,
        version: i32,
        cards: Vec<String>,
        sideboard: Vec<String>,
        commanders: Vec<String>,
    }
    let (status, body) = get("/decks/shared")?;
    anyhow::ensure!(status == 200, "/decks/shared answered {status}");
    let lines: Vec<Line> = serde_json::from_slice(&body)?;
    let mut kept: std::collections::BTreeMap<String, SharedDeck> = have
        .into_iter()
        .map(|deck| (deck.id.clone(), deck))
        .collect();
    let mut fetched = 0;
    let mut decks = Vec::with_capacity(lines.len());
    for line in lines {
        // The ID stands in the next request's path.
        let plain = line
            .id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            && (1..=64).contains(&line.id.len());
        if !plain || line.unplayable > 0 {
            continue;
        }
        if let Some(deck) = kept
            .remove(&line.id)
            .filter(|deck| deck.version == line.version)
        {
            decks.push(deck);
            continue;
        }
        if fetched == MOST {
            continue;
        }
        fetched += 1;
        let (status, body) = get(&format!("/decks/{}", line.id))?;
        // One that went meanwhile is left out; a host that has enough of
        // these questions is asked no more, and what was read is kept.
        match status {
            200 => {}
            429 | 503 => break,
            _ => continue,
        }
        let whole: Whole = serde_json::from_slice(&body)?;
        decks.push(SharedDeck {
            id: line.id,
            kind: line.kind,
            version: whole.version,
            name: whole.name,
            format: whole.format,
            cards: whole.cards,
            sideboard: whole.sideboard,
            commanders: whole.commanders,
        });
    }
    Ok(decks)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    fn host(asked: &RefCell<Vec<String>>, path: &str) -> (u16, Vec<u8>) {
        asked.borrow_mut().push(path.to_owned());
        let line = |id: &str, version: i32, unplayable: u32| {
            serde_json::json!({
                "id": id, "kind": "house", "version": version, "unplayable": unplayable,
                "name": "Bears", "copies": 60,
            })
        };
        let answer = match path {
            "/decks/shared" => serde_json::json!([
                line("aa-1", 2, 0),
                line("bb-2", 1, 3),
                line("../admin", 1, 0),
                line("cc-3", 1, 0),
            ]),
            "/decks/aa-1" => serde_json::json!({
                "id": "aa-1", "kind": "house", "name": "Bears", "format": "commander",
                "version": 2, "cards": ["1 Kamahl, Fist of Krosa (ONS) 268", "99 Forest"],
                "sideboard": [], "commanders": ["Kamahl, Fist of Krosa"],
            }),
            _ => return (404, b"{}".to_vec()),
        };
        (200, serde_json::to_vec(&answer).unwrap())
    }

    /// Only what the engine plays is read, never a path out of the host's
    /// own words, and a version that is held is not read again.
    #[test]
    fn a_hosts_decks_are_read_once_a_version() {
        let asked = RefCell::default();
        let decks = read(Vec::new(), |path| Ok(host(&asked, path))).unwrap();
        assert_eq!(
            asked.take(),
            ["/decks/shared", "/decks/aa-1", "/decks/cc-3"]
        );
        let [deck] = &decks[..] else {
            panic!("{decks:?}")
        };
        let rows = deck.rows().unwrap();
        assert_eq!(rows.main, ["99 Forest"], "the commander is named once");
        assert_eq!(rows.commanders, ["Kamahl, Fist of Krosa"]);
        let again = read(decks.clone(), |path| Ok(host(&asked, path))).unwrap();
        assert_eq!(asked.take(), ["/decks/shared", "/decks/cc-3"]);
        assert_eq!(again, decks);
    }
}
