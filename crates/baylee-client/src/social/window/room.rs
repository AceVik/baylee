//! The chat in the waiting room: the one window, standing in the place the
//! room's page keeps for it under the seats. It opens on the table's own
//! tab, never takes the keys by itself, and what is said there goes on in
//! the game: it is the same conversation.
//!
//! The page is drawn anew whenever something on it changes and the window is
//! not, so the window is no child of the page: it is laid over the page's
//! empty place.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use crate::lobby::LobbyState;
use bevy::ui::UiGlobalTransform;

/// What the least height has room for: the head, the line about who can read
/// it, five lines of chat and the field.
const LEAST: f32 = 224.0;
/// A window lower than this has no room for the chat beside its seats: there
/// it starts folded, as on a phone.
const LOW: f32 = 600.0;

/// The empty place in the room's page.
#[derive(Component, Clone, Copy, Debug)]
pub(crate) struct RoomSlot;

/// What the chat asks of the room's page.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct RoomChat {
    /// The table it is the chat of.
    pub(crate) game: String,
    /// Only its head stands.
    pub(crate) folded: bool,
    /// The head's height and the open chat's least one, in the interface's
    /// pixels.
    pub(crate) head: f32,
    pub(crate) least: f32,
}

impl RoomChat {
    /// The chat of `game` as a room first shows it.
    pub(crate) fn at(game: &str, m: crate::shellkit::ShellMetrics, window_h: f32) -> Self {
        use crate::shellkit::Frame as Shape;
        let factor = m.factor;
        Self {
            game: game.to_owned(),
            folded: matches!(m.frame, Shape::Phone | Shape::Compact) || window_h < LOW * factor,
            head: (Frame::Room.row_h() + 2.0) * factor,
            least: LEAST * factor,
        }
    }

    /// Draws the empty place under what stands in `parent`. Beside the rules
    /// the open chat takes all the room that is left (`fills`); under them,
    /// where the page is one column, it takes its least, and less where the
    /// window has not even that.
    pub(crate) fn keep_its_place(
        &self,
        commands: &mut Commands,
        parent: Entity,
        fills: bool,
        margin: UiRect,
    ) {
        let height = if self.folded { self.head } else { self.least };
        let slot = commands
            .spawn((
                RoomSlot,
                Node {
                    flex_grow: f32::from(fills && !self.folded),
                    flex_shrink: f32::from(!fills),
                    flex_basis: Val::Px(height),
                    min_height: Val::Px(if fills { height } else { self.head }),
                    margin,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id();
        commands.entity(parent).add_child(slot);
    }
}

/// The table whose room has a chat: one the player sits at that has not
/// begun, on a gateway. A table on this device has nobody to talk to.
fn room_of(table: Option<&TableContext>, offline: bool) -> Option<&str> {
    table
        .filter(|t| !offline && !t.playing && t.table_conv().is_some())
        .map(|t| t.game.as_str())
}

/// Puts the window into the room's page and takes it out again, and tells
/// the page what to keep free. How the player left it holds for this room,
/// also after a look at another page.
#[allow(clippy::too_many_arguments)] // a Bevy system: the page, its window and what is said there
pub(super) fn stand(
    mut host: ResMut<SocialHost>,
    mut ui: ResMut<ChatUi>,
    lobby: Option<ResMut<LobbyState>>,
    phase: Option<Res<State<DuelPhase>>>,
    shell: Option<Res<super::super::zoom::Shell>>,
    slots: Query<(&ComputedNode, &UiGlobalTransform), With<RoomSlot>>,
    sheets: Option<Res<crate::shellkit::keys::ShellStack>>,
    windows: Query<&Window>,
    scale: Option<Res<UiScale>>,
    mut left: Local<Option<RoomChat>>,
) {
    let (Some(mut lobby), Some(shell)) = (lobby, shell) else {
        return;
    };
    let waiting = phase.is_none_or(|p| *p.get() == DuelPhase::Closed);
    let game = host
        .machine()
        .filter(|_| waiting && lobby.can_use_contacts())
        .and_then(|machine| room_of(machine.table(), lobby.lobby.offline()));
    let same = left.as_ref().map(|l| l.game.as_str()) == game;
    let window_h = windows.iter().next().map_or(720.0, |w| {
        crate::hud::scale::desktop_space(w, scale.as_deref()).y
    });
    if !same {
        *left = game.map(|game| RoomChat::at(game, shell.0, window_h));
    } else if let Some(left) = left.as_mut()
        && shell.is_changed()
    {
        // Another size of window: what is kept free follows, not the fold.
        *left = RoomChat {
            folded: left.folded,
            ..RoomChat::at(&left.game, shell.0, window_h)
        };
    }
    let was = ui.room;
    let at = left
        .as_ref()
        .and_then(|_| slots.iter().next())
        .and_then(|(node, at)| {
            let scale = node.inverse_scale_factor();
            let size = node.size() * scale;
            // A page drawn anew is laid out at the end of the frame: until
            // then the window stands where it stood.
            if size.x > 0.0 {
                Some(Rect::from_center_size(at.translation * scale, size))
            } else {
                was
            }
        });
    if was != at {
        ui.room = at;
    }
    match (was.is_some(), at.is_some()) {
        (true, true) if same => {
            // Whatever shuts the window folds it here.
            if !ui.open {
                ui.open = true;
                ui.minimised = true;
                ui.typing = false;
            }
            if let Some(left) = left.as_mut()
                && left.folded != ui.minimised
            {
                left.folded = ui.minimised;
            }
        }
        (_, true) => {
            ui.open = true;
            ui.minimised = left.as_ref().is_some_and(|l| l.folded);
            ui.typing = false;
            select_tab(&mut host, &mut ui, ChatTab::Table);
        }
        (true, false) => {
            ui.open = false;
            ui.minimised = false;
            ui.typing = false;
            ui.walking = false;
        }
        (false, false) => {}
    }
    // A sheet over the page has the keys: what is typed there is not said in
    // the chat behind it.
    if at.is_some()
        && sheets.is_some_and(|s| s.live && s.stack.modal)
        && (ui.walking || ui.typing && matches!(ui.field, Field::Composer | Field::History))
    {
        ui.typing = false;
        ui.walking = false;
    }
    if lobby.room_chat != *left {
        lobby.room_chat.clone_from(&left);
    }
}
