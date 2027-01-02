//! The thread a call runs on.
//!
//! Everything a call is made of happens there, one thing after the other:
//! what the player wants, letters, datagrams and sound. Each has the time it
//! came at, and nothing waits for the game's pictures.

use std::io;
use std::net::IpAddr;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex, PoisonError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use baylee_call::ring::{Device, End, Stage};
use baylee_call::talk::{Deed, State, Talk};
use baylee_call::voice::Treatment;
use baylee_call::wire::Coding;
use uuid::Uuid;

use crate::film::{Cinema, Films, Glass, Picture, Shown};
use crate::first::Punctual;
use crate::net::{self, Came, Door, FURTHER, Net, Seat};
use crate::sound::{Booth, Devices, Level, Sound, Wish};

/// The sound networks keep whole frames on the stack.
const STACK: usize = 8 << 20;
/// How often the devices and the own addresses are looked at during a call.
const LOOKS: Duration = Duration::from_secs(1);
/// How often the game gets to see how the call does.
const SHOWS: Duration = Duration::from_millis(50);
/// Without a call nothing has to happen sooner.
const RESTS: Duration = Duration::from_secs(5);
/// How soon the server may be asked again for gateways.
const ASKS: Duration = Duration::from_secs(8);
/// How often it is asked while the call goes over one: its word holds for ten
/// minutes.
const RENEWS: Duration = Duration::from_secs(180);
/// How many things are done before the sound has its turn again.
const AT_ONCE: usize = 64;

/// What the player wants, and what came by post.
pub enum Order {
    /// Calls a person on all their devices.
    Ring {
        /// The call's name, a version 7 UUID.
        id: Uuid,
        /// All of one person.
        devices: Vec<Device>,
        /// With pictures.
        film: bool,
    },
    /// Takes the call that rings.
    Take,
    /// Declines, takes the ring back or hangs up.
    Leave,
    /// The microphone off or on.
    Mute(bool),
    /// The camera on or off, for the call that is there or the next one. It is
    /// off again when that is over, and never on before a call is taken.
    Film(bool),
    /// The camera, at once. None is the one that looks at whoever sits there.
    Through(Option<String>),
    /// A letter from somebody who may call, opened.
    Letter {
        /// Who sealed it.
        from: Device,
        /// What it says.
        letter: Vec<u8>,
    },
    /// The account shows itself as away.
    Hide(bool),
    /// What is done to the own voice, from the next call on.
    Treat(Treatment),
    /// The devices, at once.
    Use(Wish),
    /// Opens the microphone also without a call, so that [`Look::level`] shows
    /// what it hears. Nothing is kept of it or sent.
    Listen(bool),
    /// Whether the other side may see the own addresses, from the next call
    /// on. If not, the call goes through the server.
    Direct(bool),
    /// The server's answer to [`News::Way`].
    Way {
        /// The call it was asked for.
        call: Uuid,
        /// The gateways it may go over, the best first. The other end is given
        /// the same.
        doors: Vec<Door>,
    },
}

/// What happened.
#[derive(Clone, Debug)]
pub enum News {
    /// Seal this for these devices, and send it.
    Tell {
        /// Who shall read it.
        to: Vec<Device>,
        /// What it says.
        letter: Vec<u8>,
    },
    /// The call stands here now; none goes on at `None`.
    Stage(Option<Stage>),
    /// Somebody calls.
    Ringing {
        /// Who.
        tag: u32,
        /// With pictures.
        film: bool,
    },
    /// Ask the server which gateways this call may go over, and say it with
    /// [`Order::Way`].
    Way {
        /// The call.
        call: Uuid,
        /// The gateway it goes over now.
        at: Option<String>,
    },
    /// It rings at the other side.
    Reached,
    /// It is over.
    Over(End),
    /// Leave a line for them that they missed a call.
    Missed {
        /// Who.
        tag: u32,
        /// With pictures.
        film: bool,
    },
}

/// How a call does at this moment.
#[derive(Clone, Copy, Debug, Default)]
pub struct Look {
    /// Who with.
    pub with: Option<u32>,
    /// The line and the other side.
    pub state: Option<State>,
    /// The devices.
    pub level: Level,
    /// It goes through the server.
    pub relayed: bool,
    /// Somebody speaks into the microphone, be it off or not.
    pub speaks: bool,
    /// What the microphone needed, for the next call's [`Treatment::gain`].
    pub gain: Option<f32>,
    /// The pictures.
    pub film: Shown,
}

/// What reaches the thread.
pub(crate) enum Word {
    Order(Order),
    Came(Came),
    /// What a gateway answered to who asked it for a place in that turn.
    Entered {
        turn: u64,
        gateway: String,
        seat: Option<Seat>,
    },
    Devices(Devices),
    Addresses(Vec<IpAddr>),
    /// A picture of the own camera, taken at `at` (1/90 000 s).
    Filmed {
        coding: Coding,
        at: u64,
        bytes: Vec<u8>,
    },
    /// What its pictures would like to weigh, in bits a second.
    Wants(u64),
    Over,
}

/// What the thread asks of the one that may wait.
enum Errand {
    Open(Wish),
    Close,
}

/// The calls of one account on this machine.
pub struct Phone {
    words: Sender<Word>,
    news: Receiver<News>,
    look: Arc<Mutex<Look>>,
    glass: Arc<Glass>,
    desk: Option<JoinHandle<()>>,
}

impl Phone {
    /// For the account with this tag. Without `cinema` nobody is seen. `sound`
    /// is asked on a thread of its own. `wake` is called whenever there is
    /// news, on the call's own thread, so it must not wait.
    ///
    /// # Errors
    ///
    /// When the system gives no more threads.
    pub fn new<S: Sound + 'static>(
        tag: u32,
        cinema: Option<Cinema>,
        sound: impl FnOnce() -> S + Send + 'static,
        wake: impl Fn() + Send + 'static,
    ) -> io::Result<Self> {
        let (words, to_desk) = mpsc::channel();
        let (tell, news) = mpsc::channel();
        let (errands, to_runner) = mpsc::channel();
        let look = Arc::<Mutex<Look>>::default();
        let back = words.clone();
        std::thread::Builder::new()
            .name("call devices".into())
            .spawn(move || run_errands(&mut sound(), &to_runner, &back))?;
        let codings = cinema.as_ref().map_or_else(Vec::new, Cinema::codings);
        let glass = Arc::<Glass>::default();
        let films = cinema.map(|cinema| Films::new(cinema, words.clone(), glass.clone()));
        let (net, seen) = (Net::new(words.clone()), look.clone());
        let desk = std::thread::Builder::new()
            .name("call".into())
            .stack_size(STACK)
            .spawn(move || {
                crate::first::go();
                let now = Instant::now();
                Desk {
                    talk: Talk::new(tag, &codings),
                    films,
                    tag,
                    asked: None,
                    seeks: None,
                    net,
                    booth: Booth::default(),
                    wish: Wish::default(),
                    talks: false,
                    listens: false,
                    on: false,
                    punctual: None,
                    wait: now,
                    sound: now,
                    shows: now,
                    errands,
                    tell,
                    wake: Box::new(wake),
                    look: seen,
                }
                .run(&to_desk);
            })?;
        Ok(Self {
            words,
            news,
            look,
            glass,
            desk: Some(desk),
        })
    }

    /// Asks for something.
    pub fn order(&self, order: Order) {
        let _ = self.words.send(Word::Order(order));
    }

    /// The next thing that happened.
    #[must_use]
    pub fn news(&self) -> Option<News> {
        self.news.try_recv().ok()
    }

    /// How the call does.
    #[must_use]
    pub fn look(&self) -> Look {
        *self.look.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The other side's picture that is to be seen now, if it is not the one
    /// that was taken last. Asked before each picture the game draws; `old`
    /// gives the memory of an earlier one back.
    #[must_use]
    pub fn theirs(&self, old: Option<Vec<u8>>) -> Option<Picture> {
        self.glass.theirs(old)
    }

    /// The same of the own camera: small, and not as in a mirror.
    #[must_use]
    pub fn own(&self, old: Option<Vec<u8>>) -> Option<Picture> {
        self.glass.own(old)
    }

    /// How many pixels the other side's whole picture takes on the glass, if
    /// it is seen at all: nothing larger is asked for. Costs nothing when it
    /// stays as it was.
    pub fn room(&self, room: (u32, u32)) {
        self.glass.room(room);
    }

    /// Ends whatever goes on, and gives the letters that say so.
    #[must_use]
    pub fn close(mut self) -> Vec<News> {
        self.end();
        self.news.try_iter().collect()
    }

    fn end(&mut self) {
        let _ = self.words.send(Word::Over);
        if let Some(desk) = self.desk.take() {
            let _ = desk.join();
        }
    }
}

impl Drop for Phone {
    fn drop(&mut self) {
        self.end();
    }
}

struct Desk {
    talk: Talk,
    /// Where nobody can be seen there are none.
    films: Option<Films>,
    tag: u32,
    /// For which call the server was asked for gateways, and when.
    asked: Option<(Uuid, Instant)>,
    /// The line has no way, and from then on looks over a second gateway for
    /// one. Most find a direct way before.
    seeks: Option<Instant>,
    net: Net,
    booth: Booth,
    wish: Wish,
    /// A call that was taken needs the devices.
    talks: bool,
    /// The settings do.
    listens: bool,
    /// The devices are on, or on their way.
    on: bool,
    punctual: Option<Punctual>,
    /// When the call has to be looked at, the sound, and the game.
    wait: Instant,
    sound: Instant,
    shows: Instant,
    errands: Sender<Errand>,
    tell: Sender<News>,
    wake: Box<dyn Fn() + Send>,
    look: Arc<Mutex<Look>>,
}

impl Desk {
    fn run(mut self, words: &Receiver<Word>) {
        loop {
            let now = Instant::now();
            if self.wait <= now {
                self.talk.tick(now);
                self.deeds(now);
            }
            if self.on && self.sound <= now {
                self.sound = self.booth.work(&mut self.talk, now);
                self.deeds(now);
            }
            if self.net.wait(self.seeks).is_some_and(|wait| wait <= now) {
                self.net.tick(now, self.seeks);
            }
            if self.seeks.is_some() || self.net.relayed() {
                self.ask(now);
            }
            if self.shows <= now {
                self.show(now);
                self.shows = now + if self.on { SHOWS } else { RESTS };
            }
            let mut next = self.wait.min(self.shows);
            if self.on {
                next = next.min(self.sound);
            }
            let net = self.net.wait(self.seeks);
            next = net.map_or(next, |wait| next.min(wait));
            let mut word = match words.recv_timeout(next.saturating_duration_since(Instant::now()))
            {
                Ok(word) => word,
                Err(RecvTimeoutError::Timeout) => continue,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            for _ in 0..AT_ONCE {
                if matches!(word, Word::Over) {
                    self.talk.leave(Instant::now());
                    self.deeds(Instant::now());
                    return;
                }
                self.hear(word);
                let Ok(one) = words.try_recv() else { break };
                word = one;
            }
        }
    }

    fn hear(&mut self, word: Word) {
        let now = Instant::now();
        match word {
            Word::Came(mut came) => {
                let (ours, new) = self.net.came(&mut came);
                if ours {
                    self.talk.packet(came.at, came.from, came.to, &came.bytes);
                }
                if !new.is_empty() {
                    self.talk.here(&new);
                }
            }
            Word::Filmed { coding, at, bytes } => {
                let gone = self.talk.show(now, at, coding, &bytes);
                if let Some(films) = self.films.as_ref().filter(|_| !gone) {
                    films.lost();
                }
            }
            Word::Wants(bits) => {
                if let Some(films) = &mut self.films {
                    films.wants(&mut self.talk, bits);
                }
            }
            Word::Entered {
                turn,
                gateway,
                seat,
            } => {
                self.net.entered(now, turn, &gateway, seat);
                self.net.tick(now, self.seeks);
            }
            Word::Devices(devices) if self.on => self.booth.set(devices),
            Word::Addresses(all) if self.talks => {
                let changed = self.net.renew(now, &all);
                if changed.gone {
                    self.talk.moved(now);
                } else if !changed.new.is_empty() {
                    self.talk.here(&changed.new);
                }
            }
            // The call they were for is over.
            Word::Devices(_) | Word::Addresses(_) | Word::Over => {}
            Word::Order(order) => self.obey(now, order),
        }
        self.deeds(now);
    }

    fn obey(&mut self, now: Instant, order: Order) {
        match order {
            Order::Ring { id, devices, film } => {
                if !self.talk.ring(now, id, devices, film) {
                    // The game believes that it rings.
                    self.film(self.talk.stage());
                    self.tell(News::Stage(None));
                }
            }
            Order::Take => {
                self.talk.take(now);
            }
            Order::Leave => self.talk.leave(now),
            Order::Mute(mute) => self.talk.mute(mute),
            Order::Film(wanted) => {
                if let Some(films) = &mut self.films {
                    films.want(&mut self.talk, wanted);
                }
            }
            Order::Through(id) => {
                if let Some(films) = &mut self.films {
                    films.through(id);
                }
            }
            Order::Letter { from, letter } => self.talk.letter(now, &from, &letter),
            Order::Hide(hidden) => self.talk.hide(hidden),
            Order::Treat(treatment) => self.talk.treat(treatment),
            Order::Direct(direct) => self.net.direct(direct),
            Order::Way { call, doors } => {
                if self.talk.id() == Some(call) {
                    let first = self.talk.with().is_some_and(|with| self.tag < with);
                    self.net.doors(now, doors, first);
                    self.net.tick(now, self.seeks);
                }
            }
            Order::Listen(listens) => {
                self.listens = listens;
                self.turn(now);
            }
            Order::Use(wish) => {
                self.wish = wish;
                if self.on {
                    let _ = self.errands.send(Errand::Open(self.wish.clone()));
                }
            }
        }
    }

    /// Does what the call asks for until it waits.
    fn deeds(&mut self, now: Instant) {
        loop {
            let news = match self.talk.poll(now) {
                Deed::Wait(until) => {
                    let rests = self.talk.with().is_none();
                    self.wait = if rests { now + RESTS } else { until };
                    return;
                }
                Deed::Send { from, to, bytes } => {
                    self.net.send(from, to, &bytes);
                    continue;
                }
                Deed::Places => {
                    self.net.renew(now, &net::addresses());
                    let places = self.net.places(now);
                    self.talk.here(&places);
                    self.ask(now);
                    continue;
                }
                Deed::Tell { to, letter } => News::Tell { to, letter },
                Deed::Stage(stage) => {
                    self.stage(now, stage);
                    News::Stage(stage)
                }
                Deed::Ringing { tag, film } => News::Ringing { tag, film },
                Deed::Reached => News::Reached,
                Deed::Film(film) => {
                    if let Some(films) = &mut self.films {
                        films.came(now, &mut self.talk, &film);
                    }
                    continue;
                }
                Deed::Fresh => {
                    if let Some(films) = &self.films {
                        films.fresh();
                    }
                    continue;
                }
                Deed::Over(end) => News::Over(end),
                Deed::Missed { tag, film } => News::Missed { tag, film },
            };
            self.tell(news);
        }
    }

    fn tell(&self, news: News) {
        if self.tell.send(news).is_ok() {
            (self.wake)();
        }
    }

    /// Asks the server for gateways: at once for each call, again when those it
    /// named lead nowhere, and before its word for them runs out.
    fn ask(&mut self, now: Instant) {
        let Some(call) = self.talk.id() else { return };
        let asked = self.asked.filter(|(asked, _)| *asked == call);
        let every = if self.net.hopes() { RENEWS } else { ASKS };
        if asked.is_none_or(|(_, when)| now - when > every) {
            self.asked = Some((call, now));
            let at = self.net.at();
            self.tell(News::Way { call, at });
        }
    }

    fn stage(&mut self, now: Instant, stage: Option<Stage>) {
        self.seeks = match stage {
            Some(Stage::Joining) => Some(now + FURTHER),
            Some(Stage::Mending) => Some(now),
            _ => None,
        };
        match stage {
            None => {
                self.net.close();
                self.talks = false;
                self.shows = now;
            }
            // Nobody listens before the call is taken.
            Some(Stage::Joining | Stage::Talking | Stage::Mending) => self.talks = true,
            Some(_) => {}
        }
        self.film(stage);
        self.turn(now);
    }

    fn film(&mut self, stage: Option<Stage>) {
        if let Some(films) = &mut self.films {
            films.stage(&mut self.talk, stage);
        }
    }

    /// Switches the devices on or off, as somebody needs them or not.
    fn turn(&mut self, now: Instant) {
        let on = self.talks || self.listens;
        if on == self.on {
            return;
        }
        self.on = on;
        self.shows = now;
        if on {
            self.punctual = Some(Punctual::new());
            self.sound = now;
            let _ = self.errands.send(Errand::Open(self.wish.clone()));
        } else {
            self.punctual = None;
            self.booth.clear();
            let _ = self.errands.send(Errand::Close);
        }
    }

    fn show(&mut self, now: Instant) {
        let films = self.films.as_mut();
        let film = films.map_or_else(Shown::default, |films| films.tick(now, &mut self.talk));
        let look = Look {
            with: self.talk.with(),
            state: self.talk.state(),
            level: self.booth.level,
            relayed: self.net.relayed(),
            speaks: self.talk.speaks(),
            gain: self.talk.gain(),
            film,
        };
        *self.look.lock().unwrap_or_else(PoisonError::into_inner) = look;
    }
}

/// Opening a device or asking for the own addresses may take its time, so
/// it does not happen where the sound is.
fn run_errands(sound: &mut dyn Sound, errands: &Receiver<Errand>, back: &Sender<Word>) {
    let mut open: Option<Wish> = None;
    let mut told = Vec::new();
    loop {
        let errand = match &open {
            None => errands.recv().map_err(|_| RecvTimeoutError::Disconnected),
            Some(_) => errands.recv_timeout(LOOKS),
        };
        match errand {
            Ok(Errand::Open(wish)) => {
                let _ = back.send(Word::Devices(sound.open(&wish)));
                open = Some(wish);
            }
            Ok(Errand::Close) => {
                sound.close();
                open = None;
                told.clear();
            }
            Err(RecvTimeoutError::Timeout) => {
                let Some(wish) = &open else { continue };
                if !sound.stands(wish) {
                    let _ = back.send(Word::Devices(sound.open(wish)));
                }
                let now = net::addresses();
                if now != told {
                    told.clone_from(&now);
                    let _ = back.send(Word::Addresses(now));
                }
            }
            Err(RecvTimeoutError::Disconnected) => return,
        }
    }
}
