//! A LAN party as the client has it (`docs/play/lan-party.md`).
//!
//! [`Lan`] is one party, hosted or joined. A screen draws [`Lan::page`], sends what
//! the player presses to [`Lan::press`], and calls [`Lan::poll`] once a frame for as
//! long as it has one, during a game too. Nothing here waits, draws or has words.
//! Dropping it leaves the party, and ends it for everybody if it is one's own.

#![forbid(unsafe_code)]

mod page;
mod permission;
#[cfg(any(test, feature = "test-support"))]
pub mod samples;
// PLATFORM-TODO(browser, mobile): a page has no sockets of its own; a phone could join.
#[cfg(any(target_os = "macos", target_os = "linux", target_os = "windows"))]
mod worker;
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "windows")))]
#[path = "away.rs"]
mod worker;

pub use baylee_party_wire::{host, room};
pub use page::{
    Answered, Door, Firewall, InTheWay, Inside, NoAnswer, NotIn, NotOpen, Over, Page, Question,
    Same, Standing, Way,
};
pub use permission::{Permission, Permitted};

use baylee_party_wire::host::Order;
use baylee_party_wire::room::Ask;
use std::ops::ControlFlow;
use uuid::Uuid;

/// Whether this build opens a party for others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hosting {
    /// It does.
    Yes,
    /// Not on this system yet ([`host::HEARD_ON_NETWORKS`]). It joins one.
    NotYet,
    /// It has no program to do it with: a phone, a page in a browser.
    No,
}

/// Something the player presses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// At [`Page::NoAnswer`], [`Page::Answered`] and [`Page::NotOpen`]: once more. At
    /// [`Page::Firewall`] with nothing to allow: look whether it is still so.
    Again,
    /// At [`Page::Answered`]: come in.
    ComeIn {
        /// The player's name.
        name: String,
        /// The code as typed, with or without a space.
        code: Code,
    },
    /// At [`Page::Firewall`] with [`InTheWay::Missing`] or [`InTheWay::Blocked`]: let
    /// Windows ask. "Not now" is dropping the [`Lan`].
    Allow,
    /// Inside: anybody's own chair, deck and place.
    Ask(Ask),
    /// Inside: what only the host may do.
    Order(Order),
    /// Inside, host: the answer to [`Inside::same`], with its two people.
    Same {
        /// [`Same::person`].
        person: u32,
        /// [`Same::was`].
        was: u32,
        /// Whether they are one.
        yes: bool,
    },
}

/// A code somebody types. Its `Debug` hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct Code(pub String);

impl std::fmt::Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Code(…)")
    }
}

/// This player's seat in a game at the party. Dropping it leaves the chair as it is.
#[derive(Debug)]
pub struct LanTable {
    /// The table; the game's id too.
    pub table: Uuid,
    /// The seat, from zero.
    pub seat: u8,
    call: worker::SeatCall,
}

/// What a seat's connection brings.
#[derive(Debug)]
pub enum SeatEvent {
    /// It is there: say who answers, then ready.
    Opened,
    /// One binary frame of the game protocol.
    Frame(Vec<u8>),
    /// It is gone, or never came. Connecting again is right.
    Closed,
    /// There is no such seat any more, for good.
    Gone,
}

/// Takes a seat's events, mostly on the worker's thread: it must not wait. `Break` hangs
/// up. The last event is always [`SeatEvent::Closed`] or [`SeatEvent::Gone`].
pub type SeatHeard = Box<dyn FnMut(SeatEvent) -> ControlFlow<()> + Send>;

/// Where a seat's frames go. Dropping it hangs up.
#[derive(Debug)]
pub struct SeatLine(worker::SeatLine);

impl LanTable {
    /// Connects to the game, now or again. Returns at once; what comes of it arrives
    /// at `heard`.
    #[must_use]
    pub fn connect(&self, heard: SeatHeard) -> SeatLine {
        SeatLine(self.call.connect(heard))
    }
}

impl SeatLine {
    /// Sends one frame without waiting. `false`: the connection is gone, or the host
    /// takes nothing more.
    pub fn send(&self, frame: Vec<u8>) -> bool {
        self.0.send(frame)
    }
}

/// Takes the pieces of a game's record as they are made, on the worker's thread. Each is
/// one gzip member with whole lines.
pub type Records = Box<dyn FnMut(Uuid, &[u8]) + Send>;

/// A party to open.
pub struct Hosted {
    /// What it is called.
    pub party: String,
    /// What its host is called.
    pub host: String,
    /// Where the records of its games go, by table.
    pub records: Records,
}

/// What the worker has for the page.
#[derive(Debug, Default)]
struct Screen {
    page: Option<Page>,
    table: Option<LanTable>,
}

/// One LAN party, hosted or joined.
#[derive(Debug)]
pub struct Lan {
    page: Page,
    table: Option<LanTable>,
    /// `None` for a page nobody works for.
    line: Option<worker::Line>,
    /// What was pressed on a ready-made page.
    #[cfg(any(test, feature = "test-support"))]
    pressed: Vec<Press>,
}

impl Lan {
    /// Whether this build opens a party for others. The only place that says so.
    #[must_use]
    pub const fn hosting() -> Hosting {
        if !Self::joining() {
            Hosting::No
        } else if host::HEARD_ON_NETWORKS {
            Hosting::Yes
        } else {
            Hosting::NotYet
        }
    }

    /// Whether this build joins one.
    #[must_use]
    pub const fn joining() -> bool {
        worker::HERE
    }

    /// Opens a party for others.
    #[must_use]
    pub fn host(party: Hosted) -> Self {
        Self::new(worker::host(party))
    }

    /// Asks who is at an address, as typed off the host's screen.
    #[must_use]
    pub fn knock(address: String) -> Self {
        Self::new(worker::knock(address))
    }

    /// [`Self::host`] with a program at these pipes, for tests: it gets its orders at
    /// `orders`, its news are read from `news`, and it opens on this computer only. The
    /// address comes once it is open.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn rehearsal<P: worker::Pipe>(
        party: Hosted,
        orders: P,
        news: P,
    ) -> (Self, std::sync::mpsc::Receiver<std::net::SocketAddr>) {
        let (told, address) = std::sync::mpsc::channel();
        let line = worker::rehearse(party, orders, news, told);
        (Self::new(line), address)
    }

    fn new((page, line): (Page, Option<worker::Line>)) -> Self {
        Self {
            page,
            table: None,
            line,
            #[cfg(any(test, feature = "test-support"))]
            pressed: Vec::new(),
        }
    }

    /// Takes what is new, without waiting. Whether the page changed.
    pub fn poll(&mut self) -> bool {
        let Some(news) = self.line.as_mut().and_then(worker::Line::news) else {
            return false;
        };
        self.table = news.table.or(self.table.take());
        match news.page {
            Some(page) if page != self.page => {
                self.page = page;
                true
            }
            _ => false,
        }
    }

    /// What the player pressed. What came of it is in the page.
    pub fn press(&mut self, press: Press) {
        match &self.line {
            Some(line) => line.press(press),
            #[cfg(any(test, feature = "test-support"))]
            None => self.pressed.push(press),
            #[cfg(not(any(test, feature = "test-support")))]
            None => {}
        }
    }

    /// The state to draw.
    #[must_use]
    pub const fn page(&self) -> &Page {
        &self.page
    }

    /// The seat of a game that began, once for each game: hand it to the table
    /// (`baylee_client_table`). [`Inside::playing`] stays set until the game is over.
    pub fn take_table(&mut self) -> Option<LanTable> {
        self.table.take()
    }

    /// A ready-made page. Presses are kept and change nothing.
    #[cfg(any(test, feature = "test-support"))]
    #[must_use]
    pub fn shown(page: Page) -> Self {
        Self::new((page, None))
    }

    /// What was pressed on a ready-made page since the last call.
    #[cfg(any(test, feature = "test-support"))]
    pub fn pressed(&mut self) -> Vec<Press> {
        std::mem::take(&mut self.pressed)
    }
}
