//! The page's frame and its five tabs. A part is drawn again only when what
//! it was drawn from changed; the numbers and the rows of a tab that stands
//! are changed where they are.

use super::super::orders::MANAGE;
use super::rows::{self, Texts};
use super::{Action, Field, GAME_SORTS, Line, OVERVIEW, PLAYER_SORTS, Page, Tab, charts};
use crate::hud::{UiFonts, glyph, tf};
use crate::lobby::LobbyState;
use crate::lobby::header::HeaderPress;
use crate::lobby::{Press, parts};
use crate::shellkit::controls::{self, Kit, Live, Weight};
use crate::shellkit::focus::{ShellField, Stop};
use crate::shellkit::surfaces::{self, SheetHeader, SheetWidth};
use crate::shellkit::{InputClass, ShellMetrics, px_fixed, tokens};
use baylee_account::ListedGateway;
use baylee_client_core::i18n::{Lang, Phrase};
use baylee_client_core::manage::{Acts, Barred, GameSort, PlayerSort, Role, say};
use baylee_client_kit::scroll::WheelScrolls;
use bevy::input_focus::{InputFocus, InputFocusVisible};
use bevy::prelude::*;
use std::time::Duration;

/// The page's height before the zoom, where the window has it.
const HEIGHT: f32 = 760.0;

/// The page's root.
#[derive(Component)]
pub(super) struct Root;

/// The parts drawn on their own.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Slot {
    Tabs,
    Find,
    Sort,
    Body,
    Line,
}

/// What the frame was drawn from.
#[derive(Clone, PartialEq)]
struct Shell {
    lang: Lang,
    metrics: ShellMetrics,
    name: String,
    role: Option<Role>,
    /// No role yet, and nothing wrong: it is being asked for.
    reading: bool,
}

/// What the foot says.
#[derive(Clone, PartialEq)]
struct Foot {
    line: Line,
    /// It is about the tab, not about something that happened.
    quiet: bool,
    /// How long ago what the tab shows came, where nothing newer did.
    old: Option<String>,
}

/// What each part was last drawn from; `None` before it is drawn.
#[derive(Default)]
#[allow(clippy::option_option)] // not drawn yet, or drawn with nothing to say
pub(super) struct Drawn {
    shell: Option<Shell>,
    tabs: Option<Tab>,
    find: Option<Tab>,
    sort: Option<(Tab, PlayerSort, GameSort)>,
    body: Option<(Tab, bool)>,
    /// The gateways the tab of that name shows.
    gateways: Option<Vec<ListedGateway>>,
    line: Option<Option<Foot>>,
    revision: Option<u64>,
    asked: String,
    rows: rows::Kept,
}

pub(super) fn metrics_of(
    window: Option<&Window>,
    settings: Option<&crate::settings::ClientSettings>,
    input: Option<&InputClass>,
) -> ShellMetrics {
    let (width, height) = window.map_or((1024.0, 720.0), |w| (w.width(), w.height()));
    crate::lobby::header::kit_metrics(
        width,
        height,
        settings.map_or_default(|s| s.text_size),
        input.copied().unwrap_or_default(),
    )
}

#[allow(clippy::too_many_arguments)] // a Bevy system: every one is an injection
#[allow(clippy::too_many_lines)] // one part after another
pub(super) fn draw(
    mut commands: Commands,
    time: Res<Time>,
    page: Res<Page>,
    state: Res<LobbyState>,
    settings: Option<Res<crate::settings::ClientSettings>>,
    fonts: Res<UiFonts>,
    windows: Query<&Window>,
    input: Option<Res<InputClass>>,
    mut drawn: Local<Drawn>,
    mut roots: Query<(Entity, &mut Visibility), With<Root>>,
    slots: Query<(Entity, &Slot)>,
    mut texts: Texts,
    mut bars: Query<(&charts::Bar, &mut Node)>,
    cells: Query<(Entity, &charts::Cell)>,
) {
    if !page.is_open() {
        if drawn.shell.is_some() {
            for (root, _) in &roots {
                commands.entity(root).try_despawn();
            }
            *drawn = Drawn::default();
        }
        return;
    }
    // The question stands alone: under it the page keeps its place, its rows
    // and what was typed, and the keys are the question's.
    let shown = if page.ending.is_some() {
        Visibility::Hidden
    } else {
        Visibility::Inherited
    };
    for (_, mut visibility) in &mut roots {
        visibility.set_if_neq(shown);
    }
    let lang = state.lobby.lang();
    let metrics = metrics_of(windows.iter().next(), settings.as_deref(), input.as_deref());
    let kit = Kit {
        fonts: &fonts,
        m: metrics,
        language: lang,
    };
    let shell = Shell {
        lang,
        metrics,
        name: page
            .name
            .clone()
            .or_else(|| state.gateway_name())
            .unwrap_or_else(|| Phrase::RowGateway.text(lang).to_owned()),
        role: page.role(),
        reading: page.role().is_none() && page.due[OVERVIEW].trouble.is_none(),
    };
    let mut fresh: Vec<(Slot, Entity)> = Vec::new();
    if drawn.shell.as_ref() != Some(&shell) {
        for (root, _) in &roots {
            commands.entity(root).try_despawn();
        }
        *drawn = Drawn::default();
        fresh = frame(&mut commands, kit, &shell);
        drawn.shell = Some(shell);
    }
    let slot = |which: Slot| {
        fresh
            .iter()
            .find(|(s, _)| *s == which)
            .map(|(_, e)| *e)
            .or_else(|| slots.iter().find(|(_, s)| **s == which).map(|(e, _)| e))
    };
    if drawn.tabs != Some(page.tab)
        && let Some(at) = slot(Slot::Tabs)
    {
        commands.entity(at).despawn_children();
        tabs(&mut commands, at, kit, &page);
        drawn.tabs = Some(page.tab);
    }
    if drawn.find != Some(page.tab)
        && let Some(at) = slot(Slot::Find)
    {
        commands.entity(at).despawn_children();
        find(&mut commands, at, kit, &page);
        drawn.find = Some(page.tab);
    }
    let sort = (page.tab, page.player_sort, page.game_sort);
    let sorted = drawn.sort != Some(sort);
    if sorted && let Some(at) = slot(Slot::Sort) {
        commands.entity(at).despawn_children();
        sorts(&mut commands, at, kit, &page);
        drawn.sort = Some(sort);
    }
    let changed = sorted
        || drawn.revision != Some(page.revision)
        || drawn.asked != page.find
        || drawn.line.is_none();
    let known = known(&page);
    if drawn.body != Some((page.tab, known))
        && let Some(at) = slot(Slot::Body)
    {
        commands.entity(at).despawn_children();
        commands.entity(at).insert(ScrollPosition::default());
        drawn.rows = rows::Kept::default();
        body(&mut commands, at, kit, &page, known);
        drawn.body = Some((page.tab, known));
        drawn.gateways.clone_from(&page.gateways);
    } else if page.tab == Tab::Gateways
        && drawn.gateways != page.gateways
        && let Some(at) = slot(Slot::Body)
    {
        // The list alone: one stays where one had scrolled to.
        commands.entity(at).despawn_children();
        body(&mut commands, at, kit, &page, known);
        drawn.gateways.clone_from(&page.gateways);
    } else if changed {
        charts::renew(lang, &page, &cells, &mut texts, &mut bars);
    }
    if known
        && (changed || drawn.rows.empty())
        && let Some(at) = slot(Slot::Body)
    {
        match page.tab {
            Tab::Players => {
                rows::players(&mut commands, at, kit, &page, &mut drawn.rows, &mut texts);
            }
            Tab::Games => {
                rows::games(&mut commands, at, kit, &page, &mut drawn.rows, &mut texts);
            }
            _ => {}
        }
    }
    let line = line(lang, &page, time.elapsed_secs_f64());
    if drawn.line.as_ref() != Some(&line)
        && let Some(at) = slot(Slot::Line)
    {
        commands.entity(at).despawn_children();
        if let Some(line) = &line {
            said(&mut commands, at, kit, line);
        }
        drawn.line = Some(line);
    }
    drawn.revision = Some(page.revision);
    drawn.asked.clone_from(&page.find);
}

/// Whether what the tab in front shows has come.
fn known(page: &Page) -> bool {
    match page.tab {
        Tab::Overview => page.overview.is_some(),
        Tab::Players | Tab::Games => page.live.is_some(),
        Tab::Server => page.sample.is_some(),
        Tab::Gateways => page.gateways.is_some(),
    }
}

/// The frame: the gateway's name, as what one looks, and the empty parts.
fn frame(commands: &mut Commands, kit: Kit, shell: &Shell) -> Vec<(Slot, Entity)> {
    let row = |commands: &mut Commands, slot: Slot, grow: f32| {
        commands
            .spawn((
                slot,
                Node {
                    flex_grow: grow,
                    min_width: px_fixed(0.0),
                    align_items: AlignItems::Center,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .id()
    };
    let tabs = row(commands, Slot::Tabs, 0.0);
    let find = row(commands, Slot::Find, 1.0);
    let sort = row(commands, Slot::Sort, 0.0);
    let tools = commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                row_gap: kit.m.px(8.0),
                flex_wrap: if rows::stacked(kit) {
                    FlexWrap::Wrap
                } else {
                    FlexWrap::NoWrap
                },
                flex_shrink: 0.0,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[find, sort])
        .id();
    let body = commands
        .spawn((
            Slot::Body,
            Node {
                width: percent(100),
                flex_direction: FlexDirection::Column,
                flex_grow: 1.0,
                flex_basis: px_fixed(0.0),
                min_height: kit.m.px(180.0),
                overflow: Overflow::scroll_y(),
                ..default()
            },
            WheelScrolls,
            ScrollPosition::default(),
        ))
        .id();
    let line = row(commands, Slot::Line, 1.0);
    let foot = foot(commands, kit, shell.lang, line);
    let mut header = SheetHeader::new(&shell.name).icon(glyph::SHIELD);
    if let Some(role) = shell.role {
        header = header.subtitle(say::role(shell.lang, role));
    } else if shell.reading {
        header = header.subtitle(Phrase::ManageReading.text(shell.lang));
    }
    let header = header.close((Action::Close, Stop::new(MANAGE.name, "close")));
    let surface = surfaces::sheet_box_filled(
        commands,
        kit,
        SheetWidth::Large,
        header,
        &[tabs, tools, body],
        &[foot],
        Action::Nothing,
        HEIGHT,
    );
    let root = surfaces::scrim(commands, kit, tokens::z::SHEET + 1, Action::Close, surface);
    commands.entity(root).insert(Root);
    vec![
        (Slot::Tabs, tabs),
        (Slot::Find, find),
        (Slot::Sort, sort),
        (Slot::Body, body),
        (Slot::Line, line),
    ]
}

/// What there is to say, and the way to another gateway.
fn foot(commands: &mut Commands, kit: Kit, lang: Lang, line: Entity) -> Entity {
    let switch = controls::button_compact(
        commands,
        kit,
        Some('\u{f0ec}'),
        Phrase::ShellSwitchGateway.text(lang),
        Weight::Secondary,
        Live::Yes,
        (
            Press::Header(HeaderPress::SwitchGateway),
            Stop::new(MANAGE.name, "switch"),
        ),
    );
    commands
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: kit.m.px(12.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .add_children(&[line, switch])
        .id()
}

fn tabs(commands: &mut Commands, at: Entity, kit: Kit, page: &Page) {
    let lang = kit.lang();
    let tabs = Tab::of(page.role());
    let words: Vec<(&str, Option<u32>)> = tabs
        .iter()
        .map(|tab| (tab.phrase().text(lang), None))
        .collect();
    let on = tabs.iter().position(|tab| *tab == page.tab).unwrap_or(0);
    let bar = controls::tabs(commands, kit, &words, on, |i| {
        (
            Action::Tab(tabs[i]),
            Stop::item(MANAGE.name, "tabs", u8::try_from(i).unwrap_or(0)),
        )
    });
    commands.entity(at).add_child(bar);
}

/// The search over a tab that is a list.
fn find(commands: &mut Commands, at: Entity, kit: Kit, page: &Page) {
    let hint = match page.tab {
        Tab::Players => Phrase::ManageFindPlayer,
        Tab::Games => Phrase::ManageFindGame,
        _ => return,
    }
    .text(kit.lang());
    let field = controls::field(
        commands,
        kit,
        glyph::MAGNIFIER,
        &page.find,
        hint,
        (
            Field::Find,
            ShellField::new(&page.find, hint),
            Stop::new(MANAGE.name, "find"),
        ),
    );
    commands.entity(at).add_child(field);
}

/// How a tab that is a list is sorted.
fn sorts(commands: &mut Commands, at: Entity, kit: Kit, page: &Page) {
    let lang = kit.lang();
    let (words, on): (Vec<&str>, usize) = match page.tab {
        Tab::Players => (
            PLAYER_SORTS.iter().map(|(_, p)| p.text(lang)).collect(),
            PLAYER_SORTS
                .iter()
                .position(|(sort, _)| *sort == page.player_sort)
                .unwrap_or(0),
        ),
        Tab::Games => (
            GAME_SORTS.iter().map(|(_, p)| p.text(lang)).collect(),
            GAME_SORTS
                .iter()
                .position(|(sort, _)| *sort == page.game_sort)
                .unwrap_or(0),
        ),
        _ => return,
    };
    let players = page.tab == Tab::Players;
    let choice = controls::segmented_compact(commands, kit, &words, on, |i| {
        (
            if players {
                Action::PlayerSort(PLAYER_SORTS[i].0)
            } else {
                Action::GameSort(GAME_SORTS[i].0)
            },
            Stop::item(MANAGE.name, "sort", u8::try_from(i).unwrap_or(0)),
        )
    });
    commands.entity(at).add_child(choice);
}

fn body(commands: &mut Commands, at: Entity, kit: Kit, page: &Page, known: bool) {
    if !known {
        let waiting = page.trouble().is_none();
        if waiting {
            let line = parts::marked_line(
                commands,
                kit,
                glyph::HOURGLASS,
                Phrase::ManageReading.text(kit.lang()),
                kit.m.text,
                tokens::MUTED,
            );
            commands.entity(at).add_child(line);
        }
        return;
    }
    match page.tab {
        Tab::Overview => charts::overview(commands, at, kit, page),
        Tab::Server => charts::server(commands, at, kit, page),
        Tab::Gateways => rows::gateways(commands, at, kit, page),
        // Their rows are kept, and drawn after this.
        Tab::Players | Tab::Games => {}
    }
}

/// What the foot says: what went wrong, what was done, or what the tab needs
/// said about it.
fn line(lang: Lang, page: &Page, now: f64) -> Option<Foot> {
    let foot = |line: Line, quiet: bool| Foot {
        line,
        quiet,
        old: None,
    };
    let plain = |text: Phrase| {
        let line = Line {
            text,
            about: None,
            good: true,
        };
        Some(foot(line, true))
    };
    if let Some((trouble, good)) = page.trouble() {
        let old = good.map(|good| {
            let ago = Duration::from_secs_f64((now - good).max(0.0));
            Phrase::ManageAsOf.fill(lang, &[&say::duration(lang, ago.as_secs())])
        });
        return Some(Foot {
            old,
            ..foot(super::line_of(trouble), false)
        });
    }
    if let Some(said) = &page.said {
        return Some(foot(said.clone(), false));
    }
    match page.tab {
        Tab::Games => {
            let acts = page.live.as_ref().map_or(&[][..], |live| &live.acts);
            let off = |acts: &Acts| acts.watch == Some(Barred::SwitchedOff);
            plain(if acts.iter().any(off) {
                Phrase::ManageBarSwitchedOff
            } else {
                Phrase::ManageUnseenNote
            })
        }
        Tab::Gateways => plain(Phrase::ManageClaims),
        _ => None,
    }
}

fn said(commands: &mut Commands, at: Entity, kit: Kit, foot: &Foot) {
    let (lang, line) = (kit.lang(), &foot.line);
    let mut words = match &line.about {
        Some(table) => line.text.fill(lang, &[table]),
        None => line.text.text(lang).to_owned(),
    };
    if let Some(old) = &foot.old {
        words = format!("{words} {old}");
    }
    let ink = match (foot.quiet, line.good) {
        (true, _) => tokens::MUTED,
        (false, true) => tokens::GAIN,
        (false, false) => tokens::DANGER,
    };
    let text = commands
        .spawn((
            Text::new(words),
            tf(kit.fonts, kit.m.small),
            TextColor(ink),
            Pickable::IGNORE,
        ))
        .id();
    commands.entity(at).add_child(text);
}

/// Keeps the button one walks to with the keys in view.
pub(super) fn reveal(
    focus: Option<Res<InputFocus>>,
    visible: Option<Res<InputFocusVisible>>,
    stops: Query<(&Stop, &ComputedNode, &UiGlobalTransform)>,
    mut bodies: Query<(
        &Slot,
        &ComputedNode,
        &UiGlobalTransform,
        &mut ScrollPosition,
    )>,
    mut last: Local<Option<Stop>>,
) {
    let stop = focus
        .filter(|_| visible.is_some_and(|visible| visible.0))
        .and_then(|focus| focus.get())
        .and_then(|at| stops.get(at).ok())
        .filter(|(stop, ..)| stop.table == MANAGE.name && ["follow", "end"].contains(&stop.id));
    let Some((stop, control, at)) = stop else {
        *last = None;
        return;
    };
    if *last == Some(*stop) || control.size().y <= 0.0 {
        return;
    }
    *last = Some(*stop);
    for (slot, view, origin, mut scroll) in &mut bodies {
        if *slot == Slot::Body {
            let delta = crate::shellkit::focus::out_of_view((control, at), (view, origin));
            if delta != 0.0 {
                scroll.y = (scroll.y + delta).max(0.0);
            }
        }
    }
}
