//! Numeric process counters for a gateway and the children of its agent.
//! No file name, command line or address is read out.
use std::fs;

/// Measurements that may be absent on a particular operating system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Process {
    /// Resident anonymous memory.
    pub anonymous_kib: Option<u32>,
    /// Resident file-backed memory.
    pub file_kib: Option<u32>,
    /// Resident shared memory.
    pub shared_kib: Option<u32>,
    /// File descriptors of any kind.
    pub open_files: Option<u32>,
    /// Bytes read from storage during the process's lifetime.
    pub read_bytes: Option<u64>,
    /// Bytes written during its lifetime.
    pub written_bytes: Option<u64>,
}

fn counter(text: &str, name: &str) -> Option<u64> {
    text.lines().find_map(|line| {
        line.strip_prefix(name)?
            .split_whitespace()
            .next()?
            .parse()
            .ok()
    })
}

/// Sample the parent itself or one of its own children. Where the operating
/// system supplies no counters the corresponding fields stay empty.
#[must_use]
pub fn process(pid: u32) -> Process {
    if !cfg!(target_os = "linux") {
        return Process::default();
    }
    let status = fs::read_to_string(format!("/proc/{pid}/status")).unwrap_or_default();
    let kib = |name| counter(&status, name).and_then(|n| u32::try_from(n).ok());
    let io = fs::read_to_string(format!("/proc/{pid}/io")).unwrap_or_default();
    let open_files = fs::read_dir(format!("/proc/{pid}/fd"))
        .ok()
        .and_then(|entries| {
            entries
                .take(65537)
                .try_fold(0_u32, |n, entry| entry.ok().map(|_| n + 1))
        })
        .filter(|&n| n <= 65536);
    Process {
        anonymous_kib: kib("RssAnon:"),
        file_kib: kib("RssFile:"),
        shared_kib: kib("RssShmem:"),
        open_files,
        read_bytes: counter(&io, "read_bytes:"),
        written_bytes: counter(&io, "write_bytes:"),
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn only_a_named_number_leaves_the_reading() {
        let text = "Name: private\nRssFile: 42 kB\nwrite_bytes: 815";
        assert_eq!(super::counter(text, "RssFile:"), Some(42));
        assert_eq!(super::counter(text, "Name:"), None);
        assert_eq!(super::counter(text, "read_bytes:"), None);
    }
}
