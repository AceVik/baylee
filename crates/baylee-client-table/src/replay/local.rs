//! A kept record played again here (§3.1): the projection a local replay
//! runs on its worker, the Replays list's rows for the kept records, and the
//! files a developer opens by hand (`BAYLEE_REPLAY`).
//!
//! The kept records are this client's own (`crate::records`), in its folder or
//! in its page's store (`crate::files`), so they are read beside the frames;
//! nothing here writes one, and a re-run is never kept (`docs/privacy.md`).

use baylee_client_core::replay::Perspectives;
use baylee_client_core::replay::library::{Entry, LocalSeat, LocalSummary};

use crate::files::Shelf;
use crate::records::{ARCHIVE, FOLDER};
use crate::settings::Refused;
use baylee_record::Line;

/// The kept records' folder, and its archive.
fn folders() -> Option<(Shelf, Shelf)> {
    let folder = Shelf::beside_settings(FOLDER)?;
    let archive = folder.inner(ARCHIVE);
    Some((folder, archive))
}

/// A kept record's file, inflated. `None`: no such file, or not a record.
pub async fn read(file: String) -> Option<Vec<u8>> {
    if !baylee_client_core::bugreport::is_record_file_name(&file) {
        return None;
    }
    let (folder, archive) = folders()?;
    let most = crate::records::file::MAX_FILE_BYTES;
    let gzip = match folder.read(&file, most).await {
        Some(gzip) => gzip,
        None => archive.read(&file, most).await?,
    };
    baylee_client_core::bugreport::inflate(&gzip)
}

/// Archives a kept record, or brings it back (the Replays list's Archive
/// and Unarchive): the file moves between the folder and its archive.
/// Nothing is deleted. Only a file the records' own name pattern names. One
/// brought back counts as new for the retention.
///
/// # Errors
/// Why it did not move.
pub async fn archive(file: String, archived: bool) -> Result<(), Refused> {
    if !baylee_client_core::bugreport::is_record_file_name(&file) {
        return Err(Refused::Said("not a kept record".to_string()));
    }
    let (folder, archive) = folders().ok_or(Refused::Shut)?;
    if archived {
        folder.hand_over(&file, &archive).await
    } else {
        archive.hand_over(&file, &folder).await
    }
}

/// The preset a record was built from: its header's.
#[must_use]
pub fn preset(record: &[u8]) -> Option<baylee_core::preset::GamePreset> {
    let first = record.split(|b| *b == b'\n').next()?;
    match serde_json::from_slice::<Line>(first).ok()? {
        Line::Header { preset, .. } => Some(*preset),
        _ => None,
    }
}

/// What the list shows of a record, read without playing it
/// (`baylee_record::summary`), in the list's words.
#[must_use]
pub fn summary(record: &[u8]) -> Option<LocalSummary> {
    use baylee_record::Controller;
    let read = baylee_record::summary(record).ok()?;
    // Whether the record carries the public table's digest: its header
    // does from the release that wrote it on (`record::seen`).
    let checked = record
        .split(|b| *b == b'\n')
        .next()
        .and_then(|first| serde_json::from_slice::<serde_json::Value>(first).ok())
        .is_some_and(|header| header.get("seen").is_some());
    Some(LocalSummary {
        started: read.started,
        ended: (read.ended > 0).then_some(read.ended),
        complete: read.complete,
        winners: read.winners,
        turn: read.turn,
        build: read.build,
        checked,
        seats: read
            .seats
            .into_iter()
            .map(|seat| LocalSeat {
                house: match seat.controller {
                    Controller::House(level) => Some(level),
                    Controller::You | Controller::Player => None,
                },
                colours: seat.colours,
                commander: seat.commander.map(baylee_core::ids::CardIndex::get),
            })
            .collect(),
    })
}

/// Every kept record as a list entry, newest first. `build` is this
/// client's (a record it wrote itself is exact), `you` what the player is
/// called in a row.
pub async fn entries(build: String, you: String) -> Vec<Entry> {
    let Some((folder, archive)) = folders() else {
        return Vec::new();
    };
    let mut entries: Vec<Entry> = Vec::new();
    for (file, archived) in files(&folder, &archive).await {
        let shelf = if archived { &archive } else { &folder };
        if let Some(summary) = summary_of(shelf, &file).await {
            let mut entry = Entry::of_record(&file.name, &summary, &build, &you);
            entry.archived = archived;
            entries.push(entry);
        }
    }
    entries.sort_by_key(|e| std::cmp::Reverse(e.started));
    entries
}

/// The files of the folder and of its archive (`true`), each name once.
///
/// A page moves a file by writing it anew and then removing the old one, and it may be thrown away
/// between the two. The later one is where the player put it.
async fn files(folder: &Shelf, archive: &Shelf) -> Vec<(crate::files::Kept, bool)> {
    let mut files: Vec<_> = Vec::new();
    for (shelf, archived) in [(folder, false), (archive, true)] {
        let of = shelf.list().await;
        files.extend(of.into_iter().map(|file| (file, archived)));
    }
    files.sort_by(|(a, _), (b, _)| a.name.cmp(&b.name).then(b.since_ms.cmp(&a.since_ms)));
    files.dedup_by(|(later, _), (first, _)| later.name == first.name);
    files
}

/// What the list shows of the kept record `file`.
async fn summary_of(shelf: &Shelf, file: &crate::files::Kept) -> Option<LocalSummary> {
    if !baylee_client_core::bugreport::is_record_file_name(&file.name) {
        return None;
    }
    let gzip = shelf
        .read(&file.name, crate::records::file::MAX_FILE_BYTES)
        .await?;
    summary(&baylee_client_core::bugreport::inflate(&gzip)?)
}

/// A file opened by hand (`BAYLEE_REPLAY`): a record (`game-*.jsonl.gz`,
/// every perspective of every seat) or a tape.
///
/// # Errors
/// The file cannot be read, or is neither.
pub fn open_file(path: &std::path::Path) -> Result<(super::ReplaySource, Perspectives), String> {
    let bytes = crate::records::file::read(path).map_err(|e| format!("{e:?}"))?;
    let text = baylee_client_core::bugreport::inflate(&bytes)
        .or_else(|| (bytes.first() == Some(&b'{')).then(|| bytes.clone()))
        .ok_or("not a gzip of JSON Lines")?;
    let first = text.split(|b| *b == b'\n').next().unwrap_or_default();
    if serde_json::from_slice::<serde_json::Value>(first)
        .ok()
        .and_then(|v| v.get("kind").and_then(|k| k.as_str()).map(str::to_owned))
        .as_deref()
        == Some("tape")
    {
        let gzip = if bytes.first() == Some(&b'{') {
            baylee_client_core::bugreport::gzip(&bytes)
        } else {
            bytes
        };
        return Ok((
            super::ReplaySource::Tape {
                gzip: std::sync::Arc::new(gzip),
            },
            Perspectives::default(),
        ));
    }
    let preset = preset(&text).ok_or("neither a record nor a tape")?;
    let names = preset
        .seats
        .iter()
        .enumerate()
        .map(|(i, seat)| match &seat.controller {
            baylee_core::preset::SeatController::Ai(_) => format!("House {i}"),
            _ => format!("Seat {i}"),
        })
        .collect();
    let file = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("record")
        .to_string();
    Ok((
        super::ReplaySource::Record {
            bytes: std::sync::Arc::new(text),
            names,
            file,
            by_hand: true,
        },
        Perspectives::LOCAL,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A page thrown away between the writing and the removing leaves the record in both folders.
    #[test]
    fn a_record_in_both_folders_is_listed_where_it_was_put_last() {
        let path = std::env::temp_dir().join(format!("baylee-moved-{}", uuid::Uuid::now_v7()));
        let folder = Shelf::at(path.clone());
        let archive = folder.inner(ARCHIVE);
        let listed = |later: &Shelf| {
            bevy::tasks::block_on(async {
                for (shelf, name) in [(&folder, "both"), (&archive, "both"), (&archive, "old")] {
                    shelf.write(name, b"record").await.expect("written");
                    let age = u64::from(shelf != later) * 60;
                    let then = std::time::SystemTime::now() - std::time::Duration::from_secs(age);
                    let mut file = std::fs::File::options();
                    let file = file.append(true).open(shelf.path().join(name));
                    let aged = file.and_then(|file| file.set_modified(then));
                    aged.expect("aged");
                }
                let files = files(&folder, &archive).await;
                files
                    .into_iter()
                    .map(|(f, away)| (f.name, away))
                    .collect::<Vec<_>>()
            })
        };
        let row = |name: &str, away: bool| (name.to_owned(), away);
        assert_eq!(listed(&archive), [row("both", true), row("old", true)]);
        assert_eq!(listed(&folder), [row("both", false), row("old", true)]);
        std::fs::remove_dir_all(path).expect("removed");
    }
}
