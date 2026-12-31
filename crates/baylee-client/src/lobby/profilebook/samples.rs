//! Books laid out by hand: for the tests, and for pictures through the
//! harness's `/seed {"profile":"own"}`.

use super::facts::{Best, Deck, DeckRating, Facts, Machines, Person, Played, Tally, Whose};
use baylee_client_core::awards::{Awards, Medal, MedalKind};
use baylee_client_core::challenges::api::Tier;
use baylee_client_core::deckled::Led;
use baylee_client_core::i18n::Lang;
use baylee_client_core::lobby::shelf::DeckArt;
use baylee_client_core::ranks::Profile;
use baylee_client_core::ranks::api::{
    Award, AwardKind, Format, League, Rank, Record, Season, Standing, Track,
};

mod chapters;
#[cfg(feature = "dev-control")]
mod public;

const fn rank(league: League, division: u8) -> Rank {
    Rank {
        league,
        division: if division == 0 { None } else { Some(division) },
        champion_place: None,
    }
}

fn season(n: u8, ends: Option<i64>) -> Season {
    Season {
        id: [n; 16],
        name: format!("S{n}"),
        starts: 1_760_000_000 + i64::from(n) * 7_776_000,
        ends,
    }
}

fn standing(
    format: Format,
    track: Track,
    rank: Rank,
    elo: i32,
    wins: u32,
    losses: u32,
) -> Standing {
    let draws = wins / 24;
    let games = wins + losses + draws;
    Standing {
        career: Record {
            games: games * 3,
            wins: wins * 3,
            losses: losses * 3,
            draws: draws * 3,
        },
        placement_games: u8::try_from(games.min(10)).unwrap_or(10),
        format,
        track,
        deck: (track == Track::Deck).then_some([7; 32]),
        elo,
        games,
        wins,
        losses,
        draws,
        rank,
    }
}

fn profile() -> Profile {
    use AwardKind::{Peak, SeasonFinish};
    use Format::{Commander, Highlander, Standard};
    let honour = |kind, format, track, n, rank| Award {
        kind,
        format,
        track,
        season: [n; 16],
        rank,
    };
    Profile {
        account: uuid::Uuid::from_u128(0x0195_8c3a_6c00_7000_8000_0000_0000_0001).into_bytes(),
        season: season(4, None),
        formats: vec![
            standing(Standard, Track::Player, rank(League::Gold, 2), 1712, 48, 31),
            standing(
                Commander,
                Track::Player,
                rank(League::Silver, 1),
                1604,
                17,
                12,
            ),
            standing(
                Highlander,
                Track::Player,
                rank(League::Unranked, 0),
                1500,
                3,
                1,
            ),
            standing(
                Standard,
                Track::Deck,
                rank(League::Platinum, 3),
                1836,
                31,
                17,
            ),
            standing(Commander, Track::Deck, rank(League::Silver, 1), 1611, 12, 9),
        ],
        awards: vec![
            honour(Peak, Standard, Track::Player, 3, rank(League::Platinum, 4)),
            honour(
                SeasonFinish,
                Standard,
                Track::Player,
                3,
                rank(League::Gold, 1),
            ),
            honour(
                SeasonFinish,
                Standard,
                Track::Deck,
                3,
                rank(League::Gold, 1),
            ),
            honour(Peak, Commander, Track::Player, 2, rank(League::Silver, 2)),
            honour(
                SeasonFinish,
                Standard,
                Track::Player,
                2,
                rank(League::Silver, 3),
            ),
        ],
        ai: None,
    }
}

fn medals(all: &[(MedalKind, u64, Option<Tier>, Option<u64>)]) -> Vec<Medal> {
    all.iter()
        .map(|&(kind, count, tier, next)| Medal {
            kind,
            count,
            tier,
            next,
        })
        .collect()
}

fn awards(of: Option<&Profile>, medals: Vec<Medal>) -> Awards {
    Awards {
        season: of.map(|p| p.season.clone()),
        best_rank: of.and_then(Profile::best),
        standings: of.map_or_default(|p| p.formats.clone()),
        distinctions: of.map_or_default(|p| p.awards.clone()),
        medals,
    }
}

/// Every medal, in Central's own order.
fn collected() -> Vec<Medal> {
    use MedalKind as K;
    medals(&[
        (K::Weekly, 12, Some(Tier::Gold), Some(26)),
        (K::FirstTry, 24, Some(Tier::Gold), Some(75)),
        (K::Daily, 61, Some(Tier::Silver), Some(100)),
        (K::Regular, 9, Some(Tier::Bronze), Some(30)),
        (K::Tactician, 2, None, Some(5)),
        (K::EchoesVictories, 140, Some(Tier::Platinum), Some(400)),
        (K::EchoesAscents, 11, Some(Tier::Silver), Some(25)),
        (K::EchoesUnbroken, 0, None, Some(1)),
        (K::TowerPathfinder, 8, Some(Tier::Bronze), Some(25)),
        (K::TowerSummit, 1, Some(Tier::Bronze), Some(5)),
        (K::TowerUnbroken, 0, None, Some(1)),
        (K::Advent, 1, Some(Tier::Bronze), Some(2)),
        (K::BugHunter, 7, None, None),
        (K::Recruiter, 1, Some(Tier::Bronze), Some(3)),
    ])
}

fn untouched() -> Vec<Medal> {
    use MedalKind as K;
    medals(&[
        (K::Daily, 0, None, Some(7)),
        (K::Weekly, 0, None, Some(1)),
        (K::Tactician, 0, None, Some(5)),
        (K::FirstTry, 0, None, Some(3)),
        (K::Regular, 0, None, Some(7)),
        (K::EchoesVictories, 0, None, Some(10)),
        (K::EchoesAscents, 0, None, Some(1)),
        (K::EchoesUnbroken, 0, None, Some(1)),
        (K::TowerPathfinder, 0, None, Some(5)),
        (K::TowerSummit, 0, None, Some(1)),
        (K::TowerUnbroken, 0, None, Some(1)),
        (K::Advent, 0, None, Some(1)),
        (K::Recruiter, 0, None, Some(1)),
    ])
}

fn art(id: &str, artist: &str) -> DeckArt {
    let (a, b) = (&id[..1], &id[1..2]);
    DeckArt {
        url: format!("https://cards.scryfall.io/art_crop/front/{a}/{b}/{id}.jpg"),
        artist: artist.to_owned(),
    }
}

fn shelf() -> Vec<Deck> {
    let deck = |at: usize, name: &str, format: &str, cards, identity: &str| Deck {
        index: Some(at),
        name: name.to_owned(),
        format: format.to_owned(),
        size: Led::of_total(cards, usize::from(format == "Commander")),
        identity: identity.to_owned(),
        ..Deck::default()
    };
    let rated = |rank, elo, placement_games| {
        Some(DeckRating {
            rank,
            elo,
            placement_games,
            record: None,
        })
    };
    let played = |games, wins| {
        Some(Tally {
            games,
            wins,
            streak: Some(4),
        })
    };
    vec![
        Deck {
            art: Some(art(
                "276f5cee-a501-4658-bd4d-7a044bf1ccbc",
                "Magali Villeneuve",
            )),
            rating: rated(rank(League::Platinum, 3), 1836, 10),
            played: played(49, 31),
            ..deck(0, "Elves of the Glade", "Standard", 60, "G")
        },
        Deck {
            art: Some(art(
                "705b4d97-2f50-47f7-9053-d748f4337553",
                "Jason Rainville",
            )),
            rating: rated(rank(League::Silver, 1), 1611, 10),
            played: played(22, 12),
            ..deck(1, "What the river gives back", "Commander", 100, "UBG")
        },
        Deck {
            art: Some(art(
                "d6bfa227-4309-40ed-952c-279595eab17e",
                "Gabor Szikszai",
            )),
            played: played(6, 2),
            ..deck(2, "Quick feet", "Standard", 60, "R")
        },
        deck(
            3,
            "First sketch of a very long deck name",
            "Highlander",
            100,
            "WU",
        ),
    ]
}

/// The owner's book, with something in every line of it.
pub(crate) fn own() -> Facts {
    let page = profile();
    let mut elo = 1560;
    let games = (0..34_i32)
        .map(|n| {
            let won = (n * 7 + 3) % 5 > 1;
            let delta = if won { 14 + n % 5 } else { -(12 + n % 4) };
            elo += delta;
            Played {
                day: None,
                format: if n % 6 == 5 {
                    Format::Commander
                } else {
                    Format::Standard
                },
                won: (n != 20).then_some(won),
                elo,
                delta,
            }
        })
        .collect();
    Facts {
        whose: Whose::Own,
        library: Vec::new(),
        switches: std::collections::BTreeMap::new(),
        connected: true,
        handle: "Wanderer#0042".into(),
        name: "Wanderer".into(),
        tag: Some("#0042".into()),
        since: Some((2025, time::Month::March)),
        person: Person {
            closed: false,
            public: super::facts::Public::default(),
            unawarded: false,
            key: "Wanderer#0042".into(),
            awards: Some(awards(Some(&page), collected())),
            profile: Some(page.clone()),
            reading: false,
            failed: false,
        },
        tally: Some(Tally {
            games: 212,
            wins: 121,
            streak: Some(9),
        }),
        games,
        best: Best {
            elo: Some(1764),
            gain: Some(27),
        },
        machines: Some(Machines {
            wins: 14,
            games: 23,
            beaten: vec!["Mistral-01".into(), "Haiku-Hoch".into(), "Zephyr-03".into()],
        }),
        pins: page.awards.iter().take(3).cloned().collect(),
        shelf: chapters::shelf(&shelf(), Lang::En),
        story: chapters::story(Whose::Own, 34, Lang::En),
        aside: false,
        decks: shelf(),
        next: Some(0),
        waits: Some("Your draft waits".into()),
        back: Some("Return".into()),
        news: None,
        format: None,
        seasons: vec![
            season(3, Some(1_793_000_000)),
            season(2, Some(1_785_000_000)),
            season(1, Some(1_777_000_000)),
        ],
        season: None,
        position: Some(27),
    }
}

/// The owner of eighty decks and two hundred games.
pub(crate) fn veteran() -> Facts {
    let decks = chapters::many(&shelf(), 80);
    Facts {
        shelf: chapters::shelf(&decks, Lang::En),
        story: chapters::story(Whose::Own, 200, Lang::En),
        decks,
        ..own()
    }
}

/// The house's decks in the same book.
pub(crate) fn templates() -> Facts {
    let mut facts = own();
    chapters::of_the_house(&mut facts.shelf);
    facts
}

/// The folders and tags, and a deck being filed under them.
pub(crate) fn filed() -> Facts {
    let mut facts = own();
    chapters::file(&mut facts.shelf);
    facts
}

/// Somebody else's: only what a visitor may see.
pub(crate) fn visitor() -> Facts {
    let page = profile();
    let decks = page
        .formats
        .iter()
        .filter(|s| s.track == Track::Deck)
        .map(|s| Deck {
            name: baylee_client_core::ranks::format_name(
                s.format,
                baylee_client_core::i18n::Lang::En,
            )
            .to_owned(),
            rating: Some(DeckRating {
                rank: s.rank,
                elo: s.elo,
                placement_games: s.placement_games,
                record: Some(Record {
                    games: s.games,
                    wins: s.wins,
                    losses: s.losses,
                    draws: s.draws,
                }),
            }),
            ..Deck::default()
        })
        .collect();
    Facts {
        whose: Whose::Other,
        connected: true,
        handle: "Mira#1f07".into(),
        name: "Mira".into(),
        tag: Some("#1f07".into()),
        since: Some((2026, time::Month::August)),
        person: Person {
            key: "Mira#1f07".into(),
            awards: Some(awards(Some(&page), collected())),
            profile: Some(page),
            ..Person::default()
        },
        decks,
        story: chapters::story(Whose::Other, 25, Lang::En),
        seasons: vec![
            season(3, Some(1_793_000_000)),
            season(2, Some(1_785_000_000)),
        ],
        ..Facts::default()
    }
}

/// A visitor's, whose owner shows neither awards nor games.
pub(crate) fn unshown() -> Facts {
    let mut facts = visitor();
    facts.person.awards = None;
    facts.person.unawarded = true;
    facts.story = super::facts::Story {
        told: true,
        closed: true,
        ..super::facts::Story::default()
    };
    facts
}

/// A visitor's that Central refuses altogether.
pub(crate) fn refused() -> Facts {
    Facts {
        whose: Whose::Other,
        connected: true,
        handle: "Mira#1f07".into(),
        name: "Mira".into(),
        tag: Some("#1f07".into()),
        person: Person {
            key: "Mira#1f07".into(),
            closed: true,
            ..Person::default()
        },
        ..Facts::default()
    }
}

/// A house's artificial player under a name, as a visitor reads its book.
pub(crate) fn artificial(name: &str) -> Facts {
    let mut facts = visitor();
    facts.name = name.into();
    facts.tag = Some("#0001".into());
    facts.handle = format!("{name}#0001");
    if let Some(page) = facts.person.profile.as_mut() {
        page.ai = Some(baylee_client_core::ranks::api::ai::AiBadge {
            kind: baylee_client_core::ranks::api::ai::AiKind::House,
            label: "Haus-KI \u{b7} Expert".into(),
        });
    }
    facts
}

/// Somebody who has just begun.
pub(crate) fn newcomer() -> Facts {
    let page = Profile {
        account: uuid::Uuid::from_u128(0x01b5_0000_0000_7000_8000_0000_0000_0001).into_bytes(),
        season: season(4, None),
        formats: vec![],
        awards: vec![],
        ai: None,
    };
    let decks: Vec<Deck> = shelf()
        .into_iter()
        .skip(3)
        .map(|d| Deck {
            index: Some(0),
            ..d
        })
        .collect();
    Facts {
        whose: Whose::Own,
        connected: true,
        shelf: chapters::shelf(&decks, Lang::En),
        story: chapters::story(Whose::Own, 0, Lang::En),
        handle: "Newly#0007".into(),
        name: "Newly".into(),
        tag: Some("#0007".into()),
        since: Some((2026, time::Month::December)),
        person: Person {
            key: "Newly#0007".into(),
            awards: Some(awards(None, untouched())),
            profile: Some(page),
            ..Person::default()
        },
        decks,
        next: Some(0),
        ..Facts::default()
    }
}

/// Nobody's: a guest at a gateway, or somebody without one.
pub(crate) fn nobody(connected: bool) -> Facts {
    let decks: Vec<Deck> = shelf()
        .into_iter()
        .take(1)
        .map(|deck| Deck {
            rating: None,
            ..deck
        })
        .collect();
    Facts {
        whose: Whose::Nobody,
        connected,
        shelf: chapters::shelf(&decks, Lang::En),
        story: chapters::story(Whose::Own, if connected { 3 } else { 0 }, Lang::En),
        name: "Guest".into(),
        tag: (!connected).then(|| "not connected".into()),
        decks,
        next: Some(0),
        ..Facts::default()
    }
}

/// Says what waits, the decks and the games in the words of this language, as
/// the lobby would.
#[cfg(feature = "dev-control")]
pub(crate) fn speak(facts: &mut Facts, lang: Lang) {
    if !facts.person.public.covers.is_empty() {
        facts.decks = super::facts::published(&facts.person.public, lang);
    }
    let decks: Vec<Deck> = facts.shelf.decks.iter().map(|s| s.deck.clone()).collect();
    let was = std::mem::replace(&mut facts.shelf, chapters::shelf(&decks, lang));
    if was.house {
        chapters::of_the_house(&mut facts.shelf);
    }
    if was.collections.is_some() {
        chapters::file(&mut facts.shelf);
    }
    if facts.story.told {
        facts.story = chapters::story(facts.whose, facts.story.total, lang);
    }
    if facts.waits.is_some() {
        facts.waits = Some(baylee_client_core::lobby::home::News::Table.text(lang));
        facts.back = Some(
            baylee_client_core::i18n::Phrase::ShellReturn
                .text(lang)
                .into(),
        );
    }
    if facts.whose == Whose::Nobody && !facts.connected {
        facts.tag = Some(
            baylee_client_core::i18n::Phrase::HomeNotConnected
                .text(lang)
                .into(),
        );
    }
}

/// The book of this name.
#[cfg(feature = "dev-control")]
pub(crate) fn named(name: &str) -> Option<Facts> {
    Some(match name {
        "own" => own(),
        "many" => veteran(),
        "house" => templates(),
        "filed" => filed(),
        "visitor" => public::book("Juniper", 6, 9),
        "visitor-one" => public::book("Birke", 1, 1),
        "visitor-none" => public::book("Mistral", 0, 0),
        "visitor-de" => public::book("WaldläuferinVomAbendstern", 6, 40),
        "visitor-ru" => public::book("НинаИзЗачарованногоЛеса", 6, 40),
        "visitor-ja" => public::book("夜明け", 1, 9),
        "visitor-loading" => public::pending(false),
        "visitor-failed" => public::pending(true),
        "visitor-waiting" => public::waiting(false),
        "visitor-unavailable" => public::waiting(true),
        "unshown" => unshown(),
        "refused" => refused(),
        "new" => newcomer(),
        "guest" => nobody(true),
        "offline" => nobody(false),
        "ai" => artificial("Mistral-01"),
        "ai-long" => artificial("TheGreatWandererOfTheNorthernMountains01"),
        _ => return None,
    })
}
