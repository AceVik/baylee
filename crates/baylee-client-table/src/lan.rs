//! What a LAN party needs of the table: a game to show, and a place for the records of
//! the games that are played on this computer.

use crate::host::record::Record;
use crate::{InstalledHost, NetworkHost};
use baylee_client_core::bugreport::{inflate, record_file_name};
use baylee_party_client::{LanTable, Records};
use std::collections::BTreeMap;
use uuid::Uuid;

/// The game that [`Lan::take_table`](baylee_party_client::Lan::take_table) handed out.
#[must_use]
pub fn host(table: LanTable) -> InstalledHost {
    InstalledHost(Box::new(NetworkHost::party(table)))
}

/// Keeps the games of a party where offline ones are kept, a file for each. For
/// [`Hosted::records`](baylee_party_client::Hosted).
pub fn records() -> Records {
    by_game(|name| Record::open(name, None))
}

fn by_game(open: impl Fn(&str) -> Option<Record> + Send + 'static) -> Records {
    // `None` is a game that is not kept, or is complete.
    let mut games = BTreeMap::<Uuid, Option<Record>>::new();
    Box::new(move |game, piece| {
        let kept = games.entry(game).or_insert_with(|| {
            // The name says nothing about the game's seed, which stays the program's.
            open(&record_file_name(
                crate::host::wall_ms(),
                game.as_u64_pair().1,
            ))
        });
        let Some(record) = kept else { return };
        // The engine packs each piece by itself, whole lines of it. Dropping the record
        // completes the file, so that it can be watched while the party goes on.
        let kept_on =
            inflate(piece).is_some_and(|lines| record.accept(&lines).is_ok() && !ends(&lines));
        if !kept_on {
            *kept = None;
        }
    })
}

/// Whether a record's last line is in this piece.
fn ends(piece: &[u8]) -> bool {
    let line = piece.strip_suffix(b"\n").unwrap_or_default();
    let start = line.iter().rposition(|byte| *byte == b'\n');
    line[start.map_or(0, |at| at + 1)..].starts_with(br#"{"kind":"end""#)
}

#[cfg(test)]
mod tests;
