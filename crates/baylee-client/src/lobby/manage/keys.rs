//! Shortcuts use the same live controls as a pointer press. In particular
//! the row shortcut leaves each order's usual question in place.

use super::{Act, Action, Field, Page, stops, table};
use crate::pad::PadAsks;
use crate::shellkit::controls::Disabled;
use crate::shellkit::focus::{Activated, FocusReport, Stop};
use baylee_client_core::manage::desk::{Detail, orders::Intent};
use baylee_client_core::{padmap::Ask, shellkeys::ShellAction};
use bevy::input_focus::{FocusCause, InputFocus, InputFocusVisible};
use bevy::prelude::*;

fn command(keys: &ButtonInput<KeyCode>) -> bool {
    keys.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ])
}

/// A pending clipboard response is valid for just the field that asked for it.
pub(super) fn paste(
    mut page: ResMut<Page>,
    focus: Res<InputFocus>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    clipboard: Option<ResMut<bevy::clipboard::Clipboard>>,
    mut fields: Query<(&mut crate::shellkit::focus::ShellField, &Field)>,
) {
    let page = page.bypass_change_detection();
    let Some((entity, (mut field, kind))) = focus
        .get()
        .filter(|_| page.is_open() && !page.right_ended() && page.preview.is_none())
        .and_then(|e| Some((e, fields.get_mut(e).ok()?)))
        .filter(|(_, (_, kind))| (**kind == Field::Reason) == page.asks_something())
    else {
        page.paste = None;
        return;
    };
    let waiting = &mut page.paste;
    if waiting.as_ref().is_some_and(|(who, _)| *who != entity) {
        *waiting = None;
    }
    if keys.is_some_and(|k| {
        k.just_pressed(KeyCode::KeyV)
            && !k.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
            && command(&k)
    }) && let Some(mut clipboard) = clipboard
    {
        *waiting = Some((entity, clipboard.fetch_text()));
    }
    if let Some(result) = waiting.as_mut().and_then(|(_, read)| read.poll_result()) {
        *waiting = None;
        if let Ok(text) = result {
            let question = page.desk.asked();
            let max = match kind {
                Field::Reason => question.filter(|a| !a.sent).map_or(0, super::Asked::most),
                Field::Find => 200,
                Field::Source => 4000,
            };
            let room = max.saturating_sub(field.value.chars().count());
            let multiline = *kind == Field::Reason && question.is_some_and(super::Asked::long);
            field.value.extend(
                text.chars()
                    .filter(|c| !c.is_control() || multiline && *c == '\n')
                    .take(room),
            );
        }
    }
}

/// The shell sends a shoulder as Tab or Shift+Tab. On a paged table it
/// takes the corresponding live arrow. At either end Tab walks on as usual.
pub(super) fn turn(
    page: Res<Page>,
    report: Res<FocusReport>,
    hands: Option<Res<baylee_client_kit::Hands>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    arrows: Query<(Entity, &Stop, &Action), Without<Disabled>>,
    mut walker: ResMut<crate::shellkit::focus::WalkerYields>,
    mut out: MessageWriter<Activated>,
) {
    let Some(keys) = keys else { return };
    if !page.is_open()
        || page.asks_something()
        || page.right_ended()
        || !report.visible
        || report.table != Some(stops::PAGE.name)
        || !matches!(hands.as_deref(), Some(baylee_client_kit::Hands::Pad(_)))
        || !keys.just_pressed(KeyCode::Tab)
    {
        return;
    }
    let Some(here) = report.stop else { return };
    let Some(foot) = stops::footer(here.id) else {
        return;
    };
    let next = !keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    if let Some((entity, stop, _)) = arrows.iter().find(|(_, stop, action)| {
        stop.table == here.table
            && stop.id == foot
            && stop.item == u16::from(next)
            && matches!(action, Action::Do(Act::Page { .. }))
    }) {
        walker.0 = true;
        out.write(Activated {
            entity,
            stop: *stop,
            by_key: true,
        });
    }
}

fn report_row(
    live: &Query<(Entity, &Stop, &Action), Without<Disabled>>,
    current: Option<Entity>,
    down: bool,
) -> Option<Entity> {
    let rows = live
        .iter()
        .filter(|(_, _, a)| matches!(a, Action::Do(Act::Open(Detail::Report(_)))));
    let at = rows
        .clone()
        .find(|(e, _, _)| Some(*e) == current)
        .map(|(_, s, _)| s.item);
    rows.filter(|(_, s, _)| at.is_none_or(|i| if down { s.item > i } else { s.item < i }))
        .min_by_key(|(_, s, _)| if down { s.item } else { u16::MAX - s.item })
        .map(|(e, _, _)| e)
        .or_else(|| at.and(current))
}

fn report_key(keys: &ButtonInput<KeyCode>, action: &Action) -> bool {
    let key = match action {
        Action::Do(Act::Neighbour(_, true)) => KeyCode::KeyJ,
        Action::Do(Act::Neighbour(_, false)) => KeyCode::KeyK,
        Action::Do(Act::Ask(Intent::ReportState { .. })) => KeyCode::KeyS,
        Action::Do(Act::Ask(Intent::ReportNote { .. })) => KeyCode::KeyN,
        _ => return false,
    };
    keys.just_pressed(key)
}

#[allow(clippy::too_many_arguments)] // Bevy system parameters
pub(super) fn shortcuts(
    page: Res<Page>,
    report: Option<Res<FocusReport>>,
    keys: Option<Res<ButtonInput<KeyCode>>>,
    pad: Option<Res<PadAsks>>,
    mut focus: ResMut<InputFocus>,
    mut ring: ResMut<InputFocusVisible>,
    find: Query<(Entity, &Field)>,
    live: Query<(Entity, &Stop, &Action), Without<Disabled>>,
    mut out: MessageWriter<Activated>,
    walker: Option<ResMut<crate::shellkit::focus::WalkerYields>>,
) {
    if !page.is_open()
        || page.asks_something()
        || page.right_ended()
        || report.is_none_or(|report| report.table != Some(stops::PAGE.name))
    {
        return;
    }
    let asks = pad.as_deref().map_or(&[][..], |pad| pad.shell.as_slice());
    let codes = keys.as_deref();
    if asks.iter().any(|ask| matches!(ask, Ask::Lead(_)))
        || codes.is_some_and(|k| k.just_pressed(KeyCode::KeyF) && command(k))
    {
        if let Some((field, _)) = find
            .iter()
            .find(|(_, field)| **field == Field::Find)
            .or_else(|| find.iter().find(|(_, field)| **field == Field::Source))
        {
            focus.set(field, FocusCause::Navigated);
            ring.0 = true;
        }
        return;
    }
    let press = |(entity, &stop, _): (Entity, &Stop, &Action)| Activated {
        entity,
        stop,
        by_key: true,
    };
    if codes.is_some_and(|k| k.just_pressed(KeyCode::F5)) {
        if let Some(refresh) = live.iter().find(|(_, _, a)| **a == Action::Refresh) {
            out.write(press(refresh));
        }
        return;
    }
    if let Some(keys) =
        codes.filter(|k| !command(k) && !k.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]))
    {
        let current = focus.get();
        if current.is_some_and(|e| find.get(e).is_ok()) {
            return;
        }
        if keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::ArrowUp])
            && let Some(entity) = report_row(&live, current, keys.just_pressed(KeyCode::ArrowDown))
        {
            // The shell walker would take the same arrow to a row's side button.
            if let Some(mut walker) = walker {
                walker.0 = true;
            }
            focus.set(entity, FocusCause::Navigated);
            ring.0 = true;
            return;
        }
        if let Some(button) = live
            .iter()
            .filter(|(_, _, action)| report_key(keys, action))
            .min_by_key(|(_, s, _)| s.item)
        {
            if keys.just_pressed(KeyCode::KeyS) {
                focus.set(button.0, FocusCause::Navigated);
                ring.0 = true;
            } else {
                out.write(press(button));
            }
            return;
        }
    }
    let Some((_, here, action)) = focus.get().and_then(|e| live.get(e).ok()) else {
        return;
    };
    if !ring.0 || here.table != stops::PAGE.name {
        return;
    }
    if asks.contains(&Ask::Act(ShellAction::Search))
        && matches!(action, Action::Do(Act::Open(_)))
        && here.id.starts_with("rows")
    {
        let row = |s: &Stop| usize::from(s.item) / table::BEHIND;
        let first = live
            .iter()
            .filter(|(_, s, a)| {
                s.table == here.table
                    && s.id == here.id
                    && row(s) == row(here)
                    && !usize::from(s.item).is_multiple_of(table::BEHIND)
                    && matches!(a, Action::Do(_))
            })
            .min_by_key(|(_, s, _)| s.item);
        if let Some(button) = first {
            out.write(press(button));
        }
    }
}
