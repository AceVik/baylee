//! The sky behind the table at the hours it is judged by. Drawn whole: in a
//! duel the table hides all but its corners and what shows through the
//! hand's glass.

use baylee_client_core::sky::{SkyMode, palette, phase};
use baylee_client_core::tilenoise::{LEVELS, SIDE, texel, with_levels};

use super::{Blend, Picture, Scene};

fn noise() -> Picture {
    let texels = (0..SIDE)
        .flat_map(|y| (0..SIDE).flat_map(move |x| texel(x, y)))
        .collect();
    Picture::Numbers {
        size: [SIDE as u32; 2],
        format: wgpu::TextureFormat::Rgba8Unorm,
        levels: LEVELS,
        repeats: true,
        bytes: with_levels(texels),
    }
}

/// The sky at `hour`, with the uniforms `SkyParams::of` writes.
fn at(name: &'static str, hour: f32, noise: &Picture) -> Scene {
    let phase = phase(SkyMode::Auto, hour);
    let colours = palette(phase);
    let with = |rgb: [f32; 3], w: f32| [rgb[0], rgb[1], rgb[2], w];
    let place = |at: [f32; 2], strength: f32, w: f32| [at[0], at[1], strength, w];
    let (budget, motion, detail) = (0.5, 1.0, 0.0);
    Scene::new(name, "baylee_client_table/shaders/sky.wesl", [3840, 2160])
        .blend(Blend::Opaque)
        .with("params.zenith", &with(colours.zenith, colours.stars))
        .with("params.middle", &with(colours.middle, phase.day))
        .with("params.horizon", &with(colours.horizon, colours.cover))
        .with("params.lit", &with(colours.lit, budget))
        .with("params.shade", &with(colours.shade, motion))
        .with("params.glow", &with(colours.glow, colours.glow_strength))
        .with("params.hills", &with(colours.hills, detail))
        .with(
            "params.sun",
            &place(colours.sun, colours.sun_strength, colours.from_below),
        )
        .with(
            "params.moon",
            &place(colours.moon, colours.moon_strength, colours.mist),
        )
        .with("params.glass", &[1080.0, 0.0, 0.0, 0.0])
        .picture("tile", noise.clone())
}

pub(super) fn scenes() -> Vec<Scene> {
    let noise = noise();
    [
        ("sky-morning", 6.6),
        ("sky-noon", 12.0),
        ("sky-evening", 19.2),
        ("sky-blue-hour", 20.1),
        ("sky-night", 0.0),
    ]
    .map(|(name, hour)| at(name, hour, &noise))
    .into()
}
