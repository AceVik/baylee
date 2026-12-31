//! Fade the mounted ink. Keep the unmodified colours for the last frame,
//! including each text span and the alpha of the bubble itself.
#[allow(clippy::wildcard_imports)]
use super::*;
use bevy::ui::UiGlobalTransform;

#[derive(Component)]
pub(crate) struct Fade {
    elapsed: f32,
    duration: f32,
    outgoing: bool,
    retire: bool,
    ink: Vec<Ink>,
}

impl Fade {
    pub(in crate::social) fn leave(duration: f32) -> Self {
        Self {
            outgoing: true,
            retire: true,
            ..Self::enter(duration)
        }
    }
    pub(crate) fn enter(duration: f32) -> Self {
        Self {
            elapsed: 0.,
            duration,
            outgoing: false,
            retire: false,
            ink: Vec::new(),
        }
    }
}

/// Leave only the old window's visible rows in a clipped, inert layer for
/// the duration of a switch. Off-screen history goes immediately. There
/// is still just one list for the scrollbar, selection and keyboard.
pub(super) fn turn_page(commands: &mut Commands, list: Entity) {
    commands.queue(move |world: &mut World| {
        if world
            .get_resource::<crate::prefs::Prefs>()
            .is_some_and(|p| p.all().reduce_motion)
        {
            return;
        }
        let Some((parent, bounds)) = placement(world, list) else {
            return;
        };
        let Some(children) = world.get::<Children>(list) else {
            return;
        };
        let rows: Vec<_> = children
            .iter()
            .filter_map(|row| {
                let (_, rect) = placement(world, row)?;
                (rect.max.y > 0. && rect.min.y < bounds.height()).then_some((row, rect))
            })
            .collect();
        if rows.is_empty() {
            return;
        }
        let layer = world
            .spawn((
                Node {
                    overflow: Overflow::clip(),
                    ..at(bounds)
                },
                Pickable::IGNORE,
                Fade::leave(0.09),
                ChildOf(parent),
            ))
            .id();
        for (row, rect) in rows {
            let Some(node) = world.get::<Node>(row).cloned() else {
                continue;
            };
            let mut subtree = vec![row];
            let mut cursor = 0;
            while let Some(&e) = subtree.get(cursor) {
                if let Some(children) = world.get::<Children>(e) {
                    subtree.extend(children.iter());
                }
                cursor += 1;
            }
            for e in subtree {
                world
                    .entity_mut(e)
                    .remove::<(
                        ChatPress,
                        rows::ChatName,
                        rows::ChatRow,
                        list::UnreadDivider,
                        super::super::menu::Copyable,
                        super::super::menu::RowPress,
                        stops::Walks,
                        crate::shellkit::focus::Stop,
                        crate::shellkit::avatar::PersonLink,
                        crate::lobby::ranked_profile::table::Preview,
                        Fade,
                        list::Arrive,
                    )>()
                    .insert(Pickable::IGNORE);
            }
            world.entity_mut(row).insert((
                ChildOf(layer),
                Node {
                    position_type: PositionType::Absolute,
                    left: px(rect.min.x),
                    top: px(rect.min.y),
                    width: px(rect.width()),
                    height: px(rect.height()),
                    margin: UiRect::ZERO,
                    ..node
                },
            ));
        }
        world.entity_mut(list).insert(Fade::enter(0.09));
    });
}

/// Retain the outgoing ink at its measured baseline while the existing
/// label takes the new words. The copy has no input or layout role.
pub(super) fn words(c: &mut Commands, label: Entity) {
    c.queue(move |world: &mut World| {
        let Some((parent, rect)) = placement(world, label) else {
            return;
        };
        let (Some(text), Some(font), Some(color)) = (
            world.get::<Text>(label).cloned(),
            world.get::<TextFont>(label).cloned(),
            world.get::<TextColor>(label).copied(),
        ) else {
            return;
        };
        world.spawn((
            at(rect),
            ChildOf(parent),
            text,
            font,
            color,
            TextLayout::no_wrap(),
            Pickable::IGNORE,
            Fade::leave(0.09),
        ));
        world.entity_mut(label).insert(Fade::enter(0.09));
    });
}

fn placement(world: &World, e: Entity) -> Option<(Entity, Rect)> {
    let parent = world.get::<ChildOf>(e)?.parent();
    let node = world.get::<ComputedNode>(e)?;
    if node.size().min_element() <= 0. {
        return None;
    }
    let offset = world.get::<UiGlobalTransform>(e)?.translation
        - world.get::<UiGlobalTransform>(parent)?.translation;
    let centre = offset + world.get::<ComputedNode>(parent)?.size() * 0.5;
    let scale = node.inverse_scale_factor();
    Some((
        parent,
        Rect::from_center_size(centre * scale, node.size() * scale),
    ))
}

fn at(rect: Rect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(rect.min.x),
        top: px(rect.min.y),
        width: px(rect.width()),
        height: px(rect.height()),
        ..default()
    }
}

struct Ink {
    entity: Entity,
    text: Option<f32>,
    ground: Option<f32>,
    image: Option<f32>,
    border: Option<BorderColor>,
}

type Colours<'a> = (
    Option<&'a mut TextColor>,
    Option<&'a mut BackgroundColor>,
    Option<&'a mut ImageNode>,
    Option<&'a mut BorderColor>,
);

#[allow(clippy::too_many_arguments)]
pub(super) fn animate(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut fades: Query<(Entity, &mut Fade, Option<&list::Arrive>)>,
    kids: Query<&Children>,
    mut colours: Query<Colours>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (root, mut fade, arrival) in &mut fades {
        if fade.ink.is_empty() {
            for e in std::iter::once(root).chain(kids.iter_descendants(root)) {
                if let Ok((text, ground, image, border)) = colours.get(e)
                    && (text.is_some() || ground.is_some() || image.is_some() || border.is_some())
                {
                    fade.ink.push(Ink {
                        entity: e,
                        text: text.map(|t| t.0.alpha()),
                        ground: ground.map(|b| b.0.alpha()),
                        image: image.map(|i| i.color.alpha()),
                        border: border.copied(),
                    });
                }
            }
        }
        fade.elapsed += time.delta_secs();
        let t = if still {
            1.
        } else if let Some(arrival) = arrival {
            // Start the ink and the rise on the same frame, even at low frame rates.
            1. - baylee_client_kit::glide::remaining(arrival.progress)
        } else {
            (fade.elapsed / fade.duration).clamp(0., 1.)
        };
        let alpha = if fade.outgoing { 1. - t } else { t };
        for ink in &fade.ink {
            let Ok((text, ground, image, border)) = colours.get_mut(ink.entity) else {
                continue;
            };
            if let (Some(mut colour), Some(a)) = (text, ink.text) {
                colour.0.set_alpha(a * alpha);
            }
            if let (Some(mut colour), Some(a)) = (ground, ink.ground) {
                colour.0.set_alpha(a * alpha);
            }
            if let (Some(mut picture), Some(a)) = (image, ink.image) {
                picture.color.set_alpha(a * alpha);
            }
            if let (Some(mut colour), Some(b)) = (border, ink.border) {
                *colour = BorderColor {
                    top: b.top.with_alpha(b.top.alpha() * alpha),
                    bottom: b.bottom.with_alpha(b.bottom.alpha() * alpha),
                    left: b.left.with_alpha(b.left.alpha() * alpha),
                    right: b.right.with_alpha(b.right.alpha() * alpha),
                };
            }
        }
        if t >= 1. {
            if fade.retire {
                commands.entity(root).try_despawn();
            } else {
                commands.entity(root).remove::<Fade>();
            }
        }
    }
}

#[derive(Component, Default)]
pub(super) struct Reading(f32);

/// The marker keeps its place in layout after its ink has gone.
pub(super) fn age(
    mut commands: Commands,
    time: Res<Time>,
    mut markers: Query<(Entity, &UiGlobalTransform, &mut Reading, &ChildOf)>,
    lists: Query<(&ComputedNode, &UiGlobalTransform), With<LogList>>,
) {
    for (e, at, mut age, parent) in &mut markers {
        if let Ok((node, center)) = lists.get(parent.parent())
            && (center.translation.y - at.translation.y).abs() < node.size().y * 0.5
        {
            age.0 += time.delta_secs();
            if age.0 >= 4. {
                commands.entity(e).remove::<Reading>().insert(Fade {
                    outgoing: true,
                    ..Fade::enter(0.18)
                });
            }
        }
    }
}
