//! Buildings carry a private material. Only walls currently coming back into
//! view need work after the hero and camera stop moving. Queue entity IDs so
//! that crossing a zone never keeps old meshes or materials alive.

use bevy::{ecs::system::SystemParam, prelude::*};

use crate::MotionSettings;

const SEE_THROUGH: f32 = 0.13;
const RETURN_SECONDS: f32 = 0.16;

#[derive(SystemParam)]
pub(crate) struct Masonry<'w, 's> {
    surfaces: Query<'w, 's, &'static MeshMaterial3d<StandardMaterial>>,
    materials: ResMut<'w, Assets<StandardMaterial>>,
    returning: Local<'s, Vec<(Entity, f32)>>,
    settings: Res<'w, MotionSettings>,
    time: Res<'w, Time>,
}

impl Masonry<'_, '_> {
    pub(super) fn crossed(&mut self, id: Entity, blocked: bool) {
        let Ok(handle) = self.surfaces.get(id) else {
            return;
        };
        self.returning.retain(|(owner, _)| *owner != id);
        if !blocked && !self.settings.reduced {
            self.returning.push((id, 0.));
        } else if let Some(mut material) = self.materials.get_mut(&handle.0) {
            opacity(&mut material, if blocked { 0. } else { 1. });
        }
    }

    pub(super) fn advance(&mut self) {
        if self.returning.is_empty() {
            return;
        }
        let step = if self.settings.reduced {
            1.
        } else {
            self.time.delta_secs() / RETURN_SECONDS
        };
        self.returning.retain_mut(|(id, t)| {
            let Ok(handle) = self.surfaces.get(*id) else {
                return false;
            };
            let Some(mut material) = self.materials.get_mut(&handle.0) else {
                return false;
            };
            *t = (*t + step).min(1.);
            opacity(&mut material, *t);
            *t < 1.
        });
    }
}

fn opacity(material: &mut StandardMaterial, t: f32) {
    let fraction = t * t * (3. - 2. * t);
    material
        .base_color
        .set_alpha(SEE_THROUGH + (1. - SEE_THROUGH) * fraction);
    material.alpha_mode = if t >= 1. {
        AlphaMode::Opaque
    } else {
        AlphaMode::Blend
    };
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        WorldCamera,
        actors::Hero,
        scene::{Cover, dungeon::Wall, occlusion},
    };

    #[test]
    fn small_position_corrections_do_not_flash_canopies_or_dungeon_walls() {
        let wall = Wall(Vec2::new(0.5, 0.3));
        for footprint in [None, Some(&wall)] {
            let mut cover = Cover {
                radius: 0.5,
                height: 2.,
                transparent: false,
            };
            // Both silhouettes end 0.82 m to the side of this sight line.
            for (x, expected) in [
                (0.84, false),
                (0.80, true),
                (0.84, true),
                (0.81, true),
                (0.86, true),
                (0.96, false),
                (0.84, false),
            ] {
                cover.transparent = cover.crossed(footprint, Vec2::new(x, 1.), Vec2::Y, 1.);
                assert_eq!(cover.transparent, expected, "lateral offset {x}");
            }
        }
    }

    #[test]
    fn masonry_yields_immediately_then_recovers_even_after_movement_stops() {
        let mut app = App::new();
        app.init_resource::<MotionSettings>()
            .init_resource::<Time>()
            .init_resource::<Assets<StandardMaterial>>()
            .add_systems(Update, occlusion);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(std::time::Duration::from_millis(80));
        let world = app.world_mut();
        let hero = world.spawn((Hero, Transform::IDENTITY)).id();
        world.spawn((
            WorldCamera,
            Transform::from_xyz(0., 4., 4.).looking_at(Vec3::ZERO, Vec3::Y),
        ));
        let handle = world
            .resource_mut::<Assets<StandardMaterial>>()
            .add(StandardMaterial::default());
        let wall = world
            .spawn((
                MeshMaterial3d(handle.clone()),
                Transform::from_xyz(0., 0., 1.),
                Cover {
                    radius: 0.5,
                    height: 2.,
                    transparent: false,
                },
            ))
            .id();
        let alpha = |app: &App| {
            app.world()
                .resource::<Assets<StandardMaterial>>()
                .get(&handle)
                .unwrap()
                .base_color
                .alpha()
        };
        let move_hero = |app: &mut App, x: f32| {
            app.world_mut()
                .get_mut::<Transform>(hero)
                .unwrap()
                .translation
                .x = x;
        };
        app.update();
        assert!((alpha(&app) - SEE_THROUGH).abs() < 1e-5);
        move_hero(&mut app, 0.86);
        app.update();
        app.update();
        assert!((alpha(&app) - SEE_THROUGH).abs() < 1e-5);
        move_hero(&mut app, 4.);
        app.update();
        app.update();
        assert!((0.3..0.8).contains(&alpha(&app)));
        move_hero(&mut app, 0.);
        app.update();
        assert!((alpha(&app) - SEE_THROUGH).abs() < 1e-5);
        app.world_mut().resource_mut::<MotionSettings>().reduced = true;
        move_hero(&mut app, 4.);
        app.update();
        assert!((alpha(&app) - 1.).abs() < 1e-5);
        app.world_mut().resource_mut::<MotionSettings>().reduced = false;
        move_hero(&mut app, 0.);
        app.update();
        move_hero(&mut app, 4.);
        app.update();
        app.world_mut().despawn(wall);
        app.update();
        // Removing the region drops the queued entity, even when a handle
        // survives in a test or the render-world extraction cache.
        assert!((alpha(&app) - SEE_THROUGH).abs() < 1e-5);
    }
}
