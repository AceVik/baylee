//! What the player sees of a LAN party: the whole state, without words.
//!
//! Every text that came over the network is cut to its limit and free of control and
//! direction characters before it is here. The sentence for each state is in
//! `docs/play/lan-party.md`.

use baylee_party_wire::host::{Heard, NetworkView, ShownCode};
use baylee_party_wire::room::{PartyView, Refusal, TableView};
use std::net::{IpAddr, Ipv4Addr};
use uuid::Uuid;

/// A LAN party now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Page {
    /// Guest: asking who is at the address.
    Knocking,
    /// Guest: nobody to come in to. [`Press::Again`](crate::Press::Again) asks again.
    NoAnswer(NoAnswer),
    /// Guest: somebody answered, and the code decides. [`Press::Again`](crate::Press::Again)
    /// asks the same address once more.
    Answered(Answered),
    /// Host on Windows: guests need a firewall rule first.
    Firewall(Firewall),
    /// Host: the party is about to open.
    Opening,
    /// Host: there is no party. [`Press::Again`](crate::Press::Again) tries again.
    NotOpen(NotOpen),
    /// Host and guest: at the party, during a game as well.
    Inside(Box<Inside>),
    /// Host and guest: it is over for this player. Drop the [`Lan`](crate::Lan).
    Over(Over),
}

/// Why nobody answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NoAnswer {
    /// What was typed is no address.
    Address,
    /// Nobody answers there.
    Nobody,
    /// Somebody answers who is no party.
    NoParty,
}

/// Who answered. **Nothing in it is proven** until the code is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Answered {
    /// What the party is called.
    pub party: String,
    /// What its host is called.
    pub host: String,
    /// Whether it takes this player.
    pub standing: Standing,
    /// Whether the code is being checked.
    pub checking: bool,
    /// What came of the last try.
    pub refused: Option<NotIn>,
}

/// Whether a party takes somebody.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// It does: type the code.
    Open,
    /// Its host lets nobody else in.
    Locked,
    /// Every place is taken.
    Full,
    /// Not for this many seconds. The page counts them down and asks again.
    Wait(u16),
    /// It is another build of Baylee.
    Version,
}

/// Why a try did not lead in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotIn {
    /// What was typed is not six digits. Nothing was sent.
    Digits,
    /// The code is wrong, or this is not the host who shows it.
    Code,
    /// The name is none.
    Name,
    /// The party stopped answering, or answered nonsense.
    Lost,
}

/// The step before a host's party on Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Firewall {
    /// What is in the way.
    pub rule: InTheWay,
    /// How far the question is.
    pub question: Question,
}

/// What keeps guests out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InTheWay {
    /// No rule lets them in yet. Windows asks once.
    Missing,
    /// A rule against this program, mostly from a question that was closed. Windows
    /// asks more than once, and every rule for this program's guests goes first.
    Blocked,
    /// A rule against the port that somebody made. Nothing for Windows to ask, here and
    /// below: the player changes it, and [`Press::Again`](crate::Press::Again) looks again.
    Barred,
    /// Windows is set to let nobody in at all ("Block all incoming connections").
    Shut,
    /// Windows does not count the network as private, and our rule is for no other.
    NotPrivate,
    /// Windows does not say how it stands.
    Unknown,
}

/// Windows' question to the player.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Question {
    /// Not asked: [`Press::Allow`](crate::Press::Allow) asks it.
    NotYet,
    /// On the screen now, perhaps behind the game.
    Asking,
    /// The answer was no, or it did not work.
    No,
}

/// Why a party did not open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NotOpen {
    /// The party's or the host's name is none.
    Name,
    /// Another program has the port, or another party on this computer.
    Port,
    /// This computer is on no network others could use.
    NoNetwork,
    /// Not on this system yet ([`Lan::hosting`](crate::Lan::hosting)).
    System,
    /// The party's program is missing, of another build, or stopped.
    Program,
}

/// Why it is over.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Over {
    /// The host ended it, or this player as its host.
    Ended,
    /// The host removed this player.
    Removed,
    /// The host does not answer any more.
    Lost,
    /// Host: the party's program stopped by itself.
    Program,
}

/// At the party.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inside {
    /// Who is here and what the tables are at, as the host last said.
    pub party: PartyView,
    /// Whether the host is out of reach and being called again. Presses wait.
    pub calling: bool,
    /// The door, for the host alone.
    pub door: Option<Door>,
    /// Somebody new has the name of somebody who is away: the host says whether they
    /// are the same ([`Press::Same`](crate::Press::Same)).
    pub same: Option<Same>,
    /// Whether an answer to a press is still to come.
    pub waiting: bool,
    /// Why the last press changed nothing. Gone with the next one.
    pub refused: Option<Refusal>,
    /// The table whose game this player is in.
    pub playing: Option<Uuid>,
}

/// The door of a party, as its host sees it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Door {
    /// Who can come in.
    pub way: Way,
    /// What keeps new guests out: this goes first on the page. The door is locked with
    /// it, whoever would get past it, and opens again with a new code when it is gone,
    /// unless the host locked it. Looked at every few seconds, so it goes by itself once
    /// the player has changed it. For [`InTheWay::Missing`] and [`InTheWay::Blocked`] the
    /// party has to be opened anew: Windows is asked before one opens. Always `None` but
    /// on Windows.
    pub wall: Option<InTheWay>,
    /// Whether more people knock than it opens for.
    pub crowded: bool,
    /// Where the party is heard. [`Heard::Waiting`]: its network is gone; while it only
    /// moves, the page stays as it was. [`Heard::Choose`]: nobody can come yet, and the
    /// host picks one of `networks` with
    /// [`Order::Network`](baylee_party_wire::host::Order::Network).
    pub heard: Heard,
    /// The networks this computer is on: name, address, whether it looks like a VPN
    /// (`tunnel`), and whether the party is heard there (`open`).
    pub networks: Vec<NetworkView>,
}

/// Who can come in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Way {
    /// Whoever has this code: six digits.
    Open(ShownCode),
    /// Nobody for a moment: a new code is being made.
    NewCode,
    /// Nobody: the host locked it, or it is locked for [`Door::wall`].
    Locked,
    /// Nobody: it locked itself because somebody was guessing.
    Guessed,
}

/// The question whether two are one. The answer names both, so that it cannot be taken
/// for the next question.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Same {
    /// The newcomer.
    pub person: u32,
    /// Who they may be.
    pub was: u32,
    /// What that one is called.
    pub name: String,
    /// Where the new one comes from.
    pub address: IpAddr,
}

impl Inside {
    /// Whether this player is the host.
    #[must_use]
    pub fn hosting(&self) -> bool {
        self.door.is_some()
    }

    /// The table with this id.
    #[must_use]
    pub fn table(&self, id: Uuid) -> Option<&TableView> {
        self.party.tables.iter().find(|table| table.id == id)
    }
}

impl Door {
    /// What guests type, while they can.
    #[must_use]
    pub fn address(&self) -> Option<Ipv4Addr> {
        let mut networks = self.networks.iter();
        networks.find(|one| one.open).map(|one| one.address)
    }

    /// Whether every network there is looks like a VPN.
    #[must_use]
    pub fn only_vpns(&self) -> bool {
        self.networks.iter().all(|one| one.tunnel)
    }
}
