//! Both the on-table cuts and the result chips come from the same font.
use super::{BEVEL, model::Face, motion::Pose};
use crate::markatlas;
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, ShaderType, TextureDimension, TextureFormat},
    shader::ShaderRef,
};
use swash::{FontRef, scale::ScaleContext};

pub(super) const FONT: &[u8] = include_bytes!("UpkeepDice.ttf");
const CELL: usize = 192;

// One small row of signed distances for eight engraved faces. Positive in ink.
// The shared signed distance transform is evaluated only for an opted-in preview.
pub(super) fn engraving() -> Image {
    let font = FontRef::from_index(FONT, 0).expect("embedded dice font");
    let mut context = ScaleContext::new();
    let mut row = vec![0; CELL * CELL * 8];
    let side = CELL * 2;
    for (i, face) in Face::ALL.into_iter().enumerate() {
        let id = font.charmap().map(face.glyph());
        let mark =
            markatlas::render_glyph(&mut context, font, id, side as f32).expect("engraved outline");
        let p = mark.placement;
        let mut mask = vec![false; side * side];
        markatlas::stamp(
            &mut mask,
            side,
            &mark.data,
            p.width as usize,
            p.height as usize,
            p.left,
            (side * 13 / 16) as i32 - p.top,
        );
        let field = markatlas::signed_distance(&mask, side);
        for y in 0..CELL {
            for x in 0..CELL {
                let j = 2 * (side * y + x);
                let d = field[j] + field[j + 1] + field[j + side] + field[j + side + 1];
                row[(y * 8 + i) * CELL + x] = (127.5 - d * 2.).round() as u8;
            }
        }
    }
    let mut image = Image::new(
        Extent3d {
            width: (CELL * 8) as u32,
            height: CELL as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        row,
        TextureFormat::R8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

#[derive(Clone, Copy, Debug, ShaderType)]
struct Finish {
    resin: Vec4,
    enamel: Vec4,
    // Fade, clearance, quad width in radii and a shadow-pass flag.
    contact: Vec4,
    // Projected half-diagonals of the octahedron and the cast offset.
    axes_xy: Vec4,
    axis_z_cast: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct Resin {
    #[uniform(0)]
    finish: Finish,
    #[texture(1)]
    #[sampler(2)]
    marks: Handle<Image>,
}

impl Resin {
    pub(super) fn polished(marks: &Handle<Image>, body: Color, ink: Color) -> Self {
        Self {
            finish: Finish {
                resin: body.to_linear().to_vec4(),
                enamel: ink.to_linear().to_vec4(),
                contact: Vec4::ZERO,
                axes_xy: Vec4::ZERO,
                axis_z_cast: Vec4::ZERO,
            },
            marks: marks.clone(),
        }
    }

    pub(super) fn shadow(&self) -> Self {
        let mut mat = self.clone();
        mat.finish.contact.w = 1.;
        mat
    }

    // The projected six tips come in opposite pairs. Put the quad halfway
    // between the ambient and cast shadows, and leave room for the penumbra.
    pub(super) fn ground(&mut self, pose: &Pose, heading: Quat, fade: f32) -> (Vec3, f32) {
        let height = pose.clearance();
        let ray = heading.inverse() * Vec3::new(0.58, 0., 0.67);
        let cast = ray * pose.position.y;
        let [a, b, c] = [Vec3::X, Vec3::Y, Vec3::Z].map(|axis| {
            let v = pose.rotation * axis * (1. - BEVEL);
            (v + ray * v.y).xz()
        });
        let width = 4.8 + height * 1.8;
        self.finish.contact = Vec4::new(fade, height, width, 1.);
        self.finish.axes_xy = Vec4::new(a.x, a.y, b.x, b.y);
        self.finish.axis_z_cast = Vec4::new(c.x, c.y, cast.x, cast.z);
        (cast * 0.5, width)
    }
}

impl Material for Resin {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client_table/upkeep_dice/resin.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        if self.finish.contact.w > 0. {
            AlphaMode::Blend
        } else {
            AlphaMode::Opaque
        }
    }
    fn depth_bias(&self) -> f32 {
        if self.finish.contact.w > 0. {
            crate::table::sort_bias(0.25)
        } else {
            0.
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn font_covers_every_face_and_each_field_has_a_gutter() {
        let font = FontRef::from_index(FONT, 0).unwrap();
        let image = engraving();
        let bytes = image.data.unwrap();
        for (i, face) in Face::ALL.into_iter().enumerate() {
            assert_ne!(font.charmap().map(face.glyph()), 0);
            let mut ink = 0;
            for y in 0..CELL {
                for x in 0..CELL {
                    let v = bytes[(y * 8 + i) * CELL + x];
                    if x == 0 || x == CELL - 1 || y == 0 || y == CELL - 1 {
                        assert!(v < 64);
                    }
                    ink += usize::from(v > 128);
                }
            }
            assert!(ink > 900 && ink < CELL * CELL / 2, "{face:?} {ink}");
        }
    }

    #[test]
    fn validate_shading() {
        crate::cardmat::testing::check_wgsl(
            include_str!("resin.wesl"),
            r"
            struct VertexOutput {
                @location(0) world_position:vec4<f32>,
                @location(1) world_normal:vec3<f32>,
                @location(2) uv:vec2<f32>,
                @location(3) uv_b:vec2<f32>,
            }
            struct Camera { world_position:vec3<f32>, }
            @group(0) @binding(0) var<uniform> view:Camera;
        ",
        );
    }
}
