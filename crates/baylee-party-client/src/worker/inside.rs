//! At the party: the room's connection, and for its host the program as well.

use super::helm::Helm;
use super::seat::SeatCall;
use super::wall::Watch;
use super::{Desk, Left};
use crate::page::{self, Door, Over, Page, Same, Way};
use crate::{LanTable, Press, Records};
use baylee_party_firewall::Firewall;
use baylee_party_guest::{Connection, Inside, Outside, enter};
use baylee_party_wire::host::{self, FromParty, Heard, News, Order};
use baylee_party_wire::opening::Place;
use baylee_party_wire::room::{Ask, Bye, PartyView, Refusal, Request, Sitter, TableState, Tell};
use baylee_party_wire::text;
use futures_util::{SinkExt as _, StreamExt as _};
use std::collections::{BTreeMap, BTreeSet};
use std::future::pending;
use std::net::{IpAddr, SocketAddr};
use std::pin::Pin;
use std::time::Duration;
use tokio::runtime::Handle;
use tokio::time::{Instant, sleep, sleep_until, timeout};
use tokio_tungstenite::tungstenite::{self, Message};
use uuid::Uuid;

/// The seconds before each call of a host who is out of reach; the last goes on.
const CALLS: [u64; 4] = [1, 2, 4, 5];

/// How long a host is called before they count as gone.
const GIVEN_UP: Duration = Duration::from_secs(120);

/// How long a request may take to be taken.
const SENT: Duration = Duration::from_secs(10);

/// How long a party may be between two networks before the host reads of it.
const SETTLES: Duration = Duration::from_secs(2);

/// How long the host may be asked whether a newcomer was here before. The address
/// is kept for no longer.
const NEW: Duration = Duration::from_secs(600);

type Call = Pin<Box<dyn Future<Output = Result<Box<Connection>, Outside>> + Send>>;

/// What a host has beside a guest's side.
pub(super) struct Host {
    helm: Helm,
    watch: Watch,
    records: Records,
    door: Option<Door>,
    /// Who keeps it locked.
    bolt: Bolt,
    /// The door as it was last shown.
    shown: Option<Door>,
    /// Since when the party is between two networks.
    between: Option<Instant>,
    /// Who came in lately, and from where.
    came: BTreeMap<u32, (IpAddr, Instant)>,
    /// Newcomers and who they are not, by the host's word.
    others: BTreeSet<(u32, u32)>,
    /// They pressed the end.
    ending: bool,
}

/// Who keeps the door locked. While something keeps guests out it is locked as well, so
/// that nobody comes in past it by a way the look at the firewall does not know. It opens
/// again by itself, unless the host wants it locked.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Bolt {
    /// The host locked it, and has not opened it since.
    by_host: bool,
    /// It is locked for the wall, and for nothing else.
    by_wall: bool,
}

struct Stay {
    address: SocketAddr,
    me: Inside,
    host: Option<Host>,
    room: Room,
    party: Option<PartyView>,
    /// Since when the host is out of reach.
    lost: Option<Instant>,
    calls: usize,
    last: u32,
    /// Requests and orders without an answer.
    asked: BTreeSet<(To, u32)>,
    refused: Option<Refusal>,
    same: Option<Same>,
    playing: Option<Uuid>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum To {
    Room,
    Program,
}

/// The room's connection: there is one, or it is on its way.
enum Room {
    Calling(Call),
    Open(Box<Connection>),
}

enum FromRoom {
    Called(Result<Box<Connection>, Outside>),
    Frame(Option<Result<Message, tungstenite::Error>>),
}

enum Happened {
    Pressed(Box<Press>),
    News(Option<FromParty>),
    Room(FromRoom),
    /// Something else changes the page: time has passed, or the firewall was looked at.
    Due,
}

/// Stays until it is over, and leaves in good order.
pub(super) async fn stay(
    mut desk: Desk,
    address: SocketAddr,
    me: Inside,
    host: Option<Host>,
) -> Result<(), Left> {
    let mut stay = Stay {
        room: Room::Calling(call(address, me.clone(), Duration::ZERO)),
        address,
        me,
        host,
        party: None,
        lost: None,
        calls: 0,
        last: 0,
        asked: BTreeSet::new(),
        refused: None,
        same: None,
        playing: None,
    };
    let over = stay.run(&mut desk).await;
    let shown = over.map(|over| desk.show(Page::Over(over)));
    if let Some(host) = stay.host {
        host.helm.end().await;
    } else if let Room::Open(mut room) = stay.room {
        let _ = timeout(Duration::from_secs(1), room.as_mut().close(None)).await;
    }
    shown
}

fn call(address: SocketAddr, me: Inside, after: Duration) -> Call {
    Box::pin(async move {
        sleep(after).await;
        enter(address, &me, Place::Room).await.map(Box::new)
    })
}

impl Room {
    async fn next(&mut self) -> FromRoom {
        match self {
            Self::Calling(call) => FromRoom::Called(call.await),
            Self::Open(room) => FromRoom::Frame(room.next().await),
        }
    }
}

/// What a host's side has beside a guest's.
async fn hear(host: &mut Option<Host>) -> Happened {
    let Some(host) = host else {
        return pending().await;
    };
    tokio::select! {
        news = host.helm.hear() => Happened::News(news),
        () = host.watch.next() => Happened::Due,
    }
}

impl Stay {
    async fn run(&mut self, desk: &mut Desk) -> Result<Over, Left> {
        loop {
            let due = self.host.as_ref().and_then(Host::due);
            let happened = tokio::select! {
                press = desk.press() => Happened::Pressed(Box::new(press?)),
                happened = hear(&mut self.host) => happened,
                room = self.room.next() => Happened::Room(room),
                () = sleep_until(due.unwrap_or_else(Instant::now)), if due.is_some() => Happened::Due
            };
            let over = match happened {
                Happened::Pressed(press) => {
                    self.pressed(*press).await;
                    None
                }
                Happened::News(news) => self.told(news),
                Happened::Room(FromRoom::Called(Ok(room))) => {
                    self.room = Room::Open(room);
                    None
                }
                // The pass is void: the host removed them, or gave their name and chairs
                // to a newcomer.
                Happened::Room(FromRoom::Called(Err(Outside::Unknown))) => Some(Over::Removed),
                Happened::Room(FromRoom::Called(Err(_))) => self.call_again(),
                Happened::Room(FromRoom::Frame(frame)) => self.said(frame),
                Happened::Due => None,
            };
            if let Some(over) = over {
                return Ok(over);
            }
            if let Some(host) = &mut self.host {
                host.guard().await;
            }
            self.same = self.question();
            self.sit(desk);
            self.show(desk);
        }
    }

    /// The host is out of reach. Calls once more, or says that they are gone.
    fn call_again(&mut self) -> Option<Over> {
        let since = *self.lost.get_or_insert_with(Instant::now);
        let after = CALLS[self.calls.min(CALLS.len() - 1)];
        self.calls += 1;
        // What was asked over the old connection has no answer any more.
        self.asked.retain(|(to, _)| *to == To::Program);
        self.room = Room::Calling(call(
            self.address,
            self.me.clone(),
            Duration::from_secs(after),
        ));
        (since.elapsed() > GIVEN_UP).then_some(Over::Lost)
    }

    async fn pressed(&mut self, press: Press) {
        self.refused = None;
        match press {
            Press::Ask(ask) => self.ask(ask).await,
            Press::Order(order) => self.order(order).await,
            Press::Same { person, was, yes } => {
                // The question may have changed under the host's finger.
                let asked = |same: &Same| (same.person, same.was) == (person, was);
                if !self.same.as_ref().is_some_and(asked) {
                    return;
                }
                if let Some(host) = &mut self.host {
                    if yes {
                        host.came.remove(&person);
                    } else {
                        host.others.insert((person, was));
                    }
                }
                if yes {
                    self.order(Order::Same { person, was }).await;
                }
            }
            // Of pages before this one.
            Press::Again | Press::Allow | Press::ComeIn { .. } => {}
        }
    }

    async fn ask(&mut self, ask: Ask) {
        if let Ask::Deck { deck, .. } = &ask
            && deck.measured().is_err()
        {
            self.refused = Some(Refusal::DeckSize);
            return;
        }
        let Room::Open(room) = &mut self.room else {
            return;
        };
        self.last += 1;
        let id = self.last;
        let words = Request { id, ask }.write();
        let sent = timeout(SENT, room.send(Message::Text(words.into()))).await;
        if matches!(sent, Ok(Ok(()))) {
            self.asked.insert((To::Room, id));
        } else {
            self.call_again();
        }
    }

    async fn order(&mut self, order: Order) {
        // A guest has nobody to give one to.
        let Some(host) = &mut self.host else { return };
        host.ending |= order == Order::End;
        if !host.pressed(&order) {
            return;
        }
        // Without a number the program is gone, and its last news says so.
        if let Some(id) = host.helm.order(order).await {
            self.asked.insert((To::Program, id));
        }
    }

    fn answered(&mut self, to: To, id: u32, why: Option<Refusal>) {
        if self.asked.remove(&(to, id)) && why.is_some() {
            self.refused = why;
        }
    }

    /// The program's news.
    fn told(&mut self, news: Option<FromParty>) -> Option<Over> {
        let host = self.host.as_mut()?;
        match news {
            None => return Some(self.ended()),
            Some(FromParty::News(News::Failed(_))) => return Some(Over::Program),
            Some(FromParty::Record { table, piece }) => (host.records)(table, &piece),
            Some(FromParty::News(News::Door(door))) => host.look_at(door),
            Some(FromParty::News(News::Came { person, address })) => {
                host.came.insert(person, (address, Instant::now()));
            }
            Some(FromParty::News(News::Done { id })) => self.answered(To::Program, id, None),
            Some(FromParty::News(News::Refused { id, why })) => {
                self.answered(To::Program, id, Some(why));
            }
            Some(FromParty::News(News::Begun { .. })) => {}
        }
        None
    }

    /// The party is over. If its host did not end it, their program stopped by itself.
    fn ended(&self) -> Over {
        match &self.host {
            Some(host) if !host.ending => Over::Program,
            _ => Over::Ended,
        }
    }

    /// What the room said.
    fn said(&mut self, frame: Option<Result<Message, tungstenite::Error>>) -> Option<Over> {
        let tell = match frame {
            Some(Ok(Message::Text(words))) => Tell::read(&words),
            Some(Ok(Message::Close(_)) | Err(_)) | None => return self.call_again(),
            // The library answers a ping itself, and the room says nothing else.
            Some(Ok(_)) => return None,
        };
        match tell {
            Ok(Tell::Party(party)) => {
                self.party = Some(*party);
                self.lost = None;
                self.calls = 0;
            }
            Ok(Tell::Done { id }) => self.answered(To::Room, id, None),
            Ok(Tell::Refused { id, why }) => self.answered(To::Room, id, Some(why)),
            Ok(Tell::Bye(Bye::Ended)) => return Some(self.ended()),
            Ok(Tell::Bye(Bye::Removed)) => return Some(Over::Removed),
            // Our own party says nothing like it.
            Err(_) => return self.call_again(),
        }
        None
    }

    /// Whether somebody new has the name of somebody who is away. Only while the
    /// newcomer sits nowhere: afterwards the program would refuse it.
    fn question(&mut self) -> Option<Same> {
        let host = self.host.as_mut()?;
        host.came.retain(|_, (_, since)| since.elapsed() < NEW);
        let party = self.party.as_ref()?;
        let sits = |person| {
            let mut chairs = party.tables.iter().flat_map(|table| &table.chairs);
            chairs.any(|chair| chair.sitter == Sitter::Person(person))
        };
        host.came.iter().find_map(|(person, (address, _))| {
            let new = party
                .person(*person)
                .filter(|new| new.here && !sits(new.id))?;
            let was = party.people.iter().find(|one| {
                !one.here
                    && one.id != party.host
                    && !host.others.contains(&(new.id, one.id))
                    && alike(&new.name, &one.name)
            })?;
            Some(Same {
                person: new.id,
                was: was.id,
                name: was.name.clone(),
                address: *address,
            })
        })
    }

    /// Tells the table when a game with this player in it begins.
    fn sit(&mut self, desk: &Desk) {
        let Some(party) = &self.party else { return };
        let plays = |table: &baylee_party_wire::room::TableView| {
            let seat = table.chair_of(party.you)?;
            let stand_in = table.chairs.get(usize::from(seat))?.stand_in;
            (table.state == TableState::Playing && !stand_in).then_some((table.id, seat))
        };
        let games: Vec<_> = party.tables.iter().filter_map(plays).collect();
        // Somebody can sit at two tables. The game that runs goes first.
        if games.iter().any(|(table, _)| Some(*table) == self.playing) {
            return;
        }
        self.playing = games.first().map(|(table, _)| *table);
        if let Some((table, seat)) = games.first().copied() {
            desk.begins(LanTable {
                table,
                seat,
                call: SeatCall {
                    address: self.address,
                    inside: self.me.clone(),
                    place: Place::Seat(table),
                    runtime: Handle::current(),
                },
            });
        }
    }

    fn show(&mut self, desk: &Desk) {
        // Before the first word of the room the page says that it is on the way.
        let Some(party) = self.party.clone() else {
            return;
        };
        let door = match &mut self.host {
            None => None,
            Some(host) => match host.door() {
                Some(door) => Some(door),
                None => return,
            },
        };
        desk.show(Page::Inside(Box::new(page::Inside {
            party,
            calling: self.lost.is_some(),
            door,
            same: self.same.clone(),
            waiting: !self.asked.is_empty(),
            refused: self.refused,
            playing: self.playing,
        })));
    }
}

impl Host {
    pub fn new(helm: Helm, records: Records, firewall: Option<Firewall>) -> Self {
        Self {
            helm,
            watch: Watch::new(firewall),
            records,
            door: None,
            bolt: Bolt::default(),
            shown: None,
            between: None,
            came: BTreeMap::new(),
            others: BTreeSet::new(),
            ending: false,
        }
    }

    fn look_at(&mut self, door: host::Door) {
        let host::Door {
            code,
            locked,
            guessed,
            crowded,
            heard,
            mut networks,
        } = door;
        for network in &mut networks {
            network.name = text::line(&network.name, text::PARTY);
        }
        let here = networks.iter().find(|network| network.open);
        self.watch.at(here.map(|network| network.address));
        self.between = (heard == Heard::Waiting).then(|| self.between.unwrap_or_else(Instant::now));
        self.door = Some(Door {
            way: match code {
                _ if guessed => Way::Guessed,
                _ if locked => Way::Locked,
                Some(code) => Way::Open(code),
                None => Way::NewCode,
            },
            crowded,
            wall: None,
            heard,
            networks,
        });
    }

    /// What an order of the host's does to the bolt, and whether the program hears of it.
    fn pressed(&mut self, order: &Order) -> bool {
        match order {
            Order::Lock => {
                self.bolt = Bolt {
                    by_host: true,
                    by_wall: false,
                };
            }
            // Each opens the door. Behind a wall it stays shut, and opens with a new code
            // when the wall is gone.
            Order::Unlock | Order::NewCode => {
                let walled = self.bolt.by_wall || self.watch.wall().is_some();
                self.bolt = Bolt {
                    by_host: false,
                    by_wall: walled,
                };
                return !walled;
            }
            _ => {}
        }
        true
    }

    /// Locks the door while something keeps guests out, and opens it afterwards. Until
    /// it is known how it stands at another address, it stays as it is.
    async fn guard(&mut self) {
        let Some(door) = self.door.as_ref().filter(|_| self.watch.knows()) else {
            return;
        };
        let locked = locked(&door.way);
        let order = match (self.watch.wall(), self.bolt) {
            // One that locked itself needs nothing, and nothing opens it but its host.
            (Some(_), bolt) if !locked && bolt == Bolt::default() => Order::Lock,
            (None, Bolt { by_wall: true, .. }) => Order::Unlock,
            _ => return,
        };
        self.bolt.by_wall = order == Order::Lock;
        // The host pressed nothing, so nobody waits for the answer.
        self.helm.order(order).await;
    }

    /// When the page changes without anything being said: the network counts as gone, or
    /// a newcomer is new no longer and their address is forgotten.
    fn due(&self) -> Option<Instant> {
        let known = self.came.values().map(|(_, since)| *since + NEW);
        known.chain(self.settles()).min()
    }

    /// When the page has to say that the party is on no network, if that is ahead.
    fn settles(&self) -> Option<Instant> {
        let at = self.between? + SETTLES;
        (at > Instant::now()).then_some(at)
    }

    /// The door to show, once it is known whether guests get to it. While the party moves
    /// it stays where it was, and what keeps guests out is shown with the door locked.
    fn door(&mut self) -> Option<Door> {
        let mut door = self.door.clone().filter(|_| self.watch.knows())?;
        door.wall = self.watch.wall();
        if door.wall.is_some() && !locked(&door.way) {
            return self.shown.clone();
        }
        if self.settles().is_some() {
            let before = self.shown.as_ref()?;
            door.heard = before.heard;
            door.networks.clone_from(&before.networks);
        }
        self.shown = Some(door.clone());
        Some(door)
    }
}

/// Whether nobody new comes in, whoever locked it.
const fn locked(way: &Way) -> bool {
    matches!(way, Way::Locked | Way::Guessed)
}

/// Whether two people typed the same name. The party gives the second a number.
fn alike(one: &str, other: &str) -> bool {
    let typed = |name: &str| {
        let (typed, number) = name.rsplit_once('-').unwrap_or((name, ""));
        let number = number.parse().unwrap_or(0_usize);
        let given = (2..=baylee_party_wire::limits::PEOPLE + 1).contains(&number);
        if given { typed } else { name }.to_ascii_lowercase()
    };
    let (one, other) = (typed(one), typed(other));
    // A long name loses its end to the number.
    let cut = one.len().min(other.len());
    one == other || cut + 3 >= text::PERSON && one[..cut] == other[..cut]
}

#[cfg(test)]
mod tests {
    use super::alike;

    #[test]
    fn a_number_from_the_party_makes_no_other_name() {
        assert!(alike("Jonas-2", "Jonas") && alike("jonas", "Jonas-17"));
        assert!(alike("Jonas-3", "Jonas-2"));
        assert!(!alike("Jonas-1", "Jonas") && !alike("Jonas-18", "Jonas"));
        assert!(!alike("Jon", "Jonas") && !alike("Mira", "Jonas"));
        let long = "Wilhelmina-Charlotte-Amy";
        assert!(alike("Wilhelmina-Charlotte-A-2", long));
        assert!(!alike("Wilhelmina-Charlotte-B-2", long));
    }
}
