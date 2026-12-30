//! The set for Bevy: a mesh out of a [`Skin`], and the one material.

use crate::{
    atlas::{Baked, Sheet},
    look::{Finish, Paint},
    marks::Marks,
    skin::skin,
    throw::Body,
};
use bevy::{
    asset::{RenderAssetUsages, embedded_asset},
    image::ImageSampler,
    mesh::{Indices, PrimitiveTopology},
    pbr::{Material, MaterialPlugin},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat},
    shader::ShaderRef,
};

/// A die of one look and shape, or its shadow. Dice that share both share
/// it; a shadow is each die's own.
#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub struct DiceMaterial {
    /// Everything but the marks.
    #[uniform(0)]
    pub finish: Finish,
    /// The baked sheet the marks are on.
    #[texture(1)]
    #[sampler(2)]
    pub marks: Handle<Image>,
    /// Where a shadow stands among what else is blended on the table.
    pub rung: f32,
}

impl Material for DiceMaterial {
    fn vertex_shader() -> ShaderRef {
        "embedded://baylee_dice/dice.wesl".into()
    }

    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_dice/dice.wesl".into()
    }

    /// A shadow darkens the felt, and under a crystal lights it too, which
    /// premultiplied alpha can say in one drawing.
    fn alpha_mode(&self) -> AlphaMode {
        if self.finish.lies_on_the_felt() {
            AlphaMode::Premultiplied
        } else {
            AlphaMode::Opaque
        }
    }

    fn depth_bias(&self) -> f32 {
        if self.finish.lies_on_the_felt() {
            self.rung
        } else {
            0.0
        }
    }
}

/// Installs the material and ships its shader in the binary.
pub struct DicePlugin;

impl Plugin for DicePlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "dice.wesl");
        app.add_plugins(MaterialPlugin::<DiceMaterial>::default());
    }
}

/// The mesh of `body` with `marks` out of `sheet`, one radius large.
#[must_use]
pub fn mesh(body: &Body, marks: Marks, sheet: Sheet) -> Mesh {
    let skin = skin(body.solid(), marks, body.rounding(), |mark| {
        sheet.cell(mark)
    });
    let each = |of: fn(&crate::skin::Vertex) -> Vec3| -> Vec<Vec3> {
        skin.vertices.iter().map(of).collect()
    };
    let (places, normals) = (each(|v| v.position), each(|v| v.normal));
    let marks: Vec<Vec2> = skin.vertices.iter().map(|v| v.uv).collect();
    let rims: Vec<Vec2> = skin
        .vertices
        .iter()
        .map(|v| Vec2::new(v.edge, v.cell))
        .collect();
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, places)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, marks)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, rims)
    .with_inserted_indices(Indices::U32(skin.triangles))
}

/// The quad a shadow is drawn on, one radius wide, standing upright as
/// Bevy's rectangle does.
#[must_use]
pub fn ground() -> Mesh {
    Mesh::from(Rectangle::new(1.0, 1.0))
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, vec![Vec2::NEG_ONE; 4])
}

/// A baked sheet as a picture for the material.
#[must_use]
pub fn picture(baked: Baked) -> Image {
    let mut image = Image::new(
        Extent3d {
            width: baked.width as u32,
            height: baked.height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        baked.texels,
        TextureFormat::Rg8Unorm,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

impl DiceMaterial {
    /// A die of `body` in `paint`.
    #[must_use]
    pub fn die(paint: &Paint, body: &Body, sheet: Sheet, marks: &Handle<Image>) -> Self {
        Self {
            finish: Finish::die(paint, body, sheet),
            marks: marks.clone(),
            rung: 0.0,
        }
    }

    /// Its shadow, on the rung `rung` of what is blended.
    #[must_use]
    pub fn shadow(&self, rung: f32) -> Self {
        Self {
            finish: self.finish.shadow(),
            marks: self.marks.clone(),
            rung,
        }
    }
}
