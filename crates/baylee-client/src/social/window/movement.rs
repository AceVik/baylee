//! Layout has measured every row. Correct the scroll before clipping, on
//! the very frame that changed the heights. A wheel step is never a glide.
#[allow(clippy::wildcard_imports)]
use super::*;
use baylee_client_kit::glide::Glide;
use bevy::ui::UiGlobalTransform;
use std::collections::HashMap;

#[derive(Component, Default)]
pub(super) struct Beat(f32);

pub(super) fn beat(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut pulses: Query<(Entity, &mut Beat, &mut UiTransform)>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, mut beat, mut transform) in &mut pulses {
        beat.0 = crate::hud::motion::step(beat.0, 0.28, time.delta_secs(), still);
        transform.scale = Vec2::splat(1. + 0.06 * (beat.0 * std::f32::consts::PI).sin());
        if beat.0 >= 1. {
            commands.entity(entity).remove::<Beat>();
        }
    }
}

/// The new bubble rises only eight pixels. Its previous neighbour may
/// still be gliding through the rest of that space. Reveal the new ink
/// only as that neighbour clears it. Bevy renews the clip on every layout.
pub(super) fn reveal(
    arrivals: Query<(Entity, &ChildOf), With<list::Arrive>>,
    children: Query<&Children>,
    bounds: Query<Bounds>,
    mut clips: Query<&mut bevy::ui::CalculatedClip>,
) {
    for (row, parent) in &arrivals {
        let list = parent.parent();
        let Ok(rows) = children.get(list) else {
            continue;
        };
        let Some(pair) = rows.windows(2).find(|pair| pair[1] == row) else {
            continue;
        };
        let (Ok((node, at)), Ok((size, here)), Ok((area, centre))) =
            (bounds.get(pair[0]), bounds.get(row), bounds.get(list))
        else {
            continue;
        };
        let bottom = at.translation.y + node.size().y * 0.5;
        if bottom <= here.translation.y - size.size().y * 0.5 {
            continue;
        }
        let mut visible = Rect::from_center_size(Vec2::ZERO, area.size());
        visible.min.y = (bottom - centre.translation.y).clamp(visible.min.y, visible.max.y);
        for id in std::iter::once(row).chain(children.iter_descendants(row)) {
            if let Ok(mut clip) = clips.get_mut(id) {
                *clip = clip.with_rect(visible, centre);
            }
        }
    }
}

#[derive(Default)]
pub(super) struct Tracks {
    cells: HashMap<Entity, Track>,
    rows: HashMap<Entity, Track>,
    bar: Option<Track>,
    anchor: Option<(Entity, f32)>,
    scroll: f32,
    view: Option<ChatView>,
    saved: HashMap<ChatView, (f32, bool)>,
    root: Option<Entity>,
}

/// The destination is published at the start of each transition so a
/// recorder can check the intervening frames against its own clock.
#[derive(Component)]
pub(crate) struct Destination(
    #[cfg_attr(not(feature = "dev-control"), allow(dead_code))] pub(crate) f32,
);

struct Track {
    end: f32,
    glide: Glide,
}

impl Track {
    fn offset(&mut self, end: f32, dt: f32, still: bool) -> f32 {
        if (end - self.end).abs() > 0.01 {
            self.glide.retarget(Vec2::Y * self.end, Vec2::Y * end);
            self.end = end;
        } else if self.glide.moving() {
            self.glide.advance(list::ARRIVE_SECS, dt, still);
        }
        if still {
            self.glide = Glide::default();
        }
        self.glide.offset().y
    }
}

/// Bevy has already propagated `UiTransform` for this frame. Translate the
/// measured subtree together so the hit regions, clips and ink agree.
fn translate(c: &mut Commands, e: Entity, by: Vec2) {
    if by.length() < 0.001 {
        return;
    }
    c.queue(move |world: &mut World| {
        let mut tree = vec![e];
        let mut i = 0;
        let delta = UiGlobalTransform::from_xy(by.x, by.y);
        while let Some(&node) = tree.get(i) {
            if let Some(mut at) = world.get_mut::<UiGlobalTransform>(node) {
                *at = delta * *at;
            }
            if let Some(children) = world.get::<Children>(node) {
                tree.extend(children.iter());
            }
            i += 1;
        }
    });
}

type Bounds<'a> = (&'a ComputedNode, &'a UiGlobalTransform);

#[allow(
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::too_many_lines
)]
pub(super) fn settle(
    mut commands: Commands,
    ui: Res<ChatUi>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut state: Local<Tracks>,
    windows: Res<Windows>,
    mut lists: Query<(Bounds, &Children, &mut ScrollPosition, &mut LogFollow), With<LogList>>,
    bounds: Query<Bounds>,
    cells: Query<(Entity, &rail::Cell)>,
    mut bars: Query<(Entity, &mut UiTransform, &rail::Bar)>,
    mut arrivals: Query<(&UiTransform, &mut list::Arrive), Without<rail::Bar>>,
    roots: Query<&frame::Pop>,
) {
    let drawn = &windows.lobby;
    if !ui.shown() {
        return;
    }
    let Some(root) = drawn.root else { return };
    if state.root != Some(root) {
        *state = Tracks {
            root: Some(root),
            ..default()
        };
    }
    let dt = time.delta_secs();
    let still =
        prefs.is_some_and(|p| p.all().reduce_motion) || roots.get(root).is_ok_and(|p| p.t < 1.);
    if let Some(rail) = drawn.rail
        && let Ok((area, center)) = bounds.get(rail)
    {
        let scale = area.inverse_scale_factor();
        let across = bars.iter().any(|(_, _, bar)| bar.0);
        let axis = if across { Vec2::X } else { Vec2::Y };
        let top = axis.dot(center.translation - area.size() * 0.5);
        state.cells.retain(|e, _| cells.contains(*e));
        for (e, cell) in &cells {
            let Ok((size, at)) = bounds.get(e) else {
                continue;
            };
            let end = axis.dot(at.translation) - top;
            let track = state.cells.entry(e).or_insert_with(|| Track {
                end,
                glide: default(),
            });
            let moving = track.glide.moving();
            let changed = (end - track.end).abs() > 0.01;
            let offset = track.offset(end, dt, still);
            if changed && track.glide.moving() {
                commands.entity(e).insert(Destination(top + end));
            } else if moving && !track.glide.moving() {
                commands.entity(e).remove::<Destination>();
            }
            translate(&mut commands, e, axis * offset);
            if cell.selected
                && let Some((bar, mut transform, _)) = bars.iter_mut().next()
            {
                let t = state.bar.get_or_insert_with(|| Track {
                    end,
                    glide: default(),
                });
                let half = axis.dot(size.size()) * scale * 16. / if across { 48. } else { 52. };
                let pos = (end + t.offset(end, dt, still)) * scale - half;
                let new = Val2::px(axis.x * pos, axis.y * pos);
                if transform.translation != new {
                    let old = match if across {
                        transform.translation.x
                    } else {
                        transform.translation.y
                    } {
                        Val::Px(value) => value,
                        _ => 0.,
                    };
                    transform.translation = new;
                    translate(&mut commands, bar, axis * ((pos - old) / scale));
                }
            }
        }
    }
    let Some(list) = drawn.list else { return };
    let Ok(((area, center), children, mut scroll, mut follow)) = lists.get_mut(list) else {
        return;
    };
    if area.size().y <= 0. {
        return;
    }
    let scale = area.inverse_scale_factor();
    let end = (area.content_size().y - area.size().y).max(0.);
    let switched = state.view.as_ref() != Some(&ui.view);
    if switched {
        state.view = Some(ui.view.clone());
        state.anchor = None;
        state.rows.clear();
        if let Some(&(_, stuck)) = state.saved.get(&ui.view) {
            follow.stuck = stuck;
        }
    }
    if ui.tab() == ChatTab::Log || matches!(ui.older, Some(Older::Talks | Older::List)) {
        state.anchor = None;
        state.rows.clear();
        return;
    }
    // The wheel and the scrollbar may run after follow_the_log.
    if !switched && (scroll.y - follow.set).abs() > 0.5 {
        follow.stuck = scroll.y >= end * scale - 0.5;
    }
    let user = !switched && (state.scroll - scroll.y).abs() > 0.5 && !follow.stuck;
    let current = area.scroll_position.y;
    let y = |e: Entity,
             arrivals: &Query<(&UiTransform, &mut list::Arrive), Without<rail::Bar>>|
     -> Option<f32> {
        let (_, at) = bounds.get(e).ok()?;
        let rise = arrivals.get(e).map_or(0., |(t, _)| match t.translation.y {
            Val::Px(y) => y / scale,
            _ => 0.,
        });
        Some(at.translation.y - center.translation.y - rise)
    };
    let wanted = if follow.stuck {
        end
    } else if switched {
        state.saved.get(&ui.view).map_or(current, |s| s.0 / scale)
    } else if !user
        && let Some((id, old)) = state.anchor
        && let Some(new) = y(id, &arrivals)
    {
        current + new - old
    } else {
        current
    };
    let wanted = wanted.clamp(0., end);
    let next = wanted * scale;
    if (scroll.y - next).abs() > 0.001 {
        scroll.y = next;
    }
    if (follow.set - next).abs() > 0.001 {
        follow.set = next;
    }
    state.scroll = next;
    let delta = current - wanted.floor();
    let mut anchor: Option<(Entity, f32)> = None;
    state.rows.retain(|e, _| bounds.contains(*e));
    for e in children.iter() {
        let Some(y) = y(e, &arrivals) else { continue };
        let end = y + delta;
        if anchor.is_none_or(|(_, old)| end.abs() < old.abs()) {
            anchor = Some((e, end));
        }
        let track = state.rows.entry(e).or_insert_with(|| Track {
            end,
            glide: default(),
        });
        let instant = still || user || switched;
        let moving = track.glide.moving();
        let changed = (end - track.end).abs() > 0.01;
        let offset = track.offset(end, dt, instant);
        if changed && track.glide.moving() {
            commands.entity(e).insert(Destination(end));
        } else if moving && !track.glide.moving() {
            commands.entity(e).remove::<Destination>();
        }
        let mut correction = delta + offset;
        if let Ok((_, mut arrival)) = arrivals.get_mut(e)
            && arrival.mine
            && arrival.progress == 0.
            && let Some(field) = drawn.composer
            && let Ok((_, at)) = bounds.get(field)
        {
            let from = (at.translation.y - center.translation.y - end) * scale;
            correction += (from - arrival.rise) / scale;
            arrival.rise = from;
        }
        translate(&mut commands, e, Vec2::Y * correction);
    }
    state.anchor = anchor;
    let at = (next, follow.stuck);
    if state.saved.get(&ui.view) != Some(&at) {
        state.saved.insert(ui.view.clone(), at);
    }
}
