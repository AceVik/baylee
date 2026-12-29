//! A socket can outlive its route, especially after a change of network.
//! Times are monotonic milliseconds, sampled after draining the socket.

use super::{DuelHost, Envelope, NetworkHost, v1};

/// The gateway can wait 30 s for an engine before attaching a seat.
const ATTACH_MS: u64 = 40_000;
const QUIET_MS: u64 = 10_000;
const REPLY_MS: u64 = 10_000;
/// How often the line is measured while something is downloaded beside the
/// game.
const MEASURE_MS: u64 = 1_000;

#[derive(Default)]
pub(super) struct Heartbeat {
    opened: Option<u64>,
    heard: u64,
    probe: Option<u64>,
    /// Whether the line is measured during the game ([`DuelHost::measure`]).
    pub(super) measuring: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(super) enum Step {
    Wait,
    Probe,
    Lost,
}

impl NetworkHost {
    pub(super) fn check_transport(&mut self) {
        if !self.connection.open {
            return;
        }
        let now = self.clock_origin.elapsed().as_millis() as u64;
        // Ranked presence and attachment have their own deadline at Central.
        // A spectator can wait for an attachment but never sends a probe.
        #[cfg(not(target_arch = "wasm32"))]
        let ordinary = self.protected.is_none();
        #[cfg(target_arch = "wasm32")]
        let ordinary = true;
        let probe = ordinary && !self.read_only();
        let step = if ordinary {
            self.heartbeat.step(now, probe)
        } else {
            Step::Wait
        };
        if step == Step::Lost {
            bevy::log::warn!("the table stopped answering");
            self.suspend();
            return;
        }
        // The engine echoes this timestamp without touching the game. Use
        // the normal clock probe for liveness, including on the web where
        // the browser owns WebSocket control frames.
        // While something is downloaded beside the game the same question
        // measures the line, at a ranked table as at any other: its answer
        // says how long the table's own frames take.
        // Not before the seat is attached: a gateway may hold the question
        // back until its engine is there.
        let measuring =
            self.heartbeat.measuring && !self.read_only() && self.heartbeat.opened.is_none();
        if step == Step::Probe || ((self.clock_open || measuring) && now >= self.next_probe) {
            self.next_probe = now.saturating_add(match (self.clock.ready(), measuring) {
                (false, _) => 250,
                (true, true) => MEASURE_MS,
                (true, false) => 2000,
            });
            if measuring {
                self.clock.asks(now);
            }
            self.outbox.push(Envelope {
                msg: Some(v1::envelope::Msg::ClockProbe(v1::ClockProbe {
                    client_time_ms: now,
                    server_time_ms: 0,
                })),
            });
        }
    }
}

impl Heartbeat {
    pub(super) fn opened(&mut self, now: u64) {
        self.opened = Some(now);
        self.heard(now);
    }

    pub(super) fn heard(&mut self, now: u64) {
        self.heard = now;
        self.probe = None;
    }

    pub(super) fn view(&mut self, now: u64) {
        self.opened = None;
        self.heard(now);
    }

    /// Clock replies alone cannot authorize an answer to the old question.
    /// After attachment, a long render stall alone cannot establish loss:
    /// give a newly sent probe a full reply interval even on a late frame.
    pub(super) fn step(&mut self, now: u64, playing: bool) -> Step {
        if let Some(opened) = self.opened {
            return if now.saturating_sub(opened) >= ATTACH_MS {
                Step::Lost
            } else {
                Step::Wait
            };
        }
        if let Some(probe) = self.probe {
            if now.saturating_sub(probe) >= REPLY_MS {
                return Step::Lost;
            }
        } else if playing && now.saturating_sub(self.heard) >= QUIET_MS {
            self.probe = Some(now);
            return Step::Probe;
        }
        Step::Wait
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_silent_open_socket_cannot_leave_the_table_reconnecting_forever() {
        let mut heartbeat = Heartbeat::default();
        heartbeat.opened(10);
        heartbeat.heard(30_010);
        assert_eq!(heartbeat.step(40_009, true), Step::Wait);
        assert_eq!(heartbeat.step(40_010, true), Step::Lost);
        heartbeat.opened(41_000);
        heartbeat.view(42_000);
        assert_eq!(heartbeat.step(81_000, false), Step::Wait);
    }

    #[test]
    fn long_frame_gaps_get_one_probe_and_traffic_cancels_the_timeout() {
        let mut heartbeat = Heartbeat::default();
        heartbeat.view(10);
        assert_eq!(heartbeat.step(10_009, true), Step::Wait);
        assert_eq!(heartbeat.step(120_000, true), Step::Probe);
        assert_eq!(heartbeat.step(129_999, true), Step::Wait);
        heartbeat.heard(130_000);
        assert_eq!(heartbeat.step(130_000, true), Step::Wait);
        assert_eq!(heartbeat.step(140_000, true), Step::Probe);
        assert_eq!(heartbeat.step(150_000, true), Step::Lost);
    }
}
