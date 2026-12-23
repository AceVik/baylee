//! The page of ban lists through the controls a player has: opened from the
//! deck check and from a table, searched, closed; and the deck row's mark.
//! What it says is client-core's `bans`; this is that the screen says it.

#[allow(clippy::wildcard_imports)] // this module's own vocabulary
use super::*;
use crate::lobby::bans::BansPress;
use baylee_cardtext::{BanChange, BanEntry, BanSource, BansBody, FormatBans};
use std::sync::Arc;

fn bans(press: BansPress) -> Press {
    Press::Shared(SharedPress::Bans(press))
}

/// Modern allows card 1 on trial, Legacy bans it.
fn lists() -> BansBody {
    let format = |key: &str, name: &str| FormatBans {
        key: key.into(),
        name: name.into(),
        source: BanSource {
            name: "The keeper".into(),
            url: format!("https://example.com/{key}"),
        },
        history_from: Some("2026-12-25".into()),
        ..FormatBans::default()
    };
    let elves = BanEntry {
        name: "Llanowar Elves".into(),
        index: Some(1),
        ..BanEntry::default()
    };
    BansBody {
        version: "v1".into(),
        formats: vec![
            FormatBans {
                trial: vec![BanEntry {
                    since: Some("2026-12-24".into()),
                    until: Some("2027-02-15".into()),
                    ..elves.clone()
                }],
                ..format("modern", "Modern")
            },
            FormatBans {
                banned: vec![
                    elves,
                    BanEntry {
                        name: "Forest".into(),
                        index: Some(2),
                        ..BanEntry::default()
                    },
                ],
                ..format("legacy", "Legacy")
            },
        ],
        changes: vec![BanChange {
            format: "modern".into(),
            name: "Llanowar Elves".into(),
            index: Some(1),
            was: "banned".into(),
            now: "trial".into(),
            until: Some("2027-02-15".into()),
            seen: "2026-12-25".into(),
            ..BanChange::default()
        }],
    }
}

fn steps(app: &mut App, change: impl FnOnce(&mut LobbyState)) {
    change(&mut app.world_mut().resource_mut::<LobbyState>());
    for _ in 0..3 {
        app.update();
    }
}

fn read(app: &mut App, body: Option<BansBody>) {
    steps(app, |state| {
        state.lobby.apply(LobbyEvent::Bans(body.map(Arc::new)));
    });
}

/// The builder open on a deck of `format` holding card 1.
fn builder(format: &str) -> App {
    let mut app = headless();
    stocked(&mut app);
    sized(&mut app, 1400.0);
    steps(&mut app, |state| {
        state.build = crate::buildui::BuildUi::opened();
        state.lobby.build_deck();
        state.lobby.builder_mut().add(0, Zone::Main);
        state.lobby.builder_mut().set_format(format);
    });
    app
}

/// The page's link stands in the deck check.
fn open_page(app: &mut App) {
    press(app, Press::Build(BuildPress::OpenCheck));
    press(app, bans(BansPress::Open));
}

fn says(app: &mut App, words: &str) -> bool {
    labels(app).iter().any(|label| label.contains(words))
}

fn escape(app: &mut App) {
    app.world_mut()
        .resource_mut::<ButtonInput<KeyCode>>()
        .press(KeyCode::Escape);
    app.world_mut()
        .resource_mut::<Messages<KeyboardInput>>()
        .write(pressed(KeyCode::Escape, Key::Escape));
    app.update();
    let mut codes = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
    codes.release(KeyCode::Escape);
    codes.clear();
    app.update();
}

#[test]
fn the_page_opens_from_the_deck_check_at_the_decks_format_and_gives_it_back() {
    let mut app = builder("legacy");
    open_page(&mut app);
    read(&mut app, Some(lists()));
    assert!(!app.world().resource::<LobbyState>().build.check_sheet);
    assert!(says(&mut app, "No change since 25 Dec 2026"));
    assert!(says(&mut app, "example.com"));

    // Another format, with its change; the row shows the card it names.
    press(&mut app, bans(BansPress::Format(0)));
    app.update();
    assert!(says(
        &mut app,
        "Llanowar Elves is allowed on trial until 15 Feb 2027"
    ));
    let shown = app
        .world_mut()
        .query::<&HoverCard>()
        .iter(app.world())
        .filter(|card| card.index == Some(1))
        .count();
    assert!(shown >= 2, "the change and the card: {shown}");

    press(&mut app, bans(BansPress::Source));
    assert_eq!(
        crate::lobby::source::take_opened_urls_for_test(&app),
        ["https://example.com/modern"]
    );

    press(&mut app, bans(BansPress::Close));
    let state = app.world().resource::<LobbyState>();
    assert!(!state.lobby.bans_open());
    assert!(state.build.check_sheet, "the check stands again");
}

/// Typing goes into the page's search and not into the builder's under it;
/// Esc clears the search first and closes the page then.
#[test]
fn the_page_takes_the_keys_while_it_is_open() {
    let mut app = builder("legacy");
    read(&mut app, Some(lists()));
    open_page(&mut app);
    app.update();
    assert!(says(&mut app, "BANNED · 2"));
    for ch in "fore".chars() {
        app.world_mut()
            .resource_mut::<Messages<KeyboardInput>>()
            .write(typed(ch));
        app.update();
    }
    app.update();
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.field(Field::BanSearch), "fore");
    assert!(says(&mut app, "BANNED · 1"));

    escape(&mut app);
    let state = app.world().resource::<LobbyState>();
    assert_eq!(state.lobby.field(Field::BanSearch), "");
    assert!(state.lobby.bans_open());
    escape(&mut app);
    let state = app.world().resource::<LobbyState>();
    assert!(!state.lobby.bans_open());
    assert_eq!(state.lobby.screen(), &Screen::Build, "and nothing else");
}

/// A sheet drawn anew every frame takes no click: a builder that writes the
/// lobby again and again must leave the page's nodes alone.
#[test]
fn the_page_over_the_builder_is_not_redrawn_for_nothing() {
    let mut app = builder("legacy");
    read(&mut app, Some(lists()));
    open_page(&mut app);
    app.update();
    let before = app.world().resource::<UiRebuilds>().total;
    for _ in 0..3 {
        // Borrowed for writing, as such a builder system does.
        steps(&mut app, |_| {});
    }
    assert_eq!(app.world().resource::<UiRebuilds>().total, before);
}

#[test]
fn a_gateway_that_does_not_answer_is_said_and_asked_again() {
    let mut app = builder("legacy");
    open_page(&mut app);
    read(&mut app, None);
    assert!(says(&mut app, "could not be loaded"));
    assert!(presses(&mut app).contains(&bans(BansPress::Again)));
    // Lists once read outlive a question that failed.
    read(&mut app, Some(lists()));
    read(&mut app, None);
    assert!(says(&mut app, "BANNED · 2"));
}

#[test]
fn a_deck_row_says_why_its_card_is_marked() {
    let mut app = builder("modern");
    assert!(!says(&mut app, "On trial"));
    read(&mut app, Some(lists()));
    assert!(says(&mut app, "On trial"));
    let hints: Vec<String> = app
        .world_mut()
        .query::<&HoverHint>()
        .iter(app.world())
        .map(|hint| hint.0.clone())
        .collect();
    let want = "Modern · On trial · since 24 Dec 2026 · until 15 Feb 2027 · Source: The keeper";
    assert!(hints.iter().any(|hint| hint == want), "{hints:?}");
}
