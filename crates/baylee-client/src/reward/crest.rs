//! A small metal relief for any reward surface. The face is drawn from
//! geometry alone, independent of the existence or loading of item artwork.
use super::{Finish, Id, motion};
use bevy::{
    asset::embedded_asset,
    prelude::*,
    render::{RenderApp, render_resource::AsBindGroup},
    shader::ShaderRef,
};

/// Attach to a square node. Copies of the same item share one presentation,
/// including across a rebuild of the enclosing sheet.
#[derive(Component, Clone, Copy, PartialEq)]
#[require(Node)]
pub(crate) struct Crest {
    pub id: Id,
    pub tier: Finish,
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Relief {
    #[uniform(0)]
    stamp: Vec4,
}

impl UiMaterial for Relief {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/reward/insignia.wesl".into()
    }
}

pub(super) fn install(app: &mut App) {
    if app.get_sub_app(RenderApp).is_none() || !app.world().contains_resource::<AssetServer>() {
        return;
    }
    embedded_asset!(app, "insignia.wesl");
    app.add_plugins(UiMaterialPlugin::<Relief>::default())
        .add_systems(PostUpdate, present.before(bevy::ui::UiSystems::Prepare));
    // The Adventure's coins; only a desktop client has the Adventure.
    #[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
    app.add_systems(
        PostUpdate,
        currency
            .before(present)
            .before(bevy::ui::UiSystems::Prepare),
    );
}

#[cfg(not(any(target_arch = "wasm32", target_os = "android", target_os = "ios")))]
fn currency(
    mut commands: Commands,
    coins: Query<Entity, Added<baylee_client_world_ui::AdventureCoin>>,
    mut materials: ResMut<Assets<Relief>>,
    mut handle: Local<Option<Handle<Relief>>>,
) {
    for coin in &coins {
        let face = handle.get_or_insert_with(|| {
            materials.add(Relief {
                stamp: Vec4::new(1., 0., 0., 0.),
            })
        });
        commands.entity(coin).insert(MaterialNode(face.clone()));
    }
}

struct Presentation {
    face: Crest,
    material: Handle<Relief>,
    phase: f32,
}

const INTRO: f32 = 1.24;

fn present(
    mut commands: Commands,
    time: Res<Time>,
    prefs: Option<Res<crate::prefs::Prefs>>,
    quality: Option<Res<crate::quality::InUse>>,
    mut materials: ResMut<Assets<Relief>>,
    faces: Query<(Entity, &Crest, Option<&MaterialNode<Relief>>)>,
    mut showing: Local<Vec<Presentation>>,
) {
    if faces.is_empty() {
        showing.clear();
        return;
    }
    let still = crate::quality::ambient_still(
        prefs.as_ref().is_some_and(|p| p.all().reduce_motion),
        quality.as_deref(),
    );
    let delta = time.delta_secs() * prefs.as_ref().map_or(1., |p| p.all().motion_speed.factor());
    showing.retain(|p| faces.iter().any(|(_, face, _)| p.face == *face));
    for item in &mut *showing {
        if item.phase < 1. && (delta > 0. || still) {
            item.phase = motion::step(item.phase, INTRO, delta, still);
            if let Some(mut relief) = materials.get_mut(&item.material) {
                relief.stamp.x = item.phase;
            }
        }
    }
    for (entity, face, previous) in &faces {
        let handle = if let Some(item) = showing.iter().find(|p| p.face == *face) {
            &item.material
        } else {
            let phase = motion::step(0., INTRO, delta, still);
            let stamp = Vec4::new(
                phase,
                f32::from(face.tier == Finish::Special),
                f32::from(face.tier == Finish::Finale),
                0.,
            );
            &showing
                .push_mut(Presentation {
                    face: *face,
                    material: materials.add(Relief { stamp }),
                    phase,
                })
                .material
        };
        if previous.is_none_or(|old| old.0 != *handle) {
            commands.entity(entity).insert(MaterialNode(handle.clone()));
        }
    }
}

#[cfg(test)]
mod tests;
