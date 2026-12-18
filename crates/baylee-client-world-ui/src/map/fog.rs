//! A session-local travel journal for the expanded wilderness. Soft ink
//! dims unexplored ground, never gates, objectives or other players. Only
//! positions confirmed by the realm can clear it.

use baylee_world_protocol::{Character, Point};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};
use uuid::Uuid;

const SIDE: i16 = 112;
const TINT: [u8; 4] = [8, 17, 33, 118];

pub(super) struct Discovery {
    pub(super) texture: Handle<Image>,
    previous: Option<(Uuid, i16, i16)>,
}

impl Discovery {
    fn location(me: &Character) -> (Uuid, i16, i16) {
        let Point { x, z } = me.at;
        let cell = |n: i16| n.div_euclid(10) + SIDE / 2;
        (me.id, cell(x), cell(z))
    }

    pub(super) fn changed(&self, me: &Character) -> bool {
        self.previous != Some(Self::location(me))
    }

    pub(super) fn new(images: &mut Assets<Image>, me: &Character) -> Self {
        let mut image = Image::new_fill(
            Extent3d {
                width: SIDE as u32,
                height: SIDE as u32,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            &TINT,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        );
        image.sampler = ImageSampler::linear();
        let mut result = Self {
            texture: images.add(image),
            previous: None,
        };
        result.reveal(me, images);
        result
    }

    pub(super) fn reveal(&mut self, me: &Character, images: &mut Assets<Image>) {
        // One texel per metre. Standing still must not cause another upload.
        let (_, cx, cz) = Self::location(me);
        let Some(mut image) = images.get_mut(&self.texture) else {
            return;
        };
        let Some(data) = image.data.as_mut() else {
            return;
        };
        if self.previous.is_some_and(|(who, ..)| who != me.id) {
            for rgba in data.as_chunks_mut::<4>().0 {
                *rgba = TINT;
            }
        }
        self.previous = Some((me.id, cx, cz));
        for row in (cz - 19).max(0)..=(cz + 19).min(SIDE - 1) {
            for col in (cx - 19).max(0)..=(cx + 19).min(SIDE - 1) {
                let distance = f32::from(row - cz).hypot(f32::from(col - cx));
                let t = ((distance - 10.) / 9.).clamp(0., 1.);
                let opacity = (f32::from(TINT[3]) * t * t * (3. - 2. * t)) as u8;
                let alpha = &mut data[4 * (row * SIDE + col) as usize + 3];
                *alpha = (*alpha).min(opacity);
            }
        }
    }
}

#[test]
fn exploration_remembers_the_walk_but_does_not_transfer_to_another_hero() {
    let mut hero = crate::tests::snapshot().me;
    hero.zone = baylee_world_protocol::Zone::Frost;
    hero.at = Point { x: -480, z: 480 };
    let mut images = Assets::<Image>::default();
    let mut mask = Discovery::new(&mut images, &hero);
    assert!(!mask.changed(&hero));
    hero.at.x += 1;
    assert!(!mask.changed(&hero));
    let alpha = |images: &Assets<Image>, fog: &Discovery, x: i16, y: i16| {
        let pixels = images.get(&fog.texture).unwrap().data.as_deref().unwrap();
        pixels[4 * (y * SIDE + x) as usize + 3]
    };
    assert_eq!(alpha(&images, &mask, 8, 104), 0);
    assert_eq!(alpha(&images, &mask, 104, 8), TINT[3]);
    assert!((1..TINT[3]).contains(&alpha(&images, &mask, 22, 104)));
    hero.at = Point { x: 480, z: -480 };
    assert!(mask.changed(&hero));
    mask.reveal(&hero, &mut images);
    assert_eq!(alpha(&images, &mask, 8, 104), 0);
    assert_eq!(alpha(&images, &mask, 104, 8), 0);
    hero.id = Uuid::now_v7();
    mask.reveal(&hero, &mut images);
    assert_eq!(alpha(&images, &mask, 8, 104), TINT[3]);
    assert_eq!(alpha(&images, &mask, 104, 8), 0);
}
