//! Depth-tested portal light and airborne flecks. One draw per opening
//! includes its seal and orbiting sparks. One more covers the whole region.
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Point, Zone};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    light::NotShadowCaster,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::{Cover, MotionSettings, Painter, Scatter, View, geometry::rgb, shore};
use crate::Stage;

pub(super) fn install(app: &mut App) {
    if app.is_plugin_added::<AssetPlugin>() {
        embedded_asset!(app, "magic.wesl");
        app.add_plugins(MaterialPlugin::<Light>::default());
    } else {
        app.init_resource::<Assets<Light>>();
    }
    app.add_systems(
        Update,
        (arrival, illuminate)
            .chain()
            .after(super::occlusion)
            .run_if(crate::active),
    );
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
struct Light {
    // Speed, visibility, opening time, gold variant.
    #[uniform(0)]
    clock: Vec4,
}

impl Material for Light {
    fn vertex_shader() -> ShaderRef {
        "embedded://baylee_client_world/scene/magic.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
    fn enable_oit() -> bool {
        false
    }
}

#[derive(Component)]
struct TownPortal(Point);

#[derive(Component)]
struct Glow {
    gold: bool,
}

fn illuminate(
    settings: Res<MotionSettings>,
    time: Res<Time>,
    mut assets: ResMut<Assets<Light>>,
    mut effects: Query<(&Glow, &ChildOf, &mut MeshMaterial3d<Light>)>,
    blockers: Query<&Cover>,
) {
    let speed = if settings.reduced { 0. } else { 1. };
    for (glow, owner, mut handle) in &mut effects {
        let obscured = blockers.get(owner.parent()).is_ok_and(|c| c.transparent);
        let visibility = if obscured { 0.11 } else { 1. };
        if let Some(light) = assets.get(&handle.0) {
            if light.clock.xy() != Vec2::new(speed, visibility)
                && let Some(mut light) = assets.get_mut(&handle.0)
            {
                light.clock.x = speed;
                light.clock.y = visibility;
            }
        } else {
            let gold = if glow.gold { 1. } else { 0. };
            handle.0 = assets.add(Light {
                clock: Vec4::new(speed, visibility, time.elapsed_secs_wrapped(), gold),
            });
        }
    }
}

/// A player's own return path may appear or expire while a town is already
/// mounted. Its pedestal owns both the light and the visible opening.
fn arrival(
    mut commands: Commands,
    stage: Res<Stage>,
    client: Option<Res<WorldClient>>,
    mut meshes: ResMut<Assets<Mesh>>,
    previous: Query<(Entity, &TownPortal, &ChildOf)>,
) {
    let target = client
        .and_then(|c| c.view.as_ref()?.me.portal.as_ref().map(|p| p.town))
        .filter(|_| matches!(stage.view, View::Explore(Zone::Town, _)));
    let mut found = false;
    for (id, portal, owner) in &previous {
        if target == Some(portal.0) && Some(owner.parent()) == stage.root && !found {
            found = true;
        } else {
            commands.entity(id).try_despawn();
        }
    }
    let (Some(at), Some(parent), false) = (target, stage.root, found) else {
        return;
    };
    let base = commands
        .spawn((
            Name::new("Adventure · return portal"),
            TownPortal(at),
            ChildOf(parent),
            Transform::from_translation(crate::ground(at))
                .with_rotation(Quat::from_rotation_y(0.35)),
            Visibility::default(),
            Cover {
                radius: 0.78,
                height: 1.93,
                transparent: false,
            },
        ))
        .id();
    commands.spawn((
        ChildOf(base),
        PointLight {
            color: Color::srgb(1., 0.64, 0.23),
            intensity: 37_000.,
            range: 3.9,
            radius: 0.52,
            ..default()
        },
        Transform::from_xyz(0., 1.12, 0.12),
    ));
    spawn(&mut commands, base, &mut meshes, opening(true), true);
}

pub(super) fn gate(draw: &mut Painter, at: Vec3) {
    let base = draw
        .commands
        .spawn((
            ChildOf(draw.parent),
            Transform::from_translation(at).with_rotation(Quat::from_rotation_y(0.35)),
            Visibility::default(),
            Cover {
                radius: 0.88,
                height: 2.15,
                transparent: false,
            },
        ))
        .id();
    spawn(draw.commands, base, draw.meshes, opening(false), false);
}

fn spawn(
    commands: &mut Commands,
    parent: Entity,
    meshes: &mut Assets<Mesh>,
    mesh: Mesh,
    gold: bool,
) {
    commands.spawn((
        ChildOf(parent),
        Glow { gold },
        Mesh3d(meshes.add(mesh)),
        MeshMaterial3d::<Light>::default(),
        Transform::IDENTITY,
        Pickable::IGNORE,
        NotShadowCaster,
    ));
}

// Each corner carries the particle's common anchor. The vertex shader
// expands in camera space after animating its centre in world space.
#[derive(Default)]
struct Batch {
    positions: Vec<[f32; 3]>,
    tones: Vec<[f32; 4]>,
    corners: Vec<[f32; 2]>,
    indices: Vec<u16>,
}

const CORNERS: [[f32; 2]; 4] = [[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]];

/// The fourth colour channel distinguishes the different sprite animations
/// in a shared draw. Keep the thresholds in magic.wesl in sync.
#[derive(Clone, Copy)]
enum Layer {
    Mote,
    Leaf,
    Droplet,
    Spark,
    Seal,
    Vortex,
    Snow,
}

impl Batch {
    fn push(&mut self, positions: [Vec3; 4], paint: u32, kind: Layer) {
        let first = self.positions.len() as u16;
        self.positions.extend(positions.map(|v| v.to_array()));
        let mut tone = rgb(paint);
        tone[3] = match kind {
            Layer::Snow => 0.125,
            _ => f32::from(kind as u8) / 5.,
        };
        self.tones.extend([tone; 4]);
        self.corners.extend(CORNERS);
        self.indices.extend([0, 1, 2, 2, 3, 0].map(|i| first + i));
    }

    fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::RENDER_WORLD,
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.positions)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.tones)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.corners)
        .with_inserted_indices(Indices::U16(self.indices))
    }
}

fn opening(gold: bool) -> Mesh {
    let mut batch = Batch::default();
    let mut rng = Scatter(0xecef_3576);
    let scale = if gold { 0.46 } else { 0.52 };
    // Lean the upper edge away from the viewer for a rounder silhouette.
    batch.push(
        CORNERS.map(|[x, y]| Vec3::new(2.13 * x, 2.05 + 2.67 * y, -0.45 * y) * scale),
        0xff_ff_ff,
        Layer::Vortex,
    );
    batch.push(
        CORNERS.map(|[x, z]| Vec3::new(x * 2.35 * scale, 0.023, -z * 2.35 * scale)),
        0xff_ff_ff,
        Layer::Seal,
    );
    for _ in 0..104 {
        let p = Vec3::new(
            rng.range(-1.6, 1.6),
            rng.range(0.1, 4.0),
            rng.range(-0.19, 0.44),
        );
        let paint = if gold {
            rng.pick(&[0xff_be_55, 0xff_e8_92, 0xff_f9_ca])
        } else {
            rng.pick(&[0x79_ff_ec, 0xad_ff_ff, 0xff_d9_99])
        };
        batch.push([p * scale; 4], paint, Layer::Spark);
    }
    batch.mesh()
}

pub(super) fn weather(draw: &mut Painter, zone: Zone, radius: i16) {
    let mesh = airborne(zone, radius).mesh();
    spawn(draw.commands, draw.parent, draw.meshes, mesh, false);
}

fn airborne(zone: Zone, radius: i16) -> Batch {
    let mut batch = Batch::default();
    let mut rng = Scatter(0xebe1_537b);
    let (width, count, palette) = match zone {
        Zone::Town => (25., 340, [0xff_cb_6a, 0xff_f2_8c, 0xff_ec_d0]),
        Zone::Forest => (11., 310, [0xc1_ff_63, 0xff_e9_8c, 0x71_ff_f7]),
        Zone::Dungeon => (23., 410, [0xb1_cd_ff, 0x72_e6_ff, 0xb7_ae_ff]),
        Zone::Meadow => (25., 380, [0xff_e8_86, 0xff_f8_c8, 0xff_ae_5d]),
        Zone::Fen => (25., 495, [0x62_ff_db, 0xb4_ff_b2, 0x58_cc_fc]),
        Zone::Ridge => (25., 350, [0xff_83_26, 0xff_cb_6a, 0xe9_55_1c]),
        Zone::Capital => (25., 220, [0xfc_e7_b0, 0x5e_ec_ef, 0x00ff_c264]),
        Zone::Harbor => (25., 165, [0xfb_e0_be, 0xe8_fc_ff, 0x8c_c6_ff]),
        Zone::Frost => (25., 1050, [0xe3_f6_ff, 0xff_ff_ff, 0xc3_ee_ff]),
        Zone::Gorge => (25., 240, [0xff_e1_9f, 0xff_d8_92, 0xff_f4_e6]),
        Zone::Bloom => (25., 535, [0xf8_96_ff, 0xd5_ee_ff, 0x9c_eb_f2]),
        Zone::Summit => (25., 285, [0x93_d9_ff, 0xca_fa_ff, 0x74_b9_ff]),
    };
    let extent = f32::from(radius) * 0.1 + 1.;
    // Keep density in the new outer districts without spawning entities
    // per flake. With 4,200 quads even the blizzard fits the u16 mesh.
    let (width, count) = if radius > Point::COMPACT {
        (extent, count * 4)
    } else {
        (width, count)
    };
    for i in 0..count {
        let at = Vec3::new(
            rng.range(-width, width),
            rng.range(0.22, 3.8),
            rng.range(-extent, extent),
        );
        let (paint, layer) = match zone {
            Zone::Frost if i % 9 != 0 => (rng.pick(&palette), Layer::Snow),
            Zone::Bloom if i % 3 == 0 => (rng.pick(&[0xff_ae_f0, 0xcd_93_ff]), Layer::Leaf),
            Zone::Forest | Zone::Town | Zone::Meadow if i % 4 == 0 => (
                rng.pick(&[0xc0_71_24, 0xff_ad_32u32, 0xc0_b3_44]),
                Layer::Leaf,
            ),
            _ => (rng.pick(&palette), Layer::Mote),
        };
        batch.push([at; 4], paint, layer);
    }
    if zone == Zone::Town {
        for impact in shore::impacts() {
            for _ in 0..18 {
                let at = impact + Vec3::new(rng.range(-0.08, 0.08), 0., rng.range(-0.054, 0.054));
                batch.push([at; 4], 0xbe_fa_ff, Layer::Droplet);
            }
        }
    }
    batch
}

#[cfg(test)]
mod tests;
