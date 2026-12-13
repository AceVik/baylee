//! Animate the ink inside each chart. A refreshed dashboard keeps its
//! previous values, and the labels and hit areas never change size.

use super::{Group, Kit, px_fixed, tokens};
use baylee_client_kit::motion::{self, ReduceMotion};
use bevy::prelude::*;
use std::collections::BTreeMap;

pub(crate) fn install(app: &mut App) {
    app.add_systems(PostUpdate, glide.before(bevy::ui::UiSystems::Prepare));
}

#[derive(Clone, Copy, PartialOrd, Ord, PartialEq, Eq)]
pub(super) enum Series {
    Role(u8),
    Curve(usize),
    Kind(Group),
    Turn,
    Opening(usize),
    Source(usize),
    Drop(usize),
    Paid(usize),
    Keep(usize),
}

#[derive(Component)]
pub(super) struct Fill(pub(super) Series, pub(super) f32);

fn glide(
    time: Res<Time<Real>>,
    reduced: Option<Res<ReduceMotion>>,
    mut shown: Local<BTreeMap<Series, f32>>,
    mut fills: Query<(&Fill, &mut UiTransform)>,
) {
    if fills.is_empty() {
        shown.clear();
        return;
    }
    let step = motion::exp_step(
        18.0,
        time.delta_secs(),
        ReduceMotion::on(reduced.as_deref()),
    );
    for (fill, mut transform) in &mut fills {
        let current = shown.entry(fill.0).or_default();
        let target = fill.1.clamp(0.0, 1.0);
        let delta = target - *current;
        if delta.abs() < 0.001 || step >= 1.0 {
            *current = target;
        } else {
            *current += delta * step;
        }
        let scale = *current;
        let next = if matches!(fill.0, Series::Curve(_)) {
            UiTransform {
                scale: Vec2::new(1.0, scale),
                translation: motion::from_bottom(scale),
                ..default()
            }
        } else {
            UiTransform {
                scale: Vec2::new(scale, 1.0),
                translation: Val2::new(Val::Percent(-50.0 * (1.0 - scale)), Val::ZERO),
                ..default()
            }
        };
        transform.set_if_neq(next);
    }
}

pub(super) fn horizontal(
    commands: &mut Commands,
    kit: Kit,
    series: Series,
    share: f32,
    colour: Color,
) -> Entity {
    let radius = BorderRadius::all(px_fixed(tokens::RADIUS_PILL));
    let fill = commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                border_radius: radius,
                ..default()
            },
            Fill(series, share),
            BackgroundColor(colour),
            Pickable::IGNORE,
        ))
        .id();
    let stack = matches!(series, Series::Turn | Series::Opening(_));
    commands
        .spawn((
            Node {
                width: if stack {
                    Val::Percent(100.0)
                } else {
                    Val::Auto
                },
                flex_grow: if stack { 0.0 } else { 1.0 },
                flex_basis: if stack { Val::Auto } else { px_fixed(0.0) },
                min_width: px_fixed(0.0),
                height: kit.m.px(7.0),
                border_radius: radius,
                ..default()
            },
            BackgroundColor(tokens::BORDER.with_alpha(0.55)),
            Pickable::IGNORE,
        ))
        .add_child(fill)
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn a_rebuild_keeps_bars_in_motion_and_reduced_motion_settles_without_writes() {
        let mut app = App::new();
        let mut time = Time::<Real>::default();
        time.advance_by(Duration::from_millis(16));
        app.insert_resource(time).add_systems(Update, glide);
        let spawn = |app: &mut App| {
            app.world_mut()
                .spawn((Fill(Series::Turn, 0.9), UiTransform::default()))
                .id()
        };
        let first = spawn(&mut app);
        app.update();
        let shown = app.world().get::<UiTransform>(first).unwrap().scale.x;
        assert!(shown > 0.0 && shown < 0.9);
        app.world_mut().despawn(first);
        let second = spawn(&mut app);
        app.update();
        let later = app.world().get::<UiTransform>(second).unwrap().scale.x;
        assert!(later > shown && later < 0.9);
        app.insert_resource(ReduceMotion(true));
        app.update();
        assert_eq!(
            app.world().get::<UiTransform>(second).unwrap().scale,
            Vec2::new(0.9, 1.0)
        );
        let tick = || {
            app.world()
                .entity(second)
                .get_ref::<UiTransform>()
                .unwrap()
                .last_changed()
        };
        let settled = tick();
        app.update();
        assert_eq!(
            settled,
            app.world()
                .entity(second)
                .get_ref::<UiTransform>()
                .unwrap()
                .last_changed()
        );
    }
}
