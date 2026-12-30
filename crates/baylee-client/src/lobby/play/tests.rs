//! The actual sidebar width can change when friends slide into the lobby.
use super::*;
use crate::shellkit::{ShellMetrics, TextSize, Viewport};
use baylee_core::preset::TableMode;
use client_core::lobby::gateway_info::Hosts;

/// The page as it lies in a window: a signed-in player at a gateway that
/// plays every type and mode and opens every kind of pack, with `chosen` done
/// to the table.
fn page(
    (width, height): (f32, f32),
    lang: Lang,
    details: bool,
    chosen: impl Fn(&mut TableDraft),
) -> App {
    page_in(Viewport::desktop(width, height), lang, chosen, |state| {
        state.play.details = details;
        state.play.every_kind = true;
    })
}

/// [`page`] in any window, with `opened` done to the page.
fn page_in(
    view: Viewport,
    lang: Lang,
    chosen: impl Fn(&mut TableDraft),
    opened: impl Fn(&mut LobbyState),
) -> App {
    let (width, height) = (view.width, view.height);
    let (mut app, fonts) = crate::face::testing::layout_app();
    let mut state = LobbyState::default();
    state.lobby.set_lang(lang);
    state.lobby.apply(client_core::lobby::LobbyEvent::LoggedIn {
        token: "local-test".into(),
        username: None,
    });
    state.lobby.set_hosts(Hosts::here());
    let mut draft = TableDraft::with_decks("commander");
    chosen(&mut draft);
    let opener = crate::shellkit::focus::Stop::new(orders::PLAY.name, "create");
    open_sheet(&mut state, &mut Scrolled::default(), draft, false, opener);
    opened(&mut state);
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(view, TextSize::M),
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
    let (draft, _) = state.play.sheet.as_ref().expect("the page");
    create_sheet(
        &mut commands,
        root,
        &state,
        Metrics::of(width),
        kit,
        draft,
        false,
        &Scrolled::default(),
    );
    app.world_mut().flush();
    for _ in 0..4 {
        app.update();
    }
    app
}

fn rect(at: &bevy::ui::UiGlobalTransform, node: &ComputedNode) -> Rect {
    Rect::from_center_size(at.translation, node.size())
}

/// Every mode on the longest type, as full as the page gets while its details
/// are folded.
fn full(draft: &mut TableDraft) {
    draft.seat(8);
    draft.play(Kind::Teams);
    for mode in TableMode::ALL {
        draft.modes.switch(mode, true);
    }
}

#[test]
fn the_create_page_keeps_its_words_in_their_columns_in_every_language() {
    // The fullest page in every window, and in two of them every type that
    // asks for something of its own.
    let asking = client_core::lobby::play::kinds::KINDS
        .iter()
        .filter(|row| !row.own.is_empty())
        .flat_map(|row| [(1366., 768.), (1280., 720.)].map(|size| (size, Some(row.kind))));
    let windows: Vec<((f32, f32), Option<Kind>)> =
        [(1920., 1080.), (1366., 768.), (1280., 720.), (1024., 768.)]
            .map(|size| (size, None))
            .into_iter()
            .chain(asking)
            .collect();
    for lang in Lang::ALL {
        for &(size, kind) in &windows {
            let mut app = page(size, lang, false, |draft| {
                full(draft);
                if let Some(kind) = kind {
                    draft.play(kind);
                }
            });
            let world = app.world_mut();
            let (scroller, seen) = world
                .query::<(&Scrollable, &ComputedNode, &bevy::ui::UiGlobalTransform)>()
                .iter(world)
                .find(|(list, ..)| list.0 == List::TableRules)
                .map(|(_, node, at)| (*node, rect(at, node)))
                .expect("what scrolls");
            assert!(scroller.size().x > 300., "{lang:?} {size:?}");
            let mut words = 0;
            for (text, node, at, layout) in world
                .query::<(
                    &Text,
                    &ComputedNode,
                    &bevy::ui::UiGlobalTransform,
                    &bevy::text::TextLayoutInfo,
                )>()
                .iter(world)
            {
                let place = rect(at, node);
                if text.0.trim().is_empty() || node.size().x == 0. {
                    continue;
                }
                words += 1;
                // A line is measured before the switch beside it takes its
                // place: two pixels of the gap between them.
                assert!(
                    layout.size.x <= node.size().x + 2.5,
                    "{lang:?} {size:?}: {:?} is {} wide in {}",
                    text.0,
                    layout.size.x,
                    node.size().x,
                );
                assert!(
                    place.min.x >= 0. && place.max.x <= size.0,
                    "{lang:?} {size:?}: {:?} leaves the window",
                    text.0
                );
                // Beside the scrolling column, never under it.
                let across = place.min.x < seen.min.x && place.max.x > seen.min.x + 2.;
                let along = place.min.y >= seen.min.y && place.max.y <= seen.max.y;
                assert!(
                    !(across && along),
                    "{lang:?} {size:?}: {:?} at {place:?}, {seen:?}",
                    text.0
                );
            }
            assert!(words > 40, "{lang:?} {size:?}: {words} words");
        }
    }
}

/// Every mode at the first type.
fn planes(draft: &mut TableDraft) {
    for mode in TableMode::ALL {
        draft.modes.switch(mode, true);
    }
}

/// In a laptop's window all four questions are in sight at once: nobody has
/// to find out that there is more. On a full screen that holds for the
/// fullest page too.
#[test]
fn the_folded_create_page_shows_every_question_without_scrolling() {
    const LAPTOP: (f32, f32) = (1366., 768.);
    const SCREEN: (f32, f32) = (1920., 1080.);
    let plain: fn(&mut TableDraft) = |_| ();
    for lang in [Lang::En, Lang::De, Lang::Ru, Lang::Fr] {
        for (size, details, chosen) in [
            (LAPTOP, false, plain),
            (LAPTOP, false, planes),
            (SCREEN, false, full),
            (LAPTOP, true, plain),
            (SCREEN, true, plain),
        ] {
            let mut app = page(size, lang, details, chosen);
            let world = app.world_mut();
            let (seen, whole) = world
                .query::<(&Scrollable, &ComputedNode)>()
                .iter(world)
                .find(|(list, _)| list.0 == List::TableRules)
                .map(|(_, node)| (node.size(), node.content_size()))
                .expect("what scrolls");
            assert_eq!(
                whole.y > seen.y + 0.5,
                details,
                "{lang:?} {size:?}: {whole} in {seen}"
            );
        }
    }
}

/// What a type asks for itself leaves the four questions in sight, or no more
/// than one short push below. Draft, Sealed and Chaos Draft stand beside the
/// first of them, not among the types.
#[test]
fn a_types_own_settings_leave_the_questions_a_short_push_away() {
    use client_core::lobby::play::kinds::KINDS;
    let packs = KINDS.iter().filter(|row| row.packs.is_some()).count();
    for lang in [Lang::En, Lang::De, Lang::Ru] {
        for row in KINDS.iter().filter(|row| !row.own.is_empty()) {
            let mut app = page((1366., 768.), lang, false, |draft| {
                planes(draft);
                draft.play(row.kind);
            });
            let world = app.world_mut();
            let mut stops = [0; 2];
            for stop in world.query::<&crate::shellkit::focus::Stop>().iter(world) {
                stops[0] += usize::from(stop.id == "kinds");
                stops[1] += usize::from(stop.id == "packs");
            }
            assert_eq!(stops, [Kind::ALL.len() - packs, packs]);
            let below = world
                .query::<(&Scrollable, &ComputedNode)>()
                .iter(world)
                .find(|(list, _)| list.0 == List::TableRules)
                .map(|(_, node)| node.content_size().y - node.size().y)
                .expect("what scrolls");
            // The client's window shows it whole; this bare page comes out
            // eleven pixels lower. Russian's words are the longest and break
            // to one more line in both.
            let most = if lang == Lang::Ru { 32. } else { 12. };
            assert!(below <= most, "{lang:?} {:?}: {below} below", row.kind);
        }
    }
}

/// A phone held sideways has the table, the sentence and the button in sight
/// whatever is asked beside them, nothing leaves its glass, and a finger
/// finds every control.
#[test]
fn a_phone_keeps_the_table_and_its_button_in_sight() {
    use crate::shellkit::{InputClass, Platform};
    // 844 x 390 and 915 x 412 points, as the phone's canvas draws them.
    for (width, height) in [(1039., 480.), (1066., 480.)] {
        for (lang, naming) in [(Lang::En, false), (Lang::De, true), (Lang::Ru, false)] {
            let view = Viewport {
                width,
                height,
                platform: Platform::Mobile,
                input: InputClass::Touch,
            };
            let mut app = page_in(view, lang, full, |state| {
                state.play.every_kind = true;
                state.play.naming = naming;
            });
            let world = app.world_mut();
            let glass = Rect::new(0., 0., width, height);
            let mut open = None;
            let mut fields = 0;
            for (press, node, at) in world
                .query::<(&Press, &ComputedNode, &bevy::ui::UiGlobalTransform)>()
                .iter(world)
            {
                let place = rect(at, node);
                match press {
                    Press::Play(PlayPress::Open) => open = Some(place),
                    Press::Play(PlayPress::Kind(_) | PlayPress::Mode(_) | PlayPress::Decks(_)) => {
                        assert!(place.height() >= 43., "{press:?}: {place:?}");
                    }
                    Press::Shared(SharedPress::Focus(Field::RoomName | Field::RoomPassword)) => {
                        fields += 1;
                    }
                    _ => {}
                }
            }
            let open = open.expect("the button");
            assert!(
                glass.contains(open.min) && glass.contains(open.max),
                "{open:?}"
            );
            assert!(open.height() >= 43. && open.width() >= 300., "{open:?}");
            assert_eq!(fields > 0, naming, "{fields} fields");
            let (seen, whole) = world
                .query::<(&Scrollable, &ComputedNode, &bevy::ui::UiGlobalTransform)>()
                .iter(world)
                .find(|(list, ..)| list.0 == List::TableRules)
                .map(|(_, node, at)| (rect(at, node), node.content_size()))
                .expect("what scrolls");
            assert!(
                seen.min.x > open.max.x && seen.max.x <= width + 0.5,
                "{seen:?}"
            );
            assert!(
                whole.x <= seen.width() + 0.5,
                "the questions scroll sideways as a whole: {whole} in {seen:?}"
            );
        }
    }
}

/// The filters name a type and a mode only while a table has one, and leave
/// the tables that have it.
#[test]
fn the_filters_name_the_types_and_modes_that_are_there() {
    let table = |id: &str, kind: Kind, plane: bool| {
        let mut draft = TableDraft::of(kind);
        draft.modes.switch(TableMode::Planechase, plane);
        let seat = |n| client_core::lobby::GameSeat {
            seat: n,
            ..default()
        };
        GameSummary {
            id: id.into(),
            state: "waiting".into(),
            setup: draft.setup(),
            seats: (0..5).map(seat).collect(),
            ..default()
        }
    };
    let mut filter = TableFilter::default();
    let plain = [table("a", Kind::FreeForAll, false)];
    assert_eq!(Chip::offered(&plain, filter), Chip::ALL.to_vec());
    let games = [
        table("a", Kind::FreeForAll, false),
        table("b", Kind::Star, false),
        table("c", Kind::FreeForAll, true),
    ];
    let more = [
        Chip::Kind(Kind::FreeForAll),
        Chip::Kind(Kind::Star),
        Chip::Mode(TableMode::Planechase),
    ];
    assert_eq!(Chip::offered(&games, filter)[Chip::ALL.len()..], more);
    let left = |filter: TableFilter| {
        let admitted = games.iter().filter(|game| filter.admits(game));
        admitted.map(|game| game.id.as_str()).collect::<String>()
    };
    filter.toggle(Chip::Kind(Kind::Star));
    assert_eq!(left(filter), "b");
    filter.toggle(Chip::Kind(Kind::FreeForAll));
    assert_eq!(left(filter), "abc", "either type");
    filter.toggle(Chip::Mode(TableMode::Planechase));
    assert_eq!(left(filter), "c", "of either type, and with the mode");
    // Its table gone, the chip that is on stays to be taken off.
    assert!(Chip::offered(&plain, filter).contains(&Chip::Kind(Kind::Star)));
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
        let pitch = kit.m.scaled(discovery::row_stride(&kit.m));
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
