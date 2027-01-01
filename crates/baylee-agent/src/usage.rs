//! What this agent's machine and its engines use, for the gateway's admin
//! console (`docs/protocol/administration.md` §"The admin console").
//!
//! The gateway reads the engines of its own machine itself. For an agent on
//! another machine nobody but the agent can: it owns the processes and knows
//! their ids. So it reads its own children, and nothing else on the machine
//! but the totals, every [`EVERY`], and sends one [`v1::EngineUsage`]. Sizes
//! and shares only; a gateway from before the message passes over it.

use baylee_protocol::v1::{self, Envelope};
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// How often a sample is taken: the gateway's own round
/// (`baylee-gateway`'s `metrics.rs`).
pub const EVERY: std::time::Duration = std::time::Duration::from_secs(5);

/// Whether this agent has something to say: not where the gateway reads the
/// same processes itself, which it does on Linux for an agent on its unix
/// socket.
#[must_use]
pub fn wanted(gateway: &str) -> bool {
    !(cfg!(target_os = "linux") && baylee_protocol::unix_socket(gateway).is_some())
}

/// How many engines one message names. A frame from an agent is at most
/// 64 KiB and a bigger one ends its link, which would end its games; this many
/// fit even with a 64-byte id if the two disk counters are left out.
const MOST: usize = 512;

/// Reads processes and remembers the last reading, from which a share of a
/// core is a difference.
pub struct Sampler {
    system: System,
    /// The processes read last time: a share exists only from the second
    /// reading on.
    known: Vec<Pid>,
    /// Whether the machine was read before.
    warm: bool,
}

impl Sampler {
    /// `None` on a machine whose numbers cannot be read.
    #[must_use]
    pub fn new() -> Option<Self> {
        Some(Self {
            system: System::new().ok()?,
            known: Vec::new(),
            warm: false,
        })
    }

    /// One sample of `engines` (game and process id) and of the machine. A
    /// process that is gone is left out.
    pub fn sample(&mut self, engines: &[(String, u32)]) -> v1::EngineUsage {
        let engines = &engines[..engines.len().min(MOST)];
        let pids: Vec<Pid> = engines.iter().map(|(_, pid)| Pid::from_u32(*pid)).collect();
        self.system.refresh_cpu_usage();
        self.system.refresh_memory();
        // `true`: forget those that ended. Threads are not listed, which is
        // most of what a reading would cost.
        self.system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&pids),
            true,
            ProcessRefreshKind::nothing()
                .with_cpu()
                .with_memory()
                .without_tasks(),
        );
        let engines = engines
            .iter()
            .zip(&pids)
            .filter_map(|((game_id, pid), at)| {
                let process = self.system.process(*at)?;
                let resources = baylee_worker::resources::process(*pid);
                Some(v1::engine_usage::Engine {
                    anonymous_kib: resources.anonymous_kib,
                    file_kib: resources.file_kib,
                    shared_kib: resources.shared_kib,
                    open_files: resources.open_files,
                    read_bytes: resources.read_bytes,
                    written_bytes: resources.written_bytes,
                    game_id: game_id.clone(),
                    pid: *pid,
                    // Percent of one core; ten thousandths to a percent.
                    cpu_millicores: self
                        .known
                        .contains(at)
                        .then(|| thousandths(process.cpu_usage())),
                    rss: process.memory(),
                })
            })
            .collect();
        let usage = v1::EngineUsage {
            engines,
            cores: u32::try_from(self.system.cpus().len()).unwrap_or(u32::MAX),
            cpu_permille: self
                .warm
                .then(|| thousandths(self.system.global_cpu_usage()).min(1000)),
            mem_total: self.system.total_memory(),
            mem_used: self.system.used_memory(),
        };
        self.known = pids;
        self.warm = true;
        usage
    }
}

/// A percentage in thousandths, never negative and never not a number.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn thousandths(percent: f32) -> u32 {
    // `max` answers 0 for a NaN; the cast saturates.
    (percent.max(0.0) * 10.0).round() as u32
}

/// `usage` on the wire.
#[must_use]
pub fn report(mut usage: v1::EngineUsage) -> Envelope {
    // Keep every engine on a busy agent. Drop just the two optional
    // lifetime counters if they would make the frame too large.
    if prost::Message::encoded_len(&usage) > 60 * 1024 - 16 {
        for engine in &mut usage.engines {
            engine.read_bytes = None;
            engine.written_bytes = None;
        }
    }
    Envelope {
        msg: Some(v1::envelope::Msg::EngineUsage(usage)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_share_is_known_from_the_second_reading_and_a_gone_process_is_left_out() {
        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let mut sampler = Sampler::new().unwrap();
        let games = [
            ("one".to_owned(), std::process::id()),
            ("two".to_owned(), child.id()),
        ];
        let first = sampler.sample(&games);
        assert_eq!(first.engines.len(), 2);
        assert!(first.engines.iter().all(|e| e.cpu_millicores.is_none()));
        assert!(first.engines[0].rss > 0);
        assert!(first.cores > 0 && first.mem_total > first.mem_used);
        assert_eq!(first.cpu_permille, None);
        child.kill().unwrap();
        child.wait().unwrap();
        std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
        let second = sampler.sample(&games);
        assert_eq!(
            second
                .engines
                .iter()
                .map(|e| e.game_id.as_str())
                .collect::<Vec<_>>(),
            ["one"]
        );
        assert!(second.engines[0].cpu_millicores.is_some());
        assert!(second.cpu_permille.is_some_and(|share| share <= 1000));
    }

    /// The gateway ends a link that sends more than 64 KiB in one frame.
    #[test]
    fn a_message_fits_the_link_however_many_engines_there_are() {
        let engines: Vec<_> = (0..MOST)
            .map(|n| v1::engine_usage::Engine {
                game_id: format!("{n:064}"),
                anonymous_kib: Some(u32::MAX),
                file_kib: Some(u32::MAX),
                shared_kib: Some(u32::MAX),
                open_files: Some(u32::MAX),
                read_bytes: Some(u64::MAX),
                written_bytes: Some(u64::MAX),
                pid: u32::MAX,
                cpu_millicores: Some(u32::MAX),
                rss: u64::MAX,
            })
            .collect();
        let frame = prost::Message::encode_to_vec(&report(v1::EngineUsage {
            engines,
            ..v1::EngineUsage::default()
        }));
        assert!(frame.len() < 60 * 1024, "{} bytes", frame.len());
        let many: Vec<_> = (0..MOST + 5)
            .map(|n| (n.to_string(), std::process::id()))
            .collect();
        assert_eq!(Sampler::new().unwrap().sample(&many).engines.len(), MOST);
    }

    #[test]
    fn a_share_that_is_no_number_reads_as_nothing() {
        assert_eq!(thousandths(f32::NAN), 0);
        assert_eq!(thousandths(-3.0), 0);
        assert_eq!(thousandths(50.0), 500);
        assert_eq!(thousandths(f32::INFINITY), u32::MAX);
    }

    #[test]
    fn an_agent_beside_its_gateway_leaves_the_reading_to_it_on_linux() {
        assert!(wanted("https://gateway.example"));
        assert_eq!(wanted("unix:/run/g.sock"), !cfg!(target_os = "linux"));
    }

    /// Two hundred engines cost the agent less than one percent of a core
    /// (`docs/protocol/administration.md` §"The admin console"): a round
    /// of [`EVERY`] has fifty milliseconds of processor time for it.
    #[cfg(target_os = "linux")]
    #[test]
    fn two_hundred_engines_are_read_in_under_a_hundredth_of_a_core() {
        struct Sleepers(Vec<std::process::Child>);
        impl Drop for Sleepers {
            fn drop(&mut self) {
                for child in &mut self.0 {
                    let _ = child.kill();
                    let _ = child.wait();
                }
            }
        }
        let sleepers = Sleepers(
            (0..200)
                .map(|_| {
                    std::process::Command::new("sleep")
                        .arg("120")
                        .spawn()
                        .unwrap()
                })
                .collect(),
        );
        let games: Vec<(String, u32)> = sleepers
            .0
            .iter()
            .enumerate()
            .map(|(n, child)| (format!("game-{n}"), child.id()))
            .collect();
        // This thread's own time: other tests run beside this one.
        let spent = || {
            let stat = std::fs::read_to_string("/proc/thread-self/schedstat").unwrap();
            stat.split_whitespace()
                .next()
                .and_then(|ns| ns.parse::<u64>().ok())
                .unwrap()
        };
        let mut sampler = Sampler::new().unwrap();
        sampler.sample(&games);
        let before = spent();
        for _ in 0..10 {
            std::thread::sleep(sysinfo::MINIMUM_CPU_UPDATE_INTERVAL);
            assert_eq!(sampler.sample(&games).engines.len(), 200);
        }
        let each = std::time::Duration::from_nanos((spent() - before) / 10);
        eprintln!("200 engines: {each:?} a round of {EVERY:?}");
        assert!(each < EVERY / 100, "one round costs {each:?}");
    }
}
