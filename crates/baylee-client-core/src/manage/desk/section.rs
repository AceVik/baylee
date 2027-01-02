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

/// What sections are about: the page's first choice, at the same places for a
/// gateway and for Central.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Group {
    /// How it is, and what wants somebody.
    Today,
    /// What is played.
    Play,
    /// Who plays.
    People,
    /// Cards and AI opponents; Central's AI players.
    Cards,
    /// What it runs on; what Central is connected to.
    Machine,
    /// Who ordered what.
    History,
}

impl Group {
    /// Every group in the order of the page.
    pub const ALL: [Self; 6] = [
        Self::Today,
        Self::Play,
        Self::People,
        Self::Cards,
        Self::Machine,
        Self::History,
    ];

    /// The heading its sections stand under in the list: three on either side,
    /// in the order they are used, and none over the page one comes to first.
    #[must_use]
    pub const fn heading(self) -> Option<Self> {
        match self {
            Self::Today => None,
            Self::Play | Self::Cards => Some(Self::Play),
            Self::People => Some(Self::People),
            Self::Machine | Self::History => Some(Self::Machine),
        }
    }

    /// Its name on that side.
    #[must_use]
    pub fn name(self, side: Side, lang: Lang) -> &'static str {
        match (self, side) {
            (Self::Today, _) => Phrase::ManageToday,
            (Self::Play, _) => Phrase::ManageGroupPlay,
            (Self::People, _) => Phrase::ManageGroupPeople,
            (Self::Cards, Side::Gateway) => Phrase::ManageSectionCards,
            (Self::Cards, Side::Central) => Phrase::ManageSectionAiPlayers,
            (Self::Machine, Side::Gateway) => Phrase::ManageGroupMachine,
            (Self::Machine, Side::Central) => Phrase::ManageGroupNetwork,
            (Self::History, _) => Phrase::ManageGroupHistory,
        }
        .text(lang)
    }
}

/// A section of the page. A client keeps some by their place: a new one goes to
/// the end.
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
    /// The gateway's parts, their versions and its updates.
    Services,
    /// The gateway's database and its backups.
    Database,
    /// What the gateway logged, and what went wrong.
    Log,
    /// The gateway's limits and switches.
    Settings,
    /// Who ordered what at the gateway.
    Orders,
    /// Central's ranked seasons.
    Seasons,
    /// Central's registrations page.
    Registrations,
    /// Central's service page.
    Service,
    /// Central's broadcasts page.
    Broadcasts,
    /// Central's transfers page.
    Transfers,
    /// What needs attention at Central.
    CentralToday,
    /// The cards the stored decks wait for.
    WantedCards,
}

impl Section {
    /// Every section, in the order of the list.
    pub const ALL: [Self; 35] = [
        Self::Overview,
        Self::Tables,
        Self::Games,
        Self::Players,
        Self::Cards,
        Self::CardUse,
        Self::WantedCards,
        Self::Statistics,
        Self::Balance,
        Self::Hours,
        Self::Connections,
        Self::Ai,
        Self::Notices,
        Self::Server,
        Self::Services,
        Self::CentralToday,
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
        Self::Database,
        Self::Log,
        Self::Settings,
        Self::Orders,
        Self::Seasons,
        Self::Registrations,
        Self::Service,
        Self::Broadcasts,
        Self::Transfers,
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
            | Self::WantedCards
            | Self::Statistics
            | Self::Balance
            | Self::Hours
            | Self::Connections
            | Self::Ai
            | Self::Notices
            | Self::Server
            | Self::Services
            | Self::Database
            | Self::Log
            | Self::Settings
            | Self::Orders => Side::Gateway,
            Self::Central
            | Self::Ladder
            | Self::Matches
            | Self::Accounts
            | Self::AiPlayers
            | Self::Reports
            | Self::Challenges
            | Self::Chat
            | Self::Gateways
            | Self::Audit
            | Self::Seasons
            | Self::Registrations
            | Self::Service
            | Self::Broadcasts
            | Self::Transfers
            | Self::CentralToday => Side::Central,
        }
    }

    /// What it is about.
    #[must_use]
    pub const fn group(self) -> Group {
        match self {
            Self::Overview | Self::CentralToday => Group::Today,
            Self::Tables
            | Self::Central
            | Self::Games
            | Self::Statistics
            | Self::Balance
            | Self::Notices
            | Self::Ladder
            | Self::Matches
            | Self::Seasons
            | Self::Challenges => Group::Play,
            Self::Players
            | Self::Hours
            | Self::Connections
            | Self::Accounts
            | Self::Reports
            | Self::Transfers
            | Self::Registrations => Group::People,
            Self::Cards | Self::CardUse | Self::WantedCards | Self::Ai | Self::AiPlayers => {
                Group::Cards
            }
            Self::Server
            | Self::Services
            | Self::Database
            | Self::Log
            | Self::Settings
            | Self::Gateways
            | Self::Chat
            | Self::Service => Group::Machine,
            Self::Orders | Self::Audit | Self::Broadcasts => Group::History,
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
                | Self::Registrations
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
            Self::WantedCards => Phrase::ManageSectionWanted,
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
            Self::Audit | Self::Orders => Phrase::ManageSectionAudit,
            Self::Services => Phrase::ManageSectionServices,
            Self::Database => Phrase::ManageSectionDatabase,
            Self::Log => Phrase::ManageSectionLog,
            Self::Settings => Phrase::ManageSectionSettings,
            Self::Seasons => Phrase::ManageSectionSeasons,
            Self::Registrations => Phrase::ManageRegistrations,
            Self::Service => Phrase::CentralService,
            Self::Broadcasts => Phrase::CentralBroadcasts,
            Self::Transfers => Phrase::CentralLegacy,
            Self::CentralToday => Phrase::ManageToday,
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
            Self::WantedCards => "wanted-cards",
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
            Self::Services => "services",
            Self::Database => "database",
            Self::Log => "log",
            Self::Settings => "settings",
            Self::Orders => "orders",
            Self::Seasons => "seasons",
            Self::Registrations => "registrations",
            Self::Service => "service",
            Self::Broadcasts => "broadcasts",
            Self::Transfers => "transfers",
            Self::CentralToday => "today",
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

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn a_section_has_a_key_and_a_name_of_its_own() {
        let keys: BTreeSet<&str> = Section::ALL.into_iter().map(Section::key).collect();
        assert_eq!(keys.len(), Section::ALL.len());
        for lang in Lang::ALL {
            for side in [Side::Gateway, Side::Central] {
                let of_side = || {
                    Section::ALL
                        .into_iter()
                        .filter(|section| section.side() == side)
                };
                let names: BTreeSet<&str> = of_side().map(|section| section.name(lang)).collect();
                assert_eq!(names.len(), of_side().count(), "{lang:?}");
            }
        }
    }

    #[test]
    fn three_headings_stand_over_either_side_and_none_over_its_first_page() {
        for side in [Side::Gateway, Side::Central] {
            let of_side = || {
                Section::ALL
                    .into_iter()
                    .filter(move |section| section.side() == side)
            };
            let bare: Vec<Section> = of_side()
                .filter(|section| section.group().heading().is_none())
                .collect();
            let first = of_side().next().expect("one");
            assert_eq!(bare, [first], "{side:?}");
            let headings: std::collections::BTreeSet<Group> = of_side()
                .filter_map(|section| section.group().heading())
                .collect();
            assert_eq!(headings.len(), 3, "{side:?}");
        }
    }

    #[test]
    fn either_side_has_something_in_every_group() {
        for side in [Side::Gateway, Side::Central] {
            for group in Group::ALL {
                assert!(
                    Section::ALL
                        .into_iter()
                        .any(|section| section.side() == side && section.group() == group),
                    "{side:?} {group:?}"
                );
            }
            for lang in Lang::ALL {
                let names: BTreeSet<&str> = Group::ALL
                    .iter()
                    .map(|group| group.name(side, lang))
                    .collect();
                assert_eq!(names.len(), Group::ALL.len(), "{lang:?}");
            }
        }
    }
}
