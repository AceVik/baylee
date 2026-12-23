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
mod windows;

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
    /// Another rule keeps guests out, whatever ours says. Mostly Windows made it
    /// when somebody closed its question.
    Blocked,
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
    #[cfg(windows)]
    return windows::rule(program);
    #[cfg(not(windows))]
    {
        let _ = program;
        Rule::NotNeeded
    }
}

/// Lets guests through. Windows asks the player for an administrator's yes, and
/// this waits for it: not on the frame thread. A rule that keeps
/// `program` from the network is taken away first, and Windows asks for that as
/// well: twice in all, only when [`rule`] said [`Rule::Blocked`].
///
/// # Errors
/// [`Unchanged`].
pub fn allow(program: &Path) -> Result<(), Unchanged> {
    #[cfg(windows)]
    return windows::allow(program);
    #[cfg(not(windows))]
    {
        let _ = program;
        Ok(())
    }
}

/// Takes the rule away again, with the same question.
///
/// # Errors
/// [`Unchanged`].
pub fn forget() -> Result<(), Unchanged> {
    #[cfg(windows)]
    return windows::forget();
    #[cfg(not(windows))]
    Ok(())
}
