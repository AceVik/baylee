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
//! Every other system needs none of this, and says [`Rule::NotNeeded`].

#[cfg(any(windows, test))]
mod list;
#[cfg(windows)]
#[path = "windows.rs"]
mod system;
#[cfg(not(windows))]
#[path = "elsewhere.rs"]
mod system;

use std::path::Path;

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
    /// Windows made it when somebody closed its question. [`allow`] takes it away.
    Blocked,
    /// A rule keeps everybody from our port. A person made it on purpose, so it is
    /// theirs to take away, and [`allow`] does nothing and asks nothing.
    Barred,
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

/// How it stands now for a party whose program is `program`. Reads a few hundred
/// lines: not every frame.
#[must_use]
pub fn rule(program: &Path) -> Rule {
    system::rule(program)
}

/// Lets guests through. Windows asks the player for an administrator's yes, and
/// this waits for it: not on the frame thread. Each change is one question: mostly one
/// in all, one more when [`rule`] said [`Rule::Blocked`], and one more when our own
/// rule is there and was changed by hand.
///
/// # Errors
/// [`Unchanged`].
pub fn allow(program: &Path) -> Result<(), Unchanged> {
    system::allow(program)
}

/// Takes the rule away again, with the same question.
///
/// # Errors
/// [`Unchanged`].
pub fn forget() -> Result<(), Unchanged> {
    system::forget()
}

/// The firewall's own lines about our port and `program`, for somebody who looks
/// for what is wrong. Empty everywhere but on Windows.
#[must_use]
pub fn lines(program: &Path) -> Vec<String> {
    system::lines(program)
}
