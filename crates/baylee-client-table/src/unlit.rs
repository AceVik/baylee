//! The lighting machinery bevy runs for a scene with no light in it.
//!
//! Nothing this client draws is lit (`docs/client.md`; the table stage spawns
//! no light, and card art must never be tinted by one). Bevy's PBR plugin
//! does its light work whether or not a light exists, and two parts of it
//! were measurable on a table at rest
//! (`docs/dev/perf-baseline.md`, 08.10.2026):
//!
//! - **Light visibility.** `check_dir_light_mesh_visibility` and
//!   `check_point_light_mesh_visibility` build a fresh query state every
//!   frame to walk the lights, and with none they find nothing: about a
//!   fifth of the main thread's allocations. They run only while a light
//!   exists ([`install`]).
//! - **Clustering.** The table camera bins clusterable objects (lights,
//!   light probes, decals) into a view-space grid, on the GPU, four compute
//!   and raster passes per frame. There are none to bin, so the camera says
//!   so ([`CAMERA_CLUSTERS`]).
//! - **Shadow maps.** One for the sun and one for the lamps are kept whether
//!   anything shines or not, 43 MB of graphics memory with bevy's sizes. They
//!   are a point wide until a light casts a shadow ([`size_the_shadow_maps`]).
//!
//! Spawn a light one day and both come back by themselves: the visibility
//! sets by their run condition, and clustering, on the CPU, by taking
//! [`CAMERA_CLUSTERS`] off the camera ([`install`] turns GPU clustering off
//! for good, on every platform, the browser's WebGPU included).

use bevy::light::cluster::{ClusterConfig, GlobalClusterSettings};
use bevy::light::{
    DirectionalLightShadowMap, PointLightShadowMap, SimulationLightSystems, WithLight,
};
use bevy::prelude::*;

/// The table camera's clustering: none, since nothing is lit.
pub const CAMERA_CLUSTERS: ClusterConfig = ClusterConfig::None;

/// Runs bevy's light-visibility checks only while a light exists, and bins
/// clusterable objects on the CPU.
pub fn install(app: &mut App) {
    app.configure_sets(
        PostUpdate,
        SimulationLightSystems::CheckLightVisibility.run_if(any_light),
    )
    .add_systems(Startup, cluster_on_the_cpu)
    .insert_resource(DirectionalLightShadowMap { size: 1 })
    .insert_resource(PointLightShadowMap { size: 1 })
    .add_systems(
        PostUpdate,
        size_the_shadow_maps.before(SimulationLightSystems::UpdateDirectionalLightCascades),
    );
}

/// Gives each kind of light the shadow map bevy would, but only while one of
/// its kind casts a shadow: the Adventure's sun does.
fn size_the_shadow_maps(
    suns: Query<&DirectionalLight>,
    lamps: Query<&PointLight>,
    spots: Query<&SpotLight>,
    mut sun: ResMut<DirectionalLightShadowMap>,
    mut lamp: ResMut<PointLightShadowMap>,
) {
    // A spot light's lies among the suns'.
    let by_sun = suns.iter().any(|light| light.shadow_maps_enabled)
        || spots.iter().any(|light| light.shadow_maps_enabled);
    let by_lamp = lamps.iter().any(|light| light.shadow_maps_enabled);
    let wants = |casts, size| if casts { size } else { 1 };
    let size = wants(by_sun, DirectionalLightShadowMap::default().size);
    if sun.size != size {
        sun.size = size;
    }
    let size = wants(by_lamp, PointLightShadowMap::default().size);
    if lamp.size != size {
        lamp.size = size;
    }
}

/// Turns GPU clustering off, which `PbrPlugin::finish` turned on where the
/// device can do it. GPU clustering cannot take a camera that asks for no
/// clusters (a zero-wide "clustering dummy texture" fails validation and
/// quits the app, bevy 0.19.1), and the CPU path, which phones and the iOS
/// simulator always take, can: with [`CAMERA_CLUSTERS`] it bins nothing.
fn cluster_on_the_cpu(settings: Option<ResMut<GlobalClusterSettings>>) {
    if let Some(mut settings) = settings {
        settings.gpu_clustering = None;
    }
}

/// Whether any light stands in the world.
fn any_light(lights: Query<(), WithLight>) -> bool {
    !lights.is_empty()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Resource, Default)]
    struct Ran(u32);

    fn count(mut ran: ResMut<Ran>) {
        ran.0 += 1;
    }

    /// The light-visibility set is skipped while no light exists and runs
    /// again the frame one is spawned.
    #[test]
    fn light_visibility_runs_only_with_a_light() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .init_resource::<Ran>()
            .add_systems(
                PostUpdate,
                count.in_set(SimulationLightSystems::CheckLightVisibility),
            );
        install(&mut app);
        app.update();
        app.update();
        assert_eq!(app.world().resource::<Ran>().0, 0, "no light, no check");
        app.world_mut().spawn(bevy::light::PointLight::default());
        app.update();
        assert_eq!(app.world().resource::<Ran>().0, 1, "a light is checked");
    }

    /// The shadow maps are there for the light that needs them, and only then.
    #[test]
    fn a_shadow_map_is_as_large_as_its_light_needs() {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins);
        install(&mut app);
        let sizes = |app: &App| {
            let world = app.world();
            (
                world.resource::<DirectionalLightShadowMap>().size,
                world.resource::<PointLightShadowMap>().size,
            )
        };
        let dark = app.world_mut().spawn(PointLight::default()).id();
        app.update();
        assert_eq!(sizes(&app), (1, 1), "a lamp without a shadow needs none");
        let sun = DirectionalLight {
            shadow_maps_enabled: true,
            ..default()
        };
        let sun = app.world_mut().spawn(sun).id();
        app.update();
        let bevys = (
            DirectionalLightShadowMap::default().size,
            PointLightShadowMap::default().size,
        );
        assert_eq!(sizes(&app), (bevys.0, 1));
        app.world_mut().despawn(sun);
        let mut lamp = app.world_mut().get_mut::<PointLight>(dark).unwrap();
        lamp.shadow_maps_enabled = true;
        app.update();
        assert_eq!(sizes(&app), (1, bevys.1));
    }
}
