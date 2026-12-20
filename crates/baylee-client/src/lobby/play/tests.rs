//! The actual sidebar width can change when friends slide into the lobby.
use super::*;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};

#[test]
fn translated_captions_and_template_names_stay_in_their_cells() {
    for lang in [Lang::Fr, Lang::Ru, Lang::Es, Lang::De] {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(lang);
        state.lobby.apply(client_core::lobby::LobbyEvent::LoggedIn {
            token: "local-test".into(),
            username: None,
        });
        let (width, height) = (1280.0, 720.0);
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(width, height), TextSize::M),
            language: lang,
        };
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: px_fixed(width),
                height: px_fixed(height),
                ..default()
            })
            .id();
        create_sheet(
            &mut commands,
            root,
            &state,
            Metrics::of(width),
            kit,
            &TableDraft::default(),
            false,
            &Scrolled::default(),
        );
        app.world_mut().flush();
        for _ in 0..3 {
            app.update();
        }
        let mut text = app
            .world_mut()
            .query::<(&Text, &ComputedNode, &ChildOf, &bevy::text::TextLayoutInfo)>();
        for phrase in [
            Phrase::CreateLife,
            Phrase::CreateMulligans,
            Phrase::TablePerDecision,
            Phrase::TemplateFiveLand,
            Phrase::TemplateGiant,
        ] {
            let label = phrase.text(lang);
            let (_, node, parent, layout) = text
                .iter(app.world())
                .find(|(t, ..)| t.0 == label)
                .unwrap_or_else(|| panic!("missing {label}"));
            let cell = app.world().get::<ComputedNode>(parent.parent()).unwrap();
            let width = node.size().x.max(layout.size.x);
            assert!(
                node.size().x >= cell.size().x * 0.6 && !layout.glyphs.is_empty(),
                "{label} collapsed to {:?} in a {:?} cell",
                node.size(),
                cell.size(),
            );
            assert!(
                width > 0.0 && width <= cell.size().x + 1.0,
                "{label} occupies {width}px in a {}px column",
                cell.size().x
            );
        }
    }
}

#[test]
fn desktop_tables_fit_short_lists_and_scroll_long_ones() {
    use client_core::lobby::{GameListing, LobbyEvent};
    for count in [2, 40] {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.apply(LobbyEvent::LoggedIn {
            token: "test".into(),
            username: None,
        });
        state.lobby.apply(LobbyEvent::Games(GameListing::of(
            (0..count)
                .map(|id| GameSummary {
                    id: id.to_string(),
                    name: format!("Table {id}"),
                    state: "waiting".into(),
                    ..default()
                })
                .collect(),
        )));
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1600., 900.), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: px_fixed(1600.),
                height: px_fixed(900.),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        draw(
            &mut commands,
            root,
            &state,
            Metrics::of(1600.),
            kit,
            &Scrolled::default(),
        );
        app.world_mut().flush();
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let (_, list, at, parent) = world
            .query::<(
                &Scrollable,
                &ComputedNode,
                &bevy::ui::UiGlobalTransform,
                &ChildOf,
            )>()
            .iter(world)
            .find(|(s, ..)| s.0 == List::Games)
            .unwrap();
        let panel = world.get::<ChildOf>(parent.parent()).unwrap().parent();
        let panel_size = world.get::<ComputedNode>(panel).unwrap().size();
        let panel_at = world
            .get::<bevy::ui::UiGlobalTransform>(panel)
            .unwrap()
            .translation;
        assert!(at.translation.y + list.size().y * 0.5 <= panel_at.y + panel_size.y * 0.5);
        let pitch = kit.m.scaled(discovery::row_stride(kit.m.frame));
        if count == 2 {
            assert!(
                (1.85 * pitch..=2.1 * pitch).contains(&list.size().y),
                "{:?}",
                list.size()
            );
        } else {
            assert!(
                (3. * pitch..900.).contains(&list.size().y),
                "list {:?}, pitch {pitch}",
                list.size()
            );
            assert!(list.content_size().y > list.size().y);
        }
    }
}

#[test]
fn a_narrow_desktop_hero_keeps_deck_words_and_actions_inside_its_lane() {
    for lang in [Lang::En, Lang::De] {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.set_lang(lang);
        state.lobby.apply(client_core::lobby::LobbyEvent::LoggedIn {
            token: "local-test".into(),
            username: None,
        });
        state
            .lobby
            .apply(client_core::lobby::LobbyEvent::Decks(vec![
                client_core::lobby::DeckSummary {
                    id: "hero-deck".into(),
                    name: "Breya, Etherium Shaper".into(),
                    copies: 101,
                    identity: "WUBR".into(),
                    ..default()
                },
            ]));
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(1280.0, 800.0), TextSize::M),
            language: lang,
        };
        let mut commands = app.world_mut().commands();
        let lane = commands
            .spawn(Node {
                width: px_fixed(260.0),
                height: px_fixed(800.0),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        hero(&mut commands, lane, &state, Metrics::of(1280.0), kit);
        app.world_mut().flush();
        for _ in 0..4 {
            app.update();
        }
        let world = app.world_mut();
        let node = world.get::<ComputedNode>(lane).unwrap();
        let at = world.get::<bevy::ui::UiGlobalTransform>(lane).unwrap();
        let bounds = Rect::from_center_size(at.translation, node.size());
        assert!(bounds.width() > 250.0);
        let mut seen = 0;
        for (text, node, at) in world
            .query::<(&Text, &ComputedNode, &bevy::ui::UiGlobalTransform)>()
            .iter(world)
        {
            if text.0.is_empty() {
                continue;
            }
            seen += 1;
            let rect = Rect::from_center_size(at.translation, node.size());
            assert!(
                rect.min.x >= bounds.min.x - 0.5 && rect.max.x <= bounds.max.x + 0.5,
                "{}: {rect:?} outside {bounds:?}",
                text.0
            );
        }
        assert!(seen >= 6, "real caption, deck name, metadata and controls");
    }
}

#[test]
fn play_lane_stable_gutter_stands_inside_the_column_gap() {
    use bevy::ui_widgets::Scrollbar;

    for (width, height) in [(1280.0, 720.0), (1600.0, 938.0), (1920.0, 1080.0)] {
        let (mut app, fonts) = crate::face::testing::layout_app();
        let mut state = LobbyState::default();
        state.lobby.apply(client_core::lobby::LobbyEvent::LoggedIn {
            token: "local-test".into(),
            username: None,
        });
        let kit = Kit {
            fonts: &fonts,
            m: ShellMetrics::of(Viewport::desktop(width, height), TextSize::M),
            language: baylee_client_core::Lang::En,
        };
        let scrolled = Scrolled::default();
        let mut commands = app.world_mut().commands();
        let root = commands
            .spawn(Node {
                width: px_fixed(width),
                height: px_fixed(height),
                flex_direction: FlexDirection::Column,
                ..default()
            })
            .id();
        draw(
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
        let (lane_entity, lane_rect) = world
            .query::<(
                Entity,
                &Scrollable,
                &ComputedNode,
                &bevy::ui::UiGlobalTransform,
            )>()
            .iter(world)
            .find(|(_, scrollable, ..)| scrollable.0 == List::Discovery)
            .map(|(e, _, node, at)| (e, Rect::from_center_size(at.translation, node.size())))
            .expect("Play activity lane laid out");
        let band_entity = world.get::<ChildOf>(lane_entity).unwrap().parent();
        let body_entity = world.get::<ChildOf>(band_entity).unwrap().parent();
        let tables_rect = world
            .query::<(&ChildOf, &Role, &ComputedNode, &bevy::ui::UiGlobalTransform)>()
            .iter(world)
            .find(|(parent, role, ..)| parent.parent() == body_entity && **role == Role::Panel)
            .map(|(_, _, node, at)| Rect::from_center_size(at.translation, node.size()))
            .expect("Tables panel laid out beside Play lane");
        let (track_rect, track_node, is_stable) = world
            .query::<(
                &Scrollbar,
                &ComputedNode,
                &bevy::ui::UiGlobalTransform,
                &Node,
                Has<crate::lobby::scrollbars::StableGutter>,
            )>()
            .iter(world)
            .find(|(bar, ..)| bar.target == lane_entity)
            .map(|(_, computed, at, node, stable)| {
                (
                    Rect::from_center_size(at.translation, computed.size()),
                    node.clone(),
                    stable,
                )
            })
            .expect("Play lane scrollbar track");

        assert!(is_stable, "Play lane keeps its stable scrollbar gutter");
        assert_eq!(track_node.display, Display::Flex);
        let gap = tables_rect.min.x - lane_rect.max.x;
        assert!(
            (gap - kit.m.body).abs() < 1.0,
            "{width}x{height}: Play-to-Tables gap {gap:.1} should match body gap {:.1}",
            kit.m.body
        );
        assert!(
            track_rect.min.x >= lane_rect.max.x - 0.5
                && track_rect.max.x <= tables_rect.min.x + 0.5,
            "{width}x{height}: scrollbar track {track_rect:?} sits inside the gap [{:.1}, {:.1}]",
            lane_rect.max.x,
            tables_rect.min.x
        );
        let left_margin = lane_rect.min.x;
        let right_margin = width - tables_rect.max.x;
        assert!(
            (left_margin - right_margin).abs() < 1.0,
            "{width}x{height}: left margin {left_margin:.1} vs right margin {right_margin:.1} stays centred"
        );
    }
}

#[test]
#[allow(clippy::too_many_lines)]
fn play_lane_fits_loading_and_loaded_tiles_without_overhang_or_scrollbar() {
    use baylee_client_core::challenges::api;
    use bevy::ui_widgets::Scrollbar;

    for lang in [Lang::En, Lang::De] {
        for loaded in [false, true] {
            for (width, height) in [(1280.0, 720.0), (1600.0, 938.0), (1920.0, 1080.0)] {
                let (mut app, fonts) = crate::face::testing::layout_app();
                app.add_systems(Update, crate::lobby::scrollbars::show_when_needed);
                let mut state = LobbyState::default();
                #[cfg(not(target_arch = "wasm32"))]
                crate::lobby::central::restored_for_test(&mut state, Vec::new());
                state.lobby.set_lang(lang);
                state.lobby.apply(client_core::lobby::LobbyEvent::LoggedIn {
                    token: "local-test".into(),
                    username: Some("Laurel".into()),
                });
                state.gateway_selected = true;
                state.challenges.model.now = 1_794_182_401;
                state.challenges.model.loaded = loaded;
                if loaded {
                    let daily = api::Challenge {
                        id: [1; 16],
                        digest: [1; 32],
                        withdrawn: false,
                        description: api::Description {
                            period: api::Period::containing(
                                api::Kind::Daily,
                                state.challenges.model.now,
                            )
                            .unwrap(),
                            title: api::Words {
                                en: "Crossroads".into(),
                                de: "Weggabelung".into(),
                            },
                            instructions: api::Words {
                                en: "Win this game".into(),
                                de: "Gewinne dieses Spiel".into(),
                            },
                            deck: "4 Lightning Bolt".into(),
                            executor: "test".into(),
                            target_turn: 1,
                            expected_minutes: 10,
                        },
                    };
                    let mut weekly = daily.clone();
                    weekly.id = [2; 16];
                    weekly.description.period =
                        api::Period::containing(api::Kind::Weekly, state.challenges.model.now)
                            .unwrap();
                    weekly.description.title = api::Words {
                        en: "Over the pass".into(),
                        de: "Über den Pass".into(),
                    };
                    state.challenges.model.catalogue = vec![daily, weekly];
                }
                assert!(
                    state.can_play_online() && !state.lobby.guest(),
                    "test exercises the online activity tiles"
                );
                let kit = Kit {
                    fonts: &fonts,
                    m: ShellMetrics::of(Viewport::desktop(width, height), TextSize::M),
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
                draw(
                    &mut commands,
                    root,
                    &state,
                    Metrics::of(width),
                    kit,
                    &scrolled,
                );
                app.world_mut().flush();
                for _ in 0..5 {
                    app.update();
                }
                let world = app.world_mut();
                let (lane_entity, lane_computed) = world
                    .query::<(Entity, &Scrollable, &ComputedNode)>()
                    .iter(world)
                    .find(|(_, scrollable, _)| scrollable.0 == List::Discovery)
                    .map(|(e, _, computed)| (e, *computed))
                    .expect("Play activity lane laid out");
                assert!(
                    lane_computed.content_size.y <= lane_computed.size.y + 0.5,
                    "{lang:?} loaded={loaded} {width}x{height}: Play lane overhangs ({:.1} > {:.1})",
                    lane_computed.content_size.y,
                    lane_computed.size.y
                );
                let track_vis = world
                    .query::<(&Scrollbar, &Visibility)>()
                    .iter(world)
                    .find(|(bar, _)| bar.target == lane_entity)
                    .map(|(_, vis)| *vis)
                    .expect("Play lane scrollbar track");
                assert_eq!(
                    track_vis,
                    Visibility::Hidden,
                    "{lang:?} loaded={loaded} {width}x{height}: fitting Play tiles must hide the scrollbar"
                );
            }
        }
    }
}
