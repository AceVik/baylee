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
    page.season = season(count.max(1), None);
    if count == 0 {
        page.formats.clear();
        page.awards.clear();
    }
    facts.person.awards = Some(awards(Some(&page), collected()));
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
                season: season(n, (!current).then_some(season(n + 1, None).starts)),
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
    public.covers = (0..decks)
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
                deck: Some([7; 32]),
                prints: vec![
                    if commander {
                        "705b4d97-2f50-47f7-9053-d748f4337553"
                    } else {
                        "276f5cee-a501-4658-bd4d-7a044bf1ccbc"
                    }
                    .to_owned(),
                ],
                last_played: Some(20_810 - u32::try_from(i).unwrap_or_default()),
            }
        })
        .collect();
    facts.decks = published(public, Lang::En);
    if count > 0 {
        facts.games = super::own().games;
    }
    facts.person.profile = Some(page);
    public.games.games = games(&facts.handle, count);
    facts
}

fn games(handle: &str, count: u8) -> Vec<PlayerReplay> {
    (0..22)
        .map(|i| {
            let ranked = i % 3 != 1 && count > 0;
            let names = if ranked {
                vec![Some(handle), Some("Laurel#0334")]
            } else {
                vec![Some(handle), Some("Нина#0981"), None, Some("夜明け#0302")]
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

pub(super) fn pending(failed: bool) -> Facts {
    let mut facts = book("Juniper", 6, 0);
    facts.person.public.decks = if failed {
        Status::Failed
    } else {
        Status::Reading
    };
    facts
}
