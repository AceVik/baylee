//! Visitors for the isolated gallery, through the same joins as live replies.
use super::super::facts::{Status, published};
use super::{Facts, Lang, Track, awards, collected, profile, season, visitor};
use baylee_account::player_replays::{
    PlayerReplay, PlayerReplaySeat, ReplayKind, ReplayParticipant, ReplayResult,
};
use baylee_client_core::lobby::profilebook::visit::{Cover, Finish, SeasonPage};

pub(super) fn book(name: &str, count: u8, decks: usize) -> Facts {
    let mut facts = visitor();
    facts.name = name.into();
    facts.handle = format!("{name}#0017");
    facts.tag = Some("#0017".into());
    facts.person.key.clone_from(&facts.handle);
    let mut page = profile();
    let quarter = |n| {
        let mut s = season(n, None);
        // Midnight UTC at each quarter boundary, July 2025 to January 2027.
        let quarters = [
            1_751_328_000,
            1_759_276_800,
            1_767_225_600,
            1_775_001_600,
            1_782_864_000,
            1_790_812_800,
            1_798_761_600,
        ];
        let index = 5usize.saturating_sub(usize::from(count.max(1) - n));
        s.starts = quarters[index];
        s.ends = Some(quarters[index + 1]);
        s
    };
    page.season = quarter(count.max(1));
    let mut medals = collected();
    if count == 0 {
        page.formats.clear();
        page.awards.clear();
        medals.clear();
    } else if count == 1 && decks == 1 {
        page.formats.retain(|s| s.format == super::Format::Standard);
        page.awards.clear();
        medals.truncate(1);
    }
    facts.person.awards = Some(awards(Some(&page), medals));
    let public = &mut facts.person.public;
    public.reader = Some("Laurel#0334".into());
    public.seasons = (1..=count)
        .rev()
        .map(|n| {
            let current = n == count;
            let mut formats = Vec::new();
            let mut rated = Vec::new();
            for mut s in page.formats.clone() {
                if s.track == Track::Deck {
                    rated.push(s);
                    continue;
                }
                s.elo -= 19 * i32::from(count - n);
                formats.push(Finish {
                    best: None,
                    place: (current && s.placement_games >= 10).then_some(12 + s.losses),
                    players: current.then_some(329),
                    player: s,
                });
            }
            SeasonPage {
                season: quarter(n),
                formats,
                decks: rated,
            }
        })
        .collect();
    facts.seasons = public
        .seasons
        .iter()
        .skip(1)
        .map(|p| p.season.clone())
        .collect();
    public.covers = covers(decks);
    facts.decks = published(public, Lang::En);
    if count > 0 {
        facts.games = super::own().games;
        for standing in page.formats.iter().filter(|s| s.track == Track::Player) {
            let mut end = standing.elo;
            for (i, game) in facts
                .games
                .iter_mut()
                .rev()
                .filter(|g| g.format == standing.format)
                .enumerate()
            {
                game.elo = end;
                if i == 0 {
                    game.delta = -14;
                    game.won = Some(false);
                }
                end -= game.delta;
            }
        }
        for (i, game) in facts.games.iter_mut().enumerate() {
            game.day = Some(20_727 + i64::try_from(i).unwrap_or_default() * 2);
        }
    }
    facts.person.profile = Some(page);
    public.games.games = games(&facts.handle, count);
    if count <= 1 {
        public.games.games.truncate(usize::from(count));
    }
    facts
}

fn covers(decks: usize) -> Vec<Cover> {
    (0..decks)
        .map(|i| {
            let commander = decks > 1 && i % 3 != 1;
            let title = [
                "Mistral",
                "Sommerwald",
                "Abendrot",
                "Am Fluss",
                "Nebelmeer",
                "Wintergarten",
                "Frühlicht",
                "Sonnenwende",
                "Sturm",
            ][i % 9];
            Cover {
                name: if i < 9 {
                    title.into()
                } else {
                    format!("{title} {}", 1 + i / 9)
                },
                format: if commander { "commander" } else { "standard" }.into(),
                identity: if commander { "UBG" } else { "G" }.into(),
                deck: (i < 2).then_some([7; 32]),
                prints: vec![
                    match i % 4 {
                        0 if commander => "705b4d97-2f50-47f7-9053-d748f4337553",
                        2 => "01958c3a-6c00-7000-8000-000000000003",
                        3 => "01958c3a-6c00-7000-8000-000000000004",
                        _ => "276f5cee-a501-4658-bd4d-7a044bf1ccbc",
                    }
                    .to_owned(),
                ],
                last_played: Some(20_810 - u32::try_from(i).unwrap_or_default()),
            }
        })
        .collect()
}

fn games(handle: &str, count: u8) -> Vec<PlayerReplay> {
    (0..22)
        .map(|i| {
            let ranked = i % 3 != 1 && count > 0;
            let names = if ranked {
                vec![Some(handle), Some("Laurel#0334")]
            } else {
                vec![
                    Some(handle),
                    Some("Нина#0981"),
                    None,
                    Some(if i == 1 {
                        "星空#0422"
                    } else {
                        "夜明け#0302"
                    }),
                ]
            };
            PlayerReplay {
                game: uuid::Uuid::from_u128(0x0195_8c3a_6c00_7000_8000_0000_0000_0001 + i)
                    .to_string(),
                day: format!("2026-{:02}-{:02}", 12 - i / 7, 29 - i % 7),
                format: Some(if ranked { "standard" } else { "commander" }.into()),
                kind: if ranked {
                    ReplayKind::Ranked
                } else {
                    ReplayKind::Room
                },
                game_type: if ranked { "Duel" } else { "FreeForAll" }.into(),
                modes: if ranked {
                    vec![]
                } else {
                    vec!["planechase".into()]
                },
                seat: 0,
                result: if i % 3 == 2 {
                    ReplayResult::Lost
                } else {
                    ReplayResult::Won
                },
                elo_change: ranked.then_some(if i % 3 == 2 { -14 } else { 16 }),
                seats: names
                    .into_iter()
                    .map(|name| PlayerReplaySeat {
                        who: ReplayParticipant::Player,
                        name: name.map(str::to_owned),
                    })
                    .collect(),
                watchable: i % 4 != 3,
            }
        })
        .collect()
}

pub(super) fn waiting(failed: bool) -> Facts {
    let mut facts = book("Juniper", 0, 0);
    let status = if failed {
        Status::Failed
    } else {
        Status::Reading
    };
    facts.person.profile = None;
    facts.person.awards = None;
    facts.person.failed = failed;
    facts.person.reading = !failed;
    let public = &mut facts.person.public;
    public.awards = status;
    public.history = status;
    public.ranks = status;
    public.decks = status;
    facts
}

pub(super) fn pending(failed: bool) -> Facts {
    let mut facts = book("Juniper", 6, 0);
    facts.person.public.decks = if failed {
        Status::Failed
    } else {
        Status::Reading
    };
    facts
}
