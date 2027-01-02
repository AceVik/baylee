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

/// The chat settings as a blob holds them. The levels' older name is a field
/// of its own and no alias: an account keeps every key it was given, so a blob
/// from before the levels that a newer client saved over holds both names, and
/// an alias refuses that as a field given twice.
#[derive(Deserialize)]
#[serde(default)]
#[allow(clippy::struct_excessive_bools)] // Mirrors the independent switches in ChatPrefs.
pub(super) struct StoredPrefs {
    history_days: u16,
    timestamps: bool,
    smileys: bool,
    pictures: super::media::Pictures,
    voice_volume: u8,
    #[serde(deserialize_with = "crate::graphics::lenient")]
    callers: crate::calls::Callers,
    #[serde(deserialize_with = "crate::graphics::lenient")]
    calls_relayed: bool,
    notices: Option<serde_json::Value>,
    sounds: Option<serde_json::Value>,
    toast_text: bool,
    notice_seen: bool,
    #[serde(deserialize_with = "super::tabs::read_filters")]
    tabs: Vec<super::TabFilter>,
}

impl Default for StoredPrefs {
    fn default() -> Self {
        let standard = super::ChatPrefs::default();
        Self {
            history_days: standard.history_days,
            timestamps: standard.timestamps,
            smileys: standard.smileys,
            pictures: standard.pictures,
            voice_volume: standard.voice_volume,
            callers: standard.callers,
            calls_relayed: standard.calls_relayed,
            notices: None,
            sounds: None,
            toast_text: standard.toast_text,
            notice_seen: standard.notice_seen,
            tabs: standard.tabs,
        }
    }
}

impl From<StoredPrefs> for super::ChatPrefs {
    fn from(stored: StoredPrefs) -> Self {
        let read = |levels: serde_json::Value| read_levels(levels).ok();
        let older = || stored.sounds.and_then(read);
        Self {
            history_days: stored.history_days,
            timestamps: stored.timestamps,
            smileys: stored.smileys,
            pictures: stored.pictures,
            voice_volume: stored.voice_volume.min(100),
            callers: stored.callers,
            calls_relayed: stored.calls_relayed,
            notices: stored
                .notices
                .and_then(read)
                .or_else(older)
                .unwrap_or_default(),
            toast_text: stored.toast_text,
            notice_seen: stored.notice_seen,
            tabs: stored.tabs,
        }
    }
}

/// Reads the levels, or what the older sound switches come to.
fn read_levels<'de, D: Deserializer<'de>>(from: D) -> Result<Levels, D::Error> {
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
