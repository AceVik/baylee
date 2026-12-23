//! The tables' chats: only the table the player is at counts as "the
//! table"; those before it are kept to be read again, by table, up to
//! [`TABLES_KEPT`] and no longer than the player's history length.
//!
//! Who sat there and in which format is written to a sealed file of its own
//! ([`TABLES_FILE`]). It stays on this device: the account's archive takes
//! the state file and the history logs, and nothing else.

use std::collections::BTreeMap;

use baylee_protocol::social::Conv;
use baylee_seal::{Entropy, RestKind, at_rest_open, at_rest_seal};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::super::convs::{ChatLine, ConvId, LineKind};
use super::super::disk::{ChatDisk, TABLES_FILE};
use super::super::{Effect, history, sealing};
use super::Social;

/// How many tables' chats are kept beside the current one: past this the
/// oldest goes. The archive holds a bounded number of conversations, and a
/// player sits at new tables without end.
pub const TABLES_KEPT: usize = 50;

/// What is written down of one table.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct TableNote {
    /// The others' handles, in seat order.
    people: Vec<String>,
    /// The format's stored word (`lobby::shelf::format_label` says it).
    #[serde(skip_serializing_if = "Option::is_none")]
    format: Option<String>,
}

/// The tables' notes and where they stand against the file.
#[derive(Debug, Default)]
pub(super) struct TableNotes {
    by_game: BTreeMap<String, TableNote>,
    /// The file was read (or found missing) on this device's own disk. Until
    /// then nothing is written, so a file is never replaced unread and the
    /// copy an archive is built from never holds one.
    ready: bool,
    dirty: bool,
    /// How many tables the file names.
    written: usize,
}

/// A table sat at before, as the list shows it.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct OlderTable {
    /// The lobby game.
    pub game: String,
    /// When, Unix milliseconds.
    pub at: u64,
    /// The others' handles; from the lines where nothing was written down.
    pub people: Vec<String>,
    /// The format's stored word, when known.
    pub format: Option<String>,
    /// How many messages are kept.
    pub messages: usize,
}

/// The lobby game a table's or a team's conversation belongs to.
#[must_use]
pub fn game_of(conv: &ConvId) -> Option<&str> {
    match conv {
        Conv::Table { game } | Conv::Team { game, .. } => Some(game),
        _ => None,
    }
}

impl Social {
    /// Whether `conv` is shown among the running conversations: a table's
    /// or a team's only while the player is at that table.
    #[must_use]
    pub fn is_current(&self, conv: &ConvId) -> bool {
        game_of(conv).is_none_or(|game| {
            self.table
                .as_ref()
                .is_some_and(|t| !t.watching && t.game == game)
        })
    }

    /// Whether [`Self::older_tables`] has any, asked on every frame.
    #[must_use]
    pub fn has_older_tables(&self) -> bool {
        self.convs.iter().any(|c| {
            game_of(&c.id).is_some()
                && !self.is_current(&c.id)
                && c.lines.iter().any(says_something)
        })
    }

    /// The tables sat at before the current one that have something to read,
    /// newest first.
    #[must_use]
    pub fn older_tables(&self) -> Vec<OlderTable> {
        let mut found: BTreeMap<&str, OlderTable> = BTreeMap::new();
        for conv in self.convs.iter().filter(|c| !self.is_current(&c.id)) {
            let Some(game) = game_of(&conv.id) else {
                continue;
            };
            for line in &conv.lines {
                let LineKind::Message { from, mine, .. } = &line.kind else {
                    continue;
                };
                let table = found.entry(game).or_insert_with(|| OlderTable {
                    game: game.to_owned(),
                    at: sealing::uuid_ms(game).unwrap_or(line.at),
                    people: Vec::new(),
                    format: None,
                    messages: 0,
                });
                table.messages += 1;
                if !mine && !table.people.contains(&from.handle) {
                    table.people.push(from.handle.clone());
                }
            }
        }
        let mut tables: Vec<OlderTable> = found.into_values().collect();
        for table in &mut tables {
            if let Some(note) = self.notes.by_game.get(&table.game) {
                if !note.people.is_empty() {
                    table.people.clone_from(&note.people);
                }
                table.format.clone_from(&note.format);
            }
        }
        tables.sort_by(|a, b| (b.at, &b.game).cmp(&(a.at, &a.game)));
        tables
    }

    /// The latest `limit` lines of one table, its team's among them, oldest
    /// first, that say `query`.
    #[must_use]
    pub fn table_lines(&self, game: &str, limit: usize, query: &str) -> Vec<(&ConvId, &ChatLine)> {
        self.lines_of(|c| game_of(&c.id) == Some(game), |_, _| true, limit, query)
    }

    /// Reads what was written down of the kept tables. Called with this
    /// device's own disk once the history is restored.
    pub fn restore_tables(&mut self, disk: &dyn ChatDisk) {
        let mut stored = disk
            .read(TABLES_FILE)
            .and_then(|bytes| {
                at_rest_open(
                    self.device.vault_key(),
                    RestKind::State,
                    TABLES_FILE,
                    &bytes,
                )
                .ok()
            })
            .and_then(|plain| serde_json::from_slice::<BTreeMap<String, TableNote>>(&plain).ok())
            .unwrap_or_default();
        self.notes.written = stored.len();
        stored.retain(|game, _| self.convs.iter().any(|c| game_of(&c.id) == Some(game)));
        self.notes.dirty |= stored.len() != self.notes.written;
        // What this run learned already is newer than the file.
        for (game, note) in stored {
            self.notes.by_game.entry(game).or_insert(note);
        }
        self.notes.ready = true;
        self.bump();
    }

    /// Writes down who sits at the table the player is at.
    pub(super) fn note_the_table(&mut self) {
        let Some(table) = self.table.as_ref().filter(|t| !t.watching) else {
            return;
        };
        let people: Vec<String> = table
            .roster
            .iter()
            .filter(|s| s.tag() != Some(&self.me.tag))
            .map(|s| s.handle.clone())
            .collect();
        let note = self.notes.by_game.entry(table.game.clone()).or_default();
        // A seat given up after the game, or a listing that lags, does not
        // take back who was there.
        let mut next = note.clone();
        if people.len() >= note.people.len() {
            next.people = people;
        }
        if table.format.is_some() {
            next.format.clone_from(&table.format);
        }
        if *note != next {
            *note = next;
            self.notes.dirty = true;
        }
    }

    /// A line arrived at a table: from now on its note is worth keeping.
    pub(super) fn a_table_spoke(&mut self, conv: &ConvId) {
        self.notes.dirty |= game_of(conv).is_some();
    }

    /// Writes the notes of the tables that have something to read.
    pub(super) fn flush_tables(&mut self, out: &mut Vec<Effect>, rng: &mut dyn Entropy) {
        if !self.notes.dirty || !self.notes.ready {
            return;
        }
        self.notes.dirty = false;
        let kept: BTreeMap<&String, &TableNote> = self
            .notes
            .by_game
            .iter()
            .filter(|_| self.prefs.history_days > 0)
            .filter(|(game, _)| {
                self.convs
                    .iter()
                    .any(|c| game_of(&c.id) == Some(game) && c.lines.iter().any(says_something))
            })
            .collect();
        if kept.is_empty() && self.notes.written == 0 {
            return;
        }
        self.notes.written = kept.len();
        let Ok(json) = serde_json::to_vec(&kept).map(Zeroizing::new) else {
            return;
        };
        if let Ok(sealed) = at_rest_seal(
            self.device.vault_key(),
            RestKind::State,
            TABLES_FILE,
            &json,
            rng,
        ) {
            out.push(Effect::SaveTables(sealed));
        }
    }

    /// Removes one older table's chat from this device, or every one
    /// (`None`). The table the player is at stays.
    pub(super) fn forget_tables(&mut self, game: Option<&str>, out: &mut Vec<Effect>) {
        let gone: Vec<ConvId> = self
            .convs
            .iter()
            .map(|c| &c.id)
            .filter(|id| !self.is_current(id))
            .filter(|id| game_of(id).is_some_and(|g| game.is_none_or(|game| g == game)))
            .cloned()
            .collect();
        self.remove_conversations(&gone, out);
    }

    /// Keeps the newest [`TABLES_KEPT`] tables and drops those with nothing
    /// left to read. The order is the games' own (their ids carry the time),
    /// so every device of an account keeps the same ones.
    pub(super) fn prune_tables(&mut self, out: &mut Vec<Effect>) {
        let kept: Vec<String> = self
            .older_tables()
            .into_iter()
            .take(TABLES_KEPT)
            .map(|t| t.game)
            .collect();
        let gone: Vec<ConvId> = self
            .convs
            .iter()
            .map(|c| &c.id)
            .filter(|id| !self.is_current(id))
            .filter(|id| game_of(id).is_some_and(|game| !kept.iter().any(|k| k == game)))
            .cloned()
            .collect();
        self.remove_conversations(&gone, out);
    }

    fn remove_conversations(&mut self, gone: &[ConvId], out: &mut Vec<Effect>) {
        if gone.is_empty() {
            return;
        }
        for id in gone {
            let text = id.to_string();
            self.convs.retain(|c| c.id != *id);
            self.state.convs.retain(|c| c.id != text);
            self.state.muted.remove(&text);
            self.evidence.retain(|key, _| key.conv != *id);
            out.push(Effect::RewriteHistory {
                file: history::file_path(self.device.vault_key(), id),
                bytes: Vec::new(),
            });
        }
        let convs = &self.convs;
        let current = self.table.as_ref().map(|t| t.game.as_str());
        self.notes.by_game.retain(|game, _| {
            current == Some(game) || convs.iter().any(|c| game_of(&c.id) == Some(game))
        });
        self.notes.dirty = true;
        self.dirty = true;
        self.bump();
    }
}

fn says_something(line: &ChatLine) -> bool {
    matches!(line.kind, LineKind::Message { .. })
}
