//! A single short light cue behind the result and a small engraved
//! ornament in the existing top margin. Neither is an input surface.
use crate::quality::OnTheMove;
use bevy::{prelude::*, render::render_resource::AsBindGroup, shader::ShaderRef};

/// Progress, victory flag, ornament flag, current veil opacity.
#[derive(Asset, AsBindGroup, TypePath, Clone, Debug)]
pub struct Light {
    #[uniform(0)]
    params: Vec4,
}

impl UiMaterial for Light {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/shaders/finale.wesl".into()
    }
}

#[derive(Component)]
#[require(OnTheMove)]
struct Shot {
    emblem: bool,
    elapsed: f32,
    span: f32,
}

pub(super) fn install(app: &mut App) {
    app.add_plugins(UiMaterialPlugin::<Light>::default())
        .add_systems(
            Update,
            advance
                .after(crate::hud::dim_the_table)
                .run_if(any_with_component::<Shot>),
        );
}

pub(crate) fn stage(
    commands: &mut Commands,
    lights: &mut Assets<Light>,
    root: Entity,
    sheet: Entity,
    won: bool,
) {
    for emblem in [false, true] {
        let parent = if emblem { sheet } else { root };
        let node = if emblem {
            Node {
                position_type: PositionType::Absolute,
                top: px(4),
                height: px(32),
                left: px(20),
                right: px(20),
                ..default()
            }
        } else {
            Node {
                position_type: PositionType::Absolute,
                top: px(0),
                bottom: px(0),
                left: px(0),
                right: px(0),
                ..default()
            }
        };
        let material = lights.add(Light {
            params: Vec4::new(0., f32::from(won), f32::from(emblem), 0.),
        });
        commands.spawn((
            Shot {
                emblem,
                elapsed: 0.,
                span: if won { 2.35 } else { 1.86 },
            },
            node,
            MaterialNode(material),
            ZIndex(if emblem { 1 } else { crate::hud::Z_VEIL + 1 }),
            Pickable::IGNORE,
            ChildOf(parent),
        ));
    }
}

fn advance(
    mut commands: Commands,
    mut shots: Query<(Entity, &mut Shot, &MaterialNode<Light>)>,
    mut lights: ResMut<Assets<Light>>,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
    veil: Option<Res<crate::hud::Veil>>,
) {
    let still = crate::quality::ambient_still(
        prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    let dt = time.delta_secs() * prefs.as_ref().map_or(1., |p| p.all().motion_speed.factor());
    let opacity = veil.map_or(1., |v| v.lit.clamp(0., 1.));
    for (entity, mut shot, handle) in &mut shots {
        shot.elapsed += dt;
        let progress = if still {
            1.
        } else {
            (shot.elapsed / shot.span).min(1.)
        };
        if progress >= 1. && !shot.emblem {
            // No overdraw behind a settled result.
            commands.entity(entity).despawn();
            continue;
        }
        if lights.get(&handle.0).is_some_and(|l| {
            (l.params.x - progress).abs() > f32::EPSILON
                || (l.params.w - opacity).abs() > f32::EPSILON
        }) && let Some(mut light) = lights.get_mut(&handle.0)
        {
            light.params.x = progress;
            light.params.w = opacity;
        }
        if progress >= 1. && opacity >= 1. {
            commands.entity(entity).remove::<(Shot, OnTheMove)>();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use std::time::Duration;

    #[test]
    fn only_a_static_ornament_survives_the_finish_and_reduced_motion_skips_the_flash() {
        for won in [true, false] {
            for reduced in [true, false] {
                let mut app = App::new();
                let mut time = Time::<()>::default();
                time.advance_by(Duration::from_millis(100));
                let mut prefs = crate::prefs::Prefs::default();
                prefs.edit().reduce_motion = reduced;
                app.insert_resource(time)
                    .insert_resource(prefs)
                    .init_resource::<Assets<Light>>()
                    .add_systems(Update, advance);
                app.world_mut()
                    .run_system_once(move |mut c: Commands, mut lights: ResMut<Assets<Light>>| {
                        let root = c.spawn_empty().id();
                        let sheet = c.spawn(ChildOf(root)).id();
                        stage(&mut c, &mut lights, root, sheet, won);
                    })
                    .unwrap();
                app.update();
                let count = app.world_mut().query::<&Shot>().iter(app.world()).count();
                assert_eq!(count, if reduced { 0 } else { 2 });
                for _ in 0..25 {
                    app.update();
                }
                let mut lights = app
                    .world_mut()
                    .query::<(&MaterialNode<Light>, &Pickable, Has<Shot>)>();
                let (handle, pick, running) = lights.single(app.world()).unwrap();
                let light = app
                    .world()
                    .resource::<Assets<Light>>()
                    .get(&handle.0)
                    .unwrap();
                assert_eq!(light.params, Vec4::new(1., f32::from(won), 1., 1.));
                assert!(!running && !pick.should_block_lower && !pick.is_hoverable);
            }
        }
    }
}
