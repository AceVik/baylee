//! Measure the actual German controls with Bevy and the bundled typefaces.
use baylee_client_kit::{InputClass, Role, fonts::UiFonts};
use baylee_client_table::{
    settings::ClientSettings,
    shellkit::{
        KitHolds,
        focus::{Activated, Stop},
    },
    ui_button::UiButtonPlugin,
};
use baylee_world_client_core::WorldClient;
use baylee_world_protocol::{Event as UpdateEvent, Item, Notice, Offer, People};
use bevy::{
    camera::{ComputedCameraValues, RenderTargetInfo},
    prelude::*,
    window::{PrimaryWindow, WindowResolution},
};

use super::{control, press, show, snapshot, words};
use crate::WorldUiPlugin;

pub(crate) fn layout(size: UVec2) -> App {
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

pub(crate) fn bounds(world: &World, entity: Entity) -> Rect {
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
    let size = world
        .query::<&Window>()
        .single(world)
        .expect("window")
        .size();
    let mut buttons = world.query::<(Entity, &Stop)>();
    for (entity, stop) in buttons.iter(world) {
        let rect = bounds(world, entity);
        assert!(
            rect.width() >= 35. && rect.height() >= 35.,
            "small {stop:?} {rect:?}"
        );
        assert!(
            rect.min.cmpge(Vec2::ZERO).all() && rect.max.cmple(size).all(),
            "off-screen {stop:?} {rect:?}"
        );
        if matches!(
            stop.id,
            "people" | "deck-after" | "offers" | "equipment" | "height" | "fullness"
        ) {
            let mut cursor = entity;
            while let Some(parent) = world.get::<ChildOf>(cursor) {
                cursor = parent.parent();
                if world.get::<Role>(cursor) == Some(&Role::Scroll) {
                    let clip = bounds(world, cursor);
                    assert!(
                        clip.contains(rect.center()),
                        "clipped {stop:?} {rect:?} in {clip:?}"
                    );
                    if matches!(stop.id, "height" | "fullness") {
                        assert!(
                            rect.min.x >= clip.min.x + 10. && rect.max.y <= clip.max.y,
                            "clipped slider {stop:?} {rect:?} in {clip:?}"
                        );
                    }
                }
            }
        }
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
        // A disabled shop control also owns an initially hidden tooltip
        // containing the reason already printed in the offer.
        .find(|(text, _, layout, _)| text.0 == label && !layout.glyphs.is_empty())
        .unwrap_or_else(|| panic!("missing visible label {label}"));
    let FontSize::Px(size) = font.font_size else {
        panic!("expected a logical font size")
    };
    assert!(
        layout.size.y <= size * 1.6,
        "{label} wrapped in {:?}",
        node.size()
    );
    assert!(
        layout.size.x <= node.size().x + 1.,
        "{label} overflows its node ({:?} in {:?})",
        layout.size,
        node.size()
    );
}

#[test]
fn editor_and_play_controls_fit_the_desktop_floor() {
    check_layout(UVec2::new(1280, 720));
}

#[test]
fn editor_and_play_controls_fit_full_hd() {
    check_layout(UVec2::new(1920, 1080));
}

fn check_layout(size: UVec2) {
    let mut game = layout(size);
    show(&mut game, UpdateEvent::Create);
    check_bounds(&mut game);
    for label in [
        "Deine Figur",
        "Mensch",
        "Katzenvolk",
        "Elf",
        "Zwerg",
        "Größe",
        "100 %",
        "Körperfülle",
        "Schlank – Kräftig",
    ] {
        one_line(&mut game, label);
    }
    let submit = control(&mut game, "enter", 0).unwrap();
    let swatch = control(&mut game, "cloak", 5).unwrap();
    let deck = control(&mut game, "deck-after", 0).unwrap();
    assert!(bounds(game.world(), submit).min.y > bounds(game.world(), deck).max.y);
    assert!(bounds(game.world(), swatch).max.x < size.as_vec2().x / 2.);
    let mut view = snapshot();
    view.quest.as_mut().unwrap().title.de = "Eine dunkle Brücke".into();
    view.me.starter = 1;
    view.me.inventory = vec![Item::Band, Item::Charm];
    view.me.equipped.push(Item::Charm);
    show(&mut game, UpdateEvent::View(view));
    check_bounds(&mut game);
    one_line(&mut game, "Eine dunkle Brücke");
    show(&mut game, UpdateEvent::Dialogue(18));
    check_bounds(&mut game);
    for label in [
        "+7 Gold",
        "Pfadstiefel",
        "5 Gold",
        "16 Gold",
        "Im Besitz",
        "Dir fehlt Gold.",
    ] {
        one_line(&mut game, label);
    }
    press(&mut game, "close", 0);
    press(&mut game, "inventory", 0);
    show(&mut game, UpdateEvent::Notice(Notice::Purchased));
    check_bounds(&mut game);
    for label in [
        "Im Inventar verstaut.",
        "Treue Garde",
        "Start-LeP  13",
        "Siege  0",
        "Erledigte Aufträge  0",
        "Ausrüstung",
        "Laternenamulett",
        "Angelegt",
        "Ablegen",
        "Anlegen",
        "Freier Platz",
        "Nera",
        "16 Gold",
    ] {
        one_line(&mut game, label);
    }
    let band = control(&mut game, "equipment", 0).unwrap();
    let charm = control(&mut game, "equipment", 1).unwrap();
    assert!(bounds(game.world(), band).max.x < bounds(game.world(), charm).min.x);
    assert!(control(&mut game, "equipment", 2).is_none());
    check_first_purchase(&mut game);
    check_full_bag(&mut game);
}

// The first purchase leaves one equipped item beside two local offers.
// Check the labels in their own tiles, not copies in the log or a tooltip.
fn check_first_purchase(game: &mut App) {
    let mut view = snapshot();
    view.me.appearance.people = People::Catfolk;
    view.me.gold = 7;
    view.me.starter = 1;
    view.me.inventory = vec![Item::Band];
    view.me.equipped = vec![Item::Band];
    view.actors[0].id = view.me.id;
    view.actors[0].name = "Liora".into();
    view.npcs[0].name = words("Fen");
    view.npcs[0].offers[1].price = 12;
    for (id, name, item, price) in [
        (4, "Sol", Item::Charm, 9),
        (13, "Schuster Jan", Item::Boots, 8),
    ] {
        let mut merchant = view.npcs[0].clone();
        merchant.id = id;
        merchant.name = words(name);
        merchant.offers = vec![Offer { item, price }];
        view.npcs.push(merchant);
    }
    show(game, UpdateEvent::View(view));
    check_bounds(game);
    for label in [
        "Tauring",
        "Laternenamulett",
        "Pfadstiefel",
        "Bernsteinmantel",
        "Nachtfederplatten",
        "Morgenkrone",
        "Sternenkapuze",
        "+1 Startleben",
        "+2 Startleben",
        "Kampfbeute",
        "Sol",
        "9 Gold",
        "Schuster Jan",
        "8 Gold",
    ] {
        one_line(game, label);
        let world = game.world_mut();
        let mut labels = world.query::<(Entity, &Text, &ChildOf)>();
        let mut count = 0;
        for (entity, text, parent) in labels.iter(world) {
            if text.0 != label || world.get::<Role>(parent.parent()) != Some(&Role::Tile) {
                continue;
            }
            count += 1;
            let rect = bounds(world, entity);
            assert!(
                rect.width() > 100. && rect.height() > 12.,
                "{label} collapsed to {rect:?}"
            );
            let mut cursor = entity;
            while let Some(ancestor) = world.get::<ChildOf>(cursor) {
                cursor = ancestor.parent();
                if matches!(world.get::<Role>(cursor), Some(Role::Scroll | Role::Tile)) {
                    let clip = bounds(world, cursor);
                    assert!(
                        clip.contains(rect.min + Vec2::ONE) && clip.contains(rect.max - Vec2::ONE),
                        "{label} is clipped at {rect:?} in {clip:?}"
                    );
                }
            }
        }
        assert_eq!(
            count,
            match label {
                "+1 Startleben" => 5,
                "+2 Startleben" => 2,
                "Kampfbeute" => 4,
                _ => 1,
            },
            "pack label {label}"
        );
    }
}

// The offscreen camera can arrive a frame after opening the panel. Its
// image must replace the fallback without displacing either row of buttons.
fn check_full_bag(game: &mut App) {
    let mut view = snapshot();
    view.me.name = "Liora".into();
    view.me.inventory = Item::ALL.into();
    view.me.equipped = vec![
        Item::Band,
        Item::Charm,
        Item::Boots,
        Item::Crown,
        Item::Mantle,
    ];
    show(game, UpdateEvent::View(view));
    let portrait = game
        .world_mut()
        .resource_mut::<Assets<Image>>()
        .add(Image::default());
    game.insert_resource(baylee_client_world::CharacterPortrait(portrait.clone()));
    check_bounds(game);
    let world = game.world_mut();
    let mut images = world.query::<(Entity, &ImageNode)>();
    let (figure, _) = images
        .iter(world)
        .find(|(_, image)| image.image == portrait)
        .expect("paper doll");
    let rect = bounds(world, figure);
    assert!(
        rect.height() >= 300. && rect.width() >= 170.,
        "small portrait {rect:?}"
    );
    assert!(
        (rect.width() / rect.height() - 360. / 620.).abs() < 0.01,
        "stretched portrait {rect:?}"
    );
    for label in [
        "Liora",
        "Start-LeP  18",
        "Start-LeP  18 → 19",
        "Start-LeP  18 → 17",
        "Wechseln",
    ] {
        one_line(game, label);
    }
    for index in 0..7 {
        let button = control(game, "equipment", index).expect("equipment control");
        let action = bounds(game.world(), button);
        assert!(
            rect.max.x < action.min.x,
            "button {action:?} covers portrait {rect:?}"
        );
    }
}
