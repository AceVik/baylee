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

/// The tones of the art bands' pictures, by their addresses; `None` for one
/// without a colour of its own.
#[derive(Resource, Default)]
pub(in crate::lobby) struct Taken(BTreeMap<String, Option<Tones>>);

/// Takes a picture's tones as it arrives, before its pixels are the graphics
/// card's alone (`crate::pixels`).
pub(in crate::lobby) fn take(
    mut events: MessageReader<AssetEvent<Image>>,
    art: Res<ArtCache>,
    images: Option<Res<Assets<Image>>>,
    mut taken: ResMut<Taken>,
) {
    let Some(images) = images else { return };
    for event in events.read() {
        let AssetEvent::Added { id } = event else {
            continue;
        };
        let Some((url, _)) = art.images.iter().find(|(_, handle)| handle.id() == *id) else {
            continue;
        };
        if let Some(image) = images.get(*id) {
            if taken.0.len() >= super::ART_CACHED {
                taken.0.retain(|url, _| art.images.contains_key(url));
            }
            let tones = sample(image.size(), |x, y| image.get_color_at(x, y).ok());
            taken.0.insert(url.clone(), tones);
        }
    }
}

pub(in crate::lobby) fn paint(
    mut commands: Commands,
    taken: Res<Taken>,
    waiting: Query<(Entity, &Source)>,
) {
    for (entity, source) in &waiting {
        let Some(pair) = taken.0.get(&source.0) else {
            continue;
        };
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
