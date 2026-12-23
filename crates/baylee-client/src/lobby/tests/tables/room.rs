//! The waiting room while its news arrives: what a missing card catalog says
//! and where, and a press that a warning comes between.
#[allow(clippy::wildcard_imports)]
use super::*;
use crate::ui_button::testing;
use baylee_cardtext::{DeckWarning, Problem};
use bevy::picking::pointer::{PointerAction, PointerId};

/// The gateway's next word on the seats.
fn news(app: &mut App, change: impl FnOnce(&mut Vec<GameSeat>)) {
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    let mut games = state.lobby.games().to_vec();
    change(&mut games[0].seats);
    state.lobby.apply(LobbyEvent::Games(GameListing::of(games)));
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
    news(&mut app, |seats| {
        seats[1] = GameSeat {
            seat: 1,
            ..GameSeat::default()
        };
    });
    app.world_mut().resource_mut::<LobbyState>().menu = Some(ShellMenu::SeatAi(1));
    app.update();
    app.update();
    app
}

fn seated(app: &App) -> bool {
    app.world().resource::<LobbyState>().menu.is_none()
}

/// The page is drawn anew when a warning arrives. One press on a house
/// player's name seats them, wherever in the press that falls.
#[test]
fn a_warning_that_arrives_during_a_press_takes_nothing_from_it() {
    let down = PointerAction::Press(PointerButton::Primary);
    let up = PointerAction::Release(PointerButton::Primary);
    let warn = |app: &mut App| {
        let old = press_target(app, STEADY);
        news(app, |seats| warned(&mut seats[0], Vec::new()));
        app.update();
        let new = press_target(app, STEADY);
        assert_ne!(old, new, "the menu was drawn anew");
        new
    };

    // Between the button's going down and its coming up.
    let mut app = choosing();
    let entry = press_target(&mut app, STEADY);
    testing::frame(&mut app, PointerId::Mouse, Some(entry), &[down]);
    let again = warn(&mut app);
    testing::frame(&mut app, PointerId::Mouse, Some(again), &[up]);
    assert!(seated(&app), "down, news, up");

    // Just before a press that is over within one frame.
    let mut app = choosing();
    let entry = press_target(&mut app, STEADY);
    testing::frame(&mut app, PointerId::Mouse, Some(entry), &[]);
    let again = warn(&mut app);
    testing::frame(&mut app, PointerId::Mouse, Some(again), &[down, up]);
    assert!(seated(&app), "news, down and up");

    // And without any news: the pointer arrives and presses in one frame.
    let mut app = choosing();
    let entry = press_target(&mut app, STEADY);
    testing::frame(&mut app, PointerId::Mouse, Some(entry), &[down, up]);
    assert!(seated(&app), "arrives, down and up");
}
