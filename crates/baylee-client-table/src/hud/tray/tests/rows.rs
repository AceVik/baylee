//! The rows of the list, laid out with the shipped fonts.

use super::*;
use baylee_client_core::browser::Line;
use baylee_core::color::{Color as ManaColor, ColorSet};

const NAME: &str = "Sea Gate Loremaster";

fn row_of(id: u32, name: &str) -> BrowseRow {
    BrowseRow {
        id: ObjectId::new(id, 0),
        name: name.to_string(),
        art: None,
        zone: BrowseZone::Graveyard(PlayerId::new(0)),
        standing: baylee_client_core::browser::RowStanding::default(),
        place: None,
        pile: None,
        mana_value: 5,
        types: baylee_core::types::TypeSet::EMPTY,
        colors: ColorSet::of(ManaColor::Blue),
        token: false,
        marks: baylee_client_core::browser::RowMarks::default(),
        time: None,
        symbols: None,
        often: None,
        secret: None,
    }
}

/// A list `width` wide with `line` in it, laid out, and the words of each
/// line with the box that clips it.
fn laid(line: &Line, width: f32, asked: bool) -> (App, Entity, Vec<(String, Rect)>) {
    bevy::tasks::IoTaskPool::get_or_init(Default::default);
    let view = ViewBuilder::new(2)
        .with_graveyard(0, vec![printed(10, 0, NAME, 1)])
        .build();
    let texts = crate::cardtext::CardTexts::default();
    let mode = crate::face::FaceMode::default();
    let settings = crate::settings::ClientSettings::default();
    let faces = crate::hud::FaceCtx {
        view: Some(&view),
        texts: &texts,
        mode: &mode,
        settings: &settings,
        widths: crate::face::Widths::of(None),
    };
    let browser = Browser::default();
    let table = statics();
    let (mut app, fonts) = crate::face::tests::layout_app();
    let assets = app.world().resource::<AssetServer>().clone();
    let mut textures = {
        let mut images = app.world_mut().resource_mut::<Assets<Image>>();
        CardTextures::new(&mut images, 1 << 20)
    };
    app.world_mut().spawn(Window {
        resolution: bevy::window::WindowResolution::new(1280, 720).with_scale_factor_override(1.0),
        ..default()
    });
    app.world_mut().spawn(Camera2d);
    let list = app
        .world_mut()
        .spawn(Node {
            width: px(width),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    super::super::rows::spawn_rows(
        &mut app.world_mut().commands(),
        list,
        std::slice::from_ref(line),
        false,
        &GridCtx {
            came: &marks::NO_ARRIVALS,
            lang: Lang::De,
            browser: &browser,
            interaction: None,
            view: &view,
            statics: &table,
            fonts: &fonts,
            assets: &assets,
            faces: &faces,
            measure: width - 2.0 * TRAY_SIDE,
            side: TRAY_SIDE,
            asked,
            several: asked,
            large: None,
            often: None,
            lit: &[],
        },
        &mut Stores {
            textures: &mut textures,
            cards: &mut None,
        },
    );
    app.world_mut().flush();
    for _ in 0..3 {
        app.update();
    }
    let mut lines = app
        .world_mut()
        .query_filtered::<(&Text, Option<&Children>, &ChildOf), With<Text>>();
    let seen = lines
        .iter(app.world())
        .map(|(text, runs, boxed)| {
            let runs = runs
                .into_iter()
                .flatten()
                .filter_map(|run| app.world().get::<TextSpan>(*run))
                .map(|run| run.0.as_str());
            let words = std::iter::once(text.0.as_str()).chain(runs).collect();
            let node = app.world().get::<ComputedNode>(boxed.parent()).unwrap();
            let middle = app
                .world()
                .get::<bevy::ui::UiGlobalTransform>(boxed.parent())
                .unwrap()
                .translation;
            (words, Rect::from_center_size(middle, node.size()))
        })
        .collect();
    let row = app.world().get::<Children>(list).unwrap()[0];
    (app, row, seen)
}

/// Only the name gives way on a row, and it never gives way entirely: a
/// library was once searched without one name to read. At every width a dialog
/// can have it keeps the room of ten characters, its type stands under it, and
/// the row is as high as every other.
#[test]
fn a_row_keeps_its_name_at_every_width() {
    for width in [
        Placement::MIN_W - 44.0,
        420.0,
        503.0,
        720.0,
        Placement::DEFAULT_W,
    ] {
        for asked in [false, true] {
            let line = Line::of(row_of(10, NAME));
            let (app, row, seen) = laid(&line, width, asked);
            let find = |what: &dyn Fn(&str) -> bool| {
                seen.iter()
                    .find(|(text, _)| what(text))
                    .map_or_else(|| panic!("{width}: missing in {seen:?}"), |(_, at)| *at)
            };
            let name = find(&|text| text.starts_with("Sea Gate"));
            assert!(name.width() >= TRAY_NAME_MIN, "{width}: {name:?}");
            let kind = find(&|text| text.contains("Creature") || text.contains("Kreatur"));
            assert!(kind.min.y >= name.max.y - 1.0, "{width}: under it");
            assert!((kind.min.x - name.min.x).abs() < 1.0, "{width}: {kind:?}");
            let slot = app.world().get::<ComputedNode>(row).unwrap().size().y;
            assert!(
                (slot + 4.0 - TRAY_ROW_H).abs() <= 1.0,
                "{width}: {slot} high"
            );
        }
    }
}

/// Of several equal cards a question that takes more than one says how many
/// are taken, and each of the two buttons is there only where it can do
/// something.
#[test]
fn several_equal_cards_are_counted_on_their_line() {
    let mut row = row_of(10, NAME);
    row.standing.selectable = true;
    let mut line = Line {
        copies: (10..14).map(|id| ObjectId::new(id, 0)).collect(),
        taken: 0,
        row,
    };
    for (taken, steps) in [(0, vec![true]), (2, vec![false, true]), (4, vec![false])] {
        line.taken = taken;
        let (mut app, _, seen) = laid(&line, 700.0, true);
        let said = format!("{taken}/4");
        assert!(seen.iter().any(|(text, _)| *text == said), "{seen:?}");
        assert!(seen.iter().any(|(text, _)| text == "\u{d7}4"), "{seen:?}");
        let mut found: Vec<bool> = app
            .world_mut()
            .query::<&TrayStep>()
            .iter(app.world())
            .map(|step| step.more)
            .collect();
        found.sort_unstable();
        assert_eq!(found, steps, "{taken} taken");
    }
    let (mut app, ..) = laid(&line, 700.0, false);
    let steps = app
        .world_mut()
        .query::<&TrayStep>()
        .iter(app.world())
        .count();
    assert_eq!(steps, 0, "nothing is counted while looking");
}
