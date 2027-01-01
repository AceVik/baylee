//! What an agent says its machine and its engines use (`EngineUsage`), kept
//! with the agent until its next word and shown to an administrator
//! (`metrics.rs`). Numbers only: nothing here decides anything.

use super::v1;
use crate::metrics::GameSample;
use std::time::{Duration, Instant};

/// An agent's last word on what is used.
#[derive(Clone, Debug)]
pub struct Usage {
    /// When it came.
    pub at: Instant,
    /// Its engines, of the games it was ordered to run.
    pub engines: Vec<GameSample>,
    /// The machine's cores.
    pub cores: u32,
    /// Share of all of them that is busy, 0 to 1.
    pub cpu: Option<f32>,
    /// The machine's memory in bytes.
    pub mem_total: u64,
    /// Bytes of it in use.
    pub mem_used: u64,
}

/// How old an agent's last word may be: three of its rounds.
pub(crate) const STALE: Duration = Duration::from_secs(15);

/// `said` as it is kept, `games` being those the agent was ordered to run.
#[allow(clippy::cast_precision_loss)] // thousandths, far below 2^24
pub(super) fn heard(said: v1::EngineUsage, games: &[String], at: Instant) -> Usage {
    let mut engines: Vec<GameSample> = Vec::new();
    for engine in said.engines {
        // One line for a game, and only for a game that is this agent's.
        if engines.len() >= games.len()
            || !games.contains(&engine.game_id)
            || engines.iter().any(|known| known.game_id == engine.game_id)
        {
            continue;
        }
        engines.push(GameSample {
            game_id: engine.game_id,
            pid: engine.pid,
            cpu: engine.cpu_millicores.map(|n| n as f32 / 1000.0),
            rss: engine.rss,
            resources: baylee_worker::resources::Process {
                anonymous_kib: engine.anonymous_kib,
                file_kib: engine.file_kib,
                shared_kib: engine.shared_kib,
                open_files: engine.open_files,
                read_bytes: engine.read_bytes,
                written_bytes: engine.written_bytes,
            },
            relay: None,
        });
    }
    Usage {
        at,
        engines,
        cores: said.cores,
        cpu: said.cpu_permille.map(|n| n.min(1000) as f32 / 1000.0),
        mem_total: said.mem_total,
        mem_used: said.mem_used.min(said.mem_total),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn engine(game: &str, cpu: Option<u32>) -> v1::engine_usage::Engine {
        v1::engine_usage::Engine {
            game_id: game.into(),
            pid: 7,
            cpu_millicores: cpu,
            rss: 100,
            ..Default::default()
        }
    }

    #[test]
    fn an_agent_is_heard_about_its_own_games_once_each() {
        let said = v1::EngineUsage {
            engines: vec![
                engine("mine", Some(1500)),
                engine("mine", Some(9)),
                engine("a stranger's", Some(1)),
                engine("new", None),
            ],
            cores: 4,
            cpu_permille: Some(40_000),
            mem_total: 100,
            mem_used: 400,
        };
        let games = ["new".to_owned(), "mine".to_owned(), "silent".to_owned()];
        let kept = heard(said, &games, Instant::now());
        let read: Vec<(&str, Option<f32>)> = kept
            .engines
            .iter()
            .map(|e| (e.game_id.as_str(), e.cpu))
            .collect();
        assert_eq!(read, [("mine", Some(1.5)), ("new", None)]);
        assert_eq!(kept.cpu, Some(1.0), "a share is never more than all of it");
        assert_eq!(kept.mem_used, 100);
    }
}
