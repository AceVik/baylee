//! The wish for the new year, which stands over the fireworks in gold.
//!
//! No text of the interface has a gradient or an outline. The line is laid out
//! as every other text is, in whichever language and face, and is not drawn;
//! its glyphs are copied out of the font's atlas into a mask, and a shader
//! gilds that (`wish.wesl`).

use super::tree::lit;
use super::words::{Around, face};
use super::{Holidays, layer};
use crate::hud::{SERIF_SCALE, UiFonts};
use crate::lobby::LobbyState;
use crate::lobby::home::again;
use crate::lobby::shell::LobbyScreen;
use crate::shellkit::surfaces::ModalScrim;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::season::gilding;
use bevy::asset::{RenderAssetUsages, embedded_asset};
use bevy::prelude::*;
use bevy::render::render_resource::{
    AsBindGroup, Extent3d, RenderPipelineDescriptor, ShaderType, TextureDimension, TextureFormat,
};
use bevy::shader::ShaderRef;
use bevy::text::{LineHeight, TextLayoutInfo};
use bevy::ui::UiSystems;

/// It lies over whatever page somebody has open at midnight.
const OVER_PAGES: i32 = 900;

/// In the home it lies under the chat and the contacts, which are read.
const AT_HOME: i32 = crate::shellkit::tokens::z::PAGE + 1;

/// Up to which second of the show it stands over a page, whose controls it
/// covers, and how long it takes to go or to come back.
const ON_A_PAGE: (f32, f32) = (6.0, 1.2);

/// How long it takes to go where a page is opened later than that: it leaves
/// with what it stood over.
const WITH_A_PAGE: f32 = 0.22;

/// How far its glow reaches, and its dark line, in heights of a letter.
const GLOW: f32 = 0.42;
const LINE: f32 = 0.055;

/// The gleam that runs over it: when the first comes, how long until the next
/// one, and how long each takes, in seconds.
const GLEAM: (f32, f32, f32) = (4.2, 6.5, 1.5);

/// The wish, how high its letters are, and its language.
#[derive(Component)]
pub(super) struct Wish {
    size: f32,
    lang: Lang,
}

/// One line of it, which is laid out and not seen, and the height of its
/// letters.
#[derive(Component)]
pub(super) struct Line(f32);

/// What is seen of a line.
#[derive(Component)]
pub(super) struct Gilt;

#[derive(Clone, Copy, PartialEq, ShaderType, Debug, Default)]
pub(super) struct WishParams {
    form: Vec4,
    look: Vec4,
}

#[derive(Asset, TypePath, AsBindGroup, Clone, Debug)]
pub(super) struct WishMaterial {
    #[uniform(0)]
    params: WishParams,
    #[texture(1)]
    #[sampler(2)]
    mask: Handle<Image>,
}

impl UiMaterial for WishMaterial {
    fn fragment_shader() -> ShaderRef {
        "embedded://baylee_client/lobby/season/wish.wesl".into()
    }

    fn specialize(descriptor: &mut RenderPipelineDescriptor, _: UiMaterialKey<Self>) {
        lit(descriptor);
    }
}

pub(super) fn install(app: &mut App) {
    embedded_asset!(app, "wish.wesl");
    app.add_plugins(UiMaterialPlugin::<WishMaterial>::default());
    systems(app);
}

/// What needs no renderer.
pub(super) fn systems(app: &mut App) {
    app.add_systems(Update, wish)
        .add_systems(PostUpdate, gild.after(UiSystems::PostLayout));
}

/// How wide a letter of a wish is on average, against the size it is asked
/// for: the serif is drawn larger than that ([`SERIF_SCALE`]), and a letter of
/// these four is as wide as it is high.
fn letter(lang: Lang) -> f32 {
    match lang {
        Lang::Ja | Lang::Ko | Lang::ZhHans | Lang::ZhHant => 1.02 * SERIF_SCALE,
        _ => 0.54,
    }
}

/// Where the gleam is at this second of the show, 0 to 1, or -1 for nowhere.
fn gleam(at: f32) -> f32 {
    let (first, every, takes) = GLEAM;
    let since = at - first;
    let run = since.rem_euclid(every) / takes;
    if since >= 0.0 && run < 1.0 { run } else { -1.0 }
}

/// Wishes a happy new year for as long as the show has it.
#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
fn wish(
    mut commands: Commands,
    (time, holidays): (Res<Time>, Option<Res<Holidays>>),
    lobby: Option<Res<LobbyState>>,
    around: Around,
    mut leaves: Local<f32>,
    mut wishes: Query<(
        Entity,
        &Wish,
        &mut UiTransform,
        &mut Visibility,
        &mut GlobalZIndex,
    )>,
    scrims: Query<&InheritedVisibility, With<ModalScrim>>,
    gilt: Query<&MaterialNode<WishMaterial>, With<Gilt>>,
    materials: Option<ResMut<Assets<WishMaterial>>>,
) {
    let still = around.still();
    let runs = holidays.as_ref().and_then(|holidays| holidays.show());
    // The line is laid out a moment before anything of it is seen.
    let ((stands, written), at) = runs
        .filter(|(show, at)| show.wishes(*at))
        .map_or(((0.0, 0.0), None), |(show, at)| {
            (show.wish(at, still), Some(at))
        });
    let page = lobby.is_some_and(|lobby| !lobby.showing_play() || lobby.settings_open());
    // A dialog is read and answered: nothing of the wish is drawn over one,
    // from its first moment, and one that opens under it sends it away.
    let dialog = scrims.iter().any(|scrim| scrim.get());
    let turned = page && at.is_some_and(|at| at > ON_A_PAGE.0 + ON_A_PAGE.1);
    let step = time.delta_secs() / if turned { WITH_A_PAGE } else { ON_A_PAGE.1 };
    *leaves = match at {
        None => 0.0,
        Some(_) if dialog && stands <= 0.0 => 1.0,
        Some(_) if dialog => (*leaves + step).min(1.0),
        Some(at) if page && at > ON_A_PAGE.0 => (*leaves + step).min(1.0),
        Some(_) => (*leaves - step).max(0.0),
    };
    let much = stands * (1.0 - *leaves * *leaves * (3.0 - 2.0 * *leaves));
    let (Some(holidays), Some(at), Some(room), Some(fonts)) = (
        holidays.filter(|_| *leaves < 1.0),
        at,
        around.room(),
        &around.fonts,
    ) else {
        for (entity, ..) in &wishes {
            commands.entity(entity).try_despawn();
        }
        return;
    };
    let lang = around.lang();
    let text = Phrase::SeasonWish.text(lang);
    let (band, size) = room.wish(text.chars().count(), letter(lang));
    let grown = if still {
        1.0
    } else {
        0.97 + 0.03 * much.min(written)
    };
    let place = UiTransform::from_scale(Vec2::splat(grown));
    let sight = if much > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    // The clear view is over the pages too.
    let over = GlobalZIndex(
        if page { OVER_PAGES } else { AT_HOME }.max(layer(around.scenery.as_deref()).0 + 1),
    );
    if let Some((_, wish, mut stood, mut seen, mut lies)) = wishes.iter_mut().next()
        && (wish.size - size).abs() < 0.5
        && wish.lang == lang
    {
        stood.set_if_neq(place);
        seen.set_if_neq(sight);
        lies.set_if_neq(over);
        let runs = if still { -1.0 } else { gleam(at) };
        let look = Vec4::new(much, written, runs, 0.0);
        if let Some(mut materials) = materials {
            for handle in &gilt {
                if materials
                    .get(&handle.0)
                    .is_some_and(|m| m.params.look != look)
                    && let Some(mut material) = materials.get_mut(&handle.0)
                {
                    material.params.look = look;
                }
            }
        }
        return;
    }
    for (entity, ..) in &wishes {
        commands.entity(entity).try_despawn();
    }
    // In the home the year stands in the frame, across the room.
    let year = room
        .fit
        .is_none()
        .then(|| (holidays.season.year.to_string(), size * 0.52));
    let lines = [(text.to_string(), size)].into_iter().chain(year);
    let band = Node {
        left: px(band.x0),
        top: px(band.y0),
        width: px(band.width()),
        height: px(band.height()),
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..again::full()
    };
    let root = commands
        .spawn((
            Wish { size, lang },
            LobbyScreen,
            band,
            place,
            sight,
            over,
            Pickable::IGNORE,
        ))
        .id();
    write(&mut commands, root, fonts, lang, lines);
}

/// Lays the lines out under each other. They are gilded once they are.
fn write(
    commands: &mut Commands,
    root: Entity,
    fonts: &UiFonts,
    lang: Lang,
    lines: impl Iterator<Item = (String, f32)>,
) {
    for (text, size) in lines {
        let holds = commands
            .spawn((ChildOf(root), Node::default(), Pickable::IGNORE))
            .id();
        commands.spawn((
            ChildOf(holds),
            Line(size),
            // [`stamped`] takes them from there.
            crate::pixels::ReadsLetters,
            Text::new(text),
            face(fonts, lang, size),
            LineHeight::RelativeToFont(1.1),
            TextLayout::no_wrap(),
            Visibility::Hidden,
            Pickable::IGNORE,
        ));
    }
}

/// The letters of a line that was laid out, `around` pixels from the edges of
/// what comes back: how much each pixel is covered, and how many a row has.
fn stamped(
    layout: &TextLayoutInfo,
    images: &Assets<Image>,
    around: u32,
) -> Option<(Vec<u8>, UVec2)> {
    let size = layout.size.ceil().as_uvec2() + UVec2::splat(2 * around);
    let mut cover = vec![0u8; size.element_product() as usize];
    let mut any = false;
    for glyph in &layout.glyphs {
        let atlas = images.get(glyph.atlas_info.texture)?;
        let pixels = atlas.data.as_ref()?;
        let row = atlas.width() as usize * 4;
        let from = glyph.atlas_info.rect.min.round().as_uvec2();
        let extent = glyph.atlas_info.rect.size().round().as_uvec2();
        // A glyph's place is its middle.
        let to = (glyph.position - glyph.atlas_info.rect.size() * 0.5).round() + around as f32;
        for y in 0..extent.y {
            for x in 0..extent.x {
                let at = (from.y + y) as usize * row + (from.x + x) as usize * 4 + 3;
                let there = to + UVec2::new(x, y).as_vec2();
                if there.x < 0.0 || there.y < 0.0 {
                    continue;
                }
                let there = there.as_uvec2();
                let (Some(alpha), true) = (pixels.get(at), there.cmplt(size).all()) else {
                    continue;
                };
                let pixel = &mut cover[(there.y * size.x + there.x) as usize];
                // Letters may touch and never cover each other twice.
                *pixel = (*pixel).max(*alpha);
                any |= *alpha > 0;
            }
        }
    }
    any.then_some((cover, size))
}

/// Gilds each line as soon as it was laid out.
fn gild(
    mut commands: Commands,
    lines: Query<(&Line, &TextLayoutInfo, &ChildOf), Changed<TextLayoutInfo>>,
    holds: Query<&Children>,
    gilt: Query<Entity, With<Gilt>>,
    images: Option<ResMut<Assets<Image>>>,
    materials: Option<ResMut<Assets<WishMaterial>>>,
) {
    let (Some(mut images), Some(mut materials)) = (images, materials) else {
        return;
    };
    for (line, layout, hold) in &lines {
        let letter = line.0 * layout.scale_factor;
        #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)] // some pixels
        let reach = |of: f32| (letter * of).round().max(1.0) as u32;
        // Past the glow's reach there is nothing of it.
        let around = reach(GLOW * 1.15);
        let Some((cover, size)) = stamped(layout, &images, around) else {
            continue;
        };
        let mask = gilding::mask(
            &cover,
            size.x as usize,
            reach(LINE) as usize,
            reach(GLOW) as usize,
        );
        let mask = images.add(Image::new(
            Extent3d {
                width: size.x,
                height: size.y,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            mask,
            TextureFormat::Rgba8Unorm,
            RenderAssetUsages::RENDER_WORLD,
        ));
        for child in holds.get(hold.parent()).into_iter().flatten() {
            if gilt.contains(*child) {
                commands.entity(*child).try_despawn();
            }
        }
        #[allow(clippy::cast_precision_loss)] // some pixels
        let out = around as f32;
        let form = (size.as_vec2() / letter).extend(out / letter).extend(0.0);
        let aside = px(-out / layout.scale_factor);
        commands.spawn((
            ChildOf(hold.parent()),
            Gilt,
            Node {
                position_type: PositionType::Absolute,
                left: aside,
                right: aside,
                top: aside,
                bottom: aside,
                ..default()
            },
            MaterialNode(materials.add(WishMaterial {
                params: WishParams {
                    form,
                    look: Vec4::ZERO,
                },
                mask,
            })),
            Pickable::IGNORE,
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::text::{GlyphAtlasInfo, PositionedGlyph};

    /// Two glyphs of an atlas come to where the layout has them.
    #[test]
    fn a_line_is_stamped_from_its_atlas() {
        let mut images = Assets::<Image>::default();
        let mut data = vec![0u8; 8 * 8 * 4];
        for (x, y) in [(1, 1), (2, 1), (1, 2), (2, 2)] {
            data[(y * 8 + x) * 4 + 3] = 200;
        }
        let atlas = images.add(Image::new(
            Extent3d {
                width: 8,
                height: 8,
                depth_or_array_layers: 1,
            },
            TextureDimension::D2,
            data,
            TextureFormat::Rgba8UnormSrgb,
            RenderAssetUsages::default(),
        ));
        let glyph = |x: f32| PositionedGlyph {
            position: Vec2::new(x, 2.0),
            atlas_info: GlyphAtlasInfo {
                texture: atlas.id(),
                rect: Rect::new(1.0, 1.0, 3.0, 3.0),
                offset: Vec2::ZERO,
                is_alpha_mask: true,
            },
            section_index: 0,
            line_index: 0,
        };
        let layout = TextLayoutInfo {
            scale_factor: 1.0,
            glyphs: vec![glyph(1.0), glyph(5.0)],
            size: Vec2::new(6.0, 4.0),
            ..default()
        };
        let (cover, size) = stamped(&layout, &images, 3).expect("letters");
        assert_eq!(size, UVec2::new(12, 10));
        let at = |x: usize, y: usize| cover[y * 12 + x];
        assert_eq!(
            (at(3, 4), at(4, 5), at(7, 4), at(8, 5)),
            (200, 200, 200, 200)
        );
        assert_eq!((at(2, 4), at(5, 4), at(3, 3), at(3, 6)), (0, 0, 0, 0));
        // Before the font is there, there is nothing to gild.
        let empty = TextLayoutInfo::default();
        assert!(stamped(&empty, &images, 3).is_none());
    }

    #[test]
    fn a_gleam_runs_over_it_now_and_then() {
        assert!(gleam(2.0) < 0.0 && gleam(6.0) < 0.0);
        assert!((gleam(4.2 + 0.75) - 0.5).abs() < 1e-4);
        assert!((gleam(4.2 + 6.5 + 0.75) - 0.5).abs() < 1e-4);
    }
}
