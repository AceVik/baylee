//! A flight owns the transform only until the exact resting frame.
use super::{LogZone, Paper, PlayerId, ShownCard};
use bevy::{
    prelude::*,
    ui::{OverrideClip, UiGlobalTransform},
};

#[derive(Component)]
pub struct Flight {
    back: Option<Entity>,
    start: Option<Vec2>,
    origin: Option<Vec2>,
    elapsed: f32,
    delay: f32,
    reduced: bool,
}

fn delay(i: usize) -> f32 {
    (f32::from(u16::try_from(i).unwrap_or(10)) * 0.045).min(0.44)
}

pub(super) fn start(
    c: &mut Commands,
    p: &Paper,
    entity: Entity,
    i: usize,
    player: PlayerId,
    shown: &ShownCard,
) {
    let origin = at(p, player, shown.from);
    let back = (!p.reduced && origin.is_some()).then(|| {
        let back = c
            .spawn((cover(), ImageNode::new(p.back.clone()), Pickable::IGNORE))
            .id();
        c.entity(entity).add_child(back);
        back
    });
    c.entity(entity).insert((
        Flight {
            back,
            start: None,
            origin,
            delay: if p.reduced { 0. } else { delay(i) },
            elapsed: 0.,
            reduced: p.reduced,
        },
        Visibility::Hidden,
        OverrideClip,
    ));
}

#[derive(Component)]
pub struct Fade;

fn cover() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(0),
        top: px(0),
        width: percent(100),
        height: percent(100),
        ..default()
    }
}

/// Restore the default transform and retire each flight on its last frame.
pub fn tick(
    mut c: Commands,
    time: Res<Time>,
    mut flights: Query<(
        Entity,
        &mut Flight,
        &ComputedNode,
        &UiGlobalTransform,
        &mut UiTransform,
        &mut Visibility,
    )>,
    mut fades: Query<(&ChildOf, &mut BackgroundColor), With<Fade>>,
) {
    for (entity, mut f, node, at, mut transform, mut visibility) in &mut flights {
        if node.size().x <= 0. {
            continue;
        }
        let base = *f
            .start
            .get_or_insert(at.translation * node.inverse_scale_factor());
        f.elapsed += time.delta_secs();
        if f.elapsed < f.delay {
            continue;
        }
        if *visibility != Visibility::Inherited {
            *visibility = Visibility::Inherited;
        }
        let t = ((f.elapsed - f.delay) / 0.26).min(1.);
        if t >= 0.5
            && let Some(back) = f.back.take()
        {
            c.entity(back).try_despawn();
        }
        if t >= 1. {
            *transform = default();
            c.entity(entity).try_remove::<(Flight, OverrideClip)>();
            for (child, mut bg) in &mut fades {
                if child.parent() == entity {
                    bg.0 = Color::NONE;
                }
            }
        } else if f.reduced {
            for (child, mut bg) in &mut fades {
                if child.parent() == entity {
                    bg.0.set_alpha(1. - t);
                }
            }
        } else {
            let left = (1. - t).powi(3);
            let by = (f.origin.unwrap_or(base) - base) * left;
            transform.translation = Val2::px(by.x, by.y);
            transform.scale = Vec2::new((std::f32::consts::PI * t).cos().abs().max(0.01), 1.)
                * (1. - 0.74 * left);
        }
    }
}

fn at(p: &Paper, player: PlayerId, zone: Option<LogZone>) -> Option<Vec2> {
    use baylee_client_core::layout::PileKind;
    let slot = p.duel.layout.as_ref()?.shown(player)?;
    let target = match zone? {
        LogZone::Library => slot.pile_center(PileKind::Library),
        LogZone::Graveyard => slot.pile_center(PileKind::Graveyard),
        LogZone::Exile => slot.pile_center(PileKind::Exile),
        LogZone::Command => slot.pile_center(PileKind::Command),
        LogZone::Hand => {
            return p
                .rev
                .anchors
                .iter()
                .find(|(id, _)| *id == player)
                .map(|(_, r)| r.center());
        }
        LogZone::Battlefield => slot.center,
        LogZone::Stack => return None,
    };
    p.lens.as_ref()?.project(target)
}

#[derive(Component)]
struct Destination(Option<Vec2>);

pub(super) fn destination(
    c: &mut Commands,
    p: &Paper,
    entity: Entity,
    player: PlayerId,
    shown: &ShownCard,
) {
    if p.reduced {
        c.entity(entity).insert(Destination(None));
    } else if let Some(place) = at(p, player, shown.to) {
        c.entity(entity).insert(Destination(Some(place)));
    }
}

#[derive(Component)]
pub struct Leaving {
    delta: Vec2,
    fade: Option<Entity>,
    time: f32,
}

#[derive(bevy::ecs::system::SystemParam)]
pub(super) struct Outgoing<'w, 's> {
    cards: Query<
        'w,
        's,
        (
            Entity,
            &'static Destination,
            &'static ComputedNode,
            &'static UiGlobalTransform,
            Option<&'static bevy::ui::CalculatedClip>,
        ),
    >,
    lenses: Query<'w, 's, (Entity, &'static ChildOf), With<super::CardLens>>,
}

impl Outgoing<'_, '_> {
    pub(super) fn send(&self, c: &mut Commands, root: Entity) {
        for (entity, target, node, at, clip) in &self.cards {
            // A scrolled list can have more prints outside the paper.
            if node.size().x <= 0.
                || clip
                    .and_then(crate::shellkit::clip_bounds)
                    .is_some_and(|visible| !visible.contains(at.translation))
            {
                continue;
            }
            let center = at.translation * node.inverse_scale_factor();
            let from = center - node.size() * node.inverse_scale_factor() * 0.5;
            for (lens, parent) in &self.lenses {
                if parent.parent() == entity {
                    c.entity(lens).try_despawn();
                }
            }
            let fade = target.0.is_none().then(|| {
                let mask = c
                    .spawn((cover(), BackgroundColor(Color::NONE), Pickable::IGNORE))
                    .id();
                c.entity(entity).add_child(mask);
                mask
            });
            c.entity(entity)
                .remove::<(Flight, Destination, super::RevealCard)>()
                .insert((
                    super::RevealSheet,
                    Leaving {
                        delta: target.0.unwrap_or(center) - center,
                        fade,
                        time: 0.,
                    },
                    ZIndex(super::Z_LOG),
                    UiTransform::default(),
                    Visibility::Inherited,
                ))
                .entry::<Node>()
                .and_modify(move |mut n| {
                    n.position_type = PositionType::Absolute;
                    n.left = px(from.x);
                    n.top = px(from.y);
                });
            c.entity(root).add_child(entity);
        }
    }
}

/// A dismissed print reaches its public destination before disappearing.
pub fn leave(
    mut c: Commands,
    time: Res<Time>,
    duel: Res<super::Duel>,
    mut cards: Query<(Entity, &mut Leaving, &mut UiTransform)>,
    mut masks: Query<&mut BackgroundColor>,
) {
    for (entity, mut out, mut transform) in &mut cards {
        out.time += time.delta_secs();
        if out.time >= 0.18 || duel.ending().is_some() || !super::controls::free(&duel) {
            c.entity(entity).try_despawn();
        } else {
            let t = out.time / 0.18;
            if let Some(id) = out.fade {
                if let Ok(mut mask) = masks.get_mut(id) {
                    mask.0 = super::palette::DIALOG.with_alpha(t);
                }
                continue;
            }
            let d = out.delta * t * t;
            transform.translation = Val2::px(d.x, d.y);
            transform.scale = Vec2::splat(1. - 0.9 * t * t);
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_motion_preferences_reach_the_exact_layout_and_retire() {
        for reduced in [false, true] {
            let mut app = App::new();
            app.init_resource::<Time>().add_systems(Update, tick);
            let card = app
                .world_mut()
                .spawn((
                    Flight {
                        start: None,
                        back: None,
                        origin: Some(Vec2::new(200., 120.)),
                        elapsed: 0.,
                        delay: 0.,
                        reduced,
                    },
                    Node::default(),
                    ComputedNode {
                        size: Vec2::new(100., 140.),
                        inverse_scale_factor: 1.,
                        ..default()
                    },
                    Visibility::Hidden,
                    OverrideClip,
                ))
                .id();
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(std::time::Duration::from_millis(100));
            app.update();
            let first = app.world().get::<UiTransform>(card).unwrap();
            assert_eq!(first == &UiTransform::default(), reduced);
            app.update();
            app.update();
            assert!(app.world().get::<Flight>(card).is_none());
            assert!(app.world().get::<OverrideClip>(card).is_none());
            assert_eq!(
                app.world().get::<UiTransform>(card),
                Some(&UiTransform::default())
            );
            let tick = app
                .world()
                .entity(card)
                .get_ref::<UiTransform>()
                .unwrap()
                .last_changed();
            app.update();
            assert_eq!(
                app.world()
                    .entity(card)
                    .get_ref::<UiTransform>()
                    .unwrap()
                    .last_changed(),
                tick
            );
        }
    }

    #[test]
    fn starts_are_staggered_and_the_last_card_finishes_by_seven_tenths() {
        assert_eq!(super::delay(0), 0.);
        assert_eq!(super::delay(1), 0.045);
        assert!(super::delay(99) + 0.26 <= 0.7);
    }
}
