//! The renderer owns its files. The supervisor appends each worker chunk off the UI thread.
use crate::records::LiveRecord;
use baylee_local_host::RecordSink;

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
    pub(super) fn open(name: &str, prefix: Option<usize>) -> Option<RecordSink> {
        if !crate::settings::store_is_open() {
            return None;
        }
        let (writer, skip, opening) = match prefix {
            None => (LiveRecord::new(name), 0, Some(Vec::new())),
            Some(written) => (LiveRecord::continuing(name, written), written, None),
        };
        let mut record = Self {
            writer,
            skip,
            opening,
            received: 0,
            failed: false,
        };
        Some(Box::new(move |chunk| record.accept(chunk)))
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
            if header
                .iter()
                .position(|b| *b == b'\n')
                .is_none_or(|end| end + 1 >= header.len())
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
