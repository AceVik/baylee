//! Offline plates only. No account can select these drawings.
use super::{Entry, Lang, P};
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

const FIRST: u32 = 0x00ff_fffd;

pub(super) fn rows(lang: Lang) -> Vec<Entry> {
    let names = P::FaceNames.text(lang);
    let english = P::FaceNames.text(Lang::En);
    [55, 42, 52]
        .into_iter()
        .zip(FIRST..)
        .map(|(i, id)| Entry {
            id,
            pack: P::LinkStickers.text(lang).to_owned(),
            cover: id == FIRST,
            word: names.split('|').nth(i).unwrap_or_default().to_owned(),
            tags: english.split('|').nth(i).unwrap_or_default().to_owned(),
        })
        .collect()
}

fn pixel(i: u32, x: f32, y: f32, blink: bool) -> [u8; 4] {
    let r = x.hypot(y);
    let angle = y.atan2(x);
    let (inside, fill) = match i {
        0 => (
            r < 42. + (angle * 5. - 1.5).cos() * 11.,
            [255, 195, 65, 255],
        ),
        1 => (
            r < 41. || (y < 0. && y > -49. && (x.abs() - 27.).abs() < (49. + y) * 0.45),
            [243, 117, 64, 255],
        ),
        _ => (
            r < 43. && y < 20.
                || (x.abs() < 7. && y < 38. && y > 10.)
                || (x.abs() < 25. && y > 36. && y < 44.),
            [89, 212, 190, 255],
        ),
    };
    if !inside {
        return [0; 4];
    }
    let eye =
        ((x.abs() - 14.) / 4.).powi(2) + ((y + 6.) / if blink { 1.5 } else { 6. }).powi(2) < 1.;
    if eye || (x.abs() < 10. && (y - 13. + x * x * 0.05).abs() < 2.) {
        [54, 33, 48, 255]
    } else if (x.abs() - 22.).hypot(y - 4.) < 4. {
        [254, 143, 141, 255]
    } else if (x + 9.).hypot(y + 24.) < 4. {
        [255, 239, 180, 255]
    } else {
        fill
    }
}

pub(super) fn draw(id: u32, motion: bool) -> Option<Vec<Image>> {
    let i = id.checked_sub(FIRST).filter(|i| *i < 3)?;
    let count = if motion && i != 1 { 24 } else { 1 };
    let mut frames = Vec::new();
    for frame in 0_u16..count {
        let lift = 4. * (f32::from(frame) * std::f32::consts::TAU / 24.).sin();
        let mut bytes = Vec::with_capacity(128 * 128 * 4);
        for y in -64_i16..64 {
            for x in -64_i16..64 {
                bytes.extend_from_slice(&pixel(
                    i,
                    f32::from(x),
                    f32::from(y) + lift,
                    (11..=13).contains(&frame),
                ));
            }
        }
        frames.push(Image::new(
            Extent3d {
                width: 128,
                height: 128,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            bytes,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::RENDER_WORLD,
        ));
    }
    Some(frames)
}
