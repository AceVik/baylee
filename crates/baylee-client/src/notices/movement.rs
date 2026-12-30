//! Horizontal movement belongs to the card, vertical movement to its slot.
use super::{Kit, Notices, tokens};
use crate::shellkit::header::HeaderTrigger;
use baylee_client_core::i18n::ChatPhrase;
use bevy::picking::{
    events::{PointerDrag, PointerDragEnd},
    pointer::PointerButton,
};
use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Plate(pub(crate) u64);

pub(super) fn more_text(kit: Kit, count: usize) -> Text {
    Text::new(ChatPhrase::NoticeMore.fill(kit.language, &[&count.to_string()]))
}

pub(super) fn more(commands: &mut Commands, kit: Kit, count: usize) -> (Entity, Entity) {
    let words = commands
        .spawn((
            more_text(kit, count),
            crate::hud::tf(kit.fonts, kit.m.small),
            TextColor(tokens::MUTED),
            Pickable::IGNORE,
        ))
        .id();
    let root = commands
        .spawn((
            crate::lobby::Press::Header(crate::lobby::HeaderPress::Bell),
            Node {
                height: kit.m.px(if kit.m.touch() { 40. } else { 30. }),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border_radius: BorderRadius::all(kit.m.px(8.)),
                ..default()
            },
            BackgroundColor(kit.look().opaque),
        ))
        .add_child(words)
        .id();
    (root, words)
}

pub(super) fn swipe(
    mut commands: Commands,
    drags: Option<MessageReader<PointerDrag>>,
    ends: Option<MessageReader<PointerDragEnd>>,
    parents: Query<&ChildOf>,
    plates: Query<(&Plate, &ComputedNode)>,
    mut notices: ResMut<Notices>,
    scale: Option<Res<UiScale>>,
) {
    let (Some(mut drags), Some(mut ends)) = (drags, ends) else {
        return;
    };
    let owner = |e: Entity| {
        std::iter::once(e)
            .chain(parents.iter_ancestors(e))
            .find_map(|e| {
                plates
                    .get(e)
                    .ok()
                    .map(|(p, node)| (e, p.0, node.size().x * node.inverse_scale_factor()))
            })
    };
    for drag in drags.read() {
        if drag.button != PointerButton::Primary
            || drag.distance.x < 6. && notices.pressed.is_none()
        {
            continue;
        }
        if let Some((entity, id, _)) = owner(drag.entity) {
            let dx = drag.distance.x.max(0.) / scale.as_ref().map_or(1., |s| s.0);
            notices.pressed = Some((id, dx));
            commands
                .entity(entity)
                .remove::<Slide>()
                .insert(UiTransform::from_translation(Val2::px(dx, 0.)));
        }
    }
    for end in ends.read() {
        if end.button != PointerButton::Primary {
            continue;
        }
        if let Some((entity, id, width)) = owner(end.entity)
            && let Some((start, dx)) = notices.pressed
            && start == id
        {
            notices.pressed = None;
            notices.swept = Some(id);
            if dx >= width / 3. {
                notices.lane.take(id);
            } else {
                commands.entity(entity).insert(Slide {
                    from: dx,
                    to: 0.,
                    at: 0.,
                });
            }
        }
    }
}

#[derive(Component)]
pub(super) struct Slide {
    from: f32,
    to: f32,
    at: f32,
}

pub(super) fn enter(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).insert(Slide {
        from: 24.,
        to: 0.,
        at: 0.,
    });
    crate::social::fade::appear(commands, entity, 0.22);
}

pub(super) fn out(commands: &mut Commands, entity: Entity) {
    commands.entity(entity).insert(Slide {
        from: 0.,
        to: 24.,
        at: 0.,
    });
}

pub(super) fn leave(commands: &mut Commands, entity: Entity) {
    out(commands, entity);
    crate::social::fade::leave(commands, entity, 0.16);
}

#[allow(clippy::too_many_arguments)] // The header and the lane share the same clock.
pub(super) fn swing(
    mut commands: Commands,
    time: Res<Time>,
    mut slides: Query<(Entity, &mut Slide, &mut UiTransform)>,
    bells: Query<(Entity, &HeaderTrigger)>,
    mut bells_at: Query<(Entity, &mut Ring, &mut UiTransform), Without<Slide>>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    lobby: Option<Res<crate::LobbyState>>,
    mut last: Local<usize>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    let count = lobby.map_or(0, |l| l.social_unread + l.bell.unread());
    if !still && count > *last {
        for (entity, kind) in &bells {
            if *kind == HeaderTrigger::Bell {
                commands.entity(entity).insert(Ring(0.));
            }
        }
    }
    *last = count;
    for (entity, mut t, mut transform) in &mut bells_at {
        t.0 = baylee_client_kit::motion::step(t.0, 0.48, time.delta_secs(), still);
        transform.rotation = Rot2::degrees(16. * (std::f32::consts::TAU * t.0).sin() * (1. - t.0));
        if t.0 >= 1. {
            commands.entity(entity).remove::<Ring>();
        }
    }
    for (entity, mut slide, mut transform) in &mut slides {
        let going = slide.to > 0.;
        let seconds = if going { 0.16 } else { 0.22 };
        if going
            && slide.at == 0.
            && let Val::Px(dx) = transform.translation.x
            && dx > 0.
        {
            slide.from = dx;
            slide.to += dx;
        }
        slide.at = baylee_client_kit::motion::step(slide.at, seconds, time.delta_secs(), still);
        let x = if going {
            slide.at.powi(2)
        } else {
            1. - (1. - slide.at).powi(3)
        };
        transform.translation.x = Val::Px(slide.from + (slide.to - slide.from) * x);
        if slide.at >= 1. {
            commands.entity(entity).remove::<Slide>();
        }
    }
}

#[derive(Component)]
pub(super) struct Ring(f32);

/// Only the layout knows how tall the preceding announcement has become.
#[derive(Component, Default)]
pub(super) struct Slot {
    at: Option<f32>,
    motion: baylee_client_kit::glide::Glide,
}

/// The layout pass has already composed the global transforms. Apply the
/// difference to this frame as well, before clipping and hit testing.
pub(super) fn glide(
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut slots: Query<(Entity, &mut Slot, &ComputedNode, &mut UiTransform)>,
    mut positions: Query<&mut UiGlobalTransform>,
    children: Query<&Children>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (entity, mut slot, node, mut transform) in &mut slots {
        let Ok(at) = positions.get(entity) else {
            continue;
        };
        let scale = node.inverse_scale_factor();
        let before = slot.motion.offset().y;
        let y = at.translation.y * scale - before;
        if slot.at.is_none_or(|last| (last - y).abs() > 0.5)
            && let Some(old) = slot.at.replace(y)
        {
            slot.motion.retarget(Vec2::Y * old, Vec2::Y * y);
        }
        if !slot.motion.moving() && before == 0. {
            continue;
        }
        slot.motion
            .advance(0.18, time.delta_secs().min(0.033), still);
        let after = slot.motion.offset().y;
        transform.translation.y = px(after);
        let by = UiGlobalTransform::from_xy(0., (after - before) / scale);
        for child in std::iter::once(entity).chain(children.iter_descendants(entity)) {
            if let Ok(mut pos) = positions.get_mut(child) {
                *pos = by * *pos;
            }
        }
    }
}
