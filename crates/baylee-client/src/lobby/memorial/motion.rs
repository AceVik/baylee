//! The modal settles once on opening. Turning photos keeps its frame fixed.
use crate::{lobby::LobbyState, prefs::Prefs};
use bevy::prelude::*;

#[derive(Component)]
struct Slide;
#[derive(Resource, Default)]
struct Motion {
    open: bool,
    viewing: bool,
    surface: f32,
}
pub(super) struct MotionPlugin;
impl Plugin for MotionPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Motion>().add_systems(
            Update,
            animate
                .after(crate::lobby::keyboard::keyboard)
                .after(crate::lobby::clicks::clicks)
                .after(crate::lobby::front::keys::activate_by_key)
                .after(crate::lobby::focusing::keys_press)
                .before(crate::lobby::shell::ui),
        );
    }
}
pub(super) fn attach(c: &mut Commands, entity: Entity) {
    c.queue(move |world: &mut World| {
        let transform = pose(world.resource::<Motion>());
        if let Ok(mut node) = world.get_entity_mut(entity) {
            node.insert((Slide, transform));
        }
    });
}
fn pose(motion: &Motion) -> UiTransform {
    let remaining = (1.0 - motion.surface).powi(3);
    UiTransform::from_translation(Val2::px(0.0, 14.0 * remaining))
}
#[allow(clippy::float_cmp)] // Exact retained state prevents idle ECS writes.
fn animate(
    time: Res<Time>,
    state: Res<LobbyState>,
    prefs: Res<Prefs>,
    mut motion: ResMut<Motion>,
    mut nodes: Query<&mut UiTransform, With<Slide>>,
) {
    let album = state.memorial;
    if !album.open {
        if motion.open {
            motion.open = false;
        }
        return;
    }
    if !motion.open || motion.viewing != album.viewing {
        motion.surface = 0.0;
        motion.open = true;
        motion.viewing = album.viewing;
    }
    let step = time.delta_secs() / 0.3;
    let next = if prefs.all().reduce_motion {
        1.0
    } else {
        (motion.surface + step).min(1.0)
    };
    if motion.surface != next {
        motion.surface = next;
    }
    for mut transform in &mut nodes {
        transform.set_if_neq(pose(&motion));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn turning_a_photo_keeps_the_settled_surface_in_place() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .init_resource::<Prefs>()
            .init_resource::<LobbyState>()
            .insert_resource(Motion {
                open: true,
                surface: 1.0,
                ..default()
            })
            .add_systems(Update, animate);
        {
            let mut state = app.world_mut().resource_mut::<LobbyState>();
            state.memorial.open = true;
            state.memorial.photo = 9;
            state.memorial.turn(true);
        }
        app.update();
        assert_eq!(
            pose(app.world().resource::<Motion>()),
            UiTransform::default()
        );
    }
}
