//! What is known of the machine beside the samples: each core, what else memory
//! holds, a container's limits, how warm it is, its disks and what fills them,
//! and the certificate. The latest of each alone, in memory.

use std::path::PathBuf;
use std::time::Duration;

use super::certificate::{self, Certificate};
use super::host::{Container, Held, Reading};
use super::places::{self, Disk, Place, Size};
use super::sensors::{self, Temperature};

/// How often sensors and disks are read.
const LOOK_EVERY: Duration = Duration::from_secs(60);
/// How many of those rounds lie between two counts of what is in the places.
const COUNT_EVERY: u32 = 60;
/// And between two looks at the certificate; sooner after one that found
/// nothing good.
const SHAKE_EVERY: u32 = 24 * 60;
const SHAKE_AGAIN: u32 = 60;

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
    /// The disks under the places.
    pub disks: Vec<Disk>,
    /// What lies in each place.
    pub sizes: Vec<(Place, Size)>,
    /// When that was counted, in Unix seconds.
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
pub fn spawn(state: crate::Shared) {
    tokio::spawn(async move {
        let places = places::places(|name| std::env::var(name).ok());
        let address = std::env::var("BAYLEE_PUBLIC_URL")
            .ok()
            .and_then(|address| certificate::host_of(&address));
        state.metrics.machine.lock().address = address.is_some();
        let mut interval = tokio::time::interval(LOOK_EVERY);
        interval.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut shake_in = 0;
        let mut round = 0_u32;
        loop {
            interval.tick().await;
            look(&state, &places, round.is_multiple_of(COUNT_EVERY)).await;
            round = round.wrapping_add(1);
            if let Some(address) = &address {
                if shake_in == 0 {
                    let found = certificate::look(address, crate::auth::now_secs()).await;
                    shake_in = if found.verdict == certificate::Verdict::Good {
                        SHAKE_EVERY
                    } else {
                        SHAKE_AGAIN
                    };
                    state.metrics.machine.lock().certificate = Some(found);
                }
                shake_in -= 1;
            }
        }
    });
}

/// Reads the sensors and the disks, and with `count` what lies in the places.
async fn look(state: &crate::Shared, places: &[(Place, PathBuf)], count: bool) {
    let places = places.to_vec();
    let looked = tokio::task::spawn_blocking(move || {
        let sizes = count.then(|| sizes(&places));
        (
            sensors::temperatures(),
            sensors::restart_due(),
            places::disks(&places),
            sizes,
        )
    });
    let Ok((temperatures, restart_due, disks, sizes)) = looked.await else {
        return;
    };
    let mut machine = state.metrics.machine.lock();
    machine.temperatures = temperatures;
    machine.restart_due = restart_due;
    machine.disks = disks;
    if let Some(sizes) = sizes {
        machine.sizes = sizes;
        machine.counted_at = Some(crate::auth::now_secs());
    }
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
