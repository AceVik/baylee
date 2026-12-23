//! What an answer has to show before it is believed.

use super::*;
use crate::council;
use baylee_cards_index::ROWS;
use std::fmt::Write as _;
use time::macros::date;

const TODAY: Date = date!(2027 - 02 - 16);

fn name_of(oracle: &str) -> &'static str {
    ROWS.iter()
        .find(|row| row.oracle_id == oracle)
        .expect("in the ledger")
        .name
}

/// A page of the compiled list in a layout nobody knows, and an answer that
/// reads it rightly.
fn case() -> (Question, Read) {
    let mut lines = vec![Line::Text("What is out, as of this winter:".into())];
    let mut read = Read {
        banned: Vec::new(),
        trial: Vec::new(),
        categories: vec![
            Category::StickersAttractions,
            Category::Ante,
            Category::Conspiracy,
        ],
        effective: None,
        many: None,
    };
    for (oracle, ruling) in List::compiled().iter() {
        let name = name_of(oracle).to_owned();
        match ruling {
            Ruling::Banned { group } => {
                lines.push(Line::Item(name.clone()));
                read.banned.push(Banned { name, group });
            }
            Ruling::Trial { from, until } => {
                lines.push(Line::Item(format!("* {name} (until spring)")));
                read.trial.push(OnTrial {
                    name,
                    from: from.to_string(),
                    until: until.to_string(),
                });
            }
        }
    }
    for text in ["Ante", "Conspiracies", "Stickers, Attractions"] {
        lines.push(Line::Item(text.into()));
    }
    let question = question(&lines, council::SOURCE, TODAY).expect("it fits");
    (question, read)
}

fn asked(question: &Question, read: Read) -> Result<Believed, Refused> {
    believe(Answer::List(read), question, &List::compiled(), TODAY)
}

fn why(question: &Question, read: Read) -> String {
    asked(question, read).expect_err("not believed").0
}

#[test]
fn a_right_answer_is_believed() {
    let (question, read) = case();
    let believed = asked(&question, read).unwrap();
    assert_eq!(believed.list, List::compiled());
    assert_eq!((believed.changes, believed.effective), (Vec::new(), None));
}

#[test]
fn a_card_the_page_does_not_name_is_not_believed() {
    let (question, mut read) = case();
    read.banned.push(Banned {
        name: "Mind Stone".into(),
        group: Group::Power,
    });
    assert!(why(&question, read).contains("a card the page does not"));
    // Part of a longer word is no name of its own.
    assert!(!stands_in("Opt", "- Adopted"));
    assert!(stands_in("Opt", "- * Opt, for now"));
}

#[test]
fn an_entry_left_out_is_not_believed_and_said() {
    let (question, mut read) = case();
    read.banned.retain(|card| card.name != "Sol Ring");
    let said = why(&question, read);
    assert!(said.contains("Sol Ring"), "{said}");
    // An entry that is nothing known at all is one, too.
    let (mut question, read) = case();
    question.text.push_str("- Every card of last year\n");
    let said = why(&question, read);
    assert!(said.contains("Every card of last year"), "{said}");
}

/// There is a card called Conspiracy, and the page means the category.
#[test]
fn a_category_that_is_also_a_cards_name_is_the_category() {
    let (mut question, read) = case();
    question.text = question.text.replace("- Conspiracies\n", "- Conspiracy\n");
    assert!(question.text.contains("- Conspiracy\n"));
    asked(&question, read).unwrap();
    // A second entry of the name is the card, and one left out.
    let (_, read) = case();
    question.text.push_str("- Conspiracy\n");
    assert!(why(&question, read).contains("Conspiracy"));
    // So is a card whose name only holds the word.
    let (mut question, read) = case();
    question.text = question
        .text
        .replace("- Conspiracies\n", "- Conspiracy Theorist\n");
    assert!(why(&question, read).contains("Conspiracy Theorist"));
}

#[test]
fn a_card_twice_and_a_missing_category_are_not_believed() {
    let (question, mut read) = case();
    read.trial.push(OnTrial {
        name: "Sol Ring".into(),
        from: "2027-01-01".into(),
        until: "2027-05-15".into(),
    });
    assert!(why(&question, read).contains("named twice"));
    let (question, mut read) = case();
    read.categories.pop();
    assert!(why(&question, read).contains("three categories"));
}

#[test]
fn more_than_ten_changes_need_the_pages_own_sentence() {
    let (mut question, mut read) = case();
    for name in [
        "Mind Stone",
        "Opt",
        "Ponder",
        "Preordain",
        "Brainstorm",
        "Counterspell",
        "Lightning Bolt",
        "Giant Growth",
        "Dark Ritual",
        "Llanowar Elves",
        "Swords to Plowshares",
    ] {
        let _ = writeln!(question.text, "- {name}");
        read.banned.push(Banned {
            name: name.into(),
            group: Group::Power,
        });
    }
    let said = "We rebuilt the whole list this time.";
    read.many = Some(said.into());
    assert!(why(&question, read.clone()).contains("at most 10"));
    question.text.push_str(said);
    assert_eq!(asked(&question, read.clone()).unwrap().changes.len(), 11);
    // A word that stands on every page announces nothing.
    read.many = Some("list".into());
    question.text.push_str(" list");
    assert!(why(&question, read).contains("at most 10"));
}

#[test]
fn a_day_is_read_and_an_odd_one_is_refused() {
    let (question, mut read) = case();
    read.effective = Some("2027-03-01".into());
    let believed = asked(&question, read.clone()).unwrap();
    assert_eq!(believed.effective, Some(date!(2027 - 03 - 01)));
    for odd in ["soon", "2057-01-01"] {
        read.effective = Some(odd.into());
        assert!(why(&question, read.clone()).contains("not plausible"));
    }
    read.effective = None;
    read.trial[0].until = "spring".into();
    assert!(why(&question, read).contains("no days"));
}

#[test]
fn the_two_bodies_are_the_agreed_ones() {
    let answer = r#"{"list":{"banned":[{"name":"Chaos Orb","group":"dexterity"}],"trial":[{"name":"Skullclamp","from":"2026-11-15","until":"2027-02-15"}],"categories":["ante","conspiracy","stickers_attractions"],"effective":null,"many":null}}"#;
    let read: Answer = serde_json::from_str(answer).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), answer);
    assert_eq!(
        serde_json::from_str::<Answer>(r#"{"unreadable":"unsure"}"#).unwrap(),
        Answer::Unreadable(Unreadable::Unsure)
    );
    for no in [
        r#"{"unreadable":"perhaps"}"#,
        r#"{"list":{"banned":[],"trial":[],"categories":[],"effective":null,"many":null,"run":"x"}}"#,
        r#"{"list":null,"say":"hello"}"#,
    ] {
        assert!(serde_json::from_str::<Answer>(no).is_err(), "{no}");
    }
    let (question, _) = case();
    let body = serde_json::to_string(&question).unwrap();
    assert!(body.starts_with(r#"{"format":"highlander","source":"https://"#));
    assert!(body.contains(r#""read":"2027-02-16","text":"What is out"#));
}

#[test]
fn a_page_that_does_not_fit_is_not_asked_about() {
    assert_eq!(question(&[], council::SOURCE, TODAY), None);
    let long = vec![Line::Text("x".repeat(MAX_TEXT))];
    assert_eq!(question(&long, council::SOURCE, TODAY), None);
}
