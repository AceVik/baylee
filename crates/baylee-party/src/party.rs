//! The party itself: one task that owns everything and waits for nobody.
//!
//! Whatever happens arrives here as an [`Event`], one after the other. The rules
//! are in [`crate::tables`], [`crate::people`] and [`crate::guesses`]; this file
//! carries out what they say.

use crate::engine::{Engine, Engines};
use crate::guesses::Guesses;
use crate::people::People;
use crate::queue::Queue;
use crate::reach::{Choice, Network};
use crate::strangers::Strangers;
use crate::tables::{Answered, Asker, Effect, Tables};
use baylee_party_trust::JoinCode;
use baylee_party_trust::host::{CodeLock, HostKey, Pending};
use baylee_party_trust::knock::Door as LockId;
use baylee_party_wire::Versions;
use baylee_party_wire::door::{Hello, Pass, Standing, Turned};
use baylee_party_wire::host::{Door, FromParty, News, Order, Ordered, ShownCode};
use baylee_party_wire::limits::WAITING_BYTES;
use baylee_party_wire::opening::{Opening, Place, Reply};
use baylee_party_wire::room::{Bye, PartyView, Refusal, Request, Tell};
use baylee_party_wire::table::{FromTable, Message, ToTable};
use baylee_worker::Limits;
use std::collections::{BTreeMap, VecDeque};
use std::net::{IpAddr, Ipv4Addr};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::task::JoinSet;
use uuid::Uuid;

/// The people see the party at most this often. Whatever changed meanwhile is
/// in the next one: nobody can make the program describe itself faster.
const SHOWN_EVERY: Duration = Duration::from_millis(100);

/// How long the host reads that the door is crowded after it last was.
const CROWDED_FOR: Duration = Duration::from_secs(30);

/// Something that happened.
pub(crate) enum Event {
    /// The host wants something.
    Ordered(Ordered),
    /// The host's client is gone.
    ClientGone,
    /// Somebody is at the door.
    Greet {
        from: IpAddr,
        reply: oneshot::Sender<Hello>,
    },
    /// They try a code. The answer is `None` when they may not.
    Knock {
        from: IpAddr,
        knock: Vec<u8>,
        reply: oneshot::Sender<Option<Trying>>,
    },
    /// They proved it.
    Proven {
        from: IpAddr,
        round: u64,
        name: String,
        reply: oneshot::Sender<Result<(u32, Pass), Turned>>,
    },
    /// Somebody shows a pass.
    Open {
        from: IpAddr,
        opening: Opening,
        reply: oneshot::Sender<Result<Entry, Reply>>,
    },
    /// Somebody in the room wants something.
    Asked { connection: u64, request: Request },
    /// A table's engine said something.
    Table {
        table: Uuid,
        said: Message<FromTable>,
    },
    /// A table's engine is gone.
    EngineGone { table: Uuid },
    /// This computer is on other networks now.
    Moved(Vec<Network>),
    /// The party is heard on this network now, or on none.
    Heard(Option<Network>),
    /// Strangers were turned away because there are too many.
    Crowded,
    /// The code of this round is ready to be shown.
    Coded {
        round: u64,
        made: Option<(JoinCode, Box<CodeLock>)>,
    },
}

/// One counted try of the code.
pub(crate) struct Trying {
    pub round: u64,
    pub pending: Pending,
    pub answer: Vec<u8>,
}

/// A place somebody took with their pass. Dropping it gives the place back.
pub(crate) struct Entry {
    pub connection: u64,
    /// What is to be written to them.
    pub queue: Queue,
    /// Their seat, and where their frames go. `None` in the room.
    pub seat: Option<(u8, mpsc::Sender<Message<ToTable>>)>,
    gone: mpsc::UnboundedSender<u64>,
}

impl Drop for Entry {
    fn drop(&mut self) {
        // Without a bound, because this cannot wait: one word a connection.
        let _ = self.gone.send(self.connection);
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum At {
    Room,
    Seat(Uuid, u8),
}

struct Connection {
    person: u32,
    from: IpAddr,
    at: At,
    queue: Queue,
}

/// Whether anybody can come in.
enum Way {
    /// The code is being made: a second of one core.
    Making,
    Open {
        code: JoinCode,
        lock: Box<CodeLock>,
    },
    Locked {
        guessed: bool,
    },
}

/// What a party begins with.
pub(crate) struct Start<E> {
    pub versions: Versions,
    pub name: String,
    pub key: Arc<HostKey>,
    pub networks: Vec<Network>,
    /// Which network the program is to listen on.
    pub wanted: watch::Sender<Option<Network>>,
    pub strangers: Strangers,
    pub engines: E,
    pub limits: Limits,
    pub news: Queue,
}

pub(crate) struct Party<E> {
    id: Uuid,
    start: Start<E>,
    people: People,
    host: u32,
    tables: Tables,
    guesses: Guesses,
    way: Way,
    round: u64,
    choice: Choice,
    /// The network it is heard on.
    heard: Option<Network>,
    /// When strangers were last turned away.
    crowded: Option<Instant>,
    connections: BTreeMap<u64, Connection>,
    last_connection: u64,
    gone: mpsc::UnboundedSender<u64>,
    engines: BTreeMap<Uuid, Engine>,
    owners: JoinSet<()>,
    events: mpsc::Sender<Event>,
    /// Whether somebody has not seen the party as it is.
    stale: bool,
}

impl<E: Engines> Party<E> {
    /// A party with its host in it. The host's pass, for its own client.
    pub fn new(
        start: Start<E>,
        host: &str,
        events: mpsc::Sender<Event>,
        gone: mpsc::UnboundedSender<u64>,
    ) -> Result<(Self, Pass), Turned> {
        let mut people = People::default();
        let (host, pass) = people.admit(host, Ipv4Addr::LOCALHOST.into(), Instant::now())?;
        // It is their party: nobody waits for them to come to it.
        people.keep(host);
        let party = Self {
            id: Uuid::now_v7(),
            start,
            people,
            host,
            tables: Tables::default(),
            guesses: Guesses::default(),
            way: Way::Making,
            round: 0,
            choice: Choice::default(),
            heard: None,
            crowded: None,
            connections: BTreeMap::new(),
            last_connection: 0,
            gone,
            engines: BTreeMap::new(),
            owners: JoinSet::new(),
            events,
            stale: false,
        };
        Ok((party, pass))
    }

    /// Opens the door and runs the party until its host ends it or is gone.
    pub async fn run(
        mut self,
        port: u16,
        pass: Pass,
        mut events: mpsc::Receiver<Event>,
        mut gone: mpsc::UnboundedReceiver<u64>,
    ) {
        self.tell_host(News::Begun {
            party: self.id,
            port,
            key: *self.start.key.id().as_bytes(),
            person: self.host,
            pass,
        });
        self.go_where_it_belongs();
        self.new_code();
        let mut shown = Instant::now();
        loop {
            let event = tokio::select! {
                event = events.recv() => event,
                Some(connection) = gone.recv() => {
                    self.connection_gone(connection);
                    continue;
                }
                () = tokio::time::sleep_until((shown + SHOWN_EVERY).into()), if self.stale => {
                    self.show();
                    shown = Instant::now();
                    continue;
                }
                () = tokio::time::sleep_until((self.crowded.unwrap_or(shown) + CROWDED_FOR).into()),
                    if self.crowded.is_some() =>
                {
                    self.crowded = None;
                    self.show_door();
                    continue;
                }
                // Owners that are done are let go of.
                Some(_) = self.owners.join_next() => continue,
            };
            match event {
                None | Some(Event::ClientGone) => break,
                Some(event) => {
                    if self.happened(event).is_break() {
                        break;
                    }
                }
            }
        }
        self.end(&mut events).await;
    }

    /// The last words to everybody, and no engine left behind.
    async fn end(mut self, events: &mut mpsc::Receiver<Event>) {
        for connection in self.connections.values() {
            if connection.at == At::Room {
                let bye = Tell::Bye(Bye::Ended);
                connection.queue.put(bye.write().into_bytes());
            }
            connection.queue.finish();
        }
        self.engines.clear();
        // Owners say goodbye to a party that does not listen any more.
        events.close();
        while self.owners.join_next().await.is_some() {}
    }

    fn happened(&mut self, event: Event) -> std::ops::ControlFlow<()> {
        match event {
            Event::ClientGone => return std::ops::ControlFlow::Break(()),
            Event::Ordered(Ordered { id, order }) => {
                if order == Order::End {
                    self.tell_host(News::Done { id });
                    return std::ops::ControlFlow::Break(());
                }
                self.ordered(id, order);
            }
            Event::Greet { from, reply } => {
                let _ = reply.send(self.hello(from));
            }
            Event::Knock { from, knock, reply } => {
                let _ = reply.send(self.knock(from, &knock));
            }
            Event::Proven {
                from,
                round,
                name,
                reply,
            } => {
                let admitted = self.proven(from, round, &name);
                if let Err(Ok((person, _))) = reply.send(admitted) {
                    // They hung up over it and will never know their pass.
                    self.gone_for_good(person);
                }
            }
            Event::Open {
                from,
                opening,
                reply,
            } => {
                let person = self.people.by_pass(&opening.pass);
                let now = Instant::now();
                if self.reaches(from)
                    && person.is_none_or(|person| self.people.may_open(person, now))
                {
                    // An entry nobody takes says so itself when it is dropped.
                    let _ = reply.send(self.open(person, from, opening.place));
                }
            }
            Event::Asked {
                connection,
                request,
            } => self.asked(connection, request),
            Event::Table { table, said } => self.table_said(table, said),
            Event::EngineGone { table } => {
                if self.engines.remove(&table).is_some() {
                    let mut out = Vec::new();
                    self.tables.engine_gone(table, &mut out);
                    self.carry_out(out);
                }
            }
            Event::Moved(networks) => {
                if self.start.networks != networks {
                    self.start.networks = networks;
                    self.go_where_it_belongs();
                    self.show_door();
                }
            }
            Event::Heard(network) => {
                self.heard = network;
                self.show_door();
            }
            Event::Crowded => {
                let new = self.crowded.replace(Instant::now()).is_none();
                if new {
                    self.show_door();
                }
            }
            Event::Coded { round, made } => {
                if round == self.round && matches!(self.way, Way::Making) {
                    self.way = match made {
                        Some((code, lock)) => Way::Open { code, lock },
                        None => Way::Locked { guessed: false },
                    };
                    self.show_door();
                }
            }
        }
        std::ops::ControlFlow::Continue(())
    }

    // ---- The door -------------------------------------------------------

    /// Another code. Until it is made nobody can come in.
    fn new_code(&mut self) {
        self.round += 1;
        self.guesses.renewed();
        self.way = Way::Making;
        self.show_door();
        let (round, key) = (self.round, self.start.key.clone());
        let id = LockId {
            party: self.id,
            round,
        };
        let events = self.events.clone();
        tokio::task::spawn_blocking(move || {
            let made = JoinCode::generate()
                .and_then(|code| CodeLock::new(&code, &key, id).map(|lock| (code, Box::new(lock))))
                .ok();
            let _ = events.blocking_send(Event::Coded { round, made });
        });
    }

    fn lock(&mut self, guessed: bool) {
        // Another round: whoever is in the middle of a proof is too late.
        self.round += 1;
        self.way = Way::Locked { guessed };
        self.show_door();
    }

    fn show_door(&mut self) {
        let door = Door {
            code: match &self.way {
                Way::Open { code, .. } => Some(ShownCode(code.shown().to_string())),
                _ => None,
            },
            locked: matches!(self.way, Way::Locked { .. }),
            guessed: matches!(self.way, Way::Locked { guessed: true }),
            crowded: self.crowded.is_some(),
            heard: self
                .choice
                .standing(self.heard.as_ref(), &self.start.networks),
            networks: {
                let open = self.heard.as_ref().map(|network| network.address);
                let all = self.start.networks.iter();
                all.map(|network| network.view(open)).collect()
            },
        };
        self.tell_host(News::Door(door));
        self.stale = true;
    }

    /// Has the program listen on the network the party is on.
    fn go_where_it_belongs(&mut self) {
        let network = self.choice.of(&self.start.networks).cloned();
        self.start.wanted.send_if_modified(|wanted| {
            let changed = *wanted != network;
            *wanted = network;
            changed
        });
    }

    /// Holds the party on another network. Nobody stays who came over the old one:
    /// the host may have picked it by mistake.
    fn move_to(&mut self, address: Ipv4Addr) -> Result<(), Refusal> {
        if !self.choice.pick(address, &self.start.networks) {
            return Err(Refusal::NotNow);
        }
        self.go_where_it_belongs();
        let network = self.start.wanted.borrow().clone();
        for one in self.connections.values() {
            if !network.as_ref().is_some_and(|new| new.holds(one.from)) && !one.from.is_loopback() {
                one.queue.finish();
            }
        }
        Ok(())
    }

    /// Whether somebody there is on the party's network still, or at this computer.
    fn reaches(&self, from: IpAddr) -> bool {
        let network = self.start.wanted.borrow();
        from.is_loopback() || network.as_ref().is_some_and(|network| network.holds(from))
    }

    /// Somebody is not at the party any more.
    fn gone_for_good(&mut self, person: u32) {
        self.people.remove(person);
        self.start.strangers.forget(person);
    }

    /// Lets go of those who proved the code and never came in.
    fn give_up_waiting(&mut self, from: Option<IpAddr>) {
        for person in self.people.give_up(from, Instant::now()) {
            self.start.strangers.forget(person);
        }
    }

    fn hello(&mut self, from: IpAddr) -> Hello {
        self.give_up_waiting(None);
        let wait = self.guesses.wait(from, Instant::now());
        let standing = match (&self.way, wait) {
            (Way::Locked { .. }, _) => Standing::Locked,
            _ if self.people.full() => Standing::Full,
            (_, Some(wait)) => {
                Standing::Wait(u16::try_from(wait.as_secs() + 1).unwrap_or(u16::MAX))
            }
            (Way::Making, None) => Standing::Wait(1),
            (Way::Open { .. }, None) => Standing::Open,
        };
        Hello {
            versions: self.start.versions.clone(),
            party: self.id,
            round: self.round,
            standing,
            name: self.start.name.clone(),
            host: self.people.name(self.host).unwrap_or_default().to_owned(),
        }
    }

    fn knock(&mut self, from: IpAddr, knock: &[u8]) -> Option<Trying> {
        let Way::Open { lock, .. } = &self.way else {
            return None;
        };
        if self.people.full() || !self.guesses.begin(from, Instant::now()) {
            return None;
        }
        let answered = lock.answer(knock).ok();
        let round = self.round;
        if self.guesses.exhausted() {
            self.lock(true);
        }
        answered.map(|(pending, answer)| Trying {
            round,
            pending,
            answer,
        })
    }

    fn proven(&mut self, from: IpAddr, round: u64, name: &str) -> Result<(u32, Pass), Turned> {
        if round != self.round {
            return Err(Turned::Closed);
        }
        self.guesses.right(from);
        self.give_up_waiting(Some(from));
        let admitted = self.people.admit(name, from, Instant::now())?;
        self.start.strangers.know(admitted.0, from);
        Ok(admitted)
    }

    // ---- Connections ----------------------------------------------------

    fn open(&mut self, person: Option<u32>, from: IpAddr, place: Place) -> Result<Entry, Reply> {
        let person = person.ok_or(Reply::Unknown)?;
        let at = match place {
            Place::Room => At::Room,
            Place::Seat(table) => {
                let seat = self.tables.seat(table, person).ok_or(Reply::NoSeat)?;
                At::Seat(table, seat)
            }
        };
        let seat = match at {
            At::Room => None,
            At::Seat(table, seat) => {
                let engine = self.engines.get(&table).ok_or(Reply::NoSeat)?;
                Some((seat, engine.frames.clone()))
            }
        };
        // The newer connection wins: the older one may be a dead network's.
        self.connections.retain(|_, one| {
            let replaced = one.person == person && one.at == at;
            if replaced {
                one.queue.finish();
            }
            !replaced
        });
        self.last_connection += 1;
        let connection = self.last_connection;
        let queue = Queue::new(WAITING_BYTES);
        self.connections.insert(
            connection,
            Connection {
                person,
                from,
                at,
                queue: queue.clone(),
            },
        );
        self.people.set_here(person, true);
        self.stale = true;
        self.start.strangers.know(person, from);
        match at {
            At::Room => {
                queue.put_newest(self.party(person));
                if person != self.host {
                    self.tell_host(News::Came {
                        person,
                        address: from,
                    });
                }
            }
            At::Seat(table, seat) => {
                self.carry_out(vec![Effect::Say(table, ToTable::Attached { seat })]);
            }
        }
        Ok(Entry {
            connection,
            queue,
            seat,
            gone: self.gone.clone(),
        })
    }

    fn connection_gone(&mut self, connection: u64) {
        // Not there: replaced or removed, and dealt with then.
        let Some(gone) = self.connections.remove(&connection) else {
            return;
        };
        let here = self
            .connections
            .values()
            .any(|one| one.person == gone.person);
        self.people.set_here(gone.person, here);
        if !here {
            self.start.strangers.away(gone.person, Instant::now());
        }
        self.stale = true;
        if let At::Seat(table, seat) = gone.at {
            self.carry_out(vec![Effect::Say(
                table,
                ToTable::Detached { seat, left: false },
            )]);
        }
    }

    /// Ends every connection of somebody, the room's with a last word.
    fn hang_up(&mut self, person: u32, bye: Option<Bye>) {
        self.connections.retain(|_, one| {
            if one.person != person {
                return true;
            }
            if let (At::Room, Some(bye)) = (one.at, bye) {
                one.queue.put(Tell::Bye(bye).write().into_bytes());
            }
            one.queue.finish();
            false
        });
        self.people.set_here(person, false);
        self.start.strangers.away(person, Instant::now());
    }

    /// Shows everybody the party as it is.
    fn show(&mut self) {
        self.stale = false;
        for connection in self.connections.values() {
            if connection.at == At::Room {
                connection.queue.put_newest(self.party(connection.person));
            }
        }
    }

    fn party(&self, person: u32) -> Vec<u8> {
        Tell::Party(Box::new(PartyView {
            party: self.id,
            name: self.start.name.clone(),
            you: person,
            host: self.host,
            locked: matches!(self.way, Way::Locked { .. }),
            people: self.people.list(),
            tables: self.tables.view(person, self.host),
        }))
        .write()
        .into_bytes()
    }

    // ---- Requests and orders --------------------------------------------

    fn asked(&mut self, connection: u64, Request { id, ask }: Request) {
        // A request that was on its way when its connection was replaced or
        // its person removed is nobody's.
        let Some(person) = self.connections.get(&connection).map(|one| one.person) else {
            return;
        };
        let asker = Asker::Guest(connection, id);
        let mut out = Vec::new();
        let answered = self.tables.ask(person, asker, ask, self.host, &mut out);
        self.answer(asker, answered, out);
    }

    fn answer(&mut self, asker: Asker, answered: Result<Answered, Refusal>, mut out: Vec<Effect>) {
        match answered {
            Ok(Answered::Later) => {}
            Ok(Answered::Now) => out.push(Effect::Answer(asker, Ok(()))),
            Err(why) => out.push(Effect::Answer(asker, Err(why))),
        }
        self.stale = true;
        self.carry_out(out);
    }

    fn ordered(&mut self, id: u32, order: Order) {
        let (asker, host) = (Asker::Host(id), self.host);
        let mut out = Vec::new();
        let answered = self.order(asker, host, order, &mut out);
        self.answer(asker, answered, out);
    }

    fn order(
        &mut self,
        asker: Asker,
        host: u32,
        order: Order,
        out: &mut Vec<Effect>,
    ) -> Result<Answered, Refusal> {
        let tables = &mut self.tables;
        match order {
            // Answered where the party ends.
            Order::End => {}
            Order::Lock => {
                if !matches!(self.way, Way::Locked { .. }) {
                    self.lock(false);
                }
            }
            Order::Unlock | Order::NewCode => self.new_code(),
            Order::Remove { person } => {
                if person == host || !self.people.contains(person) {
                    return Err(Refusal::NotNow);
                }
                self.hang_up(person, Some(Bye::Removed));
                self.gone_for_good(person);
                self.tables.removed(person, host, out);
                // They know the code.
                if !matches!(self.way, Way::Locked { .. }) {
                    self.new_code();
                }
            }
            Order::Same { person, was } => {
                if was == host || tables.sits(person) || !self.people.same(person, was) {
                    return Err(Refusal::NotNow);
                }
                tables.hand_over(was, person);
                self.start.strangers.forget(was);
            }
            Order::Network { address } => self.move_to(address)?,
            Order::OpenTable { chairs } => tables.open(chairs, out)?,
            Order::CloseTable { table } => tables.close(table, out)?,
            Order::Configure {
                table,
                chairs,
                setup,
            } => tables.configure(table, chairs, *setup, host, out)?,
            Order::House {
                table,
                chair,
                level,
                deck,
            } => {
                let deck = deck.map(|deck| *deck);
                return tables.house((table, chair), level, deck, asker, host, out);
            }
            Order::Free { table, chair } => tables.free_chair((table, chair), host, out)?,
            Order::Team { table, chair, team } => tables.team((table, chair), team, host, out)?,
            Order::NameTeam { table, command } => tables.name_team(table, &command)?,
            Order::Places { table, command } => tables.places(table, host, command, out)?,
            Order::Start { table } => {
                let people = &self.people;
                let name = |person| people.name(person).unwrap_or_default().to_owned();
                tables.start(table, asker, name, out)?;
                return Ok(Answered::Later);
            }
            Order::LetHousePlay { table, chair } => {
                let connected = self
                    .connections
                    .values()
                    .any(|one| one.at == At::Seat(table, chair));
                tables.let_house_play((table, chair), connected, out)?;
            }
            Order::Again { table } => tables.again(table, out)?,
        }
        Ok(Answered::Now)
    }

    // ---- Tables ---------------------------------------------------------

    fn table_said(&mut self, table: Uuid, said: Message<FromTable>) {
        if !self.engines.contains_key(&table) {
            return;
        }
        match said {
            Message::Said(said) => {
                let mut out = Vec::new();
                self.tables.heard(table, said, self.host, &mut out);
                self.stale = true;
                self.carry_out(out);
            }
            Message::Frame { seat, frame } => {
                let at = At::Seat(table, seat);
                if let Some(one) = self.connections.values().find(|one| one.at == at) {
                    // Too slow: cut off, and gone in a moment.
                    let _ = one.queue.put(frame);
                }
            }
            Message::Record(piece) => {
                let record = FromParty::Record { table, piece };
                if let Ok(record) = record.write() {
                    self.start.news.put(record);
                }
            }
            // The owner's own business.
            Message::Work(_) => {}
        }
    }

    /// Does what the tables decided, in their order.
    fn carry_out(&mut self, effects: Vec<Effect>) {
        let mut effects = VecDeque::from(effects);
        while let Some(effect) = effects.pop_front() {
            match effect {
                Effect::Engine(table) => {
                    let (engine, owned) = Engine::new(table);
                    self.engines.insert(table, engine);
                    let started = self.start.engines.start();
                    let (events, limits) = (self.events.clone(), self.start.limits);
                    self.owners.spawn(owned.run(started, events, limits));
                }
                Effect::NoEngine(table) => drop(self.engines.remove(&table)),
                Effect::Say(table, said) => {
                    let Some(engine) = self.engines.get(&table) else {
                        continue;
                    };
                    if !engine.say(said) {
                        self.engines.remove(&table);
                        let mut out = Vec::new();
                        self.tables.engine_gone(table, &mut out);
                        self.stale = true;
                        effects.extend(out);
                    }
                }
                Effect::Unseat(table, seat) => {
                    self.connections.retain(|_, one| {
                        let unseated = matches!(one.at, At::Seat(at, chair)
                            if at == table && seat.is_none_or(|seat| seat == chair));
                        if unseated {
                            one.queue.finish();
                        }
                        !unseated
                    });
                }
                Effect::Answer(Asker::Host(id), answer) => self.tell_host(match answer {
                    Ok(()) => News::Done { id },
                    Err(why) => News::Refused { id, why },
                }),
                Effect::Answer(Asker::Guest(connection, id), answer) => {
                    if let Some(one) = self.connections.get(&connection) {
                        let tell = match answer {
                            Ok(()) => Tell::Done { id },
                            Err(why) => Tell::Refused { id, why },
                        };
                        one.queue.put(tell.write().into_bytes());
                    }
                }
            }
        }
    }

    fn tell_host(&self, news: News) {
        if let Ok(news) = FromParty::News(news).write() {
            self.start.news.put(news);
        }
    }
}
