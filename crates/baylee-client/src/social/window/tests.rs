use super::frame::{chat_pill, skeleton};
use super::head::text_button;
use super::*;
use crate::ui_button::testing;
use bevy::picking::pointer::{PointerAction, PointerButton, PointerId};
use bevy::ui::{InteractionDisabled, Pressed};

fn app() -> App {
    let mut app = testing::app();
    app.init_resource::<SocialHost>()
        .init_resource::<ChatUi>()
        .add_message::<crate::shellkit::focus::Activated>()
        .add_systems(Update, presses);
    app
}

fn control(app: &mut App, press: ChatPress) -> Entity {
    let entity = text_button(
        &mut app.world_mut().commands(),
        &UiFonts::default(),
        "test control",
        press,
        &LOBBY_INKS,
    );
    app.world_mut().flush();
    entity
}

#[test]
fn the_first_tab_press_after_opening_with_a_focused_composer_works_on_mouse_and_touch() {
    use baylee_client_core::social::{ChatPrefs, Me};
    for pointer in [PointerId::Mouse, PointerId::Touch(1)] {
        let mut app = app();
        let (machine, _) = Social::start(
            Me {
                tag: "AB12".to_owned(),
                handle: "Alice#AB12".to_owned(),
                guest: false,
                gateway: "https://example.test".to_owned(),
            },
            None,
            None,
            ChatPrefs::default(),
            1_000,
            &mut crate::social::OsEntropy,
        );
        let mut ui = ChatUi::default();
        let mut host = app.world_mut().resource_mut::<SocialHost>();
        host.machine = Some(machine);
        crate::social::header_ask(&mut host, &mut ui, crate::lobby::ShellAsk::Chat);
        assert!(ui.typing);
        assert_eq!(ui.tab(), ChatTab::Global, "nobody was written with yet");
        ui.view = person(1).view;
        app.insert_resource(ui);
        let tabs = [
            fixed(ChatTab::Global, Lang::De, 8),
            person(1),
            group("Cube Pod"),
        ];
        let style = head::Style::new(
            560.,
            Frame::Lobby,
            false,
            &tabs,
            &tabs[1].view,
            &TabFilter::standard(ChatTab::Private),
            (false, false),
        );
        let controls = head::head_parts(
            &mut app.world_mut().commands(),
            &UiFonts::default(),
            Lang::De,
            &tabs,
            &tabs[1].view,
            &style,
        );
        app.world_mut().flush();
        for action in [
            PointerAction::Press(PointerButton::Primary),
            PointerAction::Release(PointerButton::Primary),
        ] {
            testing::frame(&mut app, pointer, Some(controls[0]), &[action]);
        }
        assert_eq!(app.world().resource::<ChatUi>().tab(), ChatTab::Global);
        assert_eq!(
            app.world()
                .resource::<SocialHost>()
                .machine()
                .unwrap()
                .composer()
                .target(),
            &Target::Global
        );
    }
}

#[test]
fn nested_window_buttons_only_toggle_the_inner_action_once() {
    let mut app = app();
    let outer = control(&mut app, ChatPress::Friends);
    let inner = control(&mut app, ChatPress::Gear);
    app.world_mut().entity_mut(outer).add_child(inner);
    // A pickable icon inside the button must resolve to the inner control.
    let icon = app
        .world_mut()
        .spawn((Node::default(), ChildOf(inner)))
        .id();
    testing::click(&mut app, icon);
    let ui = app.world().resource::<ChatUi>();
    assert_eq!(ui.filters, Some(ui.tab()));
    assert!(!ui.drawer, "the outer button did not also toggle");
    assert_eq!(app.world().resource::<testing::Activations>().0, [inner]);
    assert!(app.world().get::<Pressed>(inner).is_none());
    assert!(app.world().get::<Pressed>(outer).is_none());
    testing::click(&mut app, icon);
    assert!(app.world().resource::<ChatUi>().filters.is_none());
    assert!(!app.world().resource::<ChatUi>().drawer);
}

#[test]
fn a_disabled_window_button_blocks_its_descendants_and_recovers_on_remove() {
    let mut app = app();
    let gear = control(&mut app, ChatPress::Gear);
    let icon = app.world_mut().spawn((Node::default(), ChildOf(gear))).id();
    app.world_mut().entity_mut(gear).insert(InteractionDisabled);
    testing::click(&mut app, icon);
    assert!(app.world().resource::<ChatUi>().filters.is_none());
    assert!(app.world().resource::<testing::Activations>().0.is_empty());
    assert!(app.world().get::<Pressed>(gear).is_none());
    app.world_mut()
        .entity_mut(gear)
        .remove::<InteractionDisabled>();
    testing::click(&mut app, icon);
    let ui = app.world().resource::<ChatUi>();
    assert_eq!(ui.filters, Some(ui.tab()));
    assert_eq!(app.world().resource::<testing::Activations>().0, [gear]);
}

#[test]
fn secondary_activate_is_ignored_but_touch_toggles_once_on_release() {
    let mut app = app();
    let gear = control(&mut app, ChatPress::Gear);
    for action in [
        PointerAction::Press(PointerButton::Secondary),
        PointerAction::Release(PointerButton::Secondary),
    ] {
        testing::frame(&mut app, PointerId::Mouse, Some(gear), &[action]);
        assert!(app.world().resource::<ChatUi>().filters.is_none());
    }
    assert_eq!(app.world().resource::<testing::Activations>().0, [gear]);
    testing::frame(
        &mut app,
        PointerId::Touch(1),
        Some(gear),
        &[PointerAction::Press(PointerButton::Primary)],
    );
    assert!(app.world().resource::<ChatUi>().filters.is_none());
    testing::frame(
        &mut app,
        PointerId::Touch(1),
        None,
        &[PointerAction::Release(PointerButton::Primary)],
    );
    let ui = app.world().resource::<ChatUi>();
    assert_eq!(ui.filters, Some(ui.tab()));
    app.update();
    assert!(
        app.world().resource::<ChatUi>().filters.is_some(),
        "no delayed second toggle"
    );
    assert!(app.world().get::<Pressed>(gear).is_none());
    assert_eq!(
        app.world().resource::<testing::Activations>().0,
        [gear, gear]
    );
}

#[test]
fn the_scrollbar_appears_only_when_the_list_overflows() {
    let mut app = App::new();
    app.add_systems(Update, show_scrollbars_only_on_overflow);
    let list = app
        .world_mut()
        .spawn((
            LogList,
            ComputedNode {
                size: Vec2::new(300.0, 100.0),
                content_size: Vec2::new(300.0, 100.0),
                ..default()
            },
        ))
        .id();
    let track = app
        .world_mut()
        .spawn((
            ChatScrollbar,
            Node::default(),
            Visibility::Hidden,
            ChildOf(list),
        ))
        .id();
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(track).unwrap(),
        Visibility::Hidden
    );
    assert_eq!(
        app.world().get::<Node>(track).unwrap().display,
        Display::Flex
    );

    app.world_mut()
        .get_mut::<ComputedNode>(list)
        .unwrap()
        .content_size = Vec2::new(300.0, 101.0);
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(track).unwrap(),
        Visibility::Inherited
    );
    assert_eq!(
        app.world().get::<Node>(track).unwrap().display,
        Display::Flex
    );

    let tick = app.world().read_change_tick();
    app.update();
    let now = app.world().read_change_tick();
    assert!(
        !app.world()
            .entity(track)
            .get_ref::<Visibility>()
            .unwrap()
            .last_changed()
            .is_newer_than(tick, now),
        "resting scrollbar must not mark Visibility changed"
    );

    app.world_mut()
        .get_mut::<ComputedNode>(list)
        .unwrap()
        .content_size = Vec2::new(300.0, 80.0);
    app.update();
    assert_eq!(
        *app.world().get::<Visibility>(track).unwrap(),
        Visibility::Hidden
    );
}

#[test]
fn stored_window_sizes_are_clamped_to_the_window_and_zoom() {
    use crate::settings::ChatWindowSize;
    let stored = ChatWindowSize {
        width: 900.0,
        height: 700.0,
    };
    let size = lobby_panel_size(Some(stored), Vec2::new(800.0, 600.0), 2.0);
    assert_eq!(
        size,
        ChatWindowSize {
            width: 388.0,
            height: 288.0,
        }
    );
    let tiny = lobby_panel_size(
        Some(ChatWindowSize {
            width: 10.0,
            height: f32::NAN,
        }),
        Vec2::new(800.0, 600.0),
        1.0,
    );
    assert_eq!(tiny.width, 320.0);
    assert_eq!(tiny.height, 320.0);
    assert!(tiny.width.is_finite() && tiny.height.is_finite());
}

#[test]
fn the_composer_puts_the_card_and_player_hint_in_its_placeholder() {
    let me = baylee_client_core::social::Me {
        tag: "af03".into(),
        handle: "Alice#af03".into(),
        guest: false,
        gateway: "http://127.0.0.1:1".into(),
    };
    let (machine, _) = Social::start(
        me,
        None,
        None,
        baylee_client_core::social::ChatPrefs::default(),
        1_000,
        &mut crate::social::OsEntropy,
    );
    let mut app = App::new();
    let parent = app.world_mut().spawn_empty().id();
    composer::Mounted::default().sync(
        &mut app.world_mut().commands(),
        parent,
        &UiFonts::default(),
        Lang::De,
        &machine,
        &ChatUi::default(),
        Frame::Lobby,
    );
    app.world_mut().flush();
    let kids = app.world().get::<Children>(parent).unwrap();
    let row = app.world().get::<Children>(kids[0]).expect("composer row");
    for entity in row {
        if let Some(text) = app.world().get::<Text>(*entity) {
            assert!(!text.0.contains("# Karte"), "a separate hint remains");
        }
    }
    let mut spans = app.world_mut().query::<&TextSpan>();
    let placeholder = spans
        .iter(app.world())
        .map(|span| span.0.as_str())
        .find(|text| text.contains("# Karte"))
        .expect("the placeholder carries the hint");
    assert!(placeholder.contains("@ Spieler"));
    let write = baylee_client_core::social::ChatPhrase::TypeWhisper.text(Lang::De);
    assert!(
        placeholder.contains(write.trim_end_matches('…')),
        "{placeholder:?}"
    );
    // The composer offers nothing that locks the chat again (the owner,
    // 12.11.2026: "Security Zeugs darf UX nicht verschlechtern").
    let mut vault = app.world_mut().query::<&crate::social::vault_ui::Press>();
    assert_eq!(vault.iter(app.world()).count(), 0);
}

/// The resize corner is a real target above the composer's shadowed surface.
#[test]
fn the_resize_corner_stays_above_the_composer() {
    let mut app = App::new();
    let ids = skeleton(
        &mut app.world_mut().commands(),
        &UiFonts::default(),
        Frame::Lobby,
        Lang::En,
    );
    let handle = resize::handle(&mut app.world_mut().commands());
    app.world_mut().flush();
    let composer = app.world().get::<ZIndex>(ids.composer).unwrap().0;
    let corner = app.world().get::<ZIndex>(handle).unwrap().0;
    assert!(corner > composer, "{corner} must exceed {composer}");
    assert_eq!(
        app.world().get::<Node>(ids.head).unwrap().padding.right,
        zpx(3.0 + resize::HANDLE),
        "the header reserves the resize corner beside Close"
    );
}

fn identity(index: u32) -> baylee_view::CardIdentity {
    baylee_view::CardIdentity {
        index: baylee_core::ids::CardIndex::new(index),
        print: baylee_core::ids::PrintRef::new(index as u16),
        face: 0,
    }
}

fn card_link(index: u32) -> rows::ChatCardLink {
    rows::ChatCardLink {
        card: index,
        face: 0,
        print: None,
    }
}

#[test]
fn chat_previews_use_only_hand_looking_at_and_public_identities() {
    let mut view = baylee_client_core::test_support::ViewBuilder::new(2).build();
    view.hand = vec![baylee_view::HandObject {
        id: baylee_core::ids::ObjectId::new(50, 0),
        card: identity(7),
        name: "Mine".into(),
        mana_value: 1,
        colors: baylee_core::color::ColorSet::EMPTY,
        types: baylee_core::types::TypeSet::EMPTY,
        commander: false,
    }];
    view.looking_at = vec![baylee_client_core::test_support::printed(8, 0, "Shown", 8)];
    view.battlefield = vec![baylee_client_core::test_support::printed(9, 1, "Public", 9)];
    let shared = baylee_view::SharedHand {
        player: baylee_core::ids::PlayerId::new(1),
        public: false,
        cards: vec![baylee_view::HandObject {
            card: identity(10),
            ..view.hand[0].clone()
        }],
    };
    view.shared_hands = vec![shared.clone()];
    view.controlled_hands = vec![shared];
    assert_eq!(preview::in_view(&view, &card_link(7)), Some(identity(7)));
    assert_eq!(preview::in_view(&view, &card_link(8)), Some(identity(8)));
    assert_eq!(preview::in_view(&view, &card_link(9)), Some(identity(9)));
    assert_eq!(
        preview::in_view(&view, &card_link(10)),
        Some(identity(10)),
        "a hand the view explicitly shows is visible too"
    );
    assert_eq!(preview::in_view(&view, &card_link(11)), None);
}

#[test]
fn a_known_log_card_previews_with_its_printing_and_an_unknown_one_does_not() {
    let line = baylee_client_core::gamelog::LogLine {
        index: 0,
        turn: 1,
        times: 1,
        header: false,
        at: 0,
        text: "A known and an unknown card".into(),
        names: vec![
            baylee_client_core::gamelog::NameSpan {
                range: 2..7,
                id: baylee_core::ids::ObjectId::new(50, 0),
                card: Some(identity(11)),
                token: None,
            },
            baylee_client_core::gamelog::NameSpan {
                range: 20..27,
                id: baylee_core::ids::ObjectId::new(51, 0),
                card: None,
                token: None,
            },
        ],
        players: Vec::new(),
        ability: None,
        subject: None,
        crowned: false,
        phase: None,
        follows: false,
    };
    assert_eq!(
        preview::in_log(std::slice::from_ref(&line), &card_link(11)),
        Some(identity(11))
    );
    assert_eq!(preview::in_log(&[line], &card_link(12)), None);
}

#[test]
fn a_missing_picture_uses_small_art_or_the_text_face() {
    let mut images = Assets::<Image>::default();
    let mut textures = crate::textures::CardTextures::new(&mut images, 1 << 20);
    let card = identity(7);
    assert_eq!(preview::stopgap(&textures, card, false), None);
    let small =
        baylee_client_core::images::ImageKey::of(card, baylee_client_core::images::ArtSize::Small);
    textures.mark_arrived(small);
    assert_eq!(preview::stopgap(&textures, card, false), Some(small));
    let normal =
        baylee_client_core::images::ImageKey::of(card, baylee_client_core::images::ArtSize::Normal);
    textures.mark_arrived(normal);
    assert_eq!(preview::stopgap(&textures, card, false), Some(normal));
    assert_eq!(preview::stopgap(&textures, card, true), None);
}

#[test]
fn a_links_print_is_used_only_when_the_print_table_knows_it() {
    let mut statics = baylee_client_core::test_support::statics(8);
    statics.prints[4] = Some(baylee_view::PrintEntry {
        scryfall_id: "chosen-print".into(),
        lang: "EN".into(),
        finish: baylee_view::Finish::Normal,
    });
    let mut link = card_link(7);
    link.print = Some(baylee_client_core::social::BodyPrint {
        scryfall_id: "chosen-print".into(),
        lang: "en".into(),
    });
    assert_eq!(
        preview::with_requested_print(Some(&statics), &link, identity(7)),
        baylee_view::CardIdentity {
            print: baylee_core::ids::PrintRef::new(4),
            ..identity(7)
        }
    );
    link.print.as_mut().unwrap().scryfall_id = "not-in-the-table".into();
    assert_eq!(
        preview::with_requested_print(Some(&statics), &link, identity(7)),
        identity(7)
    );
}

/// Bevy's `RelativeCursorPosition` is centred: a press a quarter in from the
/// left edge is a quarter across, not the field's start.
#[test]
fn a_press_in_the_composer_lands_where_it_is_across_the_box() {
    let at = |x: f32| {
        composer::across(&bevy::ui::RelativeCursorPosition {
            cursor_over: true,
            normalized: Some(bevy::math::Vec2::new(x, 0.0)),
        })
    };
    assert!(at(-0.5).abs() < f32::EPSILON);
    assert!((at(-0.25) - 0.25).abs() < f32::EPSILON);
    assert!((at(0.0) - 0.5).abs() < f32::EPSILON);
    assert!((at(0.5) - 1.0).abs() < f32::EPSILON);
    assert!(
        (at(0.9) - 1.0).abs() < f32::EPSILON,
        "clamped past the edge"
    );
    assert!(composer::across(&bevy::ui::RelativeCursorPosition::default()).abs() < f32::EPSILON);
}

/// The window is the client's glass (owner, 26.11.2026: one look for every
/// container; 23.12.2026: blue over the game table, which keeps its look, and
/// amber in the shell), in its reading density, whose quiet ink holds 4.5 : 1 over
/// the tavern fire (`shellkit::glass`'s own test); the pill keeps a flat
/// fill, since its hover lights that fill.
#[test]
fn the_window_wears_the_clients_glass_and_its_pill_a_flat_fill() {
    let mut app = app();
    let fonts = UiFonts::default();
    let pill = chat_pill(&mut app.world_mut().commands(), &fonts, Lang::En, 2, false);
    app.world_mut().flush();
    assert_eq!(
        app.world().get::<BackgroundColor>(pill).unwrap().0,
        rows::PILL_GLASS
    );
    assert!(
        app.world()
            .get::<bevy::ui::BackgroundGradient>(pill)
            .is_none(),
        "chat_pill must not cover BackgroundColor with a gradient so Feel hover shows"
    );

    app.insert_resource(UiFonts::default())
        .init_resource::<Windows>()
        .init_resource::<crate::social::zoom::Zoom>()
        .init_resource::<LobbyChatSizing>()
        .init_resource::<LobbyChatPlacing>()
        .insert_resource(State::new(DuelPhase::Playing))
        .insert_resource(SocialHost {
            machine: Some(
                Social::start(
                    baylee_client_core::social::Me {
                        tag: "AB12".into(),
                        handle: "Alice#AB12".into(),
                        guest: false,
                        gateway: "https://example.test".into(),
                    },
                    None,
                    None,
                    baylee_client_core::social::ChatPrefs::default(),
                    1_000,
                    &mut crate::social::OsEntropy,
                )
                .0,
            ),
            ..default()
        })
        .add_systems(Update, sync_lobby_window);
    app.world_mut().resource_mut::<ChatUi>().open = true;
    app.update();
    let chat_root = app
        .world_mut()
        .query_filtered::<Entity, With<LobbyChat>>()
        .single(app.world())
        .expect("LobbyChat spawned");
    assert_eq!(
        app.world().get::<BackgroundColor>(chat_root).unwrap().0,
        Color::NONE,
        "LobbyChat must not double-composite BackgroundColor under its glass"
    );
    assert_eq!(
        app.world().get::<bevy::ui::BackgroundGradient>(chat_root),
        Some(&crate::shellkit::glass::ground_of(
            &crate::shellkit::look::DUSK,
            crate::shellkit::glass::Density::Reading
        ))
    );
    assert_eq!(
        app.world().get::<BorderColor>(chat_root),
        Some(&crate::shellkit::glass::rim_of(
            &crate::shellkit::look::DUSK
        ))
    );
}

#[test]
fn head_parts_omits_friends_button_for_guest_sessions() {
    for guest in [false, true] {
        let mut app = app();
        let fonts = UiFonts::default();
        let tabs = [fixed(ChatTab::Table, Lang::En, 0)];
        let _ = head::head_parts(
            &mut app.world_mut().commands(),
            &fonts,
            Lang::En,
            &tabs,
            &tabs[0].view,
            &head::Style::new(
                LOBBY_W,
                Frame::Lobby,
                guest,
                &tabs,
                &tabs[0].view,
                &TabFilter::standard(ChatTab::Table),
                (false, false),
            ),
        );
        app.world_mut().flush();
        let mut q = app.world_mut().query::<&ChatPress>();
        let has_friends = q.iter(app.world()).any(|p| *p == ChatPress::Friends);
        assert_eq!(has_friends, !guest, "guest={guest}");
    }
}

/// A fixed tab as the head draws it.
fn fixed(tab: ChatTab, lang: Lang, unread: u32) -> head::Tab {
    head::Tab {
        view: ChatView::Fixed(tab),
        name: tab_name(tab, lang).to_owned(),
        face: None,
        unread,
        urgent: false,
    }
}

/// The tab of the `nth` person.
fn person(nth: u16) -> head::Tab {
    let tag = format!("{nth:04x}");
    head::Tab {
        view: ChatView::With(Conv::dm("ab12", &tag).expect("two tags")),
        name: format!("Player#{tag}"),
        face: Some(format!("Player#{tag}")),
        unread: 1,
        urgent: true,
    }
}

fn group(name: &str) -> head::Tab {
    head::Tab {
        view: ChatView::With(Conv::Group { id: name.into() }),
        name: name.into(),
        face: None,
        unread: 0,
        urgent: false,
    }
}

/// What the head draws of `tabs`: its presses, each with its tooltip.
fn drawn_head(
    tabs: &[head::Tab],
    shown: &ChatView,
    lang: Lang,
    (frame, width): (Frame, f32),
) -> Vec<(ChatPress, String)> {
    let mut app = App::new();
    let filter = TabFilter::standard(shown.tab());
    let style = head::Style::new(width, frame, false, tabs, shown, &filter, (true, false));
    head::head_parts(
        &mut app.world_mut().commands(),
        &UiFonts::default(),
        lang,
        tabs,
        shown,
        &style,
    );
    app.world_mut().flush();
    app.world_mut()
        .query::<(&ChatPress, &crate::lobby::HoverHint, &crate::hud::Hint)>()
        .iter(app.world())
        .map(|(press, lobby, table)| {
            assert_eq!(lobby.0, table.0);
            (press.clone(), lobby.0.clone())
        })
        .collect()
}

/// Wherever a tab has no room, the button at the row's end leads to the list
/// that has it, and the tab shown always stands.
#[test]
fn every_tab_is_in_the_head_or_one_press_away_at_every_width_and_in_every_language() {
    for lang in Lang::ALL {
        let mut tabs = vec![
            fixed(ChatTab::All, lang, 0),
            fixed(ChatTab::Global, lang, 3),
            fixed(ChatTab::Log, lang, 0),
            fixed(ChatTab::Table, lang, 107),
            fixed(ChatTab::Team, lang, 0),
            group("Cube Pod"),
        ];
        tabs.extend((1..=30).map(person));
        for width in [300.0, 320.0, 390.0, 560.0, 844.0, 2_000.0, 9_000.0] {
            for frame in [Frame::Table, Frame::Lobby, Frame::Room] {
                for shown in [0, 3, 5, 35] {
                    let shown = &tabs[shown].view;
                    let drawn = drawn_head(&tabs, shown, lang, (frame, width));
                    let stands = |view: &ChatView| {
                        drawn
                            .iter()
                            .find(|(p, _)| *p == ChatPress::Tab(view.clone()))
                    };
                    assert!(stands(shown).is_some(), "{shown:?} at {width}");
                    let all = tabs.iter().all(|tab| stands(&tab.view).is_some());
                    let more = drawn
                        .iter()
                        .any(|(p, _)| *p == ChatPress::Older(OlderPress::Talks));
                    assert_eq!(more, !all, "at {width}");
                    for tab in &tabs {
                        if let Some((_, tip)) = stands(&tab.view) {
                            assert_eq!(*tip, tab.name);
                        }
                    }
                }
            }
        }
    }
}

/// Where not all have room the people come before the groups, and the newest
/// before the older ones.
#[test]
fn a_narrow_head_keeps_the_newest_people() {
    let mut tabs = vec![fixed(ChatTab::All, Lang::En, 0)];
    tabs.push(fixed(ChatTab::Global, Lang::En, 0));
    tabs.push(group("Cube Pod"));
    tabs.extend((1..=9).map(person));
    let drawn = drawn_head(&tabs, &tabs[1].view, Lang::En, (Frame::Lobby, 760.0));
    let people: Vec<&str> = drawn
        .iter()
        .filter(|(p, _)| matches!(p, ChatPress::Tab(view) if view.is_person()))
        .map(|(_, tip)| tip.as_str())
        .collect();
    assert!(!people.is_empty() && people.len() < 9, "{people:?}");
    let newest: Vec<String> = (1..=people.len())
        .map(|nth| format!("Player#{nth:04x}"))
        .collect();
    assert_eq!(people, newest);
    assert!(!drawn.iter().any(|(_, tip)| tip == "Cube Pod"));
}

/// Only a person's tab closes, and only the one shown wears the cross.
#[test]
fn the_cross_stands_on_the_person_shown() {
    let tabs = [
        fixed(ChatTab::Global, Lang::En, 0),
        group("Cube Pod"),
        person(1),
        person(2),
    ];
    for shown in &tabs {
        let drawn = drawn_head(&tabs, &shown.view, Lang::En, (Frame::Lobby, 2_000.0));
        let crosses: Vec<&ChatPress> = drawn
            .iter()
            .map(|(p, _)| p)
            .filter(|p| matches!(p, ChatPress::CloseTab(_)))
            .collect();
        let wanted: Vec<ChatPress> = shown
            .view
            .own()
            .filter(|_| shown.view.is_person())
            .map(|conv| ChatPress::CloseTab(conv.clone()))
            .into_iter()
            .collect();
        assert_eq!(crosses, wanted.iter().collect::<Vec<_>>());
    }
}

#[test]
fn revealing_an_intentionally_hidden_channel_only_enables_that_kind() {
    use baylee_client_core::social::{ChatPrefs, Me};
    let mut prefs = ChatPrefs::default();
    let mut filter = TabFilter::standard(ChatTab::Global);
    filter.timestamps = false;
    prefs.set_filter(ChatTab::Table, filter.clone());
    let (machine, _) = Social::start(
        Me {
            tag: "AB12".into(),
            handle: "Alice#AB12".into(),
            guest: false,
            gateway: "https://example.test".into(),
        },
        None,
        None,
        prefs,
        1_000,
        &mut crate::social::OsEntropy,
    );
    let mut app = app();
    app.world_mut().resource_mut::<SocialHost>().machine = Some(machine);
    app.world_mut().resource_mut::<ChatUi>().view = ChatView::Fixed(ChatTab::Table);
    let button = filter::hidden_notice(
        &mut app.world_mut().commands(),
        &UiFonts::default(),
        Lang::En,
        ChatTab::Table,
        LOBBY_INKS,
    );
    app.world_mut().flush();
    testing::click(&mut app, button);
    testing::click(&mut app, button);
    let machine = app.world().resource::<SocialHost>().machine().unwrap();
    filter.table = true;
    assert_eq!(machine.prefs().filter(ChatTab::Table), filter);
}

#[test]
fn filter_dialog_distributes_reset_and_done_symmetrically() {
    use baylee_client_core::social::{ChatPrefs, Me};

    let (machine, _) = Social::start(
        Me {
            tag: "AB12".into(),
            handle: "Alice#AB12".into(),
            guest: false,
            gateway: "https://example.test".into(),
        },
        None,
        None,
        ChatPrefs::default(),
        1_000,
        &mut crate::social::OsEntropy,
    );
    let mut app = app();
    app.insert_resource(SocialHost {
        machine: Some(machine),
        ..default()
    })
    .insert_resource(ChatUi {
        filters: Some(ChatTab::Table),
        ..default()
    })
    .insert_resource(UiFonts::default())
    .init_resource::<super::super::zoom::Zoom>()
    .add_systems(Update, filter::filter_dialog);
    app.update();

    let mut buttons = app
        .world_mut()
        .query::<(Entity, &ChatPress, &Node, &ChildOf)>();
    let actions: Vec<(ChatPress, Node, Entity)> = buttons
        .iter(app.world())
        .filter(|(_, p, _, _)| matches!(p, ChatPress::FilterReset | ChatPress::FilterDone))
        .map(|(_, p, n, parent)| (p.clone(), n.clone(), parent.parent()))
        .collect();
    assert_eq!(actions.len(), 2);
    assert_eq!(actions[0].2, actions[1].2, "shared horizontal footer row");
    assert_eq!(
        app.world().get::<Node>(actions[0].2).unwrap().width,
        Val::Percent(100.0)
    );
    for (_, node, _) in &actions {
        assert!((node.flex_grow - 1.0).abs() < f32::EPSILON);
        assert_eq!(node.flex_basis, Val::Px(0.0));
    }
    let (button, _, _, grid) = buttons
        .iter(app.world())
        .find(|(_, press, _, _)| **press == ChatPress::Filter(FilterKind::Table))
        .unwrap();
    assert_eq!(
        app.world().get::<Node>(grid.parent()).unwrap().display,
        Display::Grid
    );
    let mark = app.world().get::<Children>(button).unwrap()[0];
    assert_eq!(
        app.world().get::<Text>(mark).unwrap().0,
        glyph::CHECK.to_string()
    );
    testing::click(&mut app, button);
    app.update();
    assert_eq!(
        app.world().get::<Text>(mark).unwrap().0,
        glyph::MINUS.to_string()
    );
    assert_eq!(app.world().get::<Children>(button).unwrap()[0], mark);
}

#[test]
fn empty_composer_disables_send_with_hover_tooltip() {
    use baylee_client_core::social::{ChatPrefs, Me};

    let (mut machine, _) = Social::start(
        Me {
            tag: "AB12".into(),
            handle: "Alice#AB12".into(),
            guest: false,
            gateway: "https://example.test".into(),
        },
        None,
        None,
        ChatPrefs::default(),
        1_000,
        &mut crate::social::OsEntropy,
    );
    let mut client = app();
    let mut mounted = composer::Mounted::default();
    let parent = client.world_mut().spawn_empty().id();
    let mut repaint = |client: &mut App, machine: &Social| {
        mounted.sync(
            &mut client.world_mut().commands(),
            parent,
            &UiFonts::default(),
            Lang::En,
            machine,
            &ChatUi {
                typing: true,
                ..default()
            },
            Frame::Lobby,
        );
        client.world_mut().flush();
    };
    repaint(&mut client, &machine);
    let has_send_press = client
        .world_mut()
        .query::<&ChatPress>()
        .iter(client.world())
        .any(|p| *p == ChatPress::Send);
    assert!(
        !has_send_press,
        "empty composer does not offer clickable Send"
    );
    let send = client
        .world_mut()
        .query_filtered::<(Entity, &crate::lobby::HoverHint, &crate::hud::Hint), With<InteractionDisabled>>()
        .iter(client.world())
        .find_map(|(id, lobby, hud)| (!lobby.0.is_empty() && lobby.0 == hud.0).then_some(id))
        .expect("disabled Send exposes a hover tooltip");
    let field = client
        .world_mut()
        .query_filtered::<Entity, With<composer::ComposerTextBox>>()
        .single(client.world())
        .unwrap();
    let children = |world: &World| world.get::<Children>(field).unwrap().to_vec();
    let spans = children(client.world());
    let visible = |world: &World| {
        children(world)
            .iter()
            .map(|&id| world.get::<TextSpan>(id).unwrap().0.as_str())
            .collect::<String>()
    };
    for next in ["g", "ü", "🌿"] {
        machine.composer_mut().typed(next);
        repaint(&mut client, &machine);
        let world = client.world();
        assert_eq!(children(world), spans, "typing keeps the same spans");
        assert_eq!(world.get::<ChatPress>(send), Some(&ChatPress::Send));
        assert!(world.get::<InteractionDisabled>(send).is_none());
    }
    assert_eq!(visible(client.world()), "gü🌿|");
    machine.composer_mut().place("gü".len(), None);
    repaint(&mut client, &machine);
    assert_eq!(visible(client.world()), "gü|🌿");
    machine.composer_mut().place(0, Some("gü".len()));
    repaint(&mut client, &machine);
    assert_eq!(visible(client.world()), "gü🌿");
    machine.composer_mut().typed("hi ");
    repaint(&mut client, &machine);
    assert_eq!(visible(client.world()), "hi |🌿");
}

#[test]
fn chat_pill_is_visible_and_table_chat_steps_aside_for_open_friends_drawer() {
    use baylee_client_core::social::{ChatPrefs, Me};

    let mut pill_app = app();
    let fonts = UiFonts::default();
    let pill = chat_pill(
        &mut pill_app.world_mut().commands(),
        &fonts,
        Lang::En,
        1,
        false,
    );
    pill_app.world_mut().flush();
    assert_eq!(
        pill_app.world().get::<Node>(pill).unwrap().display,
        Display::Flex,
        "chat_pill must be laid out and clickable when chat is closed"
    );
    assert_ne!(
        pill_app.world().get::<Visibility>(pill).copied(),
        Some(Visibility::Hidden),
        "chat_pill must not spawn hidden"
    );

    let (machine, _) = Social::start(
        Me {
            tag: "AB12".into(),
            handle: "Alice#AB12".into(),
            guest: false,
            gateway: "https://example.test".into(),
        },
        None,
        None,
        ChatPrefs::default(),
        1_000,
        &mut crate::social::OsEntropy,
    );
    let mut table_app = app();
    table_app
        .insert_resource(UiFonts::default())
        .init_resource::<Windows>()
        .init_resource::<crate::social::zoom::Zoom>()
        .init_resource::<LobbyChatSizing>()
        .init_resource::<LobbyChatPlacing>()
        .insert_resource(crate::social::drawer::DrawerSlide(0.0))
        .insert_resource(State::new(DuelPhase::Playing))
        .insert_resource(SocialHost {
            machine: Some(machine),
            ..default()
        })
        .add_systems(Update, sync_lobby_window);

    // Closed at a table on Frame 0: spawns hidden, never flashing at (12, 0).
    table_app.update();
    let chat_root = table_app
        .world_mut()
        .query_filtered::<Entity, With<LobbyChat>>()
        .single(table_app.world())
        .expect("LobbyChat spawned");
    assert_eq!(
        *table_app.world().get::<Visibility>(chat_root).unwrap(),
        Visibility::Hidden,
        "closed table chat must spawn Visibility::Hidden on Frame 0"
    );

    // Open at a table alongside the Friends Drawer: shifts right edge past the drawer.
    table_app.world_mut().resource_mut::<ChatUi>().open = true;
    table_app.update();
    let Val::Px(right_closed_drawer) = table_app.world().get::<Node>(chat_root).unwrap().right
    else {
        panic!("table chat right is in px");
    };
    table_app
        .world_mut()
        .insert_resource(crate::social::drawer::DrawerSlide(1.0));
    table_app.update();
    let Val::Px(right_open_drawer) = table_app.world().get::<Node>(chat_root).unwrap().right else {
        panic!("table chat right is in px");
    };
    assert!(
        right_open_drawer >= right_closed_drawer + 300.0,
        "table chat ({right_open_drawer}) must step left of the open Friends Drawer ({right_closed_drawer})"
    );
}

#[test]
fn chat_surface_and_pill_stay_hidden_while_arrival_cover_stands() {
    use baylee_client_core::social::{ChatPrefs, Me, Social};

    let mut app = app();
    let (machine, _) = Social::start(
        Me {
            tag: "AB12".into(),
            handle: "Alice#AB12".into(),
            guest: false,
            gateway: "https://example.test".into(),
        },
        None,
        None,
        ChatPrefs::default(),
        1_000,
        &mut crate::social::OsEntropy,
    );
    app.insert_resource(UiFonts::default())
        .init_resource::<Windows>()
        .init_resource::<crate::social::zoom::Zoom>()
        .init_resource::<LobbyChatSizing>()
        .init_resource::<LobbyChatPlacing>()
        .insert_resource(State::new(DuelPhase::Opening))
        .insert_resource(SocialHost {
            machine: Some(machine),
            ..default()
        })
        .add_systems(Update, sync_lobby_window);

    // During DuelPhase::Opening, LobbyChat must not appear as a pill or window.
    app.update();
    assert!(
        app.world_mut()
            .query_filtered::<&Visibility, With<LobbyChat>>()
            .iter(app.world())
            .all(|v| *v == Visibility::Hidden),
        "Chat pill must stay hidden during DuelPhase::Opening"
    );

    // Once Playing opens, an open chat panel becomes visible, and an active
    // arrival Journey cover immediately hides it again.
    app.insert_resource(State::new(DuelPhase::Playing));
    app.world_mut().resource_mut::<ChatUi>().open = true;
    app.update();
    let vis = *app
        .world_mut()
        .query_filtered::<&Visibility, With<LobbyChat>>()
        .single(app.world())
        .expect("LobbyChat spawned");
    assert_eq!(vis, Visibility::Visible);

    app.init_resource::<crate::arrival::Journey>();
    crate::arrival::start_login(&mut app);
    app.update();
    let vis = *app
        .world_mut()
        .query_filtered::<&Visibility, With<LobbyChat>>()
        .single(app.world())
        .expect("LobbyChat retained");
    assert_eq!(
        vis,
        Visibility::Hidden,
        "Chat must stay hidden while the arrival cover stands"
    );
}

/// Red while the doors took the chat door out of the duel on every frame:
/// the mutable borrow marked the duel changed on each one, also on the
/// front door, where nobody had pressed anything (`/changed`: `Duel`, 60 of
/// 60 frames). A door that is there is still taken.
#[test]
fn no_chat_door_no_write_of_the_duel() {
    let mut app = App::new();
    app.init_resource::<SocialHost>()
        .init_resource::<ChatUi>()
        .init_resource::<Duel>()
        .add_systems(Update, doors);
    app.update();
    let tick = app.world().read_change_tick();
    app.update();
    let world = app.world();
    assert!(
        !world
            .resource_ref::<Duel>()
            .last_changed()
            .is_newer_than(tick, world.read_change_tick()),
        "the duel was written with no door to open"
    );

    app.world_mut().resource_mut::<Duel>().chat_door = Some(ChatDoor::Log);
    app.update();
    assert_eq!(app.world().resource::<Duel>().chat_door, None);
}
