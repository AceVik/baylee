//! What this machine says of itself, read off `/proc`, and the disk's
//! `statvfs`: raw values at one instant, from which `metrics.rs` makes rates.

/// The filesystem whose space is reported.
pub const DISK_PATH: &str = "/";

/// One engine process as read at one instant.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProcReading {
    /// The game the process runs.
    pub game_id: String,
    pub pid: u32,
    /// `utime + stime`, in clock ticks.
    pub ticks: u64,
    /// Resident memory, in bytes.
    pub rss: u64,
}

/// Raw values at one instant, from which a sample is derived.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Reading {
    /// CPU jiffies: `(busy, total)` over every core.
    pub cpu: Option<(u64, u64)>,
    /// The 1-, 5- and 15-minute load averages.
    pub load: Option<[f32; 3]>,
    /// Memory in bytes: `(total, available)`.
    pub mem: Option<(u64, u64)>,
    /// The disk at [`DISK_PATH`] in bytes: `(total, free)`.
    pub disk: Option<(u64, u64)>,
    /// Bytes `(received, sent)` over every interface but loopback.
    pub net: Option<(u64, u64)>,
    /// This process's open sockets.
    pub sockets: Option<u32>,
    /// The host's uptime in seconds.
    pub host_uptime: Option<u64>,
    /// This process: ticks of processor time and resident memory in bytes.
    pub own: Option<(u64, u64)>,
    /// The engine processes on this machine.
    pub procs: Vec<ProcReading>,
    /// Engine processes on other machines, as their agents measured them.
    pub remote: Vec<super::GameSample>,
    /// Every running game's counters (`traffic.rs`).
    pub traffic: Vec<(String, super::Totals)>,
    /// The database.
    pub db: DbReading,
}

/// The database as this process sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DbReading {
    /// How long the shortest question took, in milliseconds, waiting for a
    /// connection included; `None` while it does not answer.
    pub ms: Option<f64>,
    /// Connections in use.
    pub busy: Option<u32>,
    /// The database's size in bytes, asked for once a minute.
    pub size: Option<u64>,
}

/// Clock ticks per second, the unit of `/proc/<pid>/stat`'s times.
pub fn clock_ticks() -> u64 {
    #[cfg(unix)]
    {
        rustix::param::clock_ticks_per_second()
    }
    #[cfg(not(unix))]
    {
        100
    }
}

/// The page size, the unit of `/proc/<pid>/stat`'s resident set.
#[cfg(target_os = "linux")]
fn page_size() -> u64 {
    rustix::param::page_size() as u64
}

/// The disk at [`DISK_PATH`], in bytes `(total, free)`, as this process
/// could fill it.
#[cfg(unix)]
fn disk() -> Option<(u64, u64)> {
    let fs = rustix::fs::statvfs(DISK_PATH).ok()?;
    let frag = fs.f_frsize;
    Some((
        fs.f_blocks.saturating_mul(frag),
        fs.f_bavail.saturating_mul(frag),
    ))
}

#[cfg(not(unix))]
fn disk() -> Option<(u64, u64)> {
    None
}

/// Everything there is to read, right now.
#[cfg(target_os = "linux")]
pub fn read(games: &[(String, u32)]) -> Reading {
    let text = |path: &str| std::fs::read_to_string(path).ok();
    let page = page_size();
    Reading {
        cpu: text("/proc/stat").as_deref().and_then(cpu_of),
        load: text("/proc/loadavg").as_deref().and_then(load_of),
        mem: text("/proc/meminfo").as_deref().and_then(mem_of),
        disk: disk(),
        net: text("/proc/net/dev").as_deref().and_then(net_of),
        sockets: sockets_of_self(),
        host_uptime: text("/proc/uptime").as_deref().and_then(uptime_of),
        own: text("/proc/self/stat")
            .as_deref()
            .and_then(proc_of)
            .map(|(ticks, pages)| (ticks, pages.saturating_mul(page))),
        procs: games
            .iter()
            .filter_map(|(game_id, pid)| {
                let (ticks, rss_pages) = text(&format!("/proc/{pid}/stat"))
                    .as_deref()
                    .and_then(proc_of)?;
                Some(ProcReading {
                    game_id: game_id.clone(),
                    pid: *pid,
                    ticks,
                    rss: rss_pages.saturating_mul(page),
                })
            })
            .collect(),
        ..Reading::default()
    }
}

/// On anything but Linux: the disk, and nothing off `/proc`.
#[cfg(not(target_os = "linux"))]
pub fn read(_games: &[(String, u32)]) -> Reading {
    Reading {
        disk: disk(),
        ..Reading::default()
    }
}

/// How many of this process's descriptors are sockets.
#[cfg(target_os = "linux")]
fn sockets_of_self() -> Option<u32> {
    let entries = std::fs::read_dir("/proc/self/fd").ok()?;
    let sockets = entries
        .filter_map(Result::ok)
        .filter_map(|entry| std::fs::read_link(entry.path()).ok())
        .filter(|target| target.to_string_lossy().starts_with("socket:["))
        .count();
    u32::try_from(sockets).ok()
}

/// `/proc/stat`'s first line: `(busy, total)` jiffies over every core.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn cpu_of(stat: &str) -> Option<(u64, u64)> {
    let line = stat.lines().find(|l| l.starts_with("cpu "))?;
    let fields: Vec<u64> = line
        .split_whitespace()
        .skip(1)
        .map_while(|f| f.parse().ok())
        .collect();
    // user nice system idle iowait irq softirq steal …
    if fields.len() < 4 {
        return None;
    }
    let total: u64 = fields.iter().take(8).sum();
    let idle = fields[3] + fields.get(4).copied().unwrap_or(0);
    Some((total.saturating_sub(idle), total))
}

/// `/proc/loadavg`: the three averages.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn load_of(loadavg: &str) -> Option<[f32; 3]> {
    let mut parts = loadavg.split_whitespace();
    let mut next = || parts.next()?.parse::<f32>().ok();
    Some([next()?, next()?, next()?])
}

/// `/proc/meminfo`: `(MemTotal, MemAvailable)` in bytes.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn mem_of(meminfo: &str) -> Option<(u64, u64)> {
    let kib = |key: &str| -> Option<u64> {
        meminfo
            .lines()
            .find(|l| l.starts_with(key))?
            .split_whitespace()
            .nth(1)?
            .parse::<u64>()
            .ok()
    };
    Some((kib("MemTotal:")? * 1024, kib("MemAvailable:")? * 1024))
}

/// `/proc/net/dev`: bytes `(received, sent)` over every interface but `lo`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn net_of(dev: &str) -> Option<(u64, u64)> {
    let mut seen = false;
    let (mut rx, mut tx) = (0u64, 0u64);
    for line in dev.lines().skip(2) {
        let Some((name, rest)) = line.split_once(':') else {
            continue;
        };
        if name.trim() == "lo" {
            continue;
        }
        let fields: Vec<&str> = rest.split_whitespace().collect();
        let (Some(r), Some(t)) = (fields.first(), fields.get(8)) else {
            continue;
        };
        rx = rx.saturating_add(r.parse().ok()?);
        tx = tx.saturating_add(t.parse().ok()?);
        seen = true;
    }
    seen.then_some((rx, tx))
}

/// `/proc/uptime`: seconds since boot.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn uptime_of(uptime: &str) -> Option<u64> {
    let secs: f64 = uptime.split_whitespace().next()?.parse().ok()?;
    Some(secs as u64)
}

/// `/proc/<pid>/stat`: `(utime + stime, rss)` in ticks and pages. The
/// command name in parentheses may hold a space or a `)`, so the fields are
/// counted from the last `)`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn proc_of(stat: &str) -> Option<(u64, u64)> {
    let (_, rest) = stat.rsplit_once(')')?;
    let fields: Vec<&str> = rest.split_whitespace().collect();
    // `rest` starts at field 3 (state); utime is field 14, stime 15, rss 24.
    let at = |n: usize| -> Option<u64> { fields.get(n - 3)?.parse().ok() };
    Some((at(14)? + at(15)?, at(24)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    const STAT: &str = "cpu  1000 50 300 8000 200 0 10 0 0 0\ncpu0 500 25 150 4000 100 0 5 0 0 0\n";
    const MEMINFO: &str =
        "MemTotal:        8000000 kB\nMemFree:          100000 kB\nMemAvailable:    6000000 kB\n";
    const NET: &str = "Inter-|   Receive                                                |  Transmit\n face |bytes    packets errs drop fifo frame compressed multicast|bytes    packets errs drop fifo colls carrier compressed\n    lo: 999999   10    0    0    0     0          0         0   999999   10    0    0    0     0       0          0\n  eth0: 1000   10    0    0    0     0          0         0   2000   10    0    0    0     0       0          0\n wlan0:  500    5    0    0    0     0          0         0    700    5    0    0    0     0       0          0\n";
    const PID_STAT: &str = "4242 (baylee-engine (x)) S 1 4242 4242 0 -1 4194560 1234 0 0 0 150 50 0 0 20 0 9 0 12345 123456789 2048 18446744073709551615 1 1 0 0 0 0 0 0 0 0 0 0 17 3 0 0 0 0 0 0 0 0 0 0 0 0 0";

    #[test]
    fn the_proc_files_are_read_as_the_kernel_writes_them() {
        assert_eq!(cpu_of(STAT), Some((1360, 9560)));
        assert_eq!(
            load_of("0.52 0.40 0.31 1/234 5678\n"),
            Some([0.52, 0.40, 0.31])
        );
        assert_eq!(mem_of(MEMINFO), Some((8_192_000_000, 6_144_000_000)));
        assert_eq!(net_of(NET), Some((1500, 2700)));
        assert_eq!(uptime_of("12345.67 23456.78\n"), Some(12345));
        // The command name holds a space and a `)`: fields are counted from
        // the last one.
        assert_eq!(proc_of(PID_STAT), Some((200, 2048)));
    }

    #[test]
    fn a_file_that_is_not_what_it_should_be_reads_as_nothing() {
        assert_eq!(cpu_of("intr 1 2 3\n"), None);
        assert_eq!(cpu_of("cpu 1 2\n"), None);
        assert_eq!(load_of("x y z"), None);
        assert_eq!(mem_of("MemTotal: 10 kB\n"), None);
        assert_eq!(net_of("Inter\n face\n"), None);
        assert_eq!(proc_of("4242 (short) S 1"), None);
        assert_eq!(proc_of(""), None);
    }

    /// Reading this machine answers something on every platform and
    /// nothing from `/proc` where there is none.
    #[test]
    fn reading_this_machine_degrades_rather_than_fails() {
        let got = read(&[("g".into(), std::process::id())]);
        if cfg!(target_os = "linux") {
            assert!(got.cpu.is_some());
            assert!(got.mem.is_some());
            assert!(got.load.is_some());
            assert!(got.host_uptime.is_some());
            assert_eq!(got.procs.len(), 1, "this process read off /proc");
            assert!(got.own.is_some_and(|(_, rss)| rss > 0));
            assert!(got.procs[0].rss > 0);
        } else {
            assert_eq!(got.cpu, None);
            assert!(got.procs.is_empty());
        }
        if cfg!(unix) {
            let (total, free) = got.disk.expect("statvfs on /");
            assert!(total >= free);
        }
    }
}
