//! Fixed-cardinality counters. Callers supply only known operations and outcomes.

use std::{
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use parking_lot::Mutex;
use serde::Serialize;

const BUCKET_MS: [u64; 12] = [1, 2, 5, 10, 25, 50, 100, 250, 500, 1000, 2500, 5000];

#[derive(Clone, Copy)]
pub(super) enum Operation {
    Lobby,
    Hosted,
    Metrics,
}

impl Operation {
    pub(super) const ALL: [Self; 3] = [Self::Lobby, Self::Hosted, Self::Metrics];

    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Lobby => "gateway_lobby_stats",
            Self::Hosted => "gateway_hosted_capacity",
            Self::Metrics => "mcp_metrics",
        }
    }

    pub(super) const fn description(self) -> &'static str {
        match self {
            Self::Lobby => "Read counts of online players, waiting tables and running games.",
            Self::Hosted => "Read aggregate seat-worker and hosted-profile availability.",
            Self::Metrics => {
                "Read bounded MCP request counts, payload sizes and call latencies since startup."
            }
        }
    }

    pub(super) fn named(name: &str) -> Option<Self> {
        Self::ALL
            .into_iter()
            .find(|operation| operation.name() == name)
    }
}

#[derive(Clone, Copy)]
pub(super) enum EndpointEvent {
    Served,
    Rejected,
    Unauthorized,
    Forbidden,
    Limited,
    Timeout,
    UnknownTool,
}

#[derive(Default)]
pub(super) struct Measurements {
    endpoint: [AtomicU64; 7],
    tools: Mutex<[Observation; 3]>,
}

impl Measurements {
    pub(super) fn endpoint(&self, event: EndpointEvent) {
        self.endpoint[event as usize].fetch_add(1, Ordering::Relaxed);
    }

    pub(super) fn tool(
        &self,
        operation: Operation,
        accepted: bool,
        elapsed: Duration,
        input: usize,
        output: usize,
    ) {
        let mut tools = self.tools.lock();
        let count = &mut tools[operation as usize];
        if accepted {
            count.ok = count.ok.saturating_add(1);
        } else {
            count.rejected = count.rejected.saturating_add(1);
        }
        count.argument_bytes = count.argument_bytes.saturating_add(input as u64);
        count.result_bytes = count.result_bytes.saturating_add(output as u64);
        let bucket = BUCKET_MS.partition_point(|upper| elapsed > Duration::from_millis(*upper));
        count.latency[bucket] = count.latency[bucket].saturating_add(1);
    }

    pub(super) fn snapshot(&self) -> Snapshot {
        let tools = *self.tools.lock();
        let count = |event: EndpointEvent| self.endpoint[event as usize].load(Ordering::Relaxed);
        Snapshot {
            endpoint: EndpointSnapshot {
                served: count(EndpointEvent::Served),
                rejected: count(EndpointEvent::Rejected),
                unauthorized: count(EndpointEvent::Unauthorized),
                forbidden: count(EndpointEvent::Forbidden),
                rate_limited: count(EndpointEvent::Limited),
                timed_out: count(EndpointEvent::Timeout),
                unknown_tool_calls: count(EndpointEvent::UnknownTool),
            },
            latency_bucket_upper_ms: BUCKET_MS,
            tools: Operation::ALL.map(|operation| {
                let observation = tools[operation as usize];
                ToolSnapshot {
                    name: operation.name(),
                    ok: observation.ok,
                    rejected: observation.rejected,
                    argument_bytes: observation.argument_bytes,
                    result_bytes: observation.result_bytes,
                    latency_bucket_counts: observation.latency,
                    p50_upper_ms: observation.quantile(50),
                    p95_upper_ms: observation.quantile(95),
                    p99_upper_ms: observation.quantile(99),
                }
            }),
        }
    }
}

#[derive(Clone, Copy, Default)]
struct Observation {
    ok: u64,
    rejected: u64,
    argument_bytes: u64,
    result_bytes: u64,
    latency: [u64; BUCKET_MS.len() + 1],
}

impl Observation {
    fn quantile(&self, percentile: u8) -> Option<u64> {
        let count = u128::from(self.ok) + u128::from(self.rejected);
        let rank = (count * u128::from(percentile)).div_ceil(100);
        if rank == 0 {
            return None;
        }
        let mut accumulated = 0;
        for (limit, amount) in BUCKET_MS.into_iter().zip(self.latency) {
            accumulated += u128::from(amount);
            if accumulated >= rank {
                return Some(limit);
            }
        }
        None
    }
}

#[derive(Serialize)]
pub(super) struct Snapshot {
    endpoint: EndpointSnapshot,
    latency_bucket_upper_ms: [u64; BUCKET_MS.len()],
    tools: [ToolSnapshot; 3],
}

#[derive(Serialize)]
struct EndpointSnapshot {
    served: u64,
    rejected: u64,
    unauthorized: u64,
    forbidden: u64,
    rate_limited: u64,
    timed_out: u64,
    unknown_tool_calls: u64,
}

#[derive(Serialize)]
struct ToolSnapshot {
    name: &'static str,
    ok: u64,
    rejected: u64,
    argument_bytes: u64,
    result_bytes: u64,
    /// Disjoint buckets in order, then one overflow bucket.
    latency_bucket_counts: [u64; BUCKET_MS.len() + 1],
    p50_upper_ms: Option<u64>,
    p95_upper_ms: Option<u64>,
    p99_upper_ms: Option<u64>,
}
