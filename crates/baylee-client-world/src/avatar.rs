//! Sonnenhain's original travellers. Every actor, including the character
//! creator, wears this same rig. Appearance changes rebuild only that actor's
//! meshes. Movement consults the scene's interpolated gait without any network I/O.

mod face;
mod features;
mod gait;
mod grain;
mod hair;
mod headwear;
mod limbs;
mod motion;
mod outfit;
mod palette;
mod sculpt;
mod tailoring;

#[cfg(test)]
mod tests;

use std::sync::{Arc, Weak};

use baylee_world_protocol::{Appearance, Item, NpcRole, People};
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::{ActorMotion, MotionSettings};
use motion::{Joint, Pose};
use palette::Palette;
pub use palette::{CLOTH, EYES, FUR, HAIR, SKIN};
use sculpt::Sculpt;

const SIDES: [f32; 2] = [-1., 1.];

/// Distance between two landings of the same foot in metres. Shared by
/// the renderer and the movement interpolator so cadence follows travel.
pub(crate) fn cycle_metres(speed: f32) -> f32 {
    let run = ((speed - 1.6) / 3.4).clamp(0., 1.);
    1.5 + 1.35 * run
}

pub(crate) struct AvatarPlugin;

impl Plugin for AvatarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (dress, pose)
                .chain()
                .run_if(any_with_component::<Avatar>)
                .before(TransformSystems::Propagate),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Equipment {
    band: bool,
    charm: bool,
    boots: bool,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Avatar {
    appearance: Appearance,
    role: Option<NpcRole>,
    worn: Equipment,
}

impl Avatar {
    pub(crate) fn label_height(self) -> f32 {
        match self.appearance.people {
            People::Dwarf => 1.94,
            People::Elf | People::Human | People::Catfolk => 2.22,
        }
    }

    pub(crate) fn player(appearance: Appearance) -> Self {
        Self {
            appearance,
            role: None,
            worn: Equipment::default(),
        }
    }

    pub(crate) fn npc(appearance: Appearance, role: NpcRole) -> Self {
        Self {
            role: Some(role),
            ..Self::player(appearance)
        }
    }

    pub(crate) fn equipped(mut self, items: &[Item]) -> Self {
        self.worn = Equipment {
            band: items.contains(&Item::Band),
            charm: items.contains(&Item::Charm),
            boots: items.contains(&Item::Boots),
        };
        self
    }

    fn parts(self) -> Vec<(Joint, Sculpt)> {
        let p = Palette::new(self.appearance);
        let mut head = face::head(&p);
        hair::dress(&mut head, &p, self.appearance.style, self.role);
        if p.people == People::Dwarf && self.role != Some(NpcRole::Enemy) {
            features::beard(&mut head, &p);
        }
        if let Some(role) = self.role {
            headwear::add(&mut head, &p, role);
        }
        let mut parts = Vec::with_capacity(16);
        parts.push((Joint::Head, head));
        parts.push((Joint::Eyes, face::eyes(&p)));
        parts.push((Joint::Body, outfit::tunic(&p, self.role, self.worn)));
        parts.push((Joint::Hem, outfit::hem(&p, self.role)));
        parts.push((Joint::Mantle, outfit::mantle(&p, self.role)));
        if p.feline {
            parts.push((Joint::Tail, outfit::tail(&p)));
        }
        for (i, s) in SIDES.into_iter().enumerate() {
            parts.push((Joint::Sleeve(i), limbs::sleeve(&p, s, self.role)));
            parts.push((Joint::Wrist(i), limbs::wrist(&p, s, self.worn)));
            parts.push((Joint::Thigh(i), limbs::trousers(&p)));
            parts.push((Joint::Shin(i), limbs::gaiter(&p, s, self.worn)));
            parts.push((Joint::Shoe(i), limbs::shoe(&p, self.worn)));
        }
        parts
    }
}

struct Costume {
    avatar: Avatar,
    pieces: Vec<(Joint, Handle<Mesh>)>,
}

#[derive(Component)]
struct Rig {
    costume: Arc<Costume>,
    joints: Vec<(Joint, Entity)>,
}

/// A character preview may pass through thousands of looks. Only currently
/// worn costumes own mesh handles. Identical outfits share one set of meshes.
#[derive(Default)]
struct Wardrobe {
    live: Vec<Weak<Costume>>,
    material: Option<Handle<StandardMaterial>>,
}

impl Wardrobe {
    fn outfit(&mut self, avatar: Avatar, meshes: &mut Assets<Mesh>) -> Arc<Costume> {
        self.live.retain(|model| model.strong_count() > 0);
        if let Some(model) = self
            .live
            .iter()
            .filter_map(Weak::upgrade)
            .find(|model| model.avatar == avatar)
        {
            return model;
        }
        let pieces = avatar
            .parts()
            .into_iter()
            .map(|(joint, part)| (joint, meshes.add(part.mesh())))
            .collect();
        let model = Arc::new(Costume { avatar, pieces });
        self.live.push(Arc::downgrade(&model));
        model
    }
}

fn dress(
    mut commands: Commands,
    characters: Query<(Entity, &Avatar, Option<&Rig>), Changed<Avatar>>,
    mut wardrobe: Local<Wardrobe>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (actor, &avatar, current) in &characters {
        if let Some(rig) = current {
            if rig.costume.avatar == avatar {
                continue;
            }
            // The actor also owns nameplates, shadows and navigation hints.
            for &(_, child) in &rig.joints {
                commands.entity(child).try_despawn();
            }
        }
        let costume = wardrobe.outfit(avatar, &mut meshes);
        let material = wardrobe.material.get_or_insert_with(|| {
            materials.add(StandardMaterial {
                base_color_texture: Some(images.add(grain::weave())),
                perceptual_roughness: 0.72,
                reflectance: 0.23,
                ..default()
            })
        });
        let joints = costume
            .pieces
            .iter()
            .map(|(joint, mesh)| {
                let child = commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        ChildOf(actor),
                        Pickable::IGNORE,
                    ))
                    .id();
                (*joint, child)
            })
            .collect();
        commands.entity(actor).insert(Rig { costume, joints });
    }
}

fn pose(
    time: Res<Time>,
    settings: Res<MotionSettings>,
    characters: Query<(Entity, &ActorMotion, &Rig)>,
    mut transforms: Query<&mut Transform, With<Mesh3d>>,
) {
    for (entity, movement, rig) in &characters {
        // Spread consecutive spawn indices across the idle cycle so a
        // group arriving in one snapshot does not all blink together.
        let actor = entity.index().index() as u16;
        let skew = f32::from(actor.wrapping_mul(40_503)) * 0.000_641;
        let now = Pose::sample(
            rig.costume.avatar,
            movement,
            time.elapsed_secs() + skew,
            settings.reduced,
        );
        for &(joint, child) in &rig.joints {
            if let Ok(mut transform) = transforms.get_mut(child) {
                transform.set_if_neq(now.at(joint));
            }
        }
    }
}
