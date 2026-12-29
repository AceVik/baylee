//! Owner's season archive and verified position in each league. Public IDs
//! and the exact published deck version must match. Never estimate from Elo.
use super::{Format, Id, Inbox, Profile, Track, central, delivered, model};
use baylee_account::ranked::{
    Cursor, League, Request, Response, Season, Standing, ai::BoardPlayers,
};
use std::sync::{Mutex, mpsc};

const PAGE_LIMIT: usize = 12;

#[derive(Clone, Copy)]
enum Read {
    Seasons(Option<Id>),
    Profile(Id),
    Board(usize, Scan),
}

#[derive(Clone, Copy)]
struct Scan {
    format: Format,
    track: Track,
    league: League,
    account: Id,
    deck: Option<[u8; 32]>,
    season: Id,
    offset: usize,
    pages: usize,
    after: Option<Cursor>,
}

impl Scan {
    fn new(profile: &Profile, row: &Standing) -> Self {
        Self {
            format: row.format,
            track: row.track,
            league: row.rank.league,
            account: profile.account,
            deck: row.deck,
            season: profile.season.id,
            offset: 0,
            pages: 0,
            after: None,
        }
    }

    fn matches(self, row: &baylee_account::ranked::Row) -> bool {
        row.account == self.account
            && row.standing.format == self.format
            && row.standing.track == self.track
            && row.standing.rank.league == self.league
            && row.standing.deck == self.deck
    }
}

impl Read {
    fn request(self) -> Request {
        match self {
            Self::Seasons(before) => Request::Seasons { before },
            Self::Profile(id) => Request::OwnProfile { season: Some(id) },
            Self::Board(_, scan) => Request::Board {
                format: scan.format,
                track: scan.track,
                league: scan.league,
                season: Some(scan.season),
                division: None,
                after: scan.after,
                players: BoardPlayers::Everyone,
            },
        }
    }
}

#[derive(Default)]
pub(crate) struct Archive {
    pub seasons: Vec<Season>,
    pub selected: Option<Id>,
    current: Option<Id>,
    older: Option<Profile>,
    pending: Option<(Read, Inbox<Option<Response>>)>,
    pub failed: bool,
    listed: bool,
    more: Option<Id>,
    lookup: Option<(Id, Format, u64)>,
    scans: [Option<Scan>; 2],
    pub positions: [Option<usize>; 2],
}

impl Archive {
    pub fn select(&mut self, season: Option<Id>) {
        self.selected = season;
        self.older = None;
        self.lookup = None;
        self.positions = [None; 2];
        self.scans = [None; 2];
        self.failed = false;
    }

    pub fn profile<'a>(&'a self, current: &'a Profile) -> Option<&'a Profile> {
        match self.selected {
            None => Some(current),
            Some(id) => self.older.as_ref().filter(|p| p.season.id == id),
        }
    }

    pub fn reading(&self) -> bool {
        !self.failed
            && (!self.listed || self.lookup.is_none() || self.scans.iter().any(Option::is_some))
    }

    pub fn reset_board(&mut self) {
        self.lookup = None;
        self.scans = [None; 2];
        self.positions = [None; 2];
    }

    fn start(&mut self, task: Read, owner: &central::Handle) -> bool {
        let (tx, rx) = mpsc::sync_channel(1);
        if !owner.submit(async move |account| {
            let _ = tx.send(account.ranked(task.request()).await.ok());
        }) {
            self.failed = true;
            return true;
        }
        self.pending = Some((task, Mutex::new(rx)));
        false
    }

    pub fn tick(
        &mut self,
        owner: &central::Handle,
        current: &Profile,
        format: Format,
        version: u64,
    ) -> bool {
        if self.current != Some(current.season.id) {
            // A season can close while the game stays open. Let the server
            // supply its end time and detach any replies for the old board.
            *self = Self {
                current: Some(current.season.id),
                ..Self::default()
            };
        }
        if let Some((task, inbox)) = &mut self.pending {
            let Some(answer) = delivered(inbox, || None) else {
                return false;
            };
            let task = *task;
            let previous = self.positions;
            self.pending = None;
            self.accept(task, answer, current, format);
            // Rebuilding the sheet on every leaderboard page would tear down
            // a pressed chart column before its pointer was released.
            return !matches!(task, Read::Board(..))
                || previous != self.positions
                || !self.reading();
        }
        if self.failed {
            return false;
        }
        if !self.listed {
            return self.start(Read::Seasons(self.more), owner);
        }
        if let Some(id) = self.selected
            && self.older.is_none()
        {
            return self.start(Read::Profile(id), owner);
        }
        let Some(profile) = self.profile(current) else {
            return false;
        };
        let key = (profile.season.id, format, version);
        if self.lookup != Some(key) {
            let mut scans = [None; 2];
            for (slot, track) in [Track::Player, Track::Deck].into_iter().enumerate() {
                if let Some(row) = profile.formats.iter().find(|row| {
                    row.format == format
                        && row.track == track
                        && row.rank.league != League::Unranked
                        && (row.track == Track::Player || row.deck.is_some())
                }) {
                    scans[slot] = Some(Scan::new(profile, row));
                }
            }
            self.scans = scans;
            self.positions = [None; 2];
            self.lookup = Some(key);
            return true;
        }
        for i in 0..2 {
            if let Some(scan) = self.scans[i] {
                return self.start(Read::Board(i, scan), owner);
            }
        }
        false
    }

    fn accept(&mut self, task: Read, answer: Option<Response>, current: &Profile, format: Format) {
        match (task, answer) {
            (Read::Seasons(before), Some(Response::Seasons { items, next })) => {
                let prior = self.seasons.len();
                for s in items {
                    if s.starts < current.season.starts
                        && s.name.len() <= 256
                        && !s.name.chars().any(char::is_control)
                        && !self.seasons.iter().any(|old| old.id == s.id)
                        && self.seasons.len() < 64
                    {
                        self.seasons.push(s);
                    }
                }
                self.seasons.sort_by_key(|s| std::cmp::Reverse(s.starts));
                self.listed = next.is_none()
                    || next == before
                    || self.seasons.len() >= 64
                    || (before.is_some() && self.seasons.len() == prior);
                self.more = next;
            }
            (Read::Profile(id), answer) if self.selected == Some(id) => {
                self.older = answer
                    .and_then(|r| Profile::accept(&model::account_key(current.account), r))
                    .filter(|p| p.season.id == id);
                self.failed = self.older.is_none();
            }
            (Read::Board(slot, scan), answer)
                if scan.format == format
                    && self.scans[slot].is_some()
                    && self.profile(current).is_some_and(|p| {
                        p.season.id == scan.season && p.account == scan.account
                    }) =>
            {
                self.scans[slot] = None;
                let Some(Response::Board {
                    season,
                    entries,
                    next,
                }) = answer
                else {
                    self.failed = true;
                    return;
                };
                if season.id != scan.season {
                    self.failed = true;
                    return;
                }
                if let Some(index) = entries.iter().position(|row| scan.matches(row)) {
                    self.positions[slot] = Some(scan.offset + index + 1);
                } else if next.is_some()
                    && next != scan.after
                    && !entries.is_empty()
                    && scan.pages + 1 < PAGE_LIMIT
                {
                    self.scans[slot] = Some(Scan {
                        after: next,
                        offset: scan.offset + entries.len(),
                        pages: scan.pages + 1,
                        ..scan
                    });
                }
            }
            (Read::Seasons(_), _) => self.failed = true,
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use baylee_account::ranked::{Rank, Record, Row};

    fn profile() -> Profile {
        Profile {
            account: [1; 16],
            season: Season {
                id: [2; 16],
                name: "S2".into(),
                starts: 123,
                ends: None,
            },
            formats: vec![Standing {
                format: Format::Standard,
                track: Track::Deck,
                deck: Some([3; 32]),
                elo: 1500,
                games: 12,
                wins: 8,
                losses: 4,
                draws: 0,
                placement_games: 10,
                career: Record::default(),
                rank: Rank {
                    league: League::Silver,
                    division: Some(2),
                    champion_place: None,
                },
            }],
            awards: vec![],
            ai: None,
        }
    }

    #[test]
    fn position_requires_account_and_exact_published_version_across_pages() {
        let p = profile();
        let scan = Scan {
            offset: 20,
            ..Scan::new(&p, &p.formats[0])
        };
        let mut archive = Archive {
            scans: [None, Some(scan)],
            ..Archive::default()
        };
        let row = |account, deck| Row {
            account,
            name: None,
            tag: None,
            ai: None,
            standing: Standing {
                deck,
                ..p.formats[0].clone()
            },
        };
        let answer = Response::Board {
            season: p.season.clone(),
            entries: vec![
                row([9; 16], scan.deck),
                row(p.account, Some([4; 32])),
                row(p.account, scan.deck),
            ],
            next: None,
        };
        archive.accept(Read::Board(1, scan), Some(answer), &p, scan.format);
        assert_eq!(archive.positions, [None, Some(23)]);
    }

    #[test]
    fn a_late_board_does_not_replace_another_seasons_result() {
        let p = profile();
        let scan = Scan::new(&p, &p.formats[0]);
        let mut archive = Archive {
            scans: [None, Some(scan)],
            ..Archive::default()
        };
        archive.select(Some([9; 16]));
        archive.accept(Read::Board(1, scan), None, &p, scan.format);
        assert!(archive.profile(&p).is_none());
        assert!(!archive.failed);
        assert_eq!(archive.positions, [None, None]);
        archive.select(None);
        assert_eq!(archive.profile(&p).map(|p| p.season.id), Some(p.season.id));
    }
}
