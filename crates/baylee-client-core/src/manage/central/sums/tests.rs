//! Central's own types, written as it writes them and read here: a field that
//! is renamed or added on one side only fails.

use central_api::admin::client::Answer as Written;
use central_api::admin::sums as central;
use central_api::ranked::Format;
use central_api::ranked::ai::AiKind;
use serde_json::Value;

use super::super::Answer;
use crate::manage::made_up::central as made_up;

/// Whether both have the same names at every depth. A `null` stands for
/// whatever may be missing there, and each entry of a list is as the first of
/// the other.
fn alike(one: &Value, other: &Value, at: &str) {
    match (one, other) {
        (Value::Null, _) | (_, Value::Null) => {}
        (Value::Object(one), Value::Object(other)) => {
            assert_eq!(
                one.keys().collect::<Vec<_>>(),
                other.keys().collect::<Vec<_>>(),
                "{at}"
            );
            for (key, value) in one {
                alike(value, &other[key], &format!("{at}.{key}"));
            }
        }
        (Value::Array(one), Value::Array(other)) => {
            for entry in one {
                alike(entry, &other[0], &format!("{at}[]"));
            }
        }
        _ => assert_eq!(
            std::mem::discriminant(one),
            std::mem::discriminant(other),
            "{at}"
        ),
    }
}

/// Holds what Central writes against the made-up answer and gives what the
/// page reads of it.
fn read(written: &Written, made_up: &str) -> Answer {
    let written = serde_json::to_value(written).unwrap();
    alike(
        &serde_json::from_str(made_up).unwrap(),
        &written,
        "the answer",
    );
    Answer::read(written).unwrap()
}

#[test]
fn centrals_ladder_is_read_as_it_is_written() {
    let movement = central::Movement {
        results: 3,
        gained: -4,
        mean: Some(1512),
    };
    let sums = central::LadderSums {
        matches: 9,
        filled: 3,
        waits: 8,
        median_wait_secs: Some(12),
        p90_wait_secs: Some(47),
        people: movement,
        ais: central::Movement::default(),
        up: 2,
        down: 1,
    };
    let spread = central::Spread {
        accounts: 1,
        median: Some(1512),
        mean: Some(1512),
        steps: vec![central::EloStep {
            from: 1500,
            accounts: 1,
        }],
    };
    let written = Written::Ladder {
        ladder: Box::new(central::Ladder {
            formats: vec![central::LadderFormat {
                format: Format::Standard,
                people: spread.clone(),
                ais: spread,
            }],
            days: vec![central::LadderDay {
                day: 20_448,
                format: Format::Standard,
                people: movement,
                ais: movement,
                up: 2,
                down: 1,
            }],
            now: sums,
            before: central::LadderSums::default(),
        }),
    };
    let Answer::Ladder { ladder } = read(&written, made_up::LADDER) else {
        panic!("no ladder");
    };
    assert_eq!(ladder.formats[0].people.steps[0].from, 1500);
    assert_eq!(ladder.days[0].people.gained, -4);
    assert_eq!(ladder.now.p90_wait_secs, Some(47));
    assert_eq!((ladder.now.filled, ladder.now.up), (3, 2));
}

#[test]
fn centrals_ai_results_are_read_as_they_are_written() {
    let tally = central::Tally {
        games: 5,
        won: 3,
        drawn: 1,
    };
    let record = central::AiRecord {
        people: tally,
        ais: central::Tally::default(),
        median_secs: Some(600),
    };
    let written = Written::AiResults {
        players: vec![central::AiResult {
            account: [7; 16],
            display_name: Some("A name".into()),
            tag: Some(7),
            kind: AiKind::Model,
            label: "a level".into(),
            now: record,
            before: central::AiRecord::default(),
        }],
    };
    let Answer::AiResults { players } = read(&written, made_up::AI_RESULTS) else {
        panic!("no results");
    };
    assert_eq!(players[0].account, [7; 16]);
    assert_eq!(players[0].now.people.lost(), 1);
    assert_eq!(players[0].now.median_secs, Some(600));
}

#[test]
fn centrals_tasks_and_chat_are_read_as_they_are_written() {
    let tries = central::Tries {
        begun: 9,
        players: 4,
        won: 5,
        lost: 2,
        given_up: 1,
        void: 0,
        median_turn: Some(6),
    };
    let runs = central::Runs {
        begun: 2,
        players: 1,
        conquered: 1,
        exhausted: 0,
        given_up: 0,
        open: 1,
        cleared: vec![1, 0, 1],
    };
    let written = Written::Challenges {
        challenges: Box::new(central::Challenges {
            kinds: vec![central::ChallengeKind {
                kind: "daily".into(),
                now: tries,
                before: tries,
            }],
            tasks: vec![central::Task {
                id: [7; 16],
                kind: "weekly".into(),
                starts_at: 1_798_156_800,
                tries,
            }],
            tower: central::Tower {
                now: runs.clone(),
                before: runs,
                floors: vec![central::Floor { floor: 3, tries }],
            },
        }),
    };
    let Answer::Challenges { challenges } = read(&written, made_up::CHALLENGES) else {
        panic!("no tasks");
    };
    assert_eq!(challenges.tasks[0].tries.median_turn, Some(6));
    assert_eq!(challenges.tower.floors[0].tries.won, 5);
    assert_eq!(challenges.tower.now.open, 1);

    let sums = central::ChatSums {
        accepted: 8,
        refused: vec![central::Refused {
            reason: "busy".into(),
            count: 2,
        }],
    };
    let written = Written::ChatHealth {
        chat: central::ChatHealth {
            accounts: 3,
            devices: 4,
            since: Some(1_798_156_800),
            now: sums.clone(),
            before: sums,
            days: vec![central::ChatDay {
                day: 20_812,
                accepted: 8,
                refused: 2,
            }],
        },
    };
    let Answer::ChatHealth { chat } = read(&written, made_up::CHAT_HEALTH) else {
        panic!("no chat");
    };
    assert_eq!((chat.accounts, chat.devices), (3, 4));
    assert_eq!(chat.now.refused[0].count, 2);
}
