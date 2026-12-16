//! Orthographic size is independent of depth. Change mesh density with
//! magnification, and simplify foliage away from the party as well.

use bevy::prelude::*;

use crate::{Stage, View};

#[derive(Component)]
pub(crate) struct Detail {
    fine: Handle<Mesh>,
    coarse: Handle<Mesh>,
    // World-space XZ bounds of an independently culled planting.
    bounds: Option<Rect>,
}

impl Detail {
    pub(super) fn new(fine: Handle<Mesh>, coarse: Handle<Mesh>, bounds: Option<Rect>) -> Self {
        Self {
            fine,
            coarse,
            bounds,
        }
    }

    fn use_coarse(&self, focus: Vec2, height: f32, was_coarse: bool) -> bool {
        // Separate thresholds keep a resting camera and subtle motion at
        // a transition from repeatedly switching the same tree or tile.
        let (zoom, reach) = if was_coarse { (21., 11.) } else { (24., 14.) };
        height > zoom
            || self.bounds.is_some_and(|bounds| {
                let closest = bounds.clamp_point(focus);
                closest.distance_squared(focus) > reach * reach
            })
    }
}

pub(crate) fn select(stage: Res<Stage>, mut plants: Query<(&Detail, &mut Mesh3d)>) {
    if !stage.is_changed() || !matches!(stage.view, View::Explore(..)) {
        return;
    }
    for (level, mut mesh) in &mut plants {
        let coarse = mesh.0 == level.coarse;
        if level.use_coarse(stage.focus.xz(), stage.zoom, coarse) != coarse {
            mesh.0
                .clone_from(if coarse { &level.fine } else { &level.coarse });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zoom_swaps_the_mesh_in_place_and_keeps_the_same_material_and_entity() {
        let assets = Assets::<Mesh>::default();
        let fine = assets.reserve_handle();
        let coarse = assets.reserve_handle();
        let mut game = App::new();
        game.insert_resource(Stage {
            view: View::Explore(baylee_world_protocol::Zone::Forest, default()),
            zoom: crate::camera::DEFAULT_HEIGHT,
            ..default()
        })
        .add_systems(Update, select);
        let id = game
            .world_mut()
            .spawn((
                Mesh3d(fine.clone()),
                MeshMaterial3d::<StandardMaterial>::default(),
                Detail::new(fine.clone(), coarse.clone(), None),
            ))
            .id();
        for (height, expected) in [(12., &fine), (30., &coarse), (22., &coarse), (20., &fine)] {
            game.world_mut().resource_mut::<Stage>().zoom = height;
            game.update();
            let entity = game.world().entity(id);
            assert_eq!(&entity.get::<Mesh3d>().unwrap().0, expected);
            assert!(entity.contains::<MeshMaterial3d<StandardMaterial>>());
        }
    }

    #[test]
    fn a_grove_uses_its_nearest_edge_and_does_not_flicker_on_the_threshold() {
        let grove = Detail::new(default(), default(), Some(Rect::new(0., 0., 8., 9.)));
        assert!(!grove.use_coarse(Vec2::new(8., 9.), 11., false));
        assert!(!grove.use_coarse(Vec2::new(21., 9.), 11., false));
        assert!(grove.use_coarse(Vec2::new(23., 9.), 11., false));
        assert!(grove.use_coarse(Vec2::new(21., 9.), 11., true));
        assert!(!grove.use_coarse(Vec2::new(18., 9.), 11., true));
        let ground = Detail::new(default(), default(), None);
        assert!(ground.use_coarse(Vec2::ZERO, crate::camera::FAR, false));
        assert!(ground.use_coarse(Vec2::ZERO, 22., true));
        assert!(!ground.use_coarse(Vec2::ZERO, 22., false));
    }
}
