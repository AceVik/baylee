//! Conversations and their lines (§10.1): what a tab holds, what a message
//! says once opened, its unread count and whether it is muted.

use serde::{Deserialize, Serialize};

use baylee_protocol::social::{Conv, MAX_TEXT_CHARS, Person};

use super::media::{FileId, Media};
use super::text;
use super::words::ChatPhrase;

/// A conversation's id: the protocol's [`Conv`] (`dm:…`, `grp:…`, `tbl:…`,
/// `team:…`).
pub type ConvId = Conv;

/// The most lines a conversation holds in memory; older ones stay in the
/// history file (§10.2).
pub const LINES_KEPT: usize = 500;

/// The most characters of a message a toast shows ([`Body::preview`]).
pub const PREVIEW_CHARS: usize = 80;

/// One line, named: its conversation and its id (a message's `UUIDv7`, or
/// `local-<n>` for a line this client wrote itself).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct LineKey {
    /// The conversation.
    pub conv: ConvId,
    /// The line's id.
    pub id: String,
}

/// A message's body (§4.2): its text, the cards it links and the players it
/// mentions. Spans are in characters, brackets included, as
/// [`crate::bugreport::refs::CardMention`] counts them.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    /// The text, at most [`MAX_TEXT_CHARS`] characters.
    pub text: String,
    /// Card links.
    #[serde(default)]
    pub links: Vec<BodyLink>,
    /// Mentions of players.
    #[serde(default)]
    pub mentions: Vec<BodyMention>,
    /// `/me`: drawn as `* Name text`.
    #[serde(default)]
    pub emote: bool,
    /// Optional context, kept inside the message's normal encryption boundary.
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "super::attachment::decode"
    )]
    pub attachment: Option<super::Attachment>,
}

/// A card a body links: `[Name]` at `at`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyLink {
    /// `[start, end)` in characters, brackets included.
    pub at: [usize; 2],
    /// The append-only ledger's `CardIndex`.
    pub card: u32,
    /// The face showing.
    #[serde(default)]
    pub face: u8,
    /// The printing, when the sender had one.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub print: Option<BodyPrint>,
}

/// A printing, as a link names it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyPrint {
    /// Scryfall's printing id.
    pub scryfall_id: String,
    /// The printing's language.
    pub lang: String,
}

impl BodyPrint {
    /// Only canonical ids and short catalogue language codes reach the cache.
    pub fn valid(&self) -> bool {
        baylee_protocol::social::valid_uuid(&self.scryfall_id)
            && (2..=4).contains(&self.lang.len())
            && self.lang.bytes().all(|b| b.is_ascii_lowercase())
    }
}

/// A player a body mentions: `[@Name#tag]` at `at`.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct BodyMention {
    /// `[start, end)` in characters, brackets included.
    pub at: [usize; 2],
    /// The player's tag.
    pub tag: String,
}

impl Body {
    /// File credentials are only meaningful inside a personal delivery.
    pub fn media(&self) -> Option<&super::media::Media> {
        match &self.attachment {
            Some(super::Attachment::Media(file)) => Some(file),
            _ => None,
        }
    }

    /// The message must stay inside the sealed channel, including on retry.
    pub fn holds_replay_link(&self) -> bool {
        matches!(
            &self.attachment,
            Some(super::Attachment::Replay { link: Some(_), .. })
        )
    }

    /// Budget the exact bytes that will be sealed, including JSON escaping.
    pub fn fits_chat(&self) -> bool {
        self.attachment
            .as_ref()
            .is_none_or(super::Attachment::valid)
            && serde_json::to_vec(self)
                .is_ok_and(|b| b.len() <= baylee_protocol::social::MAX_BODY_BYTES)
    }

    /// The body as it is shown and kept: without the password an invitation carries.
    #[must_use]
    pub fn kept(&self) -> Self {
        let mut kept = self.clone();
        if let Some(super::Attachment::Table(to)) = &mut kept.attachment {
            to.key = None;
        }
        kept
    }

    /// The table or draft it invites to.
    #[must_use]
    pub fn invitation(&self) -> Option<&super::Invitation> {
        match &self.attachment {
            Some(super::Attachment::Table(to)) => Some(to),
            _ => None,
        }
    }

    /// A received body as it may be drawn (§4.2 step 5): the text cleaned
    /// ([`text::clean`]), and spans kept only when they lie inside the text,
    /// in order, without overlapping, and the text needed no cleaning (a
    /// cleaned text's characters moved under them). `None` for a body with
    /// no text at all.
    #[must_use]
    pub fn checked(self) -> Option<Self> {
        let moved = text::needs_cleaning(&self.text);
        let text = text::clean(&self.text);
        if text.trim().is_empty() {
            return None;
        }
        let len = text.chars().count();
        let fits = |at: [usize; 2]| at[0] < at[1] && at[1] <= len;
        let (links, mentions) = if moved {
            (Vec::new(), Vec::new())
        } else {
            let mut links: Vec<BodyLink> = self.links.into_iter().filter(|l| fits(l.at)).collect();
            let mut mentions: Vec<BodyMention> = self
                .mentions
                .into_iter()
                .filter(|m| fits(m.at) && baylee_protocol::social::valid_tag(&m.tag))
                .collect();
            links.sort_by_key(|l| l.at);
            mentions.sort_by_key(|m| m.at);
            let mut spans: Vec<[usize; 2]> = links
                .iter()
                .map(|l| l.at)
                .chain(mentions.iter().map(|m| m.at))
                .collect();
            spans.sort_unstable();
            let overlaps = spans.windows(2).any(|w| w[0][1] > w[1][0]);
            if overlaps {
                (Vec::new(), Vec::new())
            } else {
                (links, mentions)
            }
        };
        // Such a line keeps no evidence for a report, so it says nothing of its own.
        let attachment = self.attachment.filter(|attachment| match attachment {
            super::Attachment::Table(to) => to.valid() && to.words() == text,
            super::Attachment::Card { .. } | super::Attachment::Media(_) => attachment.valid(),
            super::Attachment::Sticker { .. } => {
                attachment.valid()
                    && text
                        .strip_prefix('[')
                        .and_then(|s| s.strip_suffix(']'))
                        .is_some_and(|s| {
                            !s.trim().is_empty() && s.len() <= 48 && !s.contains(['[', ']', '\n'])
                        })
            }
            _ => true,
        });
        Some(Self {
            text,
            links,
            mentions,
            emote: self.emote,
            attachment,
        })
    }

    /// The body as a toast shows it: one line (every line break a space), at
    /// most [`PREVIEW_CHARS`] characters and `…` where it was cut, with only
    /// the links and mentions that lie wholly inside what is kept: whatever
    /// a sender writes, a toast holds one short line of it.
    #[must_use]
    pub fn preview(&self) -> Self {
        // One character for one: the spans still count the same characters.
        let line = self.text.replace('\n', " ");
        let mut text: String = line.chars().take(PREVIEW_CHARS).collect();
        if line.chars().count() > PREVIEW_CHARS {
            text.push('…');
        }
        let kept = |at: [usize; 2]| at[1] <= PREVIEW_CHARS;
        Self {
            text,
            links: self.links.iter().filter(|l| kept(l.at)).cloned().collect(),
            mentions: self
                .mentions
                .iter()
                .filter(|m| kept(m.at))
                .cloned()
                .collect(),
            emote: self.emote,
            attachment: None,
        }
    }

    /// Whether `tag` is mentioned.
    #[must_use]
    pub fn mentions_tag(&self, tag: &str) -> bool {
        self.mentions.iter().any(|m| m.tag == tag)
    }

    /// The characters of `at` in the text.
    #[must_use]
    pub fn span_text(&self, at: [usize; 2]) -> String {
        self.text
            .chars()
            .skip(at[0])
            .take(at[1].saturating_sub(at[0]))
            .collect()
    }
}

/// Where a line is in its life.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum LineState {
    /// Delivered, or sent and stored by the gateway.
    Final,
    /// Sent and not yet answered: drawn at 60 % with `◌`.
    Pending,
    /// Not sent: drawn with `!`; its menu offers Retry and Remove.
    Failed,
}

/// What a line is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// A message, received or sent.
    Message {
        /// Who wrote it (handle from the gateway, never from the body).
        from: Person,
        /// Whether this account wrote it.
        mine: bool,
        /// What it says.
        body: Body,
    },
    /// A message that came and cannot be opened, with the reason in plain
    /// words. It is tried again when its sender's keys come, and the message
    /// takes this line's place then.
    Unopened {
        /// Who sent it, by the service's word.
        from: Person,
        /// Why; `{0}` is the sender.
        phrase: ChatPhrase,
    },
    /// A line this client writes (a device change, a refusal, a command's
    /// answer): never a message, never sent.
    Notice {
        /// What it says.
        phrase: ChatPhrase,
        /// Its placeholders' values.
        args: Vec<String>,
    },
    /// A line the gateway wrote (a member joined, a rename): drawn as a
    /// server notice.
    Server {
        /// What it says.
        phrase: ChatPhrase,
        /// Its placeholders' values.
        args: Vec<String>,
    },
}

/// One line of a conversation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChatLine {
    /// Its name.
    pub key: LineKey,
    /// When: the gateway's receipt time for a message, the local clock for
    /// a line written here, Unix milliseconds.
    pub at: u64,
    /// What it is.
    pub kind: LineKind,
    /// Sent, pending or failed.
    pub state: LineState,
    /// From an ignored player: drawn as "1 hidden message" until opened.
    pub hidden: bool,
    /// Mentions this account: drawn lit.
    pub mentions_me: bool,
    /// Why a failed line failed.
    pub failure: Option<ChatPhrase>,
    /// Written under a new key of somebody the player had verified by hand,
    /// before they agreed to it: drawn with a mark.
    pub unchecked: bool,
}

impl ChatLine {
    /// The message's sender's tag, for a message.
    #[must_use]
    pub fn from_tag(&self) -> Option<&str> {
        match &self.kind {
            LineKind::Message { from, .. } | LineKind::Unopened { from, .. } => Some(&from.tag),
            _ => None,
        }
    }

    /// The message's body, for a message.
    #[must_use]
    pub fn body(&self) -> Option<&Body> {
        match &self.kind {
            LineKind::Message { body, .. } => Some(body),
            _ => None,
        }
    }

    /// The file it names.
    #[must_use]
    pub fn file(&self) -> Option<&Media> {
        self.body()?.media()
    }
}

/// Which kind of conversation, for notifications and the tab's ink.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ConvKind {
    /// Global lobby chat for all online players.
    Global,
    /// A whisper.
    Whisper,
    /// A group.
    Group,
    /// A table.
    Table,
    /// A team at a table.
    Team,
}

impl ConvKind {
    /// The kind of `id`.
    #[must_use]
    pub fn of(id: &ConvId) -> Self {
        match id {
            Conv::Global => Self::Global,
            Conv::Dm { .. } => Self::Whisper,
            Conv::Group { .. } => Self::Group,
            Conv::Table { .. } => Self::Table,
            Conv::Team { .. } => Self::Team,
        }
    }
}

/// One tab: a conversation's lines, unread count and settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conversation {
    /// Its id.
    pub id: ConvId,
    /// Its title: the partner's handle (or nickname), the group's name,
    /// "Table" or "Team".
    pub title: String,
    /// Its lines, oldest first, at most [`LINES_KEPT`].
    pub lines: Vec<ChatLine>,
    /// Lines that arrived since it was last read.
    pub unread: u32,
    // Messages can arrive out of order or be interleaved with our own
    // echoes and notices. A count alone cannot identify the divider.
    unread_ids: std::collections::BTreeSet<String>,
    // The log has more lines than are listed, and their files are kept as
    // long as they are.
    older_files: std::collections::BTreeSet<(u64, FileId)>,
    /// Muted: no badge, sound or toast; a dim count only.
    pub muted: bool,
    /// The members, for a table, team or group (the gateway's list).
    pub members: Vec<Person>,
    /// Still open as a tab (a closed whisper reopens on its next line).
    pub open: bool,
    /// When a table or team conversation stopped being this account's
    /// (its table was swept or it left the chair); lines from its members
    /// are accepted for one hour after (§4.2 step 6).
    pub ended_at: Option<u64>,
}

impl Conversation {
    /// A new, empty conversation.
    #[must_use]
    pub fn new(id: ConvId, title: String) -> Self {
        Self {
            id,
            title,
            lines: Vec::new(),
            unread: 0,
            unread_ids: std::collections::BTreeSet::new(),
            older_files: std::collections::BTreeSet::new(),
            muted: false,
            members: Vec::new(),
            open: true,
            ended_at: None,
        }
    }

    /// Its kind.
    #[must_use]
    pub fn kind(&self) -> ConvKind {
        ConvKind::of(&self.id)
    }

    /// Puts `line` in order (by time, then id: the gateway's order, §4.6)
    /// and keeps at most [`LINES_KEPT`]. A line with a key already here
    /// replaces it.
    pub fn insert(&mut self, line: ChatLine) {
        // A pending line that became final may move: the gateway's time
        // replaces the local one.
        self.lines.retain(|l| l.key != line.key);
        let at = self
            .lines
            .partition_point(|l| (l.at, &l.key.id) <= (line.at, &line.key.id));
        self.lines.insert(at, line);
        if self.lines.len() > LINES_KEPT {
            let extra = self.lines.len() - LINES_KEPT;
            for dropped in self.lines.drain(..extra) {
                self.unread_ids.remove(&dropped.key.id);
                self.older_files
                    .extend(dropped.file().map(|file| (dropped.at, file.file_id())));
            }
            self.unread = self.unread_ids.len() as u32;
        }
    }

    pub(super) fn note_unread(&mut self, id: &str) {
        // A very old envelope can fall out of the bounded history on arrival.
        if self.line(id).is_some() && self.unread_ids.insert(id.to_owned()) {
            self.unread += 1;
        }
    }

    pub(super) fn remove_line(&mut self, id: &str) {
        self.lines.retain(|line| line.key.id != id);
        if self.unread_ids.remove(id) {
            self.unread = self.unread_ids.len() as u32;
        }
    }

    /// Takes the lines off the list. They are back at the next start.
    pub(super) fn clear_lines(&mut self) {
        let files = self.lines.iter();
        let files = files.filter_map(|line| Some((line.at, line.file()?.file_id())));
        self.older_files.extend(files);
        self.lines.clear();
        self.mark_read();
    }

    /// The files its messages name, also those of messages too old to list.
    pub(super) fn files(&self) -> impl Iterator<Item = FileId> {
        let listed = self.lines.iter().filter_map(|line| line.file());
        let older = self.older_files.iter().map(|(_, file)| *file);
        listed.map(Media::file_id).chain(older)
    }

    pub(super) fn note_older_file(&mut self, at: u64, file: &Media) {
        self.older_files.insert((at, file.file_id()));
    }

    pub(super) fn mark_read(&mut self) {
        self.unread_ids.clear();
        self.unread = 0;
    }

    /// Drops the lines written up to `until`.
    pub(super) fn drop_until(&mut self, until: u64) {
        self.lines.retain(|line| line.at > until);
        self.older_files.retain(|(at, _)| *at > until);
        let lines = &self.lines;
        self.unread_ids
            .retain(|id| lines.iter().any(|line| line.key.id == *id));
        self.unread = self.unread_ids.len() as u32;
    }

    pub(super) fn remove_hidden_unread(&mut self) {
        for line in self.lines.iter().filter(|l| l.hidden) {
            self.unread_ids.remove(&line.key.id);
        }
        self.unread = self.unread_ids.len() as u32;
    }

    /// The actual unread messages, in displayed order.
    pub fn unread_lines(&self) -> impl Iterator<Item = &ChatLine> {
        self.lines
            .iter()
            .filter(|l| !l.hidden && self.unread_ids.contains(&l.key.id))
    }

    /// The line named `id`.
    #[must_use]
    pub fn line(&self, id: &str) -> Option<&ChatLine> {
        self.lines.iter().find(|l| l.key.id == id)
    }

    /// The line named `id`, to change.
    pub fn line_mut(&mut self, id: &str) -> Option<&mut ChatLine> {
        self.lines.iter_mut().find(|l| l.key.id == id)
    }

    /// Whether `tag` is a member now.
    #[must_use]
    pub fn has_member(&self, tag: &str) -> bool {
        self.members.iter().any(|m| m.tag == tag)
    }
}

/// The longest text a composer sends, in characters (§8.5).
pub const COMPOSE_LIMIT: usize = MAX_TEXT_CHARS;
