//! What the letters keep in memory.
//!
//! Bevy draws every letter once for each size it is shown in, into a picture of 512 pixels square
//! for that font and size, and keeps the picture for good, with its pixels in the client's memory
//! because the next letter is drawn beside the others there. That is a megabyte on each side for
//! every font and size: more than a hundred of them after a lobby and a table, most of them for
//! lines that had long gone.
//!
//! So one whose letters have not changed for a while gives its pixels away and stays on the
//! graphics card. A letter that comes later finds no room in it and gets a second picture, which
//! keeps its pixels: a font and size never has more than that one on both sides.
//!
//! A picture no line points into stays for a minute and is then dropped, and a line that comes
//! back later has its letters drawn again. It is not dropped at once: a page of the lobby has two
//! or three dozen sizes, and to make their pictures anew on every way back to it cost the frame it
//! came up in 50 milliseconds.

use std::collections::{HashMap, HashSet};
use std::time::Duration;

use bevy::prelude::*;
use bevy::text::{FontAtlas, FontAtlasKey, FontAtlasSet, TextLayoutInfo};
use bevy::time::common_conditions::on_real_timer;

/// How often the lines are looked through.
const EVERY: Duration = Duration::from_secs(1);

/// At how many looks in a row without a line that points into it a picture goes.
const KEPT: u8 = 60;

/// How many pictures may wait like that at once. Of more, those that have waited longest go.
const SPARE: usize = 48;

/// After how many looks without a new letter a picture gives its pixels away.
const SETTLED: u8 = 3;

/// A line whose letters' pixels are read by the client itself. They stay while it stands.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct ReadsLetters;

/// What the last look found of one font and size.
#[derive(Default)]
struct Seen {
    unread: u8,
    letters: usize,
    still: u8,
}

pub(super) fn install(app: &mut App) {
    // Before anything is laid out in this frame: what the last one showed is all there is.
    app.add_systems(First, tidy.run_if(on_real_timer(EVERY)));
}

fn tidy(
    mut fonts: ResMut<FontAtlasSet>,
    mut images: ResMut<Assets<Image>>,
    mut lines: Query<(&TextLayoutInfo, Has<ReadsLetters>, Option<&mut Text>)>,
    mut seen: Local<HashMap<FontAtlasKey, Seen>>,
    // No longer drawn into, but lines still point into them.
    mut retired: Local<Vec<Handle<Image>>>,
) {
    // The pictures lines point into, and whether somebody wants the pixels.
    let mut read: HashMap<AssetId<Image>, bool> = HashMap::new();
    for (line, wants, _) in &lines {
        for glyph in &line.glyphs {
            *read.entry(glyph.atlas_info.texture).or_default() |= wants;
        }
    }
    retired.retain(|picture| read.contains_key(&picture.id()));
    // Untracked: to say a picture changed would send it to the renderer again.
    let images = images.bypass_change_detection();
    let mut again = HashSet::new();
    let mut spare = Vec::new();
    fonts.retain(|key, pictures| {
        let seen = seen.entry(*key).or_default();
        let wanted: Vec<bool> = pictures
            .iter()
            .filter_map(|picture| read.get(&picture.texture.id()).copied())
            .collect();
        if wanted.is_empty() {
            seen.unread += 1;
            if seen.unread >= KEPT {
                return false;
            }
            spare.push((seen.unread, *key, pictures.len()));
        } else {
            seen.unread = 0;
        }
        if wanted.contains(&true) {
            let whole = |picture: &FontAtlas| {
                let image = images.get(&picture.texture);
                image.is_some_and(|image| image.data.is_some())
            };
            if pictures.iter().all(whole) {
                return true;
            }
            // Settled before that line came. It is laid out once more, with new letters.
            again.extend(pictures.iter().map(|picture| picture.texture.id()));
            retired.extend(pictures.drain(..).map(|picture| picture.texture));
            return false;
        }
        let letters = pictures.iter().map(|p| p.glyph_to_atlas_index.len()).sum();
        if std::mem::replace(&mut seen.letters, letters) != letters {
            seen.still = 0;
            return true;
        }
        seen.still = seen.still.saturating_add(1);
        if seen.still >= SETTLED {
            let settled = pictures.len().max(2) - 1;
            for picture in &pictures[..settled] {
                if let Some(image) = images.get_mut_untracked(&picture.texture) {
                    // The renderer keeps what it has for an image that comes
                    // back without pixels; `a_picture_without_its_pixels_…`
                    // below notices when an upgrade of bevy changes that.
                    image.data = None;
                }
            }
        }
        true
    });
    spare.sort_unstable_by_key(|(unread, ..)| *unread);
    let mut room = SPARE;
    for (_, key, pictures) in spare {
        room = room.checked_sub(pictures).unwrap_or_else(|| {
            fonts.remove(&key);
            0
        });
    }
    seen.retain(|key, _| fonts.contains_key(key));
    if again.is_empty() {
        return;
    }
    for (line, wants, text) in &mut lines {
        let mut its = line.glyphs.iter().map(|glyph| glyph.atlas_info.texture);
        if wants
            && its.any(|picture| again.contains(&picture))
            && let Some(mut text) = text
        {
            text.set_changed();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::ecs::system::SystemId;
    use bevy::text::{FontHinting, FontSmoothing, GlyphAtlasInfo, GlyphCacheKey, PositionedGlyph};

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

    struct Table {
        app: App,
        tidy: SystemId,
    }

    impl Table {
        fn new() -> Self {
            let mut app = App::new();
            app.add_plugins((MinimalPlugins, AssetPlugin::default()))
                .init_asset::<Image>()
                .init_resource::<FontAtlasSet>();
            Self::of(app)
        }

        fn of(mut app: App) -> Self {
            let tidy = app.world_mut().register_system(tidy);
            Self { app, tidy }
        }

        /// Another picture for the letters of this size, with `letters` in it.
        fn picture(&mut self, size: f32, letters: u16) -> AssetId<Image> {
            let world = self.app.world_mut();
            let mut images = world.resource_mut::<Assets<Image>>();
            let picture =
                FontAtlas::new(&mut images, UVec2::splat(512), FontSmoothing::AntiAliased);
            let id = picture.texture.id();
            let mut fonts = world.resource_mut::<FontAtlasSet>();
            fonts.entry(key(size)).or_default().push(picture);
            for letter in 0..letters {
                assert!(self.draw(size, letter));
            }
            id
        }

        /// Draws a letter into the last picture of this size, if it has room.
        fn draw(&mut self, size: f32, letter: u16) -> bool {
            let world = self.app.world_mut();
            world.resource_scope(|world, mut fonts: Mut<FontAtlasSet>| {
                let mut images = world.resource_mut::<Assets<Image>>();
                let mut glyph = Image::default();
                glyph.resize(bevy::render::render_resource::Extent3d {
                    width: 8,
                    height: 8,
                    depth_or_array_layers: 1,
                });
                let pictures = fonts.get_mut(&key(size)).unwrap();
                let letter = GlyphCacheKey { glyph_id: letter };
                let last = pictures.last_mut().unwrap();
                last.add_glyph(&mut images, letter, &glyph, Vec2::ZERO, true)
                    .is_ok()
            })
        }

        fn look(&mut self, times: usize) {
            for _ in 0..times {
                self.app.world_mut().run_system(self.tidy).unwrap();
                self.app.update();
            }
        }

        /// Whether the picture is there, and whether its pixels are.
        fn has(&self, picture: AssetId<Image>) -> (bool, bool) {
            let image = self.app.world().resource::<Assets<Image>>().get(picture);
            (image.is_some(), image.is_some_and(|i| i.data.is_some()))
        }
    }

    #[test]
    fn a_size_no_line_shows_goes_and_one_that_is_read_stays() {
        let mut table = Table::new();
        let [read, unread] = [14.0, 20.0].map(|size| table.picture(size, 1));
        let shown = table.app.world_mut().spawn(line(read)).id();
        let almost = usize::from(KEPT) - 1;
        table.look(almost);
        assert_eq!(table.has(unread), (true, false), "it waits without pixels");
        table.look(1);
        assert_eq!([read, unread].map(|p| table.has(p).0), [true, false]);

        // The line goes, and comes back just in time.
        table.app.world_mut().despawn(shown);
        table.look(almost);
        let again = table.app.world_mut().spawn(line(read)).id();
        table.look(1);
        table.app.world_mut().despawn(again);
        table.look(almost);
        assert!(table.has(read).0);
        table.look(1);
        assert!(!table.has(read).0);
        assert!(table.app.world().resource::<FontAtlasSet>().is_empty());
    }

    #[test]
    fn of_too_many_that_wait_the_oldest_go() {
        let mut table = Table::new();
        let size = |at: usize| 10.0 + f32::from(u16::try_from(at).unwrap());
        let shown = table.picture(9.0, 1);
        table.app.world_mut().spawn(line(shown));
        let old: Vec<_> = (0..3).map(|at| table.picture(size(at), 1)).collect();
        table.look(1);
        // The last size has two pictures: 46 in all, and room for two of the three old ones.
        let new: Vec<_> = (3..SPARE)
            .chain([SPARE - 1])
            .map(|at| table.picture(size(at), 1))
            .collect();
        table.look(1);
        assert!(new.iter().all(|picture| table.has(*picture).0));
        let left = old.iter().filter(|picture| table.has(**picture).0).count();
        assert_eq!(left, 2);
        assert!(table.has(shown).0, "one that is read never goes");
        table.look(5);
        let left = old.iter().filter(|picture| table.has(**picture).0).count();
        assert_eq!(left, 2, "what fits waits on");
    }

    #[test]
    fn settled_letters_give_their_pixels_away_and_a_later_one_gets_a_second_picture() {
        let mut table = Table::new();
        let first = table.picture(14.0, 2);
        table.app.world_mut().spawn(line(first));
        table.look(3);
        assert!(table.draw(14.0, 7), "still open: one more letter");
        table.look(3);
        assert_eq!(table.has(first), (true, true), "that one started it over");
        table.look(1);
        assert_eq!(table.has(first), (true, false), "the picture itself stays");

        // Bevy tries it for the next letter, is refused, and makes another.
        assert!(!table.draw(14.0, 8));
        let second = table.picture(14.0, 1);
        table.app.world_mut().spawn(line(second));
        table.look(9);
        assert_eq!(table.has(first), (true, false));
        assert_eq!(
            table.has(second),
            (true, true),
            "the next letter has a place"
        );
    }

    #[test]
    fn a_line_that_reads_its_letters_finds_their_pixels() {
        let mut table = Table::new();
        let kept = table.picture(30.0, 1);
        table.app.world_mut().spawn((line(kept), ReadsLetters));
        let settled = table.picture(14.0, 1);
        let plain = table.app.world_mut().spawn(line(settled)).id();
        table.look(6);
        assert_eq!(table.has(kept), (true, true));
        assert_eq!(table.has(settled), (true, false));

        // A reader that comes after that is laid out again, with letters of its own.
        let world = table.app.world_mut();
        let late = world.spawn((line(settled), ReadsLetters, Text::new("a")));
        let late = late.id();
        world.clear_trackers();
        world.run_system(table.tidy).unwrap();
        let text = world.entity(late).get_ref::<Text>().unwrap();
        assert!(text.is_changed());
        assert!(!world.resource::<FontAtlasSet>().contains_key(&key(14.0)));
        let fresh = table.picture(14.0, 1);
        table.app.world_mut().entity_mut(late).insert(line(fresh));
        table.look(6);
        assert_eq!(table.has(fresh), (true, true));
        // The plain line still points into the first one, for as long as it stands.
        assert!(table.has(settled).0);
        table.app.world_mut().despawn(plain);
        table.look(1);
        assert!(!table.has(settled).0);
    }

    /// Bevy's whole renderer on a device that draws nothing and needs no graphics card.
    fn renderer() -> App {
        use bevy::render::renderer::{
            RenderAdapter, RenderAdapterInfo, RenderDevice, RenderInstance, RenderQueue,
        };
        use bevy::render::{RenderPlugin, settings::RenderCreation};
        let mut nothing = wgpu::InstanceDescriptor::new_without_display_handle();
        nothing.backends = wgpu::Backends::NOOP;
        nothing.backend_options.noop = wgpu::NoopBackendOptions::enabled();
        let instance = wgpu::Instance::new(nothing);
        let (adapter, device, queue) = bevy::tasks::block_on(async {
            let adapter = instance.request_adapter(&default()).await.expect("no-op");
            let device = adapter.request_device(&default()).await.expect("no-op");
            (adapter, device.0, device.1)
        });
        let render_creation = RenderCreation::manual(
            RenderDevice::new(device),
            RenderQueue::new(queue),
            RenderAdapterInfo::new(adapter.get_info()),
            RenderAdapter::new(adapter),
            RenderInstance::new(instance),
        );
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            WindowPlugin::default(),
            ImagePlugin::default(),
            bevy::mesh::MeshPlugin,
            bevy::camera::CameraPlugin,
            RenderPlugin {
                render_creation,
                ..default()
            },
        ))
        .init_resource::<FontAtlasSet>();
        app.finish();
        app.cleanup();
        app
    }

    /// What giving the pixels away rests on, and no interface of bevy's promises: an image that
    /// comes to the renderer again without pixels keeps the picture it had there. Were it given a
    /// new one, every settled letter would be blank from its next change on. An upgrade that
    /// changes this fails here (`GpuImage::prepare_asset`).
    #[test]
    fn a_picture_without_its_pixels_stays_the_one_on_the_graphics_card() {
        use bevy::render::{RenderApp, render_asset::RenderAssets, texture::GpuImage};
        let mut table = Table::of(renderer());
        let settled = table.picture(14.0, 2);
        table.app.world_mut().spawn(line(settled));
        let drawn = |table: &Table| {
            let world = table.app.sub_app(RenderApp).world();
            let images = world.resource::<RenderAssets<GpuImage>>();
            images.get(settled).expect("on the card").texture.id()
        };
        table.look(1);
        let first = drawn(&table);
        table.look(5);
        assert_eq!(table.has(settled), (true, false));
        // Whatever asks for the image as something to change sends it there again.
        let touch = |table: &mut Table, change: fn(&mut Image)| {
            let mut images = table.app.world_mut().resource_mut::<Assets<Image>>();
            change(&mut images.get_mut(settled).expect("the picture"));
            table.look(1);
        };
        touch(&mut table, |image| assert!(image.data.is_none()));
        assert_eq!(drawn(&table), first, "a new and empty picture");
        // And that it did arrive there: one of another size cannot stay.
        touch(&mut table, |image| image.texture_descriptor.size.width *= 2);
        assert_ne!(drawn(&table), first, "nothing reached the renderer");
    }

    /// A line as long as a chat, a life total or a search field: one new letter at a time, each
    /// long after the pictures have settled, through bevy's own text layout. Whatever comes, a
    /// font and size has the picture that settled and the one that is open.
    #[test]
    fn single_letters_over_minutes_do_not_pile_up_pictures() {
        use bevy::camera::{ComputedCameraValues, RenderTargetInfo};
        let (mut app, fonts) = crate::face::testing::layout_app();
        let surface = |scale_factor| Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: UVec2::new(1600, 900),
                    scale_factor,
                }),
                ..default()
            },
            ..default()
        };
        let world = app.world_mut();
        let camera = (bevy::ui::IsDefaultUiCamera, surface(1.0), Camera2d);
        let camera = world.spawn(camera).id();
        let font = TextFont {
            font: fonts.text.clone().into(),
            font_size: bevy::text::FontSize::Px(20.0),
            ..default()
        };
        // A line that stays, so that the first letters are read to the end.
        world.spawn((Text::new("Life"), font.clone()));
        let typed = world.spawn((Text::new(""), font)).id();
        app.update();
        let mut table = Table::of(app);
        let letters: Vec<char> = ('A'..='Z')
            .chain('a'..='z')
            .chain('0'..='9')
            .chain("äöüßéèñçåøæ".chars())
            .collect();
        let mut most = (0, 0);
        for upto in 1..=letters.len() {
            let text: String = letters[..upto].iter().collect();
            table.app.world_mut().get_mut::<Text>(typed).unwrap().0 = text;
            table.look(5);
            let world = table.app.world();
            let line = world.get::<TextLayoutInfo>(typed).unwrap();
            assert_eq!(line.glyphs.len(), upto, "a letter is missing");
            let images = world.resource::<Assets<Image>>();
            for glyph in &line.glyphs {
                assert!(images.get(glyph.atlas_info.texture).is_some());
            }
            for pictures in world.resource::<FontAtlasSet>().values() {
                let whole = |p: &&FontAtlas| images.get(&p.texture).unwrap().data.is_some();
                let open = pictures.iter().filter(whole).count();
                most = (most.0.max(pictures.len()), most.1.max(open));
            }
        }
        assert_eq!(most, (2, 1), "pictures of one font and size, and open ones");

        // Another scale draws them all anew, and nothing of the old one stays for good.
        let world = table.app.world_mut();
        world.entity_mut(camera).insert(surface(1.5));
        table.look(usize::from(KEPT) + 1);
        let world = table.app.world();
        let sizes: Vec<f32> = world
            .resource::<FontAtlasSet>()
            .keys()
            .map(|key| f32::from_bits(key.font_size_bits))
            .collect();
        assert_eq!(sizes, [30.0]);
        let line = world.get::<TextLayoutInfo>(typed).unwrap();
        assert_eq!(line.glyphs.len(), letters.len());
    }
}
