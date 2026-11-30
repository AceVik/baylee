//! The renderer owns its files. The supervisor appends each worker chunk off the UI thread.
use super::wire::Initial;
use crate::records::LiveRecord;

/// Persists new bytes only. The worker echoes a validated resume prefix to the UI,
/// while that prefix is already present in the kept file.
pub(super) struct Record {
    writer: LiveRecord,
    skip: usize,
    opening: Option<Vec<u8>>,
    received: usize,
    failed: bool,
}

impl Record {
    pub(super) fn for_game(initial: &Initial) -> Option<Self> {
        if !crate::settings::store_is_open() {
            return None;
        }
        let (writer, skip, opening) = match initial {
            Initial::New { name, .. } => (LiveRecord::new(name), 0, Some(Vec::new())),
            Initial::Resume { name, record, .. } => (
                LiveRecord::continuing(name, record.len()),
                record.len(),
                None,
            ),
            Initial::Replay { .. } => return None,
        };
        Some(Self {
            writer,
            skip,
            opening,
            received: 0,
            failed: false,
        })
    }

    pub(super) fn accept(&mut self, chunk: &[u8]) -> Result<(), String> {
        self.received = self
            .received
            .checked_add(chunk.len())
            .filter(|n| *n <= baylee_core::wire::MAX_LOCAL_RECORD_BYTES)
            .ok_or("the local record is too large")?;
        let skipped = self.skip.min(chunk.len());
        self.skip -= skipped;
        let bytes = &chunk[skipped..];
        if self.failed || bytes.is_empty() {
            return Ok(());
        }
        if let Some(header) = &mut self.opening {
            header.extend_from_slice(bytes);
            if !header
                .iter()
                .position(|b| *b == b'\n')
                .is_some_and(|end| end + 1 < header.len())
            {
                return Ok(());
            }
            self.failed = !self.writer.append(header);
            self.opening = None;
        } else {
            self.failed = !self.writer.append(bytes);
        }
        Ok(())
    }
}

impl Drop for Record {
    fn drop(&mut self) {
        if !self.failed {
            self.writer.compact_kept();
        }
    }
}
