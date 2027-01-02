//! The tables' chats: only the table the player is at counts as "the
//! table"; those before it are kept to be read again, by table, for as long
//! as the player's history length says and however many they are.
//!
//! Who sat there and in which format is written to a sealed file of its own
//! ([`TABLES_FILE`]). It stays on this device: the account's archive takes
//! the state file and the history logs, and nothing else.

use std::collections::{BTreeMap, BTreeSet};

use baylee_protocol::social::Conv;
use baylee_seal::{Entropy, RestKind, at_rest_open, at_rest_seal};
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use super::super::convs::{ChatLine, ConvId, Conversation, LineKind};
use super::super::disk::{ChatDisk, TABLES_FILE};
use super::super::{Effect, history, sealing};
use super::{Social, StoredState};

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
    /// The tables the file names.
    written: BTreeSet<String>,
}

/// How long a deletion is remembered: past the longest history there is
/// ([`crate::social::ChatPrefs::HISTORY_DAYS`]) every copy has dropped the
/// lines by itself.
const REMEMBERED_MS: u64 = 366 * 86_400_000;

/// The tables whose chat the player deleted, by game, with the time of the
/// deletion: no line up to then is kept or taken from another copy of the
/// history. One made only by the player: a chat that is merely missing
/// somewhere has no entry.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub(super) struct Forgotten(BTreeMap<String, u64>);

impl Forgotten {
    pub(super) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Whether a line of `conv` written `at` may be kept.
    pub(super) fn keeps(&self, conv: &ConvId, at: u64) -> bool {
        self.until(conv).is_none_or(|until| at > until)
    }

    /// Up to when `conv`'s chat was deleted, if it was.
    pub(super) fn until(&self, conv: &ConvId) -> Option<u64> {
        game_of(conv).and_then(|game| self.0.get(game)).copied()
    }

    fn add(&mut self, game: &str, until: u64) {
        let known = self.0.entry(game.to_owned()).or_default();
        *known = until.max(*known);
    }

    /// Takes in what another copy knows of deletions.
    pub(super) fn learn(&mut self, other: &Self, now_ms: u64) {
        for (game, until) in &other.0 {
            if remembered(*until, now_ms) {
                self.add(game, *until);
            }
        }
    }

    pub(super) fn prune(&mut self, now_ms: u64) {
        self.0.retain(|_, until| remembered(*until, now_ms));
    }
}

const fn remembered(until: u64, now_ms: u64) -> bool {
    until.saturating_add(REMEMBERED_MS) >= now_ms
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
        self.notes.written = stored.keys().cloned().collect();
        stored.retain(|game, _| self.convs.iter().any(|c| game_of(&c.id) == Some(game)));
        self.notes.dirty |= stored.len() != self.notes.written.len();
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
            next.format = table.format.as_deref().map(super::super::text::clean_name);
        }
        if *note != next {
            *note = next;
            // Before anything is said there it is not in the file.
            self.notes.dirty |= has_something_said(&self.convs, &table.game);
        }
    }

    /// A line arrived at a table: from now on its note is worth keeping. The
    /// lines after it change nothing in the file.
    pub(super) fn a_table_spoke(&mut self, conv: &ConvId) {
        self.notes.dirty |= game_of(conv).is_some_and(|game| !self.notes.written.contains(game));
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
            .filter(|(game, _)| has_something_said(&self.convs, game))
            .collect();
        if kept.is_empty() && self.notes.written.is_empty() {
            return;
        }
        let written = kept.keys().map(|game| (*game).clone()).collect();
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
            self.notes.written = written;
        }
    }

    /// Deletes one older table's chat, or every one in the list (`None`),
    /// here at once and everywhere else as soon as the archive gets there.
    /// The table the player is at stays.
    pub(super) fn forget_tables(&mut self, game: Option<&str>, out: &mut Vec<Effect>) {
        let gone: Vec<ConvId> = self
            .convs
            .iter()
            .map(|c| &c.id)
            .filter(|id| !self.is_current(id))
            .filter(|id| game_of(id).is_some_and(|g| game.is_none_or(|game| g == game)))
            .cloned()
            .collect();
        for id in &gone {
            // The gateway's clock may be ahead of this one.
            let newest = self
                .conversation(id)
                .and_then(|c| c.lines.iter().map(|l| l.at).max());
            if let Some(game) = game_of(id) {
                let until = self.last_now.max(newest.unwrap_or_default());
                self.state.forgotten.add(game, until);
            }
            out.push(Effect::RewriteHistory {
                file: history::file_path(self.device.vault_key(), id),
                bytes: Vec::new(),
            });
        }
        self.drop_conversations(&gone);
        self.drop_forgotten_unopened();
    }

    /// Takes the deleted lines of a chat that went on after its deletion off
    /// the list.
    pub(super) fn drop_forgotten_lines(&mut self) {
        self.drop_forgotten_unopened();
        let forgotten = &self.state.forgotten;
        if forgotten.is_empty() {
            return;
        }
        let mut lost = BTreeSet::new();
        for conv in &mut self.convs {
            if let Some(until) = forgotten.until(&conv.id) {
                let before: BTreeSet<_> = conv.files().collect();
                conv.drop_until(until);
                let after: BTreeSet<_> = conv.files().collect();
                lost.extend(before.difference(&after).copied());
            }
        }
        self.evidence.retain(|key, _| {
            forgotten.until(&key.conv).is_none()
                || self
                    .convs
                    .iter()
                    .any(|c| c.id == key.conv && c.line(&key.id).is_some())
        });
        self.lose(lost);
    }

    /// Takes the conversations `gone` off the list and out of the index.
    /// Their logs are the caller's to remove, in the same step: a log the
    /// index does not name makes the whole folder unreadable.
    pub(super) fn drop_conversations(&mut self, gone: &[ConvId]) {
        if gone.is_empty() {
            return;
        }
        let lost = self.convs.iter().filter(|c| gone.contains(&c.id));
        let lost: BTreeSet<_> = lost.flat_map(super::super::Conversation::files).collect();
        self.lose(lost);
        for id in gone {
            unlist(&mut self.state, id);
            self.convs.retain(|c| c.id != *id);
            self.evidence.retain(|key, _| key.conv != *id);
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

/// Takes a conversation out of the index of logs.
pub(super) fn unlist(state: &mut StoredState, id: &ConvId) {
    let text = id.to_string();
    state.convs.retain(|c| c.id != text);
    state.muted.remove(&text);
}

/// Whether there is something to read of `game`.
fn has_something_said(convs: &[Conversation], game: &str) -> bool {
    convs
        .iter()
        .any(|c| game_of(&c.id) == Some(game) && c.lines.iter().any(says_something))
}

/// A message, not a notice or a line of the gateway's.
pub(super) fn says_something(line: &ChatLine) -> bool {
    matches!(line.kind, LineKind::Message { .. })
}
