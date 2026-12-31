//! One of every message, as its sender writes it.

use baylee_core::preset::{RoomSeatSetup, RoomSetup, StartingCounter};
use baylee_party_wire::Versions;
use baylee_party_wire::door::{FromGuest, FromHost, Hello, Pass, Standing, Turned};
use baylee_party_wire::find::{Answer, Listed, Question};
use baylee_party_wire::opening::{Opening, Place};
use baylee_party_wire::room::{
    Ask, Bye, ChairView, DeckState, PartyView, Person, Refusal, Request, SentDeck, Sitter,
    TableState, TableView, Tell,
};
use baylee_protocol::seating::{SeatAction, SeatCommand, SeatLayout, SeatOffer, TeamNames};
use uuid::Uuid;

pub fn id(low: u128) -> Uuid {
    Uuid::from_u128(0x0193_f000_0000_7000_8000_0000_0000_0000 | low)
}

pub fn versions() -> Versions {
    Versions {
        release: "0.5.0".to_owned(),
        protocol: 70,
        view: 118,
        rules: 6,
    }
}

pub fn at_the_door() -> Vec<Vec<u8>> {
    let hello = |standing| {
        FromHost::Hello(Hello {
            versions: versions(),
            party: id(1),
            round: 3,
            standing,
            name: "Mira’s Runde".to_owned(),
            host: "Mira".to_owned(),
        })
        .write()
    };
    vec![
        hello(Standing::Open),
        hello(Standing::Locked),
        hello(Standing::Full),
        hello(Standing::Wait(60)),
        FromHost::Answer(vec![7; 320]).write(),
        FromHost::Admitted {
            person: 2,
            pass: Pass([9; 32]),
        }
        .write(),
        FromHost::Turned(Turned::Code).write(),
        FromHost::Turned(Turned::Closed).write(),
        FromHost::Turned(Turned::Name).write(),
        FromGuest::Knock(vec![5; 96]).write(),
        FromGuest::Proof {
            proof: vec![6; 64],
            name: "Jonas".to_owned(),
        }
        .write(),
    ]
}

pub fn openings() -> Vec<Vec<u8>> {
    [Place::Room, Place::Seat(id(2))]
        .map(|place| {
            Opening {
                pass: Pass([9; 32]),
                place,
            }
            .write()
            .to_vec()
        })
        .to_vec()
}

pub fn packets() -> Vec<Vec<u8>> {
    let answer = Answer {
        nonce: [4; 16],
        versions: versions(),
        party: id(1),
        port: 28_799,
        listed: Listed::Open,
        free: 3,
        name: "Ü".repeat(48),
        host: "x".repeat(24),
    };
    vec![
        Question { nonce: [4; 16] }.write().to_vec(),
        answer.write().to_vec(),
    ]
}

pub fn deck() -> SentDeck {
    SentDeck {
        name: "Elves \"of\" Lórien".to_owned(),
        format: "commander".to_owned(),
        cards: vec![
            "1 Forest (M11) 246 [de] *F*".to_owned(),
            "98 Forest".to_owned(),
        ],
        sideboard: vec!["1 Island".to_owned()],
        commanders: vec!["Forest".to_owned()],
    }
}

pub fn party() -> PartyView {
    let chair = |sitter, deck, team| ChairView {
        ready: matches!(sitter, Sitter::House(_)),
        sitter,
        deck,
        team,
        stand_in: false,
    };
    PartyView {
        party: id(1),
        name: "Mira’s Runde".to_owned(),
        you: 2,
        host: 1,
        locked: false,
        people: vec![
            Person {
                id: 1,
                name: "Mira".to_owned(),
                here: true,
            },
            Person {
                id: 2,
                name: "Jonas-2".to_owned(),
                here: false,
            },
        ],
        tables: vec![TableView {
            shared_deck: None,
            id: id(2),
            number: 1,
            state: TableState::Gathering,
            chairs: vec![
                chair(Sitter::Person(1), DeckState::Checking, Some(1)),
                chair(
                    Sitter::Person(2),
                    DeckState::Chosen {
                        name: "Elves".to_owned(),
                        format: "commander".to_owned(),
                        cards: 100,
                        warning: Some(baylee_cardtext::DeckWarning {
                            format: "commander".to_owned(),
                            problems: vec![],
                            unchecked: true,
                            catalog_missing: false,
                            emperor: false,
                            hidden: vec![],
                        }),
                    },
                    Some(2),
                ),
                chair(Sitter::House("steady".to_owned()), DeckState::None, None),
                chair(Sitter::Nobody, DeckState::None, None),
            ],
            setup: RoomSetup {
                seats: vec![RoomSeatSetup {
                    life: Some(20),
                    permanents: vec!["Forest".to_owned()],
                    counters: vec![vec![StartingCounter {
                        kind: "+1/+1".to_owned(),
                        amount: 2,
                    }]],
                }],
                ..RoomSetup::default()
            },
            places: SeatLayout {
                revision: 4,
                locked: 1,
                offers: vec![SeatOffer {
                    from: 1,
                    to: 0,
                    setup: false,
                    assign: false,
                }],
            },
            team_names: TeamNames::default(),
            startable: false,
        }],
    }
}

pub fn requests() -> Vec<Request> {
    let table = id(2);
    [
        Ask::Sit { table, chair: 3 },
        Ask::Stand { table },
        Ask::Deck {
            table,
            deck: Box::new(deck()),
        },
        Ask::Ready { table, ready: true },
        Ask::Places {
            table,
            command: SeatCommand {
                revision: 4,
                from: 1,
                to: 0,
                action: SeatAction::Place,
            },
        },
    ]
    .into_iter()
    .zip(1..)
    .map(|(ask, id)| Request { id, ask })
    .collect()
}

pub fn tells() -> Vec<Tell> {
    vec![
        Tell::Party(Box::new(party())),
        Tell::Done { id: 7 },
        Tell::Refused {
            id: 8,
            why: Refusal::DeckCard(3),
        },
        Tell::Refused {
            id: 9,
            why: Refusal::Taken,
        },
        Tell::Bye(Bye::Removed),
    ]
}

pub fn in_the_room() -> Vec<Vec<u8>> {
    requests()
        .iter()
        .map(Request::write)
        .chain(tells().iter().map(Tell::write))
        .map(String::into_bytes)
        .collect()
}
