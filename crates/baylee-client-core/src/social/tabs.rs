//! The chat window's tabs and what each shows (the chat window design, §3):
//! All · Lobby · Log · Table · Team, then one tab for each group and one for
//! each person written with ([`ChatView`]), each with a filter of the kinds
//! of line it admits.
//!
//! A player picks only what a tab shows ([`TabFilter`]), never its name or
//! where its composer writes. The filters ride in
//! [`super::ChatPrefs::tabs`], which travels with the account
//! (`Preferences.chat`), one for each [`ChatTab`]: the people's tabs share one
//! and the groups' tabs another.

use serde::{Deserialize, Serialize};

use baylee_protocol::social::Conv;

use super::convs::{ChatLine, ConvId, LineKind};

/// Global was inserted at index one. An older account therefore read the
/// Group filter under Private and could neither see its own whispers nor
/// get an unread count there. The old wire shape has no `global` at all.
/// A client that re-saved those settings filled that field with false and
/// sometimes appended a seventh (Group) entry. Repair that case only with
/// the old, distinctive channel sequence, preserving display choices.
pub(super) fn read_filters<'de, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<Vec<TabFilter>, D::Error> {
    let rows = Vec::<serde_json::Value>::deserialize(deserializer)?;
    let old_wire = rows.len() == 6 && rows.iter().all(|row| row.get("global").is_none());
    let mut tabs = rows
        .into_iter()
        .map(serde_json::from_value)
        .collect::<Result<Vec<TabFilter>, _>>()
        .map_err(serde::de::Error::custom)?;
    if old_wire || shifted_channels(&tabs) {
        if tabs.len() == 7 {
            // An edited seventh slot is a newer Group choice. A default
            // padding slot must not discard an older custom group list.
            let padding = tabs[6] == TabFilter::standard(ChatTab::Group);
            tabs.remove(if padding { 6 } else { 5 });
        }
        tabs.insert(
            ChatTab::Global.index(),
            TabFilter::standard(ChatTab::Global),
        );
        let all = &mut tabs[ChatTab::All.index()];
        if all.log && all.table && all.team && all.whispers && all.groups == GroupPick::All {
            all.global = true;
        }
    }
    Ok(tabs)
}

fn shifted_channels(tabs: &[TabFilter]) -> bool {
    let [_, log, table, team, private, group, rest @ ..] = tabs else {
        return false;
    };
    let channels = |f: &TabFilter| (f.log, f.table, f.team, f.whispers);
    rest.len() <= 1
        && !tabs.iter().any(|tab| tab.global)
        && channels(log) == (true, false, false, false)
        && channels(table) == (false, true, false, false)
        && channels(team) == (false, false, true, false)
        && channels(private) == (false, false, false, true)
        && group.groups != GroupPick::None
        && !group.whispers
}

/// One tab of the chat window as it is drawn and shown.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum ChatView {
    /// A tab there is one of: All, the lobby, the log, the table, the team.
    Fixed(ChatTab),
    /// One conversation, with a person or of a group: it shows and writes to
    /// that one and to nobody else.
    With(ConvId),
}

impl ChatView {
    /// The tab `conv`'s lines are read on.
    #[must_use]
    pub fn of(conv: &ConvId) -> Self {
        match conv {
            Conv::Dm { .. } | Conv::Group { .. } => Self::With(conv.clone()),
            Conv::Global | Conv::Table { .. } | Conv::Team { .. } => Self::Fixed(ChatTab::of(conv)),
        }
    }

    /// Its kind, which names its stored filter.
    #[must_use]
    pub fn tab(&self) -> ChatTab {
        match self {
            Self::Fixed(tab) => *tab,
            Self::With(conv) => ChatTab::of(conv),
        }
    }

    /// The conversation it is the tab of, where it is one's own.
    #[must_use]
    pub fn own(&self) -> Option<&ConvId> {
        match self {
            Self::Fixed(_) => None,
            Self::With(conv) => Some(conv),
        }
    }

    /// The tab of a person, which can be closed.
    #[must_use]
    pub fn is_person(&self) -> bool {
        matches!(self, Self::With(Conv::Dm { .. }))
    }
}

/// The kinds of tab, in drawn order. The number of a kind is its place in the
/// stored filters, so none goes and none moves.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChatTab {
    /// Everything the other tabs show, the game log included.
    All,
    /// Global lobby chat for all online players.
    Global,
    /// The game log.
    Log,
    /// The table's chat.
    Table,
    /// The team's chat, at a team table.
    Team,
    /// The people's tabs, one each.
    Private,
    /// The groups' tabs, one each.
    Group,
}

impl ChatTab {
    /// Every kind, in the order they are drawn.
    pub const ALL: [Self; 7] = [
        Self::All,
        Self::Global,
        Self::Log,
        Self::Table,
        Self::Team,
        Self::Private,
        Self::Group,
    ];

    /// Its place in [`Self::ALL`] (and in [`super::ChatPrefs::tabs`]).
    #[must_use]
    pub fn index(self) -> usize {
        match self {
            Self::All => 0,
            Self::Global => 1,
            Self::Log => 2,
            Self::Table => 3,
            Self::Team => 4,
            Self::Private => 5,
            Self::Group => 6,
        }
    }

    /// A tab the player writes in (not All, not Log).
    #[must_use]
    pub fn is_chat(self) -> bool {
        !matches!(self, Self::All | Self::Log)
    }

    /// Its wire spelling, for `/state.chat`.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Global => "global",
            Self::Log => "log",
            Self::Table => "table",
            Self::Team => "team",
            Self::Private => "private",
            Self::Group => "group",
        }
    }

    /// The tab a conversation's lines are read on.
    #[must_use]
    pub fn of(conv: &ConvId) -> Self {
        match conv {
            Conv::Global => Self::Global,
            Conv::Dm { .. } => Self::Private,
            Conv::Group { .. } => Self::Group,
            Conv::Table { .. } => Self::Table,
            Conv::Team { .. } => Self::Team,
        }
    }
}

/// Which groups a tab shows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum GroupPick {
    /// Every group.
    #[default]
    All,
    /// Only these groups, by id.
    Only(Vec<String>),
    /// None.
    None,
}

impl GroupPick {
    /// Whether the group `id` is shown.
    #[must_use]
    pub fn admits(&self, id: &str) -> bool {
        match self {
            Self::All => true,
            Self::Only(ids) => ids.iter().any(|i| i == id),
            Self::None => false,
        }
    }
}

/// What one tab shows (§3.5): a set of kinds of line, and whether its
/// lines carry their time.
#[allow(clippy::struct_excessive_bools)] // one tick box each, as the dialog draws them
#[derive(Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(default)]
pub struct TabFilter {
    /// Global lobby chat.
    pub global: bool,
    /// The game log's lines. Stored as `game_log`: a bare `log` key in the
    /// preferences a report carries read as the report's own log part.
    #[serde(rename = "game_log", alias = "log")]
    pub log: bool,
    /// Table chat.
    pub table: bool,
    /// Team chat.
    pub team: bool,
    /// Whispers.
    pub whispers: bool,
    /// Group lines.
    pub groups: GroupPick,
    /// Notices: joins and leaves, device changes, invites, "New table".
    pub notices: bool,
    /// A friend coming online or going offline (the lobby; off by default).
    pub friends_presence: bool,
    /// Each line's time.
    pub timestamps: bool,
    /// Only this conversation, whatever else is ticked: a person's or a
    /// group's own tab. Never stored.
    #[serde(skip)]
    pub only: Option<ConvId>,
}

impl Default for TabFilter {
    fn default() -> Self {
        Self::nothing()
    }
}

impl TabFilter {
    /// A filter that admits nothing, with timestamps.
    #[must_use]
    pub const fn nothing() -> Self {
        Self {
            global: false,
            log: false,
            table: false,
            team: false,
            whispers: false,
            groups: GroupPick::None,
            notices: false,
            friends_presence: false,
            timestamps: true,
            only: None,
        }
    }

    /// What `conv`'s own tab shows: that conversation, always. Of the filter
    /// stored for its kind only the notices and the times count: no stored
    /// tick can hide a person's messages from their own tab.
    #[must_use]
    pub fn of_one(conv: &ConvId, stored: &Self) -> Self {
        Self {
            notices: stored.notices,
            timestamps: stored.timestamps,
            only: Some(conv.clone()),
            ..Self::standard(ChatTab::of(conv))
        }
    }

    /// The filter `tab` starts with (§3.1's "Shows" column).
    #[must_use]
    pub fn standard(tab: ChatTab) -> Self {
        let base = Self::nothing();
        match tab {
            ChatTab::All => Self {
                global: true,
                log: true,
                table: true,
                team: true,
                whispers: true,
                groups: GroupPick::All,
                notices: true,
                ..base
            },
            ChatTab::Global => Self {
                global: true,
                notices: true,
                ..base
            },
            ChatTab::Log => Self { log: true, ..base },
            ChatTab::Table => Self {
                table: true,
                notices: true,
                ..base
            },
            ChatTab::Team => Self {
                team: true,
                notices: true,
                ..base
            },
            ChatTab::Private => Self {
                whispers: true,
                notices: true,
                ..base
            },
            ChatTab::Group => Self {
                groups: GroupPick::All,
                notices: true,
                ..base
            },
        }
    }

    /// Every tab's starting filter, in [`ChatTab::ALL`]'s order.
    #[must_use]
    pub fn standard_set() -> Vec<Self> {
        ChatTab::ALL.iter().map(|t| Self::standard(*t)).collect()
    }

    /// Whether a conversation's lines may show at all under this filter.
    #[must_use]
    pub fn admits_conv(&self, conv: &ConvId) -> bool {
        if let Some(only) = &self.only {
            return only == conv;
        }
        match conv {
            Conv::Global => self.global,
            Conv::Dm { .. } => self.whispers,
            Conv::Group { id } => self.groups.admits(id),
            Conv::Table { .. } => self.table,
            Conv::Team { .. } => self.team,
        }
    }

    /// Whether `line` of `conv` shows. A message or a line this client wrote
    /// (a command's answer, a refusal) shows where its conversation does;
    /// a server notice needs [`Self::notices`] too.
    #[must_use]
    pub fn admits(&self, conv: &ConvId, line: &ChatLine) -> bool {
        if !self.admits_conv(conv) {
            return false;
        }
        match line.kind {
            LineKind::Message { .. } | LineKind::Unopened { .. } | LineKind::Notice { .. } => true,
            LineKind::Server { .. } => self.notices,
        }
    }

    /// Whether this filter admits nothing at all.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        !self.global
            && !self.log
            && !self.table
            && !self.team
            && !self.whispers
            && self.groups == GroupPick::None
            && !self.notices
            && !self.friends_presence
    }
}
