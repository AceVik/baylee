//! A page put into force, refused, or read by the assistant, against a real
//! store in a schema of its own. No test asks a page or Central.

use super::*;
use baylee_banlists::ask::{Banned, Category, OnTrial, Read, Unreadable};
use baylee_banlists::council::Group;
use baylee_banlists::names;
use sea_orm::{ConnectionTrait as _, Database};
use std::fmt::Write as _;
use time::macros::date;
use uuid::Uuid;

const DAY: Date = date!(2026 - 12 - 26);

struct Sandbox {
    db: DatabaseConnection,
    admin: DatabaseConnection,
    schema: String,
}

impl Sandbox {
    /// A store that a gateway has just seeded.
    async fn open() -> Self {
        let url = std::env::var("DATABASE_URL")
            .ok()
            .filter(|u| !u.is_empty())
            .expect("DATABASE_URL is not set, and these tests are about PostgreSQL");
        let schema = format!("t_bans_{}", Uuid::now_v7().simple());
        let admin = Database::connect(&url).await.expect("connecting");
        admin
            .execute_unprepared(&format!("CREATE SCHEMA \"{schema}\""))
            .await
            .expect("creating a schema");
        let sep = if url.contains('?') { '&' } else { '?' };
        let scoped = format!("{url}{sep}options=-c%20search_path%3D{schema},public");
        let db = baylee_db::connect(&scoped, 2).await.expect("migrating");
        crate::bans::seed(&db, DAY, OffsetDateTime::now_utc())
            .await
            .expect("seeding");
        Self { db, admin, schema }
    }

    async fn close(self) {
        drop(self.db);
        self.admin
            .execute_unprepared(&baylee_db::drop_schema_statement(&self.schema))
            .await
            .expect("dropping the schema");
    }

    async fn stored(&self) -> store::Stored {
        store::stored(&self.db, HIGHLANDER).await.unwrap().unwrap()
    }

    async fn bans(&self, name: &str) -> bool {
        crate::bans::council(&self.db).await.bans(oracle(name))
    }

    /// Reads a page on `day`, with the assistant there.
    async fn read(&self, page: &str, day: Date) -> Outcome {
        read(&self.db, Ok(page.to_owned()), day, true)
            .await
            .unwrap()
    }

    /// The newest changes, as `name: was -> now`.
    async fn changes(&self) -> Vec<String> {
        store::changes(&self.db, HIGHLANDER)
            .await
            .unwrap()
            .iter()
            .map(|change| {
                let name = crate::banlists::card_of(&change.oracle_id.to_string()).1;
                let by = change.read_by.as_deref().map_or("", |_| " (assistant)");
                format!("{name}: {} -> {}{by}", change.was, change.now)
            })
            .collect()
    }
}

fn oracle(name: &str) -> &'static str {
    names::card(name).expect("a card").oracle_id
}

/// A page of the compiled list with `more` banned, and `extra` before the
/// categories.
fn page(more: &[&str], extra: &str) -> String {
    let mut out = String::from("<h2>Ban list</h2>");
    let mut cards = String::new();
    let mut groups = [
        ("Dexterity", String::new()),
        ("Policy of the council", String::new()),
    ];
    for (oracle_id, ruling) in List::compiled().iter() {
        let name = crate::banlists::card_of(oracle_id).1;
        let entries = match ruling {
            Ruling::Trial { .. } => {
                let _ = write!(
                    out,
                    "<p>* {name} is allowed for a trial period between November 15th, 2026 \
                     and February 15th, 2027.</p>"
                );
                continue;
            }
            Ruling::Banned { group } => match group {
                Group::Power => &mut cards,
                Group::Dexterity => &mut groups[0].1,
                Group::Policy => &mut groups[1].1,
            },
        };
        let _ = write!(entries, "<li>{name}</li>");
    }
    for name in more {
        let _ = write!(cards, "<li>{name}</li>");
    }
    let _ = write!(out, "<ul>{cards}</ul>{extra}");
    for (heading, entries) in groups {
        let _ = write!(out, "<h3>{heading}</h3><ul>{entries}</ul>");
    }
    out + "<h3>Categories</h3><ul><li>Ante</li><li>Conspiracy</li>\
           <li>Stickers and Attractions</li></ul>"
}

/// What a right assistant makes of [`page`].
fn answer(more: &[&str], effective: Option<&str>) -> Answer {
    let mut read = Read {
        banned: Vec::new(),
        trial: Vec::new(),
        categories: vec![
            Category::Ante,
            Category::Conspiracy,
            Category::StickersAttractions,
        ],
        effective: effective.map(str::to_owned),
        many: None,
    };
    for (oracle_id, ruling) in List::compiled().iter() {
        let name = crate::banlists::card_of(oracle_id).1;
        match ruling {
            Ruling::Banned { group } => read.banned.push(Banned { name, group }),
            Ruling::Trial { from, until } => read.trial.push(OnTrial {
                name,
                from: from.to_string(),
                until: until.to_string(),
            }),
        }
    }
    read.banned.extend(more.iter().map(|name| Banned {
        name: (*name).to_owned(),
        group: Group::Power,
    }));
    Answer::List(read)
}

const STARTS: [&str; 2] = [
    "Skullclamp: banned -> trial",
    "Sensei's Divining Top: banned -> trial",
];

#[tokio::test]
async fn a_page_that_is_understood_takes_force_and_is_noted() {
    let sandbox = Sandbox::open().await;
    let mut starts = sandbox.changes().await;
    starts.sort_unstable_by(|a, b| b.cmp(a));
    assert_eq!(starts, STARTS, "what the council says of the past");
    assert_eq!(sandbox.stored().await.read_on, None);

    assert_eq!(sandbox.read(&page(&["Mind Stone"], ""), DAY).await, CHANGED);
    assert!(sandbox.bans("Mind Stone").await);
    let stored = sandbox.stored().await;
    assert_eq!((stored.read_on, stored.since), (Some(DAY), DAY));
    assert_eq!(sandbox.changes().await[0], "Mind Stone: legal -> banned");

    // The next day it says the same: read again, and nothing new.
    let next = DAY.next_day().unwrap();
    let same = sandbox.read(&page(&["Mind Stone"], ""), next).await;
    assert_eq!(same, UNCHANGED);
    let stored = sandbox.stored().await;
    assert_eq!((stored.read_on, stored.since), (Some(next), DAY));
    assert_eq!(sandbox.changes().await.len(), 3);
    sandbox.close().await;
}

#[tokio::test]
async fn a_page_that_is_not_leaves_the_list_and_says_why_once() {
    let sandbox = Sandbox::open().await;
    for (html, why) in [
        (Err("the page answered 503".to_owned()), "answered 503"),
        (Ok("<h2>Nothing</h2>".to_owned()), "no heading"),
        (Ok(page(&["Mox Sapphyre"], "")), "is no card"),
        (Ok(page(&[], "<p>All is allowed.</p>")), "a sentence"),
    ] {
        // Without an assistant.
        let out = read(&sandbox.db, html, DAY, false).await.unwrap();
        assert_eq!(out, UNCHANGED);
        let refusal = sandbox.stored().await.refusal.expect("a reason");
        assert!(refusal.contains(why), "{refusal}");
        let again = store::news(&sandbox.db, HIGHLANDER, &refusal)
            .await
            .unwrap();
        assert!(!again, "the administrators were told already");
    }
    assert_eq!(crate::bans::council(&sandbox.db).await, List::compiled());
    // A page that is right again ends it.
    sandbox.read(&page(&[], ""), DAY).await;
    assert_eq!(sandbox.stored().await.refusal, None);
    sandbox.close().await;
}

#[tokio::test]
async fn the_assistant_reads_what_the_gateway_cannot() {
    let sandbox = Sandbox::open().await;
    let odd = page(
        &["Mind Stone"],
        "<p>New this winter, by popular demand.</p>",
    );
    let Outcome::Ask { question, why } = sandbox.read(&odd, DAY).await else {
        panic!("the assistant is asked");
    };
    assert!(question.text.contains("- Mind Stone\n"));
    assert!(why.contains("a sentence is not understood"));

    let changed = answered(
        &sandbox.db,
        &question,
        Ok(answer(&["Mind Stone"], None)),
        &why,
        DAY,
    )
    .await
    .unwrap();
    assert!(changed && sandbox.bans("Mind Stone").await);
    assert_eq!(
        sandbox.changes().await[0],
        "Mind Stone: legal -> banned (assistant)"
    );
    // The same words the next day: nobody is asked, and it still holds.
    let next = DAY.next_day().unwrap();
    assert_eq!(sandbox.read(&odd, next).await, UNCHANGED);
    let stored = sandbox.stored().await;
    assert_eq!((stored.read_on, stored.refusal), (Some(next), None));
    sandbox.close().await;
}

#[tokio::test]
async fn an_answer_that_is_not_believed_changes_nothing() {
    let sandbox = Sandbox::open().await;
    let odd = page(&["Mind Stone"], "<p>New this winter.</p>");
    let Outcome::Ask { question, why } = sandbox.read(&odd, DAY).await else {
        panic!("the assistant is asked");
    };
    // It leaves out what the page adds.
    let changed = answered(&sandbox.db, &question, Ok(answer(&[], None)), &why, DAY)
        .await
        .unwrap();
    assert!(!changed && !sandbox.bans("Mind Stone").await);
    let refusal = sandbox.stored().await.refusal.unwrap();
    assert!(refusal.contains("Mind Stone"), "{refusal}");
    // Not asked about these words again, and other words wait for tomorrow.
    let next = DAY.next_day().unwrap();
    assert_eq!(sandbox.read(&odd, next).await, UNCHANGED);
    assert_eq!(sandbox.stored().await.refusal, Some(refusal));
    let other = page(&[], "<p>Something else.</p>");
    assert_eq!(sandbox.read(&other, DAY).await, UNCHANGED);

    // Central could not say: these words may be asked about tomorrow.
    let Outcome::Ask { question, why } = sandbox.read(&other, next).await else {
        panic!("the assistant is asked");
    };
    for failed in [
        Err("Central answered 404".to_owned()),
        Ok(Answer::Unreadable(Unreadable::Unsure)),
    ] {
        let changed = answered(&sandbox.db, &question, failed, &why, next)
            .await
            .unwrap();
        assert!(!changed);
    }
    assert_eq!(crate::bans::council(&sandbox.db).await, List::compiled());
    sandbox.close().await;
}

#[tokio::test]
async fn a_list_for_a_later_day_waits_for_it() {
    let sandbox = Sandbox::open().await;
    let odd = page(&["Mind Stone"], "<p>As of the new year.</p>");
    let Outcome::Ask { question, why } = sandbox.read(&odd, DAY).await else {
        panic!("the assistant is asked");
    };
    let read = answer(&["Mind Stone"], Some("2027-01-01"));
    let changed = answered(&sandbox.db, &question, Ok(read), &why, DAY).await;
    assert!(!changed.unwrap());
    let before = date!(2026 - 12 - 31);
    assert!(!take_waiting(&sandbox.db, before).await.unwrap());
    assert_eq!(sandbox.read(&odd, before).await, UNCHANGED);
    assert!(!sandbox.bans("Mind Stone").await);

    let day = date!(2027 - 01 - 01);
    assert!(take_waiting(&sandbox.db, day).await.unwrap());
    assert!(sandbox.bans("Mind Stone").await);
    let change = store::changes(&sandbox.db, HIGHLANDER)
        .await
        .unwrap()
        .remove(0);
    assert_eq!((change.since, change.seen), (Some(day), day));
    assert_eq!(sandbox.read(&odd, day).await, UNCHANGED);
    assert!(sandbox.bans("Mind Stone").await);
    sandbox.close().await;
}

/// The calendar ends no trial: the card stays playable until the council says
/// more, and the administrators hear of it once.
#[tokio::test]
async fn a_trial_that_ended_is_said_once_and_changes_nothing() {
    let sandbox = Sandbox::open().await;
    let day = date!(2027 - 02 - 16);
    assert_eq!(sandbox.read(&page(&[], ""), day).await, UNCHANGED);
    assert!(!sandbox.bans("Skullclamp").await);
    let said = "a trial ended on 2027-02-15 and the council's page has not said more";
    assert!(!store::news(&sandbox.db, HIGHLANDER, said).await.unwrap());
    sandbox.close().await;
}

/// A build with a newer list than the store's last reading brings it; one
/// with an older list leaves what was read.
#[tokio::test]
async fn a_newer_build_brings_its_list_and_an_older_one_does_not() {
    let sandbox = Sandbox::open().await;
    let mut fewer = List::compiled();
    fewer
        .put(
            "Mind Stone",
            Ruling::Banned {
                group: Group::Power,
            },
        )
        .unwrap();
    let value = serde_json::to_value(&fewer).unwrap();
    let next = OffsetDateTime::now_utc();
    let old = date!(2026 - 08 - 15);
    store::put(&sandbox.db, HIGHLANDER, &value, old, None, next, &[])
        .await
        .unwrap();
    crate::bans::seed(&sandbox.db, DAY, next).await.unwrap();
    assert_eq!(crate::bans::council(&sandbox.db).await, List::compiled());
    assert_eq!(sandbox.changes().await[0], "Mind Stone: banned -> legal");

    store::put(&sandbox.db, HIGHLANDER, &value, DAY, Some(DAY), next, &[])
        .await
        .unwrap();
    crate::bans::seed(&sandbox.db, DAY, next).await.unwrap();
    assert!(sandbox.bans("Mind Stone").await);
    sandbox.close().await;
}

#[test]
fn the_next_reading_is_a_minute_of_tomorrow() {
    let now = OffsetDateTime::now_utc();
    for _ in 0..50 {
        let next = next_reading(now);
        assert_eq!(Some(next.date()), now.date().next_day());
        assert_eq!(next.second(), 0);
    }
}
