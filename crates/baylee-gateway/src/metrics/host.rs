//! What this machine says of itself, read off `/proc`, and the disk's
//! `statvfs`: raw values at one instant, from which `metrics.rs` makes rates.

/// The filesystem whose space is reported.
pub const DISK_PATH: &str = "/";

/// One engine process as read at one instant.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ProcReading {
    pub resources: baylee_worker::resources::Process,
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
    pub resources: baylee_worker::resources::Process,
    /// CPU jiffies: `(busy, total)` over every core.
    pub cpu: Option<(u64, u64)>,
    /// Each core's, `(busy, total)`.
    pub cores: Vec<(u64, u64)>,
    /// The 1-, 5- and 15-minute load averages.
    pub load: Option<[f32; 3]>,
    /// Memory in bytes: `(total, available)`.
    pub mem: Option<(u64, u64)>,
    /// What else memory holds.
    pub held: Option<Held>,
    /// What this gateway's container may use, where it runs in one.
    pub container: Option<Container>,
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
    /// How many accounts are here.
    pub people: Option<u32>,
}

/// What memory holds beside what programs use, in bytes.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, serde::Serialize)]
pub struct Held {
    /// Files kept in memory, which the kernel lets go of when it needs room.
    pub cached: u64,
    /// The swap space there is.
    pub swap_total: u64,
    /// Of it in use.
    pub swap_used: u64,
}

/// What a container may use and does.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize)]
pub struct Container {
    /// The most memory it may use, in bytes; `None` for no limit.
    pub mem_most: Option<u64>,
    /// What it uses, without files the kernel can let go of.
    pub mem_used: u64,
    /// How many cores' worth of time it may use; `None` for no limit.
    pub cores: Option<f64>,
}

/// The database as this process sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DbReading {
    /// How long the shortest question took, in milliseconds, waiting for a
    /// connection included; `None` while it does not answer.
    pub ms: Option<f64>,
    /// How long a free connection was waited for, in milliseconds.
    pub wait_ms: Option<f64>,
    /// Connections in use.
    pub busy: Option<u32>,
    /// Connections open.
    pub open: Option<u32>,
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
    let stat = text("/proc/stat");
    let meminfo = text("/proc/meminfo");
    Reading {
        cpu: stat.as_deref().and_then(cpu_of),
        cores: stat.as_deref().map_or_default(cores_of),
        load: text("/proc/loadavg").as_deref().and_then(load_of),
        mem: meminfo.as_deref().and_then(mem_of),
        held: meminfo.as_deref().and_then(held_of),
        container: container(),
        disk: disk(),
        net: text("/proc/net/dev").as_deref().and_then(net_of),
        sockets: sockets_of_self(),
        resources: baylee_worker::resources::process(std::process::id()),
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
                    resources: baylee_worker::resources::process(*pid),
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

/// What this process's container may use. The memory of the machine's own root
/// group has no limit file, and a service's is not at the root: so the file is
/// there exactly where a container sees its own group as the root.
#[cfg(target_os = "linux")]
fn container() -> Option<Container> {
    let text = |name: &str| std::fs::read_to_string(format!("/sys/fs/cgroup/{name}")).ok();
    container_of(
        &text("memory.max")?,
        &text("memory.current")?,
        text("memory.stat").as_deref(),
        text("cpu.max").as_deref(),
    )
}

/// The files of a container's group, version 2.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn container_of(most: &str, now: &str, stat: Option<&str>, cpu: Option<&str>) -> Option<Container> {
    let files = stat
        .and_then(|stat| {
            stat.lines()
                .find_map(|line| line.strip_prefix("inactive_file "))
        })
        .and_then(|bytes| bytes.trim().parse::<u64>().ok())
        .unwrap_or(0);
    // `max 100000`, or how many microseconds of every so many.
    let cores = cpu.and_then(|cpu| {
        let (share, of) = cpu.trim().split_once(' ')?;
        let (share, of) = (share.parse::<u32>().ok()?, of.parse::<u32>().ok()?);
        (of > 0).then(|| f64::from(share) / f64::from(of))
    });
    Some(Container {
        mem_most: most.trim().parse().ok(),
        mem_used: now.trim().parse::<u64>().ok()?.saturating_sub(files),
        cores,
    })
}

/// `/proc/stat`'s first line: `(busy, total)` jiffies over every core.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn cpu_of(stat: &str) -> Option<(u64, u64)> {
    busy_of(stat.lines().find(|l| l.starts_with("cpu "))?)
}

/// `/proc/stat`'s line for each core, in their order.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn cores_of(stat: &str) -> Vec<(u64, u64)> {
    stat.lines()
        .take_while(|line| line.starts_with("cpu"))
        .filter(|line| !line.starts_with("cpu "))
        .filter_map(busy_of)
        .collect()
}

/// One of those lines: `(busy, total)`.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn busy_of(line: &str) -> Option<(u64, u64)> {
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
    Some((
        bytes_of(meminfo, "MemTotal:")?,
        bytes_of(meminfo, "MemAvailable:")?,
    ))
}

/// `/proc/meminfo`: files held in memory, and the swap space.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
pub fn held_of(meminfo: &str) -> Option<Held> {
    let bytes = |key| bytes_of(meminfo, key);
    let swap_total = bytes("SwapTotal:").unwrap_or(0);
    Some(Held {
        // Memory programs share counts as cached and cannot be let go of.
        cached: (bytes("Cached:")?
            + bytes("Buffers:").unwrap_or(0)
            + bytes("SReclaimable:").unwrap_or(0))
        .saturating_sub(bytes("Shmem:").unwrap_or(0)),
        swap_total,
        swap_used: swap_total.saturating_sub(bytes("SwapFree:").unwrap_or(swap_total)),
    })
}

/// The line `key` of `/proc/meminfo`, in bytes.
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
fn bytes_of(meminfo: &str, key: &str) -> Option<u64> {
    let kib: u64 = meminfo
        .lines()
        .find(|line| line.starts_with(key))?
        .split_whitespace()
        .nth(1)?
        .parse()
        .ok()?;
    kib.checked_mul(1024)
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
        assert_eq!(cores_of(STAT), [(680, 4780)]);
        assert_eq!(
            load_of("0.52 0.40 0.31 1/234 5678\n"),
            Some([0.52, 0.40, 0.31])
        );
        assert_eq!(mem_of(MEMINFO), Some((8_192_000_000, 6_144_000_000)));
        let held = held_of(
            "MemTotal: 9 kB\nBuffers: 10 kB\nCached: 100 kB\nSwapCached: 7 kB\n\
             SReclaimable: 20 kB\nShmem: 30 kB\nSwapTotal: 50 kB\nSwapFree: 40 kB\n",
        );
        assert_eq!(
            held.map(|h| [h.cached, h.swap_total, h.swap_used].map(|bytes| bytes / 1024)),
            Some([100, 50, 10])
        );
        assert_eq!(net_of(NET), Some((1500, 2700)));
        assert_eq!(uptime_of("12345.67 23456.78\n"), Some(12345));
        // The command name holds a space and a `)`: fields are counted from
        // the last one.
        assert_eq!(proc_of(PID_STAT), Some((200, 2048)));
    }

    #[test]
    fn a_container_s_limits_are_read_and_no_limit_is_none() {
        let some = container_of(
            "2147483648\n",
            "900000\n",
            Some("anon 5\ninactive_file 100000\nactive_file 7\n"),
            Some("150000 100000\n"),
        );
        assert_eq!(
            some,
            Some(Container {
                mem_most: Some(2_147_483_648),
                mem_used: 800_000,
                cores: Some(1.5),
            })
        );
        let free = container_of("max\n", "900000\n", None, Some("max 100000\n"));
        assert_eq!(
            free,
            Some(Container {
                mem_most: None,
                mem_used: 900_000,
                cores: None,
            })
        );
        assert_eq!(container_of("max", "", None, None), None);
    }

    #[test]
    fn a_file_that_is_not_what_it_should_be_reads_as_nothing() {
        assert_eq!(cores_of("intr 1 2 3\n"), []);
        assert_eq!(held_of("MemTotal: 10 kB\n"), None);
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
            assert!(got.held.is_some());
            assert!(!got.cores.is_empty());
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
