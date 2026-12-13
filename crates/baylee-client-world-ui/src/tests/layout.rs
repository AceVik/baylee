//! Measure the actual German controls with Bevy and the bundled typefaces.
use baylee_client_kit::{InputClass, fonts::UiFonts};
use baylee_client_table::{
    settings::ClientSettings,
    shellkit::{
        KitHolds,
        focus::{Activated, Stop},
    },
    ui_button::UiButtonPlugin,
};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Event as UpdateEvent, Item, Notice};
use bevy::{
    camera::{ComputedCameraValues, RenderTargetInfo},
    prelude::*,
    window::{PrimaryWindow, WindowResolution},
};

use super::{control, press, show, snapshot};
use crate::WorldUiPlugin;

fn layout() -> App {
    let mut game = App::new();
    game.add_plugins((
        MinimalPlugins,
        bevy::asset::AssetPlugin::default(),
        bevy::text::TextPlugin,
        bevy::ui::UiPlugin,
        bevy::window::WindowPlugin {
            primary_window: None,
            ..default()
        },
        bevy::input::InputPlugin,
        bevy::picking::DefaultPickingPlugins,
    ));
    game.init_asset::<Image>()
        .init_asset::<bevy::image::TextureAtlasLayout>();
    let fonts = {
        let mut store = game.world_mut().resource_mut::<Assets<Font>>();
        let mut load = |name: &str| {
            let path = format!(
                "{}/../baylee-client/assets/fonts/{name}",
                env!("CARGO_MANIFEST_DIR")
            );
            store.add(Font::from_bytes(std::fs::read(path).expect(name)))
        };
        UiFonts {
            text: load("AlegreyaSans-Regular.ttf"),
            medium: load("AlegreyaSans-Medium.ttf"),
            bold: load("AlegreyaSans-Bold.ttf"),
            icons: load("fa-solid-900.ttf"),
            serif: load("Faustina.ttf"),
            ..default()
        }
    };
    game.insert_resource(fonts)
        .insert_resource(ClientSettings {
            lang: "de".into(),
            ..default()
        })
        .init_resource::<KitHolds>()
        .init_resource::<InputClass>()
        .init_resource::<WorldClient>()
        .add_message::<Activated>()
        .add_plugins((UiButtonPlugin, WorldUiPlugin));
    let size = UVec2::new(1280, 720);
    game.world_mut().spawn((
        Window {
            resolution: WindowResolution::new(size.x, size.y).with_scale_factor_override(1.),
            ..default()
        },
        PrimaryWindow,
    ));
    game.world_mut().spawn((
        Camera2d,
        bevy::ui::IsDefaultUiCamera,
        Camera {
            computed: ComputedCameraValues {
                target_info: Some(RenderTargetInfo {
                    physical_size: size,
                    scale_factor: 1.,
                }),
                ..default()
            },
            ..default()
        },
    ));
    game
}

fn bounds(world: &World, entity: Entity) -> Rect {
    let node = world.get::<ComputedNode>(entity).expect("layout");
    let (_, _, center) = world
        .get::<UiGlobalTransform>(entity)
        .expect("transform")
        .to_scale_angle_translation();
    Rect::from_center_size(center, node.size())
}

fn check_bounds(game: &mut App) {
    game.update();
    game.update();
    let world = game.world_mut();
    let mut buttons = world.query::<(Entity, &Stop)>();
    for (entity, stop) in buttons.iter(world) {
        let rect = bounds(world, entity);
        assert!(
            rect.width() >= 35. && rect.height() >= 35.,
            "small {stop:?} {rect:?}"
        );
        assert!(
            rect.min.x >= 0. && rect.min.y >= 0. && rect.max.x <= 1280. && rect.max.y <= 720.,
            "off-screen {stop:?} {rect:?}"
        );
    }
}

// Checking a control's hit area misses a label whose width collapsed to
// the longest word. Inspect the glyph layout at the default text step too.
fn one_line(game: &mut App, label: &str) {
    use bevy::text::{FontSize, TextLayoutInfo};
    let world = game.world_mut();
    let mut labels = world.query::<(&Text, &TextFont, &TextLayoutInfo, &ComputedNode)>();
    let (_, font, layout, node) = labels
        .iter(world)
        .find(|(text, ..)| text.0 == label)
        .unwrap_or_else(|| panic!("missing label {label}"));
    let FontSize::Px(size) = font.font_size else {
        panic!("expected a logical font size")
    };
    assert!(!layout.glyphs.is_empty(), "{label} must be visible");
    assert!(
        layout.size.y <= size * 1.6,
        "{label} wrapped in {:?}",
        node.size()
    );
    assert!(
        layout.size.x <= node.size().x + 1.,
        "{label} overflows its node"
    );
}

#[test]
fn editor_and_play_controls_fit_the_desktop_floor() {
    let mut game = layout();
    show(&mut game, UpdateEvent::Create);
    check_bounds(&mut game);
    one_line(&mut game, "Deine Figur");
    let submit = control(&mut game, "enter", 0).unwrap();
    let swatch = control(&mut game, "cloak", 5).unwrap();
    let deck = control(&mut game, "deck-after", 0).unwrap();
    assert!(bounds(game.world(), submit).min.y > bounds(game.world(), deck).max.y);
    assert!(bounds(game.world(), swatch).max.x < 640.);
    let mut view = snapshot();
    view.quest.as_mut().unwrap().title.de = "Eine dunkle Brücke".into();
    view.me.starter = 1;
    view.me.inventory.push(Item::Charm);
    view.me.equipped.push(Item::Charm);
    show(&mut game, UpdateEvent::View(view));
    check_bounds(&mut game);
    one_line(&mut game, "Eine dunkle Brücke");
    show(&mut game, UpdateEvent::Dialogue(18));
    check_bounds(&mut game);
    one_line(&mut game, "+7 Gold");
    one_line(&mut game, "Pfadstiefel");
    press(&mut game, "close", 0);
    press(&mut game, "inventory", 0);
    show(&mut game, UpdateEvent::Notice(Notice::Purchased));
    check_bounds(&mut game);
    for label in [
        "Im Inventar verstaut.",
        "Treue Garde",
        "Start-LeP  13",
        "Siege  0",
    ] {
        one_line(&mut game, label);
    }
}
