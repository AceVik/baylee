//! The portrait stage owns both sheets for a visit. Changing ancestry only
//! selects another cell and retints the reflected light and the drifting motes.

use baylee_world_client_core::WorldClient;
use baylee_world_protocol::People;
use bevy::{
    asset::RenderAssetUsages,
    image::{CompressedImageFormats, ImageSampler, ImageType},
    light::NotShadowCaster,
    math::Affine2,
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
};

use super::{Drift, Painter, Patch, Scatter};
use crate::{WorldCamera, camera::PortraitRim};

const SHEETS: [&[u8]; 2] = [
    include_bytes!("../../../baylee-client/assets/world/homelands-a.png"),
    include_bytes!("../../../baylee-client/assets/world/homelands-b.png"),
];

#[derive(Component)]
pub(crate) struct Backdrop {
    sheets: [Option<Handle<Image>>; 2],
    dust: Handle<StandardMaterial>,
    visible: Option<People>,
}

/// Each row follows the original art, independently of protocol or UI order.
fn homeland(people: People) -> (usize, Affine2, Color) {
    let (sheet, x, y, colour) = match people {
        People::Human => (0, 0., 0., Color::srgb_u8(255, 215, 164)),
        People::Elf => (0, 1., 0., Color::srgb_u8(151, 255, 198)),
        People::Dwarf => (0, 0., 1., Color::srgb_u8(255, 145, 66)),
        People::Catfolk => (0, 1., 1., Color::srgb_u8(255, 239, 177)),
        People::Riverfolk => (1, 0., 0., Color::srgb_u8(97, 209, 255)),
        People::Vampire => (1, 1., 0., Color::srgb_u8(255, 107, 139)),
        People::Foxfolk => (1, 0., 1., Color::srgb_u8(255, 160, 97)),
        People::Stoneborn => (1, 1., 1., Color::srgb_u8(183, 142, 255)),
    };
    // Keep the linear sampler clear of both the adjoining art and the seam.
    let inset = Vec2::splat(0.005);
    let uv = Affine2::from_scale_angle_translation(
        Vec2::splat(0.5) - 2. * inset,
        0.,
        Vec2::new(x, y) * 0.5 + inset,
    );
    (sheet, uv, colour)
}

fn decode(bytes: &[u8]) -> Option<Image> {
    match Image::from_buffer(
        bytes,
        ImageType::Extension("png"),
        CompressedImageFormats::NONE,
        true,
        ImageSampler::linear(),
        RenderAssetUsages::RENDER_WORLD,
    ) {
        Ok(image) => Some(image),
        Err(error) => {
            error!("Cannot open the Adventure homeland, using twilight: {error}");
            None
        }
    }
}

/// Keep the entire skyline and ground in frame, even on ultrawide displays.
/// Only the outer edges of the painting stretch into the shaded side panels.
/// Positions are in units of viewport height. Tints are linear.
fn panorama() -> Mesh {
    // Horizontal position, texture coordinate and exposure.
    let columns: [(f32, f32, f32); 11] = [
        (-2.5, 0., 0.01),
        (-0.89, 0.023, 0.08),
        (-0.54, 0.061, 0.28),
        (-0.37, 0.13, 0.59),
        (-0.18, 0.32, 0.62),
        (0., 0.5, 0.41),
        (0.18, 0.68, 0.62),
        (0.37, 0.87, 0.59),
        (0.54, 0.939, 0.28),
        (0.89, 0.977, 0.08),
        (2.5, 1., 0.01),
    ];
    let rows: [(f32, f32); 5] = [(0., 0.42), (0.23, 1.), (0.59, 1.), (0.8, 0.28), (1., 0.04)];
    let mut positions = Vec::new();
    let mut colours = Vec::new();
    let mut uv = Vec::new();
    let mut indices = Vec::new();
    let stride = columns.len() as u32;
    for (v, vertical) in rows {
        for (x, u, horizontal) in columns {
            let i = positions.len() as u32;
            positions.push([x, 0.5 - v, 0.]);
            uv.push([u, v]);
            let tint = horizontal * vertical;
            colours.push([tint, tint, tint, 1.]);
            if i >= stride && !i.is_multiple_of(stride) {
                let top = i - stride;
                indices.extend([top - 1, i - 1, i, i, top, top - 1]);
            }
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::RENDER_WORLD,
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![Vec3::Z.to_array(); positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_indices(Indices::U32(indices))
}

/// Separate layers catch the light behind the silhouette. The standard
/// scene drift system freezes all four when reduced motion is requested.
fn motes(draw: &mut Painter) -> Handle<StandardMaterial> {
    let dust = draw.materials.add(StandardMaterial {
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..super::matte()
    });
    let mut seed = Scatter(0x0062_8f3b);
    for (depth, size, speed, sway) in [
        (-2.7, 0.006, 0.39, 0.12),
        (-2.1, 0.009, 0.60, -0.07),
        (-1.6, 0.012, 0.84, 0.10),
        (-0.9, 0.016, 0.47, -0.11),
    ] {
        let mut flecks = Patch::default();
        for _ in 0..24 {
            let p = Vec3::new(seed.range(-1.68, 1.68), seed.range(-0.2, 2.38), depth);
            let r = size * seed.range(0.43, 1.1);
            let x = Vec3::X * r;
            let y = Vec3::Y * r * seed.range(1.0, 1.8);
            let core = [2., 2., 2., 0.92];
            let edge = [0.3, 0.3, 0.3, 0.];
            let rim = [x, y, -x, -y, x];
            for points in rim.windows(2) {
                flecks.tri_coloured(p, p + points[0], p + points[1], [core, edge, edge]);
            }
        }
        let mesh = draw.meshes.add(flecks.mesh());
        let id = draw.prop(mesh, dust.clone(), Transform::IDENTITY);
        draw.commands.entity(id).insert((
            NotShadowCaster,
            Drift {
                speed,
                swing: Vec3::new(sway, 0.18, 0.04),
                spin: 0.,
                origin: Vec3::ZERO,
            },
        ));
    }
    dust
}

pub(super) fn mount(draw: &mut Painter, images: &mut Assets<Image>) {
    let sheets = SHEETS.map(|bytes| decode(bytes).map(|view| images.add(view)));
    let dust = motes(draw);
    let surface = draw.meshes.add(panorama());
    let paint = draw.materials.add(StandardMaterial {
        unlit: true,
        ..default()
    });
    let id = draw.prop(surface, paint, Transform::IDENTITY);
    draw.commands.entity(id).insert((
        Name::new("Adventure · homeland"),
        NotShadowCaster,
        Backdrop {
            sheets,
            dust,
            visible: None,
        },
    ));
}

type StageBackdrop<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Transform,
        &'static MeshMaterial3d<StandardMaterial>,
        &'static mut Backdrop,
    ),
    Without<WorldCamera>,
>;

pub(crate) fn frame_portrait(
    client: Option<Res<WorldClient>>,
    camera: Query<(&Transform, &Projection), With<WorldCamera>>,
    mut background: StageBackdrop,
    mut lights: Query<&mut DirectionalLight, With<PortraitRim>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let (Some(client), Ok((camera, projection)), Ok((mut pose, paint, mut stage))) =
        (client, camera.single(), background.single_mut())
    else {
        return;
    };
    let Projection::Orthographic(ortho) = projection else {
        return;
    };
    pose.set_if_neq(Transform {
        translation: camera.translation + camera.forward() * 26.,
        rotation: camera.rotation,
        scale: Vec3::splat(ortho.scale * 1.002),
    });

    let people = client.appearance.people;
    if stage.visible == Some(people) {
        return;
    }
    let (sheet, uv, light) = homeland(people);
    if let Some(mut material) = materials.get_mut(&paint.0) {
        material.base_color_texture.clone_from(&stage.sheets[sheet]);
        material.uv_transform = uv;
        material.base_color = if material.base_color_texture.is_some() {
            Color::WHITE
        } else {
            Color::srgb_u8(44, 64, 83)
        };
    }
    if let Some(mut dust) = materials.get_mut(&stage.dust) {
        dust.base_color = light;
    }
    for mut rim in &mut lights {
        rim.color = light;
    }
    stage.visible = Some(people);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_homeland_owns_one_inset_cell() {
        let mut occupied = [[false; 4]; 2];
        for people in People::ALL {
            let (sheet, uv, _) = homeland(people);
            let first = uv.transform_point2(Vec2::ZERO);
            let last = uv.transform_point2(Vec2::ONE);
            let cell = (first * 2.).floor();
            assert!(first.cmpgt(cell * 0.5).all());
            assert!(last.cmplt((cell + Vec2::ONE) * 0.5).all());
            assert!((last - first).cmpgt(Vec2::splat(0.48)).all());
            occupied[sheet][cell.y as usize * 2 + cell.x as usize] = true;
        }
        assert_eq!(occupied, [[true; 4]; 2]);
    }

    #[test]
    fn cycling_through_lineages_changes_light_and_image_in_place() {
        let mut app = App::new();
        app.init_resource::<WorldClient>()
            .add_systems(Update, frame_portrait);
        let world = app.world_mut();
        let root = world.spawn_empty().id();
        let rim = world.spawn((PortraitRim, DirectionalLight::default())).id();
        let mut materials = Assets::<StandardMaterial>::default();
        let mut images = Assets::<Image>::default();
        let mut meshes = Assets::<Mesh>::default();
        mount(
            &mut Painter::new(&mut world.commands(), root, &mut meshes, &mut materials),
            &mut images,
        );
        assert_eq!(images.len(), 2);
        for (_, image) in images.iter() {
            assert_eq!(image.width(), image.height());
            assert!(image.width() >= 1024);
        }
        world.flush();
        let (stage, material) = world
            .query::<(&Backdrop, &MeshMaterial3d<StandardMaterial>)>()
            .single(world)
            .unwrap();
        let sheets = stage.sheets.clone();
        let handle = material.0.clone();
        let initial_count = materials.len();
        world.insert_resource(materials);
        world.spawn((
            WorldCamera,
            Transform::IDENTITY,
            Projection::from(OrthographicProjection::default_3d()),
        ));
        for people in People::ALL.into_iter().chain(People::PLAYABLE) {
            app.world_mut()
                .resource_mut::<WorldClient>()
                .appearance
                .people = people;
            app.update();
            let world = app.world();
            let (sheet, uv, tint) = homeland(people);
            let materials = world.resource::<Assets<StandardMaterial>>();
            assert_eq!(materials.len(), initial_count);
            let selected = materials.get(&handle).unwrap();
            assert_eq!(selected.base_color_texture, sheets[sheet]);
            assert_eq!(selected.uv_transform, uv);
            assert_eq!(world.get::<DirectionalLight>(rim).unwrap().color, tint);
        }
    }
}
