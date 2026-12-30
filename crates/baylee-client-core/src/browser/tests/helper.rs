//! The assistant beside the list: what goes out, and where an answer lands.

use super::super::helper::{Door, Kind, Situation};
use super::*;
use crate::Interaction;
use crate::assistant::zone::{Question, ZoneAnswer};
use crate::assistant::{Ask, SearchPlan, Task};
use crate::test_support::statics;
use central_api::assistant::zone::Mark;

/// A search among four cards the game knows by their printing, answered in
/// the dialog, with the assistant open at `door`.
fn asked(door: Door) -> (PlayerView, Interaction, Browser) {
    let cards: Vec<_> = (10..14u32)
        .map(|n| printed(n, 0, &format!("Card {n}"), n as u16))
        .collect();
    let question = Pending::ChooseCards {
        player: me(),
        options: cards.iter().map(|card| card.id).collect(),
        min: 0,
        max: 2,
        prompt: ChoicePrompt::SearchLibrary,
        total: None,
    };
    let view = ViewBuilder::new(2).with_looking_at(cards).build();
    let it = Interaction::new(question, me());
    let mut browser = Browser::new();
    browser.follow(&view, Some(&it));
    assert!(browser.answers_here(Some(&it)));
    browser.toggle_helper(door);
    (view, it, browser)
}

fn write(browser: &mut Browser, words: &str) {
    browser.edit_helper(|text| text.set(words, words.len(), None));
}

fn listed(view: &PlayerView, it: &Interaction, browser: &Browser) -> Vec<ObjectId> {
    let rows = browser.rows(view, Some(it), Names::projected());
    rows.iter().map(|row| row.id).collect()
}

fn send(view: &PlayerView, it: &Interaction, browser: &mut Browser, advice: bool) -> Option<Ask> {
    let listed = listed(view, it, browser);
    let ask = browser.ask_helper(view, &statics(40), Some(it), &listed, advice)?;
    Some(ask.1)
}

fn marks(at: u8) -> ZoneAnswer {
    ZoneAnswer {
        marks: vec![Mark {
            at,
            why: "It is the answer.".into(),
        }],
        say: "Take one of them.".into(),
    }
}

/// An answer marks cards. It ticks none, sends nothing and moves no card up
/// the list.
#[test]
fn an_answer_marks_and_chooses_nothing() {
    let (view, it, mut browser) = asked(Door::Cards);
    let before = listed(&view, &it, &browser);
    write(&mut browser, "Which one helps?");
    let ask = send(&view, &it, &mut browser, true).expect("it goes out");
    assert!(ask.check().is_ok());
    assert_eq!(browser.helper_waits().map(|it| it.1), Some(Task::ZoneHelp));
    assert!(
        send(&view, &it, &mut browser, true).is_none(),
        "one at a time"
    );

    browser.helper_said(&marks(1));
    assert!(browser.helper_waits().is_none());
    let marked: Vec<_> = before
        .iter()
        .filter(|card| browser.helper_mark(**card).is_some())
        .collect();
    assert_eq!(marked.len(), 1);
    let (number, why) = browser.helper_mark(*marked[0]).expect("marked");
    assert_eq!((number, why), (1, "It is the answer."));
    assert_eq!(listed(&view, &it, &browser), before, "the order stands");
    assert!(it.selected().next().is_none(), "and nothing is chosen");

    browser.clear_marks();
    assert!(browser.helper_mark(*marked[0]).is_none());
}

/// Marks outlive the aside and go with their question; an ask goes with
/// either.
#[test]
fn what_was_said_goes_with_its_question() {
    let (view, it, mut browser) = asked(Door::Cards);
    write(&mut browser, "Which one helps?");
    assert!(send(&view, &it, &mut browser, true).is_some());
    browser.helper_said(&marks(0));
    browser.close_helper();
    let marked = |browser: &Browser| {
        listed(&view, &it, browser)
            .iter()
            .any(|card| browser.helper_mark(*card).is_some())
    };
    assert!(marked(&browser), "shut, the marks still stand");

    browser.toggle_helper(Door::Cards);
    assert!(send(&view, &it, &mut browser, true).is_some());
    let first = browser.helper_waits();
    let mut next = it.pending().clone();
    if let Pending::ChooseCards { max, .. } = &mut next {
        *max = 1;
    }
    browser.follow(&view, Some(&Interaction::new(next, me())));
    assert!(browser.helper_waits().is_none(), "nobody waits any more");
    browser.helper_said(&marks(0));
    assert!(!marked(&browser), "a late answer lands nowhere");
    browser.toggle_helper(Door::Cards);
    write(&mut browser, "And now?");
    assert!(send(&view, &it, &mut browser, true).is_some());
    assert_ne!(browser.helper_waits(), first, "each ask has its own number");
}

/// Shut while it is out, an ask is called off.
#[test]
fn shutting_it_drops_what_is_out() {
    let (view, it, mut browser) = asked(Door::Cards);
    write(&mut browser, "Which one helps?");
    assert!(send(&view, &it, &mut browser, true).is_some());
    browser.close_helper();
    assert!(browser.helper_waits().is_none());
    browser.toggle_helper(Door::Cards);
    assert_eq!(browser.helper_field().text(), "Which one helps?");
}

/// Only cards the list shows go along: narrowing it is how a list too long
/// for one question is asked about.
#[test]
fn a_filter_narrows_the_question() {
    let (view, it, mut browser) = asked(Door::Cards);
    browser.set_filter("Card 11".to_owned());
    write(&mut browser, "Is it good now?");
    let Some(Ask::ZoneHelp(ask)) = send(&view, &it, &mut browser, true) else {
        panic!("a question about cards");
    };
    assert_eq!(ask.board().map(|board| board.offered.len()), Some(1));
}

/// Central lacks a card: once more without it, and no third time.
#[test]
fn cards_central_lacks_are_left_out_once() {
    let (view, it, mut browser) = asked(Door::Cards);
    write(&mut browser, "Which one helps?");
    let Some(Ask::ZoneHelp(whole)) = send(&view, &it, &mut browser, true) else {
        panic!("a question about cards");
    };
    let Some(Ask::ZoneHelp(less)) = browser.ask_without(&[0]) else {
        panic!("it goes again");
    };
    assert_eq!(less.cards.len() + 1, whole.cards.len());
    assert!(browser.ask_without(&[0]).is_none());
    assert_eq!(browser.helper_trouble(), Some(Phrase::AssistFailed));
    assert!(browser.helper_waits().is_none());
}

/// A filter goes into the box, with the way back; not over what the player
/// typed in the meantime, and not one this client cannot read.
#[test]
fn a_filter_lands_in_the_box_and_goes_back() {
    let (view, it, mut browser) = asked(Door::Filter);
    browser.set_filter("t:land".to_owned());
    let plan = |query: &str| SearchPlan {
        query: query.to_owned(),
        note: Some("Lands that enter untapped.".to_owned()),
    };
    write(&mut browser, "untapped ones");
    let Some(Ask::Search(ask)) = send(&view, &it, &mut browser, false) else {
        panic!("a filter is asked for");
    };
    assert_eq!(ask.current, "t:land");
    browser.helper_found(&plan("t:land -o:tapped"));
    assert_eq!(browser.filter(), "t:land -o:tapped");
    assert_eq!(
        browser.helper_filter(),
        Some(Some("Lands that enter untapped."))
    );
    browser.undo_helper();
    assert_eq!(browser.filter(), "t:land");
    assert_eq!(browser.helper_filter(), None);

    assert!(send(&view, &it, &mut browser, false).is_some());
    browser.set_filter("t:creature".to_owned());
    browser.helper_found(&plan("t:land"));
    assert_eq!(browser.filter(), "t:creature", "the player's own stands");
    assert_eq!(browser.helper_trouble(), Some(Phrase::AdvisorChanged));

    assert!(send(&view, &it, &mut browser, false).is_some());
    browser.helper_found(&plan("landish:yes"));
    assert_eq!(browser.filter(), "t:creature");
    assert_eq!(browser.helper_trouble(), Some(Phrase::AssistUnreadable));
}

/// A ready question is written by one press and sent by the next. One that
/// explains takes no board along, also where advice is allowed.
#[test]
fn a_ready_question_is_seen_before_it_goes() {
    let (_, _, mut browser) = asked(Door::Cards);
    let before = browser.helper_seen();
    assert!(!browser.take_ready("Explain it", Kind::Explain));
    assert_ne!(browser.helper_seen(), before, "its button is lit");
    assert_eq!(browser.helper_kind(true), Kind::Explain);
    assert!(browser.take_ready("Explain it", Kind::Explain));
    write(&mut browser, "Explain it, and what should I take?");
    assert_eq!(browser.helper_kind(true), Kind::Advise);
    assert_eq!(browser.helper_kind(false), Kind::Explain);

    browser.toggle_helper(Door::Filter);
    assert_eq!(
        browser.helper_field().text(),
        "Explain it, and what should I take?",
        "the player's own words go along"
    );
    browser.take_ready("Lands", Kind::Explain);
    browser.toggle_helper(Door::Cards);
    assert_eq!(browser.helper_field().text(), "", "a ready filter does not");
}

/// Where other people play, no ready question asks for advice; and never are
/// there more than three.
#[test]
fn ready_questions_fit_the_question_and_the_table() {
    for question in [
        Question::Look,
        Question::Take,
        Question::Discard,
        Question::Pay,
        Question::Arrange,
        Question::Sacrifice,
    ] {
        for card in [None, Some(obj(10))] {
            for two in [false, true] {
                let at = |advice| Situation {
                    question,
                    advice,
                    card,
                    two,
                };
                let quiet = at(false).ready();
                assert!(quiet.iter().all(|it| it.kind == Kind::Explain));
                let full = at(true).ready();
                assert!(full.len() <= 3 && full[0].kind == Kind::Advise);
            }
        }
    }
}

/// The assistant and the statistics share one place, and only one of the
/// dialog's fields has the keyboard.
#[test]
fn it_shares_its_place_and_the_keyboard() {
    let (_, _, mut browser) = asked(Door::Cards);
    assert!(browser.writes_to_helper() && browser.is_typing());
    browser.start_typing();
    assert!(!browser.writes_to_helper() && browser.types_in_the_box());
    browser.toggle_figures();
    assert!(browser.helper().is_none() && browser.has_aside());
    browser.toggle_helper(Door::Filter);
    assert!(browser.figures().is_none() && browser.has_aside());
    assert!(browser.writes_to_helper() && !browser.types_in_the_box());
}
