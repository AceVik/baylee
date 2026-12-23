//! Fallback glyphs for the interface. All languages can display the names
//! in the picker. Only the selected locale needs a larger font. Using the
//! font collection keeps the normal single-handle text path allocation-free.

use baylee_client_core::Lang;
use bevy::{prelude::*, text::FontCx};
use parlance::Script;

use crate::settings::ClientSettings;

const PICKER: [&str; 2] = [
    "fonts/NotoSans-picker-han.ttf",
    "fonts/NotoSans-picker-hangul.ttf",
];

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
        let mut families = [None; 3];
        let handles = self
            .current
            .iter()
            .map(|(_, f)| f)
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

pub(crate) fn register(
    settings: Res<ClientSettings>,
    server: Res<AssetServer>,
    mut fonts: Local<Fallbacks>,
    assets: Res<Assets<Font>>,
    mut cx: ResMut<FontCx>,
    mut labels: Query<&mut TextFont>,
) {
    let before = fonts.current.as_ref().map(|(lang, _)| *lang);
    if settings.is_changed() || fonts.picker.is_none() {
        fonts.select(&server, Lang::of(&settings.lang));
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
