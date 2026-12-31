//! What keeps the chat from working, in one word for the window's head: a
//! session that ended or an answer this build cannot read must be seen by
//! the player, not only by the log. What the session at Central says of it
//! stands in `vault_access/native/standing.rs`.

use baylee_client_core::social::{ChatPhrase, ChatTab};

use super::SocialHost;

/// Why the chat does not work now. Each is tried again by itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Trouble {
    /// It is being opened.
    Opening,
    /// Baylee Central ended this sign-in: the account signed in elsewhere.
    SignedOut,
    /// Baylee Central refused this computer.
    Refused,
    /// The account has no display name, and Central carries no message of
    /// somebody without one.
    NoName,
    /// Baylee Central's terms wait to be accepted.
    Terms,
    /// Central and this build do not understand each other.
    Update,
    /// Baylee Central does not answer.
    Unreachable,
    /// The chat saved here or at Central could not be read or written.
    Archive,
    /// The game gateway does not take this computer's chat: nothing said at
    /// a table is sent or arrives.
    Table,
}

impl Trouble {
    /// Its words.
    pub(crate) const fn phrase(self) -> ChatPhrase {
        match self {
            Self::Opening => ChatPhrase::HeadOpening,
            Self::SignedOut => ChatPhrase::HeadSignedOut,
            Self::Refused => ChatPhrase::HeadRefused,
            Self::NoName => ChatPhrase::HeadNoName,
            Self::Terms => ChatPhrase::HeadTerms,
            Self::Update => ChatPhrase::HeadUpdate,
            Self::Unreachable => ChatPhrase::HeadUnreachable,
            Self::Archive => ChatPhrase::HeadArchive,
            Self::Table => ChatPhrase::HeadTable,
        }
    }
}

impl SocialHost {
    /// What keeps the chat from working on `tab`.
    pub(crate) fn trouble(&self, tab: ChatTab) -> Option<Trouble> {
        self.account_trouble().or_else(|| {
            matches!(tab, ChatTab::All | ChatTab::Table | ChatTab::Team)
                .then(|| self.table_trouble())
                .flatten()
        })
    }
}

use super::{ChatUi, HeaderCount};
use crate::lobby::HoverHint;
use crate::shellkit::{controls::Kit, tokens};
use bevy::prelude::*;

#[derive(Resource, Default)]
pub(super) struct Connection {
    lost: bool,
}

impl Connection {
    fn transition(
        &mut self,
        central: bool,
        trouble: Option<Trouble>,
        ready: bool,
    ) -> Option<ChatPhrase> {
        if !central {
            self.lost = false;
        } else if !self.lost && trouble == Some(Trouble::Unreachable) {
            self.lost = true;
            return Some(ChatPhrase::HeadUnreachable);
        } else if self.lost && ready && trouble.is_none() {
            self.lost = false;
            return Some(ChatPhrase::CentralBack);
        }
        None
    }
}

pub(super) fn connection(
    host: Res<SocialHost>,
    lobby: Res<crate::LobbyState>,
    mut notices: Option<ResMut<crate::notices::Notices>>,
    mut state: ResMut<Connection>,
) {
    use baylee_client_core::{lobby::Tone, notices::About};
    let central = host.on_central() || host.vault.is_central();
    if let Some(phrase) = state.transition(central, host.account_trouble(), host.active())
        && let Some(lane) = notices.as_deref_mut()
    {
        lane.lane.file(
            About::Answer,
            crate::notices::What::Said(Tone::Note, phrase.text(lobby.lobby.lang()).into()),
            false,
        );
    }
}

#[derive(Component)]
pub(super) struct BarIcon {
    tool: HeaderCount,
    sign: Entity,
    selected: Entity,
    label: String,
    problem: String,
}

pub(crate) fn bar_icon(
    commands: &mut Commands,
    kit: Kit,
    button: Entity,
    icon: Entity,
    tool: HeaderCount,
) {
    use baylee_client_core::i18n::Phrase;
    let label = match tool {
        HeaderCount::Chat => Phrase::ShellChat,
        HeaderCount::Friends => Phrase::HeaderContacts,
    };
    let selected = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: kit.m.px(-6.),
                right: kit.m.px(-6.),
                top: kit.m.px(-4.),
                bottom: kit.m.px(-4.),
                border_radius: BorderRadius::all(kit.m.px(8.)),
                border: UiRect::bottom(kit.m.px(2.)),
                ..default()
            },
            BackgroundColor(tokens::GOLD.with_alpha(0.17)),
            BorderColor::all(tokens::GOLD),
            Pickable::IGNORE,
            Visibility::Hidden,
        ))
        .id();
    let sign = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                bottom: kit.m.px(-4.),
                left: kit.m.px(-6.),
                border_radius: BorderRadius::MAX,
                ..default()
            },
            Text::new(crate::hud::glyph::BAN.to_string()),
            crate::hud::icon_tf(kit.fonts, kit.m.scaled(11.)),
            TextColor(tokens::MUTED),
            BackgroundColor(tokens::OPAQUE),
            Pickable::IGNORE,
            Visibility::Hidden,
            ZIndex(2),
        ))
        .id();
    commands
        .entity(icon)
        .insert_child(0, selected)
        .add_child(sign);
    commands.entity(button).insert(BarIcon {
        tool,
        sign,
        selected,
        label: label.text(kit.language).to_string(),
        problem: ChatPhrase::HeadUnreachable.text(kit.language).to_string(),
    });
}

pub(super) fn mark_bar(
    state: Res<Connection>,
    ui: Res<ChatUi>,
    mut buttons: Query<(&BarIcon, &mut HoverHint)>,
    mut marks: Query<&mut Visibility>,
) {
    let lost = state.lost;
    for (icon, mut hint) in &mut buttons {
        let pressed = match icon.tool {
            HeaderCount::Friends => ui.drawer,
            HeaderCount::Chat => ui.open && !ui.minimised,
        };
        for (e, show) in [(icon.sign, lost), (icon.selected, pressed)] {
            if let Ok(mut vis) = marks.get_mut(e) {
                vis.set_if_neq(if show {
                    Visibility::Inherited
                } else {
                    Visibility::Hidden
                });
            }
        }
        let text = if lost { &icon.problem } else { &icon.label };
        if hint.0 != *text {
            hint.0.clone_from(text);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_notice_each_way_and_no_recovery_at_sign_out() {
        let mut line = Connection::default();
        assert_eq!(line.transition(true, None, true), None);
        assert_eq!(
            line.transition(true, Some(Trouble::Unreachable), false),
            Some(ChatPhrase::HeadUnreachable)
        );
        assert_eq!(
            line.transition(true, Some(Trouble::Unreachable), false),
            None
        );
        assert_eq!(line.transition(true, Some(Trouble::Opening), false), None);
        assert_eq!(
            line.transition(true, None, true),
            Some(ChatPhrase::CentralBack)
        );
        assert_eq!(line.transition(true, None, true), None);
        assert_eq!(
            line.transition(true, Some(Trouble::Unreachable), true),
            Some(ChatPhrase::HeadUnreachable)
        );
        assert_eq!(line.transition(false, None, false), None);
        assert_eq!(line.transition(true, None, true), None);
    }
}
