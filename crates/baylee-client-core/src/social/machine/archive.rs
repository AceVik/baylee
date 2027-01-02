//! Authenticated archive import, without copying another device's protocol state.
use super::{
    BTreeMap, BTreeSet, ChatDisk, Conv, DeviceSecrets, Effect, Entropy, LineKey, LineKind,
    LineState, Record, RestKind, STATE_FILE, STATE_VERSION, Social, StoredConv, Zeroizing,
    at_rest_open, at_rest_seal, history,
};
use crate::social::{
    disk::{HISTORY_DIR, MemoryDisk},
    media::FileId,
};
use serde::Deserialize;
use std::cmp::Reverse;

const MAX_ARCHIVE_BYTES: usize = 512 * 1024 * 1024;
const MAX_STATE_BYTES: usize = 8 * 1024 * 1024;
const MAX_RECORD_BYTES: usize = 256 * 1024;
/// How many conversations a chat folder may hold.
pub const MAX_CONVERSATIONS: usize = 16_384;
/// How many conversations' logs go up to the account. Its document takes
/// 1024 and every released client refuses one with more, so this stays under
/// it; the logs left out stay on the device ([`Social::archive_part`]).
pub const ARCHIVE_KEEPS: usize = 1000;

/// An archive was malformed, unauthenticated, ambiguous or exceeded import limits.
/// No social state or disk effects are committed on this error.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct ArchiveError;

impl std::fmt::Display for ArchiveError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("chat archive could not be authenticated or merged")
    }
}
impl std::error::Error for ArchiveError {}

// Unknown protocol-state fields are deliberately ignored, not deserialized into
// the live StoredState (registration, replay suppression, keys, ACKs, preferences).
#[derive(Deserialize)]
struct ArchiveState {
    v: u32,
    device_id: String,
    convs: Vec<StoredConv>,
    #[serde(default)]
    forgotten: super::tables::Forgotten,
    /// Own lines that waited there ([`Social::merge_unsent`]).
    #[serde(default)]
    unsent: Vec<super::Unsent>,
}

struct ImportedConversation {
    stored: StoredConv,
    id: Conv,
    visible: Vec<Record>,
    /// Those too old to be listed.
    older: Vec<Record>,
}

impl Social {
    /// Validate a complete local state before startup can replace it with defaults.
    /// Archive import separately ignores another device's protocol-state fields.
    ///
    /// # Errors
    /// Rejects authentication, JSON, version, device or conversation-index errors,
    /// including malformed protocol fields that the normal startup parser rejects.
    pub fn validate_stored_state(device: &DeviceSecrets, bytes: &[u8]) -> Result<(), ArchiveError> {
        let plain = open_state(device, bytes)?;
        parse_state(device, &plain)?;
        serde_json::from_slice::<super::StoredState>(&plain).map_err(|_| ArchiveError)?;
        Ok(())
    }

    /// Diagnose a rejected local cache independently of the current archive.
    /// Authentic files can still conflict with current messages. Such conflicts
    /// must never be treated as a damaged cache.
    ///
    /// # Errors
    /// Rejects an unreadable index, orphaned history or malformed encrypted frames.
    pub fn validate_archive_files(
        device: &DeviceSecrets,
        archive: &dyn ChatDisk,
    ) -> Result<(), ArchiveError> {
        if let Some((state, bytes)) = read_state(device, archive)? {
            let mut remaining = MAX_ARCHIVE_BYTES - bytes;
            for stored in state.convs {
                let id = stored.id.parse::<Conv>().map_err(|_| ArchiveError)?;
                read_log(device, archive, &id, &mut remaining)?;
            }
        }
        Ok(())
    }

    /// What of a device's complete chat folder goes up to the account: the index
    /// and the logs and nothing the device keeps beside them
    /// ([`ChatDisk::keep`]), or with more than [`ARCHIVE_KEEPS`] conversations the index and the
    /// logs of that many, the private ones first and then the ones with the
    /// newest line. A log left out is missing there, not deleted: an import
    /// only ever adds what the archive has.
    ///
    /// # Errors
    /// With more than that, an index that cannot be read.
    pub fn archive_part(
        device: &DeviceSecrets,
        mut folder: MemoryDisk,
    ) -> Result<MemoryDisk, ArchiveError> {
        let log = |name: &str| {
            name.strip_prefix(HISTORY_DIR)
                .is_some_and(|rest| rest.starts_with('/'))
        };
        folder
            .files
            .retain(|name, _| name == STATE_FILE || log(name));
        if folder.list(HISTORY_DIR).len() <= ARCHIVE_KEEPS {
            return Ok(folder);
        }
        let index = folder.read(STATE_FILE).ok_or(ArchiveError)?;
        let (state, _) = parse_state(device, &open_state(device, &index)?)?;
        let mut logs = Vec::new();
        for stored in &state.convs {
            let id = stored.id.parse::<Conv>().map_err(|_| ArchiveError)?;
            let path = history::file_path(device.vault_key(), &id);
            if let Some(bytes) = folder.files.get(&path) {
                logs.push((
                    after_the_private(&id),
                    Reverse(newest(device, &id, bytes)),
                    path,
                ));
            }
        }
        logs.sort_unstable();
        let going: BTreeSet<String> = logs
            .into_iter()
            .take(ARCHIVE_KEEPS)
            .map(|(_, _, path)| path)
            .collect();
        folder
            .files
            .retain(|name, _| name == STATE_FILE || going.contains(name));
        Ok(folder)
    }

    /// Whether the account's archive has no room for every conversation, so
    /// that the oldest tables' chats are on this device alone.
    #[must_use]
    pub fn older_tables_stay_here(&self) -> bool {
        self.key_home == super::KeyHome::Central
            && self
                .convs
                .iter()
                .filter(|c| c.lines.iter().any(super::tables::says_something))
                .count()
                > ARCHIVE_KEEPS
    }

    /// Authenticate and merge one device's complete archive into the current device.
    /// `current` must contain the complete local logs, including lines outside the UI
    /// window. Apply the returned disk effects before importing the next archive.
    /// Only local state/history effects are returned; no registration, send or ACK.
    /// A table's chat the player deleted on either side is deleted on both.
    ///
    /// # Errors
    /// Rejects damaged/truncated records, unknown files, mismatched keys/device IDs,
    /// conflicting duplicate message IDs or bounded-size violations before mutation.
    pub fn restore_archive(
        &mut self,
        archived_device: &DeviceSecrets,
        archive: &dyn ChatDisk,
        current: &dyn ChatDisk,
        now_ms: u64,
        rng: &mut dyn Entropy,
    ) -> Result<Vec<Effect>, ArchiveError> {
        if self.removed {
            return Err(ArchiveError);
        }
        let state = read_state(archived_device, archive)?;
        let Some((state, state_bytes)) = state else {
            return Ok(Vec::new());
        };
        let archived_unsent = state.unsent;
        let mut forgotten = self.state.forgotten.clone();
        forgotten.learn(&state.forgotten, now_ms);
        let learned = |id: &Conv| forgotten.until(id) != self.state.forgotten.until(id);
        let ours = self.only_here(&state.convs, learned);
        let mut deleted = Vec::new();
        let mut remaining = MAX_ARCHIVE_BYTES - state_bytes;
        let mut output_remaining = MAX_ARCHIVE_BYTES;
        let mut imported = Vec::new();
        let mut effects = Vec::new();
        let mut lost = Vec::new();
        for stored in state.convs.into_iter().chain(ours) {
            let id = stored.id.parse::<Conv>().map_err(|_| ArchiveError)?;
            if matches!(id, Conv::Dm { .. }) && id.partner(&self.me.tag).is_none() {
                return Err(ArchiveError);
            }
            let records = match read_log(archived_device, archive, &id, &mut remaining)? {
                Some(records) => records,
                None if learned(&id) => Vec::new(),
                None => continue,
            };
            if self.prefs.history_days == 0 {
                continue;
            }
            let (records, changed, over) =
                self.merge_archive_records(current, &id, &records, &forgotten, now_ms)?;
            lost.extend(over);
            let mut bytes = Vec::new();
            for record in records.iter().filter(|_| changed) {
                bytes.extend(
                    history::seal_record(self.device.vault_key(), &id, record, rng)
                        .ok_or(ArchiveError)?,
                );
                if bytes.len() > output_remaining {
                    return Err(ArchiveError);
                }
            }
            output_remaining -= bytes.len();
            if changed {
                effects.push(Effect::RewriteHistory {
                    file: history::file_path(self.device.vault_key(), &id),
                    bytes,
                });
            }
            if records.is_empty() && forgotten.until(&id).is_some() && !self.is_current(&id) {
                deleted.push(id);
                continue;
            }
            let mut older = records;
            let listed = older.len().saturating_sub(super::super::convs::LINES_KEPT);
            let visible = older.split_off(listed);
            imported.push(ImportedConversation {
                stored,
                id,
                visible,
                older,
            });
        }
        self.lose(lost);
        if imported.is_empty()
            && deleted.is_empty()
            && archived_unsent.is_empty()
            && forgotten == self.state.forgotten
        {
            return Ok(effects);
        }
        // Seal the resulting conversation index before any in-memory mutation.
        // Other state fields remain exactly the current device's values.
        let mut state = self.state.clone();
        state.unsent = self.unsent();
        state.forgotten = forgotten;
        for id in &deleted {
            super::tables::unlist(&mut state, id);
        }
        for item in &imported {
            if !state.convs.iter().any(|conv| conv.id == item.stored.id) {
                state.convs.push(StoredConv {
                    id: item.stored.id.clone(),
                    title: super::super::text::clean_name(&item.stored.title),
                    shut: item.stored.shut,
                });
            }
        }
        if state != self.state || self.dirty {
            effects.push(self.sealed_state(&state, rng)?);
        }
        self.state = state;
        self.drop_conversations(&deleted);
        self.drop_forgotten_lines();
        self.install_archive(imported, now_ms);
        self.dirty = self.merge_unsent(archived_unsent, now_ms);
        // At once: the caller writes this over the copy they came from.
        self.flush_state(&mut effects, rng);
        self.bump();
        Ok(effects)
    }

    fn sealed_state(
        &self,
        state: &super::StoredState,
        rng: &mut dyn Entropy,
    ) -> Result<Effect, ArchiveError> {
        let json = Zeroizing::new(serde_json::to_vec(state).map_err(|_| ArchiveError)?);
        let key = self.device.vault_key();
        at_rest_seal(key, RestKind::State, STATE_FILE, &json, rng)
            .map(Effect::SaveState)
            .map_err(|_| ArchiveError)
    }

    /// The chats deleted elsewhere of which only this device still has a log.
    fn only_here(&self, theirs: &[StoredConv], learned: impl Fn(&Conv) -> bool) -> Vec<StoredConv> {
        let ours = self.state.convs.iter().filter(|ours| {
            ours.id.parse().is_ok_and(|id| learned(&id))
                && !theirs.iter().any(|theirs| theirs.id == ours.id)
        });
        ours.cloned().collect()
    }

    fn merge_archive_records(
        &self,
        current: &dyn ChatDisk,
        id: &Conv,
        records: &[Record],
        forgotten: &super::tables::Forgotten,
        now_ms: u64,
    ) -> Result<(Vec<Record>, bool, Vec<FileId>), ArchiveError> {
        let local = read_own_log(&self.device, current, id)?;
        let mut memory = Vec::new();
        if let Some(conv) = self.conversation(id) {
            for line in &conv.lines {
                if let LineKind::Message { from, mine, body } = &line.kind
                    && line.state == LineState::Final
                {
                    memory.push(Record {
                        id: line.key.id.clone(),
                        at: line.at,
                        from: from.clone(),
                        mine: *mine,
                        body: body.clone(),
                        evidence: self.evidence.get(&line.key).cloned().flatten(),
                        unchecked: line.unchecked,
                    });
                }
            }
        }
        let mut merged = BTreeMap::new();
        for record in local.iter().chain(records).chain(&memory) {
            merge_record(&mut merged, record, &self.me.tag);
        }
        let keep_after = now_ms.saturating_sub(u64::from(self.prefs.history_days) * 86_400_000);
        let (mut records, over): (Vec<_>, Vec<_>) = merged
            .into_values()
            .partition(|record| record.at >= keep_after && forgotten.keeps(id, record.at));
        let over = over.into_iter().filter_map(Record::file).collect();
        records.sort_by(|a, b| (a.at, &a.id).cmp(&(b.at, &b.id)));
        let changed = !records.iter().copied().eq(local.iter());
        Ok((records.into_iter().cloned().collect(), changed, over))
    }

    fn install_archive(&mut self, imported: Vec<ImportedConversation>, now_ms: u64) {
        for item in imported {
            let existed = self.conversation(&item.id).is_some();
            for record in &item.visible {
                if record.evidence.is_some() {
                    self.evidence
                        .entry(LineKey {
                            conv: item.id.clone(),
                            id: record.id.clone(),
                        })
                        .or_insert_with(|| record.evidence.clone());
                }
            }
            let lines: Vec<_> = item
                .visible
                .iter()
                .map(|record| {
                    let mut line = record.line(&item.id, &self.me.tag);
                    line.hidden = self.state.ignored.contains(&record.from.tag);
                    line
                })
                .collect();
            let conv = self.conv_entry(&item.id, now_ms);
            for line in lines {
                conv.insert(line);
            }
            for record in &item.older {
                if let Some(file) = record.body.media() {
                    conv.note_older_file(record.at, file);
                }
            }
            if !existed {
                conv.open = matches!(item.id, Conv::Dm { .. } | Conv::Group { .. })
                    && !item.stored.shut
                    && !conv.lines.is_empty();
                conv.title = super::super::text::clean_name(&item.stored.title);
            }
        }
    }
}

/// The order in which conversations go up: whom one writes to by name before
/// a team, a team before a table.
const fn after_the_private(id: &Conv) -> u8 {
    match id {
        Conv::Global | Conv::Dm { .. } | Conv::Group { .. } => 0,
        Conv::Team { .. } => 1,
        Conv::Table { .. } => 2,
    }
}

/// When a log's last readable line was written; logs are written in order.
fn newest(device: &DeviceSecrets, id: &Conv, log: &[u8]) -> u64 {
    let name = history::file_name(device.vault_key(), id);
    super::super::disk::frames(log)
        .into_iter()
        .rev()
        .find_map(|frame| {
            let plain = at_rest_open(device.vault_key(), RestKind::History, &name, frame).ok()?;
            serde_json::from_slice::<Record>(&plain).ok()
        })
        .map_or(0, |record| record.at)
}

/// Adds `record` to `merged`. Two copies of one message may differ: a send
/// whose answer was lost was dated twice, once by each clock. The earlier
/// stays, and the one that stands when they are of different people; a record
/// that belongs to nobody is left out. None of it stops the others from being
/// read.
fn merge_record<'a>(merged: &mut BTreeMap<&'a str, &'a Record>, record: &'a Record, me: &str) {
    if record.id.is_empty()
        || record.id.len() > 64
        || record.mine != (record.from.tag == me)
        || !baylee_protocol::social::valid_tag(&record.from.tag)
    {
        return;
    }
    merged
        .entry(record.id.as_str())
        .and_modify(|kept| {
            if kept.from.tag == record.from.tag && record.at < kept.at {
                *kept = record;
            }
        })
        .or_insert(record);
}

fn read_state(
    device: &DeviceSecrets,
    archive: &dyn ChatDisk,
) -> Result<Option<(ArchiveState, usize)>, ArchiveError> {
    let roots = archive.list("");
    let logs = archive.list(HISTORY_DIR);
    if roots.iter().any(|name| name != STATE_FILE) || logs.len() > MAX_CONVERSATIONS {
        return Err(ArchiveError);
    }
    let Some(bytes) = archive.read(STATE_FILE) else {
        return if logs.is_empty() && roots.is_empty() {
            Ok(None)
        } else {
            Err(ArchiveError)
        };
    };
    let plain = open_state(device, &bytes)?;
    let (state, expected) = parse_state(device, &plain)?;
    if logs.iter().any(|name| !expected.contains(name)) {
        return Err(ArchiveError);
    }
    Ok(Some((state, bytes.len())))
}

fn open_state(device: &DeviceSecrets, bytes: &[u8]) -> Result<Zeroizing<Vec<u8>>, ArchiveError> {
    if bytes.len() > MAX_STATE_BYTES {
        return Err(ArchiveError);
    }
    at_rest_open(device.vault_key(), RestKind::State, STATE_FILE, bytes).map_err(|_| ArchiveError)
}

fn parse_state(
    device: &DeviceSecrets,
    plain: &[u8],
) -> Result<(ArchiveState, BTreeSet<String>), ArchiveError> {
    let state: ArchiveState = serde_json::from_slice(plain).map_err(|_| ArchiveError)?;
    if state.v != STATE_VERSION
        || state.device_id != device.device_id()
        || state.convs.len() > MAX_CONVERSATIONS
    {
        return Err(ArchiveError);
    }
    let mut expected = BTreeSet::new();
    for conv in &state.convs {
        let id = conv.id.parse::<Conv>().map_err(|_| ArchiveError)?;
        if conv.id != id.to_string()
            || !expected.insert(history::file_name(device.vault_key(), &id))
        {
            return Err(ArchiveError);
        }
    }
    Ok((state, expected))
}

/// This computer's own log of a conversation, as far as it can be read: what
/// a crash cut off does not keep the account's archive from being restored.
fn read_own_log(
    device: &DeviceSecrets,
    disk: &dyn ChatDisk,
    id: &Conv,
) -> Result<Vec<Record>, ArchiveError> {
    let name = history::file_name(device.vault_key(), id);
    let bytes = disk
        .read(&history::file_path(device.vault_key(), id))
        .unwrap_or_default();
    if bytes.len() > MAX_ARCHIVE_BYTES {
        return Err(ArchiveError);
    }
    Ok(super::super::disk::frames(&bytes)
        .into_iter()
        .filter_map(|frame| {
            let plain = at_rest_open(device.vault_key(), RestKind::History, &name, frame).ok()?;
            serde_json::from_slice(&plain).ok()
        })
        .collect())
}

fn read_log(
    device: &DeviceSecrets,
    disk: &dyn ChatDisk,
    id: &Conv,
    remaining: &mut usize,
) -> Result<Option<Vec<Record>>, ArchiveError> {
    let name = history::file_name(device.vault_key(), id);
    let Some(bytes) = disk.read(&history::file_path(device.vault_key(), id)) else {
        return Ok(None);
    };
    *remaining = remaining.checked_sub(bytes.len()).ok_or(ArchiveError)?;
    let mut rest = bytes.as_slice();
    let mut records = Vec::new();
    while !rest.is_empty() {
        let prefix: [u8; 4] = rest
            .get(..4)
            .ok_or(ArchiveError)?
            .try_into()
            .map_err(|_| ArchiveError)?;
        let length = usize::try_from(u32::from_be_bytes(prefix)).map_err(|_| ArchiveError)?;
        if length > MAX_RECORD_BYTES {
            return Err(ArchiveError);
        }
        let end = length.checked_add(4).ok_or(ArchiveError)?;
        let frame = rest.get(4..end).ok_or(ArchiveError)?;
        let plain = at_rest_open(device.vault_key(), RestKind::History, &name, frame)
            .map_err(|_| ArchiveError)?;
        records.push(serde_json::from_slice(&plain).map_err(|_| ArchiveError)?);
        rest = &rest[end..];
    }
    Ok(Some(records))
}
