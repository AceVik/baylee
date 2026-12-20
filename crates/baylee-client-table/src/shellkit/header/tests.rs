//! Native desktop header overflow, measured by Bevy with the shipped fonts.

use super::testing::{HANDLE, bounds, layout_app};
use super::*;
use crate::hud::UiFonts;
use crate::shellkit::focus::Stop;
use crate::shellkit::{InputClass, Platform, ShellMetrics, TextSize, Viewport};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::replay::words::ReplayPhrase;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Action {
    Nav(u8),
    Gateway,
    Gear,
    Chat,
    Friends,
    Bell,
    Account,
    Back,
}

impl Action {
    fn stop(self) -> Stop {
        let id = match self {
            Self::Nav(n) => return Stop::item("header-qa", "nav", n),
            Self::Gateway => "gateway",
            Self::Gear => "gear",
            Self::Chat => "chat",
            Self::Friends => "friends",
            Self::Bell => "bell",
            Self::Account => "account",
            Self::Back => "back",
        };
        Stop::new("header-qa", id)
    }
}

const ACTIONS: [Action; 10] = [
    Action::Nav(0),
    Action::Nav(1),
    Action::Nav(2),
    Action::Nav(3),
    Action::Gateway,
    Action::Gear,
    Action::Chat,
    Action::Friends,
    Action::Bell,
    Action::Account,
];

/// The lobby's three tools, including chat's word and both social counts.
fn tool(
    commands: &mut Commands,
    kit: Kit,
    action: Action,
    glyph: char,
    word: Option<&str>,
    count: bool,
) -> Entity {
    let face = commands
        .spawn(Node {
            align_items: AlignItems::Center,
            column_gap: kit.m.px(6.0),
            ..default()
        })
        .id();
    let icon = commands
        .spawn((Text::new(glyph.to_string()), icon_tf(kit.fonts, kit.m.text)))
        .id();
    commands.entity(face).add_child(icon);
    if let Some(word) = word {
        let words = label(commands, kit, word, kit.m.text, tokens::INK);
        commands.entity(face).add_child(words);
    }
    if count {
        let number = commands
            .spawn((Text::new("0"), tf_bold(kit.fonts, kit.m.text)))
            .id();
        commands.entity(face).add_child(number);
    }
    hit(commands, kit, face, (action, action.stop()))
}

fn draw(
    app: &mut App,
    fonts: &UiFonts,
    width: f32,
    step: TextSize,
    lang: Lang,
    gateway: &str,
) -> Entity {
    let view = Viewport::desktop(width, 800.0);
    draw_in(app, fonts, view, step, lang, gateway)
}

fn draw_in(
    app: &mut App,
    fonts: &UiFonts,
    view: Viewport,
    step: TextSize,
    lang: Lang,
    gateway: &str,
) -> Entity {
    let width = view.width;
    let kit = Kit {
        fonts,
        m: ShellMetrics::of(view, step),
        language: lang,
    };
    let nav = [
        Phrase::ShellPlay.text(lang),
        Phrase::ShellDecks.text(lang),
        ReplayPhrase::NavReplays.text(lang),
        Phrase::Settings.text(lang),
    ];
    for label in nav {
        assert!(
            label.chars().count() <= tokens::NAV_BUDGET.of(lang == Lang::De),
            "{lang:?}: {label}"
        );
    }
    let mut commands = app.world_mut().commands();
    let root = commands
        .spawn(Node {
            width: px_fixed(width),
            height: px_fixed(800.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let tools = [
        tool(&mut commands, kit, Action::Gear, '\u{f013}', None, false),
        tool(
            &mut commands,
            kit,
            Action::Chat,
            crate::hud::glyph::CHAT,
            Some(Phrase::ShellChat.text(lang)),
            true,
        ),
        tool(
            &mut commands,
            kit,
            Action::Friends,
            crate::hud::glyph::FRIENDS,
            None,
            true,
        ),
    ];
    let bar = header(
        &mut commands,
        kit,
        &HeaderLook {
            brand: "Baylee",
            build: "0.1.0-beta.8",
            nav: &nav,
            active: Some(3),
            reach: Reach::Up,
            gateway,
            counts: Some(LobbyStats {
                players_online: 2,
                tables_waiting: 0,
                games_running: 4,
            }),
            unread: 0,
            handle: Some(HANDLE),
            return_pill: None,
            tools: &tools,
        },
        HeaderActions {
            nav: |i| {
                let action = Action::Nav(u8::try_from(i).expect("four tabs"));
                (action, action.stop())
            },
            gateway: (Action::Gateway, Action::Gateway.stop()),
            bell: (Action::Bell, Action::Bell.stop()),
            account: (Action::Account, Action::Account.stop()),
            back: (Action::Back, Action::Back.stop()),
        },
    );
    commands.entity(root).add_child(bar);
    app.world_mut().flush();
    app.update();
    app.update();
    root
}

fn assert_controls_fit(app: &mut App, root: Entity, width: f32, step: TextSize) {
    let viewport = bounds(app.world(), root);
    assert!((viewport.width() - width).abs() < 0.5, "{viewport:?}");
    let m = ShellMetrics::of(Viewport::desktop(width, 800.0), step);
    let mut controls = app.world_mut().query::<(Entity, &Action, &Stop, &Role)>();
    let drawn: Vec<_> = controls.iter(app.world()).collect();
    assert_eq!(drawn.len(), ACTIONS.len());
    let mut right = viewport.min.x + m.body;
    for action in ACTIONS {
        let &(entity, _, stop, role) = drawn
            .iter()
            .find(|(_, got, _, _)| **got == action)
            .expect("every action still exists");
        assert_eq!(
            *stop,
            action.stop(),
            "{action:?}: focus stays on its action"
        );
        assert_eq!(*role, Role::Hit);
        let rect = bounds(app.world(), entity);
        assert!(
            rect.width() >= m.hit - 0.5 && rect.height() >= m.hit - 0.5,
            "{action:?}: {rect:?}"
        );
        assert!(
            rect.min.x >= right - 0.5,
            "{action:?} overlaps the preceding action: {rect:?}"
        );
        assert!(
            rect.max.x <= viewport.max.x - m.body + 0.5,
            "{action:?} overflows {width}: {rect:?}"
        );
        assert!(
            rect.min.y >= viewport.min.y && rect.max.y <= viewport.min.y + m.header + 0.5,
            "{action:?}: {rect:?}"
        );
        right = rect.max.x;
    }
    let mut labels = app
        .world_mut()
        .query::<(&Text, &bevy::text::TextLayoutInfo)>();
    // The pill draws the name and, quieter after it, the tag.
    let (name, tag) = HANDLE.split_once('#').expect("a handle has a tag");
    let tag = format!("#{tag}");
    assert!(
        labels.iter(app.world()).any(|(text, _)| text.0 == tag),
        "the account's tag stays drawn"
    );
    let (_, layout) = labels
        .iter(app.world())
        .find(|(text, _)| text.0 == name)
        .expect("the full account name stays drawn");
    assert!(
        !layout.glyphs.is_empty(),
        "the test must measure real glyphs"
    );
}

/// The reported 13-pixel account overflow: four tabs, full handle, all
/// social tools, gateway status and a localhost URL, at default text size.
#[test]
fn signed_in_desktop_header_keeps_every_control_inside_1280() {
    let (mut app, fonts) = layout_app();
    let root = draw(
        &mut app,
        &fonts,
        1280.0,
        TextSize::M,
        Lang::En,
        "http://127.0.0.1:21888",
    );
    assert_controls_fit(&mut app, root, 1280.0, TextSize::M);
}

/// Address length cannot move the account off screen. Localisation and
/// text size still leave all ten actions and their focus stops reachable.
#[test]
fn long_gateway_labels_yield_to_actions_across_desktop_sizes() {
    let (mut app, fonts) = layout_app();
    let gateway = format!("https://localhost:21888/{}", "gateway-address/".repeat(16));
    for lang in [Lang::En, Lang::De] {
        for step in TextSize::ALL {
            let width = 1280.0 * step.factor();
            let root = draw(&mut app, &fonts, width, step, lang, &gateway);
            assert_controls_fit(&mut app, root, width, step);
            app.world_mut().entity_mut(root).despawn();
        }
    }
}

/// A long gateway address remains available and clipped to its own line.
/// All three status values stay together, clear of the address.
#[test]
fn desktop_gateway_stacks_status_and_bounds_the_address() {
    let (mut app, fonts) = layout_app();
    let gateway = format!("https://localhost:21888/{}", "gateway-address/".repeat(16));
    draw(&mut app, &fonts, 1280.0, TextSize::M, Lang::En, &gateway);
    let mut labels = app.world_mut().query::<(Entity, &Text, &ChildOf)>();
    let (name, address) = labels
        .iter(app.world())
        .find(|(_, text, _)| text.0 == gateway)
        .map(|(entity, _, parent)| (entity, parent.parent()))
        .expect("the complete gateway address");
    let (counts, metrics) = labels
        .iter(app.world())
        .find(|(_, text, _)| text.0 == "2 online")
        .map(|(entity, _, parent)| (entity, parent.parent()))
        .expect("online status");
    let world = app.world();
    let parent = world.get::<ChildOf>(address).unwrap().parent();
    assert_eq!(world.get::<ChildOf>(metrics).unwrap().parent(), parent);
    let row = world.get::<Node>(parent).expect("gateway row");
    assert_eq!(row.flex_direction, FlexDirection::Row);
    assert_eq!(row.flex_wrap, FlexWrap::Wrap);
    assert_eq!(row.overflow, Overflow::clip_x());
    assert_eq!(
        world.get::<Node>(address).unwrap().overflow,
        Overflow::clip_x()
    );
    let name_rect = bounds(world, address);
    let counts_rect = bounds(world, counts);
    assert!(name_rect.max.y <= counts_rect.min.y + 0.5);
    assert!(name_rect.max.x <= bounds(world, parent).max.x + 0.5);
    assert!(counts_rect.min.x >= bounds(world, parent).min.x - 0.5);
    for (metric, expected) in [(GatewayMetric::Waiting, "0"), (GatewayMetric::Running, "4")] {
        let (entity, value, group) = labels
            .iter(app.world())
            .find(|(e, _, _)| app.world().get::<GatewayMetric>(*e) == Some(&metric))
            .expect("table and game counters");
        assert_eq!(value.0, expected);
        assert_eq!(group.parent(), metrics);
        let rect = bounds(app.world(), entity);
        assert!(counts_rect.max.x <= rect.min.x + 0.5);
        assert!(rect.max.x <= bounds(app.world(), parent).max.x + 0.5);
    }
    let laid = app
        .world()
        .get::<bevy::text::TextLayoutInfo>(counts)
        .expect("status glyphs");
    assert!(
        laid.size.x <= bounds(app.world(), parent).width() + 0.5,
        "status stays readable"
    );
    let laid_address = app
        .world()
        .get::<bevy::text::TextLayoutInfo>(name)
        .expect("address glyphs");
    assert!(
        laid_address.size.x > name_rect.width(),
        "a long address is actually clipped"
    );
}

/// Signed-in 1280 × 720 with chat, language, donations and the account
/// visible left 220 pixels for the name and counters inside the pill.
#[test]
fn gateway_reserves_a_full_line_for_the_name_when_counts_grow() {
    let (mut app, fonts) = layout_app();
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(Viewport::desktop(1280., 720.), TextSize::M),
        language: Lang::De,
    };
    let gateway = "Baylee · Testrealm";
    let mut commands = app.world_mut().commands();
    let group = activity::wide(
        &mut commands,
        kit,
        &HeaderLook {
            brand: "Baylee",
            build: "",
            nav: &[],
            active: None,
            reach: Reach::Up,
            gateway,
            counts: Some(LobbyStats {
                players_online: 127,
                tables_waiting: 2,
                games_running: 36,
            }),
            unread: 0,
            handle: Some(HANDLE),
            return_pill: None,
            tools: &[],
        },
    );
    let viewport = commands
        .spawn(Node {
            width: px_fixed(220.),
            height: px_fixed(kit.m.header),
            align_items: AlignItems::Center,
            ..default()
        })
        .add_child(group)
        .id();
    app.world_mut().flush();
    let mut labels = app
        .world_mut()
        .query::<(Entity, &Text, &bevy::text::TextLayoutInfo)>();
    for (width, stacked) in [(220., true), (420., false), (220., true)] {
        app.world_mut().get_mut::<Node>(viewport).unwrap().width = px_fixed(width);
        app.update();
        app.update();
        let world = app.world();
        let available = bounds(world, viewport);
        let mut measure = |value: &str| {
            let (entity, _, glyphs) = labels
                .iter(world)
                .find(|(_, text, _)| text.0 == value)
                .expect("label");
            let rect = bounds(world, entity);
            assert!(!glyphs.glyphs.is_empty());
            assert!(glyphs.size.x <= rect.width() + 0.5, "{value}: {rect:?}");
            assert!(
                available.contains(rect.min) && available.contains(rect.max),
                "{value}: {rect:?}"
            );
            rect
        };
        let name = measure(gateway);
        let online = measure("127 online");
        assert!(online.max.x <= measure("2").min.x);
        assert!(measure("2").max.x <= measure("36").min.x);
        if stacked {
            assert!(name.max.y <= online.min.y);
        } else {
            assert!(name.max.x <= online.min.x);
            assert!((name.center().y - online.center().y).abs() <= 1.);
        }
    }
}

/// A resize returns space to the gateway without rebuilding or replacing
/// the account, navigation or their focus bindings.
#[test]
fn desktop_header_gives_the_gateway_space_back_on_resize() {
    let (mut app, fonts) = layout_app();
    let gateway = format!("https://localhost:21888/{}", "gateway-address/".repeat(16));
    let root = draw(&mut app, &fonts, 1280.0, TextSize::M, Lang::En, &gateway);
    let mut controls = app.world_mut().query::<(Entity, &Action)>();
    let before: Vec<_> = controls.iter(app.world()).map(|(e, a)| (e, *a)).collect();
    let gateway = before
        .iter()
        .find(|(_, a)| *a == Action::Gateway)
        .expect("gateway")
        .0;
    let narrow = bounds(app.world(), gateway).width();
    app.world_mut()
        .get_mut::<Node>(root)
        .expect("viewport")
        .width = px_fixed(1920.0);
    app.update();
    app.update();
    assert_controls_fit(&mut app, root, 1920.0, TextSize::M);
    let after: Vec<_> = controls.iter(app.world()).map(|(e, a)| (e, *a)).collect();
    assert_eq!(after, before, "resizing retains the same action entities");
    assert!(
        bounds(app.world(), gateway).width() > narrow + 500.0,
        "the gateway reclaims the extra width"
    );
}

#[test]
fn narrow_desktop_with_large_german_text_wraps_without_losing_actions() {
    let (mut app, fonts) = layout_app();
    let root = draw(&mut app, &fonts, 960.0, TextSize::Xl, Lang::De, "Local QA");
    assert_every_action_is_reachable(&mut app, root, 160.0);
}

/// 20.12.2026: a browser on a phone held upright showed the brand, two tabs
/// and half a dot; settings, the language and the account, with it the way to
/// sign out, stood beyond the window.
#[test]
fn the_bar_takes_a_second_row_in_a_narrow_window_and_never_in_a_native_app() {
    for frame in [Frame::Phone, Frame::Compact, Frame::Narrow] {
        assert!(wraps(frame, Platform::Web), "{frame:?}");
        assert!(wraps(frame, Platform::Desktop), "{frame:?}");
        assert!(!wraps(frame, Platform::Mobile), "{frame:?}");
    }
    for frame in [Frame::Wide, Frame::Vast] {
        assert!(!wraps(frame, Platform::Web), "{frame:?}");
    }
}

/// And on it everything is within reach.
#[test]
fn an_upright_phone_in_a_browser_keeps_every_action() {
    for width in [360.0, 390.0, 430.0] {
        let (mut app, fonts) = layout_app();
        let view = Viewport {
            width,
            height: 780.0,
            platform: Platform::Web,
            input: InputClass::Touch,
        };
        let root = draw_in(
            &mut app,
            &fonts,
            view,
            TextSize::M,
            Lang::De,
            "gateway.baylee.app",
        );
        assert_every_action_is_reachable(&mut app, root, 260.0);
    }
}

fn assert_every_action_is_reachable(app: &mut App, root: Entity, depth: f32) {
    let viewport = bounds(app.world(), root);
    let world = app.world_mut();
    let entities: Vec<_> = world
        .query::<(Entity, &Action)>()
        .iter(world)
        .map(|(e, a)| (e, *a))
        .collect();
    assert_eq!(entities.len(), ACTIONS.len());
    let rects: Vec<_> = entities
        .iter()
        .map(|(e, a)| (*a, bounds(app.world(), *e)))
        .collect();
    for (index, (action, rect)) in rects.iter().enumerate() {
        assert!(
            rect.width() >= 35.0 && rect.height() >= 35.0,
            "usable {action:?}: {rect:?}"
        );
        assert!(
            rect.min.x >= viewport.min.x && rect.max.x <= viewport.max.x + 0.5,
            "{action:?}: {rect:?}"
        );
        assert!(
            rect.min.y >= viewport.min.y && rect.max.y <= viewport.min.y + depth,
            "{action:?}: {rect:?}"
        );
        for (other, next) in &rects[index + 1..] {
            let overlap = rect.intersect(*next);
            assert!(
                overlap.width() <= 0.5 || overlap.height() <= 0.5,
                "{action:?} overlaps {other:?}"
            );
        }
    }
}

fn assert_before_account_order(width: f32, step: TextSize, lang: Lang) {
    #[derive(Component)]
    struct BeforeAccountProbe;

    let (mut app, fonts) = layout_app();
    let kit = Kit {
        fonts: &fonts,
        m: ShellMetrics::of(Viewport::desktop(width, 800.0), step),
        language: lang,
    };
    let nav = [
        Phrase::ShellPlay.text(lang),
        Phrase::ShellDecks.text(lang),
        ReplayPhrase::NavReplays.text(lang),
    ];
    let mut commands = app.world_mut().commands();
    let root = commands
        .spawn(Node {
            width: px_fixed(width),
            height: px_fixed(800.0),
            flex_direction: FlexDirection::Column,
            ..default()
        })
        .id();
    let tools = [
        tool(&mut commands, kit, Action::Gear, '\u{f013}', None, false),
        tool(
            &mut commands,
            kit,
            Action::Friends,
            crate::hud::glyph::FRIENDS,
            None,
            true,
        ),
    ];
    let probe = tool(&mut commands, kit, Action::Back, '\u{f004}', None, false);
    commands.entity(probe).insert(BeforeAccountProbe);
    let bar = header_with_before_account(
        &mut commands,
        kit,
        &HeaderLook {
            brand: "Baylee",
            build: "0.1.0-beta.8",
            nav: &nav,
            active: Some(0),
            reach: Reach::Up,
            gateway: "alpha.baylee.invalid",
            counts: Some(LobbyStats::default()),
            unread: 2,
            handle: Some(HANDLE),
            return_pill: None,
            tools: &tools,
        },
        HeaderActions {
            nav: |i| {
                let action = Action::Nav(u8::try_from(i).expect("nav"));
                (action, action.stop())
            },
            gateway: (Action::Gateway, Action::Gateway.stop()),
            bell: (Action::Bell, Action::Bell.stop()),
            account: (Action::Account, Action::Account.stop()),
            back: (Action::Back, Action::Back.stop()),
        },
        Some(probe),
    );
    commands.entity(root).add_child(bar);
    app.world_mut().flush();
    app.update();
    app.update();

    let children: Vec<Entity> = app
        .world()
        .get::<Children>(bar)
        .expect("header children")
        .iter()
        .collect();
    let bell_idx = children
        .iter()
        .position(|&e| app.world().get::<HeaderTrigger>(e) == Some(&HeaderTrigger::Bell))
        .expect("bell");
    let probe_idx = children
        .iter()
        .position(|&e| e == probe)
        .expect("before_account probe");
    let account_idx = children
        .iter()
        .position(|&e| app.world().get::<HeaderTrigger>(e) == Some(&HeaderTrigger::Account))
        .expect("account");
    assert!(bell_idx < probe_idx && probe_idx + 1 == account_idx);

    let r_bell = bounds(app.world(), children[bell_idx]);
    let r_probe = bounds(app.world(), probe);
    let r_account = bounds(app.world(), children[account_idx]);
    assert!(r_bell.max.x <= r_probe.min.x + 0.5);
    assert!(r_probe.max.x <= r_account.min.x + 0.5);
    assert!(r_account.max.x <= width + 0.5);
}

#[test]
fn before_account_control_sits_immediately_left_of_account_across_desktop_widths() {
    for (width, step, lang) in [
        (1280.0, TextSize::M, Lang::En),
        (1440.0, TextSize::Xl, Lang::De),
    ] {
        assert_before_account_order(width, step, lang);
    }
}
