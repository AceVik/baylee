//! What is known of the machine beside the samples: each core, what else memory
//! holds, a container's limits, how warm it is, its disks and what fills them,
//! and the certificate. The latest of each alone, in memory, and since when.
//!
//! Each part is read for itself: a disk that does not answer holds whoever asks
//! it for as long as it likes, and then only what is told of the disks grows old.

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use super::certificate::{self, Certificate};
use super::host::{Container, Held, Reading};
use super::places::{self, Disk, Place, Size};
use super::sensors::{self, Temperature};

/// How often sensors and disks are read, and how long that takes at most where
/// nothing is wrong.
const LOOK_EVERY: Duration = Duration::from_secs(60);
const LOOK_WITHIN: Duration = Duration::from_secs(10);
/// How often what is in the places is counted, file by file.
const COUNT_EVERY: Duration = Duration::from_hours(1);
const COUNT_WITHIN: Duration = Duration::from_mins(10);
/// How long lies between two looks at the certificate; less after one that found
/// nothing good.
const SHAKE_EVERY: Duration = Duration::from_hours(24);
const SHAKE_AGAIN: Duration = Duration::from_hours(1);

/// The latest of everything.
#[derive(Clone, Debug, Default)]
pub struct Machine {
    /// How busy each core is, 0 to 1, in their order.
    pub cores: Vec<f64>,
    /// What memory holds beside what programs use.
    pub held: Option<Held>,
    /// What the container this runs in may use.
    pub container: Option<Container>,
    /// The sensors.
    pub temperatures: Vec<Temperature>,
    /// Whether the machine waits for a restart.
    pub restart_due: Option<bool>,
    /// When those two were read, in Unix seconds.
    pub sensors_at: Option<u64>,
    /// The disks under the places.
    pub disks: Vec<Disk>,
    /// When they were read.
    pub disks_at: Option<u64>,
    /// What lies in each place.
    pub sizes: Vec<(Place, Size)>,
    /// When that was counted.
    pub counted_at: Option<u64>,
    /// Whether this gateway was told an `https` address of its own.
    pub address: bool,
    /// The certificate there.
    pub certificate: Option<Certificate>,
}

impl Machine {
    /// Takes what `reading` says, after `before`.
    pub(super) fn read(&mut self, before: Option<&Reading>, reading: &Reading) {
        self.held = reading.held;
        self.container = reading.container;
        self.cores = before
            .filter(|before| before.cores.len() == reading.cores.len())
            .map_or_default(|before| {
                before
                    .cores
                    .iter()
                    .zip(&reading.cores)
                    .map(|((busy0, total0), (busy1, total1))| {
                        let all = total1.saturating_sub(*total0);
                        if all == 0 {
                            return 0.0;
                        }
                        super::float(busy1.saturating_sub(*busy0)) / super::float(all)
                    })
                    .collect()
            });
    }
}

/// Looks after what changes slowly for as long as the process runs.
pub fn spawn(state: &crate::Shared) {
    let places: Arc<[_]> = places::places(|name| std::env::var(name).ok()).into();
    let address = std::env::var("BAYLEE_PUBLIC_URL")
        .ok()
        .and_then(|address| certificate::host_of(&address));
    state.metrics.machine.lock().address = address.is_some();
    each(
        state,
        Part("sensors", LOOK_EVERY, LOOK_WITHIN),
        || (sensors::temperatures(), sensors::restart_due()),
        |machine, (temperatures, restart_due), at| {
            machine.temperatures = temperatures;
            machine.restart_due = restart_due;
            machine.sensors_at = Some(at);
        },
    );
    let on = Arc::clone(&places);
    each(
        state,
        Part("disks", LOOK_EVERY, LOOK_WITHIN),
        move || places::disks(&on),
        |machine, disks, at| {
            machine.disks = disks;
            machine.disks_at = Some(at);
        },
    );
    each(
        state,
        Part("places", COUNT_EVERY, COUNT_WITHIN),
        move || sizes(&places),
        |machine, sizes, at| {
            machine.sizes = sizes;
            machine.counted_at = Some(at);
        },
    );
    let Some(address) = address else {
        return;
    };
    let state = Arc::clone(state);
    tokio::spawn(async move {
        loop {
            let found = certificate::look(&address, crate::auth::now_secs()).await;
            let good = found.verdict == certificate::Verdict::Good;
            state.metrics.machine.lock().certificate = Some(found);
            tokio::time::sleep(if good { SHAKE_EVERY } else { SHAKE_AGAIN }).await;
        }
    });
}

/// A part of the machine: its name, how often it is read, and how long that takes
/// at most where nothing is wrong.
#[derive(Clone, Copy)]
struct Part(&'static str, Duration, Duration);

/// Reads `part` again and again, and gives `keep` what it was and when.
fn each<T: Send + 'static>(
    state: &crate::Shared,
    part: Part,
    read: impl Fn() -> T + Send + Sync + 'static,
    keep: impl Fn(&mut Machine, T, u64) + Send + 'static,
) {
    let (state, read) = (Arc::clone(state), Arc::new(read));
    tokio::spawn(async move {
        let mut interval = tokio::time::interval(part.1);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            interval.tick().await;
            if let Some(found) = aside(part, &read).await {
                keep(
                    &mut state.metrics.machine.lock(),
                    found,
                    crate::auth::now_secs(),
                );
            }
        }
    });
}

/// What `read` answers, from a thread of its own: neither the store's threads nor
/// the gateway's end wait for one that hangs. That it does is said once, and it
/// is not begun again before it has ended.
async fn aside<T: Send + 'static>(
    Part(name, _, within): Part,
    read: &Arc<impl Fn() -> T + Send + Sync + 'static>,
) -> Option<T> {
    let (says, mut said) = tokio::sync::oneshot::channel();
    let read = Arc::clone(read);
    let began = std::thread::Builder::new().name(name.into());
    began
        .spawn(move || {
            let _ = says.send(read());
        })
        .ok()?;
    if let Ok(said) = tokio::time::timeout(within, &mut said).await {
        return said.ok();
    }
    tracing::warn!("this machine does not answer about its {name}: what is told of them is old");
    said.await.ok()
}

/// What lies in each of `places`. The packages are a place of their own within
/// the state directory, and the system's files are not this gateway's to count.
fn sizes(places: &[(Place, PathBuf)]) -> Vec<(Place, Size)> {
    let packages = places
        .iter()
        .find(|(place, _)| *place == Place::Packages)
        .map(|(_, dir)| dir.as_path());
    places
        .iter()
        .filter(|(place, _)| *place != Place::System)
        .filter_map(|(place, dir)| {
            let beside = packages.filter(|_| *place == Place::State);
            Some((*place, places::size(dir, beside)?))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One disk that never answers: the reading that hangs is not begun twice,
    /// and goes on where it does answer after all.
    #[tokio::test(start_paused = true)]
    async fn a_part_that_hangs_is_waited_for_and_read_once() {
        use std::sync::atomic::{AtomicU32, Ordering};
        let begun = Arc::new(AtomicU32::new(0));
        let (lets_go, held) = std::sync::mpsc::channel::<()>();
        let held = parking_lot::Mutex::new(held);
        let counts = Arc::clone(&begun);
        let read = Arc::new(move || {
            let _ = held.lock().recv();
            counts.fetch_add(1, Ordering::SeqCst) + 1
        });
        let part = Part("disks", LOOK_EVERY, LOOK_WITHIN);
        let hangs = tokio::spawn(async move { aside(part, &read).await });
        // The clock runs ahead while everybody waits.
        tokio::time::sleep(LOOK_WITHIN * 50).await;
        assert!(!hangs.is_finished());
        assert_eq!(begun.load(Ordering::SeqCst), 0);
        lets_go.send(()).unwrap();
        tokio::time::resume();
        assert_eq!(hangs.await.unwrap(), Some(1));
        let broke = Arc::new(|| -> u32 { panic!("a reader that breaks off") });
        assert_eq!(aside(part, &broke).await, None);
    }

    #[test]
    fn each_core_is_as_busy_as_it_was_since_the_last_reading() {
        let of = |cores: &[(u64, u64)]| Reading {
            cores: cores.to_vec(),
            ..Reading::default()
        };
        let mut machine = Machine::default();
        let (first, second) = (of(&[(10, 100), (0, 100)]), of(&[(60, 200), (0, 100)]));
        machine.read(None, &first);
        assert!(machine.cores.is_empty(), "nothing to compare with");
        machine.read(Some(&first), &second);
        assert_eq!(machine.cores, [0.5, 0.0]);
        // A core was taken away: the next reading says it again.
        machine.read(Some(&second), &of(&[(60, 200)]));
        assert!(machine.cores.is_empty());
    }

    #[test]
    fn the_packages_are_counted_beside_the_state_and_not_twice() {
        let dir = tempfile::tempdir().unwrap();
        let state = dir.path().to_owned();
        let packages = state.join("packages");
        std::fs::create_dir(&packages).unwrap();
        std::fs::write(state.join("record"), [0; 3]).unwrap();
        std::fs::write(packages.join("one"), [0; 40]).unwrap();
        let sizes = sizes(&[
            (Place::System, "/".into()),
            (Place::State, state.clone()),
            (Place::Packages, packages),
            (Place::Art, state.join("nowhere")),
        ]);
        let told: Vec<_> = sizes.iter().map(|(of, size)| (*of, size.bytes)).collect();
        assert_eq!(told, [(Place::State, 3), (Place::Packages, 40)]);
    }
}
