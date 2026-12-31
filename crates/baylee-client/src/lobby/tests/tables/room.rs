//! The waiting room while its news arrives: what a missing card catalog says
//! and where, and a press that a warning comes between.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::ui_button::testing;
use baylee_cardtext::{DeckWarning, Problem};
use bevy::picking::pointer::{PointerAction, PointerId};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

/// The gateway's next word on the seats.
fn news(app: &mut App, change: impl FnOnce(&mut Vec<GameSeat>)) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let mut games = state.lobby.games().to_vec();
    change(&mut games[0].seats);
    state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
}

#[test]
fn a_taken_chair_with_no_public_name_has_a_caption() {
    let mut app = llm_deck_room(false, true);
    news(&mut app, |seats| {
        seats[1] = GameSeat {
            seat: 1,
            taken: true,
            ..Default::default()
        };
    });
    app.update();
    app.update();
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    assert!(labels(&mut app).contains(&Phrase::SeatNumbered.fill(lang, &["2"])));
}

#[test]
fn editing_an_open_room_explains_why_a_seat_cannot_be_removed() {
    let mut app = llm_deck_room(false, true);
    news(&mut app, |seats| {
        seats.push(GameSeat {
            seat: 2,
            taken: true,
            ..Default::default()
        });
    });
    app.update();
    press(&mut app, Press::Room(RoomPress::EditRules));
    app.update();
    let lang = app.world().resource::<LobbyState>().lobby.lang();
    let controls = presses(&mut app);
    assert!(!controls.contains(&Press::Play(PlayPress::Players(2))));
    assert!(controls.contains(&Press::Play(PlayPress::Players(3))));
    assert!(
        labels(&mut app)
            .iter()
            .any(|label| label == Phrase::SeatsOccupied.text(lang))
    );
}

fn warned(seat: &mut GameSeat, problems: Vec<Problem>) {
    seat.deck = "Visitor".into();
    seat.deck_warning = Some(DeckWarning {
        format: "commander".into(),
        problems,
        unchecked: true,
        catalog_missing: true,
        ..DeckWarning::default()
    });
}

/// It holds for every deck of the format, so it is said once in the rules,
/// and a deck is marked for its own reasons alone.
#[test]
fn a_missing_catalog_is_said_once_and_marks_no_deck() {
    let mut app = llm_deck_room(false, true);
    let drawn = |app: &mut App, own: Vec<Problem>| {
        news(app, |seats| {
            warned(&mut seats[0], Vec::new());
            warned(&mut seats[1], own);
        });
        app.update();
        app.update();
        let said = labels(app);
        let count = |phrase: Phrase| {
            let text = phrase.text(Lang::En);
            said.iter().filter(|line| line.contains(text)).count()
        };
        let tabs = presses(app)
            .iter()
            .filter(|press| matches!(press, Press::Room(RoomPress::DeckReasons(_))))
            .count();
        // The rules' own tooltip says it in full; so does a marked deck.
        (
            count(Phrase::RoomRulesPartly),
            tabs,
            count(Phrase::RoomDeckNoCatalog),
        )
    };
    assert_eq!(drawn(&mut app, Vec::new()), (1, 0, 1));
    assert_eq!(
        drawn(&mut app, vec![Problem::Leaders { have: 0 }]),
        (1, 1, 2)
    );
}

const STEADY: Press = Press::Room(RoomPress::SeatAiOpen(0, 1, "steady"));

/// The host's room with one open chair, whose menu of house players is up.
fn choosing() -> App {
    let mut app = llm_deck_room(false, true);
    // What the report sheet's observer of every click asks for.
    app.insert_resource(crate::settings::ClientSettings::default());
    testing::install(&mut app);
    testing::at_pointer(&mut app, STEADY);
    news(&mut app, |seats| {
        seats[1] = GameSeat {
            seat: 1,
            ..GameSeat::default()
        };
    });
    let seated = Arc::new(AtomicUsize::new(0));
    app.insert_resource(Asked(seated.clone()));
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.server = Some(Box::new(move |request| {
        if matches!(request, LobbyRequest::SetSeat { seat: 1, ref ai, .. } if ai.as_deref() == Some("steady"))
        {
            seated.fetch_add(1, Ordering::Relaxed);
        }
        LobbyEvent::Failed("the test has no gateway".into())
    }));
    state.menu = Some(ShellMenu::SeatAi(1));
    app.update();
    stand(&mut app);
    app
}

#[derive(Resource)]
struct Asked(Arc<AtomicUsize>);

/// The house players the room was asked to seat so far.
fn asked(app: &App) -> usize {
    app.world().resource::<Asked>().0.load(Ordering::Relaxed)
}

/// The page is drawn anew when a warning arrives. One press on a house
/// player's name seats them, wherever in the press that falls: before it,
/// in the frame it begins, in one of its own or in the frame it ends.
#[test]
fn a_warning_that_arrives_during_a_press_takes_nothing_from_it() {
    let down = PointerAction::Press(PointerButton::Primary);
    let up = PointerAction::Release(PointerButton::Primary);
    let warn = |app: &mut App| {
        news(app, |seats| warned(&mut seats[0], Vec::new()));
    };
    let drawn_anew = |app: &mut App, old: Entity| {
        let new = press_target(app, STEADY);
        assert_ne!(old, new, "the menu was drawn anew");
        new
    };
    for id in [PointerId::Mouse, PointerId::Touch(1)] {
        // In a frame between the button's going down and its coming up.
        let mut app = choosing();
        let entry = press_target(&mut app, STEADY);
        testing::frame(&mut app, id, Some(entry), &[down]);
        warn(&mut app);
        app.update();
        let again = drawn_anew(&mut app, entry);
        testing::frame(&mut app, id, Some(again), &[up]);
        assert_eq!(asked(&app), 1, "{id:?}: down, news, up");

        // In the very frame it goes down in, and up in the next.
        let mut app = choosing();
        let entry = press_target(&mut app, STEADY);
        warn(&mut app);
        testing::frame(&mut app, id, Some(entry), &[down]);
        let again = drawn_anew(&mut app, entry);
        testing::frame(&mut app, id, Some(again), &[up]);
        assert_eq!(asked(&app), 1, "{id:?}: news with down, up");

        // In the frame it comes up in.
        let mut app = choosing();
        let entry = press_target(&mut app, STEADY);
        testing::frame(&mut app, id, Some(entry), &[down]);
        warn(&mut app);
        testing::frame(&mut app, id, Some(entry), &[up]);
        app.update();
        assert_eq!(asked(&app), 1, "{id:?}: down, news with up");

        // Just before a press that is over within one frame.
        let mut app = choosing();
        let entry = press_target(&mut app, STEADY);
        testing::frame(&mut app, id, Some(entry), &[]);
        warn(&mut app);
        app.update();
        let again = drawn_anew(&mut app, entry);
        testing::frame(&mut app, id, Some(again), &[down, up]);
        assert_eq!(asked(&app), 1, "{id:?}: news, down and up");

        // And without any news: the pointer arrives and presses in one frame.
        let mut app = choosing();
        let entry = press_target(&mut app, STEADY);
        testing::frame(&mut app, id, Some(entry), &[down, up]);
        assert_eq!(asked(&app), 1, "{id:?}: arrives, down and up");
    }
}

/// The button goes down on an entry, the page is drawn anew, and it comes up
/// beside the menu: nobody is seated, and the menu still stands. Bevy sends
/// that release to the entry that is gone.
#[test]
fn a_press_taken_back_beside_a_redrawn_menu_leaves_it_open() {
    let mut app = choosing();
    let entry = press_target(&mut app, STEADY);
    let down = PointerAction::Press(PointerButton::Primary);
    testing::frame(&mut app, PointerId::Mouse, Some(entry), &[down]);
    news(&mut app, |seats| warned(&mut seats[0], Vec::new()));
    app.update();
    assert_ne!(press_target(&mut app, STEADY), entry);
    // The hover of the last frame is still the entry that was pressed.
    let up = PointerAction::Release(PointerButton::Primary);
    testing::frame(&mut app, PointerId::Mouse, None, &[up]);
    assert_eq!(asked(&app), 0);
    assert!(
        app.world().resource::<LobbyState>().menu.is_some(),
        "a click on nothing that stands closed the menu"
    );
}
