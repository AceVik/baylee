//! The link that waits behind Baylee Central's sign-in (`lobby::links`),
//! named on its form in one line with a way to let it go. The line is no
//! status: a refused sign-in or a press that clears the words leaves it
//! standing, and it goes only when the link does.

#[allow(clippy::wildcard_imports)] // the front door's vocabulary
use super::super::*;
use super::{FrontPress, faces, keys};
use crate::links::Arrived;
use crate::shellkit::controls::Kit;
use crate::shellkit::metrics::px_fixed;
use baylee_client_core::deeplink::Link;

/// What a waiting link is for, as far as the form says it. Never an invite's
/// code: whoever holds that can take the invite up.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Named {
    /// A gateway, by its address in full.
    Gateway(String),
    /// A friend's invite.
    Invite,
    /// A global challenge or an expedition.
    Challenge,
}

/// The link that waits, and what the player has heard of it.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct LinkWaits {
    named: Option<Named>,
    /// The player was told of it, on the form or in words: past the form it
    /// brings neither back.
    pub(in crate::lobby) told: bool,
    /// The player let it go.
    pub(in crate::lobby) dropped: bool,
}

impl LinkWaits {
    /// A link just read. One that waits for nothing has no line.
    fn of(link: &Link) -> Self {
        let named = match link {
            Link::AddGateway(url) => Some(Named::Gateway(gateway_list::moved(url).to_string())),
            Link::Invite(_) => Some(Named::Invite),
            Link::Challenge(_) | Link::Tower(_) => Some(Named::Challenge),
            Link::Open | Link::SignIn | Link::Pair(_) => None,
        };
        Self { named, ..default() }
    }

    /// The line's words.
    fn words(&self, lang: Lang) -> Option<String> {
        Some(match self.named.as_ref()? {
            Named::Gateway(url) => Phrase::LinkGatewaySignInFirst.fill(lang, &[url]),
            Named::Invite => Phrase::InviteLinkSignIn.text(lang).into(),
            Named::Challenge => Phrase::ChallengeSignIn.text(lang).into(),
        })
    }
}

/// Keeps what the form says beside the link that waits. A link just read
/// begins anew, whatever became of the one before it, and one the player let
/// go is gone.
pub(in crate::lobby) fn hear(mut state: ResMut<LobbyState>, mut arrived: ResMut<Arrived>) {
    // Read through `Deref` first: a frame with nothing to do writes nothing.
    let waits = match &arrived.link {
        Some(link) if arrived.is_changed() => LinkWaits::of(link),
        Some(_) if state.link_waits.dropped => {
            arrived.link = None;
            // A page has it in its tab too, for a sign-in on the website.
            super::super::central::link_followed();
            LinkWaits::default()
        }
        Some(_) => return,
        None => LinkWaits::default(),
    };
    if state.link_waits != waits {
        state.link_waits = waits;
    }
}

/// The line, on Central's form while a link waits behind it.
pub(super) fn line(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Option<Entity> {
    if !state.central_pending() || state.link_waits.dropped {
        return None;
    }
    let lang = state.lobby.lang();
    let said = state.link_waits.words(lang)?;
    let ink = kit.look().muted;
    let row = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                column_gap: kit.m.px(8.0),
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let icon = commands
        .spawn((
            Text::new("\u{f0c1}"), // link
            crate::hud::icon_tf(kit.fonts, kit.m.small * 0.86),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    let words = commands
        .spawn((
            Text::new(said),
            crate::hud::tf(kit.fonts, kit.m.small * 0.92),
            TextColor(ink),
            Node {
                flex_grow: 1.0,
                flex_shrink: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let drop = faces::glyph_button(
        commands,
        kit,
        '\u{f00d}',
        Phrase::LinkNotNow.text(lang),
        (
            Press::Front(FrontPress::DropLink),
            keys::stop(state, "drop-link"),
        ),
    );
    commands.entity(row).add_children(&[icon, words, drop]);
    Some(row)
}
