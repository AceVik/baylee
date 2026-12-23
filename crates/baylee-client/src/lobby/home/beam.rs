//! The home's top line: a carved beam with the lobby's three pages at the
//! left and the chips at the right. It stands over every page of a window
//! the home covers, in the kit header's place (`super::super::header`).
//!
//! Between the two hangs one brass tab while something waits for the player:
//! a game of theirs, a table, a lost connection. No strip lies over the
//! painting for it.

use super::Home;
use crate::ambience::{Feel, FeelBorder, FeelShadow};
use crate::hud::{glyph, icon_tf, tf_bold};
use crate::lobby::header::{self, HeaderPress, activity};
use crate::lobby::hint::HoverHint;
use crate::lobby::play::{PlayPress, StepPage};
use crate::lobby::{LobbyScreen, LobbyState, Press, SettingsPress, orders};
use crate::shellkit::controls::{Kit, hit};
use crate::shellkit::focus::Stop;
use crate::shellkit::header::{self as kit_header, HeaderTrigger, Reach};
use crate::shellkit::{Role, ShellMetrics, px_fixed, tokens};
use crate::social::HeaderCount;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::lobby::gateway_info::Behind;
use baylee_client_core::lobby::strips::Strip;
use bevy::prelude::*;

/// The beam's picture (`art/baylee/lobby/README.md`).
const PICTURE: &str = "scenes/lobby/beam.webp";

/// Brass, as it lies on the carved wood.
const EDGE: Color = Color::srgb(0.690, 0.541, 0.235);
const EDGE_HOT: Color = Color::srgb(0.941, 0.847, 0.573);
const PLATE: [Color; 2] = [
    Color::srgb(0.941, 0.847, 0.573),
    Color::srgb(0.769, 0.612, 0.267),
];
const PLATE_INK: Color = Color::srgb(0.173, 0.106, 0.031);
/// A page's name on the bare wood.
const NAME: Color = Color::srgb(0.914, 0.839, 0.651);
/// A chip: dark wood, warmer under the pointer.
const CHIP: Color = Color::srgb(0.176, 0.114, 0.059);
const CHIP_HOT: Color = Color::srgb(0.302, 0.200, 0.106);
const CHIP_INK: Color = Color::srgb(0.953, 0.890, 0.722);
/// The season's present.
const PRESENT: Color = Color::srgb(0.941, 0.690, 0.314);

/// The beam's ground, whose picture is hung once the assets can be asked.
#[derive(Component)]
pub(super) struct Wood;

/// One of the three pages, by its number in the header's row.
#[derive(Component, Clone, Copy)]
pub(super) struct Page(usize);

/// What a page's name is written with.
#[derive(Component, Clone, Copy)]
pub(super) struct PageInk(usize);

/// A stop for the keys, which the beam has only while the home is in front:
/// every page has its own table of stops.
#[derive(Component, Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Along(&'static str);

/// The beam's stops from its left end to its right one.
pub(super) const ORDER: [&str; 12] = [
    "baylee", "lobby", "decks", "replays", "return", "advent", "gateway", "chat", "friends",
    "bell", "settings", "quit",
];
/// The same on Play's step and over the book, where the way back stands in the pages' place.
pub(super) const STEP_ORDER: [&str; 10] = [
    "baylee", "back", "return", "advent", "gateway", "chat", "friends", "bell", "settings", "quit",
];
/// Where the half begins that hangs over the tower and the hourglass.
pub(super) const RIGHT_HALF: usize = 5;

/// Where the season's calendar hangs its chip, for the module that has one
/// on this device to fill (`lobby/advent`).
#[derive(Component, Clone, Copy)]
pub(in crate::lobby) struct SeasonPlace {
    size: Size,
    metrics: ShellMetrics,
}

/// The measures of the things on the beam.
#[derive(Clone, Copy, PartialEq, Debug)]
struct Size {
    /// A chip's height.
    high: f32,
    /// The type size.
    text: f32,
    /// The space between two things.
    gap: f32,
}

impl Size {
    /// For a beam this high: 44 to 52 pixels, and what a large screen makes
    /// of it.
    fn of(beam: f32) -> Self {
        Self {
            high: (beam * 0.66).round(),
            text: (beam * 0.305).max(13.5),
            gap: (beam * 0.18).round(),
        }
    }
}

/// Where a page under Play or the guest book leads back to, in the place of the lobby's three
/// pages: what the plate says, what the page is called, and the press.
pub(in crate::lobby) fn upward(state: &LobbyState) -> Option<(Phrase, Phrase, Press)> {
    if super::in_book(state) {
        return Some((
            Phrase::ShellPlay,
            Phrase::BookTitle,
            Press::Header(HeaderPress::Nav(0)),
        ));
    }
    if super::under_book(state) {
        let name = match state.hub {
            crate::lobby::Hub::Decks => Phrase::BookDecks,
            _ => Phrase::BookReplays,
        };
        let press = Press::Hub(crate::lobby::HubPress::Book(super::BookPress::Open));
        return Some((Phrase::BookTitle, name, press));
    }
    if !super::under_play(state) {
        return None;
    }
    let step = Press::Play(PlayPress::Step);
    Some(match state.play.page {
        StepPage::Step => (
            Phrase::ShellPlay,
            Phrase::HubPlay,
            Press::Header(HeaderPress::Nav(0)),
        ),
        StepPage::House => (Phrase::HubPlay, Phrase::StepHouse, step),
        StepPage::All => (Phrase::HubPlay, Phrase::StepAll, step),
    })
}

/// What the brass tab says and does.
pub(in crate::lobby) fn waits(state: &LobbyState) -> Option<(&'static str, Press)> {
    let lang = state.lobby.lang();
    if activity::reach(state) == Reach::Down {
        return Some((
            Phrase::ShellReconnecting.text(lang),
            Press::Header(HeaderPress::RetryNow),
        ));
    }
    let back = Press::Header(HeaderPress::Return);
    match header::seated(state) {
        Some(Strip::Playing { .. }) => return Some((Phrase::HomeBack.text(lang), back)),
        Some(Strip::Seated { .. }) => return Some((Phrase::HomeTableWaits.text(lang), back)),
        None => {}
    }
    // The whole sentence stands in the gateway's own menu.
    let short = match state.version_behind()? {
        Behind::Client => Phrase::HomeUpdate,
        Behind::Gateway => Phrase::HomeGatewayOlder,
    };
    Some((short.text(lang), Press::Header(HeaderPress::Gateway)))
}

/// Draws the beam.
#[allow(clippy::too_many_lines)] // one line, read left to right
pub(in crate::lobby) fn draw(commands: &mut Commands, state: &LobbyState, kit: Kit) -> Entity {
    let lang = state.lobby.lang();
    let beam = kit.m.header;
    let size = Size::of(beam);
    let bar = commands
        .spawn((
            Role::Header,
            Node {
                width: percent(100),
                height: px_fixed(beam),
                flex_shrink: 0.0,
                align_items: AlignItems::Center,
                column_gap: px_fixed(size.gap),
                padding: UiRect::horizontal(px_fixed(size.gap * 2.0)),
                ..default()
            },
            GlobalZIndex(tokens::z::POPOVER - 1),
        ))
        .id();
    let wood = commands
        .spawn((
            Wood,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                top: px(0),
                width: percent(100),
                height: percent(100),
                ..default()
            },
            BackgroundColor(Color::srgb(0.161, 0.098, 0.047)),
            Pickable::IGNORE,
        ))
        .id();
    let brand = kit_header::brand_mark(commands, beam, Phrase::AppName.text(lang));
    commands.entity(bar).add_children(&[wood, brand]);
    let up = upward(state);
    if let Some((back, name, press)) = up {
        let plate = way_back(commands, kit, size, back.text(lang));
        let plate = hit(commands, kit, plate, (press, Along("back")));
        let name = label(commands, kit, size, name.text(lang).to_owned(), NAME);
        commands.entity(name).insert(TextFont {
            font_size: bevy::text::FontSize::Px(size.text * 1.15),
            ..tf_bold(kit.fonts, size.text * 1.15)
        });
        commands.entity(bar).add_children(&[plate, name]);
    }
    let pages = header::offered_nav(state).iter();
    for (i, tab) in pages.enumerate().filter(|_| up.is_none()) {
        let (mark, id) = match tab {
            header::NavTab::Play => ('\u{f015}', "lobby"),
            header::NavTab::Decks => (glyph::LIBRARY, "decks"),
            header::NavTab::Replays => (glyph::CLOCK, "replays"),
        };
        let name = page(commands, kit, size, i, mark, tab.name(lang));
        let press = Press::Header(HeaderPress::Nav(u8::try_from(i).unwrap_or(0)));
        let page = hit(commands, kit, name, (press, Along(id)));
        commands.entity(bar).add_child(page);
    }
    let gap = |commands: &mut Commands| {
        commands
            .spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    };
    let before = gap(commands);
    commands.entity(bar).add_child(before);
    if let Some((words, press)) = waits(state) {
        let tab = plate(commands, kit, size, words);
        let tab = hit(commands, kit, tab, (press, Along("return")));
        let after = gap(commands);
        commands.entity(bar).add_children(&[tab, after]);
    }
    if let Some(test) = crate::testversion::badge(commands, kit, lang) {
        commands.entity(bar).add_child(test);
    }
    let season = commands
        .spawn((
            SeasonPlace {
                size,
                metrics: kit.m,
            },
            Node::default(),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(bar).add_child(season);
    let chips = chips(commands, state, kit, size);
    commands.entity(bar).add_children(&chips);
    bar
}

/// The chips at the beam's right end.
fn chips(commands: &mut Commands, state: &LobbyState, kit: Kit, size: Size) -> Vec<Entity> {
    let lang = state.lobby.lang();
    let mut row = vec![server(commands, state, kit, size)];
    let round = |commands: &mut Commands, mark, id: &'static str, press, hint: Phrase| {
        let (face, icon) = round(commands, kit, size, mark);
        let chip = hit(
            commands,
            kit,
            face,
            (press, Along(id), HoverHint(hint.text(lang).to_string())),
        );
        (chip, icon)
    };
    if state.can_use_contacts() && state.chat_header == Some(true) {
        for (count, mark, id, press, hint) in [
            (
                HeaderCount::Chat,
                glyph::CHAT,
                "chat",
                HeaderPress::Chat,
                Phrase::ShellChat,
            ),
            (
                HeaderCount::Friends,
                glyph::FRIENDS,
                "friends",
                HeaderPress::Friends,
                Phrase::HeaderContacts,
            ),
        ] {
            let (chip, icon) = round(commands, mark, id, Press::Header(press), hint);
            header::badge(
                commands,
                kit,
                icon,
                count,
                crate::social::header_count(count),
            );
            row.push(chip);
        }
    }
    let (bell, icon) = round(
        commands,
        '\u{f0f3}',
        "bell",
        Press::Header(HeaderPress::Bell),
        Phrase::HeaderNotifications,
    );
    commands.entity(bell).insert(HeaderTrigger::Bell);
    let unread = state.bell.unread() + state.social_unread;
    if unread > 0 && !state.lobby.offline() {
        let words = kit_header::format_badge_count(unread);
        header::badge(commands, kit, icon, (), words);
    }
    let (settings, _) = round(
        commands,
        '\u{f013}',
        "settings",
        Press::Settings(SettingsPress::OpenSettings),
        Phrase::Settings,
    );
    commands.entity(settings).insert(HeaderTrigger::Gear);
    row.extend([bell, settings]);
    if crate::settingsui::builds().desktop {
        let (quit, _) = round(
            commands,
            '\u{f011}',
            "quit",
            Press::Header(HeaderPress::Quit),
            Phrase::ShellQuit,
        );
        row.push(quit);
    }
    row
}

/// The chip that says where the player is connected, and how many are there.
fn server(commands: &mut Commands, state: &LobbyState, kit: Kit, size: Size) -> Entity {
    let lang = state.lobby.lang();
    let reach = activity::reach(state);
    let (mark, tone, words) = match reach {
        Reach::Up => ('\u{f6ff}', tokens::ACCENT, activity::name(state)),
        Reach::Down => ('\u{f6ff}', tokens::DANGER, activity::name(state)),
        Reach::Offline => (
            '\u{f6ff}',
            tokens::MUTED,
            Phrase::HomeNotConnected.text(lang).to_owned(),
        ),
    };
    let face = chip(commands, size);
    let icon = sign(commands, kit, size, mark, tone);
    let name = label(commands, kit, size, words, CHIP_INK);
    // A gateway may call itself anything: past this its name is cut, and its
    // menu has the whole of it.
    commands.entity(name).insert(Node {
        max_width: px_fixed(size.text * 11.0),
        overflow: Overflow::clip_x(),
        ..default()
    });
    commands.entity(face).add_children(&[icon, name]);
    if reach == Reach::Up {
        let dot = label(commands, kit, size, "\u{b7}".to_owned(), CHIP_INK);
        let online = kit_header::GatewayMetric::Online;
        let count = label(
            commands,
            kit,
            size,
            online.words(state.lobby.stats().copied(), lang),
            CHIP_INK,
        );
        commands.entity(count).insert(online);
        commands.entity(face).add_children(&[dot, count]);
    }
    let press = if state.central_without_gateway() {
        Press::Hub(crate::lobby::HubPress::Tab(crate::lobby::Hub::Gateways))
    } else {
        Press::Header(HeaderPress::Gateway)
    };
    hit(
        commands,
        kit,
        face,
        (press, HeaderTrigger::Gateway, Along("gateway")),
    )
}

/// A page's name on the wood, or, for the page in front, on brass.
fn page(
    commands: &mut Commands,
    kit: Kit,
    size: Size,
    index: usize,
    mark: char,
    words: &str,
) -> Entity {
    let face = commands
        .spawn((
            Page(index),
            Role::Nav,
            Node {
                height: px_fixed(size.high * 0.82),
                padding: UiRect::horizontal(px_fixed(size.text * 0.8)),
                column_gap: px_fixed(size.text * 0.4),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px_fixed(3.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            UiTransform::default(),
            Feel::tinting_to(Color::NONE, EDGE.with_alpha(0.22)),
        ))
        .id();
    let icon = sign(commands, kit, size, mark, NAME);
    let name = label(commands, kit, size, words.to_owned(), NAME);
    for part in [icon, name] {
        commands.entity(part).insert(PageInk(index));
    }
    commands.entity(face).add_children(&[icon, name]);
    face
}

/// The plate that leads back to the page this one came out of.
fn way_back(commands: &mut Commands, kit: Kit, size: Size, words: &str) -> Entity {
    let face = commands
        .spawn((
            Role::Nav,
            Node {
                height: px_fixed(size.high * 0.82),
                padding: UiRect::horizontal(px_fixed(size.text * 0.8)),
                column_gap: px_fixed(size.text * 0.45),
                align_items: AlignItems::Center,
                border_radius: BorderRadius::all(px_fixed(3.0)),
                ..default()
            },
            BackgroundColor(PLATE[0]),
            brass(),
            BoxShadow(vec![shadow(Color::srgba(0.0, 0.0, 0.0, 0.6), 2.0, 3.0)]),
            UiTransform::default(),
            Feel::new(PLATE[0]),
        ))
        .id();
    let arrow = sign(commands, kit, size, '\u{f053}', PLATE_INK);
    let name = label(commands, kit, size, words.to_owned(), PLATE_INK);
    commands.entity(face).add_children(&[arrow, name]);
    face
}

/// The brass tab in the middle: something waits.
fn plate(commands: &mut Commands, kit: Kit, size: Size, words: &str) -> Entity {
    let face = commands
        .spawn((
            Role::Button,
            Node {
                height: px_fixed(size.high * 0.88),
                padding: UiRect::horizontal(px_fixed(size.text)),
                column_gap: px_fixed(size.text * 0.45),
                align_items: AlignItems::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(3.0)),
                ..default()
            },
            BackgroundColor(PLATE[0]),
            brass(),
            BorderColor::all(EDGE_HOT),
            // The lit edge: it calls without moving.
            BoxShadow(vec![
                shadow(Color::srgba(1.0, 0.850, 0.480, 0.55), 0.0, size.text * 0.55),
                shadow(Color::srgba(0.0, 0.0, 0.0, 0.6), 2.0, 3.0),
            ]),
            UiTransform::default(),
            Feel::new(PLATE[0]),
        ))
        .id();
    let name = label(commands, kit, size, words.to_owned(), PLATE_INK);
    let arrow = sign(commands, kit, size, '\u{f054}', PLATE_INK);
    commands.entity(face).add_children(&[name, arrow]);
    face
}

/// Polished brass, lit from above.
fn brass() -> BackgroundGradient {
    BackgroundGradient::from(LinearGradient::to_bottom(vec![
        ColorStop::auto(PLATE[0]),
        ColorStop::auto(PLATE[1]),
    ]))
}

fn shadow(color: Color, down: f32, blur: f32) -> ShadowStyle {
    ShadowStyle {
        color,
        x_offset: px_fixed(0.0),
        y_offset: px_fixed(down),
        spread_radius: px_fixed(0.0),
        blur_radius: px_fixed(blur),
    }
}

/// A dark chip with a brass edge.
fn chip(commands: &mut Commands, size: Size) -> Entity {
    commands
        .spawn((
            Role::Button,
            Node {
                height: px_fixed(size.high),
                min_width: px_fixed(size.high),
                padding: UiRect::horizontal(px_fixed(size.text * 0.75)),
                column_gap: px_fixed(size.text * 0.45),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                border: UiRect::all(px_fixed(1.0)),
                border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_PILL)),
                ..default()
            },
            BackgroundColor(CHIP),
            BorderColor::all(EDGE),
            BoxShadow(vec![shadow(Color::srgba(0.0, 0.0, 0.0, 0.6), 2.0, 4.0)]),
            UiTransform::default(),
            Feel::tinting_to(CHIP, CHIP_HOT),
            FeelBorder {
                rest: EDGE,
                hot: EDGE_HOT,
                press: EDGE_HOT,
            },
            FeelShadow,
        ))
        .id()
}

/// A round chip with one sign on it, and the node a badge hangs from.
fn round(commands: &mut Commands, kit: Kit, size: Size, mark: char) -> (Entity, Entity) {
    let face = chip(commands, size);
    commands
        .entity(face)
        .entry::<Node>()
        .and_modify(|mut node| node.padding = UiRect::ZERO);
    let icon = sign(commands, kit, size, mark, CHIP_INK);
    let holder = commands
        .spawn((
            Node {
                position_type: PositionType::Relative,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_child(icon)
        .id();
    commands.entity(face).add_child(holder);
    (face, holder)
}

fn sign(commands: &mut Commands, kit: Kit, size: Size, mark: char, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(mark.to_string()),
            icon_tf(kit.fonts, size.text * 0.95),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id()
}

fn label(commands: &mut Commands, kit: Kit, size: Size, words: String, ink: Color) -> Entity {
    commands
        .spawn((
            Text::new(words),
            tf_bold(kit.fonts, size.text),
            TextColor(ink),
            TextLayout::no_wrap(),
            Pickable::IGNORE,
        ))
        .id()
}

/// How the season's chip stands.
pub(in crate::lobby) struct SeasonLook<'a, B: Bundle> {
    /// Its own sign.
    pub(in crate::lobby) mark: char,
    pub(in crate::lobby) words: &'a str,
    /// Marks the label, for whoever keeps its words fresh.
    pub(in crate::lobby) label: B,
    /// Whether it can be pressed; otherwise it stands quiet.
    pub(in crate::lobby) awake: bool,
}

impl SeasonPlace {
    /// The season's chip, which lies among the server's and the others'.
    /// Whoever calls puts its action on what this returns.
    pub(in crate::lobby) fn chip<B: Bundle>(
        &self,
        commands: &mut Commands,
        fonts: &crate::hud::UiFonts,
        lang: Lang,
        look: SeasonLook<'_, B>,
    ) -> Entity {
        let kit = Kit {
            fonts,
            m: self.metrics,
            language: lang,
        };
        let face = chip(commands, self.size);
        let (tone, ink) = if look.awake {
            (PRESENT, CHIP_INK)
        } else {
            commands.entity(face).remove::<(Feel, FeelBorder)>();
            (tokens::MUTED, tokens::MUTED)
        };
        let icon = sign(commands, kit, self.size, look.mark, tone);
        let name = label(commands, kit, self.size, look.words.to_owned(), ink);
        commands.entity(name).insert(look.label);
        commands.entity(face).add_children(&[icon, name]);
        let chip = hit(commands, kit, face, ());
        if look.awake {
            commands.entity(chip).insert(Along("advent"));
        }
        chip
    }
}

/// Hangs the picture behind a new beam.
pub(super) fn hang(
    mut commands: Commands,
    server: Option<Res<AssetServer>>,
    bare: Query<Entity, (With<Wood>, Without<ImageNode>)>,
) {
    let Some(server) = server.filter(|_| !bare.is_empty()) else {
        return;
    };
    for wood in &bare {
        commands.entity(wood).insert(ImageNode {
            image: server.load(PICTURE),
            image_mode: NodeImageMode::Stretch,
            ..default()
        });
    }
}

/// Lays the page in front on brass and the others on bare wood.
#[allow(clippy::type_complexity)] // one query over the faces, one over their ink
pub(super) fn turn(
    mut commands: Commands,
    state: Res<LobbyState>,
    mut faces: Query<(
        Entity,
        &Page,
        &mut BackgroundColor,
        &mut Feel,
        Option<&BackgroundGradient>,
    )>,
    mut inks: Query<(&PageInk, &mut TextColor)>,
    mut drawn: Local<Option<(Option<usize>, Entity)>>,
) {
    let Some((first, ..)) = faces.iter().next() else {
        *drawn = None;
        return;
    };
    let next = Some((header::active(&state), first));
    if *drawn == next {
        return;
    }
    *drawn = next;
    let active = header::active(&state);
    for (entity, page, mut ground, mut feel, gradient) in &mut faces {
        let on = active == Some(page.0);
        let base = if on { PLATE[0] } else { Color::NONE };
        ground.0 = base;
        *feel = if on {
            Feel {
                lift: 0.0,
                ..Feel::new(base)
            }
        } else {
            Feel::tinting_to(base, EDGE.with_alpha(0.22))
        };
        match (on, gradient) {
            (true, None) => {
                commands.entity(entity).insert((
                    brass(),
                    BoxShadow(vec![shadow(Color::srgba(0.0, 0.0, 0.0, 0.6), 2.0, 3.0)]),
                ));
            }
            (false, Some(_)) => {
                commands
                    .entity(entity)
                    .remove::<(BackgroundGradient, BoxShadow)>();
            }
            _ => {}
        }
    }
    for (page, mut ink) in &mut inks {
        ink.set_if_neq(TextColor(if active == Some(page.0) {
            PLATE_INK
        } else {
            NAME
        }));
    }
}

/// Gives the beam its stops while one of the painted tables is in front, and
/// takes them back under a page.
pub(super) fn stops(
    mut commands: Commands,
    home: Res<Home>,
    along: Query<(Entity, &Along, Option<&Stop>)>,
) {
    let table = if home.front {
        Some(orders::HOME.name)
    } else if home.step {
        Some(orders::STEP.name)
    } else {
        home.book.then_some(orders::BOOK.name)
    };
    for (entity, along, stop) in &along {
        if stop.map(|stop| stop.table) == table {
            continue;
        }
        match table {
            Some(table) => {
                commands.entity(entity).insert(Stop::new(table, along.0));
            }
            None => {
                commands.entity(entity).remove::<Stop>();
            }
        }
    }
}

/// Marks a beam as the lobby's header.
pub(in crate::lobby) fn kept(state: &LobbyState, kit: Kit) -> impl Bundle {
    (
        header::RetainedHeader(header::identity(state, kit)),
        LobbyScreen,
    )
}
