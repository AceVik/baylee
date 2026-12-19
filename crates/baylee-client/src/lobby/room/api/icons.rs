//! Original seat emblems. All paths are our own drawings on a 24-unit
//! grid. No provider logo, font, download or separate image file.
use super::{super::Kit, Adapter};
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Mark(u16);

pub(super) fn provider(label: &str) -> Mark {
    Mark(match label {
        "OpenAI" => 0,
        "Anthropic" => 1,
        "Gemini" => 2,
        "DeepSeek" => 3,
        "Kimi K3" => 4,
        "Qwen" => 5,
        "Mistral AI" => 6,
        "MiniMax" => 7,
        "Z.ai · GLM" => 8,
        "Sakana AI" => 9,
        "Llama 3.3 70B · Groq" => 10,
        "Grok · xAI" => 11,
        "Nova 2 Lite · AWS" => 12,
        "PLaMo" => 13,
        _ => 18,
    })
}

pub(super) fn protocol(adapter: Adapter) -> Mark {
    Mark(match adapter {
        Adapter::OpenAi => 14,
        Adapter::Anthropic => 15,
        Adapter::Gemini => 16,
        Adapter::Bedrock => 17,
    })
}

struct Drawing {
    ink: [u8; 3],
    paths: &'static [&'static [(u8, u8)]],
}

// Each path is one continuous stroke.
const fn draw(ink: [u8; 3], paths: &'static [&'static [(u8, u8)]]) -> Drawing {
    Drawing { ink, paths }
}

#[rustfmt::skip]
const ART:[Drawing;19]=[
    // A lantern hanging from its loop.
    draw([91,231,185],&[&[(9,6),(9,4),(12,2),(15,4),(15,6)],&[(5,8),(19,8),(17,18),(7,18),(5,8)],&[(9,21),(15,21)],&[(12,12),(12,14)]]),
    // Open codex.
    draw([255,163,109],&[&[(3,5),(8,5),(12,8),(16,5),(21,5),(21,17),(16,17),(12,20),(8,17),(3,17),(3,5)],&[(12,8),(12,20)]]),
    // Twin peaks under two stars.
    draw([136,177,255],&[&[(2,19),(9,8),(16,19),(2,19)],&[(13,14),(17,9),(22,19),(16,19)],&[(14,4),(14,5)],&[(5,5),(5,6)]]),
    // A sounding line descending below the waves.
    draw([94,192,255],&[&[(3,5),(7,7),(12,5),(17,7),(21,5)],&[(12,10),(12,21)],&[(6,15),(12,21),(18,15)]]),
    // Crescent and satellite.
    draw([185,177,255],&[&[(14,3),(8,4),(4,9),(4,15),(8,20),(15,21),(20,17),(14,16),(10,12),(10,8),(14,3)],&[(18,7),(18,11)],&[(16,9),(20,9)]]),
    // Kite with a trailing ribbon.
    draw([217,135,255],&[&[(5,8),(12,3),(19,8),(12,16),(5,8)],&[(12,16),(15,19),(10,22)],&[(9,8),(15,8)]]),
    // Wind over dunes.
    draw([255,190,92],&[&[(3,9),(14,9),(17,6),(15,3),(12,4)],&[(6,13),(19,13),(21,16),(18,19),(16,17)],&[(3,18),(10,18)]]),
    // Alternating pulses.
    draw([255,127,178],&[&[(3,12),(6,12),(9,4),(13,20),(17,9),(19,12),(22,12)]]),
    // Stacked crystal facets.
    draw([135,219,251],&[&[(3,8),(12,3),(21,8),(12,13),(3,8)],&[(3,12),(12,17),(21,12)],&[(3,16),(12,21),(21,16)]]),
    // River fish.
    draw([84,219,225],&[&[(3,12),(8,7),(13,7),(21,16),(21,8),(13,17),(8,17),(3,12)],&[(9,12),(10,12)]]),
    // Llama in profile.
    draw([255,157,72],&[&[(5,21),(7,13),(6,4),(10,8),(13,3),(14,9),(20,12),(19,16),(14,16),(14,21)],&[(12,12),(13,12)]]),
    // Observatory telescope and tripod.
    draw([208,223,248],&[&[(3,12),(18,3),(21,9),(5,15),(3,12)],&[(12,13),(7,21)],&[(12,13),(17,21)],&[(14,6),(16,11)]]),
    // A supernova.
    draw([255,196,93],&[&[(12,2),(15,9),(22,12),(15,15),(12,22),(9,15),(2,12),(9,9),(12,2)],&[(5,5),(6,6)],&[(18,18),(19,19)]]),
    // Sprouting seed.
    draw([151,222,128],&[&[(12,20),(12,12),(16,6),(21,5),(20,11),(16,14),(12,14)],&[(12,17),(6,16),(3,10),(8,10),(12,14)],&[(8,21),(16,21)]]),
    // Four protocol symbols: exchange, sealed letter, branching stream, cornerstone.
    draw([109,227,184],&[&[(3,8),(20,8),(16,4)],&[(21,16),(4,16),(8,20)]]),
    draw([255,166,130],&[&[(3,6),(21,6),(21,18),(3,18),(3,6)],&[(4,7),(12,13),(20,7)]]),
    draw([149,174,255],&[&[(12,21),(12,14),(5,8),(5,4)],&[(12,14),(19,8),(19,4)],&[(12,8),(12,4)]]),
    draw([249,203,121],&[&[(3,8),(12,3),(21,8),(21,16),(12,21),(3,16),(3,8)],&[(3,8),(12,13),(21,8)],&[(12,13),(12,21)]]),
    // Custom endpoint: terminal.
    draw([192,214,238],&[&[(4,6),(10,12),(4,18)],&[(12,18),(20,18)]]),
];

const SCALE: u16 = 3;
const SIZE: u16 = 24 * SCALE;

fn bounds(x: u8, y: u8) -> std::ops::Range<u16> {
    (u16::from(x.min(y)) * SCALE).saturating_sub(4)..(u16::from(x.max(y)) * SCALE + 4).min(SIZE)
}

fn paint(pixels: &mut [u8], art: &Drawing) {
    // Visit only each stroke's bounds. Alpha ramps over one texture pixel.
    for path in art.paths {
        for pair in path.windows(2) {
            let [(x0, y0), (x1, y1)] = [pair[0], pair[1]];
            let a = vec2(f32::from(x0), f32::from(y0)) * f32::from(SCALE);
            let delta = vec2(f32::from(x1), f32::from(y1)) * f32::from(SCALE) - a;
            let inverse = delta.length_squared().recip();
            for row in bounds(y0, y1) {
                for col in bounds(x0, x1) {
                    let p = vec2(f32::from(col) + 0.5, f32::from(row) + 0.5) - a;
                    let residual = p - delta * (p.dot(delta) * inverse).clamp(0., 1.);
                    let alpha = ((3.55 - residual.length()).clamp(0., 1.) * 255.) as u8;
                    let i = usize::from(row * SIZE + col) * 4;
                    if alpha > pixels[i + 3] {
                        let shine = (1. - f32::from(row) / f32::from(SIZE)) * 0.56;
                        let rgb = art.ink.map(|c| c + ((255. - f32::from(c)) * shine) as u8);
                        pixels[i..i + 3].copy_from_slice(&rgb);
                        pixels[i + 3] = alpha;
                    }
                }
            }
        }
    }
}

fn atlas() -> Image {
    let stride = usize::from(SIZE * SIZE) * 4;
    let mut pixels = vec![0; stride * ART.len()];
    for (row, art) in pixels.chunks_exact_mut(stride).zip(&ART) {
        paint(row, art);
    }
    let mut image = Image::new(
        Extent3d {
            width: u32::from(SIZE),
            height: u32::from(SIZE) * ART.len() as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    );
    image.sampler = ImageSampler::linear();
    image
}

#[derive(Resource)]
struct Emblems(Handle<Image>);

pub(super) fn badge(c: &mut Commands, kit: Kit, mark: Mark) -> Entity {
    let [red, green, blue] = ART[usize::from(mark.0)].ink;
    let ink = Color::srgb_u8(red, green, blue);
    let id = c
        .spawn((
            Node {
                width: kit.m.px(26.),
                height: kit.m.px(26.),
                border_radius: BorderRadius::all(kit.m.px(7.)),
                flex_shrink: 0.,
                ..default()
            },
            BackgroundColor(ink.with_alpha(0.10)),
            Pickable::IGNORE,
        ))
        .id();
    c.queue(move |world: &mut World| {
        if !world.contains_resource::<Emblems>() {
            let Some(mut images) = world.get_resource_mut::<Assets<Image>>() else {
                return;
            };
            let image = images.add(atlas());
            world.insert_resource(Emblems(image));
        }
        let image = world.resource::<Emblems>().0.clone();
        let y = f32::from(mark.0 * SIZE);
        let side = f32::from(SIZE);
        world.entity_mut(id).insert(ImageNode {
            image,
            rect: Some(Rect::new(0., y, side, y + side)),
            ..default()
        });
    });
    id
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn every_provider_and_protocol_has_distinct_readable_art() {
        let ids = super::super::PRESETS
            .iter()
            .map(|p| provider(p.0))
            .chain(super::super::ADAPTERS.map(protocol))
            .chain([provider("")]);
        let mut masks = std::collections::BTreeSet::new();
        for mark in ids {
            let mut rgba = vec![0; usize::from(SIZE * SIZE) * 4];
            paint(&mut rgba, &ART[usize::from(mark.0)]);
            let mask: Vec<_> = rgba.as_chunks::<4>().0.iter().map(|p| p[3] > 128).collect();
            assert!(mask.iter().filter(|&&p| p).count() > 350);
            assert!(masks.insert(mask));
        }
        assert_eq!(masks.len(), ART.len());
    }
}
