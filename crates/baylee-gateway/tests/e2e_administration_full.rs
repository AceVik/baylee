//! The administration's page on a gateway with many games on record: every section
//! of it is opened for every period, against a real gateway, and shows what it is
//! about. The page is the client's own, without its window
//! (`baylee_client_core::manage::desk`).
//!
//! `BAYLEE_FULL_STORE_GAMES` makes the store larger; the time of every answer is
//! printed (`--nocapture`).

use crate::common::http;
use crate::e2e_manage::House;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::asks::{PERIODS, Question};
use baylee_client_core::manage::desk::moments::Clock;
use baylee_client_core::manage::desk::section::{Rights, Section, Side};
use baylee_client_core::manage::desk::sheet::{Block, State};
use baylee_client_core::manage::desk::wanted::{Answered, Trouble, Wanted};
use baylee_client_core::manage::desk::{Act, Desk};
use baylee_client_core::manage::games::Played;
use std::time::{Duration, Instant};

#[path = "../../baylee-db/tests/schema/crowd.rs"]
pub(crate) mod crowd;

/// How long the client waits for an answer (`baylee_account::http`).
const CLIENT_WAITS: Duration = Duration::from_secs(10);

/// What the gateway says to `wanted`, as the page's worker reads it.
fn told(house: &House, bearer: &str, wanted: &Wanted) -> Result<Answered, Trouble> {
    let path = match wanted {
        Wanted::Overview => "/manage/overview".to_owned(),
        Wanted::Live => "/manage/live".to_owned(),
        Wanted::Metrics => "/manage/metrics?".to_owned(),
        Wanted::Gateway(question) => question.path(),
        Wanted::Directory | Wanted::Central(_) => return Err(Trouble::Missing),
    };
    let began = Instant::now();
    let (status, body) = http(house.port(), "GET", &path, Some(bearer), "");
    let took = began.elapsed();
    println!("{:>6} ms {status} {path}", took.as_millis());
    assert!(took < CLIENT_WAITS, "{path}: the client is gone after that");
    if status == 503 && body.contains("still being counted") {
        return Err(Trouble::Counting);
    }
    assert_eq!(status, 200, "{path}: {body}");
    Ok(match wanted {
        Wanted::Overview => Answered::Overview(read(&body)),
        Wanted::Live => Answered::Live(read(&body)),
        Wanted::Metrics => Answered::Metrics(read(&body)),
        Wanted::Gateway(question) => question
            .answered(body.as_bytes())
            .unwrap_or_else(|| panic!("{path}: the page cannot read {body}")),
        Wanted::Directory | Wanted::Central(_) => unreachable!("answered above"),
    })
}

fn read<T: serde::de::DeserializeOwned>(body: &str) -> T {
    serde_json::from_str(body).unwrap_or_else(|why| panic!("{why}: {body}"))
}

/// What stands on the page where an answer should.
fn empty(blocks: &[Block]) -> Vec<&State> {
    blocks
        .iter()
        .flat_map(|block| match block {
            Block::State(state) => vec![state],
            Block::Halves(a, b) => [a, b]
                .into_iter()
                .flat_map(|half| empty(std::slice::from_ref(half)))
                .collect(),
            _ => Vec::new(),
        })
        .collect()
}

/// Asks for what the page wants until it wants nothing more, and says what stands
/// where an answer should.
fn filled(house: &House, bearer: &str, desk: &mut Desk, clock: Clock, now: &mut f64) -> Vec<State> {
    // A page asks for more once it has the first of it, and again for what the
    // gateway still counts.
    for _ in 0..60 {
        *now += 1.0;
        let sheet = desk.sheet(Lang::En, clock, *now);
        let due = desk.due(&sheet.wants, *now);
        let waits: Vec<State> = empty(&sheet.blocks).into_iter().cloned().collect();
        if due.is_empty() {
            let counts = Phrase::ManageCounting.text(Lang::En);
            let counts = |state: &State| matches!(state, State::Refused(why, _) if why == counts);
            if !waits.iter().any(counts) {
                return waits;
            }
            *now += 5.0;
        }
        for wanted in due {
            desk.sent(&wanted);
            let answer = told(house, bearer, &wanted);
            desk.take(&wanted, answer, *now);
        }
        // A session has 240 requests a minute.
        std::thread::sleep(Duration::from_millis(250));
    }
    panic!("the page asks and asks");
}

#[tokio::test(flavor = "multi_thread")]
async fn every_section_fills_for_every_period() {
    let house = House::new("full_store");
    let games = std::env::var("BAYLEE_FULL_STORE_GAMES")
        .map_or(2_000, |games| games.parse().expect("a number of games"));
    let db = sea_orm::Database::connect(house.gw.database_url())
        .await
        .expect("the gateway's store");
    let now = time::OffsetDateTime::now_utc();
    let made = crowd::Crowd {
        games,
        accounts: (games / 40).max(20),
        days: 92,
        cards: 500,
    };
    crowd::fill(&db, now, made).await.expect("a store");

    let bearer = house.admin();
    let clock = Clock {
        now: now.unix_timestamp(),
        offset: 3_600,
    };
    let mut desk = Desk::default();
    desk.grant(Rights {
        gateway: true,
        central: Some(false),
    });
    let mut at = 0.0;
    desk.opened(at);
    let mut wanting = Vec::new();
    let sections = Section::ALL.into_iter();
    for section in sections.filter(|section| section.side() == Side::Gateway) {
        desk.press(Act::Section(section), "", Lang::En, clock, at);
        assert_eq!(desk.section(), section, "it is in the list");
        for days in PERIODS {
            desk.press(Act::Days(days), "", Lang::En, clock, at);
            for part in 0..4 {
                desk.press(Act::Part(part), "", Lang::En, clock, at);
                for state in filled(&house, &bearer, &mut desk, clock, &mut at) {
                    // Nobody plays here now, and nobody is blocked or told of.
                    let quiet = matches!(state, State::Empty(_))
                        && matches!(
                            section,
                            Section::Tables | Section::Cards | Section::Notices | Section::Server
                        );
                    if !quiet {
                        wanting.push(format!("{section:?}, {days} days, part {part}: {state:?}"));
                    }
                }
            }
        }
    }
    assert_eq!(wanting, [""; 0]);
    let made = Section::ALL.into_iter();
    let made = made.filter(|section| section.side() == Side::Gateway);
    let made: Vec<Section> = made.collect();
    assert_eq!(desk.sections().len(), made.len(), "none was taken away");

    // Page after page of the games, and of one kind of them.
    for kind in [None, Some(Played::Draft)] {
        let mut before = None;
        for _ in 0..3 {
            let sought = baylee_client_core::manage::asks::Sought {
                kind,
                before,
                ..Default::default()
            };
            let wanted = Wanted::Gateway(Question::Games(sought));
            let Ok(Answered::Games(page)) = told(&house, &bearer, &wanted) else {
                panic!("no games");
            };
            assert!(!page.games.is_empty());
            before = page.next;
        }
    }
}
