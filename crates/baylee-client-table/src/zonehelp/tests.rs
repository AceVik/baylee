//! The dialog's asks against an account that is not there: what is wished
//! for, what is brought back, and what nobody waits for any more.

use super::*;
use baylee_client_core::Interaction;
use baylee_client_core::browser::{BrowseZone, Names};
use baylee_client_core::test_support::{ViewBuilder, printed, statics};
use baylee_core::ids::{ObjectId, PlayerId};
use baylee_engine::choice::{ChoicePrompt, Pending};
use baylee_view::SeatIdentity;

fn seat(n: u8, is_ai: bool) -> SeatIdentity {
    SeatIdentity {
        player: PlayerId::new(n),
        display_name: format!("Seat {n}"),
        is_ai,
        away: false,
        team: None,
        guest: false,
    }
}

/// A search answered in the dialog, across from the house, with the assistant
/// open and an account that offers all of it.
fn app(door: Door) -> App {
    let cards: Vec<_> = (10..14u32)
        .map(|n| printed(n, 0, &format!("Card {n}"), n as u16))
        .collect();
    let listed: Vec<ObjectId> = cards.iter().map(|card| card.id).collect();
    let question = Pending::ChooseCards {
        player: PlayerId::new(0),
        options: listed.clone(),
        min: 0,
        max: 1,
        prompt: ChoicePrompt::SearchLibrary,
        total: None,
    };
    let view = ViewBuilder::new(2).with_looking_at(cards).build();
    let it = Interaction::new(question, PlayerId::new(0));
    let mut statics = statics(40);
    statics.seats = vec![seat(0, false), seat(1, true)];
    let mut duel = Duel {
        statics: Some(statics),
        view: Some(view.clone()),
        interaction: Some(it.clone()),
        ..Default::default()
    };
    duel.browser.follow(&view, Some(&it));
    duel.browser.toggle_helper(door);
    let mut app = App::new();
    app.insert_resource(duel)
        .insert_resource(TrayOrder {
            listed,
            ..Default::default()
        })
        .insert_resource(ZoneHelp {
            offered: Offered {
                off: None,
                cards: true,
                ..Offered::default()
            },
            ..ZoneHelp::default()
        })
        .add_systems(Update, carry);
    app
}

fn duel(app: &mut App) -> &mut Duel {
    app.world_mut().resource_mut::<Duel>().into_inner()
}

fn help(app: &mut App) -> &mut ZoneHelp {
    app.world_mut().resource_mut::<ZoneHelp>().into_inner()
}

/// Writes `words`, sends them, and takes what is wished for.
fn asks(app: &mut App, words: &str) -> Vec<Wish> {
    let browser = &mut duel(app).browser;
    browser.edit_helper(|text| text.set(words, words.len(), None));
    browser.send_to_helper();
    app.update();
    std::mem::take(&mut help(app).wishes)
}

fn one_ask(wishes: Vec<Wish>) -> Ask {
    match <[Wish; 1]>::try_from(wishes) {
        Ok([Wish::Ask(ask)]) => ask,
        _ => panic!("one ask and nothing else"),
    }
}

fn answer(at: u8) -> ZoneAnswer {
    serde_json::from_value(serde_json::json!({
        "marks": [[at, "It is the answer."]],
        "say": "Take it.",
    }))
    .expect("an answer")
}

fn marked(app: &mut App) -> usize {
    let duel = duel(app);
    let view = duel.view.as_ref().expect("a view");
    let rows = duel
        .browser
        .rows(view, duel.interaction.as_ref(), Names::projected());
    rows.iter()
        .filter(|row| duel.browser.helper_mark(row.id).is_some())
        .count()
}

#[test]
fn an_ask_goes_out_once_and_its_answer_marks() {
    let mut app = app(Door::Cards);
    let ask = one_ask(asks(&mut app, "Which one helps?"));
    assert_eq!(ask.task(), Task::ZoneHelp);
    assert_eq!(ask.check(), Ok(()));
    assert!(help(&mut app).waits_for(Task::ZoneHelp));
    app.update();
    assert!(help(&mut app).wishes.is_empty(), "it went once");

    help(&mut app).outcome = Some(Outcome::Cards(answer(0)));
    app.update();
    assert_eq!(marked(&mut app), 1);
    assert!(!help(&mut app).busy());
    let it = duel(&mut app).interaction.as_ref().expect("still asked");
    assert!(it.selected().next().is_none(), "nothing is chosen by it");
}

/// The question ends, or the assistant is shut: the ask is called off, and an
/// answer that comes all the same lands nowhere.
#[test]
fn nobody_waits_for_an_answer_to_a_question_that_ended() {
    let mut app = app(Door::Cards);
    let _ = asks(&mut app, "Which one helps?");
    let gone = duel(&mut app);
    let view = gone.view.clone().expect("a view");
    gone.interaction = None;
    gone.browser.follow(&view, None);
    help(&mut app).outcome = Some(Outcome::Cards(answer(0)));
    app.update();
    assert!(
        help(&mut app).wishes == [Wish::Cancel(Task::ZoneHelp)],
        "called off"
    );
    assert!(help(&mut app).outcome.is_none());
    duel(&mut app).browser.open_at(BrowseZone::Looking);
    assert_eq!(marked(&mut app), 0);
}

/// Put aside, the dialog still waits: the table is looked at while it thinks.
#[test]
fn a_dialog_put_aside_keeps_its_ask() {
    let mut app = app(Door::Cards);
    let _ = asks(&mut app, "Which one helps?");
    duel(&mut app).browser.put_down();
    assert!(!duel(&mut app).browser.is_open());
    app.update();
    assert!(help(&mut app).wishes.is_empty());
    help(&mut app).outcome = Some(Outcome::Cards(answer(0)));
    app.update();
    assert_eq!(marked(&mut app), 1);
}

#[test]
fn what_central_lacks_is_left_out_and_asked_again() {
    let mut app = app(Door::Cards);
    let Ask::ZoneHelp(whole) = one_ask(asks(&mut app, "Which one helps?")) else {
        panic!("about cards");
    };
    help(&mut app).outcome = Some(Outcome::Lacks(vec![0]));
    app.update();
    let again = std::mem::take(&mut help(&mut app).wishes);
    let Ask::ZoneHelp(less) = one_ask(again) else {
        panic!("about cards");
    };
    assert_eq!(less.cards.len() + 1, whole.cards.len());
    assert!(help(&mut app).waits_for(Task::ZoneHelp));

    help(&mut app).outcome = Some(Outcome::Lacks(vec![0]));
    app.update();
    assert!(!help(&mut app).busy(), "no third time");
    assert_eq!(
        duel(&mut app).browser.helper_trouble(),
        Some(Phrase::AssistFailed)
    );
}

/// What cannot go says why and stays written.
#[test]
fn what_cannot_be_asked_says_why() {
    let mut app = app(Door::Cards);
    help(&mut app).offered.hold = Some(Phrase::AssistRunning);
    assert!(asks(&mut app, "Which one helps?").is_empty());
    let browser = &duel(&mut app).browser;
    assert_eq!(browser.helper_trouble(), Some(Phrase::AssistRunning));
    assert_eq!(browser.helper_field().text(), "Which one helps?");

    help(&mut app).offered.hold = None;
    duel(&mut app).clock.sync(Some(12_000), true);
    assert!(asks(&mut app, "Which one helps?").is_empty());
    assert_eq!(
        duel(&mut app).browser.helper_trouble(),
        Some(Phrase::ZoneHelpShort)
    );
    duel(&mut app).clock.sync(Some(45_000), true);
    assert_eq!(asks(&mut app, "Which one helps?").len(), 1);
}

/// Advice is for a game against the house. One other person at the table, a
/// rank at stake or a seat nobody named, and there is none; the board then
/// stays at home.
#[test]
fn advice_is_only_given_where_nobody_else_plays() {
    let mut app = app(Door::Cards);
    let board = |app: &mut App| match one_ask(asks(app, "Which one helps?")) {
        Ask::ZoneHelp(ask) => ask.board().is_some(),
        _ => panic!("about cards"),
    };
    assert!(advice(duel(&mut app)));
    assert!(board(&mut app));

    let seats = |app: &mut App, seats| {
        duel(app).statics.as_mut().expect("statics").seats = seats;
        duel(app).browser.drop_ask();
        app.update();
        help(app).wishes.clear();
    };
    seats(&mut app, vec![seat(0, false), seat(1, false)]);
    assert!(!advice(duel(&mut app)));
    assert!(!board(&mut app));
    seats(&mut app, vec![seat(0, false)]);
    assert!(!advice(duel(&mut app)), "a seat nobody named");
    seats(&mut app, vec![seat(0, false), seat(1, true)]);
    duel(&mut app).ranked_clock_running = Some(true);
    assert!(!advice(duel(&mut app)), "a rank is at stake");
}

/// Without an account the wand still says what it would take; nothing goes.
#[test]
fn without_an_account_nothing_is_asked() {
    let mut app = app(Door::Filter);
    help(&mut app).offered = Offered::default();
    assert!(asks(&mut app, "red ones").is_empty());
    assert_eq!(
        duel(&mut app).browser.helper_trouble(),
        Some(Phrase::AssistNeedsCentral)
    );
    assert_eq!(door(&Offered::default(), true), Some(Door::Filter));
    assert_eq!(door(&Offered::default(), false), None);
}
