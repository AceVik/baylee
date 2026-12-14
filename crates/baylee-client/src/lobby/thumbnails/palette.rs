//! The colours of the lead's actual printing, sampled from its decoded
//! thumbnail. The illustration itself remains untouched and fully visible.
use super::ArtCache;
use crate::lobby::parts;
use baylee_client_core::lobby::shelf::DeckArt;
use bevy::prelude::*;
use std::collections::BTreeMap;

#[derive(Component)]
pub(in crate::lobby) struct Source(String);

pub(in crate::lobby) fn request(c: &mut Commands, band: Entity, art: Option<&DeckArt>) {
    if let Some(art) = art {
        c.entity(band).insert(Source(art.url.clone()));
    }
}

#[derive(Clone, Copy)]
pub(in crate::lobby) struct Tones(Color, Color);

/// Colourful midtones should outweigh paper white and black borders.
/// A fixed 12 × 8 grid bounds work even for a high-resolution source.
fn sample(size: UVec2, read: impl Fn(u32, u32) -> Option<Color>) -> Option<Tones> {
    if size.min_element() == 0 {
        return None;
    }
    let mut halves = [Vec4::ZERO; 2];
    for row in 0..8 {
        for col in 0..12 {
            let x = size.x * (2 * col + 1) / 24;
            let y = size.y * (2 * row + 1) / 16;
            let color = read(x, y)?.to_srgba();
            let rgb = Vec3::new(color.red, color.green, color.blue);
            let chroma = rgb.max_element() - rgb.min_element();
            let weight = color.alpha * (0.08 + chroma);
            halves[usize::from(col >= 6)] += rgb.extend(1.0) * weight;
        }
    }
    let tone = |sum: Vec4| {
        (sum.w > 0.0).then(|| Color::srgb_from_array((sum.truncate() / sum.w).to_array()))
    };
    Some(Tones(tone(halves[0])?, tone(halves[1])?))
}

pub(in crate::lobby) fn paint(
    mut commands: Commands,
    art: Res<ArtCache>,
    images: Option<Res<Assets<Image>>>,
    mut tones: Local<BTreeMap<String, Option<Tones>>>,
    waiting: Query<(Entity, &Source)>,
) {
    if waiting.is_empty() {
        return;
    }
    let Some(images) = images else { return };
    if tones.len() >= super::ART_CACHED {
        tones.retain(|url, _| art.images.contains_key(url));
    }
    for (entity, source) in &waiting {
        let Some(image) = art.images.get(&source.0).and_then(|h| images.get(h)) else {
            continue;
        };
        let pair = tones
            .entry(source.0.clone())
            .or_insert_with(|| sample(image.size(), |x, y| image.get_color_at(x, y).ok()));
        if let Some(Tones(left, right)) = *pair {
            let shade = LinearGradient::to_right(vec![
                parts::tinted(left, 0.20).into(),
                parts::tinted(right, 0.14).into(),
            ]);
            commands
                .entity(entity)
                .try_insert(BackgroundGradient::from(shade));
        }
        commands.entity(entity).try_remove::<Source>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn palette_preserves_orientation_and_ignores_blank_artwork() {
        let size = UVec2::new(626, 457);
        let Tones(left, right) = sample(size, |x, _| {
            Some(if x < 313 {
                Color::srgb(0.9, 0.1, 0.1)
            } else {
                Color::srgb(0.1, 0.2, 0.9)
            })
        })
        .unwrap();
        assert!(left.to_srgba().red > 0.85);
        assert!(right.to_srgba().blue > 0.85);
        assert!(sample(size, |_, _| Some(Color::NONE)).is_none());
        assert!(sample(size, |_, _| None).is_none());
    }
}
