//! The sections of the administration, and who may see which.

use crate::i18n::{Lang, Phrase};

/// Whose administration a section is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    /// The gateway one is connected to.
    Gateway,
    /// Baylee Central.
    Central,
}

/// A section of the page.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Section {
    /// How the gateway is right now.
    #[default]
    Overview,
    /// The tables that are open and the games that run.
    Tables,
    /// Games that are over.
    Games,
    /// Accounts and who is here.
    Players,
    /// Cards, their blocks and how complete the sets are.
    Cards,
    /// What people do with the cards.
    CardUse,
    /// How much is played, for how long and with which end.
    Statistics,
    /// Who wins.
    Balance,
    /// When people play, and who comes back.
    Hours,
    /// Lost connections and answer times.
    Connections,
    /// The house and the models.
    Ai,
    /// What the administration tells players.
    Notices,
    /// The machine.
    Server,
    /// Central's accounts and its ranked games in sums.
    Central,
    /// The ladder.
    Ladder,
    /// Finished ranked games.
    Matches,
    /// Central's accounts.
    Accounts,
    /// The AI players of the ladder.
    AiPlayers,
    /// Bug reports.
    Reports,
    /// The Daily, the Weekly and the Tower.
    Challenges,
    /// Whether the chat works.
    Chat,
    /// Registered gateways.
    Gateways,
    /// Who changed what.
    Audit,
}

impl Section {
    /// Every section in the order of the list.
    pub const ALL: [Self; 23] = [
        Self::Overview,
        Self::Tables,
        Self::Games,
        Self::Players,
        Self::Cards,
        Self::CardUse,
        Self::Statistics,
        Self::Balance,
        Self::Hours,
        Self::Connections,
        Self::Ai,
        Self::Notices,
        Self::Server,
        Self::Central,
        Self::Ladder,
        Self::Matches,
        Self::Accounts,
        Self::AiPlayers,
        Self::Reports,
        Self::Challenges,
        Self::Chat,
        Self::Gateways,
        Self::Audit,
    ];

    /// Whose it is.
    #[must_use]
    pub const fn side(self) -> Side {
        match self {
            Self::Overview
            | Self::Tables
            | Self::Games
            | Self::Players
            | Self::Cards
            | Self::CardUse
            | Self::Statistics
            | Self::Balance
            | Self::Hours
            | Self::Connections
            | Self::Ai
            | Self::Notices
            | Self::Server => Side::Gateway,
            Self::Central
            | Self::Ladder
            | Self::Matches
            | Self::Accounts
            | Self::AiPlayers
            | Self::Reports
            | Self::Challenges
            | Self::Chat
            | Self::Gateways
            | Self::Audit => Side::Central,
        }
    }

    /// Whether a gateway from before 0.5.3 has it too: such a gateway answers
    /// what is here now and nothing of what was.
    #[must_use]
    pub const fn of_old(self) -> bool {
        matches!(
            self,
            Self::Overview | Self::Tables | Self::Players | Self::Server
        )
    }

    /// Whether what it shows is of a period the reader chooses.
    #[must_use]
    pub const fn of_a_period(self) -> bool {
        matches!(
            self,
            Self::CardUse
                | Self::Statistics
                | Self::Balance
                | Self::Hours
                | Self::Connections
                | Self::Ai
                | Self::Central
                | Self::Ladder
                | Self::Challenges
                | Self::Chat
        )
    }

    /// Its name in the list.
    #[must_use]
    pub fn name(self, lang: Lang) -> &'static str {
        match self {
            Self::Overview => Phrase::ManageTabOverview,
            Self::Tables => Phrase::ManageTabGames,
            Self::Games => Phrase::ManageSectionGames,
            Self::Players => Phrase::ManageTabPlayers,
            Self::Cards => Phrase::ManageSectionCards,
            Self::CardUse => Phrase::ManageSectionCardUse,
            Self::Statistics => Phrase::ManageSectionStatistics,
            Self::Balance => Phrase::ManageSectionBalance,
            Self::Hours => Phrase::ManageSectionHours,
            Self::Connections => Phrase::ManageConnections,
            Self::Ai => Phrase::ManageSectionAi,
            Self::Notices => Phrase::ManageSectionNotices,
            Self::Server => Phrase::ManageTabServer,
            Self::Central => Phrase::ManageSectionCentral,
            Self::Ladder => Phrase::ManageSectionLadder,
            Self::Matches => Phrase::ManageSectionMatches,
            Self::Accounts => Phrase::ManageAccounts,
            Self::AiPlayers => Phrase::ManageSectionAiPlayers,
            Self::Reports => Phrase::ManageSectionReports,
            Self::Challenges => Phrase::ManageSectionChallenges,
            Self::Chat => Phrase::ManageSectionChat,
            Self::Gateways => Phrase::ManageTabGateways,
            Self::Audit => Phrase::ManageSectionAudit,
        }
        .text(lang)
    }

    /// Its name in a request or a file.
    #[must_use]
    pub const fn key(self) -> &'static str {
        match self {
            Self::Overview => "overview",
            Self::Tables => "tables",
            Self::Games => "games",
            Self::Players => "players",
            Self::Cards => "cards",
            Self::CardUse => "card-use",
            Self::Statistics => "statistics",
            Self::Balance => "balance",
            Self::Hours => "hours",
            Self::Connections => "connections",
            Self::Ai => "ai",
            Self::Notices => "notices",
            Self::Server => "server",
            Self::Central => "central",
            Self::Ladder => "ladder",
            Self::Matches => "matches",
            Self::Accounts => "accounts",
            Self::AiPlayers => "ai-players",
            Self::Reports => "reports",
            Self::Challenges => "challenges",
            Self::Chat => "chat",
            Self::Gateways => "gateways",
            Self::Audit => "audit",
        }
    }

    /// The section with that key.
    #[must_use]
    pub fn of_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|section| section.key() == key)
    }
}

/// What the account may see, as far as it is known.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rights {
    /// It administers this gateway.
    pub gateway: bool,
    /// It is one of Central's administrators. None until Central said it.
    pub central: Option<bool>,
}
