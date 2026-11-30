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
        let writer = match prefix {
            None => LiveRecord::new(name),
            Some(written) => LiveRecord::continuing(name, written),
        };
        let mut record = Self::with_writer(writer, prefix);
        Some(Box::new(move |chunk| record.accept(chunk)))
    }

    fn with_writer(writer: LiveRecord, prefix: Option<usize>) -> Self {
        Self {
            writer,
            skip: prefix.unwrap_or_default(),
            opening: prefix.is_none().then(Vec::new),
            received: 0,
            failed: false,
        }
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_resumed_worker_appends_only_new_input_to_the_original_record() {
        let folder = std::env::temp_dir().join(format!("baylee-record-{}", uuid::Uuid::now_v7()));
        let name = baylee_client_core::bugreport::record_file_name(1_759_000_000_001, 8);
        let mut first =
            Record::with_writer(LiveRecord::in_folder(Some(folder.clone()), &name), None);
        first.accept(b"header\n").unwrap();
        assert!(!folder.join(&name).exists());
        first.accept(b"first\n").unwrap();
        drop(first);
        let kept = crate::records::read_kept_in(&folder, &name).unwrap();
        assert_eq!(kept, b"header\nfirst\n");
        let writer = LiveRecord::continuing_in(Some(folder.clone()), &name, kept.len());
        let mut resumed = Record::with_writer(writer, Some(kept.len()));
        resumed.accept(b"header\nfir").unwrap();
        resumed.accept(b"st\nsecond\n").unwrap();
        drop(resumed);
        assert_eq!(
            crate::records::read_kept_in(&folder, &name).unwrap(),
            b"header\nfirst\nsecond\n"
        );
        std::fs::remove_dir_all(folder).unwrap();
    }
}
