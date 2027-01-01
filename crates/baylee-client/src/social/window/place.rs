//! The room the window may take: the lobby beside the contacts, a table's
//! felt above the hand and beside the stack.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;

/// The window's room in the lobby: the whole window, less what the
/// contacts drawer takes from its right while the chat is open.
pub(super) fn lobby_room(window: Vec2, open: bool, drawer_room: f32, zoom: f32) -> Vec2 {
    if open && drawer_room > 0.0 {
        Vec2::new((window.x - drawer_room).max(320.0 * zoom), window.y)
    } else {
        window
    }
}

/// Fit the chat in the play area above the controls. A moved stack can
/// stand at either side. Use the wider of the two remaining strips.
pub(super) fn table_room(
    window: Vec2,
    drawer: f32,
    phone: bool,
    duel: Option<&Duel>,
    obstacles: impl Iterator<Item = (Rect, bool)>,
) -> Rect {
    let edge = if phone { 0. } else { 12. };
    let floor = if phone && let Some(game) = duel {
        crate::hud::hand_drawer::bar_top(window.y, game) - 6.
    } else {
        let bottom = match logpanel::root_node().bottom {
            Val::Px(h) => h,
            _ => crate::hud::HAND_ZONE_H,
        };
        window.y - bottom
    };
    let mut room = Rect::new(edge, edge, window.x - drawer - edge, floor.max(edge));
    let mut question = floor;
    for (rect, stack) in obstacles {
        if rect.min.y >= floor
            || rect.max.y <= edge
            || rect.max.x <= room.min.x
            || rect.min.x >= room.max.x
        {
            continue;
        }
        if stack {
            if phone || rect.min.x - room.min.x >= room.max.x - rect.max.x {
                room.max.x = rect.min.x - 8.;
            } else {
                room.min.x = rect.max.x + 8.;
            }
        } else {
            question = question.min(rect.min.y - 6.);
        }
    }
    if phone {
        room.max.x = room.max.x.min(window.x * 0.58);
    }
    room.max.y = question.max(edge);
    room
}

/// The window's clip is a rectangle, so the composer, the window's foot,
/// rounds its lower corners to match the inside of the window's border.
pub(super) fn round_the_foot(
    windows: Res<Windows>,
    roots: Query<&Node, With<LobbyChat>>,
    mut feet: Query<&mut Node, Without<LobbyChat>>,
) {
    let (Some(root), Some(foot)) = (windows.lobby.root, windows.lobby.composer) else {
        return;
    };
    let (Ok(root), Ok(mut foot)) = (roots.get(root), feet.get_mut(foot)) else {
        return;
    };
    let inside = |corner: CornerRadius| match corner.x {
        Val::Px(radius) if radius > 1.0 => CornerRadius::from(Val::Px(radius - 1.0)),
        _ => CornerRadius::ZERO,
    };
    let want = BorderRadius {
        bottom_left: inside(root.border_radius.bottom_left),
        bottom_right: inside(root.border_radius.bottom_right),
        ..BorderRadius::ZERO
    };
    if foot.border_radius != want {
        foot.border_radius = want;
    }
}

#[cfg(test)]
mod tests;
