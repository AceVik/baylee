//! What a new line does (§10.6): it counts, shows itself, sounds, given the
//! player's settings, do not disturb, focus, mute and ignore.

use serde::{Deserialize, Deserializer};

use super::convs::ConvKind;
use crate::notices::{Kind, Level, Levels};

/// A chat sound cue (§11.11).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ChatCue {
    /// Two soft rising notes.
    Whisper,
    /// A brighter ping.
    Mention,
    /// A chime.
    FriendRequest,
    /// One quiet note.
    GroupLine,
    /// The service accepted this client's outgoing line.
    Sent,
}

/// Where the player is when a line arrives.
#[allow(clippy::struct_excessive_bools)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct NotifyContext {
    /// The chat stands open on this line's conversation, with nothing over it.
    pub open: bool,
    /// The player reads it there: at its end, with the window in front.
    pub read: bool,
    /// The player's status is do not disturb.
    pub dnd: bool,
    /// The window has the focus.
    pub focused: bool,
    /// The player owes the table a decision: nothing sounds but a whisper
    /// or a mention, and the lane shows nothing until they are done
    /// ([`crate::notices::Lane`]).
    pub question_up: bool,
    /// The line mentions this player.
    pub mention: bool,
}

/// What a line does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Notify {
    /// Counts on the tab, panel, pill and door.
    pub badge: bool,
    /// Goes into the lane of notices.
    pub toast: bool,
    /// Plays a cue.
    pub sound: Option<ChatCue>,
}

/// Which kind of notice a line is. A line that names the player is personal
/// wherever it is said.
#[must_use]
pub const fn notice_of(kind: ConvKind, mention: bool) -> Kind {
    if mention {
        return Kind::Personal;
    }
    match kind {
        ConvKind::Whisper | ConvKind::Global => Kind::Personal,
        ConvKind::Group => Kind::Groups,
        ConvKind::Table | ConvKind::Team => Kind::TableChat,
    }
}

/// What a line of `kind` does. An ignored sender's line (it is hidden), a
/// muted conversation's and one the player is reading do nothing at all; do
/// not disturb leaves the count alone; the rest is as loud as the player
/// set its kind. The global chat only ever speaks up to name somebody.
#[must_use]
pub fn on_line(
    kind: ConvKind,
    muted: bool,
    ignored: bool,
    levels: &Levels,
    ctx: NotifyContext,
) -> Notify {
    if ignored || muted || ctx.read {
        return Notify::default();
    }
    if ctx.dnd || (kind == ConvKind::Global && !ctx.mention) {
        return Notify {
            badge: true,
            ..Notify::default()
        };
    }
    let level = levels.of(notice_of(kind, ctx.mention));
    let (cue, quiet) = if ctx.mention {
        (ChatCue::Mention, false)
    } else {
        match kind {
            ConvKind::Whisper | ConvKind::Global => (ChatCue::Whisper, false),
            // A group chatters: with the window in front it is seen.
            ConvKind::Group => (ChatCue::GroupLine, ctx.question_up || ctx.focused),
            ConvKind::Table | ConvKind::Team => (ChatCue::GroupLine, ctx.question_up),
        }
    };
    Notify {
        badge: true,
        // Open in front of the player it says itself; without the focus, or
        // scrolled back, they may look elsewhere, so it counts and sounds.
        toast: level.shows() && !ctx.open,
        sound: (level.sounds() && !quiet).then_some(cue),
    }
}

/// The sound switches a blob from before the levels holds: always all five.
#[allow(clippy::struct_excessive_bools)] // a stored shape
#[derive(Deserialize)]
struct Sounds {
    whisper: bool,
    mention: bool,
    group: bool,
    table: bool,
    friend_online: bool,
}

impl From<Sounds> for Levels {
    fn from(was: Sounds) -> Self {
        let heard = |on: bool| if on { Level::Sound } else { Level::Silent };
        Self {
            personal: heard(was.whisper || was.mention),
            groups: heard(was.group),
            table_chat: heard(was.table),
            friend_online: if was.friend_online {
                Level::Sound
            } else {
                Level::Off
            },
            ..Self::default()
        }
    }
}

/// Reads the levels, or what the older sound switches come to.
pub(super) fn read_levels<'de, D: Deserializer<'de>>(from: D) -> Result<Levels, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Stored {
        Before(Sounds),
        Now(Levels),
    }
    Ok(match Stored::deserialize(from)? {
        Stored::Before(was) => was.into(),
        Stored::Now(levels) => levels,
    })
}
