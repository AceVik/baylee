//! Public leaves. There is deliberately no library key, private snapshot,
//! local record or seat permission in this model.
use baylee_protocol::player_replays::{PlayerReplay, PlayerReplays};
use central_api::book::{PlayerDecks, PlayerSeasons};
use central_api::ranked::{Id, Rank, Season, Standing};
use uuid::Uuid;

/// One season with play.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct SeasonPage {
    /// Central's title and dates.
    pub season: Season,
    /// Played ladders, strongest first.
    pub formats: Vec<Finish>,
    /// Rated versions, joined to covers only for the current season.
    pub decks: Vec<Standing>,
}

/// One player's results in a single format.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Finish {
    /// The standing at the season boundary or today.
    pub player: Standing,
    /// An actual board position, when known.
    pub place: Option<u32>,
    /// The size of that board, when known.
    pub players: Option<u32>,
    /// Highest rank Central retained for this season.
    pub best: Option<Rank>,
}

impl Finish {
    /// A badge below Champion does not tell us a numbered place.
    #[must_use]
    pub fn place(&self, include_peak: bool) -> Option<u32> {
        let current = self
            .place
            .or_else(|| self.player.rank.champion_place.map(u32::from));
        if include_peak {
            current
                .into_iter()
                .chain(self.best.and_then(|r| r.champion_place).map(u32::from))
                .min()
        } else {
            current
        }
    }
}

/// Keep an unplayed current season out, even when it would be the first.
#[must_use]
pub fn seasons(answer: PlayerSeasons, current: Id) -> Vec<SeasonPage> {
    let mut pages = Vec::new();
    for played in answer.seasons {
        let mut formats = Vec::new();
        let mut decks = Vec::new();
        for row in played.formats.into_iter().filter(|f| f.player.games > 0) {
            if played.season.id == current {
                decks.extend(row.decks.into_iter().map(|d| d.standing));
            }
            formats.push(Finish {
                place: row.place,
                players: row.players,
                best: row.best,
                player: row.player,
            });
        }
        formats.sort_by_key(|f| std::cmp::Reverse((f.player.rank.league, f.player.elo)));
        if !formats.is_empty() {
            pages.push(SeasonPage {
                season: played.season,
                formats,
                decks,
            });
        }
    }
    pages.sort_by_key(|p| (p.season.id != current, std::cmp::Reverse(p.season.starts)));
    pages
}

/// Everything printed on a visitor's deck cover.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cover {
    /// Public board key, never the owner's fingerprint.
    pub deck: Option<[u8; 32]>,
    /// Owner's title.
    pub name: String,
    /// Format key.
    pub format: String,
    /// Colour identity in mana order.
    pub identity: String,
    /// Commander printings, or the chosen printing where there is no commander.
    pub prints: Vec<String>,
    /// UTC day, absent when unknown.
    pub last_played: Option<u32>,
}

impl Cover {
    /// No match by name, format alone or an absent key.
    #[must_use]
    pub fn standing<'a>(&self, pages: &'a [SeasonPage]) -> Option<&'a Standing> {
        let key = self.deck?;
        pages
            .iter()
            .flat_map(|s| &s.decks)
            .find(|s| s.deck == Some(key) && s.format.as_str() == self.format)
    }
}

/// Discard an extra illustration on a deck that names commanders.
#[must_use]
pub fn covers(answer: PlayerDecks) -> Vec<Cover> {
    answer
        .covers
        .into_iter()
        .map(|entry| {
            let c = entry.cover;
            Cover {
                deck: entry.deck,
                name: c.name,
                format: c.format,
                identity: "WUBRG"
                    .chars()
                    .enumerate()
                    .filter_map(|(i, ch)| (c.colours & (1 << i) != 0).then_some(ch))
                    .collect(),
                prints: if c.commanders.is_empty() {
                    c.printing.into_iter().collect()
                } else {
                    c.commanders
                },
                last_played: c.last_played,
            }
        })
        .collect()
}

/// A cursor can advance without revealing a game. Limit automatic reads
/// without losing the cursor for the reader's next deliberate press.
#[derive(Default, Debug)]
pub struct Batch {
    /// A page assembled across the gateway's visibility filters.
    pub page: PlayerReplays,
    empty: u8,
}

impl Batch {
    /// Append one response. Returns the cursor to follow immediately, if any.
    pub fn append(&mut self, answer: PlayerReplays, wanted: usize) -> Option<Uuid> {
        let before = self.page.games.len();
        append_unique(&mut self.page.games, answer.games);
        self.empty = if before == self.page.games.len() && self.page.next.is_some() {
            self.empty.saturating_add(1)
        } else {
            0
        };
        self.page.next = answer.next;
        if self.empty >= 5 || self.page.games.len() >= wanted {
            return None;
        }
        self.page.next.as_deref()?.parse().ok()
    }
}

/// An overlapping page must never duplicate a row.
pub fn append_unique(rows: &mut Vec<PlayerReplay>, games: Vec<PlayerReplay>) {
    for game in games {
        if !rows.iter().any(|g| g.game == game.game) {
            rows.push(game);
        }
    }
}

/// Whether an open book must yield to the decision at the table.
#[must_use]
pub fn urgent(answering: bool, milliseconds: Option<u64>) -> bool {
    answering && milliseconds.is_some_and(|t| t <= 10_000)
}

#[cfg(test)]
mod tests {
    use super::super::Chapter;
    use super::*;
    use central_api::book::{PlayedSeason, SeasonDeck, SeasonFormat};
    use central_api::ranked::{Format, League, Rank, Track};

    fn played(id: u8, games: u32) -> PlayedSeason {
        let player = Standing {
            career: central_api::ranked::Record::default(),
            placement_games: 1,
            format: Format::Standard,
            track: Track::Player,
            deck: None,
            elo: 1500,
            games,
            wins: games,
            losses: 0,
            draws: 0,
            rank: Rank {
                league: League::Unranked,
                division: None,
                champion_place: None,
            },
        };
        let deck = Standing {
            track: Track::Deck,
            deck: Some([id; 32]),
            ..player.clone()
        };
        PlayedSeason {
            season: Season {
                id: [id; 16],
                name: format!("S{id}"),
                starts: i64::from(id),
                ends: None,
            },
            formats: vec![SeasonFormat {
                player,
                place: None,
                players: None,
                best: None,
                decks: vec![SeasonDeck {
                    standing: deck,
                    cover: None,
                }],
            }],
        }
    }

    #[test]
    fn only_played_seasons_and_current_exact_deck_records() {
        let pages = seasons(
            PlayerSeasons {
                display_name: "Juniper".into(),
                tag: 12,
                seasons: vec![played(3, 0), played(1, 2), played(4, 1), played(2, 1)],
            },
            [2; 16],
        );
        assert_eq!(
            pages.iter().map(|p| p.season.starts).collect::<Vec<_>>(),
            [2, 4, 1]
        );
        assert!(
            pages
                .iter()
                .all(|p| p.formats[0].place.is_none() && p.formats[0].players.is_none())
        );
        let mut finish = pages[1].formats[0].clone();
        assert_eq!(finish.place(true), None);
        finish.best = Some(Rank {
            champion_place: Some(5),
            ..finish.player.rank
        });
        assert_eq!(finish.place(false), None);
        assert_eq!(finish.place(true), Some(5));
        let mut cover = Cover {
            deck: Some([2; 32]),
            name: "Wood".into(),
            format: "standard".into(),
            identity: "G".into(),
            prints: vec![],
            last_played: None,
        };
        assert!(cover.standing(&pages).is_some());
        cover.format = "commander".into();
        assert!(cover.standing(&pages).is_none());
        cover.format = "standard".into();
        cover.deck = Some([4; 32]);
        assert!(cover.standing(&pages).is_none());
        cover.deck = None;
        assert!(cover.standing(&pages).is_none());
    }
    #[test]
    fn a_cover_shows_the_commanders_or_the_chosen_print() {
        use central_api::book::{Cover as Picture, PublishedCover};
        let cover = |commanders| PublishedCover {
            deck: None,
            cover: Picture {
                name: "Meadow".into(),
                format: "commander".into(),
                colours: 19,
                commanders,
                printing: Some("picture".into()),
                last_played: None,
            },
        };
        let shelf = covers(PlayerDecks {
            display_name: "Mistral".into(),
            tag: 1,
            covers: vec![cover(vec!["first".into(), "second".into()]), cover(vec![])],
        });
        assert_eq!(shelf[0].prints, ["first", "second"]);
        assert_eq!(shelf[1].prints, ["picture"]);
        assert_eq!(shelf[1].identity, "WUG");
        assert!(shelf[1].last_played.is_none());
    }

    #[test]
    fn visitor_order_does_not_depend_on_answers() {
        assert_eq!(
            Chapter::tabs(false),
            [
                Chapter::Overview,
                Chapter::Ranked,
                Chapter::Decks,
                Chapter::Awards,
                Chapter::Games
            ]
        );
    }
    #[test]
    fn the_clock_only_closes_for_our_own_last_ten_seconds() {
        assert!(urgent(true, Some(10_000)));
        assert!(urgent(true, Some(0)));
        assert!(!urgent(false, Some(9_000)));
        assert!(!urgent(true, None));
        assert!(!urgent(true, Some(10_001)));
    }
    #[test]
    fn a_short_page_after_an_empty_page_still_fills_the_spread() {
        use baylee_protocol::player_replays::{ReplayKind, ReplayResult};
        let mut batch = Batch::default();
        let mut answer = PlayerReplays {
            next: Some(Uuid::from_u128(2).to_string()),
            games: vec![],
        };
        assert!(batch.append(answer.clone(), 2).is_some());
        answer.games.push(PlayerReplay {
            game: Uuid::from_u128(1).to_string(),
            day: "2026-12-30".into(),
            format: None,
            kind: ReplayKind::Room,
            game_type: "Duel".into(),
            modes: vec![],
            seat: 0,
            result: ReplayResult::Draw,
            elo_change: None,
            seats: vec![],
            watchable: false,
        });
        assert!(batch.append(answer.clone(), 2).is_some());
        assert!(batch.append(answer.clone(), 2).is_some());
        answer.games[0].game = Uuid::from_u128(3).to_string();
        assert!(batch.append(answer, 2).is_none());
        assert_eq!(batch.page.games.len(), 2);
    }
    #[test]
    fn five_followups_without_a_row_then_keep_the_cursor() {
        let mut batch = Batch::default();
        for i in 1..=6 {
            let id = Uuid::from_u128(i);
            let page = PlayerReplays {
                games: vec![],
                next: Some(id.to_string()),
            };
            assert_eq!(batch.append(page, 25), (i <= 5).then_some(id));
            assert_eq!(batch.page.next, Some(id.to_string()));
        }
    }
}
