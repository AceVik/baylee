//! Whole drafts against the house, through the controls the page draws: once
//! by the keyboard, once by a finger, once over a line that breaks.
use super::*;
use crate::lobby::tests::front_keys::{focused, press_key};
use bevy::input::keyboard::Key;

/// A signed-in lobby in front of a pretended gateway.
fn with_a_gateway() -> (App, Pod) {
    let pod = Pod::default();
    let mut app = desk_at(Some(&pod));
    // The list of sets and the first reading.
    for _ in 0..4 {
        app.update();
    }
    (app, pod)
}

pub(super) fn enter(app: &mut App) {
    press_key(app, KeyCode::Enter, Key::Enter, &[]);
}

fn arrow(app: &mut App, code: KeyCode, key: Key) {
    press_key(app, code, key, &[]);
}

fn phase_of(app: &App) -> Option<DraftPhase> {
    lobby(app).draft.view().map(|view| view.phase)
}

/// Tab to the control `id` of the page.
pub(super) fn tab_to(app: &mut App, id: &str) {
    for _ in 0..40 {
        if focused(app).is_some_and(|stop| stop.id == id) {
            return;
        }
        press_key(app, KeyCode::Tab, Key::Tab, &[]);
    }
    panic!("Tab never reached {id}, it stands on {:?}", focused(app));
}

#[test]
fn a_whole_draft_is_played_by_the_keyboard() {
    let (mut app, pod) = with_a_gateway();
    tab_to(&mut app, "sets");
    enter(&mut app);
    assert!(
        lobby(&app).draft.chosen_set().is_some(),
        "Enter chose a set"
    );
    tab_to(&mut app, "seats");
    arrow(&mut app, KeyCode::ArrowLeft, Key::ArrowLeft);
    enter(&mut app);
    tab_to(&mut app, "create");
    enter(&mut app);
    tab_to(&mut app, "start");
    enter(&mut app);
    assert_eq!(phase_of(&app), Some(DraftPhase::Picking));

    let mut picks = 0;
    while phase_of(&app) == Some(DraftPhase::Picking) {
        let stop = focused(&app).expect("the ring stands on the new pack");
        assert_eq!((stop.id, stop.item), ("pack", 0), "pick {picks}");
        assert_eq!(lobby(&app).draft.card, None, "nothing is chosen yet");
        let last = lobby(&app).draft.picking().unwrap().pack.len() == 1;
        if last {
            enter(&mut app);
        } else {
            arrow(&mut app, KeyCode::ArrowRight, Key::ArrowRight);
            assert_eq!(lobby(&app).draft.card, Some(1), "an arrow chooses");
        }
        enter(&mut app);
        picks += 1;
        assert!(picks < 100, "the draft goes on");
    }
    assert_eq!(phase_of(&app), Some(DraftPhase::Building));
    let sent = acts(&pod);
    assert_eq!(sent.len(), picks, "one pick was sent for each pack");

    assert!(super::super::builds(lobby(&app)));
    press(&mut app, Press::Build(BuildPress::SaveDeck));
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    app.update();
    assert_eq!(phase_of(&app), Some(DraftPhase::Complete));
    assert!(
        !super::super::builds(lobby(&app)),
        "back on the draft's page"
    );

    let mut rounds = 0;
    while !lobby(&app).draft.data.current.as_ref().unwrap().done {
        tab_to(&mut app, "play");
        enter(&mut app);
        rounds += 1;
        assert!(rounds < 10);
    }
    // The arrow went from eight seats to six.
    assert_eq!(rounds, 5);
    assert!(presses(&mut app).contains(&Press::Draft(Action::Save)));
    assert!(said(&mut app).contains("W won · L lost · D drawn"));

    // Nothing is forfeited by leaving a draft that is over.
    press(&mut app, Press::Draft(Action::Ask(Ask::Leave)));
    let asked = said(&mut app);
    assert!(asked.contains("The draft is over."), "{asked}");
    assert!(!asked.contains("forfeit"), "{asked}");
    press(&mut app, Press::Shared(SharedPress::ConfirmDestructive));
    app.update();
    assert!(lobby(&app).draft.data.current.is_none());
}

/// A finger's draft: a tap chooses, the second tap or the button takes.
#[test]
fn a_whole_draft_is_played_by_touch() {
    let (mut app, pod) = with_a_gateway();
    app.insert_resource(crate::shellkit::size::PinnedInput(
        crate::shellkit::InputClass::Touch,
    ));
    crate::lobby::tests::sized(&mut app, 420.);
    app.update();
    press(&mut app, Press::Draft(Action::Tab(Tab::Baylee)));
    press(&mut app, Press::Draft(Action::AllSets));
    assert!(lobby(&app).draft.sheet().is_some(), "the set's sheet is up");
    press(&mut app, Press::Draft(Action::Seats(2)));
    press(&mut app, Press::Draft(Action::Create));
    app.update();
    press(&mut app, Press::Draft(Action::Start));
    app.update();
    let mut picks = 0;
    while let Some((round, pick)) = lobby(&app)
        .draft
        .picking()
        .map(|view| (view.round, view.pick))
    {
        let card = slot(round, pick, 0);
        press(&mut app, Press::Draft(Action::Choose(card)));
        assert_eq!(lobby(&app).draft.card, Some(0));
        if picks % 2 == 0 {
            press(&mut app, Press::Draft(Action::Confirm));
        } else {
            // The second tap on the chosen card, however late it comes.
            lobby_mut(&mut app).draft.since = 10.;
            press(&mut app, Press::Draft(Action::Choose(card)));
        }
        app.update();
        picks += 1;
        assert!(picks < 100, "the draft goes on");
    }
    assert_eq!(acts(&pod).len(), picks);
    assert_eq!(phase_of(&app), Some(DraftPhase::Building));
}

/// While the line is down the pack stays, nothing can be sent, and the first
/// answer brings the page back. A pick is never sent again by itself.
#[test]
fn a_broken_line_keeps_the_pack_and_sends_no_pick_twice() {
    let (mut app, pod) = with_a_gateway();
    press(&mut app, Press::Draft(Action::Tab(Tab::Baylee)));
    press(&mut app, Press::Draft(Action::AllSets));
    press(&mut app, Press::Draft(Action::Create));
    app.update();
    press(&mut app, Press::Draft(Action::Start));
    app.update();
    let pack = lobby(&app).draft.picking().unwrap().pack.clone();
    press(&mut app, Press::Draft(Action::Choose(slot(1, 1, 2))));
    pod.lose(u32::MAX);
    press(&mut app, Press::Draft(Action::Confirm));
    app.update();
    app.update();
    let line = |app: &mut App| said(app).contains("Connection lost");
    assert!(line(&mut app), "{}", said(&mut app));
    assert_eq!(lobby(&app).draft.picking().unwrap().pack, pack);
    assert!(
        !presses(&mut app).contains(&Press::Draft(Action::Confirm)),
        "no pick can be sent"
    );
    assert_eq!(acts(&pod).len(), 1);
    // Enter on a card asks for the same without the button.
    tab_to(&mut app, "pack");
    for _ in 0..3 {
        enter(&mut app);
    }
    assert!(lobby(&app).draft.card.is_some());
    assert_eq!(acts(&pod).len(), 1, "the line is down");
    for _ in 0..3 {
        lobby_mut(&mut app).draft.interval = f32::MAX;
        app.update();
        app.update();
    }
    assert!(presses(&mut app).contains(&Press::Draft(Action::Retry)));
    pod.lose(0);
    press(&mut app, Press::Draft(Action::Retry));
    app.update();
    app.update();
    assert!(!line(&mut app));
    assert_eq!(acts(&pod).len(), 1, "nobody sent the pick again");
    assert_eq!(lobby(&app).draft.picking().unwrap().pack, pack);
}

/// The time runs out over a pack: the house's card is said to be the house's.
#[test]
fn a_card_the_clock_took_is_said_to_be_the_houses() {
    let (mut app, pod) = with_a_gateway();
    press(&mut app, Press::Draft(Action::Tab(Tab::Baylee)));
    press(&mut app, Press::Draft(Action::AllSets));
    press(&mut app, Press::Draft(Action::Create));
    app.update();
    press(&mut app, Press::Draft(Action::Start));
    app.update();
    pod.time_out();
    lobby_mut(&mut app).draft.interval = f32::MAX;
    app.update();
    app.update();
    assert!(
        said(&mut app).contains("Picked for you"),
        "{}",
        said(&mut app)
    );
}

/// Seen in a whole draft on 24.12.2026: the painted home has no strips, and a
/// player who came back to it saw nothing of the draft that ran.
#[test]
fn the_painted_home_shows_the_way_back_to_a_running_draft() {
    let (mut app, _pod) = with_a_gateway();
    tab_to(&mut app, "sets");
    enter(&mut app);
    press(&mut app, Press::Draft(Action::Create));
    for _ in 0..4 {
        app.update();
    }
    assert!(lobby(&app).draft.data.current.is_some(), "a pod was opened");
    let waits = |app: &App| crate::lobby::home::beam::waits(lobby(app));
    let back = Some((
        baylee_client_core::i18n::Phrase::DraftReturn.text(lobby(&app).lobby.lang()),
        Press::Draft(Action::Open),
    ));
    assert_eq!(waits(&app), None, "the draft's own page is on the screen");
    lobby_mut(&mut app).draft.open = false;
    app.update();
    assert_eq!(waits(&app), back, "the home shows it");
    press(&mut app, Press::Draft(Action::Open));
    assert_eq!(waits(&app), None, "and the press opened the page");
    press(
        &mut app,
        Press::Header(crate::lobby::header::HeaderPress::Nav(0)),
    );
    assert_eq!(waits(&app), back, "the lobby's own tab leads out of it");
    assert!(
        lobby(&app).draft.data.current.is_some(),
        "and the draft goes on"
    );
}

/// The last round's result stood in the final table four seconds late, and
/// the table named its winners without it.
#[test]
fn the_table_is_read_again_when_a_round_ends() {
    let draft = Draft::new(&DraftSource::Baylee { set: None }, vec![false, true], 42).unwrap();
    let mut desk = Desk::default();
    desk.apply(table(&draft), None);
    desk.board.side.age = 0.;
    desk.apply(table(&draft), None);
    assert!(desk.board.side.age < 1., "nothing ended");
    let mut over = table(&draft);
    over.current.as_mut().unwrap().done = true;
    desk.apply(over, None);
    assert!(desk.board.side.age > 60., "the draft ended");
}
