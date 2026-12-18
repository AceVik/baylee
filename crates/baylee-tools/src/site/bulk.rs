//! Bounded-memory Scryfall printing selection and the picture permission rule.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File};
use std::io::{BufRead, BufReader, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, ensure};
use serde_json::Value;

pub(super) const PICTURED: [&str; 5] = [
    "implemented",
    "generated",
    "partial",
    "unimplemented",
    "never",
];
/// Universes Beyond set codes, the belt under each printing's own marks
/// (Scryfall's `promo_types` "universesbeyond" and the triangle stamp,
/// [`universes_beyond`]). Every crossover set is here with its commander
/// decks, tokens, promos, inserts and art series: each is a set all of whose
/// printings Scryfall marks Universes Beyond, but for one stray in `trk`
/// and one in `tfin`, which is why the belt is there (measured on Scryfall's
/// set list and bulk data, 18.12.2026). `clu` holds Universes Beyond cards
/// beside others and was listed before; Central lists it too. Mixed sets
/// (Secret Lair, store and event promos) are not, so only a printing's own
/// payload decides them.
#[rustfmt::skip]
pub(super) const UB_SETS: [&str; 81] = [
    // The Lord of the Rings, The Hobbit
    "ltr", "ltc", "tltr", "tltc", "pltr", "pltc", "altr", "altc", "mltr",
    "hob", "hoc", "thob", "ahob", "ahoc",
    // Doctor Who, Fallout, Assassin's Creed
    "who", "twho", "pip", "tpip", "acr", "tacr", "aacr", "macr",
    // Final Fantasy
    "fin", "fic", "fca", "tfin", "tfic", "pfin", "rfin", "wfin", "pss5", "afin", "afic",
    // Warhammer 40,000, Transformers, Jurassic World
    "40k", "t40k", "bot", "tbot", "rex", "trex",
    // Marvel: Super Heroes, Spider-Man, Marvel Universe, Darkhold Destiny
    "msh", "msc", "tmsh", "tmsc", "smsh", "fmsc", "amsh",
    "spm", "spe", "tspm", "pspm", "aspm", "mar", "lmar", "mdd", "mdc", "tmdd",
    // Avatar: The Last Airbender
    "tla", "tle", "ptla", "ttla", "ttle", "atla", "atle", "ftla", "jtla", "stla",
    // Teenage Mutant Ninja Turtles
    "tmt", "tmc", "pza", "ttmt", "ttmc", "atmt", "ftmc",
    // Star Trek
    "trk", "trc", "sds", "ttrk", "ttrc", "atrk", "atrc",
    // Ravnica: Clue Edition
    "clu",
];
const UA: &str = "baylee-site-card-status/1 (+https://github.com/AceVik/baylee)";

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Fact {
    pub stamp: Option<String>,
    pub uri: Option<String>,
    pub artist: Option<String>,
    pub set: Option<String>,
    /// Scryfall's `promo_types` names "universesbeyond" (any case).
    pub ub: bool,
}
pub(super) type Facts = BTreeMap<String, Fact>;
pub(super) type Printings = BTreeMap<String, BTreeMap<String, String>>;

pub(super) fn string<'a>(c: &'a Value, key: &str) -> Option<&'a str> {
    c.get(key)?.as_str().filter(|s| !s.is_empty())
}

pub(super) fn valid_uuid(s: &str) -> bool {
    s.len() == 36
        && s.bytes().enumerate().all(|(i, b)| {
            if [8, 13, 18, 23].contains(&i) {
                b == b'-'
            } else {
                b.is_ascii_digit() || (b'a'..=b'f').contains(&b)
            }
        })
}

pub(super) fn valid_code(s: &str) -> bool {
    !s.is_empty()
        && s.bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
}

/// The printing `img` of a card listed in `listed`, if the page may show it:
/// a pictured status, a card not listed in a Universes Beyond set, and a
/// printing whose own payload was read and is not Universes Beyond. A
/// printing nobody read is not shown: without its payload nothing says it
/// is not a crossover card (a Star Trek basic carries no triangle).
pub(super) fn pictured<'a>(
    status: &str,
    listed: &str,
    img: Option<&'a str>,
    facts: &Facts,
) -> Option<&'a str> {
    let img = img.filter(|s| !s.is_empty())?;
    if !PICTURED.contains(&status) || UB_SETS.contains(&listed) {
        return None;
    }
    let f = facts.get(img)?;
    if f.ub
        || f.stamp.as_deref() == Some("triangle")
        || UB_SETS.contains(&f.set.as_deref().unwrap_or(listed))
    {
        return None;
    }
    Some(img)
}

/// Whether a Scryfall payload marks its printing Universes Beyond, as Baylee
/// Central's importer reads it: `promo_types` names "universesbeyond" (any
/// case), the triangle security stamp, or a set in [`UB_SETS`].
pub(super) fn universes_beyond(c: &Value) -> bool {
    promo_ub(c)
        || string(c, "security_stamp") == Some("triangle")
        || string(c, "set").is_some_and(|s| UB_SETS.contains(&s))
}

fn promo_ub(c: &Value) -> bool {
    c.get("promo_types")
        .and_then(Value::as_array)
        .is_some_and(|types| {
            types
                .iter()
                .filter_map(Value::as_str)
                .any(|t| t.eq_ignore_ascii_case("universesbeyond"))
        })
}

pub(super) fn fact(c: &Value) -> Fact {
    let first = c
        .get("card_faces")
        .and_then(Value::as_array)
        .and_then(|f| f.first());
    let uri = string(c, "scryfall_uri")
        .and_then(|s| s.split('?').next())
        .filter(|s| s.starts_with("https://scryfall.com/card/"));
    Fact {
        stamp: string(c, "security_stamp").map(str::to_owned),
        uri: uri.map(str::to_owned),
        artist: string(c, "artist")
            .or_else(|| first.and_then(|f| string(f, "artist")))
            .map(str::to_owned),
        set: string(c, "set").map(str::to_owned),
        ub: promo_ub(c),
    }
}

pub(super) fn printing_facts(path: &Path) -> Facts {
    let mut facts = Facts::new();
    let Ok(entries) = fs::read_dir(path) else {
        return facts;
    };
    let mut paths: Vec<_> = entries
        .filter_map(std::result::Result::ok)
        .map(|e| e.path())
        .collect();
    paths.sort();
    for path in paths {
        if path.extension().is_none_or(|s| s != "json") {
            continue;
        }
        let Ok(file) = File::open(path) else {
            continue;
        };
        let Ok(c) = serde_json::from_reader::<_, Value>(BufReader::new(file)) else {
            continue;
        };
        if let Some(id) = string(&c, "id").filter(|id| valid_uuid(id)) {
            facts.insert(id.into(), fact(&c));
        }
    }
    facts
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Number {
    // Decimal strings, normalised and compared by length, avoid overflow on malicious input.
    digits: usize,
    value: String,
    suffix: String,
}
pub(super) fn num_key(s: &str) -> Number {
    let split = s.bytes().take_while(u8::is_ascii_digit).count();
    let (number, suffix) = if split == 0 {
        ("1073741824", s)
    } else {
        (&s[..split], &s[split..])
    };
    let number = number.trim_start_matches('0');
    let number = if number.is_empty() { "0" } else { number };
    Number {
        digits: number.len(),
        value: number.into(),
        suffix: suffix.into(),
    }
}
#[derive(Clone)]
struct Candidate {
    key: (bool, bool, bool, Number),
    id: String,
    fact: Fact,
}

pub(super) fn bulk_printings(
    path: &Path,
    wanted: &BTreeSet<String>,
    pinned: &BTreeSet<String>,
    facts: Option<&mut Facts>,
) -> Result<Printings> {
    choose_with(open(path)?, wanted, pinned, facts)
}

/// Scryfall's bulk data as lines, plain or gzip (by the `.gz` extension).
pub(super) fn open(path: &Path) -> Result<BufReader<Box<dyn Read>>> {
    let file = File::open(path).context("open Scryfall bulk input")?;
    let reader: Box<dyn Read> = if path.extension().is_some_and(|s| s == "gz") {
        Box::new(flate2::read::MultiGzDecoder::new(file))
    } else {
        Box::new(file)
    };
    Ok(BufReader::new(reader))
}

#[cfg(test)]
pub(super) fn choose(
    reader: impl BufRead,
    wanted: &BTreeSet<String>,
    facts: Option<&mut Facts>,
) -> Result<Printings> {
    choose_with(reader, wanted, &BTreeSet::new(), facts)
}

/// One printing of the bulk data, from line `line_number` (zero-based) of
/// either shape Scryfall serves: JSON lines, or a JSON list with one printing
/// per line. `None` for a line that holds no printing (`[`, `]`, blank).
pub(super) fn payload(line: &str, line_number: usize) -> Result<Option<Value>> {
    let line = line.trim().trim_end_matches(',');
    if !line.starts_with('{') {
        return Ok(None);
    }
    serde_json::from_str(line)
        .map(Some)
        .with_context(|| format!("invalid bulk JSON at line {}", line_number + 1))
}

/// The oracle id of a printing, from its face for a card whose faces carry
/// it (a reversible card).
pub(super) fn oracle(c: &Value) -> Option<&str> {
    string(c, "oracle_id").or_else(|| {
        c.get("card_faces")
            .and_then(Value::as_array)
            .and_then(|f| f.first())
            .and_then(|f| string(f, "oracle_id"))
    })
}

/// Whether a printing is English (a payload that names no language is).
pub(super) fn english(c: &Value) -> bool {
    c.get("lang").is_none_or(|l| l == "en")
}

/// Whether Scryfall holds a picture of the printing: an image on the card or
/// on a face, and not a missing or placeholder one.
pub(super) fn scanned(c: &Value) -> bool {
    let faces_image = c
        .get("card_faces")
        .and_then(Value::as_array)
        .is_some_and(|faces| faces.iter().any(|f| f.get("image_uris").is_some()));
    (c.get("image_uris").is_some() || faces_image)
        && !matches!(string(c, "image_status"), Some("missing" | "placeholder"))
}

/// [`choose`], which also keeps the facts of each `pinned` printing it reads
/// (the pool's own printings), chosen or not, so the picture rule can read
/// their payload too.
pub(super) fn choose_with(
    reader: impl BufRead,
    wanted: &BTreeSet<String>,
    pinned: &BTreeSet<String>,
    facts: Option<&mut Facts>,
) -> Result<Printings> {
    let mut facts = facts;
    let mut best: BTreeMap<String, BTreeMap<String, Candidate>> = BTreeMap::new();
    for (line_number, line) in reader.lines().enumerate() {
        let Some(c) = payload(&line?, line_number)? else {
            continue;
        };
        let Some(oid) = oracle(&c).filter(|o| wanted.contains(*o)) else {
            continue;
        };
        if !english(&c) || !scanned(&c) {
            continue;
        }
        let id = string(&c, "id")
            .filter(|id| valid_uuid(id))
            .context("bulk printing has invalid id")?;
        let set = string(&c, "set")
            .filter(|s| valid_code(s))
            .context("bulk printing has invalid set code")?;
        let candidate = Candidate {
            key: (
                universes_beyond(&c),
                c["promo"].as_bool().unwrap_or(false),
                c["digital"].as_bool().unwrap_or(false),
                num_key(string(&c, "collector_number").unwrap_or("")),
            ),
            id: id.into(),
            fact: fact(&c),
        };
        if pinned.contains(id)
            && let Some(facts) = facts.as_deref_mut()
        {
            facts.insert(candidate.id.clone(), candidate.fact.clone());
        }
        let slots = best.entry(oid.into()).or_default();
        for slot in [set, "*"] {
            if slots.get(slot).is_none_or(|old| candidate.key < old.key) {
                slots.insert(slot.into(), candidate.clone());
            }
        }
    }
    Ok(best
        .into_iter()
        .map(|(oid, slots)| {
            let ids = slots
                .into_iter()
                .map(|(set, candidate)| {
                    if let Some(facts) = facts.as_deref_mut() {
                        facts.insert(candidate.id.clone(), candidate.fact);
                    }
                    (set, candidate.id)
                })
                .collect();
            (oid, ids)
        })
        .collect())
}

fn agent(seconds: u64) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(seconds)))
        .build()
        .into()
}

pub(super) fn sets(cache: &Path, fetch: bool) -> Result<BTreeMap<String, Value>> {
    if !cache.exists() && fetch {
        let response = agent(60)
            .get("https://api.scryfall.com/sets")
            .header("User-Agent", UA)
            .header("Accept", "application/json")
            .call()?;
        if let Some(parent) = cache.parent() {
            fs::create_dir_all(parent)?;
        }
        let mut temp = tempfile::NamedTempFile::new_in(cache.parent().unwrap_or(Path::new(".")))?;
        std::io::copy(&mut response.into_body().into_reader(), &mut temp)?;
        temp.persist(cache)?;
    }
    if !cache.exists() {
        return Ok(BTreeMap::new());
    }
    let doc: Value = serde_json::from_reader(BufReader::new(File::open(cache)?))?;
    let data = doc["data"]
        .as_array()
        .context("set cache has no data array")?;
    data.iter()
        .map(|s| {
            let code = string(s, "code")
                .filter(|s| valid_code(s))
                .context("invalid cached set code")?;
            Ok((code.into(), s.clone()))
        })
        .collect()
}

pub(super) fn fetch_bulk(dir: &Path) -> Result<PathBuf> {
    let mut response = agent(60)
        .get("https://api.scryfall.com/bulk-data/default-cards")
        .header("User-Agent", UA)
        .header("Accept", "application/json")
        .call()?;
    let meta: Value = response.body_mut().read_json()?;
    let uri = string(&meta, "jsonl_download_uri")
        .or_else(|| string(&meta, "download_uri"))
        .context("bulk metadata missing download URI")?;
    ensure!(uri.starts_with("https://"), "bulk download must use HTTPS");
    let filename = uri
        .split('?')
        .next()
        .unwrap_or(uri)
        .rsplit('/')
        .next()
        .filter(|s| !s.is_empty() && *s != "." && *s != "..")
        .context("bulk download has no filename")?;
    let path = dir.join(filename);
    if !path.exists() {
        fs::create_dir_all(dir)?;
        let response = agent(600)
            .get(uri)
            .header("User-Agent", UA)
            .header("Accept-Encoding", "identity")
            .call()?;
        let mut temp = tempfile::NamedTempFile::new_in(dir)?;
        std::io::copy(&mut response.into_body().into_reader(), &mut temp)?;
        temp.persist(&path)?;
    }
    Ok(path)
}
