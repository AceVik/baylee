//! The council's reader against a page written here: the same kind of page as
//! theirs, with none of their words but the form of a trial's sentence.

use super::*;
use crate::page;
use baylee_cards::formats::{EUROPEAN_BANS, EUROPEAN_TRIALS};
use baylee_cards_index::ROWS;
use std::fmt::Write as _;
use time::macros::date;

const TODAY: Date = date!(2026 - 12 - 24);

/// A page whose list is the compiled one, as `edit` leaves its parts: the
/// trials' sentences and the entries under each heading.
fn page(edit: impl FnOnce(&mut Parts)) -> String {
    let mut parts = Parts::default();
    for (oracle, ruling) in List::compiled().iter() {
        let name = ROWS
            .iter()
            .find(|row| row.oracle_id == oracle)
            .expect("in the ledger")
            .name;
        match ruling {
            Ruling::Trial { .. } => {
                parts.notices.push(format!(
                    "* {name} is <strong>allowed</strong> for a trial period between \
                     November 15th, 2026 and February 15th, 2027."
                ));
                parts.power.push(format!("<span>* <a>{name}</a></span>"));
            }
            Ruling::Banned { group } => match group {
                Group::Power => &mut parts.power,
                Group::Dexterity => &mut parts.dexterity,
                Group::Policy => &mut parts.policy,
            }
            .push(format!(
                "<a href='/x'>{}</a>",
                name.replace('\'', "&#8217;")
            )),
        }
    }
    edit(&mut parts);
    parts.html()
}

#[derive(Default)]
struct Parts {
    notices: Vec<String>,
    power: Vec<String>,
    dexterity: Vec<String>,
    policy: Vec<String>,
    /// Stands before the categories.
    extra: String,
}

impl Parts {
    fn html(&self) -> String {
        let each = |tag: &str, texts: &[String]| {
            texts.iter().fold(String::new(), |mut out, text| {
                let _ = write!(out, "<{tag}>{text}</{tag}>");
                out
            })
        };
        let entries = |cards: &[String]| each("li", cards);
        let notices = each("p", &self.notices);
        format!(
            "<html><head><script>var x = '<h2>Ban list</h2>';</script></head><body>\
             <h2>Decks</h2><ul><li>Of our own</li></ul><h2 class='b'>Ban list</h2>\
             <div>{notices}<ul>{}</ul><h3>Dexterity and subgames</h3><ul>{}</ul>\
             <h3>By policy</h3><ul>{}</ul>{}<h3>Categories</h3><ul>\
             <li>Cards for ante</li><li>Conspiracy cards</li>\
             <li>Stickers and Attractions</li></ul></div>\
             <h2>Next review</h2><p>Soon.</p></body></html>",
            entries(&self.power),
            entries(&self.dexterity),
            entries(&self.policy),
            self.extra,
        )
    }
}

fn read_page(html: &str) -> Result<List, Refused> {
    read(section(&page::lines(html))?)
}

fn why(html: &str) -> String {
    read_page(html).expect_err("no list").0
}

/// The page, read and held against the compiled list.
fn step(html: &str) -> Result<Vec<Change>, Refused> {
    read_page(html)?.follows(&List::compiled(), TODAY, STEP)
}

fn oracle(name: &str) -> &'static str {
    names::card(name).expect("a card").oracle_id
}

#[test]
fn the_compiled_list_is_whole_and_reads_back_from_a_page() {
    let compiled = List::compiled();
    assert_eq!(
        compiled.0.len(),
        EUROPEAN_BANS.len() + EUROPEAN_TRIALS.len()
    );
    assert!(compiled.bans(oracle("Sol Ring")));
    assert!(!compiled.bans(oracle("Skullclamp")));
    assert_eq!(
        compiled.ruling(oracle("Chaos Orb")),
        Some(Ruling::Banned {
            group: Group::Dexterity
        })
    );
    assert_eq!(read_page(&page(|_| ())), Ok(compiled));
    assert_eq!(step(&page(|_| ())), Ok(Vec::new()));
}

#[test]
fn a_ban_a_release_and_a_trial_are_changes() {
    let html = page(|parts| {
        parts.power.push("<a>Mind Stone</a>".into());
        parts.power.retain(|card| !card.contains("Sol Ring"));
        parts.power.retain(|card| !card.contains("Skullclamp"));
        parts.notices.retain(|card| !card.contains("Skullclamp"));
        parts.power.push("<a>Skullclamp</a>".into());
    });
    let mut changes = step(&html).unwrap();
    changes.sort_by_key(|change| change.was.is_some());
    let banned = Some(Ruling::Banned {
        group: Group::Power,
    });
    let said = |name: &str| {
        let change = changes
            .iter()
            .find(|change| change.oracle_id == oracle(name))
            .unwrap_or_else(|| panic!("{name} changed"));
        (change.was, change.now)
    };
    assert_eq!(changes.len(), 3);
    assert_eq!(said("Mind Stone"), (None, banned));
    assert_eq!(said("Sol Ring"), (banned, None));
    assert_eq!(
        said("Skullclamp"),
        (
            Some(Ruling::Trial {
                from: date!(2026 - 11 - 15),
                until: date!(2027 - 02 - 15)
            }),
            banned
        )
    );
}

#[test]
fn a_card_under_another_heading_is_no_change() {
    let html = page(|parts| {
        let moved = parts.dexterity.pop().unwrap();
        parts.power.push(moved);
    });
    assert_ne!(read_page(&html), Ok(List::compiled()));
    assert_eq!(step(&html), Ok(Vec::new()));
}

#[test]
fn ten_changes_pass_and_eleven_do_not() {
    let new = [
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
    ];
    let with = |count: usize| {
        page(|parts| {
            let more = new[..count].iter().map(|name| (*name).to_owned());
            parts.power.extend(more);
        })
    };
    assert_eq!(step(&with(10)).unwrap().len(), 10);
    assert_eq!(
        step(&with(11)).unwrap_err().0,
        "11 cards change at once, and at most 10 may"
    );
    let list = read_page(&with(11)).unwrap();
    assert!(
        list.follows(&List::compiled(), TODAY, ANNOUNCED_STEP)
            .is_ok()
    );
}

#[test]
fn a_name_that_is_no_card_refuses_the_page() {
    for (name, said) in [
        ("Mox Sapphyre", "\u{201c}Mox Sapphyre\u{201d} is no card"),
        ("Sol Ring", "Sol Ring is named twice"),
        // Markup written out is text, and no card is called so.
        (
            "&lt;b&gt;Opt&lt;/b&gt;",
            "\u{201c}<b>Opt</b>\u{201d} is no card",
        ),
        ("", ""),
    ] {
        let html = page(|parts| parts.power.push(name.to_owned()));
        if said.is_empty() {
            assert_eq!(read_page(&html), Ok(List::compiled()), "an empty entry");
        } else {
            assert_eq!(why(&html), said);
        }
    }
}

/// A script in an entry says nothing, and what is kept is our name of the
/// card, never the page's words.
#[test]
fn a_script_in_a_name_reaches_nobody() {
    let html = page(|parts| {
        parts.power.push(
            "<script>alert(1)</script><a onclick='alert(2)' title='<b>x</b>'>MIND&nbsp;stone</a>"
                .into(),
        );
    });
    let changes = step(&html).unwrap();
    assert_eq!(changes.len(), 1);
    assert_eq!(changes[0].oracle_id, oracle("Mind Stone"));
    let long = page(|parts| parts.power.push("x\u{7}".repeat(5000)));
    let said = why(&long);
    assert!(said.chars().count() < 90, "{said}");
    assert!(!said.chars().any(char::is_control));
}

#[test]
fn a_broken_or_changed_page_makes_no_list() {
    let whole = page(|_| ());
    // Cut anywhere, it is refused, or it already held the whole list.
    let last = whole.find("Attractions").unwrap();
    for at in (0..last).step_by(97) {
        assert!(read_page(&whole[..at]).is_err(), "cut at {at}");
    }
    for (html, said) in [
        (String::new(), "the page has no heading"),
        (
            whole.replace("Ban list", "Card list"),
            "the page has no heading",
        ),
        (format!("{whole}{whole}"), "the page has two headings"),
        (
            whole.replace("By policy", "Watch list"),
            "a heading is not understood",
        ),
        (
            whole.replace("Conspiracy cards", "Silver borders"),
            "a category is not understood",
        ),
        (
            whole.replace("<li>Conspiracy cards</li>", ""),
            "does not name the three categories",
        ),
        (
            page(|parts| parts.extra = "<p>These are allowed again:</p>".into()),
            "a sentence is not understood",
        ),
        (
            page(|parts| {
                parts.notices.pop();
            }),
            "has a star and no sentence",
        ),
        (
            page(|parts| parts.notices[0] = parts.notices[0].replace("2027", "soon")),
            "a sentence is not understood",
        ),
        (
            page(|parts| parts.notices[0] = parts.notices[0].replace("allowed", "banned")),
            "a sentence is not understood",
        ),
    ] {
        let why = why(&html);
        assert!(why.contains(said), "{said}: {why}");
    }
}

#[test]
fn an_implausible_list_does_not_follow() {
    let few = page(|parts| parts.power.truncate(3));
    assert!(step(&few).unwrap_err().0.contains("not plausible"));
    for (from, until) in [
        ("February 15th, 2027", "November 15th, 2026"),
        ("November 15th, 2026", "February 15th, 2057"),
        ("November 15th, 1926", "February 15th, 2027"),
    ] {
        let html = page(|parts| {
            parts.notices[0] =
                format!("* Skullclamp is allowed for a trial period between {from} and {until}.");
            parts.notices.truncate(1);
            parts.power.retain(|card| !card.contains("Divining Top"));
        });
        let said = step(&html).unwrap_err().0;
        assert!(said.contains("not plausible"), "{said}");
    }
}

/// The end of a trial changes nothing by itself: the page's word counts.
#[test]
fn a_trial_that_ended_stays_what_the_page_says() {
    let later = date!(2027 - 03 - 01);
    let same = read_page(&page(|_| ())).unwrap();
    assert_eq!(same.follows(&List::compiled(), later, STEP), Ok(Vec::new()));
    assert!(!same.bans(oracle("Skullclamp")));
}

#[test]
fn a_day_is_read_as_the_page_writes_it() {
    assert_eq!(
        written_day("November 15th, 2026"),
        Some(date!(2026 - 11 - 15))
    );
    assert_eq!(written_day("March 3rd, 2027"), Some(date!(2027 - 03 - 03)));
    assert_eq!(written_day("June 1, 2027"), Some(date!(2027 - 06 - 01)));
    for no in [
        "",
        "2026",
        "Smarch 1st, 2026",
        "June 31st, 2026",
        "June 1st, 2026 or so",
    ] {
        assert_eq!(written_day(no), None, "{no}");
    }
}

#[test]
fn a_list_is_stored_with_its_days_in_words() {
    let text = serde_json::to_string(&List::compiled()).unwrap();
    assert!(text.contains(r#""kind":"trial","from":"2026-11-15","until":"2027-02-15""#));
    assert_eq!(
        serde_json::from_str::<List>(&text).unwrap(),
        List::compiled()
    );
}
