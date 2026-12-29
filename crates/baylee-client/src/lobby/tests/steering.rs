//! Every control of every screen by a direction alone (`docs/input.md`): what
//! no step leads to, a controller cannot reach. Laid out with the shipped
//! faces, at a desk and on the two telephones the pictures are taken at.

use std::collections::BTreeSet;

use baylee_client_core::settings_map::Section;
use bevy::camera::RenderTargetInfo;
use bevy::ecs::system::RunSystemOnce;

use super::*;
use crate::shellkit::focus::spatial::leads;

/// The front door with the interface laid out, in a window of this size.
fn front_door((wide, high): (f32, f32)) -> App {
    let mut app = headless();
    app.add_plugins((
        bevy::asset::AssetPlugin::default(),
        bevy::text::TextPlugin,
        bevy::ui::UiPlugin,
        bevy::window::WindowPlugin {
            primary_window: None,
            ..default()
        },
        bevy::input::InputPlugin,
        bevy::picking::DefaultPickingPlugins,
    ))
    .init_asset::<Image>()
    .init_asset::<bevy::image::TextureAtlasLayout>();
    let mut store = app.world_mut().resource_mut::<Assets<Font>>();
    let mut load = |file: &str| {
        let path = format!("{}/assets/fonts/{file}", env!("CARGO_MANIFEST_DIR"));
        store.add(Font::from_bytes(std::fs::read(path).expect(file)))
    };
    let fonts = UiFonts {
        text: load("AlegreyaSans-Regular.ttf"),
        medium: load("AlegreyaSans-Medium.ttf"),
        bold: load("AlegreyaSans-Bold.ttf"),
        icons: load("fa-solid-900.ttf"),
        signs: load("BayleeSigns.ttf"),
        ..default()
    };
    app.insert_resource(fonts);
    let size = Vec2::new(wide, high);
    app.add_systems(PreUpdate, move |mut cameras: Query<&mut Camera>| {
        for mut camera in &mut cameras {
            camera.computed.target_info = Some(RenderTargetInfo {
                physical_size: size.as_uvec2(),
                scale_factor: 1.0,
            });
        }
    });
    sized(&mut app, wide);
    let mut windows = app.world_mut().query::<&mut Window>();
    for mut window in windows.iter_mut(app.world_mut()) {
        window.resolution.set(wide, high);
    }
    app
}

/// The same with somebody signed in.
fn laid_out(window: (f32, f32)) -> App {
    let mut app = front_door(window);
    stocked(&mut app);
    settle(&mut app);
    app
}

/// The stops of what is on show that some other one cannot be walked to from.
fn cut_off(app: &mut App) -> Vec<String> {
    for _ in 0..4 {
        app.update();
    }
    let graph = app.world_mut().run_system_once(leads).expect("the steps");
    assert!(graph.len() > 1, "nothing was laid out");
    let named = |at: usize| format!("{}.{}", graph[at].0.id, graph[at].0.item);
    let to = |at: usize| {
        graph[at]
            .1
            .iter()
            .flatten()
            .filter_map(|stop| graph.iter().position(|(other, _)| other == stop))
            .collect::<Vec<_>>()
    };
    let reached = |from: usize, backwards: bool| {
        let mut seen = BTreeSet::from([from]);
        let mut left = vec![from];
        while let Some(at) = left.pop() {
            let next = if backwards {
                (0..graph.len())
                    .filter(|other| to(*other).contains(&at))
                    .collect()
            } else {
                to(at)
            };
            left.extend(next.into_iter().filter(|next| seen.insert(*next)));
        }
        seen
    };
    let (there, back) = (reached(0, false), reached(0, true));
    (0..graph.len())
        .filter(|at| !there.contains(at) || !back.contains(at))
        .map(named)
        .collect()
}

/// Walks one window through the screens and says where a control is cut off.
fn walk_the_screens(window: (f32, f32)) {
    let mut cut = Vec::new();
    let mut note = |screen: String, app: &mut App| {
        let off = cut_off(app);
        if !off.is_empty() {
            cut.push(format!("{screen}: {}", off.join(" ")));
        }
    };
    note("the front door".into(), &mut front_door(window));
    let mut app = laid_out(window);
    note("play".into(), &mut app);
    press(&mut app, Press::Play(PlayPress::CreateTable));
    note("a new table".into(), &mut app);
    let mut app = laid_out(window);
    to_decks(&mut app);
    note("decks".into(), &mut app);
    let mut state = app.world_mut().resource_mut::<LobbyState>();
    state.build = crate::buildui::BuildUi::opened();
    state.lobby.build_deck();
    state.lobby.builder_mut().add(0, Zone::Main);
    note("the deck builder".into(), &mut app);
    let mut app = laid_out(window);
    press(&mut app, Press::Settings(SettingsPress::OpenSettings));
    for section in Section::ALL {
        press(&mut app, Press::Settings(SettingsPress::Section(section)));
        note(format!("settings {section:?}"), &mut app);
    }
    assert!(cut.is_empty(), "{}", cut.join("\n"));
}

#[test]
fn every_control_can_be_walked_to_at_a_desk() {
    walk_the_screens((1280.0, 720.0));
}

#[test]
fn every_control_can_be_walked_to_on_a_long_phone() {
    walk_the_screens((915.0, 412.0));
}

#[test]
fn every_control_can_be_walked_to_on_a_phone() {
    walk_the_screens((844.0, 390.0));
}
