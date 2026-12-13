//! The garden city and the glade share a set of small, locally rendered
//! landmarks. Positions are metres. Positive z points south, the river runs
//! east–west and north is the far side of the player's screen.

mod garden;
mod geometry;
mod market;
mod town;
mod wood;

use baylee_world_protocol::Zone;
use bevy::asset::RenderAssetUsages;
use bevy::image::{
    CompressedImageFormats, ImageAddressMode, ImageSampler, ImageSamplerDescriptor, ImageType,
};
use bevy::light::NotShadowCaster;
use bevy::prelude::*;
use geometry::{Patch, Scatter, radial};

use super::{MotionSettings, View};

const IVORY: u32 = 0xff_e6_bf;
const TEAL: u32 = 0x1e_67_6e;
const INK: u32 = 0x19_3b_4a;
const GOLD: u32 = 0xe9_ad_52;
const OAK: u32 = 0x95_57_34;
const BRONZE: u32 = 0x76_50_34;
const LEAF: u32 = 0x46_87_5d;
const JADE: u32 = 0x79_b9_80;
const MOSS: u32 = 0xaf_c6_69;

const MODELS: [&[u8]; 8] = [
    include_bytes!("../../../baylee-client/assets/world/models/fountain.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/lamp.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/house.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/tavern.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/portal.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/ruin.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/clock.bin"),
    include_bytes!("../../../baylee-client/assets/world/models/townhouse.bin"),
];

#[derive(Clone, Copy)]
enum Landmark {
    Fountain,
    Lamp,
    House,
    Tavern,
    Portal,
    Ruin,
    Clock,
    Townhouse,
}

#[derive(Component)]
pub(super) struct Cover {
    radius: f32,
    height: f32,
    transparent: bool,
}

#[derive(Component)]
pub(super) struct Drift {
    speed: f32,
    swing: Vec3,
    spin: f32,
    origin: Vec3,
}

/// Material and mesh handles drop when the last prop using them is removed.
struct Painter<'a, 'w, 's> {
    commands: &'a mut Commands<'w, 's>,
    parent: Entity,
    meshes: &'a mut Assets<Mesh>,
    materials: &'a mut Assets<StandardMaterial>,
    images: &'a mut Assets<Image>,
    matte: Handle<StandardMaterial>,
    models: [Option<Handle<Mesh>>; MODELS.len()],
}

impl Painter<'_, '_, '_> {
    fn prop(
        &mut self,
        mesh: Handle<Mesh>,
        mat: Handle<StandardMaterial>,
        pose: Transform,
    ) -> Entity {
        self.commands
            .spawn((
                Mesh3d(mesh),
                MeshMaterial3d(mat),
                pose,
                ChildOf(self.parent),
                Pickable::IGNORE,
            ))
            .id()
    }

    fn detail(&mut self, patch: Patch, p: Vec3) -> Entity {
        let mesh = self.meshes.add(patch.mesh());
        self.prop(mesh, self.matte.clone(), Transform::from_translation(p))
    }

    fn paving(&mut self, patch: Patch) {
        let sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
            address_mode_u: ImageAddressMode::Repeat,
            address_mode_v: ImageAddressMode::Repeat,
            ..ImageSamplerDescriptor::linear()
        });
        let image = Image::from_buffer(
            include_bytes!("../../../baylee-client/assets/world/stone.png"),
            ImageType::Extension("png"),
            CompressedImageFormats::NONE,
            true,
            sampler,
            RenderAssetUsages::RENDER_WORLD,
        );
        let texture = match image {
            Ok(image) => Some(self.images.add(image)),
            Err(error) => {
                error!("Sonnenhain's paving texture could not be decoded: {error}");
                None
            }
        };
        let mat = self.materials.add(StandardMaterial {
            base_color_texture: texture,
            ..matte()
        });
        let mesh = self.meshes.add(patch.paved(4.5));
        self.prop(mesh, mat, Transform::IDENTITY);
    }

    /// The small population of sight-line blockers gets independently
    /// fadeable materials. All other scenery shares a single opaque material.
    fn building(&mut self, mesh: Handle<Mesh>, pose: Transform, radius: f32, height: f32) {
        let mat = self.materials.add(matte());
        let id = self.prop(mesh, mat, pose);
        self.commands.entity(id).insert(Cover {
            radius,
            height,
            transparent: false,
        });
    }

    fn landmark(&mut self, landmark: Landmark, at: Vec3, yaw: f32) {
        let index = landmark as usize;
        let slot = &mut self.models[index];
        if slot.is_none() {
            let Some(art) = Patch::from_blender(MODELS[index]) else {
                error!("Adventure model {index} has an invalid triangle list.");
                return;
            };
            *slot = Some(self.meshes.add(art.mesh()));
        }
        let Some(mesh) = slot.clone() else { return };
        let pose = Transform::from_translation(at).with_rotation(Quat::from_rotation_y(yaw));
        match landmark {
            Landmark::Lamp => {
                self.prop(mesh, self.matte.clone(), pose);
            }
            Landmark::Fountain => self.building(mesh, pose, 1.15, 2.45),
            Landmark::Portal => {
                self.building(mesh, pose, 3.0, 5.2);
                self.threshold(at);
            }
            Landmark::Ruin => self.building(mesh, pose, 0.79, 4.0),
            Landmark::Clock => self.building(mesh, pose, 3.8, 8.5),
            Landmark::House | Landmark::Tavern | Landmark::Townhouse => {
                self.building(mesh, pose, 3.8, 6.25);
            }
        }
    }

    fn threshold(&mut self, at: Vec3) {
        let mut inlay = Patch::default();
        for (r, outer, hue) in [
            (1.57, 1.64, GOLD),
            (1.64, 1.85, TEAL),
            (1.85, 1.88, IVORY),
            (2.81, 2.88, TEAL),
            (2.88, 2.91, GOLD),
        ] {
            inlay.band(Vec3::ZERO, r, outer, 84, hue);
        }
        for i in 0..28 {
            let dir = radial(i, 28);
            let w = Vec3::Y.cross(dir) * 0.08;
            let mid = dir * 2.18;
            let tip = dir * if i % 7 == 0 { 2.76 } else { 2.47 };
            inlay.tri(mid - w, dir * 1.89, mid + w, TEAL);
            inlay.tri(mid + w, tip, mid - w, GOLD);
            inlay.band(dir * 1.744 + Vec3::Y * 0.003, 0.0, 0.053, 4, IVORY);
        }
        self.detail(inlay, at + Vec3::Y * 0.016);
        let mut motes = Patch::default();
        let mut rng = Scatter(0xecef_3576);
        for _ in 0..48 {
            let v = Vec3::new(
                rng.range(-1.78, 1.78),
                rng.range(0.43, 3.8),
                rng.range(-0.38, 0.38),
            );
            let r = rng.range(0.017, 0.042);
            let hue = rng.pick(&[0x90_ff_f5, 0xc3_ff_fb, 0xff_d9_99]);
            motes.quad(
                v - Vec3::Y * r * 2.0,
                v + Vec3::X * r,
                v + Vec3::Y * r * 2.0,
                v - Vec3::X * r,
                hue,
            );
        }
        self.sparkle(
            motes,
            Drift {
                origin: at,
                speed: 0.88,
                swing: Vec3::new(0.04, 0.31, 0.08),
                spin: 0.0,
            },
        );
    }

    fn sparkle(&mut self, patch: Patch, motion: Drift) {
        let mat = self.materials.add(StandardMaterial {
            unlit: true,
            ..matte()
        });
        let mesh = self.meshes.add(patch.mesh());
        let id = self.prop(mesh, mat, Transform::from_translation(motion.origin));
        self.commands.entity(id).insert((NotShadowCaster, motion));
    }
}

fn matte() -> StandardMaterial {
    StandardMaterial {
        perceptual_roughness: 0.88,
        reflectance: 0.23,
        double_sided: true,
        cull_mode: None,
        ..default()
    }
}

/// Contact darkening under shoes matters most when the avatar stands in an
/// already shadowed alley. Only the centre is dark. The rim is transparent.
pub(super) fn footprint(hero: bool) -> Mesh {
    let mut stamp = Patch::default();
    let centre = [0.009, 0.008, 0.026, 0.58];
    let edge = [0.009, 0.008, 0.026, 0.0];
    for i in 0..24 {
        stamp.tri_coloured(
            Vec3::ZERO,
            radial(i, 24) * 0.46,
            radial((i + 1) % 24, 24) * 0.46,
            [centre, edge, edge],
        );
    }
    if hero {
        for (r, outer, paint) in [
            (0.473, 0.49, INK),
            (0.49, 0.528, 0xff_fc_db),
            (0.528, 0.545, TEAL),
        ] {
            stamp.band(Vec3::ZERO, r, outer, 60, paint);
        }
    }
    stamp.mesh()
}

pub(super) fn paint(
    view: View,
    parent: Entity,
    commands: &mut Commands,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
    images: &mut Assets<Image>,
) {
    let matte = materials.add(matte());
    let mut draw = Painter {
        commands,
        parent,
        meshes,
        materials,
        images,
        matte,
        models: default(),
    };
    match view {
        View::Explore(zone, exit) => {
            match zone {
                Zone::Town => town::paint(&mut draw),
                Zone::Forest => wood::paint(&mut draw),
            }
            draw.landmark(Landmark::Portal, crate::ground(exit), 0.0);
        }
        View::Create => garden::portrait(&mut draw),
        View::Away => {}
    }
}

pub(super) fn animate(
    settings: Res<MotionSettings>,
    time: Res<Time>,
    mut motes: Query<(&Drift, &mut Transform)>,
) {
    if settings.reduced {
        return;
    }
    for (spec, mut pose) in &mut motes {
        let t = time.elapsed_secs() * spec.speed;
        pose.translation = spec.origin + spec.swing * t.sin();
        pose.rotation = Quat::from_rotation_y(t * spec.spin);
    }
}

/// Fade geometry crossed by the line of sight to the player. Behind the
/// player the occluder can immediately recover, even in narrow alleys.
pub(super) fn occlusion(
    camera: Query<&Transform, With<super::WorldCamera>>,
    player: Query<&Transform, With<super::actors::Hero>>,
    mut houses: Query<(&Transform, &MeshMaterial3d<StandardMaterial>, &mut Cover)>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Ok(camera), Ok(hero)) = (camera.single(), player.single()) else {
        return;
    };
    let direction = camera.back().as_vec3();
    let horizontal = direction.xz().normalize_or_zero();
    for (pose, handle, mut cover) in &mut houses {
        let delta = pose.translation.xz() - hero.translation.xz();
        let ahead = delta.dot(horizontal);
        let rise = direction.y / direction.xz().length().max(0.01);
        let crossed = ahead > 0.0
            && delta.perp_dot(horizontal).abs() < cover.radius + 0.32
            && (ahead - cover.radius).max(0.0) * rise < cover.height;
        if crossed != cover.transparent
            && let Some(mut mat) = materials.get_mut(&handle.0)
        {
            mat.alpha_mode = if crossed {
                AlphaMode::Blend
            } else {
                AlphaMode::Opaque
            };
            mat.base_color.set_alpha(if crossed { 0.13 } else { 1.0 });
            cover.transparent = crossed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shipped_sculptures_are_complete_triangle_lists() {
        for bytes in MODELS {
            let model =
                Patch::from_blender(bytes).expect("A packaged landmark is missing geometry");
            assert!(model.mesh().count_vertices() >= 3);
            assert!(Patch::from_blender(&bytes[1..]).is_none());
        }
    }
}
