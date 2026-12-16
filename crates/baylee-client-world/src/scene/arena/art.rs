//! Three shared meshes per ward. Additive vertex paint keeps the cage
//! luminous through bloom while leaving the players and world readable.

use super::{HEIGHT, SIDES};
use crate::scene::geometry::{Patch, Scatter, radial, rgb};
use bevy::{
    asset::embedded_asset,
    mesh::MeshVertexBufferLayoutRef,
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{
        AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError,
    },
    shader::ShaderRef,
};

const GOLD: u32 = 0xff_ae_41;
const FLAME: u32 = 0xff_47_1c;
const BLOOD: u32 = 0xff_06_33;
const CRIMSON: u32 = 0xf0_00_17;

pub(crate) struct SealPlugin;

impl Plugin for SealPlugin {
    fn build(&self, app: &mut App) {
        if app.is_plugin_added::<AssetPlugin>() {
            embedded_asset!(app, "ember.wesl");
            app.add_plugins(MaterialPlugin::<Ember>::default());
        } else {
            app.init_resource::<Assets<Ember>>();
        }
    }
}

#[derive(Asset, AsBindGroup, Reflect, Clone, Debug)]
pub(crate) struct Ember {
    #[uniform(0)]
    pub(super) running: u32,
}

impl Material for Ember {
    fn vertex_shader() -> ShaderRef {
        "embedded://baylee_client_world/scene/arena/ember.wesl".into()
    }
    fn fragment_shader() -> ShaderRef {
        Self::vertex_shader()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Add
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
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }
}

pub(super) struct Art {
    pub(super) layers: [Handle<Mesh>; 3],
    pub(super) light: Handle<Ember>,
}

impl Art {
    pub(super) fn new(meshes: &mut Assets<Mesh>, materials: &mut Assets<Ember>) -> Self {
        Self {
            layers: [seal(), cage(), sparks()].map(|mesh| meshes.add(mesh)),
            light: materials.add(Ember { running: 1 }),
        }
    }
}

fn tint(colour: u32, alpha: f32) -> [f32; 4] {
    let [r, g, b, _] = rgb(colour);
    [r, g, b, alpha]
}

fn quad(patch: &mut Patch, points: [Vec3; 4], colours: [[f32; 4]; 4]) {
    let [a, b, c, d] = points;
    let [ca, cb, cc, cd] = colours;
    patch.tri_coloured(a, b, c, [ca, cb, cc]);
    patch.tri_coloured(a, c, d, [ca, cc, cd]);
}

fn wash(patch: &mut Patch, inner: (f32, f32), outer: (f32, f32), colour: u32) {
    let a = tint(colour, inner.1);
    let b = tint(colour, outer.1);
    for i in 0..SIDES {
        let u = radial(i, SIDES);
        let v = radial(i + 1, SIDES);
        let at = Vec3::Y * 0.058;
        quad(
            patch,
            [
                at + u * inner.0,
                at + u * outer.0,
                at + v * outer.0,
                at + v * inner.0,
            ],
            [a, b, b, a],
        );
    }
}

fn stroke(patch: &mut Patch, a: Vec3, b: Vec3, half: f32, paint: [f32; 4]) {
    let side = Vec3::Y.cross(b - a).normalize_or_zero() * half;
    quad(patch, [a - side, b - side, b + side, a + side], [paint; 4]);
}

fn seal() -> Mesh {
    let mut patch = Patch::default();
    for (inner, outer, colour) in [
        ((0.44, 0.), (0.945, 0.21), CRIMSON),
        ((0.945, 0.21), (1.06, 0.), CRIMSON),
        ((0.965, 0.), (0.982, 0.94), FLAME),
        ((0.982, 0.94), (1.0, 0.), FLAME),
        ((0.807, 0.), (0.815, 0.59), GOLD),
        ((0.815, 0.59), (0.826, 0.), GOLD),
        ((0.731, 0.), (0.746, 0.6), BLOOD),
        ((0.746, 0.6), (0.761, 0.), BLOOD),
    ] {
        wash(&mut patch, inner, outer, colour);
    }
    let up = Vec3::Y * 0.061;
    for i in 0..12 {
        let outward = radial(i, 12);
        let tangent = Vec3::Y.cross(outward);
        let at = up + outward * 0.894;
        let colour = tint(if i.is_multiple_of(3) { FLAME } else { GOLD }, 0.70);
        let point = |x, y| at + outward * x + tangent * y;
        if i.is_multiple_of(3) {
            quad(
                &mut patch,
                [
                    point(0.046, 0.),
                    point(0., 0.026),
                    point(-0.046, 0.),
                    point(0., -0.026),
                ],
                [colour; 4],
            );
            stroke(
                &mut patch,
                point(0.062, 0.038),
                point(-0.054, 0.038),
                0.003,
                colour,
            );
            stroke(
                &mut patch,
                point(0.062, -0.038),
                point(-0.054, -0.038),
                0.003,
                colour,
            );
        } else {
            stroke(
                &mut patch,
                point(-0.038, -0.029),
                point(0.037, 0.021),
                0.004,
                colour,
            );
            stroke(
                &mut patch,
                point(0.025, -0.024),
                point(0.025, 0.044),
                0.004,
                colour,
            );
            stroke(
                &mut patch,
                point(-0.025, 0.005),
                point(-0.011, 0.046),
                0.004,
                colour,
            );
        }
        stroke(
            &mut patch,
            up + outward * 0.74,
            up + radial(i + 1, 12) * 0.74,
            0.0038,
            tint(FLAME, 0.51),
        );
        stroke(
            &mut patch,
            point(0.044, 0.084),
            point(0.044, 0.118),
            0.003,
            tint(FLAME, 0.58),
        );
    }
    patch.mesh()
}

pub(super) const RIB: [(f32, f32, f32); 7] = [
    (0.064, 1., 0.66),
    (0.39, 0.99, 0.43),
    (0.90, 0.96, 0.27),
    (1.54, 0.90, 0.14),
    (2.02, 0.78, 0.27),
    (2.48, 0.45, 0.50),
    (HEIGHT, 0.20, 0.07),
];

fn cage() -> Mesh {
    let mut patch = Patch::default();
    let apron = tint(CRIMSON, 0.18);
    let clear = tint(CRIMSON, 0.);
    for i in 0..SIDES {
        let u = radial(i, SIDES) * 0.985;
        let v = radial(i + 1, SIDES) * 0.985;
        quad(
            &mut patch,
            [
                u + Vec3::Y * 0.064,
                v + Vec3::Y * 0.064,
                v + Vec3::Y * 0.57,
                u + Vec3::Y * 0.57,
            ],
            [apron, apron, clear, clear],
        );
    }
    for i in 0_u32..12 {
        for pair in RIB.windows(2) {
            let [(low, a, glow), (high, b, next)] = [pair[0], pair[1]];
            let twist = |height| {
                let angle = height * if i.is_multiple_of(2) { -0.24 } else { 0.24 };
                Quat::from_rotation_y(angle) * radial(i, 12)
            };
            let u = twist(low);
            let v = twist(high);
            let left = u + Vec3::Y * low;
            let right = v + Vec3::Y * high;
            let tangent = |at| Vec3::Y.cross(at) * 0.014;
            let colour = if i.is_multiple_of(2) { FLAME } else { BLOOD };
            let from = tint(colour, glow);
            let to = tint(colour, next);
            quad(
                &mut patch,
                [
                    left * Vec3::new(a, 1., a) - tangent(u),
                    left * Vec3::new(a, 1., a) + tangent(u),
                    right * Vec3::new(b, 1., b) + tangent(v),
                    right * Vec3::new(b, 1., b) - tangent(v),
                ],
                [from, from, to, to],
            );
        }
    }
    for (height, radius, width, colour, power) in [
        (0.34, 0.994, 0.013, FLAME, 0.45),
        (1.54, 0.90, 0.014, CRIMSON, 0.21),
        (2.48, 0.455, 0.013, GOLD, 0.36),
        (2.7, 0.245, 0.018, FLAME, 0.48),
    ] {
        for i in 0..SIDES {
            if (i / 4) % 4 == 2 {
                continue;
            }
            let u = radial(i, SIDES) * radius + Vec3::Y * height;
            let v = radial(i + 1, SIDES) * radius + Vec3::Y * height;
            let band = Vec3::Y * width;
            quad(
                &mut patch,
                [u - band, v - band, v + band, u + band],
                [tint(colour, power); 4],
            );
        }
    }
    patch.mesh()
}

fn sparks() -> Mesh {
    let mut patch = Patch::default();
    let mut scatter = Scatter(0x10ad_a3ed);
    for i in 0..96 {
        let height = scatter.range(0.16, HEIGHT - 0.14);
        let at = radial(i, 96) * scatter.range(0.73, 1.04) * (1.0 - 0.06 * height * height)
            + Vec3::Y * height;
        let colour = scatter.pick(&[FLAME, GOLD, BLOOD]);
        let width = scatter.range(0.006, 0.018);
        let length = scatter.range(0.026, 0.103);
        let light = tint(colour, scatter.range(0.40, 0.89));
        let fade = tint(colour, 0.);
        for side in [Vec3::X, Vec3::Z] {
            let left = at - side * width;
            let right = at + side * width;
            patch.tri_coloured(left, right, at + Vec3::Y * length, [light, light, fade]);
            patch.tri_coloured(
                right,
                left,
                at - Vec3::Y * length * 0.52,
                [light, light, fade],
            );
        }
    }
    patch.mesh()
}
