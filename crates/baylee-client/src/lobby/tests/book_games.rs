//! The games in the profile's book: that everything the page of replays did
//! can be done there, in a large window and on a phone.

#[allow(clippy::wildcard_imports)]
use super::*;

use super::front_keys::press_key;

use crate::lobby::replays::{Online, ReplaysPress};
use baylee_client_core::replay::library::{Outcome, ReplayPage, SourceFilter};
use bevy::window::PrimaryWindow;

const SIZES: [(f32, f32); 4] = [
    (1600.0, 960.0),
    (1000.0, 760.0),
    (844.0, 390.0),
    (915.0, 412.0),
];

/// Hosted games of this player, the newest first, every one with a record.
fn page(games: usize) -> ReplayPage {
    let day = |n: usize| {
        let (year, month, day) = (2026 - n / 336, 12 - n % 336 / 28, 28 - n % 28);
        format!("{year}-{month:02}-{day:02}")
    };
    let game = |n: usize| {
        serde_json::json!({
            "game": format!("game-{n}"),
            "started_at": format!("{}T18:31:02Z", day(n)),
            "ended_at": format!("{}T19:02:40Z", day(n)),
            "complete": true, "seat": 0, "turn": 9,
            "result": if n.is_multiple_of(2) { "won" } else { "lost" },
            "public": true, "check": "checked",
            "seats": [
                {"seat": 0, "who": "you", "name": "Wanderer", "colours": "G", "mine": true, "shared": true},
                {"seat": 1, "who": "player", "name": format!("Player{n}")}
            ]
        })
    };
    let games: Vec<_> = (0..games).map(game).collect();
    let total = games.len() + 1;
    serde_json::from_value(serde_json::json!({"games": games, "total": total})).expect("a page")
}

fn story(size: (f32, f32), games: usize) -> App {
    let mut app = headless();
    let mut window = Window::default();
    window.resolution.set(size.0, size.1);
    app.world_mut().spawn((window, PrimaryWindow));
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.replays.local_read = true;
        state.replays.online = Online::Read;
        state.replays.archived = Online::Read;
        state.replays.library.add_page("http://gw", 0, &page(games));
    }
    settle(&mut app);
    to_chapter(&mut app, Chapter::Games);
    app
}

fn over_the_leaves(app: &mut App) -> Vec<Press> {
    crate::lobby::profilebook::lay_the_filters_open(app.world_mut());
    looked_at(app);
    let mut all = presses(app);
    for _ in 0..40 {
        press_key(app, KeyCode::PageDown, Key::PageDown, &[]);
        looked_at(app);
        if !app.world().resource::<LobbyState>().reads(Chapter::Games) {
            break;
        }
        all.extend(presses(app));
    }
    all
}

/// Every control the page of replays had stands in the chapter, whatever the
/// window: nothing was lost with the page.
#[test]
fn everything_the_replays_page_did_is_done_in_the_book() {
    use ReplaysPress as R;
    for size in SIZES {
        let mut app = story(size, 1);
        let there = over_the_leaves(&mut app);
        for wanted in [
            R::Source(SourceFilter::All),
            R::Source(SourceFilter::House),
            R::Source(SourceFilter::Online),
            R::Source(SourceFilter::Archived),
            R::Result(Some(Outcome::Won)),
            R::Result(Some(Outcome::Lost)),
            R::Result(Some(Outcome::Draw)),
            R::Result(Some(Outcome::Unfinished)),
            R::CyclePlayers,
            R::CycleSort,
            R::Watch(0),
            R::Archive(0),
            R::Share(0, false),
            R::Older,
        ] {
            let wanted = Press::Replays(wanted);
            assert!(there.contains(&wanted), "{wanted:?} missing at {size:?}");
        }
        assert!(there.contains(&Press::Shared(SharedPress::Focus(Field::ReplaySearch))));
        assert!(
            there
                .iter()
                .any(|press| matches!(press, Press::Replays(R::WatchFrom(0, _)))),
            "the other seats at {size:?}"
        );
    }
}

/// An archived game is out of the list, and comes back from its own part of
/// it.
#[test]
fn an_archived_game_can_be_brought_back() {
    let mut app = story(SIZES[0], 2);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let source = state.replays.library.entries()[0].source.clone();
        state.replays.library.set_archived(&source, true);
    }
    app.update();
    let archived = ReplaysPress::Source(SourceFilter::Archived);
    press(&mut app, Press::Replays(archived));
    looked_at(&mut app);
    let there = presses(&mut app);
    assert!(
        there.contains(&Press::Replays(ReplaysPress::Unarchive(0))),
        "{there:?}"
    );
}

/// The page of games is read again between the moment it was written and a
/// press on it: the press goes to the game it was written for, and nowhere
/// once that is gone.
#[test]
fn a_press_on_a_game_means_the_one_it_was_written_for() {
    let archived = |app: &App| -> Vec<String> {
        let entries = app
            .world()
            .resource::<LobbyState>()
            .replays
            .library
            .entries();
        entries
            .iter()
            .filter(|entry| entry.archived)
            .map(game_id)
            .collect()
    };
    let kept = |app: &App| -> Vec<String> {
        let entries = app
            .world()
            .resource::<LobbyState>()
            .replays
            .library
            .entries();
        let kept = entries.iter().filter(|entry| entry.sharing == Some(false));
        kept.map(game_id).collect()
    };
    for gone in [false, true] {
        for press in [ReplaysPress::Archive(0), ReplaysPress::Share(0, false)] {
            let mut app = story(SIZES[0], 3);
            // Two pages lie open, and the right one tells of the first game.
            let target = press_target(&mut app, Press::Replays(press));
            {
                let mut state = app.world_mut().resource_mut::<LobbyState>();
                assert_eq!(game_id(&state.replays.library.entries()[0]), "game-0");
                // A later game came, or the first is no longer kept.
                let mut games = page(5);
                games.games.retain(|game| match game.game.as_str() {
                    "game-0" => !gone,
                    "game-4" => true,
                    _ => false,
                });
                for game in &mut games.games {
                    if game.game == "game-4" {
                        game.started_at = "2027-01-01T10:00:00Z".into();
                    }
                }
                state.replays.library.add_page("http://gw", 0, &games);
                assert_eq!(game_id(&state.replays.library.entries()[0]), "game-4");
            }
            tap(&mut app, target);
            looked_at(&mut app);
            let done: Vec<String> = archived(&app).into_iter().chain(kept(&app)).collect();
            if gone {
                assert!(done.is_empty(), "{press:?}: {done:?}");
            } else {
                assert_eq!(done, ["game-0"], "{press:?}");
            }
        }
    }
}

/// Pressed twice in a row, before anything was drawn anew: one game goes, and
/// what was asked for once stays so.
#[test]
fn a_second_press_on_a_game_changes_nothing_more() {
    let mut app = story(SIZES[0], 3);
    for press in [ReplaysPress::Share(0, false), ReplaysPress::Archive(0)] {
        let target = press_target(&mut app, Press::Replays(press));
        tap(&mut app, target);
        tap(&mut app, target);
        looked_at(&mut app);
        // And where it stood by now, once the page was written anew.
        let there = presses(&mut app).into_iter().find(|there| {
            matches!(there, Press::Replays(ReplaysPress::Archive(_)))
                && press == ReplaysPress::Archive(0)
        });
        if let Some(there) = there {
            let target = press_target(&mut app, there);
            app.world_mut()
                .resource_mut::<LobbyState>()
                .replays
                .press_again_at_once();
            tap(&mut app, target);
            looked_at(&mut app);
        }
        let state = app.world().resource::<LobbyState>();
        let entries = state.replays.library.entries();
        let of = |entry: &baylee_client_core::replay::library::Entry| {
            (game_id(entry), entry.sharing, entry.archived)
        };
        let first = entries.iter().map(of).find(|(id, ..)| id == "game-0");
        let archived = press == ReplaysPress::Archive(0);
        assert_eq!(first, Some(("game-0".into(), Some(false), archived)));
        assert!(
            entries.iter().map(of).all(|(id, shared, away)| {
                id == "game-0" || (shared, away) == (Some(true), false)
            })
        );
    }
}

fn game_id(entry: &baylee_client_core::replay::library::Entry) -> String {
    match &entry.source {
        baylee_client_core::replay::library::EntrySource::Hosted { game, .. } => game.clone(),
        baylee_client_core::replay::library::EntrySource::Local { file } => file.clone(),
    }
}

/// The page beside the list says how far a recorded game is known to play the
/// same, whichever of the three it is.
#[test]
fn a_recorded_game_says_whether_it_plays_the_same() {
    use baylee_client_core::replay::words::ReplayPhrase;
    for (check, says) in [
        ("exact", Phrase::ReplaysExact.text(Lang::En)),
        ("checked", ReplayPhrase::Checked.text(Lang::En)),
        ("unverified", ReplayPhrase::Unverified.text(Lang::En)),
    ] {
        let mut app = story(SIZES[0], 0);
        {
            let mut games = page(1);
            games.games[0].check = serde_json::from_value(check.into()).expect("a check");
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.replays.library.add_page("http://gw", 0, &games);
        }
        looked_at(&mut app);
        let said = labels(&mut app);
        assert!(
            said.iter().any(|line| line.contains(says)),
            "{check}: {said:?}"
        );
    }
}

/// Nobody has played yet: the page says so and leads to a game.
#[test]
fn a_story_without_a_game_leads_to_the_first() {
    let mut app = headless();
    let mut window = Window::default();
    window.resolution.set(1600.0, 960.0);
    app.world_mut().spawn((window, PrimaryWindow));
    stocked(&mut app);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.replays.local_read = true;
        state.replays.online = Online::Read;
    }
    settle(&mut app);
    to_chapter(&mut app, Chapter::Games);
    let there = presses(&mut app);
    assert!(there.contains(&Press::Replays(ReplaysPress::GoPlay)));
}

/// Games of today, yesterday and last month, against a person, the house and
/// somebody without a name, in a client of this language.
fn told_in(lang: Lang) -> std::collections::BTreeSet<String> {
    let now = i64::try_from(crate::lobby::parts::now_secs()).expect("a date");
    let game = |n: i64, (who, name): (&str, &str)| {
        let at = |more: i64| {
            let at = time::OffsetDateTime::from_unix_timestamp(now - n * 24 * 60 * 60 + more)
                .expect("a date");
            let (date, (hour, minute, second)) = (at.date(), at.to_hms());
            // As the gateway writes it.
            format!("{date}T{hour:02}:{minute:02}:{second:02}Z")
        };
        serde_json::json!({
            "game": format!("game-{n}"), "started_at": at(0), "ended_at": at(900),
            "complete": true, "seat": 0, "turn": 9, "result": "won",
            "public": true, "check": "checked",
            "seats": [
                {"seat": 0, "who": "you", "name": "Wanderer", "mine": true, "shared": true},
                {"seat": 1, "who": who, "name": name}
            ]
        })
    };
    let games = [
        game(0, ("player", "Mira")),
        game(1, ("house", "House AI")),
        game(33, ("former", "Former player")),
    ];
    let page = serde_json::json!({"games": games, "total": 9});
    let page = serde_json::from_value(page).expect("a page");
    let mut app = story(SIZES[0], 0);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        state.lobby.set_lang(lang);
        state.replays.library.add_page("http://gw", 0, &page);
    }
    looked_at(&mut app);
    let mut all = std::collections::BTreeSet::new();
    // Each game's own page as well.
    for _ in 0..3 {
        all.extend(labels(&mut app));
        press_key(&mut app, KeyCode::ArrowDown, Key::ArrowDown, &[]);
        looked_at(&mut app);
    }
    all.extend(read_through(&mut app, Chapter::Games));
    all
}

/// The words of the games are the reader's language's: the days, the months,
/// who sat there and what can be done.
#[test]
fn a_german_client_says_nothing_of_its_games_in_english() {
    let alike = said_alike(
        &told_in(Lang::En),
        &told_in(Lang::De),
        &[
            "Mira",
            "Gateway",
            "online",
            "Wanderer",
            "Decks",
            "Commander",
            "Standard",
            "Replays",
            "Lobby",
            "Baylee",
            "Online",
        ],
    );
    assert!(alike.is_empty(), "in both languages: {alike:?}");
}

/// What one reading of a large book costs. A measurement and no check: run it
/// by name with `--ignored --nocapture`.
#[test]
#[ignore = "a measurement"]
fn how_long_a_large_book_takes_to_read() {
    use crate::lobby::profilebook::{Listed, Told, read_once};
    let mut app = story(SIZES[0], 500);
    {
        let mut state = app.world_mut().resource_mut::<LobbyState>();
        let decks = (0..80).map(|n| DeckSummary {
            id: format!("d{n}"),
            name: format!("Deck number {n}"),
            cards: 60,
            ..Default::default()
        });
        state.lobby.apply(LobbyEvent::Decks(decks.collect()));
        let mut games = page(500);
        for (game, card) in games.games.iter_mut().zip((0_u32..).step_by(61)) {
            for seat in &mut game.seats {
                seat.commander = Some(card);
            }
        }
        state.replays.library.add_page("http://gw", 0, &games);
    }
    let game = |n: i32| baylee_client_core::lobby::profilebook::story::Game {
        day: 20_815 - i64::from(n),
        format: baylee_client_core::ranks::api::Format::Standard,
        season: "Season 1".into(),
        result: baylee_client_core::lobby::profilebook::story::Verdict::Won,
        delta: 10,
        elo: 1500 + n,
        opponent: baylee_client_core::lobby::profilebook::story::Opponent::Unnamed,
    };
    app.world_mut().resource_mut::<Told>().played = Some(Listed {
        games: (0..500).map(game).collect(),
        ..Listed::default()
    });
    looked_at(&mut app);
    for chapter in [Chapter::Overview, Chapter::Decks, Chapter::Games] {
        app.world_mut()
            .resource_mut::<LobbyState>()
            .read_book(chapter);
        looked_at(&mut app);
        let begun = std::time::Instant::now();
        for _ in 0..20 {
            read_once(app.world());
        }
        println!("{chapter:?}: {:?} a reading", begun.elapsed() / 20);
    }
}
