//! A LAN party as the client has it (`docs/lan-party.md`).
//!
//! [`Lan`] is one party, hosted or joined. A screen draws [`Lan::page`], sends what
//! the player presses to [`Lan::press`], and calls [`Lan::poll`] once a frame for as
//! long as it has one, during a game too. Nothing here waits, draws or has words.
//! Dropping it leaves the party, and ends it for everybody if it is one's own.

#![forbid(unsafe_code)]

mod page;
#[cfg(any(test, feature = "test-support"))]
pub mod samples;

pub use baylee_party_wire::{host, room};
pub use page::{
    Answered, Door, Firewall, InTheWay, Inside, NoAnswer, NotIn, NotOpen, Over, Page, Question,
    Same, Standing, Way,
};

use baylee_party_wire::host::Order;
use baylee_party_wire::room::Ask;
use uuid::Uuid;

/// Whether this build opens a party for others.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hosting {
    /// It does.
    Yes,
    /// Not yet, but it will: Windows before its trial. It joins one.
    NotYet,
    /// It has no program to do it with: a phone, a page in a browser.
    No,
}

/// Something the player presses.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Press {
    /// At [`Page::NoAnswer`] and [`Page::NotOpen`]: once more.
    Again,
    /// At [`Page::Answered`]: come in.
    ComeIn {
        /// The player's name.
        name: String,
        /// The code as typed, with or without a space.
        code: Code,
    },
    /// At [`Page::Firewall`]: let Windows ask. "Not now" is dropping the [`Lan`].
    Allow,
    /// Inside: anybody's own chair, deck and place.
    Ask(Ask),
    /// Inside: what only the host may do.
    Order(Order),
    /// Inside, host: the answer to [`Inside::same`].
    Same(bool),
}

/// A code somebody types. Its `Debug` hides it.
#[derive(Clone, PartialEq, Eq)]
pub struct Code(pub String);

impl std::fmt::Debug for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Code(…)")
    }
}

/// This player's seat in a game at the party.
#[derive(Debug)]
pub struct LanTable {
    /// The table; the game's id too.
    pub table: Uuid,
    /// The seat, from zero.
    pub seat: u8,
}

/// One LAN party, hosted or joined.
#[derive(Debug)]
pub struct Lan {
    page: Page,
    table: Option<LanTable>,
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
        // PLATFORM-TODO(browser, mobile): a page has no sockets of its own; a phone could join.
        cfg!(any(
            target_os = "macos",
            target_os = "linux",
            target_os = "windows"
        ))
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
    pub const fn shown(page: Page) -> Self {
        Self {
            page,
            table: None,
            pressed: Vec::new(),
        }
    }

    /// What was pressed on a ready-made page since the last call.
    #[cfg(any(test, feature = "test-support"))]
    pub fn pressed(&mut self) -> Vec<Press> {
        std::mem::take(&mut self.pressed)
    }
}
