//! The settings screen's map (the shell design, `DESIGN-v5` §12; WP5): its
//! sections, every row in them, where each row is kept, and the search
//! over them.
//!
//! Pure, so the screen and its tests read the same list: the screen draws a
//! section's rows in this order with this storage tag, the search lists rows
//! with their section as a crumb and jumps to them, and a test holds every
//! row to a section, a tag and words that find it.
//!
//! A row is drawn only where its mechanism exists (principle 5: a control
//! that does not work is not shown) — [`Builds`] says which: no updater on
//! a browser or a phone, no frame pacing or window mode in a browser, no
//! language-model seat but on a desktop.

use crate::i18n::{Lang, Phrase};
use crate::notices::Kind;

/// One of the sections, in the sidebar's order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Section {
    /// The device's graphics, and the account's three rows about the table.
    #[default]
    Graphics,
    /// Volumes, and the account's table sounds.
    Audio,
    /// What may come up by itself, and how loud.
    Notifications,
    /// Calls with friends: the devices, the voice, the ring tone.
    Calls,
    /// Language, text size, the preview.
    Display,
    /// Keys: the shell's and the table's.
    Controls,
    /// Automation, where to stop, ability answers.
    Gameplay,
    /// The handle, signing out, deleting the account.
    Account,
    /// The gateway: where, which version, diagnostics.
    Network,
    /// The language-model seat's profiles (this machine's).
    LanguageModels,
    /// The updater (desktop builds).
    Updates,
    /// What is kept and sent; report consent.
    Privacy,
}

impl Section {
    /// Every section, in the sidebar's order.
    pub const ALL: [Self; 12] = [
        Self::Display,
        Self::Graphics,
        Self::Audio,
        Self::Notifications,
        Self::Calls,
        Self::Controls,
        Self::Gameplay,
        Self::Account,
        Self::Network,
        Self::Updates,
        Self::Privacy,
        Self::LanguageModels,
    ];

    /// The section's name on a chip (the narrow chip row), within a
    /// chip's fourteen characters.
    #[must_use]
    pub const fn short(self) -> Phrase {
        match self {
            Self::Graphics => Phrase::SectionGraphicsShort,
            Self::Display => Phrase::SectionDisplayShort,
            Self::Network => Phrase::SectionNetworkShort,
            Self::LanguageModels => Phrase::SectionModelsShort,
            Self::Privacy => Phrase::SectionPrivacyShort,
            other => other.name(),
        }
    }

    /// Its name in the sidebar and over its panel.
    #[must_use]
    pub const fn name(self) -> Phrase {
        match self {
            Self::Graphics => Phrase::SectionGraphics,
            Self::Audio => Phrase::SectionAudio,
            Self::Notifications => Phrase::SectionNotifications,
            Self::Calls => Phrase::SectionCalls,
            Self::Display => Phrase::SectionDisplay,
            Self::Controls => Phrase::SectionControls,
            Self::Gameplay => Phrase::SectionGameplay,
            Self::Account => Phrase::SectionAccount,
            Self::Network => Phrase::SectionNetwork,
            Self::LanguageModels => Phrase::SectionLanguageModels,
            Self::Updates => Phrase::SectionUpdates,
            Self::Privacy => Phrase::SectionPrivacy,
        }
    }

    /// Where its rows are mostly kept, for the badge beside its title (a
    /// row with another store says so on its own tag).
    #[must_use]
    pub const fn scope(self) -> Scope {
        match self {
            // The gateways are this device's list (`ClientSettings`), not
            // the account's: a phone and a desktop keep their own.
            Self::Graphics
            | Self::Audio
            | Self::Calls
            | Self::Display
            | Self::Network
            | Self::Updates
            | Self::Privacy => Scope::Device,
            Self::Notifications | Self::Controls | Self::Gameplay | Self::Account => Scope::Account,
            Self::LanguageModels => Scope::Machine,
        }
    }

    /// Whether the section is offered over a table (the game menu's
    /// Settings): what the player sets for this device and this account's
    /// play. The account, the gateway, the language models and the updater
    /// stay in the lobby: signing out, deleting the account, changing the
    /// gateway or restarting into an update would pull the table out from
    /// under the seat.
    #[must_use]
    pub const fn at_table(self) -> bool {
        match self {
            Self::Graphics
            | Self::Audio
            | Self::Notifications
            | Self::Calls
            | Self::Display
            | Self::Controls
            | Self::Gameplay
            | Self::Privacy => true,
            Self::Account | Self::Network | Self::LanguageModels | Self::Updates => false,
        }
    }

    /// Whether a build has this section at all. A browser or a phone has
    /// no updater; the language models are one read-only line there.
    #[must_use]
    pub const fn offered(self, builds: Builds) -> bool {
        match self {
            Self::Updates => builds.desktop,
            Self::Calls => builds.calls,
            _ => true,
        }
    }

    /// The section whose name starts with `letters` (the sidebar's
    /// type-ahead, letters only), among those offered.
    #[must_use]
    pub fn typed(letters: &str, lang: Lang, builds: Builds) -> Option<Self> {
        let want = fold(letters);
        if want.is_empty() {
            return None;
        }
        Self::ALL
            .into_iter()
            .filter(|s| s.offered(builds))
            .find(|s| fold(s.name().text(lang)).starts_with(&want))
    }
}

/// Where a row is kept: the tag beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scope {
    /// This device (`ClientSettings`, `update.json`): "this device".
    Device,
    /// The account (`Preferences` over `/settings`): "your account".
    Account,
    /// This machine's `llm-seat.json`: "this machine".
    Machine,
}

impl Scope {
    /// The tag's words.
    #[must_use]
    pub const fn tag(self) -> Phrase {
        match self {
            Self::Device => Phrase::TagDevice,
            Self::Account => Phrase::TagAccount,
            Self::Machine => Phrase::TagMachine,
        }
    }
}

/// Which mechanisms the running build has.
#[allow(clippy::struct_excessive_bools)] // independent of each other
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Builds {
    /// A desktop build: the updater, the window, the language-model seat.
    pub desktop: bool,
    /// A browser build: the browser presents frames and owns the window.
    pub web: bool,
    /// A phone.
    pub phone: bool,
    /// A system that asks before others may join a LAN party here: Windows.
    pub guests_ask: bool,
    /// It can talk with a friend: every build but a browser's.
    pub calls: bool,
}

impl Builds {
    /// A desktop build.
    pub const DESKTOP: Self = Self {
        desktop: true,
        web: false,
        phone: false,
        guests_ask: false,
        calls: true,
    };
    /// A desktop build on Windows.
    pub const WINDOWS: Self = Self {
        guests_ask: true,
        ..Self::DESKTOP
    };
    /// A browser build.
    pub const WEB: Self = Self {
        desktop: false,
        web: true,
        phone: false,
        guests_ask: false,
        calls: false,
    };
    /// A phone build.
    pub const PHONE: Self = Self {
        desktop: false,
        web: false,
        phone: true,
        guests_ask: false,
        calls: true,
    };
}

/// Every row the screen draws, by name (also its press's and its search
/// result's name).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Row {
    // Graphics (device)
    /// The preset: Low · Medium · High · Ultra, Custom derived.
    Preset,
    /// Windowed · Borderless · Fullscreen, with the 15-s revert.
    DisplayMode,
    /// Which monitor (shown with more than one).
    /// Edge smoothing.
    AntiAliasing,
    /// How large the table's scene is drawn under the interface.
    SceneSize,
    /// Whether frames wait for the display.
    VSync,
    /// Frames per second with the focus.
    FrameLimit,
    /// Frames per second without it.
    BackgroundLimit,
    /// Frames per second at a table at rest.
    RestLimit,
    /// The frame-time counter in a corner.
    ShowFrameRate,
    /// The painting behind the panels: Painting · Dimmed · Plain.
    Backdrop,
    /// The drifting light and dust (capped by the account's Atmosphere).
    Ambient,
    /// How steeply a table of three or more seats is shot (DESIGN-v7 D20).
    TableLean,
    /// Where the camera stands on a visit (DESIGN-v7 D21).
    VisitCamera,
    /// How the seats are placed by default (DESIGN-v8 §2.4).
    Arrangement,
    /// Whether the table follows the turn (DESIGN-v8 §1.1, D25).
    FollowTurn,
    /// Whether the table follows the player this seat decides for (CR 724.5).
    FollowControl,
    /// A finger's tap on a land plays it at once.
    OneTapLands,
    /// The arrangement remembered per seat count (DESIGN-v8 §2.6, D24).
    ArrangementBySeats,
    // Graphics (account)
    /// The account's atmosphere: the ceiling of Ambient.
    Atmosphere,
    /// The account's reduce-motion switch.
    HoldStill,
    /// How quickly the cards and camera travel.
    MotionSpeed,
    /// What the player's own dice are made of.
    Dice,
    /// What the player's own coin is made of.
    Coin,
    /// Whether throws are shown, and how long.
    DiceThrows,
    /// The account's sky.
    Sky,
    // Audio
    /// Every sound.
    Master,
    /// The music.
    Music,
    /// Menu and notification sounds.
    InterfaceLevel,
    /// Conversation and friend events.
    ChatLevel,
    /// Cards and combat.
    BattlefieldLevel,
    /// Transitions, results and rewards.
    AtmosphereLevel,
    /// Briefly lower the music under important gameplay cues.
    LowerMusic,
    /// Silence all channels.
    MuteAudio,
    /// Hide sounds while Baylee is not focused.
    MuteUnfocused,
    /// The priority cue's own switch (DESIGN-v7 D22).
    PriorityCue,
    /// The account's table sounds: Off · Half · Full.
    TableSounds,
    // Notifications (account)
    /// How loud one kind is: Off · Silent · Sound.
    Notice(Kind),
    /// Whether a notification quotes the message.
    NoticeText,
    // Calls
    /// Which microphone.
    Microphone,
    /// How loud one is in it.
    MicTest,
    /// Which loudspeaker.
    Speaker,
    /// Which camera.
    Camera,
    /// Noise taken out of one's own voice.
    QuietNoise,
    /// Headphones are on: no echo to cancel.
    Headphones,
    /// Whether a call rings.
    Ring,
    /// How loud it rings.
    RingVolume,
    /// Who may call (account).
    Callers,
    /// Calls never straight to the other side (account).
    CallsRelayed,
    // Display & Interface
    /// The interface's language (and the card text's).
    Language,
    /// The five text steps.
    TextSize,
    /// The card preview's size.
    PreviewSize,
    /// The text face instead of the print.
    TextFace,
    // Controls
    /// Targets for a finger or for a pointer.
    InputLayout,
    /// How a controller's buttons are drawn.
    PadPictures,
    /// Which of its two face buttons confirms.
    PadConfirms,
    /// The shell's shortcuts.
    ShellKeys,
    /// The table's keys.
    TableKeys,
    // Gameplay
    /// The four automation rules.
    Automation,
    /// Where to stop: the rails and their presets.
    Stops,
    /// The answers given to abilities.
    AbilityAnswers,
    /// What the client remembers about sorting triggers.
    TriggerOrder,
    /// Who proposes the lands a spell taps: the Mana AI or the heuristic.
    ManaPayment,
    // Account
    /// The profile picture.
    Picture,
    /// The handle, and copying it.
    Handle,
    /// The display name, while the account has none.
    DisplayName,
    /// Whether the website shows a page about the player.
    PublicProfile,
    /// The account's e-mail address.
    AccountEmail,
    /// Where the account is signed in.
    SignedIn,
    /// What Central stores about the account, as a file.
    DataExport,
    /// What only the website does.
    OnWebsite,
    /// Deleting the account.
    DeleteAccount,
    // Network & Gateway
    /// The gateway: name, address, versions.
    Gateway,
    /// Back to the gateway list.
    SwitchGateway,
    /// The connection's state, as text to copy.
    Diagnostics,
    /// Whether others on this network may join a LAN party here.
    LanGuests,
    /// The card cache's background fill: its switch and how it goes.
    CardFill,
    /// How fast it goes.
    CardFillPace,
    /// Which pictures it keeps.
    CardFillReach,
    /// How large it lets the cache grow.
    CardFillBudget,
    // Language models
    /// The seat's profiles and their caps.
    Profiles,
    // Updates
    /// Ask for updates on its own.
    CheckAutomatically,
    /// Install them on its own.
    InstallAutomatically,
    /// Share a large update download between several connections.
    ParallelDownloads,
    /// Ask now; what was found; why it does not install.
    CheckNow,
    // Privacy & Data
    /// What the gateway keeps, and what this client sends on its own.
    WhatIsKept,
    /// What a report may carry.
    ReportConsent,
    /// Crash reports.
    CrashReports,
    /// The anonymous offline count.
    UsageCount,
    /// The report form.
    ReportProblem,
    /// The chat's privacy sheet (beta.8).
    ChatPrivacy,
}

/// One row of the map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RowDef {
    /// The row.
    pub row: Row,
    /// Its section.
    pub section: Section,
    /// Where it is kept.
    pub scope: Scope,
    /// Its label.
    pub label: Phrase,
    /// What it does, with the cost or the effect in words.
    pub help: Phrase,
}

const fn def(row: Row, section: Section, scope: Scope, label: Phrase, help: Phrase) -> RowDef {
    RowDef {
        row,
        section,
        scope,
        label,
        help,
    }
}

use Phrase as P;
use Scope::{Account as A, Device as D, Machine as M};
use Section as S;

/// Every row, in each section's order.
pub const ROWS: &[RowDef] = &[
    def(Row::Preset, S::Graphics, D, P::RowPreset, P::HelpPreset),
    def(
        Row::DisplayMode,
        S::Graphics,
        D,
        P::RowDisplayMode,
        P::HelpDisplayMode,
    ),
    def(
        Row::AntiAliasing,
        S::Graphics,
        D,
        P::AntiAliasing,
        P::HelpAntiAliasing,
    ),
    def(
        Row::SceneSize,
        S::Graphics,
        D,
        P::RowSceneSize,
        P::HelpSceneSize,
    ),
    def(Row::VSync, S::Graphics, D, P::VSync, P::HelpVSync),
    def(
        Row::FrameLimit,
        S::Graphics,
        D,
        P::FrameLimit,
        P::HelpFrameLimit,
    ),
    def(
        Row::BackgroundLimit,
        S::Graphics,
        D,
        P::BackgroundFrames,
        P::HelpBackgroundLimit,
    ),
    def(
        Row::RestLimit,
        S::Graphics,
        D,
        P::RowRestLimit,
        P::HelpRestLimit,
    ),
    def(
        Row::ShowFrameRate,
        S::Graphics,
        D,
        P::RowShowFrameRate,
        P::HelpShowFrameRate,
    ),
    def(
        Row::Backdrop,
        S::Graphics,
        D,
        P::RowBackdrop,
        P::HelpBackdrop,
    ),
    def(
        Row::Ambient,
        S::Graphics,
        D,
        P::AmbientEffects,
        P::HelpAmbient,
    ),
    def(
        Row::TableLean,
        S::Graphics,
        D,
        P::RowTableLean,
        P::HelpTableLean,
    ),
    def(
        Row::VisitCamera,
        S::Graphics,
        D,
        P::RowVisitCamera,
        P::HelpVisitCamera,
    ),
    def(
        Row::Arrangement,
        S::Graphics,
        D,
        P::RowArrangement,
        P::HelpArrangement,
    ),
    def(
        Row::FollowTurn,
        S::Graphics,
        D,
        P::RowFollowTurn,
        P::HelpFollowTurn,
    ),
    def(
        Row::FollowControl,
        S::Graphics,
        D,
        P::RowFollowControl,
        P::HelpFollowControl,
    ),
    def(
        Row::OneTapLands,
        S::Graphics,
        D,
        P::RowOneTapLands,
        P::HelpOneTapLands,
    ),
    def(
        Row::ArrangementBySeats,
        S::Graphics,
        D,
        P::RowArrangementBySeats,
        P::HelpArrangementBySeats,
    ),
    def(
        Row::Atmosphere,
        S::Graphics,
        A,
        P::Atmosphere,
        P::HelpAtmosphere,
    ),
    def(
        Row::HoldStill,
        S::Graphics,
        A,
        P::RowHoldStill,
        P::HelpHoldStill,
    ),
    def(
        Row::MotionSpeed,
        S::Graphics,
        A,
        P::RowMotionSpeed,
        P::HelpMotionSpeed,
    ),
    def(Row::Sky, S::Graphics, A, P::Sky, P::HelpSky),
    def(Row::Dice, S::Graphics, A, P::RowDice, P::HelpDice),
    def(Row::Coin, S::Graphics, A, P::RowCoin, P::HelpCoin),
    def(
        Row::DiceThrows,
        S::Graphics,
        A,
        P::RowDiceThrows,
        P::HelpDiceThrows,
    ),
    def(
        Row::MuteAudio,
        S::Audio,
        D,
        P::MuteAllAudio,
        P::HelpMuteAllAudio,
    ),
    def(Row::Master, S::Audio, D, P::MasterVolume, P::HelpMaster),
    def(
        Row::MuteUnfocused,
        S::Audio,
        D,
        P::MuteInBackground,
        P::HelpMuteUnfocused,
    ),
    def(
        Row::LowerMusic,
        S::Audio,
        D,
        P::RowLowerMusic,
        P::HelpLowerMusic,
    ),
    def(Row::Music, S::Audio, D, P::RowMusic, P::HelpMusic),
    def(
        Row::InterfaceLevel,
        S::Audio,
        D,
        P::RowInterfaceLevel,
        P::HelpInterfaceLevel,
    ),
    def(
        Row::ChatLevel,
        S::Audio,
        D,
        P::RowChatLevel,
        P::HelpChatLevel,
    ),
    def(
        Row::BattlefieldLevel,
        S::Audio,
        D,
        P::RowBattlefieldLevel,
        P::HelpBattlefieldLevel,
    ),
    def(
        Row::AtmosphereLevel,
        S::Audio,
        D,
        P::RowAtmosphereLevel,
        P::HelpAtmosphereLevel,
    ),
    def(
        Row::PriorityCue,
        S::Audio,
        D,
        P::RowPriorityCue,
        P::HelpPriorityCue,
    ),
    def(
        Row::TableSounds,
        S::Audio,
        A,
        P::RowTableSounds,
        P::HelpTableSounds,
    ),
    def(
        Row::Notice(Kind::Personal),
        S::Notifications,
        A,
        P::NoticePersonal,
        P::HelpNoticePersonal,
    ),
    def(
        Row::Notice(Kind::Groups),
        S::Notifications,
        A,
        P::NoticeGroups,
        P::HelpNoticeGroups,
    ),
    def(
        Row::Notice(Kind::TableChat),
        S::Notifications,
        A,
        P::NoticeTableChat,
        P::HelpNoticeTableChat,
    ),
    def(
        Row::Notice(Kind::FriendRequests),
        S::Notifications,
        A,
        P::NoticeFriendRequests,
        P::HelpNoticeFriendRequests,
    ),
    def(
        Row::Notice(Kind::FriendOnline),
        S::Notifications,
        A,
        P::NoticeFriendOnline,
        P::HelpNoticeFriendOnline,
    ),
    def(
        Row::Notice(Kind::Invitations),
        S::Notifications,
        A,
        P::NoticeInvitations,
        P::HelpNoticeInvitations,
    ),
    def(
        Row::Notice(Kind::MyTable),
        S::Notifications,
        A,
        P::NoticeMyTable,
        P::HelpNoticeMyTable,
    ),
    def(
        Row::Notice(Kind::Ranked),
        S::Notifications,
        A,
        P::NoticeRanked,
        P::HelpNoticeRanked,
    ),
    def(
        Row::Notice(Kind::Updates),
        S::Notifications,
        A,
        P::NoticeUpdates,
        P::HelpNoticeUpdates,
    ),
    def(
        Row::NoticeText,
        S::Notifications,
        A,
        P::NoticeText,
        P::HelpNoticeText,
    ),
    def(
        Row::Microphone,
        S::Calls,
        D,
        P::RowMicrophone,
        P::HelpMicrophone,
    ),
    def(Row::MicTest, S::Calls, D, P::RowMicTest, P::HelpMicTest),
    def(Row::Speaker, S::Calls, D, P::RowSpeaker, P::HelpSpeaker),
    def(Row::Camera, S::Calls, D, P::RowCamera, P::HelpCamera),
    def(
        Row::QuietNoise,
        S::Calls,
        D,
        P::RowQuietNoise,
        P::HelpQuietNoise,
    ),
    def(
        Row::Headphones,
        S::Calls,
        D,
        P::RowHeadphones,
        P::HelpHeadphones,
    ),
    def(Row::Ring, S::Calls, D, P::RowRing, P::HelpRing),
    def(
        Row::RingVolume,
        S::Calls,
        D,
        P::RowRingVolume,
        P::HelpRingVolume,
    ),
    def(Row::Callers, S::Calls, A, P::RowCallers, P::HelpCallers),
    def(
        Row::CallsRelayed,
        S::Calls,
        A,
        P::RowCallsRelayed,
        P::HelpCallsRelayed,
    ),
    def(Row::Language, S::Display, D, P::Language, P::HelpLanguage),
    def(
        Row::TextSize,
        S::Display,
        D,
        P::RowTextSize,
        P::HelpTextSize,
    ),
    def(
        Row::PreviewSize,
        S::Display,
        D,
        P::RowPreviewSize,
        P::HelpPreviewSize,
    ),
    def(
        Row::TextFace,
        S::Display,
        D,
        P::RowTextFace,
        P::HelpTextFace,
    ),
    def(
        Row::InputLayout,
        S::Controls,
        D,
        P::RowInputLayout,
        P::HelpInputLayout,
    ),
    def(
        Row::PadPictures,
        S::Controls,
        D,
        P::RowPadPictures,
        P::HelpPadPictures,
    ),
    def(
        Row::PadConfirms,
        S::Controls,
        D,
        P::RowPadConfirms,
        P::HelpPadConfirms,
    ),
    def(
        Row::ShellKeys,
        S::Controls,
        A,
        P::RowShellKeys,
        P::HelpShellKeys,
    ),
    def(
        Row::TableKeys,
        S::Controls,
        A,
        P::RowTableKeys,
        P::HelpTableKeys,
    ),
    def(
        Row::Automation,
        S::Gameplay,
        A,
        P::Automation,
        P::HelpAutomation,
    ),
    def(Row::Stops, S::Gameplay, A, P::WhereToStop, P::RailExplain),
    def(
        Row::AbilityAnswers,
        S::Gameplay,
        A,
        P::RecallTitle,
        P::RecallHow,
    ),
    def(
        Row::TriggerOrder,
        S::Gameplay,
        A,
        P::RowTriggerOrder,
        P::HelpTriggerOrder,
    ),
    def(
        Row::ManaPayment,
        S::Gameplay,
        D,
        P::RowManaPayment,
        P::HelpManaPayment,
    ),
    def(Row::Picture, S::Account, A, P::RowPicture, P::HelpPicture),
    def(Row::Handle, S::Account, A, P::RowHandle, P::HelpHandle),
    def(
        Row::DisplayName,
        S::Account,
        A,
        P::RowDisplayName,
        P::HelpDisplayName,
    ),
    def(
        Row::PublicProfile,
        S::Account,
        A,
        P::RowPublicProfile,
        P::HelpPublicProfile,
    ),
    def(
        Row::AccountEmail,
        S::Account,
        A,
        P::RowAccountEmail,
        P::HelpAccountEmail,
    ),
    def(
        Row::SignedIn,
        S::Account,
        A,
        P::RowSignedIn,
        P::HelpSignedIn,
    ),
    def(
        Row::DataExport,
        S::Account,
        A,
        P::RowDataExport,
        P::HelpDataExport,
    ),
    def(
        Row::OnWebsite,
        S::Account,
        A,
        P::RowOnWebsite,
        P::HelpOnWebsite,
    ),
    def(
        Row::DeleteAccount,
        S::Account,
        A,
        P::DeleteAccount,
        P::HelpDeleteAccount,
    ),
    def(Row::Gateway, S::Network, D, P::RowGateway, P::HelpGateway),
    def(
        Row::SwitchGateway,
        S::Network,
        D,
        P::ShellSwitchGateway,
        P::HelpSwitchGateway,
    ),
    def(
        Row::Diagnostics,
        S::Network,
        D,
        P::RowDiagnostics,
        P::HelpDiagnostics,
    ),
    def(
        Row::LanGuests,
        S::Network,
        D,
        P::RowLanGuests,
        P::HelpLanGuests,
    ),
    def(
        Row::CardFill,
        S::Network,
        D,
        P::RowCardFill,
        P::HelpCardFill,
    ),
    def(
        Row::CardFillPace,
        S::Network,
        D,
        P::RowCardFillPace,
        P::HelpCardFillPace,
    ),
    def(
        Row::CardFillReach,
        S::Network,
        D,
        P::RowCardFillReach,
        P::HelpCardFillReach,
    ),
    def(
        Row::CardFillBudget,
        S::Network,
        D,
        P::RowCardFillBudget,
        P::HelpCardFillBudget,
    ),
    def(
        Row::Profiles,
        S::LanguageModels,
        M,
        P::RowProfiles,
        P::SeatPanelAbout,
    ),
    def(
        Row::CheckAutomatically,
        S::Updates,
        D,
        P::RowCheckUpdates,
        P::HelpCheckUpdates,
    ),
    def(
        Row::InstallAutomatically,
        S::Updates,
        D,
        P::RowInstallUpdates,
        P::HelpInstallUpdates,
    ),
    def(
        Row::ParallelDownloads,
        S::Updates,
        D,
        P::RowParallelDownloads,
        P::HelpParallelDownloads,
    ),
    def(
        Row::CheckNow,
        S::Updates,
        D,
        P::RowCheckNow,
        P::HelpCheckNow,
    ),
    def(
        Row::WhatIsKept,
        S::Privacy,
        D,
        P::RowWhatIsKept,
        P::HelpWhatIsKept,
    ),
    def(
        Row::ReportConsent,
        S::Privacy,
        D,
        P::RowReportConsent,
        P::HelpReportConsent,
    ),
    def(
        Row::CrashReports,
        S::Privacy,
        D,
        P::RowCrashReports,
        P::HelpCrashReports,
    ),
    def(
        Row::UsageCount,
        S::Privacy,
        D,
        P::RowUsageCount,
        P::HelpUsageCount,
    ),
    def(
        Row::ReportProblem,
        S::Privacy,
        D,
        P::ShellReportProblem,
        P::HelpReportProblem,
    ),
    def(
        Row::ChatPrivacy,
        S::Privacy,
        D,
        P::ShellChatPrivacy,
        P::HelpChatPrivacy,
    ),
];

/// The map's entry for `row`.
#[must_use]
pub fn of(row: Row) -> &'static RowDef {
    ROWS.iter().find(|d| d.row == row).unwrap_or(&ROWS[0])
}

/// Whether a build draws `row` (principle 5: no control without its
/// mechanism).
#[must_use]
pub fn offered(row: Row, builds: Builds) -> bool {
    match row {
        // The browser presents frames and owns the window.
        Row::DisplayMode | Row::VSync | Row::FrameLimit | Row::BackgroundLimit | Row::RestLimit => {
            !builds.web && !builds.phone
        }
        Row::CheckAutomatically
        | Row::InstallAutomatically
        | Row::ParallelDownloads
        | Row::CheckNow
        | Row::Notice(Kind::Updates) => builds.desktop,
        // A page has no session of its own at Central: `OnWebsite` opens the
        // website for all of these.
        Row::Picture
        | Row::DisplayName
        | Row::PublicProfile
        | Row::AccountEmail
        | Row::SignedIn
        | Row::DataExport => !builds.web,
        // A browser caches for itself, and a phone's disk and data plan are
        // not filled behind its owner's back.
        Row::CardFill | Row::CardFillPace | Row::CardFillReach | Row::CardFillBudget => {
            builds.desktop
        }
        Row::LanGuests => builds.guests_ask,
        _ => of(row).section.offered(builds),
    }
}

/// A section's rows a build draws, in order.
pub fn rows_of(section: Section, builds: Builds) -> impl Iterator<Item = &'static RowDef> {
    ROWS.iter()
        .filter(move |d| d.section == section && offered(d.row, builds))
}

/// Lower-case, umlauts folded, so a search finds "Schrift" in "schrift"
/// and "Groesse" in "Größe".
fn fold(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars().flat_map(char::to_lowercase) {
        match c {
            'ä' => out.push_str("ae"),
            'ö' => out.push_str("oe"),
            'ü' => out.push_str("ue"),
            'ß' => out.push_str("ss"),
            c => out.push(c),
        }
    }
    out
}

/// The rows whose label, help or section holds every word of `query`, in
/// the map's order; nothing for a blank query.
#[must_use]
pub fn search(query: &str, lang: Lang, builds: Builds) -> Vec<Row> {
    let words: Vec<String> = query.split_whitespace().map(fold).collect();
    if words.is_empty() {
        return Vec::new();
    }
    ROWS.iter()
        .filter(|d| offered(d.row, builds))
        .filter(|d| {
            let hay = fold(&format!(
                "{} {} {}",
                d.label.text(lang),
                d.help.text(lang),
                d.section.name().text(lang)
            ));
            words.iter().all(|w| hay.contains(w.as_str()))
        })
        .map(|d| d.row)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_section_has_rows_and_every_row_one_entry() {
        for section in Section::ALL {
            assert!(
                rows_of(section, Builds::DESKTOP).next().is_some(),
                "{section:?} is empty"
            );
        }
        let mut rows: Vec<Row> = ROWS.iter().map(|d| d.row).collect();
        let n = rows.len();
        rows.sort();
        rows.dedup();
        assert_eq!(rows.len(), n, "a row twice in the map");
        // In each section's order: a section's rows stand together.
        let sections: Vec<Section> = ROWS.iter().map(|d| d.section).collect();
        let mut sorted = sections.clone();
        sorted.sort();
        assert_eq!(sections, sorted);
    }

    /// Over a table, no row that would pull the table out from under the
    /// seat is offered, and every row about how the table plays is.
    #[test]
    fn over_a_table_the_rows_that_end_the_session_stay_in_the_lobby() {
        let away = [
            Row::DeleteAccount,
            Row::SwitchGateway,
            Row::Gateway,
            Row::Profiles,
            Row::CheckNow,
            Row::InstallAutomatically,
        ];
        for row in away {
            assert!(!of(row).section.at_table(), "{row:?} is offered at a table");
        }
        let kept = [
            Row::TableKeys,
            Row::Automation,
            Row::Stops,
            Row::AbilityAnswers,
            Row::TextSize,
            Row::Notice(Kind::TableChat),
            Row::ReportProblem,
        ];
        for row in kept {
            assert!(
                of(row).section.at_table(),
                "{row:?} is not offered at a table"
            );
        }
    }

    /// The account's rows in Graphics and Audio say so; the rest of those
    /// sections is the device's (C3-4, M4-3: a preset writes device rows).
    #[test]
    fn the_account_rows_are_tagged_as_the_account_s() {
        for row in [Row::Atmosphere, Row::HoldStill, Row::Sky, Row::TableSounds] {
            assert_eq!(of(row).scope, Scope::Account, "{row:?}");
        }
        for row in [
            Row::Preset,
            Row::AntiAliasing,
            Row::SceneSize,
            Row::Ambient,
            Row::Master,
            Row::ManaPayment,
            Row::TableLean,
            Row::VisitCamera,
            Row::Arrangement,
            Row::FollowTurn,
            Row::FollowControl,
            Row::OneTapLands,
            Row::ArrangementBySeats,
            Row::PriorityCue,
            Row::InputLayout,
            Row::PadPictures,
            Row::PadConfirms,
        ] {
            assert_eq!(of(row).scope, Scope::Device, "{row:?}");
        }
        assert_eq!(of(Row::Profiles).scope, Scope::Machine);
    }

    /// No updater in a browser or on a phone; the browser presents frames
    /// itself; a monitor row only with more than one monitor.
    #[test]
    fn a_build_draws_only_the_rows_it_has_a_mechanism_for() {
        assert!(!Section::Updates.offered(Builds::WEB));
        assert!(!Section::Updates.offered(Builds::PHONE));
        assert!(Section::Updates.offered(Builds::DESKTOP));
        assert!(!Section::Calls.offered(Builds::WEB));
        assert!(Section::Calls.offered(Builds::PHONE));
        for row in [
            Row::VSync,
            Row::FrameLimit,
            Row::DisplayMode,
            Row::BackgroundLimit,
            Row::RestLimit,
        ] {
            assert!(!offered(row, Builds::WEB), "{row:?} on the web");
            assert!(offered(row, Builds::DESKTOP), "{row:?} on a desktop");
        }
        // Where the system does not ask, there is nothing to take back.
        assert!(offered(Row::LanGuests, Builds::WINDOWS));
        for builds in [Builds::DESKTOP, Builds::WEB, Builds::PHONE] {
            assert!(!offered(Row::LanGuests, builds), "{builds:?}");
        }
        // The browser plays the same soundtrack and has the same levels.
        for builds in [Builds::WEB, Builds::PHONE] {
            assert!(
                rows_of(Section::Audio, builds).eq(rows_of(Section::Audio, Builds::DESKTOP)),
                "{builds:?}"
            );
        }
        assert_eq!(rows_of(Section::Updates, Builds::WEB).count(), 0);
        let audio: Vec<Row> = rows_of(Section::Audio, Builds::DESKTOP)
            .map(|d| d.row)
            .collect();
        assert_eq!(
            audio,
            [
                Row::MuteAudio,
                Row::Master,
                Row::MuteUnfocused,
                Row::LowerMusic,
                Row::Music,
                Row::InterfaceLevel,
                Row::ChatLevel,
                Row::BattlefieldLevel,
                Row::AtmosphereLevel,
                Row::PriorityCue,
                Row::TableSounds
            ]
        );
    }

    /// Every kind has its row, named as the lane and the list name it.
    #[test]
    fn every_kind_of_notice_has_its_row() {
        let kinds: Vec<Kind> = rows_of(Section::Notifications, Builds::DESKTOP)
            .filter_map(|d| match d.row {
                Row::Notice(kind) => {
                    assert_eq!(d.label, kind.name());
                    Some(kind)
                }
                _ => None,
            })
            .collect();
        assert_eq!(kinds, Kind::ALL);
        assert!(!offered(Row::Notice(Kind::Updates), Builds::WEB));
    }

    #[test]
    fn search_finds_rows_by_their_words_in_either_language() {
        let found = search("frame", Lang::En, Builds::DESKTOP);
        assert!(
            found.contains(&Row::FrameLimit) && found.contains(&Row::ShowFrameRate),
            "{found:?}"
        );
        assert!(search("", Lang::En, Builds::DESKTOP).is_empty());
        assert!(search("zzzz", Lang::En, Builds::DESKTOP).is_empty());
        let german = search("textgroesse", Lang::De, Builds::DESKTOP);
        assert_eq!(german, vec![Row::TextSize], "folded umlauts");
        // A section's name finds its rows.
        assert!(search("audio", Lang::En, Builds::DESKTOP).contains(&Row::Master));
        // Rows a build does not draw are not found.
        assert!(search("vsync", Lang::En, Builds::WEB).is_empty());
    }

    /// A chip holds fourteen characters (the kit's label budget): every
    /// section's chip name fits, in both languages.
    #[test]
    fn every_chip_name_fits_a_chip() {
        for section in Section::ALL {
            for lang in [Lang::En, Lang::De] {
                let words = section.short().text(lang);
                assert!(words.chars().count() <= 14, "{words}");
            }
        }
    }

    #[test]
    fn the_sidebar_type_ahead_takes_letters() {
        assert_eq!(
            Section::typed("co", Lang::En, Builds::DESKTOP),
            Some(Section::Controls)
        );
        assert_eq!(
            Section::typed("g", Lang::En, Builds::DESKTOP),
            Some(Section::Graphics)
        );
        assert_eq!(
            Section::typed("ga", Lang::En, Builds::DESKTOP),
            Some(Section::Gameplay)
        );
        assert_eq!(
            Section::typed("u", Lang::En, Builds::WEB),
            None,
            "no updater there"
        );
        assert_eq!(Section::typed("", Lang::En, Builds::DESKTOP), None);
    }

    /// The chat's privacy row stands in Privacy and a search for "chat"
    /// finds it in either language, by its label and its help.
    #[test]
    fn chat_and_privacy_is_a_privacy_row_found_by_chat_in_both_languages() {
        assert_eq!(of(Row::ChatPrivacy).section, Section::Privacy);
        assert_eq!(of(Row::ChatPrivacy).label, Phrase::ShellChatPrivacy);
        assert_eq!(of(Row::ChatPrivacy).help, Phrase::HelpChatPrivacy);
        assert!(
            rows_of(Section::Privacy, Builds::DESKTOP).any(|d| d.row == Row::ChatPrivacy),
            "drawn in the Privacy section"
        );
        for lang in [Lang::En, Lang::De] {
            assert!(
                search("chat", lang, Builds::DESKTOP).contains(&Row::ChatPrivacy),
                "{lang:?}"
            );
        }
        // The German label is found by its own words, umlaut folded.
        assert_eq!(
            Phrase::ShellChatPrivacy.text(Lang::De),
            "Chat & Privatsph\u{e4}re"
        );
        assert!(search("privatsphaere", Lang::De, Builds::DESKTOP).contains(&Row::ChatPrivacy));
        // The browser and the phone draw it too: it needs no desktop mechanism.
        for builds in [Builds::WEB, Builds::PHONE] {
            assert!(search("chat", Lang::En, builds).contains(&Row::ChatPrivacy));
        }
    }

    /// I4 (`MANA-CLIENT-TESTPLAN.md`): the mana payment row stands in
    /// Gameplay, is this device's, is drawn by every build, and says
    /// itself and both its choices in every language; in German as the
    /// owner named them.
    #[test]
    fn the_mana_payment_row_is_a_gameplay_row_of_the_device() {
        let row = of(Row::ManaPayment);
        assert_eq!(row.section, Section::Gameplay);
        assert_eq!(row.scope, Scope::Device);
        for builds in [Builds::DESKTOP, Builds::WEB, Builds::PHONE] {
            assert!(offered(Row::ManaPayment, builds), "{builds:?}");
            assert!(
                rows_of(Section::Gameplay, builds).any(|d| d.row == Row::ManaPayment),
                "{builds:?}"
            );
        }
        let phrases = [
            Phrase::RowManaPayment,
            Phrase::HelpManaPayment,
            Phrase::ManaPaymentNet,
            Phrase::ManaPaymentHeuristic,
        ];
        for phrase in phrases {
            for lang in Lang::ALL {
                assert!(!phrase.text(lang).is_empty(), "{phrase:?} in {lang:?}");
            }
        }
        assert_eq!(Phrase::RowManaPayment.text(Lang::De), "Mana-Bezahlung");
        assert_eq!(Phrase::ManaPaymentNet.text(Lang::De), "Mana-AI");
        assert_eq!(Phrase::ManaPaymentHeuristic.text(Lang::De), "Heuristik");
    }
}
