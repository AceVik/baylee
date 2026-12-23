//! The small entries as they are laid out, with the real fonts.

#[allow(clippy::wildcard_imports)]
use super::*;
use crate::shellkit::focus::Stop;
use crate::shellkit::header::testing::{bounds, layout_app};
use crate::shellkit::{ShellMetrics, TextSize, Viewport};
use baylee_client_core::Lang;
use baylee_client_core::lobby::LobbyEvent;

/// Languages whose letters the test's own fonts have.
const LANGS: [Lang; 7] = [
    Lang::En,
    Lang::De,
    Lang::Fr,
    Lang::Es,
    Lang::It,
    Lang::PtBr,
    Lang::Ru,
];

/// A window and how wide its lane is inside.
const LANES: [(f32, f32, f32); 5] = [
    (1920., 1080., 540.),
    (1280., 720., 375.),
    (900., 700., 263.),
    (844., 390., 252.),
    (667., 375., 200.),
];

/// Side by side or one under the other: the two are as wide as each other,
/// stand inside their pane, and no word is cut.
#[test]
fn draft_and_planes_look_equal_and_whole_at_every_width_and_language() {
    let (mut app, fonts) = layout_app();
    let mut beside = 0;
    for lang in LANGS {
        for (width, height, lane) in LANES {
            let mut state = LobbyState::from_settings(crate::settings::ClientSettings::default());
            state.lobby.set_lang(lang);
            let _ = state.lobby.apply(LobbyEvent::LoggedIn {
                token: "test-token".to_string(),
                username: None,
            });
            let kit = Kit {
                fonts: &fonts,
                m: ShellMetrics::of(Viewport::desktop(width, height), TextSize::M),
                language: lang,
            };
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(lane),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            small(&mut commands, root, &state, kit);
            app.world_mut().flush();
            for _ in 0..3 {
                app.update();
            }
            let at = format!("{lang:?} in {width} by {height}");
            let world = app.world_mut();
            let mut stops = world.query::<(&Stop, &Children)>();
            // Each entry's visible face, not the touch area around it.
            let faces: Vec<Entity> = ["draft", "planes"]
                .iter()
                .map(|id| {
                    let found = stops.iter(world).find(|(s, _)| s.id == *id);
                    found.unwrap_or_else(|| panic!("{id}: {at}")).1[0]
                })
                .collect();
            let pane = bounds(app.world(), app.world().get::<Children>(root).unwrap()[0]);
            let [draft, planes] = [bounds(app.world(), faces[0]), bounds(app.world(), faces[1])];
            assert!(
                (draft.width() - planes.width()).abs() < 1.0,
                "{at}: {draft:?} {planes:?}"
            );
            for face in [draft, planes] {
                assert!(
                    face.min.x >= pane.min.x && face.max.x <= pane.max.x,
                    "{at}: {face:?} leaves {pane:?}"
                );
            }
            for face in &faces {
                let inside = bounds(app.world(), *face);
                for part in app.world().get::<Children>(*face).unwrap() {
                    let part = bounds(app.world(), *part);
                    assert!(
                        part.min.x >= inside.min.x && part.max.x <= inside.max.x,
                        "{at}: cut"
                    );
                }
            }
            beside += usize::from((draft.min.y - planes.min.y).abs() < 1.0);
            app.world_mut().entity_mut(root).despawn();
        }
    }
    assert!(beside >= LANGS.len(), "a wide lane has them side by side");
}
