//! Account-scoped preferences and the bounded history of confirmed local games.
//! Never persist a bearer, replay URL, opponent identity, deck list or proof.
use super::{Award, Format, Id, Rank};
use baylee_account::{
    clerk::Clerk,
    ranked::{Outcome, QueueState, Season},
};
use baylee_seal::{RestKind, at_rest_open, at_rest_seal};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use zeroize::Zeroizing;

const MAX_MATCHES: usize = 512;
const LIMIT: u64 = 1024 * 1024;

#[derive(Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub(crate) struct Game {
    pub id: Id,
    #[serde(rename = "game")]
    pub replay_id: Option<Id>,
    pub seat: u8,
    pub format: Format,
    pub observed: i64,
    pub elo: i32,
    pub delta: i32,
    pub deck_elo: i32,
    pub deck_delta: i32,
    pub result: Outcome,
    pub rank: Rank,
}

impl Game {
    pub fn from_queue(
        queue: &QueueState,
        played: Option<Id>,
        link: Option<(Id, Id)>,
        observed: i64,
    ) -> Option<Self> {
        let QueueState::Finished {
            match_id,
            format,
            outcome,
            seat,
            elo,
            delta,
            deck,
            after,
            ..
        } = queue
        else {
            return None;
        };
        if played != Some(*match_id) || *seat > 1 {
            return None;
        }
        Some(Self {
            id: *match_id,
            replay_id: link.filter(|(id, _)| id == match_id).map(|(_, game)| game),
            seat: *seat,
            format: *format,
            observed,
            elo: *elo,
            delta: *delta,
            deck_elo: deck.elo,
            deck_delta: deck.delta,
            result: *outcome,
            rank: *after,
        })
    }

    pub const fn won(self) -> bool {
        matches!(
            (self.result, self.seat),
            (Outcome::FirstWins, 0) | (Outcome::SecondWins, 1)
        )
    }

    pub fn in_season(self, season: &Season) -> bool {
        self.observed >= season.starts && season.ends.is_none_or(|end| self.observed < end)
    }
}

#[derive(Default, Clone, Serialize, Deserialize)]
pub(crate) struct Personal {
    pub games: Vec<Game>,
    pub pins: Vec<Award>,
    pub banner: u8,
    pub favourite: Option<Id>,
}

impl Personal {
    pub fn record(&mut self, game: Game) -> bool {
        if self.games.iter().any(|g| g.id == game.id) {
            return false;
        }
        self.games.push(game);
        if self.games.len() > MAX_MATCHES {
            self.games.remove(0);
        }
        true
    }

    pub fn toggle(&mut self, award: Award) {
        if let Some(i) = self.pins.iter().position(|a| a == &award) {
            self.pins.remove(i);
        } else {
            if self.pins.len() == 3 {
                self.pins.remove(0);
            }
            self.pins.push(award);
        }
    }
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Stats {
    pub peak: Option<i32>,
    pub gain: Option<i32>,
    pub streak: usize,
    pub best: usize,
}

impl Stats {
    pub fn over(games: &[Game]) -> Self {
        let mut stats = Self::default();
        for g in games {
            stats.peak = stats.peak.max(Some(g.elo));
            if g.delta > 0 {
                stats.gain = stats.gain.max(Some(g.delta));
            }
            stats.streak = if g.won() { stats.streak + 1 } else { 0 };
            stats.best = stats.streak.max(stats.best);
        }
        stats
    }
}

pub(super) struct Cache {
    key: Zeroizing<[u8; 32]>,
    name: String,
}

impl Cache {
    pub async fn for_account(account: &mut Clerk) -> Option<Self> {
        let scope = Sha256::digest(b"baylee/ranked-journal/v1").into();
        Some(Self::new(account.local_vault_key(scope).await.ok()?))
    }

    fn new(key: Zeroizing<[u8; 32]>) -> Self {
        let id = Sha256::new()
            .chain_update(b"baylee/ranked-journal/file/v1")
            .chain_update(key.as_slice())
            .finalize();
        let id = baylee_client_core::social::sealing::hex(&id);
        Self {
            key,
            name: format!("ranked-journal-{id}.sealed"),
        }
    }

    fn open(&self, bytes: &[u8]) -> Option<Personal> {
        if bytes.len() as u64 > LIMIT {
            return None;
        }
        let plain = at_rest_open(&self.key, RestKind::State, &self.name, bytes).ok()?;
        let data: Personal = serde_json::from_slice(&plain).ok()?;
        (data.games.len() <= MAX_MATCHES && data.pins.len() <= 3).then_some(data)
    }

    pub fn load(&self) -> Option<Personal> {
        let path = crate::settings::store::path(&self.name)?;
        let file = match std::fs::File::open(path) {
            Ok(f) => f,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Some(Personal::default());
            }
            Err(_) => return None,
        };
        let mut bytes = Vec::new();
        file.take(LIMIT + 1).read_to_end(&mut bytes).ok()?;
        self.open(&bytes)
    }

    fn seal(&self, data: &Personal) -> Option<Vec<u8>> {
        let plain = Zeroizing::new(serde_json::to_vec(data).ok()?);
        let bytes = at_rest_seal(
            &self.key,
            RestKind::State,
            &self.name,
            &plain,
            &mut crate::social::OsEntropy,
        )
        .ok()?;
        (bytes.len() as u64 <= LIMIT).then_some(bytes)
    }

    pub fn save(&self, data: &Personal) -> Option<()> {
        let path = crate::settings::store::path(&self.name)?;
        crate::settings::store::write_at_checked(&path, self.seal(data)?).ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::{AwardKind, League, Track};

    fn game(number: u8, outcome: Outcome) -> Game {
        Game {
            id: [number; 16],
            replay_id: None,
            seat: 0,
            format: Format::Standard,
            observed: i64::from(number),
            elo: 1400 + i32::from(number),
            delta: i32::from(number),
            deck_elo: 1300,
            deck_delta: 1,
            result: outcome,
            rank: Rank {
                league: League::Gold,
                division: Some(3),
                champion_place: None,
            },
        }
    }

    #[test]
    fn only_a_local_receipt_links_to_the_game_bound_to_that_match() {
        let g = game(7, Outcome::SecondWins);
        let queue = QueueState::Finished {
            key: [2; 16],
            match_id: g.id,
            format: g.format,
            outcome: g.result,
            seat: 1,
            elo: g.elo,
            delta: g.delta,
            before: g.rank,
            after: g.rank,
            deck: baylee_account::ranked::DeckResult {
                before: g.rank,
                after: g.rank,
                elo: 1321,
                delta: 8,
                placement_games: 10,
            },
            opponent_ai: None,
        };
        assert!(Game::from_queue(&queue, None, None, 0).is_none());
        assert!(Game::from_queue(&queue, Some([6; 16]), None, 0).is_none());
        let exact = Game::from_queue(&queue, Some(g.id), Some((g.id, [8; 16])), 456).unwrap();
        assert!(exact.won());
        assert_eq!(exact.replay_id, Some([8; 16]));
        assert_eq!(exact.deck_elo, 1321);
        assert_eq!(exact.observed, 456);
        let stale = Game::from_queue(&queue, Some(g.id), Some(([6; 16], [8; 16])), 456).unwrap();
        assert!(stale.replay_id.is_none());
    }

    #[test]
    fn only_confirmed_distinct_wins_count_and_draw_ends_a_run() {
        let mut data = Personal::default();
        for (i, r) in [
            (1, Outcome::FirstWins),
            (2, Outcome::FirstWins),
            (3, Outcome::Draw),
            (4, Outcome::FirstWins),
        ] {
            assert!(data.record(game(i, r)));
            assert!(!data.record(game(i, r)));
        }
        assert_eq!(
            Stats::over(&data.games),
            Stats {
                peak: Some(1404),
                gain: Some(4),
                streak: 1,
                best: 2
            }
        );
        assert!(!game(4, Outcome::Draw).in_season(&Season {
            id: [1; 16],
            name: "A".into(),
            starts: 0,
            ends: Some(4)
        }));
    }

    #[test]
    fn only_the_owner_can_open_an_unmodified_history_and_pins_are_bounded() {
        let mut data = Personal::default();
        let g = game(5, Outcome::FirstWins);
        data.record(g);
        for i in 1..=4 {
            data.toggle(Award {
                kind: AwardKind::Peak,
                format: g.format,
                track: Track::Player,
                rank: g.rank,
                season: [i; 16],
            });
        }
        assert_eq!(data.pins.len(), 3);
        let a = Cache::new(Zeroizing::new([1u8; 32]));
        let b = Cache::new(Zeroizing::new([2u8; 32]));
        let mut bytes = a.seal(&data).unwrap();
        assert_eq!(a.open(&bytes).unwrap().games.len(), 1);
        assert!(b.open(&bytes).is_none());
        bytes[0] ^= 1;
        assert!(a.open(&bytes).is_none());
    }
}
