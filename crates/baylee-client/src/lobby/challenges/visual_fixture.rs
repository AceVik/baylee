//! A private Daily and Weekly fixture for the passive rendering harness.
//!
//! The pages, their controls and the requests they make are real. Only
//! Central's answers are supplied here, after a network's delay, without
//! credentials or a host: a calendar with an archive, a task's rankings (a
//! full first page, a short second one, an empty board), the account's own
//! progress, its badges, a reservation, a hint and the listing switch.
//!
//! It stands on the Ranked fixture's session (`BAYLEE_E2E_RANKED_FIXTURE=1`,
//! `POST /shell {"ranked_lobby":true}`), so one harness client shows both.
//! `BAYLEE_E2E_CHALLENGES_LATENCY_MS` sets the delay (150 ms by default):
//! what a page does between a press and its answer is what this is for.
use super::native::Finished;
use crate::lobby::LobbyState;
use baylee_client_core::challenges::{Work, api};
use std::sync::{Arc, Mutex, OnceLock};
use uuid::Uuid;

/// What the fixture's Central remembers of this account.
struct Book {
    tasks: Vec<api::Challenge>,
    older: Vec<api::Challenge>,
    /// By task: listed, the highest hint seen, starts, failures.
    personal: Vec<([u8; 16], bool, u8, u32, u32)>,
    active: Vec<api::Attempt>,
    /// When the Daily was won: a re-read tells the same hour again.
    won_at: i64,
}

fn book() -> &'static Mutex<Book> {
    static BOOK: OnceLock<Mutex<Book>> = OnceLock::new();
    BOOK.get_or_init(|| {
        let now = now();
        let task = |kind, back: i64, de: &str, en: &str| {
            let period = api::Period::containing(kind, now - back * kind.seconds()).ok()?;
            Some(api::Challenge {
                id: *Uuid::now_v7().as_bytes(),
                digest: [0; 32],
                withdrawn: false,
                description: api::Description {
                    period,
                    title: api::Words {
                        de: de.into(),
                        en: en.into(),
                    },
                    instructions: api::Words {
                        de: "Dein Gegner hält die Brücke mit zwei Mauern. Gewinne, bevor \
                             seine Verstärkung eintrifft: Die Karten dafür liegen schon in \
                             deiner Bibliothek."
                            .into(),
                        en: "Your opponent holds the bridge with two walls. Win before \
                             the reinforcements arrive: the cards for it are already in \
                             your library."
                            .into(),
                    },
                    deck: "[deck:Fixture]\n24 Mountain\n16 Forest\n4 Grizzly Bears\n\
                           4 Lightning Bolt\n4 Giant Growth\n4 Hill Giant\n4 Shock"
                        .into(),
                    executor: "fixture".into(),
                    target_turn: if kind == api::Kind::Daily { 6 } else { 9 },
                    expected_minutes: if kind == api::Kind::Daily { 10 } else { 25 },
                },
            })
        };
        let daily = api::Kind::Daily;
        let weekly = api::Kind::Weekly;
        let tasks: Vec<_> = [
            task(daily, 0, "Weggabelung", "Crossroads"),
            task(weekly, 0, "Auf der Passhöhe", "Over the pass"),
            task(daily, 1, "Die Furt bei Nacht", "The ford by night"),
            task(daily, 2, "Zwei Mauern, ein Tor", "Two walls, one gate"),
            task(weekly, 1, "Der lange Winter", "The long winter"),
            task(daily, 3, "Glut unter Asche", "Embers under ash"),
        ]
        .into_iter()
        .flatten()
        .collect();
        let older = [
            task(daily, 4, "Der stille Hafen", "The quiet harbour"),
            task(weekly, 2, "Was der Fluss bringt", "What the river brings"),
            task(daily, 5, "Sturm über den Feldern", "Storm over the fields"),
        ]
        .into_iter()
        .flatten()
        .collect();
        // The Daily was played three times; the Weekly not yet.
        let personal = tasks
            .iter()
            .enumerate()
            .map(|(index, task)| {
                (
                    task.id,
                    false,
                    0,
                    [3, 0][index.min(1)],
                    [1, 0][index.min(1)],
                )
            })
            .collect();
        Mutex::new(Book {
            tasks,
            older,
            personal,
            active: Vec::new(),
            won_at: now - 5_400,
        })
    })
}

fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

fn latency() -> std::time::Duration {
    let millis = std::env::var("BAYLEE_E2E_CHALLENGES_LATENCY_MS")
        .ok()
        .and_then(|value| value.parse().ok())
        .unwrap_or(150);
    std::time::Duration::from_millis(millis)
}

/// Answers a job as Central would, a network's delay later. `false` outside
/// the fixture's session: the job then goes to the account's worker.
pub(super) fn answer(
    state: &LobbyState,
    work: &Work,
    inbox: &Arc<Mutex<Option<Finished>>>,
) -> bool {
    if !crate::lobby::ranked::visual_fixture::fixture_session(state) {
        return false;
    }
    let responses = book()
        .lock()
        .map(|mut book| {
            work.requests
                .iter()
                .filter_map(|request| book.reply(request))
                .collect()
        })
        .unwrap_or_default();
    let finished = Finished::answered(work.clone(), responses);
    let inbox = Arc::clone(inbox);
    let delay = latency();
    let _ = std::thread::Builder::new()
        .name("dev-fixture-challenges".into())
        .spawn(move || {
            std::thread::sleep(delay);
            if let Ok(mut slot) = inbox.lock() {
                *slot = Some(finished);
            }
        });
    true
}

impl Book {
    fn reply(&mut self, request: &api::Request) -> Option<api::Response> {
        match *request {
            api::Request::Catalogue { before } => Some(api::Response::Catalogue {
                now: now(),
                challenges: if before.is_some() {
                    self.older.clone()
                } else {
                    self.tasks.clone()
                },
                before: before
                    .is_none()
                    .then(|| {
                        self.tasks
                            .last()
                            .map(|task| task.description.period.starts_at)
                    })
                    .flatten(),
            }),
            api::Request::Detail {
                challenge,
                board,
                offset,
            } => {
                let task = self.task(challenge)?.clone();
                Some(api::Response::Detail {
                    now: now(),
                    standings: standings(&task, board, offset, self.entry(challenge).1),
                    challenge: task,
                })
            }
            api::Request::Progress => Some(api::Response::Progress {
                badges: [12, 3, 5, 0, 2]
                    .into_iter()
                    .zip(api::BadgeKind::ALL)
                    .map(|(count, kind)| kind.progress(count))
                    .collect(),
                active: self.active.clone(),
            }),
            api::Request::Personal { challenge } => {
                let task = self.task(challenge)?.clone();
                let (_, listed, hint_level, starts, failures) = self.entry(challenge);
                let won = starts > failures;
                Some(api::Response::Personal {
                    progress: api::TaskProgress {
                        challenge,
                        starts,
                        failures,
                        hint_level,
                        listed,
                        first_win: None,
                        completed_at: won.then_some(self.won_at),
                        live_week: None,
                        tactician: won,
                        first_try: false,
                        best_turn: won.then_some(task.description.target_turn),
                    },
                })
            }
            api::Request::Begin { challenge, .. } => {
                let number = self.entry(challenge).3 + 1;
                let attempt = api::Attempt {
                    id: *Uuid::now_v7().as_bytes(),
                    challenge,
                    state: api::AttemptState::Reserved,
                    number,
                    host: "https://host.invalid".into(),
                    game: None,
                    assisted: self.entry(challenge).2 > 0,
                    live: true,
                    turn: None,
                };
                self.active.retain(|old| old.challenge != challenge);
                self.active.push(attempt.clone());
                Some(api::Response::Attempt { attempt })
            }
            api::Request::Abandon { attempt } => {
                let index = self.active.iter().position(|old| old.id == attempt)?;
                let mut attempt = self.active.remove(index);
                attempt.state = api::AttemptState::Abandoned;
                Some(api::Response::Attempt { attempt })
            }
            api::Request::Hint { challenge, level } => {
                self.entry_mut(challenge).2 = level;
                Some(api::Response::Hint {
                    text: api::Words {
                        de: "Die Mauern können nicht angreifen. Zähle, was in zwei Zügen \
                             an ihnen vorbeikommt."
                            .into(),
                        en: "The walls cannot attack. Count what gets past them in two \
                             turns."
                            .into(),
                    },
                })
            }
            api::Request::Visibility { challenge, listed } => {
                self.entry_mut(challenge).1 = listed;
                Some(api::Response::Updated)
            }
            // The fixture's Central delegates no Tower, and exports nothing.
            _ => None,
        }
    }

    fn task(&self, id: [u8; 16]) -> Option<&api::Challenge> {
        self.tasks
            .iter()
            .chain(&self.older)
            .find(|task| task.id == id)
    }

    fn entry(&self, id: [u8; 16]) -> ([u8; 16], bool, u8, u32, u32) {
        self.personal
            .iter()
            .copied()
            .find(|entry| entry.0 == id)
            .unwrap_or((id, false, 0, 0, 0))
    }

    fn entry_mut(&mut self, id: [u8; 16]) -> &mut ([u8; 16], bool, u8, u32, u32) {
        if let Some(index) = self.personal.iter().position(|entry| entry.0 == id) {
            return &mut self.personal[index];
        }
        self.personal.push((id, false, 0, 0, 0));
        let last = self.personal.len() - 1;
        &mut self.personal[last]
    }
}

/// A board's page: the first-win board runs to a second page, the turn
/// board is short, and nobody has sprinted the Weekly yet.
fn standings(
    task: &api::Challenge,
    board: api::Board,
    offset: u32,
    listed: bool,
) -> Vec<api::Standing> {
    const NAMES: [&str; 14] = [
        "Mistral",
        "Eisenhut",
        "Laurel",
        "Nachtfalter",
        "Quendel",
        "Wanderfalke",
        "Bergamotte",
        "Schlehdorn",
        "Aurelia von den Sieben Brücken",
        "Tamsin",
        "Ostwind",
        "Farnkraut",
        "Holunder",
        "Silberdistel",
    ];
    let total: u32 = match (board, task.description.period.kind) {
        (api::Board::FirstWin, _) => 42,
        (api::Board::BestTurns, _) => 9,
        (api::Board::Sprint, api::Kind::Weekly) => 0,
        (api::Board::Sprint, api::Kind::Daily) => 5,
    };
    let page = u32::try_from(api::PAGE_SIZE).unwrap_or(30);
    (offset..total.min(offset + page))
        .map(|index| {
            let name = NAMES[index as usize % NAMES.len()];
            api::Standing {
                rank: index + 1,
                name: name.into(),
                tag: Some(0x1a00 + index * 37),
                // The account's own row stands third, once it is listed.
                own: listed && index == 2,
                failures: index / 4,
                turn: task.description.target_turn + index / 6,
                milliseconds: (index % 5 != 4).then(|| 184_000 + u64::from(index) * 23_500),
            }
        })
        .collect()
}
