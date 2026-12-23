//! The small entry as it is laid out, with the real fonts.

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

/// The draft's entry stands inside its pane and no word of it is cut. The
/// Planechase practice has no entry beside it (owner, 23.12.2026: it returns
/// with 0.5.1 as a kind of table).
#[test]
fn draft_stands_whole_and_alone_at_every_width_and_language() {
    let (mut app, fonts) = layout_app();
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
            let found: Vec<(&str, Entity)> = stops.iter(world).map(|(s, c)| (s.id, c[0])).collect();
            let [("draft", face)] = found[..] else {
                panic!("{at}: {found:?}");
            };
            let pane = bounds(app.world(), app.world().get::<Children>(root).unwrap()[0]);
            let inside = bounds(app.world(), face);
            assert!(
                inside.min.x >= pane.min.x && inside.max.x <= pane.max.x,
                "{at}: {inside:?} leaves {pane:?}"
            );
            for part in app.world().get::<Children>(face).unwrap() {
                let part = bounds(app.world(), *part);
                assert!(
                    part.min.x >= inside.min.x && part.max.x <= inside.max.x,
                    "{at}: cut"
                );
            }
            app.world_mut().entity_mut(root).despawn();
        }
    }
}
