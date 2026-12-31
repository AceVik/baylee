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
use baylee_world_protocol::{BAG_SIZE, Event as UpdateEvent, Item, Notice, People};
use bevy::{
    camera::{ComputedCameraValues, RenderTargetInfo},
    prelude::*,
    window::{PrimaryWindow, WindowResolution},
};

use super::{control, press, show, snapshot};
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
            "people"
                | "deck-after"
                | "offers"
                | "equipment"
                | "height"
                | "fullness"
                | "age"
                | "sculpt"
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
                    if matches!(stop.id, "height" | "fullness" | "age") {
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
pub(crate) fn one_line(game: &mut App, label: &str) {
    one_line_where(game, label, |_, _| true);
}

pub(crate) fn one_line_where(
    game: &mut App,
    label: &str,
    matches: impl Fn(&World, Entity) -> bool,
) {
    use bevy::text::{FontSize, TextLayoutInfo};
    let world = game.world_mut();
    let mut labels = world.query::<(Entity, &Text, &TextFont, &TextLayoutInfo, &ComputedNode)>();
    let (_, _, font, layout, node) = labels
        .iter(world)
        // A disabled shop control also owns an initially hidden tooltip
        // containing the reason already printed in the offer.
        .find(|(id, text, _, layout, _)| {
            text.0 == label && !layout.glyphs.is_empty() && matches(world, *id)
        })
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

#[test]
fn guild_reputation_and_directory_labels_fit_the_sheet() {
    use baylee_world_protocol::{Guild, GuildMember, GuildView};
    let mut game = layout(UVec2::new(1280, 720));
    let view = snapshot();
    let me = view.me.id;
    show(&mut game, UpdateEvent::View(view));
    press(&mut game, "inventory", 0);
    press(&mut game, "guild", 0);
    game.update();
    for label in ["Gilde gründen", "Waldläufer", "Händlerrabatt  0 %"] {
        one_line(&mut game, label);
    }
    show(
        &mut game,
        UpdateEvent::Guild(GuildView {
            me,
            guild: Some(Guild {
                id: uuid::Uuid::now_v7(),
                name: "Blaues Blatt".into(),
                members: vec![GuildMember {
                    id: me,
                    name: "Sol".into(),
                    online: true,
                }],
            }),
            ..default()
        }),
    );
    game.update();
    for label in ["Mitglieder", "Gildenleitung", "In deiner Region"] {
        one_line(&mut game, label);
    }
}

#[test]
fn expedition_commander_and_experience_fit_the_profile() {
    use baylee_world_protocol::decks::expedition;
    for size in [UVec2::new(1280, 720), UVec2::new(1920, 1080)] {
        let mut game = layout(size);
        let mut view = snapshot();
        view.me.starter = 1;
        view.me.decks = [0, 1, 2].map(|slot| expedition::starter(slot, 40).unwrap().to_vec());
        show(&mut game, UpdateEvent::View(view));
        check_bounds(&mut game);
        for label in [
            "Loran of the Third Path · 40 Karten",
            "Stufe 1",
            "0 / 100 EP",
        ] {
            one_line(&mut game, label);
        }
    }
}

fn check_layout(size: UVec2) {
    let mut game = layout(size);
    show(&mut game, UpdateEvent::Create);
    check_bounds(&mut game);
    for label in [
        "Deine Figur",
        "Thrun, the Last Troll",
        "Mensch",
        "Katzenvolk",
        "Elf",
        "Zwerg",
        "Kitsune",
        "Meervolk",
        "Vampir",
        "Maximale LeP  5",
        "Vitalität  4",
        "4 ist der Durchschnitt",
        "Sichtbares Alter",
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
    let mut cursor = deck;
    while let Some(parent) = game.world().get::<ChildOf>(cursor) {
        cursor = parent.parent();
        assert_ne!(game.world().get::<Role>(cursor), Some(&Role::Scroll));
    }
    assert!(bounds(game.world(), submit).min.y > bounds(game.world(), deck).max.y);
    assert!(bounds(game.world(), swatch).min.x > size.as_vec2().x / 2.);
    let mut view = snapshot();
    view.quest.as_mut().unwrap().title.de = "Eine dunkle Brücke".into();
    view.me.starter = 1;
    view.me.inventory = vec![Item::Band, Item::Charm];
    view.me.equipped.push(Item::Charm);
    let starting_life = format!("Startleben  {}", view.me.current_life());
    let quest_gold = format!("+{} Gold", view.me.quest_gold(7));
    let quest_xp = format!(
        "+{} EP",
        view.me.boosted_xp(baylee_world_protocol::rpg::quest_xp())
    );
    show(&mut game, UpdateEvent::View(view));
    check_bounds(&mut game);
    one_line(&mut game, "Eine dunkle Brücke");
    let report = control(&mut game, "report", 0).unwrap();
    let map = control(&mut game, "map", 0).unwrap();
    let report = bounds(game.world(), report);
    let map = bounds(game.world(), map);
    assert!(
        report.max.x < map.min.x,
        "report {report:?} over map {map:?}"
    );
    assert!((report.min.y - map.min.y).abs() <= 1.);
    show(&mut game, UpdateEvent::Dialogue(18));
    check_bounds(&mut game);
    press(&mut game, "quest-detail", 0);
    check_bounds(&mut game);
    for label in [
        &quest_gold,
        &quest_xp,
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
        "Kauf abgeschlossen.",
        "Treue Garde",
        &starting_life,
        "Siege  0",
        "Erledigte Aufträge  0",
        "Ausrüstung",
        "Angelegt",
        "Beutel 1",
        "Beutel 2",
        "1 / 32",
        "Freier Platz",
    ] {
        one_line(&mut game, label);
    }
    let band = control(&mut game, "equipment", 0).unwrap();
    let charm = control(&mut game, "equipment", 1).unwrap();
    assert!(bounds(game.world(), charm).max.x < bounds(game.world(), band).min.x);
    assert!(control(&mut game, "equipment", 2).is_none());
    check_first_purchase(&mut game);
    check_full_bag(&mut game);
}

// One worn piece leaves every bag slot free. Empty sockets remain
// drop targets and no longer contain silhouettes of unowned gear.
fn check_first_purchase(game: &mut App) {
    let mut view = snapshot();
    view.me.appearance.people = People::Catfolk;
    view.me.gold = 7;
    view.me.starter = 1;
    view.me.inventory = vec![Item::Band];
    view.me.equipped = vec![Item::Band];
    show(game, UpdateEvent::View(view));
    check_bounds(game);
    one_line(game, "0 / 32");
    one_line(game, "Angelegt");
    let world = game.world_mut();
    let mut tiles = world.query::<(Entity, &Role)>();
    let mut slots = Vec::new();
    for (entity, role) in tiles.iter(world) {
        if *role != Role::Tile {
            continue;
        }
        let rect = bounds(world, entity);
        assert!(rect.width() >= 40. && rect.height() >= 40., "slot {rect:?}");
        assert!(
            slots
                .iter()
                .all(|other: &Rect| !other.contains(rect.center())),
            "overlap {rect:?}"
        );
        let mut cursor = entity;
        while let Some(ancestor) = world.get::<ChildOf>(cursor) {
            cursor = ancestor.parent();
            if world.get::<Role>(cursor) == Some(&Role::Scroll) {
                let clip = bounds(world, cursor);
                assert!(
                    clip.contains(rect.min + Vec2::ONE) && clip.contains(rect.max - Vec2::ONE),
                    "slot {rect:?} clipped by {clip:?}"
                );
            }
        }
        slots.push(rect);
    }
    assert_eq!(slots.len(), BAG_SIZE);
}

// The offscreen camera can arrive a frame after opening the panel. Its
// image must replace the fallback without displacing either row of buttons.
fn check_full_bag(game: &mut App) {
    let mut view = snapshot();
    view.me.name = "Liora".into();
    view.me.inventory = Item::ALL
        .into_iter()
        .filter(|item| item.card().is_none())
        .collect();
    view.me.equipped = vec![
        Item::Band,
        Item::Charm,
        Item::Boots,
        Item::Crown,
        Item::Mantle,
    ];
    assert!(view.me.grant(Item::Band));
    assert!(view.me.grant(Item::Charm));
    let starting_life = format!("Startleben  {}", view.me.current_life());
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
    for label in ["Liora", &starting_life, "32 / 32"] {
        one_line(game, label);
    }
    for index in 0..7 {
        let button = control(game, "equipment", index).expect("equipment control");
        let action = bounds(game.world(), button);
        assert!(
            rect.max.x <= action.min.x || rect.min.x >= action.max.x,
            "button {action:?} covers portrait {rect:?}"
        );
    }
}
