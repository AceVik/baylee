//! Connects the calls of the chat with what carries them.
//!
//! Three things meet here, and each knows nothing of the others. The chat's
//! machine (`Social`) knows who is a friend and seals and opens a call's
//! letters. The [`Post`] brings them to Central and back. The [`Phone`] runs
//! the call itself on threads of its own: it goes on while the game draws
//! nothing. What the player sees and presses is [`Calls`] and [`Press`].
//!
//! A game whose window is hidden stands still, and would not hear a ring. So
//! whatever has news wakes it ([`Wake`]), and as long as there is a call it is
//! kept going ([`Watch::keep_going`](crate::quality::Watch::keep_going)).
//! `docs/client/calls.md` tells the whole of it.

mod dig;
mod post;
#[cfg(test)]
mod tests;

use std::sync::mpsc::{self, Receiver};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use baylee_client_core::calls::Callers;
use baylee_client_core::social::{CallLetter, CannotCall, Intent, Social};
use baylee_phone::film::{self, Cinema, Without};
use baylee_phone::sound::{self, Sound, Wish, device};
use baylee_phone::{Device, Look, News, Order, Phone, Strength, Treatment};
use baylee_protocol::social::Status;
use bevy::platform::cell::SyncCell;
use bevy::prelude::*;
use bevy::winit::{EventLoopProxyWrapper, WinitUserEvent};
use uuid::Uuid;

use super::call::state::{
    self, Blind, Call, Calls, Devices, End, Flow, Line, Press, Quality, Side, Stage as Shown,
};
use super::media::{Film, Glass, Screen};
use super::{OsEntropy, SocialHost, driver, now_ms};
use crate::settings::ClientSettings;
use post::Post;

/// Has the game look what there is, also when it stands still.
type Wake = Arc<dyn Fn() + Send + Sync>;

/// How long a friend's devices are asked for before the call is given up.
const ASKS: Duration = Duration::from_secs(10);
/// How long the last letters may take when the game closes.
const LAST: Duration = Duration::from_millis(1500);
/// What waits before the post is tried again: a sign-in that was renewed
/// needs a new one at once, a Central without calls is not worth much asking.
const AGAIN: [Duration; 3] = [
    Duration::from_secs(2),
    Duration::from_secs(30),
    Duration::from_mins(10),
];
/// Friends call each other here.
pub(crate) const CALLS: bool = true;
/// Their picture counts as one that stands still after so long without a new
/// one.
const STILL: Duration = Duration::from_millis(1500);
/// How often the devices are listed while somebody looks at the list.
const LISTS: Duration = Duration::from_secs(2);

/// What the player has chosen, as far as a call has to know.
#[derive(Clone, Debug, Default, PartialEq)]
#[expect(clippy::struct_excessive_bools, reason = "switches of the player's")]
struct Wants {
    /// Shown to friends as away: nothing tells that the client is there.
    hidden: bool,
    /// The other side may see the own address.
    direct: bool,
    /// Nobody may ring here.
    nobody: bool,
    wish: Wish,
    /// The camera, by its name; none is the one that looks at the player.
    camera: Option<String>,
    /// There are headphones, so the loudspeaker does not reach the microphone.
    headphones: bool,
    /// Fans and keys are taken out of the own voice.
    quiet: bool,
}

/// A call that waits for the friend's devices.
struct Begins {
    tag: String,
    film: bool,
    until: Instant,
}

/// The one exchange of the account that is signed in.
#[derive(Default)]
#[expect(clippy::struct_excessive_bools, reason = "each holds on its own")]
pub(super) struct Exchange {
    wake: Option<Wake>,
    post: Option<Post>,
    /// How often the post was lost in a row, and when to try again.
    lost: usize,
    again: Option<Instant>,
    phone: Option<SyncCell<Phone>>,
    /// What the phone was told last.
    told: Option<Wants>,
    begins: Option<Begins>,
    /// Who the call is with.
    with: Option<String>,
    /// It rings or rang here, and was not taken.
    rang: bool,
    /// The friend's devices were others: the call begins once more.
    anew: bool,
    /// What the microphone needed in the last call.
    gain: f32,
    listens: bool,
    lists: Option<Mutex<Receiver<Lists>>>,
    listed: Option<Instant>,
    /// The post asks often.
    waits: bool,
    /// What both sides' pictures are drawn from.
    theirs: Option<Screen>,
    own: Option<Screen>,
    /// The time of their last picture, or since when somebody looks.
    moved: Option<Instant>,
}

/// Microphones, loudspeakers and cameras.
type Lists = (Vec<device::Named>, Vec<device::Named>, Vec<film::Named>);

/// The machine's devices, once the player allows the microphone.
#[cfg(not(test))]
struct Allowed(device::Machine);

#[cfg(not(test))]
impl Sound for Allowed {
    fn open(&mut self, wish: &Wish) -> sound::Devices {
        // Only some systems ask, and some of them answer when the device is
        // opened. This thread may wait for it.
        let _ = crate::activity::microphone(|| false);
        self.0.open(wish)
    }

    fn stands(&mut self, wish: &Wish) -> bool {
        self.0.stands(wish)
    }

    fn close(&mut self) {
        self.0.close();
    }
}

fn number(tag: &str) -> Option<u32> {
    u32::from_str_radix(tag, 16).ok()
}

fn name(tag: u32) -> String {
    format!("{tag:04x}")
}

/// How a call looks that has just begun to ring, here or there.
fn begun(machine: &Social, tag: &str, film: bool, stage: Shown) -> Call {
    let friend = machine.contacts().friend(tag);
    Call {
        tag: tag.to_owned(),
        handle: friend.map_or_else(|| format!("#{tag}"), |friend| friend.person.handle.clone()),
        stage,
        film,
        since: None,
        quality: Quality::default(),
        theirs: Side::default(),
        own: Side::default(),
        deaf: false,
        blind: None,
    }
}

/// Why a call is over, as the player is told.
const fn told(end: baylee_phone::End, rang: bool) -> End {
    use baylee_phone::End as E;
    match end {
        // Whoever rang here gave up.
        E::HungUp | E::Nobody | E::Lost if rang => End::Missed,
        E::HungUp => End::HungUp,
        E::Declined => End::Declined,
        E::Busy => End::Busy,
        E::Nobody => End::Nobody,
        E::Elsewhere => End::Elsewhere,
        E::Lost => End::Lost,
    }
}

/// How good the line is for two voices.
fn line(trip: Option<Duration>, loss: Option<f32>) -> Line {
    let (trip, loss) = (trip.unwrap_or_default(), loss.unwrap_or_default());
    if loss > 0.12 || trip > Duration::from_millis(600) {
        Line::VeryWeak
    } else if loss > 0.04 || trip > Duration::from_millis(300) {
        Line::Weak
    } else {
        Line::Good
    }
}

/// The pictures of a call on the line, as the sheet tells of them.
fn flow(flow: film::Flow) -> Flow {
    Flow {
        width: flow.size.0,
        height: flow.size.1,
        rate: flow.rate,
        kbit: flow.bits / 1000,
    }
}

/// Writes what the phone measures into the call.
fn show(call: &mut Call, look: &Look) {
    call.own.camera = look.film.on;
    call.own.held = look.film.rests;
    call.blind = look.film.without.map(|without| match without {
        Without::Camera(_) => Blind::Camera,
        Without::Coder => Blind::Coder,
    });
    call.quality.goes = look.film.goes.map(flow);
    call.quality.comes = look.film.comes.map(flow);
    call.own.level = look.level.own;
    call.theirs.level = look.level.theirs;
    call.deaf = look.level.no_heard || look.level.dead;
    call.quality.relayed = look.relayed;
    if let Some(state) = look.state {
        call.theirs.muted = state.theirs.mute;
        call.theirs.camera = state.theirs.film;
        call.quality.trip = state.health.trip;
        call.quality.loss = state.health.loss;
        call.quality.line = line(state.health.trip, state.health.loss);
    }
}

impl Exchange {
    /// Ends the call that goes on, tells its other side, and lets go of
    /// everything that belongs to the account.
    pub(super) fn end(&mut self, machine: Option<&mut Social>) {
        if let (Some(phone), Some(machine)) = (self.phone.take(), machine) {
            for news in SyncCell::to_inner(phone).close() {
                if let News::Tell { to, letter } = news {
                    self.write(machine, &to, &letter);
                }
            }
        }
        if let Some(post) = self.post.take() {
            post.finish(LAST);
        }
        *self = Self {
            wake: self.wake.take(),
            ..Self::default()
        };
    }

    /// Seals a letter of the call and gives it to the post.
    fn write(&mut self, machine: &Social, to: &[Device], letter: &[u8]) {
        let (Some(first), Some(post)) = (to.first(), &mut self.post) else {
            return;
        };
        let tag = name(first.tag);
        let devices: Vec<String> = to.iter().map(|device| device.id.clone()).collect();
        let sealed = machine.seal_signal(&tag, &devices, letter, now_ms(), &mut OsEntropy);
        let Some((conv, sealed)) = sealed else { return };
        // The same form, as Central's own types have it.
        let sealed = serde_json::to_value(sealed).and_then(serde_json::from_value);
        if let Ok(sealed) = sealed {
            post.letter(tag, conv, sealed);
        }
    }

    /// The phone, which starts with the first call.
    fn phone(&mut self, machine: &Social) -> Option<&mut Phone> {
        if self.phone.is_none() {
            let wake = self.wake.clone()?;
            #[cfg(not(any(test, feature = "dev-control")))]
            let sound = || Allowed(device::Machine::default());
            // A client that somebody drives for a look hums and plays nothing.
            #[cfg(all(not(test), feature = "dev-control"))]
            let sound = {
                let pitch = 160 + number(&machine.me().tag)? as u16 % 100;
                move || -> Box<dyn Sound> {
                    if crate::devctl::silent() {
                        Box::new(baylee_phone::sound::made::Made::new(pitch, 0.0))
                    } else {
                        Box::new(Allowed(device::Machine::default()))
                    }
                }
            };
            // No test opens the machine's microphone.
            #[cfg(test)]
            let sound = || tests::Mute;
            let own = number(&machine.me().tag)?;
            let phone = Phone::new(own, Some(cinema(own)), sound, move || wake()).ok()?;
            self.phone = Some(SyncCell::new(phone));
            self.told = None;
        }
        self.phone.as_mut().map(SyncCell::get)
    }

    fn order(&mut self, order: Order) {
        if let Some(phone) = &mut self.phone {
            phone.get().order(order);
        }
    }

    /// Tells the phone what the player has chosen, if it is something else
    /// now.
    fn heed(&mut self, wants: &Wants) {
        if self.phone.is_none() || self.told.as_ref() == Some(wants) {
            return;
        }
        let was = self.told.replace(wants.clone());
        if was.as_ref().is_none_or(|was| was.wish != wants.wish) {
            self.order(Order::Use(wants.wish.clone()));
        }
        self.order(Order::Through(wants.camera.clone()));
        self.order(Order::Hide(wants.hidden));
        self.order(Order::Direct(wants.direct));
        self.treat(wants);
    }

    fn treat(&mut self, wants: &Wants) {
        // A hum is no voice, and the filter would take it away for a noise.
        #[cfg(feature = "dev-control")]
        let hums = crate::devctl::silent();
        #[cfg(not(feature = "dev-control"))]
        let hums = false;
        let noise = if wants.quiet && !hums {
            Strength::Full
        } else {
            Strength::Limited(0.0)
        };
        self.order(Order::Treat(Treatment {
            echo: !wants.headphones,
            noise,
            gain: self.gain,
        }));
    }

    /// Keeps the post going and reads what it brought.
    fn collect(&mut self, host: &mut SocialHost, calls: &mut Calls, wants: &Wants, now: Instant) {
        if self.post.is_none() && self.again.is_none_or(|again| again <= now) {
            let (Some(line), Some(wake)) = (central(host), &self.wake) else {
                return;
            };
            let Some(device) = host.machine.as_ref().map(|m| m.device_id().to_owned()) else {
                return;
            };
            self.post = Post::start(line, device, wake.clone());
            self.again = Some(now + AGAIN[0]);
        }
        while let Some(post) = &self.post {
            match post.news() {
                Ok(Some(news)) => self.arrived(host, calls, wants, news),
                Ok(None) => return,
                Err(()) => {
                    info!("call: the letters stopped");
                    self.post = None;
                    self.again = Some(now + AGAIN[self.lost.min(AGAIN.len() - 1)]);
                    self.lost += 1;
                    calls.ready &= self.lost < 2;
                }
            }
        }
    }

    fn arrived(
        &mut self,
        host: &mut SocialHost,
        calls: &mut Calls,
        wants: &Wants,
        news: post::News,
    ) {
        let Some(machine) = host.machine.as_mut() else {
            return;
        };
        match news {
            post::News::Ready => {
                self.lost = 0;
                calls.ready = true;
            }
            post::News::Letters(signals) => {
                for signal in signals {
                    if let Some(letter) = machine.open_signal(&signal, now_ms()) {
                        self.read(machine, wants, letter);
                    }
                }
            }
            post::News::Place(call, place) => {
                if let Some((place, dig)) = place {
                    self.order(Order::Way {
                        call,
                        place,
                        dig: Some(dig),
                    });
                }
            }
            post::News::Others(tag) => {
                machine.devices_changed(&tag);
                // Nobody heard the ring, so it may begin once more.
                let unheard = calls.call.as_ref().is_some_and(|call| {
                    call.tag == tag && call.stage == Shown::Outgoing { rings: false }
                });
                if unheard && !self.anew {
                    self.anew = true;
                    self.order(Order::Leave);
                }
            }
        }
    }

    /// Gives a friend's letter to the phone.
    fn read(&mut self, machine: &Social, wants: &Wants, letter: CallLetter) {
        let Some(tag) = number(&letter.tag) else {
            return;
        };
        // Who wants to hear nobody still hears whom they call themselves.
        let unwanted = wants.nobody && self.with.as_ref() != Some(&letter.tag);
        if unwanted || self.phone(machine).is_none() {
            return;
        }
        self.heed(wants);
        self.order(Order::Letter {
            from: Device {
                tag,
                id: letter.device,
            },
            letter: letter.letter,
        });
    }

    /// Does what the player pressed.
    fn obey(&mut self, host: &mut SocialHost, calls: &mut Calls, press: Press) {
        match press {
            Press::Ring { tag, film } if calls.ready && !calls.busy() => {
                let Some(machine) = host.machine.as_ref() else {
                    return;
                };
                let stage = Shown::Outgoing { rings: false };
                calls.call = Some(begun(machine, &tag, film, stage));
                self.anew = false;
                self.begin(host, calls, tag, film);
            }
            Press::Take { film } => {
                self.rang = false;
                self.order(Order::Film(film));
                self.order(Order::Take);
            }
            Press::Camera(on) => self.order(Order::Film(on)),
            Press::Decline => {
                calls.call = None;
                self.order(Order::Leave);
            }
            Press::HangUp => {
                if self.begins.take().is_some()
                    && let Some(call) = &mut calls.call
                {
                    call.stage = Shown::Over(End::HungUp);
                }
                self.order(Order::Leave);
            }
            Press::Mute(mute) => {
                if let Some(call) = &mut calls.call {
                    call.own.muted = mute;
                    self.order(Order::Mute(mute));
                }
            }
            Press::Listen(listens) => {
                if let Some(machine) = host.machine.as_ref()
                    && self.phone(machine).is_some()
                {
                    self.listens = listens;
                    self.order(Order::Listen(listens));
                }
            }
            // One call at a time; and a setting is written already, and `heed`
            // passes it on.
            Press::Ring { .. } | Press::Device(..) => {}
        }
    }

    /// Rings at all of a friend's devices, or waits until they are known.
    fn begin(&mut self, host: &mut SocialHost, calls: &mut Calls, tag: String, film: bool) {
        let Some(machine) = host.machine.as_mut() else {
            return;
        };
        let mut effects = Vec::new();
        let devices = machine.callable(&tag, now_ms(), &mut effects);
        let rung = match (devices, number(&tag)) {
            (Ok(devices), Some(number)) => self.phone(machine).map(|phone| {
                let devices = devices.into_iter().map(|id| Device { tag: number, id });
                phone.order(Order::Film(film));
                phone.order(Order::Ring {
                    id: Uuid::now_v7(),
                    devices: devices.collect(),
                    film,
                });
                true
            }),
            (Err(CannotCall::Asking), _) => Some(false),
            _ => None,
        };
        host.carry_out(effects);
        match rung {
            Some(true) => {
                self.begins = None;
                self.rang = false;
                self.with = Some(tag);
            }
            Some(false) => {
                let until = self.begins.as_ref().map(|begins| begins.until);
                let until = until.unwrap_or_else(|| Instant::now() + ASKS);
                self.begins = Some(Begins { tag, film, until });
            }
            None => {
                self.begins = None;
                if let Some(call) = &mut calls.call {
                    call.stage = Shown::Over(End::Nobody);
                }
            }
        }
    }

    /// Hears what the phone has to say.
    fn listen(&mut self, host: &mut SocialHost, calls: &mut Calls) {
        while let Some(news) = self.phone.as_mut().and_then(|phone| phone.get().news()) {
            let Some(machine) = host.machine.as_ref() else {
                return;
            };
            match news {
                News::Tell { to, letter } => self.write(machine, &to, &letter),
                News::Way(call) => {
                    let conv = self.with.as_deref();
                    if let (Some(conv), Some(post)) = (
                        conv.and_then(|tag| machine.call_conversation(tag)),
                        &self.post,
                    ) {
                        post.place(conv, call);
                    }
                }
                News::Ringing { tag, film } => {
                    info!("call: it rings here");
                    let tag = name(tag);
                    calls.call = Some(begun(machine, &tag, film, Shown::Incoming));
                    self.with = Some(tag);
                    self.rang = true;
                }
                News::Reached => {
                    info!("call: it rings there");
                    if let Some(call) = &mut calls.call
                        && matches!(call.stage, Shown::Outgoing { .. })
                    {
                        call.stage = Shown::Outgoing { rings: true };
                    }
                }
                News::Missed { tag, film } => {
                    // A ring that only begins once more was not missed.
                    if !self.anew {
                        host.act(Intent::MissedCall {
                            tag: name(tag),
                            film,
                        });
                    }
                }
                News::Over(end) => {
                    info!("call: over, {end:?}");
                    if let Some(call) = calls.call.as_mut().filter(|_| !self.anew) {
                        call.stage = Shown::Over(told(end, self.rang));
                    }
                }
                News::Stage(Some(stage)) => {
                    info!("call: {stage:?}");
                    stands(calls, stage);
                }
                News::Stage(None) => self.closed(host, calls),
            }
        }
    }

    fn closed(&mut self, host: &mut SocialHost, calls: &mut Calls) {
        let gain = self
            .phone
            .as_mut()
            .and_then(|phone| phone.get().look().gain);
        self.gain = gain.unwrap_or(self.gain);
        // What the next call hears starts where this one ended.
        self.told = None;
        self.with = None;
        self.rang = false;
        if self.anew
            && let Some(call) = &calls.call
        {
            let (tag, film) = (call.tag.clone(), call.film);
            return self.begin(host, calls, tag, film);
        }
        // Not rung at all, or ended without a word.
        if let Some(call) = &mut calls.call
            && !matches!(call.stage, Shown::Over(_))
        {
            call.stage = Shown::Over(End::HungUp);
        }
    }

    /// Lists the devices on a thread of its own, as a system may take its
    /// time.
    fn list(&mut self, devices: &mut ResMut<Devices>, now: Instant) {
        let found = self.lists.as_ref().and_then(|lists| {
            let lists = lists.lock().unwrap_or_else(PoisonError::into_inner);
            lists.try_recv().ok()
        });
        if let Some((heard, played, seen)) = found {
            let named = |all: Vec<device::Named>| -> Vec<state::Device> {
                let all = all.into_iter();
                all.map(|one| state::Device {
                    id: one.id,
                    name: one.name,
                })
                .collect()
            };
            let cameras = seen.into_iter().map(|one| state::Device {
                id: one.id,
                name: one.name,
            });
            let found = Devices {
                microphones: named(heard),
                speakers: named(played),
                cameras: cameras.collect(),
                ..**devices
            };
            if **devices != found {
                **devices = found;
            }
            self.lists = None;
        }
        let due = self.listed.is_none_or(|listed| now - listed > LISTS);
        // No test asks the machine what it has: the names a test gives stay.
        if devices.wanted && due && self.lists.is_none() && !cfg!(test) {
            self.listed = Some(now);
            let (tell, lists) = mpsc::channel();
            let listing = std::thread::Builder::new().name("call list".into());
            let begun = listing.spawn(move || {
                let (heard, played) = device::all();
                drop(tell.send((heard, played, film::cameras())));
            });
            self.lists = begun.is_ok().then(|| Mutex::new(lists));
        }
        let level = self
            .phone
            .as_mut()
            .filter(|_| self.listens)
            .map(|phone| phone.get().look().level);
        let level = level.filter(|level| !level.no_heard).map(|level| level.own);
        if devices.level != level {
            devices.level = level;
        }
    }

    /// One frame's work.
    fn work(
        &mut self,
        host: &mut SocialHost,
        calls: &mut Calls,
        wants: &Wants,
        presses: Vec<Press>,
    ) {
        let now = Instant::now();
        self.collect(host, calls, wants, now);
        self.heed(wants);
        for press in presses {
            self.obey(host, calls, press);
        }
        if let Some(begins) = &self.begins {
            if now > begins.until {
                self.begins = None;
                if let Some(call) = &mut calls.call {
                    call.stage = Shown::Over(End::Nobody);
                }
            } else {
                let (tag, film) = (begins.tag.clone(), begins.film);
                self.begin(host, calls, tag, film);
            }
        }
        self.heed(wants);
        self.listen(host, calls);
        let call = calls.call.as_mut();
        let call = call.filter(|call| !matches!(call.stage, Shown::Over(_)));
        let waits = call
            .as_ref()
            .is_some_and(|call| call.stage != Shown::Talking || call.since.is_none());
        if let (Some(call), Some(phone)) = (call, &mut self.phone) {
            let look = phone.get().look();
            if look.with.map(name).as_ref() == Some(&call.tag) {
                show(call, &look);
            }
        }
        if waits != self.waits
            && let Some(post) = &self.post
        {
            self.waits = waits;
            post.waits(waits);
        }
    }

    /// Takes the newest pictures for the window. `seen` is how large theirs is
    /// there, and nothing while nobody can look.
    fn draw(&mut self, calls: &mut Calls, seen: UVec2, glass: &mut Glass<'_>, now: Instant) {
        let goes_on = calls.call.as_mut();
        let goes_on = goes_on.filter(|call| !matches!(call.stage, Shown::Over(_)));
        let (Some(call), Some(phone)) = (goes_on, &mut self.phone) else {
            (self.theirs, self.own, self.moved) = (None, None, None);
            if let Some(call) = &mut calls.call {
                (call.theirs.picture, call.own.picture) = (None, None);
            }
            return;
        };
        let phone = phone.get();
        phone.room((seen.x, seen.y));
        if let Some(picture) = phone.own(None).filter(|_| call.own.camera) {
            Screen::mirror(&mut self.own, picture, glass);
        }
        if let Some(picture) = phone.theirs(None).filter(|_| call.theirs.camera) {
            Screen::put(&mut self.theirs, picture, glass);
            self.moved = Some(now);
        }
        // What a camera saw that is off now would pass for the present.
        self.own.take_if(|_| !call.own.camera);
        self.theirs.take_if(|_| !call.theirs.camera);
        let film = |screen: &Option<Screen>| screen.as_ref().map(|screen| screen.film().clone());
        call.own.picture = film(&self.own);
        call.theirs.picture = film(&self.theirs);
        // Nothing moves that nobody looks at.
        self.moved = self.moved.filter(|_| seen != UVec2::ZERO).or_else(|| {
            let looks = seen != UVec2::ZERO && self.theirs.is_some();
            looks.then_some(now)
        });
        let still = self.moved.is_some_and(|moved| now - moved > STILL);
        call.theirs.held = still && call.stage == Shown::Talking;
    }
}

/// The cameras of this machine, or one that is made up.
#[cfg(not(test))]
fn cinema(own: u32) -> Cinema {
    let place = super::media::PLACE;
    #[cfg(feature = "dev-control")]
    if crate::devctl::silent() {
        let open = film::eye::Made::open((own * 53 % 256) as u8);
        return Cinema { open, place };
    }
    #[cfg(not(feature = "dev-control"))]
    let _ = own;
    Cinema {
        open: Arc::new(film::eye::camera),
        place,
    }
}

/// No test opens the machine's camera.
#[cfg(test)]
fn cinema(own: u32) -> Cinema {
    Cinema {
        open: film::eye::Made::open((own % 256) as u8),
        place: super::media::PLACE,
    }
}

/// The signed-in Central, once it has taken this device.
fn central(host: &SocialHost) -> Option<&crate::lobby::central::Handle> {
    host.central
        .as_ref()
        .filter(|bridge| bridge.ready)
        .map(|bridge| &bridge.handle)
}

/// How the call that goes on is, for the harness.
#[cfg(feature = "dev-control")]
pub(crate) fn figures(host: &mut SocialHost) -> Option<Look> {
    host.calls.phone.as_mut().map(|phone| phone.get().look())
}

/// How the call stands now.
fn stands(calls: &mut Calls, stage: baylee_phone::Stage) {
    use baylee_phone::Stage as S;
    let Some(call) = &mut calls.call else { return };
    match stage {
        S::Calling | S::Ringing => {}
        S::Joining => call.stage = Shown::Talking,
        S::Talking => {
            call.stage = Shown::Talking;
            call.since.get_or_insert_with(web_time::Instant::now);
        }
        S::Mending => call.stage = Shown::Mending,
    }
}

/// What the player has chosen about calls.
fn wants(machine: Option<&Social>, settings: Option<&ClientSettings>) -> Wants {
    let Some(machine) = machine else {
        return Wants::default();
    };
    let (account, own) = (machine.prefs(), settings.map(|settings| &settings.calls));
    Wants {
        hidden: machine.status() == Status::Invisible,
        // Nobody's address is shown before they have said that it may be.
        direct: own.is_some_and(|own| own.direct) && !account.calls_relayed,
        nobody: account.callers == Callers::Nobody,
        wish: Wish {
            heard: own.and_then(|own| own.microphone.clone()),
            played: own.and_then(|own| own.speaker.clone()),
        },
        camera: own.and_then(|own| own.camera.clone()),
        headphones: own.is_some_and(|own| own.headphones),
        quiet: own.is_none_or(|own| own.quiet_noise),
    }
}

/// Where the pictures are kept. A client that draws nothing has none.
type Stock<'w> = (
    Option<ResMut<'w, Assets<Image>>>,
    Option<ResMut<'w, Assets<Film>>>,
);

#[allow(clippy::too_many_arguments)] // a Bevy system: what it reads and writes
fn connect(
    mut host: ResMut<SocialHost>,
    mut calls: ResMut<Calls>,
    mut devices: ResMut<Devices>,
    mut presses: MessageReader<Press>,
    settings: Option<Res<ClientSettings>>,
    door: Option<Res<EventLoopProxyWrapper>>,
    watch: Option<ResMut<crate::quality::Watch>>,
    (images, films): Stock,
) {
    let host = &mut *host;
    let mut exchange = std::mem::take(&mut host.calls);
    if exchange.wake.is_none() {
        let door = door.map(|door| (**door).clone());
        exchange.wake = Some(Arc::new(move || {
            if let Some(door) = &door {
                let _ = door.send_event(WinitUserEvent::WakeUp);
            }
        }));
    }
    let wants = wants(host.machine.as_ref(), settings.as_deref());
    let presses = presses.read().cloned().collect();
    let standing = calls.bypass_change_detection();
    if host.machine.is_some() {
        exchange.work(host, standing, &wants, presses);
    } else if exchange.post.is_some() || exchange.phone.is_some() {
        // Locked, or signed out.
        exchange.end(None);
        standing.ready = false;
        standing.call = None;
    }
    if let (Some(mut images), Some(mut films)) = (images, films) {
        let hidden = watch.as_ref().is_some_and(|watch| watch.hidden());
        let seen = if hidden { UVec2::ZERO } else { standing.seen };
        let glass = &mut Glass {
            images: &mut images,
            films: &mut films,
        };
        exchange.draw(standing, seen, glass, Instant::now());
    }
    exchange.list(&mut devices, Instant::now());
    if let Some(mut watch) = watch {
        watch
            .bypass_change_detection()
            .keep_going(standing.call.is_some() || exchange.listens);
    }
    host.calls = exchange;
}

/// Whether calls are real here, and no picture of one was asked for.
#[cfg(feature = "dev-control")]
fn real(staged: Option<Res<super::call::scene::Staged>>) -> bool {
    staged.is_none()
}

#[cfg(not(feature = "dev-control"))]
const fn real() -> bool {
    true
}

pub(super) fn install(app: &mut App) {
    app.init_resource::<Calls>()
        .init_resource::<Devices>()
        .add_message::<Press>()
        .add_systems(
            Update,
            connect
                .after(driver::drive)
                .run_if(resource_exists::<crate::lobby::LobbyState>.and_then(real)),
        );
}
