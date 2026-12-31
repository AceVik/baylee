//! The faces the interface is set in, and the text fonts every screen asks for.
//!
//! Moved out of the table's HUD (`hud.rs`), which re-exports every item at its
//! old path: the lobby, the shell and the table all set their words in these.

use bevy::prelude::*;

use crate::palette;

/// The faces the interface is set in.
///
/// Two text families and two symbol faces, and the two families are two
/// *voices*. **Alegreya Sans** carries the interface — a humanist sans whose
/// strokes still remember a pen, which is the "leicht geschwungene" the
/// owner asked for, while its terminals are a text face's and not a
/// handwriting's. **Faustina** carries card names and rules text: a
/// newspaper serif, because a rules paragraph is *quoted* text — the same
/// reason the stack sentence draws marks and not discs — and the only serif
/// whose hairlines survived this client's 12 px 1× raster.
///
/// This replaces Inter in every role, so it **overrides
/// `docs/history/2026-12-30-proposals/design.md` §1.2**, which says three cuts are
/// shipped, there is no fourth, and Inter carries all of them. Both families are
/// OFL 1.1 with no Reserved Font Name; see `NOTICE` and `assets/fonts/licenses/`.
#[derive(Resource, Clone)]
// A test's fonts are default handles: nothing it asserts is a glyph's shape.
// Unconditional since the type left the renderer: the renderer's tests build
// this crate without `cfg(test)`.
#[derive(Default)]
pub struct UiFonts {
    /// Interface text (Alegreya Sans Regular).
    pub text: Handle<Font>,
    /// The same family one weight up.
    ///
    /// A file and not a [`TextFont::weight`]: these are *static* cuts, and
    /// that field only reaches a variable font. Small text takes this one —
    /// [`tf`] says where the line is and why.
    pub medium: Handle<Font>,
    /// The family's Bold, and the only face a **control** is set in.
    ///
    /// A fifth file for exactly the reason there is a fourth: `TextFont::weight`
    /// does not reach a static cut, so a bold label is a bold *file* or it is
    /// nothing. What it buys is a distinction this interface could not draw —
    /// a word a player can press against a word a player can only read. See
    /// [`tf_bold`] for where that line falls.
    pub bold: Handle<Font>,
    /// Interface text, slanted.
    ///
    /// A second file rather than a switch, for the same reason it always
    /// was: [`TextFont`] carries a face and a size, and a slant this client
    /// cannot ask for is a slant it has to ship.
    pub italic: Handle<Font>,
    /// Slanted and one weight up, for small italics.
    pub medium_italic: Handle<Font>,
    /// Card names and rules text (Faustina, variable `wght` 300–800).
    ///
    /// Variable, so [`TextFont::weight`] does reach this one — which is what
    /// pays for the ink: a pen set down on parchment spreads, and weight 500
    /// is that spread.
    pub serif: Handle<Font>,
    /// The same, slanted — a reminder's aside.
    pub serif_italic: Handle<Font>,
    /// Icon font (Font Awesome 6 Free, solid).
    pub icons: Handle<Font>,
    /// Mana symbols (the `mana` font, SIL OFL). `docs/legal.md` §2 names it
    /// as the one symbol font this project may bundle.
    pub mana: Handle<Font>,
    /// The signs we drew ourselves: [`crate::glyph::AI_MODEL`].
    pub signs: Handle<Font>,
}

/// Loads the bundled fonts at startup.
pub fn setup_fonts(mut commands: Commands, assets: Res<AssetServer>) {
    commands.insert_resource(UiFonts {
        text: assets.load("fonts/AlegreyaSans-Regular.ttf"),
        medium: assets.load("fonts/AlegreyaSans-Medium.ttf"),
        bold: assets.load("fonts/AlegreyaSans-Bold.ttf"),
        italic: assets.load("fonts/AlegreyaSans-Italic.ttf"),
        medium_italic: assets.load("fonts/AlegreyaSans-MediumItalic.ttf"),
        serif: assets.load("fonts/Faustina.ttf"),
        serif_italic: assets.load("fonts/Faustina-Italic.ttf"),
        icons: assets.load("fonts/fa-solid-900.ttf"),
        mana: assets.load("fonts/mana.ttf"),
        signs: assets.load("fonts/BayleeSigns.ttf"),
    });
}

/// Draws our own sign in its own face wherever an icon is written, and the
/// icon that replaces it in the icons' again. Here and not at each place, so
/// that none of them can draw it as an empty box.
pub fn dress_signs(
    fonts: Option<Res<UiFonts>>,
    mut texts: Query<(&Text, &mut TextFont), Changed<Text>>,
) {
    let Some(fonts) = fonts else { return };
    for (text, mut font) in &mut texts {
        let own = !text.0.is_empty()
            && text
                .0
                .chars()
                .all(|sign| sign == crate::glyph::AI_MODEL || crate::glyph::pad::is_one(sign));
        let (from, to) = if own {
            (&fonts.icons, &fonts.signs)
        } else {
            (&fonts.signs, &fonts.icons)
        };
        if matches!(&font.font, bevy::text::FontSource::Handle(face) if face == from) {
            font.font = bevy::text::FontSource::Handle(to.clone());
        }
    }
}

/// How large `mark` is written in a round slot of `disc` logical pixels
/// where the other marks take `share` of it. The spark is thin at its tips:
/// it fills more, and most in the smallest slots.
#[must_use]
pub fn mark_size(mark: char, disc: f32, share: f32) -> f32 {
    disc * match mark {
        crate::glyph::AI_MODEL if disc < 24.0 => 0.70,
        crate::glyph::AI_MODEL => 0.64,
        _ => share,
    }
}

/// What a nominal size is multiplied by before Alegreya Sans is asked for it.
///
/// Alegreya Sans is authored small: its x-height is 0.458 of the em against
/// Inter's 0.546, so at the same nominal size the whole interface reads about
/// two steps smaller. Every size in this client was chosen against Inter, so
/// the correction lives *here* and not in three hundred call sites.
///
/// The readability pass adds ten percent to the original 1.2 correction.
/// Width estimates and line boxes must use this scale as well as the glyphs.
pub const UI_SCALE: f32 = 1.32;

/// The same for Faustina, whose x-height is 0.494.
pub const SERIF_SCALE: f32 = 1.21;

/// Below this nominal size the Regular cut is asked to do too much.
///
/// Alegreya Sans has a light Regular, and under a 12 px raster its thin
/// strokes drop below a pixel and the stems go grey. Medium is the reading
/// weight down there; above it Medium reads as emphasis nobody asked for.
const SMALL_TEXT: f32 = 14.0;

/// Lining figures, always.
///
/// Alegreya Sans defaults to **old-style** figures, whose 3, 4, 7 and 9 hang
/// below the baseline. That is right in a paragraph and wrong in every place
/// this client puts a number: a life total, a mana value, a turn number, a
/// power and toughness. `lnum` is therefore not a flourish — it is what keeps
/// a 7 from looking like it fell out of the seat bar.
pub fn lining() -> bevy::text::FontFeatures {
    bevy::text::FontFeatures::builder()
        .enable(bevy::text::FontFeatureTag::LINING_FIGURES)
        .build()
}

/// A text-font handle at a size.
pub fn tf(fonts: &UiFonts, size: f32) -> TextFont {
    let face = if size < SMALL_TEXT {
        &fonts.medium
    } else {
        &fonts.text
    };
    TextFont {
        font: bevy::text::FontSource::Handle(face.clone()),
        font_size: bevy::text::FontSize::Px(size * UI_SCALE),
        font_features: lining(),
        ..default()
    }
}

/// A **control's own label**, at a size.
///
/// The one rule this face draws, and it is worth stating because it is not
/// "important text is bold": a label a player can **press** is set in Bold,
/// and a sentence that merely happens to lie inside a control is not. So the
/// word on a button, a chip, a tray tab, an answer on the prompt slip and the
/// digit in an ability row's keycap are all bold; the ability's printed
/// sentence beside that digit, a card's name in a browser row and the slip's
/// prose are not. A control that is *only* a glyph — the eye at the end of a
/// password box, the phase tiles' icons — is set in the icon face and reaches
/// none of this.
///
/// There is no small-size branch, and that is the difference from [`tf`].
/// Medium exists down there because the Regular's stems go grey under a 12 px
/// raster; Bold has no such trouble at any size this client sets, so the face
/// is the same one all the way down and a 8 px tile label is the same weight
/// as a 20 px button.
///
/// Bold is 3.5% wider than Regular on lower case (0.4610 of the em against
/// 0.4453, measured out of the shipped files), which is why no width estimate
/// moved with it: the stack's `CHAR_WIDTH` budgets card *names*, and a card name
/// is never a control's label.
pub fn tf_bold(fonts: &UiFonts, size: f32) -> TextFont {
    TextFont {
        font: bevy::text::FontSource::Handle(fonts.bold.clone()),
        font_size: bevy::text::FontSize::Px(size * UI_SCALE),
        font_features: lining(),
        ..default()
    }
}

/// The same at a slant — the prompt slip's own voice.
pub fn tf_italic(fonts: &UiFonts, size: f32) -> TextFont {
    let face = if size < SMALL_TEXT {
        &fonts.medium_italic
    } else {
        &fonts.italic
    };
    TextFont {
        font: bevy::text::FontSource::Handle(face.clone()),
        font_size: bevy::text::FontSize::Px(size * UI_SCALE),
        font_features: lining(),
        ..default()
    }
}

/// Faustina at a size and a weight — a card's own words.
///
/// The weight is an argument because this is the one face here that is
/// variable, and because parchment wants a heavier stroke than a panel does:
/// [`INK_WEIGHT`] is what a sheet asks for and 400 is what everything else
/// does. Faustina prints lining figures by default, so no feature is set.
pub fn tf_serif(fonts: &UiFonts, size: f32, weight: u16) -> TextFont {
    TextFont {
        font: bevy::text::FontSource::Handle(fonts.serif.clone()),
        font_size: bevy::text::FontSize::Px(size * SERIF_SCALE),
        weight: bevy::text::FontWeight(weight),
        ..default()
    }
}

/// The same, slanted — a reminder in brackets.
pub fn tf_serif_italic(fonts: &UiFonts, size: f32, weight: u16) -> TextFont {
    TextFont {
        font: bevy::text::FontSource::Handle(fonts.serif_italic.clone()),
        font_size: bevy::text::FontSize::Px(size * SERIF_SCALE),
        weight: bevy::text::FontWeight(weight),
        ..default()
    }
}

/// The weight a pen has when it is set down on parchment.
///
/// Not decoration: this is half of what the owner asked for when they asked
/// for ink. A nib laid on a rough sheet spreads, and 500 on a variable face
/// is that spread — where the other half, [`bleed`], is the halo the fibres
/// wick it into.
pub const INK_WEIGHT: u16 = 500;

/// The shadow under text on parchment: a **bleeding front**, not a drop.
///
/// The client already had a `TextShadow` here and it said the wrong thing. A
/// shadow offset straight down doubles every stroke and reads as "the
/// letters are floating above the sheet"; ink sits *in* the sheet. So the
/// correction is the direction, not the amount — half a pixel down, no
/// sideways component until the size is large enough to carry one, and the
/// colour of an iron-gall bleed front (a warm amber-brown) rather than
/// black.
///
/// Under 12 px there is no halo at all: at that size a second coloured copy
/// of a stem is the whole stem, and the umlauts clot. The test is one
/// sentence — **if a player can see the shadow, it is too strong.**
pub fn bleed(size: f32) -> Option<TextShadow> {
    let (offset, alpha) = if size < 12.0 {
        return None;
    } else if size < 16.0 {
        (Vec2::new(0.0, 0.5), 0.26)
    } else if size < 25.0 {
        (Vec2::new(0.25, 0.75), 0.28)
    } else {
        (Vec2::new(0.5, 1.0), 0.30)
    };
    Some(TextShadow {
        offset,
        color: palette::BLEED.with_alpha(alpha),
    })
}

/// An icon-font handle at a size.
pub fn icon_tf(fonts: &UiFonts, size: f32) -> TextFont {
    TextFont {
        font: bevy::text::FontSource::Handle(fonts.icons.clone()),
        font_size: bevy::text::FontSize::Px(size),
        ..default()
    }
}

/// Picks the face for the audited table icon set.
pub fn table_icon_tf(fonts: &UiFonts, glyph: char, size: f32) -> TextFont {
    if glyph.is_ascii_alphabetic() {
        return tf(fonts, size);
    }
    let mut font = icon_tf(fonts, size);
    if baylee_client_core::tableicons::is_mana(glyph) {
        font.font = bevy::text::FontSource::Handle(fonts.mana.clone());
    }
    font
}

#[cfg(test)]
mod sign_tests {
    use super::*;
    use crate::glyph;

    /// Our sign is drawn in our face and any other icon in the icons', also
    /// where one replaces the other in a node that stays.
    #[test]
    fn our_sign_has_its_own_face_wherever_it_is_written() {
        let mut app = App::new();
        app.add_plugins((bevy::app::TaskPoolPlugin::default(), AssetPlugin::default()))
            .init_asset::<Font>()
            .add_systems(PostUpdate, dress_signs);
        let store = app.world_mut().resource_mut::<Assets<Font>>();
        let fonts = UiFonts {
            icons: store.reserve_handle(),
            signs: store.reserve_handle(),
            ..default()
        };
        app.insert_resource(fonts.clone());
        let spawn = |app: &mut App, mark: char| {
            let icon = (Text::new(mark.to_string()), icon_tf(&fonts, 12.0));
            app.world_mut().spawn(icon).id()
        };
        let (spark, robot) = (
            spawn(&mut app, glyph::AI_MODEL),
            spawn(&mut app, glyph::HOUSE),
        );
        let words = (Text::new(glyph::AI_MODEL.to_string()), tf(&fonts, 12.0));
        let words = app.world_mut().spawn(words).id();
        let face = |app: &App, at: Entity| app.world().get::<TextFont>(at).unwrap().font.clone();
        let of = |face: &Handle<Font>| bevy::text::FontSource::Handle(face.clone());
        app.update();
        assert_eq!(face(&app, spark), of(&fonts.signs));
        assert_eq!(face(&app, robot), of(&fonts.icons));
        assert_eq!(face(&app, words), of(&fonts.text), "only an icon's node");
        app.world_mut().get_mut::<Text>(spark).unwrap().0 = glyph::PERSON.to_string();
        app.world_mut().get_mut::<Text>(robot).unwrap().0 = glyph::AI_MODEL.to_string();
        app.update();
        assert_eq!(face(&app, spark), of(&fonts.icons));
        assert_eq!(face(&app, robot), of(&fonts.signs));
    }
}
