//! The games in the profile's book: that everything the page of replays did
//! can be done there, in a large window and on a phone.

#[allow(clippy::wildcard_imports)]
use super::*;

use super::front_keys::press_key;

use crate::lobby::replays::{Online, ReplaysPress};
use baylee_client_core::replay::library::{Outcome, ReplayPage, SourceFilter};
use bevy::window::PrimaryWindow;

const SIZES: [(f32, f32); 3] = [(1600.0, 960.0), (1000.0, 760.0), (844.0, 390.0)];

/// Hosted games of this player, the newest first, every one with a record.
fn page(games: usize) -> ReplayPage {
    let game = |n: usize| {
        serde_json::json!({
            "game": format!("game-{n}"),
            "started_at": format!("2026-{:02}-{:02}T18:31:02Z", 12 - n / 28, 28 - n % 28),
            "ended_at": format!("2026-{:02}-{:02}T19:02:40Z", 12 - n / 28, 28 - n % 28),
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
    // On a phone what cuts the list down is folded away first.
    if let Some(word) = crate::lobby::profilebook::word_for_the_filters(app.world_mut()) {
        tap(app, word);
        looked_at(app);
    }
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
            R::Share(0),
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
