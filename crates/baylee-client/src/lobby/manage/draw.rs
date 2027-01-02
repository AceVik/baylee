//! The page's frame: the list of sections at the side, the controls over the
//! page, its parts one under the other, and what is said about it. A part is
//! drawn again only when what it was drawn from changed; a table's rows are
//! changed where they are.

use super::blocks::{self, Kept};
use super::{Action, Field, Page, stops};
use crate::hud::{UiFonts, glyph, tf};
use crate::lobby::LobbyState;
use crate::lobby::Press;
use crate::lobby::header::HeaderPress;
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{ShellField, Stop};
use crate::shellkit::surfaces::{self, SheetHeader};
use crate::shellkit::{Frame, InputClass, ShellMetrics, TextSize, px_fixed, tokens};
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::desk::section::{Section, Side};
use baylee_client_core::manage::desk::sheet::{Control, Tone};
use baylee_client_core::manage::desk::{Act, Detail, Line, Sheet};
use baylee_client_kit::fonts::{UI_SCALE, icon_tf, tf_bold};
use baylee_client_kit::scroll::WheelScrolls;
use baylee_client_kit::size::PHONE_HEIGHT;
use baylee_client_kit::{glass, scrollbars};
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::prelude::*;
use bevy::text::{FontFeatureTag, FontFeatures};
use std::sync::Arc;

mod header;

/// The page's size before the zoom, where the window has it.
const SIZE: Vec2 = Vec2::new(1560.0, 960.0);

/// The page's root.
#[derive(Component)]
pub(super) struct Root;

/// The parts drawn on their own.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    /// The list of sections.
    Rail,
    /// The phone's back button, title and search.
    Header,
    /// The controls over the page.
    Tools,
    /// That what stands here is not from now.
    Stale,
    /// The page itself.
    Body,
    /// What was just done.
    Said,
    /// When it was read.
    AsOf,
}

/// Something of the page that scrolls.
#[derive(Component)]
pub(super) struct Scroller;

/// Drawn smaller than this, the page's words are larger.
const SMALL: f32 = 0.7;

/// How much room there is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Plan {
    /// The whole page.
    pub(super) size: Vec2,
    /// The list at the side.
    pub(super) rail: f32,
    /// The list shows its icons alone: a low window has no room for the names.
    pub(super) folded: bool,
    /// A part of the page, from edge to edge.
    pub(super) body: f32,
}

impl Plan {
    /// The room in a window of `window`, which is `low` where it is no higher
    /// than a phone, whatever it is worked with.
    pub(super) fn of(m: ShellMetrics, window: Vec2, low: bool) -> Self {
        let phone = m.frame == Frame::Phone;
        let size = if phone {
            window
        } else {
            let most = Vec2::new(
                window.x - 2.0 * m.body,
                window.y - m.header - m.gap - m.body,
            );
            most.min(Vec2::new(m.scaled(SIZE.x), m.scaled(SIZE.y)))
        };
        let folded = phone || low;
        let rail = match m.frame {
            _ if folded => m.scaled(48.0).max(m.hit + 9.0),
            Frame::Phone | Frame::Compact | Frame::Narrow => m.scaled(186.0),
            Frame::Wide | Frame::Vast => m.scaled(226.0),
        }
        .min(size.x * 0.34);
        // The page's rim, the line beside the list, and the room on both sides.
        let body = size.x - rail - 3.0 - 2.0 * m.pad;
        Self {
            size,
            rail,
            folded,
            body: body.floor().max(120.0),
        }
    }
}

/// How wide `text` is at `size`, within a few of a hundred: so many ems a
/// letter as Alegreya Sans has (digits all alike), a whole one for a sign of
/// the East.
pub(super) fn wide(text: &str, size: f32) -> f32 {
    let ems: f32 = text
        .chars()
        .map(|letter| match letter {
            'i' | 'j' | 'l' | 'I' | 'J' | '.' | ',' | ':' | ';' | '\'' | '|' | ' ' | '\u{202f}'
            | '\u{a0}' | '·' => 0.27,
            'f' | 't' | 'r' | '(' | ')' | '/' | '-' => 0.34,
            'm' | 'w' | 'M' | 'W' | '%' | '…' | 'ж' | 'ш' | 'щ' | 'ю' | 'ы' | 'ф' | 'м' | 'Ш'
            | 'Щ' | 'Ю' | 'Ж' | 'Ф' | 'М' => 0.82,
            'A'..='Z' | 'Ä' | 'Ö' | 'Ü' | 'А'..='Я' => 0.62,
            '\u{1100}'..='\u{11ff}' | '\u{2e80}'..='\u{d7ff}' | '\u{f900}'..='\u{ffef}' => 1.0,
            _ => 0.52,
        })
        .sum();
    ems * size * UI_SCALE
}

/// `font` with every digit as wide as the others, so that numbers under each
/// other stand digit under digit.
pub(super) fn figures(font: TextFont) -> TextFont {
    TextFont {
        font_features: FontFeatures::builder()
            .enable(FontFeatureTag::LINING_FIGURES)
            .enable(FontFeatureTag::TABULAR_FIGURES)
            .build(),
        ..font
    }
}

/// The colour of words meant as `tone`.
pub(super) fn ink(kit: Kit, tone: Tone) -> Color {
    match tone {
        Tone::Plain => kit.look().ink,
        Tone::Quiet => kit.look().muted,
        Tone::Good => tokens::GAIN,
        Tone::Warn => tokens::GOLD,
        Tone::Bad => tokens::DANGER,
    }
}

/// The sign beside words meant as `tone`: a colour alone says nothing.
pub(super) const fn sign(tone: Tone) -> Option<char> {
    match tone {
        Tone::Plain | Tone::Quiet => None,
        Tone::Good => Some(glyph::CHECK),
        Tone::Warn | Tone::Bad => Some('\u{f071}'),
    }
}

/// The sign of a section in the list.
pub(super) const fn icon(section: Section) -> char {
    match section {
        Section::Overview | Section::CentralToday => '\u{f624}',
        Section::Tables => glyph::PLAY,
        Section::Games => glyph::FINISH,
        Section::Players | Section::Registrations => glyph::FRIENDS,
        Section::Cards => glyph::LAYERS,
        Section::CardUse => '\u{f200}',
        Section::WantedCards => '\u{f0ae}',
        Section::Statistics => '\u{f080}',
        Section::Balance => '\u{f24e}',
        Section::Hours => glyph::CLOCK,
        Section::Connections => '\u{f1eb}',
        Section::Ai | Section::AiPlayers => glyph::HOUSE,
        Section::Notices | Section::Broadcasts => '\u{f0a1}',
        Section::Server | Section::Service => '\u{f233}',
        Section::Central => glyph::GLOBE,
        Section::Ladder => glyph::TROPHY,
        Section::Matches => glyph::MEDAL,
        Section::Accounts => '\u{f2bb}',
        Section::Reports => glyph::BUG,
        Section::Challenges => glyph::CALENDAR,
        Section::Chat => glyph::CHAT,
        Section::Gateways => '\u{f0e8}',
        Section::Audit | Section::Orders => glyph::LOG,
        Section::Services => '\u{f085}',
        Section::Database | Section::Transfers => '\u{f1c0}',
        Section::Log => '\u{f15c}',
        Section::Settings => '\u{f1de}',
        Section::Seasons => glyph::HOURGLASS,
    }
}

/// What the frame was drawn from.
#[derive(Clone, PartialEq)]
struct Shell {
    lang: Lang,
    metrics: ShellMetrics,
    window: Vec2,
    low: bool,
    name: String,
}

/// Where on the page one is.
type Place = (Section, Option<Detail>, u8);

/// What each part was last drawn from; `None` before it is drawn.
#[derive(Default)]
#[allow(clippy::option_option)] // not drawn yet, or drawn with nothing to say
pub(super) struct Drawn {
    shell: Option<Shell>,
    rail: Option<(Vec<Section>, Section)>,
    tools: Option<(Section, Vec<Control>)>,
    stale: Option<Option<String>>,
    said: Option<Option<Line>>,
    as_of: Option<Option<String>>,
    place: Option<Place>,
    /// How far each place one came by was scrolled.
    left: Vec<(Place, f32)>,
    parts: Vec<Kept>,
    /// The page they were drawn from.
    sheet: Option<Arc<Sheet>>,
}

/// The page's measures, and the canvas it stands on: a window too small for the
/// lobby shows all of it smaller. There the page's numbers are written larger
/// again, or nobody reads them.
pub(in crate::lobby) fn metrics_of(
    window: Option<&Window>,
    ui: Option<&UiScale>,
    settings: Option<&crate::settings::ClientSettings>,
    input: Option<&InputClass>,
) -> (ShellMetrics, Vec2) {
    let size = window.map_or(Vec2::new(1280.0, 720.0), |window| {
        crate::hud::scale::desktop_space(window, ui)
    });
    let mut step = settings.map_or_default(|s| s.text_size);
    if ui.is_some_and(|ui| ui.0 < SMALL) {
        step = TextSize::Xl;
    }
    let mut metrics =
        crate::lobby::header::kit_metrics(size.x, size.y, step, input.copied().unwrap_or_default());
    if metrics.on_a_phones_glass() {
        // Adjacent rows need separate targets even at their shared edge.
        let scale = ui.map_or(1.0, |ui| ui.0);
        metrics.hit = (44.0 / scale).ceil();
        metrics.field = metrics.hit;
    }
    (metrics, size)
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
#[allow(clippy::too_many_lines)] // one part after another
pub(super) fn draw(
    mut commands: Commands,
    page: Res<Page>,
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Res<UiFonts>,
    (windows, ui): (Query<&Window>, Option<Res<UiScale>>),
    input: Option<Res<InputClass>>,
    mut drawn: Local<Drawn>,
    mut roots: Query<(Entity, &mut Visibility), With<Root>>,
    slots: Query<(Entity, &Slot)>,
    mut scrolled: Query<&mut ScrollPosition>,
    previews: Query<(Entity, &super::look::Root)>,
    parents: Query<&ChildOf>,
) {
    if !page.is_open() {
        for (root, _) in &previews {
            commands.entity(root).try_despawn();
        }
        if drawn.shell.is_some() {
            for (root, _) in &roots {
                commands.entity(root).try_despawn();
            }
            *drawn = Drawn::default();
        }
        return;
    }
    // The question stands alone: under it the page keeps its place and what
    // was typed, and the keys are the question's.
    let shown = if page.desk.asked().is_some() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for (_, mut visibility) in &mut roots {
        visibility.set_if_neq(shown);
    }
    let lang = state.lobby.lang();
    let (metrics, window) = metrics_of(
        windows.iter().next(),
        ui.as_deref(),
        settings.as_deref(),
        input.as_deref(),
    );
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: lang,
    };
    super::look::draw(&mut commands, kit, &page, &previews);
    let low = windows
        .iter()
        .next()
        .is_some_and(|window| window.height() < PHONE_HEIGHT);
    let plan = Plan::of(metrics, window, low);
    let shell = Shell {
        lang,
        metrics,
        window,
        low,
        name: (!page.desk.rights().gateway && page.desk.rights().central == Some(true))
            .then(|| Phrase::ManageSectionCentral.text(lang).to_owned())
            .or_else(|| page.desk.gateway_name().map(str::to_owned))
            .or_else(|| state.gateway_name())
            // What it was called before the right ended.
            .or_else(|| drawn.shell.as_ref().map(|shell| shell.name.clone()))
            .unwrap_or_else(|| Phrase::RowGateway.text(lang).to_owned()),
    };
    let mut fresh: Vec<(Slot, Entity)> = Vec::new();
    if drawn.shell.as_ref() != Some(&shell) {
        for (root, _) in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = Drawn {
            left: std::mem::take(&mut drawn.left),
            ..Drawn::default()
        };
        fresh = frame(&mut commands, kit, plan, &shell.name);
        drawn.shell = Some(shell);
    }
    let slot = |which: Slot| {
        // While replacing the frame the query still sees the old entities.
        // A phone-only slot must disappear with its frame.
        if fresh.is_empty() {
            return slots.iter().find(|(_, s)| **s == which).map(|(e, _)| e);
        }
        fresh.iter().find(|(s, _)| *s == which).map(|(_, e)| *e)
    };
    let Some(sheet) = page.sheet() else { return };
    let rail = (page.desk.sections(), sheet.section);
    if drawn.rail.as_ref() != Some(&rail)
        && let Some(at) = slot(Slot::Rail)
    {
        commands.entity(at).despawn_children();
        list(&mut commands, at, kit, plan, &rail.0, rail.1);
        drawn.rail = Some(rail);
    }
    if drawn
        .sheet
        .as_ref()
        .is_some_and(|was| Arc::ptr_eq(was, sheet))
        && fresh.is_empty()
    {
        said_line(&mut commands, slot(Slot::Said), kit, &page, &mut drawn);
        return;
    }
    let tools = (sheet.section, sheet.controls.clone());
    if drawn.tools.as_ref() != Some(&tools)
        && let Some(at) = slot(Slot::Tools)
    {
        commands.entity(at).despawn_children();
        if let Some(head) = slot(Slot::Header) {
            commands.entity(head).despawn_children();
            header::fill(&mut commands, head, kit, sheet, page.desk.find());
        }
        over_the_page(
            &mut commands,
            at,
            kit,
            plan,
            &tools.1,
            tools.0,
            page.desk.find(),
        );
        drawn.tools = Some(tools);
    }
    if drawn.stale.as_ref() != Some(&sheet.stale)
        && let Some(at) = slot(Slot::Stale)
    {
        commands.entity(at).despawn_children();
        if let Some(why) = &sheet.stale {
            let line = blocks::note(&mut commands, kit, why, Tone::Warn);
            commands.entity(at).add_child(line);
        }
        let display = if sheet.stale.is_some() {
            Display::Flex
        } else {
            Display::None
        };
        commands
            .entity(at)
            .entry::<Node>()
            .and_modify(move |mut node| node.display = display);
        drawn.stale = Some(sheet.stale.clone());
    }
    let as_of = sheet
        .as_of
        .map(|at| Phrase::ManageUpdated.fill(lang, &[&page.clock().hour(at)]));
    if drawn.as_of.as_ref() != Some(&as_of)
        && let Some(at) = slot(Slot::AsOf)
    {
        commands
            .entity(at)
            .insert(Text::new(as_of.clone().unwrap_or_default()));
        drawn.as_of = Some(as_of);
    }
    if let Some(at) = slot(Slot::Body) {
        let place = page.desk.place();
        if drawn.place.as_ref() != Some(&place) {
            // Another page: from its top, or from where one left it.
            let scroller = parents.get(at).ok().map(ChildOf::parent);
            let mut position = scroller.and_then(|scroller| scrolled.get_mut(scroller).ok());
            if let Some(was) = drawn.place.take() {
                let y = position.as_ref().map_or(0.0, |position| position.y);
                drawn.left.retain(|(place, _)| *place != was);
                drawn.left.push((was, y));
            }
            if let Some(position) = &mut position {
                let left = drawn.left.iter().find(|(left, _)| *left == place);
                position.y = left.map_or(0.0, |(_, y)| *y);
            }
            for part in drawn.parts.drain(..) {
                commands.entity(part.entity()).try_despawn();
            }
            drawn.place = Some(place);
        }
        let room = blocks::Room {
            kit,
            lang,
            wide: plan.body,
        };
        blocks::renew(&mut commands, at, room, &sheet.blocks, &mut drawn.parts);
    }
    said_line(&mut commands, slot(Slot::Said), kit, &page, &mut drawn);
    drawn.sheet = Some(sheet.clone());
}

/// The frame with its empty parts.
#[expect(
    clippy::too_many_lines,
    reason = "one frame, from its head to its foot"
)]
fn frame(commands: &mut Commands, kit: Kit, plan: Plan, name: &str) -> Vec<(Slot, Entity)> {
    let phone = kit.m.frame == Frame::Phone;
    let surface = surfaces::dialog(
        commands,
        kit,
        px_fixed(plan.size.x),
        kit.look().border,
        Action::Nothing,
    );
    let height = plan.size.y;
    commands
        .entity(surface)
        .entry::<Node>()
        .and_modify(move |mut node| node.height = px_fixed(height));
    let mut slots = Vec::new();
    let as_of = commands
        .spawn((
            Slot::AsOf,
            Text::default(),
            tf(kit.fonts, kit.m.small),
            TextColor(kit.look().muted),
            TextLayout::no_wrap(),
            Node {
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let head = if phone {
        let (bar, inside) = header::bar(commands, kit, name, as_of);
        slots.push((Slot::Header, inside));
        bar
    } else {
        let header = SheetHeader::new(name)
            .icon(glyph::SHIELD)
            .close((Action::Close, stops::on_page("close")));
        let head = surfaces::dialog_header(commands, kit, header);
        let refresh = header::refresh(commands, kit);
        commands.entity(head).insert_children(1, &[as_of, refresh]);
        head
    };

    let (rail, side) = rail_frame(commands, kit, plan);
    let tools = commands
        .spawn((
            Slot::Tools,
            Node {
                width: percent(100),
                // As high with a search in it as without: what is under it
                // starts at one height in every section.
                min_height: px_fixed(if phone {
                    0.0
                } else {
                    kit.m.hit.max(kit.m.control) + kit.m.scaled(12.0) + 1.0
                }),
                padding: UiRect::axes(px_fixed(kit.m.pad), kit.m.px(if phone { 0.0 } else { 6.0 })),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(if phone { 6.0 } else { 12.0 }),
                row_gap: kit.m.px(4.0),
                flex_wrap: FlexWrap::Wrap,
                flex_shrink: 0.0,
                border: UiRect::bottom(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(kit.look().border),
            Pickable::IGNORE,
        ))
        .id();
    let stale = commands
        .spawn((
            Slot::Stale,
            Node {
                width: percent(100),
                padding: UiRect::axes(px_fixed(kit.m.pad), kit.m.px(6.0)),
                flex_shrink: 0.0,
                display: Display::None,
                ..default()
            },
            BackgroundColor(tokens::GOLD.with_alpha(0.08)),
            Pickable::IGNORE,
        ))
        .id();
    let (body, band, scroller) = body_frame(commands, kit);
    let said = commands
        .spawn((
            Slot::Said,
            Node {
                position_type: PositionType::Absolute,
                left: px_fixed(0.0),
                right: px_fixed(0.0),
                bottom: kit.m.px(12.0),
                justify_content: JustifyContent::Center,
                padding: UiRect::horizontal(px_fixed(kit.m.pad)),
                ..default()
            },
            ZIndex(4),
            Pickable::IGNORE,
        ))
        .id();
    let main = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_width: px_fixed(0.0),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    if phone {
        commands
            .entity(scroller)
            .insert_children(0, &[stale, tools]);
        commands.entity(main).add_children(&[band, said]);
    } else {
        commands
            .entity(main)
            .add_children(&[tools, stale, band, said]);
    }
    let row = commands
        .spawn((
            Node {
                width: percent(100),
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_height: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[side, main])
        .id();
    commands.entity(surface).add_children(&[head, row]);
    let root = surfaces::scrim(commands, kit, tokens::z::SHEET + 1, Action::Close, surface);
    commands.entity(root).insert(Root);
    slots.extend([
        (Slot::Rail, rail),
        (Slot::Tools, tools),
        (Slot::Stale, stale),
        (Slot::Body, body),
        (Slot::Said, said),
        (Slot::AsOf, as_of),
    ]);
    slots
}

/// The list of sections, and under it the way to another gateway.
fn rail_frame(commands: &mut Commands, kit: Kit, plan: Plan) -> (Entity, Entity) {
    let phone = kit.m.frame == Frame::Phone;
    let rail = commands
        .spawn((
            Slot::Rail,
            Scroller,
            WheelScrolls,
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px_fixed(1.0),
                padding: UiRect::all(kit.m.px(if plan.folded { 4.0 } else { 8.0 })),
                min_height: px_fixed(0.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .id();
    let band = scrollbars::band_overlaid(commands, rail, phone, kit.m.scaled(8.0));
    commands.entity(band).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.0;
        n.flex_basis = px_fixed(0.0);
    });
    let leads = Phrase::ShellSwitchGateway.text(kit.lang());
    let switch = controls::button_compact_wide(
        commands,
        kit,
        Some('\u{f0ec}'),
        if plan.folded { "" } else { leads },
        Weight::Secondary,
        Live::Yes,
        (
            Press::Header(HeaderPress::SwitchGateway),
            stops::on_page("switch"),
        ),
    );
    commands
        .entity(switch)
        .entry::<Node>()
        .and_modify(|mut node| node.flex_grow = 1.0);
    if plan.folded {
        controls::attach_tooltip(commands, switch, kit, leads);
        commands.entity(switch).insert(controls::FocusTooltip);
    }
    let beside = if plan.folded { 4.0 } else { 8.0 };
    let foot = commands
        .spawn((
            Node {
                width: percent(100),
                padding: UiRect::axes(kit.m.px(beside), kit.m.px(if phone { 0.0 } else { 6.0 })),
                border: UiRect::top(px_fixed(1.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BorderColor::all(kit.look().border),
            Pickable::IGNORE,
        ))
        .add_child(switch)
        .id();
    let side = commands
        .spawn((
            Node {
                width: px_fixed(plan.rail),
                height: percent(100),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                border: UiRect::right(px_fixed(1.0)),
                ..default()
            },
            BorderColor::all(kit.look().border),
            BackgroundColor(Color::BLACK.with_alpha(0.16)),
            Pickable::IGNORE,
        ))
        .add_children(&[band, foot])
        .id();
    (rail, side)
}

/// The scrolling page: the column its parts stand in, and what holds it.
fn body_frame(commands: &mut Commands, kit: Kit) -> (Entity, Entity, Entity) {
    let phone = kit.m.frame == Frame::Phone;
    let body = commands
        .spawn((
            Slot::Body,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                flex_shrink: 0.0,
                padding: UiRect::all(px_fixed(kit.m.pad)),
                row_gap: px_fixed(kit.m.gap),
                // It scrolls by its own height alone: a line that may shrink
                // is measured at its narrowest for what it reports beyond.
                overflow: Overflow::clip(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    let scroller = commands
        .spawn((
            super::table::Viewport,
            Scroller,
            WheelScrolls,
            Pickable::default(),
            Node {
                flex_direction: FlexDirection::Column,
                min_height: px_fixed(0.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .add_child(body)
        .id();
    let band = scrollbars::band_overlaid(commands, scroller, phone, kit.m.pad);
    scrollbars::keep_hour(commands, band, kit.m.hour);
    commands.entity(band).entry::<Node>().and_modify(|mut n| {
        n.flex_grow = 1.0;
        n.flex_basis = px_fixed(0.0);
    });
    (body, band, scroller)
}

/// The sections, those of the gateway before Central's, each side with small
/// headings. Folded there is a line where a heading would be.
fn list(
    commands: &mut Commands,
    at: Entity,
    kit: Kit,
    plan: Plan,
    sections: &[Section],
    front: Section,
) {
    let lang = kit.lang();
    let both = |side: Side| sections.iter().any(|section| section.side() == side);
    let headed = both(Side::Gateway) && both(Side::Central);
    let mut side = None;
    let mut under = None;
    for (item, section) in sections.iter().enumerate() {
        let mut heads = Vec::new();
        if side != Some(section.side()) {
            side = Some(section.side());
            under = None;
            let words = match section.side() {
                Side::Gateway => Phrase::ManageThisGateway,
                Side::Central => Phrase::ManageSectionCentral,
            };
            heads.extend(headed.then(|| (words.text(lang), kit.look().accent, 10.0)));
        }
        let heading = section.group().heading();
        if under != heading {
            under = heading;
            heads.extend(
                heading.map(|group| (group.name(section.side(), lang), kit.look().muted, 7.0)),
            );
        }
        if plan.folded {
            if !heads.is_empty() && item > 0 {
                let line = rule(commands, kit);
                commands.entity(at).add_child(line);
            }
        } else {
            for (n, (words, colour, above)) in heads.into_iter().enumerate() {
                let above = if item == 0 || n > 0 { 2.0 } else { above };
                let head = head(commands, kit, words, colour, above);
                commands.entity(at).add_child(head);
            }
        }
        let on = *section == front;
        let entry = entry(commands, kit, plan, *section, on, item);
        if on {
            commands.entity(entry).insert(Current);
        }
        commands.entity(at).add_child(entry);
    }
}

/// What stands over some entries of the list.
fn head(commands: &mut Commands, kit: Kit, words: &str, colour: Color, above: f32) -> Entity {
    commands
        .spawn((
            Text::new(words),
            tf_bold(kit.fonts, kit.m.small),
            TextColor(colour),
            TextLayout::no_wrap(),
            Node {
                margin: UiRect {
                    left: kit.m.px(8.0),
                    top: kit.m.px(above),
                    bottom: kit.m.px(2.0),
                    ..default()
                },
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id()
}

/// The same in a folded list.
fn rule(commands: &mut Commands, kit: Kit) -> Entity {
    commands
        .spawn((
            Node {
                height: px_fixed(1.0),
                margin: UiRect::axes(kit.m.px(6.0), kit.m.px(3.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(kit.look().border),
            Pickable::IGNORE,
        ))
        .id()
}

fn entry(
    commands: &mut Commands,
    kit: Kit,
    plan: Plan,
    section: Section,
    on: bool,
    item: usize,
) -> Entity {
    let height = if kit.m.touch() {
        kit.m.hit
    } else {
        kit.m.scaled(31.0)
    };
    let ground = if on { kit.look().selected } else { Color::NONE };
    let words = if on { kit.look().ink } else { kit.look().muted };
    let mark = commands
        .spawn((
            Node {
                width: kit.m.px(18.0),
                justify_content: JustifyContent::Center,
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child((
            Text::new(icon(section).to_string()),
            icon_tf(kit.fonts, kit.m.small * if plan.folded { 1.2 } else { 1.0 }),
            TextColor(if on { kit.look().accent } else { words }),
            Pickable::IGNORE,
        ))
        .id();
    let name = section.name(kit.lang());
    let entry = commands
        .spawn((
            Action::Do(Act::Section(section)),
            stops::nth("rail", item),
            crate::shellkit::focus::Current(on),
            Node {
                min_height: px_fixed(height),
                align_items: AlignItems::Center,
                justify_content: if plan.folded {
                    JustifyContent::Center
                } else {
                    JustifyContent::FlexStart
                },
                column_gap: kit.m.px(7.0),
                padding: UiRect::horizontal(kit.m.px(if plan.folded { 2.0 } else { 6.0 })),
                border: UiRect::left(px_fixed(3.0)),
                border_radius: BorderRadius::all(px_fixed(6.0)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(ground),
            BorderColor::all(if on { kit.look().accent } else { Color::NONE }),
            baylee_client_kit::feel::Feel::tinting_to(ground, kit.look().hover),
        ))
        .add_child(mark)
        .id();
    if plan.folded {
        controls::attach_tooltip(commands, entry, kit, name);
        // Its name for whoever comes with the keys or a controller, too.
        commands.entity(entry).insert(controls::FocusTooltip);
        return entry;
    }
    let name = commands
        .spawn((
            Text::new(name),
            if on {
                tf_bold(kit.fonts, kit.m.small * 1.06)
            } else {
                tf(kit.fonts, kit.m.small * 1.06)
            },
            TextColor(words),
            Node {
                flex_shrink: 1.0,
                flex_basis: px_fixed(0.0),
                flex_grow: 1.0,
                min_width: px_fixed(0.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(entry).add_child(name);
    entry
}

/// What stands over the page: its name, and its controls.
fn over_the_page(
    commands: &mut Commands,
    at: Entity,
    kit: Kit,
    plan: Plan,
    controls: &[Control],
    section: Section,
    find: &str,
) {
    if kit.m.frame == Frame::Phone {
        header::tools(commands, at, kit, plan.body, controls);
        return;
    }
    // A folded list does not say it.
    let name = commands
        .spawn((
            Text::new(section.name(kit.lang())),
            tf_bold(kit.fonts, kit.m.head * 0.86),
            TextColor(kit.look().ink),
            TextLayout::no_wrap(),
            Node {
                margin: UiRect::right(kit.m.px(8.0)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(at).add_child(name);
    for (n, control) in controls.iter().enumerate() {
        let drawn = match control {
            Control::Find(hint) => search(commands, kit, find, hint),
            other => blocks::control(commands, kit, plan.body, other, stops::tool(n), 0).0,
        };
        commands.entity(at).add_child(drawn);
    }
}

fn search(commands: &mut Commands, kit: Kit, find: &str, hint: &str) -> Entity {
    let field = controls::field(
        commands,
        kit,
        glyph::MAGNIFIER,
        find,
        hint,
        (
            Field::Find,
            ShellField::new(find, hint),
            stops::on_page("find"),
        ),
    );
    let least = wide(hint, kit.m.text) + kit.m.scaled(52.0);
    let width = least.clamp(kit.m.scaled(180.0), kit.m.scaled(360.0));
    commands
        .entity(field)
        .entry::<Node>()
        .and_modify(move |mut node| {
            node.width = px_fixed(width);
            node.flex_shrink = 1.0;
        });
    field
}

/// What was just done, or was not.
fn said_line(
    commands: &mut Commands,
    at: Option<Entity>,
    kit: Kit,
    page: &Page,
    drawn: &mut Drawn,
) {
    let said = page.desk.said();
    let same = matches!(&drawn.said, Some(was) if was.as_ref() == said);
    let Some(at) = at.filter(|_| !same) else {
        return;
    };
    commands.entity(at).despawn_children();
    if let Some(line) = said {
        let words = commands
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: kit.m.px(8.0),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|words| {
                if let Some(sign) = sign(line.tone) {
                    words.spawn((
                        Text::new(sign.to_string()),
                        icon_tf(kit.fonts, kit.m.small),
                        TextColor(ink(kit, line.tone)),
                        Pickable::IGNORE,
                    ));
                }
                words.spawn((
                    Text::new(&line.text),
                    tf(kit.fonts, kit.m.small * 1.06),
                    TextColor(kit.look().ink),
                    Pickable::IGNORE,
                ));
            })
            .id();
        let plate = commands
            .spawn((
                Node {
                    padding: UiRect::axes(kit.m.px(14.0), kit.m.px(8.0)),
                    border: UiRect::all(px_fixed(1.0)),
                    border_radius: BorderRadius::all(px_fixed(tokens::RADIUS_CONTROL)),
                    max_width: percent(100),
                    ..default()
                },
                glass::pane_of(kit.look(), glass::Density::Solid),
                Pickable::IGNORE,
            ))
            .add_child(words)
            .id();
        commands.entity(at).add_child(plate);
    }
    drawn.said = Some(said.cloned());
}

/// What scrolls, seen from what lies in it and is none itself.
type Lists<'w, 's, Inner> = Query<
    'w,
    's,
    (
        &'static ComputedNode,
        &'static UiGlobalTransform,
        &'static mut ScrollPosition,
    ),
    (With<Scroller>, Without<Inner>),
>;

/// The entry of the side list one is at.
#[derive(Component)]
pub(super) struct Current;

/// Brings the section one came to in view in the side list, which is longer
/// than a phone is high and may be opened by something else than a press on it.
pub(super) fn show_current(
    current: Query<(Entity, &ComputedNode, &UiGlobalTransform, &ChildOf), With<Current>>,
    mut lists: Lists<'_, '_, Current>,
    mut last: Local<Option<Entity>>,
) {
    let Ok((entity, control, at, parent)) = current.single() else {
        return;
    };
    if *last == Some(entity) || control.size().y <= 0.0 {
        return;
    }
    let Ok((view, origin, mut scroll)) = lists.get_mut(parent.parent()) else {
        return;
    };
    *last = Some(entity);
    let delta = crate::shellkit::focus::out_of_view((control, at), (view, origin));
    if delta != 0.0 {
        scroll.y = (scroll.y + delta).max(0.0);
    }
}

/// Keeps the control one walks to with the keys in view.
pub(super) fn reveal(
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    stops: Query<(&Stop, &ComputedNode, &UiGlobalTransform)>,
    parents: Query<&ChildOf>,
    mut lists: Lists<'_, '_, Stop>,
    mut last: Local<Option<(Entity, Stop)>>,
) {
    let focused = focus
        .filter(|_| visible.is_some_and(|visible| visible.0))
        .and_then(|focus| focus.get());
    let Some((entity, (stop, control, at))) =
        focused.and_then(|entity| Some((entity, stops.get(entity).ok()?)))
    else {
        *last = None;
        return;
    };
    let here = (entity, *stop);
    if (stop.table != stops::PAGE.name && stop.table != stops::QUESTION.name)
        || *last == Some(here)
        || control.size().y <= 0.0
    {
        return;
    }
    *last = Some(here);
    let mut up = entity;
    while let Ok(parent) = parents.get(up) {
        up = parent.parent();
        if let Ok((view, origin, mut scroll)) = lists.get_mut(up) {
            let delta = crate::shellkit::focus::out_of_view((control, at), (view, origin));
            if delta != 0.0 {
                scroll.y = (scroll.y + delta).max(0.0);
            }
            return;
        }
    }
}
