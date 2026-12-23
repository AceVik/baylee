//! The keyboard cursor in the chat: its head's buttons and the tables sat at
//! before, walked by the shell's own walker (`shellkit::focus`).
//!
//! It is asked for from the composer (`social::keys`) and never comes by
//! itself: the controls join the walk only while [`ChatUi::walking`] stands,
//! so a chat that is merely open takes neither Tab from the lobby's page nor
//! any key from a game.

#[allow(clippy::wildcard_imports)] // the window's own vocabulary
use super::*;
use crate::shellkit::focus::{self, Activated, Remembered, Stop, TabOrder};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};

/// The order of the walk, as the window reads: the head's buttons, the bar
/// over the older tables, their rows.
pub(crate) const ORDER: TabOrder = TabOrder {
    name: "chat",
    stops: &["older", "larger", "fold", "close", "back", "delete", "row"],
    modal: true,
};

/// The stop a control is while the cursor walks the chat.
#[derive(Component, Clone, Copy, Debug)]
pub(super) struct Walks(pub(super) Stop);

/// The stop of a control there is one of.
pub(super) const fn one(id: &'static str) -> Walks {
    Walks(Stop::new(ORDER.name, id))
}

/// The stop of the list's row `at`. The walker counts to 256: what lies
/// deeper in the list is the pointer's.
pub(super) fn row(at: usize) -> Option<Walks> {
    let at = u8::try_from(at).ok()?;
    Some(Walks(Stop::item(ORDER.name, "row", at)))
}

pub(super) fn install(app: &mut App) {
    focus::register(app, &[&ORDER]);
    app.add_message::<Activated>()
        .init_resource::<InputFocus>()
        .init_resource::<InputFocusVisible>()
        .init_resource::<Remembered>();
}

/// The controls are stops while the cursor walks the chat, and none before
/// or after.
pub(super) fn wear(
    ui: Res<ChatUi>,
    controls: Query<(Entity, &Walks, Has<Stop>)>,
    mut commands: Commands,
) {
    for (control, walks, worn) in &controls {
        if ui.walking && !worn {
            commands.entity(control).insert(walks.0);
        } else if worn && !ui.walking {
            commands.entity(control).remove::<(Stop, Outline)>();
        }
    }
}

/// What [`land`] last did.
#[derive(Default)]
pub(super) struct Landed {
    /// What the chat showed when the cursor was put down.
    #[allow(clippy::option_option)] // "not put down yet" and "on the tab" are two states
    view: Option<Option<Older>>,
    /// Frames without a control to stand on.
    gone: u8,
}

/// Puts the cursor down where the player will look next: on the first button
/// when it is asked for, on the list's first row when the list opens, on the
/// row a table was read from when it is shut again. A window that is drawn
/// anew under it keeps it, and one that is gone gives the keys back.
#[allow(clippy::type_complexity)] // the stops with what they do
pub(super) fn land(
    mut ui: ResMut<ChatUi>,
    stops: Query<(Entity, &Stop, &ChatPress), With<Walks>>,
    mut focus: ResMut<InputFocus>,
    mut visible: ResMut<InputFocusVisible>,
    mut remembered: ResMut<Remembered>,
    mut landed: Local<Landed>,
) {
    if !ui.walking {
        if landed.view.is_some() {
            *landed = Landed::default();
        }
        return;
    }
    if stops.is_empty() {
        landed.gone += 1;
        if landed.gone > 3 {
            ui.walking = false;
        }
        return;
    }
    landed.gone = 0;
    let moved = landed.view.as_ref() != Some(&ui.older);
    if !moved && focus.get().is_some_and(|at| stops.contains(at)) {
        return;
    }
    let first = |id: &str| {
        stops
            .iter()
            .filter(|(_, stop, _)| stop.id == id)
            .min_by_key(|(_, stop, _)| stop.item)
    };
    let target = if moved {
        let read = match landed.view.take().flatten() {
            Some(Older::Table(game)) => Some(ChatPress::Older(OlderPress::Open(game))),
            _ => None,
        };
        match ui.older {
            Some(Older::List) => stops
                .iter()
                .find(|(.., press)| Some(*press) == read.as_ref())
                .or_else(|| first("row"))
                .or_else(|| first("back")),
            Some(Older::Table(_)) => first("back"),
            None => None,
        }
    } else {
        stops
            .iter()
            .find(|(_, stop, _)| Some(**stop) == remembered.0)
    };
    let target = target.or_else(|| ORDER.stops.iter().find_map(|id| first(id)));
    if let Some((entity, stop, _)) = target {
        focus.set(entity, FocusCause::Navigated);
        visible.0 = true;
        remembered.0 = Some(*stop);
        landed.view = Some(ui.older.clone());
    }
}

/// How far a list has to scroll for a row to be seen whole, the two given by
/// their middle and height: below it is more, above it less.
pub(super) fn out_of_view(row: (f32, f32), list: (f32, f32)) -> f32 {
    let room = ((list.1 - row.1) * 0.5).max(0.0);
    let at = row.0 - list.0;
    at - at.clamp(-room, room)
}

/// The list follows the cursor when the cursor moves, and lies still under
/// the wheel otherwise.
pub(super) fn keep_in_view(
    focus: Res<InputFocus>,
    rows: Query<(&Stop, &ChildOf, &ComputedNode, &bevy::ui::UiGlobalTransform), With<Walks>>,
    mut lists: Query<
        (
            &mut ScrollPosition,
            &ComputedNode,
            &bevy::ui::UiGlobalTransform,
        ),
        With<LogList>,
    >,
    mut seen: Local<Option<Stop>>,
) {
    let row = focus.get().and_then(|at| rows.get(at).ok());
    let Some((stop, parent, node, at)) = row.filter(|(stop, ..)| stop.id == "row") else {
        *seen = None;
        return;
    };
    // A row drawn this frame has no place yet.
    if *seen == Some(*stop) || node.size().y <= 0.0 {
        return;
    }
    let Ok((mut scroll, list, middle)) = lists.get_mut(parent.parent()) else {
        return;
    };
    *seen = Some(*stop);
    let by = out_of_view(
        (at.translation.y, node.size().y),
        (middle.translation.y, list.size().y),
    ) * list.inverse_scale_factor();
    if by.abs() > 0.5 {
        scroll.y = (scroll.y + by).max(0.0);
    }
}
