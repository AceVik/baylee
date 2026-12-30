//! Short opacity transitions on a subtree. Bevy has no inherited UI opacity.
//! Remember the full ink only for the lifetime of a transition.
use bevy::prelude::*;

#[derive(Component)]
pub(crate) struct Fade {
    seconds: f32,
    elapsed: f32,
    leaving: bool,
    hide: bool,
    full: Vec<(Entity, Ink)>,
}

struct Ink {
    ground: Option<Color>,
    edge: Option<BorderColor>,
    text: Option<Color>,
    image: Option<Color>,
}

impl Fade {
    fn new(seconds: f32, leaving: bool) -> Self {
        Self {
            seconds,
            elapsed: 0.,
            leaving,
            hide: false,
            full: Vec::new(),
        }
    }
}

pub(crate) fn appear(commands: &mut Commands, e: Entity, seconds: f32) {
    commands.entity(e).insert(Fade::new(seconds, false));
}

/// Reverse in place on a short hover, keeping the original colours.
pub(crate) fn reveal(commands: &mut Commands, e: Entity, show: bool) {
    commands.queue(move |world: &mut World| {
        let Ok(mut node) = world.get_entity_mut(e) else {
            return;
        };
        if show {
            node.insert(Visibility::Inherited);
        }
        if let Some(mut fade) = node.get_mut::<Fade>() {
            if fade.leaving == show {
                fade.elapsed = (fade.seconds - fade.elapsed).max(0.);
                fade.leaving = !show;
                fade.hide = !show;
            }
        } else {
            let mut fade = Fade::new(0.12, !show);
            fade.hide = !show;
            node.insert(fade);
        }
    });
}

/// Keep the departing item's last box, outside flex layout, until it is clear.
pub(crate) fn leave(commands: &mut Commands, e: Entity, seconds: f32) {
    commands.queue(move |world: &mut World| {
        let Some(parent) = world.get::<ChildOf>(e).map(ChildOf::parent) else {
            return;
        };
        let geometry = |entity| {
            let node = world.get::<ComputedNode>(entity)?;
            let pos = world.get::<UiGlobalTransform>(entity)?.translation;
            let scale = node.inverse_scale_factor();
            Some(((pos - node.size() * 0.5) * scale, node.size() * scale))
        };
        let Some(((at, size), (origin, _))) = geometry(e).zip(geometry(parent)) else {
            world.despawn(e);
            return;
        };
        let offset = at - origin
            + world
                .get::<bevy::ui::ScrollPosition>(parent)
                .map_or(Vec2::ZERO, |s| Vec2::new(s.x, s.y));
        if let Some(mut n) = world.get_mut::<Node>(e) {
            n.position_type = PositionType::Absolute;
            n.left = Val::Px(offset.x);
            n.top = Val::Px(offset.y);
            n.width = Val::Px(size.x);
            n.height = Val::Px(size.y);
        }
        if let Some(mut transform) = world.get_mut::<UiTransform>(e) {
            transform.translation = Val2::ZERO;
        }
        retire(world, e, seconds);
    });
}

pub(crate) fn retire(world: &mut World, e: Entity, seconds: f32) {
    let mut kids = Vec::new();
    let mut stack = vec![e];
    while let Some(node) = stack.pop() {
        if let Some(children) = world.get::<Children>(node) {
            kids.extend(children.iter());
            stack.extend(children.iter());
        }
    }
    for kid in std::iter::once(e).chain(kids) {
        world.entity_mut(kid).insert(Pickable::IGNORE).remove::<(
            crate::ui_button::UiButton,
            super::drawer::DrawerPress,
            crate::notices::NoticePress,
            super::drawer::DrawerRowTarget,
        )>();
    }
    world.entity_mut(e).insert(Fade::new(seconds, true));
}

type Pigment<'a> = (
    Option<&'a mut BackgroundColor>,
    Option<&'a mut BorderColor>,
    Option<&'a mut TextColor>,
    Option<&'a mut ImageNode>,
);

pub(crate) fn tick(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    mut rows: Query<(Entity, &mut Fade)>,
    children: Query<&Children>,
    mut parts: Query<Pigment>,
) {
    let still = prefs.is_some_and(|p| p.all().reduce_motion);
    for (root, mut fade) in &mut rows {
        if fade.full.is_empty() {
            for part in std::iter::once(root).chain(children.iter_descendants(root)) {
                if let Ok((ground, edge, text, image)) = parts.get(part) {
                    fade.full.push((
                        part,
                        Ink {
                            ground: ground.map(|c| c.0),
                            edge: edge.copied(),
                            text: text.map(|c| c.0),
                            image: image.map(|i| i.color),
                        },
                    ));
                }
            }
        }
        fade.elapsed += time.delta_secs();
        let t = if still {
            1.
        } else {
            (fade.elapsed / fade.seconds).min(1.)
        };
        // Restore the ink the same frame the strip becomes hidden.
        let opacity = if fade.leaving && !(fade.hide && t >= 1.) {
            1. - t
        } else {
            t
        };
        let dim = |c: Color| c.with_alpha(c.alpha() * opacity);
        for (part, ink) in &fade.full {
            let Ok((ground, edge, text, image)) = parts.get_mut(*part) else {
                continue;
            };
            if let Some((mut c, full)) = ground.zip(ink.ground) {
                c.0 = dim(full);
            }
            if let Some((mut c, full)) = edge.zip(ink.edge) {
                *c = BorderColor {
                    left: dim(full.left),
                    right: dim(full.right),
                    top: dim(full.top),
                    bottom: dim(full.bottom),
                };
            }
            if let Some((mut c, full)) = text.zip(ink.text) {
                c.0 = dim(full);
            }
            if let Some((mut c, full)) = image.zip(ink.image) {
                c.color = dim(full);
            }
        }
        if t >= 1. {
            if fade.hide {
                commands
                    .entity(root)
                    .insert(Visibility::Hidden)
                    .remove::<Fade>();
            } else if fade.leaving {
                commands.entity(root).try_despawn();
            } else {
                commands.entity(root).try_remove::<Fade>();
            }
        }
    }
}
