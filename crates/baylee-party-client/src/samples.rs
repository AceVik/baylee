//! A ready-made page for every state, so that a screen can be drawn and tested
//! without a network: `Lan::shown(page)`.

use crate::page::{
    Answered, Door, Firewall, InTheWay, Inside, NoAnswer, NotIn, NotOpen, Over, Page, Question,
    Same, Standing, Way,
};
use baylee_party_wire::host::{Heard, NetworkView, ShownCode};
use baylee_party_wire::room::{
    ChairView, DeckState, PartyView, Person, Refusal, Sitter, TableState, TableView,
};
use baylee_protocol::seating::{SeatLayout, TeamNames};
use std::net::Ipv4Addr;
use uuid::Uuid;

/// Who is at the full party. The first is the host, and the shortest and the longest
/// names a person can have are among them.
const NAMES: [&str; 16] = [
    "Mira",
    "Jonas",
    "Alva",
    "Wilhelmina-Charlotte-Amy",
    "Noor",
    "Ruth",
    "Tomasz",
    "WWWWWWWWWWWWWWWWWWWWWWWW",
    "Jonas-2",
    "Lea",
    "Emre",
    "Zoe",
    "Benedikt",
    "Ida",
    "Oleksandr",
    "Yuki",
];

fn id(low: u128) -> Uuid {
    Uuid::from_u128(0x0193_f000_0000_7000_8000_0000_0000_0000 | low)
}

fn network(name: &str, address: [u8; 4], tunnel: bool, open: bool) -> NetworkView {
    NetworkView {
        name: name.into(),
        address: Ipv4Addr::from(address),
        tunnel,
        open,
    }
}

fn home(open: bool) -> NetworkView {
    network("Wi-Fi", [192, 168, 0, 20], false, open)
}

fn vpns() -> [NetworkView; 2] {
    [
        network("OpenVPN TAP-Windows6", [10, 8, 0, 2], true, false),
        network("utun4", [100, 64, 0, 7], true, false),
    ]
}

/// The door of a party that is heard on the network at home.
#[must_use]
pub fn door() -> Door {
    let [vpn, _] = vpns();
    Door {
        way: Way::Open(ShownCode("482913".into())),
        wall: None,
        crowded: false,
        heard: Heard::Network,
        networks: vec![home(true), vpn],
    }
}

/// Two ordinary networks and one that looks like a VPN: the host is asked.
#[must_use]
pub fn choose() -> Door {
    let [vpn, _] = vpns();
    let cable = network("Ethernet 2", [10, 20, 30, 40], false, false);
    Door {
        heard: Heard::Choose,
        networks: vec![home(false), cable, vpn],
        ..door()
    }
}

/// Only networks that look like a VPN: the host is asked.
#[must_use]
pub fn choose_among_vpns() -> Door {
    Door {
        heard: Heard::Choose,
        networks: vpns().to_vec(),
        ..door()
    }
}

fn chair(sitter: Sitter, deck: DeckState, ready: bool) -> ChairView {
    ChairView {
        sitter,
        deck,
        ready,
        team: None,
        stand_in: false,
    }
}

fn chosen(name: &str) -> DeckState {
    DeckState::Chosen {
        name: name.into(),
        format: "commander".into(),
        cards: 100,
        warning: None,
    }
}

fn table(number: u8, state: TableState, chairs: Vec<ChairView>) -> TableView {
    TableView {
        shared_deck: None,
        id: id(0x100 + u128::from(number)),
        number,
        state,
        chairs,
        setup: baylee_core::preset::RoomSetup::default(),
        places: SeatLayout::default(),
        team_names: TeamNames::default(),
        startable: false,
    }
}

fn people(count: u32) -> Vec<Person> {
    (1..=count)
        .zip(NAMES)
        .map(|(id, name)| Person {
            id,
            name: name.into(),
            here: id % 5 != 0,
        })
        .collect()
}

/// A small party before its first game, as the person with this number reads it.
#[must_use]
pub fn small(you: u32) -> PartyView {
    let chairs = vec![
        chair(Sitter::Person(1), chosen("Elves"), true),
        chair(Sitter::Person(2), DeckState::None, false),
        chair(Sitter::House("steady".into()), chosen("Goblins"), true),
        chair(Sitter::Nobody, DeckState::None, false),
    ];
    PartyView {
        party: id(1),
        name: "Mira’s evening".into(),
        you,
        host: 1,
        locked: false,
        people: people(3),
        tables: vec![table(1, TableState::Gathering, chairs)],
    }
}

/// The small party after its second table was closed: numbers one and three.
#[must_use]
pub fn with_a_gap(you: u32) -> PartyView {
    let mut party = small(you);
    let chairs = vec![chair(Sitter::Nobody, DeckState::None, false); 4];
    party.tables.push(table(3, TableState::Gathering, chairs));
    party
}

/// Sixteen people at eight tables: as full as a party gets, with a table in every
/// state.
#[must_use]
pub fn full(you: u32) -> PartyView {
    let pair = |first: u32, state| {
        let seated = |person| chair(Sitter::Person(person), chosen("Elves of Lórien"), true);
        vec![seated(first), seated(first + 1)]
            .into_iter()
            .map(|mut chair| {
                chair.ready = state != TableState::Gathering;
                chair
            })
            .collect::<Vec<_>>()
    };
    let house = |level: &str| chair(Sitter::House(level.into()), chosen("Goblins"), true);
    let mut tables: Vec<_> = [
        TableState::Gathering,
        TableState::Starting,
        TableState::Playing,
        TableState::Over,
        TableState::Broken,
        TableState::Playing,
        TableState::Gathering,
        TableState::Gathering,
    ]
    .into_iter()
    .zip(1..)
    .map(|(state, number)| {
        let chairs = pair(u32::from(number) * 2 - 1, state);
        table(number, state, chairs)
    })
    .collect();
    // Eight chairs, all but one the house's or empty.
    let more = [
        house("steady"),
        house("steady"),
        chair(Sitter::Nobody, DeckState::None, false),
        chair(Sitter::Nobody, DeckState::None, false),
        chair(Sitter::Nobody, DeckState::None, false),
        chair(Sitter::Nobody, DeckState::None, false),
    ];
    tables[0].chairs.extend(more);
    tables[2].chairs[1].stand_in = true;
    tables[6].chairs[0].deck = DeckState::Checking;
    tables[7].chairs[1].deck = DeckState::None;
    PartyView {
        name: "W".repeat(48),
        locked: true,
        people: people(16),
        tables,
        ..small(you)
    }
}

/// A guest inside this party.
#[must_use]
pub fn guest(party: PartyView) -> Inside {
    Inside {
        party,
        calling: false,
        door: None,
        same: None,
        waiting: false,
        refused: None,
        playing: None,
    }
}

/// The host of this party, at this door.
#[must_use]
pub fn host(party: PartyView, door: Door) -> Inside {
    Inside {
        door: Some(door),
        ..guest(party)
    }
}

/// Somebody answered, and nothing was typed yet.
#[must_use]
pub fn answered(standing: Standing) -> Answered {
    Answered {
        party: "Mira’s evening".into(),
        host: "Mira".into(),
        standing,
        checking: false,
        refused: None,
    }
}

/// Every state once, with a name for a test's message.
#[must_use]
pub fn every() -> Vec<(&'static str, Page)> {
    [before(), hosts(), guests()].concat()
}

/// Everything before a party, and after it.
fn before() -> Vec<(&'static str, Page)> {
    let answers = |standing| Page::Answered(answered(standing));
    let refused = |refused| {
        Page::Answered(Answered {
            refused: Some(refused),
            ..answered(Standing::Open)
        })
    };
    let checking = Answered {
        checking: true,
        ..answered(Standing::Open)
    };
    let wall = |rule, question| Page::Firewall(Firewall { rule, question });
    let missing = |question| wall(InTheWay::Missing, question);
    vec![
        ("knocking", Page::Knocking),
        ("no address", Page::NoAnswer(NoAnswer::Address)),
        ("nobody", Page::NoAnswer(NoAnswer::Nobody)),
        ("no party", Page::NoAnswer(NoAnswer::NoParty)),
        ("open", answers(Standing::Open)),
        ("locked", answers(Standing::Locked)),
        ("full", answers(Standing::Full)),
        ("wait", answers(Standing::Wait(20))),
        ("other version", answers(Standing::Version)),
        ("checking", Page::Answered(checking)),
        ("not six digits", refused(NotIn::Digits)),
        ("wrong code", refused(NotIn::Code)),
        ("no name", refused(NotIn::Name)),
        ("lost at the door", refused(NotIn::Lost)),
        ("firewall, first time", missing(Question::NotYet)),
        ("firewall, asking", missing(Question::Asking)),
        ("firewall, no", missing(Question::No)),
        (
            "firewall, blocked",
            wall(InTheWay::Blocked, Question::NotYet),
        ),
        ("firewall, barred", wall(InTheWay::Barred, Question::NotYet)),
        ("firewall, shut", wall(InTheWay::Shut, Question::NotYet)),
        (
            "firewall, not private",
            wall(InTheWay::NotPrivate, Question::NotYet),
        ),
        (
            "firewall, Windows says nothing",
            wall(InTheWay::Unknown, Question::NotYet),
        ),
        ("opening", Page::Opening),
        ("not open, name", Page::NotOpen(NotOpen::Name)),
        ("not open, port", Page::NotOpen(NotOpen::Port)),
        ("not open, no network", Page::NotOpen(NotOpen::NoNetwork)),
        ("not open, system", Page::NotOpen(NotOpen::System)),
        ("not open, program", Page::NotOpen(NotOpen::Program)),
        ("over, ended", Page::Over(Over::Ended)),
        ("over, removed", Page::Over(Over::Removed)),
        ("over, lost", Page::Over(Over::Lost)),
        ("over, program", Page::Over(Over::Program)),
    ]
}

fn hosts() -> Vec<(&'static str, Page)> {
    let at = |door| Page::Inside(Box::new(host(small(1), door)));
    let way = |way| at(Door { way, ..door() });
    let gone = Door {
        heard: Heard::Waiting,
        networks: vpns().to_vec(),
        ..door()
    };
    let none = Door {
        heard: Heard::Nowhere,
        networks: Vec::new(),
        ..door()
    };
    let crowded = Door {
        crowded: true,
        ..door()
    };
    let same = Inside {
        same: Some(Same {
            person: 3,
            was: 2,
            name: "Jonas".into(),
            address: Ipv4Addr::new(192, 168, 0, 31).into(),
        }),
        ..host(small(1), door())
    };
    let walled = |wall| {
        at(Door {
            wall: Some(wall),
            way: Way::Locked,
            ..door()
        })
    };
    vec![
        ("host", at(door())),
        ("host, rule gone", walled(InTheWay::Missing)),
        ("host, blocked", walled(InTheWay::Blocked)),
        ("host, barred", walled(InTheWay::Barred)),
        ("host, shut", walled(InTheWay::Shut)),
        ("host, not private", walled(InTheWay::NotPrivate)),
        ("host, Windows says nothing", walled(InTheWay::Unknown)),
        ("host, choose a network", at(choose())),
        ("host, only VPNs", at(choose_among_vpns())),
        ("host, network gone", at(gone)),
        ("host, no network left", at(none)),
        ("host, crowded", at(crowded)),
        ("host, new code", way(Way::NewCode)),
        ("host, locked", way(Way::Locked)),
        ("host, guessed", way(Way::Guessed)),
        ("host, the same person", Page::Inside(Box::new(same))),
        ("host, full", Page::Inside(Box::new(host(full(1), door())))),
    ]
}

fn guests() -> Vec<(&'static str, Page)> {
    let with = |change: fn(&mut Inside)| {
        let mut inside = guest(small(2));
        change(&mut inside);
        Page::Inside(Box::new(inside))
    };
    let mut playing = guest(full(5));
    playing.playing = Some(playing.party.tables[2].id);
    vec![
        ("guest", with(|_| ())),
        ("guest, calling", with(|inside| inside.calling = true)),
        ("guest, waiting", with(|inside| inside.waiting = true)),
        (
            "guest, refused",
            with(|inside| inside.refused = Some(Refusal::DeckCard(1))),
        ),
        (
            "guest, a table closed",
            Page::Inside(Box::new(guest(with_a_gap(2)))),
        ),
        ("guest, full", Page::Inside(Box::new(guest(full(9))))),
        ("guest, playing", Page::Inside(Box::new(playing))),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Code, Lan, Press};
    use baylee_party_wire::limits::{PEOPLE, TABLES};
    use baylee_party_wire::room::Tell;

    /// What a host could not send is no page to draw either.
    #[test]
    fn the_parties_are_ones_that_travel() {
        for party in [small(1), small(2), full(1), full(9)] {
            let sent = Tell::Party(Box::new(party.clone())).write();
            assert_eq!(Tell::read(&sent), Ok(Tell::Party(Box::new(party))));
        }
        assert_eq!(full(1).people.len(), PEOPLE);
        assert_eq!(full(1).tables.len(), TABLES);
    }

    #[test]
    fn no_page_and_no_press_prints_a_code() {
        let mut pages = every();
        pages.push(("door", Page::Inside(Box::new(host(small(1), door())))));
        for (name, page) in pages {
            assert!(!format!("{page:?}").contains("482913"), "{name}");
        }
        let press = Press::ComeIn {
            name: "Jonas".into(),
            code: Code("482 913".into()),
        };
        assert!(!format!("{press:?}").contains("482"));
    }

    #[test]
    fn a_door_says_what_guests_type_only_when_it_is_heard() {
        assert_eq!(door().address(), Some(Ipv4Addr::new(192, 168, 0, 20)));
        assert_eq!(choose().address(), None);
        assert!(!choose().only_vpns() && choose_among_vpns().only_vpns());
        let page = Page::Opening;
        assert_eq!(Lan::shown(page.clone()).page(), &page);
    }
}
