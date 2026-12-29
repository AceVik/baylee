//! Letters nobody reads any more are given back.
//!
//! Bevy draws every letter once for each size it is shown in, into a picture of 512 pixels square
//! for that font and size, and keeps both the picture and its pixels for good: the pixels
//! because the next letter is drawn beside them. An evening through the lobby and a table filled
//! more than a hundred such pictures, a megabyte each on both sides, most of them for lines that
//! had long gone. A picture no line points into is dropped here, and a line that comes back has
//! its letters drawn again.

use std::collections::HashSet;
use std::time::Duration;

use bevy::prelude::*;
use bevy::text::{FontAtlasKey, FontAtlasSet, TextLayoutInfo};
use bevy::time::common_conditions::on_real_timer;

/// How often the lines are looked through. What is unread twice in a row goes, so that a line
/// taken down and set up again at once costs nothing.
const EVERY: Duration = Duration::from_secs(4);

pub(super) fn install(app: &mut App) {
    // Before anything is laid out in this frame: what the last one showed is all there is.
    app.add_systems(First, forget.run_if(on_real_timer(EVERY)));
}

fn forget(
    mut fonts: ResMut<FontAtlasSet>,
    lines: Query<&TextLayoutInfo>,
    mut unread: Local<HashSet<FontAtlasKey>>,
) {
    let read: HashSet<AssetId<Image>> = lines
        .iter()
        .flat_map(|line| &line.glyphs)
        .map(|glyph| glyph.atlas_info.texture)
        .collect();
    let now: HashSet<FontAtlasKey> = fonts
        .iter()
        .filter(|(_, pictures)| pictures.iter().all(|p| !read.contains(&p.texture.id())))
        .map(|(key, _)| *key)
        .collect();
    for key in now.intersection(&unread) {
        fonts.remove(key);
    }
    *unread = now;
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::RunSystemOnce;
    use bevy::text::{
        FontAtlas, FontHinting, FontSmoothing, GlyphAtlasInfo, PositionedGlyph, TextLayoutInfo,
    };

    fn key(size: f32) -> FontAtlasKey {
        FontAtlasKey {
            id: 1,
            index: 0,
            font_size_bits: size.to_bits(),
            variations_hash: 0,
            hinting: FontHinting::default(),
            font_smoothing: FontSmoothing::AntiAliased,
        }
    }

    /// A line with one letter in `texture`.
    fn line(texture: AssetId<Image>) -> TextLayoutInfo {
        let glyph = PositionedGlyph {
            position: Vec2::ZERO,
            atlas_info: GlyphAtlasInfo {
                texture,
                rect: Rect::new(0.0, 0.0, 8.0, 8.0),
                offset: Vec2::ZERO,
                is_alpha_mask: true,
            },
            section_index: 0,
            line_index: 0,
        };
        TextLayoutInfo {
            glyphs: vec![glyph],
            ..default()
        }
    }

    #[test]
    fn a_size_no_line_shows_goes_and_one_that_is_read_stays() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, AssetPlugin::default()))
            .init_asset::<Image>()
            .init_resource::<FontAtlasSet>();
        let forget = app.world_mut().register_system(forget);
        let mut pictures = Vec::new();
        for size in [14.0, 20.0] {
            let mut images = app.world_mut().resource_mut::<Assets<Image>>();
            let picture =
                FontAtlas::new(&mut images, UVec2::splat(512), FontSmoothing::AntiAliased);
            pictures.push(picture.texture.id());
            let mut fonts = app.world_mut().resource_mut::<FontAtlasSet>();
            fonts.insert(key(size), vec![picture]);
        }
        let shown = app.world_mut().spawn(line(pictures[0])).id();
        let kept = |app: &mut App| {
            app.world_mut().run_system(forget).unwrap();
            app.update();
            let images = app.world().resource::<Assets<Image>>();
            [0, 1].map(|n| images.get(pictures[n]).is_some())
        };
        assert_eq!(kept(&mut app), [true, true], "one look is not enough");
        assert_eq!(kept(&mut app), [true, false]);

        // The line goes, and comes back before the second look.
        app.world_mut().despawn(shown);
        assert_eq!(kept(&mut app), [true, false]);
        let again = app.world_mut().spawn(line(pictures[0])).id();
        assert_eq!(kept(&mut app), [true, false]);
        app.world_mut().despawn(again);
        assert_eq!(kept(&mut app), [true, false]);
        assert_eq!(kept(&mut app), [false, false]);
        let fonts = app
            .world_mut()
            .run_system_once(|f: Res<FontAtlasSet>| f.len());
        assert_eq!(fonts.unwrap(), 0);
    }
}
