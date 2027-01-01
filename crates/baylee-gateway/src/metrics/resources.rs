//! The last hour by process. The store receives only means without ids.
use super::{GameSample, Metrics, Sample, float};
use baylee_worker::resources::Process;
use serde::Serialize;
use std::collections::VecDeque;

/// @openapi
#[derive(Serialize)]
pub(crate) struct ProcessSample {
    at: u64,
    game: Option<String>,
    cpu: Option<f32>,
    rss: Option<u64>,
    anonymous: Option<u64>,
    files: Option<u64>,
    shared: Option<u64>,
    open_files: Option<u32>,
    read_bytes: Option<u64>,
    written_bytes: Option<u64>,
    relay_per_sec: Option<f64>,
    received_per_sec: Option<f64>,
    sent_per_sec: Option<f64>,
}

fn point(s: &Sample, engine: Option<&GameSample>) -> ProcessSample {
    let p = engine.map_or(s.resources, |g| g.resources);
    let bytes = |n: u32| u64::from(n) * 1024;
    ProcessSample {
        at: s.at,
        game: engine.map(|g| g.game_id.clone()),
        cpu: engine.map_or(s.gateway_cpu, |g| g.cpu),
        rss: engine.map_or(s.gateway_rss, |g| Some(g.rss)),
        anonymous: p.anonymous_kib.map(bytes),
        files: p.file_kib.map(bytes),
        shared: p.shared_kib.map(bytes),
        open_files: p.open_files,
        read_bytes: p.read_bytes,
        written_bytes: p.written_bytes,
        relay_per_sec: engine.map_or(Some(s.frame_bytes), |g| g.relay),
        received_per_sec: engine.is_none().then_some(s.net_in).flatten(),
        sent_per_sec: engine.is_none().then_some(s.net_out).flatten(),
    }
}

impl Metrics {
    /// All current processes and one history, without copying the ring.
    pub(crate) fn processes(
        &self,
        id: Option<&str>,
    ) -> (Vec<ProcessSample>, Vec<ProcessSample>, Option<u64>) {
        let inner = self.inner.lock();
        let mut current = Vec::new();
        if let Some(s) = inner.ring.back() {
            current.push(point(s, None));
            current.extend(s.games.iter().take(512).map(|g| point(s, Some(g))));
        }
        let history = inner
            .ring
            .iter()
            .filter_map(|s| match id {
                None => Some(point(s, None)),
                Some(id) => s
                    .games
                    .iter()
                    .find(|g| g.game_id == id)
                    .map(|g| point(s, Some(g))),
            })
            .collect();
        (current, history, inner.db_size)
    }
}

fn measures(process: Process, rss: Option<u64>, cpu: Option<f32>) -> [Option<f64>; 6] {
    let bytes = |kib: u32| f64::from(kib) * 1024.0;
    [
        process.anonymous_kib.map(bytes),
        process.file_kib.map(bytes),
        process.shared_kib.map(bytes),
        process.open_files.map(f64::from),
        rss.map(float),
        cpu.map(f64::from),
    ]
}

const NAMES: [&str; 13] = [
    "gateway.anonymous",
    "gateway.files",
    "gateway.shared",
    "gateway.open_files",
    "gateway.rss",
    "gateway.cpu",
    "engines.anonymous",
    "engines.files",
    "engines.shared",
    "engines.open_files",
    "engines.rss",
    "engines.cpu",
    "engines.relay",
];

/// Gateway means and the mean of all engine totals per tick. Unknown
/// measurements do not count as zero.
pub(super) fn quarter(ring: &VecDeque<Sample>, at: u64, out: &mut Vec<(&'static str, f64)>) {
    let mut totals = [(0.0, 0_u32); 13];
    for s in ring.iter().filter(|s| (at..at + 900).contains(&s.at)) {
        let mut sample = [None; 13];
        sample[..6].copy_from_slice(&measures(s.resources, s.gateway_rss, s.gateway_cpu));
        sample[12] = Some(s.frame_bytes);
        for g in &s.games {
            for (slot, value) in
                sample[6..12]
                    .iter_mut()
                    .zip(measures(g.resources, Some(g.rss), g.cpu))
            {
                if let Some(n) = value {
                    *slot.get_or_insert(0.0) += n;
                }
            }
        }
        for ((sum, n), value) in totals.iter_mut().zip(sample) {
            if let Some(v) = value {
                *sum += v;
                *n += 1;
            }
        }
    }
    for (name, (sum, n)) in NAMES.into_iter().zip(totals) {
        if n > 0 {
            out.push((name, sum / f64::from(n)));
        }
    }
}
