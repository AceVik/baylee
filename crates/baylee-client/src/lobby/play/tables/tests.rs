use super::*;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};

#[test]
#[allow(clippy::too_many_lines)]
fn tables_header_places_create_button_right_of_search_with_short_label_and_tooltip() {
    for (lang, expected_short, expected_hint) in [
        (Lang::En, "Table", "Create table"),
        (Lang::De, "Tisch", "Tisch erstellen"),
    ] {
        for (width, height, phone) in [(1440.0, 900.0, false), (844.0, 390.0, true)] {
            let (mut app, fonts) = crate::face::testing::layout_app();
            let mut state = LobbyState::default();
            state.lobby.set_lang(lang);
            state.lobby.apply(LobbyEvent::LoggedIn {
                token: "tok".into(),
                username: None,
            });
            state
                .lobby
                .apply(LobbyEvent::Decks(vec![client_core::lobby::DeckSummary {
                    id: "d1".into(),
                    name: "Test Deck".into(),
                    ..default()
                }]));
            state
                .lobby
                .apply(LobbyEvent::Games(client_core::lobby::GameListing::default()));
            let m = ShellMetrics::of(Viewport::desktop(width, height), TextSize::M);
            assert_eq!(m.frame == ShellFrame::Phone, phone);
            let kit = Kit {
                fonts: &fonts,
                m,
                language: lang,
            };
            let scrolled = Scrolled::default();
            let mut commands = app.world_mut().commands();
            let root = commands
                .spawn(Node {
                    width: px_fixed(width),
                    height: px_fixed(height - kit.m.header),
                    flex_direction: FlexDirection::Column,
                    ..default()
                })
                .id();
            tables(
                &mut commands,
                root,
                &state,
                Metrics::of(width),
                kit,
                &scrolled,
            );
            app.world_mut().flush();
            for _ in 0..4 {
                app.update();
            }

            let world = app.world_mut();
            let search_ent = world
                .query::<(Entity, &Press)>()
                .iter(world)
                .find_map(|(e, p)| {
                    (*p == Press::Shared(SharedPress::Focus(Field::Search))).then_some(e)
                })
                .expect("search field");
            let field_col = world.get::<ChildOf>(search_ent).unwrap().parent();
            let hunt_ent = world.get::<ChildOf>(field_col).unwrap().parent();
            let head_ent = world.get::<ChildOf>(hunt_ent).unwrap().parent();

            let (create_ent, create_hint) = world
                .query::<(Entity, &Press, Option<&super::super::hint::HoverHint>)>()
                .iter(world)
                .find_map(|(e, p, hint)| {
                    (*p == Press::Play(PlayPress::CreateTable))
                        .then(|| (e, hint.map(|h| h.0.clone())))
                })
                .expect("create table button");

            assert_eq!(create_hint.as_deref(), Some(expected_hint));

            let head_children = world.get::<Children>(head_ent).unwrap();
            let search_idx = head_children
                .iter()
                .position(|c| c == hunt_ent)
                .expect("search in head");
            let create_idx = head_children
                .iter()
                .position(|c| c == create_ent)
                .expect("create in head");
            assert!(
                search_idx < create_idx,
                "{lang:?} {width}x{height}: search ({search_idx}) must precede create ({create_idx})"
            );

            let search_x = world
                .get::<bevy::ui::UiGlobalTransform>(hunt_ent)
                .unwrap()
                .translation
                .x;
            let create_x = world
                .get::<bevy::ui::UiGlobalTransform>(create_ent)
                .unwrap()
                .translation
                .x;
            assert!(
                search_x < create_x,
                "{lang:?} {width}x{height}: search_x ({search_x}) must be left of create_x ({create_x})"
            );

            let face = world.get::<Children>(create_ent).unwrap()[0];
            let face_kids = world.get::<Children>(face).unwrap();
            assert_eq!(
                world.get::<Text>(face_kids[0]).unwrap().0,
                crate::hud::glyph::PLUS.to_string()
            );
            assert_eq!(world.get::<Text>(face_kids[1]).unwrap().0, expected_short);
        }
    }
}
