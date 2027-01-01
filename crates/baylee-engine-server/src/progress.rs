//! Public progress belongs to the socket. Neither its clock nor the
//! position of its reader is part of the game or its record.
use crate::{EngineRunner, recording};
use baylee_engine::engine::LoopDetection;
use baylee_gamehost::session::SessionRegistry;
use baylee_protocol::v1::{Envelope, GameProgress, envelope::Msg};
use std::time::Duration;
use tokio::time::Instant;

/// One pending update at most, even if the table moves many times
/// while the gateway waits. A quiet table needs no timer.
#[derive(Default)]
pub struct Progress {
    sent: Option<(u64, Instant)>,
    due: Option<Instant>,
    first: u32,
    lines: Vec<String>,
}

impl Progress {
    /// Wake the socket at this time if no further input arrives.
    #[must_use]
    pub const fn due(&self) -> Option<Instant> {
        self.due
    }

    fn ready(&mut self, seq: u64, now: Instant) -> bool {
        if let Some((last, at)) = self.sent {
            if last == seq {
                return false;
            }
            let next = at + Duration::from_secs(1);
            if now < next {
                self.due = Some(next);
                return false;
            }
        }
        self.sent = Some((seq, now));
        self.due = None;
        true
    }

    /// The public log can fold repeats without sealing them. Replace
    /// only the suffix starting with the first new or changed line.
    fn delta(&mut self, first: u32, lines: Vec<String>) -> (u32, Vec<String>) {
        let skip = usize::try_from(first.saturating_sub(self.first)).unwrap_or(usize::MAX);
        let same = self
            .lines
            .iter()
            .skip(skip)
            .zip(&lines)
            .take_while(|(a, b)| a == b)
            .count();
        let changed = lines[same..].to_vec();
        self.first = first;
        self.lines = lines;
        (
            first.saturating_add(u32::try_from(same).unwrap_or_default()),
            changed,
        )
    }

    /// At most once a second, read the spectator's bounded tail without
    /// advancing any game's cursor or sealing a repeat.
    pub fn update<D: LoopDetection, R: SessionRegistry, T: recording::Transport>(
        &mut self,
        runner: &EngineRunner<D, R, T>,
    ) -> Option<Envelope> {
        self.read(runner.session()?, Instant::now())
    }

    fn read<D: LoopDetection, R: SessionRegistry>(
        &mut self,
        session: &baylee_gamehost::Session<D, R>,
        now: Instant,
    ) -> Option<Envelope> {
        if !self.ready(session.seq(), now) {
            return None;
        }
        let tail = session.public_lines(usize::try_from(self.first).ok()?);
        let mut bytes = 0;
        let mut lines = Vec::new();
        for line in tail.entries.iter().rev() {
            let json = serde_json::to_string(line).ok()?;
            bytes += json.len();
            if bytes > 32 * 1024 {
                break;
            }
            lines.push(json);
        }
        lines.reverse();
        let first = tail
            .from
            .saturating_add(u32::try_from(tail.entries.len() - lines.len()).ok()?);
        let (first, lines) = self.delta(first, lines);
        let state = session.state();
        let progress = GameProgress {
            turn: state.turn.number,
            active: u32::from(state.turn.active.get()),
            actions: session.decision_seq(),
            life: state.players.iter().map(|p| p.life).collect(),
            first,
            lines,
        };
        Some(Envelope {
            msg: Some(Msg::GameProgress(progress)),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reporting_a_game_changes_neither_its_hash_nor_its_record() {
        use baylee_cards::decks::{from_lines, preset_for};
        use baylee_cards_pool as _;
        use baylee_core::preset::SeatController;
        use baylee_engine::choice::{Pending, PlayerAction};
        use baylee_gamehost::Session;

        let deck = from_lines("woods", &["60 Forest".into()], &[], &[]).unwrap();
        let mut preset = preset_for(42, &deck, &deck);
        for seat in &mut preset.seats {
            seat.controller = SeatController::Open;
        }
        let play = |report| {
            let mut session = Session::new_recorded(&preset, baylee_build::short()).unwrap();
            let mut public = Progress::default();
            let now = Instant::now();
            if report {
                assert!(public.read(&session, now).is_some());
            }
            let Pending::Mulligan { player, .. } = *session.pending() else {
                panic!("expected an opening hand");
            };
            session.act(player, PlayerAction::MulliganKeep).unwrap();
            if report {
                assert!(public.read(&session, now).is_none());
                assert!(public.read(&session, public.due().unwrap()).is_some());
            }
            session.act(player, PlayerAction::Concede).unwrap();
            (session.snapshot_hash(), session.take_record())
        };
        assert_eq!(play(true), play(false));
    }

    #[test]
    fn a_burst_arms_one_last_update_and_only_changes_cross_the_link() {
        let mut public = Progress::default();
        let now = Instant::now();
        assert!(public.ready(1, now));
        let next = now + Duration::from_secs(1);
        assert_eq!(public.delta(0, vec!["a".into()]).1, ["a"]);
        for seq in 2..1000 {
            assert!(!public.ready(seq, now + Duration::from_millis(seq)));
            assert_eq!(public.due(), Some(next));
        }
        assert!(public.ready(999, next));
        assert_eq!(public.due(), None);
        let (first, lines) = public.delta(0, vec!["a".into(), "b".into()]);
        assert_eq!(first, 1);
        assert_eq!(lines, ["b"]);
        assert!(!public.ready(999, next + Duration::from_secs(10)));
        assert_eq!(public.due(), None);
        assert_eq!(public.delta(1, vec!["b".into()]), (2, vec![]));
        assert_eq!(public.delta(1, vec!["bb".into()]), (1, vec!["bb".into()]));
        assert_eq!(public.delta(5, vec!["c".into()]), (5, vec!["c".into()]));
    }
}
