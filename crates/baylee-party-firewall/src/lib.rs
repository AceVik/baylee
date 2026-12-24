//! The one rule a LAN party needs in the Windows firewall.
//!
//! Windows asks by itself when a program listens, but a player who may not
//! administer the computer gets a *block* rule whatever they answer, and so does
//! everybody who closes the question. Such a rule wins over every later
//! permission. So the client asks first, in its own words, and before the party
//! listens for the first time.
//!
//! The rule names our port and no program: updates live in folders of their own,
//! and a rule for a program would be lost with each. It holds for private
//! networks and for the own subnet, never for a public network.
//!
//! What runs with administrator rights is `netsh` out of the system's own folder
//! with fixed words. Nothing of ours ever does: our folder is the player's to
//! write to, and so anybody's who runs as them.
//!
//! [`Firewall`] decides, and [`System`] is what only Windows can say or do. So the
//! decisions are tested on every system, with a Windows whose answers a test plays.
//! Every other system needs none of this, and says [`Rule::NotNeeded`].

mod list;
#[cfg(any(test, feature = "test-support"))]
pub mod played;
#[cfg(windows)]
#[path = "windows/mod.rs"]
mod system;
#[cfg(not(windows))]
#[path = "elsewhere.rs"]
mod system;
#[cfg(test)]
mod tests;

/// Whether this system has a firewall that asks before others may join: Windows alone.
pub use system::ASKS;

use baylee_party_wire::limits::PORT;
use list::{Found, Ours};
use std::fmt::Debug;
use std::net::Ipv4Addr;
use std::path::PathBuf;
use std::sync::Arc;

/// How the firewall stands to a party.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    /// This system asks for itself, or has nothing to ask.
    NotNeeded,
    /// Guests come through.
    Present,
    /// The player has to allow it first: there is no rule, or it was changed or
    /// switched off.
    Missing,
    /// Another rule keeps guests from this program, whatever ours says. Mostly
    /// Windows made it when somebody closed its question. [`Firewall::allow`] takes it
    /// away, with every other rule for what comes in to this program.
    Blocked,
    /// A rule keeps everybody from our port. A person made it on purpose, so it is
    /// theirs to take away, and [`Firewall::allow`] does nothing and asks nothing.
    Barred,
    /// Windows is set to let nobody in, whatever its rules say. A person's choice too.
    Shut,
    /// Windows does not count the network as private, and our rule is for no other.
    /// The player can change that in Windows' settings.
    NotPrivate,
    /// Windows does not say. Nobody knows whether guests come through.
    Unknown,
}

/// Why nothing was changed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, thiserror::Error)]
pub enum Unchanged {
    /// The player said no to Windows' question, or may not say yes.
    #[error("the change was not allowed")]
    Refused,
    /// Windows did not do it.
    #[error("Windows did not change the firewall")]
    Failed,
}

/// What only the system can say or do.
pub trait System: Debug + Send + Sync {
    /// The firewall's rules, one a line. `None`: it does not say.
    fn rules(&self) -> Option<Vec<String>>;

    /// Whether the firewall lets nobody in on private networks, whatever its rules say.
    fn shut(&self) -> bool;

    /// This computer's address on each network, and whether the system counts that
    /// network as private. `None`: it does not say.
    fn networks(&self) -> Option<Vec<(Ipv4Addr, bool)>>;

    /// Runs `netsh` with these words as an administrator. The system asks the player,
    /// and this waits for both.
    fn netsh(&self, words: &str) -> Ran;
}

/// What became of `netsh`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ran {
    /// It ended with this code.
    Ended(u32),
    /// It was started, and nobody saw it end.
    Late,
    /// It was never started, for this error of the system's.
    Never(u32),
}

/// Windows' error when somebody says no to its question, or closes it
/// (`ERROR_CANCELLED`).
pub const CANCELLED: u32 = 1223;

impl Ran {
    fn done(self) -> Result<(), Unchanged> {
        match self {
            Self::Ended(0) => Ok(()),
            Self::Never(CANCELLED) => Err(Unchanged::Refused),
            Self::Ended(_) | Self::Late | Self::Never(_) => Err(Unchanged::Failed),
        }
    }
}

/// The firewall, for a party whose program is this one. Everything here reads a few
/// hundred lines or waits for the player: not on the frame thread.
#[derive(Clone, Debug)]
pub struct Firewall {
    program: PathBuf,
    /// `None`: there is nothing to ask and nothing to change.
    system: Option<Arc<dyn System>>,
}

impl Firewall {
    /// This computer's.
    #[must_use]
    pub fn of(program: PathBuf) -> Self {
        Self {
            program,
            system: system::system(),
        }
    }

    /// One of this system.
    #[must_use]
    pub fn with(program: PathBuf, system: Arc<dyn System>) -> Self {
        Self {
            program,
            system: Some(system),
        }
    }

    /// What stands between a guest and a party that is heard at `at`. Before the party
    /// has an address: at any network this computer is on.
    #[must_use]
    pub fn rule(&self, at: Option<Ipv4Addr>) -> Rule {
        let Some(system) = &self.system else {
            return Rule::NotNeeded;
        };
        let (Some(found), Some(networks)) = (self.look(&**system), system.networks()) else {
            return Rule::Unknown;
        };
        let private = match at {
            Some(at) => networks.contains(&(at, true)),
            // On no network at all it is not the firewall that keeps guests out.
            None => networks.is_empty() || networks.iter().any(|(_, private)| *private),
        };
        // First what the player has to change elsewhere: until then a yes to Windows'
        // question would help nobody.
        if found.barred {
            Rule::Barred
        } else if system.shut() {
            Rule::Shut
        } else if !private {
            Rule::NotPrivate
        } else if found.blocked {
            Rule::Blocked
        } else if found.ours == Ours::Right {
            Rule::Present
        } else {
            Rule::Missing
        }
    }

    /// Whether this system has a rule to ask for at all.
    #[must_use]
    pub fn asks(&self) -> bool {
        self.system.is_some()
    }

    /// Whether our rule is there, for a switch in the settings that takes it away again. A
    /// list that cannot be read counts as a yes: better a switch that does nothing than a
    /// rule nobody hears of.
    #[must_use]
    pub fn allowed(&self) -> bool {
        let Some(system) = &self.system else {
            return false;
        };
        let found = self.look(&**system);
        found.is_none_or(|found| found.ours != Ours::Missing)
    }

    /// Lets guests through. Windows asks the player for an administrator's yes, and
    /// this waits for it. Each change is one question: mostly one in all, one more when
    /// [`Self::rule`] said [`Rule::Blocked`], and one more when our own rule is there
    /// and was changed by hand. So a player is told no number. `Ok` means that the rules were read again afterwards
    /// and let guests in.
    ///
    /// # Errors
    /// [`Unchanged`]. After the first of two questions was answered with yes, what it
    /// asked for is done.
    pub fn allow(&self) -> Result<(), Unchanged> {
        let Some(system) = &self.system else {
            return Ok(());
        };
        let program = self.named().ok_or(Unchanged::Failed)?;
        let found = self.look(&**system).ok_or(Unchanged::Failed)?;
        if found.barred {
            return Err(Unchanged::Failed);
        }
        if found.blocked {
            // `netsh` picks rules by name, direction, program, address, port and
            // protocol, and not by what they do. Windows calls the ones it makes for a
            // program all the same, so those that let somebody in go too, and the page
            // says so before the press.
            let words =
                format!("advfirewall firewall delete rule name=all dir=in program=\"{program}\"");
            system.netsh(&words).done()?;
        }
        if found.ours == Ours::Changed {
            self.forget()?;
        }
        if found.ours != Ours::Right {
            let words = format!(
                "advfirewall firewall add rule name=\"{}\" dir=in action=allow protocol=TCP \
                 localport={PORT} remoteip=localsubnet profile=private",
                list::name()
            );
            system.netsh(&words).done()?;
        }
        confirmed(
            self.look(&**system)
                .is_some_and(|found| found.ours == Ours::Right && !found.blocked && !found.barred),
        )
    }

    /// Takes the rule away again, with the same question.
    ///
    /// # Errors
    /// [`Unchanged`].
    pub fn forget(&self) -> Result<(), Unchanged> {
        let Some(system) = &self.system else {
            return Ok(());
        };
        let gone = || {
            let found = self.look(&**system)?;
            Some(found.ours == Ours::Missing)
        };
        if gone().ok_or(Unchanged::Failed)? {
            return Ok(());
        }
        let words = format!("advfirewall firewall delete rule name=\"{}\"", list::name());
        system.netsh(&words).done()?;
        confirmed(gone() == Some(true))
    }

    /// The firewall's own lines about our port and the program, for somebody who looks
    /// for what is wrong. Empty everywhere but on Windows.
    #[must_use]
    pub fn lines(&self) -> Vec<String> {
        let program = self.program.to_string_lossy().to_lowercase();
        let port = format!("={PORT}|");
        let ours = |line: &String| line.contains(&port) || line.to_lowercase().contains(&program);
        let rules = self.system.as_ref().and_then(|system| system.rules());
        rules.unwrap_or_default().into_iter().filter(ours).collect()
    }

    fn look(&self, system: &dyn System) -> Option<Found> {
        let rules = system.rules()?;
        let program = self.named().unwrap_or_default();
        Some(list::read(rules.iter().map(String::as_str), program))
    }

    /// The path as it stands in a rule, and fit to stand between two quotes.
    fn named(&self) -> Option<&str> {
        let path = self.program.to_str()?;
        (self.program.is_absolute() && list::quotable(path)).then_some(path)
    }
}

fn confirmed(done: bool) -> Result<(), Unchanged> {
    if done { Ok(()) } else { Err(Unchanged::Failed) }
}
