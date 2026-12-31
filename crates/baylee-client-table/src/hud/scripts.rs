//! Fallback glyphs for the interface. All languages can display the names
//! in the picker. A name from another script can call for its face too. Using the
//! font collection keeps the normal single-handle text path allocation-free.
//! What a player writes may hold an emoji: their face is read when the first
//! one is to be drawn.

use baylee_client_core::Lang;
use bevy::{prelude::*, text::FontCx};
use parlance::{GenericFamily, Script};

use crate::settings::ClientSettings;

const PICKER: [&str; 2] = [
    "fonts/NotoSans-picker-han.ttf",
    "fonts/NotoSans-picker-hangul.ttf",
];

/// The faces a name can ask for, in the order they are tried.
const NAMES: [Lang; 4] = [Lang::Ja, Lang::Ko, Lang::ZhHans, Lang::ZhHant];

/// The faces these signs need beside the one of the chosen language. An
/// ideograph can be in any of three subsets.
fn name_faces(chars: impl Iterator<Item = char>, own: Option<Lang>) -> [bool; NAMES.len()] {
    let mut needed = [false; NAMES.len()];
    for ch in chars {
        match u32::from(ch) {
            0x3040..=0x30ff => needed[0] = true,
            0x1100..=0x11ff | 0x3130..=0x318f | 0xac00..=0xd7af => needed[1] = true,
            0x3400..=0x9fff | 0xf900..=0xfaff | 0x20000..=0x323af => {
                needed[0] = true;
                needed[2] = true;
                needed[3] = true;
            }
            _ => (),
        }
    }
    for (needed, lang) in needed.iter_mut().zip(NAMES) {
        *needed &= own != Some(lang);
    }
    needed
}

const RTL: &str = "fonts/DejaVuSans.ttf";

fn needs_rtl_face(text: &str) -> bool {
    text.chars().any(|c| matches!(u32::from(c), 0x590..=0x6ff | 0x750..=0x77f | 0xfb1d..=0xfdff | 0xfe70..=0xfefc))
}

const EMOJI: &str = "fonts/NotoEmoji.ttf";

/// Whether `text` holds a character only [`EMOJI`] draws. The interface's own
/// icons are private characters and none of these.
fn has_emoji(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(u32::from(c), 0x231a..=0x23ff | 0x2600..=0x27bf | 0x2b05..=0x2bff | 0x1f000..=0x1faff)
    })
}

fn face(lang: Lang) -> Option<&'static str> {
    match lang {
        Lang::Ja => Some("fonts/NotoSans-ja.ttf"),
        Lang::Ko => Some("fonts/NotoSans-ko.ttf"),
        Lang::ZhHans => Some("fonts/NotoSans-zh-hans.ttf"),
        Lang::ZhHant => Some("fonts/NotoSans-zh-hant.ttf"),
        _ => None,
    }
}

#[derive(Default)]
pub(crate) struct Fallbacks {
    picker: Option<[Handle<Font>; 2]>,
    current: Option<(Lang, Handle<Font>)>,
    names: [Option<Handle<Font>>; NAMES.len()],
    emoji: Option<Handle<Font>>,
    rtl: Option<Handle<Font>>,
}

impl Fallbacks {
    fn select(&mut self, server: &AssetServer, lang: Lang) {
        self.picker
            .get_or_insert_with(|| PICKER.map(|path| server.load(path)));
        if self.current.as_ref().is_none_or(|(prev, _)| *prev != lang) {
            self.current = face(lang).map(|path| (lang, server.load(path)));
        }
    }

    fn install(&self, cx: &mut FontCx, assets: &Assets<Font>) {
        // Use Bevy's per-asset aliases. Picker and UI subsets can share
        // a family name but have different character maps.
        let mut families = [None; NAMES.len() + PICKER.len() + 1];
        let handles = self
            .current
            .iter()
            .map(|(_, f)| f)
            .chain(
                self.names
                    .iter()
                    .flatten()
                    .filter(|h| self.current.as_ref().is_none_or(|(_, active)| active != *h)),
            )
            .chain(self.picker.iter().flatten());
        for (slot, handle) in families.iter_mut().zip(handles) {
            *slot = assets
                .get(handle)
                .and_then(|f| cx.collection.family_id(&f.alias));
        }
        // Punctuation inherits the preceding script, including Latin in a
        // mixed-language label. Do not change the default family or icons.
        for script in [
            *b"Hani", *b"Hira", *b"Kana", *b"Hang", *b"Bopo", *b"Latn", *b"Zyyy",
        ] {
            cx.collection.set_fallbacks(
                Script::from_bytes(script),
                families.iter().flatten().copied(),
            );
        }
        if let Some(family) = self
            .rtl
            .as_ref()
            .and_then(|face| assets.get(face))
            .and_then(|face| cx.collection.family_id(&face.alias))
        {
            for script in [*b"Arab", *b"Hebr"] {
                cx.collection
                    .set_fallbacks(Script::from_bytes(script), [family].into_iter());
            }
        }
        let emoji = (self.emoji.as_ref())
            .and_then(|face| assets.get(face))
            .and_then(|face| cx.collection.family_id(&face.alias));
        cx.collection
            .set_generic_families(GenericFamily::Emoji, emoji.into_iter());
    }
}

/// The faces an app was given by [`speak`]. They stay: the collection is built
/// anew when one goes, and would forget what stands in for what.
#[cfg(any(test, feature = "test-support"))]
#[derive(Resource, Default)]
struct Spoken(Vec<Fallbacks>);

/// Gives an app that only measures the faces this language falls back to, as
/// [`register`] does for the client.
#[cfg(any(test, feature = "test-support"))]
pub(crate) fn speak(app: &mut App, lang: Lang) {
    let mut assets = app.world_mut().resource_mut::<Assets<Font>>();
    let mut read = |path: &str| {
        let whole = format!(
            "{}/../baylee-client/assets/{path}",
            env!("CARGO_MANIFEST_DIR")
        );
        assets.add(Font::from_bytes(std::fs::read(whole).expect(path)))
    };
    let fonts = Fallbacks {
        picker: Some(PICKER.map(&mut read)),
        current: face(lang).map(|path| (lang, read(path))),
        names: default(),
        emoji: Some(read(EMOJI)),
        rtl: Some(read(RTL)),
    };
    app.update();
    app.world_mut()
        .resource_scope(|world, mut cx: Mut<FontCx>| {
            fonts.install(&mut cx, world.resource::<Assets<Font>>());
        });
    app.world_mut()
        .get_resource_or_init::<Spoken>()
        .0
        .push(fonts);
}

/// The words that were written since the last frame.
type Written<'w, 's, T> = Query<'w, 's, &'static T, Changed<T>>;

fn written_names(
    texts: &Written<Text>,
    spans: &Written<TextSpan>,
    own: Option<Lang>,
) -> [bool; NAMES.len()] {
    name_faces(
        texts
            .iter()
            .flat_map(|text| text.chars())
            .chain(spans.iter().flat_map(|span| span.chars())),
        own,
    )
}

pub(crate) fn register(
    settings: Res<ClientSettings>,
    server: Res<AssetServer>,
    mut fonts: Local<Fallbacks>,
    assets: Res<Assets<Font>>,
    mut cx: ResMut<FontCx>,
    mut labels: Query<&mut TextFont>,
    (texts, spans): (Written<Text>, Written<TextSpan>),
) {
    let before = fonts.current.as_ref().map(|(lang, _)| *lang);
    if settings.is_changed() || fonts.picker.is_none() {
        fonts.select(&server, Lang::of(&settings.lang));
    }
    if fonts.rtl.is_none()
        && (texts.iter().any(|text| needs_rtl_face(text))
            || spans.iter().any(|span| needs_rtl_face(span)))
    {
        fonts.rtl = Some(server.load(RTL));
    }
    if fonts.emoji.is_none()
        && (texts.iter().any(|text| has_emoji(text)) || spans.iter().any(|span| has_emoji(span)))
    {
        fonts.emoji = Some(server.load(EMOJI));
    }
    // A name can stand in any locale. Load a matching bundled subset on
    // demand, leaving the chosen locale first in the collection.
    if fonts.names.iter().any(Option::is_none) {
        let own = fonts.current.as_ref().map(|(lang, _)| *lang);
        let needed = written_names(&texts, &spans, own);
        for ((slot, lang), needed) in fonts.names.iter_mut().zip(NAMES).zip(needed) {
            if needed
                && slot.is_none()
                && let Some(path) = face(lang)
            {
                *slot = Some(server.load(path));
            }
        }
    }
    if !assets.is_changed() && before == fonts.current.as_ref().map(|(lang, _)| *lang) {
        return;
    }
    // Bevy rebuilds the collection on removal. It marks labels referencing
    // a newly loaded face, but cannot see these indirect dependencies.
    fonts.install(&mut cx, &assets);
    for mut label in &mut labels {
        label.set_changed();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{fs, path::Path};

    fn bytes(path: &str) -> Vec<u8> {
        fs::read(
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../baylee-client/assets")
                .join(path),
        )
        .unwrap()
    }

    #[test]
    fn foreign_names_in_german_include_changed_spans() {
        use bevy::ecs::system::RunSystemOnce as _;
        let mut world = World::new();
        let line = world.spawn(Text::new("Gegen ")).id();
        let span = world.spawn((TextSpan::new("夜明け"), ChildOf(line))).id();
        for (name, script) in [
            ("夜明け", Some(Lang::Ja)),
            ("하늘", Some(Lang::Ko)),
            ("星空", Some(Lang::ZhHans)),
            ("Нина", None),
        ] {
            world.get_mut::<TextSpan>(span).unwrap().0 = name.to_owned();
            let needed = world
                .run_system_once(|texts: Written<Text>, spans: Written<TextSpan>| {
                    written_names(&texts, &spans, None)
                })
                .unwrap();
            assert!(face(Lang::De).is_none());
            let path = if let Some(lang) = script {
                assert!(NAMES.into_iter().zip(needed).any(|(l, on)| l == lang && on));
                face(lang).unwrap()
            } else {
                assert!(!needed.contains(&true));
                "fonts/AlegreyaSans-Bold.ttf"
            };
            let data = bytes(path);
            let map = swash::FontRef::from_index(&data, 0).unwrap().charmap();
            for ch in name.chars() {
                assert_ne!(map.map(ch), 0, "{ch} in {path}");
            }
        }
    }

    /// Set as the client sets it, each is one sign of the emoji's face: a skin
    /// tone, a family and a flag are several characters and no several signs.
    #[test]
    fn an_emoji_is_one_sign_of_its_own_face() {
        let (mut app, fonts) = crate::face::testing::layout_app();
        speak(&mut app, Lang::En);
        for text in [
            "\u{1f600}",
            "\u{2764}\u{fe0f}",
            "\u{1f44d}\u{1f3fd}",
            "\u{1f1e9}\u{1f1ea}",
            "\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}",
        ] {
            assert!(has_emoji(text), "{text}");
            let line = app
                .world_mut()
                .spawn((
                    Text::new(text),
                    TextFont::from(fonts.text.clone()),
                    TextLayout::no_wrap(),
                ))
                .id();
            app.update();
            app.update();
            let laid = app.world().get::<bevy::text::TextLayoutInfo>(line).unwrap();
            // What only says how the sign before it is drawn leaves no ink.
            let signs = (laid.glyphs.iter()).filter(|glyph| glyph.atlas_info.rect.width() > 0.0);
            assert_eq!(signs.count(), 1, "{text}: {:?}", laid.glyphs);
            assert!(laid.size.x > 8.0, "{text}: {:?}", laid.size);
            app.world_mut().despawn(line);
        }
        assert!(!has_emoji("Ω Пример 手札 \u{e2ca} \u{f0c0} 1/2 #7 →"));
    }

    #[test]
    fn a_name_in_another_script_asks_for_its_face_in_every_language() {
        let faces = |name: &str, own| -> Vec<Lang> {
            let needed = name_faces(name.chars(), own);
            let asked = NAMES.into_iter().zip(needed).filter(|(_, on)| *on);
            asked.map(|(lang, _)| lang).collect()
        };
        let (ja, ko, hans, hant) = (Lang::Ja, Lang::Ko, Lang::ZhHans, Lang::ZhHant);
        assert_eq!(faces("よあけ", None), [ja]);
        assert_eq!(faces("夜明け", None), [ja, hans, hant]);
        assert_eq!(faces("夜明け", Some(ja)), [hans, hant]);
        assert_eq!(faces("よあけ", Some(hans)), [ja], "the kana");
        assert_eq!(faces("하늘", Some(ja)), [ko]);
        assert_eq!(faces("하늘", Some(ko)), []);
        assert_eq!(faces("Луна", None), []);
    }

    #[test]
    fn right_to_left_names_have_ink_in_a_latin_locale() {
        let (mut app, fonts) = crate::face::testing::layout_app();
        speak(&mut app, Lang::De);
        for text in ["ليلى", "נינה"] {
            assert!(needs_rtl_face(text));
            let label = app
                .world_mut()
                .spawn((
                    Text::new(text),
                    TextFont::from(fonts.bold.clone()),
                    TextLayout::no_wrap(),
                ))
                .id();
            app.update();
            app.update();
            let laid = app
                .world()
                .get::<bevy::text::TextLayoutInfo>(label)
                .unwrap();
            assert!(
                laid.glyphs
                    .iter()
                    .filter(|g| g.atlas_info.rect.width() > 0.)
                    .count()
                    >= 3,
                "{text}"
            );
        }
        assert!(!needs_rtl_face("夜明け Нина"));
    }

    #[test]
    fn picker_fonts_cover_all_local_names_before_selection() {
        let data = PICKER.map(bytes);
        let faces = data
            .each_ref()
            .map(|b| swash::FontRef::from_index(b, 0).unwrap().charmap());
        for lang in Lang::SUPPORTED {
            for c in lang.name().chars().filter(|c| *c >= '\u{3000}') {
                assert!(faces.iter().any(|map| map.map(c) != 0), "{lang:?}: {c}");
            }
        }
        assert_eq!(face(Lang::De), None);
        assert_eq!(face(Lang::Ru), None);
    }

    #[test]
    fn full_font_precedes_picker_subset_even_with_the_same_family() {
        let mut app = App::new();
        app.init_resource::<Assets<Font>>()
            .init_resource::<FontCx>()
            .add_systems(Update, bevy::text::load_font_assets_into_font_collection);
        let fonts = {
            let mut assets = app.world_mut().resource_mut::<Assets<Font>>();
            let mut add = |path| assets.add(Font::from_bytes(bytes(path)));
            Fallbacks {
                picker: Some(PICKER.map(&mut add)),
                current: Some((Lang::ZhHans, add(face(Lang::ZhHans).unwrap()))),
                names: default(),
                emoji: None,
                rtl: None,
            }
        };
        app.update();
        app.world_mut()
            .resource_scope(|world, mut cx: Mut<FontCx>| {
                let assets = world.resource::<Assets<Font>>();
                fonts.install(&mut cx, assets);
                let (_, active) = fonts.current.as_ref().unwrap();
                let main = cx
                    .collection
                    .family_id(&assets.get(active).unwrap().alias)
                    .unwrap();
                for tag in [*b"Hani", *b"Hang", *b"Kana"] {
                    let ids: Vec<_> = cx
                        .collection
                        .fallback_families(Script::from_bytes(tag))
                        .collect();
                    assert_eq!(ids.len(), 3);
                    assert_eq!(ids[0], main);
                    assert_ne!(ids[0], ids[1]);
                }
            });
    }

    #[test]
    fn all_translated_cjk_glyphs_are_available_in_the_selected_face() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../baylee-client-core/locales");
        // Every miss in every face, not the first: one run names them all.
        let mut missing = Vec::new();
        for lang in Lang::ALL {
            let Some(file) = face(lang) else { continue };
            let data = bytes(file);
            let map = swash::FontRef::from_index(&data, 0).unwrap().charmap();
            let mut check = |text: &str, source: &str| {
                for c in text.chars().filter(|c| matches!(u32::from(*c), 0x3000..=0xd7ff | 0xf900..=0xfaff | 0xff01..=0xffef | 0x20000..=0x323af)) {
                    if map.map(c) == 0 {
                        missing.push(format!("{source} missing {c} in {file}"));
                    }
                }
            };
            for table in ["interface", "chat", "replay", "server"] {
                for entry in fs::read_dir(root.join(lang.code()).join(table)).unwrap() {
                    let path = entry.unwrap().path();
                    let text = fs::read_to_string(&path).unwrap();
                    check(&text, &path.to_string_lossy());
                }
            }
            for row in include_str!("../../../../data/type-names.tsv").lines() {
                let mut fields = row.split('\t');
                if fields.nth(1) == Some(lang.catalog_code()) {
                    check(fields.next().unwrap(), row);
                }
            }
        }
        assert!(missing.is_empty(), "{missing:#?}");
    }
}
