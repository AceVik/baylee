//! The networked games an update waits for.
//!
//! A table speaks the protocol of the engine that began it to its end
//! (`docs/history/2026-12-30-proposals/games-survive-restarts.md`), so a
//! client that comes back speaking another is refused its own seat, and in a
//! ranked match that is a forfeit. A client that installed an update while it
//! had such a seat would come back like that. So the games this client sat at
//! are kept beside the installation, where a client started again, one that
//! was killed and another one on the same installation all read them.

use super::release_of;
use crate::lobby::gateway_info::GatewayInfo;
use serde::{Deserialize, Serialize};

/// Where a ranked match stands in place of a gateway: Central names it, and
/// no gateway lists it.
pub const RANKED: &str = "ranked";

/// How long after this client last sat at a game the game holds an update
/// back, in seconds. An empty table is held for as long (`HOLD_SECS`,
/// `docs/protocol.md`) and then ends, so a seat nobody went
/// back to for a day is no seat any more.
pub const HOLDS_SECS: u64 = 24 * 60 * 60;

/// How often the file is written again while the player sits there.
const AGAIN_SECS: u64 = 10 * 60;
/// When a game is dropped from the file whatever became of it.
const FORGOTTEN_SECS: u64 = 7 * HOLDS_SECS;
/// The most games kept: what a gateway lists of an account's seats.
const MOST: usize = 32;

/// A game this client has a seat at.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sitting {
    /// The gateway it is played on, or [`RANKED`].
    pub gateway: String,
    /// The game.
    pub game: String,
    /// When this client last sat there, or first heard of it, in seconds
    /// since 1970. Zero once the table refused this client's version, which
    /// waiting does not help.
    pub at: u64,
}

impl Sitting {
    /// Whether it still holds an update back.
    fn holds(&self, now: u64) -> bool {
        now.abs_diff(self.at) < HOLDS_SECS
    }
}

/// Every game this client is known to have a seat at.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sittings {
    games: Vec<Sitting>,
}

impl Sittings {
    /// Reads what [`Self::to_text`] wrote; nothing for anything else.
    #[must_use]
    pub fn of_text(text: &str) -> Self {
        let mut read: Self = serde_json::from_str(text).unwrap_or_default();
        read.games.truncate(MOST);
        read
    }

    /// The file's text.
    #[must_use]
    pub fn to_text(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The games.
    #[must_use]
    pub fn games(&self) -> &[Sitting] {
        &self.games
    }

    fn find(&mut self, gateway: &str, game: &str) -> Option<&mut Sitting> {
        self.games
            .iter_mut()
            .find(|s| s.gateway == gateway && s.game == game)
    }

    fn add(&mut self, gateway: &str, game: &str, now: u64) {
        self.games
            .retain(|s| now.abs_diff(s.at) < FORGOTTEN_SECS || s.at == 0);
        while self.games.len() >= MOST {
            self.games.remove(0);
        }
        self.games.push(Sitting {
            gateway: gateway.to_owned(),
            game: game.to_owned(),
            at: now,
        });
    }

    /// This client sits at `game`. Says whether that is worth writing down.
    pub fn sits(&mut self, gateway: &str, game: &str, now: u64) -> bool {
        match self.find(gateway, game) {
            Some(sitting) if now.abs_diff(sitting.at) < AGAIN_SECS => false,
            Some(sitting) => {
                sitting.at = now;
                true
            }
            None => {
                self.add(gateway, game, now);
                true
            }
        }
    }

    /// The table refused this client: it speaks another protocol, and no
    /// waiting brings the seat back. Says whether that is new.
    pub fn refused(&mut self, gateway: &str, game: &str) -> bool {
        match self.find(gateway, game) {
            Some(sitting) if sitting.at != 0 => {
                sitting.at = 0;
                true
            }
            Some(_) => false,
            None => {
                self.add(gateway, game, 0);
                true
            }
        }
    }

    /// `game` is over. Says whether it was kept.
    pub fn over(&mut self, gateway: &str, game: &str) -> bool {
        let before = self.games.len();
        self.games
            .retain(|s| s.gateway != gateway || s.game != game);
        self.games.len() != before
    }

    /// What `gateway` says of this account's seats: `running` is every game
    /// that still has one. The others there are over, and one that is new here
    /// was begun on another device. Says whether anything changed.
    pub fn told(&mut self, gateway: &str, running: &[String], now: u64) -> bool {
        let before = self.games.len();
        self.games
            .retain(|s| s.gateway != gateway || running.contains(&s.game));
        let mut changed = self.games.len() != before;
        for game in running.iter().take(MOST) {
            if self.find(gateway, game).is_none() {
                self.add(gateway, game, now);
                changed = true;
            }
        }
        changed
    }

    /// Whether an update has to wait: there is a seat at a running game that
    /// installing it could cost. `keeps` says of a gateway that it would not
    /// ([`restart_keeps_a_networked_seat`]); a ranked match is never asked,
    /// since its gateway is Central's to choose.
    pub fn hold(&self, now: u64, keeps: impl Fn(&str) -> bool) -> bool {
        self.games
            .iter()
            .any(|s| s.holds(now) && (s.gateway == RANKED || !keeps(&s.gateway)))
    }
}

/// Whether starting again as the update `ready` brings this client back to a
/// networked table it has a seat at. An update does not say its protocol, but
/// a gateway that runs that very release does: the seat is kept only then, and
/// only while that is still this client's protocol, which is the table's. A
/// house game in this client resumes from its record and is not asked.
#[must_use]
pub fn restart_keeps_a_networked_seat(
    ready: &str,
    gateway: Option<&GatewayInfo>,
    ours: u32,
) -> bool {
    gateway.is_some_and(|info| {
        info.protocol_version == ours
            && !release_of(ready).is_empty()
            && release_of(&info.version) == release_of(ready)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const NOW: u64 = 1_760_000_000;
    const HERE: &str = "https://play.example.org";

    fn never(_: &str) -> bool {
        false
    }

    /// A restart at a networked table waits unless its gateway already runs
    /// the update and still speaks this client's protocol.
    #[test]
    fn a_restart_keeps_a_networked_seat_only_on_a_gateway_of_that_release() {
        let gateway = |version: &str, protocol: u32| {
            GatewayInfo::read(
                serde_json::json!({
                    "version": version,
                    "protocol_version": protocol,
                    "view_version": 113,
                })
                .to_string()
                .as_bytes(),
            )
        };
        let keeps = |ready: &str, version: &str, protocol: u32| {
            restart_keeps_a_networked_seat(ready, gateway(version, protocol).as_ref(), 4)
        };
        assert!(keeps("0.6.1", "0.6.1+build.9 (abcdef0123)", 4));
        assert!(keeps("v0.6.1", "0.6.1", 4));
        // The gateway has not restarted yet, or into another release.
        assert!(!keeps("0.6.1", "0.6.0", 4));
        assert!(!keeps("0.6.1", "0.5.7", 4));
        // It has, and speaks another protocol than the table.
        assert!(!keeps("0.6.1", "0.6.1", 5));
        assert!(!keeps("", "", 4));
        assert!(!restart_keeps_a_networked_seat("0.6.1", None, 4));
    }

    /// Quit or killed in the middle of a game: the seat is still there for
    /// the client that starts next, until the game is over.
    #[test]
    fn a_game_holds_an_update_until_it_is_over() {
        let mut games = Sittings::default();
        assert!(!games.hold(NOW, never));
        assert!(games.sits(HERE, "g", NOW));
        assert!(!games.sits(HERE, "g", NOW + 30), "nothing new to write");
        assert!(games.sits(HERE, "g", NOW + AGAIN_SECS));
        let mut again = Sittings::of_text(&games.to_text());
        assert_eq!(again, games);
        assert!(again.hold(NOW + 60, never));
        assert!(!again.hold(NOW + 60, |gateway| gateway == HERE));
        assert!(!again.over(HERE, "another"));
        assert!(again.over(HERE, "g"));
        assert!(!again.hold(NOW + 60, never));
    }

    #[test]
    fn a_seat_nobody_went_back_to_for_a_day_holds_nothing() {
        let mut games = Sittings::default();
        games.sits(HERE, "g", NOW);
        assert!(games.hold(NOW + HOLDS_SECS - 1, never));
        assert!(!games.hold(NOW + HOLDS_SECS, never));
        // Listed again it is no newer than it was.
        assert!(!games.told(HERE, &["g".into()], NOW + HOLDS_SECS));
        assert!(!games.hold(NOW + HOLDS_SECS, never));
        // Sat at again it is.
        assert!(games.sits(HERE, "g", NOW + HOLDS_SECS));
        assert!(games.hold(NOW + HOLDS_SECS, never));
        // A clock set back does not hold it for years.
        assert!(!games.hold(NOW - HOLDS_SECS, never));
    }

    /// What the gateway lists is what counts for its games, and says nothing
    /// about another's or about a ranked match.
    #[test]
    fn a_gateway_says_which_of_its_games_still_run() {
        let mut games = Sittings::default();
        games.sits(HERE, "g", NOW);
        games.sits("https://other.example.org", "o", NOW);
        games.sits(RANKED, "m", NOW);
        assert!(!games.told(HERE, &["g".into()], NOW));
        assert!(games.told(HERE, &["h".into()], NOW), "one over, one begun");
        assert!(games.told(HERE, &[], NOW));
        assert_eq!(games.games().len(), 2);
        assert!(games.told("https://other.example.org", &[], NOW));
        // A ranked match holds whatever its gateway runs.
        assert!(games.hold(NOW, |_| true));
        assert!(games.told(RANKED, &[], NOW));
        assert!(!games.hold(NOW, never));
    }

    /// A table that is already of another version than this client: the update
    /// is what may help, and waiting never does.
    #[test]
    fn a_table_that_refused_this_client_holds_nothing() {
        let mut games = Sittings::default();
        games.sits(HERE, "g", NOW);
        assert!(games.refused(HERE, "g"));
        assert!(!games.refused(HERE, "g"));
        assert!(!games.hold(NOW, never));
        assert!(!games.told(HERE, &["g".into()], NOW));
        assert!(!games.hold(NOW, never));
        assert!(games.refused(HERE, "never sat at"));
        assert!(!games.hold(NOW, never));
    }

    #[test]
    fn the_file_is_bounded_and_a_broken_one_holds_nothing() {
        assert_eq!(Sittings::of_text("{"), Sittings::default());
        let mut games = Sittings::default();
        let many: Vec<String> = (0..100).map(|n| n.to_string()).collect();
        games.told(HERE, &many, NOW);
        assert_eq!(games.games().len(), MOST);
        for n in 0..MOST as u64 {
            games.sits(RANKED, &n.to_string(), NOW + FORGOTTEN_SECS);
        }
        assert_eq!(games.games().len(), MOST);
        assert!(games.games().iter().all(|s| s.gateway == RANKED));
    }
}
