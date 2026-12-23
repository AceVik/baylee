use super::*;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};

#[test]
fn protected_eight_seat_rows_keep_the_virtual_pitch_and_all_filters_are_reachable() {
    use client_core::lobby::{GameListing, GameSeat};
    for (width, height, size) in [(525., 390., TextSize::M), (1640., 930., TextSize::L)] {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(Lang::De);
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "local".into(),
            username: None,
        });
        state.play.filters_open = true;
        let game = GameSummary {
            state: "waiting".into(),
            name: "Ein ausgesprochen langer Tischname für die große Commander-Runde".into(),
            host: Some("Host name that should stay inside the table row".into()),
            locked: true,
            seats: (0..8)
                .map(|seat| GameSeat {
                    seat,
                    taken: seat == 0,
                    kind: if (1..7).contains(&seat) {
                        SeatKind::Ai
                    } else {
                        SeatKind::Human
                    },
                    ..default()
                })
                .collect(),
            ..default()
        };
        state.lobby.apply(LobbyEvent::Games(GameListing::of(
            (0..48)
                .map(|id| GameSummary {
                    id: id.to_string(),
                    ..game.clone()
                })
                .collect(),
        )));
        let m = ShellMetrics::of(Viewport::desktop(width, height), size);
        let kit = Kit {
            fonts: &fonts,
            m,
            language: Lang::De,
        };
        let mut scrolled = Scrolled::default();
        scrolled.set(List::Games, 1200.);
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: px_fixed(width),
                height: px_fixed(height),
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
        let pitch = m.scaled(discovery::row_stride(m.frame));
        let mut rows = world.query_filtered::<(&ComputedNode, &bevy::ui::UiGlobalTransform), With<discovery::TableCard>>()
            .iter(world)
            .map(|(node, transform)| {
                assert!((node.size().y - pitch + m.scaled(discovery::GAP)).abs() <= 1.1);
                transform.translation.y
            }).collect::<Vec<_>>();
        assert_eq!(rows.len(), 24);
        rows.sort_by(f32::total_cmp);
        for pair in rows.windows(2) {
            assert!(
                (pair[1] - pair[0] - pitch).abs() <= 1.1,
                "{pair:?} expected {pitch}"
            );
        }
        let mut chips = 0;
        for (press, node, transform) in world
            .query::<(&Press, &ComputedNode, &bevy::ui::UiGlobalTransform)>()
            .iter(world)
        {
            if matches!(press, Press::Play(PlayPress::Chip(_))) {
                let right = transform.translation.x + node.size().x * 0.5;
                assert!(
                    node.size().x > 0. && right <= width + 1.,
                    "chip outside {width}: {right}"
                );
                chips += 1;
            }
        }
        assert_eq!(chips, Chip::ALL.len());
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn tables_header_places_create_button_right_of_search_with_short_label_and_tooltip() {
    for (lang, expected_short, expected_hint) in [
        (Lang::En, "Table", "Create table"),
        (Lang::De, "Tisch", "Tisch erstellen"),
    ] {
        // Over the lane the tables' head carries it; beside the lane that opens
        // the lane (`discovery::next_table`).
        for (width, height) in [(1000.0, 800.0), (700.0, 700.0)] {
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
            assert!(matches!(m.frame, ShellFrame::Narrow | ShellFrame::Compact));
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

            let at = |e| {
                world
                    .get::<bevy::ui::UiGlobalTransform>(e)
                    .unwrap()
                    .translation
            };
            let (search, create) = (at(hunt_ent), at(create_ent));
            // A narrow head takes a second row for its buttons.
            let below = width < 1000.0 && search.y + 1.0 < create.y;
            assert!(
                below || (search.x < create.x && (search.y - create.y).abs() < 1.0),
                "{lang:?} {width}x{height}: search {search:?} must be read before create {create:?}"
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

/// "← ‹ Back": the pager's words carry their arrow in every language, so
/// the buttons draw none of their own.
#[test]
fn the_pager_points_each_way_with_one_arrow() {
    use client_core::lobby::GameListing;
    for lang in Lang::ALL {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(lang);
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "local".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Games(GameListing {
            total: 9,
            offset: 4,
            limit: 4,
            ..GameListing::of(
                (0..4)
                    .map(|id| GameSummary {
                        id: id.to_string(),
                        state: "waiting".into(),
                        ..default()
                    })
                    .collect(),
            )
        }));
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280.0, 720.0), TextSize::M),
            language: lang,
        };
        let mut commands = app.world_mut().commands();
        let root = commands.spawn(Node::default()).id();
        tables(
            &mut commands,
            root,
            &state,
            Metrics::of(1280.0),
            kit,
            &Scrolled::default(),
        );
        app.world_mut().flush();
        let world = app.world_mut();
        for (forwards, word, arrow) in [
            (false, Phrase::PageBack.text(lang), '‹'),
            (true, Phrase::PageMore.text(lang), '›'),
        ] {
            assert!(word.contains(arrow), "{lang:?}: {word}");
            let button = world
                .query::<(Entity, &Press)>()
                .iter(world)
                .find_map(|(e, p)| (*p == Press::Hub(HubPress::Page(forwards))).then_some(e))
                .expect("the pager's button");
            let mut open = vec![button];
            let mut said = Vec::new();
            while let Some(e) = open.pop() {
                said.extend(world.get::<Text>(e).map(|text| text.0.clone()));
                open.extend(world.get::<Children>(e).into_iter().flatten().copied());
            }
            assert_eq!(said, [word], "{lang:?}");
        }
    }
}
