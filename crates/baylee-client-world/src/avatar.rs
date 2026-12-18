//! Sonnenhain's original travellers. Every actor, including the character
//! creator, wears this same rig. Appearance changes rebuild only that actor's
//! meshes. Movement consults the scene's interpolated gait without any network I/O.

mod attention;
mod face;
mod features;
mod finery;
mod finish;
mod framing;
mod gait;
mod grain;
mod hair;
mod hands;
mod headwear;
mod heritage;
mod limbs;
mod lineage;
mod motion;
mod outfit;
mod palette;
mod portrait;
mod preview;
mod raiment;
mod sculpt;
mod tailoring;

#[cfg(test)]
mod tests;

use std::sync::{Arc, Weak};

use baylee_world_protocol::{
    Appearance, Headdress, Item, NpcCostume, NpcRole, NpcSpecies, People, Slot,
};
use bevy::prelude::*;
use bevy::transform::TransformSystems;

use crate::actors::Person;
use crate::{ActorMotion, MotionSettings};
use attention::Attention;
pub use grain::complexion_rgba;
use motion::{Joint, Pose};
use palette::Palette;
pub use palette::{CLOTH, EYES, FOX_FUR, FUR, HAIR, RIVER_SKIN, SKIN, STONE_SKIN, VAMPIRE_SKIN};
pub use portrait::{CharacterPortrait, SpeakerPortrait};
pub use preview::npc_mesh;
use sculpt::Sculpt;

const SIDES: [f32; 2] = [-1., 1.];
/// Keep the actor and all attachments in proportion with the doors and
/// market stalls. A human of average height stands about 1.69 m to the crown.
const WORLD_STATURE: f32 = 0.93;

/// Distance between two landings of the same foot in metres. Shared by
/// the renderer and the movement interpolator so cadence follows travel.
pub(crate) fn cycle_metres(speed: f32) -> f32 {
    // Small settling steps become a walk and then a longer running stride.
    // Travel and the sole solver must use the same distance at every speed.
    let walking = (speed / 1.55).clamp(0., 1.);
    let running = ((speed - 1.55) / 3.45).clamp(0., 1.);
    0.51 + 0.96 * walking + 1.63 * running
}

pub(crate) struct AvatarPlugin;

impl Plugin for AvatarPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            PostUpdate,
            (portrait::update, framing::visibility, dress, pose)
                .chain()
                .run_if(any_with_component::<Avatar>)
                .before(TransformSystems::Propagate),
        );
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Default)]
struct Equipment {
    band: Option<Item>,
    charm: Option<Item>,
    boots: Option<Item>,
    head: Option<Item>,
    shoulders: Option<Item>,
}

#[derive(Component, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Avatar {
    appearance: Appearance,
    role: Option<NpcRole>,
    worn: Equipment,
    costume: NpcCostume,
}

impl Avatar {
    pub(crate) fn stature(self) -> f32 {
        WORLD_STATURE * self.appearance.stature()
    }

    /// Face framing follows ancestry and physique without tracking idle motion.
    pub(crate) fn head_centre(self) -> f32 {
        Pose::sample(self, &ActorMotion::default(), 0., true)
            .at(Joint::Head)
            .translation
            .y
    }

    pub(crate) fn label_height(self) -> f32 {
        lineage::plate_height(self) * self.stature()
    }

    pub(crate) fn footprint(self) -> f32 {
        self.stature() * motion::Build::for_avatar(self).waist
    }

    pub(crate) fn player(appearance: Appearance) -> Self {
        Self {
            appearance,
            role: None,
            worn: Equipment::default(),
            costume: NpcCostume::default(),
        }
    }

    pub(crate) fn npc(appearance: Appearance, role: NpcRole) -> Self {
        Self {
            role: Some(role),
            ..Self::player(appearance)
        }
    }

    pub(crate) fn resident(npc: &baylee_world_protocol::Npc) -> Self {
        Self::npc(npc.appearance, npc.role)
            .costumed(npc.costume)
            .equipped(&npc.equipped)
    }

    pub(crate) fn costumed(mut self, costume: NpcCostume) -> Self {
        // A species has its own anatomy. Do not mix in the underlying
        // playable figure's features if the author switches back and forth.
        if costume.species != NpcSpecies::Base {
            self.appearance.people = People::Human;
        }
        self.costume = costume;
        self
    }

    pub(crate) fn equipped(mut self, items: &[Item]) -> Self {
        // Keep the template in the wardrobe key. Two items can share a cut
        // but require different paint on the actor and on the paper doll.
        let worn = |slot| items.iter().copied().find(|item| item.slot() == slot);
        self.worn = Equipment {
            band: worn(Slot::Ring),
            charm: worn(Slot::Neck),
            boots: worn(Slot::Feet),
            head: worn(Slot::Head),
            shoulders: worn(Slot::Shoulders),
        };
        self
    }

    fn parts(self) -> Vec<(Joint, Sculpt)> {
        let mut p = Palette::new(self.appearance);
        let masked = self.role == Some(NpcRole::Enemy)
            && self.costume.head == Headdress::Auto
            && self.worn.head.is_none();
        if self.costume.species != NpcSpecies::Base
            || !self.appearance.supports_beard()
            || self.costume.head == Headdress::GreatHelm
            || masked
        {
            // Hide both the locks and their shadow under a visor or
            // anatomical muzzle. This never changes the saved look.
            p.beard = 1;
        }
        lineage::palette(&mut p, self);
        raiment::tint(&mut p, self);
        let (mut head, eyes) = if self.costume.species == NpcSpecies::Base {
            (self.base_head(&p), face::eyes(&p))
        } else {
            lineage::head(&p, self)
        };
        match self.costume.head {
            Headdress::Auto => match self.worn.head {
                Some(item) if item.model() == Some(Item::Hood) => {
                    finery::hood(&mut head, &p, item);
                }
                Some(item) => finery::crown(&mut head, &p, item),
                None if self.costume.species == NpcSpecies::Base => {
                    if let Some(role) = self.role {
                        headwear::add(&mut head, &p, role);
                    }
                }
                None => {}
            },
            Headdress::Bare => {}
            _ => raiment::hat(&mut head, &p, self),
        }
        let mut parts = Vec::with_capacity(20);
        parts.push((Joint::Head, head));
        parts.push((Joint::Eyes, eyes));
        if p.feline {
            for (i, side) in SIDES.into_iter().enumerate() {
                let mut ear = Sculpt::default();
                features::ear(&mut ear, &p, side);
                parts.push((Joint::Ear(i), ear));
            }
        }
        hair::append(&mut parts, &p, self);
        raiment::dress(&mut parts, &p, self);
        lineage::append(&mut parts, &p, self);
        parts
    }

    fn base_head(self, p: &Palette) -> Sculpt {
        let mut head = face::head(p);
        heritage::add(&mut head, p, self);
        hair::dress(&mut head, p, self);
        features::beard(&mut head, p);
        head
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
    hair: hair::Dynamics,
    attention: Attention,
    /// Once the rest pose is applied, only the height slider can change it
    /// without replacing the costume and its rig.
    rest_height: Option<i8>,
}

/// A character preview may pass through thousands of looks. Only currently
/// worn costumes own mesh handles. Identical outfits share one set of meshes.
#[derive(Default)]
struct Wardrobe {
    live: Vec<Weak<Costume>>,
    material: Option<Handle<StandardMaterial>>,
    skin: Option<Handle<StandardMaterial>>,
    eyes: Option<Handle<StandardMaterial>>,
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
            .map(|(joint, part)| {
                let mesh = match joint {
                    Joint::Head | Joint::Ear(_) | Joint::Locks(_) => part.portrait_mesh(),
                    _ => part.mesh(),
                };
                (joint, meshes.add(mesh))
            })
            .collect();
        let model = Arc::new(Costume { avatar, pieces });
        self.live.push(Arc::downgrade(&model));
        model
    }
}

type ChangedAvatar<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Avatar,
        Option<&'static Rig>,
        Has<portrait::Doll>,
        Option<&'static Visibility>,
    ),
    Or<(Changed<Avatar>, Changed<Visibility>)>,
>;

fn dress(
    mut commands: Commands,
    characters: ChangedAvatar,
    mut wardrobe: Local<Wardrobe>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut images: ResMut<Assets<Image>>,
) {
    for (actor, &look, current, portrait, visibility) in &characters {
        // A newly arrived but distant actor has no meshes yet. Its latest
        // costume is built on the first frame inside the overscan margin.
        if visibility == Some(&Visibility::Hidden) {
            continue;
        }
        // Stature is entirely in the pose. Dragging its slider can reuse
        // the same meshes (including those shared with another actor).
        let mut avatar = look;
        avatar.appearance.height = 0;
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
        let fabric = wardrobe
            .material
            .get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    base_color_texture: Some(images.add(grain::weave())),
                    perceptual_roughness: 0.72,
                    reflectance: 0.23,
                    ..default()
                })
            })
            .clone();
        // Keep woven fibres off skin and the tiny eye highlights. Shared
        // material handles survive changes to the individual head meshes.
        let skin = wardrobe
            .skin
            .get_or_insert_with(|| {
                let (colour, roughness) = grain::portrait();
                materials.add(StandardMaterial {
                    base_color: Color::linear_rgb(0.88, 0.88, 0.88),
                    base_color_texture: Some(images.add(colour)),
                    metallic_roughness_texture: Some(images.add(roughness)),
                    perceptual_roughness: 1.,
                    reflectance: 0.29,
                    ..default()
                })
            })
            .clone();
        let eyes = wardrobe
            .eyes
            .get_or_insert_with(|| {
                materials.add(StandardMaterial {
                    perceptual_roughness: 0.31,
                    reflectance: 0.38,
                    ..default()
                })
            })
            .clone();
        let joints = costume
            .pieces
            .iter()
            .map(|(joint, mesh)| {
                let material = match joint {
                    Joint::Head | Joint::Ear(_) | Joint::Locks(_) => &skin,
                    Joint::Eyes => &eyes,
                    _ => &fabric,
                };
                let child = commands
                    .spawn((
                        Mesh3d(mesh.clone()),
                        MeshMaterial3d(material.clone()),
                        ChildOf(actor),
                        Pickable::IGNORE,
                    ))
                    .id();
                if portrait {
                    commands.entity(child).insert(portrait::layer());
                }
                (*joint, child)
            })
            .collect();
        commands.entity(actor).insert(Rig {
            costume,
            joints,
            hair: default(),
            attention: current.map_or_else(Attention::default, |rig| rig.attention),
            rest_height: None,
        });
    }
}

type AnimatedActors<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Avatar,
        &'static ActorMotion,
        Option<&'static Transform>,
        Option<&'static Person>,
        Option<&'static portrait::Doll>,
        Option<Ref<'static, Visibility>>,
        &'static mut Rig,
    ),
    Without<Mesh3d>,
>;

fn pose(
    time: Res<Time>,
    settings: Res<MotionSettings>,
    stage: Option<Res<crate::Stage>>,
    client: Option<Res<baylee_world_client_core::WorldClient>>,
    windows: Query<&Window, With<bevy::window::PrimaryWindow>>,
    mut characters: AnimatedActors,
    mut transforms: Query<&mut Transform, With<Mesh3d>>,
) {
    let editor = client.as_deref().filter(|_| {
        stage
            .as_ref()
            .is_some_and(|s| s.view == crate::View::Create)
    });
    let reduced = settings.reduced || editor.is_some_and(|c| c.face_editor.is_some());
    let glance = editor
        .and_then(|c| {
            windows
                .single()
                .ok()
                .map(|w| attention::glance(w, c.preview_yaw))
        })
        .unwrap_or_default();
    let speaker = client.as_deref().and_then(|c| c.dialogue);
    let outdoors =
        !stage.is_some_and(|s| matches!(s.view, crate::View::Explore(crate::Zone::Dungeon, _)));
    for (entity, &avatar, movement, actor_pose, person, doll, visibility, mut rig) in
        &mut characters
    {
        if let Some(visible) = visibility
            && *visible == Visibility::Hidden
        {
            if visible.is_changed() {
                // A long absence is not a single-frame physical impulse.
                rig.hair = default();
                rig.attention = default();
            }
            continue;
        }
        // A speaker and their portrait share an idle clock. Spread the
        // other actors across the cycle instead of blinking in unison.
        let npc = match person {
            Some(Person::Inhabitant(id)) => Some(*id),
            _ => doll.and_then(|portrait| portrait.0),
        };
        let speaking = npc.is_some() && npc == speaker;
        let rest = reduced.then_some(avatar.appearance.height);
        if reduced && rig.rest_height == rest {
            continue;
        }
        rig.rest_height = rest;
        let actor = npc.unwrap_or_else(|| entity.index().index() as u16);
        let skew = f32::from(actor.wrapping_mul(40_503)) * 0.000_641;
        let target = if matches!(person, Some(Person::Me)) {
            glance
        } else {
            Vec2::ZERO
        };
        rig.attention.advance(time.delta_secs(), target, speaking);
        let mut now = Pose::perform(
            avatar,
            movement,
            time.elapsed_secs() + skew,
            reduced,
            rig.attention,
        );
        let head = now.at(Joint::Head);
        let world_head = actor_pose.map_or(head, |parent| parent.mul_transform(head));
        rig.hair
            .advance(&mut now.locks, world_head, &time, outdoors, reduced);
        for &(joint, child) in &rig.joints {
            if let Ok(mut transform) = transforms.get_mut(child) {
                transform.set_if_neq(now.at(joint));
            }
        }
    }
}
