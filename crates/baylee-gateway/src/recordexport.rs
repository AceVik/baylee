//! The anonymised export of game records, for training and balancing
//! (`baylee-gateway records export --out <dir>`; `docs/privacy.md`
//! §"Game records and reports (#315, #307, #308)", "Training and
//! balancing use only the anonymised export").
//!
//! A stored record already names nobody (seats are numbers, #315); what
//! ties it to a person is outside it: the game's id, which is the join to
//! `game_record_seat` (who sat where) and to a feedback report, and which as
//! a version-7 UUID is a time too; and the host's clock on every line (`at`). The
//! export keeps neither. Each record is written as `NNNNNN.jsonl.gz`, by a
//! count over the records in a random order (the order the database keeps
//! them in is when they were played), with no id, no time and no index
//! beside it. What stays is what
//! training and balancing read: the build, the preset (format, seed, seats
//! with their teams, decks and printings, the house's profiles), every input
//! with its seat and who answered it, the chair changes, a seat's connection
//! lost and back, what a seat said about showing its hand, each seat's
//! declared mind (the model a seat said it was), and the end.
//!
//! The record is read as JSON, not as the engine's types: the gateway links
//! no rules. So the shape is held loudly instead: a line of a kind this
//! export does not know refuses the record rather than passing through, a
//! seat's `Human` controller loses its account number, and the written text
//! is searched for everything that names an account seated at the game (its
//! id, email, username and display name) and refused on a find.
//! Refused records are counted, never named.

use std::io::{Read as _, Write as _};
use std::path::{Path, PathBuf};

use serde_json::Value;

/// The line kinds a record holds (`baylee_gamehost::record::Line`), every
/// one of them: a kind missing here refuses every record that has a line of
/// it. `connection` and `setting` (26.11.2026) were missing until
/// 09.12.2026, so every game with a lost connection or a hand shown to a
/// teammate was left out of the exports in between (#574). Neither names
/// anyone: a seat, how long its chair waited, which seats a hand was shown
/// to.
const KINDS: [&str; 7] = [
    "header",
    "input",
    "chair",
    "connection",
    "setting",
    "declared_mind",
    "end",
];

/// Fields whose value is a hash, the public table's digest (`seen`) or a
/// card's printing id: hex and uuids,
/// which a short name could occur in by chance, and which name no one.
const NOT_SEARCHED: [&str; 4] = ["kind", "hash", "seen", "scryfall_id"];

/// Below this many characters a name is not searched for: it would occur by
/// chance in anything (a username has at least three).
const SHORTEST_SEARCHED: usize = 3;

const USAGE: &str = "usage: baylee-gateway records export --out <directory>

Writes every complete game record, anonymised, as <directory>/NNNNNN.jsonl.gz:
no game id, no time, no account; beside a record played to its end, each
seat's mana stream as NNNNNN.mana.<seat>.jsonl.gz (#574); each seat's Mana-AI comparison batches as
NNNNNN.manacompare.<seat>.jsonl.gz (`mana_compare_v1`); and builds.json,
the builds the records were played on. Needs DATABASE_URL. The directory
must be new or empty.";

/// A record with nothing left in it that ties it to an account, or why it
/// cannot be exported. `jsonl` is the record's text (JSON Lines), `names`
/// what names the accounts seated at its game.
pub(crate) fn anonymise(jsonl: &str, names: &[String]) -> Result<String, String> {
    let names: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| n.chars().count() >= SHORTEST_SEARCHED)
        .collect();
    let mut out = String::with_capacity(jsonl.len());
    for (n, line) in jsonl.lines().enumerate() {
        if line.trim().is_empty() {
            continue;
        }
        let mut value: Value =
            serde_json::from_str(line).map_err(|e| format!("line {}: {e}", n + 1))?;
        let object = value
            .as_object_mut()
            .ok_or_else(|| format!("line {}: not an object", n + 1))?;
        let kind = object
            .get("kind")
            .and_then(Value::as_str)
            .ok_or_else(|| format!("line {}: no kind", n + 1))?
            .to_owned();
        if !KINDS.contains(&kind.as_str()) {
            return Err(format!("line {}: a line of kind `{kind}`", n + 1));
        }
        match kind.as_str() {
            "header" => forget_accounts(object),
            "declared_mind" => forget_addresses(object),
            _ => {}
        }
        // The host's clock: with the order of the lines, when it was played.
        if let Some(at) = object.get_mut("at") {
            *at = Value::from(0u64);
        }
        // The line is said, never the name.
        if names.iter().any(|name| mentions(&value, name)) {
            return Err(format!("line {} names a seated account", n + 1));
        }
        out.push_str(&value.to_string());
        out.push('\n');
    }
    if out.is_empty() {
        return Err("an empty record".to_owned());
    }
    Ok(out)
}

/// A declared mind's model id that reads as an address (something `@` a
/// domain) becomes `unnamed`: a model id is self-declared, and the shape
/// it is held to lets `@` through for a model's version (`claude@20261001`).
fn forget_addresses(line: &mut serde_json::Map<String, Value>) {
    let Some(model) = line.get_mut("mind").and_then(|m| m.get_mut("model")) else {
        return;
    };
    let address = model
        .as_str()
        .and_then(|m| m.split_once('@'))
        .is_some_and(|(_, after)| after.contains('.'));
    if address {
        *model = Value::from("unnamed");
    }
}

/// A random order of `count` items (Fisher–Yates over the OS's randomness).
fn shuffled(count: usize) -> Result<Vec<usize>, String> {
    let mut order: Vec<usize> = (0..count).collect();
    for i in (1..count).rev() {
        let mut bytes = [0u8; 8];
        getrandom::fill(&mut bytes).map_err(|e| format!("no randomness: {e}"))?;
        let j = usize::try_from(u64::from_le_bytes(bytes) % (i as u64 + 1)).unwrap_or(0);
        order.swap(i, j);
    }
    Ok(order)
}

/// A header's seats: a `Human` controller's account number becomes 0.
fn forget_accounts(header: &mut serde_json::Map<String, Value>) {
    let Some(seats) = header
        .get_mut("preset")
        .and_then(|p| p.get_mut("seats"))
        .and_then(Value::as_array_mut)
    else {
        return;
    };
    for seat in seats {
        if let Some(human) = seat
            .get_mut("controller")
            .and_then(|c| c.get_mut("Human"))
            .and_then(Value::as_object_mut)
        {
            for number in human.values_mut() {
                *number = Value::from(0u64);
            }
        }
    }
}

/// Whether a string anywhere in `value` (but under [`NOT_SEARCHED`]) holds
/// `name`, ignoring case.
fn mentions(value: &Value, name: &str) -> bool {
    let name = name.to_lowercase();
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match value {
            Value::String(text) => {
                if text.to_lowercase().contains(&name) {
                    return true;
                }
            }
            Value::Array(items) => stack.extend(items),
            Value::Object(fields) => stack.extend(
                fields
                    .iter()
                    .filter(|(key, _)| !NOT_SEARCHED.contains(&key.as_str()))
                    .map(|(_, v)| v),
            ),
            Value::Null | Value::Bool(_) | Value::Number(_) => {}
        }
    }
    false
}

/// A stored record (one or more gzip members, one per piece the engine
/// sent) as text.
fn ungzip(data: &[u8]) -> Result<String, String> {
    let mut text = String::new();
    flate2::read::MultiGzDecoder::new(data)
        .read_to_string(&mut text)
        .map_err(|e| format!("not a gzip of text: {e}"))?;
    Ok(text)
}

/// Whether a record's text ends in its `end` line: a game that was played
/// to its end, which is the only kind whose mana streams are exported
/// (#574, M1). An admin's close or an engine that died leaves none.
fn ends(text: &str) -> bool {
    text.lines()
        .rev()
        .find(|line| !line.trim().is_empty())
        .and_then(|line| serde_json::from_str::<Value>(line).ok())
        .is_some_and(|line| line["kind"] == "end")
}

/// Free-text values in a client's payment stream or comparison batch.
const STREAM_TEXTS: [&str; 5] = ["build", "planner", "format", "mode", "model"];

/// Also check the client's free-form comparison reason names, which are
/// keys in `counts.outside` rather than text values.
fn names_in_stream(value: &Value, name: &str) -> bool {
    let name = name.to_lowercase();
    let mut stack = vec![value];
    while let Some(value) = stack.pop() {
        match value {
            Value::Object(fields) => {
                for (key, field) in fields {
                    match field {
                        Value::Object(reasons) if key == "outside" => {
                            if reasons
                                .keys()
                                .any(|reason| reason.to_lowercase().contains(&name))
                            {
                                return true;
                            }
                        }
                        Value::String(text) if STREAM_TEXTS.contains(&key.as_str()) => {
                            if text.to_lowercase().contains(&name) {
                                return true;
                            }
                        }
                        _ => stack.push(field),
                    }
                }
            }
            Value::Array(items) => stack.extend(items),
            _ => {}
        }
    }
    false
}

/// The mana streams of one exported game (`docs/protocol/records.md` §"Mana
/// payments for training"), one file a seat, as `(seat, JSON Lines)`: the
/// head first, its `game` the export's file `stem` (the export keeps no
/// game id), then the stream's lines as they were kept. A stream in which a
/// seated account's name occurs is left out.
fn mana_streams(
    stem: &str,
    streams: &[baylee_db::mana::Stream],
    names: &[String],
) -> Vec<(u8, String)> {
    let names: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| n.chars().count() >= SHORTEST_SEARCHED)
        .collect();
    let mut out = Vec::with_capacity(streams.len());
    'streams: for stream in streams {
        let Ok(mut head) = serde_json::from_str::<Value>(&stream.head) else {
            continue;
        };
        head["game"] = Value::from(stem);
        let mut text = String::new();
        for line in std::iter::once(Ok(head)).chain(
            stream
                .lines
                .iter()
                .map(|line| serde_json::from_str::<Value>(line)),
        ) {
            let Ok(line) = line else {
                continue 'streams;
            };
            if names.iter().any(|name| names_in_stream(&line, name)) {
                continue 'streams;
            }
            text.push_str(&line.to_string());
            text.push('\n');
        }
        out.push((stream.seat, text));
    }
    out
}

/// The Mana-AI comparison batches of one exported game (`mana_compare_v1`),
/// one file a seat, as `(seat, JSON Lines)`: a line a batch, its `game` the
/// export's file `stem`. A seat in whose batches a seated account's name
/// occurs is left out.
fn mana_compares(
    stem: &str,
    batches: &[baylee_db::mana_compare::Batch],
    names: &[String],
) -> Vec<(u8, String)> {
    let names: Vec<&str> = names
        .iter()
        .map(String::as_str)
        .filter(|n| n.chars().count() >= SHORTEST_SEARCHED)
        .collect();
    let mut seats: std::collections::BTreeMap<u8, Option<String>> =
        std::collections::BTreeMap::new();
    for batch in batches {
        let parse = |text: &str| serde_json::from_str::<Value>(text).ok();
        let (Some(client), Some(counts), Some(samples)) = (
            parse(&batch.client),
            parse(&batch.counts),
            parse(&batch.samples),
        ) else {
            seats.insert(batch.seat, None);
            continue;
        };
        let line = serde_json::json!({
            "contract": "mana_compare_v1",
            "game": stem,
            "seat": batch.seat,
            "client": client,
            "model": batch.model,
            "mode": batch.mode,
            "format": batch.format,
            "seats": batch.seats,
            "counts": counts,
            "samples": samples,
        });
        if names.iter().any(|name| names_in_stream(&line, name)) {
            seats.insert(batch.seat, None);
            continue;
        }
        if let Some(text) = seats
            .entry(batch.seat)
            .or_insert_with(|| Some(String::new()))
        {
            text.push_str(&line.to_string());
            text.push('\n');
        }
    }
    seats
        .into_iter()
        .filter_map(|(seat, text)| text.map(|text| (seat, text)))
        .collect()
}

/// Every build the exported records were played on, with the engine
/// artifact each names (`builds.json`): what the training side checks out
/// to replay a record on the build that wrote it (#574, M1).
#[derive(Default)]
struct Builds(std::collections::BTreeMap<String, Value>);

impl Builds {
    /// Notes the build a record's header names.
    fn note(&mut self, text: &str) {
        let Some(header) = text
            .lines()
            .next()
            .and_then(|line| serde_json::from_str::<Value>(line).ok())
        else {
            return;
        };
        if let Some(build) = header["build"].as_str() {
            self.0
                .entry(build.to_owned())
                .or_insert_with(|| header.get("execution").cloned().unwrap_or(Value::Null));
        }
    }

    /// The manifest: each build and its execution identity (`null` for a
    /// record from before it).
    fn json(&self) -> String {
        let builds: Vec<Value> = self
            .0
            .iter()
            .map(|(build, execution)| serde_json::json!({"build": build, "execution": execution}))
            .collect();
        serde_json::json!({ "builds": builds }).to_string()
    }
}

/// One gzip member.
fn gzip(text: &str) -> std::io::Result<Vec<u8>> {
    let mut encoder = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(text.as_bytes())?;
    encoder.finish()
}

/// `baylee-gateway records …`: the exit status.
pub(crate) async fn cli(args: &[String]) -> i32 {
    let out = match args {
        [command, flag, dir] if command == "export" && flag == "--out" => PathBuf::from(dir),
        [help] if help == "help" || help == "--help" => {
            println!("{USAGE}");
            return 0;
        }
        _ => {
            eprintln!("baylee-gateway records: {USAGE}");
            return 2;
        }
    };
    let Some(url) = std::env::var("DATABASE_URL").ok().filter(|u| !u.is_empty()) else {
        eprintln!("baylee-gateway records: DATABASE_URL is not set");
        return 1;
    };
    let db = match baylee_db::connect(&url, 1).await {
        Ok(db) => db,
        Err(e) => {
            eprintln!("baylee-gateway records: {e:#}");
            return 1;
        }
    };
    match export(&db, &out).await {
        Ok((written, refused)) => {
            println!("exported {written} records, refused {refused}");
            0
        }
        Err(why) => {
            eprintln!("baylee-gateway records: {why}");
            1
        }
    }
}

/// Writes every complete record into `out`: how many, and how many were
/// refused.
async fn export(db: &sea_orm::DatabaseConnection, out: &Path) -> Result<(usize, usize), String> {
    std::fs::create_dir_all(out).map_err(|e| format!("cannot make {}: {e}", out.display()))?;
    let leftover = std::fs::read_dir(out)
        .map_err(|e| format!("cannot read {}: {e}", out.display()))?
        .next()
        .is_some();
    if leftover {
        // An export beside another would number over it, or be mistaken for
        // one with the other's records in it.
        return Err(format!("{} is not empty", out.display()));
    }
    let ids = baylee_db::records::complete_ids(db)
        .await
        .map_err(|e| format!("the records: {e}"))?;
    // The database lists them by when they were played; the numbers must
    // not say that.
    let ids: Vec<_> = shuffled(ids.len())?
        .into_iter()
        .map(|i| ids[i].clone())
        .collect();
    let (mut written, mut refused) = (0usize, 0usize);
    let mut builds = Builds::default();
    for id in ids {
        let Some(record) = baylee_db::records::for_export(db, &id)
            .await
            .map_err(|e| format!("a record: {e}"))?
        else {
            continue;
        };
        let names = baylee_db::records::seated_identities(db, &id)
            .await
            .map_err(|e| format!("a record's seats: {e}"))?;
        let anonymous = ungzip(&record.data).and_then(|text| anonymise(&text, &names));
        let Ok(text) = anonymous else {
            refused += 1;
            continue;
        };
        written += 1;
        let stem = format!("{written:06}");
        let path = out.join(format!("{stem}.jsonl.gz"));
        let bytes = gzip(&text).map_err(|e| format!("compressing: {e}"))?;
        std::fs::write(&path, bytes)
            .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
        builds.note(&text);
        if ends(&text) {
            let streams = baylee_db::mana::streams_of(db, &id)
                .await
                .map_err(|e| format!("a record's mana streams: {e}"))?;
            for (seat, mana) in mana_streams(&stem, &streams, &names) {
                let path = out.join(format!("{stem}.mana.{seat}.jsonl.gz"));
                let bytes = gzip(&mana).map_err(|e| format!("compressing: {e}"))?;
                std::fs::write(&path, bytes)
                    .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
            }
            let batches = baylee_db::mana_compare::batches_of(db, &id)
                .await
                .map_err(|e| format!("a record's mana comparisons: {e}"))?;
            for (seat, text) in mana_compares(&stem, &batches, &names) {
                let path = out.join(format!("{stem}.manacompare.{seat}.jsonl.gz"));
                let bytes = gzip(&text).map_err(|e| format!("compressing: {e}"))?;
                std::fs::write(&path, bytes)
                    .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
            }
        }
    }
    let path = out.join("builds.json");
    std::fs::write(&path, builds.json())
        .map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    Ok((written, refused))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEADER: &str = r#"{"kind":"header","record":1,"build":"b","hash":"abc","preset":{"format":"Standard","seed":7,"seats":[{"controller":{"Human":{"user_id":42}},"team":1,"deck":[{"card":3,"print":0}]},{"controller":{"Ai":"Sharp"},"team":2,"deck":[]}]}}"#;

    fn record(lines: &[&str]) -> String {
        let mut text = String::new();
        for line in lines {
            text.push_str(line);
            text.push('\n');
        }
        text
    }

    fn lines(text: &str) -> Vec<Value> {
        text.lines()
            .map(|l| serde_json::from_str(l).expect("json"))
            .collect()
    }

    /// The account number a `Human` seat carries, and the host's clock,
    /// do not survive; seats, teams, decks, minds and the end do.
    #[test]
    fn an_account_number_and_the_clock_are_dropped_and_the_game_stays() {
        let text = record(&[
            HEADER,
            r#"{"kind":"input","n":1,"at":1791000000000,"seat":0,"by":"seat","action":"Concede","hash":"h"}"#,
            r#"{"kind":"declared_mind","n":2,"at":1791000000001,"seat":1,"mind":{"kind":"llm_api","provider":"anthropic","model":"claude-sonnet-5-5"}}"#,
            r#"{"kind":"end","n":3,"at":1791000000002,"winners":[1],"reason":"concede"}"#,
        ]);
        let out = lines(&anonymise(&text, &[]).expect("exported"));
        let seats = &out[0]["preset"]["seats"];
        assert_eq!(seats[0]["controller"]["Human"]["user_id"], 0, "{seats}");
        assert_eq!(seats[0]["team"], 1);
        assert_eq!(seats[0]["deck"][0]["card"], 3);
        assert_eq!(seats[1]["controller"]["Ai"], "Sharp");
        for line in &out[1..] {
            assert_eq!(line["at"], 0, "{line}");
        }
        assert_eq!(out[1]["seat"], 0);
        assert_eq!(out[2]["mind"]["model"], "claude-sonnet-5-5");
        assert_eq!(out[3]["winners"][0], 1);
        assert!(!anonymise(&text, &[]).unwrap().contains("1791000000"));
    }

    /// `seen` and `turn` (`baylee_gamehost::record::Line`) are the game's,
    /// not an account's: the export keeps them as written.
    #[test]
    fn the_digest_and_the_turn_of_a_record_survive_the_export() {
        let text = record(&[
            r#"{"kind":"header","record":1,"build":"b","hash":"abc","seen":"30b17ab8dd2e7087","preset":{"seats":[]}}"#,
            r#"{"kind":"input","n":0,"at":5,"seat":0,"by":"seat","action":"Concede","hash":"h","seen":"deb49d0b74b15d90"}"#,
            r#"{"kind":"end","n":1,"at":6,"winners":[1],"reason":"concede","turn":7}"#,
        ]);
        let out = lines(&anonymise(&text, &[]).expect("exported"));
        assert_eq!(out[0]["seen"], "30b17ab8dd2e7087");
        assert_eq!(out[1]["seen"], "deb49d0b74b15d90");
        assert_eq!(out[2]["turn"], 7);
        assert_eq!(out[1]["at"], 0, "the clock still goes");
    }

    /// A digest is hex, which any name made of a-f occurs in by chance
    /// (a username `bad`, `dead`, `ace`): like a hash, it is not searched,
    /// or a record is refused for a coincidence.
    #[test]
    fn a_name_found_in_a_digest_by_chance_does_not_refuse_the_record() {
        let text = record(&[
            r#"{"kind":"header","record":1,"build":"b","hash":"abc","seen":"00ace00ace00ace0","preset":{"seats":[]}}"#,
            r#"{"kind":"input","n":0,"at":0,"seat":0,"by":"seat","action":"Concede","hash":"h","seen":"0dead0dead0dead0"}"#,
        ]);
        assert!(
            anonymise(&text, &["ace".to_owned()]).is_ok(),
            "a name in the header's seen"
        );
        assert!(
            anonymise(&text, &["dead".to_owned()]).is_ok(),
            "a name in an input's seen"
        );
    }

    /// A game in which a connection was lost and came back, and a hand was
    /// shown to a teammate, is exported: those lines are the record's own,
    /// and their host time goes like every other line's.
    #[test]
    fn a_record_with_a_lost_connection_and_a_shown_hand_is_exported() {
        let text = record(&[
            HEADER,
            r#"{"kind":"connection","n":0,"at":1791000000000,"seat":0,"change":{"lost":{"wait_secs":180}},"sealed":4}"#,
            r#"{"kind":"connection","n":1,"at":1791000000500,"seat":0,"change":"back","sealed":5}"#,
            r#"{"kind":"setting","n":2,"at":1791000000900,"seat":0,"setting":{"ShareHand":2},"sealed":5}"#,
            r#"{"kind":"end","n":3,"at":1791000001000,"winners":[1],"reason":"concede"}"#,
        ]);
        let out = lines(&anonymise(&text, &[]).expect("exported"));
        assert_eq!(out.len(), 5);
        assert_eq!(out[1]["change"]["lost"]["wait_secs"], 180);
        assert_eq!(out[2]["change"], "back");
        assert_eq!(out[3]["setting"]["ShareHand"], 2);
        for line in &out[1..] {
            assert_eq!(line["at"], 0, "{line}");
        }
    }

    /// Every kind of line a record can hold is one the export knows. The
    /// match names every `Line` variant, so a new one does not compile here
    /// until it is named; each sample is read as a `Line` and written back
    /// under the kind the export lists, so a spelling that moved fails too.
    #[test]
    fn the_export_knows_every_kind_of_record_line() {
        use baylee_gamehost::record::Line;
        const fn kind(line: &Line) -> &'static str {
            match line {
                Line::Header { .. } => "header",
                Line::Input { .. } => "input",
                Line::Chair { .. } => "chair",
                Line::Connection { .. } => "connection",
                Line::Setting { .. } => "setting",
                Line::DeclaredMind { .. } => "declared_mind",
                Line::End { .. } => "end",
            }
        }
        // The header's preset is the engine's whole game definition; the
        // match above holds its kind, every other kind is read here.
        let samples = [
            r#"{"kind":"input","n":0,"at":0,"seat":0,"by":"seat","action":"PassPriority","hash":"h"}"#,
            r#"{"kind":"chair","n":1,"at":0,"seat":0,"change":"taken_over"}"#,
            r#"{"kind":"connection","n":2,"at":0,"seat":0,"change":"back"}"#,
            r#"{"kind":"setting","n":3,"at":0,"seat":0,"setting":{"RequestHand":1}}"#,
            r#"{"kind":"declared_mind","n":4,"at":0,"seat":0,"mind":{"kind":"human"}}"#,
            r#"{"kind":"end","n":5,"at":0,"winners":[],"reason":"draw"}"#,
        ];
        let mut read = vec!["header"];
        for sample in samples {
            let line: Line =
                serde_json::from_str(sample).unwrap_or_else(|e| panic!("{sample}: {e}"));
            let written = serde_json::to_value(&line).expect("a line serializes");
            assert_eq!(written["kind"], kind(&line), "{sample}");
            read.push(kind(&line));
        }
        read.sort_unstable();
        let mut known = KINDS.to_vec();
        known.sort_unstable();
        assert_eq!(read, known, "the export lists exactly the record's kinds");
    }

    /// A kind this export does not know refuses the record instead of
    /// passing through: a positive list goes silent on a new line kind.
    #[test]
    fn a_line_of_an_unknown_kind_refuses_the_record() {
        let text = record(&[HEADER, r#"{"kind":"chat","seat":0,"text":"hi"}"#]);
        assert!(anonymise(&text, &[]).is_err());
        assert!(anonymise("not json\n", &[]).is_err());
        assert!(anonymise("", &[]).is_err());
    }

    /// A seated account's name, id or email anywhere in the text refuses
    /// the record, in any case; a name too short to search for, and a hash
    /// a name happens to occur in, do not.
    #[test]
    fn a_seated_accounts_name_anywhere_refuses_the_record() {
        let mind = r#"{"kind":"declared_mind","n":1,"at":0,"seat":0,"mind":{"kind":"llm_cli","model":"Rhea-bot"}}"#;
        let text = record(&[HEADER, mind]);
        let named = |name: &str| anonymise(&text, &[name.to_owned()]);
        assert!(named("rhea").is_err(), "a display name in a mind");
        assert!(named("RHEA").is_err());
        assert!(named("Sharp").is_err(), "a name in a seat's profile");
        assert!(named("rh").is_ok(), "two characters are searched nowhere");
        assert!(named("abc").is_ok(), "a header's hash is not searched");
        assert!(named("zoe").is_ok());
    }

    /// A model id shaped like an address is written as `unnamed`; a
    /// model's version after `@` stays.
    #[test]
    fn a_model_id_like_an_address_is_not_kept() {
        let mind = |model: &str| {
            format!(
                r#"{{"kind":"declared_mind","n":1,"at":0,"seat":0,"mind":{{"kind":"llm_cli","model":"{model}"}}}}"#
            )
        };
        let model_of = |model: &str| {
            let text = anonymise(&record(&[HEADER, &mind(model)]), &[]).unwrap();
            lines(&text)[1]["mind"]["model"].clone()
        };
        assert_eq!(model_of("someone@example.org"), "unnamed");
        assert_eq!(
            model_of("claude-sonnet-5-5@20261001"),
            "claude-sonnet-5-5@20261001"
        );
        assert_eq!(model_of("claude-sonnet-5-5"), "claude-sonnet-5-5");
    }

    /// A record played to its end takes its mana streams along; one an
    /// admin closed, or whose engine died, ends without an `end` and does
    /// not.
    #[test]
    fn only_a_record_played_to_its_end_takes_its_streams() {
        let played = record(&[
            HEADER,
            r#"{"kind":"end","n":0,"at":0,"winners":[1],"reason":"concede"}"#,
        ]);
        assert!(ends(&played));
        let closed = record(&[
            HEADER,
            r#"{"kind":"input","n":0,"at":0,"seat":0,"by":"seat","action":"PassPriority","hash":"h"}"#,
        ]);
        assert!(!ends(&closed));
        assert!(!ends(""));
    }

    fn stream(seat: u8, build: &str) -> baylee_db::mana::Stream {
        baylee_db::mana::Stream {
            seat,
            head: format!(
                r#"{{"contract":"mana_payment_v1","game":"019b2f6c-0000-7000-8000-000000000000","seat":{seat},"client":{{"build":"{build}","planner":"manaplan","planner_revision":1}}}}"#
            ),
            lines: vec![
                r#"{"kind":"stray","t":5,"source":7,"tap":"intrinsic","color":null,"second":null,"n":3}"#
                    .to_owned(),
            ],
        }
    }

    /// Each seat's stream is its own file's lines: the head first with the
    /// file stem for the game (no game id leaves), then the lines as kept.
    /// A stream whose client-written text holds a seated account's name is
    /// left out; a name that only occurs in the contract's own words (a
    /// player called `plan`, `spell` or `human`) leaves it be.
    #[test]
    fn a_seats_stream_names_its_game_by_the_file_stem_and_nobody() {
        let streams = [stream(0, "0.3.4 (abc)"), stream(1, "0.3.4 Alice's build")];
        let names = ["alice".to_owned(), "intrinsic".to_owned()];
        let out = mana_streams("000042", &streams, &names);
        assert_eq!(out.len(), 1, "the stream naming Alice is left out");
        let (seat, text) = &out[0];
        assert_eq!(*seat, 0);
        let lines = lines(text);
        assert_eq!(lines[0]["game"], "000042");
        assert!(!text.contains("019b2f6c"), "no game id leaves");
        assert_eq!(lines[1]["kind"], "stray");
        assert_eq!(lines[1]["n"], 3);
    }

    /// The comparison batches go out a file a seat, naming the game by the
    /// file stem; a seat whose batch names an account is left out.
    #[test]
    fn a_seats_comparison_batches_are_exported_without_the_game_id() {
        let batch = |seat: u8, build: &str| baylee_db::mana_compare::Batch {
            seat,
            client: format!(r#"{{"build":"{build}","planner":"mana-net"}}"#),
            model: "bmn2-w64r2-41736a02615aed96".to_owned(),
            mode: "net".to_owned(),
            format: Some(1),
            seats: 2,
            counts: r#"{"decisions":3}"#.to_owned(),
            samples: r#"["AAAA"]"#.to_owned(),
        };
        let mut named_reason = batch(2, "0.3.4");
        named_reason.counts = r#"{"decisions":1,"outside":{"Alice":1}}"#.to_owned();
        let batches = [
            batch(0, "0.3.4"),
            batch(0, "0.3.4"),
            batch(1, "Alice's build"),
            batch(2, "0.3.4"),
            named_reason,
        ];
        let out = mana_compares("000007", &batches, &["alice".to_owned()]);
        assert_eq!(out.len(), 1, "the seat naming Alice is left out");
        let (seat, text) = &out[0];
        assert_eq!(*seat, 0);
        let lines = lines(text);
        assert_eq!(lines.len(), 2);
        assert_eq!(lines[0]["game"], "000007");
        assert_eq!(lines[0]["contract"], "mana_compare_v1");
        assert_eq!(lines[0]["counts"]["decisions"], 3);
    }

    /// The manifest names every build once, with the artifact the first
    /// record of it names.
    #[test]
    fn the_build_manifest_names_every_build_once() {
        let mut builds = Builds::default();
        builds.note(r#"{"kind":"header","build":"0.3.3 (fe53112e8)","execution":{"cards":"registry@fe53112e8"}}"#);
        builds.note(r#"{"kind":"header","build":"0.3.3 (fe53112e8)"}"#);
        builds.note(r#"{"kind":"header","build":"0.3.2 (9938d6171)"}"#);
        builds.note("not json");
        let manifest: Value = serde_json::from_str(&builds.json()).unwrap();
        let listed = manifest["builds"].as_array().unwrap();
        assert_eq!(listed.len(), 2);
        assert_eq!(listed[0]["build"], "0.3.2 (9938d6171)");
        assert_eq!(listed[0]["execution"], Value::Null);
        assert_eq!(listed[1]["execution"]["cards"], "registry@fe53112e8");
    }

    #[test]
    fn a_shuffle_keeps_every_record_once() {
        let order = shuffled(1000).unwrap();
        let mut sorted = order.clone();
        sorted.sort_unstable();
        assert_eq!(sorted, (0..1000).collect::<Vec<_>>());
        assert_ne!(
            order, sorted,
            "a thousand in their own order by chance: never"
        );
        assert_eq!(shuffled(0).unwrap(), Vec::<usize>::new());
    }

    #[test]
    fn a_stored_record_of_several_pieces_reads_whole() {
        let mut stored = gzip("{\"kind\":\"header\"}\n").unwrap();
        stored.extend(gzip("{\"kind\":\"end\"}\n").unwrap());
        assert_eq!(
            ungzip(&stored).unwrap(),
            "{\"kind\":\"header\"}\n{\"kind\":\"end\"}\n"
        );
    }
}
