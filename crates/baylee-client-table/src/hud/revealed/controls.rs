//! Shortcuts and touch gestures for a visible sheet.
use super::{Action, Duel, MenuAction};
use bevy::{
    input::touch::{TouchInput, TouchPhase},
    prelude::*,
};

#[derive(Component)]
pub(crate) struct Surface(pub Rect);

pub(super) fn free(duel: &Duel) -> bool {
    use baylee_engine::choice::Pending;
    duel.ending().is_some()
        || duel.cast_menu.is_none()
            && duel.dungeons.open.is_none()
            && !duel.browser.is_open()
            && !duel
                .interaction
                .as_ref()
                .is_some_and(|i| i.is_mine() && !matches!(i.pending(), Pending::Priority { .. }))
            && duel.arrangement_menu.is_none()
            && !duel.log_open
}

pub(crate) fn can_page(duel: &Duel) -> bool {
    free(duel)
        && duel.reveals.notebook.open.is_none()
        && duel.ending().is_none()
        && duel.reveals.current().is_some()
        && duel.reveals.position().1 > 1
}

/// These strokes are handled by the scroll panes after the input pass.
pub(crate) fn reads_column(keys: &ButtonInput<KeyCode>, duel: &Duel) -> bool {
    let page = keys.any_just_pressed([KeyCode::PageUp, KeyCode::PageDown]);
    let row = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
        && keys.any_just_pressed([
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::KeyP,
            KeyCode::KeyF,
        ]);
    (page || row)
        && super::visible(duel)
        && (duel.reveals.notebook.open.is_some()
            || duel
                .reveals
                .current()
                .is_some_and(|s| s.cards.len() >= 7 || page))
}

pub(crate) fn keys(keys: &ButtonInput<KeyCode>, duel: &Duel) -> Option<MenuAction> {
    if !free(duel) {
        return None;
    }
    if can_page(duel) {
        for (key, next) in [(KeyCode::ArrowLeft, false), (KeyCode::ArrowRight, true)] {
            if keys.just_pressed(key) {
                return Some(MenuAction::Reveal(Action::Page(next)));
            }
        }
    }
    if !keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]) {
        return None;
    }
    let r = &duel.reveals;
    let card = r.current().filter(|_| duel.ending().is_none());
    let open = r.notebook.open;
    if keys.just_pressed(KeyCode::KeyG) {
        let v = duel.view.as_ref()?;
        let player = open.or_else(|| card.map(|s| s.player)).or_else(|| {
            v.seats
                .iter()
                .find(|s| s.player != v.seat)
                .map(|s| s.player)
        })?;
        return Some(MenuAction::Reveal(Action::Book(
            player,
            open.is_some() && !r.notebook.hand_only,
        )));
    }
    if let Some(p) = open
        && let Some(view) = &duel.view
    {
        for (seat, key) in view.seats.iter().zip([
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
            KeyCode::Digit7,
            KeyCode::Digit8,
        ]) {
            if keys.just_pressed(key) && seat.player != p {
                return Some(MenuAction::Reveal(Action::Book(seat.player, false)));
            }
        }
    }
    if open.is_none() && card.is_none() {
        return None;
    }
    if r.options {
        for (key, team) in [(KeyCode::KeyR, false), (KeyCode::KeyT, true)] {
            if keys.just_pressed(key) {
                return Some(MenuAction::Reveal(Action::Cycle(team)));
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyL) {
        return Some(MenuAction::Reveal(Action::Tiles(!r.tiles)));
    }
    if keys.just_pressed(KeyCode::KeyO) {
        return Some(MenuAction::Reveal(Action::Options));
    }
    if keys.just_pressed(KeyCode::KeyM) && open.is_none() {
        return Some(MenuAction::FoldReveal);
    }
    if keys.just_pressed(KeyCode::KeyA) && open.is_none() {
        return Some(MenuAction::Reveal(Action::Finish));
    }
    if open.is_none()
        && let Some(s) = card
    {
        for (shown, key) in s.cards.iter().zip([
            KeyCode::Digit1,
            KeyCode::Digit2,
            KeyCode::Digit3,
            KeyCode::Digit4,
            KeyCode::Digit5,
            KeyCode::Digit6,
        ]) {
            if keys.just_pressed(key) {
                return Some(MenuAction::Reveal(Action::Pin(s.player, shown.card?)));
            }
        }
    }
    if keys.just_pressed(KeyCode::KeyP) && open.is_none() && card?.cards.len() < 7 {
        let s = card?;
        return Some(MenuAction::Reveal(Action::Pin(
            s.player,
            s.cards.first()?.card?,
        )));
    }
    None
}

/// At the result only the notebook's local controls still have a listener.
pub(crate) fn finished(
    mut clicks: MessageReader<bevy::picking::events::PointerClick>,
    buttons: Query<&crate::hud::MenuButton>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut duel: ResMut<Duel>,
) {
    for click in clicks.read() {
        if let Ok(button) = buttons.get(click.entity)
            && matches!(
                button.action,
                MenuAction::Reveal(_) | MenuAction::DismissReveal
            )
        {
            crate::input::menu_click(&mut duel, button.action, false);
        }
    }
    if keyboard.just_pressed(KeyCode::Escape) && duel.reveals.notebook.open.is_some() {
        duel.reveals.dismiss();
    } else if let Some(action) = keys(&keyboard, &duel) {
        crate::input::menu_click(&mut duel, action, false);
    }
}

fn gesture(delta: Vec2, queue: bool) -> Option<MenuAction> {
    if delta.y > 54. && delta.y > delta.x.abs() * 1.4 {
        Some(MenuAction::DismissReveal)
    } else if queue && delta.x.abs() > 54. && delta.x.abs() > delta.y.abs() * 1.4 {
        Some(MenuAction::Reveal(Action::Page(delta.x < 0.)))
    } else {
        None
    }
}

#[derive(Component, Clone, Copy)]
pub(crate) enum Reading {
    Body,
    Figures,
}

#[derive(Clone, Copy, Default)]
pub(super) struct Offsets {
    pub body: Vec2,
    pub figures: Vec2,
}

impl Offsets {
    pub fn remember(&mut self, column: Reading, offset: Vec2) {
        match column {
            Reading::Body => self.body = offset,
            Reading::Figures => self.figures = offset,
        }
    }
}

/// Display order includes the type grouping, which need not be log order.
#[derive(Component)]
pub(crate) struct Row {
    pub index: usize,
    pub pin: Action,
}

#[derive(Default)]
pub(crate) struct Cursor {
    sheet: (
        Option<u64>,
        Option<super::PlayerId>,
        bool,
        Option<super::Group>,
    ),
    index: Option<usize>,
}

type Geometry = (&'static ComputedNode, &'static bevy::ui::UiGlobalTransform);

/// One stop per kind in legend order, then the whole page.
pub(crate) fn read_filter(
    filters: Query<&super::tray::figures::TypeFilter>,
    rev: Res<super::RevealRevision>,
    keys: Res<ButtonInput<KeyCode>>,
    mut duel: ResMut<Duel>,
) {
    if !keys.just_pressed(KeyCode::KeyF)
        || !keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight])
        || filters.is_empty()
        || !free(&duel)
    {
        return;
    }
    let count = filters.iter().count();
    let at = filters
        .iter()
        .find(|f| Some(f.1) == rev.kind)
        .map_or(count, |f| f.0);
    let backward = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let next = (at + if backward { count } else { 1 }) % (count + 1);
    // Choosing the current kind again clears the filter.
    if let Some(kind) = filters
        .iter()
        .find(|f| f.0 == next)
        .map(|f| f.1)
        .or(rev.kind)
    {
        super::act(&mut duel, Action::Kind(kind));
    }
}

/// Follow the printed order with the keyboard, bringing the highlighted
/// row into view before the pin shortcut can choose it.
pub(crate) fn read_row(
    mut commands: Commands,
    rows: Query<(Entity, &Row, Geometry, &ChildOf, Has<Outline>)>,
    mut columns: Query<(Geometry, &mut ScrollPosition), With<Reading>>,
    mut cursor: Local<Cursor>,
    rev: Res<super::RevealRevision>,
    keys: Res<ButtonInput<KeyCode>>,
    mut duel: ResMut<Duel>,
) {
    if rows.is_empty() || !free(&duel) {
        return;
    }
    let sheet = (rev.number, rev.book, rev.hand, rev.kind);
    if sheet != cursor.sheet {
        cursor.sheet = sheet;
        cursor.index = None;
    }
    let alt = keys.any_pressed([KeyCode::AltLeft, KeyCode::AltRight]);
    let down = alt && keys.just_pressed(KeyCode::ArrowDown);
    let up = alt && keys.just_pressed(KeyCode::ArrowUp);
    let pin = alt && keys.just_pressed(KeyCode::KeyP);
    if up || down || pin {
        let last = rows
            .iter()
            .map(|(_, r, ..)| r.index)
            .max()
            .unwrap_or_default();
        cursor.index = Some(match cursor.index {
            None if up => last,
            None => 0,
            Some(i) if down => (i + 1).min(last),
            Some(i) if up => i.saturating_sub(1),
            Some(i) => i.min(last),
        });
    }
    let Some(index) = cursor.index else { return };
    for (entity, row, (node, at), parent, marked) in &rows {
        if row.index != index {
            if marked {
                commands.entity(entity).remove::<Outline>();
            }
            continue;
        }
        if pin {
            super::act(&mut duel, row.pin);
        }
        if !marked {
            commands
                .entity(entity)
                .insert(Outline::new(px(2), px(0), super::palette::CANDLE));
            if let Ok(((area, center), mut offset)) = columns.get_mut(parent.parent()) {
                let dy = at.translation.y - center.translation.y;
                let room = ((area.size().y - node.size().y) * 0.5).max(0.);
                travel(
                    &mut offset,
                    area,
                    (dy - dy.clamp(-room, room)) * area.inverse_scale_factor(),
                );
            }
        }
    }
}

pub(crate) struct Contact {
    finger: u64,
    surface: Entity,
    start: Vec2,
    previous: Vec2,
    scroll: Option<Entity>,
    scrolled: bool,
}

fn travel(position: &mut ScrollPosition, node: &ComputedNode, by: f32) -> bool {
    let next = crate::hud::scrolled(
        position.y,
        by,
        node.size().y,
        node.content_size().y,
        node.inverse_scale_factor(),
    );
    let changed = (position.y - next).abs() > f32::EPSILON;
    if changed {
        position.y = next;
    }
    changed
}

pub(crate) fn swipe(
    mut touches: MessageReader<TouchInput>,
    mut contact: Local<Option<Contact>>,
    surfaces: Query<(Entity, &Surface)>,
    mut columns: Query<
        (
            Entity,
            &ComputedNode,
            &bevy::ui::UiGlobalTransform,
            &mut ScrollPosition,
        ),
        With<Reading>,
    >,
    scale: Option<Res<UiScale>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut duel: ResMut<Duel>,
) {
    let factor = scale.map_or(1., |s| s.0);
    if keys.any_just_pressed([KeyCode::PageUp, KeyCode::PageDown]) && free(&duel) {
        let dir = if keys.just_pressed(KeyCode::PageUp) {
            -1.
        } else {
            1.
        };
        for (_, node, _, mut position) in &mut columns {
            travel(
                &mut position,
                node,
                dir * 0.85 * node.size().y * node.inverse_scale_factor(),
            );
        }
    }
    for t in touches.read() {
        let point = t.position / factor;
        match t.phase {
            TouchPhase::Started if contact.is_some() => *contact = None,
            TouchPhase::Started => {
                let scroll = columns
                    .iter()
                    .find(|(_, node, at, _)| {
                        let scale = node.inverse_scale_factor();
                        Rect::from_center_size(at.translation * scale, node.size() * scale)
                            .contains(point)
                    })
                    .map(|(e, ..)| e);
                *contact =
                    surfaces
                        .iter()
                        .find(|(_, s)| s.0.contains(point))
                        .map(|(surface, _)| Contact {
                            finger: t.id,
                            surface,
                            start: point,
                            previous: point,
                            scroll,
                            scrolled: false,
                        });
            }
            TouchPhase::Canceled => *contact = None,
            TouchPhase::Moved => {
                if let Some(touch) = contact.as_mut()
                    && touch.finger == t.id
                    && let Some(id) = touch.scroll
                    && let Ok((_, node, _, mut pos)) = columns.get_mut(id)
                {
                    let delta = point - touch.start;
                    if delta.y.abs() > delta.x.abs() && delta.y.abs() > 6. {
                        touch.scrolled |= travel(&mut pos, node, touch.previous.y - point.y);
                    }
                    touch.previous = point;
                }
            }
            TouchPhase::Ended => {
                if let Some(touch) = contact.take()
                    && touch.finger == t.id
                    && !touch.scrolled
                    && surfaces.contains(touch.surface)
                    && free(&duel)
                    && let Some(action) = gesture((point - touch.start) * factor, can_page(&duel))
                {
                    crate::input::menu_click(&mut duel, action, false);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_deliberate_direction_decides() {
        for (x, y, want) in [
            (70., 0., Some(MenuAction::Reveal(Action::Page(false)))),
            (-90., 8., Some(MenuAction::Reveal(Action::Page(true)))),
            (0., 75., Some(MenuAction::DismissReveal)),
            (0., -80., None),
            (9., 8., None),
            (65., 68., None),
        ] {
            assert_eq!(gesture(Vec2::new(x, y), true), want);
        }
        assert_eq!(gesture(Vec2::new(-100., 0.), false), None);
    }
}
